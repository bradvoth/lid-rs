#![doc = include_str!("lld.md")]
pub mod spec;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use lid_rs::{Outcome, Traceable, implements, leaf};
use serde_json::Value;

use crate::CargoLidRsError;
use crate::Foreign;
use crate::layout;
use crate::mapping::EdgeRecord;
use crate::mutants::SpecRecord;
use crate::phase;
use crate::project::Project;
use crate::shape_report;

/// The runtime slice's message error: the text a failing leaf composed, for
/// [`capture_setting`], [`capture_spelled`], [`capture_path`],
/// [`malformed_capture_value`], [`unsafe_capture_value`], [`capture_dir`],
/// [`span_of`], [`trace_file_of`], [`refuse_if_incomplete`],
/// [`write_document`], [`report`], [`no_arguments`] and
/// [`refuse_if_capturing`] — resolving and clearing the capture directory,
/// reading a persisted trace file, refusing an incomplete collecting run,
/// writing a crate's own `runtime.md`, and the subcommand's own argument and
/// re-entrance refusals.
///
/// A one-variant enum rather than a bare `String`, because the error bound
/// (README §6.5) requires the `Result` error type of every `#[implements]`-cited
/// fn to implement [`Outcome`] unless the fn carries `#[lid(untyped_error)]`.
/// `From` both ways keeps each `String` producer and consumer of the error
/// unchanged.
///
/// The variant's field is named, not positional, and that is chosen for the
/// shape pass: `From<String>`'s body is then a struct literal, which is not a
/// call form F1 admits, so the conversion is a leaf. A tuple constructor reads
/// as a call, since telling it from one would mean resolving the name; the
/// conversion would then be flow, and rule V would deny its `String`
/// parameter, which the trait fixes.
#[derive(Debug, Outcome)]
pub enum RuntimeError {
    /// The one way this error occurs: a message a failing leaf composed.
    Failed {
        /// The message text, unchanged from what the failing leaf composed.
        message: String,
    },
}

impl From<String> for RuntimeError {
    fn from(message: String) -> Self {
        Self::Failed { message }
    }
}

impl From<RuntimeError> for String {
    fn from(error: RuntimeError) -> Self {
        match error {
            RuntimeError::Failed { message } => message,
        }
    }
}

/// [`capture_dir`] and [`report`] reach the crate root's [`Project::root`]
/// through `?`, and [`report`] reaches
/// [`mutants::collect_registries`](crate::mutants::collect_registries) the
/// same way, so the crate root's error crosses into this slice's.
impl From<CargoLidRsError> for RuntimeError {
    fn from(error: CargoLidRsError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// [`report`] reaches [`shape_report::config_of`] through `?`, so the shape
/// report slice's error crosses into this slice's.
impl From<shape_report::ShapeReportError> for RuntimeError {
    fn from(error: shape_report::ShapeReportError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

// ---- Configuration -----------------------------------------------------

/// The `[workspace.metadata.lid_rs.runtime]` setting this slice reads: where
/// the collecting run writes its trace files.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
struct Config {
    /// `runtime.capture`, resolved to its default where the manifest omits
    /// it — a path fragment, joined onto the workspace root by
    /// [`capture_dir`].
    capture: PathBuf,
}

/// `runtime.capture`'s default: `target/lid/traces`, joined onto the
/// workspace root.
const DEFAULT_CAPTURE: &str = "target/lid/traces";

/// The `metadata.lid_rs` key whose table carries this slice's settings —
/// already occupied by `phase::policy`'s own `min_inputs` entry in the same
/// table; this slice reads a different key (`capture`) from it, and reuses
/// `phase::policy::runtime_table_of` to read the table itself rather than
/// carrying a second parser for the same node.
const RUNTIME_KEY: &str = "runtime";

/// The `runtime` table's key this slice reads.
const CAPTURE_KEY: &str = "capture";

/// Reads the project's `runtime` configuration through
/// [`phase::policy::runtime_table_of`] and [`capture_setting`].
fn config_of(project: &Project) -> Result<Config, String> {
    let table = phase::policy::runtime_table_of(project.setting_node(RUNTIME_KEY).as_ref().map(Foreign))?;
    Ok(Config { capture: capture_setting(table.get(CAPTURE_KEY).map(Foreign))? })
}

/// The `capture` key: absent defaults to [`DEFAULT_CAPTURE`], a present value
/// is read by [`capture_spelled`].
///
/// Split from the string/other distinction below it (own function, not a
/// third arm here) so neither decision's own arm count reaches `shape`'s
/// `dispatch_arms` threshold — the same two-step shape
/// `conformance::level_of`/`level_spelled` already use for their own setting.
#[implements(spec::AnAbsentCaptureKeyDefaultsToTargetLidTraces)]
fn capture_setting(value: Option<Foreign<'_, Value>>) -> Result<PathBuf, RuntimeError> {
    match value {
        None => Ok(default_capture()),
        Some(spelled) => capture_spelled(spelled),
    }
}

/// A present `capture` value: a JSON string is read on by [`capture_path`],
/// anything else refused by [`malformed_capture_value`].
#[implements(spec::ACaptureValueThatIsNotAStringIsRefusedNamingIt)]
fn capture_spelled(spelled: Foreign<'_, Value>) -> Result<PathBuf, RuntimeError> {
    match spelled.as_str() {
        Some(written) => capture_path(PathBuf::from(written)),
        None => malformed_capture_value(spelled),
    }
}

/// A written `capture` path: carried unchanged where
/// [`safe_capture_path`] accepts it, refused naming it where not — bounding
/// the directory `clear_capture_dir` will later clear strictly inside the
/// workspace root, never at it.
#[implements(spec::ASafeCapturePathIsCarriedAsWritten, spec::AnUnsafeCaptureValueIsRefusedNamingIt)]
fn capture_path(path: PathBuf) -> Result<PathBuf, RuntimeError> {
    match safe_capture_path(&path) {
        true => Ok(path),
        false => unsafe_capture_value(path),
    }
}

/// Whether `path` keeps the capture directory strictly inside the workspace
/// root: not empty, not absolute, and every component a plain name — never
/// `.` or `..`, which could walk back out of the root the path is joined
/// onto.
#[implements(spec::ASafeCapturePathIsNonEmptyRelativeAndPlainNamed)]
fn safe_capture_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && !path.is_absolute()
        && path.components().all(|component| matches!(component, std::path::Component::Normal(_)))
}

/// The default `capture` setting.
#[implements(spec::AnAbsentCaptureKeyDefaultsToTargetLidTraces)]
fn default_capture() -> PathBuf {
    PathBuf::from(DEFAULT_CAPTURE)
}

/// The refusal of a `capture` value that is not a string, naming it.
#[implements(spec::ACaptureValueThatIsNotAStringIsRefusedNamingIt)]
fn malformed_capture_value(other: Foreign<'_, Value>) -> Result<PathBuf, RuntimeError> {
    Err(format!("`runtime.capture` must be a string, found {}", *other).into())
}

/// The refusal of a `capture` path that is empty, absolute, or holds a
/// component that is not a plain name, naming it as written.
#[implements(spec::AnUnsafeCaptureValueIsRefusedNamingIt)]
fn unsafe_capture_value(path: PathBuf) -> Result<PathBuf, RuntimeError> {
    Err(format!(
        "`runtime.capture` must be a non-empty relative path with no `.` or `..` component, found {}",
        path.display()
    )
    .into())
}

/// The capture directory: `config.capture` joined onto the workspace root.
#[implements(spec::TheCaptureDirectoryIsResolvedAgainstTheWorkspaceRoot)]
fn capture_dir(project: &Project, config: &Config) -> Result<PathBuf, RuntimeError> {
    Ok(project.root()?.join(&config.capture))
}

// ---- Trace candidates: only `*.json`, directly inside the directory ----

/// Every `*.json` file directly inside `dir` — never a subdirectory, never a
/// file of any other name; a missing directory answers the empty list.
#[implements(spec::AJsonFileDirectlyInsideADirectoryIsATraceCandidate, spec::AMissingCaptureDirectoryAnswersNoTraceCandidates)]
fn trace_candidates(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|extension| extension == "json"))
        .collect()
}

/// Removes every `*.json` file [`trace_candidates`] finds directly inside the
/// capture directory — never a subdirectory, never a file of any other name
/// — swallowing any error removing one entry raises: a file this process
/// cannot remove is not a reason to refuse the run, and [`known_trace_files`]'s
/// registered-validator filter means a file that survives clearing is never
/// read back as a trace.
#[implements(spec::OnlyJsonFilesDirectlyInTheCaptureDirectoryAreRemoved)]
fn clear_capture_dir(dir: &Path) {
    for path in trace_candidates(dir) {
        let _ = std::fs::remove_file(path);
    }
}

// ---- The collecting run --------------------------------------------------

/// One collecting run's own outcome: the real elapsed seconds and the
/// child's own exit status. Holds no [`Default`] impl (`ExitStatus` has none)
/// on purpose — a mutant replacing [`run_collecting_suite`]'s body with a
/// default return does not compile, and is judged unviable rather than
/// missed.
#[derive(Debug)]
struct CollectingRun {
    /// Real wall-clock seconds the child ran for, timed by
    /// [`run_collecting_suite`] itself.
    elapsed_seconds: f64,
    /// The child's own exit status. Not this run's verdict — an ordinary
    /// test failure elsewhere must not stop this command from reading the
    /// trace files every other, passing validator still wrote; see
    /// [`refuse_if_incomplete`], which is.
    status: std::process::ExitStatus,
}

/// The `cargo` arguments the collecting run spawns with: `--no-fail-fast` so
/// one validator's own failing assertion never stops a sibling's from
/// running (and writing its own trace file), and `--locked` so the run never
/// silently updates `Cargo.lock`.
#[implements(spec::TheCollectingSuiteRunsCargoTestLibWorkspaceNoFailFastLocked)]
fn collecting_suite_args() -> Vec<String> {
    ["test", "--lib", "--workspace", "--no-fail-fast", "--locked"].map(String::from).into()
}

/// The environment variable the collecting run sets the capture directory
/// under, read by `lid_rs::validate::persist` in every child test process.
const CAPTURE_VARIABLE: &str = "LID_RS_CAPTURE";

/// Runs the collecting suite: `collecting_suite_args`'s own arguments with
/// [`CAPTURE_VARIABLE`] set to `dir` and the manifest's own `min_inputs`
/// carried the same way `phase::policy::min_inputs_env` already hands it to
/// `Step::Regen`/`Step::LibTests` — inheriting stdio so the real output
/// reaches the user, timed by [`std::time::Instant`]. A failure to spawn the
/// child at all is this function's only `Err`; the child's own exit status is
/// answered, not consulted (the same non-consultation `mutants::run_group`
/// already practises over `cargo mutants`'s own exit status, for the same
/// reason).
#[leaf]
fn run_collecting_suite(project: &Project, dir: &Path) -> Result<CollectingRun, String> {
    let started = std::time::Instant::now();
    let (min_inputs_key, min_inputs_value) = phase::policy::min_inputs_env(project)?;
    let mut command = project.cargo()?;
    command.args(collecting_suite_args()).env(CAPTURE_VARIABLE, dir.display().to_string());
    match min_inputs_env_action(min_inputs_value) {
        MinInputsEnv::Set(value) => command.env(min_inputs_key, value),
        MinInputsEnv::Remove => command.env_remove(min_inputs_key),
    };
    let status = command.status().map_err(|error| format!("running cargo test --lib --workspace: {error}"))?;
    Ok(CollectingRun { elapsed_seconds: started.elapsed().as_secs_f64(), status })
}

/// What [`run_collecting_suite`] does with the child's own `min_inputs`
/// environment entry — pulled out of that function's own body (which a real
/// subprocess spawn makes otherwise untestable without one) so the decision
/// itself is a plain, directly validated leaf; `run_collecting_suite`'s own
/// match is left as mechanical dispatch on this already-decided value, one
/// call per arm, the same shape `flow_join_for`'s own callers use.
#[derive(Debug, Clone, PartialEq, Eq)]
enum MinInputsEnv {
    /// The project configures `min_inputs`: the child's environment carries
    /// it.
    Set(String),
    /// The project does not: the key is removed from the child's own
    /// environment, in case this process's own carries it.
    Remove,
}

/// Given the project's own `min_inputs` setting, what the child's
/// environment entry becomes.
#[implements(spec::MinInputsIsSetWhenConfiguredAndRemovedOtherwise)]
fn min_inputs_env_action(value: Option<String>) -> MinInputsEnv {
    match value {
        Some(value) => MinInputsEnv::Set(value),
        None => MinInputsEnv::Remove,
    }
}

// ---- Reading a persisted trace file --------------------------------------

/// One persisted trace file's contents this slice reads: the validator, the
/// findings text, and each span's own file and name. Checks 23/24 come only
/// from `findings`, never recomputed from `spans` (README's own rule for
/// this join).
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
struct TraceFile {
    /// The crate-qualified validator the file was written for.
    validator: String,
    /// The findings text `lid_rs::validate::report` answered.
    findings: String,
    /// Every span the validator's own trace carried, in creation order.
    spans: Vec<Span>,
}

/// One span's own file and name, the only two fields this join needs.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Span {
    /// The file the span's own callsite metadata named.
    file: String,
    /// The bare identifier the span was opened with — no module path, no
    /// `Self`/owner prefix (measured: `lid-rs-macros/src/expand.rs`'s
    /// `span_around` passes `ident.to_string()`).
    name: String,
}

