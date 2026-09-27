//! A covered, non-`Traceable` argument-position `impl Trait` parameter (not
//! `Fn`-family): the parameter bound's `Traceable` requirement fails to
//! compile at the fn's own definition, for any caller — `impl Trait`
//! desugars to an anonymous type parameter with no declared `Traceable`
//! bound, so the recording call inside the body cannot be satisfied
//! regardless of what any caller passes. Guards
//! `ACoveredParameterThatIsNotTraceableFailsToCompile`'s `impl Trait` half.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(value: impl core::fmt::Debug) {
    let _ = format!("{value:?}");
}

fn main() {}
