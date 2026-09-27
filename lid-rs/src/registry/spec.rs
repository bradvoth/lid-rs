//! Claims for the registry slice. Derived from `lid-rs/src/registry/lld.md`.

use lid_rs::Spec;

/// When [`crate::SPECS`](static@crate::SPECS), [`crate::IMPLEMENTATIONS`] or [`crate::VALIDATIONS`]
/// is iterated in a binary that links a crate containing registration
/// statics, it shall carry those registrations.
#[derive(Spec)]
pub struct LinkedRegistrationsAreEnumerable;

/// When [`present`](fn@crate::registry::canary::present) finds the canary
/// spec, implementation edge, and validation edge all enumerable in the
/// registries, it shall report `true`.
#[derive(Spec)]
pub struct CanaryConfirmsRegistryPresence;

/// When any entry of the canary triple is missing from [`crate::SPECS`](static@crate::SPECS),
/// [`crate::IMPLEMENTATIONS`] or [`crate::VALIDATIONS`] as the canary's
/// presence check reads them, that check shall report `false`.
#[derive(Spec)]
pub struct CanaryDetectsAStrippedRegistry;

/// When [`mark_is_present`](fn@crate::registry::canary::mark_is_present)
/// finds the canary mark enumerable in `MARKS`, it shall report `true`.
#[derive(Spec)]
pub struct TheMarkCanaryIsEnumerableWhereverTheCrateIsLinked;
