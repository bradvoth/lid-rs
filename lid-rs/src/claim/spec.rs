//! Claims for the controlled-language slice. Derived from
//! `lid-rs-macros/src/claim/lld.md`.
//!
//! The implementing code is the `Spec` derive and the `validates` attribute in
//! `lid-rs-macros`, a proc-macro crate that links into no target binary and
//! therefore cannot carry citations itself; its implementation edges are
//! hand-authored at the re-export site in `lid-rs`'s crate root, and the types
//! its output names live in the companion module `lid_rs::claim`.
//!
//! These claims are the first written in the language they describe: one
//! sentence, one `shall`, an actor or a subject named by an intra-doc link, a
//! verb the base lexicon defines, and — for a verb whose template binds
//! `{object}` or `{owner}` — the response object named by a link too. A claim
//! about the derive names the derive macro as its actor, through the `derive@`
//! disambiguator that both tells it from the trait of the same name and marks
//! the link as an operation. A claim about check 14 names the `validates`
//! attribute as its actor the same way, through `macro@`: it is the operation
//! whose expansion compares the name and emits the assertion that check ends
//! in, and README §3.5 marks every actor.
//!
//! Nine names this file once carried stand beside the claims that succeed
//! them as `#[deprecated]` type aliases, each pointing at the live claim and
//! never at another alias — the same claim's own new name for a rename, or
//! the nearest surviving fact for a retirement with none. An alias registers
//! no claim, so the graph sees only the claim it points at; every citation of
//! a retired name warns with its replacement, and those citations are the
//! later phases' work list.

use lid_rs::Spec;

// ---- The language: one sentence, one modal ----------------------------------

/// When a struct deriving [`Spec`](derive@crate::Spec) carries several doc
/// lines, its claim shall be those lines joined by single spaces and trimmed.
#[derive(Spec)]
pub struct TheClaimIsTheDocLinesJoined;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) does not
/// end with a period, compilation shall fail naming the missing period.
#[derive(Spec)]
pub struct AClaimWithoutATerminatorFailsToCompile;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) holds a
/// period or a question mark or an exclamation mark outside backticks before
/// its final period, compilation shall fail naming the second terminator.
#[derive(Spec)]
pub struct ASecondTerminatorFailsToCompile;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) holds
/// `shall` outside backticks a number of times other than once, compilation
/// shall fail naming the count found.
#[derive(Spec)]
pub struct AModalCountOtherThanOneFailsToCompile;

// ---- The pattern, from the opener -------------------------------------------

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) opens with
/// `When` or `If` or `While` or `Where` in any case, its
/// [`ClaimMeta`](crate::claim::ClaimMeta) shall carry the
/// [`Pattern`](crate::claim::Pattern) that opener names: event-driven,
/// unwanted, state-driven, or optional.
#[derive(Spec)]
pub struct TheOpenerDecidesThePattern;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) opens with
/// any word other than the four openers, its
/// [`ClaimMeta`](crate::claim::ClaimMeta) shall carry
/// [`Pattern::Ubiquitous`](crate::claim::Pattern::Ubiquitous).
#[derive(Spec)]
pub struct AnyOtherOpenerIsUbiquitous;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) opens with
/// `When` or `While` or `Where` in any case, its clause shall be the words from
/// the opener up to the first comma outside backticks.
#[derive(Spec)]
pub struct TheClauseIsTheWordsUpToTheFirstCommaOutsideBackticks;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) opens with
/// `If` in any case, its clause shall be the words from the opener up to the
/// first `, then` outside backticks.
#[derive(Spec)]
pub struct AnIfClauseIsTheWordsUpToCommaThen;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) opens with
/// one of the four openers and does not close its clause as that pattern
/// requires, compilation shall fail naming the opener and the expected `,` or
/// `, then`.
#[derive(Spec)]
pub struct AnUnclosedClauseFailsToCompile;

// ---- The parts, and which of them must be links -----------------------------

/// When a link in the claim of a struct deriving [`Spec`](derive@crate::Spec)
/// carries a parenthesised path, the target the derive records for it shall be
/// that path, read to the `)` that closes it, less its disambiguator and its
/// `()` or `!`.
#[derive(Spec)]
pub struct ALinkWithAPathTargetsThePathLessItsMarks;

