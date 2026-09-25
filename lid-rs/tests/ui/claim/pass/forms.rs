//! The response object's three forms, read from the verb's templates: absent
//! for a behaviour verb, whose object stays empty whatever follows it; a
//! type for a verb binding `{object}`; a variant, with its owner, for a
//! failure verb binding `{owner}`.
//!
//! The `reject` claim's object is written with a `variant@` mark, which today
//! is kept whole rather than stripped — the owner the derive records for it is
//! `variant@crate::AuthError`, not `crate::AuthError` — and the claim is
//! event-driven rather than unwanted, which today keeps E1 from ever reading
//! it at all: no bound is emitted and no `ClaimedOwner` is registered, because
//! the derive still keys the bound to the pattern rather than to the verb.
//! Once the object's form is read from the templates, the mark is stripped
//! and the bound follows the owner whatever the claim's pattern, so the same
//! claim registers a `ClaimedOwner` once the swap lands.

use lid_rs::{Outcome, Spec};
use lid_rs::claim::ClaimMeta;

/// The enum the `reject` claim below owns, deriving [`Outcome`] so the bound
/// E1 carries once the swap lands can be satisfied.
#[derive(Debug, Outcome)]
pub enum AuthError {
    /// The variant the claim below names.
    Backend,
}

/// When the [`Turn`] ends, the run shall stop.
#[derive(Spec)]
struct ABehaviourVerb;

/// When the [`Turn`] ends, the run shall return a [`Report`].
#[derive(Spec)]
struct ATypeVerb;

/// When the [`Store`] is unreachable, the run shall reject with
/// [`Backend`](variant@crate::AuthError::Backend).
#[derive(Spec)]
struct AnEventDrivenRejectClaim;

/// The parts the derive recorded for the claim registered under `name`.
fn claim(name: &str) -> &'static ClaimMeta {
    &lid_rs::SPECS
        .iter()
        .find(|meta| meta.name == name)
        .expect("the derive registers every claim")
        .claim
}

/// Whether [`AuthError::Backend`]'s claim registered a [`lid_rs::outcome::ClaimedOwner`]
/// under `spec`.
fn claimed(spec: &str) -> bool {
    lid_rs::CLAIMED_OWNERS
        .iter()
        .any(|owner| owner.spec == spec && owner.owner == <AuthError as Outcome>::NAME && owner.variant == "Backend")
}

fn main() {
    let behaviour = claim(<ABehaviourVerb as Spec>::NAME);
    assert_eq!(behaviour.verb, "stop");
    assert_eq!(behaviour.object, "");
    assert_eq!(behaviour.owner, "");

    let typed = claim(<ATypeVerb as Spec>::NAME);
    assert_eq!(typed.verb, "return");
    assert_eq!(typed.object, "Report");
    assert_eq!(typed.owner, "");

    let reject_name = <AnEventDrivenRejectClaim as Spec>::NAME;
    let reject = claim(reject_name);
    assert_eq!(reject.verb, "reject");
    assert_eq!(reject.object, "crate::AuthError::Backend");
    assert_eq!(reject.owner, "crate::AuthError");
    assert!(
        claimed(reject_name),
        "an event-driven reject claim registers a claimed owner once E1's bound follows the \
         owner whatever the pattern"
    );
}

#[derive(lid_rs::Traceable)]
struct Turn;

#[derive(lid_rs::Traceable)]
struct Store;
