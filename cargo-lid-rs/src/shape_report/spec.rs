//! Claims for the `shape_report` slice — `cargo lid-rs shape` runs the shape
//! pass over the workspace (`cargo-lid-rs/src/shape_report/lld.md`).
//!
//! The slice is the pass's caller: it supplies what `lid-rs-shape` takes as
//! parameters and cannot answer for itself — the four
//! `[workspace.metadata.lid_rs.shape]` settings, the crates to walk, the slice
//! `mod.rs` files of each — and it owns what a finding costs and where a count
//! lands. The claims below are that configuration, the population, one crate's
//! outcome, the order and the bytes of the document each crate gets, and the
//! exit status.
//!
//! **A default and a refusal are different answers, so each is a claim.**
//! Absence alone reaches README's default; a key that is present and of the
//! wrong shape never does. Each key's default is its own claim, because a
//! validation of one key's default cannot see another's. The refusals are
//! grouped where one sentence states one rule: `allow_macros` and `wrappers`
//! share their shape (an array of strings) and so share their claim, while
//! `level`, `dispatch_arms` and the `shape` node itself each have a shape of
//! their own. A claim that a present, well-formed value is carried stands beside
//! the defaults, since a `config_of` answering README's values whatever the
//! manifest said satisfies every default claim.
//!
//! **The sort is four claims, one per key.** The order is one total order, but
//! a validation that varies one key at a time is the only kind that can see a
//! key dropped or two keys swapped, so each key is stated of the findings the
//! earlier keys leave tied.
//!
//! **The document's bytes are stated in parts.** The preamble, the count table,
//! the finding lines, the empty case and the trailing newline are each a
//! different thing `document_for` can get wrong, and each is stated of the
//! part it governs.
//!
//! **The exit status is two claims, and the `deny` one is a mapping.** `warn`
//! is one answer whatever was found. `deny` is a function of the total —
//! success at zero, a refusal naming the total otherwise — and each half alone
//! is satisfied by a constant, so the mapping is the claim.
//!
//! **What has no claim here.** The `shape` subcommand's dispatch arm is
//! uncited routing under the crate-root slice's own
//! `UnknownSubcommandsFailWithUsage`. A library member `member_dir_named`
//! answers no directory for cannot arise from one `cargo metadata` document, so
//! no input constructs it. The workspace-to-root-package fallback is
//! `Project::setting_node`'s behaviour, not this slice's. What `report` prints
//! reaches standard output directly, where no validation observes it.
//!
//! These claims are written in the controlled language; none is marked free.

use lid_rs::Spec;

// ---- The subcommand takes no argument -----------------------------------------

/// When [`run`](crate::shape_report::run) is given an argument list that is not
/// empty, it shall refuse, naming the first argument of that list.
#[derive(Spec)]
pub struct AnyArgumentIsRejectedByName;

// ---- Configuration: `level` ---------------------------------------------------

/// When [`config_of`](crate::shape_report::config_of) reads a `shape` table
/// whose `level` is the string `"warn"`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry
/// [`Level::Warn`](crate::shape_report::Level::Warn).
#[derive(Spec)]
pub struct TheLevelWarnIsReadAsWarn;

/// When [`config_of`](crate::shape_report::config_of) reads a `shape` table
/// whose `level` is the string `"deny"`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry
/// [`Level::Deny`](crate::shape_report::Level::Deny).
#[derive(Spec)]
pub struct TheLevelDenyIsReadAsDeny;

/// When [`config_of`](crate::shape_report::config_of) reads a project whose
/// `shape` configuration names no `level`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry
/// [`Level::Warn`](crate::shape_report::Level::Warn).
#[derive(Spec)]
pub struct AnAbsentLevelIsWarn;

// ---- Configuration: the other three keys' defaults ----------------------------

/// When [`config_of`](crate::shape_report::config_of) reads a project whose
/// `shape` configuration names no `allow_macros`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry `todo` and
/// `unimplemented`, in that order, as its `allow_macros`.
#[derive(Spec)]
pub struct AnAbsentAllowMacrosIsTodoAndUnimplemented;

