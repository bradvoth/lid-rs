//! Claims for the validate slice — a validator's trace says which claims it
//! reached, and how they closed (`lid-rs/src/validate/lld.md`).
//!
//! The slice is one type and a set of functions over it:
//! [`Capture`](crate::validate::Capture) builds a
//! [`Trace`](crate::validate::Trace),
//! a [`Returned`](crate::validate::Returned) guard closes each span's outcome,
//! [`captured`](crate::validate::captured) is the seam that hands one back,
//! [`unreached`](crate::validate::unreached) is check 23,
//! [`wrong_outcome`](crate::validate::wrong_outcome) is check 24's dispatch over
//! [`ClaimMeta::pattern`](crate::claim::ClaimMeta::pattern) with a rule under
//! each arm, and [`render`](crate::validate::render) prints the tree. The claims
//! below are those items, in that order.
//!
//! **Every check and every rule is given a
//! [`SpecMeta`](crate::registry::SpecMeta), not a
//! [`ClaimMeta`](crate::claim::ClaimMeta).** A rule's first act is to select the
//! spans whose `lid.claims` holds the claim's name, and a name is what
//! `SpecMeta` has (`lid-rs/src/registry/mod.rs:6-22`) and `ClaimMeta` does not
//! (`lid-rs/src/claim/mod.rs:57-78`); a free claim's `ClaimMeta` is
//! `Ubiquitous` with every part empty, so 304 of the workspace's 1035 claims
//! share one value and no rule could tell them apart. The pattern and the
//! expected object are still `ClaimMeta`'s and are still linked as such, since
//! `SpecMeta::claim` is where they live.
//!
//! **Two words are used throughout and mean one thing each.** A rule is
//! *satisfied* by a trace when the pattern's required trace is exhibited, and
//! eleven functions answer that question and nothing else, all of them under
//! [`wrong_outcome`](crate::validate::wrong_outcome): eight rules that each read
//! the trace for one property; two dispatches over them,
//! [`event_driven`](crate::validate::event_driven) and
//! [`unwanted`](crate::validate::unwanted), each choosing between two of the
//! eight; and [`ubiquitous`](crate::validate::ubiquitous), the conjunction of
//! three of the eight. A *finding* is a check firing:
//! [`unreached`](crate::validate::unreached) carries check 23's and
//! [`wrong_outcome`](crate::validate::wrong_outcome) carries check 24's, so a
//! finding is the absence of satisfaction and the two polarities are opposite on
//! purpose. Fixing that here rather than at Phase 3 is what stops the dispatches
//! and the rules under them from being written to disagree, since the LLD names
//! both `wrong_outcome` — check 24's own name, which is a failure — and eleven
//! functions under it named for the property they hold.
//!
//! **No claim below is about the emission, which is the LLD's Open question 2
//! answered no.** `#[implements]`'s span and `#[validates]`'s capture land in
//! `lid-rs-macros/src/expand.rs` as a hand cascade after this slice's leaves, so
//! a claim about a span being opened or `lid.claims` being written would have no
//! implementer in `lid-rs/src/validate/` at all, and the only test that could
//! redden it is a test that runs a traced function — which Phase 5 note 1
//! forbids, because at Phase 5 the emission does not exist. The wire contract is
//! held instead by the claims of the items that *read* it: what
//! [`Capture`](crate::validate::Capture) records of a span, and what each rule
//! makes of the fields the contract names. A claim derived here and reddened
//! four commits later is a claim no phase's red set can express, which is the
//! honest option the document rejected.
//!
//! **No claim is cited on a constant, and two constants are claimed through the
//! functions that read them.** `const TARGET: &str = todo!();` does not compile,
//! so a test of a constant is green from the Phase 3 skeleton and `red_verdict`
//! refuses it (`cargo-lid-rs/src/phase/mod.rs:912-919`). `TARGET`'s value is
//! therefore claimed by [`ASpanAtTheLidTargetEntersTheTrace`] and
//! [`ASpanAtAnotherTargetIsNotCaptured`], which are about the target filter, and
//! `MIN_INPUTS`'s by [`MinInputsFromDefaultsWhenUnset`], which is about the
//! minimum [`min_inputs_from`](crate::validate::min_inputs_from) answers when
//! `LID_RS_MIN_INPUTS` is unset. The count rule's two claims are stated over the
//! minimum [`enough_spans`](crate::validate::enough_spans) is given, not over
//! the constant, so a validator can vary it. This is the rule vocab stated for
//! `Traceable::NOUN` and slice 21 for `DOCUMENT`.
//!
//! **`SPAN_LEVEL` and `LEVEL` carry no claim, because nothing in this slice
//! reads them.** The level a span opens at is read by the emission, in
//! `lid-rs-macros`. The ramp level is read by nothing at all: `#[validates]`'s
//! expansion prints a finding and never fails the test for it, and neither that
//! expansion nor [`report`](crate::validate::report) names `LEVEL`, so the ramp
//! is `Warn` whatever the constant holds. A claim about either would be cited on
//! the constant itself — the one thing the paragraph above rules out — so the
//! ramp is documented in the LLD's decisions table and Deferred 8 rather than
//! asserted here. It is the one part of the slice's behaviour no claim of this
//! branch holds.
//!
//! **Each arm of check 24's three dispatches is a claim, and so is its one
//! conjunction.** Every branch of a dispatch is a decision.
//! [`wrong_outcome`](crate::validate::wrong_outcome) is one of the three, over
//! [`Pattern`](crate::claim::Pattern), so five claims name which rule reads the
//! trace for which pattern, and [`ASatisfiedRuleIsNoFinding`] holds the other
//! direction for all five at once — without it, a dispatch that always found
//! something would keep every one of them.
//! [`event_driven`](crate::validate::event_driven) and
//! [`unwanted`](crate::validate::unwanted) are the other two, each over whether
//! the claim carries an [`object`](crate::claim::ClaimMeta::object), and each
//! gets three claims: a pair over a claim that carries one, one per direction,
//! and a third over a claim that carries none, satisfied by a citing span that
//! returned. That third is positive only, because a dispatch that sent the
//! no-object arm to `closed_ok` or `closed_err` instead would keep a negative
//! there as well; the negative is
//! [`AnyReturnedIsNotSatisfiedWithoutACitingSpanThatReturned`], over
//! [`any_returned`](crate::validate::any_returned), the rule that arm reaches.
//! Six of the eight rules get two claims apiece, one per direction, because a
//! rule answering a constant keeps whichever direction its constant agrees with.
//! The other two, `closed_ok` and `closed_err`, get none of their own: each
//! answers exactly what its dispatch's pair over a claim with an object states,
//! and is cited by that pair. [`ubiquitous`](crate::validate::ubiquitous) gets
//! two over the conjunction of its three, which is what makes dropping one
//! conjunct falsifiable.
//!
//! **The `✓ promised` mark is claimed as the absence of a finding, which the LLD
//! left unsaid.** README's worked output puts the mark on one span's line and
//! says nothing about when it is earned; the renderer takes a
//! [`Trace`](crate::validate::Trace) and some claims and can therefore know
//! exactly one thing about a claim — whether
//! [`wrong_outcome`](crate::validate::wrong_outcome) found anything for it.
//! [`TheRenderedTreeMarksAKeptClaimAsPromised`] and
//! [`TheRenderedTreeLeavesAClaimWithAFindingUnmarked`] say so from both sides,
//! rather than leaving Phase 5 to assert a mark that no claim gives a meaning.
//! The `[flow]` marker and the `[redacted]` field are Deferred 6 and are claimed
//! nowhere: an absence that is true of the empty string is not an assertion.
//!
//! **What else has no claim here, and where it lives.** Nothing claims
//! `lid_rs::spawn`, the root-keyed global layer, or the `cargo lid-rs validate`
//! command — Deferred 1, 2 and 9, each in a crate or a runtime no phase of this
//! branch may reach. Check 25's rule, union and join are now claimed in
//! `cargo-lid-rs/src/runtime/spec.rs` (HLD row 24); its own gate-step integration
//! remains deferred (Deferred 3, narrowed). **Trace persistence itself is claimed
//! below** — [`PersistEmitsNothingWithoutACaptureDirectory`] through
//! [`ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero`] — closing Deferred 4;
//! only the reader that joins these files into check 25 stays outside this branch.
//! Nothing claims `[workspace.metadata.lid_rs.runtime]`, which no crate depended on
//! from here can read (Deferred 5). Nothing claims the policy attributes or a
//! recorded parameter *value*: a span records a parameter's noun, and `Traceable` has
//! a provided `record` method that would give it a value — additive, landed in the
//! vocab slice (`lid-rs/src/vocab/lld.md`) — but nothing calls it from a span yet
//! (Deferred 7). And nothing claims `lid_rs::__private::tracing`, which is a
//! re-export observed only by a path compiling.
//!
//! **The controlled language was held by hand.** `lid-rs/src/lib.rs` declares no
//! `pub mod validate;` yet — the document lands that line between this phase and
//! Phase 3 — so nothing compiles this file and check 13 does not run on it.
//! Every verb below is the base lexicon's (`be`, `carry`, `emit`, `name`), which is what
//! a published crate answers to whatever a project's file says; every claim is
//! one sentence with one `shall` and one terminator; every field name holding a
//! period is inside backticks, where no terminator and no clause-closing comma
//! is read; and every trigger names a Rust item by intra-doc link, placed first
//! in its clause so the link the derive records is the one intended. The items
//! Phase 3 has yet to create are linked by the paths the document's Shape table
//! gives. None of these claims is marked free.
//!
//! **No claim's name displaces the eighth `Spec` implementor.**
//! `lid-rs/tests/ui/fail/not_a_spec.stderr` pins rustc's alphabetically
//! truncated list, whose eighth entry is
//! [`ACrateRootClaimsSliceIsEmpty`](crate::trace::spec::ACrateRootClaimsSliceIsEmpty),
//! and every name below sorts after it. Slice 21 re-blessed that fixture with
//! `TRYBUILD=overwrite` when its claims did not; here the fixture is in no phase
//! row of this slice, so the re-bless would have been a hand commit, and naming
//! around it costs nothing.

