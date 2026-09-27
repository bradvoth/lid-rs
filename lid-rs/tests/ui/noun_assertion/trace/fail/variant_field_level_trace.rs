//! A named field of one enum variant carries an attribute named `trace`:
//! refused — proving `variant_trace_span` scans a variant's own fields and
//! not only the variant's own attributes.
//!
//! Expected error at 12:9.

/// An enum whose variant's own field carries the misplaced attribute.
#[derive(lid_rs::Traceable)]
pub enum Level {
    /// A variant with a named field.
    Warn {
        /// Misplaced: policies are read from the type, never a field.
        #[trace(redact)]
        code: u32,
    },
}

fn noun<T: ::lid_rs::Noun>() {}

fn main() {
    noun::<Level>();
}
