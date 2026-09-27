//! A malformed first attribute and a well-formed second: the refusal
//! order's own second boundary — whether a second attribute exists is
//! checked before either is ever read for shape, so this refuses with the
//! same message `second_trace_attribute.rs` pins, not the malformed
//! fixtures' own.
//!
//! Expected error at 12:1.

/// A type carrying a malformed attribute followed by a well-formed one.
#[derive(lid_rs::Traceable)]
#[trace(bogus)]
#[trace(redact)]
pub struct Widget;

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
