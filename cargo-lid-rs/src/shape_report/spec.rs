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
//! **Per-slice levels: the `slices` table, attribution, the per-slice table,
//! and `shape_status`.** A fifth setting, `slices`, maps a slice's name to its
//! own level; its reading, its default, a node that is not a table, and a
//! malformed value are each a claim. An unknown name is three: a name no slice
//! has; the other of a slice's two spellings, since an alias normalising one to
//! the other would pass the first and fail this; and the name's check running
//! before its value's, so a bad value under a bad name is reported as the name.
//! A finding's slice is
//! `layout::slice_owning`'s answer, whose six-case rule is `layout`'s claim;
//! what is claimed here is that `slice_of` hands it the file the pass read,
//! under the root and outside it, and how the table and the unattributed count
//! tally that answer. The per-slice table's row set is a union, stated as its
//! two halves and its one-row-per-name rule, because a validation of either
//! half cannot see the other dropped. `shape_status` fails on a denying finding
//! and passes on none, and what its refusal names — the total and the denying
//! slices — is stated apart from when it refuses, since a refusal naming the
//! wrong total still refuses.
//!
//! **Three claims were retired.** `WarnNeverFails` and
//! `DenyFailsNamingTheTotalOnAnyFinding` were stated of `exit_status`, and
//! `TheRunAnswersTheExitStatusOfItsLevelAndOutcomes` of `report` answering
//! `exit_status`'s answer. `exit_status` was deleted, superseded by
//! `shape_status`, so a deleted function had nothing left to be true of: the
//! first two are restated as `shape_status`'s own claims above, and the third
//! as `TheRunAnswersTheShapeStatusOfEveryCratesSliceRows`. They were deleted
//! outright, with no `#[deprecated]` alias, since no citation needs the old
//! names to resolve.
//!
//! **What has no claim here.** The `shape` subcommand's dispatch arm is
//! uncited routing under the crate-root slice's own
//! `UnknownSubcommandsFailWithUsage`. A library member `member_dir_named`
//! answers no directory for cannot arise from one `cargo metadata` document, so
//! no input constructs it. The workspace-to-root-package fallback is
//! `Project::setting_node`'s behaviour, not this slice's. What `report` prints
//! reaches standard output directly, where no validation observes it.
//!
//! **Burn-down: shape.md counts and reports a pinned leaf.**
//! `TheSliceTableFollowsTheFindingDocumentAfterABlankLine` is renamed to
//! `ThePinnedTableFollowsTheSliceTableAfterABlankLine`, restated over
//! `document_text`'s widened, four-part text; the old name is a
//! `#[deprecated]` alias to the new one, no chain. Ten claims are new
//! beside it: `pinned_table_text`'s own row and header shape; `is_pinned`'s
//! five predicate claims — the positive case, and one negative companion per
//! conjunct (flow, private, unmarked, outside `slice_mods`); the pinned
//! half of a finding's under-the-root rebasing, restated for `Outcome`'s new
//! `pinned` field; `SliceRow`'s new `pinned` field's own tally rule; and a
//! report-level claim that a slice's Pinned row reads `1` once that slice's
//! `mod.rs` holds one marked leaf.
//!
//! **Rule P: counted, and ranked between `B` and `V`.** Three claims named the
//! rules one by one and so left `P` out: `FindingsSortFirstByRule`,
//! `TheCountTableHasOneRowPerRuleInAFixedOrder` and
//! `AFindingsLineIsItsRuleFileItemAndSaw` are renamed to the same names ending
//! `IncludingRuleP`, each restated with `P` among its rules, and each old name
//! is a `#[deprecated]` alias to its new one, no chain. The two order claims
//! name `P`'s place against both neighbours, so a fixture holding `P` before
//! `B` or after `V` falsifies either; the line claim names the letter a
//! `Finding::RuleP` renders as. `EachCountIsTheNumberOfFindingsUnderItsRule`
//! is not renamed: it names no field but `unreachable` and `unparsable`, so
//! `P`'s tally already falls under it. No other claim is new.
//!
//! These claims are written in the controlled language; none is marked free.

use lid_rs::Spec;

// ---- The subcommand takes no argument -----------------------------------------

/// When [`run`](fn@crate::shape_report::run) is given an argument list that is
/// not empty, it shall refuse, naming the first argument of that list.
#[derive(Spec)]
pub struct AnyArgumentIsRejectedByName;

