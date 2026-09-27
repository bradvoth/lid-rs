mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`: no impl exists for it anywhere in this fixture or in
/// `lid-rs` itself.
struct NotTraceable;

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(untyped_error)] _value: &NotTraceable) {}

fn main() {}
