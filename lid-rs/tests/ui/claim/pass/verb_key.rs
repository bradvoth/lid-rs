//! E1 keys on the verb whose template binds `{owner}` — only `reject` today
//! — not on the claim's pattern. An unwanted (`If …, then`) claim verbed
//! `report`, which binds no `{owner}`, records no owner and carries no
//! outcome bound, even though its object names a variant of an enum that
//! derives nothing. Today the pattern key bounds it, and it fails `E0277`;
//! once the swap lands it compiles. That is what makes
//! `AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound` red before the swap, on
//! a fixture of its own.

use lid_rs::Spec;

/// The enum the claim below owns. It derives nothing.
#[derive(Debug)]
pub enum ShippingError {
    /// The variant the claim below names.
    Lost,
}

/// If the [`Parcel`] is delayed, then the run shall report
/// [`ShippingError::Lost`].
#[derive(Spec)]
struct AnUnwantedReportNamingAnUnderivedVariant;

fn main() {
    let _ = <AnUnwantedReportNamingAnUnderivedVariant as Spec>::NAME;
}

#[derive(lid_rs::Traceable)]
struct Parcel;