// ---- Configuration: `level` ---------------------------------------------------

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `shape`
/// table whose `level` is the string `"warn"`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry
/// [`Level::Warn`](crate::shape_report::Level::Warn).
#[derive(Spec)]
pub struct TheLevelWarnIsReadAsWarn;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `shape`
/// table whose `level` is the string `"deny"`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry
/// [`Level::Deny`](crate::shape_report::Level::Deny).
#[derive(Spec)]
pub struct TheLevelDenyIsReadAsDeny;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a project
/// whose `shape` configuration names no `level`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry
/// [`Level::Warn`](crate::shape_report::Level::Warn).
#[derive(Spec)]
pub struct AnAbsentLevelIsWarn;

// ---- Configuration: the other three keys' defaults ----------------------------

/// When [`config_of`](fn@crate::shape_report::config_of) reads a project
/// whose `shape` configuration names no `allow_macros`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry `todo` and
/// `unimplemented`, in that order, as its `allow_macros`.
#[derive(Spec)]
pub struct AnAbsentAllowMacrosIsTodoAndUnimplemented;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a project
/// whose `shape` configuration names no `dispatch_arms`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry `3` as its
/// `dispatch_arms`.
#[derive(Spec)]
pub struct AnAbsentDispatchArmsIsThree;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a project whose
/// `shape` configuration names no `wrappers`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry `&`, `&mut`,
/// `Option`, `Result`, `Vec`, `Box` and `Arc`, in that order, as its
/// `wrappers`.
#[derive(Spec)]
pub struct AnAbsentWrappersIsReadmesUnwrapSet;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `shape` table
/// in which `allow_macros`, `dispatch_arms` or `wrappers` is present and
/// well-formed, the [`Config`](crate::shape_report::Config) it answers shall
/// carry that key's value as written, whichever of the other keys the table
/// omits.
#[derive(Spec)]
pub struct APresentWellFormedSettingIsCarriedAsWritten;

// ---- Configuration: a value of the wrong shape --------------------------------

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `level` that
/// is neither the string `"warn"` nor the string `"deny"`, it shall refuse,
/// naming `level` and the value as written.
#[derive(Spec)]
pub struct AMalformedLevelIsRefusedNamingItsValue;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a
/// `dispatch_arms` that is not a non-negative integer, it shall refuse, naming
/// `dispatch_arms` and the value as written.
#[derive(Spec)]
pub struct AMalformedDispatchArmsIsRefusedNamingItsValue;

/// When [`config_of`](fn@crate::shape_report::config_of) reads an
/// `allow_macros` or a `wrappers` that is not an array whose every element is
/// a string, it shall refuse, naming that key and the value as written.
#[derive(Spec)]
pub struct AListSettingThatIsNotAnArrayOfStringsIsRefusedNamingItsValue;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `shape` node
/// that is not a table, it shall refuse, naming `shape`.
#[derive(Spec)]
pub struct AShapeNodeThatIsNotATableIsRefused;

// ---- Configuration: `slices`, a slice's own level -----------------------------

/// When [`config_of`](fn@crate::shape_report::config_of) reads a project
/// whose `shape` configuration names no `slices`, the
/// [`Config`](crate::shape_report::Config) it answers shall carry an empty
/// `slices`.
#[derive(Spec)]
pub struct AnAbsentSlicesTableIsEmpty;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `slices` entry
/// whose key names a slice of the workspace, the
/// [`Config`](crate::shape_report::Config) it answers shall carry, under that
/// key in its `slices`, the [`Level`](crate::shape_report::Level) the entry's
/// value spells: [`Level::Warn`](crate::shape_report::Level::Warn) for `"warn"`
/// and [`Level::Deny`](crate::shape_report::Level::Deny) for `"deny"`.
#[derive(Spec)]
pub struct ASlicesEntryIsReadAsTheLevelItSpells;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `slices`
/// node that is not a table, it shall refuse, naming `slices`.
#[derive(Spec)]
pub struct ASlicesNodeThatIsNotATableIsRefused;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `slices`
/// entry whose key names a slice of the workspace and whose value is neither
/// the string `"warn"` nor the string `"deny"`, it shall refuse, naming that
/// key and the value as written.
#[derive(Spec)]
pub struct AMalformedSliceLevelIsRefusedNamingTheSliceAndItsValue;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `slices` key
/// that
/// [`workspace_slice_names`](fn@crate::shape_report::workspace_slice_names)
/// does not hold, it shall refuse, naming that key.
#[derive(Spec)]
pub struct AnUnknownSliceNameIsRefusedNamingIt;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `slices` key
/// that spells a slice by the one of its hyphenated and underscored spellings
/// that
/// [`workspace_slice_names`](fn@crate::shape_report::workspace_slice_names)
/// does not hold, it shall refuse, naming that key as an unknown slice.
#[derive(Spec)]
pub struct ASliceNamedByItsOtherSpellingIsRefusedAsUnknown;

