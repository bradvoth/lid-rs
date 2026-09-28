mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

type R = Result<u8, String>;

#[lid_rs::implements(spec::FixtureClaim)]
fn traced() -> R {
    Ok(9)
}

fn main() {}
