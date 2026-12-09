//! A registration static under `unregistered` compiles in the form every
//! registration is written in, `#[linkme(crate = ..)]` line included, and the
//! slice it names does not carry it. A second static, registered through
//! `linkme` itself, is the control: the same slice carries that one, so the
//! first's absence is not an empty registry's.

use lid_rs::{SpecMeta, claim::{ClaimMeta, Language, Pattern}};

/// The claim parts every probe below carries.
const NO_PARTS: ClaimMeta = ClaimMeta {
    language: Language::Free,
    pattern: Pattern::Ubiquitous,
    actor: "",
    subject: "",
    verb: "",
    negated: false,
    object: "",
    owner: "",
    templates: &[],
};

const _: () = {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[::lid_rs::__private::unregistered(::lid_rs::SPECS)]
    #[linkme(crate = ::lid_rs::__private::linkme)]
    static META: SpecMeta = SpecMeta { name: "unregistered::probe", file: file!(), line: line!(), claim: NO_PARTS };
};

const _: () = {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::SPECS)]
    #[linkme(crate = ::lid_rs::__private::linkme)]
    static META: SpecMeta = SpecMeta { name: "registered::control", file: file!(), line: line!(), claim: NO_PARTS };
};

fn main() {
    assert!(lid_rs::SPECS.iter().any(|meta| meta.name == "registered::control"), "the control is registered");
    assert!(lid_rs::SPECS.iter().all(|meta| meta.name != "unregistered::probe"), "the probe reached SPECS");
}
