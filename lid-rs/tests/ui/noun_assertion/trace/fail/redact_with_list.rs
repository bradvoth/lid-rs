//! A recognized bare word carrying a parenthesized list of its own, never
//! bare (`redact(x)`): malformed.
//!
//! Expected error at 8:1.

/// A struct whose `#[trace(redact(x))]` carries a list `redact` never takes.
#[derive(lid_rs::Traceable)]
#[trace(redact(x))]
pub struct Widget {
    a: u32,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
