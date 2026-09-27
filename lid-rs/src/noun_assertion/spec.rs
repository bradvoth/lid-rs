//! Claims for the `noun_assertion` slice — a type declares itself a noun with
//! `derive(Traceable)`, and a claim's subject is held to being one. Derived
//! from `lid-rs-macros/src/noun_assertion/lld.md`.
//!
//! The slice is two expansions, and its nineteen claims are cut between them.
//! Fourteen are the derive: the three impls a noun needs, `NOUN`'s own value,
//! a refusal for every other target, and eleven about the one type-level
//! attribute named `trace` it reads. Five are the subject assertion
//! `derive(Spec)` emits, strict, with no ramp: a claim's subject is bound on
//! [`Noun`](crate::vocab::Noun), a variant-shaped one through its owning enum;
//! a claim with no subject, or with a `trait@` or `static@` one, carries no
//! bound; and a subject whose target is not a Rust path fails to compile at the
//! claim.
//!
//! **`derive(Traceable)`'s three original claims, cut where the derive can be
//! wrong independently on any admitted target — eleven more, about the one
//! type-level attribute named `trace` it reads, are this amendment's own
//! (Where the claims are kept, below).** The impls are one claim,
//! [`TheDeriveImplementsTraceableTheSealAndNoun`]: they are emitted together
//! for whichever admitted target is given — a struct, an enum, a type whose
//! only generic parameters are lifetimes — and nothing branches between those
//! kinds for a finer claim to be cut along. What
//! [`NOUN`](crate::vocab::Traceable::NOUN) records is a second,
//! [`TheNounOfADerivedTypeIsItsBareIdentifier`]: an expansion can emit all
//! three impls and still record the module path, or the lifetime list, and be
//! wrong about that alone. The refusal is a third,
//! [`AUnionOrATypeOrConstParameterFailsToCompile`]: one rule with three
//! demonstrations — a generic struct, a generic enum, a union — the shape
//! [`NoPrimitiveIsANoun`](crate::vocab::spec::NoPrimitiveIsANoun) takes across
//! its primitives.
//!
//! **`derive(Traceable)`'s refusal names the type as well as the rule.** Its
//! one error is spanned on the type's identifier, and its message says which
//! rule refused the type and which type it refused. A bare expectation that a
//! fixture fails to compile would be met, for the two generic fixtures, by
//! rustc's own `E0107` from an expansion whose generics disagree with its
//! target — an error that says nothing about this rule and would still fire
//! with the refusal removed. The message is what ties each fixture's failure to
//! the rule it demonstrates, and each fixture's `.stderr` pins it whole.
//!
//! **The subject assertion's five claims, one per way a subject is routed.**
//! One dispatch decides, for every claim, which of four kinds its subject is,
//! and each kind is a claim: no subject at all
//! ([`AClaimWithNoSubjectCarriesNoBound`]); a subject marked `trait@` or
//! `static@` ([`ATraitOrStaticSubjectCarriesNoBound`]), whose kind rustdoc's
//! broken-link check already holds; a variant-shaped subject
//! ([`AVariantShapedSubjectCarriesItsOwningEnumsBound`]), bound on its owning
//! enum because a variant is not a type; and any other subject
//! ([`TheAssertedSubjectIsBoundOnNoun`]). A claim's *asserted target* is the
//! owning enum's path for a variant-shaped subject and the subject's own path
//! for any other. The fifth claim,
//! [`AnAssertedTargetThatIsNotARustPathFailsToCompile`], is the one case below
//! the dispatch: a target that does not parse as a Rust path, such as the text
//! of the bracketed prose link `[the store]`, cannot be asked whether it is a
//! noun at all, so it is refused at the claim struct's identifier by a message
//! naming the target. The third and fourth claims admit only a target that is
//! a Rust path, and the fifth only a subject marked neither `trait@` nor
//! `static@`, so no two of the five admit the same subject.
//!
//! **Every link has one reading.** The actor of each claim is one of the two
//! derives, `Traceable` or `Spec`, linked through the `derive@` disambiguator,
//! because the crate root puts each of those names in both the macro and the
//! type namespace. The trait `Traceable` and [`Noun`](crate::vocab::Noun) are
//! linked through `crate::vocab`, where only the traits live, and the trait
//! `Spec` is linked nowhere, so no link here is ambiguous between the two
//! namespaces. The seal is named in backticks and not linked, as the vocab
//! slice's claims name it: it is `#[doc(hidden)]`, so a link would point at a
//! page that is not rendered.
//!
//! **Where the claims are kept.** Both expansions are written in
//! `lid-rs-macros`, which links into no binary and can cite nothing, so every
//! claim's edges are hand-authored in one block beside the crate-root
//! re-exports in `lid-rs/src/lib.rs`, the subject assertion's five beside
//! `derive(Traceable)`'s three original claims — this amendment's own eleven
//! are kept as the next paragraph states. Of `derive(Traceable)`'s three
//! original claims, the refusal is kept by `noun_target` and the other two
//! by `noun_impls`. Of the trace policy's claims, `trace_record_override`
//! keeps `NoTraceAttributeCarriesNoRecordOverride`;
//! `refuse_field_or_variant_trace_attr` keeps
//! `ATraceAttributeOnAFieldOrVariantFailsToCompile`; `the_one_trace_attr`
//! keeps `ASecondTraceAttributeFailsToCompile`; `trace_policy` keeps
//! `AMalformedTraceAttributeFailsToCompile`;
//! `refuse_ineligible_fields_policy` keeps
//! `AFieldsSelectionOnAnIneligibleTargetFailsToCompile`;
//! `policy_record_override`, `fields_record_override`, `record_body` and
//! `selected_field_write` together keep
//! `TheSelectionRecordsAConstructorOfItsFields`; `policy_record_override`
//! also keeps `ARedactedTypeRecordsTheLiteralTextRedacted` and
//! `ASkippedTypeSetsRECORDEDToFalse`, beside `redact_record_override` and
//! `skip_record_override`, which keep them too; `selected_field_write` also
//! keeps `ASelectedFieldWhoseTypeIsNotRecordedIsOmitted` and
//! `ASelectedFieldThatIsNotTraceableFailsToCompile`; `record_body` also
//! keeps `AllSelectedFieldsOmittedRendersEmptyBraces`; and
//! `derive_traceable` keeps `TheDeriveImplementsTraceableTheSealAndNoun`
//! beside `noun_impls`. Of the subject
//! assertion's, `subject_emission`, the dispatch, keeps all five, since it is
//! what routes every claim to the leaf that decides it; `unbound` keeps
//! [`AClaimWithNoSubjectCarriesNoBound`] and
//! [`ATraitOrStaticSubjectCarriesNoBound`]; and `asserted_noun` keeps
//! [`AVariantShapedSubjectCarriesItsOwningEnumsBound`],
//! [`TheAssertedSubjectIsBoundOnNoun`] and
//! [`AnAssertedTargetThatIsNotARustPathFailsToCompile`]. All five of those
//! items — and this amendment's own, the paragraph above states — are in
//! `lid-rs-macros/src/noun_assertion/`. Every validation is a
//! trybuild fixture under `lid-rs/tests/ui/noun_assertion/`, each compiled as a
//! package of its own, so a derive that panics fails a fixture rather than this
//! crate's build. The subject assertion's fixtures are under
//! `lid-rs/tests/ui/noun_assertion/subject/`, and one harness over them cites
//! all five of its claims.
//!
//! **What has no claim here.** The crate-root re-export of `derive(Traceable)`
//! carries none: a `pub use` is observed only by a path compiling, and the
//! derive's own pass fixture reaches it through that path. A lifetime-generic
//! subject written without its lifetime, and an unmarked link to a function,
//! have none of their own: each is a consequence of
//! [`TheAssertedSubjectIsBoundOnNoun`] — a bound on `Noun` that holds for every
//! lifetime holds with none written, and a function is not a type — and each is
//! demonstrated by a fixture under that claim's citation. The burn-down that gives the workspace's subjects a noun
//! is a hand change, not behaviour of either expansion, and has none either.
//!
//! Every verb below is the base lexicon's (`carry`, `be`, `fail`); every claim
//! is one sentence with one `shall` and one terminator, its actor a derive
//! linked through `derive@` as the first operation link before that `shall`;
//! none is marked free.

