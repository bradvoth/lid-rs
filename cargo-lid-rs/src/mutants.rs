//! Check 12 orchestration: enumerate mutants, join them to their validating
//! tests through the dumped registries, and run `cargo-mutants` per test-set
//! group (`docs/intent/cargo-lid-rs/lld.md`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lid_rs::{Traceable, implements};

use crate::CargoLidRsError;
use crate::mapping::{EdgeRecord, TestPlan, plan_for_mutant};
use crate::project::{Project, Scope, capture};
use crate::spec;

/// One mutant from `cargo mutants --list --json`.
#[derive(Debug)]
pub struct Mutant {
    /// The unique mutant name, as matched by `-F`.
    pub name: String,
    /// Workspace-relative source file.
    pub file: String,
    /// Unqualified function name; absent for a mutant the engine lists with a
    /// null `function` — one in a `const` or `static` initialiser.
    pub function: Option<String>,
}

/// One registered claim: its name and the file it is defined in.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct SpecRecord {
    /// The spec's `NAME`.
    pub name: String,
    /// Source file of the `derive(Spec)` site.
    pub file: String,
}

/// The dumped registries the planner joins over.
#[derive(Debug, Default)]
pub struct Registry {
    /// Every claim, with its definition file (`phase-check 5` reads these).
    pub specs: Vec<SpecRecord>,
    /// Implementation edges across the workspace's crates.
    pub impls: Vec<EdgeRecord>,
    /// Validation edges across the workspace's crates.
    pub validations: Vec<EdgeRecord>,
}

/// Runs the mutants subcommand: locate the project, then run it at the scratch
/// paths a caller that names none of its own gets — the argument-parsing door
/// its two existing callers use.
pub fn run(args: &[String]) -> Result<(), String> {
    let project = Project::load()?;
    let (diff_path, output_root) = default_paths(&project.target_directory()?);
    run_at(&project, args, &diff_path, &output_root)
}

/// The scratch paths under a build directory for a caller that supplies none:
/// the diff file and the per-group output root, in the order [`run`] passes
/// them to [`run_at`].
#[implements(spec::TheDefaultsAreTheHistoricalScratchPaths)]
pub fn default_paths(target: &Path) -> (PathBuf, PathBuf) {
    (target.join("lid-mutants.diff"), target.join("lid-mutants"))
}

/// Runs the mutants subcommand at the caller's own scratch paths: scope, list,
/// collect registries, plan, execute. The door for a caller that already holds
/// a `Project` and two paths of its own, so two attempts over one checkout are
/// kept apart by the paths they are given.
pub fn run_at(
    project: &Project,
    args: &[String],
    diff_path: &Path,
    output_root: &Path,
) -> Result<(), String> {
    let scope = parse_scope(args, project.configured_scope())?;
    let diff = write_diff_file(&scope, project, diff_path)?;
    let mutants = list_mutants(project, diff.as_deref())?;
    let registry = collect_registries(project)?;
    let groups = group_by_plan(&mutants, &registry);
    run_groups(project, &groups, diff.as_deref(), output_root).map_err(String::from)
}

/// Parses `--full` / `--diff-base <ref>` over the configured scope.
fn parse_scope(args: &[String], configured: Scope) -> Result<Scope, String> {
    let mut scope = configured;
    let mut rest = args;
    while let Some((flag, tail)) = rest.split_first() {
        (scope, rest) = apply_flag(flag, tail)?;
    }
    Ok(scope)
}

/// Applies one flag, returning the new scope and the unconsumed arguments.
#[implements(spec::ScopeFlagsOverrideTheConfiguredScope)]
fn apply_flag<'a>(flag: &str, tail: &'a [String]) -> Result<(Scope, &'a [String]), CargoLidRsError> {
    match flag {
        "--full" => Ok((Scope::Full, tail)),
        "--diff-base" => {
            let base = tail
                .first()
                .ok_or_else(|| "--diff-base requires a git ref".to_string())?;
            Ok((Scope::Diff { base: base.clone() }, &tail[1..]))
        }
        other => Err(format!("unknown flag `{other}` for mutants").into()),
    }
}

/// For diff scope, writes `git diff <base>` to `path` and returns it; `None`
/// for full scope. `path` is the caller's own, not a location this function
/// resolves.
#[implements(spec::DiffScopePassesThroughToTheEngine, spec::ScratchPathsComeFromTheCaller)]
fn write_diff_file(scope: &Scope, project: &Project, path: &Path) -> Result<Option<PathBuf>, CargoLidRsError> {
    let Scope::Diff { base } = scope else {
        return Ok(None);
    };
    let diff = capture(project.git()?.args(["diff", base]))?;
    std::fs::write(path, &diff).map_err(|e| format!("writing {}: {e}", path.display()))?;
    Ok(Some(path.to_path_buf()))
}

/// Enumerates mutants, restricted by the diff when one is given.
fn list_mutants(project: &Project, diff: Option<&Path>) -> Result<Vec<Mutant>, String> {
    let out = capture(project.cargo()?.args(list_args(diff)))?;
    parse_mutants(&out)
}

/// The `cargo mutants --list` argument list — pure, so the diff pass-through
/// is unit-testable.
#[implements(spec::DiffScopePassesThroughToTheEngine)]
fn list_args(diff: Option<&Path>) -> Vec<String> {
    let mut args: Vec<String> = ["mutants", "--list", "--json"].map(String::from).into();
    if let Some(d) = diff {
        args.push("--in-diff".to_string());
        args.push(d.display().to_string());
    }
    args
}

