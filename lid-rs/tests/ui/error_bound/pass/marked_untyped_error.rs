mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
#[lid(untyped_error)]
fn traced() -> Result<u8, String> {
    Err("boom".to_string())
}

fn main() {
    assert!(traced().is_err());
}