use lid_rs::Spec;

// ---- `Capture`: which spans enter the tree -----------------------------------

/// When a span whose target is `lid` is opened under
/// [`Capture`](crate::validate::Capture), the [`Trace`](crate::validate::Trace)
/// it captured shall carry that span.
#[derive(Spec)]
pub struct ASpanAtTheLidTargetEntersTheTrace;

/// When a span whose target is not `lid` is opened under
/// [`Capture`](crate::validate::Capture), the [`Trace`](crate::validate::Trace)
/// it captured shall not carry that span.
#[derive(Spec)]
pub struct ASpanAtAnotherTargetIsNotCaptured;

/// When [`Capture`](crate::validate::Capture) is given a span opened inside
/// [`validate`](crate::validate), it shall not carry that span.
#[derive(Spec)]
pub struct ASpanOpenedInsideTheCaptureIsNotCaptured;

/// When [`Capture`](crate::validate::Capture) is asked its interest in a
/// callsite, it shall carry the `Interest::sometimes` interest rather than one
/// derived from its target filter.
#[derive(Spec)]
pub struct TheCapturesInterestInACallsiteIsSometimes;

// ---- `Capture`: what a recorded span holds -----------------------------------

/// When [`Capture`](crate::validate::Capture) records a span, the
/// [`Span`](crate::validate::Span) it records shall carry the name that span
/// was opened with.
#[derive(Spec)]
pub struct ARecordedSpanCarriesTheNameItWasOpenedWith;

