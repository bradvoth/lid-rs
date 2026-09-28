#![doc = include_str!("../docs/intent/hld.md")]
// Published library: a broken public-to-private doc link is a docs.rs defect.
#![deny(rustdoc::private_intra_doc_links)]

// Macro expansions address this crate as `::lid_rs::…`; this makes that path
// resolve inside `lid-rs` itself. Consequence: downstream renames of the
// dependency are unsupported (see the registry LLD).
extern crate self as lid_rs;

pub mod claim;
pub mod graph;
pub mod noun_assertion;
pub mod outcome;
pub mod registry;
pub mod trace;
pub mod validate;
pub mod vocab;

// `canary` is a leaf of the `registry` slice and lives beside it, but its path
// is public API: `$crate::canary` is what `intent_graph!` expands to in every
// downstream crate. The re-export keeps that path while the file colocates.
pub use registry::canary;
pub mod lid_rs_macros;

#[cfg(test)]
mod intent_graph {
    //! lid's own instance of the graph checks (README §4.2).
    lid_rs::intent_graph!();
}

pub use registry::{Edge, IMPLEMENTATIONS, MARKS, Mark, MarkKind, SPECS, SpecMeta, VALIDATIONS};

// The fourth and fifth distributed slices are declared in the slice that owns
// them and re-exported here beside the triple, because the expansions that fill
// them address them as `$crate::OUTCOMES` and `$crate::CLAIMED_OWNERS` in every
// downstream crate — one registration per variant from `derive(Outcome)`, and
// one per unwanted claim naming a variant from `derive(Spec)`, beside the bound
// it emits there. It is the same reason `SPECS` is re-exported from `registry`.
pub use outcome::{CLAIMED_OWNERS, OUTCOMES};

// The trait beside its derive, the way `Spec` stands beside its own: the derive
// re-exported below occupies the macro namespace and this occupies the type
// namespace, so one `use lid_rs::Outcome` reaches both and `<E as
// Outcome>::NAME` resolves wherever the derive was written.
pub use outcome::Outcome;

// The vocabulary's two public traits, at the root for the same reason: the
// expansion of `derive(Traceable)` addresses `::lid_rs::…` in every consumer
// crate, and `lid-rs` is itself the first of those consumers — without the
// re-export the derive would be unusable in the crate that defines it. The seal
// between them is not here: it is `#[doc(hidden)]` and stands in `__private`
// below, which is the only path an expansion names it by. The derive of the
// same name is re-exported below beside `Spec` and `Outcome`, in the macro
// namespace this trait does not occupy.
pub use vocab::{Noun, Traceable};

pub use ::lid_rs_macros::{Outcome, Spec, Traceable, implements, implements_module, spec, validates};

// The shape pins beside the citation macros, so consumer code writes
// `use lid_rs::{flow, leaf};` and never names `lid-rs-macros`. Their meaning
// is read from source by `lid-rs-shape`; the expansion is the item unchanged.
pub use ::lid_rs_macros::{flow, leaf};

