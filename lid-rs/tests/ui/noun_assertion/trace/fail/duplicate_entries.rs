//! The same entry named twice inside `#[trace(...)]`: malformed — more than
//! one entry at the outer level is never well-formed, duplicates included.
//!
//! Expected error at 8:1.

/// A type carrying the same policy word twice.
#[derive(lid_rs::Traceable)]
#[trace(redact, redact)]
pub struct Widget;

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
