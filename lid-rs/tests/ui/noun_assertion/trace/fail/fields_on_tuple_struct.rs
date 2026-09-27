//! `#[trace(fields(...))]` on a tuple struct: refused — the target is not a
//! struct with named fields.
//!
//! Expected error at 9:12.

/// A tuple struct, an ineligible target for a `fields(...)` selection.
#[derive(lid_rs::Traceable)]
#[trace(fields(name))]
pub struct Wrapper(String);

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Wrapper>();
}
