//! The companion of the controlled-language slice: the types a claim's
//! registration names, and the tests that exercise the derive. The design is
//! `lid-rs-macros/src/claim/lld.md`.
//!
//! A claim is written in a controlled language — one sentence, one `shall`, a
//! pattern from its opener, a verb the lexicon defines — and `derive(Spec)`
//! executes that language at the struct that carries it. What the derive reads
//! lands here, in [`ClaimMeta`], so that a later check can ask whether the code
//! keeps what the claim says rather than only whether the claim is cited.
//!
//! The derive itself is in `lid-rs-macros`, which links into no binary: it
//! registers nothing and can cite nothing, so its implementation edges are
//! hand-authored at the re-export in this crate's root.

use crate::registry::SpecMeta;
use lid_rs::{Traceable, implements};

/// The five patterns a claim's opener names, as an enum a registration can
/// name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
pub enum Pattern {
    /// `When …,` — the claim is triggered by an event.
    EventDriven,
    /// `If …, then` — the claim is triggered by an unwanted condition.
    Unwanted,
    /// `While …,` — the claim holds while a state does.
    StateDriven,
    /// `Where …,` — the claim holds where a feature is present.
    Optional,
    /// Any other opener: the claim holds unconditionally. Also the pattern
    /// recorded for a claim marked free of the language, which has no opener to
    /// read.
    Ubiquitous,
}

/// Whether a claim's parts were read from the controlled language, or the claim
/// was marked free of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
pub enum Language {
    /// The claim parsed: every part of its [`ClaimMeta`] is the derive's
    /// reading of the sentence.
    Controlled,
    /// The claim carries `#[lid(free)]`, and no rule of the language but the
    /// unit-struct rule was applied to it. The registry counts these, and
    /// [`free`] enumerates them: they are the ramp, and the burn-down is per
    /// slice.
    Free,
}

/// The parts `derive(Spec)` extracted from one claim: the `claim` field of
/// every [`SpecMeta`].
///
/// Every field is a literal or an enum, because a registration is a `static`.
/// A part the claim does not carry — the object of a behaviour verb, the owner
/// of an object that names no variant — is empty rather than absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimMeta {
    /// [`Language::Controlled`] for a parsed claim, [`Language::Free`] for a
    /// marked one.
    pub language: Language,
    /// The pattern the opener named; [`Pattern::Ubiquitous`] for a free claim.
    pub pattern: Pattern,
    /// The trigger link's target as written, or empty. Transitional: kept
    /// stripped of its marks until step 5 splits it into `actor` and
    /// `subject`.
    pub trigger: &'static str,
    /// The actor's target with its marks stripped, or empty: the operation
    /// the claim is about, marked `fn@`, `derive@`, `macro@`, or `method@` in
    /// the claim's sentence.
    pub actor: &'static str,
    /// The subject's target with its marks stripped, or empty: an
    /// operation-unprefixed link to a `Noun`.
    pub subject: &'static str,
    /// The verb, lower-cased, or empty.
    pub verb: &'static str,
    /// Whether `not` stood between the modal and the verb.
    pub negated: bool,
    /// The response object's target as written, or empty.
    pub object: &'static str,
    /// The response object's target with its last segment removed, as written,
    /// or empty. A template's `{owner}` binds to its last segment, which is the
    /// name a signature spells.
    pub owner: &'static str,
    /// The verb's templates as the lexicon writes them, unmatched against any
    /// signature; `["*"]` for a behaviour verb, empty for a free claim.
    pub templates: &'static [&'static str],
}

/// The registered claims marked `#[lid(free)]`, from [`SPECS`](crate::SPECS),
/// in registry order.
///
/// The exemption from the controlled language is the one thing the registry
/// counts: this is the enumeration a test asserts against, and the number that
/// says how far a project is from having none.
#[implements(spec::FreeEnumeratesTheMarkedClaims, spec::FreeInCarriesTheFreeEntriesOfTheGivenSlice)]
pub fn free() -> impl Iterator<Item = &'static SpecMeta> {
    free_in(&crate::SPECS).into_iter()
}