/// When [`Capture`](crate::validate::Capture) records a span opened with
/// fields, the [`Span`](crate::validate::Span) it records shall carry those
/// fields.
#[derive(Spec)]
pub struct ARecordedSpanCarriesTheFieldsItWasOpenedWith;

/// When [`Capture`](crate::validate::Capture) records a span whose
/// `lid.claims` field names several claims separated by `\x1f`, the
/// [`Span`](crate::validate::Span) it records shall carry each of those claims.
#[derive(Spec)]
pub struct TheClaimsFieldIsSplitAtTheUnitSeparator;

/// When [`Capture`](crate::validate::Capture) is given a field recorded after a
/// span was opened, the [`Span`](crate::validate::Span) it records for that
/// span shall carry that field.
#[derive(Spec)]
pub struct AFieldRecordedAfterCreationReachesItsSpan;

/// When [`Capture`](crate::validate::Capture) records a span carrying a
/// `lid.outcome` field, the [`Span`](crate::validate::Span) it records shall
/// carry that field as its
/// [`outcome`](crate::validate::Span::outcome).
#[derive(Spec)]
pub struct TheOutcomeFieldIsCarriedAsTheSpansOutcome;

/// When [`Capture`](crate::validate::Capture) records a span, the
/// [`Span`](crate::validate::Span) it records shall carry the file and line
/// its metadata named.
#[derive(Spec)]
pub struct ARecordedSpanCarriesTheFileAndLineItWasOpenedWith;

/// When [`Capture`](crate::validate::Capture) records a span opened from
/// metadata carrying no file or line, the [`Span`](crate::validate::Span)
/// it records shall carry an empty file and line `0`.
#[derive(Spec)]
pub struct ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero;

// ---- `Capture`: the enter-stack that gives every span its parent -------------

/// When [`Capture`](crate::validate::Capture) records a span opened while
/// another span is entered, the parent of the
/// [`Span`](crate::validate::Span) it records shall be that entered span.
#[derive(Spec)]
pub struct ARecordedSpansParentIsTheSpanThatWasEntered;

/// When [`Capture`](crate::validate::Capture) records a span opened while it
/// has entered no span, the [`Span`](crate::validate::Span) it records shall
/// not name a parent.
#[derive(Spec)]
pub struct ASpanOpenedWithNoSpanEnteredHasNoParent;

