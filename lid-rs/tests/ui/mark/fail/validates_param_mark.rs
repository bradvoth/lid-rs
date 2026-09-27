mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`.
struct NotTraceable;

#[lid_rs::validates(spec::FixtureClaim)]
fn traced(#[lid(untraced)] _value: &NotTraceable) {}

fn main() {}
