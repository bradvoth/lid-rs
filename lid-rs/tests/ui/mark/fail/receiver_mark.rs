mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

struct Widget;

impl Widget {
    #[lid_rs::implements(spec::FixtureClaim)]
    fn traced(#[lid(untraced)] &self) {}
}

fn main() {}