/// One trace file's own span: its `file` and `name` fields, both required.
#[implements(spec::ATraceFilesSpansParseTheirFileAndName)]
fn span_of(value: Foreign<'_, Value>) -> Result<Span, RuntimeError> {
    let file = value.pointer("/file").and_then(Value::as_str).ok_or_else(|| "span has no /file".to_string())?;
    let name = value.pointer("/name").and_then(Value::as_str).ok_or_else(|| "span has no /name".to_string())?;
    Ok(Span { file: file.to_string(), name: name.to_string() })
}

/// One persisted trace file, parsed: an unreadable file, malformed JSON, or
/// one missing `/validator`, `/findings` or `/spans` is a hard `Err` naming
/// `path`.
#[implements(spec::ATraceFileParsesItsValidatorAndFindings, spec::AnUnreadableOrMalformedTraceFileIsRefusedNamingThePath)]
fn trace_file_of(path: &Path) -> Result<TraceFile, RuntimeError> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("reading {}: {error}", path.display()))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| format!("parsing {}: {error}", path.display()))?;
    let field = |name: &str| {
        value
            .pointer(&format!("/{name}"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| format!("{}: no /{name}", path.display()))
    };
    let spans = value
        .pointer("/spans")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{}: no /spans", path.display()))?
        .iter()
        .map(Foreign)
        .map(span_of)
        .collect::<Result<Vec<Span>, RuntimeError>>()
        .map_err(|error| format!("{}: {}", path.display(), String::from(error)))?;
    Ok(TraceFile { validator: field("validator")?, findings: field("findings")?, spans })
}

// ---- Completeness: only a registered validator's file counts -------------

/// Every item a `VALIDATIONS` edge names — the exact crate-qualified form
/// `lid_rs::validate::persist` already names its own file for, so a trace
/// file's own `validator` either equals one of these or names no registered
/// validator at all.
#[implements(spec::ARegisteredValidatorIsOneNamedByAValidationsEdge)]
fn registered_validators(validations: &[EdgeRecord]) -> BTreeSet<String> {
    validations.iter().map(|edge| edge.item.clone()).collect()
}

/// The trace files kept for reading: exactly those whose own `validator`
/// names a registered validator; a file naming none — a stale file a prior
/// run left, or one a fixture wrote for its own purposes — is dropped in
/// silence.
#[implements(spec::AStaleOrFixtureTraceFileIsDroppedSilently)]
fn known_trace_files(files: Vec<TraceFile>, registered: &BTreeSet<String>) -> Vec<TraceFile> {
    files.into_iter().filter(|file| registered.contains(&file.validator)).collect()
}

/// Every candidate whose own file name — everything before the literal
/// `.json` suffix, `lid_rs::validate::trace_file_name`'s own format exactly
/// — names a registered validator, in `trace_candidates`'s own order. A
/// stale or foreign `*.json` file this excludes here, before any attempt to
/// parse it: a malformed file that was never a real trace must not be able
/// to refuse the run at all, only a malformed file that *is* named for a
/// registered validator (`AnUnreadableOrMalformedTraceFileIsRefusedNamingThePath`,
/// below) does.
#[implements(spec::AFileNamedForNoRegisteredValidatorIsExcludedBeforeParsing)]
fn known_candidates(paths: Vec<PathBuf>, registered: &BTreeSet<String>) -> Vec<PathBuf> {
    paths.into_iter().filter(|path| candidate_is_registered(path, registered)).collect()
}

/// Whether one candidate's own file name is a registered validator's.
fn candidate_is_registered(path: &Path, registered: &BTreeSet<String>) -> bool {
    path.file_stem().and_then(std::ffi::OsStr::to_str).is_some_and(|stem| registered.contains(stem))
}

/// The one `VALIDATIONS` edge the registry canary registers by hand, never
/// through a running test — `lid-rs/src/registry/canary.rs`'s own comment:
/// "names no runnable test", proof the section survived linking, never a
/// validator this command can find a trace file for.
const CANARY_SENTINEL: &str = "lid_rs::registry::canary::sentinel";

/// Whether `validator` is the registry canary's own sentinel edge.
fn is_canary_sentinel(validator: &str) -> bool {
    validator == CANARY_SENTINEL
}

/// Every registered validator no known trace file names, less the registry
/// canary's own sentinel edge — only the whole set can answer whether the
/// collecting run is complete, not any one file.
#[implements(spec::TheMissingValidatorsAreTheRegisteredOnesNoKnownFileNames, spec::TheCanarySentinelIsNeverCountedMissing)]
fn missing_validators(known: &[TraceFile], registered: &BTreeSet<String>) -> BTreeSet<String> {
    let present: BTreeSet<&str> = known.iter().map(|file| file.validator.as_str()).collect();
    registered.iter().filter(|validator| !present.contains(validator.as_str()) && !is_canary_sentinel(validator)).cloned().collect()
}

/// The run refused, naming every missing validator, where any is missing;
/// `Ok(())` where none is.
#[implements(spec::AMissingTraceFileForARegisteredValidatorRefusesTheRunNamingIt)]
fn refuse_if_incomplete(missing: &BTreeSet<String>) -> Result<(), RuntimeError> {
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing_validators_message(missing).into())
    }
}

/// The message naming every missing validator, sorted and comma-separated.
fn missing_validators_message(missing: &BTreeSet<String>) -> String {
    format!("runtime: no trace file for: {}", missing.iter().cloned().collect::<Vec<_>>().join(", "))
}

// ---- The reached set, and checks 23/24 from `findings` text alone --------

/// The reached set: the union, over every known trace file, of each span's
/// own `(file, name)` — README's "union of validator traces is the call
/// graph."
#[implements(spec::TheReachedSetIsTheUnionOfEverySpansFileAndName)]
fn reached_set(files: &[TraceFile]) -> BTreeSet<(String, String)> {
    files.iter().flat_map(|file| file.spans.iter().map(|span| (span.file.clone(), span.name.clone()))).collect()
}

/// What one `findings` line reports: check 23's finding for a claim, check
/// 24's, or neither.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
enum LineFinding {
    /// `"unreached: "`, naming the claim.
    Unreached(String),
    /// `"wrong outcome: "`, naming the claim.
    WrongOutcome(String),
}

/// One `findings` line, classified: the literal prefix `"unreached: "` names
/// a check-23 finding, `"wrong outcome: "` a check-24 finding, and any other
/// line — a rendered-tree line, or blank — is neither.
#[implements(
    spec::ALineBeginningUnreachedNamesACheck23Finding,
    spec::ALineBeginningWrongOutcomeNamesACheck24Finding,
    spec::ANeitherPrefixedLineIsNotAFinding
)]
fn line_finding(line: &str) -> Option<LineFinding> {
    if let Some(claim) = line.strip_prefix("unreached: ") {
        return Some(LineFinding::Unreached(claim.to_string()));
    }
    line.strip_prefix("wrong outcome: ").map(|claim| LineFinding::WrongOutcome(claim.to_string()))
}

/// Every finding a trace file's `findings` text carries.
#[implements(spec::EveryNamedLineOfAFindingsTextIsCarriedInOrder)]
fn findings_of(text: &str) -> Vec<LineFinding> {
    let mut findings = Vec::new();
    for line in text.lines() {
        if let Some(finding) = line_finding(line) {
            findings.push(finding);
        }
    }
    findings
}

/// The claim a finding names, whichever kind it is.
fn finding_claim(finding: &LineFinding) -> &str {
    match finding {
        LineFinding::Unreached(claim) | LineFinding::WrongOutcome(claim) => claim,
    }
}

// ---- Attributing a claim to its owning crate and slice -------------------

/// A package's module prefix: its own name with every `-` mapped to `_`.
#[implements(spec::PackageHyphensBecomeUnderscores)]
fn crate_module_prefix(package_name: &str) -> String {
    package_name.replace('-', "_")
}