/// Parses the engine's JSON mutant list. Blank output is a valid empty
/// listing: with an empty `--in-diff` the engine prints nothing, not `[]`.
fn parse_mutants(json: &str) -> Result<Vec<Mutant>, String> {
    if json.trim().is_empty() {
        return Ok(Vec::new());
    }
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("parsing mutant list: {e}"))?;
    let array = value.as_array().ok_or("mutant list is not a JSON array")?;
    array.iter().map(mutant_of).collect()
}

/// Extracts one mutant's identity fields.
fn mutant_of(value: &serde_json::Value) -> Result<Mutant, String> {
    let get = |pointer: &str| {
        value
            .pointer(pointer)
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| format!("mutant entry missing {pointer}: {value}"))
    };
    Ok(Mutant {
        name: get("/name")?,
        file: get("/file")?,
        function: value.pointer("/function/function_name").and_then(serde_json::Value::as_str).map(str::to_string),
    })
}

/// Collects the registries of every library member by running each member's
/// own `--lib` test binary in dump mode — the only binary whose `#[validates]`
/// edges exist (README §5.2). Members without the graph checks dump nothing
/// and contribute nothing.
#[implements(spec::ValidationEdgesComeFromTheOwningCrateTestBinary)]
pub fn collect_registries(project: &Project) -> Result<Registry, CargoLidRsError> {
    let mut registry = Registry::default();
    for package in project.library_members() {
        let dumped = dump_registry(project, &package)?;
        registry.specs.extend(dumped.specs);
        registry.impls.extend(dumped.impls);
        registry.validations.extend(dumped.validations);
    }
    Ok(registry)
}

/// One crate's registry, dumped by its `intent_graph!()` dump test.
#[implements(spec::ValidationEdgesComeFromTheOwningCrateTestBinary)]
pub fn dump_registry(project: &Project, package: &str) -> Result<Registry, CargoLidRsError> {
    let out = capture(
        project
            .cargo()?
            .args([
                "test", "-p", package, "--lib", "--", "--exact",
                "intent_graph::registry_dump_for_tooling", "--nocapture",
            ])
            .env("LID_DUMP", "1"),
    )?;
    Ok(parse_dump(&out))
}

/// Parses `LID-DUMP` lines into edge records.
fn parse_dump(output: &str) -> Registry {
    let mut registry = Registry::default();
    for line in output.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let ["LID-DUMP", kind, spec_name, item, file] = fields.as_slice() else {
            continue;
        };
        let record = EdgeRecord {
            spec: (*spec_name).to_string(),
            item: (*item).to_string(),
            file: (*file).to_string(),
        };
        match *kind {
            "SPEC" => registry.specs.push(SpecRecord { name: record.spec, file: record.item }),
            "IMPL" => registry.impls.push(record),
            "VALID" => registry.validations.push(record),
            _ => {}
        }
    }
    registry
}

/// Groups mutant names by their test plan, so each distinct test set gets one
/// engine run. `BTreeMap` keeps run order deterministic.
fn group_by_plan(mutants: &[Mutant], registry: &Registry) -> BTreeMap<TestPlan, Vec<String>> {
    let mut groups: BTreeMap<TestPlan, Vec<String>> = BTreeMap::new();
    for mutant in mutants {
        let plan = plan_for_mutant(
            &mutant.file,
            mutant.function.as_deref(),
            &registry.impls,
            &registry.validations,
        );
        groups.entry(plan).or_default().push(mutant.name.clone());
    }
    groups
}

/// A mutant that outlived the tests chosen for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Survivor {
    /// The engine's mutant name.
    pub name: String,
    /// The engine's summary for it (`MissedMutant` or `Timeout`).
    pub verdict: String,
    /// The tests it survived.
    pub plan: TestPlan,
}

/// One mutant's fate in its own group's run: the tests killed it, the engine
/// could not build or run it, or it outlived them.
///
/// `Caught` and `Unviable` both let a group pass and are not the same
/// evidence — the first proves the citation is exercised, the second proves
/// nothing either way — so a caller that must tell a vacuous group from a
/// proven one needs all three named rather than two of them erased into one
/// value.
#[derive(Debug, PartialEq, Eq)]
pub enum Fate {
    /// The tests chosen for the mutant killed it (`CaughtMutant`).
    Caught,
    /// The engine could not build or run the mutant (`Unviable`).
    Unviable,
    /// The mutant outlived the tests chosen for it (`MissedMutant` or
    /// `Timeout`).
    Survivor(Survivor),
}

/// One group's tally, folded from the [`Fate`] of every mutant that group
/// selected.
#[derive(Debug, PartialEq, Eq, Traceable)]
pub struct GroupOutcome {
    /// How many of the group's mutants the tests killed.
    pub caught: usize,
    /// How many of them the engine could not build or run.
    pub unviable: usize,
    /// The ones that outlived the tests chosen for them.
    pub survivors: Vec<Survivor>,
}

impl GroupOutcome {
    /// Whether no viable mutant ever challenged this group's citation: every
    /// mutant it selected came back `Unviable`, so the group passed having
    /// proved nothing. A group with a caught mutant, or with a survivor, is
    /// not vacuous.
    #[implements(
        spec::AGroupWithNoCaughtMutantAndNoSurvivorIsVacuous,
        spec::AGroupWithACaughtMutantOrASurvivorIsNotVacuous,
    )]
    pub fn is_vacuous(&self) -> bool {
        self.caught == 0 && self.survivors.is_empty()
    }
}