/// When [`config_of`](fn@crate::shape_report::config_of) reads a `slices`
/// entry whose key names no slice of the workspace and whose value is
/// malformed, it shall refuse naming that key as an unknown slice, and not
/// naming the value.
#[derive(Spec)]
pub struct AnUnknownSliceNameIsRefusedBeforeItsValueIsRead;

/// When
/// [`workspace_slice_names`](fn@crate::shape_report::workspace_slice_names)
/// reads a project, the set it answers shall be the union of
/// [`layout::slices_of`](fn@crate::layout::slices_of)'s answers for every
/// crate [`crates_of`](fn@crate::shape_report::crates_of) answers.
#[derive(Spec)]
pub struct TheWorkspacesSliceNamesAreEveryCratesSlices;

// ---- Population ---------------------------------------------------------------

/// When [`crates_of`](fn@crate::shape_report::crates_of) reads a project,
/// the [`Crate`](crate::shape_report::Crate) values it answers shall be the
/// project's library members in the order
/// [`Project::library_members`](method@crate::project::Project::library_members)
/// answers them, each carrying that member's manifest directory as its root.
#[derive(Spec)]
pub struct ThePopulationIsEveryLibraryMemberAtItsManifestDirectory;

// ---- One crate's outcome ------------------------------------------------------

/// When [`outcome_of`](fn@crate::shape_report::outcome_of) runs the pass over
/// a crate, the [`Outcome`](crate::shape_report::Outcome) it answers shall
/// carry every finding [`lid_rs_shape::check`](fn@lid_rs_shape::check) answers
/// for that crate, given the crate's classification under the
/// [`Config`](crate::shape_report::Config)'s `allow_macros`, its slice
/// `mod.rs` files, and that config's `dispatch_arms` and `wrappers`.
#[derive(Spec)]
pub struct AnOutcomeCarriesEveryRuleFindingOfTheCrate;

/// When [`outcome_of`](fn@crate::shape_report::outcome_of) runs the pass over a
/// crate holding a source file the pass cannot parse, the
/// [`Outcome`](crate::shape_report::Outcome) it answers shall carry that file's
/// [`Finding::Unparsable`](lid_rs_shape::Finding::Unparsable).
#[derive(Spec)]
pub struct AnOutcomeCarriesAnUnparsableFile;

/// When [`outcome_of`](fn@crate::shape_report::outcome_of) runs the pass over
/// a crate holding a module declaration whose `#[path]` names no string
/// literal, the [`Outcome`](crate::shape_report::Outcome) it answers shall
/// carry that declaration's
/// [`Finding::Unreachable`](lid_rs_shape::Finding::Unreachable).
#[derive(Spec)]
pub struct AnOutcomeCarriesAnUnreachableModule;

/// When [`outcome_of`](fn@crate::shape_report::outcome_of) is given a root
/// that a finding's file lies under, the
/// [`Outcome`](crate::shape_report::Outcome) it answers shall carry that file
/// as a path relative to the root.
#[derive(Spec)]
pub struct AFindingsFileIsCarriedRelativeToTheRoot;

/// When [`outcome_of`](fn@crate::shape_report::outcome_of) is given a root that
/// a finding's file does not lie under, the
/// [`Outcome`](crate::shape_report::Outcome) it answers shall carry that file's
/// path unchanged, as the pass gave it.
#[derive(Spec)]
pub struct AFileOutsideTheRootIsCarriedUnchanged;

// ---- Counts -------------------------------------------------------------------

/// When [`counts_of`](fn@crate::shape_report::counts_of) tallies an
/// [`Outcome`](crate::shape_report::Outcome), each field of the
/// [`Counts`](crate::shape_report::Counts) it answers shall be the number of
/// that outcome's findings under the field's own rule, an `Unreachable` finding
/// counting under `unreachable` and never under `unparsable`.
#[derive(Spec)]
pub struct EachCountIsTheNumberOfFindingsUnderItsRule;

// ---- The order: four keys, no ties --------------------------------------------

