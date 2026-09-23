#![doc = include_str!("lld.md")]
pub mod spec;

use std::path::{Path, PathBuf};

use lid_rs::implements;
use lid_rs_shape::Finding;
use serde_json::{Map, Value};

use crate::project::Project;

/// The two recognised spellings of `shape.level`, and no third.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Findings are counted and written; the run never fails on them.
    Warn,
    /// Any finding across the population fails the run, naming the total.
    Deny,
}

/// The four `[workspace.metadata.lid_rs.shape]` settings, each already
/// resolved to README's default where the manifest omits it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// What a finding costs the run.
    pub level: Level,
    /// The macros whose bodies read as flow under F6.
    pub allow_macros: Vec<String>,
    /// Rule A's threshold: the arm count at which a leaf's dispatch is a finding.
    pub dispatch_arms: usize,
    /// Rule V's unwrap set.
    pub wrappers: Vec<String>,
}

/// One library member: its name and its manifest directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    /// The member's package name.
    pub name: String,
    /// The directory the member's `Cargo.toml` sits in — never `src`.
    pub root: PathBuf,
}

/// One crate's findings, every file workspace-relative: `classify`'s own gap
/// findings and `check`'s rule findings, together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The crate's findings.
    pub findings: Vec<Finding>,
}

/// How many of an [`Outcome`]'s findings fall under each rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// Rule A findings.
    pub a: usize,
    /// Rule B findings.
    pub b: usize,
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
    spec::AShapeNodeThatIsNotATableIsRefused
)]
pub fn config_of(project: &Project) -> Result<Config, String> {
    let table = table_of(project.setting_node("shape"))?;
    Ok(Config {
        level: level_of(table.get("level"))?,
        allow_macros: names_of("allow_macros", table.get("allow_macros"), &DEFAULT_ALLOW_MACROS)?,
        dispatch_arms: arms_of(table.get("dispatch_arms"))?,
        wrappers: names_of("wrappers", table.get("wrappers"), &DEFAULT_WRAPPERS)?,
    })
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
fn table_of(node: Option<Value>) -> Result<Map<String, Value>, String> {
    match node {
        None => Ok(Map::new()),
        Some(Value::Object(table)) => Ok(table),
        Some(written) => Err(format!("`shape` in [workspace.metadata.lid_rs] must be a table, found {written}")),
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
fn level_of(value: Option<&Value>) -> Result<Level, String> {
    match (value, value.and_then(Value::as_str)) {
        (None, _) | (_, Some("warn")) => Ok(Level::Warn),
        (_, Some("deny")) => Ok(Level::Deny),
        (Some(written), _) => Err(format!("`shape.level` must be \"warn\" or \"deny\", found {written}")),
    }
}

/// The `dispatch_arms` key: absent is README's default, a non-negative
/// integer is carried, anything else is refused naming the value as written.
#[implements(
    spec::AnAbsentDispatchArmsIsThree,
    spec::APresentWellFormedSettingIsCarriedAsWritten,
    spec::AMalformedDispatchArmsIsRefusedNamingItsValue
)]
fn arms_of(value: Option<&Value>) -> Result<usize, String> {
    match value {
        None => Ok(DEFAULT_DISPATCH_ARMS),
        Some(written) => written
            .as_u64()
            .and_then(|arms| usize::try_from(arms).ok())
            .ok_or_else(|| format!("`shape.dispatch_arms` must be a non-negative integer, found {written}")),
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
fn names_of(key: &str, value: Option<&Value>, default: &[&str]) -> Result<Vec<String>, String> {
    match value {
        None => Ok(default.iter().map(|name| (*name).to_string()).collect()),
        Some(written) => {
            strings_in(written).ok_or_else(|| format!("`shape.{key}` must be an array of strings, found {written}"))
        }
    }
}

/// Every element of an array as a string, or `None` where the value is not an
/// array or an element is not a string.
#[implements(
    spec::APresentWellFormedSettingIsCarriedAsWritten,
    spec::AListSettingThatIsNotAnArrayOfStringsIsRefusedNamingItsValue
)]
fn strings_in(value: &Value) -> Option<Vec<String>> {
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
    spec::AFileOutsideTheRootIsCarriedUnchanged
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
    Outcome { findings: findings.into_iter().map(|finding| relative_to(finding, root)).collect() }
}

/// The same finding, its file rewritten by [`rebased`].
#[implements(spec::AFindingsFileIsCarriedRelativeToTheRoot, spec::AFileOutsideTheRootIsCarriedUnchanged)]
fn relative_to(finding: Finding, root: &Path) -> Finding {
    match finding {
        Finding::RuleA { file, function, saw } => Finding::RuleA { file: rebased(&file, root), function, saw },
        Finding::RuleB { file, function, saw } => Finding::RuleB { file: rebased(&file, root), function, saw },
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
        Finding::RuleV { .. } => Counts { v: counts.v + 1, ..counts },
        Finding::Unparsable { .. } => Counts { unparsable: counts.unparsable + 1, ..counts },
        Finding::Unreachable { .. } => Counts { unreachable: counts.unreachable + 1, ..counts },
    }
}

/// A finding read as the parts both its sort key and its line are made of.
struct Parts<'a> {
    /// The rule's place in the order `A`, `B`, `V`, `unparsable`, `unreachable`.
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
    spec::FindingsSortFirstByRule,
    spec::AFindingsLineIsItsRuleFileItemAndSaw,
    spec::AnUnparsableFindingsLineCarriesADashForItsItem
)]
fn parts_of(finding: &Finding) -> Parts<'_> {
    match finding {
        Finding::RuleA { file, function, saw } => Parts { rank: 0, rule: "A", file, item: Some(function), saw },
        Finding::RuleB { file, function, saw } => Parts { rank: 1, rule: "B", file, item: Some(function), saw },
        Finding::RuleV { file, function, saw } => Parts { rank: 2, rule: "V", file, item: Some(function), saw },
        Finding::Unparsable { file, saw } => Parts { rank: 3, rule: "unparsable", file, item: None, saw },
        Finding::Unreachable { file, module, saw } => {
            Parts { rank: 4, rule: "unreachable", file, item: Some(module), saw }
        }
    }
}

