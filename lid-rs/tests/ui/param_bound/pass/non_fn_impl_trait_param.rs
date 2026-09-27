//! `value: impl core::fmt::Debug + lid_rs::Traceable`, called with a
//! concrete type that is both. Guards `bound_is_fn_family`'s own "not every
//! `impl`/`dyn` bound is exempt" reading: a non-`Fn`-family `impl Trait`
//! parameter is covered and recorded, not exempted — if `bound_is_fn_family`
//! wrongly treated a `Debug` bound as exempt, the field would be absent
//! instead of present.
//!
//! The parameter's own written bound names `Traceable` explicitly, the same
//! shape the cascade already gives `impl Iterator<Item = String>` and `impl
//! Runner`: an argument-position `impl Trait` desugars to an anonymous type
//! parameter checked, at the fn's own definition, against only its written
//! bounds — never against whatever a caller happens to instantiate it with.
//! `value: impl core::fmt::Debug` alone (this fixture's own earlier form)
//! cannot satisfy the recording call's own `Traceable` bound no matter what
//! any caller passes, `Traceable`-implementing or not — measured directly
//! against the reference implementation, `lld/r4b--spike @ af5c918`; the
//! earlier form's own fault was the fixture's description, not the design.
//! Unlike this document's other closure/fn-value fixtures, this fixture's
//! own assertion — that the field is actually present and carries the
//! recorded value — is genuinely red until the emission is wired (Phase 7):
//! before that, no span carries any `lid.param.*` field at all.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(value: impl core::fmt::Debug + lid_rs::Traceable) -> String {
    format!("{value:?}")
}

fn main() {
    let (trace, result) = lid_rs::validate::captured(|| traced(42_u32));
    let rendered = result.expect("the traced call must not panic");
    assert_eq!(rendered, "42");

    assert_eq!(trace.spans.len(), 1, "expected exactly one span, found {:?}", trace.spans);
    let fields = &trace.spans[0].fields;
    assert!(
        fields.iter().any(|(name, value)| name == "lid.param.value" && value == "42"),
        "a non-`Fn`-family `impl Trait` parameter must be covered and recorded: {fields:?}"
    );
}