/// The part of a path after its final `::`.
#[implements(spec::TheLastSegmentOfAPathIsAfterItsFinalDoubleColon)]
fn last_segment(path: &str) -> &str {
    path.rsplit_once("::").map_or(path, |(_, last)| last)
}

/// A claim name's first `::`-separated segment.
fn claim_first_segment(claim: &str) -> &str {
    claim.split_once("::").map_or(claim, |(first, _)| first)
}

/// The library member whose module prefix equals a claim's own first segment
/// — the claim's owning crate.
#[implements(spec::AClaimsOwningCrateIsItsNamesFirstSegment)]
fn claim_owning_crate<'a>(claim: &str, members: &'a [shape_report::Crate]) -> Option<&'a shape_report::Crate> {
    let first = claim_first_segment(claim);
    members.iter().find(|member| crate_module_prefix(&member.name) == first)
}

/// `file` relative to `root` rebased back to an absolute path, matching
/// `conformance::rebased`'s workspace-relative direction reversed: the
/// registry dump's `file` fields are workspace-relative strings, and
/// `layout::slice_owning` needs an absolute one under the crate's own root.
fn absolute(root: &Path, file: impl AsRef<Path>) -> PathBuf {
    root.join(file)
}

/// The slice a claim is attributed to: `layout::slice_owning` over the
/// claim's own defining file (from the registry's `SpecRecord`, not a
/// heuristic second module segment), resolved absolute against the workspace
/// root; `None` where the claim's file is unknown or no slice owns it.
#[implements(spec::AClaimIsAttributedToTheSliceOwningItsDefiningFile)]
fn claim_slice(project: &Project, root: &Path, crate_root: &Path, claim: &str, specs: &[SpecRecord]) -> Option<String> {
    let file = specs.iter().find(|spec| spec.name == claim)?;
    layout::slice_owning(project, crate_root, &absolute(root, &file.file))
}

// ---- The cited/flow join for check 25 ------------------------------------

/// One cited item: a citing function's own path and its file, deduplicated
/// so a function citing several claims contributes one entry, not one per
/// claim it cites.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Traceable)]
struct CitedItem {
    /// Workspace-relative source file of the citing function.
    file: String,
    /// The citing function's own path, `module_path!()` and its name.
    item: String,
}

/// The distinct `(file, item)` pairs among every `IMPLEMENTATIONS` edge — one
/// entry whether a function cites one claim or several.
#[implements(spec::ACitedSetHasOneEntryPerFileAndItemHoweverManyClaimsItImplements)]
fn cited_items(impls: &[EdgeRecord]) -> BTreeSet<CitedItem> {
    impls.iter().map(|edge| CitedItem { file: edge.file.clone(), item: edge.item.clone() }).collect()
}

/// One flow shape's own rebased file and function name — the flow set's own
/// entry shape.
fn flow_node_of(shape: &lid_rs_shape::Shape, root: &Path) -> (String, String) {
    (rebased(&shape.file, root), shape.function.clone())
}

/// `file` relative to `root` where it lies under it, and unchanged (as a
/// lossy string) where not — `conformance::rebased`'s workspace-root
/// pattern, this slice's own copy per README's per-slice-duplication
/// convention.
fn rebased(file: &Path, root: &Path) -> String {
    file.strip_prefix(root)
        .map_or_else(|_| file.to_string_lossy().into_owned(), |relative| relative.to_string_lossy().into_owned())
}

/// Every flow shape's own `(file, function)`, across every library member,
/// each rebased against the workspace root.
#[implements(spec::TheFlowSetIsEveryFlowShapesRebasedFileAndFunction)]
fn flow_set(project: &Project, root: &Path, allow_macros: &[String]) -> Vec<(String, String)> {
    shape_report::crates_of(project)
        .into_iter()
        .flat_map(|member| lid_rs_shape::classify(&member.root, allow_macros).0.shapes)
        .filter(|shape| shape.flow)
        .map(|shape| flow_node_of(&shape, root))
        .collect()
}

/// How many flow-set entries share a cited item's `(file, function)`,
/// classified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FlowJoin {
    /// No flow shape matches: not a flow node at all, silently excluded.
    Zero,
    /// Exactly one flow shape matches: a cited flow node to check.
    One,
    /// More than one flow shape matches, carrying the count: ambiguous,
    /// excluded from checking.
    Many(usize),
}

/// One cited item's join against the flow set, by its file and its item's
/// own last segment.
#[implements(
    spec::AnEdgeMatchingNoFlowShapeIsNotAFlowNode,
    spec::AnEdgeMatchingExactlyOneFlowShapeIsTheFlowNodeToCheck,
    spec::AnEdgeMatchingSeveralFlowShapesIsReportedAmbiguousNotChecked
)]
fn flow_join_for(item: &CitedItem, flows: &[(String, String)]) -> FlowJoin {
    let function = last_segment(&item.item);
    let matches: Vec<&(String, String)> = flows.iter().filter(|(file, name)| file == &item.file && name == function).collect();
    match matches.len() {
        0 => zero_flow_join(),
        1 => one_flow_join(),
        _ => many_flow_join(&matches),
    }
}

/// The join of a cited item no flow shape matches.
#[implements(spec::AnEdgeMatchingNoFlowShapeIsNotAFlowNode)]
fn zero_flow_join() -> FlowJoin {
    FlowJoin::Zero
}

/// The join of a cited item exactly one flow shape matches.
#[implements(spec::AnEdgeMatchingExactlyOneFlowShapeIsTheFlowNodeToCheck)]
fn one_flow_join() -> FlowJoin {
    FlowJoin::One
}

/// The join of a cited item several flow shapes match, carrying their count
/// — taken as a matched slice, not a bare `usize`: `shape`'s rule V denies a
/// flow function's parameter written as the bare name `usize`
/// (`conformance::many_join`'s own `&[&'a Signature]` parameter is this same
/// pattern already landed).
#[implements(spec::AnEdgeMatchingSeveralFlowShapesIsReportedAmbiguousNotChecked)]
fn many_flow_join(matches: &[&(String, String)]) -> FlowJoin {
    FlowJoin::Many(matches.len())
}

/// The line reporting a cited item whose join is ambiguous, naming it and the
/// count.
#[implements(spec::AnEdgeMatchingSeveralFlowShapesIsReportedAmbiguousNotChecked)]
fn ambiguous_line(item: &CitedItem, count: usize) -> String {
    format!("{}: matches {count} flow shapes, ambiguous", item.item)
}

/// A uniquely-joined cited flow node's own check-25 finding: none where the
/// reached set holds its `(file, function)`, its line where not.
#[implements(spec::ACitedFlowNodeInTheReachedSetIsNoFinding, spec::ACitedFlowNodeNotInTheReachedSetIsAFinding)]
fn check25_finding(item: &CitedItem, reached: &BTreeSet<(String, String)>) -> Option<String> {
    let function = last_segment(&item.item).to_string();
    if reached.contains(&(item.file.clone(), function)) {
        None
    } else {
        Some(format!("{}: unreached flow node", item.item))
    }
}

/// A cited flow node's own slice: `layout::slice_owning` over its own file,
/// rebased absolute against the workspace root; `"(no slice)"` where no
/// slice owns it — the same closing label the counts table's own row uses.
#[implements(spec::AFlowNodeIsAttributedToTheSliceOwningItsFile)]
fn flow_node_slice(project: &Project, crate_root: &Path, root: &Path, item: &CitedItem) -> String {
    let file = absolute(root, &item.file);
    layout::slice_owning(project, crate_root, &file).unwrap_or_else(|| "(no slice)".to_string())
}

// ---- The per-crate document -----------------------------------------------

/// One slice's own tally of checks 23, 24 and 25 (never split by pattern;
/// Deferred).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Traceable)]
struct SliceCounts {
    /// Unreached-claim findings attributed to the slice.
    c23: usize,
    /// Wrong-outcome findings attributed to the slice.
    c24: usize,
    /// Unreached-flow-node findings attributed to the slice.
    c25: usize,
}

/// Where a crate's runtime document sits: `docs/intent/runtime.md` under its
/// root.
#[implements(spec::TheDocumentIsDocsIntentRuntimeMdUnderTheCrateRoot)]
#[leaf]
pub fn document_path(crate_root: &Path) -> PathBuf {
    crate_root.join("docs").join("intent").join("runtime.md")
}

/// Writes a crate's runtime document text at [`document_path`], creating
/// `docs/intent` on demand; a failure is a refusal naming the path.
#[implements(spec::WritingTheRuntimeDocumentCreatesItsDirectoryOnDemand, spec::AFailedRuntimeWriteIsRefusedNamingThePath)]
fn write_document(crate_root: &Path, text: &str) -> Result<(), RuntimeError> {
    let path = document_path(crate_root);
    let parent = path.parent().unwrap_or(crate_root);
    std::fs::create_dir_all(parent).map_err(|error| format!("creating the directory for {}: {error}", path.display()))?;
    std::fs::write(&path, text).map_err(|error| format!("writing {}: {error}", path.display()).into())
}

/// Every layout slice a crate holds, seeded at a zeroed [`SliceCounts`] — so
/// a slice with no finding this run still gets its own row, at zero, never an
/// absent one a human could mistake for "not walked."
#[implements(spec::EveryLayoutSliceBeginsItsCrateAtZero)]
fn zeroed_slice_counts(project: &Project, crate_root: &Path) -> BTreeMap<String, SliceCounts> {
    layout::slices_of(project, crate_root).into_iter().map(|slice| (slice, SliceCounts::default())).collect()
}

/// One row of the counts table.
fn counts_row_line(slice: &str, counts: SliceCounts) -> String {
    format!("| {slice} | {} | {} | {} |\n", counts.c23, counts.c24, counts.c25)
}

/// The closing `(no slice)` row, where any of its three counts is above
/// zero, and nothing where all three are zero or the crate holds no such
/// entry.
#[implements(spec::TheNoSliceRowAppearsExactlyWhenTheUnattributedFoldIsNonzero)]
fn no_slice_counts_row(counts: &BTreeMap<String, SliceCounts>) -> String {
    let unattributed = counts.get("(no slice)").copied().unwrap_or_default();
    if unattributed == SliceCounts::default() { String::new() } else { counts_row_line("(no slice)", unattributed) }
}

