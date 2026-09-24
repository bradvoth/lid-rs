//! Claims for the `noun_assertion` slice — a type declares itself a noun with
//! `derive(Traceable)`. Derived from `lid-rs-macros/src/noun_assertion/lld.md`.
//!
//! The slice as it stands is the derive alone: the three impls a noun needs,
//! for a struct or an enum carrying no type or const parameter; a
//! [`NOUN`](crate::vocab::Traceable::NOUN) that names the type; and a refusal
//! for every other target. The subject assertion `derive(Spec)` will emit, and
//! the burn-down that gives the workspace's subjects a noun before it lands,
//! are later work of the same slice, and nothing below is about them.
//!
//! **Three claims, cut where the derive can be wrong independently.** The
//! impls are one claim, [`TheDeriveImplementsTraceableTheSealAndNoun`]: they
//! are emitted together for whichever admitted target is given — a struct, an
//! enum, a type whose only generic parameters are lifetimes — and nothing
//! branches between those kinds for a finer claim to be cut along. What
//! [`NOUN`](crate::vocab::Traceable::NOUN) records is a second,
//! [`TheNounOfADerivedTypeIsItsBareIdentifier`]: an expansion can emit all
//! three impls and still record the module path, or the lifetime list, and be
//! wrong about that alone. The refusal is a third,
//! [`AUnionOrATypeOrConstParameterFailsToCompile`]: one rule with three
//! demonstrations — a generic struct, a generic enum, a union — the shape
//! [`NoPrimitiveIsANoun`](crate::vocab::spec::NoPrimitiveIsANoun) takes across
//! its primitives.
//!
//! **The refusal names the type as well as the rule.** Its one error is spanned
//! on the type's identifier, and its message says which rule refused the type
//! and which type it refused. A bare expectation that a fixture fails to
//! compile would be met, for the two generic fixtures, by rustc's own `E0107`
//! from an expansion whose generics disagree with its target — an error that
//! says nothing about this rule and would still fire with the refusal removed.
//! The message is what ties each fixture's failure to the rule it demonstrates,
//! and each fixture's `.stderr` pins it whole.
//!
//! **Every link has one reading.** The actor of each claim is the derive,
//! linked through the `derive@` disambiguator. The trait of the same name and
//! [`Noun`](crate::vocab::Noun) are linked through `crate::vocab`, where only
//! the trait lives, so no link here is ambiguous between the two namespaces the
//! crate root puts `Traceable` in. The seal is named in backticks and not
//! linked, as the vocab slice's claims name it: it is `#[doc(hidden)]`, so a
//! link would point at a page that is not rendered.
//!
//! **Where the claims are kept.** The derive is in `lid-rs-macros`, which links
//! into no binary and can cite nothing, so its edges are hand-authored beside
//! the crate-root re-export in `lid-rs/src/lib.rs`: the refusal is kept by
//! `noun_target`, and the other two claims by `noun_impls`, both in
//! `lid-rs-macros/src/noun_assertion/`. Every validation is a trybuild fixture
//! under `lid-rs/tests/ui/noun_assertion/`, each compiled as a package of its
//! own, so a derive that panics fails a fixture rather than this crate's build.
//!
//! **What has no claim here.** The crate-root re-export of the derive carries
//! none: a `pub use` is observed only by a path compiling, and the pass fixture
//! reaches the derive through that path. No claim reads a claim, a link or a
//! subject, which is the later assertion's; and no claim states an attribute
//! other than the derive, because the design adds none.
//!
//! Every verb below is the base lexicon's (`carry`, `be`, `fail`); every claim
//! is one sentence with one `shall` and one terminator, its actor linked in its
//! clause; none is marked free.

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
