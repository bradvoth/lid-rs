//! A recognized name at the wrong level inside `fields(...)`, a bracket
//! delimiter (`fields[a]`) where only parentheses are well-formed:
//! malformed.
//!
//! Expected error at 9:1.

/// A struct whose `fields(...)` selection uses a bracket delimiter.
#[derive(lid_rs::Traceable)]
#[trace(fields[a])]
pub struct Widget {
    a: u32,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