/// The per-slice counts table's bytes: header, one row per slice other than
/// `(no slice)`, and [`no_slice_counts_row`]'s answer last.
fn slice_counts_table(counts: &BTreeMap<String, SliceCounts>) -> String {
    let lines: String =
        counts.iter().filter(|(slice, _)| slice.as_str() != "(no slice)").map(|(slice, counts)| counts_row_line(slice, *counts)).collect();
    format!("| Slice | Check 23 | Check 24 | Check 25 |\n|---|---|---|---|\n{lines}{}", no_slice_counts_row(counts))
}

/// A blank line, the bullet list of unreached flow nodes sorted, and nothing
/// where the list is empty.
#[implements(spec::TheUnreachedListIsSortedLexically)]
fn unreached_flow_section(mut lines: Vec<String>) -> String {
    lines.sort();
    if lines.is_empty() { String::new() } else { format!("\n{}", lines.iter().map(|line| format!("- {line}\n")).collect::<String>()) }
}

/// The `## Not counted` section over ambiguous-join lines, sorted; omitted
/// where there are none.
#[implements(spec::TheNotCountedSectionAppearsExactlyWhenAmbiguousJoinsExist)]
fn not_counted_section(mut lines: Vec<String>) -> String {
    lines.sort();
    if lines.is_empty() {
        String::new()
    } else {
        format!("\n## Not counted\n\n{}", lines.iter().map(|line| format!("- {line}\n")).collect::<String>())
    }
}

/// The whole of one crate's `runtime.md`.
fn document_text(name: &str, slice_counts: &BTreeMap<String, SliceCounts>, unreached: Vec<String>, not_counted: Vec<String>) -> String {
    format!(
        "# Runtime findings — {name}\n\
         \n\
         Generated by `cargo lid-rs runtime`; do not edit.\n\
         \n\
         {}{}{}",
        slice_counts_table(slice_counts),
        unreached_flow_section(unreached),
        not_counted_section(not_counted),
    )
}

// ---- Wiring it all together ------------------------------------------------

/// One crate's own findings: which slice each check-23/24 finding and each
/// check-25 finding belongs to.
struct CrateFindings {
    /// Check 23, 24 and 25 counts, keyed by the slice each belongs to.
    slice_counts: BTreeMap<String, SliceCounts>,
    /// Check 25's own finding lines, one per unreached cited flow node.
    unreached: Vec<String>,
    /// Ambiguous-join lines: cited items excluded from check 25, not any
    /// check's own count.
    not_counted: Vec<String>,
}

/// The read-only context every per-crate fold shares: the project, the
/// workspace root, every library member, the dumped specs, the flow set and
/// the reached set — bundled so a fold's own argument list grows only with
/// what one crate or one item adds, never with the whole pipeline's own
/// inputs (clippy's `too_many_arguments`, satisfied by restructuring rather
/// than an `#[allow]`).
#[derive(Traceable)]
struct RuntimeCtx<'a> {
    /// The project the whole pipeline runs against.
    project: &'a Project,
    /// The workspace root every workspace-relative path is resolved against.
    root: &'a Path,
    /// Every library member, for owning-crate attribution.
    members: &'a [shape_report::Crate],
    /// Every dumped claim, for a claim's own defining file.
    specs: &'a [SpecRecord],
    /// Every flow-classified shape's own rebased file and function.
    flows: &'a [(String, String)],
    /// The union of every known trace file's own span `(file, name)`.
    reached: &'a BTreeSet<(String, String)>,
}

/// Whether a finding's own claim is owned by `member` (its first `::`
/// segment matches this crate's module prefix).
#[implements(spec::AFindingIsOwnedByTheMemberItsClaimsOwningCrateNames)]
fn finding_owned_by(finding: &LineFinding, member: &shape_report::Crate, members: &[shape_report::Crate]) -> bool {
    claim_owning_crate(finding_claim(finding), members).is_some_and(|owner| owner.name == member.name)
}

/// One already-attributed check-23/24 finding, counted into its slice's own
/// [`SliceCounts`].
#[implements(spec::AnUnreachedOrWrongOutcomeFindingIncrementsItsOwnCount)]
fn count_one_finding(entry: &mut SliceCounts, finding: &LineFinding) {
    match finding {
        LineFinding::Unreached(_) => entry.c23 += 1,
        LineFinding::WrongOutcome(_) => entry.c24 += 1,
    }
}

/// Folds every check-23/24 finding belonging to `member` into slice counts,
/// every layout slice this crate holds seeded at zero first.
fn check_23_24_counts(ctx: &RuntimeCtx, member: &shape_report::Crate, findings: &[LineFinding]) -> BTreeMap<String, SliceCounts> {
    let mut slice_counts = zeroed_slice_counts(ctx.project, &member.root);
    let owned = findings.iter().filter(|finding| finding_owned_by(finding, member, ctx.members));
    for finding in owned {
        let claim = finding_claim(finding);
        let slice = claim_slice(ctx.project, ctx.root, &member.root, claim, ctx.specs).unwrap_or_else(|| "(no slice)".to_string());
        count_one_finding(slice_counts.entry(slice).or_default(), finding);
    }
    slice_counts
}

/// Folds every check-25 outcome belonging to `member` into its slice counts,
/// its unreached-flow-node lines, and its ambiguous-join lines.
#[implements(spec::AZeroFlowJoinLeavesTheCountsAndTheUnreachedListUnchanged, spec::AManyFlowJoinIsCarriedNotCountedLeavingTheCountsUnchanged)]
fn check_25_counts(
    ctx: &RuntimeCtx,
    member: &shape_report::Crate,
    cited: &BTreeSet<CitedItem>,
    slice_counts: &mut BTreeMap<String, SliceCounts>,
) -> (Vec<String>, Vec<String>) {
    let mut unreached = Vec::new();
    let mut not_counted = Vec::new();
    let owned =
        cited.iter().filter(|item| owning_crate_name(&item.file, ctx.root, ctx.members).as_deref() == Some(member.name.as_str()));
    for item in owned {
        match flow_join_for(item, ctx.flows) {
            FlowJoin::Zero => {}
            FlowJoin::One => count_one_flow_node(ctx, member, item, slice_counts, &mut unreached),
            FlowJoin::Many(count) => not_counted.push(ambiguous_line(item, count)),
        }
    }
    (unreached, not_counted)
}

/// Counts one uniquely-joined cited flow node's own check-25 finding, where
/// it has one, into its slice's count and the unreached-flow-node lines.
#[implements(spec::ACitedFlowNodeWithNoFindingLeavesTheCountsAndTheUnreachedListUnchanged, spec::ACitedFlowNodeWithAFindingRaisesC25AndIsCarriedUnreached)]
fn count_one_flow_node(
    ctx: &RuntimeCtx,
    member: &shape_report::Crate,
    item: &CitedItem,
    slice_counts: &mut BTreeMap<String, SliceCounts>,
    unreached: &mut Vec<String>,
) {
    let Some(line) = check25_finding(item, ctx.reached) else { return };
    let slice = flow_node_slice(ctx.project, &member.root, ctx.root, item);
    slice_counts.entry(slice).or_default().c25 += 1;
    unreached.push(line);
}

/// One crate's own findings: check 23/24 counted from the findings text,
/// check 25 from the cited/flow join — the whole join `report` runs, factored
/// out so `report` itself stays a plain composition.
fn crate_findings(ctx: &RuntimeCtx, member: &shape_report::Crate, findings: &[LineFinding], cited: &BTreeSet<CitedItem>) -> CrateFindings {
    let mut slice_counts = check_23_24_counts(ctx, member, findings);
    let (unreached, not_counted) = check_25_counts(ctx, member, cited, &mut slice_counts);
    CrateFindings { slice_counts, unreached, not_counted }
}

/// The library member whose root a workspace-relative `file` lies under, by
/// name.
#[implements(spec::TheOwningCrateNameIsTheOneMemberWhoseRootTheFileStartsWith)]
fn owning_crate_name(file: &str, root: &Path, members: &[shape_report::Crate]) -> Option<String> {
    let path = absolute(root, file);
    members.iter().find(|member| path.starts_with(&member.root)).map(|member| member.name.clone())
}

/// Runs the full `runtime` pipeline: resolve and clear the capture
/// directory, run the collecting suite, read every known persisted trace
/// file, refuse if any registered validator has none, join them against the
/// registry and the shape pass, print every finding and every ambiguous-join
/// line, and write each library member's own `runtime.md`. Answers `Ok(())`
/// once the run is complete: no deny/level knob, no never-rise rule (`spec`'s
/// module doc).
#[implements(spec::AMembersDocumentReflectsItsRealCollectingRunsFindings)]
pub(crate) fn report(project: &Project) -> Result<(), RuntimeError> {
    let config = config_of(project)?;
    let dir = capture_dir(project, &config)?;
    clear_capture_dir(&dir);
    let collected = run_collecting_suite(project, &dir)?;
    println!("runtime: collecting suite ran in {:.1}s, exit status {}", collected.elapsed_seconds, collected.status);
    let registry = crate::mutants::collect_registries(project)?;
    let registered = registered_validators(&registry.validations);
    let candidates = known_candidates(trace_candidates(&dir), &registered);
    let files = candidates.iter().map(|path| trace_file_of(path)).collect::<Result<Vec<TraceFile>, RuntimeError>>()?;
    let known = known_trace_files(files, &registered);
    refuse_if_incomplete(&missing_validators(&known, &registered))?;
    let reached = reached_set(&known);
    let findings: Vec<LineFinding> = known.iter().flat_map(|file| findings_of(&file.findings)).collect();
    let root = project.root()?;
    let members = shape_report::crates_of(project);
    let shape_config = shape_report::config_of(project)?;
    let cited = cited_items(&registry.impls);
    let flows = flow_set(project, &root, &shape_config.allow_macros);
    let ctx = RuntimeCtx { project, root: &root, members: &members, specs: &registry.specs, flows: &flows, reached: &reached };
    for member in &members {
        let outcome = crate_findings(&ctx, member, &findings, &cited);
        outcome.unreached.iter().for_each(|line| println!("{line}"));
        outcome.not_counted.iter().for_each(|line| println!("{line}"));
        write_document(&member.root, &document_text(&member.name, &outcome.slice_counts, outcome.unreached, outcome.not_counted))?;
    }
    Ok(())
}

/// Accepts only the empty argument list, refusing any other by its first
/// argument's name.
#[implements(spec::AnyArgumentIsRejectedByName)]
fn no_arguments(args: &[String]) -> Result<(), RuntimeError> {
    match args {
        [] => Ok(()),
        [flag, ..] => Err(format!("unknown argument `{flag}` for runtime; it takes none").into()),
    }
}