/// When [`Capture`](crate::validate::Capture) records a span opened after an
/// entered span was exited, the parent of the
/// [`Span`](crate::validate::Span) it records shall be the span entered before
/// that one.
#[derive(Spec)]
pub struct ASpanOpenedAfterAnExitTakesTheEnclosingParent;

// ---- `Returned`: the guard that says the body returned -----------------------

/// When a [`Returned`](crate::validate::Returned) guard is dropped while its
/// thread is not panicking, the [`Span`](crate::validate::Span) recorded for
/// the span it guards shall carry an
/// [`outcome`](crate::validate::Span::outcome).
#[derive(Spec)]
pub struct TheReturnedGuardRecordsAnOutcomeWhenItsBodyReturns;

/// When a [`Returned`](crate::validate::Returned) guard is dropped while its
/// thread is panicking, the [`Span`](crate::validate::Span) recorded for the
/// span it guards shall not carry an
/// [`outcome`](crate::validate::Span::outcome).
#[derive(Spec)]
pub struct TheReturnedGuardRecordsNoOutcomeWhileItsBodyUnwinds;

// ---- `captured`: the seam between the emission and the checks ----------------

/// When [`captured`](fn@crate::validate::captured) is given a closure that
/// opens a span at the `lid` target, the [`Trace`](crate::validate::Trace) it
/// answers with shall carry that span.
#[derive(Spec)]
pub struct TheCapturedTraceCarriesTheSpansOpenedInTheClosure;

/// When [`captured`](fn@crate::validate::captured) is given a closure after
/// an earlier closure opened a span, the [`Trace`](crate::validate::Trace)
/// it answers with shall not carry that earlier span.
#[derive(Spec)]
pub struct TheCapturedTraceCarriesNoEarlierRunsSpans;

/// When [`captured`](fn@crate::validate::captured) is given a closure opening
/// several spans, the [`Trace`](crate::validate::Trace) it answers with shall
/// carry them in the order they were opened.
#[derive(Spec)]
pub struct TheCapturedTraceIsInTheOrderItsSpansWereOpened;

// ---- Check 23: the claim no span cites ---------------------------------------

/// When [`unreached`](fn@crate::validate::unreached) is given a
/// [`Trace`](crate::validate::Trace) in which no span cites the claim it was
/// given, it shall carry a finding.
#[derive(Spec)]
pub struct NoSpanCitingTheClaimIsAFinding;

/// When [`unreached`](fn@crate::validate::unreached) is given a
/// [`Trace`](crate::validate::Trace) in which a span cites the claim it was
/// given, it shall not carry a finding.
#[derive(Spec)]
pub struct ASpanCitingTheClaimIsNoFinding;

// ---- Check 24: the dispatch over the claim's pattern -------------------------

/// When [`wrong_outcome`](fn@crate::validate::wrong_outcome) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) carrying
/// [`Pattern::EventDriven`](crate::claim::Pattern::EventDriven) and a
/// [`Trace`](crate::validate::Trace) that
/// [`event_driven`](fn@crate::validate::event_driven) is not satisfied by,
/// it shall carry a finding.
#[derive(Spec)]
pub struct TheEventDrivenRuleDecidesAnEventDrivenClaim;

/// When [`wrong_outcome`](fn@crate::validate::wrong_outcome) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) carrying
/// [`Pattern::Unwanted`](crate::claim::Pattern::Unwanted) and a
/// [`Trace`](crate::validate::Trace) that
/// [`unwanted`](fn@crate::validate::unwanted) is not satisfied by, it shall
/// carry a finding.
#[derive(Spec)]
pub struct TheUnwantedRuleDecidesAnUnwantedClaim;

/// When [`wrong_outcome`](fn@crate::validate::wrong_outcome) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) carrying
/// [`Pattern::Optional`](crate::claim::Pattern::Optional) and a
/// [`Trace`](crate::validate::Trace) that
/// [`optional`](fn@crate::validate::optional) is not satisfied by, it shall
/// carry a finding.
#[derive(Spec)]
pub struct TheOptionalRuleDecidesAnOptionalClaim;

/// When [`wrong_outcome`](fn@crate::validate::wrong_outcome) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) carrying
/// [`Pattern::StateDriven`](crate::claim::Pattern::StateDriven) and a
/// [`Trace`](crate::validate::Trace) that
/// [`state_driven`](fn@crate::validate::state_driven) is not satisfied by,
/// it shall carry a finding.
#[derive(Spec)]
pub struct TheStateDrivenRuleDecidesAStateDrivenClaim;

/// When [`wrong_outcome`](fn@crate::validate::wrong_outcome) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) carrying
/// [`Pattern::Ubiquitous`](crate::claim::Pattern::Ubiquitous) and a
/// [`Trace`](crate::validate::Trace) that
/// [`ubiquitous`](fn@crate::validate::ubiquitous) is not satisfied by, it
/// shall carry a finding.
#[derive(Spec)]
pub struct TheUbiquitousRuleDecidesAUbiquitousClaim;

