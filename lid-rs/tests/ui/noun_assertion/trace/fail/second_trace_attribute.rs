//! A type carrying two attributes named `trace`: refused, spanned on the
//! second.
//!
//! Expected error at 9:1.

/// A type carrying a second attribute named `trace`.
#[derive(lid_rs::Traceable)]
#[trace(redact)]
#[trace(skip)]
pub struct Secret(String);

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Secret>();
}