/// Runs every group under `output_root`, reports what each group proved, then
/// fails if any mutant survived. `output_root` is the caller's own, not a
/// location this function resolves. The report is printed once every group has
/// run and before the pass/fail decision, so it covers every group whether or
/// not any of them survived.
#[implements(spec::SurvivingMutantsFailTheGate, spec::ScratchPathsComeFromTheCaller)]
fn run_groups(
    project: &Project,
    groups: &BTreeMap<TestPlan, Vec<String>>,
    diff: Option<&Path>,
    output_root: &Path,
) -> Result<(), CargoLidRsError> {
    let outcomes = run_groups_with(groups, |index, plan, names| {
        run_group(project, plan, names, diff, &output_root.join(index.to_string()))
    })?;
    for line in outcome_lines(groups, &outcomes) {
        println!("{line}");
    }
    gate_result(&outcomes)
}

/// Runs every group through `run` with its distinct index, carrying one
/// outcome per group in the order they ran, so one run reports them all; only
/// an engine failure (an `Err` from `run`) stops early.
#[implements(
    spec::EveryGroupRunsBeforeSurvivorsAreReported,
    spec::AMutantsVerdictComesFromItsOwnGroupsRun,
    spec::EveryGroupsOutcomeIsCarriedInGroupOrder,
)]
pub fn run_groups_with(
    groups: &BTreeMap<TestPlan, Vec<String>>,
    mut run: impl FnMut(usize, &TestPlan, &[String]) -> Result<GroupOutcome, String>,
) -> Result<Vec<GroupOutcome>, CargoLidRsError> {
    groups
        .iter()
        .enumerate()
        .map(|(index, (plan, names))| run(index, plan, names.as_slice()))
        .collect::<Result<Vec<GroupOutcome>, String>>()
        .map_err(CargoLidRsError::from)
}

/// One engine invocation for a group into a fresh `output` directory, judged
/// from the outcomes the engine writes there and folded into that group's own
/// tally. The exit status is not consulted: it conflates the group's mutants
/// with any the engine added.
fn run_group(
    project: &Project,
    plan: &TestPlan,
    names: &[String],
    diff: Option<&Path>,
    output: &Path,
) -> Result<GroupOutcome, String> {
    let _ = std::fs::remove_dir_all(output);
    std::fs::create_dir_all(output).map_err(|e| format!("creating {}: {e}", output.display()))?;
    project
        .cargo()?
        .args(group_args(names, plan, diff, output))
        .status()
        .map_err(|e| format!("running cargo mutants: {e}"))?;
    let path = output.join("mutants.out/outcomes.json");
    let json = std::fs::read_to_string(&path)
        .map_err(|e| format!("the engine left no outcomes at {} for {names:?}: {e}", path.display()))?;
    let fates = group_verdicts(names, &verdicts(&json)?, plan)?;
    Ok(tally(fates))
}

/// One group's tally, folded from the fate of every mutant that group selected:
/// how many the tests killed, how many the engine could not build or run, and
/// the ones that outlived the tests chosen for them. The three counters are the
/// three [`Fate`]s and nothing else, so no mutant is dropped between the
/// group's fates and its outcome.
fn tally(fates: Vec<Fate>) -> GroupOutcome {
    let mut outcome = GroupOutcome { caught: 0, unviable: 0, survivors: Vec::new() };
    for fate in fates {
        match fate {
            Fate::Caught => outcome.caught += 1,
            Fate::Unviable => outcome.unviable += 1,
            Fate::Survivor(survivor) => outcome.survivors.push(survivor),
        }
    }
    outcome
}

/// The engine's `outcomes.json` as mutant name → summary.
fn verdicts(json: &str) -> Result<BTreeMap<String, String>, String> {
    let doc: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("parsing the engine's outcomes: {e}"))?;
    let outcomes = doc
        .pointer("/outcomes")
        .and_then(serde_json::Value::as_array)
        .ok_or("the engine's outcomes carry no outcomes array")?;
    Ok(outcomes.iter().filter_map(verdict_of).collect())
}

/// One outcome entry as `(mutant name, summary)`; baseline entries have no
/// mutant and yield nothing.
fn verdict_of(outcome: &serde_json::Value) -> Option<(String, String)> {
    let name = outcome.pointer("/scenario/Mutant/name")?.as_str()?;
    let summary = outcome.pointer("/summary")?.as_str()?;
    Some((name.to_string(), summary.to_string()))
}

/// The fate of every mutant the group selected, judged from the engine's
/// verdicts; mutants the engine included but the group did not select are not
/// judged here.
#[implements(spec::AMutantsVerdictComesFromItsOwnGroupsRun, spec::AGroupsFatesCoverEverySelectedMutant)]
pub fn group_verdicts(
    names: &[String],
    verdicts: &BTreeMap<String, String>,
    plan: &TestPlan,
) -> Result<Vec<Fate>, CargoLidRsError> {
    names
        .iter()
        .map(|name| fate_of(name, verdicts.get(name).map(String::as_str), plan))
        .collect()
}

/// One mutant's fate from its verdict: caught and unviable each pass and stay
/// apart, missed or timed out survives, anything else — including no verdict
/// at all — fails.
#[implements(
    spec::AnEngineRunWithoutAVerdictIsAFailure,
    spec::SurvivingMutantsFailTheGate,
    spec::ACaughtVerdictIsTheCaughtFate,
    spec::AnUnviableVerdictIsTheUnviableFate,
)]
pub fn fate_of(name: &str, verdict: Option<&str>, plan: &TestPlan) -> Result<Fate, CargoLidRsError> {
    match verdict {
        Some("CaughtMutant") => Ok(Fate::Caught),
        Some("Unviable") => Ok(Fate::Unviable),
        Some(summary @ ("MissedMutant" | "Timeout")) => Ok(Fate::Survivor(Survivor {
            name: name.to_string(),
            verdict: summary.to_string(),
            plan: plan.clone(),
        })),
        Some(other) => Err(format!(
            "the engine reported the unrecognised verdict `{other}` for `{name}` against {plan:?}"
        )
        .into()),
        None => Err(format!(
            "the engine reported no verdict for `{name}` against {plan:?}"
        )
        .into()),
    }
}