/// When [`wrong_outcome`](fn@crate::validate::wrong_outcome) is given a
/// [`Trace`](crate::validate::Trace) that the rule of its
/// [`SpecMeta`](crate::registry::SpecMeta)'s
/// [`pattern`](crate::claim::ClaimMeta::pattern) is satisfied by, it shall not
/// carry a finding.
#[derive(Spec)]
pub struct ASatisfiedRuleIsNoFinding;

// ---- Check 24's event-driven rule --------------------------------------------

/// When [`event_driven`](fn@crate::validate::event_driven) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim closed
/// `Ok` naming the last segment of the claim's
/// [`object`](crate::claim::ClaimMeta::object), it shall be satisfied.
#[derive(Spec)]
pub struct TheEventDrivenRuleIsSatisfiedByAnOkOutcome;

/// When [`event_driven`](fn@crate::validate::event_driven) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) whose claim carries an object, and
/// a [`Trace`](crate::validate::Trace) in which no span citing the claim
/// closed `Ok` of that object, it shall not be satisfied.
#[derive(Spec)]
pub struct TheEventDrivenRuleIsNotSatisfiedWithoutAnOkOutcome;

/// When [`event_driven`](fn@crate::validate::event_driven) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) whose claim carries no object, and
/// a [`Trace`](crate::validate::Trace) in which a span citing the claim
/// recorded an outcome, it shall be satisfied.
#[derive(Spec)]
pub struct TheEventDrivenRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan;

// ---- Check 24's unwanted rule ------------------------------------------------

/// When [`unwanted`](fn@crate::validate::unwanted) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim closed
/// `Err` naming the last segment of the claim's
/// [`object`](crate::claim::ClaimMeta::object), it shall be satisfied.
#[derive(Spec)]
pub struct TheUnwantedRuleIsSatisfiedByAnErrOutcome;

/// When [`unwanted`](fn@crate::validate::unwanted) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) whose claim carries an object, and
/// a [`Trace`](crate::validate::Trace) in which no span citing the claim
/// closed `Err` of that object, it shall not be satisfied.
#[derive(Spec)]
pub struct TheUnwantedRuleIsNotSatisfiedWithoutAnErrOutcome;

/// When [`unwanted`](fn@crate::validate::unwanted) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) whose claim carries no object, and
/// a [`Trace`](crate::validate::Trace) in which a span citing the claim
/// recorded an outcome, it shall be satisfied.
#[derive(Spec)]
pub struct TheUnwantedRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan;

// ---- Check 24's no-object rule, shared by the two above ----------------------

/// When [`any_returned`](fn@crate::validate::any_returned) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim
/// recorded an outcome, it shall be satisfied.
#[derive(Spec)]
pub struct AnyReturnedIsSatisfiedByACitingSpanThatReturned;

/// When [`any_returned`](fn@crate::validate::any_returned) is given a
/// [`Trace`](crate::validate::Trace) in which no span citing the claim
/// recorded an outcome, it shall not be satisfied.
#[derive(Spec)]
pub struct AnyReturnedIsNotSatisfiedWithoutACitingSpanThatReturned;

// ---- Check 24's optional rule ------------------------------------------------

/// When [`optional`](fn@crate::validate::optional) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim carries a
/// `lid.feature` field equal to the claim's
/// [`object`](crate::claim::ClaimMeta::object), it shall be satisfied.
#[derive(Spec)]
pub struct TheOptionalRuleIsSatisfiedByASpanCarryingTheFeature;

/// When [`optional`](fn@crate::validate::optional) is given a
/// [`Trace`](crate::validate::Trace) in which no span citing the claim carries
/// a `lid.feature` field equal to the claim's
/// [`object`](crate::claim::ClaimMeta::object), it shall not be satisfied.
#[derive(Spec)]
pub struct TheOptionalRuleIsNotSatisfiedWithoutThatFeature;

// ---- Check 24's state-driven rule --------------------------------------------

/// When [`state_driven`](fn@crate::validate::state_driven) is given a
/// [`Trace`](crate::validate::Trace) in which the spans citing the claim carry
/// two distinct `lid.state` values, it shall be satisfied.
#[derive(Spec)]
pub struct TheStateDrivenRuleIsSatisfiedByTwoDistinctStates;

/// When [`state_driven`](fn@crate::validate::state_driven) is given a
/// [`Trace`](crate::validate::Trace) in which the spans citing the claim carry
/// fewer than two distinct `lid.state` values, it shall not be satisfied.
#[derive(Spec)]
pub struct TheStateDrivenRuleIsNotSatisfiedByOneState;

