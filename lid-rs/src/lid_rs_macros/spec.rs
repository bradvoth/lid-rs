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
//! `unascribable` and `passthrough_pin` in `lid_rs_macros::expand`,
//! are private to a crate this one cannot link into by intra-doc link. The
//! hand edges in `lid-rs/src/lib.rs` name that module as the implementer, as
//! the document's "What Phase 3 writes in the companion" spells them. All
//! fifteen claims above are now written in the controlled language
//! and carry no `#[lid(free)]` mark: the nine claims above
//! (`AsyncCitationsFailToCompile` through
//! `AppendedDocLinesStayCheckedForBrokenLinks`)
//! were written that way from the start, and the six earlier ones were
//! reworded by burn-down 3.5c (`lid-rs-macros/src/lld.md`, "Burn-down 3.5c:
//! the six free claims join the controlled language") — the last free
//! marks `lid-rs` carried.
//!
//! The three claims of "Amendment 2026-12-09 (the unregistered stand-in)"
//! are about an attribute no user writes: `unregistered`, which `lid-rs`
//! puts in `linkme::distributed_slice`'s place on a target `linkme` gathers
//! no section on. They are three because its behaviours fail separately: an
//! expansion that placed the static would falsify
//! [`AnUnregisteredStaticReachesNoRegistry`] while both checks held, one
//! that dropped the static's value would falsify
//! [`AnUnregisteredStaticWhoseValueDoesNotCompileFailsToCompile`] alone,
//! and one that dropped the check of the element against its slice would
//! falsify [`AnUnregisteredStaticNamingASliceOfAnotherTypeFailsToCompile`]
//! alone. Three of the six earliest claims — the `SPECS`,
//! `IMPLEMENTATIONS` and `VALIDATIONS` registrations — are narrowed by the
//! same amendment to the targets `linkme` gathers a section on, each under
//! its own name.

use lid_rs::Spec;

/// When a unit struct derives [`Spec`](derive@crate::Spec), its `NAME`
/// shall be the definition-site module path joined with the struct
/// identifier.
#[derive(Spec)]
pub struct DerivedSpecsCarryTheirDefinitionPath;

/// When a unit struct derives [`Spec`](derive@crate::Spec) in a crate built
/// for a target `linkme` gathers a section on, [`SPECS`](crate::SPECS) shall
/// carry a `SpecMeta` registration for it.
#[derive(Spec)]
pub struct DerivedSpecsRegisterIntoSpecs;

/// When an item carries [`implements`](macro@crate::implements) in a crate
/// built for a target `linkme` gathers a section on,
/// [`IMPLEMENTATIONS`](crate::IMPLEMENTATIONS) shall carry one edge per
/// cited spec, keyed by the cited spec's `NAME` and naming the citing item.
#[derive(Spec)]
pub struct ImplementsCitationsRegisterEdges;

/// When a test fn carries [`validates`](macro@crate::validates) in a crate
/// built for a target `linkme` gathers a section on,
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

// ---- Amendment 2026-09-27 (the parameter bound) --------------------------

/// When [`implements`](macro@crate::implements) is written on a fn, sync or
/// async, the `tracing::Span` it opens shall carry a `lid.param.<name>`
/// field, left `Empty`, for every parameter that is neither a receiver nor
/// a closure or fn-value type.
#[derive(Spec)]
pub struct ARecordableParametersFieldIsCarriedOnTheSpan;

/// When [`implements`](macro@crate::implements) is written on a method, its
/// receiver shall carry no `lid.param` field.
#[derive(Spec)]
pub struct AReceiverIsNeverRecorded;

/// When a parameter's declared type is a closure or fn-value type, the
/// `tracing::Span` [`implements`](macro@crate::implements) opens shall carry
/// no `lid.param` field for it.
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
/// implementing `Outcome`, compilation shall fail naming `Outcome`.
#[derive(Spec)]
pub struct AnErrorTypeThatIsNotOutcomeFailsToCompile;

// ---- Amendment 2026-12-09 (the unregistered stand-in) ----------------------

/// When [`unregistered`](macro@crate::__private::unregistered) is written on
/// a static, the slice it names shall not carry that static.
#[derive(Spec)]
pub struct AnUnregisteredStaticReachesNoRegistry;

/// When [`unregistered`](macro@crate::__private::unregistered) is written on
/// a static whose value does not compile as a value of the static's own
/// type, compilation shall fail.
#[derive(Spec)]
pub struct AnUnregisteredStaticWhoseValueDoesNotCompileFailsToCompile;

/// When [`unregistered`](macro@crate::__private::unregistered) is written on
/// a static whose type is not the element type of the slice it names,
/// compilation shall fail.
#[derive(Spec)]
pub struct AnUnregisteredStaticNamingASliceOfAnotherTypeFailsToCompile;