/// The name [`ALinkWithAPathTargetsThePathLessItsMarks`] carried while a
/// parenthesised target was recorded as written: cut at its first `)`, with its
/// disambiguator and its `()` or `!` kept. The alias registers no claim, so the
/// graph sees only the claim it points at; every citation of this name warns
/// with its replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by ALinkWithAPathTargetsThePathLessItsMarks"]
pub type ALinkWithAPathTargetsThePath = ALinkWithAPathTargetsThePathLessItsMarks;

/// When a link in the claim of a struct deriving [`Spec`](derive@crate::Spec)
/// is a backticked name in brackets with no parenthesised path, the target the
/// derive records for it shall be the backticked name less its `()` or `!` and
/// its disambiguator.
#[derive(Spec)]
pub struct ABareLinkTargetsItsBacktickedTextLessItsMarks;

/// The name [`ABareLinkTargetsItsBacktickedTextLessItsMarks`] carried while a
/// backticked target was recorded as written, with its `()` or `!` and its
/// disambiguator kept. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its replacement,
/// and those citations are the later phases' work list.
#[deprecated = "replaced by ABareLinkTargetsItsBacktickedTextLessItsMarks"]
pub type ABareLinkTargetsItsBacktickedText = ABareLinkTargetsItsBacktickedTextLessItsMarks;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) holds a `[`
/// inside backticks, the derive shall not carry a link opened by it.
#[derive(Spec)]
pub struct ABracketInsideBackticksOpensNoLink;

/// When a link's target in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) opens with lower-case letters and `@`, the
/// target the derive records for it shall not carry those letters or that `@`.
#[derive(Spec)]
pub struct ADisambiguatorIsNotPartOfTheTarget;

/// When a link's target in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) ends in `()` or `!`, the target the derive
/// records for it shall not carry that `()` or `!`.
#[derive(Spec)]
pub struct ACallOrMacroSuffixIsNotPartOfTheTarget;

/// The name [`TheActorIsTheFirstOperationLinkInTheHead`] carried while the
/// first link in the head, whatever role it filled, was recorded as the
/// trigger. The alias registers no claim, so the graph sees only the claim it
/// points at; every citation of this name warns with its replacement, and
/// those citations are the later phases' work list.
#[deprecated = "replaced by TheActorIsTheFirstOperationLinkInTheHead"]
pub type TheTriggerIsTheFirstLinkInTheClause = TheActorIsTheFirstOperationLinkInTheHead;

/// The name [`TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation`]
/// carried while a ubiquitous claim's one link, whatever role it filled, was
/// recorded as the trigger. The alias registers no claim, so the graph sees
/// only the claim it points at; every citation of this name warns with its
/// replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation"]
pub type AUbiquitousTriggerIsTheFirstLinkInTheSubject =
    TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) parses, the
/// `actor` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be the target of
/// the first link before `shall` whose written target opens with `fn@`,
/// `derive@`, `macro@` or `method@`, and empty where there is none.
#[derive(Spec)]
pub struct TheActorIsTheFirstOperationLinkInTheHead;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) parses, the
/// `subject` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be the target
/// of the first link in its clause whose written target opens with none of
/// `fn@`, `derive@`, `macro@` and `method@`, a ubiquitous claim's clause being
/// its words before `shall`, and empty where there is none.
#[derive(Spec)]
pub struct TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) holds
/// neither a link that would be its actor nor a link that would be its subject,
/// compilation shall fail naming the words before `shall`.
#[derive(Spec)]
pub struct AClaimWithNeitherActorNorSubjectFailsToCompile;

/// The name [`AClaimWithNeitherActorNorSubjectFailsToCompile`] carried while a
/// claim's one required link was its trigger, sought in the clause alone, so an
/// operation link outside the clause did not suffice. The alias registers no
/// claim, so the graph sees only the claim it points at; every citation of this
/// name warns with its replacement, and those citations are the later phases'
/// work list.
#[deprecated = "replaced by AClaimWithNeitherActorNorSubjectFailsToCompile"]
pub type ATriggerClauseWithoutALinkFailsToCompile = AClaimWithNeitherActorNorSubjectFailsToCompile;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) parses,
/// the `verb` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be the
/// first word after `shall` other than `not`, lower-cased.
#[derive(Spec)]
pub struct TheVerbIsTheFirstWordAfterTheModal;