/// A finding's sort key: rule, the file's `/`-joined string, item, `saw`.
#[implements(
    spec::FindingsSortFirstByRule,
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
    spec::FindingsSortFirstByRule,
    spec::FindingsOfOneRuleSortByTheirFilesSlashJoinedString,
    spec::FindingsAgreeingOnRuleAndFileSortByItem,
    spec::FindingsAgreeingOnRuleFileAndItemSortBySaw
)]
pub fn sorted(outcome: Outcome) -> Outcome {
    let mut findings = outcome.findings;
    findings.sort_by_cached_key(key_of);
    Outcome { findings }
}

/// One finding as one bare line: its rule, file, item (`-` for an unparsable
/// file) and what the pass saw.
#[implements(spec::AFindingsLineIsItsRuleFileItemAndSaw, spec::AnUnparsableFindingsLineCarriesADashForItsItem)]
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
    spec::TheCountTableHasOneRowPerRuleInAFixedOrder,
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
         | V | {} |\n\
         | unparsable | {} |\n\
         | unreachable | {} |\n\
         {}",
        counts.a,
        counts.b,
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
pub fn write_document(crate_root: &Path, text: &str) -> Result<(), String> {
    let path = document_path(crate_root);
    // `document_path` joins onto `crate_root`, so the parent always exists as a
    // value; the fallback is `crate_root` rather than an error arm no input can
    // reach.
    let parent = path.parent().unwrap_or(crate_root);
    std::fs::create_dir_all(parent).map_err(|e| format!("creating the directory for {}: {e}", path.display()))?;
    std::fs::write(&path, text).map_err(|e| format!("writing {}: {e}", path.display()))
}

/// What the run answers: `Warn` always succeeds; `Deny` fails naming the total
/// on any finding across every outcome.
#[implements(spec::WarnNeverFails, spec::DenyFailsNamingTheTotalOnAnyFinding)]
pub fn exit_status(level: Level, outcomes: &[Outcome]) -> Result<(), String> {
    status_for(level, outcomes.iter().map(|outcome| outcome.findings.len()).sum())
}