// ---- Check 24's ubiquitous rule, and the three it conjoins -------------------

/// When [`ubiquitous`](fn@crate::validate::ubiquitous) is given a
/// [`Trace`](crate::validate::Trace) that
/// [`enough_spans`](fn@crate::validate::enough_spans) and
/// [`distinct_inputs`](fn@crate::validate::distinct_inputs) and
/// [`no_panics`](fn@crate::validate::no_panics) are satisfied by, it shall
/// be satisfied.
#[derive(Spec)]
pub struct TheUbiquitousRuleIsSatisfiedByItsThreeRulesTogether;

/// When [`ubiquitous`](fn@crate::validate::ubiquitous) is given a
/// [`Trace`](crate::validate::Trace) that one of
/// [`enough_spans`](fn@crate::validate::enough_spans) and
/// [`distinct_inputs`](fn@crate::validate::distinct_inputs) and
/// [`no_panics`](fn@crate::validate::no_panics) is not satisfied by, it shall
/// not be satisfied.
#[derive(Spec)]
pub struct TheUbiquitousRuleIsNotSatisfiedWhenOneOfItsRulesIsNot;

/// When [`enough_spans`](fn@crate::validate::enough_spans) is given a
/// [`Trace`](crate::validate::Trace) holding at least as many spans citing the
/// claim as the minimum it is given, it shall be satisfied.
#[derive(Spec)]
pub struct TheEnoughSpansRuleIsSatisfiedByMinInputsCitingSpans;

/// When [`enough_spans`](fn@crate::validate::enough_spans) is given a
/// [`Trace`](crate::validate::Trace) holding fewer spans citing the claim than
/// the minimum it is given, it shall not be satisfied.
#[derive(Spec)]
pub struct TheEnoughSpansRuleIsNotSatisfiedByFewerCitingSpans;

/// When [`distinct_inputs`](fn@crate::validate::distinct_inputs) is given a
/// [`Trace`](crate::validate::Trace) in which the spans citing the claim carry
/// differing `lid.param` fields, it shall be satisfied.
#[derive(Spec)]
pub struct TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters;

/// The name [`TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters`]
/// carried while the wire contract's field was `lid.noun.<n>`, a parameter's
/// noun name rather than its recorded value. The alias registers no claim, so
/// the graph sees only the claim it points at; every citation of this name
/// warns with its replacement.
#[deprecated = "replaced by TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters"]
pub type TheDistinctInputsRuleIsSatisfiedByDifferingNouns =
    TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters;

/// When [`distinct_inputs`](fn@crate::validate::distinct_inputs) is given a
/// [`Trace`](crate::validate::Trace) in which two spans citing the claim carry
/// the same `lid.param` fields, it shall not be satisfied.
#[derive(Spec)]
pub struct TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters;

/// The name [`TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters`]
/// carried while the wire contract's field was `lid.noun.<n>`. Same reason as
/// its sibling alias above.
#[deprecated = "replaced by TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters"]
pub type TheDistinctInputsRuleIsNotSatisfiedByRepeatedNouns =
    TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters;

/// When [`no_panics`](fn@crate::validate::no_panics) is given a
/// [`Trace`](crate::validate::Trace) in which every span citing the claim
/// recorded a `lid.outcome`, it shall be satisfied.
#[derive(Spec)]
pub struct TheNoPanicsRuleIsSatisfiedByAnOutcomeOnEveryCitingSpan;

/// When [`no_panics`](fn@crate::validate::no_panics) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim recorded
/// no `lid.outcome`, it shall not be satisfied.
#[derive(Spec)]
pub struct TheNoPanicsRuleIsNotSatisfiedByASpanThatRecordedNoOutcome;

// ---- `min_inputs_from`: the minimum the count rule is given ------------------

/// When [`min_inputs_from`](fn@crate::validate::min_inputs_from) is given
/// `None`, the number it answers with shall be
/// [`MIN_INPUTS`](crate::validate::MIN_INPUTS).
#[derive(Spec)]
pub struct MinInputsFromDefaultsWhenUnset;

/// When [`min_inputs_from`](fn@crate::validate::min_inputs_from) is given
/// a non-negative decimal integer, the number it answers with shall be
/// that integer.
#[derive(Spec)]
pub struct MinInputsFromParsesADecimalValue;

/// When [`min_inputs_from`](fn@crate::validate::min_inputs_from) is given a
/// value that is not a non-negative decimal integer, it shall fail naming
/// `LID_RS_MIN_INPUTS` beside the value as written.
#[derive(Spec)]
pub struct MinInputsFromPanicsOnAMalformedValue;

// ---- `render`: the tree as this slice can print it ----------------------------

