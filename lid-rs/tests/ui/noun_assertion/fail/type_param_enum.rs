//! `derive(Traceable)` on an enum carrying a type parameter: the refusal's
//! type-parameter dimension, on the second target kind the derive admits.
//!
//! The refusal is one rule over both admitted kinds, so a check that refused a
//! generic struct but let a generic enum through fails this fixture while
//! passing `type_param_struct.rs`. What this fixture demands is the refusal's
//! own error — one, spanned on `Either`, naming `Either` and stating that the
//! derive applies to structs and enums with no type or const parameters — and
//! not merely a failure to compile: an expansion whose generics disagreed with
//! the target would fail here too, with rustc's own `E0107`, and say nothing
//! about the rule.

/// An enum generic over one type parameter, and nothing else.
#[derive(lid_rs::Traceable)]
pub enum Either<T> {
    /// The one variant, carrying the parameter.
    One(T),
}

fn main() {}
