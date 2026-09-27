//! `#[trace(fields(...))]` on an enum: refused — the target is not a struct
//! with named fields.
//!
//! Expected error at 9:10.

/// An enum, an ineligible target for a `fields(...)` selection.
#[derive(lid_rs::Traceable)]
#[trace(fields(code))]
pub enum Level {
    /// A variant.
    Info,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Level>();
}
