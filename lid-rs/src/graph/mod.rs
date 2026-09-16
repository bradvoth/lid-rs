#![doc = include_str!("lld.md")]
use crate::canary;
use crate::outcome::{ClaimedOwner, OutcomeMeta};
use crate::registry::{Edge, SpecMeta};
use lid_rs::implements;
use std::collections::HashSet;

/// Which edge set a graph check runs against.
#[derive(Clone, Copy, Debug)]
pub enum EdgeKind {
    /// Check specs against implementation citations (check 10).
    Implementations,
    /// Check specs against validation citations (check 11).
    Validations,
}

/// The canary triple is absent: the linker sections were stripped or never
/// populated, so the registries cannot be trusted and no orphan claim is
/// made at all (README §5.3).
#[derive(Debug)]
pub struct CanaryStripped;

/// The outcome canary is absent: the [`OUTCOMES`](crate::OUTCOMES) section was
/// stripped or never populated, so the outcome registries cannot be trusted
/// and no unclaimed-variant report is made at all (README §5.3).
///
/// Distinct from [`CanaryStripped`], which names the canary triple over
/// [`SPECS`](crate::SPECS), [`IMPLEMENTATIONS`](crate::IMPLEMENTATIONS) and
/// [`VALIDATIONS`](crate::VALIDATIONS) specifically. The outcome canary guards
/// a different, fourth slice with a different canary shape — one enum's two
/// variants, not a three-slice join — and one type standing for both would make
/// two distinguishable failures indistinguishable.
#[derive(Debug)]
pub struct OutcomeCanaryStripped;

/// Finds current-crate specs lacking an edge in the chosen set, refusing to
/// run at all over an untrustworthy registry.
///
/// Parameterized over the slices so every failure branch is testable with
/// synthetic inputs; `intent_graph!` applies it to the real registries.
#[implements(spec::GraphChecksRequireThePresentCanary)]
pub fn graph_orphans(
    crate_name: &str,
    specs: &[SpecMeta],
    impls: &[Edge],
    validations: &[Edge],
    kind: EdgeKind,
) -> Result<Vec<String>, CanaryStripped> {
    if !canary::triple_is_present(specs, impls, validations) {
        return Err(CanaryStripped);
    }
    let edges = match kind {
        EdgeKind::Implementations => impls,
        EdgeKind::Validations => validations,
    };
    Ok(orphaned_specs(crate_name, specs, edges))
}

/// Specs whose `NAME` begins with `crate_name::` and that no edge cites,
/// formatted `name (file:line)`.
#[implements(
    spec::UncitedSpecsFailTheGraphCheck,
    spec::UnvalidatedSpecsFailTheGraphCheck,
    spec::GraphChecksScopeToTheCurrentCrate,
    spec::CoveredGraphsPassTheGraphCheck,
)]
fn orphaned_specs(crate_name: &str, specs: &[SpecMeta], edges: &[Edge]) -> Vec<String> {
    let prefix = format!("{crate_name}::");
    let cited: HashSet<&str> = edges.iter().map(|e| e.spec).collect();
    specs
        .iter()
        .filter(|s| s.name.starts_with(&prefix))
        .filter(|s| !cited.contains(s.name))
        .map(|s| format!("{} ({}:{})", s.name, s.file, s.line))
        .collect()
}

/// Reports the registered variants of this crate's claimed owners that no
/// unwanted claim names, refusing to run at all over an untrustworthy outcome
/// registry.
///
/// E2's counterpart to [`graph_orphans`], with the same canary-first shape over
/// the fourth and fifth distributed slices. When
/// [`outcome::canary::present`](crate::outcome::canary::present) is false this
/// refuses with [`OutcomeCanaryStripped`], making no unclaimed-variant report at
/// all — a refusal, not an empty report. Otherwise it answers with
/// [`unclaimed_variants`](crate::outcome::unclaimed_variants)'s report for
/// `crate_name` unchanged, adding no filtering of its own: a dropped or reordered
/// argument on that one line is what a test of this function has to catch, since
/// nothing that tests `unclaimed_variants` directly calls through here.
///
/// The guard lives here, in an item, rather than in the tokens `intent_graph!`
/// emits, because a `macro_rules!` body can carry no `#[implements]`: a guard
/// written inline would be unclaimable and — since a claim is reddened by
/// calling the item that carries it — unreddenable, which is the very defect
/// this check exists to close.
///
/// Parameterized over the slices, as [`graph_orphans`] is, so every branch is
/// reachable from synthetic inputs while the emitted test applies the same
/// function to the real registries.
#[implements(spec::TheOutcomeCheckRequiresThePresentCanary)]
pub fn outcome_orphans(
    crate_name: &str,
    specs: &[SpecMeta],
    owners: &[ClaimedOwner],
    outcomes: &[OutcomeMeta],
) -> Result<Vec<String>, OutcomeCanaryStripped> {
    if !crate::outcome::canary::present(outcomes) {
        return Err(OutcomeCanaryStripped);
    }
    Ok(crate::outcome::unclaimed_variants(crate_name, specs, owners, outcomes))
}