/// Refuses, naming [`CAPTURE_VARIABLE`], when this process's own environment
/// already carries it — the collecting run [`report`] spawns sets it on the
/// *child*, so a re-entrant `run` inside that child (were one somehow
/// invoked) is refused by construction rather than clearing and re-running
/// the whole suite recursively.
#[implements(spec::ProcessAlreadyCapturingIsRefusedNamingTheVariable)]
fn refuse_if_capturing(already_set: Option<String>) -> Result<(), RuntimeError> {
    match already_set {
        None => Ok(()),
        Some(_) => Err(format!("`{CAPTURE_VARIABLE}` is already set in this process's own environment").into()),
    }
}

/// Runs `runtime` for the project the current directory belongs to; any
/// argument is rejected by name, and a process already inside its own
/// collecting run is refused before anything else runs. Uncited: `run` is
/// never called by any test (the no-recursion rule, above), so a citation
/// here would be a permanent, unclosable check-25 self-finding — every
/// decision `run` itself makes is already claimed through the leaves it
/// calls (`no_arguments`, `refuse_if_capturing`).
pub fn run(args: &[String]) -> Result<(), String> {
    no_arguments(args)?;
    let already_capturing = std::env::var(CAPTURE_VARIABLE).ok();
    refuse_if_capturing(already_capturing)?;
    let project = Project::load()?;
    report(&project).map_err(String::from)
}

#[cfg(test)]
mod tests {
    use lid_rs::validates;
    use serde_json::json;

    use super::*;

    /// A per-process-unique scratch directory under `dir`'s own name — never
    /// a fixed path, since this workspace's `$TMPDIR` fixtures are shared by
    /// every worktree and a concurrent run elsewhere could otherwise collide
    /// with this one.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("lid-rs-runtime-tests").join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    // ---- The subcommand takes no argument, and never re-enters itself ---

    #[validates(spec::AnyArgumentIsRejectedByName)]
    #[test]
    fn any_argument_is_rejected_by_name() {
        assert!(no_arguments(&[]).is_ok());
        let err = String::from(no_arguments(&["--bogus".to_string()]).unwrap_err());
        assert!(err.contains("--bogus"), "{err}");
    }

    #[validates(spec::ProcessAlreadyCapturingIsRefusedNamingTheVariable)]
    #[test]
    fn process_already_capturing_is_refused_naming_the_variable() {
        assert!(refuse_if_capturing(None).is_ok());
        let err = String::from(refuse_if_capturing(Some("target/lid/traces".to_string())).unwrap_err());
        assert!(err.contains("LID_RS_CAPTURE"), "{err}");
    }

    // ---- Config -----------------------------------------------------------

    #[validates(spec::AnAbsentCaptureKeyDefaultsToTargetLidTraces)]
    #[test]
    fn an_absent_capture_key_defaults_to_target_lid_traces() {
        assert_eq!(capture_setting(None).unwrap(), PathBuf::from("target/lid/traces"));
    }

    #[validates(spec::ACaptureValueThatIsNotAStringIsRefusedNamingIt)]
    #[test]
    fn a_capture_value_that_is_not_a_string_is_refused_naming_it() {
        let err = String::from(capture_setting(Some(Foreign(&json!(4)))).unwrap_err());
        assert!(err.contains("runtime.capture"), "{err}");
        assert!(err.contains('4'), "{err}");
    }

    #[validates(spec::ASafeCapturePathIsNonEmptyRelativeAndPlainNamed)]
    #[test]
    fn a_safe_capture_path_is_non_empty_relative_and_plain_named() {
        assert!(safe_capture_path(Path::new("scratch/traces")));
        assert!(!safe_capture_path(Path::new("")));
        assert!(!safe_capture_path(Path::new("/scratch/traces")));
        assert!(!safe_capture_path(Path::new("../traces")));
        assert!(!safe_capture_path(Path::new("scratch/../../traces")));
    }

    #[validates(spec::ASafeCapturePathIsCarriedAsWritten)]
    #[test]
    fn a_safe_capture_path_is_carried_as_written() {
        assert_eq!(capture_setting(Some(Foreign(&json!("scratch/traces")))).unwrap(), PathBuf::from("scratch/traces"));
    }

    #[validates(spec::AnUnsafeCaptureValueIsRefusedNamingIt)]
    #[test]
    fn an_unsafe_capture_value_is_refused_naming_it() {
        let empty = String::from(capture_setting(Some(Foreign(&json!("")))).unwrap_err());
        assert!(empty.contains("runtime.capture"), "{empty}");
        let absolute = String::from(capture_setting(Some(Foreign(&json!("/etc/traces")))).unwrap_err());
        assert!(absolute.contains("/etc/traces"), "{absolute}");
        let walked = String::from(capture_setting(Some(Foreign(&json!("../outside")))).unwrap_err());
        assert!(walked.contains("../outside"), "{walked}");
    }

    #[validates(spec::TheCaptureDirectoryIsResolvedAgainstTheWorkspaceRoot)]
    #[test]
    fn the_capture_directory_is_resolved_against_the_workspace_root() {
        let project = crate::phase::fixture::workspace();
        let config = Config { capture: PathBuf::from("target/lid/traces") };
        let dir = capture_dir(&project, &config).unwrap();
        assert_eq!(dir, project.root().unwrap().join("target/lid/traces"));
    }

    // ---- Trace candidates ---------------------------------------------------

    #[validates(spec::AJsonFileDirectlyInsideADirectoryIsATraceCandidate)]
    #[test]
    fn a_json_file_directly_inside_a_directory_is_a_trace_candidate() {
        let dir = scratch("trace-candidates");
        std::fs::create_dir_all(dir.join("subdir")).unwrap();
        std::fs::write(dir.join("b.json"), "{}").unwrap();
        std::fs::write(dir.join("a.json"), "{}").unwrap();
        std::fs::write(dir.join("notes.txt"), "not a trace").unwrap();
        let mut paths = trace_candidates(&dir);
        paths.sort();
        assert_eq!(paths, vec![dir.join("a.json"), dir.join("b.json")]);
    }

    #[validates(spec::AMissingCaptureDirectoryAnswersNoTraceCandidates)]
    #[test]
    fn a_missing_capture_directory_answers_no_trace_candidates() {
        let dir = scratch("does-not-exist");
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(trace_candidates(&dir), Vec::<PathBuf>::new());
    }

    #[validates(spec::OnlyJsonFilesDirectlyInTheCaptureDirectoryAreRemoved)]
    #[test]
    fn only_json_files_directly_in_the_capture_directory_are_removed() {
        let dir = scratch("clear-me");
        std::fs::create_dir_all(dir.join("subdir")).unwrap();
        std::fs::write(dir.join("subdir/nested.json"), "{}").unwrap();
        std::fs::write(dir.join("stale.json"), "{}").unwrap();
        std::fs::write(dir.join("keep.txt"), "not a trace").unwrap();
        clear_capture_dir(&dir);
        assert!(!dir.join("stale.json").exists());
        assert!(dir.join("keep.txt").exists(), "a non-json file is never removed");
        assert!(dir.join("subdir").exists(), "a subdirectory is never removed");
        assert!(dir.join("subdir/nested.json").exists(), "clearing is not recursive");
    }

    #[validates(spec::TheCollectingSuiteRunsCargoTestLibWorkspaceNoFailFastLocked)]
    #[test]
    fn the_collecting_suite_runs_cargo_test_lib_workspace_no_fail_fast_locked() {
        assert_eq!(
            collecting_suite_args(),
            vec!["test".to_string(), "--lib".to_string(), "--workspace".to_string(), "--no-fail-fast".to_string(), "--locked".to_string()]
        );
    }

    #[validates(spec::MinInputsIsSetWhenConfiguredAndRemovedOtherwise)]
    #[test]
    fn min_inputs_is_set_when_configured_and_removed_otherwise() {
        assert_eq!(min_inputs_env_action(Some("1".to_string())), MinInputsEnv::Set("1".to_string()));
        assert_eq!(min_inputs_env_action(None), MinInputsEnv::Remove);
    }

    // ---- Trace files --------------------------------------------------------

    #[validates(spec::ATraceFileParsesItsValidatorAndFindings)]
    #[test]
    fn a_trace_file_parses_its_validator_and_findings() {
        let dir = scratch("parse-ok");
        let path = dir.join("one.json");
        std::fs::write(
            &path,
            r#"{"validator": "app::tests::one", "claims": ["app::spec::Thing"], "findings": "unreached: app::spec::Thing", "spans": []}"#,
        )
        .unwrap();
        let parsed = trace_file_of(&path).unwrap();
        assert_eq!(parsed.validator, "app::tests::one");
        assert_eq!(parsed.findings, "unreached: app::spec::Thing");
        assert_eq!(parsed.spans, Vec::new());
    }

    #[validates(spec::ATraceFilesSpansParseTheirFileAndName)]
    #[test]
    fn a_trace_files_spans_parse_their_file_and_name() {
        let value = json!({"index": 0, "parent": null, "name": "greet", "file": "app/src/lib.rs", "line": 3, "claims": [], "outcome": "()", "fields": ""});
        assert_eq!(span_of(Foreign(&value)).unwrap(), Span { file: "app/src/lib.rs".to_string(), name: "greet".to_string() });
    }

    #[validates(spec::AnUnreadableOrMalformedTraceFileIsRefusedNamingThePath)]
    #[test]
    fn an_unreadable_or_malformed_trace_file_is_refused_naming_the_path() {
        let dir = scratch("parse-bad");
        let path = dir.join("bad.json");
        std::fs::write(&path, "not json").unwrap();
        let err = String::from(trace_file_of(&path).unwrap_err());
        assert!(err.contains(path.to_str().unwrap()), "{err}");
        // A path that was never created at all — the read-failure arm, not
        // the parse-failure arm — must name it too.
        let missing = dir.join("missing.json");
        let err = String::from(trace_file_of(&missing).unwrap_err());
        assert!(err.contains(missing.to_str().unwrap()), "{err}");
    }

    // ---- Completeness -------------------------------------------------------

    fn trace(validator: &str) -> TraceFile {
        TraceFile { validator: validator.to_string(), findings: String::new(), spans: Vec::new() }
    }

    #[validates(spec::ARegisteredValidatorIsOneNamedByAValidationsEdge)]
    #[test]
    fn a_registered_validator_is_one_named_by_a_validations_edge() {
        let validations = vec![EdgeRecord { spec: "a::Thing".to_string(), item: "a::tests::one".to_string(), file: "a/src/lib.rs".to_string() }];
        let registered = registered_validators(&validations);
        assert_eq!(registered, ["a::tests::one".to_string()].into_iter().collect());
    }

