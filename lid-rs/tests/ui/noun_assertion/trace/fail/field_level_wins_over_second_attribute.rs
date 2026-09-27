//! A field carries `#[trace(...)]` and the type itself carries a second
//! attribute too: the refusal order's own first boundary — a field or
//! variant is checked before a second type-level attribute is ever asked
//! about, so this refuses with the same message `field_level_trace.rs`
//! pins, not `second_trace_attribute.rs`'s own.
//!
//! Expected error at 14:5.

/// A type combining a field-level attribute with two type-level ones.
#[derive(lid_rs::Traceable)]
#[trace(redact)]
#[trace(skip)]
pub struct Account {
    /// Misplaced, and beside a type carrying a second attribute too.
    #[trace(redact)]
    name: String,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Account>();
}
