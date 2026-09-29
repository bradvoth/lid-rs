#![doc = include_str!("lld.md")]
pub mod spec;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

// Aliased: this slice's own `Outcome` struct (the per-crate findings report,
// below) already holds the type-namespace name `Outcome`, so the derive
// macro and trait `lid_rs::Outcome` re-exports under this alias instead of
// colliding with it (E0255).
use lid_rs::{Outcome as LidOutcome, Traceable, implements, leaf};
use lid_rs_shape::{Finding, Shape};
use serde_json::{Map, Value};

use crate::CargoLidRsError;
use crate::Foreign;
use crate::project::Project;

/// The shape-report slice's message error: the text a failing leaf composed,
/// for [`config_of`], [`slice_levels_of`], [`levels_in`], [`slice_level_of`],
/// [`level_spelled`], [`table_of`], [`level_of`], [`arms_of`], [`names_of`],
/// [`write_document`], [`shape_status`], [`status_of`], [`report`],
/// [`document_written`], [`run`] and [`no_arguments`] — reading the `shape`
/// configuration, writing a crate's own `shape.md`, and the subcommand's own
/// argument refusal.
///
/// A one-variant enum rather than a bare `String`, because the error bound
/// (README §6.5) requires the `Result` error type of every `#[implements]`-cited
/// fn to implement [`LidOutcome`] unless the fn carries `#[lid(untyped_error)]`.
/// `From` both ways keeps each `String` producer and consumer of the error
/// unchanged.
///
/// The variant's field is named, not positional, and that is chosen for the
/// shape pass: `From<String>`'s body is then a struct literal, which is not a
/// call form F1 admits, so the conversion is a leaf. A tuple constructor reads
/// as a call, since telling it from one would mean resolving the name; the
/// conversion would then be flow, and rule V would deny its `String`
/// parameter, which the trait fixes.
#[derive(Debug, LidOutcome)]
pub enum ShapeReportError {
    /// The one way this error occurs: a message a failing leaf composed.
    Failed {
        /// The message text, unchanged from what the failing leaf composed.
        message: String,
    },
}

impl From<String> for ShapeReportError {
    fn from(message: String) -> Self {
        Self::Failed { message }
    }
}

impl From<ShapeReportError> for String {
    fn from(error: ShapeReportError) -> Self {
        match error {
            ShapeReportError::Failed { message } => message,
        }
    }
}

/// [`report`] reaches the crate root's [`Project::root`] through `?`, so the
/// crate root's error crosses into this slice's.
impl From<CargoLidRsError> for ShapeReportError {
    fn from(error: CargoLidRsError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// The two recognised spellings of `shape.level` and of a `shape.slices`
/// entry, and no third.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
pub enum Level {
    /// Findings are counted and written; the run never fails on them.
    Warn,
    /// A finding whose effective level is this — its slice's own `slices`
    /// entry, or the workspace `level` where none names it — fails the run,
    /// naming the total of such findings.
    Deny,
}

/// The five `[workspace.metadata.lid_rs.shape]` settings, each already
/// resolved to README's default where the manifest omits it.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct Config {
    /// What a finding costs the run, for a slice `slices` does not name.
    pub level: Level,
    /// The macros whose bodies read as flow under F6.
    pub allow_macros: Vec<String>,
    /// Rule A's threshold: the arm count at which a leaf's dispatch is a finding.
    pub dispatch_arms: usize,
    /// Rule V's unwrap set.
    pub wrappers: Vec<String>,
    /// Each slice's own level, keyed exactly as `layout` spells that slice;
    /// empty where the manifest names no `slices`.
    pub slices: BTreeMap<String, Level>,
}

/// One row of a crate's per-slice table: a slice, its effective level, and how
/// many of the crate's findings are attributed to it.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct SliceRow {
    /// The slice's name, as `layout` spells it.
    pub slice: String,
    /// The slice's effective level: its own `slices` entry, or the workspace's.
    pub level: Level,
    /// The number of the crate's findings attributed to the slice.
    pub count: usize,
    /// The number of the slice's pinned leaves — a public, non-flow function
    /// marked `#[leaf]`, read only by the pinned table, never by
    /// `slice_table_text`.
    pub pinned: usize,
}

/// One library member: its name and its manifest directory.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct Crate {
    /// The member's package name.
    pub name: String,
    /// The directory the member's `Cargo.toml` sits in — never `src`.
    pub root: PathBuf,
}

/// One crate's findings, every file workspace-relative: `classify`'s own gap
/// findings and `check`'s rule findings, together.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct Outcome {
    /// The crate's findings.
    pub findings: Vec<Finding>,
    /// The crate's pinned leaves — a public, non-flow function marked
    /// `#[leaf]` whose file is one of `slice_mods` — each file rebased
    /// relative to the root exactly as a finding's file is.
    pub pinned: Vec<PathBuf>,
}

/// How many of an [`Outcome`]'s findings fall under each rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Traceable)]
pub struct Counts {
    /// Rule A findings.
    pub a: usize,
    /// Rule B findings.
    pub b: usize,
    /// Rule P findings.
    pub p: usize,
    /// Rule V findings.
    pub v: usize,
    /// Files the pass could not parse.
    pub unparsable: usize,
    /// Module declarations the pass could not follow.
    pub unreachable: usize,
}

/// Reads the project's `shape` configuration, defaulting each absent key to
/// README's value and refusing any present key of the wrong shape, naming it
/// and the value as written.
#[implements(
    spec::TheLevelWarnIsReadAsWarn,
    spec::TheLevelDenyIsReadAsDeny,
    spec::AnAbsentLevelIsWarn,
    spec::AnAbsentAllowMacrosIsTodoAndUnimplemented,
    spec::AnAbsentDispatchArmsIsThree,
    spec::AnAbsentWrappersIsReadmesUnwrapSet,
    spec::APresentWellFormedSettingIsCarriedAsWritten,
    spec::AMalformedLevelIsRefusedNamingItsValue,
    spec::AMalformedDispatchArmsIsRefusedNamingItsValue,
    spec::AListSettingThatIsNotAnArrayOfStringsIsRefusedNamingItsValue,
    spec::AShapeNodeThatIsNotATableIsRefused,
    spec::AnAbsentSlicesTableIsEmpty,
    spec::ASlicesEntryIsReadAsTheLevelItSpells,
    spec::ASlicesNodeThatIsNotATableIsRefused,
    spec::AMalformedSliceLevelIsRefusedNamingTheSliceAndItsValue,
    spec::AnUnknownSliceNameIsRefusedNamingIt,
    spec::ASliceNamedByItsOtherSpellingIsRefusedAsUnknown,
    spec::AnUnknownSliceNameIsRefusedBeforeItsValueIsRead
)]
pub fn config_of(project: &Project) -> Result<Config, ShapeReportError> {
    let table = table_of(project.setting_node("shape").as_ref().map(Foreign))?;
    Ok(Config {
        level: level_of(table.get("level").map(Foreign))?,
        allow_macros: names_of("allow_macros", table.get("allow_macros").map(Foreign), &DEFAULT_ALLOW_MACROS)?,
        dispatch_arms: arms_of(table.get("dispatch_arms").map(Foreign))?,
        wrappers: names_of("wrappers", table.get("wrappers").map(Foreign), &DEFAULT_WRAPPERS)?,
        slices: slice_levels_of(project, table.get("slices").map(Foreign))?,
    })
}

/// The `slices` key: absent is the empty table; a table maps each key naming a
/// slice of [`workspace_slice_names`] to the level its value spells; a node
/// that is not a table is refused naming `slices`, a key naming no slice of
/// the workspace is refused naming it before its value is read, and a value
/// that is neither `"warn"` nor `"deny"` is refused naming its key and the
/// value as written.
#[implements(
    spec::AnAbsentSlicesTableIsEmpty,
    spec::ASlicesEntryIsReadAsTheLevelItSpells,
    spec::ASlicesNodeThatIsNotATableIsRefused,
    spec::AMalformedSliceLevelIsRefusedNamingTheSliceAndItsValue,
    spec::AnUnknownSliceNameIsRefusedNamingIt,
    spec::ASliceNamedByItsOtherSpellingIsRefusedAsUnknown,
    spec::AnUnknownSliceNameIsRefusedBeforeItsValueIsRead
)]
fn slice_levels_of(project: &Project, node: Option<Foreign<'_, Value>>) -> Result<BTreeMap<String, Level>, ShapeReportError> {
    match node.as_deref() {
        None => Ok(BTreeMap::new()),
        Some(Value::Object(table)) => levels_in(&workspace_slice_names(project), Foreign(table)),
        Some(written) => Err(format!("`shape.slices` must be a table, found {written}").into()),
    }
}

/// Every entry of a `slices` table read against `names`, the first refusal
/// answered in place of the whole.
#[implements(
    spec::ASlicesEntryIsReadAsTheLevelItSpells,
    spec::AMalformedSliceLevelIsRefusedNamingTheSliceAndItsValue,
    spec::AnUnknownSliceNameIsRefusedNamingIt,
    spec::ASliceNamedByItsOtherSpellingIsRefusedAsUnknown,
    spec::AnUnknownSliceNameIsRefusedBeforeItsValueIsRead
)]
fn levels_in(names: &BTreeSet<String>, table: Foreign<'_, Map<String, Value>>) -> Result<BTreeMap<String, Level>, ShapeReportError> {
    table.iter().map(|(slice, value)| slice_level_of(names, slice, Foreign(value))).collect()
}

/// One `slices` entry: a key naming no slice of `names` is refused naming it,
/// its value never examined; a known key's value is read by [`level_spelled`].
#[implements(
    spec::ASlicesEntryIsReadAsTheLevelItSpells,
    spec::AnUnknownSliceNameIsRefusedNamingIt,
    spec::ASliceNamedByItsOtherSpellingIsRefusedAsUnknown,
    spec::AnUnknownSliceNameIsRefusedBeforeItsValueIsRead
)]
fn slice_level_of(names: &BTreeSet<String>, slice: &str, value: Foreign<'_, Value>) -> Result<(String, Level), ShapeReportError> {
    names
        .get(slice)
        .ok_or_else(|| format!("`shape.slices` names `{slice}`, which is no slice of the workspace").into())
        .and_then(|known| level_spelled(known, value).map(|level| (known.clone(), level)))
}

/// A known slice's value: `"warn"` is warn, `"deny"` is deny, anything else is
/// refused naming the slice and the value as written.
#[implements(
    spec::ASlicesEntryIsReadAsTheLevelItSpells,
    spec::AMalformedSliceLevelIsRefusedNamingTheSliceAndItsValue
)]
fn level_spelled(slice: &str, value: Foreign<'_, Value>) -> Result<Level, ShapeReportError> {
    match value.as_str() {
        Some("warn") => Ok(Level::Warn),
        Some("deny") => Ok(Level::Deny),
        Some(_) | None => Err(format!("`shape.slices.{slice}` must be \"warn\" or \"deny\", found {}", *value).into()),
    }
}

/// README's `allow_macros`, for a configuration that names none.
const DEFAULT_ALLOW_MACROS: [&str; 2] = ["todo", "unimplemented"];

/// README's `dispatch_arms`, for a configuration that names none.
const DEFAULT_DISPATCH_ARMS: usize = 3;

/// README's `wrappers`, for a configuration that names none.
const DEFAULT_WRAPPERS: [&str; 7] = ["&", "&mut", "Option", "Result", "Vec", "Box", "Arc"];

/// The `shape` node as a table: an absent node is the empty table, and any
/// node that is not a table is refused naming `shape`.
#[implements(spec::AShapeNodeThatIsNotATableIsRefused, spec::AnAbsentLevelIsWarn)]
fn table_of(node: Option<Foreign<'_, Value>>) -> Result<Map<String, Value>, ShapeReportError> {
    match node.as_deref() {
        None => Ok(Map::new()),
        Some(Value::Object(table)) => Ok(table.clone()),
        Some(written) => Err(format!("`shape` in [workspace.metadata.lid_rs] must be a table, found {written}").into()),
    }
}

/// The `level` key: absent or `"warn"` is warn, `"deny"` is deny, anything
/// else is refused naming `level` and the value as written.
#[implements(
    spec::TheLevelWarnIsReadAsWarn,
    spec::TheLevelDenyIsReadAsDeny,
    spec::AnAbsentLevelIsWarn,
    spec::AMalformedLevelIsRefusedNamingItsValue
)]
fn level_of(value: Option<Foreign<'_, Value>>) -> Result<Level, ShapeReportError> {
    match (value.as_deref(), value.as_deref().and_then(Value::as_str)) {
        (None, _) | (_, Some("warn")) => Ok(Level::Warn),
        (_, Some("deny")) => Ok(Level::Deny),
        (Some(written), _) => Err(format!("`shape.level` must be \"warn\" or \"deny\", found {written}").into()),
    }
}

/// The `dispatch_arms` key: absent is README's default, a non-negative
/// integer is carried, anything else is refused naming the value as written.
#[implements(
    spec::AnAbsentDispatchArmsIsThree,
    spec::APresentWellFormedSettingIsCarriedAsWritten,
    spec::AMalformedDispatchArmsIsRefusedNamingItsValue
)]
fn arms_of(value: Option<Foreign<'_, Value>>) -> Result<usize, ShapeReportError> {
    match value {
        None => Ok(DEFAULT_DISPATCH_ARMS),
        Some(written) => written
            .as_u64()
            .and_then(|arms| usize::try_from(arms).ok())
            .ok_or_else(|| format!("`shape.dispatch_arms` must be a non-negative integer, found {}", *written).into()),
    }
}

/// A list key (`allow_macros` or `wrappers`): absent is `default`, an array of
/// strings is carried, anything else is refused naming `key` and the value as
/// written.
#[implements(
    spec::AnAbsentAllowMacrosIsTodoAndUnimplemented,
    spec::AnAbsentWrappersIsReadmesUnwrapSet,
    spec::APresentWellFormedSettingIsCarriedAsWritten,
    spec::AListSettingThatIsNotAnArrayOfStringsIsRefusedNamingItsValue
)]
fn names_of(key: &str, value: Option<Foreign<'_, Value>>, default: &[&str]) -> Result<Vec<String>, ShapeReportError> {
    match value {
        None => Ok(default.iter().map(|name| (*name).to_string()).collect()),
        Some(written) => strings_in(written)
            .ok_or_else(|| format!("`shape.{key}` must be an array of strings, found {}", *written).into()),
    }
}

/// Every element of an array as a string, or `None` where the value is not an
/// array or an element is not a string.
#[implements(
    spec::APresentWellFormedSettingIsCarriedAsWritten,
    spec::AListSettingThatIsNotAnArrayOfStringsIsRefusedNamingItsValue
)]
fn strings_in(value: Foreign<'_, Value>) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|element| element.as_str().map(str::to_string)).collect()
}