/// The entries of a given slice of registrations marked `#[lid(free)]`, in the
/// slice's order.
///
/// The leaf [`free`] composes over [`SPECS`](crate::SPECS): taking the slice as
/// an argument is what lets a test witness a marked claim being enumerated
/// without one still being marked in the live registry.
#[implements(spec::FreeInCarriesTheFreeEntriesOfTheGivenSlice)]
pub fn free_in(specs: &[SpecMeta]) -> Vec<&SpecMeta> {
    specs.iter().filter(|meta| is_free(meta)).collect()
}

/// Whether a registration's claim was marked free of the controlled language.
///
/// The one question [`free`] asks of each entry, and the one the burn-down is
/// counted by: a claim is either the derive's reading of a sentence or an
/// exemption from reading it, and [`Language`] is where the derive says which.
fn is_free(meta: &SpecMeta) -> bool {
    meta.claim.language == Language::Free
}

#[cfg(test)]
mod tests {
    //! The demonstrations of check 13 and check 14, and the enumeration of the
    //! ramp.
    //!
    //! Two mechanisms, because one cannot reach a project lexicon. trybuild
    //! compiles every fixture as a bin of one package it generates, whose parent
    //! directory holds no `Cargo.toml`: the walk from such a fixture examines one
    //! directory that has no `docs/intent/lexicon.toml` and stops at its parent
    //! for want of a manifest, so a lexicon file placed beside a trybuild fixture
    //! is never read and every trybuild fixture answers to the base alone. Every
    //! rule the base can break is therefore demonstrated by
    //! `tests/ui/claim/{fail,pass}`, and every rule about which lexicon governs
    //! by the fixture workspace under `tests/ui/claim/lexicon`, whose members are
    //! real crates in real directories.
    //!
    //! Each harness cites every claim its fixtures demonstrate, so the claims
    //! whose response is that something compiles share a validator with the
    //! siblings that fail — the cost the LLD names, and what makes them red
    //! before the derive enforces anything.

