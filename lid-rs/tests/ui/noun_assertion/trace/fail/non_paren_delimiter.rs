//! A bracket delimiter, `#[trace[redact]]`, instead of parentheses:
//! malformed.
//!
//! Expected error at 8:1.

/// A type carrying `#[trace[redact]]`.
#[derive(lid_rs::Traceable)]
#[trace[redact]]
pub struct Widget;

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