use lid_rs::Spec;

// ---- What an admitted type receives ------------------------------------------

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable), the derive's expansion shall carry
/// an implementation of [`Traceable`](crate::vocab::Traceable) and of the seal
/// `Declared` and of [`Noun`](crate::vocab::Noun) for that type, whatever
/// lifetime parameters it carries.
#[derive(Spec)]
pub struct TheDeriveImplementsTraceableTheSealAndNoun;

/// When a struct or an enum derives [`Traceable`](derive@crate::Traceable),
/// the [`NOUN`](crate::vocab::Traceable::NOUN) the derive's expansion carries
/// for that type shall be the type's identifier, carrying neither its module
/// path nor its lifetime parameters.
#[derive(Spec)]
pub struct TheNounOfADerivedTypeIsItsBareIdentifier;

// ---- What is refused ----------------------------------------------------------

/// When [`Traceable`](derive@crate::Traceable) is derived on a union or on a
/// struct or an enum carrying a type or const parameter, compilation shall fail
/// with one error spanned on the type's identifier, whose message names that
/// identifier and states that the derive applies to structs and enums with no
/// type or const parameters.
#[derive(Spec)]
pub struct AUnionOrATypeOrConstParameterFailsToCompile;

// ---- What a claim's subject is bound on ---------------------------------------

