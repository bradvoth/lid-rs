//! `derive(Traceable)` on a struct carrying a const parameter and no type
//! parameter: the refusal's const-parameter dimension.
//!
//! This is the one fixture a type-parameter-only check would wrongly admit. A
//! check written as `generics.type_params().next().is_none()` refuses both
//! type-parameter fixtures beside this one, and finds nothing to refuse here,
//! because `Buffer` has no type parameter at all — only a const one, which
//! changes what the type is per instantiation just as a type parameter does.
//! What this fixture demands is the refusal's own error — one, spanned on
//! `Buffer`, naming `Buffer` and stating that the derive applies to structs and
//! enums with no type or const parameters — and not merely a failure to
//! compile: an expansion whose generics disagreed with the target would fail
//! here too, with rustc's own `E0107`, and say nothing about the rule.

/// A unit struct generic over one const parameter, and nothing else.
#[derive(lid_rs::Traceable)]
pub struct Buffer<const N: usize>;

fn main() {}
