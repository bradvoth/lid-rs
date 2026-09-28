#![doc = include_str!("lld.md")]
use crate::canary;
use crate::outcome::{ClaimedOwner, OutcomeMeta};
use crate::registry::{Edge, SpecMeta};
use lid_rs::{Outcome, Traceable, implements, leaf};
use std::collections::HashSet;

/// Which edge set a graph check runs against.
#[derive(Clone, Copy, Debug, Traceable)]
pub enum EdgeKind {
    /// Check specs against implementation citations (check 10).
    Implementations,
    /// Check specs against validation citations (check 11).
    Validations,
}

/// The canary triple is absent: the linker sections were stripped or never
/// populated, so the registries cannot be trusted and no orphan claim is
/// made at all (README §5.3).
#[derive(Debug, Outcome)]
pub enum CanaryStripped {
    /// The one way this refusal occurs: the canary triple is absent.
    CanaryStripped,
}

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
#[derive(Debug, Outcome)]
pub enum OutcomeCanaryStripped {
    /// The one way this refusal occurs: the outcome canary is absent.
    OutcomeCanaryStripped,
}

/// Finds current-crate specs lacking an edge in the chosen set, refusing to
/// run at all over an untrustworthy registry.
///
/// Parameterized over the slices so every failure branch is testable with
/// synthetic inputs; `intent_graph!` applies it to the real registries.
#[implements(spec::GraphChecksRequireThePresentCanary)]
#[leaf]
pub fn graph_orphans(
    crate_name: &str,
    specs: &[SpecMeta],
    impls: &[Edge],
    validations: &[Edge],
    kind: EdgeKind,
) -> Result<Vec<String>, CanaryStripped> {
    if !canary::triple_is_present(specs, impls, validations) {
        return Err(CanaryStripped::CanaryStripped);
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
#[leaf]
pub fn outcome_orphans(
    crate_name: &str,
    specs: &[SpecMeta],
    owners: &[ClaimedOwner],
    outcomes: &[OutcomeMeta],
) -> Result<Vec<String>, OutcomeCanaryStripped> {
    if !crate::outcome::canary::present(outcomes) {
        return Err(OutcomeCanaryStripped::OutcomeCanaryStripped);
    }
    Ok(crate::outcome::unclaimed_variants(crate_name, specs, owners, outcomes))
}

/// Check 26's verdict for one crate: whether the trace document committed under
/// that crate's manifest directory still says what that crate's registry says.
///
/// Composes [`trace::render`](crate::trace::render) over the three registry
/// slices, [`trace::document_path`](crate::trace::document_path) and
/// [`trace::committed`](crate::trace::committed) over the manifest directory,
/// and [`trace::stale`](crate::trace::stale) over those two documents, carrying
/// that verdict unchanged: [`Option::None`] where the two agree, and otherwise
/// the message naming the line at which they part and the invocation that
/// writes the document again.
///
/// Which two documents the verdict is over is this function's answer and
/// nothing else's — a comparison of a rendering against a rendering, or against
/// another directory's file, would falsify no claim of the trace slice, whose
/// four leaves are each claimed and validated without reference to the other
/// three.
///
/// The canary is the whole of its failure, reached through `render`, which
/// refuses a registry whose triple was stripped rather than rendering it as a
/// crate with no claims — a rendering that would report every row of a committed
/// document as stale. [`trace::committed`](crate::trace::committed) reads an
/// absent file as the empty string and does no failing I/O, so nothing else
/// here can fail and [`CanaryStripped`] carries everything that can.
///
/// The composition lives in an item rather than in the tokens `intent_graph!`
/// emits, for the reason [`outcome_orphans`] does: a `macro_rules!` body can
/// carry no `#[implements]`, so a comparison written inline would be
/// unclaimable and — since a claim is reddened by calling the item that carries
/// it — unreddenable.
///
/// Parameterized over the slices and over the directory, as [`graph_orphans`]
/// is over the slices, so a fresh crate and a stale one are both reachable from
/// synthetic inputs while the emitted test applies this same function to the
/// real registries and the real manifest directory.
#[implements(
    spec::TheFreshnessVerdictRefusesAStrippedRegistry,
    spec::TheVerdictComparesTheCratesRegistryWithItsCommittedDocument,
)]
#[leaf]
pub fn trace_is_stale(
    crate_name: &str,
    specs: &[SpecMeta],
    impls: &[Edge],
    validations: &[Edge],
    manifest_dir: &str,
) -> Result<Option<String>, CanaryStripped> {
    let generated = crate::trace::render(crate_name, specs, impls, validations)?;
    let path = crate::trace::document_path(manifest_dir);
    let committed = crate::trace::committed(&path);
    Ok(crate::trace::stale(&generated, &committed))
}