/// When a claim carries no subject, [`Spec`](derive@crate::Spec)'s
/// expansion shall carry no bound on [`Noun`](crate::vocab::Noun).
#[derive(Spec)]
pub struct AClaimWithNoSubjectCarriesNoBound;

/// When a claim's subject carries a `trait@` or `static@` mark,
/// [`Spec`](derive@crate::Spec)'s expansion shall carry no bound of that
/// subject.
#[derive(Spec)]
pub struct ATraitOrStaticSubjectCarriesNoBound;

/// When a claim's subject is shaped as an enum variant and carries neither a
/// `trait@` nor a `static@` mark and its asserted target is a Rust path,
/// [`Spec`](derive@crate::Spec)'s expansion shall carry a bound naming the
/// variant's owning enum, not the variant, on [`Noun`](crate::vocab::Noun).
#[derive(Spec)]
pub struct AVariantShapedSubjectCarriesItsOwningEnumsBound;

/// When a claim's subject carries neither a `trait@` nor a `static@` mark
/// and is not shaped as an enum variant and its asserted target is a Rust
/// path, [`Spec`](derive@crate::Spec)'s expansion shall carry a bound naming
/// the subject's own target on [`Noun`](crate::vocab::Noun).
#[derive(Spec)]
pub struct TheAssertedSubjectIsBoundOnNoun;

// ---- What is refused, of a subject --------------------------------------------

/// When [`Spec`](derive@crate::Spec) is derived on a claim whose subject
/// carries neither a `trait@` nor a `static@` mark and whose asserted target
/// is not a Rust path, compilation shall fail with one error spanned on the
/// claim struct's identifier, whose message names the target and states that
/// a claim's subject is a Rust path.
#[derive(Spec)]
pub struct AnAssertedTargetThatIsNotARustPathFailsToCompile;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and carries no attribute named
/// `trace` anywhere on itself or a field or a variant, the derive's
/// expansion shall carry no override of `Traceable::record` or of
/// `RECORDED`.
#[derive(Spec)]
pub struct NoTraceAttributeCarriesNoRecordOverride;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and a field or an enum variant of
/// it carries an attribute named `trace`, compilation shall fail with one
/// error spanned on that field or variant.
#[derive(Spec)]
pub struct ATraceAttributeOnAFieldOrVariantFailsToCompile;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and it carries a second attribute
/// named `trace`, compilation shall fail with one error spanned on the
/// second attribute.
#[derive(Spec)]
pub struct ASecondTraceAttributeFailsToCompile;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and it carries exactly one attribute
/// named `trace` that is none of the three accepted forms `#[trace(redact)]`
/// or `#[trace(skip)]` or `#[trace(fields(a, b))]` naming one or more bare
/// identifiers (each parenthesised list in any of the three may end with
/// one trailing comma), compilation shall fail with one error spanned on
/// the attribute, whose message names the three accepted forms.
#[derive(Spec)]
pub struct AMalformedTraceAttributeFailsToCompile;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and it carries exactly one attribute
/// named `trace` that is `#[trace(fields(a, b))]` (either parenthesised
/// list may end with one trailing comma) naming one or more bare
/// identifiers and the type is not a struct with named fields,
/// compilation shall fail with one error spanned on the type's identifier,
/// whose message names the type.
#[derive(Spec)]
pub struct AFieldsSelectionOnAnIneligibleTargetFailsToCompile;

