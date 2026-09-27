//! A covered parameter whose pattern is a tuple, not a plain identifier:
//! refused at compile time naming the rewrite. Guards
//! `ANonIdentifierPatternCoveredParameterFailsToCompile`'s tuple-pattern
//! half.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced((a, b): (i32, i32)) {
    let _ = (a, b);
}

fn main() {}