/// When [`config_of`](crate::shape_report::config_of) reads a project whose
/// `shape` configuration names no `dispatch_arms`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry `3` as its
/// `dispatch_arms`.
#[derive(Spec)]
pub struct AnAbsentDispatchArmsIsThree;

/// When [`config_of`](crate::shape_report::config_of) reads a project whose
/// `shape` configuration names no `wrappers`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry `&`, `&mut`,
/// `Option`, `Result`, `Vec`, `Box` and `Arc`, in that order, as its
/// `wrappers`.
#[derive(Spec)]
pub struct AnAbsentWrappersIsReadmesUnwrapSet;

/// When [`config_of`](crate::shape_report::config_of) reads a `shape` table in
/// which `allow_macros`, `dispatch_arms` or `wrappers` is present and
/// well-formed, the [`Config`](crate::shape_report::Config) it answers shall
/// carry that key's value as written, whichever of the other keys the table
/// omits.
#[derive(Spec)]
pub struct APresentWellFormedSettingIsCarriedAsWritten;

// ---- Configuration: a value of the wrong shape --------------------------------

/// When [`config_of`](crate::shape_report::config_of) reads a `level` that is
/// neither the string `"warn"` nor the string `"deny"`, it shall refuse,
/// naming `level` and the value as written.
#[derive(Spec)]
pub struct AMalformedLevelIsRefusedNamingItsValue;

/// When [`config_of`](crate::shape_report::config_of) reads a `dispatch_arms`
/// that is not a non-negative integer, it shall refuse, naming `dispatch_arms`
/// and the value as written.
#[derive(Spec)]
pub struct AMalformedDispatchArmsIsRefusedNamingItsValue;

/// When [`config_of`](crate::shape_report::config_of) reads an `allow_macros`
/// or a `wrappers` that is not an array whose every element is a string, it
/// shall refuse, naming that key and the value as written.
#[derive(Spec)]
pub struct AListSettingThatIsNotAnArrayOfStringsIsRefusedNamingItsValue;

/// When [`config_of`](crate::shape_report::config_of) reads a `shape` node that
/// is not a table, it shall refuse, naming `shape`.
#[derive(Spec)]
pub struct AShapeNodeThatIsNotATableIsRefused;

// ---- Population ---------------------------------------------------------------

/// When [`crates_of`](crate::shape_report::crates_of) reads a project, the
/// [`Crate`](crate::shape_report::Crate) values it answers shall be the
/// project's library members in the order
/// [`Project::library_members`](crate::project::Project::library_members)
/// answers them, each carrying that member's manifest directory as its root.
#[derive(Spec)]
pub struct ThePopulationIsEveryLibraryMemberAtItsManifestDirectory;

// ---- One crate's outcome ------------------------------------------------------

/// When [`outcome_of`](crate::shape_report::outcome_of) runs the pass over a
/// crate, the [`Outcome`](crate::shape_report::Outcome) it answers shall carry
/// every finding [`lid_rs_shape::check`] answers for that crate, given the
/// crate's classification under the [`Config`](crate::shape_report::Config)'s
/// `allow_macros`, its slice `mod.rs` files, and that config's `dispatch_arms`
/// and `wrappers`.
#[derive(Spec)]
pub struct AnOutcomeCarriesEveryRuleFindingOfTheCrate;

/// When [`outcome_of`](crate::shape_report::outcome_of) runs the pass over a
/// crate holding a source file the pass cannot parse, the
/// [`Outcome`](crate::shape_report::Outcome) it answers shall carry that file's
/// [`Finding::Unparsable`](lid_rs_shape::Finding::Unparsable).
#[derive(Spec)]
pub struct AnOutcomeCarriesAnUnparsableFile;

/// When [`outcome_of`](crate::shape_report::outcome_of) runs the pass over a
/// crate holding a module declaration whose `#[path]` names no string literal,
/// the [`Outcome`](crate::shape_report::Outcome) it answers shall carry that
/// declaration's [`Finding::Unreachable`](lid_rs_shape::Finding::Unreachable).
#[derive(Spec)]
pub struct AnOutcomeCarriesAnUnreachableModule;

