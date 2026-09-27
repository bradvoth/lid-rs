//! `handler: &mut dyn FnMut(&str)`, the same shape six real `turn.rs` sites
//! already carry directly (`drive`, `acted`, `answered`, `completed`,
//! `responded`, `asked_for_tools`). Guards `transparent_wrapper`'s
//! reference-unwrap step, in this fixture set too, not only through those
//! real citations.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(handler: &mut dyn FnMut(&str)) {
    handler("reference_to_closure_param");
}

fn main() {
    let mut seen = None;
    let mut closure = |s: &str| seen = Some(s.to_string());
    let (trace, result) = lid_rs::validate::captured(|| traced(&mut closure));
    result.expect("the traced call must not panic");
    assert_eq!(seen.as_deref(), Some("reference_to_closure_param"));

    assert_eq!(trace.spans.len(), 1, "expected exactly one span, found {:?}", trace.spans);
    let fields = &trace.spans[0].fields;
    assert!(
        !fields.iter().any(|(name, _)| name == "lid.param.handler"),
        "a closure/fn-value parameter must never be recorded: {fields:?}"
    );
}
