//! Atomic claims for `derive(Traceable)` and for the bound `derive(Spec)`'s
//! expansion carries on a claim's subject — the `noun_assertion` slice's
//! companion. Both are written in `lid-rs-macros/src/noun_assertion/`; nothing
//! here has runtime behaviour.
//!
//! The claims' validations are four trybuild harnesses in this module's test
//! module, over the fixtures under `tests/ui/noun_assertion/`.

pub mod spec;

#[cfg(test)]
mod tests {
    //! Four trybuild harnesses: three for `derive(Traceable)` — its refusal,
    //! its emission, and its trace policies — and a fourth for the subject
    //! assertion `derive(Spec)`'s expansion carries.
    //!
    //! `lid-rs-macros` links into no binary and has no test of its own, and a
    //! derive applied to a type in this module would expand inside this crate's
    //! own build — so an expansion that panicked or emitted the wrong impls
    //! would break `lid-rs` itself rather than fail one test, and a claim here
    //! whose subject the assertion refuses would stop this crate compiling.
    //! Every validation is therefore a fixture under `tests/ui/noun_assertion/`,
    //! which trybuild compiles as a package of its own.
    //!
    //! Three harnesses for `derive(Traceable)` and not one: the refusal, the
    //! emission, and the trace policies are independent outcomes of the
    //! derive, and one harness over any two or more of their own directories
    //! would report a regression in any as the same failure. Check 14 is a
    //! naming rule, so the emission's harness cites both claims its one
    //! fixture demonstrates and is named for the first, and the
    //! trace-policies harness cites all eleven of its own claims and is named
    //! for `spec::TheSelectionRecordsAConstructorOfItsFields`.
    //!
    //! One harness for the subject assertion, over
    //! `tests/ui/noun_assertion/subject/`, citing all five of its claims and
    //! named for [`spec::TheAssertedSubjectIsBoundOnNoun`]. Two of the five are
    //! absences — no bound for a claim with no subject, none for a `trait@` or
    //! `static@` one — and their pass fixtures compile whether or not the
    //! assertion is wired, so they can be red only through a harness that
    //! shares the fail fixtures beside them, as the outcome slice's own harness
    //! does for its claims that carry no bound. The pass side is what compiles
    //! only because the right thing, or nothing, was bound: a claim with an
    //! actor and no subject, a `trait@` subject and a `static@` one, and the
    //! variant of an enum that derives `Traceable` — each asserting in
    //! `fn main` the subject the derive recorded, so a fixture cannot pass by
    //! reaching a different arm than the one it stands for. The fail side is
    //! what the assertion refuses: the variant of an enum that derives nothing,
    //! a type that derives nothing, a single-segment and a multi-segment
    //! unmarked link to a function, and, in a file of its own, a bracketed
    //! prose link whose text is not a Rust path.
    //!
    //! `NoTraceAttributeCarriesNoRecordOverride` is an absence, and
    //! `default.rs` passes from Phase 3 onward because no `todo!()` is
    //! reachable without an attribute named `trace`, so that claim can be red
    //! only through a harness it shares with the fail fixtures.

    use super::spec;
    use lid_rs::validates;

    /// The refusal, over the four fixtures under `tests/ui/noun_assertion/fail/`
    /// — a struct and an enum each carrying a type parameter, a struct carrying
    /// a const parameter and nothing else, and a union — each pinned to the
    /// derive's one error, spanned on the type's identifier and naming it and
    /// the rule.
    ///
    /// Between them they hold the refusal to every dimension of its rule: a
    /// check keyed to structs alone admits the generic enum, one that looked
    /// only for type parameters admits the const-parameter struct, and one that
    /// checked parameters but not the target's kind admits the union. The pin
    /// is what makes each failure the rule's own, rather than rustc's `E0107`
    /// from an expansion whose generics disagreed with its target.
    #[test]
    #[validates(spec::AUnionOrATypeOrConstParameterFailsToCompile)]
    fn a_union_or_a_type_or_const_parameter_fails_to_compile() {
        let t = trybuild::TestCases::new();
        t.compile_fail("tests/ui/noun_assertion/fail/*.rs");
    }

