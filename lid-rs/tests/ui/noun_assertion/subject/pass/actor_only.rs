//! A claim with an actor and no subject: the subject assertion's first arm,
//! where there is nothing to bind on `Noun`.
//!
//! The claim's one link is marked `fn@`, so it is the claim's actor and the
//! clause holds no subject. The fixture declares no noun at all — the only
//! item the claim names is a function, which could never satisfy a `Noun`
//! bound — so it compiles only because the expansion carries no bound for a
//! claim with no subject. An expansion that bounded something for every claim,
//! or read the empty subject as a path, fails it. `fn main()` reads the parts
//! the derive recorded, so the fixture is held to having no subject rather
//! than compiling for some other reason.

use lid_rs::Spec;
use lid_rs::claim::ClaimMeta;

/// The step this fixture's `fn@` actor link names.
fn f() {}

/// When [`f`](fn@crate::f) runs, the run shall stop.
#[derive(Spec)]
struct AnActorOnlyClaim;

/// The parts the derive recorded for the claim registered under `name`.
fn claim(name: &str) -> &'static ClaimMeta {
    &lid_rs::SPECS
        .iter()
        .find(|meta| meta.name == name)
        .expect("the derive registers every claim")
        .claim
}

fn main() {
    let actor_only = claim(<AnActorOnlyClaim as Spec>::NAME);
    assert_eq!(actor_only.actor, "crate::f");
    assert_eq!(actor_only.subject, "", "an actor-only claim has no subject");
}