/// The gate's failure message, one line per survivor.
fn survivor_report(survivors: &[Survivor]) -> String {
    let lines: Vec<String> = survivors
        .iter()
        .map(|s| format!("  {} — {} against {:?}", s.name, s.verdict, s.plan))
        .collect();
    format!(
        "mutation gate failed: {} mutant(s) survived their validating tests — the citations are \
         decorative (README §4.3):\n{}",
        survivors.len(),
        lines.join("\n")
    )
}

/// The report [`run_groups`] prints before it decides: the single line
/// `0 mutants in scope` when there are no groups at all, else one line per
/// group naming that group's own count of caught mutants, of unviable mutants
/// and of survivors — and, only for a vacuous group, that no mutant of it was
/// viable against its citation. Pure, so a unit test reads the lines without
/// running an engine.
#[implements(
    spec::EachGroupsLineNamesThatGroupsOwnTally,
    spec::AVacuousGroupsLineReportsThatNoMutantWasViable,
    spec::AGroupThatIsNotVacuousIsNotReportedAsOne,
    spec::ARunWithNoGroupsReportsZeroMutantsInScope,
)]
pub fn outcome_lines(groups: &BTreeMap<TestPlan, Vec<String>>, outcomes: &[GroupOutcome]) -> Vec<String> {
    if groups.is_empty() {
        vec![NO_MUTANTS_IN_SCOPE.to_string()]
    } else {
        group_lines(groups, outcomes)
    }
}

/// The whole run's report when nothing anywhere mapped to any plan: a result to
/// report, not silence. A group with no mutants of its own cannot occur —
/// `group_by_plan` creates an entry only when a mutant maps to it — so this is
/// a fact about the run, never about a group.
const NO_MUTANTS_IN_SCOPE: &str = "0 mutants in scope";

/// One line per group, each written from that group's own outcome, paired with
/// it by position: the groups in the order they ran, the outcomes in the order
/// [`run_groups_with`] carried them back.
fn group_lines(groups: &BTreeMap<TestPlan, Vec<String>>, outcomes: &[GroupOutcome]) -> Vec<String> {
    groups
        .keys()
        .zip(outcomes)
        .enumerate()
        .map(|(index, (plan, outcome))| group_line(index, plan, outcome))
        .collect()
}

/// One group's line: its tally always, and — only when the group is vacuous —
/// that no mutant of it was viable against its citation.
fn group_line(index: usize, plan: &TestPlan, outcome: &GroupOutcome) -> String {
    if outcome.is_vacuous() {
        format!("{} — no mutant was viable against its citation", tally_line(index, plan, outcome))
    } else {
        tally_line(index, plan, outcome)
    }
}

/// One group's tally as text: which group it is, the tests it ran, and how many
/// of its mutants were caught, how many were unviable and how many survived.
fn tally_line(index: usize, plan: &TestPlan, outcome: &GroupOutcome) -> String {
    format!(
        "group {index} ({plan:?}): {} caught, {} unviable, {} survived",
        outcome.caught,
        outcome.unviable,
        outcome.survivors.len()
    )
}

/// The gate's pass/fail decision, over the same outcomes the report is written
/// from: `Ok` when no group carries a survivor — however few of that group's
/// mutants were viable — and the survivor report naming every one otherwise.
/// Extracted out of [`run_groups`] so the decision is a pure, unit-testable
/// match, and so that printing the report cannot by itself change what the
/// gate decides.
#[implements(spec::AVacuousGroupDoesNotFailTheGate, spec::SurvivingMutantsFailTheGate)]
pub fn gate_result(outcomes: &[GroupOutcome]) -> Result<(), CargoLidRsError> {
    let survivors = surviving_mutants(outcomes);
    if survivors.is_empty() {
        Ok(())
    } else {
        Err(survivor_report(&survivors).into())
    }
}

/// Every survivor every group carries, in group order — the only thing the
/// gate's decision is made of. How few of a group's mutants were viable is not
/// read here.
fn surviving_mutants(outcomes: &[GroupOutcome]) -> Vec<Survivor> {
    outcomes.iter().flat_map(|outcome| outcome.survivors.iter()).cloned().collect()
}

/// The `cargo mutants` argument list for one group — pure, so the pass-through
/// of diff and test filters is unit-testable.
fn group_args(names: &[String], plan: &TestPlan, diff: Option<&Path>, output: &Path) -> Vec<String> {
    let alternation: Vec<String> = names.iter().map(|n| regex_escape(n)).collect();
    // --test-workspace: a mutant in one crate (e.g. the proc-macro crate) is
    // often killed only by a dependent crate's tests; package-scoped testing
    // would let it survive unexercised.
    let mut args: Vec<String> =
        ["mutants", "--baseline", "skip", "--test-workspace", "true", "--output"].map(String::from).into();
    args.push(output.display().to_string());
    args.push("-F".to_string());
    args.push(format!("^({})$", alternation.join("|")));
    if let Some(d) = diff {
        args.push("--in-diff".to_string());
        args.push(d.display().to_string());
    }
    args.extend(filter_args(plan));
    args
}

/// The test-narrowing arguments for a plan; empty for the full suite.
fn filter_args(plan: &TestPlan) -> Vec<String> {
    let (TestPlan::Traced(filters) | TestPlan::ModuleFallback(filters)) = plan else {
        return Vec::new();
    };
    let mut args = vec![
        "--cargo-test-arg=--lib".to_string(),
        "--cargo-test-arg=--".to_string(),
        "--cargo-test-arg=--exact".to_string(),
    ];
    args.extend(filters.iter().map(|f| format!("--cargo-test-arg={f}")));
    args
}

