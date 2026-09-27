//! An unrecognized bare word inside `#[trace(...)]`: malformed, refused with
//! the one message naming the three accepted forms.
//!
//! Expected error at 8:1.

/// A type carrying an unrecognized policy word.
#[derive(lid_rs::Traceable)]
#[trace(bogus)]
pub struct Widget;

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Widget>();
}
