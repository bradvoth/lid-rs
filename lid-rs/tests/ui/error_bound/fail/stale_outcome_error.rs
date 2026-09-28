mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

use lid_rs::Outcome;

#[derive(Debug, Outcome)]
pub enum Typed {
    Refused,
}

#[lid_rs::implements(spec::FixtureClaim)]
#[lid(untyped_error)]
fn traced() -> Result<u8, Typed> {
    Err(Typed::Refused)
}

fn main() {}
