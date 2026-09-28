//! Claims for the `lid-rs-macros` slice. Derived from
//! `lid-rs-macros/src/lld.md`.
//!
//! The implementing code lives in `lid-rs-macros`, a proc-macro crate that links
//! into no target binary and therefore cannot carry citations itself; its
//! implementation edges are hand-authored at the re-export site in `lid-rs`'s
//! crate root (the standing exception for proc-macro crates).
//!
//! The eight claims after the six earlier ones are the async refusal, its
//! async-`#[implements]` counterpart, the return-type ascription, the
//! runtime instrumentation claim, its outcome pair, and the shape pins
//! (`lid-rs-macros/src/lld.md`,
//! "Citing an `async fn` is refused", "Amendment 2026-09-25 (async)" and
//! "The shape pins"). `AsyncCitationsFailToCompile` and
//! `AsyncImplementsCitationsCompile`
//! are two claims and not one because the refusal is no longer one
//! unconditional act shared by both verbs: a validator that showed
//! `#[implements]` compiling would satisfy the second and say nothing about
//! the first, and one that showed `#[validates]` refused would satisfy the
//! first and say nothing about the second. `AsyncReturnValuesCoerceToTheDeclaredType`
//! is a third claim beside those two, not a restatement of either: a
//! citation that merely compiled could still lose a coercion the fake
//! return edge exists to protect. `AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped`
//! is a fourth claim, not a restatement of any of the three, because a
//! citation that compiled and coerced correctly could still mis-instrument
//! its span — entered too early, held too long.
//! `AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns` and
//! `AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics` are a fifth
//! and sixth claim, split one response per claim rather than one claim
//! covering both: a citation that compiled, coerced and instrumented
//! correctly could still place the outcome guard wrong relative to the
//! polled future, which neither of `validate`'s own two claims about
//! `Returned::drop` in general would catch. The pins are two claims because
//! their two behaviours fail
//! separately: an expansion that dropped an attribute of the pinned item
//! would falsify [`PinsExpandToTheirItemUnchanged`] while every
//! argument was still refused, and one that accepted and ignored an
//! argument would falsify [`PinsRefuseArguments`] while every item
//! still came through unchanged.
//!
//! None of the six earlier claims is falsified by either change, so none is
//! renamed. [`MalformedCitationsFailToCompile`] enumerates a closed list of
//! five malformations, each of which still fails; the async fn, its
//! coercion, and the pin argument are refusals and guarantees with their own
//! claims, not further cases of that one. The edge-registration claims
//! describe what a compiled program's registry holds: a
//! `#[validates]`-cited `async fn` still compiles into no program, and an
//! `#[implements]`-cited one now compiles into one whose registry holds its
//! edge exactly as a sync citation's does.
//!
//! Each trigger links the attribute as `lid-rs` re-exports it —
//! [`implements`](crate::implements), [`validates`](crate::validates),
//! [`flow`](crate::flow), [`leaf`](crate::leaf) — because the items that
//! keep the claims, `refuse_async`, `async_span_around`, `fake_return_edge`,
//! `unascribable`, `passthrough_pin`, `refuse_mark_under_validates`,
//! `refuse_receiver_mark`, `refuse_non_identifier_pattern`, `unknown_mark`,
//! `mark_registration` and `stale_check_block` in `lid_rs_macros::expand`,
//! are private to a crate this one cannot link into by intra-doc link. The
//! hand edges in `lid-rs/src/lib.rs` name that module as the implementer, as
//! the document's "What Phase 3 writes in the companion" spells them. All
//! twenty-five claims above are now written in the controlled language
//! and carry no `#[lid(free)]` mark: the nineteen claims above
//! (`AsyncCitationsFailToCompile` through
//! `AMarkOnAReceiverFailsToCompile`)
//! were written that way from the start, and the six earlier ones were
//! reworded by burn-down 3.5c (`lid-rs-macros/src/lld.md`, "Burn-down 3.5c:
//! the six free claims join the controlled language") — the last free
//! marks `lid-rs` carried.
//!
//! The ten claims after the fifteen above are the mark vocabulary
//! (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark vocabulary)").
//! `AMarkedParameterCompilesUnderNoWarnings` and
//! `AMarkedFnCompilesUnderNoWarnings` are two claims, not one, since a
//! validator proving one carries no mark of the other kind. The
//! registration claim splits the same way, into
//! `AnUntracedMarkRegistersItsItemAndParameter` and
//! `AnUntypedErrorMarkRegistersItsItemAlone`: a fn-level and a
//! parameter-level registration assert a different `Mark` shape (`param`
//! present or the empty string), and a validator proving one says nothing
//! about the other. `AStaleMarkOnATraceableParameterFailsToCompile`,
//! `AMarkWordItsPositionDoesNotAcceptFailsToCompile`,
//! `AMarkOnANonIdentifierParameterFailsToCompile`,
//! `AnArgumentPositionImplTraitParameterSkipsTheStaleProbe`,
//! `AMarkOnAValidatesCitationFailsToCompile` and
//! `AMarkOnAReceiverFailsToCompile` are six further, separately validated
//! decisions this vocabulary makes: none folds into another's own sentence
//! without either narrowing that claim's trigger past what it already
//! covers or widening it past one decision.

