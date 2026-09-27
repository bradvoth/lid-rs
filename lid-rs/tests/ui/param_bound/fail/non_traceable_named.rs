//! A covered parameter of a plain named, non-`Traceable` type: the
//! parameter bound's `Traceable` requirement fails to compile, naming this
//! type. Guards `ACoveredParameterThatIsNotTraceableFailsToCompile`'s
//! named-type half.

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
fn traced(value: NotTraceable) {
    let _ = value;
}

fn main() {}
