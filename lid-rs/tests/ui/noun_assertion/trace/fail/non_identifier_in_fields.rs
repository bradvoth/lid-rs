//! A non-identifier entry inside `fields(...)`, beside one that parses:
//! malformed — no exception for the entry that is a bare identifier.
//!
//! Expected error at 9:1.

/// A type whose `fields(...)` selection names something other than a bare
/// identifier, alongside one that does.
#[derive(lid_rs::Traceable)]
#[trace(fields(a, 1))]
pub struct Account {
    a: u32,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Account>();
}
