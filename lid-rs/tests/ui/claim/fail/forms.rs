//! The response object's form, and the bound it carries, are the verb's to
//! decide — not the pattern the claim opens with, and not what a mark on the
//! object hides from the reading that decides it.
//!
//! The first claim is event-driven, not unwanted, so today's pattern-keyed
//! bound never reaches it and `PaymentError`'s missing `derive(Outcome)` goes
//! unnoticed; once the bound follows the owner whatever the pattern, it fails
//! `E0277` here.
//!
//! The second claim's verb binds `{owner}`, so its object must be a variant —
//! a path ending in two capitalised segments — and `Report` is not one: today
//! any link satisfies a shape verb, but once the object's form is read from
//! the verb's templates a failure verb without a variant object fails to
//! compile.
//!
//! The third claim's object carries a `variant@` mark. Today the mark is kept
//! whole rather than stripped, so the owner the derive would bound is the
//! unparsable path `variant@crate::ShippingError`, `syn` fails to parse it,
//! and E1 emits nothing at all — the claim compiles although `ShippingError`
//! derives nothing. Once the mark is stripped before the owner is read, the
//! path is `crate::ShippingError`, a real bound is emitted, and this fails
//! `E0277` for the same reason the first claim does.

fn main() {}

/// The enum the first claim below owns. It derives nothing.
#[derive(Debug)]
pub enum PaymentError {
    /// The variant the claim below names.
    Declined,
}

/// When the [`Card`](crate::Card) is rejected, the run shall reject with
/// [`PaymentError::Declined`].
#[derive(lid_rs::Spec)]
struct AnEventDrivenRejectOfAnUnderivedEnum;

/// When the [`Turn`] ends, the run shall reject with [`Report`].
#[derive(lid_rs::Spec)]
struct ARejectOfATypeNotAVariant;

/// The enum the third claim below owns. It derives nothing.
#[derive(Debug)]
pub enum ShippingError {
    /// The variant the claim below names.
    Lost,
}

/// If the [`Parcel`](crate::Parcel) is delayed, then the run shall reject with
/// [`Lost`](variant@crate::ShippingError::Lost).
#[derive(lid_rs::Spec)]
struct AVariantMarkedObjectOfAnUnderivedEnum;

#[derive(lid_rs::Traceable)]
struct Card;

#[derive(lid_rs::Traceable)]
struct Parcel;
