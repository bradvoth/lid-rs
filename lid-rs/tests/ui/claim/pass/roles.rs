//! The three roles a claim's links fill: the actor, sought anywhere in the
//! head — the ‹system› slot included — by one of the four operation marks;
//! the subject, sought in the clause alone among links no operation mark
//! marks; and the transitional trigger, the first link in the head whatever
//! role it fills.
//!
//! Every mark a written target carries — an operation prefix, a trailing
//! `()` or `!`, or a disambiguator this slice does not read as an operation —
//! is stripped from what the derive records: what remains is the path alone.
//! `AnActorInTheSlot` is the one claim here that does not compile before this
//! change lands, because the old rule sought its one link's role in the
//! clause alone and this claim's only link stands in the slot; every other
//! claim already compiles, and only the parts recorded for it change.

use lid_rs::Spec;
use lid_rs::claim::ClaimMeta;

/// A step this fixture's `fn@` actor links name.
fn f() {}

/// A step named through a method, for this fixture's `method@` actor link.
struct Step;

impl Step {
    /// The step `method@` names.
    fn advance(&self) {}
}

/// A noun this fixture's `struct@` and unmarked subject links name.
struct Log;

/// A noun this fixture's bracket-inside-backticks claim names.
struct Session;

macro_rules! m {
    () => {};
}

/// When [`f`](fn@crate::f) runs, the run shall stop.
#[derive(Spec)]
struct AnFnActor;

/// When [`Spec`](derive@lid_rs::Spec) is derived, the run shall stop.
#[derive(Spec)]
struct ADeriveActor;

/// When [`validates`](macro@lid_rs::validates) expands, the run shall stop.
#[derive(Spec)]
struct AMacroActor;

/// When [`Step::advance`](method@crate::Step::advance) runs, the run shall
/// stop.
#[derive(Spec)]
struct AMethodActor;

/// When the run ends, the [`f`](fn@crate::f) shall run.
#[derive(Spec)]
struct AnActorInTheSlot;

/// When the [`Log`](struct@crate::Log) closes, the run shall stop.
#[derive(Spec)]
struct AStructSubjectLink;

/// When [`f`](fn@crate::f) reads the [`Log`], the run shall stop.
#[derive(Spec)]
struct AnUnmarkedLinkAfterAnActor;

/// When the [`f()`] runs, the run shall stop.
#[derive(Spec)]
struct AnEmptyActorFromCallSyntax;

/// When the [`step`](crate::f()) runs, the run shall stop.
#[derive(Spec)]
struct AParenCallSuffixStripped;

/// When the [`m!`] runs, the run shall stop.
#[derive(Spec)]
struct AMacroSuffixStripped;

/// When a `[note]` marks the [`Session`], the run shall stop.
#[derive(Spec)]
struct ABracketInsideBackticksBeforeALink;

/// The parts the derive recorded for the claim registered under `name`.
fn claim(name: &str) -> &'static ClaimMeta {
    &lid_rs::SPECS
        .iter()
        .find(|meta| meta.name == name)
        .expect("the derive registers every claim")
        .claim
}

fn main() {
    let fn_actor = claim(<AnFnActor as Spec>::NAME);
    assert_eq!(fn_actor.actor, "crate::f");
    assert_eq!(fn_actor.subject, "");
    assert_eq!(fn_actor.trigger, "crate::f");

    let derive_actor = claim(<ADeriveActor as Spec>::NAME);
    assert_eq!(derive_actor.actor, "lid_rs::Spec");
    assert_eq!(derive_actor.subject, "");
    assert_eq!(derive_actor.trigger, "lid_rs::Spec");

    let macro_actor = claim(<AMacroActor as Spec>::NAME);
    assert_eq!(macro_actor.actor, "lid_rs::validates");
    assert_eq!(macro_actor.subject, "");

    let method_actor = claim(<AMethodActor as Spec>::NAME);
    assert_eq!(method_actor.actor, "crate::Step::advance");
    assert_eq!(method_actor.subject, "");

    let slot_actor = claim(<AnActorInTheSlot as Spec>::NAME);
    assert_eq!(slot_actor.actor, "crate::f");
    assert_eq!(slot_actor.subject, "");
    assert_eq!(slot_actor.trigger, "crate::f");

    let struct_subject = claim(<AStructSubjectLink as Spec>::NAME);
    assert_eq!(struct_subject.actor, "");
    assert_eq!(struct_subject.subject, "crate::Log");
    assert_eq!(struct_subject.trigger, "crate::Log");

    let after_actor = claim(<AnUnmarkedLinkAfterAnActor as Spec>::NAME);
    assert_eq!(after_actor.actor, "crate::f");
    assert_eq!(after_actor.subject, "Log");
    assert_eq!(after_actor.trigger, "crate::f");

    let empty_actor = claim(<AnEmptyActorFromCallSyntax as Spec>::NAME);
    assert_eq!(empty_actor.actor, "", "`()` is not an operation prefix");
    assert_eq!(empty_actor.subject, "f");

    let paren_call = claim(<AParenCallSuffixStripped as Spec>::NAME);
    assert_eq!(paren_call.actor, "");
    assert_eq!(paren_call.subject, "crate::f");
    assert_eq!(paren_call.trigger, "crate::f");

    let macro_suffix = claim(<AMacroSuffixStripped as Spec>::NAME);
    assert_eq!(macro_suffix.actor, "");
    assert_eq!(macro_suffix.subject, "m");

    let bracket_in_backticks = claim(<ABracketInsideBackticksBeforeALink as Spec>::NAME);
    assert_eq!(bracket_in_backticks.actor, "");
    assert_eq!(bracket_in_backticks.subject, "Session");
    assert_eq!(bracket_in_backticks.trigger, "Session");
}
