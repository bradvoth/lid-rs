//! A recognized bare word carrying a value, never bare (`skip = 1`):
//! malformed.
//!
//! Expected error at 8:1.

/// A struct whose `#[trace(skip = 1)]` carries a value `skip` never takes.
#[derive(lid_rs::Traceable)]
#[trace(skip = 1)]
pub struct Widget {
    a: u32,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
