//! `derive(Traceable)` on a struct carrying a type parameter: the refusal's
//! type-parameter dimension, on the target kind the derive otherwise admits.
//!
//! `NOUN` is one associated constant, and a type parameter changes what the
//! type is per instantiation, so the derive refuses it. What this fixture
//! demands is the refusal's own error — one, spanned on `Wrapper`, naming
//! `Wrapper` and stating that the derive applies to structs and enums with no
//! type or const parameters — and not merely a failure to compile: an
//! expansion whose generics disagreed with the target would fail here too,
//! with rustc's own `E0107`, and say nothing about the rule.

/// A struct generic over one type parameter, and nothing else.
#[derive(lid_rs::Traceable)]
pub struct Wrapper<T>(pub T);

fn main() {}
