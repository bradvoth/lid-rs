//! A claim whose subject is shaped as an enum variant, of an enum that derives
//! `Traceable`: the subject assertion's third arm, where the bound names the
//! variant's owning enum rather than the variant.
//!
//! `Store` is a `Noun` and `Store::Closed` is not a type at all, so the claim
//! compiles only because the expansion binds `crate::Store`, the subject's path
//! less its last segment. An expansion that bound the variant's own path fails
//! it with `E0573`, a variant where a type was expected. `fn main()` reads the
//! parts the derive recorded, so the claim is held to having the variant as
//! its subject rather than compiling because it had none.

use lid_rs::Spec;
use lid_rs::claim::ClaimMeta;

/// The noun the subject's variant belongs to.
#[derive(lid_rs::Traceable)]
enum Store {
    /// The variant this fixture's subject link names.
    Closed,
}

/// When the [`Store::Closed`](crate::Store::Closed) state is reached, the run
/// shall stop.
#[derive(Spec)]
struct AVariantSubjectOfANoun;

/// The parts the derive recorded for the claim registered under `name`.
fn claim(name: &str) -> &'static ClaimMeta {
    &lid_rs::SPECS
        .iter()
        .find(|meta| meta.name == name)
        .expect("the derive registers every claim")
        .claim
}

fn main() {
    let variant_subject = claim(<AVariantSubjectOfANoun as Spec>::NAME);
    assert_eq!(variant_subject.actor, "");
    assert_eq!(variant_subject.subject, "crate::Store::Closed");
}