/// When [`render`](fn@crate::validate::render) is given a
/// [`Trace`](crate::validate::Trace), the tree it answers with shall name every
/// span that trace carries.
#[derive(Spec)]
pub struct TheRenderedTreeNamesEverySpanOfTheTrace;

/// When [`render`](fn@crate::validate::render) is given a
/// [`Trace`](crate::validate::Trace) holding a span with a parent, the line it
/// carries for that span shall be indented below the parent's line by a
/// box-drawing branch.
#[derive(Spec)]
pub struct TheRenderedTreeSetsAChildSpanBelowItsParent;

/// When [`render`](fn@crate::validate::render) is given a
/// [`Trace`](crate::validate::Trace) holding a span citing a claim, the line it
/// carries for that span shall name that claim.
#[derive(Spec)]
pub struct TheRenderedTreeNamesTheClaimBesideTheSpanThatCitesIt;

/// When [`render`](fn@crate::validate::render) is given a
/// [`Trace`](crate::validate::Trace) holding a span that recorded an outcome,
/// the line it carries for that span shall name that outcome.
#[derive(Spec)]
pub struct TheRenderedTreeNamesEachSpansRecordedOutcome;

/// When [`render`](fn@crate::validate::render) is given a
/// [`Trace`](crate::validate::Trace) holding a span that recorded a
/// parameter, the line it carries for that span shall name that parameter
/// and the value [`Traceable::record`](crate::vocab::Traceable::record)
/// wrote for it.
#[derive(Spec)]
pub struct TheRenderedTreeNamesEachSpansRecordedParameters;

/// When [`render`](fn@crate::validate::render) is given a
/// [`Trace`](crate::validate::Trace) and a claim
/// [`wrong_outcome`](fn@crate::validate::wrong_outcome) carries no finding
/// for, the line it carries for the span citing that claim shall name that
/// claim as promised.
#[derive(Spec)]
pub struct TheRenderedTreeMarksAKeptClaimAsPromised;

/// When [`render`](fn@crate::validate::render) is given a
/// [`Trace`](crate::validate::Trace) and a claim
/// [`wrong_outcome`](fn@crate::validate::wrong_outcome) carries a finding for,
/// the line it carries for the span citing that claim shall not name that claim
/// as promised.
#[derive(Spec)]
pub struct TheRenderedTreeLeavesAClaimWithAFindingUnmarked;

// ---- `report`: what a validator prints ---------------------------------------

/// When [`report`](fn@crate::validate::report) is given a
/// [`Trace`](crate::validate::Trace) and a claim
/// [`unreached`](fn@crate::validate::unreached) carries a finding for, it
/// shall name that claim as unreached.
#[derive(Spec)]
pub struct TheReportNamesAnUnreachedClaim;

/// When [`report`](fn@crate::validate::report) is given a
/// [`Trace`](crate::validate::Trace) and a claim
/// [`wrong_outcome`](fn@crate::validate::wrong_outcome) carries a finding for,
/// it shall name that claim as a wrong outcome.
#[derive(Spec)]
pub struct TheReportNamesAClaimWithAWrongOutcome;

/// When [`report`](fn@crate::validate::report) is given a
/// [`Trace`](crate::validate::Trace) and a claim that neither
/// [`unreached`](fn@crate::validate::unreached) nor
/// [`wrong_outcome`](fn@crate::validate::wrong_outcome) carries a finding for,
/// it shall be empty.
#[derive(Spec)]
pub struct TheReportOfAClaimWithNoFindingIsEmpty;

/// When [`report`](fn@crate::validate::report) carries a finding, it shall
/// carry the [`Trace`](crate::validate::Trace) as
/// [`render`](fn@crate::validate::render) draws it.
#[derive(Spec)]
pub struct TheReportCarriesTheRenderedTree;

/// When [`report`](fn@crate::validate::report) is given a claim
/// that `SPECS` does not register, it shall be
/// empty.
#[derive(Spec)]
pub struct TheReportOfAnUnregisteredClaimIsEmpty;

// ---- `persist`: whether a validator's trace is written ----------------------

/// When [`persist`](fn@crate::validate::persist) is given no capture
/// directory, it shall not emit a file.
#[derive(Spec)]
pub struct PersistEmitsNothingWithoutACaptureDirectory;

/// When [`persist`](fn@crate::validate::persist) is given no crate name, it
/// shall not emit a file.
#[derive(Spec)]
pub struct PersistEmitsNothingWithoutACrateName;

/// When [`persist`](fn@crate::validate::persist) is given no validator name,
/// it shall not emit a file.
#[derive(Spec)]
pub struct PersistEmitsNothingWithoutAValidatorName;

/// When [`persist`](fn@crate::validate::persist) is given a capture
/// directory and a crate name and a validator name, it shall emit a file
/// under that directory, named for the crate name with `-` mapped to `_`,
/// then `::`, then the validator name, suffixed `.json`.
#[derive(Spec)]
pub struct PersistEmitsAFileNamedForTheCrateAndValidator;

