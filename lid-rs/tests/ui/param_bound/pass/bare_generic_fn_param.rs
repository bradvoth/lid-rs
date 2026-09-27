//! `fn traced<F: FnMut(&str)>(handler: F)`. No real site anywhere in the
//! workspace exercises `is_closure_or_fn_value_path`'s own bare-generic-bound
//! branch; this fixture is the only guard on it.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced<F: FnMut(&str)>(mut handler: F) {
    handler("bare_generic_fn_param");
}

fn main() {
    let mut seen = None;
    let (trace, result) = lid_rs::validate::captured(|| traced(|s| seen = Some(s.to_string())));
    result.expect("the traced call must not panic");
    assert_eq!(seen.as_deref(), Some("bare_generic_fn_param"));

    assert_eq!(trace.spans.len(), 1, "expected exactly one span, found {:?}", trace.spans);
    let fields = &trace.spans[0].fields;
    assert!(
        !fields.iter().any(|(name, _)| name == "lid.param.handler"),
        "a closure/fn-value parameter must never be recorded: {fields:?}"
    );
}
