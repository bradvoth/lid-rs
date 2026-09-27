mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced<T>(#[lid(untraced)] _value: T) {}

fn main() {
    traced(42_u32);

    let marks: Vec<_> = lid_rs::MARKS.iter().filter(|m| m.item == concat!(module_path!(), "::traced")).collect();
    assert_eq!(marks.len(), 1, "expected exactly one mark for `traced`, found {marks:?}");
    assert_eq!(marks[0].kind, lid_rs::MarkKind::Untraced);
    assert_eq!(marks[0].param, "_value");
}
