//! A method whose receiver's own type is explicitly `NotTraceable` — the
//! same fixture type `marked_param.rs` uses, so a regression that started
//! recording the receiver would fail to compile here, not pass by accident
//! because the receiver happened to be `Traceable` too — plus one concrete,
//! covered parameter. Guards `AReceiverIsNeverRecorded`; the compile-time
//! trap (the receiver's own type) is the real guard, and the runtime
//! assertion below is a supplementary check that never toggles, since a
//! receiver is filtered out of the covered set at the AST level and never
//! gets a field name to record under in the first place.
//! `ARecordableParametersFieldIsCarriedOnTheSpan`'s own red/green proof is
//! the end-to-end validator, not this fixture, so this fixture's own
//! assertion is silent on whether `value` itself is recorded.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`: no impl exists for it anywhere in this fixture or in
/// `lid-rs` itself. The receiver's own type.
struct NotTraceable;

impl NotTraceable {
    #[lid_rs::implements(spec::FixtureClaim)]
    fn traced(&self, value: u32) -> u32 {
        value
    }
}

fn main() {
    let widget = NotTraceable;
    let (trace, result) = lid_rs::validate::captured(|| widget.traced(42));
    result.expect("the traced call must not panic");

    assert_eq!(trace.spans.len(), 1, "expected exactly one span, found {:?}", trace.spans);
    let fields = &trace.spans[0].fields;
    assert!(
        !fields.iter().any(|(name, _)| name == "lid.param.self"),
        "the receiver must never be recorded: {fields:?}"
    );
}