/// Every library member of the project, paired with its manifest directory, in
/// `Project::library_members`' order.
#[implements(spec::ThePopulationIsEveryLibraryMemberAtItsManifestDirectory)]
pub fn crates_of(project: &Project) -> Vec<Crate> {
    project
        .library_members()
        .into_iter()
        .filter_map(|name| project.member_dir_named(&name).map(|root| Crate { name, root }))
        .collect()
}

/// Runs the shape pass over one crate and answers its findings, each file
/// rewritten relative to `root` where it lies under it and unchanged where not.
#[implements(
    spec::AnOutcomeCarriesEveryRuleFindingOfTheCrate,
    spec::AnOutcomeCarriesAnUnparsableFile,
    spec::AnOutcomeCarriesAnUnreachableModule,
    spec::AFindingsFileIsCarriedRelativeToTheRoot,
    spec::AFileOutsideTheRootIsCarriedUnchanged,
    spec::APinnedLeafsFileIsCarriedRelativeToTheRoot
)]
pub fn outcome_of(project: &Project, config: &Config, member: &Crate, root: &Path) -> Outcome {
    let (classification, mut findings) = lid_rs_shape::classify(&member.root, &config.allow_macros);
    let signatures = lid_rs_shape::signatures(&member.root);
    let slice_mods = crate::layout::slice_mod_files(project, &member.root);
    findings.extend(lid_rs_shape::check(
        &classification,
        &signatures,
        &slice_mods,
        config.dispatch_arms,
        &config.wrappers,
    ));
    let pinned = classification
        .shapes
        .into_iter()
        .filter(|shape| is_pinned(shape, &slice_mods))
        .map(|shape| rebased(&shape.file, root))
        .collect();
    Outcome { findings: findings.into_iter().map(|finding| relative_to(finding, root)).collect(), pinned }
}

/// The same finding, its file rewritten by [`rebased`].
#[implements(spec::AFindingsFileIsCarriedRelativeToTheRoot, spec::AFileOutsideTheRootIsCarriedUnchanged)]
fn relative_to(finding: Finding, root: &Path) -> Finding {
    match finding {
        Finding::RuleA { file, function, saw } => Finding::RuleA { file: rebased(&file, root), function, saw },
        Finding::RuleB { file, function, saw } => Finding::RuleB { file: rebased(&file, root), function, saw },
        Finding::RuleP { file, function, saw } => Finding::RuleP { file: rebased(&file, root), function, saw },
        Finding::RuleV { file, function, saw } => Finding::RuleV { file: rebased(&file, root), function, saw },
        Finding::Unparsable { file, saw } => Finding::Unparsable { file: rebased(&file, root), saw },
        Finding::Unreachable { file, module, saw } => Finding::Unreachable { file: rebased(&file, root), module, saw },
    }
}

/// `file` relative to `root` where it lies under it, and unchanged where not.
#[implements(spec::AFindingsFileIsCarriedRelativeToTheRoot, spec::AFileOutsideTheRootIsCarriedUnchanged)]
fn rebased(file: &Path, root: &Path) -> PathBuf {
    file.strip_prefix(root).map_or_else(|_| file.to_path_buf(), Path::to_path_buf)
}

/// Whether `shape` is a pinned leaf: public, not flow, marked `#[leaf]`, and
/// its file one of `slice_mods` — rule B's own `violating` predicate with the
/// mark's polarity flipped, not its complement.
#[implements(
    spec::APublicNonFlowMarkedLeafWhoseFileIsASliceModIsPinned,
    spec::AFlowFunctionIsNotPinned,
    spec::APrivateFunctionIsNotPinned,
    spec::AnUnmarkedPublicNonFlowLeafInASliceModIsNotPinned,
    spec::AMarkedLeafOutsideSliceModsIsNotPinned
)]
#[leaf]
pub fn is_pinned(shape: &Shape, slice_mods: &[PathBuf]) -> bool {
    shape.public && !shape.flow && shape.marked_leaf && slice_mods.contains(&shape.file)
}

/// One tally of an outcome's findings under each rule.
#[implements(spec::EachCountIsTheNumberOfFindingsUnderItsRule)]
pub fn counts_of(outcome: &Outcome) -> Counts {
    outcome.findings.iter().fold(Counts::default(), counted)
}

/// `counts` with one more under `finding`'s rule.
#[implements(spec::EachCountIsTheNumberOfFindingsUnderItsRule)]
fn counted(counts: Counts, finding: &Finding) -> Counts {
    match finding {
        Finding::RuleA { .. } => Counts { a: counts.a + 1, ..counts },
        Finding::RuleB { .. } => Counts { b: counts.b + 1, ..counts },
        Finding::RuleP { .. } => Counts { p: counts.p + 1, ..counts },
        Finding::RuleV { .. } => Counts { v: counts.v + 1, ..counts },
        Finding::Unparsable { .. } => Counts { unparsable: counts.unparsable + 1, ..counts },
        Finding::Unreachable { .. } => Counts { unreachable: counts.unreachable + 1, ..counts },
    }
}

/// A finding read as the parts both its sort key and its line are made of.
struct Parts<'a> {
    /// The rule's place in the order `A`, `B`, `P`, `V`, `unparsable`,
    /// `unreachable`.
    rank: u8,
    /// The rule as a line spells it.
    rule: &'static str,
    /// The file the finding names.
    file: &'a Path,
    /// The function or module the finding names; none for an unparsable file.
    item: Option<&'a str>,
    /// What the pass saw.
    saw: &'a str,
}

/// The parts of one finding, by its variant.
#[implements(
    spec::FindingsSortFirstByRuleIncludingRuleP,
    spec::AFindingsLineIsItsRuleFileItemAndSawIncludingRuleP,
    spec::AnUnparsableFindingsLineCarriesADashForItsItem
)]
fn parts_of(finding: &Finding) -> Parts<'_> {
    match finding {
        Finding::RuleA { file, function, saw } => Parts { rank: 0, rule: "A", file, item: Some(function), saw },
        Finding::RuleB { file, function, saw } => Parts { rank: 1, rule: "B", file, item: Some(function), saw },
        Finding::RuleP { file, function, saw } => Parts { rank: 2, rule: "P", file, item: Some(function), saw },
        Finding::RuleV { file, function, saw } => Parts { rank: 3, rule: "V", file, item: Some(function), saw },
        Finding::Unparsable { file, saw } => Parts { rank: 4, rule: "unparsable", file, item: None, saw },
        Finding::Unreachable { file, module, saw } => {
            Parts { rank: 5, rule: "unreachable", file, item: Some(module), saw }
        }
    }
}

/// A finding's sort key: rule, the file's `/`-joined string, item, `saw`.
#[implements(
    spec::FindingsSortFirstByRuleIncludingRuleP,
    spec::FindingsOfOneRuleSortByTheirFilesSlashJoinedString,
    spec::FindingsAgreeingOnRuleAndFileSortByItem,
    spec::FindingsAgreeingOnRuleFileAndItemSortBySaw
)]
fn key_of(finding: &Finding) -> (u8, String, Option<String>, String) {
    let parts = parts_of(finding);
    let file = parts.file.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/");
    (parts.rank, file, parts.item.map(str::to_string), parts.saw.to_string())
}

/// The same findings in the total order: rule, then the file's `/`-joined
/// string, then item, then `saw`.
#[implements(
    spec::SortingKeepsEveryFinding,
    spec::FindingsSortFirstByRuleIncludingRuleP,
    spec::FindingsOfOneRuleSortByTheirFilesSlashJoinedString,
    spec::FindingsAgreeingOnRuleAndFileSortByItem,
    spec::FindingsAgreeingOnRuleFileAndItemSortBySaw
)]
pub fn sorted(outcome: Outcome) -> Outcome {
    let mut findings = outcome.findings;
    findings.sort_by_cached_key(key_of);
    Outcome { findings, pinned: outcome.pinned }
}

/// One finding as one bare line: its rule, file, item (`-` for an unparsable
/// file) and what the pass saw.
#[implements(
    spec::AFindingsLineIsItsRuleFileItemAndSawIncludingRuleP,
    spec::AnUnparsableFindingsLineCarriesADashForItsItem
)]
pub fn line_for(finding: &Finding) -> String {
    let parts = parts_of(finding);
    let item = parts.item.map_or_else(|| "-".to_string(), |name| format!("`{name}`"));
    format!("{} `{}` {item} — {}", parts.rule, parts.file.display(), parts.saw)
}

/// Where a crate's document sits: `docs/intent/shape.md` under its root.
#[implements(spec::TheDocumentIsDocsIntentShapeMdUnderTheCrateRoot)]
pub fn document_path(crate_root: &Path) -> PathBuf {
    crate_root.join("docs").join("intent").join("shape.md")
}

/// The whole document for a crate: header, count table, then — only when a
/// finding exists — a blank line and one `- `-prefixed line per sorted finding.
#[implements(
    spec::TheDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice,
    spec::TheCountTableHasOneRowPerRuleInAFixedOrderIncludingRuleP,
    spec::FindingLinesFollowTheTableInSortedOrder,
    spec::ADocumentWithNoFindingEndsAtItsTable,
    spec::TheDocumentEndsInExactlyOneNewline
)]
pub fn document_for(name: &str, counts: &Counts, outcome: &Outcome) -> String {
    let lines: String =
        sorted(outcome.clone()).findings.iter().map(|finding| format!("- {}\n", line_for(finding))).collect();
    format!(
        "# Shape findings — {name}\n\
         \n\
         Generated by `cargo lid-rs shape`; do not edit.\n\
         \n\
         | Rule | Findings |\n\
         |---|---|\n\
         | A | {} |\n\
         | B | {} |\n\
         | P | {} |\n\
         | V | {} |\n\
         | unparsable | {} |\n\
         | unreachable | {} |\n\
         {}",
        counts.a,
        counts.b,
        counts.p,
        counts.v,
        counts.unparsable,
        counts.unreachable,
        findings_section(lines)
    )
}

/// The finding lines as they follow the table: nothing where there are none,
/// and otherwise a blank line and then the lines.
#[implements(
    spec::FindingLinesFollowTheTableInSortedOrder,
    spec::ADocumentWithNoFindingEndsAtItsTable,
    spec::TheDocumentEndsInExactlyOneNewline
)]
fn findings_section(lines: String) -> String {
    if lines.is_empty() { lines } else { format!("\n{lines}") }
}

/// Writes a crate's document text at its path, creating `docs/intent` on
/// demand; a failure is a refusal naming the path.
#[implements(spec::WritingTheDocumentCreatesItsDirectoryOnDemand, spec::AFailedWriteIsRefusedNamingThePath)]
pub fn write_document(crate_root: &Path, text: &str) -> Result<(), ShapeReportError> {
    let path = document_path(crate_root);
    // `document_path` joins onto `crate_root`, so the parent always exists as a
    // value; the fallback is `crate_root` rather than an error arm no input can
    // reach.
    let parent = path.parent().unwrap_or(crate_root);
    std::fs::create_dir_all(parent).map_err(|e| format!("creating the directory for {}: {e}", path.display()))?;
    std::fs::write(&path, text).map_err(|e| format!("writing {}: {e}", path.display()).into())
}

/// The slice a finding of the crate at `crate_root` is attributed to:
/// [`layout::slice_owning`](crate::layout::slice_owning)'s answer for the
/// finding's file joined back onto `root` — the file the pass read, whether
/// the outcome carries it relative to `root` or unchanged outside it.
#[implements(
    spec::AFindingUnderTheRootIsAttributedByItsFileJoinedOntoTheRoot,
    spec::AFindingOutsideTheRootIsAttributedByItsUnchangedFile
)]
pub fn slice_of(project: &Project, crate_root: &Path, root: &Path, finding: &Finding) -> Option<String> {
    slice_of_file(project, crate_root, root, parts_of(finding).file)
}

/// The slice owning `file` — a finding's or a pinned leaf's — reconstructed
/// absolute under `root` and answered by
/// [`layout::slice_owning`](crate::layout::slice_owning), shared attribution
/// for both.
#[implements(
    spec::AFindingUnderTheRootIsAttributedByItsFileJoinedOntoTheRoot,
    spec::AFindingOutsideTheRootIsAttributedByItsUnchangedFile,
    spec::ASlicesPinnedCountIsTheNumberOfPinnedLeavesAttributedToIt,
    spec::AMarkedLeafInASliceModMakesThatSlicesPinnedRowOne
)]
fn slice_of_file(project: &Project, crate_root: &Path, root: &Path, file: &Path) -> Option<String> {
    // `Path::join` onto an absolute path answers that path, so a file carried
    // unchanged outside `root` is reconstructed exactly as one under it.
    crate::layout::slice_owning(project, crate_root, &root.join(file))
}

/// A crate's per-slice rows: one per slice the crate holds, plus one per other
/// slice a finding of `outcome` is attributed to, each named once, counted by
/// [`slice_of`], at its effective level, in slice-name order.
#[implements(
    spec::ASlicesCountIsTheNumberOfFindingsAttributedToIt,
    spec::EverySliceOfTheCrateHasARow,
    spec::ASliceOfAnotherCrateAFindingIsAttributedToHasARow,
    spec::EachSliceHasExactlyOneRow,
    spec::SliceRowsSortBySliceName,
    spec::ANamedSliceTakesItsConfiguredLevel,
    spec::AnUnnamedSliceTakesTheWorkspaceLevel,
    spec::ASlicesPinnedCountIsTheNumberOfPinnedLeavesAttributedToIt
)]
pub fn slice_table_of(
    project: &Project,
    config: &Config,
    crate_root: &Path,
    root: &Path,
    outcome: &Outcome,
) -> Vec<SliceRow> {
    let own: BTreeMap<String, usize> =
        crate::layout::slices_of(project, crate_root).into_iter().map(|slice| (slice, 0)).collect();
    let counts = outcome
        .findings
        .iter()
        .filter_map(|finding| slice_of(project, crate_root, root, finding))
        .fold(own, |mut counts, slice| {
            *counts.entry(slice).or_default() += 1;
            counts
        });
    let pinned: BTreeMap<String, usize> = outcome
        .pinned
        .iter()
        .filter_map(|file| slice_of_file(project, crate_root, root, file))
        .fold(BTreeMap::new(), |mut pinned, slice| {
            *pinned.entry(slice).or_default() += 1;
            pinned
        });
    counts
        .into_iter()
        .map(|(slice, count)| SliceRow {
            level: config.slices.get(&slice).copied().unwrap_or(config.level),
            pinned: pinned.get(&slice).copied().unwrap_or(0),
            slice,
            count,
        })
        .collect()
}

/// How many of `outcome`'s findings [`slice_of`] attributes to no slice.
#[implements(spec::TheUnattributedCountIsTheNumberOfFindingsInNoSlice)]
pub fn unattributed_count(project: &Project, crate_root: &Path, root: &Path, outcome: &Outcome) -> usize {
    outcome.findings.iter().filter(|finding| slice_of(project, crate_root, root, finding).is_none()).count()
}

