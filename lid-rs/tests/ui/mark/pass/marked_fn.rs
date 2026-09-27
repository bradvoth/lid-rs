mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
#[lid(untyped_error)]
fn traced() -> Result<(), String> {
    Ok(())
}

fn main() {
    traced().unwrap();

    let marks: Vec<_> = lid_rs::MARKS.iter().filter(|m| m.item == concat!(module_path!(), "::traced")).collect();
    assert_eq!(marks.len(), 1, "expected exactly one mark for `traced`, found {marks:?}");
    assert_eq!(marks[0].kind, lid_rs::MarkKind::UntypedError);
    assert_eq!(marks[0].param, "");
}
