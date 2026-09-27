mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::validates(spec::FixtureClaim)]
#[lid(untyped_error)]
fn traced() -> Result<(), String> {
    Ok(())
}

fn main() {}
