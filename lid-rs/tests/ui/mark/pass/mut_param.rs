mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`.
struct NotTraceable(u32);

/// `mut` is dropped from the recorded identifier: `param_identifier` reads
/// only `syn::PatIdent::ident`, the same code path a `ref` binding also
/// takes.
#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(untraced)] mut value: NotTraceable) -> u32 {
    value.0 += 1;
    value.0
}

fn main() {
    assert_eq!(traced(NotTraceable(0)), 1);

    let marks: Vec<_> = lid_rs::MARKS.iter().filter(|m| m.item == concat!(module_path!(), "::traced")).collect();
    assert_eq!(marks.len(), 1, "expected exactly one mark for `traced`, found {marks:?}");
    assert_eq!(marks[0].kind, lid_rs::MarkKind::Untraced);
    assert_eq!(marks[0].param, "value");
}
