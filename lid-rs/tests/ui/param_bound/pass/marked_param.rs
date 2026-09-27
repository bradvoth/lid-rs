//! `#[lid(untraced)] value: NotTraceable`. Guards
//! `AMarkedParameterCarriesNoParamField`.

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
fn traced(#[lid(untraced)] value: NotTraceable) -> NotTraceable {
    value
}

fn main() {
    let (trace, result) = lid_rs::validate::captured(|| traced(NotTraceable));
    result.expect("the traced call must not panic");

    assert_eq!(trace.spans.len(), 1, "expected exactly one span, found {:?}", trace.spans);
    let fields = &trace.spans[0].fields;
    assert!(
        !fields.iter().any(|(name, _)| name == "lid.param.value"),
        "a marked parameter must never be recorded: {fields:?}"
    );
}