/// When a struct with named fields carrying no type or const parameter
/// derives [`Traceable`](derive@crate::Traceable) and no field or variant of
/// it carries an attribute named `trace` and its one attribute named `trace`
/// is `#[trace(fields(a, b))]` (either parenthesised list may end with one
/// trailing comma) naming at least one field whose type implements
/// `Traceable` and whose type's own `RECORDED` is `true`, the derive's
/// expansion shall carry an override of `Traceable::record` that writes,
/// in the struct's own declaration order and nothing of a field the
/// selection does not name, `{ ` before the first such field, `", "` between
/// any two such fields, each as its name followed by `: ` followed by its
/// own recorded text, and ` }` after the last.
#[derive(Spec)]
pub struct TheSelectionRecordsAConstructorOfItsFields;

/// When a struct with named fields carrying no type or const parameter
/// derives [`Traceable`](derive@crate::Traceable) and no field or variant of
/// it carries an attribute named `trace` and its one attribute named `trace`
/// is `#[trace(fields(a, b))]` (either parenthesised list may end with one
/// trailing comma) naming a field whose type implements `Traceable` and
/// whose type's own `RECORDED` is `false`, the constructor
/// [`TheSelectionRecordsAConstructorOfItsFields`] describes shall carry no
/// key and no value for that field.
#[derive(Spec)]
pub struct ASelectedFieldWhoseTypeIsNotRecordedIsOmitted;

/// When a struct with named fields carrying no type or const parameter
/// derives [`Traceable`](derive@crate::Traceable) and no field or variant of
/// it carries an attribute named `trace` and its one attribute named `trace`
/// is `#[trace(fields(a, b))]` (either parenthesised list may end with one
/// trailing comma) naming only fields whose types' own `RECORDED` is
/// `false`, the constructor
/// [`TheSelectionRecordsAConstructorOfItsFields`] describes shall carry no
/// field at all, written as the two braces alone, `{}`, with no space
/// between them.
#[derive(Spec)]
pub struct AllSelectedFieldsOmittedRendersEmptyBraces;

/// When a struct with named fields carrying no type or const parameter
/// derives [`Traceable`](derive@crate::Traceable) and no field or variant of
/// it carries an attribute named `trace` and its one attribute named `trace`
/// is `#[trace(fields(a, b))]` (either parenthesised list may end with one
/// trailing comma) naming a field whose type does not implement
/// `Traceable`, compilation shall fail, one error
/// spanned on that field's declared type and one on that field's
/// identifier.
#[derive(Spec)]
pub struct ASelectedFieldThatIsNotTraceableFailsToCompile;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and its one attribute named `trace` is
/// `#[trace(redact)]` (its parenthesised list may end with one trailing
/// comma), the derive's expansion shall carry an override of
/// `Traceable::record` that writes the literal text `[redacted]` and
/// nothing of the value.
#[derive(Spec)]
pub struct ARedactedTypeRecordsTheLiteralTextRedacted;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and its one attribute named `trace` is
/// `#[trace(skip)]` (its parenthesised list may end with one trailing
/// comma), the derive's expansion shall carry an override setting
/// `RECORDED` to `false`, and no override of `record`.
#[derive(Spec)]
pub struct ASkippedTypeSetsRECORDEDToFalse;