// Hand-authored implementation edges for the citation claims: lid-rs-macros is a
// proc-macro crate, which links into no target binary and so can neither
// carry citations nor register anything — its edges live here, at the
// re-export boundary that is its public surface. This is the standing
// exception for proc-macro crates, not bootstrap residue.
#[doc = "Implements [`crate::lid_rs_macros::spec::DerivedSpecsCarryTheirDefinitionPath`], \
[`crate::lid_rs_macros::spec::DerivedSpecsRegisterIntoSpecs`], \
[`crate::lid_rs_macros::spec::ImplementsCitationsRegisterEdges`], \
[`crate::lid_rs_macros::spec::ValidatesCitationsRegisterEdges`], \
[`crate::lid_rs_macros::spec::ModuleCitationsTraceByContainment`], \
[`crate::lid_rs_macros::spec::MalformedCitationsFailToCompile`], \
[`crate::lid_rs_macros::spec::AsyncCitationsFailToCompile`], \
[`crate::lid_rs_macros::spec::PinsExpandToTheirItemUnchanged`], \
[`crate::lid_rs_macros::spec::PinsRefuseArguments`], \
[`crate::lid_rs_macros::spec::AsyncImplementsCitationsCompile`], \
[`crate::lid_rs_macros::spec::AsyncReturnValuesCoerceToTheDeclaredType`], \
[`crate::lid_rs_macros::spec::AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped`], \
[`crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns`], \
[`crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics`], \
[`crate::lid_rs_macros::spec::AppendedDocLinesStayCheckedForBrokenLinks`], \
[`crate::lid_rs_macros::spec::AMarkedParameterCompilesUnderNoWarnings`], \
[`crate::lid_rs_macros::spec::AMarkedFnCompilesUnderNoWarnings`], \
[`crate::lid_rs_macros::spec::AnUntracedMarkRegistersItsItemAndParameter`], \
[`crate::lid_rs_macros::spec::AnUntypedErrorMarkRegistersItsItemAlone`], \
[`crate::lid_rs_macros::spec::AStaleMarkOnATraceableParameterFailsToCompile`], \
[`crate::lid_rs_macros::spec::AMarkWordItsPositionDoesNotAcceptFailsToCompile`], \
[`crate::lid_rs_macros::spec::AMarkOnANonIdentifierParameterFailsToCompile`], \
[`crate::lid_rs_macros::spec::AnArgumentPositionImplTraitParameterSkipsTheStaleProbe`], \
[`crate::lid_rs_macros::spec::AMarkOnAValidatesCitationFailsToCompile`], \
[`crate::lid_rs_macros::spec::AMarkOnAReceiverFailsToCompile`], \
[`crate::lid_rs_macros::spec::ARecordableParametersFieldIsCarriedOnTheSpan`], \
[`crate::lid_rs_macros::spec::AReceiverIsNeverRecorded`], \
[`crate::lid_rs_macros::spec::AMarkedParameterCarriesNoParamField`], \
[`crate::lid_rs_macros::spec::AClosureOrFnValueParameterCarriesNoParamField`], \
[`crate::lid_rs_macros::spec::ANonIdentifierPatternCoveredParameterFailsToCompile`], \
[`crate::lid_rs_macros::spec::ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded`], \
[`crate::lid_rs_macros::spec::ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded`], \
[`crate::lid_rs_macros::spec::ACoveredParameterThatIsNotTraceableFailsToCompile`], \
[`crate::lid_rs_macros::spec::AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll`], \
[`crate::lid_rs_macros::spec::AnErrorTypeThatIsNotOutcomeFailsToCompile`], \
[`crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile`], \
[`crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile`], \
[`crate::lid_rs_macros::spec::AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile`], \
[`crate::validate::spec::AnOkReturnCarriesTheReturnedTypesLastSegment`], \
[`crate::validate::spec::AnErrWithAnOutcomeImplementationCarriesItsVariant`], \
[`crate::validate::spec::AnUnprovenErrCarriesTheSentinel`], \
[`crate::validate::spec::AReturnTypeThatIsNotAResultCarriesUnit`], \
[`crate::validate::spec::AnUnrecordableReturnTypeKeepsTodaysUnitOutcome`]."]
const _: () = {
    /// One hand edge per (claim, macro item) pair.
    macro_rules! macro_edge {
        ($spec:path, $item:literal) => {
            const _: () = {
                #[allow(missing_docs, clippy::missing_docs_in_private_items)]
                #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::IMPLEMENTATIONS)]
                #[linkme(crate = ::lid_rs::__private::linkme)]
                static EDGE: ::lid_rs::Edge = ::lid_rs::Edge {
                    spec: <$spec as ::lid_rs::Spec>::NAME,
                    item: $item,
                    file: file!(),
                    line: line!(),
                };
            };
        };
    }
    macro_edge!(crate::lid_rs_macros::spec::DerivedSpecsCarryTheirDefinitionPath, "lid_rs_macros::Spec");
    macro_edge!(crate::lid_rs_macros::spec::DerivedSpecsRegisterIntoSpecs, "lid_rs_macros::Spec");
    macro_edge!(crate::lid_rs_macros::spec::ImplementsCitationsRegisterEdges, "lid_rs_macros::implements");
    macro_edge!(crate::lid_rs_macros::spec::ValidatesCitationsRegisterEdges, "lid_rs_macros::validates");
    macro_edge!(crate::lid_rs_macros::spec::ModuleCitationsTraceByContainment, "lid_rs_macros::implements_module");
    macro_edge!(crate::lid_rs_macros::spec::MalformedCitationsFailToCompile, "lid_rs_macros::expand");
    // The async refusal, its async-`#[implements]` counterpart, the
    // return-type ascription, the runtime instrumentation claim, its
    // outcome pair, and the shape pins: kept by `refuse_async`,
    // `async_span_around`, `fake_return_edge`, `unascribable` and
    // `passthrough_pin` in `lid_rs_macros::expand`, the module these edges
    // name — the granularity the LLD settles for this crate's hand edges
    // (`lid-rs-macros/src/lld.md`, "What Phase 3 writes in the companion").
    macro_edge!(crate::lid_rs_macros::spec::AsyncCitationsFailToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::PinsExpandToTheirItemUnchanged, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::PinsRefuseArguments, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AsyncImplementsCitationsCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AsyncReturnValuesCoerceToTheDeclaredType, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics, "lid_rs_macros::expand");
    // Doc-line spans: kept by `doc_attrs` in `lid_rs_macros::expand`, the
    // module these edges name — the same hand-edge granularity as the
    // rows above (`lid-rs-macros/src/lld.md`, "What Phase 3 writes in the
    // companion").
    macro_edge!(crate::lid_rs_macros::spec::AppendedDocLinesStayCheckedForBrokenLinks, "lid_rs_macros::expand");
    // The mark vocabulary: kept by `mark_statements`, `refuse_validates_marks`,
    // `find_validates_mark`, `param_lid_mark`, `refuse_mark_under_validates`,
    // `marks_for_implements`, `take_marks`, `lid_mark`, `mark_word`,
    // `take_fn_mark`, `finish_fn_mark`, `take_param_marks`, `take_one_param_mark`,
    // `take_receiver_mark`, `refuse_receiver_mark`, `take_one_typed_param_mark`,
    // `finish_param_mark`, `param_identifier`, `refuse_non_identifier_pattern`,
    // `mark_registration`, `mark_registrations`, `param_mark_registrations`,
    // `stale_check_blocks` and `stale_check_block` in `lid_rs_macros::expand`,
    // the module these edges name — the same hand-edge granularity as the
    // rows above (`lid-rs-macros/src/lld.md`, "What Phase 3 writes in the
    // companion").
    macro_edge!(crate::lid_rs_macros::spec::AMarkedParameterCompilesUnderNoWarnings, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AMarkedFnCompilesUnderNoWarnings, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AnUntracedMarkRegistersItsItemAndParameter, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AnUntypedErrorMarkRegistersItsItemAlone, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AStaleMarkOnATraceableParameterFailsToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AMarkWordItsPositionDoesNotAcceptFailsToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AMarkOnANonIdentifierParameterFailsToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AnArgumentPositionImplTraitParameterSkipsTheStaleProbe, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AMarkOnAValidatesCitationFailsToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AMarkOnAReceiverFailsToCompile, "lid_rs_macros::expand");
    // The parameter bound: kept by `recordable_params`,
    // `recordable_param`, `recordable_param_identifier`,
    // `refuse_non_identifier_covered_param`, `is_closure_or_fn_value`,
    // `transparent_wrapper`, `fn_family_bounds`, `is_closure_or_fn_value_path`,
    // `bound_is_fn_family`, `param_field_decl`, `param_record_span`,
    // `param_record_call` and `param_record_tokens` in `lid_rs_macros::expand`,
    // the module these edges name — the same hand-edge granularity as the
    // rows above (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the
    // parameter bound)").
    macro_edge!(crate::lid_rs_macros::spec::ARecordableParametersFieldIsCarriedOnTheSpan, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AReceiverIsNeverRecorded, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AMarkedParameterCarriesNoParamField, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AClosureOrFnValueParameterCarriesNoParamField, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::ANonIdentifierPatternCoveredParameterFailsToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::ACoveredParameterThatIsNotTraceableFailsToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll, "lid_rs_macros::expand");
    // The parameter bound's own two `record_param` claims: kept by
    // `record_param` in this crate's own `__private` module, not by
    // `lid_rs_macros::expand` like every edge above — hand-edged for a
    // different reason than theirs (self-recursion through its own
    // `Traceable`-bounded parameter, not the proc-macro boundary)
    // (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
    // bound)").
    macro_edge!(crate::lid_rs_macros::spec::ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded, "lid_rs::__private::record_param");
    macro_edge!(crate::lid_rs_macros::spec::ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded, "lid_rs::__private::record_param");

    // The error bound: kept by `error_bound_check_tokens`, `finish_fn_mark`,
    // `stale_check_block_for_fn_mark` and `refuse_unreachable_untyped_error`
    // in `lid_rs_macros::expand`, the module these edges name — the same
    // hand-edge granularity as the rows above (`lid-rs-macros/src/lld.md`,
    // "Amendment 2026-09-28 (the error bound)").
    macro_edge!(crate::lid_rs_macros::spec::AnErrorTypeThatIsNotOutcomeFailsToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile, "lid_rs_macros::expand");
    macro_edge!(crate::lid_rs_macros::spec::AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile, "lid_rs_macros::expand");

    // The outcome value: the tiered probe's four recordable forms and the
    // one form the capture excludes, kept by `span_around`,
    // `async_span_around`, `unrecorded_return`, `span_around_recorded`,
    // `async_span_around_recorded`, `span_around_unrecorded` and
    // `async_span_around_unrecorded` in `lid_rs_macros::expand`, the module
    // these edges name — the same hand-edge granularity as the rows above,
    // for the same reason: the actor is the macro, not a delegate fn, so a
    // hand edge naming a `lid_rs::__private::*` item directly would itself
    // be an in-crate implementer conform's join finds and reports unmatched
    // (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
    // value)").
    macro_edge!(crate::validate::spec::AnOkReturnCarriesTheReturnedTypesLastSegment, "lid_rs_macros::expand");
    macro_edge!(crate::validate::spec::AnErrWithAnOutcomeImplementationCarriesItsVariant, "lid_rs_macros::expand");
    macro_edge!(crate::validate::spec::AnUnprovenErrCarriesTheSentinel, "lid_rs_macros::expand");
    macro_edge!(crate::validate::spec::AReturnTypeThatIsNotAResultCarriesUnit, "lid_rs_macros::expand");
    macro_edge!(crate::validate::spec::AnUnrecordableReturnTypeKeepsTodaysUnitOutcome, "lid_rs_macros::expand");
};