use lid_rs::Spec;

/// When a unit struct derives [`Spec`](derive@crate::Spec), its `NAME`
/// shall be the definition-site module path joined with the struct
/// identifier.
#[derive(Spec)]
pub struct DerivedSpecsCarryTheirDefinitionPath;

/// When a unit struct derives [`Spec`](derive@crate::Spec),
/// [`SPECS`](crate::SPECS) shall carry a `SpecMeta` registration for it.
#[derive(Spec)]
pub struct DerivedSpecsRegisterIntoSpecs;

/// When an item carries [`implements`](macro@crate::implements),
/// [`IMPLEMENTATIONS`](crate::IMPLEMENTATIONS) shall carry one edge per
/// cited spec, keyed by the cited spec's `NAME` and naming the citing item.
#[derive(Spec)]
pub struct ImplementsCitationsRegisterEdges;

/// When a test fn carries [`validates`](macro@crate::validates),
/// [`VALIDATIONS`](crate::VALIDATIONS) shall carry one edge per cited
/// spec, keyed by the cited spec's `NAME` and naming the citing test.
#[derive(Spec)]
pub struct ValidatesCitationsRegisterEdges;

/// When [`implements_module`](macro@crate::implements_module) is invoked
/// inside a module, the registered edge's item shall be the enclosing
/// module path.
#[derive(Spec)]
pub struct ModuleCitationsTraceByContainment;

/// When one of [`Spec`](derive@crate::Spec),
/// [`implements`](macro@crate::implements), or
/// [`validates`](macro@crate::validates) receives malformed input — an
/// unresolvable path, a type that does not implement `Spec`, an empty citation
/// list, a generic path, or a derive target that is not a unit struct —
/// compilation shall fail.
#[derive(Spec)]
pub struct MalformedCitationsFailToCompile;

// ---- Citing an `async fn` is refused -----------------------------------------

/// When [`validates`](macro@crate::validates) is written on an `async fn`,
/// compilation shall fail with one diagnostic spanned on the `async`
/// keyword.
#[derive(Spec)]
pub struct AsyncCitationsFailToCompile;

// ---- The shape pins ----------------------------------------------------------

/// When [`flow`](macro@crate::flow) or [`leaf`](macro@crate::leaf) with no
/// arguments is written on a fn, the expansion shall be that fn's tokens
/// unchanged.
#[derive(Spec)]
pub struct PinsExpandToTheirItemUnchanged;

/// When [`flow`](macro@crate::flow) or [`leaf`](macro@crate::leaf) is given a
/// non-empty argument list, compilation shall fail with one diagnostic
/// spanned on those arguments.
#[derive(Spec)]
pub struct PinsRefuseArguments;

// ---- Amendment 2026-09-25 (async) -------------------------------------------

/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// that compiles without it and returns no coerced value under a written
/// return type naming `impl` or containing `!`, compilation shall not fail.
#[derive(Spec)]
pub struct AsyncImplementsCitationsCompile;

/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// whose written return type names no `impl` and contains no `!` anywhere,
/// each value its body returns shall be coerced to that type as it would be
/// without the attribute.
#[derive(Spec)]
pub struct AsyncReturnValuesCoerceToTheDeclaredType;