// ---- `persist`: what the emitted file holds ---------------------------------

/// When [`persist`](fn@crate::validate::persist) emits a file, it shall
/// name the crate with `-` mapped to `_`, then `::`, then the validator, in
/// its own `validator` field.
#[derive(Spec)]
pub struct TheEmittedFileNamesTheValidator;

/// When [`persist`](fn@crate::validate::persist) is given claims to write,
/// the file it emits shall carry each in its own `claims` array.
#[derive(Spec)]
pub struct TheEmittedFileCarriesEveryCitedClaim;

/// When [`persist`](fn@crate::validate::persist) is given findings to
/// write, the file it emits shall carry them in its own `findings` field.
#[derive(Spec)]
pub struct TheEmittedFileCarriesTheFindings;

/// When [`persist`](fn@crate::validate::persist) is given a
/// [`Trace`](crate::validate::Trace), the file it emits shall carry one
/// entry in its own `spans` array per span, in the trace's own creation
/// order.
#[derive(Spec)]
pub struct TheEmittedFileCarriesOneEntryPerSpan;

// ---- `persist`: a span entry's index and its parent's -----------------------

/// When [`persist`](fn@crate::validate::persist) emits a span with a
/// parent, that span's entry shall name its own index and its parent's
/// index.
#[derive(Spec)]
pub struct AnEmittedSpanNamesItsOwnIndexAndItsParent;

/// When [`persist`](fn@crate::validate::persist) emits a span with no
/// parent, the parent its entry carries shall be `null`.
#[derive(Spec)]
pub struct ARootSpansEmittedEntryLeavesTheParentNull;

// ---- `persist`: a span entry's recorded payload -----------------------------

/// When [`persist`](fn@crate::validate::persist) emits a span, that span's
/// entry shall carry its name, its file, its line, the claims it cites and
/// its outcome, `null` for a span that unwound.
#[derive(Spec)]
pub struct AnEmittedSpanCarriesItsNameFileLineClaimsAndOutcome;

/// When [`persist`](fn@crate::validate::persist) emits a span recorded
/// with two or more fields, that span's entry shall carry them joined at
/// [`SEPARATOR`](crate::validate::SEPARATOR).
#[derive(Spec)]
pub struct AnEmittedSpanCarriesItsFieldsJoinedAtTheSeparator;

// ---- `persist`: the escape every text value passes through ------------------

/// When [`persist`](fn@crate::validate::persist) is given a field value
/// with no character needing an escape, the file it emits shall carry that
/// value unchanged.
#[derive(Spec)]
pub struct AnEmittedFieldWithNoSpecialCharacterIsUnchanged;

/// When [`persist`](fn@crate::validate::persist) is given a field value
/// with a character needing an escape, the file it emits shall carry it
/// escaped: a quote or a backslash as its own two-character escape, any
/// other such character as `\u00XX`.
#[derive(Spec)]
pub struct AnEmittedFieldEscapesASpecialCharacter;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names neither `impl` nor `!`, whose return type is
/// `Result<T, E>`, and whose body returns `Ok`, the `tracing::Span` it
/// opens shall carry `lid.outcome` naming `T`'s last segment when `T`'s
/// type name is a path, or `T`'s whole type name otherwise.
#[derive(Spec)]
pub struct AnOkReturnCarriesTheReturnedTypesLastSegment;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names neither `impl` nor `!`, whose return type is
/// `Result<T, E>`, and whose body returns `Err` of a value whose type is
/// known at the fn to implement `Outcome`, the `tracing::Span` it opens
/// shall carry `lid.outcome` naming the variant the value is.
#[derive(Spec)]
pub struct AnErrWithAnOutcomeImplementationCarriesItsVariant;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names neither `impl` nor `!`, whose return type is
/// `Result<T, E>`, and whose body returns `Err` of a value whose type is
/// not known at the fn to implement `Outcome`, the `tracing::Span` it
/// opens shall carry `lid.outcome` naming the sentinel `?`.
#[derive(Spec)]
pub struct AnUnprovenErrCarriesTheSentinel;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names neither `impl` nor `!`, and whose return type
/// is not `Result<T, E>`, the `tracing::Span` it opens shall carry
/// `lid.outcome` naming `()`.
#[derive(Spec)]
pub struct AReturnTypeThatIsNotAResultCarriesUnit;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names `impl` or `!`, the `tracing::Span` it opens
/// shall carry `lid.outcome` naming `()`, unchanged from before this
/// change.
#[derive(Spec)]
pub struct AnUnrecordableReturnTypeKeepsTodaysUnitOutcome;