/// Every slice of the workspace: the union of
/// [`layout::slices_of`](crate::layout::slices_of) over every crate
/// [`crates_of`] answers.
#[implements(spec::TheWorkspacesSliceNamesAreEveryCratesSlices)]
pub fn workspace_slice_names(project: &Project) -> BTreeSet<String> {
    crates_of(project).iter().flat_map(|member| crate::layout::slices_of(project, &member.root)).collect()
}

/// The per-slice table's bytes: its header and separator, one row per
/// [`SliceRow`] in the order given, and — only when `unattributed` is above
/// zero — a closing `(no slice)` row at `workspace_level`, each level spelled
/// as the configuration spells it, ending in exactly one newline.
#[implements(
    spec::TheSliceTableHasOneRowPerSliceRowInTheOrderGiven,
    spec::TheLevelColumnIsSpelledAsConfigured,
    spec::UnattributedFindingsEndTheTableWithANoSliceRow,
    spec::NoUnattributedFindingMeansNoNoSliceRow,
    spec::TheSliceTableEndsInExactlyOneNewline
)]
pub fn slice_table_text(rows: &[SliceRow], workspace_level: Level, unattributed: usize) -> String {
    let lines: String = rows.iter().map(|row| row_line(&row.slice, row.level, row.count)).collect();
    format!("| Slice | Level | Findings |\n|---|---|---|\n{lines}{}", no_slice_row(workspace_level, unattributed))
}

/// One row of the per-slice table, its level spelled by [`spelled`].
#[implements(
    spec::TheSliceTableHasOneRowPerSliceRowInTheOrderGiven,
    spec::TheLevelColumnIsSpelledAsConfigured,
    spec::UnattributedFindingsEndTheTableWithANoSliceRow,
    spec::TheSliceTableEndsInExactlyOneNewline
)]
fn row_line(slice: &str, level: Level, count: usize) -> String {
    format!("| {slice} | {} | {count} |\n", spelled(level))
}

/// The closing `(no slice)` row at the workspace level where some finding is
/// attributed to no slice, and nothing where none is.
#[implements(spec::UnattributedFindingsEndTheTableWithANoSliceRow, spec::NoUnattributedFindingMeansNoNoSliceRow)]
fn no_slice_row(workspace_level: Level, unattributed: usize) -> String {
    if unattributed > 0 { row_line("(no slice)", workspace_level, unattributed) } else { String::new() }
}

/// A level as the configuration spells it: `warn` or `deny`, never `Level`'s
/// `Debug` output.
#[implements(spec::TheLevelColumnIsSpelledAsConfigured)]
fn spelled(level: Level) -> &'static str {
    match level {
        Level::Warn => "warn",
        Level::Deny => "deny",
    }
}

/// The pinned table's bytes: its header and separator, then one
/// `| <slice> | <p> |` row per [`SliceRow`] in the order given, ending in
/// exactly one newline, with no `(no slice)` row.
#[implements(spec::ThePinnedTableHasOneRowPerSliceRowInTheOrderGiven)]
#[leaf]
pub fn pinned_table_text(rows: &[SliceRow]) -> String {
    let lines: String = rows.iter().map(|row| format!("| {} | {} |\n", row.slice, row.pinned)).collect();
    format!("| Slice | Pinned |\n|---|---|\n{lines}")
}

/// The whole of a crate's `shape.md`: [`document_for`]'s text, a blank line,
/// [`slice_table_text`]'s, a blank line, then [`pinned_table_text`]'s.
#[implements(spec::ThePinnedTableFollowsTheSliceTableAfterABlankLine)]
pub fn document_text(
    name: &str,
    counts: &Counts,
    outcome: &Outcome,
    rows: &[SliceRow],
    workspace_level: Level,
    unattributed: usize,
) -> String {
    format!(
        "{}\n{}\n{}",
        document_for(name, counts, outcome),
        slice_table_text(rows, workspace_level, unattributed),
        pinned_table_text(rows),
    )
}

/// What the run answers over every crate's rows, flattened, and the
/// workspace-wide unattributed total: a refusal naming the total of denying
/// findings and each denying slice once, in sorted order, where any row at
/// [`Level::Deny`] carries a finding or an unattributed finding falls under a
/// denying workspace level; `Ok(())` otherwise.
#[implements(
    spec::WarnEverywhereNeverFails,
    spec::NoDenyingFindingPassesTheRun,
    spec::ADenyingSliceWithAFindingFailsTheRun,
    spec::UnattributedFindingsUnderAWorkspaceDenyFailTheRun,
    spec::ADenyRefusalNamesTheTotalOfDenyingFindings,
    spec::ADenyRefusalNamesEachDenyingSliceOnceInSortedOrder
)]
pub fn shape_status(workspace_level: Level, rows: &[SliceRow], unattributed_total: usize) -> Result<(), ShapeReportError> {
    status_of(&denying_of(workspace_level, rows, unattributed_total))
}

/// Every denying slice holding a finding, `(no slice)` among them where the
/// unattributed findings fall under a denying workspace level, each with its
/// findings summed across every row naming it.
#[implements(
    spec::WarnEverywhereNeverFails,
    spec::NoDenyingFindingPassesTheRun,
    spec::ADenyingSliceWithAFindingFailsTheRun,
    spec::UnattributedFindingsUnderAWorkspaceDenyFailTheRun,
    spec::ADenyRefusalNamesTheTotalOfDenyingFindings,
    spec::ADenyRefusalNamesEachDenyingSliceOnceInSortedOrder
)]
fn denying_of(workspace_level: Level, rows: &[SliceRow], unattributed_total: usize) -> BTreeMap<String, usize> {
    rows.iter()
        .map(|row| (row.slice.as_str(), row.level, row.count))
        .chain(std::iter::once(("(no slice)", workspace_level, unattributed_total)))
        .filter(|(_, level, count)| *level == Level::Deny && *count > 0)
        .fold(BTreeMap::new(), |mut denying, (slice, _, count)| {
            *denying.entry(slice.to_string()).or_default() += count;
            denying
        })
}

/// `Ok(())` where no finding denies, and otherwise a refusal naming the total
/// and each denying slice in sorted order.
#[implements(
    spec::WarnEverywhereNeverFails,
    spec::NoDenyingFindingPassesTheRun,
    spec::ADenyingSliceWithAFindingFailsTheRun,
    spec::UnattributedFindingsUnderAWorkspaceDenyFailTheRun,
    spec::ADenyRefusalNamesTheTotalOfDenyingFindings,
    spec::ADenyRefusalNamesEachDenyingSliceOnceInSortedOrder
)]
fn status_of(denying: &BTreeMap<String, usize>) -> Result<(), ShapeReportError> {
    match denying.values().sum::<usize>() {
        0 => Ok(()),
        total => Err(format!(
            "shape: {total} finding(s) at level deny, in {}",
            denying.keys().map(String::as_str).collect::<Vec<_>>().join(", ")
        )
        .into()),
    }
}

/// The testable core over an already-loaded project: resolves the root once,
/// reads the configuration, prints every crate's findings, writes every
/// crate's [`document_text`], then answers [`shape_status`] last.
#[implements(
    spec::AnUnresolvableRootIsRefusedBeforeAnyCrate,
    spec::AMalformedConfigurationRefusesTheRun,
    spec::EveryCrateGetsItsDocument,
    spec::DocumentsAreWrittenBeforeADenyRefusal,
    spec::EachCratesDocumentIsItsDocumentText,
    spec::TheRunAnswersTheShapeStatusOfEveryCratesSliceRows,
    spec::AMarkedLeafInASliceModMakesThatSlicesPinnedRowOne
)]
pub fn report(project: &Project) -> Result<(), ShapeReportError> {
    let root = project.root()?;
    let config = config_of(project)?;
    let crates = crates_of(project);
    let outcomes: Vec<Outcome> =
        crates.iter().map(|member| sorted(outcome_of(project, &config, member, &root))).collect();
    outcomes.iter().flat_map(|outcome| &outcome.findings).for_each(|finding| println!("{}", line_for(finding)));
    let written = crates
        .iter()
        .zip(&outcomes)
        .map(|(member, outcome)| document_written(project, &config, &root, member, outcome))
        .collect::<Result<Vec<_>, ShapeReportError>>()?;
    let unattributed_total = written.iter().map(|(_, unattributed)| unattributed).sum();
    let rows: Vec<SliceRow> = written.into_iter().flat_map(|(rows, _)| rows).collect();
    shape_status(config.level, &rows, unattributed_total)
}

/// Writes one crate's [`document_text`] and answers the rows and the
/// unattributed count it was rendered from, for [`shape_status`].
#[implements(
    spec::EveryCrateGetsItsDocument,
    spec::DocumentsAreWrittenBeforeADenyRefusal,
    spec::EachCratesDocumentIsItsDocumentText,
    spec::TheRunAnswersTheShapeStatusOfEveryCratesSliceRows
)]
fn document_written(
    project: &Project,
    config: &Config,
    root: &Path,
    member: &Crate,
    outcome: &Outcome,
) -> Result<(Vec<SliceRow>, usize), ShapeReportError> {
    let rows = slice_table_of(project, config, &member.root, root, outcome);
    let unattributed = unattributed_count(project, &member.root, root, outcome);
    let text = document_text(&member.name, &counts_of(outcome), outcome, &rows, config.level, unattributed);
    write_document(&member.root, &text).map(|()| (rows, unattributed))
}

/// Runs `shape` for the project the current directory belongs to; any argument
/// is rejected by name.
#[implements(spec::AnyArgumentIsRejectedByName)]
pub fn run(args: &[String]) -> Result<(), ShapeReportError> {
    no_arguments(args)?;
    report(&Project::load()?)
}

/// Accepts only the empty argument list, refusing any other by its first
/// argument's name.
#[implements(spec::AnyArgumentIsRejectedByName)]
fn no_arguments(args: &[String]) -> Result<(), ShapeReportError> {
    match args {
        [] => Ok(()),
        [flag, ..] => Err(format!("unknown argument `{flag}` for shape; it takes none").into()),
    }
}

#[cfg(test)]
mod tests {
    //! One validation per claim of `spec.rs`.
    //!
    //! The pure items — [`counts_of`], [`sorted`], [`line_for`],
    //! [`document_for`] — are handed findings written by hand.
    //! [`config_of`] and [`crates_of`] are handed a `cargo metadata` document
    //! written here and parsed through [`Project::from_json`]. [`outcome_of`]
    //! and [`report`] run the real pass over scratch crates whose source
    //! provably yields the findings expected: an unmarked public leaf in a
    //! slice's `mod.rs` for rule B, a file `syn` cannot parse, a `#[path]`
    //! naming no literal. [`slice_of`], [`slice_table_of`],
    //! [`unattributed_count`] and [`workspace_slice_names`] read real layout:
    //! scratch members holding module slices, an old-form slice, a crate-root
    //! slice, and a proc-macro member whose manifest names another member as
    //! its companion, so that a finding there belongs to a slice of another
    //! crate. [`slice_table_text`], [`document_text`] and [`shape_status`] are
    //! handed rows written by hand.
    //!
    //! Every expectation is a literal. The sort claims each hand [`sorted`]
    //! findings in the reverse of the expected order, tied on every earlier key
    //! and ordered against the expectation on every later one, so that neither
    //! an identity nor a sort on the wrong key passes.

    use lid_rs::validates;

    use super::*;
    use crate::phase::fixture;

    // ---- Fixtures ----------------------------------------------------------------

    /// The `cargo metadata` document for a workspace at `root` with those
    /// members, each `(name, target kind)` rooted at `root/<name>`, and the
    /// `[workspace.metadata.lid_rs] shape` node given as JSON — no
    /// `metadata` at all where it is `None`.
    fn metadata(root: &Path, members: &[(&str, &str)], shape: Option<&str>) -> String {
        let packages: Vec<String> =
            members.iter().map(|(name, kind)| package_node(name, &root.join(name), kind, None)).collect();
        metadata_of(root, &packages, shape)
    }