/// When [`sorted`](fn@crate::shape_report::sorted) is given an
/// [`Outcome`](crate::shape_report::Outcome), the outcome it answers shall carry
/// the same findings, none dropped and none repeated.
#[derive(Spec)]
pub struct SortingKeepsEveryFinding;

/// When [`sorted`](fn@crate::shape_report::sorted) orders two findings of
/// different rules, the one whose rule comes earlier in the order `A`, `B`,
/// `P`, `V`, `unparsable`, `unreachable` shall be first, so a `P` finding
/// sorts after a `B` finding and before a `V` finding.
#[derive(Spec)]
pub struct FindingsSortFirstByRuleIncludingRuleP;

/// The name [`FindingsSortFirstByRuleIncludingRuleP`] carried while the rule
/// order it states held no `P`, running `A`, `B`, `V`, `unparsable`,
/// `unreachable`. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its
/// replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by FindingsSortFirstByRuleIncludingRuleP"]
pub type FindingsSortFirstByRule = FindingsSortFirstByRuleIncludingRuleP;

/// When [`sorted`](fn@crate::shape_report::sorted) orders two findings of one
/// rule whose files differ, the one whose workspace-relative file sorts first
/// as its `/`-joined string shall be first.
#[derive(Spec)]
pub struct FindingsOfOneRuleSortByTheirFilesSlashJoinedString;

/// When [`sorted`](fn@crate::shape_report::sorted) orders two findings agreeing
/// on rule and file, the one whose function or module name sorts first shall be
/// first.
#[derive(Spec)]
pub struct FindingsAgreeingOnRuleAndFileSortByItem;

/// When [`sorted`](fn@crate::shape_report::sorted) orders two findings agreeing
/// on rule, file and item, the one whose `saw` sorts first shall be first.
#[derive(Spec)]
pub struct FindingsAgreeingOnRuleFileAndItemSortBySaw;

// ---- One finding, one line ----------------------------------------------------

/// When [`line_for`](fn@crate::shape_report::line_for) renders a finding that
/// names a function or module, the line it answers shall be `` <rule> `<file>`
/// `<item>` — <saw> `` with no leading `- `, its `<rule>` being `A`, `B`, `P`,
/// `V` or `unreachable` by the finding's variant, `P` for a `Finding::RuleP`.
#[derive(Spec)]
pub struct AFindingsLineIsItsRuleFileItemAndSawIncludingRuleP;

/// The name [`AFindingsLineIsItsRuleFileItemAndSawIncludingRuleP`] carried
/// while the rules it listed for a line naming a function or module were `A`,
/// `B`, `V` and `unreachable`, with no `P`. The alias registers no claim, so
/// the graph sees only the claim it points at; every citation of this name
/// warns with its replacement, and those citations are the later phases' work
/// list.
#[deprecated = "replaced by AFindingsLineIsItsRuleFileItemAndSawIncludingRuleP"]
pub type AFindingsLineIsItsRuleFileItemAndSaw = AFindingsLineIsItsRuleFileItemAndSawIncludingRuleP;

/// When [`line_for`](fn@crate::shape_report::line_for) renders a
/// [`Finding::Unparsable`](lid_rs_shape::Finding::Unparsable), the line it
/// answers shall be `` unparsable `<file>` - — <saw> ``, a bare `-` standing
/// where another finding's quoted name stands.
#[derive(Spec)]
pub struct AnUnparsableFindingsLineCarriesADashForItsItem;

// ---- The document: where it goes ----------------------------------------------

/// When [`document_path`](fn@crate::shape_report::document_path) is given a
/// crate root, the path it answers shall be `docs/intent/shape.md` under that
/// root.
#[derive(Spec)]
pub struct TheDocumentIsDocsIntentShapeMdUnderTheCrateRoot;

/// When [`write_document`](fn@crate::shape_report::write_document) is
/// given a crate root and a document's text, the file at that root's
/// `docs/intent/shape.md` shall be that text, its `docs/intent` directory
/// created where it does not exist.
#[derive(Spec)]
pub struct WritingTheDocumentCreatesItsDirectoryOnDemand;

/// When [`write_document`](fn@crate::shape_report::write_document) cannot
/// write a crate's document, it shall refuse, naming the path it could not
/// write.
#[derive(Spec)]
pub struct AFailedWriteIsRefusedNamingThePath;

// ---- The document: its bytes --------------------------------------------------

