//! A struct's own field carries an attribute named `trace`: refused, spanned
//! on the field — the first of the refusal order's own four steps, since
//! policies are read from the type, never a field.
//!
//! Expected error at 10:5.

/// A struct whose field carries the attribute at the wrong level.
#[derive(lid_rs::Traceable)]
pub struct Account {
    /// Misplaced: policies are read from the type, never a field.
    #[trace(redact)]
    name: String,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Account>();
}
