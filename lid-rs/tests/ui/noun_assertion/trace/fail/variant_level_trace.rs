//! An enum variant itself carries an attribute named `trace`: refused, the
//! same rule as a struct's own field.
//!
//! Expected error at 9:5.

/// An enum whose variant carries the attribute at the wrong level.
#[derive(lid_rs::Traceable)]
pub enum Level {
    /// Misplaced: policies are read from the type, never a variant.
    #[trace(skip)]
    Info,
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Level>();
}