/// When [`outcome_of`](crate::shape_report::outcome_of) is given a root that a
/// finding's file lies under, the [`Outcome`](crate::shape_report::Outcome) it
/// answers shall carry that file as a path relative to the root.
#[derive(Spec)]
pub struct AFindingsFileIsCarriedRelativeToTheRoot;

/// When [`outcome_of`](crate::shape_report::outcome_of) is given a root that a
/// finding's file does not lie under, the
/// [`Outcome`](crate::shape_report::Outcome) it answers shall carry that file's
/// path unchanged, as the pass gave it.
#[derive(Spec)]
pub struct AFileOutsideTheRootIsCarriedUnchanged;

// ---- Counts -------------------------------------------------------------------

/// When [`counts_of`](crate::shape_report::counts_of) tallies an
/// [`Outcome`](crate::shape_report::Outcome), each field of the
/// [`Counts`](crate::shape_report::Counts) it answers shall be the number of
/// that outcome's findings under the field's own rule, an `Unreachable` finding
/// counting under `unreachable` and never under `unparsable`.
#[derive(Spec)]
pub struct EachCountIsTheNumberOfFindingsUnderItsRule;

// ---- The order: four keys, no ties --------------------------------------------

/// When [`sorted`](crate::shape_report::sorted) is given an
/// [`Outcome`](crate::shape_report::Outcome), the outcome it answers shall carry
/// the same findings, none dropped and none repeated.
#[derive(Spec)]
pub struct SortingKeepsEveryFinding;

/// When [`sorted`](crate::shape_report::sorted) orders two findings of
/// different rules, the one whose rule comes earlier in the order `A`, `B`,
/// `V`, `unparsable`, `unreachable` shall be first.
#[derive(Spec)]
pub struct FindingsSortFirstByRule;

/// When [`sorted`](crate::shape_report::sorted) orders two findings of one rule
/// whose files differ, the one whose workspace-relative file sorts first as its
/// `/`-joined string shall be first.
#[derive(Spec)]
pub struct FindingsOfOneRuleSortByTheirFilesSlashJoinedString;

/// When [`sorted`](crate::shape_report::sorted) orders two findings agreeing on
/// rule and file, the one whose function or module name sorts first shall be
/// first.
#[derive(Spec)]
pub struct FindingsAgreeingOnRuleAndFileSortByItem;

/// When [`sorted`](crate::shape_report::sorted) orders two findings agreeing on
/// rule, file and item, the one whose `saw` sorts first shall be first.
#[derive(Spec)]
pub struct FindingsAgreeingOnRuleFileAndItemSortBySaw;

// ---- One finding, one line ----------------------------------------------------

/// When [`line_for`](crate::shape_report::line_for) renders a finding that
/// names a function or module, the line it answers shall be
/// `` <rule> `<file>` `<item>` — <saw> `` with no leading `- `, its `<rule>`
/// being `A`, `B`, `V` or `unreachable` by the finding's variant.
#[derive(Spec)]
pub struct AFindingsLineIsItsRuleFileItemAndSaw;

/// When [`line_for`](crate::shape_report::line_for) renders a
/// [`Finding::Unparsable`](lid_rs_shape::Finding::Unparsable), the line it
/// answers shall be `` unparsable `<file>` - — <saw> ``, a bare `-` standing
/// where another finding's quoted name stands.
#[derive(Spec)]
pub struct AnUnparsableFindingsLineCarriesADashForItsItem;

// ---- The document: where it goes ----------------------------------------------

/// When [`document_path`](crate::shape_report::document_path) is given a crate
/// root, the path it answers shall be `docs/intent/shape.md` under that root.
#[derive(Spec)]
pub struct TheDocumentIsDocsIntentShapeMdUnderTheCrateRoot;

/// When [`write_document`](crate::shape_report::write_document) is given a
/// crate root and a document's text, the file at that root's
/// `docs/intent/shape.md` shall be that text, its `docs/intent` directory
/// created where it does not exist.
#[derive(Spec)]
pub struct WritingTheDocumentCreatesItsDirectoryOnDemand;

/// When [`write_document`](crate::shape_report::write_document) cannot write a
/// crate's document, it shall refuse, naming the path it could not write.
#[derive(Spec)]
pub struct AFailedWriteIsRefusedNamingThePath;

