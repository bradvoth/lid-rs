//! Citing an `async fn` with `#[validates]` stays refused: a validator is a
//! `#[test]`, and a test cannot itself be `async` without a runtime
//! attribute this workspace does not add — drive the body with a
//! synchronous `block_on` instead (`lid-rs-macros/src/lld.md`, "Amendment
//! 2026-09-25 (async)").
//!
//! No `#[test]` here: rustc's own builtin `test` attribute expands before
//! the attributes under it and removes the item it decorates outside a test
//! build, which trybuild's `[[bin]]` compilation never passes — a
//! `#[test]`-wrapped fixture would have its item stripped before
//! `validates` ever got to expand over it, showing nothing about
//! `validates`'s own refusal either way (the in-tree precedents:
//! `lid-rs/tests/ui/pass/validates_with_test.rs`,
//! `lid-rs/tests/ui/claim/fail/validator.rs`).

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::validates(spec::FixtureClaim)]
async fn traced() {}

fn main() {}