    #[validates(spec::AStaleOrFixtureTraceFileIsDroppedSilently)]
    #[test]
    fn a_stale_or_fixture_trace_file_is_dropped_silently() {
        let registered: BTreeSet<String> = ["a::tests::one".to_string()].into_iter().collect();
        let files = vec![trace("a::tests::one"), trace("a::tests::stale")];
        let known = known_trace_files(files, &registered);
        assert_eq!(known, vec![trace("a::tests::one")]);
    }

    #[validates(spec::AFileNamedForNoRegisteredValidatorIsExcludedBeforeParsing)]
    #[test]
    fn a_file_named_for_no_registered_validator_is_excluded_before_parsing() {
        let registered: BTreeSet<String> = ["a::tests::one".to_string()].into_iter().collect();
        let paths = vec![PathBuf::from("/dir/a::tests::one.json"), PathBuf::from("/dir/stale.json")];
        assert_eq!(known_candidates(paths, &registered), vec![PathBuf::from("/dir/a::tests::one.json")]);
    }

    #[validates(spec::TheMissingValidatorsAreTheRegisteredOnesNoKnownFileNames)]
    #[test]
    fn the_missing_validators_are_the_registered_ones_no_known_file_names() {
        let registered: BTreeSet<String> = ["a::tests::one".to_string(), "a::tests::two".to_string()].into_iter().collect();
        let known = vec![trace("a::tests::one")];
        assert_eq!(missing_validators(&known, &registered), ["a::tests::two".to_string()].into_iter().collect());
    }

    #[validates(spec::TheCanarySentinelIsNeverCountedMissing)]
    #[test]
    fn the_canary_sentinel_is_never_counted_missing() {
        let registered: BTreeSet<String> = [CANARY_SENTINEL.to_string(), "a::tests::two".to_string()].into_iter().collect();
        let known = Vec::new();
        assert_eq!(missing_validators(&known, &registered), ["a::tests::two".to_string()].into_iter().collect());
    }

    #[validates(spec::AMissingTraceFileForARegisteredValidatorRefusesTheRunNamingIt)]
    #[test]
    fn a_missing_trace_file_for_a_registered_validator_refuses_the_run_naming_it() {
        assert!(refuse_if_incomplete(&BTreeSet::new()).is_ok());
        let missing: BTreeSet<String> = ["a::tests::two".to_string(), "a::tests::three".to_string()].into_iter().collect();
        let err = String::from(refuse_if_incomplete(&missing).unwrap_err());
        assert!(err.contains("a::tests::two"), "{err}");
        assert!(err.contains("a::tests::three"), "{err}");
    }

    #[validates(spec::TheReachedSetIsTheUnionOfEverySpansFileAndName)]
    #[test]
    fn the_reached_set_is_the_union_of_every_spans_file_and_name() {
        let files = vec![
            TraceFile { validator: "a".to_string(), findings: String::new(), spans: vec![Span { file: "x.rs".to_string(), name: "f".to_string() }] },
            TraceFile { validator: "b".to_string(), findings: String::new(), spans: vec![Span { file: "y.rs".to_string(), name: "g".to_string() }] },
        ];
        let reached = reached_set(&files);
        assert!(reached.contains(&("x.rs".to_string(), "f".to_string())));
        assert!(reached.contains(&("y.rs".to_string(), "g".to_string())));
        assert_eq!(reached.len(), 2);
    }

    // ---- Findings -----------------------------------------------------------

    #[validates(spec::ALineBeginningUnreachedNamesACheck23Finding)]
    #[test]
    fn a_line_beginning_unreached_names_a_check23_finding() {
        assert_eq!(line_finding("unreached: app::spec::Thing"), Some(LineFinding::Unreached("app::spec::Thing".to_string())));
    }

    #[validates(spec::ALineBeginningWrongOutcomeNamesACheck24Finding)]
    #[test]
    fn a_line_beginning_wrong_outcome_names_a_check24_finding() {
        assert_eq!(line_finding("wrong outcome: app::spec::Thing"), Some(LineFinding::WrongOutcome("app::spec::Thing".to_string())));
    }

    #[validates(spec::ANeitherPrefixedLineIsNotAFinding)]
    #[test]
    fn a_neither_prefixed_line_is_not_a_finding() {
        // A real rendered-tree line, and the empty line.
        assert_eq!(line_finding("├─ app::tests::one"), None);
        assert_eq!(line_finding(""), None);
        // A near-miss of each literal prefix, changing the prefix only —
        // proves the match is the literal text, not a loose contains.
        assert_eq!(line_finding("unreached : app::spec::Thing"), None);
        assert_eq!(line_finding("Wrong outcome: app::spec::Thing"), None);
    }

    #[validates(spec::EveryNamedLineOfAFindingsTextIsCarriedInOrder)]
    #[test]
    fn every_named_line_of_a_findings_text_is_carried_in_order() {
        let text = "unreached: a::One\n├─ a::tests::one\nwrong outcome: a::Two\n\n";
        assert_eq!(
            findings_of(text),
            vec![LineFinding::Unreached("a::One".to_string()), LineFinding::WrongOutcome("a::Two".to_string())]
        );
        assert_eq!(findings_of(""), Vec::new());
        // The same two lines, opposite order: the output keeps the text's
        // own order, never sorted by kind.
        let reordered = "wrong outcome: a::Two\nunreached: a::One\n";
        assert_eq!(
            findings_of(reordered),
            vec![LineFinding::WrongOutcome("a::Two".to_string()), LineFinding::Unreached("a::One".to_string())]
        );
    }

    // ---- Attribution --------------------------------------------------------

    #[validates(spec::PackageHyphensBecomeUnderscores)]
    #[test]
    fn package_hyphens_become_underscores() {
        assert_eq!(crate_module_prefix("cargo-lid-rs"), "cargo_lid_rs");
    }

    #[validates(spec::TheLastSegmentOfAPathIsAfterItsFinalDoubleColon)]
    #[test]
    fn the_last_segment_of_a_path_is_after_its_final_double_colon() {
        assert_eq!(last_segment("cargo_lid_rs::runtime::report"), "report");
    }

    #[validates(spec::AClaimsOwningCrateIsItsNamesFirstSegment)]
    #[test]
    fn a_claims_owning_crate_is_its_names_first_segment() {
        let members = vec![
            shape_report::Crate { name: "cargo-lid-rs".to_string(), root: PathBuf::from("/ws/cargo-lid-rs") },
            shape_report::Crate { name: "lid-rs".to_string(), root: PathBuf::from("/ws/lid-rs") },
        ];
        let owner = claim_owning_crate("cargo_lid_rs::runtime::spec::SomeClaim", &members).unwrap();
        assert_eq!(owner.name, "cargo-lid-rs");
    }

    #[validates(spec::TheOwningCrateNameIsTheOneMemberWhoseRootTheFileStartsWith)]
    #[test]
    fn the_owning_crate_name_is_the_one_member_whose_root_the_file_starts_with() {
        let members = vec![shape_report::Crate { name: "app".to_string(), root: PathBuf::from("/ws/app") }];
        assert_eq!(owning_crate_name("app/src/probe.rs", Path::new("/ws"), &members), Some("app".to_string()));
        assert_eq!(owning_crate_name("elsewhere/src/lib.rs", Path::new("/ws"), &members), None);
    }

    #[validates(spec::AFindingIsOwnedByTheMemberItsClaimsOwningCrateNames)]
    #[test]
    fn a_finding_is_owned_by_the_member_its_claims_owning_crate_names() {
        let members = vec![
            shape_report::Crate { name: "cargo-lid-rs".to_string(), root: PathBuf::from("/ws/cargo-lid-rs") },
            shape_report::Crate { name: "lid-rs".to_string(), root: PathBuf::from("/ws/lid-rs") },
        ];
        let finding = LineFinding::Unreached("cargo_lid_rs::runtime::spec::SomeClaim".to_string());
        assert!(finding_owned_by(&finding, &members[0], &members));
        assert!(!finding_owned_by(&finding, &members[1], &members));
    }

    #[validates(spec::AClaimIsAttributedToTheSliceOwningItsDefiningFile)]
    #[test]
    fn a_claim_is_attributed_to_the_slice_owning_its_defining_file() {
        let project = crate::phase::fixture::workspace();
        let root = project.root().unwrap();
        let crate_root = root.join("cargo-lid-rs");

        // Unowned: the claim's own defining file does not exist.
        let unowned = vec![SpecRecord { name: "app::spec::Thing".to_string(), file: "does/not/exist.rs".to_string() }];
        assert_eq!(claim_slice(&project, &root, &crate_root, "app::spec::Thing", &unowned), None);

        // Owned: a real claim of this very slice, defined in this very file.
        let owned = vec![SpecRecord {
            name: "cargo_lid_rs::runtime::spec::AnyArgumentIsRejectedByName".to_string(),
            file: "cargo-lid-rs/src/runtime/spec.rs".to_string(),
        }];
        assert_eq!(
            claim_slice(&project, &root, &crate_root, "cargo_lid_rs::runtime::spec::AnyArgumentIsRejectedByName", &owned),
            Some("runtime".to_string())
        );
    }

    // ---- The cited/flow join -------------------------------------------------

    #[validates(spec::ACitedSetHasOneEntryPerFileAndItemHoweverManyClaimsItImplements)]
    #[test]
    fn a_cited_set_has_one_entry_per_file_and_item_however_many_claims_it_implements() {
        // Two claims implemented by the same function: one entry.
        let impls = vec![
            EdgeRecord { spec: "a::One".to_string(), item: "a::f".to_string(), file: "a/src/lib.rs".to_string() },
            EdgeRecord { spec: "a::Two".to_string(), item: "a::f".to_string(), file: "a/src/lib.rs".to_string() },
        ];
        assert_eq!(cited_items(&impls).len(), 1);

        // Two genuinely distinct functions: two entries — the dedup does not
        // over-collapse.
        let distinct = vec![
            EdgeRecord { spec: "a::One".to_string(), item: "a::f".to_string(), file: "a/src/lib.rs".to_string() },
            EdgeRecord { spec: "a::One".to_string(), item: "a::g".to_string(), file: "a/src/lib.rs".to_string() },
        ];
        assert_eq!(cited_items(&distinct).len(), 2);
    }

