//! Claims for the `lid-rs-macros` slice. Derived from
//! `lid-rs-macros/src/lld.md`.
//!
//! The implementing code lives in `lid-rs-macros`, a proc-macro crate that links
//! into no target binary and therefore cannot carry citations itself; its
//! implementation edges are hand-authored at the re-export site in `lid-rs`'s
//! crate root (the standing exception for proc-macro crates).
//!
//! The last three claims are the async refusal and the shape pins
//! (`lid-rs-macros/src/lld.md`, "Citing an `async fn` is refused" and "The
//! shape pins"). They are three and not four because the document makes the
//! refusal one unconditional act shared by both verbs — `refuse_async` runs
//! before `cite_fn` wraps anything, whichever attribute called it — so one
//! claim names both attributes and a validator that showed the two verbs
//! differing would falsify it. The pins are two claims because their two
//! behaviours fail separately: an expansion that dropped an attribute of the
//! pinned item would falsify [`PinsExpandToTheirItemUnchanged`] while every
//! argument was still refused, and one that accepted and ignored an argument
//! would falsify [`PinsRefuseArguments`] while every item still came through
//! unchanged.
//!
//! None of the six claims above is falsified by the change, so none is renamed.
//! [`MalformedCitationsFailToCompile`] enumerates a closed list of five
//! malformations, each of which still fails; the async fn and the pin argument
//! are two new refusals with two new claims, not a sixth and seventh case of
//! that one. The edge-registration claims describe what a compiled program's
//! registry holds, and a refused `async fn` compiles into no program.
//!
//! Each trigger links the attribute as `lid-rs` re-exports it —
//! [`implements`](crate::implements), [`flow`](crate::flow),
//! [`leaf`](crate::leaf) — because the items that keep the claims,
//! `refuse_async` and `passthrough_pin` in `lid_rs_macros::expand`, are private
//! to a crate this one cannot link into by intra-doc link. The hand edges in
//! `lid-rs/src/lib.rs` name that module as the implementer, as the document's
//! "What Phase 3 writes in the companion" spells them. All nine claims above
//! are now written in the controlled language and carry no `#[lid(free)]`
//! mark: the three claims above were written that way from the start, and the
//! six earlier ones were reworded by burn-down 3.5c (`lid-rs-macros/src/lld.md`,
//! "Burn-down 3.5c: the six free claims join the controlled language") — the
//! last free marks `lid-rs` carried.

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

/// When [`implements`](macro@crate::implements) or
/// [`validates`](macro@crate::validates) is written on an `async fn`,
/// compilation shall fail with one diagnostic spanned on the `async`
/// keyword, the same for either attribute.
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

// ---- Doc-line spans -----------------------------------------------------

/// When [`implements`](macro@crate::implements) or
/// [`validates`](macro@crate::validates) appends its doc line to an item, an
/// unresolvable intra-doc link already present in that item's own doc
/// comment shall be reported by rustdoc's broken-link check.
#[derive(Spec)]
pub struct AppendedDocLinesStayCheckedForBrokenLinks;
