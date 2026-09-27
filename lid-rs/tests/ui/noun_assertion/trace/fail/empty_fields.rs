//! `fields()`, naming no field at all: malformed.
//!
//! Expected error at 7:1.

/// A type whose `fields(...)` selection names nothing.
#[derive(lid_rs::Traceable)]
#[trace(fields())]
pub struct Account {
    name: String,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Account>();
}
