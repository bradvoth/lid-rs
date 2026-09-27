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
fn traced(#[lid(untraced)] _value: &NotTraceable) {}

fn main() {
    traced(&NotTraceable);

    let marks: Vec<_> = lid_rs::MARKS.iter().filter(|m| m.item == concat!(module_path!(), "::traced")).collect();
    assert_eq!(marks.len(), 1, "expected exactly one mark for `traced`, found {marks:?}");
    assert_eq!(marks[0].kind, lid_rs::MarkKind::Untraced);
    assert_eq!(marks[0].param, "_value");
}
