//! A claim whose subject is shaped as an enum variant, of an enum that derives
//! nothing: the bound on the owning enum, refused.
//!
//! The expansion binds the variant's owning enum, `crate::Store`, on `Noun`,
//! and `Store` does not implement it, so the claim fails `E0277` naming
//! `Store` — not the variant, which is not a type and would fail `E0573`
//! instead. An expansion that carried no bound for a variant-shaped subject
//! compiles this fixture.

use lid_rs::Spec;

/// The enum the subject's variant belongs to. It derives nothing.
pub enum Store {
    /// The variant this fixture's subject link names.
    Closed,
}

/// When the [`Store::Closed`](crate::Store::Closed) state is reached, the run
/// shall stop.
#[derive(Spec)]
struct AVariantSubjectOfAnEnumThatIsNoNoun;

fn main() {}