// ---- The document: its bytes --------------------------------------------------

/// When [`document_for`](crate::shape_report::document_for) renders the
/// document for a crate named `<crate name>`, its first line shall be
/// `# Shape findings — <crate name>`, followed by a blank line, then the line
/// ```Generated by `cargo lid-rs shape`; do not edit.``` and a second blank
/// line.
#[derive(Spec)]
pub struct TheDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice;

/// When [`document_for`](crate::shape_report::document_for) renders a crate's
/// [`Counts`](crate::shape_report::Counts), the table after the preamble shall
/// be the rows `| Rule | Findings |` and `|---|---|`, then one row
/// `| <rule> | <n> |` for each of `A`, `B`, `V`, `unparsable` and
/// `unreachable` in that order, `<n>` being that rule's count.
#[derive(Spec)]
pub struct TheCountTableHasOneRowPerRuleInAFixedOrder;

/// When [`document_for`](crate::shape_report::document_for) renders an
/// [`Outcome`](crate::shape_report::Outcome) holding a finding, the table
/// shall be followed by one blank line and then one line per finding in
/// sorted order, each being that finding's line prefixed with `- `.
#[derive(Spec)]
pub struct FindingLinesFollowTheTableInSortedOrder;

/// When [`document_for`](crate::shape_report::document_for) renders an
/// [`Outcome`](crate::shape_report::Outcome) holding no finding, the table's
/// `| unreachable | <n> |` row shall be the document's last line.
#[derive(Spec)]
pub struct ADocumentWithNoFindingEndsAtItsTable;

/// When [`document_for`](crate::shape_report::document_for) renders a
/// document, the text it answers shall end in exactly one newline, with no
/// blank line after its last line.
#[derive(Spec)]
pub struct TheDocumentEndsInExactlyOneNewline;

// ---- The exit status ----------------------------------------------------------

/// When [`exit_status`](crate::shape_report::exit_status) is given
/// [`Level::Warn`](crate::shape_report::Level::Warn), the answer it gives shall
/// be `Ok(())` whatever findings the outcomes carry.
#[derive(Spec)]
pub struct WarnNeverFails;

/// When [`exit_status`](crate::shape_report::exit_status) is given
/// [`Level::Deny`](crate::shape_report::Level::Deny), the answer it gives shall
/// be `Ok(())` where no outcome carries a finding and otherwise a refusal naming
/// the total count of findings across every outcome.
#[derive(Spec)]
pub struct DenyFailsNamingTheTotalOnAnyFinding;

// ---- The run over a project ---------------------------------------------------

/// When [`report`](crate::shape_report::report) is given a project whose
/// [`Project::root`](crate::project::Project::root) answers an error, it shall
/// refuse with that error, writing no document.
#[derive(Spec)]
pub struct AnUnresolvableRootIsRefusedBeforeAnyCrate;

/// When [`report`](crate::shape_report::report) is given a project whose
/// `shape` configuration [`config_of`](crate::shape_report::config_of)
/// refuses, it shall refuse with that refusal's message.
#[derive(Spec)]
pub struct AMalformedConfigurationRefusesTheRun;

/// When [`report`](crate::shape_report::report) runs over a project, the
/// document of every crate [`crates_of`](crate::shape_report::crates_of)
/// answers shall be written at that crate's
/// [`document_path`](crate::shape_report::document_path), a crate holding no
/// finding included.
#[derive(Spec)]
pub struct EveryCrateGetsItsDocument;

/// When [`report`](crate::shape_report::report) runs under
/// [`Level::Deny`](crate::shape_report::Level::Deny) over a project holding a
/// finding, every crate's document shall be written by the time the run
/// refuses.
#[derive(Spec)]
pub struct DocumentsAreWrittenBeforeADenyRefusal;

/// When [`report`](crate::shape_report::report) has written every crate's
/// document, the answer it gives shall be
/// [`exit_status`](crate::shape_report::exit_status)'s for the configured
/// [`Level`](crate::shape_report::Level) and every crate's
/// [`Outcome`](crate::shape_report::Outcome).
#[derive(Spec)]
pub struct TheRunAnswersTheExitStatusOfItsLevelAndOutcomes;