    /// One member's package node: its manifest directory `dir`, its one
    /// target's kind, and the `[package.metadata.lid_rs] companion` it names,
    /// where it names one.
    fn package_node(name: &str, dir: &Path, kind: &str, companion: Option<&str>) -> String {
        let package_metadata = companion
            .map_or_else(|| "null".to_string(), |companion| format!(r#"{{"lid_rs":{{"companion":"{companion}"}}}}"#));
        format!(
            r#"{{"name":"{name}","manifest_path":"{}","metadata":{package_metadata},"targets":[{{"kind":["{kind}"],"name":"{name}"}}]}}"#,
            dir.join("Cargo.toml").display()
        )
    }

    /// The `cargo metadata` document for a workspace at `root` holding those
    /// package nodes, with that `shape` node.
    fn metadata_of(root: &Path, packages: &[String], shape: Option<&str>) -> String {
        let workspace_metadata =
            shape.map_or_else(|| "null".to_string(), |shape| format!(r#"{{"lid_rs":{{"shape":{shape}}}}}"#));
        format!(
            r#"{{"workspace_root":"{}","target_directory":"{}","metadata":{workspace_metadata},"packages":[{}]}}"#,
            root.display(),
            root.join("target").display(),
            packages.join(",")
        )
    }

    /// The project at `root` with those members and that `shape` node.
    fn project(root: &Path, members: &[(&str, &str)], shape: Option<&str>) -> Project {
        Project::from_json(&metadata(root, members, shape)).expect("the metadata document parses")
    }

    /// The project at `root` holding those package nodes, naming no `shape`.
    fn project_of(root: &Path, packages: &[String]) -> Project {
        Project::from_json(&metadata_of(root, packages, None)).expect("the metadata document parses")
    }

    /// What [`config_of`] answers for a one-member workspace whose `shape`
    /// node is the JSON given, or which names none.
    fn configured(shape: Option<&str>) -> Result<Config, String> {
        Ok(config_of(&project(Path::new("/w"), &[("app", "lib")], shape))?)
    }

    /// The refusal [`config_of`] answers for a `shape` node.
    fn refusal(shape: &str) -> String {
        configured(Some(shape)).expect_err("a malformed `shape` setting is refused")
    }

    /// Owned names.
    fn strings(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_string()).collect()
    }

    /// A configuration, spelled out.
    fn config(level: Level, allow_macros: &[&str], dispatch_arms: usize, wrappers: &[&str]) -> Config {
        Config {
            level,
            allow_macros: strings(allow_macros),
            dispatch_arms,
            wrappers: strings(wrappers),
            slices: BTreeMap::new(),
        }
    }

    /// README's `allow_macros`.
    const README_MACROS: [&str; 2] = ["todo", "unimplemented"];

    /// README's `wrappers`.
    const README_WRAPPERS: [&str; 7] = ["&", "&mut", "Option", "Result", "Vec", "Box", "Arc"];

    /// A fresh, canonical scratch directory.
    fn scratch(name: &str) -> PathBuf {
        fixture::scratch(name).canonicalize().expect("the scratch root")
    }

    /// Writes one file under `root`, creating the directories above it.
    fn write_at(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("the path has a parent")).expect("create the directories");
        std::fs::write(path, content).expect("write the file");
    }

    /// A crate at `crate_root` whose one module slice, `hello`, holds the
    /// public leaves named in its `mod.rs` — each a rule B finding, since none
    /// carries `#[leaf]`.
    fn with_public_leaves(crate_root: &Path, leaves: &[&str]) {
        write_at(crate_root, "src/lib.rs", "pub mod hello;\n");
        write_at(crate_root, "src/hello/lld.md", "# hello\n");
        let source: String =
            leaves.iter().map(|leaf| format!("pub fn {leaf}() {{ let total = left + right; answer(total) }}\n")).collect();
        write_at(crate_root, "src/hello/mod.rs", &source);
    }

    /// A crate at `crate_root` whose one module slice, `hello`, holds one
    /// public, non-flow function marked `#[leaf]` — a pinned leaf, allowed
    /// and counted, never a rule B finding.
    fn with_marked_leaf(crate_root: &Path, leaf: &str) {
        write_at(crate_root, "src/lib.rs", "pub mod hello;\n");
        write_at(crate_root, "src/hello/lld.md", "# hello\n");
        write_at(
            crate_root,
            "src/hello/mod.rs",
            &format!("#[leaf]\npub fn {leaf}() {{ let total = left + right; answer(total) }}\n"),
        );
    }

    /// A crate at `crate_root` holding one flow function and nothing any rule
    /// reports.
    fn clean(crate_root: &Path) {
        write_at(crate_root, "src/lib.rs", "pub fn works() { answer(input) }\n");
    }

    /// The document at a crate's `docs/intent/shape.md`, read.
    fn document_at(crate_root: &Path) -> String {
        std::fs::read_to_string(crate_root.join("docs/intent/shape.md")).expect("the document was written")
    }

    fn rule_a(file: &str, function: &str, saw: &str) -> Finding {
        Finding::RuleA { file: PathBuf::from(file), function: function.to_string(), saw: saw.to_string() }
    }

    fn rule_b(file: &str, function: &str, saw: &str) -> Finding {
        Finding::RuleB { file: PathBuf::from(file), function: function.to_string(), saw: saw.to_string() }
    }

    fn rule_p(file: &str, function: &str, saw: &str) -> Finding {
        Finding::RuleP { file: PathBuf::from(file), function: function.to_string(), saw: saw.to_string() }
    }

    fn rule_v(file: &str, function: &str, saw: &str) -> Finding {
        Finding::RuleV { file: PathBuf::from(file), function: function.to_string(), saw: saw.to_string() }
    }

    fn unparsable(file: &str, saw: &str) -> Finding {
        Finding::Unparsable { file: PathBuf::from(file), saw: saw.to_string() }
    }

    fn unreachable(file: &str, module: &str, saw: &str) -> Finding {
        Finding::Unreachable { file: PathBuf::from(file), module: module.to_string(), saw: saw.to_string() }
    }

    /// A pinned-leaf candidate at `file`: public, not flow, marked `#[leaf]`
    /// — every `is_pinned` test overrides the one field whose conjunct it
    /// isolates, via `..pinnable(file)`.
    fn pinnable(file: &str) -> Shape {
        Shape {
            file: PathBuf::from(file),
            function: "f".to_string(),
            public: true,
            flow: false,
            first_failed: Some(1),
            dispatch_arity: 0,
            marked_leaf: true,
            marked_flow: false,
        }
    }

    /// Each finding of an outcome as its rule, its file and the item it
    /// names, ordered by the tuple so that a test can state them without
    /// relying on the order [`outcome_of`] found them in. `saw` is left out:
    /// what the pass saw is `lid-rs-shape`'s answer, not this slice's.
    fn named(outcome: &Outcome) -> Vec<(&'static str, PathBuf, Option<String>)> {
        let mut named: Vec<(&'static str, PathBuf, Option<String>)> = outcome
            .findings
            .iter()
            .map(|finding| match finding {
                Finding::RuleA { file, function, .. } => ("A", file.clone(), Some(function.clone())),
                Finding::RuleB { file, function, .. } => ("B", file.clone(), Some(function.clone())),
                Finding::RuleP { file, function, .. } => ("P", file.clone(), Some(function.clone())),
                Finding::RuleV { file, function, .. } => ("V", file.clone(), Some(function.clone())),
                Finding::Unparsable { file, .. } => ("unparsable", file.clone(), None),
                Finding::Unreachable { file, module, .. } => ("unreachable", file.clone(), Some(module.clone())),
            })
            .collect();
        named.sort();
        named
    }

    /// The document of the crate `clean`, holding no finding at all.
    const EMPTY_DOCUMENT_OF_CLEAN: &str = "# Shape findings — clean\n\
        \n\
        Generated by `cargo lid-rs shape`; do not edit.\n\
        \n\
        | Rule | Findings |\n\
        |---|---|\n\
        | A | 0 |\n\
        | B | 0 |\n\
        | P | 0 |\n\
        | V | 0 |\n\
        | unparsable | 0 |\n\
        | unreachable | 0 |\n";

    /// The document `report` writes for the crate `clean`: its finding
    /// document, a blank line, a per-slice table of no row, a blank line, and
    /// a pinned table of no row, since `clean` holds no slice and no finding.
    const REPORTED_DOCUMENT_OF_CLEAN: &str = "# Shape findings — clean\n\
        \n\
        Generated by `cargo lid-rs shape`; do not edit.\n\
        \n\
        | Rule | Findings |\n\
        |---|---|\n\
        | A | 0 |\n\
        | B | 0 |\n\
        | P | 0 |\n\
        | V | 0 |\n\
        | unparsable | 0 |\n\
        | unreachable | 0 |\n\
        \n\
        | Slice | Level | Findings |\n\
        |---|---|---|\n\
        \n\
        | Slice | Pinned |\n\
        |---|---|\n";

    /// The document `report` writes for the crate `dirty`, holding the one
    /// unmarked public leaf `counted` in its slice `hello`'s `mod.rs`, under
    /// the workspace level `warn` — `hello`'s Pinned row is `0`, since
    /// `counted` carries no `#[leaf]` mark.
    const DOCUMENT_OF_DIRTY_UNDER_WARN: &str = "# Shape findings — dirty\n\
        \n\
        Generated by `cargo lid-rs shape`; do not edit.\n\
        \n\
        | Rule | Findings |\n\
        |---|---|\n\
        | A | 0 |\n\
        | B | 1 |\n\
        | P | 0 |\n\
        | V | 0 |\n\
        | unparsable | 0 |\n\
        | unreachable | 0 |\n\
        \n\
        - B `dirty/src/hello/mod.rs` `counted` — a leaf under F1\n\
        \n\
        | Slice | Level | Findings |\n\
        |---|---|---|\n\
        | hello | warn | 1 |\n\
        \n\
        | Slice | Pinned |\n\
        |---|---|\n\
        | hello | 0 |\n";

    /// The same crate's document under the workspace level `deny`: only the
    /// level of `hello`'s row differs.
    const DOCUMENT_OF_DIRTY_UNDER_DENY: &str = "# Shape findings — dirty\n\
        \n\
        Generated by `cargo lid-rs shape`; do not edit.\n\
        \n\
        | Rule | Findings |\n\
        |---|---|\n\
        | A | 0 |\n\
        | B | 1 |\n\
        | P | 0 |\n\
        | V | 0 |\n\
        | unparsable | 0 |\n\
        | unreachable | 0 |\n\
        \n\
        - B `dirty/src/hello/mod.rs` `counted` — a leaf under F1\n\
        \n\
        | Slice | Level | Findings |\n\
        |---|---|---|\n\
        | hello | deny | 1 |\n\
        \n\
        | Slice | Pinned |\n\
        |---|---|\n\
        | hello | 0 |\n";

    /// The per-slice table's header and separator rows.
    const SLICE_TABLE_HEADER: &str = "| Slice | Level | Findings |\n|---|---|---|\n";

    /// A module slice `slice` of the crate at `crate_root`, its document beside
    /// its `mod.rs`, which holds the public leaves named — each a rule B
    /// finding, since none carries `#[leaf]`. The crate's `lib.rs` is the
    /// caller's to write.
    fn with_leaves_in(crate_root: &Path, slice: &str, leaves: &[&str]) {
        write_at(crate_root, &format!("src/{slice}/lld.md"), &format!("# {slice}\n"));
        let source: String =
            leaves.iter().map(|leaf| format!("pub fn {leaf}() {{ let total = left + right; answer(total) }}\n")).collect();
        write_at(crate_root, &format!("src/{slice}/mod.rs"), &source);
    }

    /// A scratch workspace whose one library member, `app`, is itself no slice
    /// and holds three: `alpha` and `lld_review`, each with its document beside
    /// its code and so spelled as its directory, and `two-phase`, whose
    /// document is still under `docs/intent` and so spelled as written there.
    fn sliced_root(name: &str) -> PathBuf {
        let root = scratch(name);
        let app = root.join("app");
        write_at(&app, "src/lib.rs", "pub mod alpha;\n");
        write_at(&app, "src/alpha/lld.md", "# alpha\n");
        write_at(&app, "src/lld_review/lld.md", "# lld-review\n");
        write_at(&app, "docs/intent/two-phase/lld.md", "# two-phase\n");
        root
    }

    /// What [`config_of`] answers for the workspace at `root`, whose one
    /// member is `app`, under that `shape` node.
    fn configured_at(root: &Path, shape: &str) -> Result<Config, String> {
        Ok(config_of(&project(root, &[("app", "lib")], Some(shape)))?)
    }

    /// A scratch workspace whose one library member, `app`, is itself no slice
    /// and holds the module slices `alpha` and `beta`, with the project
    /// describing it.
    fn two_slice_app(name: &str) -> (PathBuf, Project) {
        let root = scratch(name);
        let app = root.join("app");
        write_at(&app, "src/lib.rs", "pub mod alpha;\npub mod beta;\n");
        write_at(&app, "src/alpha/lld.md", "# alpha\n");
        write_at(&app, "src/beta/lld.md", "# beta\n");
        let project = project(&root, &[("app", "lib")], None);
        (root, project)
    }

    /// A scratch workspace of two members: `host`, a library that is itself no
    /// slice and holds the module slices `zeta` and `mid`; and `host-macros`,
    /// a proc-macro crate that is a crate-root slice and whose manifest names
    /// `host` as its companion, so that `host/src/host_macros` is its presence
    /// in `host` — the shape `lid-rs-macros` has in `lid-rs`.
    fn companion_workspace(name: &str) -> (PathBuf, Project) {
        let root = scratch(name);
        for (relative, content) in [
            ("host-macros/src/lld.md", "# host-macros\n"),
            ("host-macros/src/lib.rs", "//! The host-macros crate.\n"),
            ("host/src/lib.rs", "pub mod zeta;\npub mod mid;\nmod host_macros;\n"),
            ("host/src/zeta/lld.md", "# zeta\n"),
            ("host/src/mid/lld.md", "# mid\n"),
            ("host/src/host_macros/mod.rs", "//! Host-macros' presence in host.\n"),
            ("host/src/host_macros/spec.rs", "//! Claims of host-macros.\n"),
            ("host/src/host_macros/expand.rs", "//! A leaf citing host-macros' claims.\n"),
        ] {
            write_at(&root, relative, content);
        }
        let project = project_of(
            &root,
            &[
                package_node("host", &root.join("host"), "lib", None),
                package_node("host-macros", &root.join("host-macros"), "proc-macro", Some("host")),
            ],
        );
        (root, project)
    }

    /// A configuration at README's defaults, at that workspace level, with
    /// those `slices` entries.
    fn at_level(level: Level, slices: &[(&str, Level)]) -> Config {
        Config {
            slices: slices.iter().map(|(slice, level)| ((*slice).to_string(), *level)).collect(),
            ..config(level, &README_MACROS, 3, &README_WRAPPERS)
        }
    }

    /// One per-slice row, spelled out.
    fn row(slice: &str, level: Level, count: usize) -> SliceRow {
        SliceRow { slice: slice.to_string(), level, count, pinned: 0 }
    }

    /// Each row as its slice and its count, in the order given.
    fn slice_counts(rows: &[SliceRow]) -> Vec<(&str, usize)> {
        rows.iter().map(|row| (row.slice.as_str(), row.count)).collect()
    }

    /// Each row as its slice and its level, in the order given.
    fn slice_levels(rows: &[SliceRow]) -> Vec<(&str, Level)> {
        rows.iter().map(|row| (row.slice.as_str(), row.level)).collect()
    }

    /// Each row as its slice and its `pinned` field, in the order given.
    fn slice_pinned(rows: &[SliceRow]) -> Vec<(&str, usize)> {
        rows.iter().map(|row| (row.slice.as_str(), row.pinned)).collect()
    }

    /// One per-slice row for the pinned table alone: its slice and its
    /// `pinned` field — `level` and `count` are irrelevant to it.
    fn pinned_row(slice: &str, pinned: usize) -> SliceRow {
        SliceRow { slice: slice.to_string(), level: Level::Warn, count: 0, pinned }
    }

    // ---- The subcommand takes no argument ------------------------------------------

    #[test]
    #[validates(spec::AnyArgumentIsRejectedByName)]
    fn any_argument_is_rejected_by_name() {
        let one = String::from(run(&strings(&["--verbose"])).expect_err("an argument is refused"));
        let two = String::from(run(&strings(&["--first", "--second"])).expect_err("arguments are refused"));
        assert!(one.contains("--verbose"), "the refusal names the argument: {one}");
        assert!(two.contains("--first"), "the refusal names the first argument: {two}");
    }

    // ---- Configuration: `level` ----------------------------------------------------

    #[test]
    #[validates(spec::TheLevelWarnIsReadAsWarn)]
    fn the_level_warn_is_read_as_warn() {
        assert_eq!(configured(Some(r#"{"level":"warn","dispatch_arms":4}"#)).map(|read| read.level), Ok(Level::Warn));
    }

    #[test]
    #[validates(spec::TheLevelDenyIsReadAsDeny)]
    fn the_level_deny_is_read_as_deny() {
        assert_eq!(configured(Some(r#"{"level":"deny"}"#)).map(|read| read.level), Ok(Level::Deny));
    }

    #[test]
    #[validates(spec::AnAbsentLevelIsWarn)]
    fn an_absent_level_is_warn() {
        assert_eq!(
            (
                configured(Some(r#"{"dispatch_arms":4}"#)).map(|read| read.level),
                configured(None).map(|read| read.level),
            ),
            (Ok(Level::Warn), Ok(Level::Warn)),
            "a table naming no `level`, and no table at all, both read as warn",
        );
    }

    // ---- Configuration: the other three keys' defaults -----------------------------

    #[test]
    #[validates(spec::AnAbsentAllowMacrosIsTodoAndUnimplemented)]
    fn an_absent_allow_macros_is_todo_and_unimplemented() {
        let expected = Ok(strings(&["todo", "unimplemented"]));
        assert_eq!(configured(Some(r#"{"level":"deny"}"#)).map(|read| read.allow_macros), expected);
        assert_eq!(configured(None).map(|read| read.allow_macros), expected);
    }

    #[test]
    #[validates(spec::AnAbsentDispatchArmsIsThree)]
    fn an_absent_dispatch_arms_is_three() {
        assert_eq!(configured(Some(r#"{"level":"deny"}"#)).map(|read| read.dispatch_arms), Ok(3));
        assert_eq!(configured(None).map(|read| read.dispatch_arms), Ok(3));
    }

    #[test]
    #[validates(spec::AnAbsentWrappersIsReadmesUnwrapSet)]
    fn an_absent_wrappers_is_readmes_unwrap_set() {
        let expected = Ok(strings(&["&", "&mut", "Option", "Result", "Vec", "Box", "Arc"]));
        assert_eq!(configured(Some(r#"{"level":"deny"}"#)).map(|read| read.wrappers), expected);
        assert_eq!(configured(None).map(|read| read.wrappers), expected);
    }

    #[test]
    #[validates(spec::APresentWellFormedSettingIsCarriedAsWritten)]
    fn a_present_well_formed_setting_is_carried_as_written() {
        assert_eq!(
            configured(Some(r#"{"allow_macros":["later","pending"]}"#)),
            Ok(config(Level::Warn, &["later", "pending"], 3, &README_WRAPPERS)),
        );
        assert_eq!(configured(Some(r#"{"dispatch_arms":5}"#)), Ok(config(Level::Warn, &README_MACROS, 5, &README_WRAPPERS)));
        assert_eq!(
            configured(Some(r#"{"wrappers":["Rc","Cell"]}"#)),
            Ok(config(Level::Warn, &README_MACROS, 3, &["Rc", "Cell"])),
        );
        assert_eq!(
            configured(Some(r#"{"level":"deny","dispatch_arms":0,"allow_macros":[],"wrappers":["Held"]}"#)),
            Ok(config(Level::Deny, &[], 0, &["Held"])),
        );
    }

    // ---- Configuration: a value of the wrong shape ---------------------------------

    #[test]
    #[validates(spec::AMalformedLevelIsRefusedNamingItsValue)]
    fn a_malformed_level_is_refused_naming_its_value() {
        for (shape, written) in [(r#"{"level":"denny"}"#, "denny"), (r#"{"level":"Deny"}"#, "Deny"), (r#"{"level":42}"#, "42")] {
            let refused = refusal(shape);
            assert!(refused.contains("level") && refused.contains(written), "{shape}: {refused}");
        }
    }

    #[test]
    #[validates(spec::AMalformedDispatchArmsIsRefusedNamingItsValue)]
    fn a_malformed_dispatch_arms_is_refused_naming_its_value() {
        for (shape, written) in [
            (r#"{"dispatch_arms":"three"}"#, "three"),
            (r#"{"dispatch_arms":-2}"#, "-2"),
            (r#"{"dispatch_arms":2.5}"#, "2.5"),
        ] {
            let refused = refusal(shape);
            assert!(refused.contains("dispatch_arms") && refused.contains(written), "{shape}: {refused}");
        }
    }

    #[test]
    #[validates(spec::AListSettingThatIsNotAnArrayOfStringsIsRefusedNamingItsValue)]
    fn a_list_setting_that_is_not_an_array_of_strings_is_refused_naming_its_value() {
        for (shape, key, written) in [
            (r#"{"allow_macros":"todo"}"#, "allow_macros", "todo"),
            (r#"{"allow_macros":["todo",77]}"#, "allow_macros", "77"),
            (r#"{"wrappers":true}"#, "wrappers", "true"),
            (r#"{"wrappers":["Vec",88]}"#, "wrappers", "88"),
        ] {
            let refused = refusal(shape);
            assert!(refused.contains(key) && refused.contains(written), "{shape}: {refused}");
        }
    }

    #[test]
    #[validates(spec::AShapeNodeThatIsNotATableIsRefused)]
    fn a_shape_node_that_is_not_a_table_is_refused() {
        for shape in [r#""strict""#, "[1,2]", "7"] {
            let refused = refusal(shape);
            assert!(refused.contains("shape"), "{shape}: {refused}");
        }
    }

    // ---- Population ----------------------------------------------------------------

    #[test]
    #[validates(spec::ThePopulationIsEveryLibraryMemberAtItsManifestDirectory)]
    fn the_population_is_every_library_member_at_its_manifest_directory() {
        let root = Path::new("/w");
        let members = [("zeta", "lib"), ("tool", "bin"), ("alpha", "proc-macro"), ("mid", "lib")];
        assert_eq!(
            crates_of(&project(root, &members, None)),
            vec![
                Crate { name: "zeta".to_string(), root: PathBuf::from("/w/zeta") },
                Crate { name: "alpha".to_string(), root: PathBuf::from("/w/alpha") },
                Crate { name: "mid".to_string(), root: PathBuf::from("/w/mid") },
            ],
            "every library member, in metadata order, the binary-only member left out",
        );
    }

    // ---- One crate's outcome -------------------------------------------------------

    #[test]
    #[validates(spec::AnOutcomeCarriesEveryRuleFindingOfTheCrate)]
    fn an_outcome_carries_every_rule_finding_of_the_crate() {
        let root = scratch("shape-report-rule-findings");
        let crate_root = root.join("app");
        with_public_leaves(&crate_root, &["counted"]);
        // `picks` routes among two kinds as a leaf: rule A only at an arm count
        // of 2. `waits` is flow only where `later!` is allowed, and its
        // parameter is denied only where `Held` is unwrapped.
        write_at(
            &crate_root,
            "src/lib.rs",
            "pub mod hello;\n\
             fn picks(kind: Kind) -> Outcome { match kind { Kind::A => first(kind), Kind::B => { let read = source(kind)?; answer(read) } } }\n\
             pub fn waits(input: Held<String>) { later!() }\n",
        );
        let project = project(&root, &[("app", "lib")], None);
        let member = Crate { name: "app".to_string(), root: crate_root };
        let outcome = outcome_of(&project, &config(Level::Warn, &["later"], 2, &["Held"]), &member, &root);
        assert_eq!(
            named(&outcome),
            vec![
                ("A", PathBuf::from("app/src/lib.rs"), Some("picks".to_string())),
                ("B", PathBuf::from("app/src/hello/mod.rs"), Some("counted".to_string())),
                ("V", PathBuf::from("app/src/lib.rs"), Some("waits".to_string())),
            ],
            "each rule's finding, under the configuration's arm count, macros and wrappers, and the crate's slice `mod.rs`",
        );
    }

    #[test]
    #[validates(spec::AnOutcomeCarriesAnUnparsableFile)]
    fn an_outcome_carries_an_unparsable_file() {
        let root = scratch("shape-report-unparsable");
        let crate_root = root.join("app");
        write_at(&crate_root, "src/lib.rs", "mod bad;\n");
        write_at(&crate_root, "src/bad.rs", "pub fn broken( {\n");
        let project = project(&root, &[("app", "lib")], None);
        let member = Crate { name: "app".to_string(), root: crate_root };
        let outcome = outcome_of(&project, &config(Level::Warn, &README_MACROS, 3, &README_WRAPPERS), &member, &root);
        assert_eq!(named(&outcome), vec![("unparsable", PathBuf::from("app/src/bad.rs"), None)]);
    }

    #[test]
    #[validates(spec::AnOutcomeCarriesAnUnreachableModule)]
    fn an_outcome_carries_an_unreachable_module() {
        let root = scratch("shape-report-unreachable");
        let crate_root = root.join("app");
        write_at(&crate_root, "src/lib.rs", "#[path = concat!(\"gener\", \"ated.rs\")]\nmod generated;\n");
        let project = project(&root, &[("app", "lib")], None);
        let member = Crate { name: "app".to_string(), root: crate_root };
        let outcome = outcome_of(&project, &config(Level::Warn, &README_MACROS, 3, &README_WRAPPERS), &member, &root);
        assert_eq!(
            named(&outcome),
            vec![("unreachable", PathBuf::from("app/src/lib.rs"), Some("generated".to_string()))],
        );
    }

    #[test]
    #[validates(spec::AFindingsFileIsCarriedRelativeToTheRoot)]
    fn a_findings_file_is_carried_relative_to_the_root() {
        let root = scratch("shape-report-relative");
        let crate_root = root.join("crates").join("app");
        write_at(&crate_root, "src/lib.rs", "mod bad;\n");
        write_at(&crate_root, "src/bad.rs", "pub fn broken( {\n");
        let project = project(&root, &[], None);
        let member = Crate { name: "app".to_string(), root: crate_root };
        let outcome = outcome_of(&project, &config(Level::Warn, &README_MACROS, 3, &README_WRAPPERS), &member, &root);
        assert_eq!(named(&outcome), vec![("unparsable", PathBuf::from("crates/app/src/bad.rs"), None)]);
    }

    #[test]
    #[validates(spec::AFileOutsideTheRootIsCarriedUnchanged)]
    fn a_file_outside_the_root_is_carried_unchanged() {
        let elsewhere = scratch("shape-report-outside-crate");
        let root = scratch("shape-report-outside-root");
        let crate_root = elsewhere.join("app");
        write_at(&crate_root, "src/lib.rs", "mod bad;\n");
        write_at(&crate_root, "src/bad.rs", "pub fn broken( {\n");
        let project = project(&root, &[], None);
        let member = Crate { name: "app".to_string(), root: crate_root };
        let outcome = outcome_of(&project, &config(Level::Warn, &README_MACROS, 3, &README_WRAPPERS), &member, &root);
        assert_eq!(named(&outcome), vec![("unparsable", elsewhere.join("app/src/bad.rs"), None)]);
    }

    // ---- Burn-down: is_pinned -------------------------------------------------------

    #[test]
    #[validates(spec::APublicNonFlowMarkedLeafWhoseFileIsASliceModIsPinned)]
    fn a_public_non_flow_marked_leaf_whose_file_is_a_slice_mod_is_pinned() {
        let mods = [PathBuf::from("app/src/hello/mod.rs")];
        assert!(is_pinned(&pinnable("app/src/hello/mod.rs"), &mods));
    }

    #[test]
    #[validates(spec::AFlowFunctionIsNotPinned)]
    fn a_flow_function_is_not_pinned() {
        let mods = [PathBuf::from("app/src/hello/mod.rs")];
        assert!(!is_pinned(&Shape { flow: true, ..pinnable("app/src/hello/mod.rs") }, &mods));
    }

    #[test]
    #[validates(spec::APrivateFunctionIsNotPinned)]
    fn a_private_function_is_not_pinned() {
        let mods = [PathBuf::from("app/src/hello/mod.rs")];
        assert!(!is_pinned(&Shape { public: false, ..pinnable("app/src/hello/mod.rs") }, &mods));
    }

    #[test]
    #[validates(spec::AnUnmarkedPublicNonFlowLeafInASliceModIsNotPinned)]
    fn an_unmarked_public_non_flow_leaf_in_a_slice_mod_is_not_pinned() {
        let mods = [PathBuf::from("app/src/hello/mod.rs")];
        assert!(!is_pinned(&Shape { marked_leaf: false, ..pinnable("app/src/hello/mod.rs") }, &mods));
    }

    #[test]
    #[validates(spec::AMarkedLeafOutsideSliceModsIsNotPinned)]
    fn a_marked_leaf_outside_slice_mods_is_not_pinned() {
        let mods = [PathBuf::from("app/src/hello/mod.rs")];
        assert!(!is_pinned(&pinnable("app/src/other.rs"), &mods));
    }

    #[test]
    #[validates(spec::APinnedLeafsFileIsCarriedRelativeToTheRoot)]
    fn a_pinned_leafs_file_is_carried_relative_to_the_root() {
        let root = scratch("shape-report-pinned-relative");
        let crate_root = root.join("app");
        with_marked_leaf(&crate_root, "allowed");
        let project = project(&root, &[("app", "lib")], None);
        let member = Crate { name: "app".to_string(), root: crate_root };
        let outcome = outcome_of(&project, &config(Level::Warn, &README_MACROS, 3, &README_WRAPPERS), &member, &root);
        assert_eq!(outcome.pinned, vec![PathBuf::from("app/src/hello/mod.rs")], "no rule B finding either: {outcome:?}");
    }

    // ---- Counts --------------------------------------------------------------------

    #[test]
    #[validates(spec::EachCountIsTheNumberOfFindingsUnderItsRule)]
    fn each_count_is_the_number_of_findings_under_its_rule() {
        // `p` is no other field's count, so the `RuleP` arm and another arm
        // tallying into each other's fields is seen; and it is not zero, so a
        // `RuleP` arm multiplying its tally by one, which leaves it at zero, is
        // seen too.
        let findings = vec![
            unreachable("src/lib.rs", "one", "#[path = x]"),
            unparsable("src/one.rs", "expected `)`"),
            rule_v("src/lib.rs", "one", "the parameter written `String`"),
            rule_p("src/lib.rs", "dispatched_one", "a leaf under F1"),
            unreachable("src/lib.rs", "two", "#[path = x]"),
            rule_b("src/hello/mod.rs", "one", "a leaf under F1"),
            unparsable("src/two.rs", "expected `)`"),
            rule_v("src/lib.rs", "two", "the parameter written `String`"),
            rule_p("src/lib.rs", "dispatched_two", "a leaf under F1"),
            unreachable("src/lib.rs", "three", "#[path = x]"),
            rule_a("src/lib.rs", "routes", "routing among 3 kinds as a leaf under F2"),
            unparsable("src/three.rs", "expected `)`"),
            rule_v("src/lib.rs", "three", "the parameter written `String`"),
            unreachable("src/lib.rs", "four", "#[path = x]"),
            rule_b("src/hello/mod.rs", "two", "a leaf under F1"),
            rule_p("src/lib.rs", "dispatched_three", "a leaf under F1"),
            unparsable("src/four.rs", "expected `)`"),
            rule_v("src/lib.rs", "four", "the parameter written `String`"),
            unreachable("src/lib.rs", "five", "#[path = x]"),
            unparsable("src/five.rs", "expected `)`"),
            unreachable("src/lib.rs", "six", "#[path = x]"),
        ];
        assert_eq!(
            counts_of(&Outcome { findings, pinned: Vec::new() }),
            Counts { a: 1, b: 2, p: 3, v: 4, unparsable: 5, unreachable: 6 },
            "a different count under every rule, so no two fields can be swapped unseen",
        );
    }

    // ---- The order: four keys, no ties ---------------------------------------------

    #[test]
    #[validates(spec::SortingKeepsEveryFinding)]
    fn sorting_keeps_every_finding() {
        let given = vec![
            rule_b("src/hello/mod.rs", "counted", "a leaf under F1"),
            rule_a("src/lib.rs", "routes", "routing among 3 kinds as a leaf under F2"),
            rule_b("src/hello/mod.rs", "counted", "a leaf under F1"),
            unparsable("src/bad.rs", "expected `)`"),
        ];
        let answered = sorted(Outcome { findings: given.clone(), pinned: Vec::new() }).findings;
        let held: Vec<usize> =
            given.iter().map(|finding| answered.iter().filter(|kept| *kept == finding).count()).collect();
        assert_eq!(
            (answered.len(), held),
            (4, vec![2, 1, 2, 1]),
            "the repeated finding is kept twice, every other once, and nothing is added",
        );
    }

    #[test]
    #[validates(spec::FindingsSortFirstByRuleIncludingRuleP)]
    fn findings_sort_first_by_rule_including_rule_p() {
        // Files, items and `saw`s all run against the rule order, so only the
        // rule can put these in the expected order — and a `P` ranked level
        // with `B` or with `V` falls to that neighbour's other side.
        let given = vec![
            unreachable("a.rs", "a", "a"),
            unparsable("b.rs", "b"),
            rule_v("c.rs", "c", "c"),
            rule_p("d.rs", "d", "d"),
            rule_b("e.rs", "e", "e"),
            rule_a("f.rs", "f", "f"),
        ];
        assert_eq!(
            sorted(Outcome { findings: given, pinned: Vec::new() }).findings,
            vec![
                rule_a("f.rs", "f", "f"),
                rule_b("e.rs", "e", "e"),
                rule_p("d.rs", "d", "d"),
                rule_v("c.rs", "c", "c"),
                unparsable("b.rs", "b"),
                unreachable("a.rs", "a", "a"),
            ],
        );
    }

    #[test]
    #[validates(spec::FindingsOfOneRuleSortByTheirFilesSlashJoinedString)]
    fn findings_of_one_rule_sort_by_their_files_slash_joined_string() {
        // As strings `src/a.rs` precedes `src/a/z.rs` (`.` before `/`); as
        // paths compared component by component, `a` precedes `a.rs` and the
        // order is the other way round. Items and `saw`s run against the
        // expected order.
        let given = vec![
            rule_b("src/b.rs", "alpha", "a"),
            rule_b("src/a/z.rs", "beta", "b"),
            rule_b("src/a.rs", "gamma", "c"),
        ];
        assert_eq!(
            sorted(Outcome { findings: given, pinned: Vec::new() }).findings,
            vec![rule_b("src/a.rs", "gamma", "c"), rule_b("src/a/z.rs", "beta", "b"), rule_b("src/b.rs", "alpha", "a")],
        );
    }

    #[test]
    #[validates(spec::FindingsAgreeingOnRuleAndFileSortByItem)]
    fn findings_agreeing_on_rule_and_file_sort_by_item() {
        let given = vec![
            rule_a("src/lib.rs", "gamma", "a"),
            rule_a("src/lib.rs", "beta", "b"),
            rule_a("src/lib.rs", "alpha", "c"),
        ];
        assert_eq!(
            sorted(Outcome { findings: given, pinned: Vec::new() }).findings,
            vec![rule_a("src/lib.rs", "alpha", "c"), rule_a("src/lib.rs", "beta", "b"), rule_a("src/lib.rs", "gamma", "a")],
        );
    }

    #[test]
    #[validates(spec::FindingsAgreeingOnRuleFileAndItemSortBySaw)]
    fn findings_agreeing_on_rule_file_and_item_sort_by_saw() {
        let given = vec![
            rule_v("src/lib.rs", "reads", "the parameter written `u8`"),
            rule_v("src/lib.rs", "reads", "the parameter written `String`"),
            rule_v("src/lib.rs", "reads", "the `Ok` type written `bool`"),
        ];
        assert_eq!(
            sorted(Outcome { findings: given, pinned: Vec::new() }).findings,
            vec![
                rule_v("src/lib.rs", "reads", "the `Ok` type written `bool`"),
                rule_v("src/lib.rs", "reads", "the parameter written `String`"),
                rule_v("src/lib.rs", "reads", "the parameter written `u8`"),
            ],
        );
    }

    // ---- One finding, one line -----------------------------------------------------

    #[test]
    #[validates(spec::AFindingsLineIsItsRuleFileItemAndSawIncludingRuleP)]
    fn a_findings_line_is_its_rule_file_item_and_saw_including_rule_p() {
        assert_eq!(
            [
                line_for(&rule_a("app/src/lib.rs", "routes", "routing among 3 kinds as a leaf under F2")),
                line_for(&rule_b("app/src/hello/mod.rs", "counted", "a leaf under F1")),
                line_for(&rule_p("app/src/hello/mod.rs", "dispatched", "a leaf under F1")),
                line_for(&rule_v("app/src/lib.rs", "reads", "the parameter written `String`, denied as `String`")),
                line_for(&unreachable("app/src/lib.rs", "generated", "# [path = concat ! (\"a\" , \"b\")]")),
            ],
            [
                "A `app/src/lib.rs` `routes` — routing among 3 kinds as a leaf under F2".to_string(),
                "B `app/src/hello/mod.rs` `counted` — a leaf under F1".to_string(),
                "P `app/src/hello/mod.rs` `dispatched` — a leaf under F1".to_string(),
                "V `app/src/lib.rs` `reads` — the parameter written `String`, denied as `String`".to_string(),
                "unreachable `app/src/lib.rs` `generated` — # [path = concat ! (\"a\" , \"b\")]".to_string(),
            ],
        );
    }

    #[test]
    #[validates(spec::AnUnparsableFindingsLineCarriesADashForItsItem)]
    fn an_unparsable_findings_line_carries_a_dash_for_its_item() {
        assert_eq!(
            line_for(&unparsable("app/src/bad.rs", "expected `)`")),
            "unparsable `app/src/bad.rs` - — expected `)`",
        );
    }

    // ---- The document: where it goes ----------------------------------------------

    #[test]
    #[validates(spec::TheDocumentIsDocsIntentShapeMdUnderTheCrateRoot)]
    fn the_document_is_docs_intent_shape_md_under_the_crate_root() {
        assert_eq!(document_path(Path::new("/w/app")), PathBuf::from("/w/app/docs/intent/shape.md"));
    }

    #[test]
    #[validates(spec::WritingTheDocumentCreatesItsDirectoryOnDemand)]
    fn writing_the_document_creates_its_directory_on_demand() {
        let crate_root = scratch("shape-report-write");
        assert!(write_document(&crate_root, "first\n").is_ok(), "the directory is created");
        assert_eq!(document_at(&crate_root), "first\n");
        assert!(write_document(&crate_root, "second\n").is_ok(), "an existing document is rewritten");
        assert_eq!(document_at(&crate_root), "second\n");
    }

    #[test]
    #[validates(spec::AFailedWriteIsRefusedNamingThePath)]
    fn a_failed_write_is_refused_naming_the_path() {
        let crate_root = scratch("shape-report-failed-write");
        write_at(&crate_root, "docs/intent", "a file where the directory would be\n");
        let refused = String::from(write_document(&crate_root, "text\n").expect_err("the directory cannot be created"));
        let blocked = crate_root.join("docs").join("intent").display().to_string();
        assert!(refused.contains(&blocked), "the refusal names {blocked}: {refused}");
    }

    // ---- The document: its bytes ---------------------------------------------------

    #[test]
    #[validates(spec::TheDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice)]
    fn the_document_opens_with_the_crates_header_and_the_generated_notice() {
        let document =
            document_for("lid-rs-shape", &Counts::default(), &Outcome { findings: Vec::new(), pinned: Vec::new() });
        assert!(
            document.starts_with("# Shape findings — lid-rs-shape\n\nGenerated by `cargo lid-rs shape`; do not edit.\n\n| Rule"),
            "{document}",
        );
    }

    #[test]
    #[validates(spec::TheCountTableHasOneRowPerRuleInAFixedOrderIncludingRuleP)]
    fn the_count_table_has_one_row_per_rule_in_a_fixed_order_including_rule_p() {
        // A different count under every rule, so a row reading another rule's
        // field, or standing in another rule's place, is seen.
        let counts = Counts { a: 1, b: 2, p: 3, v: 4, unparsable: 5, unreachable: 6 };
        assert_eq!(
            document_for("app", &counts, &Outcome { findings: Vec::new(), pinned: Vec::new() }),
            "# Shape findings — app\n\
             \n\
             Generated by `cargo lid-rs shape`; do not edit.\n\
             \n\
             | Rule | Findings |\n\
             |---|---|\n\
             | A | 1 |\n\
             | B | 2 |\n\
             | P | 3 |\n\
             | V | 4 |\n\
             | unparsable | 5 |\n\
             | unreachable | 6 |\n",
        );
    }

    #[test]
    #[validates(spec::FindingLinesFollowTheTableInSortedOrder)]
    fn finding_lines_follow_the_table_in_sorted_order() {
        let findings = vec![
            rule_b("app/src/hello/mod.rs", "counted", "a leaf under F1"),
            unparsable("app/src/bad.rs", "expected `)`"),
            rule_a("app/src/lib.rs", "routes", "routing among 3 kinds as a leaf under F2"),
        ];
        let counts = Counts { a: 1, b: 1, p: 0, v: 0, unparsable: 1, unreachable: 0 };
        assert_eq!(
            document_for("app", &counts, &Outcome { findings, pinned: Vec::new() }),
            "# Shape findings — app\n\
             \n\
             Generated by `cargo lid-rs shape`; do not edit.\n\
             \n\
             | Rule | Findings |\n\
             |---|---|\n\
             | A | 1 |\n\
             | B | 1 |\n\
             | P | 0 |\n\
             | V | 0 |\n\
             | unparsable | 1 |\n\
             | unreachable | 0 |\n\
             \n\
             - A `app/src/lib.rs` `routes` — routing among 3 kinds as a leaf under F2\n\
             - B `app/src/hello/mod.rs` `counted` — a leaf under F1\n\
             - unparsable `app/src/bad.rs` - — expected `)`\n",
        );
    }

    #[test]
    #[validates(spec::ADocumentWithNoFindingEndsAtItsTable)]
    fn a_document_with_no_finding_ends_at_its_table() {
        let document =
            document_for("clean", &Counts::default(), &Outcome { findings: Vec::new(), pinned: Vec::new() });
        assert_eq!(document.lines().last(), Some("| unreachable | 0 |"));
        assert_eq!(document, EMPTY_DOCUMENT_OF_CLEAN);
    }

    #[test]
    #[validates(spec::TheDocumentEndsInExactlyOneNewline)]
    fn the_document_ends_in_exactly_one_newline() {
        let empty =
            document_for("app", &Counts::default(), &Outcome { findings: Vec::new(), pinned: Vec::new() });
        let holding = document_for(
            "app",
            &Counts { b: 1, ..Counts::default() },
            &Outcome {
                findings: vec![rule_b("app/src/hello/mod.rs", "counted", "a leaf under F1")],
                pinned: Vec::new(),
            },
        );
        for document in [empty, holding] {
            assert!(document.ends_with('\n') && !document.ends_with("\n\n"), "{document:?}");
        }
    }

    // ---- The run over a project ----------------------------------------------------

    #[test]
    #[validates(spec::AnUnresolvableRootIsRefusedBeforeAnyCrate)]
    fn an_unresolvable_root_is_refused_before_any_crate() {
        let root = scratch("shape-report-no-root");
        with_public_leaves(&root.join("dirty"), &["counted"]);
        let json = format!(
            r#"{{"target_directory":"{}","metadata":null,"packages":[{{"name":"dirty","manifest_path":"{}","metadata":null,"targets":[{{"kind":["lib"],"name":"dirty"}}]}}]}}"#,
            root.join("target").display(),
            root.join("dirty/Cargo.toml").display()
        );
        let project = Project::from_json(&json).expect("the metadata document parses");
        assert_eq!(report(&project).map_err(String::from), Err("cargo metadata has no /workspace_root".to_string()));
        assert!(!root.join("dirty/docs/intent/shape.md").exists(), "no document is written");
    }

    #[test]
    #[validates(spec::AMalformedConfigurationRefusesTheRun)]
    fn a_malformed_configuration_refuses_the_run() {
        let root = scratch("shape-report-malformed");
        clean(&root.join("clean"));
        // A malformed flat key, a `slices` node that is not a table, and a
        // `slices` key naming no slice of the workspace — `clean` holds none.
        for (shape, named) in [
            (r#"{"dispatch_arms":"three"}"#, ["dispatch_arms", "three"]),
            (r#"{"slices":"everything"}"#, ["slices", "slices"]),
            (r#"{"slices":{"nowhere":"deny"}}"#, ["nowhere", "nowhere"]),
        ] {
            let refused = String::from(
                report(&project(&root, &[("clean", "lib")], Some(shape))).expect_err("a malformed setting refuses the run"),
            );
            assert!(named.iter().all(|word| refused.contains(word)), "{shape}: {refused}");
        }
    }

    #[test]
    #[validates(spec::EveryCrateGetsItsDocument)]
    fn every_crate_gets_its_document() {
        let root = scratch("shape-report-every-crate");
        clean(&root.join("clean"));
        with_public_leaves(&root.join("dirty"), &["counted"]);
        let project = project(&root, &[("clean", "lib"), ("dirty", "lib")], None);
        assert!(report(&project).is_ok(), "warn, by default");
        assert_eq!(
            (document_at(&root.join("clean")), document_at(&root.join("dirty"))),
            (REPORTED_DOCUMENT_OF_CLEAN.to_string(), DOCUMENT_OF_DIRTY_UNDER_WARN.to_string()),
            "the crate with no finding gets its document as surely as the one with a finding",
        );
    }

    #[test]
    #[validates(spec::DocumentsAreWrittenBeforeADenyRefusal)]
    fn documents_are_written_before_a_deny_refusal() {
        let root = scratch("shape-report-deny-writes");
        clean(&root.join("clean"));
        with_public_leaves(&root.join("dirty"), &["counted"]);
        let project = project(&root, &[("clean", "lib"), ("dirty", "lib")], Some(r#"{"level":"deny"}"#));
        assert!(report(&project).is_err(), "deny refuses a run holding a finding");
        assert_eq!(
            (document_at(&root.join("clean")), document_at(&root.join("dirty"))),
            (REPORTED_DOCUMENT_OF_CLEAN.to_string(), DOCUMENT_OF_DIRTY_UNDER_DENY.to_string()),
        );
    }

    #[test]
    #[validates(spec::EachCratesDocumentIsItsDocumentText)]
    fn each_crates_document_is_its_document_text() {
        // `app` holds `hello`, with one rule B finding, and `quiet`, with none;
        // `src/bad.rs` is unparsable and lies in no slice. `hello` is held at
        // `warn` under a workspace `deny`, so every level in the table is read
        // from the configuration rather than from one default.
        let root = scratch("shape-report-document-text");
        let app = root.join("app");
        with_public_leaves(&app, &["counted"]);
        write_at(&app, "src/lib.rs", "pub mod hello;\nmod bad;\n");
        write_at(&app, "src/bad.rs", "pub fn broken( {\n");
        write_at(&app, "src/quiet/lld.md", "# quiet\n");
        let project = project(&root, &[("app", "lib")], Some(r#"{"level":"deny","slices":{"hello":"warn"}}"#));
        assert!(report(&project).is_err(), "the unattributed finding under a denying workspace level refuses the run");
        let written = document_at(&app);
        // What `lid-rs-shape` saw in the unparsable file is its own answer, not
        // this slice's, so the document is stated up to it and from after it.
        let opening = "# Shape findings — app\n\
            \n\
            Generated by `cargo lid-rs shape`; do not edit.\n\
            \n\
            | Rule | Findings |\n\
            |---|---|\n\
            | A | 0 |\n\
            | B | 1 |\n\
            | P | 0 |\n\
            | V | 0 |\n\
            | unparsable | 1 |\n\
            | unreachable | 0 |\n\
            \n\
            - B `app/src/hello/mod.rs` `counted` — a leaf under F1\n\
            - unparsable `app/src/bad.rs` - — ";
        let closing = "\n\
            \n\
            | Slice | Level | Findings |\n\
            |---|---|---|\n\
            | hello | warn | 1 |\n\
            | quiet | deny | 0 |\n\
            | (no slice) | deny | 1 |\n\
            \n\
            | Slice | Pinned |\n\
            |---|---|\n\
            | hello | 0 |\n\
            | quiet | 0 |\n";
        assert!(written.starts_with(opening) && written.ends_with(closing), "{written}");
    }

    #[test]
    #[validates(spec::AMarkedLeafInASliceModMakesThatSlicesPinnedRowOne)]
    fn a_marked_leaf_in_a_slice_mod_makes_that_slices_pinned_row_one() {
        let root = scratch("shape-report-pinned-row-one");
        with_marked_leaf(&root.join("app"), "allowed");
        let project = project(&root, &[("app", "lib")], None);
        assert!(report(&project).is_ok(), "a pinned leaf is allowed, no finding");
        let written = document_at(&root.join("app"));
        assert!(written.contains("| hello | 1 |"), "{written}");
    }

    #[test]
    #[validates(spec::TheRunAnswersTheShapeStatusOfEveryCratesSliceRows)]
    fn the_run_answers_the_shape_status_of_every_crates_slice_rows() {
        // `left` holds `alpha`, with two findings; `right` holds `beta`, with
        // one, and an unparsable file in no slice.
        let root = scratch("shape-report-run-status");
        let left = root.join("left");
        let right = root.join("right");
        write_at(&left, "src/lib.rs", "pub mod alpha;\n");
        with_leaves_in(&left, "alpha", &["first", "second"]);
        write_at(&right, "src/lib.rs", "pub mod beta;\nmod bad;\n");
        with_leaves_in(&right, "beta", &["third"]);
        write_at(&right, "src/bad.rs", "pub fn broken( {\n");
        let run = |shape: Option<&str>| report(&project(&root, &[("left", "lib"), ("right", "lib")], shape)).map_err(String::from);

        assert_eq!(run(None), Ok(()), "warn everywhere");

        // `alpha` denies alone: its two findings, and neither `beta`'s nor the
        // unattributed one.
        let alpha = run(Some(r#"{"slices":{"alpha":"deny"}}"#)).expect_err("alpha's findings deny the run");
        assert!(alpha.contains("alpha") && alpha.contains('2'), "{alpha}");
        assert!(!alpha.contains("beta") && !alpha.contains("(no slice)") && !alpha.contains('3'), "{alpha}");

        // A denying workspace with `beta` held back: `alpha`'s two and the
        // unattributed one, three in all — not the four every finding makes.
        let workspace = run(Some(r#"{"level":"deny","slices":{"beta":"warn"}}"#)).expect_err("the workspace denies");
        assert!(workspace.contains("alpha") && workspace.contains("(no slice)") && workspace.contains('3'), "{workspace}");
        assert!(!workspace.contains("beta") && !workspace.contains('4'), "{workspace}");
    }

    // ---- Configuration: `slices`, a slice's own level ------------------------------

    #[test]
    #[validates(spec::AnAbsentSlicesTableIsEmpty)]
    fn an_absent_slices_table_is_empty() {
        assert_eq!(configured(None), Ok(config(Level::Warn, &README_MACROS, 3, &README_WRAPPERS)));
        assert_eq!(
            configured(Some(r#"{"level":"deny","dispatch_arms":6}"#)),
            Ok(config(Level::Deny, &README_MACROS, 6, &README_WRAPPERS)),
            "a table naming no `slices` carries its other keys and an empty `slices`",
        );
    }

    #[test]
    #[validates(spec::ASlicesEntryIsReadAsTheLevelItSpells)]
    fn a_slices_entry_is_read_as_the_level_it_spells() {
        let root = sliced_root("shape-report-slices-entry");
        // One entry against the workspace level each way, so that neither a
        // single fixed level nor the workspace's own passes.
        assert_eq!(
            configured_at(&root, r#"{"level":"deny","slices":{"alpha":"warn","lld_review":"deny"}}"#)
                .map(|read| read.slices),
            Ok(BTreeMap::from([("alpha".to_string(), Level::Warn), ("lld_review".to_string(), Level::Deny)])),
        );
        assert_eq!(
            configured_at(&root, r#"{"slices":{"two-phase":"deny"}}"#).map(|read| read.slices),
            Ok(BTreeMap::from([("two-phase".to_string(), Level::Deny)])),
        );
    }

    #[test]
    #[validates(spec::ASlicesNodeThatIsNotATableIsRefused)]
    fn a_slices_node_that_is_not_a_table_is_refused() {
        for shape in [r#"{"slices":"everything"}"#, r#"{"slices":["alpha"]}"#, r#"{"slices":7}"#] {
            let refused = refusal(shape);
            assert!(refused.contains("slices"), "{shape}: {refused}");
        }
    }

    #[test]
    #[validates(spec::AMalformedSliceLevelIsRefusedNamingTheSliceAndItsValue)]
    fn a_malformed_slice_level_is_refused_naming_the_slice_and_its_value() {
        let root = sliced_root("shape-report-malformed-slice-level");
        for (shape, slice, written) in [
            (r#"{"slices":{"alpha":"denny"}}"#, "alpha", "denny"),
            (r#"{"slices":{"alpha":"Deny"}}"#, "alpha", "Deny"),
            (r#"{"slices":{"two-phase":42}}"#, "two-phase", "42"),
        ] {
            let refused = configured_at(&root, shape).expect_err("a malformed slice level is refused");
            assert!(refused.contains(slice) && refused.contains(written), "{shape}: {refused}");
        }
    }

    #[test]
    #[validates(spec::AnUnknownSliceNameIsRefusedNamingIt)]
    fn an_unknown_slice_name_is_refused_naming_it() {
        let root = sliced_root("shape-report-unknown-slice");
        let refused = configured_at(&root, r#"{"slices":{"gamma":"deny"}}"#).expect_err("no slice is named gamma");
        assert!(refused.contains("gamma"), "{refused}");
        assert!(configured_at(&root, r#"{"slices":{"alpha":"deny"}}"#).is_ok(), "a slice of the workspace is read");
    }

    #[test]
    #[validates(spec::ASliceNamedByItsOtherSpellingIsRefusedAsUnknown)]
    fn a_slice_named_by_its_other_spelling_is_refused_as_unknown() {
        let root = sliced_root("shape-report-other-spelling");
        // `lld_review` is spelled as its directory, `two-phase` as its old-form
        // document's: each is read under its own spelling and refused under
        // the other.
        for (other, own) in [("lld-review", "lld_review"), ("two_phase", "two-phase")] {
            let refused = configured_at(&root, &format!(r#"{{"slices":{{"{other}":"deny"}}}}"#))
                .expect_err("the other spelling is no slice's");
            assert!(refused.contains(other), "{other}: {refused}");
            assert_eq!(
                configured_at(&root, &format!(r#"{{"slices":{{"{own}":"deny"}}}}"#)).map(|read| read.slices),
                Ok(BTreeMap::from([(own.to_string(), Level::Deny)])),
            );
        }
    }

    #[test]
    #[validates(spec::AnUnknownSliceNameIsRefusedBeforeItsValueIsRead)]
    fn an_unknown_slice_name_is_refused_before_its_value_is_read() {
        let root = sliced_root("shape-report-unknown-before-value");
        for (shape, written) in [(r#"{"slices":{"gamma":"denny"}}"#, "denny"), (r#"{"slices":{"gamma":["x9q"]}}"#, "x9q")] {
            let refused = configured_at(&root, shape).expect_err("no slice is named gamma");
            assert!(refused.contains("gamma") && !refused.contains(written), "{shape}: {refused}");
        }
    }

    #[test]
    #[validates(spec::TheWorkspacesSliceNamesAreEveryCratesSlices)]
    fn the_workspaces_slice_names_are_every_crates_slices() {
        // `left` holds a module slice and an old-form one; `right` is itself a
        // crate-root slice and holds a module slice; `tool` has no library
        // target, so its slice is no crate's `crates_of` walks.
        let root = scratch("shape-report-workspace-slices");
        write_at(&root, "left/src/alpha/lld.md", "# alpha\n");
        write_at(&root, "left/docs/intent/two-phase/lld.md", "# two-phase\n");
        write_at(&root, "right/src/lld.md", "# right\n");
        write_at(&root, "right/src/beta/lld.md", "# beta\n");
        write_at(&root, "tool/src/gamma/lld.md", "# gamma\n");
        let project = project(&root, &[("left", "lib"), ("right", "lib"), ("tool", "bin")], None);
        assert_eq!(
            workspace_slice_names(&project),
            BTreeSet::from(["alpha", "beta", "right", "two-phase"].map(String::from)),
        );
    }

    // ---- Attribution: the slice a finding is counted against -----------------------

    #[test]
    #[validates(spec::AFindingUnderTheRootIsAttributedByItsFileJoinedOntoTheRoot)]
    fn a_finding_under_the_root_is_attributed_by_its_file_joined_onto_the_root() {
        let (root, project) = two_slice_app("shape-report-slice-of-under-root");
        let app = root.join("app");
        assert_eq!(
            [
                rule_b("app/src/alpha/mod.rs", "counted", "a leaf under F1"),
                unparsable("app/src/beta/deep/bad.rs", "expected `)`"),
                rule_a("app/src/lib.rs", "routes", "routing among 3 kinds as a leaf under F2"),
            ]
            .map(|finding| slice_of(&project, &app, &root, &finding)),
            [Some("alpha".to_string()), Some("beta".to_string()), None],
        );
    }

    #[test]
    #[validates(spec::AFindingOutsideTheRootIsAttributedByItsUnchangedFile)]
    fn a_finding_outside_the_root_is_attributed_by_its_unchanged_file() {
        let elsewhere = scratch("shape-report-slice-of-outside-crate");
        let root = scratch("shape-report-slice-of-outside-root");
        let app = elsewhere.join("app");
        write_at(&app, "src/lib.rs", "pub mod alpha;\n");
        write_at(&app, "src/alpha/lld.md", "# alpha\n");
        let project = project_of(&root, &[package_node("app", &app, "lib", None)]);
        let in_alpha = Finding::Unparsable { file: app.join("src/alpha/bad.rs"), saw: "expected `)`".to_string() };
        let in_no_slice = Finding::Unparsable { file: app.join("src/bad.rs"), saw: "expected `)`".to_string() };
        assert_eq!(
            [in_alpha, in_no_slice].map(|finding| slice_of(&project, &app, &root, &finding)),
            [Some("alpha".to_string()), None],
        );
    }

    #[test]
    #[validates(spec::ASlicesCountIsTheNumberOfFindingsAttributedToIt)]
    fn a_slices_count_is_the_number_of_findings_attributed_to_it() {
        let (root, project) = two_slice_app("shape-report-slice-count");
        let outcome = Outcome {
            findings: vec![
                rule_b("app/src/alpha/mod.rs", "one", "a leaf under F1"),
                rule_a("app/src/lib.rs", "routes", "routing among 3 kinds as a leaf under F2"),
                rule_b("app/src/beta/mod.rs", "two", "a leaf under F1"),
                rule_b("app/src/alpha/mod.rs", "three", "a leaf under F1"),
            ],
            pinned: Vec::new(),
        };
        let rows = slice_table_of(&project, &at_level(Level::Warn, &[]), &root.join("app"), &root, &outcome);
        assert_eq!(slice_counts(&rows), vec![("alpha", 2), ("beta", 1)]);
    }

    #[test]
    #[validates(spec::TheUnattributedCountIsTheNumberOfFindingsInNoSlice)]
    fn the_unattributed_count_is_the_number_of_findings_in_no_slice() {
        // Three in no slice — the crate's own `lib.rs`, a flat file named for
        // no slice, and a file outside `src` — against one in `alpha`.
        let (root, project) = two_slice_app("shape-report-unattributed-count");
        let outcome = Outcome {
            findings: vec![
                rule_a("app/src/lib.rs", "routes", "routing among 3 kinds as a leaf under F2"),
                rule_b("app/src/alpha/mod.rs", "one", "a leaf under F1"),
                unparsable("app/src/other.rs", "expected `)`"),
                unparsable("app/build.rs", "expected `)`"),
            ],
            pinned: Vec::new(),
        };
        assert_eq!(unattributed_count(&project, &root.join("app"), &root, &outcome), 3);
    }

    // ---- The per-slice table: its rows ---------------------------------------------

    #[test]
    #[validates(spec::EverySliceOfTheCrateHasARow)]
    fn every_slice_of_the_crate_has_a_row() {
        let root = sliced_root("shape-report-every-slice-row");
        let project = project(&root, &[("app", "lib")], None);
        let rows = slice_table_of(
            &project,
            &at_level(Level::Warn, &[]),
            &root.join("app"),
            &root,
            &Outcome { findings: Vec::new(), pinned: Vec::new() },
        );
        assert_eq!(slice_counts(&rows), vec![("alpha", 0), ("lld_review", 0), ("two-phase", 0)]);
    }

    #[test]
    #[validates(spec::ASliceOfAnotherCrateAFindingIsAttributedToHasARow)]
    fn a_slice_of_another_crate_a_finding_is_attributed_to_has_a_row() {
        let (root, project) = companion_workspace("shape-report-other-crates-slice");
        let outcome =
            Outcome {
                findings: vec![rule_b("host/src/host_macros/expand.rs", "expands", "a leaf under F1")],
                pinned: Vec::new(),
            };
        let rows = slice_table_of(&project, &at_level(Level::Warn, &[]), &root.join("host"), &root, &outcome);
        assert_eq!(slice_counts(&rows), vec![("host-macros", 1), ("mid", 0), ("zeta", 0)]);
    }

    #[test]
    #[validates(spec::EachSliceHasExactlyOneRow)]
    fn each_slice_has_exactly_one_row() {
        // `alpha` is both a slice of the crate and the slice of two findings;
        // `host-macros` is the slice of two findings and of no crate's here.
        let (root, project) = two_slice_app("shape-report-one-row-each");
        let outcome = Outcome {
            findings: vec![
                rule_b("app/src/alpha/mod.rs", "one", "a leaf under F1"),
                rule_b("app/src/alpha/mod.rs", "two", "a leaf under F1"),
            ],
            pinned: Vec::new(),
        };
        let rows = slice_table_of(&project, &at_level(Level::Warn, &[]), &root.join("app"), &root, &outcome);
        assert_eq!(slice_counts(&rows), vec![("alpha", 2), ("beta", 0)]);

        let (root, project) = companion_workspace("shape-report-one-row-each-companion");
        let outcome = Outcome {
            findings: vec![
                rule_b("host/src/host_macros/expand.rs", "one", "a leaf under F1"),
                rule_b("host/src/host_macros/mod.rs", "two", "a leaf under F1"),
            ],
            pinned: Vec::new(),
        };
        let rows = slice_table_of(&project, &at_level(Level::Warn, &[]), &root.join("host"), &root, &outcome);
        assert_eq!(slice_counts(&rows), vec![("host-macros", 2), ("mid", 0), ("zeta", 0)]);
    }

    #[test]
    #[validates(spec::ASlicesPinnedCountIsTheNumberOfPinnedLeavesAttributedToIt)]
    fn a_slices_pinned_count_is_the_number_of_pinned_leaves_attributed_to_it() {
        // Two pinned leaves in `alpha`, one in `beta` — a count of `1` for
        // `alpha` would be wrong, and only a real tally, not a mere presence
        // check, can tell the two rows apart.
        let (root, project) = two_slice_app("shape-report-pinned-count");
        let outcome = Outcome {
            findings: Vec::new(),
            pinned: vec![
                PathBuf::from("app/src/alpha/mod.rs"),
                PathBuf::from("app/src/alpha/mod.rs"),
                PathBuf::from("app/src/beta/mod.rs"),
            ],
        };
        let rows = slice_table_of(&project, &at_level(Level::Warn, &[]), &root.join("app"), &root, &outcome);
        assert_eq!(slice_pinned(&rows), vec![("alpha", 2), ("beta", 1)]);
    }

    #[test]
    #[validates(spec::SliceRowsSortBySliceName)]
    fn slice_rows_sort_by_slice_name() {
        // The findings run against the expected order, and the other crate's
        // slice, found last, sorts first.
        let (root, project) = companion_workspace("shape-report-rows-sorted");
        let outcome = Outcome {
            findings: vec![
                rule_b("host/src/zeta/mod.rs", "one", "a leaf under F1"),
                rule_b("host/src/mid/mod.rs", "two", "a leaf under F1"),
                rule_b("host/src/host_macros/expand.rs", "three", "a leaf under F1"),
            ],
            pinned: Vec::new(),
        };
        let rows = slice_table_of(&project, &at_level(Level::Warn, &[]), &root.join("host"), &root, &outcome);
        assert_eq!(slice_counts(&rows), vec![("host-macros", 1), ("mid", 1), ("zeta", 1)]);
    }

    #[test]
    #[validates(spec::ANamedSliceTakesItsConfiguredLevel)]
    fn a_named_slice_takes_its_configured_level() {
        let (root, project) = two_slice_app("shape-report-named-slice-level");
        let empty = Outcome { findings: Vec::new(), pinned: Vec::new() };
        let raised = slice_table_of(&project, &at_level(Level::Warn, &[("alpha", Level::Deny)]), &root.join("app"), &root, &empty);
        let held = slice_table_of(&project, &at_level(Level::Deny, &[("alpha", Level::Warn)]), &root.join("app"), &root, &empty);
        assert_eq!(
            (slice_levels(&raised)[0], slice_levels(&held)[0]),
            (("alpha", Level::Deny), ("alpha", Level::Warn)),
        );
    }

    #[test]
    #[validates(spec::AnUnnamedSliceTakesTheWorkspaceLevel)]
    fn an_unnamed_slice_takes_the_workspace_level() {
        let (root, project) = two_slice_app("shape-report-unnamed-slice-level");
        let empty = Outcome { findings: Vec::new(), pinned: Vec::new() };
        let under_warn =
            slice_table_of(&project, &at_level(Level::Warn, &[("alpha", Level::Deny)]), &root.join("app"), &root, &empty);
        let under_deny =
            slice_table_of(&project, &at_level(Level::Deny, &[("alpha", Level::Warn)]), &root.join("app"), &root, &empty);
        assert_eq!(
            (slice_levels(&under_warn)[1], slice_levels(&under_deny)[1]),
            (("beta", Level::Warn), ("beta", Level::Deny)),
        );
    }

    // ---- The per-slice table: its bytes and its place ------------------------------

    #[test]
    #[validates(spec::TheSliceTableHasOneRowPerSliceRowInTheOrderGiven)]
    fn the_slice_table_has_one_row_per_slice_row_in_the_order_given() {
        assert_eq!(
            slice_table_text(&[row("zulu", Level::Warn, 3), row("alpha", Level::Warn, 0)], Level::Warn, 0),
            "| Slice | Level | Findings |\n\
             |---|---|---|\n\
             | zulu | warn | 3 |\n\
             | alpha | warn | 0 |\n",
        );
        assert_eq!(slice_table_text(&[], Level::Deny, 0), SLICE_TABLE_HEADER, "no row, and still the header");
    }

    #[test]
    #[validates(spec::TheLevelColumnIsSpelledAsConfigured)]
    fn the_level_column_is_spelled_as_configured() {
        assert_eq!(
            slice_table_text(&[row("alpha", Level::Warn, 1), row("beta", Level::Deny, 2)], Level::Warn, 0),
            "| Slice | Level | Findings |\n\
             |---|---|---|\n\
             | alpha | warn | 1 |\n\
             | beta | deny | 2 |\n",
        );
    }

    #[test]
    #[validates(spec::UnattributedFindingsEndTheTableWithANoSliceRow)]
    fn unattributed_findings_end_the_table_with_a_no_slice_row() {
        // The row's own level differs from the workspace's, so the closing row
        // must take the workspace's.
        assert_eq!(
            slice_table_text(&[row("alpha", Level::Deny, 0)], Level::Warn, 4),
            "| Slice | Level | Findings |\n\
             |---|---|---|\n\
             | alpha | deny | 0 |\n\
             | (no slice) | warn | 4 |\n",
        );
        assert_eq!(
            slice_table_text(&[], Level::Deny, 2),
            "| Slice | Level | Findings |\n\
             |---|---|---|\n\
             | (no slice) | deny | 2 |\n",
        );
    }

    #[test]
    #[validates(spec::NoUnattributedFindingMeansNoNoSliceRow)]
    fn no_unattributed_finding_means_no_no_slice_row() {
        let text = slice_table_text(&[row("alpha", Level::Deny, 2)], Level::Deny, 0);
        assert_eq!(
            text,
            "| Slice | Level | Findings |\n\
             |---|---|---|\n\
             | alpha | deny | 2 |\n",
        );
        assert!(!text.contains("(no slice)"), "{text}");
    }

    #[test]
    #[validates(spec::TheSliceTableEndsInExactlyOneNewline)]
    fn the_slice_table_ends_in_exactly_one_newline() {
        for text in [
            slice_table_text(&[], Level::Warn, 0),
            slice_table_text(&[row("alpha", Level::Warn, 1)], Level::Warn, 0),
            slice_table_text(&[row("alpha", Level::Warn, 1)], Level::Deny, 3),
        ] {
            assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{text:?}");
        }
    }

    #[test]
    #[validates(spec::ThePinnedTableHasOneRowPerSliceRowInTheOrderGiven)]
    fn the_pinned_table_has_one_row_per_slice_row_in_the_order_given() {
        assert_eq!(
            pinned_table_text(&[pinned_row("zulu", 3), pinned_row("alpha", 0)]),
            "| Slice | Pinned |\n\
             |---|---|\n\
             | zulu | 3 |\n\
             | alpha | 0 |\n",
        );
        assert_eq!(pinned_table_text(&[]), "| Slice | Pinned |\n|---|---|\n", "no row, and still the header");
    }

    #[test]
    #[validates(spec::ThePinnedTableFollowsTheSliceTableAfterABlankLine)]
    fn the_pinned_table_follows_the_slice_table_after_a_blank_line() {
        let outcome = Outcome {
            findings: vec![rule_b("app/src/hello/mod.rs", "counted", "a leaf under F1")],
            pinned: Vec::new(),
        };
        let counts = Counts { b: 1, ..Counts::default() };
        let rows = [row("hello", Level::Deny, 1), row("quiet", Level::Warn, 0)];
        assert_eq!(
            document_text("app", &counts, &outcome, &rows, Level::Warn, 2),
            "# Shape findings — app\n\
             \n\
             Generated by `cargo lid-rs shape`; do not edit.\n\
             \n\
             | Rule | Findings |\n\
             |---|---|\n\
             | A | 0 |\n\
             | B | 1 |\n\
             | P | 0 |\n\
             | V | 0 |\n\
             | unparsable | 0 |\n\
             | unreachable | 0 |\n\
             \n\
             - B `app/src/hello/mod.rs` `counted` — a leaf under F1\n\
             \n\
             | Slice | Level | Findings |\n\
             |---|---|---|\n\
             | hello | deny | 1 |\n\
             | quiet | warn | 0 |\n\
             | (no slice) | warn | 2 |\n\
             \n\
             | Slice | Pinned |\n\
             |---|---|\n\
             | hello | 0 |\n\
             | quiet | 0 |\n",
        );
        assert_eq!(
            document_text(
                "clean",
                &Counts::default(),
                &Outcome { findings: Vec::new(), pinned: Vec::new() },
                &[],
                Level::Deny,
                0,
            ),
            REPORTED_DOCUMENT_OF_CLEAN,
            "a document with no finding and no slice still closes with the pinned table's header",
        );
    }

    // ---- The exit status, per slice: `shape_status` --------------------------------

    #[test]
    #[validates(spec::WarnEverywhereNeverFails)]
    fn warn_everywhere_never_fails() {
        assert_eq!(
            [
                shape_status(Level::Warn, &[row("alpha", Level::Warn, 5), row("beta", Level::Warn, 0)], 3),
                shape_status(Level::Warn, &[row("alpha", Level::Warn, 1)], 0),
                shape_status(Level::Warn, &[], 0),
            ]
            .map(|r| r.map_err(String::from)),
            [Ok(()), Ok(()), Ok(())],
        );
    }

    #[test]
    #[validates(spec::NoDenyingFindingPassesTheRun)]
    fn no_denying_finding_passes_the_run() {
        // A denying slice at zero and a warning slice with findings, under
        // either workspace level; unattributed findings only under `warn`.
        let rows = [row("alpha", Level::Deny, 0), row("beta", Level::Warn, 4)];
        assert_eq!(
            [shape_status(Level::Deny, &rows, 0), shape_status(Level::Warn, &rows, 7)].map(|r| r.map_err(String::from)),
            [Ok(()), Ok(())]
        );
        assert!(
            shape_status(Level::Deny, &[row("alpha", Level::Deny, 0), row("beta", Level::Deny, 4)], 0).is_err(),
            "the same findings under a denying slice fail, so an answer that is always Ok cannot pass",
        );
    }

    #[test]
    #[validates(spec::ADenyingSliceWithAFindingFailsTheRun)]
    fn a_denying_slice_with_a_finding_fails_the_run() {
        assert!(shape_status(Level::Warn, &[row("alpha", Level::Warn, 3), row("beta", Level::Deny, 1)], 0).is_err());
        assert!(shape_status(Level::Deny, &[row("beta", Level::Deny, 2)], 0).is_err());
    }

    #[test]
    #[validates(spec::UnattributedFindingsUnderAWorkspaceDenyFailTheRun)]
    fn unattributed_findings_under_a_workspace_deny_fail_the_run() {
        let refused = String::from(
            shape_status(Level::Deny, &[row("alpha", Level::Warn, 2)], 1)
                .expect_err("an unattributed finding under a denying workspace fails"),
        );
        assert!(refused.contains("(no slice)"), "{refused}");
        assert!(shape_status(Level::Warn, &[row("alpha", Level::Warn, 2)], 1).is_ok(), "and under warn it does not");
    }

    #[test]
    #[validates(spec::ADenyRefusalNamesTheTotalOfDenyingFindings)]
    fn a_deny_refusal_names_the_total_of_denying_findings() {
        // Denying: 3 and 2 for `alpha` across two crates, 4 for `gamma`, and 6
        // unattributed — 15. Counting `beta`'s warning 70 would make 85;
        // dropping the unattributed 6, 9; dropping the repeated row, 13.
        let rows = [
            row("alpha", Level::Deny, 3),
            row("beta", Level::Warn, 70),
            row("gamma", Level::Deny, 4),
            row("alpha", Level::Deny, 2),
        ];
        let refused = String::from(shape_status(Level::Deny, &rows, 6).expect_err("denying findings fail"));
        assert!(refused.contains("15") && !refused.contains("85"), "{refused}");
        // Under a warning workspace the unattributed are not denying: 9, not 15.
        let refused = String::from(shape_status(Level::Warn, &rows, 6).expect_err("denying findings fail"));
        assert!(refused.contains('9') && !refused.contains("15"), "{refused}");
    }

    #[test]
    #[validates(spec::ADenyRefusalNamesEachDenyingSliceOnceInSortedOrder)]
    fn a_deny_refusal_names_each_denying_slice_once_in_sorted_order() {
        // `zulu` denies with two findings and is repeated in a second crate at
        // zero, and is given before `alpha`; `mike` warns and `bravo` denies
        // at zero, so neither is named.
        let rows = [
            row("zulu", Level::Deny, 2),
            row("mike", Level::Warn, 5),
            row("alpha", Level::Deny, 1),
            row("zulu", Level::Deny, 0),
            row("bravo", Level::Deny, 0),
        ];
        let refused = String::from(shape_status(Level::Warn, &rows, 3).expect_err("denying findings fail"));
        assert_eq!((refused.matches("zulu").count(), refused.matches("alpha").count()), (1, 1), "{refused}");
        assert!(refused.find("alpha") < refused.find("zulu"), "{refused}");
        assert!(!refused.contains("mike") && !refused.contains("bravo") && !refused.contains("(no slice)"), "{refused}");
    }
}