/// The graph slice's message error: the text a failing leaf composed, for
/// [`write_trace_document`], the one leaf in this slice that can fail on more
/// than the canary.
///
/// A one-variant enum rather than a bare `String`, because the error bound
/// (README §6.5) requires the `Result` error type of every `#[implements]`-cited
/// fn to implement [`Outcome`] unless the fn carries `#[lid(untyped_error)]`.
/// `From` both ways keeps each `String` producer and consumer of the error
/// unchanged.
///
/// The variant's field is named, not positional, and that is chosen for the
/// shape pass: `From<String>`'s body is then a struct literal, which is not a
/// call form F1 admits, so the conversion is a leaf. A tuple constructor reads
/// as a call, since telling it from one would mean resolving the name; the
/// conversion would then be flow, and rule V would deny its `String`
/// parameter, which the trait fixes.
#[derive(Debug, Outcome)]
pub enum GraphError {
    /// The one way this error occurs: a message a failing leaf composed.
    Failed {
        /// The message text, unchanged from what the failing leaf composed.
        message: String,
    },
}

impl From<String> for GraphError {
    fn from(message: String) -> Self {
        Self::Failed { message }
    }
}

impl From<GraphError> for String {
    fn from(error: GraphError) -> Self {
        match error {
            GraphError::Failed { message } => message,
        }
    }
}

/// Check 26's repair for one crate: the document that crate's registry renders,
/// written under that crate's manifest directory.
///
/// Renders with [`trace::render`](crate::trace::render), creates the parent
/// directory of [`trace::document_path`](crate::trace::document_path), and
/// writes the rendering there. The directory is created whether or not one
/// stands there already, and the file is written whether or not its content
/// changed and whether or not the rendering is the empty document a crate with
/// no claims of its own renders: what counts as a change is settled by the
/// staging that follows this, and a guard here would be a second answer to it.
///
/// Refuses with a message rather than with [`CanaryStripped`], because it can
/// fail on more than the canary. The directory creation and the write each
/// reach the filesystem, where a read-only mount, a permission, or a path that
/// is not a directory are ordinary recoverable errors — and a library item that
/// unwrapped them would make them a panic for every consumer of this crate, not
/// only for the gate that calls it here. The message carries whichever occurred:
/// the canary refusal in the words the emitted checks use for it, or the path
/// that could not be written.
///
/// Lives beside [`trace_is_stale`] and for the same reason — a `macro_rules!`
/// body carries no `#[implements]` — and apart from it because the two halves
/// have two callers: a freshness check that only compares, and an `#[ignore]`d
/// regeneration that writes.
#[implements(
    spec::TheRegenerationRefusesAStrippedRegistry,
    spec::TheRegenerationWritesTheRenderedDocument,
    spec::TheRegenerationNamesThePathItCouldNotWrite,
)]
#[leaf]
pub fn write_trace_document(
    crate_name: &str,
    specs: &[SpecMeta],
    impls: &[Edge],
    validations: &[Edge],
    manifest_dir: &str,
) -> Result<(), GraphError> {
    let document = crate::trace::render(crate_name, specs, impls, validations).map_err(|_| {
        "canary triple missing - registry cannot be trusted (README §5.3)".to_string()
    })?;
    let path = crate::trace::document_path(manifest_dir);
    // `document_path` joins onto the manifest directory, so the parent is that
    // directory itself: the `None` arm is unreachable for every input. The
    // fallback is the manifest directory rather than an error arm, because an
    // error arm no input can reach is a branch this leaf would carry for
    // nothing — and were it ever reached, the manifest directory is a directory
    // that already stands, so creating it again succeeds and changes nothing.
    let parent = path.parent().unwrap_or(std::path::Path::new(manifest_dir));
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("creating the directory for {}: {e}", path.display()))?;
    std::fs::write(&path, document).map_err(|e| format!("writing {}: {e}", path.display()))?;
    Ok(())
}