/// Escapes regex metacharacters in a mutant name for the `-F` alternation,
/// mirroring `regex::escape`'s character set.
fn regex_escape(name: &str) -> String {
    let mut escaped = String::with_capacity(name.len());
    for c in name.chars() {
        if r"\.+*?()|[]{}^$#".contains(c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;
    use lid_rs::validates;

    #[test]
    #[validates(spec::DiffScopePassesThroughToTheEngine)]
    fn diff_scope_passes_through_to_the_engine() {
        let with = list_args(Some(Path::new("target/lid-diff.patch")));
        let position = with.iter().position(|a| a == "--in-diff");
        assert!(position.is_some(), "--in-diff missing: {with:?}");
        assert_eq!(with[position.expect("checked above") + 1], "target/lid-diff.patch");
        let without = list_args(None);
        assert!(!without.contains(&"--in-diff".to_string()));
    }

    #[test]
    #[validates(spec::DiffScopePassesThroughToTheEngine, spec::ScratchPathsComeFromTheCaller)]
    fn diff_scope_writes_a_real_diff_file() {
        let project = Project::load().expect("cargo metadata must succeed in this repository");
        let scope = Scope::Diff { base: "HEAD".to_string() };
        let scratch = project
            .target_directory()
            .expect("the build directory")
            .join("lid-rs/mutants-tests/diff-scope-writes-a-real-diff-file");
        std::fs::create_dir_all(&scratch).expect("the scratch directory must be creatable");
        let scratch = scratch.join("lid-mutants.diff");
        let path = write_diff_file(&scope, &project, &scratch)
            .expect("git diff HEAD must succeed in this repository")
            .expect("diff scope must yield a diff file");
        assert_eq!(path, scratch, "the diff must land at the path the caller named");
        assert!(path.exists(), "diff file must exist at {path:?}");
        assert_eq!(write_diff_file(&Scope::Full, &project, &scratch).expect("full scope never fails"), None);
    }

    /// A ref no repository resolves, so the work fails inside `git diff` long
    /// before any mutation engine starts.
    const UNRESOLVABLE_DIFF_BASE: &str = "lid-rs-no-such-ref-for-tests";

    #[test]
    #[validates(spec::TheDefaultsAreTheHistoricalScratchPaths)]
    fn the_defaults_are_the_historical_scratch_paths() {
        let target = Path::new("/a/build/directory");
        assert_eq!(
            default_paths(target),
            (target.join("lid-mutants.diff"), target.join("lid-mutants")),
            "the diff file first, the output root second — the order `run` passes them to `run_at`"
        );
    }

    #[test]
    fn run_fails_on_a_diff_base_git_cannot_resolve() {
        let args = ["--diff-base", UNRESOLVABLE_DIFF_BASE].map(String::from);
        assert!(
            run(&args).is_err(),
            "an unresolvable diff base must fail the run, not start an engine"
        );
    }

    #[test]
    fn run_at_fails_on_a_diff_base_git_cannot_resolve() {
        let project = Project::load().expect("cargo metadata must succeed in this repository");
        let scratch = project
            .target_directory()
            .expect("the build directory")
            .join("lid-rs/mutants-tests/run-at-fails-on-a-diff-base-git-cannot-resolve");
        std::fs::create_dir_all(&scratch).expect("the scratch directory must be creatable");
        let args = ["--diff-base", UNRESOLVABLE_DIFF_BASE].map(String::from);
        let result = run_at(
            &project,
            &args,
            &scratch.join("lid-mutants.diff"),
            &scratch.join("lid-mutants"),
        );
        assert!(
            result.is_err(),
            "an unresolvable diff base must fail the run, not start an engine"
        );
    }

    #[test]
    #[validates(spec::ScopeFlagsOverrideTheConfiguredScope)]
    fn scope_flags_override_the_configured_scope() {
        let against = |base: &str| Scope::Diff { base: base.to_string() };
        let cases: [(&[&str], Scope, Option<Scope>); 5] = [
            (&[], against("main"), Some(against("main"))),
            (&["--full"], against("main"), Some(Scope::Full)),
            (&["--diff-base", "origin/main"], Scope::Full, Some(against("origin/main"))),
            (&["--diff-base"], against("main"), None),
            (&["--bogus"], against("main"), None),
        ];
        for (flags, configured, expected) in cases {
            let flags: Vec<String> = flags.iter().map(|f| (*f).to_string()).collect();
            assert_eq!(parse_scope(&flags, configured).ok(), expected, "flags {flags:?}");
        }
    }

    #[test]
    #[validates(spec::ScopeFlagsOverrideTheConfiguredScope)]
    fn unknown_flags_are_rejected_by_name() {
        let result = parse_scope(&["--bogus".to_string()], Scope::Full);
        assert!(result.is_err_and(|e| e.contains("--bogus")));
    }

    #[test]
    #[validates(spec::SurvivingMutantsFailTheGate)]
    fn engine_failures_fail_the_gate() {
        let project = Project::load().expect("cargo metadata must succeed in this repository");
        let mut groups: BTreeMap<TestPlan, Vec<String>> = BTreeMap::new();
        groups.insert(TestPlan::FullSuite, vec!["any_mutant".to_string()]);
        let missing_diff = Path::new("target/definitely-missing.diff");
        let output_root = project
            .target_directory()
            .expect("the build directory")
            .join("lid-rs/mutants-tests/engine-failures-fail-the-gate");
        let result = run_groups(&project, &groups, Some(missing_diff), &output_root);
        assert!(result.is_err(), "an engine failure must fail the mutants gate");
    }

    #[test]
    #[validates(spec::ValidationEdgesComeFromTheOwningCrateTestBinary)]
    fn registries_come_from_the_owning_crate_test_binary() {
        let project = Project::load().expect("cargo metadata must succeed in this repository");
        let registry =
            collect_registries(&project).expect("collecting workspace registries must succeed");
        let lid_test_edge = registry.validations.iter().any(|e| {
            e.item == "lid_rs::registry::canary::tests::canary_confirms_registry_presence"
        });
        assert!(
            lid_test_edge,
            "a cfg(test)-only lid-rs validation edge must be present, proving the dump \
             came from lid-rs's own test binary: {:#?}",
            registry.validations
        );
        let xtask_test_edge = registry.validations.iter().any(|e| e.item.starts_with("xtask::"));
        assert!(
            xtask_test_edge,
            "collect_registries must have walked every library member, xtask included"
        );
    }

    #[test]
    fn empty_engine_output_means_no_mutants() {
        // An empty --in-diff makes `cargo mutants --list --json` print
        // nothing at all (not `[]`); that is a clean zero-mutant run, and on
        // every push to main it is the *common* case.
        let mutants = parse_mutants("").expect("blank output is a valid empty listing");
        assert!(mutants.is_empty());
        let whitespace = parse_mutants("\n").expect("whitespace-only output likewise");
        assert!(whitespace.is_empty());
    }

    #[test]
    fn dump_lines_parse_into_records() {
        let out = "noise\nLID-DUMP\tIMPL\ts\ti\tf\nLID-DUMP\tVALID\ts2\ti2\tf2\nLID-DUMP\tSPEC\tn\tf\t1\n";
        let registry = parse_dump(out);
        let shape = (
            registry.impls.len(),
            registry.validations.len(),
            registry.impls[0].spec.as_str(),
            registry.validations[0].item.as_str(),
        );
        assert_eq!(shape, (1, 1, "s", "i2"));
    }

    #[test]
    fn group_args_select_mutants_and_narrow_tests() {
        let plan = TestPlan::Traced(vec!["a::tests::t1".to_string()]);
        let args = group_args(&["m(1)".to_string()], &plan, None, Path::new("out"));
        let expected_tail = [
            r"-F".to_string(),
            r"^(m\(1\))$".to_string(),
            "--cargo-test-arg=--lib".to_string(),
            "--cargo-test-arg=--".to_string(),
            "--cargo-test-arg=--exact".to_string(),
            "--cargo-test-arg=a::tests::t1".to_string(),
        ];
        for expected in &expected_tail {
            assert!(args.contains(expected), "missing {expected}: {args:?}");
        }
    }

    #[test]
    fn full_suite_groups_run_unfiltered() {
        let full = group_args(&["m".to_string()], &TestPlan::FullSuite, None, Path::new("out"));
        let narrowed = full.iter().any(|a| a.starts_with("--cargo-test-arg"));
        assert!(!narrowed, "{full:?}");
    }

    /// The engine's outcomes.json shape, as observed from cargo-mutants 27.1.0.
    fn outcomes_json(entries: &[(&str, &str)]) -> String {
        let items: Vec<String> = entries
            .iter()
            .map(|(name, summary)| format!(r#"{{"scenario":{{"Mutant":{{"name":"{name}","file":"f"}}}},"summary":"{summary}"}}"#))
            .collect();
        format!(r#"{{"outcomes":[{}],"total_mutants":{},"cargo_mutants_version":"27.1.0"}}"#, items.join(","), entries.len())
    }

    fn plan() -> TestPlan {
        TestPlan::Traced(vec!["a::tests::t".to_string()])
    }

    #[test]
    #[validates(spec::AMutantsVerdictComesFromItsOwnGroupsRun)]
    fn a_mutants_verdict_comes_from_its_own_groups_run() {
        // The engine included a stowaway the group never selected and missed it.
        let json = outcomes_json(&[("src/a.rs:1:1: replace f with ()", "CaughtMutant"), ("src/b.rs:9:9: delete field x", "MissedMutant")]);
        let verdicts = verdicts(&json).expect("outcomes parse");
        let group = vec!["src/a.rs:1:1: replace f with ()".to_string()];
        let fates = group_verdicts(&group, &verdicts, &plan()).expect("verdicts present");
        assert_eq!(fates, vec![Fate::Caught], "the stowaway is not this group's verdict");
    }

    #[test]
    #[validates(spec::SurvivingMutantsFailTheGate, spec::AMutantsVerdictComesFromItsOwnGroupsRun)]
    fn a_missed_group_mutant_is_a_survivor() {
        let json = outcomes_json(&[("m1", "CaughtMutant"), ("m2", "MissedMutant"), ("m3", "Unviable"), ("m4", "Timeout")]);
        let verdicts = verdicts(&json).expect("outcomes parse");
        let group: Vec<String> = ["m1", "m2", "m3", "m4"].iter().map(|m| (*m).to_string()).collect();
        let fates = group_verdicts(&group, &verdicts, &plan()).expect("all verdicts present");
        let names: Vec<(&str, &str)> = fates
            .iter()
            .filter_map(|fate| match fate {
                Fate::Survivor(s) => Some((s.name.as_str(), s.verdict.as_str())),
                Fate::Caught | Fate::Unviable => None,
            })
            .collect();
        assert_eq!(names, vec![("m2", "MissedMutant"), ("m4", "Timeout")]);
    }

    #[test]
    #[validates(spec::AnEngineRunWithoutAVerdictIsAFailure)]
    fn an_engine_run_without_a_verdict_is_a_failure() {
        let missing = String::from(fate_of("m9", None, &plan()).expect_err("no verdict must not pass"));
        let unknown = String::from(fate_of("m9", Some("Failure"), &plan()).expect_err("an unrecognised verdict must not pass"));
        assert!(missing.contains("m9") && unknown.contains("Failure"), "{missing}\n{unknown}");
    }

    #[test]
    #[validates(spec::EveryGroupRunsBeforeSurvivorsAreReported)]
    fn every_group_runs_before_survivors_are_reported() {
        let mut groups: BTreeMap<TestPlan, Vec<String>> = BTreeMap::new();
        groups.insert(TestPlan::Traced(vec!["a".to_string()]), vec!["m1".to_string()]);
        groups.insert(TestPlan::FullSuite, vec!["m2".to_string()]);
        let mut ran = Vec::new();
        let survivors = run_groups_with(&groups, |index, plan, names| {
            ran.push((index, names.to_vec()));
            Ok(GroupOutcome {
                caught: 0,
                unviable: 0,
                survivors: vec![Survivor { name: names[0].clone(), verdict: "MissedMutant".to_string(), plan: plan.clone() }],
            })
        })
        .expect("survivors are not engine failures");
        let indices: Vec<usize> = ran.iter().map(|(i, _)| *i).collect();
        assert_eq!((indices, survivors.len()), (vec![0, 1], 2), "both groups ran, each with its own index, and both survivors were kept");
    }

    // ---- Vacuity: caught and unviable told apart, and what the report says ---
    //
    // Nothing here observes a print. `run_groups` writes its report to standard
    // output, so every test below reads the lines `outcome_lines` answers with
    // and the result `gate_result` answers with.

    /// The single mutant the first of [`two_groups`] selects. Neither mutant
    /// name carries a digit, so every number in a report line came from a
    /// tally.
    const ALPHA_MUTANT: &str = "alpha_mutant";

    /// The single mutant the second of [`two_groups`] selects.
    const BETA_MUTANT: &str = "beta_mutant";

    /// The sentence a vacuous group's line carries, in the words the LLD's
    /// `## Reporting vacuity` uses for it: that no mutant was viable against
    /// that group's citation.
    const NO_VIABLE_MUTANT: &str = "no mutant was viable";

    /// A missed mutant of [`plan`], for an outcome that carries a survivor.
    fn survivor(name: &str) -> Survivor {
        Survivor { name: name.to_string(), verdict: "MissedMutant".to_string(), plan: plan() }
    }

    /// Two groups, in the order a `BTreeMap` keyed by `TestPlan` runs them:
    /// the `Traced` group first, the `FullSuite` group second.
    fn two_groups() -> BTreeMap<TestPlan, Vec<String>> {
        let mut groups: BTreeMap<TestPlan, Vec<String>> = BTreeMap::new();
        groups.insert(
            TestPlan::Traced(vec!["alpha::tests::only".to_string()]),
            vec![ALPHA_MUTANT.to_string()],
        );
        groups.insert(TestPlan::FullSuite, vec![BETA_MUTANT.to_string()]);
        groups
    }

    /// The tally one group's own run produced, keyed to the mutant that group
    /// selected. The two tallies share no count, so a tally carried against the
    /// wrong group — by a report line or by an out-of-order outcome list — is
    /// visible.
    fn tally_for(mutant: &str) -> GroupOutcome {
        if mutant == ALPHA_MUTANT {
            GroupOutcome {
                caught: 23,
                unviable: 31,
                survivors: vec![survivor("alpha_survivor"), survivor("gamma_survivor")],
            }
        } else {
            GroupOutcome { caught: 41, unviable: 53, survivors: Vec::new() }
        }
    }

    /// The tally of each of [`two_groups`], in that order.
    fn two_tallies() -> Vec<GroupOutcome> {
        two_groups().values().map(|names| tally_for(&names[0])).collect()
    }

    /// The outcomes of [`two_groups`] when the first group is vacuous — every
    /// mutant it selected came back unviable — and the second is not.
    fn a_vacuous_then_a_proven_outcome() -> Vec<GroupOutcome> {
        vec![
            GroupOutcome { caught: 0, unviable: 4, survivors: Vec::new() },
            GroupOutcome { caught: 2, unviable: 0, survivors: Vec::new() },
        ]
    }

    /// Every number a report line names, in the order it names them.
    fn numbers_in(line: &str) -> Vec<usize> {
        line.split(|c: char| !c.is_ascii_digit()).filter_map(|run| run.parse().ok()).collect()
    }

    /// Asserts a report line names every count of its own group's tally and no
    /// count that belongs only to the other group's.
    fn assert_tally(line: &str, own: &[usize], other: &[usize]) {
        let numbers = numbers_in(line);
        assert!(
            own.iter().all(|count| numbers.contains(count)),
            "the line {line:?} must name its own group's tally {own:?}; it names {numbers:?}"
        );
        assert!(
            other.iter().all(|count| !numbers.contains(count)),
            "the line {line:?} must name no other group's tally {other:?}; it names {numbers:?}"
        );
    }

    #[test]
    #[validates(spec::ACaughtVerdictIsTheCaughtFate)]
    fn a_caught_verdict_is_the_caught_fate() {
        assert_eq!(
            fate_of("m1", Some("CaughtMutant"), &plan()).expect("caught verdict must not fail"),
            Fate::Caught,
            "a mutant the tests killed is caught, not the other fate that lets a group pass"
        );
    }

    #[test]
    #[validates(spec::AnUnviableVerdictIsTheUnviableFate)]
    fn an_unviable_verdict_is_the_unviable_fate() {
        assert_eq!(
            fate_of("m1", Some("Unviable"), &plan()).expect("unviable verdict must not fail"),
            Fate::Unviable,
            "a mutant the engine could not build is unviable, not the other fate that lets a \
             group pass"
        );
    }

    #[test]
    #[validates(spec::AGroupsFatesCoverEverySelectedMutant)]
    fn a_groups_fates_cover_every_selected_mutant() {
        let json = outcomes_json(&[("m1", "CaughtMutant"), ("m2", "Unviable"), ("m3", "MissedMutant")]);
        let verdicts = verdicts(&json).expect("outcomes parse");
        let group: Vec<String> = ["m1", "m2", "m3"].iter().map(|m| (*m).to_string()).collect();
        let fates = group_verdicts(&group, &verdicts, &plan()).expect("verdicts present");
        assert_eq!(
            fates,
            vec![
                Fate::Caught,
                Fate::Unviable,
                Fate::Survivor(Survivor {
                    name: "m3".to_string(),
                    verdict: "MissedMutant".to_string(),
                    plan: plan(),
                }),
            ],
            "one fate per selected mutant — caught, unviable and survivor alike, none dropped"
        );
    }

    #[test]
    #[validates(spec::EveryGroupsOutcomeIsCarriedInGroupOrder)]
    fn every_groups_outcome_is_carried_in_group_order() {
        let groups = two_groups();
        let outcomes = run_groups_with(&groups, |_index, _plan, names| Ok(tally_for(&names[0])))
            .expect("a tally is not an engine failure");
        assert_eq!(
            outcomes,
            two_tallies(),
            "one outcome per group, each the tally of that group's own run, in the order the \
             groups ran"
        );
    }

    #[test]
    #[validates(spec::AGroupWithNoCaughtMutantAndNoSurvivorIsVacuous)]
    fn a_group_with_no_caught_mutant_and_no_survivor_is_vacuous() {
        let outcome = GroupOutcome { caught: 0, unviable: 3, survivors: Vec::new() };
        assert!(
            outcome.is_vacuous(),
            "every mutant this group selected came back unviable: {outcome:?}"
        );
    }

    #[test]
    #[validates(spec::AGroupWithACaughtMutantOrASurvivorIsNotVacuous)]
    fn a_group_with_a_caught_mutant_or_a_survivor_is_not_vacuous() {
        let cases = [
            GroupOutcome { caught: 1, unviable: 0, survivors: Vec::new() },
            GroupOutcome { caught: 1, unviable: 3, survivors: Vec::new() },
            GroupOutcome { caught: 0, unviable: 3, survivors: vec![survivor("m2")] },
            GroupOutcome { caught: 1, unviable: 3, survivors: vec![survivor("m2")] },
        ];
        let vacuous: Vec<bool> = cases.iter().map(GroupOutcome::is_vacuous).collect();
        assert_eq!(
            vacuous,
            vec![false; cases.len()],
            "a caught mutant, or a survivor, is not a group nothing viable ever challenged: \
             {cases:?}"
        );
    }

    #[test]
    #[validates(spec::AVacuousGroupDoesNotFailTheGate, spec::SurvivingMutantsFailTheGate)]
    fn a_vacuous_group_does_not_fail_the_gate() {
        assert!(
            gate_result(&[GroupOutcome { caught: 0, unviable: 4, survivors: Vec::new() }]).is_ok(),
            "a group whose every mutant was unviable proves nothing, but it carries no survivor"
        );
        assert!(
            gate_result(&[
                GroupOutcome { caught: 0, unviable: 4, survivors: Vec::new() },
                GroupOutcome { caught: 2, unviable: 0, survivors: Vec::new() },
            ])
            .is_ok(),
            "a vacuous group alongside a proven one still carries no survivor"
        );
        let failed = String::from(
            gate_result(&[GroupOutcome {
                caught: 0,
                unviable: 0,
                survivors: vec![survivor("m7")],
            }])
            .expect_err("a survivor fails the gate"),
        );
        assert!(failed.contains("m7"), "the failure must name the survivor: {failed}");
    }

    #[test]
    #[validates(spec::EachGroupsLineNamesThatGroupsOwnTally)]
    fn each_groups_line_names_that_groups_own_tally() {
        let groups = two_groups();
        let lines = outcome_lines(&groups, &two_tallies());
        assert_eq!(lines.len(), 2, "one line per group: {lines:?}");
        assert_tally(&lines[0], &[23, 31, 2], &[41, 53]);
        assert_tally(&lines[1], &[41, 53, 0], &[23, 31]);
    }

    #[test]
    #[validates(spec::AVacuousGroupsLineReportsThatNoMutantWasViable)]
    fn a_vacuous_groups_line_reports_that_no_mutant_was_viable() {
        let lines = outcome_lines(&two_groups(), &a_vacuous_then_a_proven_outcome());
        assert!(
            lines[0].contains(NO_VIABLE_MUTANT),
            "the line of a group whose every mutant was unviable must report {NO_VIABLE_MUTANT:?}: {lines:?}"
        );
    }

    #[test]
    #[validates(spec::AGroupThatIsNotVacuousIsNotReportedAsOne)]
    fn a_group_that_is_not_vacuous_is_not_reported_as_one() {
        let lines = outcome_lines(&two_groups(), &a_vacuous_then_a_proven_outcome());
        assert!(
            !lines[1].contains(NO_VIABLE_MUTANT),
            "a group with a caught mutant must not be reported as one nothing viable challenged: \
             {lines:?}"
        );
    }

    #[test]
    #[validates(spec::ARunWithNoGroupsReportsZeroMutantsInScope)]
    fn a_run_with_no_groups_reports_zero_mutants_in_scope() {
        assert_eq!(
            outcome_lines(&BTreeMap::new(), &[]),
            vec!["0 mutants in scope".to_string()],
            "no group anywhere is a result to report, not silence"
        );
    }
}
