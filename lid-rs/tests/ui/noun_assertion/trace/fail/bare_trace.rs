//! A bare `#[trace]`, with no parenthesized list at all: malformed.
//!
//! Expected error at 7:1.

/// A type carrying a bare `#[trace]`.
#[derive(lid_rs::Traceable)]
#[trace]
pub struct Widget;

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