/// When [`document_for`](fn@crate::shape_report::document_for) renders the
/// document for a crate named `<crate name>`, its first line shall be `#
/// Shape findings — <crate name>`, followed by a blank line, then the line
/// ```Generated by `cargo lid-rs shape`; do not edit.``` and a second blank
/// line.
#[derive(Spec)]
pub struct TheDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice;

/// When [`document_for`](fn@crate::shape_report::document_for) renders a
/// crate's [`Counts`](crate::shape_report::Counts), the table after the
/// preamble shall be the rows `| Rule | Findings |` and `|---|---|`, then one
/// row `| <rule> | <n> |` for each of `A`, `B`, `P`, `V`, `unparsable` and
/// `unreachable` in that order, `<n>` being that rule's count, so the `P` row
/// stands after the `B` row and before the `V` row.
#[derive(Spec)]
pub struct TheCountTableHasOneRowPerRuleInAFixedOrderIncludingRuleP;

/// The name [`TheCountTableHasOneRowPerRuleInAFixedOrderIncludingRuleP`]
/// carried while the table it states held five rule rows, `A`, `B`, `V`,
/// `unparsable` and `unreachable`, with no `P` row. The alias registers no
/// claim, so the graph sees only the claim it points at; every citation of
/// this name warns with its replacement, and those citations are the later
/// phases' work list.
#[deprecated = "replaced by TheCountTableHasOneRowPerRuleInAFixedOrderIncludingRuleP"]
pub type TheCountTableHasOneRowPerRuleInAFixedOrder =
    TheCountTableHasOneRowPerRuleInAFixedOrderIncludingRuleP;

/// When [`document_for`](fn@crate::shape_report::document_for) renders an
/// [`Outcome`](crate::shape_report::Outcome) holding a finding, the table
/// shall be followed by one blank line and then one line per finding in
/// sorted order, each being that finding's line prefixed with `- `.
#[derive(Spec)]
pub struct FindingLinesFollowTheTableInSortedOrder;

/// When [`document_for`](fn@crate::shape_report::document_for) renders an
/// [`Outcome`](crate::shape_report::Outcome) holding no finding, the table's
/// `| unreachable | <n> |` row shall be the document's last line.
#[derive(Spec)]
pub struct ADocumentWithNoFindingEndsAtItsTable;

/// When [`document_for`](fn@crate::shape_report::document_for) renders a
/// document, the text it answers shall end in exactly one newline, with no
/// blank line after its last line.
#[derive(Spec)]
pub struct TheDocumentEndsInExactlyOneNewline;

// ---- Attribution: the slice a finding is counted against ----------------------

/// When [`slice_of`](fn@crate::shape_report::slice_of) is given a finding whose
/// file an [`Outcome`](crate::shape_report::Outcome) carries relative to the
/// root, the answer it gives shall be
/// [`layout::slice_owning`](fn@crate::layout::slice_owning)'s answer for that
/// file joined onto the root.
#[derive(Spec)]
pub struct AFindingUnderTheRootIsAttributedByItsFileJoinedOntoTheRoot;

/// When [`slice_of`](fn@crate::shape_report::slice_of) is given a finding
/// whose file an [`Outcome`](crate::shape_report::Outcome) carries unchanged
/// because it lies outside the root, the answer it gives shall be
/// [`layout::slice_owning`](fn@crate::layout::slice_owning)'s answer for that
/// unchanged file.
#[derive(Spec)]
pub struct AFindingOutsideTheRootIsAttributedByItsUnchangedFile;

/// When [`slice_table_of`](fn@crate::shape_report::slice_table_of) builds the
/// rows for an [`Outcome`](crate::shape_report::Outcome), the `count` of each
/// [`SliceRow`](crate::shape_report::SliceRow) it answers shall be the number
/// of that outcome's findings [`slice_of`](fn@crate::shape_report::slice_of)
/// attributes to the row's slice.
#[derive(Spec)]
pub struct ASlicesCountIsTheNumberOfFindingsAttributedToIt;

/// When [`unattributed_count`](fn@crate::shape_report::unattributed_count)
/// tallies an [`Outcome`](crate::shape_report::Outcome), the count it answers
/// shall be the number of that outcome's findings for which
/// [`slice_of`](fn@crate::shape_report::slice_of) answers no slice.
#[derive(Spec)]
pub struct TheUnattributedCountIsTheNumberOfFindingsInNoSlice;

// ---- The per-slice table: its rows --------------------------------------------

