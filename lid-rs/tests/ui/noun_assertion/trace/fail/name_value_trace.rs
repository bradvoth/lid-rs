//! A name-value `#[trace = 1]`: malformed — the attribute is never a
//! key-value pair.
//!
//! Expected error at 8:1.

/// A type carrying `#[trace = 1]`.
#[derive(lid_rs::Traceable)]
#[trace = 1]
pub struct Widget;

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