/// When `not` stands between `shall` and the verb in the claim of a struct
/// deriving [`Spec`](derive@crate::Spec), the `negated` field of its
/// [`ClaimMeta`](crate::claim::ClaimMeta) shall be `true`.
#[derive(Spec)]
pub struct NotBeforeTheVerbIsRecordedAsNegation;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has a template that binds `{object}` or
/// `{owner}`, the `object` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall
/// be the target of the first link after the verb.
#[derive(Spec)]
pub struct AnObjectIsTheFirstLinkAfterAVerbThatBindsOne;

/// The name [`AnObjectIsTheFirstLinkAfterAVerbThatBindsOne`] carried while
/// every verb recorded the first link after it as its object, whatever its
/// templates bound. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its replacement,
/// and those citations are the later phases' work list.
#[deprecated = "replaced by AnObjectIsTheFirstLinkAfterAVerbThatBindsOne"]
pub type TheObjectIsTheFirstLinkAfterTheVerb = AnObjectIsTheFirstLinkAfterAVerbThatBindsOne;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has no template that binds `{object}` or
/// `{owner}`, the `object` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall
/// be empty whatever follows the verb.
#[derive(Spec)]
pub struct AVerbBindingNoPlaceholderRecordsTheEmptyObject;

/// The name [`AVerbBindingNoPlaceholderRecordsTheEmptyObject`] carried while a
/// behaviour verb's object was empty only where no link followed the verb. The
/// alias registers no claim, so the graph sees only the claim it points at;
/// every citation of this name warns with its replacement, and those citations
/// are the later phases' work list.
#[deprecated = "replaced by AVerbBindingNoPlaceholderRecordsTheEmptyObject"]
pub type NoLinkAfterABehaviourVerbLeavesTheObjectEmpty =
    AVerbBindingNoPlaceholderRecordsTheEmptyObject;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has a template that binds `{owner}`, the
/// `owner` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be the `object`
/// target with its last segment removed, as written.
#[derive(Spec)]
pub struct AFailureVerbsOwnerIsItsObjectLessTheLastSegment;

/// The name [`AFailureVerbsOwnerIsItsObjectLessTheLastSegment`] carried while
/// an owner was recorded for any object ending in two capitalised segments,
/// whatever its verb. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its replacement,
/// and those citations are the later phases' work list.
#[deprecated = "replaced by AFailureVerbsOwnerIsItsObjectLessTheLastSegment"]
pub type TheOwnerIsTheObjectTargetWithItsLastSegmentRemoved =
    AFailureVerbsOwnerIsItsObjectLessTheLastSegment;

/// When the `object` target in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) does not end in two capitalised segments, the
/// `owner` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be empty.
#[derive(Spec)]
pub struct TheOwnerIsEmptyForAnObjectWithoutAVariant;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has no template that binds `{owner}`, the
/// `owner` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be empty.
#[derive(Spec)]
pub struct AVerbBindingNoOwnerRecordsTheEmptyOwner;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has a template that binds `{object}` and none
/// that binds `{owner}` and no link follows the verb, compilation shall fail
/// naming the verb.
#[derive(Spec)]
pub struct AVerbBindingObjectWithoutAnObjectLinkFailsToCompile;

/// The name [`AVerbBindingObjectWithoutAnObjectLinkFailsToCompile`] carried
/// while every template other than `*` required an object link, `emit`'s and
/// `log`'s among them. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its replacement,
/// and those citations are the later phases' work list.
#[deprecated = "replaced by AVerbBindingObjectWithoutAnObjectLinkFailsToCompile"]
pub type AShapeVerbWithoutAnObjectLinkFailsToCompile =
    AVerbBindingObjectWithoutAnObjectLinkFailsToCompile;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has a template that binds `{owner}` and the