/// Expands to the four intent-graph tests (README §4.2, §4.7): canary
/// presence, every-spec-implemented, every-spec-validated, and
/// every-variant-claimed (E2, check 22) — each scoped to the invoking crate.
/// Invoke inside a `#[cfg(test)]` module of the library:
///
/// ```
/// #[cfg(test)]
/// mod intent_graph {
///     lid_rs::intent_graph!();
/// }
/// # fn main() {}
/// ```
#[macro_export]
macro_rules! intent_graph {
    () => {
        #[test]
        fn registry_is_populated() {
            assert!(
                $crate::canary::present(),
                "canary triple missing - registry sections were stripped or never populated (README §5.3)"
            );
        }

        #[test]
        fn every_spec_has_an_implementer() {
            let orphans = $crate::graph::graph_orphans(
                env!("CARGO_CRATE_NAME"),
                &$crate::SPECS,
                &$crate::IMPLEMENTATIONS,
                &$crate::VALIDATIONS,
                $crate::graph::EdgeKind::Implementations,
            )
            .expect("canary triple missing - registry cannot be trusted (README §5.3)");
            assert!(orphans.is_empty(), "specs with no implementation:\n{orphans:#?}");
        }

        #[test]
        fn every_spec_has_a_validation() {
            let orphans = $crate::graph::graph_orphans(
                env!("CARGO_CRATE_NAME"),
                &$crate::SPECS,
                &$crate::IMPLEMENTATIONS,
                &$crate::VALIDATIONS,
                $crate::graph::EdgeKind::Validations,
            )
            .expect("canary triple missing - registry cannot be trusted (README §5.3)");
            assert!(orphans.is_empty(), "specs with no validation:\n{orphans:#?}");
        }

        #[test]
        fn every_variant_has_a_claim() {
            let orphans = $crate::graph::outcome_orphans(
                env!("CARGO_CRATE_NAME"),
                &$crate::SPECS,
                &$crate::CLAIMED_OWNERS,
                &$crate::OUTCOMES,
            )
            .expect("outcome canary missing - OUTCOMES section was stripped or never populated (README §5.3)");
            assert!(orphans.is_empty(), "claimed-owner variants with no claim:\n{orphans:#?}");
        }

        /// Registry dump for tooling. Validation edges exist only in this
        /// crate's own test binary (README §5.2), so `cargo xtask mutants`
        /// obtains them by running this test with `LID_DUMP=1` and parsing
        /// the emitted lines. Inert in normal test runs.
        #[test]
        fn registry_dump_for_tooling() {
            if std::env::var_os("LID_DUMP").is_none() {
                return;
            }
            for s in $crate::SPECS.iter() {
                println!("LID-DUMP\tSPEC\t{}\t{}\t{}", s.name, s.file, s.line);
            }
            for e in $crate::IMPLEMENTATIONS.iter() {
                println!("LID-DUMP\tIMPL\t{}\t{}\t{}", e.spec, e.item, e.file);
            }
            for e in $crate::VALIDATIONS.iter() {
                println!("LID-DUMP\tVALID\t{}\t{}\t{}", e.spec, e.item, e.file);
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use lid_rs::validates;

    /// Synthetic registration at a fixed location.
    fn meta(name: &'static str) -> SpecMeta {
        SpecMeta {
            name,
            file: "synthetic.rs",
            line: 1,
            claim: crate::claim::ClaimMeta {
                language: crate::claim::Language::Free,
                pattern: crate::claim::Pattern::Ubiquitous,
                trigger: "",
                verb: "",
                negated: false,
                object: "",
                owner: "",
                templates: &[],
            },
        }
    }

    /// Synthetic edge citing `spec`.
    fn edge(spec: &'static str) -> Edge {
        Edge { spec, item: "synthetic", file: "synthetic.rs", line: 1 }
    }

    /// The canary join key, so synthetic registries count as trustworthy.
    const CANARY: &str = <crate::registry::spec::CanaryConfirmsRegistryPresence as crate::Spec>::NAME;

    /// The outcome canary's enum key, which makes a synthetic `OUTCOMES`
    /// trustworthy the way [`CANARY`] makes a synthetic `SPECS` trustworthy.
    const OUTCOME_CANARY: &str =
        <crate::outcome::canary::CanaryOutcome as crate::outcome::Outcome>::NAME;

    /// The unwanted claim the outcome cases register, spelled once because the
    /// [`ClaimedOwner`] that resolves its owner finds the claim by this name.
    const UNWANTED_CLAIM: &str = "lid_rs::synthetic::Unwanted";

    /// The enum that claim owns, as [`Outcome::NAME`](crate::outcome::Outcome::NAME)
    /// resolves it — the spelling a registered variant can be met with.
    const AUTH_ERROR: &str = "lid_rs::synthetic::AuthError";

    /// The same enum as the claim's author wrote it, which is what the claim's
    /// own `owner` carries.
    ///
    /// Shorter than [`AUTH_ERROR`] on purpose: an answer that copied the
    /// claim's string and one that read the enum's own key would otherwise be
    /// the same answer, and these cases could not tell them apart.
    const AUTH_ERROR_AS_WRITTEN: &str = "crate::synthetic::AuthError";

    /// The synthetic unwanted claim naming `AUTH_ERROR::Refused`: the one
    /// registration that puts that enum in scope for the outcome check.
    fn unwanted_claim() -> SpecMeta {
        let mut spec = meta(UNWANTED_CLAIM);
        spec.claim.language = crate::claim::Language::Controlled;
        spec.claim.pattern = crate::claim::Pattern::Unwanted;
        spec.claim.object = "crate::synthetic::AuthError::Refused";
        spec.claim.owner = AUTH_ERROR_AS_WRITTEN;
        spec
    }

    /// That claim's owner in the shape `derive(Spec)` registers it: the enum's
    /// own key beside the identifier of the variant the claim named.
    fn claimed_owner() -> ClaimedOwner {
        ClaimedOwner { spec: UNWANTED_CLAIM, owner: AUTH_ERROR, variant: "Refused" }
    }

    /// Synthetic registration of one variant, at a fixed location.
    fn outcome_meta(owner: &'static str, variant: &'static str) -> OutcomeMeta {
        OutcomeMeta { owner, variant, file: "synthetic.rs", line: 1 }
    }

    #[test]
    #[validates(spec::UncitedSpecsFailTheGraphCheck)]
    fn uncited_specs_fail_the_graph_check() {
        let specs = [meta(CANARY), meta("lid_rs::synthetic::Fake")];
        let impls = [edge(CANARY)];
        let validations = [edge(CANARY)];
        let orphans =
            graph_orphans("lid_rs", &specs, &impls, &validations, EdgeKind::Implementations)
                .expect("canary is present in the synthetic registry");
        assert_eq!(orphans, ["lid_rs::synthetic::Fake (synthetic.rs:1)"]);
    }

    #[test]
    #[validates(spec::UnvalidatedSpecsFailTheGraphCheck)]
    fn unvalidated_specs_fail_the_graph_check() {
        let specs = [meta(CANARY), meta("lid_rs::synthetic::Fake")];
        let impls = [edge(CANARY), edge("lid_rs::synthetic::Fake")];
        let validations = [edge(CANARY)];
        let orphans =
            graph_orphans("lid_rs", &specs, &impls, &validations, EdgeKind::Validations)
                .expect("canary is present in the synthetic registry");
        assert_eq!(orphans, ["lid_rs::synthetic::Fake (synthetic.rs:1)"]);
    }

    #[test]
    #[validates(spec::GraphChecksRequireThePresentCanary)]
    fn graph_checks_require_the_present_canary() {
        let specs = [meta("lid_rs::synthetic::Fake")];
        let result = graph_orphans("lid_rs", &specs, &[], &[], EdgeKind::Implementations);
        assert!(
            matches!(result, Err(CanaryStripped)),
            "a stripped registry must refuse to make orphan claims"
        );
    }

    #[test]
    #[validates(spec::GraphChecksScopeToTheCurrentCrate)]
    fn graph_checks_scope_to_the_current_crate() {
        let specs = [meta(CANARY), meta("other_crate::Fake")];
        let impls = [edge(CANARY)];
        let validations = [edge(CANARY)];
        let orphans =
            graph_orphans("lid_rs", &specs, &impls, &validations, EdgeKind::Implementations)
                .expect("canary is present in the synthetic registry");
        assert!(orphans.is_empty(), "foreign-crate specs must be ignored: {orphans:?}");
    }

    #[test]
    #[validates(spec::CoveredGraphsPassTheGraphCheck)]
    fn covered_graphs_pass_the_graph_check() {
        let specs = [meta(CANARY), meta("lid_rs::synthetic::Fake")];
        let impls = [edge(CANARY), edge("lid_rs::synthetic::Fake")];
        let validations = [edge(CANARY)];
        let orphans =
            graph_orphans("lid_rs", &specs, &impls, &validations, EdgeKind::Implementations)
                .expect("canary is present in the synthetic registry");
        assert!(orphans.is_empty(), "covered specs must not be reported: {orphans:?}");
    }

    /// The outcome check's refusal branch: an `OUTCOMES` the outcome canary is
    /// absent from is refused, and refused before anything is asserted over the
    /// outcome registries.
    ///
    /// The fixture carries a genuine unclaimed variant — `AuthError::Backend`,
    /// of an enum the synthetic unwanted claim owns, that no claim names — so
    /// the guard is the only reason the answer is not `Ok` with that variant in
    /// it. That is the distinction the claim turns on and the one a missing
    /// guard erases: a refusal, not an empty report.
    #[test]
    #[validates(spec::TheOutcomeCheckRequiresThePresentCanary)]
    fn the_outcome_check_requires_the_present_canary() {
        let specs = [unwanted_claim()];
        let owners = [claimed_owner()];
        let outcomes = [outcome_meta(AUTH_ERROR, "Backend")];
        let result = outcome_orphans("lid_rs", &specs, &owners, &outcomes);
        assert!(
            matches!(result, Err(OutcomeCanaryStripped)),
            "a stripped outcome registry must refuse to make an unclaimed-variant report"
        );
    }

    /// The outcome check's answering branch, end to end: with the outcome
    /// canary present, a variant of a claimed owner that no unwanted claim
    /// names is reported through
    /// [`outcome_orphans`](crate::graph::outcome_orphans).
    ///
    /// Written here rather than taken for free from
    /// [`unclaimed_variants`](crate::outcome::unclaimed_variants)'s own cases,
    /// which call that function directly and reach no wrapper. This is
    /// therefore the only place a dropped, reordered or substituted argument on
    /// `outcome_orphans`'s one delegating line is caught.
    ///
    /// The registry is built so that a non-empty report is the only correct
    /// answer, and this one report at that: `AuthError` is in scope because the
    /// synthetic unwanted claim owns it, its `Refused` is the variant that claim
    /// names and must be passed over, its `Backend` is named by nothing and must
    /// be reported, and the two canary entries that make the registry
    /// trustworthy belong to an enum no claim owns and must not be reported
    /// either. An answer of `Ok(vec![])` fails it, and so does one reached with
    /// the wrong crate name, an empty `owners` or an empty `outcomes` — each of
    /// which empties the report.
    #[test]
    #[validates(crate::outcome::spec::AVariantOfAClaimedOwnerThatNoUnwantedClaimNamesIsReported)]
    fn a_variant_of_a_claimed_owner_that_no_unwanted_claim_names_is_reported() {
        let specs = [unwanted_claim()];
        let owners = [claimed_owner()];
        let outcomes = [
            outcome_meta(OUTCOME_CANARY, "First"),
            outcome_meta(OUTCOME_CANARY, "Second"),
            outcome_meta(AUTH_ERROR, "Refused"),
            outcome_meta(AUTH_ERROR, "Backend"),
        ];
        let report = outcome_orphans("lid_rs", &specs, &owners, &outcomes)
            .expect("the synthetic outcome registry carries the outcome canary");
        assert_eq!(report, ["lid_rs::synthetic::AuthError::Backend (synthetic.rs:1)"]);
    }
}

pub mod spec;