/// When [`implements`](macro@crate::implements) is written on an `async fn`,
/// the `tracing::Span` it opens shall be entered only while that fn's
/// future is polled or dropped.
#[derive(Spec)]
pub struct AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped;

/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// whose future returns, the `tracing::Span` it opened shall carry an
/// outcome.
#[derive(Spec)]
pub struct AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns;

/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// whose future panics during a poll, the `tracing::Span` it opened shall
/// not carry an outcome.
#[derive(Spec)]
pub struct AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics;

// ---- Doc-line spans -----------------------------------------------------

/// When [`implements`](macro@crate::implements) or
/// [`validates`](macro@crate::validates) appends its doc line to an item, an
/// unresolvable intra-doc link already present in that item's own doc
/// comment shall be reported by rustdoc's broken-link check.
#[derive(Spec)]
pub struct AppendedDocLinesStayCheckedForBrokenLinks;

// ---- Amendment 2026-09-26 (mark vocabulary) ----

/// When [`implements`](macro@crate::implements) is written under warnings
/// denied on a fn whose only mark is `#[lid(untraced)]` on a non-receiver
/// parameter bound to one identifier of a type that is not `Traceable`,
/// compilation shall not fail.
#[derive(Spec)]
pub struct AMarkedParameterCompilesUnderNoWarnings;

/// When [`implements`](macro@crate::implements) is written under warnings
/// denied on a fn whose only mark is `#[lid(untyped_error)]` below it,
/// compilation shall not fail.
#[derive(Spec)]
pub struct AMarkedFnCompilesUnderNoWarnings;

/// When [`implements`](macro@crate::implements) consumes a parameter's
/// `#[lid(untraced)]`, [`MARKS`](crate::MARKS) shall carry one `Untraced`
/// `Mark` naming the citing item and the parameter.
#[derive(Spec)]
pub struct AnUntracedMarkRegistersItsItemAndParameter;

/// When [`implements`](macro@crate::implements) consumes a fn's
/// `#[lid(untyped_error)]`, [`MARKS`](crate::MARKS) shall carry one
/// `UntypedError` `Mark` naming the citing item alone.
#[derive(Spec)]
pub struct AnUntypedErrorMarkRegistersItsItemAlone;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// parameter carries `#[lid(untraced)]` on a type whose tokens hold
/// neither `impl` nor `!` and that is `Traceable`, compilation shall fail
/// naming `RemoveTheUntracedMarkThisParameterIsTraceable`.
#[derive(Spec)]
pub struct AStaleMarkOnATraceableParameterFailsToCompile;

/// When [`implements`](macro@crate::implements) is given a `#[lid(...)]`
/// mark on a fn or a non-receiver parameter whose one word is not the word
/// its position accepts, compilation shall fail with one diagnostic
/// spanned on that mark, naming `takes only`.
#[derive(Spec)]
pub struct AMarkWordItsPositionDoesNotAcceptFailsToCompile;

/// When [`implements`](macro@crate::implements) is given `#[lid(untraced)]`
/// on a parameter whose pattern is not an identifier pattern without a
/// subpattern, compilation shall fail with one diagnostic spanned on that
/// pattern, naming `plain parameter identifier`.
#[derive(Spec)]
pub struct AMarkOnANonIdentifierParameterFailsToCompile;

/// When [`implements`](macro@crate::implements) consumes `#[lid(untraced)]`
/// on a parameter whose type is argument-position `impl Trait`, the
/// stale-mark probe shall not run.
#[derive(Spec)]
pub struct AnArgumentPositionImplTraitParameterSkipsTheStaleProbe;

/// When [`validates`](macro@crate::validates) is given `#[lid(...)]` on a
/// fn or a parameter, compilation shall fail with one diagnostic spanned on
/// that mark, naming `traced boundary`.
#[derive(Spec)]
pub struct AMarkOnAValidatesCitationFailsToCompile;

/// When [`implements`](macro@crate::implements) is given `#[lid(...)]` on a
/// receiver, compilation shall fail with one diagnostic spanned on that
/// mark, naming `cannot mark`.
#[derive(Spec)]
pub struct AMarkOnAReceiverFailsToCompile;

