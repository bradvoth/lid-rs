//! A `SpecMeta` static naming `IMPLEMENTATIONS`, a slice of `Edge`.

use lid_rs::{SpecMeta, claim::{ClaimMeta, Language, Pattern}};

const _: () = {
    #[::lid_rs::__private::unregistered(::lid_rs::IMPLEMENTATIONS)]
    #[linkme(crate = ::lid_rs::__private::linkme)]
    static META: SpecMeta = SpecMeta {
        name: "unregistered::probe",
        file: file!(),
        line: line!(),
        claim: ClaimMeta {
            language: Language::Free,
            pattern: Pattern::Ubiquitous,
            actor: "",
            subject: "",
            verb: "",
            negated: false,
            object: "",
            owner: "",
            templates: &[],
        },
    };
};

fn main() {}
