mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced<E>(#[lid(untraced)] e: E) -> Result<u8, E> {
    Err(e)
}

fn main() {}
