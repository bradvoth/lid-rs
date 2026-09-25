//! Two claims whose subjects carry a `trait@` and a `static@` mark: the
//! subject assertion's second arm, where rustdoc's broken-link check already
//! holds the subject to its kind and the expansion binds nothing.
//!
//! Neither subject is a `Noun`, and neither could be: `Readable` is a trait
//! and `LIMIT` a static, and neither is a type at all. Each claim compiles only
//! because its expansion carries no bound of its subject. An expansion that
//! bound every marked subject as it binds an unmarked one fails the first
//! claim with `E0782`, a trait where a type was expected, and the second with
//! `E0573`, a static where a type was expected. `fn main()` reads the parts
//! the derive recorded, so each claim is held to having the subject it names
//! rather than to having none, which the first arm would admit as well.

use lid_rs::Spec;
use lid_rs::claim::ClaimMeta;

/// The trait this fixture's `trait@` subject link names. Not a `Noun`.
trait Readable {}

/// The static this fixture's `static@` subject link names. Not a `Noun`.
static LIMIT: u32 = 3;

/// When the [`Readable`](trait@crate::Readable) contract changes, the run
/// shall stop.
#[derive(Spec)]
struct ATraitMarkedSubject;

/// When the [`LIMIT`](static@crate::LIMIT) is reached, the run shall stop.
#[derive(Spec)]
struct AStaticMarkedSubject;

/// The parts the derive recorded for the claim registered under `name`.
fn claim(name: &str) -> &'static ClaimMeta {
    &lid_rs::SPECS
        .iter()
        .find(|meta| meta.name == name)
        .expect("the derive registers every claim")
        .claim
}

fn main() {
    let trait_subject = claim(<ATraitMarkedSubject as Spec>::NAME);
    assert_eq!(trait_subject.actor, "");
    assert_eq!(trait_subject.subject, "crate::Readable");

    let static_subject = claim(<AStaticMarkedSubject as Spec>::NAME);
    assert_eq!(static_subject.actor, "");
    assert_eq!(static_subject.subject, "crate::LIMIT");
}