// The same exception, for the controlled-language slice: the language is
// executed by `lid_rs_macros::claim`, whose items can carry no citation, so one
// hand edge per (claim, item) pair stands here. The item each names is the
// function or method the claim is kept by, never a module or a bare type: a
// claim is kept by a code path, and the path is what a reader of the edge needs
// to find. `lid_rs::claim::free` is ordinary code and cites itself.
const _: () = {
    /// One hand edge per (claim, item) pair, as above.
    macro_rules! claim_edge {
        ($spec:path, $item:literal) => {
            const _: () = {
                #[allow(missing_docs, clippy::missing_docs_in_private_items)]
                #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::IMPLEMENTATIONS)]
                #[linkme(crate = ::lid_rs::__private::linkme)]
                static EDGE: ::lid_rs::Edge = ::lid_rs::Edge {
                    spec: <$spec as ::lid_rs::Spec>::NAME,
                    item: $item,
                    file: file!(),
                    line: line!(),
                };
            };
        };
    }

    // One sentence, one modal.
    claim_edge!(crate::claim::spec::TheClaimIsTheDocLinesJoined, "lid_rs_macros::claim::sentence");
    claim_edge!(crate::claim::spec::AClaimWithoutATerminatorFailsToCompile, "lid_rs_macros::claim::sentence");
    claim_edge!(crate::claim::spec::ASecondTerminatorFailsToCompile, "lid_rs_macros::claim::sentence");
    claim_edge!(crate::claim::spec::AModalCountOtherThanOneFailsToCompile, "lid_rs_macros::claim::parse");

    // The pattern, from the opener.
    claim_edge!(crate::claim::spec::TheOpenerDecidesThePattern, "lid_rs_macros::claim::pattern");
    claim_edge!(crate::claim::spec::AnyOtherOpenerIsUbiquitous, "lid_rs_macros::claim::pattern");
    claim_edge!(crate::claim::spec::TheClauseIsTheWordsUpToTheFirstCommaOutsideBackticks, "lid_rs_macros::claim::pattern");
    claim_edge!(crate::claim::spec::AnIfClauseIsTheWordsUpToCommaThen, "lid_rs_macros::claim::pattern");
    claim_edge!(crate::claim::spec::AnUnclosedClauseFailsToCompile, "lid_rs_macros::claim::pattern");

    // The parts, and which of them must be links. A link is found by
    // `Link::first` and its marks are stripped by `Link::read`; the roles are
    // read by `actor`, `subject` and `roles`; the object by `response_object`,
    // which branches on the verb's form to `typed` or `variant`, and whether a
    // verb is a failure verb at all is `Verb::form`'s answer.
    claim_edge!(crate::claim::spec::ALinkWithAPathTargetsThePathLessItsMarks, "lid_rs_macros::claim::Link::first");
    claim_edge!(crate::claim::spec::ALinkWithAPathTargetsThePathLessItsMarks, "lid_rs_macros::claim::Link::read");
    claim_edge!(crate::claim::spec::ABareLinkTargetsItsBacktickedTextLessItsMarks, "lid_rs_macros::claim::Link::first");
    claim_edge!(crate::claim::spec::ABareLinkTargetsItsBacktickedTextLessItsMarks, "lid_rs_macros::claim::Link::read");
    claim_edge!(crate::claim::spec::ABracketInsideBackticksOpensNoLink, "lid_rs_macros::claim::Link::first");
    claim_edge!(crate::claim::spec::ADisambiguatorIsNotPartOfTheTarget, "lid_rs_macros::claim::Link::read");
    claim_edge!(crate::claim::spec::ACallOrMacroSuffixIsNotPartOfTheTarget, "lid_rs_macros::claim::Link::read");
    claim_edge!(crate::claim::spec::TheActorIsTheFirstOperationLinkInTheHead, "lid_rs_macros::claim::actor");
    claim_edge!(crate::claim::spec::TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation, "lid_rs_macros::claim::subject");
    claim_edge!(crate::claim::spec::AClaimWithNeitherActorNorSubjectFailsToCompile, "lid_rs_macros::claim::roles");
    claim_edge!(crate::claim::spec::TheVerbIsTheFirstWordAfterTheModal, "lid_rs_macros::claim::parse");
    claim_edge!(crate::claim::spec::NotBeforeTheVerbIsRecordedAsNegation, "lid_rs_macros::claim::parse");
    claim_edge!(crate::claim::spec::AnObjectIsTheFirstLinkAfterAVerbThatBindsOne, "lid_rs_macros::claim::response_object");
    claim_edge!(crate::claim::spec::AVerbBindingNoPlaceholderRecordsTheEmptyObject, "lid_rs_macros::claim::response_object");
    claim_edge!(crate::claim::spec::AFailureVerbsOwnerIsItsObjectLessTheLastSegment, "lid_rs_macros::claim::variant");
    claim_edge!(crate::claim::spec::AFailureVerbsOwnerIsItsObjectLessTheLastSegment, "lid_rs_macros::claim::Link::owner");
    claim_edge!(crate::claim::spec::AVerbBindingNoOwnerRecordsTheEmptyOwner, "lid_rs_macros::claim::typed");
    claim_edge!(crate::claim::spec::TheOwnerIsEmptyForAnObjectWithoutAVariant, "lid_rs_macros::claim::parse");
    claim_edge!(crate::claim::spec::AVerbBindingObjectWithoutAnObjectLinkFailsToCompile, "lid_rs_macros::claim::typed");
    claim_edge!(crate::claim::spec::AFailureVerbWithoutAVariantObjectFailsToCompile, "lid_rs_macros::claim::variant");
    claim_edge!(crate::claim::spec::AFailureVerbWithoutAVariantObjectFailsToCompile, "lid_rs_macros::claim::lexicon::Verb::form");
    claim_edge!(crate::claim::spec::AnUndefinedVerbFailsToCompile, "lid_rs_macros::claim::parse");

    // Prohibited terms, and the order the rules are checked in.
    claim_edge!(crate::claim::spec::AProhibitedTermFailsToCompile, "lid_rs_macros::claim::parse");
    claim_edge!(crate::claim::spec::TheFirstFailingRuleIsReported, "lid_rs_macros::claim::parse");

    // What the derive records.
    claim_edge!(crate::claim::spec::TheRegistrationCarriesTheClaimsParts, "lid_rs_macros::claim::expansion");
    claim_edge!(crate::claim::spec::AParsedClaimIsControlled, "lid_rs_macros::claim::expansion");
    claim_edge!(crate::claim::spec::AShapeVerbsTemplatesAreRecordedAsWritten, "lid_rs_macros::claim::parse");
    claim_edge!(crate::claim::spec::ABehaviourVerbRecordsTheStarTemplate, "lid_rs_macros::claim::parse");

    // E1's key: the verbs that bind `{owner}`. Which claims carry the bound is
    // decided by `unwanted`, reading the owner only a failure verb records; the
    // bound it hands on is the outcome slice's emission.
    claim_edge!(crate::claim::spec::AFailureVerbCarriesTheOutcomeBoundWhateverThePattern, "lid_rs_macros::claim::unwanted");
    claim_edge!(crate::claim::spec::AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound, "lid_rs_macros::claim::unwanted");

    // The validator's name — check 14 — and the name it is compared with.
    claim_edge!(crate::claim::spec::AMisnamedValidatorFailsToCompile, "lid_rs_macros::claim::validator_name");
    claim_edge!(crate::claim::spec::ASuffixedValidatorNameIsAdmitted, "lid_rs_macros::claim::validator_name");
    claim_edge!(crate::claim::spec::AValidatorIsNamedForAnyOneCitedClaim, "lid_rs_macros::claim::validator_name");
    claim_edge!(crate::claim::spec::AnAdmittedNameCarriesNoAssertion, "lid_rs_macros::claim::validator_name");
    claim_edge!(crate::claim::spec::AValidatorCitingOnlyFreeClaimsIsNotHeldToTheName, "lid_rs_macros::claim::validator_name");
    claim_edge!(crate::claim::spec::SnakeCaseStartsAWordAtACapitalBeforeALowerCaseLetter, "lid_rs_macros::claim::snake_case");
    claim_edge!(crate::claim::spec::SnakeCaseKeepsARunOfCapitalsAsOneWord, "lid_rs_macros::claim::snake_case");
    claim_edge!(crate::claim::spec::SnakeCaseKeepsADigitWithTheWordBeforeIt, "lid_rs_macros::claim::snake_case");

    // The ramp. `FreeEnumeratesTheMarkedClaims` is cited by `claim::free` itself.
    claim_edge!(crate::claim::spec::AFreeClaimCompilesWhateverItsText, "lid_rs_macros::claim::expansion");
    claim_edge!(crate::claim::spec::AFreeClaimRecordsEmptyParts, "lid_rs_macros::claim::expansion");
    claim_edge!(crate::claim::spec::TheFreeConstRecordsTheMark, "lid_rs_macros::claim::expansion");
    claim_edge!(crate::claim::spec::TheMarkTakesOnlyTheWordFree, "lid_rs_macros::claim::expansion");

    // The lexicon: base, project, and the walk.
    claim_edge!(crate::claim::spec::TheBaseLexiconIsCompiledIntoTheDerive, "lid_rs_macros::claim::lexicon::read");
    claim_edge!(crate::claim::spec::AProjectVerbAddsToTheBase, "lid_rs_macros::claim::lexicon::read");
    claim_edge!(crate::claim::spec::AProjectVerbReplacesTheBasesWhole, "lid_rs_macros::claim::lexicon::read");
    claim_edge!(crate::claim::spec::AProjectExtraFailsToCompileNamingTheLexiconFile, "lid_rs_macros::claim::parse");
    claim_edge!(crate::claim::spec::AMemberFindsItsWorkspacesLexicon, "lid_rs_macros::claim::lexicon::locate");
    claim_edge!(crate::claim::spec::TheWalkStopsAtAWorkspaceManifest, "lid_rs_macros::claim::lexicon::locate");
    claim_edge!(crate::claim::spec::TheWalkStopsBelowADirectoryWithoutAManifest, "lid_rs_macros::claim::lexicon::locate");
    claim_edge!(crate::claim::spec::TheProjectLexiconIsIncludedInTheExpansion, "lid_rs_macros::claim::expansion");

    // The lexicon's format, and what a file outside it does.
    claim_edge!(crate::claim::spec::ALexiconLineOutsideTheSubsetFailsEveryDerive, "lid_rs_macros::claim::lexicon::parse");
    claim_edge!(crate::claim::spec::AVerbMissingOrRepeatingAKeyFailsEveryDerive, "lid_rs_macros::claim::lexicon::parse");
    claim_edge!(crate::claim::spec::AnUnknownLexiconKeyFailsEveryDerive, "lid_rs_macros::claim::lexicon::parse");
    claim_edge!(crate::claim::spec::AVerbNamedTwiceFailsEveryDerive, "lid_rs_macros::claim::lexicon::parse");
    claim_edge!(crate::claim::spec::ExtraGivenTwiceFailsEveryDerive, "lid_rs_macros::claim::lexicon::parse");
    claim_edge!(crate::claim::spec::AMalformedTemplateFailsEveryDerive, "lid_rs_macros::claim::lexicon::Template::parse");
};

