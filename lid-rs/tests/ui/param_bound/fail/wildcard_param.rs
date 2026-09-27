//! A covered parameter whose pattern is a wildcard, not a plain identifier:
//! refused at compile time naming the rewrite. Guards
//! `ANonIdentifierPatternCoveredParameterFailsToCompile`'s wildcard half.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`; irrelevant to this fixture's own point, since the
/// pattern refusal fires before any `Traceable` bound is ever checked.
struct NotTraceable;

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(_: NotTraceable) {}

fn main() {}