/// first link after the verb is absent or targets no Rust path ending in two
/// capitalised segments, compilation shall fail naming the verb.
#[derive(Spec)]
pub struct AFailureVerbWithoutAVariantObjectFailsToCompile;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) is one the lexicon does not define,
/// compilation shall fail naming the verb and the files the lexicon was read
/// from.
#[derive(Spec)]
pub struct AnUndefinedVerbFailsToCompile;

// ---- Prohibited terms -------------------------------------------------------

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) holds a
/// term of the built-in vague-term list as a whole word or phrase outside
/// backticks in any case, compilation shall fail naming the term.
#[derive(Spec)]
pub struct AProhibitedTermFailsToCompile;

// ---- What the derive rejects: the order --------------------------------------

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) breaks
/// more than one rule of the language, compilation shall fail naming only the
/// first broken rule in the order check 13 states.
#[derive(Spec)]
pub struct TheFirstFailingRuleIsReported;

// ---- What the derive records -------------------------------------------------

/// When a unit struct derives [`Spec`](derive@crate::Spec), the derive's
/// expansion shall carry its [`ClaimMeta`](crate::claim::ClaimMeta) inside the
/// [`SpecMeta`](crate::SpecMeta) registration it places in
/// [`SPECS`](crate::SPECS).
#[derive(Spec)]
pub struct TheRegistrationCarriesTheClaimsParts;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) parses,
/// the `language` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be
/// [`Language::Controlled`](crate::claim::Language::Controlled).
#[derive(Spec)]
pub struct AParsedClaimIsControlled;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has a signature template list, the
/// `templates` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be that
/// list as the lexicon writes it, unmatched against any signature.
#[derive(Spec)]
pub struct AShapeVerbsTemplatesAreRecordedAsWritten;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has the signature `*`, the `templates` of its
/// [`ClaimMeta`](crate::claim::ClaimMeta) shall be `["*"]`.
#[derive(Spec)]
pub struct ABehaviourVerbRecordsTheStarTemplate;

// ---- E1's key: the verbs that bind `{owner}` ---------------------------------
//
// E1 (check 21) is the const block bounding a claim's owner on `Outcome`, which
// the outcome slice designs. Which claims carry it is decided here, by the
// verb: only a verb whose template binds `{owner}` records an owner, and the
// bound follows the owner whatever the claim's pattern.

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has a template that binds `{owner}`, the
/// derive's expansion shall carry a const block bounding the claim's `owner` on
/// [`Outcome`](crate::outcome::Outcome), whatever the claim's
/// [`Pattern`](crate::claim::Pattern).
#[derive(Spec)]
pub struct AFailureVerbCarriesTheOutcomeBoundWhateverThePattern;

/// When the verb in the claim of a struct deriving
/// [`Spec`](derive@crate::Spec) has no template that binds `{owner}`, the
/// derive's expansion shall not carry a const block bounding an owner on
/// [`Outcome`](crate::outcome::Outcome), whatever the claim's
/// [`Pattern`](crate::claim::Pattern) and whatever its links name.
#[derive(Spec)]
pub struct AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound;

// ---- The validator's name: check 14 -----------------------------------------

/// When [`validates`](macro@crate::validates) expands on a test fn whose
/// identifier neither is the `snake_case` of any cited path's last segment nor
/// begins with that name followed by `_` while a cited claim carries no
/// `#[lid(free)]`, compilation shall fail naming the expected name for the
/// first cited claim.
#[derive(Spec)]
pub struct AMisnamedValidatorFailsToCompile;

/// When [`validates`](macro@crate::validates) expands on a test fn whose
/// identifier is the `snake_case` of a cited path's last segment followed by
/// `_` and a suffix, compilation shall not fail on the name.
#[derive(Spec)]
pub struct ASuffixedValidatorNameIsAdmitted;

/// When [`validates`](macro@crate::validates) expands on a test fn citing
/// several claims whose identifier is the `snake_case` of one that is not the
/// first, compilation shall not fail on the name.
#[derive(Spec)]
pub struct AValidatorIsNamedForAnyOneCitedClaim;