    #[validates(spec::TheFlowSetIsEveryFlowShapesRebasedFileAndFunction)]
    #[test]
    fn the_flow_set_is_every_flow_shapes_rebased_file_and_function() {
        let shape = lid_rs_shape::Shape {
            file: PathBuf::from("/ws/a/src/lib.rs"),
            function: "f".to_string(),
            public: true,
            flow: true,
            first_failed: None,
            dispatch_arity: 0,
            marked_leaf: false,
            marked_flow: false,
        };
        assert_eq!(flow_node_of(&shape, Path::new("/ws")), ("a/src/lib.rs".to_string(), "f".to_string()));
        let project = crate::phase::fixture::workspace();
        let root = project.root().unwrap();
        let allow_macros = ["todo".to_string(), "unimplemented".to_string()];
        let flows = flow_set(&project, &root, &allow_macros);
        assert!(!flows.is_empty(), "the real workspace has at least one flow-classified shape");
        assert!(flows.iter().all(|(file, _)| !file.starts_with('/')), "every entry is rebased, workspace-relative: {flows:?}");
        // A known real flow shape's own tuple value, not just non-emptiness:
        // `flow_join_for` is itself a pure one-`match` dispatch to leaf
        // calls, F1–F6's own shape.
        assert!(
            flows.contains(&("cargo-lid-rs/src/runtime/mod.rs".to_string(), "flow_join_for".to_string())),
            "{flows:?}"
        );
    }

    #[validates(spec::AnEdgeMatchingNoFlowShapeIsNotAFlowNode)]
    #[test]
    fn an_edge_matching_no_flow_shape_is_not_a_flow_node() {
        let item = CitedItem { file: "a/src/lib.rs".to_string(), item: "a::f".to_string() };
        assert_eq!(flow_join_for(&item, &[]), FlowJoin::Zero);

        // A same-file, different-name entry: still Zero — proves the join
        // checks the function name too, not the file alone.
        let same_file_other_name = vec![("a/src/lib.rs".to_string(), "g".to_string())];
        assert_eq!(flow_join_for(&item, &same_file_other_name), FlowJoin::Zero);
    }

    #[validates(spec::AnEdgeMatchingExactlyOneFlowShapeIsTheFlowNodeToCheck)]
    #[test]
    fn an_edge_matching_exactly_one_flow_shape_is_the_flow_node_to_check() {
        let item = CitedItem { file: "a/src/lib.rs".to_string(), item: "a::f".to_string() };
        let flows = vec![("a/src/lib.rs".to_string(), "f".to_string())];
        assert_eq!(flow_join_for(&item, &flows), FlowJoin::One);
    }

    #[validates(spec::AnEdgeMatchingSeveralFlowShapesIsReportedAmbiguousNotChecked)]
    #[test]
    fn an_edge_matching_several_flow_shapes_is_reported_ambiguous_not_checked() {
        let item = CitedItem { file: "a/src/lib.rs".to_string(), item: "a::f".to_string() };
        let flows = vec![("a/src/lib.rs".to_string(), "f".to_string()), ("a/src/lib.rs".to_string(), "f".to_string())];
        assert_eq!(flow_join_for(&item, &flows), FlowJoin::Many(2));
        assert_eq!(ambiguous_line(&item, 2), "a::f: matches 2 flow shapes, ambiguous");
    }

    #[validates(spec::ACitedFlowNodeInTheReachedSetIsNoFinding)]
    #[test]
    fn a_cited_flow_node_in_the_reached_set_is_no_finding() {
        let item = CitedItem { file: "a/src/lib.rs".to_string(), item: "a::f".to_string() };
        let reached: BTreeSet<(String, String)> = [("a/src/lib.rs".to_string(), "f".to_string())].into_iter().collect();
        assert_eq!(check25_finding(&item, &reached), None);
    }

    #[validates(spec::ACitedFlowNodeNotInTheReachedSetIsAFinding)]
    #[test]
    fn a_cited_flow_node_not_in_the_reached_set_is_a_finding() {
        let item = CitedItem { file: "a/src/lib.rs".to_string(), item: "a::f".to_string() };
        // A non-empty reached set, differing in one element from a match —
        // a real equality check, not merely "the set is non-empty."
        let reached: BTreeSet<(String, String)> = [("a/src/lib.rs".to_string(), "g".to_string())].into_iter().collect();
        assert_eq!(check25_finding(&item, &reached), Some("a::f: unreached flow node".to_string()));
    }

    #[validates(spec::AFlowNodeIsAttributedToTheSliceOwningItsFile)]
    #[test]
    fn a_flow_node_is_attributed_to_the_slice_owning_its_file() {
        let project = crate::phase::fixture::workspace();
        let root = project.root().unwrap();
        let crate_root = root.join("cargo-lid-rs");

        let unowned = CitedItem { file: "does/not/exist.rs".to_string(), item: "app::f".to_string() };
        assert_eq!(flow_node_slice(&project, &crate_root, &root, &unowned), "(no slice)");

        // Owned: a real cited flow node of this very slice.
        let owned = CitedItem { file: "cargo-lid-rs/src/runtime/mod.rs".to_string(), item: "cargo_lid_rs::runtime::flow_join_for".to_string() };
        assert_eq!(flow_node_slice(&project, &crate_root, &root, &owned), "runtime");
    }

