//! A selected field whose type does not implement `Traceable`: two compiler
//! errors from the one unmet bound, one spanned on the field's declared type
//! and one on its identifier — not a message this derive writes.
//!
//! Expected errors at 15:8 and 15:5.

/// A type that never derives `Traceable`.
pub struct NotTraceable;

/// A struct selecting a field whose type is not `Traceable`.
#[derive(lid_rs::Traceable)]
#[trace(fields(a, b))]
pub struct Combined {
    a: String,
    b: NotTraceable,
}

fn main() {}
