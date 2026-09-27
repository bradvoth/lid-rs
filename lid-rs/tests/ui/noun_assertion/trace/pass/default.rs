//! No attribute named `trace` anywhere on the type: the derive's expansion
//! carries no override of `Traceable::record` or of `RECORDED`, so `recorded`
//! returns the type's own name and `RECORDED` is `true`, the provided
//! default.
//!
//! Every one of the 76 pre-existing `derive(Traceable)` sites in this
//! workspace takes this same arm, so this fixture is what pins it stays that
//! way, and asserting `RECORDED` as well as the recorded name is what tells
//! this arm from one that only left `record` unoverridden.

/// A plain struct, carrying no attribute named `trace`.
#[derive(lid_rs::Traceable)]
pub struct Username;

fn main() {
    assert_eq!(lid_rs::vocab::recorded(&Username), "Username");
    assert!(<Username as lid_rs::Traceable>::RECORDED);
}
