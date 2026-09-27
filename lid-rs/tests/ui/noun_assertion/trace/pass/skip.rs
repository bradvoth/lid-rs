//! `#[trace(skip,)]`, a trailing comma at the outer level, on a tuple
//! struct and on an enum: `RECORDED` is `false` for both, and `record` is
//! left unoverridden, so `recorded` still equals each type's own name.

/// A tuple struct whose value is never traced, but still recorded by name.
#[derive(lid_rs::Traceable)]
#[trace(skip,)]
pub struct Internal(u64);

/// An enum whose value is never traced, but still recorded by name.
#[derive(lid_rs::Traceable)]
#[trace(skip,)]
pub enum Level {
    /// A variant.
    Info,
}

fn main() {
    assert!(!<Internal as lid_rs::Traceable>::RECORDED);
    assert_eq!(lid_rs::vocab::recorded(&Internal(7)), "Internal");
    assert!(!<Level as lid_rs::Traceable>::RECORDED);
    assert_eq!(lid_rs::vocab::recorded(&Level::Info), "Level");
}