/// When [`validates`](macro@crate::validates) expands on a test fn whose
/// identifier is the `snake_case` of a cited path's last segment or begins with
/// that name followed by `_`, the expansion shall not carry an assertion over
/// the cited claims' [`FREE`](crate::Spec::FREE).
#[derive(Spec)]
pub struct AnAdmittedNameCarriesNoAssertion;

/// When [`validates`](macro@crate::validates) expands on a test fn whose every
/// cited claim carries `#[lid(free)]`, compilation shall not fail on the name,
/// whatever the fn's identifier.
#[derive(Spec)]
pub struct AValidatorCitingOnlyFreeClaimsIsNotHeldToTheName;

/// When [`validates`](macro@crate::validates) derives the `snake_case` name of
/// a cited path's last segment, the name shall be the identifier's words
/// lower-cased and joined by `_`, a word starting at each capital that a
/// lower-case letter follows, so `GainALibrary` is `gain_a_library`.
#[derive(Spec)]
pub struct SnakeCaseStartsAWordAtACapitalBeforeALowerCaseLetter;

/// When [`validates`](macro@crate::validates) derives the `snake_case` name of
/// a cited path's last segment holding a run of capitals that no lower-case
/// letter follows, that run shall be one word of the name, so `HTTPServer` is
/// `http_server`.
#[derive(Spec)]
pub struct SnakeCaseKeepsARunOfCapitalsAsOneWord;

/// When [`validates`](macro@crate::validates) derives the `snake_case` name of
/// a cited path's last segment holding a digit, that digit shall be part of the
/// word before it, so `Phase7Runs` is `phase7_runs`.
#[derive(Spec)]
pub struct SnakeCaseKeepsADigitWithTheWordBeforeIt;

// ---- The ramp ----------------------------------------------------------------

/// When a struct deriving [`Spec`](derive@crate::Spec) carries `#[lid(free)]`,
/// the derive's expansion shall not fail on its claim, whatever the claim's
/// text.
#[derive(Spec)]
pub struct AFreeClaimCompilesWhateverItsText;

/// When a struct deriving [`Spec`](derive@crate::Spec) carries `#[lid(free)]`,
/// the derive's expansion shall carry a [`ClaimMeta`](crate::claim::ClaimMeta)
/// whose `language` is [`Language::Free`](crate::claim::Language::Free), whose
/// `pattern` is [`Pattern::Ubiquitous`](crate::claim::Pattern::Ubiquitous), and
/// whose every other part is empty.
#[derive(Spec)]
pub struct AFreeClaimRecordsEmptyParts;

/// When a unit struct derives [`Spec`](derive@crate::Spec), the
/// [`FREE`](crate::Spec::FREE) the derive's expansion carries shall be the
/// presence of `#[lid(free)]` on that struct.
#[derive(Spec)]
pub struct TheFreeConstRecordsTheMark;

/// When a struct deriving [`Spec`](derive@crate::Spec) carries a `#[lid(…)]`
/// attribute whose content is anything but the word `free`, the derive's
/// expansion shall fail naming the content.
#[derive(Spec)]
pub struct TheMarkTakesOnlyTheWordFree;

/// When [`free`](fn@crate::claim::free) is called, it shall carry each
/// [`SpecMeta`](crate::SpecMeta) in [`SPECS`](crate::SPECS) whose language is
/// `Free`, in registry order.
#[derive(Spec)]
pub struct FreeEnumeratesTheMarkedClaims;

/// When `free_in` is given a slice of [`SpecMeta`](crate::SpecMeta), it shall
/// carry each entry of that slice whose language is `Free`, in the slice's
/// order.
#[derive(Spec)]
pub struct FreeInCarriesTheFreeEntriesOfTheGivenSlice;

// ---- The lexicon: base, project, and the walk ---------------------------------

/// When a struct deriving [`Spec`](derive@crate::Spec) is built where no
/// project lexicon is found, the lexicon the derive executes shall be the
/// base compiled into `lid_rs_macros` alone.
#[derive(Spec)]
pub struct TheBaseLexiconIsCompiledIntoTheDerive;

