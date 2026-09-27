//! `#[trace(fields())]` — malformed, an empty selection — on an enum, which
//! would also be an ineligible target for a well-formed `fields(...)`: the
//! refusal order's own third boundary — whether the one attribute is
//! well-formed at all is checked before the target's own eligibility is
//! ever asked, so this refuses with the same message the twelve malformed
//! fixtures pin, not `fields_on_enum.rs`'s own.
//!
//! Expected error at 12:1.

/// An enum carrying a malformed, empty `fields()` selection.
#[derive(lid_rs::Traceable)]
#[trace(fields())]
pub enum Level {
    /// A variant.
    Info,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Level>();
}