// ---- Amendment 2026-09-27 (the parameter bound) --------------------------

/// When [`implements`](macro@crate::implements) is written on a fn, sync or
/// async, the `tracing::Span` it opens shall carry a `lid.param.<name>`
/// field, left `Empty`, for every parameter that is neither a receiver, nor
/// marked `#[lid(untraced)]`, nor a closure or fn-value type.
#[derive(Spec)]
pub struct ARecordableParametersFieldIsCarriedOnTheSpan;

/// When [`implements`](macro@crate::implements) is written on a method, its
/// receiver shall carry no `lid.param` field.
#[derive(Spec)]
pub struct AReceiverIsNeverRecorded;

/// When a parameter carries `#[lid(untraced)]`, the `tracing::Span`
/// [`implements`](macro@crate::implements) opens shall carry no `lid.param`
/// field for it: the parameter bound treats it the same way it treats a
/// receiver.
#[derive(Spec)]
pub struct AMarkedParameterCarriesNoParamField;

/// When a parameter's declared type is a closure or fn-value type, the
/// `tracing::Span` [`implements`](macro@crate::implements) opens shall carry
/// no `lid.param` field for it, the same way a marked parameter's does not.
#[derive(Spec)]
pub struct AClosureOrFnValueParameterCarriesNoParamField;

/// When [`implements`](macro@crate::implements) is given a parameter the
/// parameter bound covers whose pattern is not a plain identifier pattern
/// with no sub-pattern, compilation shall fail with one diagnostic naming the
/// rewrite: bind a name here and destructure in the body.
#[derive(Spec)]
pub struct ANonIdentifierPatternCoveredParameterFailsToCompile;

/// When [`record_param`](fn@crate::__private::record_param) is called with a
/// value whose type's `RECORDED` is `true`, the span field it was given
/// shall carry what `Traceable::record` wrote for the value.
#[derive(Spec)]
pub struct ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded;

/// When [`record_param`](fn@crate::__private::record_param) is called with a
/// value whose type's `RECORDED` is `false`, the span field it was given
/// shall be `Empty`.
#[derive(Spec)]
pub struct ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded;

/// When [`implements`](macro@crate::implements) covers a parameter whose
/// declared type is not `Traceable`, compilation shall fail with one
/// diagnostic spanned on the parameter's own type where it can be named, or
/// on the parameter's own identifier for an argument-position `impl Trait`
/// parameter.
#[derive(Spec)]
pub struct ACoveredParameterThatIsNotTraceableFailsToCompile;

/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// with a parameter the parameter bound covers, the recording call shall run
/// once, during that fn's future's first poll, not once per poll.
#[derive(Spec)]
pub struct AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll;

// ---- Amendment 2026-09-28 (the error bound) -------------------------------

/// When [`implements`](macro@crate::implements) is written on a fn, sync or
/// async, whose resolved return type is `Result<_, E>` with `E` not
/// implementing `Outcome`, compilation shall fail naming `Outcome` unless
/// the fn carries `#[lid(untyped_error)]`.
#[derive(Spec)]
pub struct AnErrorTypeThatIsNotOutcomeFailsToCompile;

/// When [`implements`](macro@crate::implements) is given
/// `#[lid(untyped_error)]` on a fn whose resolved return type is
/// `Result<_, E>` with `E` provably `Outcome`, compilation shall fail
/// naming `RemoveTheUntypedErrorMarkThisErrorIsAnOutcome`.
#[derive(Spec)]
pub struct AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile;

/// When [`implements`](macro@crate::implements) is given
/// `#[lid(untyped_error)]` on a fn whose resolved return type is not a
/// `Result`, compilation shall fail naming
/// `RemoveTheUntypedErrorMarkThisFnReturnsNoResult`.
#[derive(Spec)]
pub struct AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile;

/// When [`implements`](macro@crate::implements) is given
/// `#[lid(untyped_error)]` on a fn whose written return type names `impl`
/// or `!`, compilation shall fail with one diagnostic spanned on the mark.
#[derive(Spec)]
pub struct AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile;