/// When the project lexicon read for a struct deriving
/// [`Spec`](derive@crate::Spec) defines a verb the base does not, that verb
/// shall be admitted with the project's templates.
#[derive(Spec)]
pub struct AProjectVerbAddsToTheBase;

/// When the project lexicon read for a struct deriving
/// [`Spec`](derive@crate::Spec) defines a verb the base also defines, the
/// templates admitted for that verb shall be the project's alone.
#[derive(Spec)]
pub struct AProjectVerbReplacesTheBasesWhole;

/// When the claim of a struct deriving [`Spec`](derive@crate::Spec) holds a
/// term the project lexicon's `extra` supplies as a whole word or phrase
/// outside backticks in any case, compilation shall fail naming the term and
/// that lexicon file.
#[derive(Spec)]
pub struct AProjectExtraFailsToCompileNamingTheLexiconFile;

/// When a struct deriving [`Spec`](derive@crate::Spec) is built with a
/// `CARGO_MANIFEST_DIR`, the project lexicon shall be the first
/// `docs/intent/lexicon.toml` found in that directory or its ancestors.
#[derive(Spec)]
pub struct AMemberFindsItsWorkspacesLexicon;

/// When the walk up from `CARGO_MANIFEST_DIR` for a struct deriving
/// [`Spec`](derive@crate::Spec) has examined a directory whose `Cargo.toml`
/// has a line that is exactly `[workspace]`, it shall stop there.
#[derive(Spec)]
pub struct TheWalkStopsAtAWorkspaceManifest;

/// When the walk up from `CARGO_MANIFEST_DIR` for a struct deriving
/// [`Spec`](derive@crate::Spec) would move to a directory holding no
/// `Cargo.toml`, it shall stop there without a project lexicon.
#[derive(Spec)]
pub struct TheWalkStopsBelowADirectoryWithoutAManifest;

/// When a project lexicon is read for a struct deriving
/// [`Spec`](derive@crate::Spec), the derive's expansion shall carry a
/// `const _: &str = include_str!(…)` of that file's path, so that editing the
/// file rebuilds the claim.
#[derive(Spec)]
pub struct TheProjectLexiconIsIncludedInTheExpansion;

// ---- The lexicon: the format, and what a file outside it does -----------------

/// When the lexicon file read for a struct deriving
/// [`Spec`](derive@crate::Spec) holds a line that is none of the subset's
/// forms, compilation of every claim in the crate shall fail naming the file
/// and the line.
#[derive(Spec)]
pub struct ALexiconLineOutsideTheSubsetFailsEveryDerive;

/// When the lexicon file read for a struct deriving
/// [`Spec`](derive@crate::Spec) holds a verb with `def` or `signature`
/// missing or repeated, compilation of every claim in the crate shall fail
/// naming the file, the verb, and the key.
#[derive(Spec)]
pub struct AVerbMissingOrRepeatingAKeyFailsEveryDerive;

/// When the lexicon file read for a struct deriving
/// [`Spec`](derive@crate::Spec) holds a key other than `def` and `signature`
/// under a verb or other than `extra` under `[prohibited]`, compilation of
/// every claim in the crate shall fail naming the file and the key.
#[derive(Spec)]
pub struct AnUnknownLexiconKeyFailsEveryDerive;

/// When the lexicon file read for a struct deriving
/// [`Spec`](derive@crate::Spec) names one verb twice, compilation of every
/// claim in the crate shall fail naming the file and the verb.
#[derive(Spec)]
pub struct AVerbNamedTwiceFailsEveryDerive;

/// When the lexicon file read for a struct deriving
/// [`Spec`](derive@crate::Spec) gives `extra` twice under `[prohibited]`,
/// compilation of every claim in the crate shall fail naming the file and the
/// key.
#[derive(Spec)]
pub struct ExtraGivenTwiceFailsEveryDerive;

/// When the lexicon file read for a struct deriving
/// [`Spec`](derive@crate::Spec) holds a template that does not begin with
/// `->` or whose braces are unbalanced or whose placeholder is neither
/// `{object}` nor `{owner}`, compilation of every claim in the crate shall
/// fail naming the file, the verb, and the template.
#[derive(Spec)]
pub struct AMalformedTemplateFailsEveryDerive;