/// What a level answers for a total count of findings.
#[implements(spec::WarnNeverFails, spec::DenyFailsNamingTheTotalOnAnyFinding)]
fn status_for(level: Level, total: usize) -> Result<(), String> {
    match (level, total) {
        (Level::Warn, _) | (Level::Deny, 0) => Ok(()),
        (Level::Deny, total) => Err(format!("shape: {total} finding(s) across the workspace at level deny")),
    }
}

/// The testable core over an already-loaded project: resolves the root once,
/// reads the configuration, prints and writes every crate's findings, then
/// answers the exit status last.
#[implements(
    spec::AnUnresolvableRootIsRefusedBeforeAnyCrate,
    spec::AMalformedConfigurationRefusesTheRun,
    spec::EveryCrateGetsItsDocument,
    spec::DocumentsAreWrittenBeforeADenyRefusal,
    spec::TheRunAnswersTheExitStatusOfItsLevelAndOutcomes
)]
pub fn report(project: &Project) -> Result<(), String> {
    let root = project.root()?;
    let config = config_of(project)?;
    let crates = crates_of(project);
    let outcomes: Vec<Outcome> =
        crates.iter().map(|member| sorted(outcome_of(project, &config, member, &root))).collect();
    outcomes.iter().flat_map(|outcome| &outcome.findings).for_each(|finding| println!("{}", line_for(finding)));
    crates.iter().zip(&outcomes).try_for_each(|(member, outcome)| {
        write_document(&member.root, &document_for(&member.name, &counts_of(outcome), outcome))
    })?;
    exit_status(config.level, &outcomes)
}

/// Runs `shape` for the project the current directory belongs to; any argument
/// is rejected by name.
#[implements(spec::AnyArgumentIsRejectedByName)]
pub fn run(args: &[String]) -> Result<(), String> {
    no_arguments(args)?;
    report(&Project::load()?)
}

/// Accepts only the empty argument list, refusing any other by its first
/// argument's name.
#[implements(spec::AnyArgumentIsRejectedByName)]
fn no_arguments(args: &[String]) -> Result<(), String> {
    match args {
        [] => Ok(()),
        [flag, ..] => Err(format!("unknown argument `{flag}` for shape; it takes none")),
    }
}

#[cfg(test)]
mod tests {
    //! One validation per claim of `spec.rs`.
    //!
    //! The pure items — [`counts_of`], [`sorted`], [`line_for`],
    //! [`document_for`], [`exit_status`] — are handed findings written by hand.
    //! [`config_of`] and [`crates_of`] are handed a `cargo metadata` document
    //! written here and parsed through [`Project::from_json`]. [`outcome_of`]
    //! and [`report`] run the real pass over scratch crates whose source
    //! provably yields the findings expected: an unmarked public leaf in a
    //! slice's `mod.rs` for rule B, a file `syn` cannot parse, a `#[path]`
    //! naming no literal.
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
        let packages: Vec<String> = members
            .iter()
            .map(|(name, kind)| {
                format!(
                    r#"{{"name":"{name}","manifest_path":"{}","metadata":null,"targets":[{{"kind":["{kind}"],"name":"{name}"}}]}}"#,
                    root.join(name).join("Cargo.toml").display()
                )
            })
            .collect();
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