// The same exception again, for the outcome slice's two emissions: what
// `derive(Outcome)` writes for an enum, and the bound `derive(Spec)` writes
// beside an unwanted claim naming a variant. Both are expansions of
// `lid-rs-macros`, which links into no binary, so their edges stand here beside
// the derives they are reached through. Neither can be observed at runtime —
// the fixtures under `tests/ui/outcome/` are what validates them — but an
// implementation edge is not a test, and check 10 asks for one all the same.
const _: () = {
    /// One hand edge per (claim, item) pair, as above.
    macro_rules! outcome_edge {
        ($spec:path, $item:literal) => {
            const _: () = {
                #[allow(missing_docs, clippy::missing_docs_in_private_items)]
                #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::IMPLEMENTATIONS)]
                #[linkme(crate = ::lid_rs::__private::linkme)]
                static EDGE: ::lid_rs::Edge = ::lid_rs::Edge {
                    spec: <$spec as ::lid_rs::Spec>::NAME,
                    item: $item,
                    file: file!(),
                    line: line!(),
                };
            };
        };
    }

    // `derive(Outcome)`: the key its implementation carries, one
    // registration per declared variant, and the `variant` method naming
    // each.
    outcome_edge!(crate::outcome::spec::TheOutcomeNameIsTheEnumsDefinitionSitePath, "lid_rs_macros::expand::derive_outcome");
    outcome_edge!(crate::outcome::spec::EachVariantOfAnOutcomeEnumRegistersIntoOutcomes, "lid_rs_macros::expand::derive_outcome");
    outcome_edge!(crate::outcome::spec::AnOutcomeRegistrationIsKeyedByTheEnumsOutcomeName, "lid_rs_macros::expand::outcome_registration");
    outcome_edge!(crate::outcome::spec::AnOutcomeRegistrationNamesTheVariantItStandsFor, "lid_rs_macros::expand::outcome_registration");
    outcome_edge!(crate::outcome::spec::AnOutcomeRegistrationCarriesTheSiteItStandsAt, "lid_rs_macros::expand::outcome_registration");
    outcome_edge!(crate::outcome::spec::TheVariantMethodNamesTheIdentifierOfTheVariantSelfIs, "lid_rs_macros::expand::variant_arm");

    // E1: the bound is emitted by one function, and which claims reach it at
    // all is decided by another — so the two negative claims are kept by the
    // reading of the claim's parts, not by the emission.
    outcome_edge!(crate::outcome::spec::AnUnwantedClaimNamingAVariantBoundsItsOwnerOnOutcome, "lid_rs_macros::expand::outcome_bound");
    outcome_edge!(crate::outcome::spec::TheOutcomeBoundNamesTheObjectsLastSegmentAsAVariant, "lid_rs_macros::expand::outcome_bound");
    outcome_edge!(crate::outcome::spec::AnUnwantedClaimWithAnEmptyOwnerCarriesNoOutcomeBound, "lid_rs_macros::claim::unwanted");
};

