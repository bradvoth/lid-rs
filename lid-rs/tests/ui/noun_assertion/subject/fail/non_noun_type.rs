//! A claim whose subject is a plain type that derives nothing: the bound on
//! the subject's own target, refused.
//!
//! The subject carries no mark and is not shaped as a variant, so the
//! expansion binds its own path, `crate::Store`, on `Noun`, and `Store` does
//! not implement it: the claim fails `E0277`, carrying the trait's own
//! message. An expansion that carried no bound for an unmarked subject
//! compiles this fixture.

use lid_rs::Spec;

/// The type this fixture's subject link names. It derives nothing.
pub struct Store;

/// When the [`Store`](crate::Store) closes, the run shall stop.
#[derive(Spec)]
struct ATypeSubjectThatIsNoNoun;

fn main() {}
