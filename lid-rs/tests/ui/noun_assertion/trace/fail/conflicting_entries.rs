//! Two recognized entries at once: malformed — exactly one entry is
//! well-formed, never two, even where both are individually recognized.
//!
//! Expected error at 8:1.

/// A type combining `redact` and `fields(...)` in the same attribute.
#[derive(lid_rs::Traceable)]
#[trace(redact, fields(a))]
pub struct Account {
    a: u32,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Account>();
}