// The same exception once more, for `derive(Traceable)`: its expansion is
// written by `lid_rs_macros::noun_assertion`, which links into no binary, so one
// hand edge per (claim, item) pair stands here beside the derive's re-export.
// The refusal is kept by the check on the target, `noun_target`; the three
// impls and the `NOUN` they record are kept by the emission, `noun_impls`.
// The trace policy's own eleven claims are kept by `trace_record_override`,
// `refuse_field_or_variant_trace_attr`, `the_one_trace_attr`, `trace_policy`,
// `refuse_ineligible_fields_policy`, `policy_record_override`,
// `fields_record_override`, `selected_field_write`, `record_body`,
// `redact_record_override`, `skip_record_override`, and `derive_traceable`.
const _: () = {
    /// One hand edge per (claim, item) pair, as above.
    macro_rules! noun_edge {
        ($spec:path, $item:literal) => {
            const _: () = {
                /// The claim, and the item in `lid-rs-macros` that keeps it.
                #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::IMPLEMENTATIONS)]
                #[linkme(crate = ::lid_rs::__private::linkme)]
                static EDGE: ::lid_rs::Edge = ::lid_rs::Edge {
                    spec: <$spec as ::lid_rs::Spec>::NAME,
                    item: $item,
                    file: file!(),
                    line: line!(),
                };
            };
        };
    }

    noun_edge!(crate::noun_assertion::spec::TheDeriveImplementsTraceableTheSealAndNoun, "lid_rs_macros::noun_assertion::noun_impls");
    noun_edge!(crate::noun_assertion::spec::TheNounOfADerivedTypeIsItsBareIdentifier, "lid_rs_macros::noun_assertion::noun_impls");
    noun_edge!(crate::noun_assertion::spec::AUnionOrATypeOrConstParameterFailsToCompile, "lid_rs_macros::noun_assertion::noun_target");

    // The subject assertion `derive(Spec)`'s expansion carries: the dispatch,
    // `subject_emission`, keeps all five, since it routes every claim to the
    // leaf that decides it; `unbound` keeps the two that assert nothing, and
    // `asserted_noun` the three that bind a target on `Noun` or refuse it.
    noun_edge!(crate::noun_assertion::spec::AClaimWithNoSubjectCarriesNoBound, "lid_rs_macros::noun_assertion::subject_emission");
    noun_edge!(crate::noun_assertion::spec::ATraitOrStaticSubjectCarriesNoBound, "lid_rs_macros::noun_assertion::subject_emission");
    noun_edge!(crate::noun_assertion::spec::AVariantShapedSubjectCarriesItsOwningEnumsBound, "lid_rs_macros::noun_assertion::subject_emission");
    noun_edge!(crate::noun_assertion::spec::TheAssertedSubjectIsBoundOnNoun, "lid_rs_macros::noun_assertion::subject_emission");
    noun_edge!(crate::noun_assertion::spec::AnAssertedTargetThatIsNotARustPathFailsToCompile, "lid_rs_macros::noun_assertion::subject_emission");
    noun_edge!(crate::noun_assertion::spec::AClaimWithNoSubjectCarriesNoBound, "lid_rs_macros::noun_assertion::unbound");
    noun_edge!(crate::noun_assertion::spec::ATraitOrStaticSubjectCarriesNoBound, "lid_rs_macros::noun_assertion::unbound");
    noun_edge!(crate::noun_assertion::spec::AVariantShapedSubjectCarriesItsOwningEnumsBound, "lid_rs_macros::noun_assertion::asserted_noun");
    noun_edge!(crate::noun_assertion::spec::TheAssertedSubjectIsBoundOnNoun, "lid_rs_macros::noun_assertion::asserted_noun");
    noun_edge!(crate::noun_assertion::spec::AnAssertedTargetThatIsNotARustPathFailsToCompile, "lid_rs_macros::noun_assertion::asserted_noun");

    // The trace policy `derive(Traceable)`'s expansion reads off the type
    // itself: the refusal order's own four steps, kept by the leaf that
    // decides each in turn, and the record override, kept by the dispatcher
    // beside whichever leaf composes it.
    noun_edge!(crate::noun_assertion::spec::NoTraceAttributeCarriesNoRecordOverride, "lid_rs_macros::noun_assertion::trace_record_override");
    noun_edge!(crate::noun_assertion::spec::ATraceAttributeOnAFieldOrVariantFailsToCompile, "lid_rs_macros::noun_assertion::refuse_field_or_variant_trace_attr");
    noun_edge!(crate::noun_assertion::spec::ASecondTraceAttributeFailsToCompile, "lid_rs_macros::noun_assertion::the_one_trace_attr");
    noun_edge!(crate::noun_assertion::spec::AMalformedTraceAttributeFailsToCompile, "lid_rs_macros::noun_assertion::trace_policy");
    noun_edge!(crate::noun_assertion::spec::AFieldsSelectionOnAnIneligibleTargetFailsToCompile, "lid_rs_macros::noun_assertion::refuse_ineligible_fields_policy");
    noun_edge!(crate::noun_assertion::spec::ARedactedTypeRecordsTheLiteralTextRedacted, "lid_rs_macros::noun_assertion::policy_record_override");
    noun_edge!(crate::noun_assertion::spec::ASkippedTypeSetsRECORDEDToFalse, "lid_rs_macros::noun_assertion::policy_record_override");
    noun_edge!(crate::noun_assertion::spec::TheSelectionRecordsAConstructorOfItsFields, "lid_rs_macros::noun_assertion::policy_record_override");
    noun_edge!(crate::noun_assertion::spec::ARedactedTypeRecordsTheLiteralTextRedacted, "lid_rs_macros::noun_assertion::redact_record_override");
    noun_edge!(crate::noun_assertion::spec::ASkippedTypeSetsRECORDEDToFalse, "lid_rs_macros::noun_assertion::skip_record_override");
    noun_edge!(crate::noun_assertion::spec::TheDeriveImplementsTraceableTheSealAndNoun, "lid_rs_macros::noun_assertion::derive_traceable");
    noun_edge!(crate::noun_assertion::spec::TheSelectionRecordsAConstructorOfItsFields, "lid_rs_macros::noun_assertion::fields_record_override");
    noun_edge!(crate::noun_assertion::spec::TheSelectionRecordsAConstructorOfItsFields, "lid_rs_macros::noun_assertion::record_body");
    noun_edge!(crate::noun_assertion::spec::TheSelectionRecordsAConstructorOfItsFields, "lid_rs_macros::noun_assertion::selected_field_write");
    noun_edge!(crate::noun_assertion::spec::ASelectedFieldWhoseTypeIsNotRecordedIsOmitted, "lid_rs_macros::noun_assertion::selected_field_write");
    noun_edge!(crate::noun_assertion::spec::ASelectedFieldThatIsNotTraceableFailsToCompile, "lid_rs_macros::noun_assertion::selected_field_write");
    noun_edge!(crate::noun_assertion::spec::AllSelectedFieldsOmittedRendersEmptyBraces, "lid_rs_macros::noun_assertion::record_body");
};