    /// What the derive emits for each kind of target it admits:
    /// `tests/ui/noun_assertion/pass/parts.rs`, a struct, an enum, and a struct
    /// whose only generic parameter is a lifetime, all declared one module
    /// below the fixture's crate root.
    ///
    /// The fixture's `fn main` bounds each type on `Noun`, whose supertraits
    /// are `Traceable` and the seal, so one bound holds the emission to all
    /// three impls for every admitted kind; and it asserts each type's `NOUN`
    /// equal to its bare identifier, which trybuild runs, so a derive that
    /// recorded the inner module's path or the lifetime list fails an
    /// assertion rather than agreeing by accident.
    #[test]
    #[validates(
        spec::TheDeriveImplementsTraceableTheSealAndNoun,
        spec::TheNounOfADerivedTypeIsItsBareIdentifier
    )]
    fn the_derive_implements_traceable_the_seal_and_noun() {
        let t = trybuild::TestCases::new();
        t.pass("tests/ui/noun_assertion/pass/parts.rs");
    }

    /// The trace policy: no override for a type with no attribute named
    /// `trace` anywhere; a refusal for a field, a variant, a second attribute,
    /// a malformed attribute, or a `fields(...)` selection on an ineligible
    /// target; and, for a well-formed `#[trace(redact)]`, `#[trace(skip)]` or
    /// `#[trace(fields(a, b))]`, the override each names — over the seven
    /// pass and twenty-three fail fixtures under
    /// `tests/ui/noun_assertion/trace/{pass,fail}/`.
    ///
    /// One harness over both globs, not two: `NoTraceAttributeCarriesNoRecordOverride`
    /// is an absence, and `default.rs` passes from Phase 3 onward because no
    /// `todo!()` is reachable without an attribute named `trace`, so that
    /// claim can be red only through a harness it shares with the fail
    /// fixtures. Trybuild still reports each fixture's own outcome.
    #[test]
    #[validates(
        spec::NoTraceAttributeCarriesNoRecordOverride,
        spec::ATraceAttributeOnAFieldOrVariantFailsToCompile,
        spec::ASecondTraceAttributeFailsToCompile,
        spec::AMalformedTraceAttributeFailsToCompile,
        spec::AFieldsSelectionOnAnIneligibleTargetFailsToCompile,
        spec::TheSelectionRecordsAConstructorOfItsFields,
        spec::ASelectedFieldWhoseTypeIsNotRecordedIsOmitted,
        spec::AllSelectedFieldsOmittedRendersEmptyBraces,
        spec::ASelectedFieldThatIsNotTraceableFailsToCompile,
        spec::ARedactedTypeRecordsTheLiteralTextRedacted,
        spec::ASkippedTypeSetsRECORDEDToFalse,
        spec::TheDeriveImplementsTraceableTheSealAndNoun,
    )]
    fn the_selection_records_a_constructor_of_its_fields() {
        let t = trybuild::TestCases::new();
        t.pass("tests/ui/noun_assertion/trace/pass/*.rs");
        t.compile_fail("tests/ui/noun_assertion/trace/fail/*.rs");
    }

    /// The subject assertion `derive(Spec)`'s expansion carries: nothing for a
    /// claim with no subject or a `trait@`/`static@` one; the owning enum's own
    /// bound for a variant; the target's own bound otherwise; a refusal for a
    /// target that is not a Rust path.
    #[test]
    #[validates(
        spec::AClaimWithNoSubjectCarriesNoBound,
        spec::ATraitOrStaticSubjectCarriesNoBound,
        spec::AVariantShapedSubjectCarriesItsOwningEnumsBound,
        spec::TheAssertedSubjectIsBoundOnNoun,
        spec::AnAssertedTargetThatIsNotARustPathFailsToCompile,
    )]
    fn the_asserted_subject_is_bound_on_noun() {
        let t = trybuild::TestCases::new();
        t.pass("tests/ui/noun_assertion/subject/pass/*.rs");
        t.compile_fail("tests/ui/noun_assertion/subject/fail/*.rs");
    }
}
