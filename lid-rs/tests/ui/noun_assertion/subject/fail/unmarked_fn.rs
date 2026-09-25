//! Two claims whose subjects are unmarked links to functions: no operation
//! mark makes either link the claim's actor, so each is the claim's subject,
//! and a function is not a type.
//!
//! The expansion binds each subject's path on `Noun` in type position, where a
//! function is refused before `Noun` is ever asked: each claim fails `E0573`,
//! a function where a type was expected. The first link is one segment,
//! `f()`, and the second several, `crate::inner::g()`, so the fixture holds
//! both lengths of path to the same error. An expansion that carried no bound
//! for an unmarked subject compiles this fixture.

use lid_rs::Spec;

/// The function this fixture's single-segment subject link names.
fn f() {}

/// The module holding the function this fixture's multi-segment subject link
/// names.
mod inner {
    /// The function the multi-segment subject link names.
    pub fn g() {}
}

/// When the [`f()`] runs, the run shall stop.
#[derive(Spec)]
struct ASingleSegmentUnmarkedFunctionSubject;

/// When the [`crate::inner::g()`] runs, the run shall stop.
#[derive(Spec)]
struct AMultiSegmentUnmarkedFunctionSubject;

fn main() {}