/// When [`slice_table_of`](fn@crate::shape_report::slice_table_of) builds the
/// rows for a crate, they shall carry a row for every slice
/// [`layout::slices_of`](fn@crate::layout::slices_of) answers for that crate, a
/// slice holding no finding included at count `0`.
#[derive(Spec)]
pub struct EverySliceOfTheCrateHasARow;

/// When [`slice_table_of`](fn@crate::shape_report::slice_table_of) builds the
/// rows for an [`Outcome`](crate::shape_report::Outcome) holding a finding
/// attributed to a slice that
/// [`layout::slices_of`](fn@crate::layout::slices_of) does not answer for the
/// crate, they shall carry a row for that slice.
#[derive(Spec)]
pub struct ASliceOfAnotherCrateAFindingIsAttributedToHasARow;

/// When [`slice_table_of`](fn@crate::shape_report::slice_table_of) builds the
/// rows for a crate, each slice among them shall be carried by exactly one row.
#[derive(Spec)]
pub struct EachSliceHasExactlyOneRow;

/// When [`slice_table_of`](fn@crate::shape_report::slice_table_of) builds the
/// rows for a crate, they shall be in the lexical order of their slice names.
#[derive(Spec)]
pub struct SliceRowsSortBySliceName;

/// When [`slice_table_of`](fn@crate::shape_report::slice_table_of) builds the
/// row of a slice the [`Config`](crate::shape_report::Config)'s `slices` names,
/// that row's `level` shall be the [`Level`](crate::shape_report::Level)
/// `slices` carries for it.
#[derive(Spec)]
pub struct ANamedSliceTakesItsConfiguredLevel;

/// When [`slice_table_of`](fn@crate::shape_report::slice_table_of) builds the
/// row of a slice the [`Config`](crate::shape_report::Config)'s `slices` does
/// not name, that row's `level` shall be the config's own `level`.
#[derive(Spec)]
pub struct AnUnnamedSliceTakesTheWorkspaceLevel;

// ---- The per-slice table: its bytes and its place ------------------------------

/// When [`slice_table_text`](fn@crate::shape_report::slice_table_text) renders
/// rows, its text shall be the rows `| Slice | Level | Findings |` and
/// `|---|---|---|`, then one row `| <slice> | <level> | <n> |` for each
/// [`SliceRow`](crate::shape_report::SliceRow) in the order given, `<n>` being
/// that row's count, and nothing else but a closing `(no slice)` row.
#[derive(Spec)]
pub struct TheSliceTableHasOneRowPerSliceRowInTheOrderGiven;

/// When [`slice_table_text`](fn@crate::shape_report::slice_table_text) renders
/// a [`Level`](crate::shape_report::Level) in its `Level` column, the word it
/// writes shall be `warn` for [`Level::Warn`](crate::shape_report::Level::Warn)
/// and `deny` for [`Level::Deny`](crate::shape_report::Level::Deny), as the
/// configuration spells them.
#[derive(Spec)]
pub struct TheLevelColumnIsSpelledAsConfigured;

/// When [`slice_table_text`](fn@crate::shape_report::slice_table_text) is given
/// an unattributed count above zero, its last row shall be `| (no slice) |
/// <workspace level> | <n> |`, `<workspace level>` spelled as the `Level`
/// column spells it and `<n>` being that count.
#[derive(Spec)]
pub struct UnattributedFindingsEndTheTableWithANoSliceRow;

/// When [`slice_table_text`](fn@crate::shape_report::slice_table_text) is given
/// an unattributed count of zero, its text shall carry no `(no slice)` row.
#[derive(Spec)]
pub struct NoUnattributedFindingMeansNoNoSliceRow;

/// When [`slice_table_text`](fn@crate::shape_report::slice_table_text)
/// renders a table, the text it answers shall end in exactly one newline,
/// with no blank line after its last row.
#[derive(Spec)]
pub struct TheSliceTableEndsInExactlyOneNewline;

/// When [`document_text`](fn@crate::shape_report::document_text) renders
/// a crate's document, its text shall be
/// [`document_for`](fn@crate::shape_report::document_for)'s text for that
/// crate's name, counts and outcome, then one blank line, then
/// [`slice_table_text`](fn@crate::shape_report::slice_table_text)'s text
/// for the rows, workspace level and unattributed count it is given, then
/// one more blank line, then `pinned_table_text`'s text for those same
/// rows.
#[derive(Spec)]
pub struct ThePinnedTableFollowsTheSliceTableAfterABlankLine;