/// Trait implemented by every claim item, via `derive(Spec)`.
///
/// The registration statics emitted by `#[implements]` and `#[validates]`
/// produce their join key as `<cited::Path as lid_rs::Spec>::NAME`, which is what
/// turns a citation of a renamed or deleted claim into a compile error (and
/// surfaces `#[deprecated]` on the spec at every citation site).
pub trait Spec {
    /// Canonical name of the claim: definition-site `module_path!()` plus the
    /// item's identifier. The registry join key — single-sourced here, so
    /// every citation agrees on it no matter which path or re-export the
    /// citing site wrote.
    const NAME: &'static str;

    /// Whether the claim carries `#[lid(free)]` — the ramp's mark, exempting
    /// it from the controlled language.
    ///
    /// A citation can project this where it cannot read the mark itself: an
    /// attribute macro sees the paths it was given and nothing about the items
    /// they name. `#[validates]` compares the test's name at expansion and,
    /// when no cited path is admitted, emits a const assertion over the
    /// conjunction of the cited claims' `FREE` — so a misnamed validator of a
    /// held claim fails `cargo check` and one citing only free claims compiles
    /// (check 14).
    const FREE: bool;
}

#[doc(hidden)]
pub mod __private {
    pub use crate::vocab::Declared;
    pub use linkme;
    // The path the `#[implements]` span and the `#[validates]` capture reach
    // `tracing` by, for the same reason `linkme` stands here: four of the five
    // workspace crates carrying citations have no `tracing` dependency and no
    // reason to gain one, and an expansion naming `::tracing::` would require
    // every consumer to add it. See `crate::validate`.
    pub use tracing;