    use super::{ClaimMeta, Language, Pattern, free, free_in};
    use super::spec;
    use crate::{SPECS, SpecMeta, validates};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// Check 13 and check 14 against the base lexicon: the fixtures under
    /// `tests/ui/claim/`, whose compilation is the assertion and whose `.stderr`
    /// files pin the words each rule names.
    ///
    /// The failing fixtures break one rule apiece — a missing terminator and a
    /// second one that is a period, a question mark, and an exclamation mark in
    /// turn, the modal count, an opener whose clause is unclosed or closes after
    /// the modal, a claim naming neither an actor nor a subject (a clause or a
    /// ubiquitous head with no link, a ubiquitous head whose only link stands
    /// after the modal, and a noun in the ‹system› slot of a `When` claim whose
    /// clause holds no link), a verb binding `{object}` with no object link, a
    /// failure verb whose object is a type rather than a variant, a failure
    /// verb's claim over an enum that derives no `Outcome` — once event-driven,
    /// once with its object marked `variant@` — a verb the base does not define,
    /// a vague term of the built-in list plain and capitalised and two words
    /// long, the first-failure ordering, a `#[lid(…)]` that is not `free`, and
    /// five misnamed validators, the last of them citing two claims so that the
    /// name the message expects is the first cited claim's.
    ///
    /// Three of those `.stderr` files hold more than the rule's name. A claim
    /// spanning two doc lines is quoted in its message as the lines trimmed and
    /// joined by single spaces, which is where the joining rule is observed
    /// rather than only relied on; the ubiquitous head whose only link stands
    /// after the modal is where *before `shall`* is separated from *anywhere in
    /// the sentence*, since taking the first link of the whole sentence would
    /// compile it; and the noun in the slot of a `When` claim is where a subject
    /// sought in the clause is separated from one sought in the whole head,
    /// since seeking it in the head would compile that claim with `Store` as its
    /// subject.
    ///
    /// The passing ones assert what the derive recorded in their own `fn main`,
    /// which trybuild runs: the `ClaimMeta` of each claim through `SPECS`, and —
    /// for the validator names — the edges `validates` left in `VALIDATIONS`,
    /// which is what says a name was read and admitted rather than never read.
    /// Among them is a claim whose words open with terms of the vague-term list
    /// without being them, which is the whole-word qualifier: a matcher looking
    /// for a term as a substring rejects it and fails here.
    ///
    /// The roles are read in `pass/roles.rs`: an actor under each of the four
    /// operation marks, an actor in the ‹system› slot that is also the claim's
    /// trigger, a `struct@` subject, an unmarked subject after an actor, and a
    /// `()` in the head that marks no actor. The same fixture strips every mark
    /// from what it records — a disambiguator, a parenthesised `()`, a
    /// backticked `()` and `!` — and holds a `[` inside backticks before the
    /// claim's link, which must open none. The object's three forms are read
    /// in `pass/forms.rs` and `pass/parts.rs`: a verb binding no placeholder
    /// records no object and no owner whatever follows it, a verb binding
    /// `{object}` records its type and no owner even where that type's path
    /// ends in two capitalised segments, and a failure verb records its
    /// variant and the owner, from a `variant@`-marked link as from a bare one.
    /// Both failure claims are event-driven, and the one in `pass/forms.rs`
    /// must register a claimed owner, since the bound follows the verb whatever
    /// the pattern.
    ///
    /// Three of the passing fixtures are about the const assertion check 14's
    /// exemption is made of. One reads `Spec::FREE` for a marked claim and an
    /// unmarked one, which is what tells a const that records the mark from a
    /// const that is `true` for every claim. One carries a correctly named
    /// validator of a *held* claim, where the assertion is not emitted at all:
    /// its compilation is the observation, since an assertion over a held
    /// claim's `FREE` is false and would fail it. One carries a deliberately
    /// misnamed validator citing only claims that carry `#[lid(free)]`, and is
    /// the fixture whose passing is the whole of its point — read against the
    /// same misnaming over held claims in `fail/validator.rs`, which is what
    /// bounds the rule from the other side. The claims of every fixture about
    /// the name stay held, except those the exemption is demonstrated over: the
    /// mark is what switches the rule off, so marking them would leave it
    /// unexercised with nothing going red.
    ///
    /// No fixture fn carries `#[test]`: trybuild compiles a fixture as a
    /// `[[bin]]` with no `--test`, where rustc's built-in `test` attribute
    /// removes the item it decorates before the attributes under it expand.
    #[test]
    #[validates(
        spec::TheRegistrationCarriesTheClaimsParts,
        spec::TheClaimIsTheDocLinesJoined,
        spec::AClaimWithoutATerminatorFailsToCompile,
        spec::ASecondTerminatorFailsToCompile,
        spec::AModalCountOtherThanOneFailsToCompile,
        spec::TheOpenerDecidesThePattern,
        spec::AnyOtherOpenerIsUbiquitous,
        spec::TheClauseIsTheWordsUpToTheFirstCommaOutsideBackticks,
        spec::AnIfClauseIsTheWordsUpToCommaThen,
        spec::AnUnclosedClauseFailsToCompile,
        spec::ALinkWithAPathTargetsThePathLessItsMarks,
        spec::ABareLinkTargetsItsBacktickedTextLessItsMarks,
        spec::ABracketInsideBackticksOpensNoLink,
        spec::ADisambiguatorIsNotPartOfTheTarget,
        spec::ACallOrMacroSuffixIsNotPartOfTheTarget,
        spec::TheTriggerIsTheFirstLinkInTheClause,
        spec::AUbiquitousTriggerIsTheFirstLinkInTheSubject,
        spec::TheActorIsTheFirstOperationLinkInTheHead,
        spec::TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation,
        spec::AClaimWithNeitherActorNorSubjectFailsToCompile,
        spec::TheVerbIsTheFirstWordAfterTheModal,
        spec::NotBeforeTheVerbIsRecordedAsNegation,
        spec::AnObjectIsTheFirstLinkAfterAVerbThatBindsOne,
        spec::AVerbBindingNoPlaceholderRecordsTheEmptyObject,
        spec::AFailureVerbsOwnerIsItsObjectLessTheLastSegment,
        spec::TheOwnerIsEmptyForAnObjectWithoutAVariant,
        spec::AVerbBindingNoOwnerRecordsTheEmptyOwner,
        spec::AVerbBindingObjectWithoutAnObjectLinkFailsToCompile,
        spec::AFailureVerbWithoutAVariantObjectFailsToCompile,
        spec::AFailureVerbCarriesTheOutcomeBoundWhateverThePattern,
        spec::AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound,
        spec::AnUndefinedVerbFailsToCompile,
        spec::AProhibitedTermFailsToCompile,
        spec::TheFirstFailingRuleIsReported,
        spec::AParsedClaimIsControlled,
        spec::AShapeVerbsTemplatesAreRecordedAsWritten,
        spec::ABehaviourVerbRecordsTheStarTemplate,
        spec::TheBaseLexiconIsCompiledIntoTheDerive,
        spec::AMisnamedValidatorFailsToCompile,
        spec::ASuffixedValidatorNameIsAdmitted,
        spec::AValidatorIsNamedForAnyOneCitedClaim,
        spec::AnAdmittedNameCarriesNoAssertion,
        spec::AValidatorCitingOnlyFreeClaimsIsNotHeldToTheName,
        spec::SnakeCaseStartsAWordAtACapitalBeforeALowerCaseLetter,
        spec::SnakeCaseKeepsARunOfCapitalsAsOneWord,
        spec::SnakeCaseKeepsADigitWithTheWordBeforeIt,
        spec::AFreeClaimCompilesWhateverItsText,
        spec::AFreeClaimRecordsEmptyParts,
        spec::TheFreeConstRecordsTheMark,
        spec::TheMarkTakesOnlyTheWordFree
    )]
    fn the_registration_carries_the_claims_parts() {
        let t = trybuild::TestCases::new();
        t.compile_fail("tests/ui/claim/fail/*.rs");
        t.pass("tests/ui/claim/pass/*.rs");
    }

    /// Each crate of the fixture workspace, as the text that picks its
    /// diagnostics out of the merged report, with the words those diagnostics
    /// must hold.
    ///
    /// For a member that text is its source file under the workspace root, which
    /// is how cargo names it. The nested workspace root is checked as a root, so
    /// cargo names its source relative to itself — a `src/lib.rs` every crate
    /// here ends in — and its claim's name is what picks it out instead.
    ///
    /// A crate's lexicon is its own and no other's, so the words are what only
    /// that crate's lexicon could have produced: the verb it alone defines, the
    /// term it alone prohibits, the file it alone names. `included` is absent
    /// because it compiles — what it demonstrates is read from cargo's dep-info,
    /// not from a message.
    ///
    /// A rule stating a disjunction gets one crate per branch, because a crate
    /// demonstrates the branch it carries and no other: `signature` missing and
    /// `signature` repeated, `def` missing and `def` repeated, a key the subset
    /// does not admit under a verb and one under `[prohibited]`, a template that
    /// begins with no `->` and one whose braces do not balance and one whose
    /// placeholder binds nothing.
    ///
    /// The two `def` crates are the corners nothing else would find: a parsed
    /// lexicon carries only the templates, so an implementation that never reads
    /// a definition passes every other crate here while admitting a verb the
    /// glossary never glossed. No expected word of theirs occurs in their own
    /// path, so each assertion is the message and not the path.
    ///
    /// `both_placeholders` is the one crate whose lexicon is well formed and
    /// whose claim is not. Its verb's one template binds both `{object}` and
    /// `{owner}`, so `{owner}` outranks `{object}` and the verb is a failure
    /// verb; its claim names a type after the verb, so it fails as a failure
    /// verb without a variant object. The words are the verb, `variant`, and
    /// the object rule's `response object`: a reading that let `{object}` win
    /// would accept the type and compile the claim, and the message a verb
    /// binding `{object}` alone fails with names no variant.
    const LEXICON_FIXTURES: [(&str, &[&str]); 19] = [
        ("bad_line/src/lib.rs", &["bad_line/docs/intent/lexicon.toml", "this line belongs to no form"]),
        ("missing_key/src/lib.rs", &["missing_key/docs/intent/lexicon.toml", "partial", "signature"]),
        ("repeated_key/src/lib.rs", &["repeated_key/docs/intent/lexicon.toml", "doubled", "signature"]),
        ("gloss_missing/src/lib.rs", &["gloss_missing/docs/intent/lexicon.toml", "unglossed", "def"]),
        ("gloss_repeated/src/lib.rs", &["gloss_repeated/docs/intent/lexicon.toml", "restated", "def"]),
        ("unknown_key/src/lib.rs", &["unknown_key/docs/intent/lexicon.toml", "remark"]),
        ("prohibited_key/src/lib.rs", &["prohibited_key/docs/intent/lexicon.toml", "banned"]),
        ("verb_twice/src/lib.rs", &["verb_twice/docs/intent/lexicon.toml", "duplicated"]),
        ("prohibited_repeat/src/lib.rs", &["prohibited_repeat/docs/intent/lexicon.toml", "extra"]),
        ("bad_template/src/lib.rs", &["bad_template/docs/intent/lexicon.toml", "shaped", "Result<{object}, _>"]),
        ("unbalanced_template/src/lib.rs", &[
            "unbalanced_template/docs/intent/lexicon.toml",
            "lopsided",
            "-> Result<{object, _>",
        ]),
        ("bad_placeholder/src/lib.rs", &[
            "bad_placeholder/docs/intent/lexicon.toml",
            "mistaken",
            "-> Result<{subject}, _>",
        ]),
        ("both_placeholders/src/lib.rs", &["conclude", "variant", "response object"]),
        ("project_verb/src/lib.rs", &["stage", "response object"]),
        ("verb_replaced/src/lib.rs", &["report", "response object"]),
        ("project_extra/src/lib.rs", &["project_extra/docs/intent/lexicon.toml", "promptly"]),
        ("inherits/src/lib.rs", &["rootprohibited"]),
        ("detached/pkg/src/lib.rs", &["settle", "lid-rs-macros/lexicon.toml"]),
        ("AClaimBelowANestedWorkspaceRoot", &["orbit", "lid-rs-macros/lexicon.toml"]),
    ];

    /// The path the `include_str!` of a read project lexicon must put into the
    /// dep-info of the crate that read it.
    const INCLUDED_LEXICON: &str = "included/docs/intent/lexicon.toml";

    /// Which lexicon governs a crate, what a file outside the format's subset
    /// does, and which placeholder decides the object of a verb whose template
    /// binds both: `cargo check` over the fixture crates, whose lexicons differ
    /// only in where they stand and what they say.
    ///
    /// Every assertion here is a message that could come from no other crate's
    /// lexicon, so the absence of one is the absence of the rule.
    #[test]
    #[validates(
        spec::AMemberFindsItsWorkspacesLexicon,
        spec::AFailureVerbWithoutAVariantObjectFailsToCompile,
        spec::TheWalkStopsAtAWorkspaceManifest,
        spec::TheWalkStopsBelowADirectoryWithoutAManifest,
        spec::AProjectVerbAddsToTheBase,
        spec::AProjectVerbReplacesTheBasesWhole,
        spec::AProjectExtraFailsToCompileNamingTheLexiconFile,
        spec::TheProjectLexiconIsIncludedInTheExpansion,
        spec::ALexiconLineOutsideTheSubsetFailsEveryDerive,
        spec::AVerbMissingOrRepeatingAKeyFailsEveryDerive,
        spec::AnUnknownLexiconKeyFailsEveryDerive,
        spec::AVerbNamedTwiceFailsEveryDerive,
        spec::ExtraGivenTwiceFailsEveryDerive,
        spec::AMalformedTemplateFailsEveryDerive
    )]
    fn a_member_finds_its_workspaces_lexicon() {
        let report = check_fixtures();
        for (whose, expected) in LEXICON_FIXTURES {
            names_every_word(&report, whose, expected);
        }
        assert!(
            dep_info_mentions(&fixture_target(), INCLUDED_LEXICON),
            "the expansion includes no `{INCLUDED_LEXICON}`, so editing it rebuilds nothing\n{report}"
        );
    }

    /// One row of [`LEXICON_FIXTURES`], read: every word it expects is said by
    /// the diagnostics that name that crate.
    ///
    /// Walking the rows and reading one row's diagnostics are two jobs, and the
    /// failure belongs to the second: it names the crate and the one word that
    /// was missing, so that a rule that stopped firing stays legible among
    /// nineteen crates whose diagnostics arrive in one report.
    fn names_every_word(report: &str, whose: &str, expected: &[&str]) {
        let said = diagnostics_for(report, whose);
        for word in expected {
            assert!(said.contains(word), "{whose}: no diagnostic names `{word}`\n{report}");
        }
    }

    /// The fixture crates' diagnostics: the workspace's run and the nested
    /// root's, merged.
    ///
    /// Two runs, because a package that opens a workspace of its own can be
    /// neither a member of the outer one nor a path dependency of a member —
    /// cargo loads a member's path dependencies whatever the root excludes,
    /// finds the second `[workspace]`, and refuses the whole workspace, checking
    /// nothing at all. So the nested root answers to a run of its own, and the
    /// reports are merged before anything is asserted, since every expectation
    /// is a message no other crate's lexicon could have produced.
    fn check_fixtures() -> String {
        let members = cargo_check(&fixture_workspace(), &fixture_target(), &["--workspace", "--keep-going"]);
        let nested = cargo_check(&nested_root(), &nested_target(), &[]);
        format!("{members}\n{nested}")
    }

    /// One `cargo check` at `dir`, into `target`, with its diagnostics captured.
    ///
    /// `--keep-going` is what makes one run enough for the workspace: without it
    /// cargo stops scheduling after the first member fails, and the members it
    /// never checked would look like rules that never fired. `target` is never
    /// the outer target directory: cargo locks one, and a build inside `cargo
    /// test` must not ask for the lock the run that spawned it holds.
    fn cargo_check(dir: &Path, target: &Path, args: &[&str]) -> String {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let output = Command::new(cargo)
            .current_dir(dir)
            .arg("check")
            .args(args)
            .env("CARGO_TARGET_DIR", target)
            .output()
            .expect("cargo check over a fixture crate");
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    /// The fixture workspace's root: a virtual manifest whose members are the
    /// crates one lexicon rule apiece is demonstrated in.
    fn fixture_workspace() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ui/claim/lexicon")
    }

    /// The workspace root nested inside the fixture workspace: the package whose
    /// manifest opens a `[workspace]` of its own, which is where the walk for a
    /// project lexicon stops.
    fn nested_root() -> PathBuf {
        fixture_workspace().join("outer_pkg/inner")
    }

    /// The target directory the fixture workspace is checked into, beside the
    /// outer one and locked separately from it.
    fn fixture_target() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/claim-lexicon")
    }

    /// The target directory the nested root is checked into: its own, so that
    /// the dep-info this harness reads is the workspace run's alone.
    fn nested_target() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/claim-lexicon-nested")
    }

    /// The error blocks of the merged report that name `whose`, joined.
    ///
    /// A lexicon failure fails every claim in the crate that read the file, and
    /// each fixture crate holds one claim, so the blocks naming a crate's source
    /// — or, for the crate checked as its own root, its claim — are what that
    /// crate's own lexicon produced and nothing else's.
    fn diagnostics_for(report: &str, whose: &str) -> String {
        report.split("\nerror").filter(|block| block.contains(whose)).collect::<Vec<&str>>().join("\n")
    }

    /// Whether any dep-info cargo wrote under `target` names `needle`.
    ///
    /// rustc records every file a compilation read, `include_str!`ed files among
    /// them, and cargo rebuilds when one of them changes. So the lexicon's path
    /// standing here is the whole of "editing the file rebuilds the claim".
    fn dep_info_mentions(target: &Path, needle: &str) -> bool {
        std::fs::read_dir(target.join("debug/deps"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().extension().is_some_and(|kind| kind == "d"))
            .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
            .any(|text| text.contains(needle))
    }

    /// The ramp, enumerated: `free` yields the registrations marked
    /// `#[lid(free)]`, in registry order, and nothing else.
    ///
    /// Two independent expressions over `SPECS` — `free`, through `free_in`,
    /// and a filter on the language written here — must agree, whatever the
    /// count, including zero. That a marked claim is enumerated at all is
    /// witnessed over a hand-built slice by
    /// `free_in_carries_the_free_entries_of_the_given_slice`, so it does not
    /// depend on a claim still being marked in the live registry.
    #[test]
    #[validates(spec::FreeEnumeratesTheMarkedClaims)]
    fn free_enumerates_the_marked_claims() {
        let marked: Vec<&str> = free().map(|meta| meta.name).collect();
        let registered: Vec<&str> =
            SPECS.iter().filter(|meta| meta.claim.language == Language::Free).map(|meta| meta.name).collect();
        assert_eq!(marked, registered, "`free` is the marked registrations, in registry order");
    }

    /// One registration built by hand, named `name`, whose claim is in
    /// `language`. The other parts are empty: `free_in` asks an entry nothing
    /// but its language.
    fn built_entry(name: &'static str, language: Language) -> SpecMeta {
        SpecMeta {
            name,
            file: "test",
            line: 0,
            claim: ClaimMeta {
                language,
                pattern: Pattern::Ubiquitous,
                trigger: "",
                actor: "",
                subject: "",
                verb: "",
                negated: false,
                object: "",
                owner: "",
                templates: &[],
            },
        }
    }

    /// `free_in` over a slice the test builds, not the live registry: of one
    /// free entry and one controlled, it carries exactly the free one; of two
    /// free entries with a controlled one between them, it carries both, in the
    /// slice's order.
    ///
    /// No name here is one `SPECS` carries, so a body that answered from the
    /// live registry instead of its argument fails both assertions.
    #[test]
    #[validates(spec::FreeInCarriesTheFreeEntriesOfTheGivenSlice)]
    fn free_in_carries_the_free_entries_of_the_given_slice() {
        let built = [built_entry("controlled_witness", Language::Controlled), built_entry("free_witness", Language::Free)];
        let picked: Vec<&str> = free_in(&built).iter().map(|meta| meta.name).collect();
        assert_eq!(picked, vec!["free_witness"], "`free_in` carries the free entry and not the controlled one");

        let ordered = [
            built_entry("first_free", Language::Free),
            built_entry("between_controlled", Language::Controlled),
            built_entry("second_free", Language::Free),
        ];
        let picked: Vec<&str> = free_in(&ordered).iter().map(|meta| meta.name).collect();
        assert_eq!(picked, vec!["first_free", "second_free"], "`free_in` carries the free entries in the slice's order");
    }
}

pub mod spec;