/// Formats one registration's `LID-DUMP\tCLAIM\t…` line: its name, then its
/// claim's verb, actor, subject, object, owner, negation (`true` or `false`)
/// and templates (trailing, variable-length), each unchanged from
/// [`ClaimMeta`](crate::claim::ClaimMeta) and in that order. A free claim's
/// line carries all five of `verb`, `actor`, `subject`, `object` and `owner`
/// empty, its negation `false`, and no trailing templates — "empty rather
/// than absent," not a branch this leaf adds.
///
/// Consumed by `cargo-lid-rs`'s S1/S2 join (checks 19–20, out of scope
/// here) the same way `registry_dump_for_tooling` already emits the
/// `SPEC`/`IMPL`/`VALID` lines that join consumes.
#[implements(spec::ClaimDumpLineCarriesTheClaimsRolesAndObject)]
#[leaf]
pub fn claim_dump_line(meta: &SpecMeta) -> String {
    let negated = meta.claim.negated.to_string();
    let trailing: Vec<&str> = std::iter::once(meta.claim.verb)
        .chain(std::iter::once(meta.claim.actor))
        .chain(std::iter::once(meta.claim.subject))
        .chain(std::iter::once(meta.claim.object))
        .chain(std::iter::once(meta.claim.owner))
        .chain(std::iter::once(negated.as_str()))
        .chain(meta.claim.templates.iter().copied())
        .collect();
    format!("LID-DUMP\tCLAIM\t{}\t{}", meta.name, trailing.join("\t"))
}