/// The name [`ThePinnedTableFollowsTheSliceTableAfterABlankLine`] carried
/// while `document_text`'s whole text ended at
/// [`slice_table_text`](crate::shape_report::slice_table_text)'s own output,
/// with no fourth part. The alias registers no claim, so the graph sees only
/// the claim it points at; every citation of this name warns with its
/// replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by ThePinnedTableFollowsTheSliceTableAfterABlankLine"]
pub type TheSliceTableFollowsTheFindingDocumentAfterABlankLine =
    ThePinnedTableFollowsTheSliceTableAfterABlankLine;

// ---- The exit status, per slice: `shape_status` -------------------------------

/// When [`shape_status`](fn@crate::shape_report::shape_status) is given
/// [`Level::Warn`](crate::shape_report::Level::Warn) and rows every one of
/// which carries [`Level::Warn`](crate::shape_report::Level::Warn), the answer
/// it gives shall be `Ok(())` whatever counts the rows and the unattributed
/// total carry.
#[derive(Spec)]
pub struct WarnEverywhereNeverFails;

/// When [`shape_status`](fn@crate::shape_report::shape_status) is given no row
/// carrying both [`Level::Deny`](crate::shape_report::Level::Deny) and a count
/// above zero, and no unattributed finding under a workspace level of
/// [`Level::Deny`](crate::shape_report::Level::Deny), the answer it gives shall
/// be `Ok(())`.
#[derive(Spec)]
pub struct NoDenyingFindingPassesTheRun;

/// When [`shape_status`](fn@crate::shape_report::shape_status) is given a row
/// carrying [`Level::Deny`](crate::shape_report::Level::Deny) and a count above
/// zero, it shall refuse.
#[derive(Spec)]
pub struct ADenyingSliceWithAFindingFailsTheRun;

/// When [`shape_status`](fn@crate::shape_report::shape_status) is given a
/// workspace level of [`Level::Deny`](crate::shape_report::Level::Deny) and an
/// unattributed total above zero, it shall refuse, naming `(no slice)`.
#[derive(Spec)]
pub struct UnattributedFindingsUnderAWorkspaceDenyFailTheRun;

/// When [`shape_status`](fn@crate::shape_report::shape_status) refuses,
/// its message shall name the total of every
/// [`Level::Deny`](crate::shape_report::Level::Deny) row's count, plus the
/// unattributed total where the workspace level is
/// [`Level::Deny`](crate::shape_report::Level::Deny).
#[derive(Spec)]
pub struct ADenyRefusalNamesTheTotalOfDenyingFindings;

/// When [`shape_status`](fn@crate::shape_report::shape_status) refuses, its
/// message shall name each slice whose
/// [`Level::Deny`](crate::shape_report::Level::Deny) rows carry a finding once,
/// in sorted order, however many rows across crates name that slice.
#[derive(Spec)]
pub struct ADenyRefusalNamesEachDenyingSliceOnceInSortedOrder;

// ---- The run over a project ---------------------------------------------------

/// When [`report`](fn@crate::shape_report::report) is given a project whose
/// [`Project::root`](method@crate::project::Project::root) answers an error,
/// it shall refuse with that error, writing no document.
#[derive(Spec)]
pub struct AnUnresolvableRootIsRefusedBeforeAnyCrate;

/// When [`report`](fn@crate::shape_report::report) is given a project
/// whose `shape` configuration
/// [`config_of`](fn@crate::shape_report::config_of) refuses, it shall
/// refuse with that refusal's message.
#[derive(Spec)]
pub struct AMalformedConfigurationRefusesTheRun;

/// When [`report`](fn@crate::shape_report::report) runs over a project, the
/// document of every crate [`crates_of`](fn@crate::shape_report::crates_of)
/// answers shall be written at that crate's
/// [`document_path`](fn@crate::shape_report::document_path), a crate holding
/// no finding included.
#[derive(Spec)]
pub struct EveryCrateGetsItsDocument;

/// When [`report`](fn@crate::shape_report::report) runs under
/// [`Level::Deny`](crate::shape_report::Level::Deny) over a project holding a
/// finding, every crate's document shall be written by the time the run
/// refuses.
#[derive(Spec)]
pub struct DocumentsAreWrittenBeforeADenyRefusal;