    /// What [`config_of`] answers for a one-member workspace whose `shape`
    /// node is the JSON given, or which names none.
    fn configured(shape: Option<&str>) -> Result<Config, String> {
        config_of(&project(Path::new("/w"), &[("app", "lib")], shape))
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
        Config { level, allow_macros: strings(allow_macros), dispatch_arms, wrappers: strings(wrappers) }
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

    fn rule_v(file: &str, function: &str, saw: &str) -> Finding {
        Finding::RuleV { file: PathBuf::from(file), function: function.to_string(), saw: saw.to_string() }
    }

    fn unparsable(file: &str, saw: &str) -> Finding {
        Finding::Unparsable { file: PathBuf::from(file), saw: saw.to_string() }
    }

    fn unreachable(file: &str, module: &str, saw: &str) -> Finding {
        Finding::Unreachable { file: PathBuf::from(file), module: module.to_string(), saw: saw.to_string() }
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
        | V | 0 |\n\
        | unparsable | 0 |\n\
        | unreachable | 0 |\n";

    /// The document of the crate `dirty`, holding the one unmarked public leaf
    /// `counted` in its slice `hello`'s `mod.rs`.
    const DOCUMENT_OF_DIRTY: &str = "# Shape findings — dirty\n\
        \n\
        Generated by `cargo lid-rs shape`; do not edit.\n\
        \n\
        | Rule | Findings |\n\
        |---|---|\n\
        | A | 0 |\n\
        | B | 1 |\n\
        | V | 0 |\n\
        | unparsable | 0 |\n\
        | unreachable | 0 |\n\
        \n\
        - B `dirty/src/hello/mod.rs` `counted` — a leaf under F1\n";

    // ---- The subcommand takes no argument ------------------------------------------

    #[test]
    #[validates(spec::AnyArgumentIsRejectedByName)]
    fn any_argument_is_rejected_by_name() {
        let one = run(&strings(&["--verbose"])).expect_err("an argument is refused");
        let two = run(&strings(&["--first", "--second"])).expect_err("arguments are refused");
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

    // ---- Counts --------------------------------------------------------------------

    #[test]
    #[validates(spec::EachCountIsTheNumberOfFindingsUnderItsRule)]
    fn each_count_is_the_number_of_findings_under_its_rule() {
        let findings = vec![
            unreachable("src/lib.rs", "one", "#[path = x]"),
            unparsable("src/one.rs", "expected `)`"),
            rule_v("src/lib.rs", "one", "the parameter written `String`"),
            unreachable("src/lib.rs", "two", "#[path = x]"),
            rule_b("src/hello/mod.rs", "one", "a leaf under F1"),
            unparsable("src/two.rs", "expected `)`"),
            rule_v("src/lib.rs", "two", "the parameter written `String`"),
            unreachable("src/lib.rs", "three", "#[path = x]"),
            rule_a("src/lib.rs", "routes", "routing among 3 kinds as a leaf under F2"),
            unparsable("src/three.rs", "expected `)`"),
            rule_v("src/lib.rs", "three", "the parameter written `String`"),
            unreachable("src/lib.rs", "four", "#[path = x]"),
            rule_b("src/hello/mod.rs", "two", "a leaf under F1"),
            unparsable("src/four.rs", "expected `)`"),
            unreachable("src/lib.rs", "five", "#[path = x]"),
        ];
        assert_eq!(
            counts_of(&Outcome { findings }),
            Counts { a: 1, b: 2, v: 3, unparsable: 4, unreachable: 5 },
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
        let answered = sorted(Outcome { findings: given.clone() }).findings;
        let held: Vec<usize> =
            given.iter().map(|finding| answered.iter().filter(|kept| *kept == finding).count()).collect();
        assert_eq!(
            (answered.len(), held),
            (4, vec![2, 1, 2, 1]),
            "the repeated finding is kept twice, every other once, and nothing is added",
        );
    }

    #[test]
    #[validates(spec::FindingsSortFirstByRule)]
    fn findings_sort_first_by_rule() {
        // Files, items and `saw`s all run against the rule order, so only the
        // rule can put these in the expected order.
        let given = vec![
            unreachable("a.rs", "a", "a"),
            unparsable("b.rs", "b"),
            rule_v("c.rs", "c", "c"),
            rule_b("d.rs", "d", "d"),
            rule_a("e.rs", "e", "e"),
        ];
        assert_eq!(
            sorted(Outcome { findings: given }).findings,
            vec![
                rule_a("e.rs", "e", "e"),
                rule_b("d.rs", "d", "d"),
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
            sorted(Outcome { findings: given }).findings,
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
            sorted(Outcome { findings: given }).findings,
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
            sorted(Outcome { findings: given }).findings,
            vec![
                rule_v("src/lib.rs", "reads", "the `Ok` type written `bool`"),
                rule_v("src/lib.rs", "reads", "the parameter written `String`"),
                rule_v("src/lib.rs", "reads", "the parameter written `u8`"),
            ],
        );
    }

    // ---- One finding, one line -----------------------------------------------------

    #[test]
    #[validates(spec::AFindingsLineIsItsRuleFileItemAndSaw)]
    fn a_findings_line_is_its_rule_file_item_and_saw() {
        assert_eq!(
            [
                line_for(&rule_a("app/src/lib.rs", "routes", "routing among 3 kinds as a leaf under F2")),
                line_for(&rule_b("app/src/hello/mod.rs", "counted", "a leaf under F1")),
                line_for(&rule_v("app/src/lib.rs", "reads", "the parameter written `String`, denied as `String`")),
                line_for(&unreachable("app/src/lib.rs", "generated", "# [path = concat ! (\"a\" , \"b\")]")),
            ],
            [
                "A `app/src/lib.rs` `routes` — routing among 3 kinds as a leaf under F2".to_string(),
                "B `app/src/hello/mod.rs` `counted` — a leaf under F1".to_string(),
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
        assert_eq!(write_document(&crate_root, "first\n"), Ok(()), "the directory is created");
        assert_eq!(document_at(&crate_root), "first\n");
        assert_eq!(write_document(&crate_root, "second\n"), Ok(()), "an existing document is rewritten");
        assert_eq!(document_at(&crate_root), "second\n");
    }

    #[test]
    #[validates(spec::AFailedWriteIsRefusedNamingThePath)]
    fn a_failed_write_is_refused_naming_the_path() {
        let crate_root = scratch("shape-report-failed-write");
        write_at(&crate_root, "docs/intent", "a file where the directory would be\n");
        let refused = write_document(&crate_root, "text\n").expect_err("the directory cannot be created");
        let blocked = crate_root.join("docs").join("intent").display().to_string();
        assert!(refused.contains(&blocked), "the refusal names {blocked}: {refused}");
    }

    // ---- The document: its bytes ---------------------------------------------------

    #[test]
    #[validates(spec::TheDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice)]
    fn the_document_opens_with_the_crates_header_and_the_generated_notice() {
        let document = document_for("lid-rs-shape", &Counts::default(), &Outcome { findings: Vec::new() });
        assert!(
            document.starts_with("# Shape findings — lid-rs-shape\n\nGenerated by `cargo lid-rs shape`; do not edit.\n\n| Rule"),
            "{document}",
        );
    }

    #[test]
    #[validates(spec::TheCountTableHasOneRowPerRuleInAFixedOrder)]
    fn the_count_table_has_one_row_per_rule_in_a_fixed_order() {
        let counts = Counts { a: 1, b: 2, v: 3, unparsable: 4, unreachable: 5 };
        assert_eq!(
            document_for("app", &counts, &Outcome { findings: Vec::new() }),
            "# Shape findings — app\n\
             \n\
             Generated by `cargo lid-rs shape`; do not edit.\n\
             \n\
             | Rule | Findings |\n\
             |---|---|\n\
             | A | 1 |\n\
             | B | 2 |\n\
             | V | 3 |\n\
             | unparsable | 4 |\n\
             | unreachable | 5 |\n",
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
        let counts = Counts { a: 1, b: 1, v: 0, unparsable: 1, unreachable: 0 };
        assert_eq!(
            document_for("app", &counts, &Outcome { findings }),
            "# Shape findings — app\n\
             \n\
             Generated by `cargo lid-rs shape`; do not edit.\n\
             \n\
             | Rule | Findings |\n\
             |---|---|\n\
             | A | 1 |\n\
             | B | 1 |\n\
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
        let document = document_for("clean", &Counts::default(), &Outcome { findings: Vec::new() });
        assert_eq!(document.lines().last(), Some("| unreachable | 0 |"));
        assert_eq!(document, EMPTY_DOCUMENT_OF_CLEAN);
    }

    #[test]
    #[validates(spec::TheDocumentEndsInExactlyOneNewline)]
    fn the_document_ends_in_exactly_one_newline() {
        let empty = document_for("app", &Counts::default(), &Outcome { findings: Vec::new() });
        let holding = document_for(
            "app",
            &Counts { b: 1, ..Counts::default() },
            &Outcome { findings: vec![rule_b("app/src/hello/mod.rs", "counted", "a leaf under F1")] },
        );
        for document in [empty, holding] {
            assert!(document.ends_with('\n') && !document.ends_with("\n\n"), "{document:?}");
        }
    }

    // ---- The exit status -----------------------------------------------------------

    #[test]
    #[validates(spec::WarnNeverFails)]
    fn warn_never_fails() {
        let outcomes = [
            Outcome { findings: vec![rule_b("app/src/hello/mod.rs", "counted", "a leaf under F1")] },
            Outcome { findings: vec![unparsable("tool/src/bad.rs", "expected `)`"), rule_a("tool/src/lib.rs", "routes", "x")] },
        ];
        assert_eq!(exit_status(Level::Warn, &outcomes), Ok(()));
        assert_eq!(exit_status(Level::Warn, &[Outcome { findings: Vec::new() }]), Ok(()));
    }

    #[test]
    #[validates(spec::DenyFailsNamingTheTotalOnAnyFinding)]
    fn deny_fails_naming_the_total_on_any_finding() {
        let none = [Outcome { findings: Vec::new() }, Outcome { findings: Vec::new() }];
        assert_eq!(exit_status(Level::Deny, &none), Ok(()), "no finding anywhere succeeds");
        let some = [
            Outcome { findings: Vec::new() },
            Outcome {
                findings: vec![
                    rule_b("app/src/hello/mod.rs", "counted", "a leaf under F1"),
                    rule_b("app/src/hello/mod.rs", "tallied", "a leaf under F1"),
                    rule_b("app/src/hello/mod.rs", "summed", "a leaf under F1"),
                ],
            },
            Outcome { findings: vec![unparsable("tool/src/bad.rs", "expected `)`"), unparsable("tool/src/worse.rs", "expected `)`")] },
        ];
        let refused = exit_status(Level::Deny, &some).expect_err("five findings fail the run");
        assert!(refused.contains('5'), "the refusal names the total across every outcome: {refused}");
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
        assert_eq!(report(&project), Err("cargo metadata has no /workspace_root".to_string()));
        assert!(!root.join("dirty/docs/intent/shape.md").exists(), "no document is written");
    }

    #[test]
    #[validates(spec::AMalformedConfigurationRefusesTheRun)]
    fn a_malformed_configuration_refuses_the_run() {
        let root = scratch("shape-report-malformed");
        clean(&root.join("clean"));
        let refused = report(&project(&root, &[("clean", "lib")], Some(r#"{"dispatch_arms":"three"}"#)))
            .expect_err("a malformed setting refuses the run");
        assert!(refused.contains("dispatch_arms") && refused.contains("three"), "{refused}");
    }

    #[test]
    #[validates(spec::EveryCrateGetsItsDocument)]
    fn every_crate_gets_its_document() {
        let root = scratch("shape-report-every-crate");
        clean(&root.join("clean"));
        with_public_leaves(&root.join("dirty"), &["counted"]);
        let project = project(&root, &[("clean", "lib"), ("dirty", "lib")], None);
        assert_eq!(report(&project), Ok(()), "warn, by default");
        assert_eq!(
            (document_at(&root.join("clean")), document_at(&root.join("dirty"))),
            (EMPTY_DOCUMENT_OF_CLEAN.to_string(), DOCUMENT_OF_DIRTY.to_string()),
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
            (EMPTY_DOCUMENT_OF_CLEAN.to_string(), DOCUMENT_OF_DIRTY.to_string()),
        );
    }

    #[test]
    #[validates(spec::TheRunAnswersTheExitStatusOfItsLevelAndOutcomes)]
    fn the_run_answers_the_exit_status_of_its_level_and_outcomes() {
        let clean_root = scratch("shape-report-status-clean");
        clean(&clean_root.join("clean"));
        assert_eq!(
            report(&project(&clean_root, &[("clean", "lib")], Some(r#"{"level":"deny"}"#))),
            Ok(()),
            "deny over no finding succeeds",
        );
        let dirty_root = scratch("shape-report-status-dirty");
        clean(&dirty_root.join("clean"));
        with_public_leaves(&dirty_root.join("dirty"), &["counted", "tallied"]);
        with_public_leaves(&dirty_root.join("other"), &["summed"]);
        let members = [("clean", "lib"), ("dirty", "lib"), ("other", "lib")];
        let refused = report(&project(&dirty_root, &members, Some(r#"{"level":"deny"}"#)))
            .expect_err("deny over three findings refuses");
        assert!(refused.contains('3'), "the refusal names the total across every crate: {refused}");
        assert_eq!(report(&project(&dirty_root, &members, Some(r#"{"level":"warn"}"#))), Ok(()), "warn over the same findings succeeds");
    }
}
