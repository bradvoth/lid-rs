//! A list `syn` itself cannot parse as a `Meta`, `#[trace(1)]`: malformed —
//! folded into the same refusal as every other malformed shape, never a
//! second, unclaimed failure path.
//!
//! Expected error at 9:1.

/// A type carrying `#[trace(1)]`.
#[derive(lid_rs::Traceable)]
#[trace(1)]
pub struct Widget;

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