/// When [`report`](fn@crate::shape_report::report) writes a crate's document,
/// the text written shall be
/// [`document_text`](fn@crate::shape_report::document_text)'s for that crate's
/// name, counts and outcome, its
/// [`slice_table_of`](fn@crate::shape_report::slice_table_of) rows, the
/// configured workspace level, and its
/// [`unattributed_count`](fn@crate::shape_report::unattributed_count).
#[derive(Spec)]
pub struct EachCratesDocumentIsItsDocumentText;

/// When [`report`](fn@crate::shape_report::report) has written every crate's
/// document, the answer it gives shall be
/// [`shape_status`](fn@crate::shape_report::shape_status)'s for the
/// configured workspace level, every crate's
/// [`slice_table_of`](fn@crate::shape_report::slice_table_of) rows together,
/// and the sum of every crate's
/// [`unattributed_count`](fn@crate::shape_report::unattributed_count).
#[derive(Spec)]
pub struct TheRunAnswersTheShapeStatusOfEveryCratesSliceRows;

// ---- Burn-down: shape.md counts and reports a pinned leaf ---------------------

/// When [`is_pinned`](fn@crate::shape_report::is_pinned) is given a
/// [`Shape`](lid_rs_shape::Shape) that is public, not flow, and marked
/// `#[leaf]`, whose file is one of `slice_mods`, the answer it gives shall
/// be `true`.
#[derive(Spec)]
pub struct APublicNonFlowMarkedLeafWhoseFileIsASliceModIsPinned;

/// When [`is_pinned`](fn@crate::shape_report::is_pinned) is given a
/// [`Shape`](lid_rs_shape::Shape) that is flow, the answer it gives shall be
/// `false`, whatever its other fields carry.
#[derive(Spec)]
pub struct AFlowFunctionIsNotPinned;

/// When [`is_pinned`](fn@crate::shape_report::is_pinned) is given a
/// [`Shape`](lid_rs_shape::Shape) that is not public, the answer it gives
/// shall be `false`, whatever its other fields carry.
#[derive(Spec)]
pub struct APrivateFunctionIsNotPinned;

/// When [`is_pinned`](fn@crate::shape_report::is_pinned) is given a
/// [`Shape`](lid_rs_shape::Shape) that is public, not flow, and not marked
/// `#[leaf]`, whose file is one of `slice_mods`, the answer it gives shall
/// be `false`.
#[derive(Spec)]
pub struct AnUnmarkedPublicNonFlowLeafInASliceModIsNotPinned;

/// When [`is_pinned`](fn@crate::shape_report::is_pinned) is given a
/// [`Shape`](lid_rs_shape::Shape) that is public, not flow, and marked
/// `#[leaf]`, whose file is not one of `slice_mods`, the answer it gives
/// shall be `false`.
#[derive(Spec)]
pub struct AMarkedLeafOutsideSliceModsIsNotPinned;

/// When [`outcome_of`](fn@crate::shape_report::outcome_of) is given a
/// root that a pinned leaf's file lies under, the
/// [`Outcome`](crate::shape_report::Outcome) it answers shall carry that
/// file, in `pinned`, as a path relative to the root.
#[derive(Spec)]
pub struct APinnedLeafsFileIsCarriedRelativeToTheRoot;

/// When [`slice_table_of`](fn@crate::shape_report::slice_table_of) builds
/// the rows for an [`Outcome`](crate::shape_report::Outcome), the `pinned`
/// of each [`SliceRow`](crate::shape_report::SliceRow) it answers shall be
/// the number of that outcome's pinned leaves `slice_of_file` attributes to
/// the row's slice.
#[derive(Spec)]
pub struct ASlicesPinnedCountIsTheNumberOfPinnedLeavesAttributedToIt;

/// When [`pinned_table_text`](fn@crate::shape_report::pinned_table_text)
/// renders rows, its text shall be the rows `| Slice | Pinned |` and
/// `|---|---|`, then one row `| <slice> | <p> |` for each
/// [`SliceRow`](crate::shape_report::SliceRow) in the order given, `<p>`
/// being that row's `pinned` field, and nothing else.
#[derive(Spec)]
pub struct ThePinnedTableHasOneRowPerSliceRowInTheOrderGiven;

/// When [`report`](fn@crate::shape_report::report) runs over a crate whose
/// slice `mod.rs` holds one public, non-flow function marked `#[leaf]`, the
/// `shape.md` it writes for that crate shall carry `1` in that slice's
/// Pinned row.
#[derive(Spec)]
pub struct AMarkedLeafInASliceModMakesThatSlicesPinnedRowOne;