    /// A minimal [`RuntimeCtx`] over the real workspace, for the
    /// `check_25_counts`/`count_one_flow_node` validators below — they call
    /// `flow_node_slice` internally, which needs a real project and root.
    fn probe_ctx<'a>(project: &'a Project, root: &'a Path, members: &'a [shape_report::Crate], flows: &'a [(String, String)], reached: &'a BTreeSet<(String, String)>) -> RuntimeCtx<'a> {
        RuntimeCtx { project, root, members, specs: &[], flows, reached }
    }

    #[validates(spec::AZeroFlowJoinLeavesTheCountsAndTheUnreachedListUnchanged)]
    #[test]
    fn a_zero_flow_join_leaves_the_counts_and_the_unreached_list_unchanged() {
        let project = crate::phase::fixture::workspace();
        let root = project.root().unwrap();
        let member = shape_report::Crate { name: "app".to_string(), root: root.join("does/not/exist") };
        let members = vec![member.clone()];
        let cited: BTreeSet<CitedItem> = [CitedItem { file: "does/not/exist/f.rs".to_string(), item: "app::f".to_string() }].into_iter().collect();
        let flows = vec![]; // no flow shape at all: FlowJoin::Zero
        let reached = BTreeSet::new();
        let ctx = probe_ctx(&project, &root, &members, &flows, &reached);
        let mut slice_counts = BTreeMap::new();
        let (unreached, not_counted) = check_25_counts(&ctx, &member, &cited, &mut slice_counts);
        assert_eq!(unreached, Vec::<String>::new());
        assert_eq!(not_counted, Vec::<String>::new());
        assert!(slice_counts.is_empty());
    }

    #[validates(spec::AManyFlowJoinIsCarriedNotCountedLeavingTheCountsUnchanged)]
    #[test]
    fn a_many_flow_join_is_carried_not_counted_leaving_the_counts_unchanged() {
        let project = crate::phase::fixture::workspace();
        let root = project.root().unwrap();
        let member = shape_report::Crate { name: "app".to_string(), root: root.join("does/not/exist") };
        let members = vec![member.clone()];
        let cited: BTreeSet<CitedItem> = [CitedItem { file: "does/not/exist/f.rs".to_string(), item: "app::f".to_string() }].into_iter().collect();
        // Two flow shapes at the same (file, function): FlowJoin::Many(2).
        let flows = vec![("does/not/exist/f.rs".to_string(), "f".to_string()), ("does/not/exist/f.rs".to_string(), "f".to_string())];
        let reached = BTreeSet::new();
        let ctx = probe_ctx(&project, &root, &members, &flows, &reached);
        let mut slice_counts = BTreeMap::new();
        let (unreached, not_counted) = check_25_counts(&ctx, &member, &cited, &mut slice_counts);
        assert_eq!(unreached, Vec::<String>::new());
        assert_eq!(not_counted, vec!["app::f: matches 2 flow shapes, ambiguous".to_string()]);
        assert!(slice_counts.is_empty());
    }

    #[validates(spec::ACitedFlowNodeWithNoFindingLeavesTheCountsAndTheUnreachedListUnchanged)]
    #[test]
    fn a_cited_flow_node_with_no_finding_leaves_the_counts_and_the_unreached_list_unchanged() {
        let project = crate::phase::fixture::workspace();
        let root = project.root().unwrap();
        let member = shape_report::Crate { name: "app".to_string(), root: PathBuf::from("does/not/exist") };
        let members = vec![member.clone()];
        let item = CitedItem { file: "does/not/exist/f.rs".to_string(), item: "app::f".to_string() };
        // Reached: check25_finding answers None.
        let reached: BTreeSet<(String, String)> = [("does/not/exist/f.rs".to_string(), "f".to_string())].into_iter().collect();
        let ctx = probe_ctx(&project, &root, &members, &[], &reached);
        let mut slice_counts = BTreeMap::new();
        let mut unreached = Vec::new();
        count_one_flow_node(&ctx, &member, &item, &mut slice_counts, &mut unreached);
        assert_eq!(unreached, Vec::<String>::new());
        assert!(slice_counts.is_empty());
    }

    #[validates(spec::ACitedFlowNodeWithAFindingRaisesC25AndIsCarriedUnreached)]
    #[test]
    fn a_cited_flow_node_with_a_finding_raises_c25_and_is_carried_unreached() {
        let project = crate::phase::fixture::workspace();
        let root = project.root().unwrap();
        let member = shape_report::Crate { name: "app".to_string(), root: PathBuf::from("does/not/exist") };
        let members = vec![member.clone()];
        let item = CitedItem { file: "does/not/exist/f.rs".to_string(), item: "app::f".to_string() };
        // Not reached: check25_finding answers Some.
        let reached = BTreeSet::new();
        let ctx = probe_ctx(&project, &root, &members, &[], &reached);
        let mut slice_counts = BTreeMap::new();
        slice_counts.insert("(no slice)".to_string(), SliceCounts { c23: 0, c24: 0, c25: 3 });
        let mut unreached = Vec::new();
        count_one_flow_node(&ctx, &member, &item, &mut slice_counts, &mut unreached);
        assert_eq!(unreached, vec!["app::f: unreached flow node".to_string()]);
        assert_eq!(slice_counts.get("(no slice)").copied().unwrap().c25, 4);
    }

    // ---- The document ---------------------------------------------------------

    #[validates(spec::TheDocumentIsDocsIntentRuntimeMdUnderTheCrateRoot)]
    #[test]
    fn the_document_is_docs_intent_runtime_md_under_the_crate_root() {
        assert_eq!(document_path(Path::new("/ws/app")), PathBuf::from("/ws/app/docs/intent/runtime.md"));
    }

    #[validates(spec::WritingTheRuntimeDocumentCreatesItsDirectoryOnDemand)]
    #[test]
    fn writing_the_runtime_document_creates_its_directory_on_demand() {
        let dir = scratch("write-ok");
        write_document(&dir, "hello\n").unwrap();
        assert_eq!(std::fs::read_to_string(document_path(&dir)).unwrap(), "hello\n");
    }

    #[validates(spec::AFailedRuntimeWriteIsRefusedNamingThePath)]
    #[test]
    fn a_failed_runtime_write_is_refused_naming_the_path() {
        let dir = scratch("write-bad-file");
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::write(&dir, "i am a file, not a directory").unwrap();
        let err = String::from(write_document(&dir, "text").unwrap_err());
        assert!(err.contains(document_path(&dir).to_str().unwrap()), "{err}");
    }

    #[validates(spec::EveryLayoutSliceBeginsItsCrateAtZero)]
    #[test]
    fn every_layout_slice_begins_its_crate_at_zero() {
        let project = crate::phase::fixture::workspace();
        let root = project.root().unwrap();
        let crate_root = root.join("cargo-lid-rs");
        let counts = zeroed_slice_counts(&project, &crate_root);
        // This slice's own real name is present, zero-seeded — not absent,
        // and not pre-populated with any finding.
        assert_eq!(counts.get("runtime").copied(), Some(SliceCounts::default()));
        // A sibling real slice is present too: every slice, not just one.
        assert_eq!(counts.get("conformance").copied(), Some(SliceCounts::default()));
        assert!(counts.len() > 1, "{counts:?}");
    }

    #[validates(spec::AnUnreachedOrWrongOutcomeFindingIncrementsItsOwnCount)]
    #[test]
    fn an_unreached_or_wrong_outcome_finding_increments_its_own_count() {
        let project = crate::phase::fixture::workspace();
        let root = project.root().unwrap();
        let crate_root = root.join("lid-rs");
        let member = shape_report::Crate { name: "lid-rs".to_string(), root: crate_root };
        let members = vec![member.clone()];
        let specs = vec![
            SpecRecord { name: "lid_rs::spec::Thing".to_string(), file: "does/not/exist.rs".to_string() },
            SpecRecord { name: "lid_rs::spec::OtherThing".to_string(), file: "also/does/not/exist.rs".to_string() },
        ];
        let findings = vec![
            LineFinding::Unreached("lid_rs::spec::Thing".to_string()),
            LineFinding::WrongOutcome("lid_rs::spec::Thing".to_string()),
            LineFinding::Unreached("lid_rs::spec::OtherThing".to_string()),
        ];
        let flows = vec![];
        let reached = BTreeSet::new();
        let ctx = RuntimeCtx { project: &project, root: &root, members: &members, specs: &specs, flows: &flows, reached: &reached };
        let slice_counts = check_23_24_counts(&ctx, &member, &findings);
        assert!(slice_counts.len() > 1, "every layout slice of lid-rs is present, zero-seeded: {}", slice_counts.len());
        assert_eq!(slice_counts.get("(no slice)").copied().unwrap_or_default(), SliceCounts { c23: 2, c24: 1, c25: 0 });
    }

    #[validates(spec::TheNoSliceRowAppearsExactlyWhenTheUnattributedFoldIsNonzero)]
    #[test]
    fn the_no_slice_row_appears_exactly_when_the_unattributed_fold_is_nonzero() {
        // Absent entirely: empty.
        let mut counts = BTreeMap::new();
        assert_eq!(no_slice_counts_row(&counts), String::new());
        // Present, but all zero: still empty — it is the counts, not the
        // key's own presence, that decides.
        counts.insert("(no slice)".to_string(), SliceCounts::default());
        assert_eq!(no_slice_counts_row(&counts), String::new());
        // Present and non-zero: the row.
        counts.insert("(no slice)".to_string(), SliceCounts { c23: 1, c24: 0, c25: 0 });
        assert_eq!(no_slice_counts_row(&counts), "| (no slice) | 1 | 0 | 0 |\n");
        // A c24-only case and a c25-only case, each struct-updated from the
        // all-zero entry: the row appears on any one nonzero field, not c23
        // alone.
        counts.insert("(no slice)".to_string(), SliceCounts { c24: 1, ..SliceCounts::default() });
        assert_eq!(no_slice_counts_row(&counts), "| (no slice) | 0 | 1 | 0 |\n");
        counts.insert("(no slice)".to_string(), SliceCounts { c25: 1, ..SliceCounts::default() });
        assert_eq!(no_slice_counts_row(&counts), "| (no slice) | 0 | 0 | 1 |\n");
    }

    #[validates(spec::TheUnreachedListIsSortedLexically)]
    #[test]
    fn the_unreached_list_is_sorted_lexically() {
        assert_eq!(unreached_flow_section(vec![]), String::new());
        assert_eq!(unreached_flow_section(vec!["b".to_string(), "a".to_string()]), "\n- a\n- b\n".to_string());
    }

    #[validates(spec::TheNotCountedSectionAppearsExactlyWhenAmbiguousJoinsExist)]
    #[test]
    fn the_not_counted_section_appears_exactly_when_ambiguous_joins_exist() {
        assert_eq!(not_counted_section(vec![]), String::new());
        assert_eq!(not_counted_section(vec!["b".to_string(), "a".to_string()]), "\n## Not counted\n\n- a\n- b\n".to_string());
    }

    // ---- The end-to-end run ---------------------------------------------------

    #[validates(spec::AMembersDocumentReflectsItsRealCollectingRunsFindings)]
    #[test]
    fn a_members_document_reflects_its_real_collecting_runs_findings() {
        let (dir, project) = probed_fixture(&format!("runtime-report-{}", std::process::id()));
        report(&project).unwrap();
        let doc = std::fs::read_to_string(dir.join("docs/intent/runtime.md")).unwrap();
        assert!(doc.starts_with("# Runtime findings — app\n"), "{doc}");
        assert!(doc.contains("cargo lid-rs runtime"), "{doc}");

        // Exactly one check-25 finding, naming the probe's own unreached flow
        // node — its reached sibling, exercised by the probe's own
        // validator, names none.
        let unreached_lines: Vec<&str> = doc.lines().filter(|line| line.contains("unreached flow node")).collect();
        assert_eq!(unreached_lines, vec!["- app::probe::unreached_probe: unreached flow node"], "{doc}");
        assert!(!doc.contains("app::probe::reached_probe"), "the reached probe must name no finding: {doc}");

        // No check-23 or check-24 finding anywhere: the probe's own claim has
        // exactly one validator, and it passes.
        let (c23, c24, c25) = summed_counts(&doc);
        assert_eq!((c23, c24, c25), (0, 0, 1), "{doc}");
    }

    /// The counts table's own three columns, summed over every row —
    /// sidesteps asserting which one slice the probe's own crate-root file
    /// is attributed to, which [`AClaimIsAttributedToTheSliceOwningItsDefiningFile`]
    /// already covers on its own.
    ///
    /// [`AClaimIsAttributedToTheSliceOwningItsDefiningFile`]: spec::AClaimIsAttributedToTheSliceOwningItsDefiningFile
    fn summed_counts(doc: &str) -> (u32, u32, u32) {
        let mut totals = (0, 0, 0);
        for line in doc.lines().filter(|line| line.starts_with("| ") && !line.starts_with("| Slice") && !line.starts_with("| ---")) {
            let cells: Vec<&str> = line.split('|').map(str::trim).filter(|cell| !cell.is_empty()).collect();
            let [_, c23, c24, c25] = cells.as_slice() else { continue };
            totals.0 += c23.parse::<u32>().unwrap_or(0);
            totals.1 += c24.parse::<u32>().unwrap_or(0);
            totals.2 += c25.parse::<u32>().unwrap_or(0);
        }
        totals
    }

    /// [`phase::fixture::copy`]'s own fixture, given one extra module: one
    /// claim, two implementers of it — [`reached_probe`] and
    /// [`unreached_probe`], structurally identical flow shapes (F1–F6:
    /// a single no-argument tail call, no literal, no decision, no closure,
    /// no macro) — and one validator, calling [`reached_probe`] alone. The
    /// real collecting run below therefore has exactly one reached and one
    /// unreached cited flow node to join against; [`reached_probe`]'s own
    /// span is real, opened by the real `#[implements]` expansion and
    /// persisted by the real `#[validates]` expansion when the fixture's own
    /// test suite runs — the "real persisted trace file" this test reads
    /// back is not a fixture literal (unlike [`trace_file_of`]'s own unit
    /// tests, above), but the genuine artifact of a real, nested `cargo
    /// test` run.
    fn probed_fixture(name: &str) -> (PathBuf, Project) {
        const PROBE: &str = "\
//! Probe slice for the runtime E2E test: one claim, two implementers, one
//! validator — see `cargo-lid-rs/src/runtime/lld.md`, Validation.

use lid_rs::implements;

mod spec {
    use lid_rs::Spec;

    /// When [`reached_probe`](fn@crate::probe::reached_probe) or
    /// [`unreached_probe`](fn@crate::probe::unreached_probe) runs, it shall
    /// carry its own name.
    #[derive(Spec)]
    pub struct AProbeFlowFunctionCarriesItsOwnName;
}

/// Exercised by its own validator, below: the runtime E2E test's one
/// REACHED cited flow node. A no-argument tail call to a leaf — F5 forbids
/// a literal argument here, which would misclassify this as a leaf too.
#[implements(spec::AProbeFlowFunctionCarriesItsOwnName)]
pub fn reached_probe() -> String {
    reached_leaf()
}

/// Never called by any test: the runtime E2E test's one UNREACHED cited
/// flow node. Same shape as `reached_probe`, above.
#[implements(spec::AProbeFlowFunctionCarriesItsOwnName)]
pub fn unreached_probe() -> String {
    unreached_leaf()
}

fn reached_leaf() -> String {
    \"reached_probe\".to_string()
}

fn unreached_leaf() -> String {
    \"unreached_probe\".to_string()
}

#[cfg(test)]
mod tests {
    use lid_rs::validates;

    use super::*;

    #[validates(spec::AProbeFlowFunctionCarriesItsOwnName)]
    #[test]
    fn a_probe_flow_function_carries_its_own_name() {
        assert_eq!(reached_probe(), \"reached_probe\");
    }
}
";
        let (dir, _) = crate::phase::fixture::copy(name);
        std::fs::write(dir.join("src/probe.rs"), PROBE).expect("probe module");
        let lib = std::fs::read_to_string(dir.join("src/lib.rs")).expect("lib.rs");
        std::fs::write(dir.join("src/lib.rs"), format!("{lib}\npub mod probe;\n")).expect("wire probe");
        crate::phase::fixture::git(&dir, &["add", "-A"]);
        crate::phase::fixture::git(&dir, &["commit", "-q", "-m", "test: probe module for the runtime E2E fixture"]);
        let project = Project::load_graph_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        (dir, project)
    }
}