    /// The fake return edge's value: an `#[implements]`-cited `async fn`'s
    /// expansion writes `return never::<T>()` behind `if false`, with `T` the
    /// fn's declared return type, so that the body it wraps in
    /// `async move { .. }` is ascribed that type rather than one inferred from
    /// its own returns (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25
    /// (async)").
    ///
    /// # Panics
    ///
    /// Always, unconditionally. It is never reached: every call to it sits
    /// behind `if false`.
    pub fn never<T>() -> T {
        panic!("lid-rs: unreachable fake return edge")
    }

    /// Every covered parameter's own recording call reaches this: writes
    /// what `Traceable::record` renders for `value` into `span`'s `field`
    /// when `T::RECORDED` is `true` — the genuine new content behind
    /// `ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded` — and leaves
    /// the field exactly as reserved, `Empty`, otherwise — the genuine new
    /// content behind `ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded`
    /// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
    /// bound)").
    ///
    /// Carries no `#[implements]` citation of its own, despite being a real,
    /// linkable fn: `value: &T` is itself a covered parameter once this fn is
    /// cited (`T: Traceable` already holds by this fn's own signature), and
    /// `&T: Traceable` holds for any `T: Traceable`, so a live citation would
    /// recurse into itself without bound. Hand-edged instead, the same
    /// mechanism `lid-rs-macros`'s own private functions use, for a different
    /// reason (self-recursion here, the proc-macro boundary there). Calls
    /// `Traceable::record` directly, never `vocab::recorded`/`vocab::render`,
    /// for the same reason: neither would recurse, but routing through
    /// either lives in `vocab/mod.rs`, another slice's file (same document,
    /// Decisions).
    pub fn record_param<T: crate::vocab::Traceable + ?Sized>(span: &tracing::Span, field: &str, value: &T) {
        if T::RECORDED {
            struct AsRecorded<'a, T: ?Sized>(&'a T);
            impl<T: crate::vocab::Traceable + ?Sized> core::fmt::Display for AsRecorded<'_, T> {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    self.0.record(f)
                }
            }
            span.record(field, tracing::field::display(AsRecorded(value)));
        }
    }

    /// Wraps a reference to a returned value so [`OutcomeDescribe`] can be
    /// implemented for it at three reference depths — the mechanism the
    /// three tiers are selected through.
    pub struct OutcomeProbe<'a, R>(pub &'a R);

    /// What a returned value's span field, `lid.outcome`, is described as.
    /// Three impls, at three reference depths, are the whole of the tiers:
    /// the compiler tries the fewest-deref candidate first, so a
    /// `Result<T, E>` whose `E` implements `Outcome` selects the
    /// double-reference impl over the single-reference one, and a
    /// non-`Result` value falls through to the value-typed blanket impl.
    /// The macro's emission writes the call
    /// `(&&&OutcomeProbe(&value)).describe()` directly at the citation
    /// site, never from inside a further shared, already-generic function:
    /// a probe from inside a generic body sees only the unconstrained type
    /// parameter, never the concrete type a real call substitutes
    /// (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
    /// value)").
    pub trait OutcomeDescribe {
        fn describe(&self) -> String;
    }

    impl<T, E: crate::outcome::Outcome> OutcomeDescribe for &&OutcomeProbe<'_, Result<T, E>> {
        fn describe(&self) -> String {
            match self.0 {
                Ok(_) => format!("Ok({})", ok_type_name::<T>()),
                Err(e) => format!("Err({})", err_variant(e)),
            }
        }
    }

    impl<T, E> OutcomeDescribe for &OutcomeProbe<'_, Result<T, E>> {
        fn describe(&self) -> String {
            match self.0 {
                Ok(_) => format!("Ok({})", ok_type_name::<T>()),
                Err(_) => format!("Err({})", err_sentinel()),
            }
        }
    }

    impl<R> OutcomeDescribe for OutcomeProbe<'_, R> {
        fn describe(&self) -> String {
            unit_outcome()
        }
    }

    /// `Ok`'s type name for `lid.outcome`: `core::any::type_name::<T>()`,
    /// dispatched on whether its text is a path — one identifier, or
    /// several joined by `::`, before any `<` — or any other shape (a
    /// tuple, a reference, an array, a slice, a pointer, `dyn`, a function
    /// pointer). A path's last segment is `path_last_segment`'s call;
    /// every other shape's whole text is the answer, unreduced, the same
    /// standing a literal has in a decision with no other work to do.
    pub fn ok_type_name<T: ?Sized>() -> String {
        let full = core::any::type_name::<T>();
        if is_path_type_name(full) { path_last_segment(full) } else { full.to_string() }
    }

    /// Whether a `type_name` text's head — everything before its first
    /// `<`, or the whole text if it names none — is a path: every
    /// character alphanumeric (Unicode), `_` or `:`, and nothing else. A
    /// tuple, a reference, an array, a slice, and a pointer each hold a
    /// character none of those admits; `dyn` and a function pointer's
    /// `fn` are each made only of such characters but are not paths —
    /// the trait object's bound or the parenthesized parameter list
    /// beside them holds one that is not, so this test alone excludes
    /// both, with no separate test on the opening character (Decisions,
    /// `lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
    /// value)").
    fn is_path_type_name(full: &str) -> bool {
        let head = full.split_once('<').map_or(full, |(before, _)| before);
        head.chars().all(|c| c.is_alphanumeric() || c == '_' || c == ':')
    }

    /// A path's last `::`-segment, before its first `<` — the reduction a
    /// path type's name keeps.
    fn path_last_segment(full: &str) -> String {
        let head = full.split_once('<').map_or(full, |(before, _)| before);
        head.rsplit_once("::").map_or(head, |(_, last)| last).to_string()
    }

    /// The real variant a value whose type implements `Outcome` is.
    /// Reachable only from `OutcomeDescribe`'s double-reference impl,
    /// itself selected only once `E`'s concrete type is known to
    /// implement `Outcome` at the citation site.
    pub fn err_variant<E: crate::outcome::Outcome>(e: &E) -> String {
        e.variant().to_string()
    }

    /// The sentinel an `Err` records for an error type not known at the fn
    /// to implement `Outcome` — a type with no implementation, or a type
    /// parameter the fn does not bound on it — until a bound proves the
    /// implementation to the compiler. `?` can never equal a real variant
    /// identifier, so it can never falsely satisfy `closed_err`.
    pub fn err_sentinel() -> String {
        "?".to_string()
    }

    /// What every return type but `Result<T, E>` records.
    pub fn unit_outcome() -> String {
        "()".to_string()
    }

    /// Every recordable citation's recording call reaches this: writes
    /// `description` into `span`'s `lid.outcome` field and hands `value`
    /// back unchanged, so the call can stand in the body's tail position
    /// without costing it the coercion to the fn's declared return type.
    /// Carries no `#[implements]` citation, despite being a real, linkable
    /// fn.
    pub fn record_outcome<R>(span: &tracing::Span, description: String, value: R) -> R {
        span.record("lid.outcome", description.as_str());
        value
    }

    /// Passes a value-returning closure through a generic `FnOnce` call so a
    /// body returning a value borrowed from `&mut self` or a `&mut`
    /// parameter can still be captured for the probe.
    ///
    /// Called bare as `(move || -> R { .. })()`, such a closure fails to
    /// compile for a return type an elided lifetime ties to a mutable
    /// capture ("captured variable cannot escape `FnMut` closure body"):
    /// nothing pins the closure's inferred kind to `FnOnce`. Passed through
    /// a generic fn declared to take `impl FnOnce() -> R` instead, the same
    /// closure compiles, because `FnOnce::call_once` consumes the closure
    /// outright — measured against four shapes (an elided-lifetime path
    /// from `&mut self`, `Result<&mut u8, E>` from `&mut self`, the same
    /// with an early `return`, and `&'a mut u8` from a `&'a mut Vec<u8>`
    /// parameter), all four compiling and running correctly through this
    /// call (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the
    /// outcome value)").
    pub fn call_once<R>(f: impl FnOnce() -> R) -> R {
        f()
    }

    /// Wraps a reference to a recordable citation's returned value so the
    /// error bound's dispatch can be implemented for it at two reference
    /// depths — the same mechanism [`OutcomeProbe`] uses for three, here
    /// needing only two: the bound itself is deferred to [`IsResultError::require`]'s
    /// own where-clause rather than decided by which impl applies
    /// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error
    /// bound)").
    pub struct ErrorBoundProbe<'a, R>(pub &'a R);

    /// The error bound's marker for a `Result<T, E>`-shaped probe, still
    /// generic in `E`.
    pub struct IsResultError<E>(core::marker::PhantomData<E>);

    /// The error bound's marker for every non-`Result` probe.
    pub struct NotResultError;

    /// Picks [`IsResultError`] for a `Result<T, E>`-shaped probe, implemented
    /// for `&ErrorBoundProbe` — one reference deeper than
    /// [`ErrorBoundOtherKind`]'s `ErrorBoundProbe` — so the call site's
    /// `&&ErrorBoundProbe` matches this impl first.
    pub trait ErrorBoundResultKind<E> {
        /// The dispatch call: answers `IsResultError<E>`.
        fn error_bound_kind(&self) -> IsResultError<E>;
    }

    impl<T, E> ErrorBoundResultKind<E> for &ErrorBoundProbe<'_, Result<T, E>> {
        fn error_bound_kind(&self) -> IsResultError<E> {
            IsResultError(core::marker::PhantomData)
        }
    }

    /// Picks [`NotResultError`] for every probe [`ErrorBoundResultKind`] did
    /// not already claim.
    pub trait ErrorBoundOtherKind {
        /// The dispatch call: answers `NotResultError`.
        fn error_bound_kind(&self) -> NotResultError;
    }

    impl<R> ErrorBoundOtherKind for ErrorBoundProbe<'_, R> {
        fn error_bound_kind(&self) -> NotResultError {
            NotResultError
        }
    }

    impl<E> IsResultError<E> {
        /// The call that imposes the bound: a method-level where-clause, not
        /// an impl-level bound, so an unsatisfied `E: Outcome` is a plain
        /// obligation check at the call site (E0277 naming `Outcome`), not a
        /// method-resolution failure over a bounded inherent impl (E0599).
        pub fn require(self)
        where
            E: crate::outcome::Outcome,
        {
        }
    }

    impl NotResultError {
        /// The non-`Result` counterpart, trivially satisfied.
        pub fn require(self) {}
    }
}
