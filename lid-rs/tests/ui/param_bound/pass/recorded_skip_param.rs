//! A parameter typed `#[trace(skip)]` (`RECORDED = false`). Guards
//! `ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded`: the field stays
//! exactly as reserved, `Empty`, never overwritten — true both before and
//! after the emission is wired, since `record_param` never calls
//! `span.record` when `T::RECORDED` is `false`.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// `#[trace(skip)]`: `RECORDED` is `false`, so the parameter bound's own
/// call leaves the field exactly as reserved, `Empty`.
#[derive(lid_rs::Traceable)]
#[trace(skip)]
pub struct Hidden(u32);

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(value: Hidden) -> u32 {
    value.0
}

fn main() {
    assert!(!<Hidden as lid_rs::Traceable>::RECORDED);

    let (trace, result) = lid_rs::validate::captured(|| traced(Hidden(7)));
    assert_eq!(result.expect("the traced call must not panic"), 7);

    assert_eq!(trace.spans.len(), 1, "expected exactly one span, found {:?}", trace.spans);
    let fields = &trace.spans[0].fields;
    assert!(
        !fields.iter().any(|(name, _)| name == "lid.param.value"),
        "a RECORDED = false parameter's field must stay empty: {fields:?}"
    );
}