/// Expands to the six intent-graph tests (README §4.2, §4.7): canary presence,
/// every-spec-implemented, every-spec-validated, every-variant-claimed (E2,
/// check 22), and the trace document's freshness and its regeneration (check
/// 26) — each scoped to the invoking crate.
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

        #[test]
        fn trace_document_is_fresh() {
            let verdict = $crate::graph::trace_is_stale(
                env!("CARGO_CRATE_NAME"),
                &$crate::SPECS,
                &$crate::IMPLEMENTATIONS,
                &$crate::VALIDATIONS,
                env!("CARGO_MANIFEST_DIR"),
            )
            .expect("canary triple missing - registry cannot be trusted (README §5.3)");
            assert!(verdict.is_none(), "{}", verdict.unwrap_or_default());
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
                println!("{}", $crate::graph::claim_dump_line(s));
            }
            for e in $crate::IMPLEMENTATIONS.iter() {
                println!("LID-DUMP\tIMPL\t{}\t{}\t{}", e.spec, e.item, e.file);
            }
            for e in $crate::VALIDATIONS.iter() {
                println!("LID-DUMP\tVALID\t{}\t{}\t{}", e.spec, e.item, e.file);
            }
        }

        /// Check 26's repair, run as `cargo test --lib -- --ignored regen`:
        /// this crate's trace document written again from its own registry.
        /// `#[ignore]`d so an ordinary `cargo test --lib` never writes into a
        /// source tree, and named so that filter selects it.
        #[test]
        #[ignore = "writes into the source tree; run by `cargo test --lib -- --ignored regen`"]
        fn regenerate_trace_document() {
            $crate::graph::write_trace_document(
                env!("CARGO_CRATE_NAME"),
                &$crate::SPECS,
                &$crate::IMPLEMENTATIONS,
                &$crate::VALIDATIONS,
                env!("CARGO_MANIFEST_DIR"),
            )
            .expect("the trace document could not be written again");
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace;
    use lid_rs::validates;
    use std::path::{Path, PathBuf};

    /// Synthetic registration at a fixed location.
    fn meta(name: &'static str) -> SpecMeta {
        SpecMeta {
            name,
            file: "synthetic.rs",
            line: 1,
            claim: crate::claim::ClaimMeta {
                language: crate::claim::Language::Free,
                pattern: crate::claim::Pattern::Ubiquitous,
                actor: "",
                subject: "",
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
            matches!(result, Err(CanaryStripped::CanaryStripped)),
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
            matches!(result, Err(OutcomeCanaryStripped::OutcomeCanaryStripped)),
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

    // ---- Check 26, the two leaves that reach the filesystem -------------------

    /// A fresh scratch directory outside the repository, for the two leaves
    /// that reach the filesystem.
    ///
    /// Created empty, so it holds no `docs/intent` — the state `cargo-lid-rs`,
    /// `lid-rs-shape` and `xtask` are in today. A case that wrote into the
    /// checkout would pass or fail on the state of the tree, and one that wrote
    /// into a directory already holding `docs/intent` would never exercise the
    /// creation the write leaf owes.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("lid-rs-graph-tests").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    /// A scratch path as the `&str` both leaves take for a manifest directory.
    fn path_of(dir: &Path) -> &str {
        dir.to_str().expect("a scratch path that is UTF-8")
    }

    /// A document standing under a directory the way a commit would leave it:
    /// at [`trace::document_path`] of that directory, with the directories
    /// above it made first.
    fn commit_document(dir: &Path, document: &str) {
        let path = trace::document_path(path_of(dir));
        std::fs::create_dir_all(path.parent().expect("the document path has a parent"))
            .expect("the committed document's directory");
        std::fs::write(&path, document).expect("the committed document");
    }

    /// The same document with its last line replaced.
    ///
    /// The last line and not the first, so the verdict names a line far from
    /// line one: a verdict reached over another directory's document — absent,
    /// and so the empty string — parts from the rendering at line one, and
    /// would not be this verdict.
    fn with_the_last_line_edited(document: &str) -> String {
        let mut lines: Vec<&str> = document.lines().collect();
        *lines.last_mut().expect("a rendered document has lines") =
            "| `lid_rs::synthetic::Retired` | Ubiquitous | free |  |  |";
        lines.join("\n")
    }

    /// A document standing in the tree before either leaf is called, whose
    /// survival is how "writing nothing" is observed.
    const STOOD_BEFORE: &str = "# Intent trace\n\nthe document that stood before the canary went\n";

    /// The read half refuses a registry whose canary triple is absent rather
    /// than reading it as a crate with no claims — a rendering that would
    /// report every row of a committed document as stale.
    #[test]
    #[validates(spec::TheFreshnessVerdictRefusesAStrippedRegistry)]
    fn the_freshness_verdict_refuses_a_stripped_registry() {
        let specs = [meta("lid_rs::synthetic::Fake")];
        let dir = scratch("freshness-stripped");
        let result = trace_is_stale("lid_rs", &specs, &[], &[], path_of(&dir));
        assert!(
            matches!(result, Err(CanaryStripped::CanaryStripped)),
            "a stripped registry must refuse to answer a freshness verdict"
        );
    }

    /// Which two documents the verdict is over: the one this crate's registry
    /// renders, and the one standing at this directory's document path.
    ///
    /// Both directions, because neither alone says which two documents were
    /// compared. A directory holding exactly the rendering is not stale; a
    /// directory holding a document that parts from the rendering at its last
    /// line carries [`trace::stale`]'s own verdict over those two documents,
    /// which names that line and not line one.
    ///
    /// The implementation and validation edges are deliberately different sets:
    /// a row names them in different columns, so a rendering that took one for
    /// the other is a different document and the fresh case reads stale.
    #[test]
    #[validates(spec::TheVerdictComparesTheCratesRegistryWithItsCommittedDocument)]
    fn the_verdict_compares_the_crates_registry_with_its_committed_document() {
        let specs = [meta(CANARY), meta("lid_rs::synthetic::Fake")];
        let impls = [edge(CANARY), edge("lid_rs::synthetic::Fake")];
        let validations = [edge(CANARY)];
        let rendered = trace::render("lid_rs", &specs, &impls, &validations)
            .expect("the synthetic registry carries the canary triple");

        let fresh = scratch("verdict-fresh");
        commit_document(&fresh, &rendered);
        let verdict = trace_is_stale("lid_rs", &specs, &impls, &validations, path_of(&fresh))
            .expect("the synthetic registry carries the canary triple");
        assert_eq!(
            verdict, None,
            "the document standing at the path is what the registry renders"
        );

        let parted = scratch("verdict-stale");
        let committed = with_the_last_line_edited(&rendered);
        commit_document(&parted, &committed);
        let expected = trace::stale(&rendered, &committed);
        assert!(
            expected.is_some(),
            "the fixture's committed document must part from the rendering"
        );
        let verdict = trace_is_stale("lid_rs", &specs, &impls, &validations, path_of(&parted))
            .expect("the synthetic registry carries the canary triple");
        assert_eq!(
            verdict, expected,
            "the verdict is stale's own verdict over the rendering and the committed document"
        );
    }

    /// The write half refuses a registry whose canary triple is absent, and the
    /// document that stood at the path still stands: a stripped registry
    /// renders as a crate with no claims, so a write that proceeded would erase
    /// every row of the committed document.
    #[test]
    #[validates(spec::TheRegenerationRefusesAStrippedRegistry)]
    fn the_regeneration_refuses_a_stripped_registry() {
        let specs = [meta("lid_rs::synthetic::Fake")];
        let dir = scratch("regeneration-stripped");
        commit_document(&dir, STOOD_BEFORE);

        let result = write_trace_document("lid_rs", &specs, &[], &[], path_of(&dir));
        assert!(result.is_err(), "a stripped registry must refuse to write the document");

        let standing = std::fs::read_to_string(trace::document_path(path_of(&dir)))
            .expect("the document that stood at the path");
        assert_eq!(standing, STOOD_BEFORE, "nothing is written at the document path");
    }

    /// The file standing at the document path is the rendered document, written
    /// into a directory holding no `docs/intent` at all.
    ///
    /// The scratch directory is empty, so the directories above the document
    /// are made by this leaf or by nothing — the case that exercises the
    /// creation the universal write claim entails. Reading the file back is the
    /// whole point: a leaf that made the directory and wrote nothing would
    /// satisfy a case asserting only that the call answered `Ok`.
    #[test]
    #[validates(spec::TheRegenerationWritesTheRenderedDocument)]
    fn the_regeneration_writes_the_rendered_document() {
        let specs = [meta(CANARY), meta("lid_rs::synthetic::Fake")];
        let impls = [edge(CANARY), edge("lid_rs::synthetic::Fake")];
        let validations = [edge(CANARY)];
        let dir = scratch("regeneration-writes");
        let path = trace::document_path(path_of(&dir));
        assert!(!path.exists(), "the scratch directory holds no docs/intent: {}", path.display());

        write_trace_document("lid_rs", &specs, &impls, &validations, path_of(&dir))
            .expect("the synthetic registry carries the canary triple");

        let written =
            std::fs::read_to_string(&path).expect("a document standing at the document path");
        let rendered = trace::render("lid_rs", &specs, &impls, &validations)
            .expect("the synthetic registry carries the canary triple");
        assert_eq!(written, rendered, "the file at the document path is the rendered document");
    }

    /// The refusal names the path it could not reach.
    ///
    /// The path is unreachable structurally and not by permission: the manifest
    /// directory given is a regular file, so no directory can stand below it and
    /// neither the creation nor the write can succeed — for any user, on any
    /// filesystem, without a mode bit anyone has to set.
    #[test]
    #[validates(spec::TheRegenerationNamesThePathItCouldNotWrite)]
    fn the_regeneration_names_the_path_it_could_not_write() {
        let specs = [meta(CANARY), meta("lid_rs::synthetic::Fake")];
        let impls = [edge(CANARY), edge("lid_rs::synthetic::Fake")];
        let validations = [edge(CANARY)];
        let dir = scratch("regeneration-unwritable");
        let blocker = dir.join("a-file-where-a-directory-would-stand");
        std::fs::write(&blocker, "").expect("a regular file standing in for a directory");

        let manifest_dir = path_of(&blocker);
        let error = write_trace_document("lid_rs", &specs, &impls, &validations, manifest_dir)
            .expect_err("no document can stand below a regular file");
        let message: String = error.into();
        let path = trace::document_path(manifest_dir);
        assert!(
            message.contains(&path.display().to_string()),
            "the refusal names the path it could not reach, {}: {message}",
            path.display()
        );
    }

    // ---- `claim_dump_line`, Stage 4.2 A's leaf ---------------------------------

    /// A controlled claim's `SpecMeta` at a fixed location, carrying `claim`
    /// whole. The parts arrive as one [`ClaimMeta`](crate::claim::ClaimMeta)
    /// literal rather than one parameter each, so every field this leaf reads
    /// is named beside its value at the call site; each case below gives
    /// actor, subject, object and owner different strings, so a
    /// swapped or dropped field fails whichever case uses it, and so does one
    /// field emitted in another's place.
    fn controlled_claim(name: &'static str, claim: crate::claim::ClaimMeta) -> SpecMeta {
        SpecMeta { name, file: "synthetic.rs", line: 1, claim }
    }

    /// The controlled case with every role, a negation and two templates:
    /// after the `LID-DUMP\tCLAIM\t{name}` prefix, the verb, actor, subject,
    /// object, owner, `true` and each template must appear in exactly that
    /// order, joined by tabs.
    ///
    /// Actor, subject, object and owner are four different paths, so
    /// a line that carried one in another's place, or dropped one, is a
    /// different line and fails. The claim is negated, so a line that wrote
    /// `false` for every claim fails here.
    #[test]
    #[validates(spec::ClaimDumpLineCarriesTheClaimsRolesAndObject)]
    fn claim_dump_line_carries_the_claims_roles_and_object() {
        let spec = controlled_claim(
            "lid_rs::synthetic::ControlledClaim",
            crate::claim::ClaimMeta {
                language: crate::claim::Language::Controlled,
                pattern: crate::claim::Pattern::EventDriven,
                verb: "return",
                actor: "crate::synthetic::run",
                subject: "crate::synthetic::Log",
                object: "crate::synthetic::Outcome::Written",
                owner: "crate::synthetic::Outcome",
                negated: true,
                templates: &["first template", "second template"],
            },
        );
        assert_eq!(
            claim_dump_line(&spec),
            "LID-DUMP\tCLAIM\tlid_rs::synthetic::ControlledClaim\treturn\tcrate::synthetic::run\tcrate::synthetic::Log\tcrate::synthetic::Outcome::Written\tcrate::synthetic::Outcome\ttrue\tfirst template\tsecond template"
        );
    }

    /// A controlled claim whose object is one segment, so its owner is empty,
    /// not negated, and with zero templates: the nine fixed fields — prefix,
    /// name, verb, actor, subject, object, owner and negation — with the
    /// empty owner kept as an empty field at its own position, so the line
    /// reads `\t\tfalse` after the object, and with no tab after `false` for
    /// the empty template list.
    ///
    /// An empty owner is carried "empty rather than absent," never dropped: a
    /// line that skipped it would read `\tfalse` after the object. An empty
    /// template list truthfully has zero entries to enumerate, not one padded
    /// empty one: a line that padded it would end in a tab. The claim is not
    /// negated, so a line that wrote `true` for every claim fails here.
    #[test]
    #[validates(spec::ClaimDumpLineCarriesTheClaimsRolesAndObject)]
    fn claim_dump_line_carries_the_claims_roles_and_object_with_no_templates() {
        let spec = controlled_claim(
            "lid_rs::synthetic::NoTemplatesClaim",
            crate::claim::ClaimMeta {
                language: crate::claim::Language::Controlled,
                pattern: crate::claim::Pattern::EventDriven,
                verb: "fail",
                actor: "crate::synthetic::other_run",
                subject: "crate::synthetic::OtherLog",
                object: "Refused",
                owner: "",
                negated: false,
                templates: &[],
            },
        );
        assert_eq!(
            claim_dump_line(&spec),
            "LID-DUMP\tCLAIM\tlid_rs::synthetic::NoTemplatesClaim\tfail\tcrate::synthetic::other_run\tcrate::synthetic::OtherLog\tRefused\t\tfalse"
        );
    }

    /// A free claim (`Language::Free`, via [`meta`]): `verb`, `actor`,
    /// `subject`, `object` and `owner` are each carried "empty rather than
    /// absent," the negation reads `false`, and no templates trail, so the
    /// line is nine fields — five empty, then `false`, with no trailing tab —
    /// the plain consequence of that rule, not a branch this leaf adds.
    #[test]
    #[validates(spec::ClaimDumpLineCarriesTheClaimsRolesAndObject)]
    fn claim_dump_line_carries_the_claims_roles_and_object_for_a_free_claim() {
        let spec = meta("lid_rs::synthetic::FreeClaim");
        assert_eq!(
            claim_dump_line(&spec),
            "LID-DUMP\tCLAIM\tlid_rs::synthetic::FreeClaim\t\t\t\t\t\tfalse"
        );
    }
}

pub mod spec;
