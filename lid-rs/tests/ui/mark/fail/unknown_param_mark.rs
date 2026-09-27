mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`.
struct NotTraceable;

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(bogus)] _value: &NotTraceable) {}

fn main() {}
