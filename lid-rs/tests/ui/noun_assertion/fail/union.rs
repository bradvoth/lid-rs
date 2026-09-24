//! `derive(Traceable)` on a union: the refusal's target-kind dimension.
//!
//! `Bits` carries no generic parameter, so a parameter check has nothing to
//! refuse and only the check on the target's kind stands between it and the
//! three impls — which would otherwise compile, since nothing in them has an
//! opinion about a union. A derive admitting every non-generic target, rather
//! than structs and enums alone, compiles this fixture. What it demands is the
//! refusal's own error — one, spanned on `Bits`, naming `Bits` and stating that
//! the derive applies to structs and enums with no type or const parameters.

/// A union of two `Copy` fields, with no generic parameter.
#[derive(lid_rs::Traceable)]
pub union Bits {
    /// The bits read as an integer.
    pub int: u32,
    /// The same bits read as a float.
    pub float: f32,
}

fn main() {}
