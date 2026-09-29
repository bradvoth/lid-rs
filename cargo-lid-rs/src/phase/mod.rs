#![doc = include_str!("lld.md")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use lid_rs::{Traceable, implements};

pub mod ending;
pub mod gate_job;
pub mod integrity;
pub mod policy;
pub mod tally;

use ending::{Ending, ending_of, refusal_for, stage_and_commit, subject_carries_version, subject_matches};
use gate_job::{GatePoll, GateStatus, JobKey};
use integrity::{bumped_files_untouched, changed_within, outside_policy_clean, synced_artifacts_match};
use policy::{
    ACCEPTANCE_FILE, ExecutionClass, Refusal, SliceCode, SliceCrates, ToolKind, Verdict, allowed, compile_time_accepted, execution_class, kind_of,
    refusal_reason, staged_paths, workspace_paths,
};
use tally::Event;

use crate::CargoLidRsError;
use crate::layout::{self, LayoutError};
use crate::mapping::EdgeRecord;
use crate::mutants::{self, Registry, SpecRecord, dump_registry};
use crate::project::Project;
use crate::runtime::RuntimeError;
use crate::shape_report::ShapeReportError;
use crate::sync::{self, SyncError};

/// The phase slice's message error: the text a failing leaf composed. Every
/// fn of the phase slice whose error is a composed message carries this
/// type.
///
/// A one-variant enum rather than a bare `String`, because the error bound
/// (README §6.5) requires the `Result` error type of every `#[implements]`-cited
/// fn to implement [`lid_rs::Outcome`] unless the fn carries
/// `#[lid(untyped_error)]`. `From` both ways keeps each `String` producer and
/// consumer of the error unchanged.
///
/// The variant's field is named, not positional, and that is chosen for the
/// shape pass: `From<String>`'s body is then a struct literal, which is not a
/// call form F1 admits, so the conversion is a leaf. A tuple constructor reads
/// as a call, since telling it from one would mean resolving the name; the
/// conversion would then be flow, and rule V would deny its `String`
/// parameter, which the trait fixes.
///
/// Derived as `lid_rs::Outcome` rather than imported bare: this module
/// already declares its own [`Outcome`], the phase 5 red run's per-claim
/// record, and the two names would collide.
#[derive(Debug, lid_rs::Outcome)]
pub enum PhaseError {
    /// The one way this error occurs: a message a failing leaf composed.
    Failed {
        /// The message text, unchanged from what the failing leaf composed.
        message: String,
    },
}

impl From<String> for PhaseError {
    fn from(message: String) -> Self {
        Self::Failed { message }
    }
}

impl From<PhaseError> for String {
    fn from(error: PhaseError) -> Self {
        match error {
            PhaseError::Failed { message } => message,
        }
    }
}

/// Fns of this slice reach [`crate::layout`]'s doors through `?`, so
/// `layout`'s own error crosses into this slice's.
impl From<LayoutError> for PhaseError {
    fn from(error: LayoutError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// Fns of this slice reach [`crate::project::Project::root`],
/// [`crate::project::Project::target_directory`] and
/// [`crate::project::Project::git`] through `?`, so the crate root's error
/// crosses into this slice's.
impl From<CargoLidRsError> for PhaseError {
    fn from(error: CargoLidRsError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// `run_step`'s `Step::SyncCheck` arm reaches [`sync::check`]'s door through
/// `.map_err`, so the sync slice's own error crosses into this slice's.
impl From<SyncError> for PhaseError {
    fn from(error: SyncError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// `run_step`'s `Step::Shape` arm reaches
/// [`crate::shape_report::report`]'s door through `.map_err`, so the
/// shape-report slice's own error crosses into this slice's.
impl From<ShapeReportError> for PhaseError {
    fn from(error: ShapeReportError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// `run_step`'s `Step::Runtime` arm reaches [`crate::runtime::report`]'s
/// door through `.map_err`, so the runtime slice's own error crosses into
/// this slice's.
impl From<RuntimeError> for PhaseError {
    fn from(error: RuntimeError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// The phases that have a check, as the messages name them.
const CHECKED_PHASES: &str = "1, 2, 3, 4, 5, 7";

/// Usage for `phase-check`.
const PHASE_CHECK_USAGE: &str = "usage: cargo lid-rs phase-check <n> [--slice <name>]";

/// Usage for `hook`.
const HOOK_USAGE: &str = "usage: cargo lid-rs hook <pre-tool <n> | post-edit <n> | stop <n>>";

/// The header of the root manifest's table whose `version` the Phase 7 bump
/// raises.
const WORKSPACE_PACKAGE_HEADER: &str = "[workspace.package]";

/// How the version line under that header begins.
const VERSION_PREFIX: &str = "version = \"";

/// A phase with a check of its own — the closed set `TryFrom<u8>` accepts.
/// Phases 0, 6, and 8 have no check and no stop hook to run one; 6 and 8
/// do have commits, made by hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
#[implements(spec::PhasesWithoutACommitHaveNoCheck)]
pub enum Phase {
    /// The LLD: docs and doctests.
    One,
    /// The claims: they build.
    Two,
    /// The layer-0 skeleton: type-checks.
    Three,
    /// Every further layer: type-checks.
    Four,
    /// The validations: red against `todo!()`.
    Five,
    /// The gate.
    Seven,
}

impl TryFrom<u8> for Phase {
    type Error = PhaseError;

    /// The phase for a number, or an error naming the phases that have a check.
    #[implements(spec::PhasesWithoutACommitHaveNoCheck)]
    fn try_from(n: u8) -> Result<Self, PhaseError> {
        match n {
            1 => Ok(Self::One),
            2 => Ok(Self::Two),
            3 => Ok(Self::Three),
            4 => Ok(Self::Four),
            5 => Ok(Self::Five),
            7 => Ok(Self::Seven),
            other => Err(format!("phase {other} has no check of its own; the phases with one are {CHECKED_PHASES}").into()),
        }
    }
}

/// One step of a phase's check — the closed set of things a check runs,
/// which is README §4.5's list and the red run.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
#[implements(
    spec::PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish,
    spec::PhaseTwoChecksTheClaimsBuild,
)]
pub enum Step {
    /// `cargo check --all-targets --locked`.
    Check,
    /// `cargo clippy --all-targets --locked -- -D warnings`.
    Clippy,
    /// `cargo doc --no-deps --document-private-items --locked` with broken
    /// intra-doc links denied.
    Doc,
    /// `cargo test --doc --locked`.
    DocTests,
    /// The shape pass: `shape_report::report` over the project, run in-process
    /// the way `SyncCheck` runs `sync::check`, writing every library member's
    /// `docs/intent/shape.md`. Invokes no cargo, so `args_of` answers nothing
    /// for it; placed in the phase 7 floor immediately before `Conform`, itself
    /// ahead of `Regen`, keeping the floor's document writers adjacent.
    Shape,
    /// The conformance pass: `conformance::report` over the project, run
    /// in-process the way `Shape` runs `shape_report::report`, writing every
    /// library member's `docs/intent/conformance.md`. It invokes cargo once per
    /// library member, through `report`'s own registry dump, but never through
    /// `args_of`, which answers nothing for it; placed in the phase 7 floor
    /// immediately after `Shape` and immediately before `Regen`, keeping the
    /// floor's document writers adjacent.
    Conform,
    /// The runtime pass: `runtime::report` over the project, run in-process
    /// the way `Conform` runs `conformance::report`, writing every library
    /// member's `docs/intent/runtime.md`. It invokes cargo once, through its
    /// own collecting test run inside `report`, but never through `args_of`,
    /// which answers nothing for it; placed in the phase 7 floor immediately
    /// after `Conform` and immediately before `Regen`, keeping the floor's
    /// document writers adjacent.
    Runtime,
    /// The trace regen: `cargo test --lib --locked -- --ignored regen`, one
    /// invocation at the workspace root that writes every member's
    /// `docs/intent/trace.md` afresh. An ordinary cargo step carrying no data
    /// — `args_of` answers its list and `run_step` runs it through the same
    /// `cargo_step` path every other cargo step takes — placed in the phase 7
    /// floor immediately before `LibTests`, so the lib tests read a tree the
    /// regen has just written.
    Regen,
    /// `cargo test --lib --locked`.
    LibTests,
    /// The free-mark ratchet: every library member's `docs/intent/trace.md`
    /// as committed at `HEAD`, compared per `## <slice>` section against the
    /// working copy the regen has just written, refusing any slice whose free
    /// count rose. Run in-process by `free_marks_step`, so it invokes no cargo
    /// and `args_of` answers nothing for it; placed in the phase 7 floor
    /// immediately after `LibTests`, ahead of the package and mutation steps.
    FreeMarks,
    /// The mark-count ratchet: every library member's `docs/intent/trace.md`
    /// as committed at `HEAD`, compared per `## <slice>` section against the
    /// working copy the regen has just written, refusing any slice whose
    /// untraced or untyped-error mark count rose. Run in-process by
    /// `mark_counts_step`, so it invokes no cargo and `args_of` answers
    /// nothing for it; placed in the phase 7 floor immediately after
    /// `FreeMarks`, ahead of `ShapeCounts`.
    MarkCounts,
    /// The shape-finding ratchet: every library member's
    /// `docs/intent/shape.md` as committed at `HEAD`, compared per row of its
    /// `Slice`/`Level`/`Findings` table against the working copy the shape
    /// pass has just written, refusing any slice whose findings count rose.
    /// Run in-process by `shape_counts_step`, so it invokes no cargo and
    /// `args_of` answers nothing for it; placed in the phase 7 floor
    /// immediately after `MarkCounts`, ahead of the package and mutation steps.
    ShapeCounts,
    /// The conformance-finding ratchet: every library member's
    /// `docs/intent/conformance.md` as committed at `HEAD`, compared per row of
    /// its `Slice`/`Level`/`Findings` table against the working copy the
    /// conformance pass has just written, refusing any slice whose findings
    /// count rose. Run in-process by `conform_counts_step`, so it invokes no
    /// cargo and `args_of` answers nothing for it; placed in the phase 7 floor
    /// immediately after `ShapeCounts`, ahead of the package and mutation steps.
    ConformCounts,
    /// One `cargo package -p <a> -p <b> … --allow-dirty --locked` naming
    /// every publishing package, so the members resolve against each other.
    Package(Vec<String>),
    /// `sync --check`, through the library.
    SyncCheck,
    /// `mutants`, through the library, with the engine's fixed default paths:
    /// what `run_step` runs and blocks on, which a bare `phase-check 7` — a
    /// human's or CI's own — reaches. A detached job's own runner is the only
    /// caller that diverts this step to the paths its key derives.
    Mutants,
    /// One entry of the workspace's `gate_extra`: the program and its
    /// arguments, carried as data on the variant, run after the floor.
    Extra(Vec<String>),
    /// The phase 5 red run over the slice's validations.
    Red,
    /// The phase 2 forced-edit check: every changed entry in the rule's scope
    /// accounted for by one of the two forms Phase 2's own artifact forces
    /// outside its row (`policy::forced_edits_account_for`).
    ForcedEdits,
    /// The `lld-review` slice's mechanical checks over the slice's LLD and
    /// the project's synced guideline and reader.
    LldChecks,
}

/// What a commit subject's tag says.
#[derive(Debug, PartialEq, Eq)]
pub enum Tag {
    /// No `phase N:` prefix: not a phase commit.
    Untagged,
    /// A phase with a check.
    Checked(Phase),
    /// A `phase N:` prefix naming a phase without a check.
    Unchecked(u8),
}

/// One validation's outcome at phase 5.
#[derive(Debug, PartialEq, Eq, Traceable)]
pub struct Outcome {
    /// The claim the test cites.
    pub claim: String,
    /// The test's libtest-relative path.
    pub test: String,
    /// Whether the test passed — which, at phase 5, is the failure.
    pub passed: bool,
}

/// One package's registry, dumped from its own test binary.
struct PackageRegistry {
    /// The package name `cargo test -p` takes.
    package: String,
    /// Its specs and edges.
    registry: Registry,
}

/// `phase-check <n> [--slice <name>]`: parse, locate the project, check.
///
/// One decision, over the `--job-key <hash>` only `gate_job::start` sets:
/// absent — a human's or CI's own call — the check runs in this process and
/// this call blocks on it, exactly as it always has; present, the plan runs as
/// the detached job that key names, which writes its own outcome instead of
/// answering here.
#[implements(spec::TheSliceComesFromTheBranchName, spec::AnAbsentJobKeyRunsTheCheckInlineAndAPresentOneRunsTheJob)]
pub fn run(args: &[String]) -> Result<(), PhaseError> {
    let (phase, given, job_key) = parse_args(args)?;
    let project = Project::load_graph()?;
    let slice = resolve_slice(&project, given)?;
    match job_key {
        None => Ok(check(&project, phase, slice.as_deref())?),
        Some(hash) => Ok(gate_job::run_job(&project, phase, &slice.ok_or(NO_SLICE.to_string())?, &hash)?),
    }
}

/// `gate-status [--slice <name>]`: what the detached gate is doing for a
/// slice, always asked of Phase 7, the only phase with jobs.
///
/// It prints what `gate_job::status` answers — no job, running, blocked by
/// another attempt and the key of it, or the outcome a finished job wrote —
/// and exits accordingly. It starts nothing and blocks on nothing, so this is
/// the door an orchestrating session reads a pending Phase 7 through, as often
/// as it likes, instead of asking an agent what the gate decided.
pub fn gate_status(args: &[String]) -> Result<(), String> {
    let project = Project::load()?;
    let slice = resolve_slice(&project, status_flag(args)?)?.ok_or(NO_SLICE_FOR_STATUS)?;
    let crates = SliceCrates::resolve(&project, &slice)?.map_err(|Refusal::Refusal { reason }| reason)?;
    report_status(&gate_job::status(&project, Phase::Seven, &slice, &crates)?)
}

/// The failure when `gate-status` is asked about no slice at all.
const NO_SLICE_FOR_STATUS: &str = "gate-status needs a slice: the branch is not named `lld/<slice>`, and no --slice <name> was given";

/// The `--slice <name>` flag `gate-status` takes, if given; any other argument
/// is rejected by name, as every subcommand of this tool rejects one.
///
/// It is not `slice_flag`: `--job-key` belongs to `phase-check` and to the
/// detached child alone, and a read-only door that accepted it would be
/// offering a flag it has nothing to do with.
fn status_flag(args: &[String]) -> Result<Option<String>, String> {
    match args {
        [] => Ok(None),
        [flag, name] if flag == "--slice" => Ok(Some(name.clone())),
        [flag] if flag == "--slice" => Err("--slice requires a name".to_string()),
        [flag, ..] => Err(format!("unknown flag `{flag}` for gate-status; the flag is --slice <name>")),
    }
}

/// One `GateStatus` as the command line reads it: `status_line`'s answer,
/// handed to `announce`. No branch of its own — the `Err` this call answers
/// with is exactly `status_line`'s, so the run exits zero exactly when there
/// is nothing failing to report, without this call inspecting which variant
/// produced it. It starts nothing: the status was already read before it
/// arrives.
fn report_status(status: &GateStatus) -> Result<(), String> {
    announce(&status_line(status)?)
}

/// What one `GateStatus` says, and whether saying it is this door's own
/// failure: each of `NoJob`, `Running`, `Foreign(other)` and `Done(Ok(()))`
/// answers with its own line, no two alike, and `Done(Err(output))` answers
/// with this call's own `Err` carrying `output` unchanged — the one status
/// this door cannot report as a pass, since an orchestrating session reads the
/// exit status to decide whether a failed gate is a failed gate.
///
/// It is a decision beside a door rather than inside it, and pure, so which
/// line a status produces is a fact about a string: a caller can hold it to
/// `no job` rather than `running` with no process to run and no stdout to
/// capture.
#[implements(spec::StatusLineAnswersEveryGateStatusItsOwnLineAndOnlyADoneFailureExitsNonZero)]
fn status_line(status: &GateStatus) -> Result<String, PhaseError> {
    match status {
        GateStatus::NoJob => Ok("no job".to_string()),
        GateStatus::Running => Ok("running".to_string()),
        GateStatus::Foreign(other) => Ok(format!("blocked by another attempt ({other:?})")),
        GateStatus::Done(Ok(())) => Ok("done: the gate passed".to_string()),
        GateStatus::Done(Err(output)) => Err(output.clone().into()),
    }
}

/// One line of a status read to stdout, and the zero exit that goes with it.
fn announce(line: &str) -> Result<(), String> {
    println!("{line}");
    Ok(())
}

/// What a hook reads from the JSON Claude Code passes on stdin — the
/// boundary type; everything past it takes plain values.
#[derive(Debug, Clone, PartialEq, Eq, Default, Traceable)]
pub struct HookInput {
    /// The subagent's id, the key its tally is filed under.
    pub agent_id: String,
    /// The tool being called (`PreToolUse`, `PostToolUse`).
    pub tool_name: Option<String>,
    /// The file the tool targets, when it targets one.
    pub tool_path: Option<PathBuf>,
    /// The agent's final message (`Stop`).
    pub last_message: String,
    /// True when Claude Code is already continuing because a stop was refused.
    pub stop_hook_active: bool,
}

/// A hook's answer, rendered to stdout at the boundary in the form Claude
/// Code reads for that event.
#[derive(Debug, PartialEq, Eq)]
pub enum HookVerdict {
    /// The call, or the stop, proceeds; nothing is printed.
    Allow,
    /// The call is denied, or the agent is kept running, with this reason.
    Refuse(String),
    /// The call proceeded; this text is handed back as additional context.
    Context(String),
}

/// `hook <pre-tool <n> | post-edit <n> | stop <n>>`: one dispatch over the
/// hook kind; each reads Claude Code's JSON from stdin and prints its
/// verdict.
pub fn hook(args: &[String]) -> Result<(), String> {
    let (kind, phase) = parse_hook_args(args)?;
    let verdict = run_hook(kind, phase).unwrap_or_else(|error| fail_closed(kind, error));
    print!("{}", render(kind, &verdict));
    Ok(())
}

/// Locates the project, reads the input, and runs the hook.
fn run_hook(kind: HookKind, phase: Phase) -> Result<HookVerdict, String> {
    let project = Project::load_graph()?;
    let input = HookInput::from_json(&read_stdin()?)?;
    match kind {
        HookKind::PreTool => Ok(hook_pre_tool(&project, phase, &input)?),
        HookKind::PostEdit => Ok(hook_post_edit(&project, &input)?),
        HookKind::Stop => Ok(hook_stop(&project, phase, &input)?),
    }
}

/// A hook that cannot decide refuses: an edit is denied, a stop is kept
/// running, and the error is what the agent is told.
fn fail_closed(kind: HookKind, error: String) -> HookVerdict {
    let reason = format!("the {kind:?} hook could not decide: {error}");
    match kind {
        HookKind::PreTool | HookKind::Stop => HookVerdict::Refuse(reason),
        HookKind::PostEdit => HookVerdict::Context(reason),
    }
}

/// The three hooks a phase agent declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookKind {
    /// Before every tool call: the path policy and the tally.
    PreTool,
    /// After every edit: clippy as context.
    PostEdit,
    /// When the agent ends: the check, then the commit.
    Stop,
}

/// `<kind> <n>`: which hook, for which phase.
fn parse_hook_args(args: &[String]) -> Result<(HookKind, Phase), String> {
    match args {
        [kind, n] => Ok((hook_kind(kind)?, phase_number_arg(n)?)),
        [] | [_] | [_, _, ..] => Err(HOOK_USAGE.to_string()),
    }
}

/// The hook kind named on the command line.
fn hook_kind(name: &str) -> Result<HookKind, String> {
    match name {
        "pre-tool" => Ok(HookKind::PreTool),
        "post-edit" => Ok(HookKind::PostEdit),
        "stop" => Ok(HookKind::Stop),
        other => Err(format!("unknown hook `{other}`\n{HOOK_USAGE}")),
    }
}

/// The phase named on the command line.
fn phase_number_arg(n: &str) -> Result<Phase, String> {
    n.parse::<u8>()
        .map_err(|_| PhaseError::from(format!("`{n}` is not a phase number\n{HOOK_USAGE}")))
        .and_then(Phase::try_from)
        .map_err(String::from)
}

/// The hook's stdin, whole.
fn read_stdin() -> Result<String, String> {
    std::io::read_to_string(std::io::stdin()).map_err(|e| format!("reading the hook input: {e}"))
}

impl HookInput {
    /// The fields the hooks use, from Claude Code's hook JSON; fields absent
    /// for an event are empty.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let doc: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("parsing the hook input: {e}"))?;
        let text = |pointer: &str| doc.pointer(pointer).and_then(serde_json::Value::as_str).map(str::to_string);
        Ok(Self {
            agent_id: text("/agent_id").ok_or("the hook input carries no agent_id")?,
            tool_name: text("/tool_name"),
            tool_path: text("/tool_input/file_path").or_else(|| text("/tool_input/notebook_path")).map(PathBuf::from),
            last_message: text("/last_assistant_message").unwrap_or_default(),
            stop_hook_active: doc.pointer("/stop_hook_active").and_then(serde_json::Value::as_bool).unwrap_or(false),
        })
    }
}

/// Renders a verdict the way Claude Code reads it for the event: a deny
/// decision for `PreToolUse`, additional context for `PostToolUse`, a
/// block decision for `Stop`; nothing when allowed.
fn render(kind: HookKind, verdict: &HookVerdict) -> String {
    match (kind, verdict) {
        (HookKind::PreTool | HookKind::PostEdit | HookKind::Stop, HookVerdict::Allow) => String::new(),
        (HookKind::PreTool, HookVerdict::Refuse(reason)) => deny_json(reason),
        (HookKind::PostEdit, HookVerdict::Context(context)) => context_json(context),
        (HookKind::Stop, HookVerdict::Refuse(reason)) => block_json(reason),
        (HookKind::PreTool | HookKind::Stop, HookVerdict::Context(text)) | (HookKind::PostEdit, HookVerdict::Refuse(text)) => text.clone(),
    }
}

/// `PreToolUse`'s deny decision with its reason.
fn deny_json(reason: &str) -> String {
    serde_json::json!({
        "hookSpecificOutput": { "hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": reason }
    })
    .to_string()
}

/// `PostToolUse`'s additional context.
fn context_json(context: &str) -> String {
    serde_json::json!({ "hookSpecificOutput": { "hookEventName": "PostToolUse", "additionalContext": context } }).to_string()
}

/// `Stop`'s block decision with its reason.
fn block_json(reason: &str) -> String {
    serde_json::json!({ "decision": "block", "reason": reason }).to_string()
}

/// `hook pre-tool <n>`: an editing tool's target must be in the phase's
/// allowed set; every call is tallied.
#[implements(spec::ReadsAreNeverRefused, spec::EveryToolCallIsTallied)]
pub fn hook_pre_tool(project: &Project, phase: Phase, input: &HookInput) -> Result<HookVerdict, PhaseError> {
    let kind = kind_of(input.tool_name.as_deref().unwrap_or(""));
    tally::record(project, &input.agent_id, Event::Tool(kind))?;
    match kind {
        ToolKind::Observation => Ok(HookVerdict::Allow),
        ToolKind::Edit => Ok(edit_verdict(project, phase, input)?),
        ToolKind::Command => Ok(HookVerdict::Refuse("a phase agent runs no commands; the hooks run every check".to_string())),
    }
}

/// The policy verdict for one edit on the current branch's slice.
fn edit_verdict(project: &Project, phase: Phase, input: &HookInput) -> Result<HookVerdict, String> {
    let slice = resolve_slice(project, None)?.ok_or(NO_SLICE)?;
    Ok(edit_verdict_for(project, phase, &slice, input)?)
}

/// The policy verdict for one edit on a named slice: one decision over the
/// slice's crates, resolved once per hook call before anything else. A
/// proc-macro crate with no usable companion is a refusal like any other —
/// tallied, quoting the discipline row, permitting no path — never a hook
/// that cannot decide; resolved crates go on to the verdict for them.
#[implements(
    spec::ARefusedEditQuotesTheDisciplineRow,
    spec::AProcMacroCrateNamingNoCompanionRefusesEveryEdit,
    spec::ACompanionThatIsAProcMacroCrateRefusesEveryEdit,
    spec::ACompanionThatIsNotAWorkspaceMemberRefusesEveryEdit,
)]
fn edit_verdict_for(project: &Project, phase: Phase, slice: &str, input: &HookInput) -> Result<HookVerdict, PhaseError> {
    let target = input.tool_path.as_deref().ok_or("an edit without a file path".to_string())?;
    match SliceCrates::resolve(project, slice)? {
        Err(Refusal::Refusal { reason }) => Ok(refuse_edit(project, phase, &[], target, &reason, &input.agent_id)?),
        Ok(crates) => crate_verdict(project, phase, &crates, target, &input.agent_id),
    }
}

/// The verdict once the slice's crates are known: the human's acceptance
/// of a compile-time slice, then the path policy.
#[implements(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
fn crate_verdict(project: &Project, phase: Phase, crates: &SliceCrates, target: &Path, agent: &str) -> Result<HookVerdict, PhaseError> {
    Ok(acceptance_gate(project, &crates.own, &crates.slice)?
        .map_or_else(|| path_verdict(project, phase, crates, target, agent), |reason| Ok(HookVerdict::Refuse(reason)))?)
}

/// The reason a compile-time slice's edits are refused until the human
/// accepts it, or none: one decision over the slice's execution class, which
/// is a fact about the crate whose target kinds are read, and so the one
/// thing here a crate is needed for.
#[implements(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
fn acceptance_gate(project: &Project, crate_root: &Path, slice: &str) -> Result<Option<String>, PhaseError> {
    match execution_class(project, crate_root)? {
        ExecutionClass::Ordinary => Ok(None),
        ExecutionClass::CompileTime(what) => acceptance_reason(project, slice, &what),
    }
}

/// The reason a compile-time slice's edits are refused, or none once the
/// human's acceptance is where the layout puts it
/// ([`policy::compile_time_accepted`]) — so a slice whose document has moved
/// beside its code is accepted by the file beside it, and the refusal that
/// names no file at all is the layout's, carried out of here by `?`.
///
/// The path is asked for again to name it, rather than carried out of the
/// decision above: what that door answers the policy is whether the file is
/// there, and where it belongs is a resolution over the project and the slice
/// alone — the same question, asked where the sentence is written.
#[implements(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
fn acceptance_reason(project: &Project, slice: &str, what: &str) -> Result<Option<String>, PhaseError> {
    if compile_time_accepted(project, slice)? {
        Ok(None)
    } else {
        Ok(Some(unaccepted(slice, what, &layout::intent_file(project, slice, ACCEPTANCE_FILE)?)))
    }
}

/// What an unaccepted compile-time slice's agent is refused with: what
/// editing the slice costs, the file the human commits to accept it, and the
/// ending to make instead.
///
/// The file is named at the path this tree holds it at, which is the layout's
/// answer and never one of the two forms spelled out here, so that the file
/// the human is asked for is the file the gate then reads.
#[implements(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
fn unaccepted(slice: &str, what: &str, acceptance: &Path) -> String {
    format!(
        "`{slice}` is a compile-time slice (its crate has a {what} target): editing it executes your code after \
         every edit. Edits are refused until the human accepts that by committing {} with the LLD. \
         End with a ```stop block naming this.",
        acceptance.display()
    )
}

/// The path policy's verdict for one edit, refusals tallied.
///
/// The slice's claims file is Phase 2's artifact and no later phase's, and
/// under the colocated layout it is Rust source in the same directory as the
/// slice's code — so the policy has to be told which file it is. Which file
/// that is is a layout fact: it is asked of `layout::spec_file` here, where
/// the project is, and answered relative to no crate, so that the one answer
/// judges the slice's own crate and its companion alike.
///
/// Where the slice's code is in that crate is the other layout fact the
/// policy is told rather than spells, and it is asked here for the same
/// reason: a directory spelled from the slice's name is one a crate-root
/// slice keeps no code in, and the crate's `src` that slice's code *is* holds
/// every module slice the crate has, so the answer is a directory and the
/// other slices' directories under it together
/// ([`policy::SliceCode::of_own_crate`]).
fn path_verdict(project: &Project, phase: Phase, crates: &SliceCrates, target: &Path, agent: &str) -> Result<HookVerdict, String> {
    let claims = layout::spec_file(project, &crates.slice)?;
    let code = SliceCode::of_own_crate(project, crates)?;
    match allowed(phase, crates, &claims, &code, target) {
        Verdict::Allowed => Ok(HookVerdict::Allow),
        Verdict::Refused(why) => refuse_edit(project, phase, &workspace_paths(project, phase, crates)?, target, &why, agent),
    }
}

/// A refused edit: tallied, and explained with the discipline row and the
/// paths the phase permits — both crates' allowed paths when the crates
/// resolved, none when the companion is what was refused.
fn refuse_edit(project: &Project, phase: Phase, permitted: &[PathBuf], target: &Path, why: &str, agent: &str) -> Result<HookVerdict, String> {
    tally::record(project, agent, Event::PolicyRefusal)?;
    let reason = refusal_reason(project, phase, target, permitted);
    Ok(HookVerdict::Refuse(format!("{why}. {reason}")))
}

/// `hook post-edit <n>`: clippy, its output as context.
#[implements(spec::EveryEditIsFollowedByClippy)]
pub fn hook_post_edit(project: &Project, input: &HookInput) -> Result<HookVerdict, PhaseError> {
    tally::record(project, &input.agent_id, Event::PostEditCheck)?;
    Ok(HookVerdict::Context(clippy_output(project)?))
}

/// `hook stop <n>`: the final message's ending decides — a `stop` block
/// ends the phase uncommitted; a `commit` block settles the phase's check and,
/// with integrity intact, commits the phase's paths. Settling it is running it
/// here at every phase but the seventh, and at Phase 7 reading the answer of a
/// job another process runs, which may not have one yet.
#[implements(spec::AStopBlockEndsThePhaseWithoutACommit, spec::ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll)]
pub fn hook_stop(project: &Project, phase: Phase, input: &HookInput) -> Result<HookVerdict, PhaseError> {
    match ending_of(&input.last_message) {
        Err(format) => refuse_stop(project, input, format.into()).map_err(PhaseError::from),
        Ok(Ending::Stop(_)) => Ok(HookVerdict::Allow),
        Ok(Ending::Commit(message)) => commit_phase(project, phase, input, &message),
    }
}

/// A refused stop: tallied, with its reason.
fn refuse_stop(project: &Project, input: &HookInput, reason: String) -> Result<HookVerdict, String> {
    tally::record(project, &input.agent_id, Event::StopRefusal)?;
    Ok(HookVerdict::Refuse(reason))
}

/// What a phase commit is judged and staged for: the slice's crates, and the
/// phase's editing set — its allowed paths of both, relative to the workspace
/// root git runs at. The staged set is asked for where the commit is staged
/// (`policy::staged_paths`), since it differs from this one only by what the
/// hook itself writes.
#[derive(Traceable)]
struct CommitPlan {
    /// The slice, from the branch, and its crates.
    crates: SliceCrates,
    /// The editing set of both crates, workspace-relative: what the agent
    /// could have written.
    editing: Vec<PathBuf>,
}

impl CommitPlan {
    /// The plan for the current branch's slice; a refused companion is the
    /// failure, since nothing of such a slice can be staged.
    fn new(project: &Project, phase: Phase) -> Result<Self, String> {
        let slice = resolve_slice(project, None)?.ok_or(NO_SLICE)?;
        let crates = SliceCrates::resolve(project, &slice)?.map_err(|Refusal::Refusal { reason }| reason)?;
        let editing = workspace_paths(project, phase, &crates)?;
        Ok(Self { crates, editing })
    }
}

/// How a phase's stop ends when it does not fail: the commit it made, or the
/// key of the detached job whose verdict it is still waiting for.
///
/// The wire is blind to the difference — both allow the stop — and the tally,
/// which records a check for the one and nothing for the other, is what keeps
/// them apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateCommit {
    /// The phase committed; the commit's hash.
    Committed(String),
    /// The gate has not answered yet; the key of the job that will answer.
    Pending(JobKey),
}

/// What `detached_gate` answers when it does not refuse: how this phase's
/// check was settled, and — where a detached job settled it — the key it was
/// settled under.
///
/// A settled pass and no job at all are two different answers and not one: the
/// first leaves a result file filed under a key, which the commit that spends
/// it must delete, and the second leaves nothing anywhere. Carrying the key out
/// of the poll is what lets `gate_commit` spend exactly the result the poll
/// read, rather than one asked for again after the commit has moved `HEAD`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DetachedCheck {
    /// Every phase but Seven: the check `after_undo` runs inline, under no key
    /// and leaving no result to spend.
    Inline,
    /// A Phase 7 poll that answered `Done(Ok(()))`, carrying the exact key that
    /// verdict was read against.
    Settled(JobKey),
    /// A Phase 7 job started or still running, carrying the key the pending
    /// ending names.
    Pending(JobKey),
}

/// The commit path of the stop hook, as one decision: the phase's plan, then
/// what `gate_commit` answers with — a commit made or a gate still running,
/// either of which allows the stop, or the first failure of everything that
/// had to hold, which becomes the refusal the agent is kept running with. This
/// is where an `Err` becomes a `HookVerdict::Refuse`, and nothing is committed
/// after one.
///
/// A pending ending is not a refusal: nothing was decided against the agent,
/// so no refusal is spent on it and `HookVerdict` gains no variant for it.
#[implements(
    spec::ARefusalCarriesTheOutputTheRuleAndThePermittedMoves,
    spec::APendingEndingIsAllowedAndTalliedAsNeitherACheckNorARefusal,
)]
fn commit_phase(project: &Project, phase: Phase, input: &HookInput, message: &str) -> Result<HookVerdict, PhaseError> {
    let plan = CommitPlan::new(project, phase)?;
    match gate_commit(project, phase, input, message, &plan) {
        Ok(GateCommit::Committed(_) | GateCommit::Pending(_)) => Ok(HookVerdict::Allow),
        Err(reason) => refuse_stop(project, input, reason.into()).map_err(PhaseError::from),
    }
}

/// Everything that must hold before a phase commits, in order, and then the
/// commit; the first failure is the refusal.
///
/// The order is the LLD's. The subject's tag, since it costs a string
/// comparison. Then `nothing_to_commit` over the *editing* set — asked here,
/// ahead of the undo, because for every phase it can refuse the editing set
/// holds only this round's work while the tip still stands, and after the undo
/// it holds both rounds, so a rework that changed nothing would pass the
/// question having already deleted the tip it meant to amend. Then the tip this phase may
/// replace and the undo that removes it, so that every reading after it — the
/// manifest at `HEAD`, the gate base, the red set's diff, the staging — sees
/// the commit below the one being replaced without being told a rework is in
/// flight. Before that undo ever runs, `already_committed` asks whether the
/// replaced tip already is this stop's own answer — a clean checkout, the
/// requested message's first line equal to the tip's own, and the gate job's
/// running record naming the tip's parent as its key's head — and when it is,
/// the stop ends there with that tip's own hash and nothing after it runs.
/// Everything the undo makes safe to ask is `after_undo`'s, and its
/// `Err` goes to `restore_tip` and comes back unchanged: there is no branch
/// here on whether anything was replaced, because each of the two halves is
/// handed the record and does nothing when there is none. A restore that
/// itself fails is that failure and not the reason it was recovering from —
/// a stop that cannot put the attempt back must say so.
///
/// The gate is consulted once the tip is undone and before `after_undo` is
/// ever reached, because at Phase 7 it can answer that nothing has finished
/// yet: a job still running ends the stop pending, and every ending but the
/// commit — the refusal and the pending one alike — puts the undone attempt
/// back before it returns, so the replaced commit's own trailers survive a
/// poll and not only a refusal.
///
/// A settled Phase 7 gate carries its own key out of the poll, and this is
/// where that key is spent: once `commit_now` has returned the commit the
/// settled verdict let through — and at no earlier moment — `gate_job::consume`
/// deletes the result filed under it, so a later stop that computes the
/// identical key finds nothing written and runs a gate of its own. The key is a
/// value here and never a second computation, because `commit_now` has already
/// moved `HEAD` and a key taken after that names a checkout, base and
/// fingerprint no poll ever settled under. A failure to delete is folded away
/// rather than refused, and never reaches `restore_tip`: the commit it would
/// undo already stands. An `Inline` check has no result anywhere to spend.
#[implements(
    spec::AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt,
    spec::TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt,
    spec::ARefusedStopRestoresTheUndoneAttemptFromTheReplacedCommitsTree,
    spec::APhaseSevenStopActsOnThePollsAnswerWhileEveryOtherPhaseChecksInline,
    spec::AStartedOrRunningPollEndsTheStopPendingWithTheTipPutBack,
    spec::ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded,
    spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore,
)]
fn gate_commit(project: &Project, phase: Phase, input: &HookInput, message: &str, plan: &CommitPlan) -> Result<GateCommit, PhaseError> {
    subject_matches(phase, message)?;
    let edited = changed_within(project, &plan.editing)?;
    nothing_to_commit(phase, &edited)?;
    let replaced = replaced_tip(project, phase)?;
    if let Some(hash) = already_committed(project, replaced.as_ref(), message, &plan.crates.slice)? {
        return Ok(GateCommit::Committed(hash));
    }
    undo_tip(project, replaced.as_ref())?;
    match subject_version_matches(project, phase, message).and_then(|()| detached_gate(project, phase, input, plan)) {
        Ok(DetachedCheck::Inline) => after_undo(project, phase, input, message, plan)
            .and_then(|staged| Ok(commit_now(project, phase, input, message, &staged, replaced.as_ref())?))
            .map(GateCommit::Committed)
            .or_else(|reason| restore_tip(project, replaced.as_ref()).and(Err(reason))),
        Ok(DetachedCheck::Settled(key)) => after_undo(project, phase, input, message, plan)
            .and_then(|staged| Ok(commit_now(project, phase, input, message, &staged, replaced.as_ref())?))
            .map(|hash| {
                let _spent = gate_job::consume(project, &key);
                GateCommit::Committed(hash)
            })
            .or_else(|reason| restore_tip(project, replaced.as_ref()).and(Err(reason))),
        Ok(DetachedCheck::Pending(key)) => restore_tip(project, replaced.as_ref()).map(|()| GateCommit::Pending(key)),
        Err(reason) => restore_tip(project, replaced.as_ref()).and(Err(reason)),
    }
}

/// Whether the phase has anything to commit, as one decision over the phase,
/// asked at every one of them in the same place: ahead of `replaced_tip` and
/// the undo.
///
/// Every phase but Seven delivers an edit — the claims Phase 2 writes, the
/// skeleton Phases 3 and 4 write, the tests Phase 5 writes — so an editing set
/// with nothing under it really does mean nothing happened, and the refusal is
/// the right diagnosis. Phase 7 delivers the gate's own verdict instead, which
/// no file under the phase's allowed paths records, so its arm reads none of
/// what `edited` holds and answers `Ok(())`: an empty set refuses nothing
/// there, and the stop goes on to the tip, the undo and the poll. What answers
/// whether a Phase 7 stop did its job is the poll — the subject's tag and its
/// version compared before it, and only a settled pass reaching the commit —
/// and never a diff of the editing set.
#[implements(
    spec::NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven,
    spec::APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt,
)]
fn nothing_to_commit(phase: Phase, edited: &[PathBuf]) -> Result<(), PhaseError> {
    match phase {
        Phase::Seven => Ok(()),
        Phase::One | Phase::Two | Phase::Three | Phase::Four | Phase::Five => Ok((!edited.is_empty())
            .then_some(())
            .ok_or_else(|| "nothing to commit: no file under this phase's allowed paths changed".to_string())?),
    }
}

/// The Phase 7 subject's version held to the one the bump will write, asked
/// after the undo and ahead of the poll — and so ahead of the bump itself,
/// which `gate_job::start` now runs. One decision over the phase: every other
/// phase commits no release and so carries no version.
///
/// It costs no gate and no bump to ask, because the version it holds the
/// subject to is a pure read of the manifest at `HEAD`. That is what lets it
/// be asked at every Phase 7 stop — the one that starts the job and the tenth
/// that finds it still running alike — rather than only at the one that
/// bumps.
#[implements(spec::APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll)]
fn subject_version_matches(project: &Project, phase: Phase, message: &str) -> Result<(), PhaseError> {
    match phase {
        Phase::Seven => subject_carries_version(message, &version_the_bump_will_write(project)?),
        Phase::One | Phase::Two | Phase::Three | Phase::Four | Phase::Five => Ok(()),
    }
}

/// The version a Phase 7 bump will write, read and never written: the
/// manifest as committed at `HEAD`, raised one patch level, and the version
/// line of what that produced — the same two leaves `bump_workspace_version`
/// runs, with the write between them left out.
#[implements(spec::APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll)]
fn version_the_bump_will_write(project: &Project) -> Result<String, PhaseError> {
    version_line(&bump_patch_version(&manifest_at_head(project)?)?).map(|(_, version)| version)
}

/// How this phase's check is settled: inline at every phase whose check
/// `after_undo` runs, and at Phase 7 whatever the detached job's own poll
/// answers — settled and passed, under the key it was read against, or still
/// running, under the key the pending ending carries.
///
/// This is the one place a phase decides how its check is settled, and the one
/// place a Phase 7 stop's key is computed: taken here, right after the undo and
/// before the poll, it is handed to the poll and to the refusal alike and
/// carried out of this call as a value, so nothing downstream ever asks for it
/// again against a `HEAD` the commit has since moved. A settled failure is no
/// answer to wait for: it is this call's own `Err`, the refusal the stop is
/// kept running with.
#[implements(spec::APhaseSevenStopActsOnThePollsAnswerWhileEveryOtherPhaseChecksInline)]
fn detached_gate(project: &Project, phase: Phase, input: &HookInput, plan: &CommitPlan) -> Result<DetachedCheck, PhaseError> {
    match phase {
        Phase::Seven => {
            let key = gate_job::key(project, phase, &plan.crates.slice, &plan.crates)?;
            settled_or_pending(project, input, plan, &key, gate_job::poll(project, &key)?)
        }
        Phase::One | Phase::Two | Phase::Three | Phase::Four | Phase::Five => Ok(DetachedCheck::Inline),
    }
}

/// What a poll's answer means to the stop that asked: a settled pass goes on
/// to the staging and the commit, exactly as a passing check always has,
/// carrying the key it settled under so the commit can spend that result; a
/// settled failure is the refusal; a job started or still running is the key
/// the pending ending carries — nothing ran to a verdict, so nothing is
/// tallied as a check, and nothing was decided against the agent, so nothing
/// is tallied as a refusal either.
///
/// The key is its caller's, taken before the poll and handed in, and this is
/// where a settled pass acquires it: `settled_pass` tallies the check and knows
/// nothing of any key, so the `Settled` answer is made here, at the one call
/// site that already holds the value.
///
/// The check a settled verdict is tallied as is the one `checked` records for
/// the phases that run it here, so `Lid-Rs-Checks` keeps naming how many times
/// a phase's check ran to a verdict and not how many times anyone asked for
/// one.
#[implements(
    spec::TheStopCheckEventIsTalliedAtThePollThatSettlesAndAtNoOther,
    spec::AStartedOrRunningPollEndsTheStopPendingWithTheTipPutBack,
)]
fn settled_or_pending(project: &Project, input: &HookInput, plan: &CommitPlan, key: &JobKey, poll: GatePoll) -> Result<DetachedCheck, PhaseError> {
    match poll {
        GatePoll::Done(Ok(())) => settled_pass(project, input).map(|_| DetachedCheck::Settled(key.clone())),
        GatePoll::Done(Err(output)) => poll_refusal(project, input, plan, key, &output),
        GatePoll::Started | GatePoll::Running => Ok(DetachedCheck::Pending(key.clone())),
    }
}

/// A settled passing verdict: the check ran to it, so it is tallied like any
/// other check — the one `Event::StopCheck` a Phase 7 stop leaves, since the
/// check `checked` would have tallied is the one the detached job already ran
/// — and nothing is left for the stop to wait on.
#[implements(spec::TheStopCheckEventIsTalliedAtThePollThatSettlesAndAtNoOther)]
fn settled_pass(project: &Project, input: &HookInput) -> Result<Option<JobKey>, PhaseError> {
    tally::record(project, &input.agent_id, Event::StopCheck)?;
    Ok(None)
}

/// A settled failing verdict: the check ran to it, so it is tallied like any
/// other check, and the refusal carries the bounded stand-in for the job's own
/// capture rather than that capture itself — which the keyed result file holds
/// whole, at an address the stand-in names.
///
/// The key that names that address is its caller's, taken once before the poll
/// and handed down, so the address this refusal points a reader at cannot
/// disagree with the one the verdict was read from. A refusal never reaches a
/// commit, so there is no result here to spend either way.
#[implements(
    spec::ADoneErrReachesRefusalForThroughTheBoundedStandIn,
    spec::TheStopCheckEventIsTalliedAtThePollThatSettlesAndAtNoOther,
)]
fn poll_refusal(project: &Project, input: &HookInput, plan: &CommitPlan, key: &JobKey, output: &str) -> Result<DetachedCheck, PhaseError> {
    tally::record(project, &input.agent_id, Event::StopCheck)?;
    let bounded = gate_job::bounded_output(project, key, output)?;
    Err(refusal_for(project, Phase::Seven, &plan.crates, &bounded).into())
}

/// Everything the stop does once the tip is undone, as one item: the synced
/// artifacts, the check (`checked` alone at Phases 1 to 5; nothing at Phase 7,
/// whose bump and subject check already ran ahead of the poll and whose check
/// the detached job already ran), integrity whole — the artifacts again,
/// everything outside the staged set unchanged, and the bump's own two files
/// still as it wrote them — and then the staged set itself, the changes
/// within what this phase stages, which at Phase 7 carries the bump the
/// editing set never admits.
///
/// Its answer stays the two it has always had — the staged set, or the
/// failure — because the third ending a stop can reach is decided before this
/// is ever called: at Phase 7 the gate has already answered `gate_commit` that
/// it settled, and a gate that has not settled never reaches here at all.
///
/// It is one item because every failure in it is a failure the undo has
/// already happened for: `gate_commit` hands this call's `Err` to
/// `restore_tip`, which is the one place the restore is reached. The
/// integrity claims are this item's because answering with a staged set where
/// `synced_artifacts_match`, `outside_policy_clean` or `bumped_files_untouched`
/// would have failed is what would make each of them false, and that answer
/// is made here. Neither the bump nor the subject-version check is: the bump
/// runs once, in `gate_job::start`, before this is ever reached, and the
/// subject-version check runs in `gate_commit`, ahead of the poll and so
/// ahead of this call too — which is why the commit message this item still
/// takes goes unread: nothing left inside it needs the subject.
#[implements(
    spec::TheStopStagesExactlyTheStagedSet,
    spec::SyncedArtifactsMustMatchAtTheStop,
    spec::ChangesOutsideTheStagedSetRefuseTheStop,
    spec::TheBumpedRootFilesMustStillEqualWhatTheBumpWrote,
)]
fn after_undo(project: &Project, phase: Phase, input: &HookInput, _message: &str, plan: &CommitPlan) -> Result<Vec<PathBuf>, PhaseError> {
    synced_artifacts_match(project)?;
    let written = settled_writes(project, phase, input, plan)?;
    synced_artifacts_match(project)?;
    outside_policy_clean(project, phase, &plan.crates)?;
    bumped_files_untouched(project, &written)?;
    changed_within(project, &staged_paths(project, phase, &plan.crates)?)
}

/// What the hook wrote before the check that settled this stop, as one
/// decision over the phase: at Phases 1 to 5 nothing, and then the inline
/// check, exactly as it always ran; at Phase 7 neither, because
/// `gate_job::start` bumped before it spawned and the detached job has already
/// run the check `gate_commit` read a settled `Done` from — so the bytes the
/// bump wrote are read back from the running record that carries them.
///
/// Reading them back rather than recomputing them is what `Cargo.lock`
/// forces: nothing short of running `cargo update` again derives what it must
/// contain, and comparing the working tree's lock to itself proves nothing.
#[implements(
    spec::APhaseSevenStopActsOnThePollsAnswerWhileEveryOtherPhaseChecksInline,
    spec::TheBumpedRootFilesMustStillEqualWhatTheBumpWrote,
)]
fn settled_writes(project: &Project, phase: Phase, input: &HookInput, plan: &CommitPlan) -> Result<Vec<(PathBuf, Vec<u8>)>, PhaseError> {
    match phase {
        Phase::Seven => recorded_writes(project, &plan.crates.slice),
        Phase::One | Phase::Two | Phase::Three | Phase::Four | Phase::Five => inline_check(project, phase, input, plan),
    }
}

/// The bump's two root files as the running record carries them — captured by
/// `gate_job::running_record` once `gate_job::start` had bumped, and read back
/// here rather than recomputed at the stop that finally reads `Done`.
#[implements(spec::TheBumpedRootFilesMustStillEqualWhatTheBumpWrote)]
fn recorded_writes(project: &Project, slice: &str) -> Result<Vec<(PathBuf, Vec<u8>)>, PhaseError> {
    let record = gate_job::read_record(project, slice)?.ok_or_else(|| format!("no gate job is recorded for {slice} in this checkout, so nothing names what the bump wrote"))?;
    let gate_job::JobRecord::Running { version_files, .. } = record;
    Ok(version_files)
}

/// The phase's check, run here and blocked on: the path every phase but the
/// seventh still takes, unchanged. Nothing is written before it — Phases 1 to
/// 5 commit no release — so there is nothing to hold the integrity pass to
/// afterward.
#[implements(spec::ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll)]
fn inline_check(project: &Project, phase: Phase, input: &HookInput, plan: &CommitPlan) -> Result<Vec<(PathBuf, Vec<u8>)>, PhaseError> {
    checked(project, phase, &plan.crates, &input.agent_id)?;
    Ok(Vec::new())
}

/// The branch tip as it reads, from one `git log -1`: the hash the undo and
/// the restore name, the subject whose tag `tag_of` reads, and the body the
/// `Lid-Rs-*` trailers are in.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct Tip {
    /// The commit's hash.
    pub hash: String,
    /// Its subject line.
    pub subject: String,
    /// Its body: everything after the subject, the trailer block included.
    pub body: String,
}

/// The branch tip, or none in a repository with no commit. The one read of
/// the commit, so the decision over it re-reads none of it — `on_the_trunk`
/// asks git one further question, about the hash and not about the commit's
/// content.
#[implements(
    spec::AReplacedTipsSubjectTagNamesThisPhase,
    spec::AReplacedTipCarriesTheHooksPhaseTrailerForThisPhase,
    spec::ATipReachableFromMainIsNeverReplaced,
)]
pub fn tip(project: &Project) -> Result<Option<Tip>, PhaseError> {
    let output = project
        .git()?
        .args(["log", "-1", "--format=%H%x00%s%x00%b"])
        .output()
        .map_err(|e| format!("running git log: {e}"))?;
    if !output.status.success() {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut fields = text.splitn(3, '\0');
    let hash = fields.next().unwrap_or_default().to_string();
    let subject = fields.next().unwrap_or_default().to_string();
    let body = fields.next().unwrap_or_default().trim_end().to_string();
    Ok(Some(Tip { hash, subject, body }))
}

/// One trailer's value in a commit body: the last line beginning `<key>: `,
/// trimmed — the last, because the trailer block ends the body — or none for
/// a body that carries no such line.
#[implements(
    spec::AReplacedTipCarriesTheHooksPhaseTrailerForThisPhase,
    spec::LidRsReworksIsOneMoreThanTheReplacedCommitsValueAndZeroWhenNothingIsReplaced,
)]
pub fn trailer_of(body: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}: ");
    body.lines().rev().find_map(|line| line.strip_prefix(prefix.as_str())).map(|value| value.trim().to_string())
}

/// Whether a commit is reachable from `main`: `git merge-base --is-ancestor
/// <commit> main`, true on exit 0 and false on anything else — so a
/// repository with no `main` answers false, a ref that does not exist
/// reaching nothing, and the two trailer conditions carry the decision there.
#[implements(spec::ATipReachableFromMainIsNeverReplaced)]
pub fn on_the_trunk(project: &Project, commit: &str) -> Result<bool, PhaseError> {
    let output = project
        .git()?
        .args(["merge-base", "--is-ancestor", commit, "main"])
        .output()
        .map_err(|e| format!("running git merge-base --is-ancestor: {e}"))?;
    Ok(output.status.success())
}

/// What a stop replacing the branch tip needs from it.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct Replaced {
    /// The commit being replaced, as `tip` read it: its hash for the undo and
    /// the restore, its subject and body for the message the restore
    /// re-commits.
    pub commit: Tip,
    /// The agents its `Lid-Rs-Agent` names, in the order they worked.
    pub agents: Vec<String>,
    /// The counts its trailers carry.
    pub tally: tally::Tally,
    /// How many commits it already replaced.
    pub reworks: u32,
}

impl Replaced {
    /// The record a replacement needs, built from one `Tip` through
    /// `trailer_of` and `tally::from_trailers`, whose failure is this one's.
    /// An absent `Lid-Rs-Reworks` is zero, because every phase commit made
    /// before that trailer existed carries none and reading its absence as
    /// anything else would refuse to rework them; an absent `Lid-Rs-Agent` or
    /// count line is not, and fails naming the line, since a commit the hook
    /// wrote carried the lines of its day.
    #[implements(
        spec::ATrailerLineTheRendererCouldNotHaveWrittenFailsNamingTheLine,
        spec::LidRsReworksIsOneMoreThanTheReplacedCommitsValueAndZeroWhenNothingIsReplaced,
    )]
    pub fn of(tip: Tip) -> Result<Self, PhaseError> {
        let tally = tally::from_trailers(&tip.body)?;
        let agents = trailer_of(&tip.body, "Lid-Rs-Agent")
            .ok_or_else(|| format!("no `Lid-Rs-Agent` trailer in the commit it must carry: {:?}", tip.body))?
            .split(", ")
            .map(str::to_string)
            .collect();
        let reworks = match trailer_of(&tip.body, "Lid-Rs-Reworks") {
            None => 0,
            Some(value) => value.parse().map_err(|_| format!("`Lid-Rs-Reworks` is not a number: {value:?}"))?,
        };
        Ok(Self { commit: tip, agents, tally, reworks })
    }

    /// The `Lid-Rs-Reworks` the commit about to be made carries: one more
    /// than the replaced commit's own value, and zero when nothing is
    /// replaced. The trailer's whole arithmetic in one place, so
    /// `tally::trailers` is handed the number rather than the record.
    #[implements(spec::LidRsReworksIsOneMoreThanTheReplacedCommitsValueAndZeroWhenNothingIsReplaced)]
    pub fn next_reworks(replaced: Option<&Self>) -> u32 {
        replaced.map_or(0, |replaced| replaced.reworks + 1)
    }
}

/// The tip this phase may replace: the branch tip when its subject carries
/// this phase's tag, when its body carries a `Lid-Rs-Phase` trailer naming
/// this phase — the hook's own signature, which no agent holds the git to
/// write — and when `on_the_trunk` finds it unreachable from `main`, a commit
/// the trunk holds never being this branch's to replace. The three are
/// separate rules and fail independently: a `phase 7:` commit a human wrote
/// when the watchdog killed a gate carries the tag and no trailer, and is
/// exactly the commit that must not be swallowed. A tip failing any of them
/// is left where it is and the stop commits on top of it, as a first
/// attempt's stop does. The slice is the branch's, so no subject field is
/// parsed for it.
#[implements(
    spec::AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt,
    spec::AReplacedTipsSubjectTagNamesThisPhase,
    spec::AReplacedTipCarriesTheHooksPhaseTrailerForThisPhase,
    spec::ATipReachableFromMainIsNeverReplaced,
)]
pub fn replaced_tip(project: &Project, phase: Phase) -> Result<Option<Replaced>, PhaseError> {
    let Some(tip) = tip(project)? else { return Ok(None) };
    let tagged = matches!(tag_of(&tip.subject), Tag::Checked(tagged) if tagged == phase);
    let phase_trailer = trailer_of(&tip.body, "Lid-Rs-Phase");
    let trailered = phase_trailer.as_deref() == Some(policy::number_of(phase).to_string().as_str());
    if !tagged || !trailered || on_the_trunk(project, &tip.hash)? {
        return Ok(None);
    }
    Replaced::of(tip).map(Some)
}

/// The undo: nothing when nothing is replaceable — which is where the "was
/// anything replaced" decision lives, so its caller holds none — otherwise
/// `git reset --soft HEAD~1`. The commit stops being a commit and every
/// change it carried stays in the index, so the replacement carries both
/// rounds, the manifest at `HEAD` is the one below the release, and the gate
/// base is the gate below the one being replaced.
#[implements(
    spec::AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt,
    spec::TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt,
    spec::AReworkedGateDiffsAgainstTheGateBelowTheReplacedCommit,
    spec::AReworkedPhaseSevenBumpsToTheVersionTheReplacedCommitCarried,
)]
pub fn undo_tip(project: &Project, replaced: Option<&Replaced>) -> Result<(), PhaseError> {
    match replaced {
        None => Ok(()),
        Some(_) => Ok(crate::project::capture(project.git()?.args(["reset", "--soft", "HEAD~1"])).map(|_| ())?),
    }
}

#[implements(
    spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore,
    spec::ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged,
)]
/// Whether `replaced` is a tip this checkout's own gate job already
/// committed under an unchanged message and a clean checkout.
fn already_committed(project: &Project, replaced: Option<&Replaced>, message: &str, slice: &str) -> Result<Option<String>, PhaseError> {
    match replaced {
        None => Ok(None),
        Some(replaced) => Ok(is_a_repeat(project, replaced, message, slice)?.then(|| replaced.commit.hash.clone())),
    }
}

#[implements(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
/// Whether the checkout is clean, the message's first line matches the
/// tip's, and the running record names the tip's parent, all at once.
fn is_a_repeat(project: &Project, replaced: &Replaced, message: &str, slice: &str) -> Result<bool, PhaseError> {
    Ok(integrity::checkout_is_clean(project)?
        && ending::subject_of(message) == tip_first_line(project, &replaced.commit.hash)?
        && record_names_this_tips_parent(project, replaced, slice)?)
}

#[implements(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
/// The first line of `hash`'s own commit message, read from `%B` and not
/// `%s`, the same extraction `ending::subject_of` gives the agent's own
/// proposed message.
fn tip_first_line(project: &Project, hash: &str) -> Result<String, PhaseError> {
    let body = crate::project::capture(project.git()?.args(["log", "-1", "--format=%B", hash]))?;
    Ok(ending::subject_of(&body).to_string())
}

#[implements(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
/// `hash`'s own parent, `git rev-parse {hash}^`.
fn parent_hash(project: &Project, hash: &str) -> Result<String, PhaseError> {
    Ok(crate::project::capture(project.git()?.args(["rev-parse", &format!("{hash}^")])).map(|out| out.trim().to_string())?)
}

#[implements(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
/// Whether this checkout's running gate-job record names `replaced`'s
/// own parent as its key's head.
fn record_names_this_tips_parent(project: &Project, replaced: &Replaced, slice: &str) -> Result<bool, PhaseError> {
    let parent = parent_hash(project, &replaced.commit.hash)?;
    Ok(gate_job::read_record(project, slice)?.is_some_and(|gate_job::JobRecord::Running { key, .. }| key.head == parent))
}

/// The undo's other half, run when any failure after the undo turns the stop
/// into a refusal: nothing when nothing was replaced; otherwise the attempt
/// re-created from the replaced commit's own tree object — `git commit-tree
/// <hash>^{tree} -p <hash>^ -F <message>` with the subject and body the `Tip`
/// holds, then `git update-ref HEAD <new>`. Naming the stored tree is what
/// makes it exact: a commit of the index would fold this round's staged edits
/// into the attempt and call the result the attempt. The tip comes back as
/// the same tree and the same record under a new hash, this round's edits
/// stay where the failure left them, and the next stop finds an attempt to
/// replace rather than stacking after all.
#[implements(spec::ARefusedStopRestoresTheUndoneAttemptFromTheReplacedCommitsTree)]
pub fn restore_tip(project: &Project, replaced: Option<&Replaced>) -> Result<(), PhaseError> {
    match replaced {
        None => Ok(()),
        Some(replaced) => {
            let hash = &replaced.commit.hash;
            let message = format!("{}\n\n{}", replaced.commit.subject, replaced.commit.body);
            let file = project.target_directory()?.join("lid-rs/restore-message");
            let parent = file.parent().ok_or("no target directory".to_string())?;
            std::fs::create_dir_all(parent).map_err(|e| format!("creating {}: {e}", parent.display()))?;
            std::fs::write(&file, &message).map_err(|e| format!("writing {}: {e}", file.display()))?;
            let restored = crate::project::capture(
                project.git()?.args(["commit-tree", &format!("{hash}^{{tree}}"), "-p", &format!("{hash}^"), "-F"]).arg(&file),
            )?;
            Ok(crate::project::capture(project.git()?.args(["update-ref", "HEAD", restored.trim()])).map(|_| ())?)
        }
    }
}

/// The Phase 7 stop's bump: the root manifest as committed at `HEAD` — never
/// the working tree's, so a refused stop's second bump writes the same
/// version — raised one patch level by `bump_patch_version`, written to the
/// working tree, and `Cargo.lock` brought into agreement with `cargo update
/// --workspace --offline`; the new version, read back from the text that was
/// written, so the join repeats no leaf's arithmetic.
#[implements(spec::PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead, spec::TheBumpUpdatesTheLockForTheMembersAloneOffline)]
pub fn bump_workspace_version(project: &Project) -> Result<String, PhaseError> {
    let bumped = bump_patch_version(&manifest_at_head(project)?)?;
    write_root_manifest(project, &bumped)?;
    update_lock_offline(project)?;
    version_line(&bumped).map(|(_, version)| version)
}

/// The workspace root's `Cargo.toml` as committed at `HEAD` — `git show
/// HEAD:./Cargo.toml` — and never the working tree's, which a refused stop's
/// earlier bump has already raised. The `./` is what makes the path the
/// workspace root's: `Project::git` runs at that root, and a bare
/// `HEAD:Cargo.toml` is relative to the repository's, which need not be the
/// same directory.
#[implements(spec::PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead)]
fn manifest_at_head(project: &Project) -> Result<String, PhaseError> {
    Ok(crate::project::capture(project.git()?.args(["show", "HEAD:./Cargo.toml"]))?)
}

/// Writes `manifest` over the workspace root's `Cargo.toml` in the working
/// tree — the one file the bump edits.
#[implements(spec::PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead)]
fn write_root_manifest(project: &Project, manifest: &str) -> Result<(), PhaseError> {
    let path = project.root()?.join("Cargo.toml");
    Ok(std::fs::write(&path, manifest).map_err(|e| format!("writing {}: {e}", path.display()))?)
}

/// `cargo update --workspace --offline`: `Cargo.lock` brought to the members'
/// new version and nothing wider — no third-party entry moves, and no index is
/// consulted.
#[implements(spec::TheBumpUpdatesTheLockForTheMembersAloneOffline)]
fn update_lock_offline(project: &Project) -> Result<(), PhaseError> {
    Ok(crate::project::capture(project.cargo()?.args(["update", "--workspace", "--offline"])).map(|_| ())?)
}

/// The manifest text with its `[workspace.package]` version line raised one
/// patch level and no other line touched: `version_line` locates, `next_patch`
/// raises, and `with_value_on_line` splices that line alone back; the failure
/// of either is this one's, naming what was looked for.
#[implements(
    spec::PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead,
    spec::TheVersionLineIsTheFirstUnderWorkspacePackageBeforeTheNextTable,
    spec::AManifestTheBumpCannotReadFailsNamingWhatItLookedFor,
)]
pub fn bump_patch_version(manifest: &str) -> Result<String, PhaseError> {
    let (index, version) = version_line(manifest)?;
    Ok(with_value_on_line(manifest, index, &version, &next_patch(&version)?))
}

/// `manifest` with, on line `index` alone, the first `from` replaced by `to`,
/// and every other byte — every other line, and each line's ending — as it
/// was: the splice that keeps the bump to one line. A splice that ignored
/// `index` would patch a later table's `version` that `version_line` had
/// correctly passed over, so the version-line rule is this leaf's too.
#[implements(spec::PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead, spec::TheVersionLineIsTheFirstUnderWorkspacePackageBeforeTheNextTable)]
fn with_value_on_line(manifest: &str, index: usize, from: &str, to: &str) -> String {
    manifest
        .split_inclusive('\n')
        .enumerate()
        .map(|(at, line)| if at == index { line.replacen(from, to, 1) } else { line.to_string() })
        .collect()
}

/// The version line of a root manifest: the index of the first line beginning
/// `version = "` after the `[workspace.package]` header and before the next
/// line beginning `[`, and its quoted value — so a later table's `version` is
/// never the one patched; a failure names what was looked for, the header or
/// the line.
#[implements(spec::TheVersionLineIsTheFirstUnderWorkspacePackageBeforeTheNextTable, spec::AManifestTheBumpCannotReadFailsNamingWhatItLookedFor)]
pub fn version_line(manifest: &str) -> Result<(usize, String), PhaseError> {
    first_version_line(manifest, workspace_package_table(manifest)?)
}

/// The index of the line that is the `[workspace.package]` header; a manifest
/// holding no such line fails naming the header it looked for.
#[implements(spec::TheVersionLineIsTheFirstUnderWorkspacePackageBeforeTheNextTable, spec::AManifestTheBumpCannotReadFailsNamingWhatItLookedFor)]
fn workspace_package_table(manifest: &str) -> Result<usize, PhaseError> {
    Ok(manifest
        .lines()
        .position(|line| line.trim() == WORKSPACE_PACKAGE_HEADER)
        .ok_or_else(|| format!("no `{WORKSPACE_PACKAGE_HEADER}` header in the root manifest: nothing to raise the version of"))?)
}

/// The first line after line `after` that begins `version = "`, stopping at
/// the next line beginning `[` — the header that ends the table — with its
/// index and its quoted value; a table that ends without one fails naming the
/// line it looked for, so a later table's `version` is never the answer.
#[implements(spec::TheVersionLineIsTheFirstUnderWorkspacePackageBeforeTheNextTable, spec::AManifestTheBumpCannotReadFailsNamingWhatItLookedFor)]
fn first_version_line(manifest: &str, after: usize) -> Result<(usize, String), PhaseError> {
    Ok(manifest
        .lines()
        .enumerate()
        .skip(after + 1)
        .take_while(|(_, line)| !line.starts_with('['))
        .find_map(|(index, line)| line.strip_prefix(VERSION_PREFIX).map(|rest| (index, rest.split('"').next().unwrap_or("").to_string())))
        .ok_or_else(|| format!("no `{VERSION_PREFIX}` line under `{WORKSPACE_PACKAGE_HEADER}` before the next table: nothing to raise"))?)
}

/// Three dot-separated numbers with the last raised by one; anything else is
/// a failure naming the value.
#[implements(spec::PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead, spec::AManifestTheBumpCannotReadFailsNamingWhatItLookedFor)]
pub fn next_patch(version: &str) -> Result<String, PhaseError> {
    let numbers: Result<Vec<u64>, _> = version.split('.').map(str::parse).collect();
    match numbers.ok().as_deref() {
        Some([major, minor, patch]) => Ok(format!("{major}.{minor}.{}", patch + 1)),
        Some(_) | None => Err(format!("`{version}` is not three dot-separated numbers, so it has no patch level to raise").into()),
    }
}

/// The `<version>` field of a `phase 7: <version>: <what and why>` subject —
/// what stands between the tag's colon and the next — or none when the
/// subject has no such field; the hook compares it against
/// `version_the_bump_will_write`'s answer, before the poll and so before the
/// bump itself.
#[implements(spec::APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll)]
pub fn subject_version(subject: &str) -> Option<String> {
    let (_, after_tag) = subject.split_once(':')?;
    after_tag.split_once(':').map(|(version, _)| version.trim().to_string())
}

/// The phase's check, tallied, in a fresh process of this binary so its
/// output is captured whole (the gate's engines write to stdout, which is
/// this hook's channel to Claude Code); a failure becomes the refusal
/// [`synchronous_refusal`] composes from the bounded capture, naming the
/// permitted paths of both the slice's crates.
#[implements(spec::ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll)]
fn checked(project: &Project, phase: Phase, crates: &SliceCrates, agent: &str) -> Result<(), PhaseError> {
    tally::record(project, agent, Event::StopCheck)?;
    let n = policy::number_of(phase).to_string();
    let output = self_command()?
        .args(["phase-check", &n, "--slice", &crates.slice])
        .current_dir(project.root()?)
        .output()
        .map_err(|e| format!("running phase-check {n}: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    Ok(output.status.success().then_some(()).ok_or_else(|| synchronous_refusal(project, phase, crates, text.trim()))?)
}

/// What a failing synchronous check refuses with: the capture bounded through
/// the keyless [`gate_job::bounded_text`] first, then the refusal composed
/// from that bounded text — the order [`poll_refusal`] already keeps with the
/// keyed `gate_job::bounded_output`, at the one channel that has no key.
///
/// A leaf of its own rather than a bound written inline at [`checked`]'s last
/// line, because `checked` takes no text: it spawns the subprocess and builds
/// the capture itself, so a fixture has no seam to drive the bound through
/// without one. This is that seam, and it is driven with a string built for
/// the purpose, exactly as `poll_refusal` is driven with an `output` rather
/// than a real detached child.
#[implements(spec::ASynchronousChecksFailureReachesRefusalForThroughTheKeylessBound)]
fn synchronous_refusal(project: &Project, phase: Phase, crates: &SliceCrates, text: &str) -> String {
    refusal_for(project, phase, crates, &gate_job::bounded_text(text))
}

/// This binary, to run a subcommand in a fresh process. Under `cargo test`
/// the running executable is the test binary, so the checkout's binary is
/// run through cargo instead.
fn self_command() -> Result<std::process::Command, String> {
    let exe = std::env::current_exe().map_err(|e| format!("locating this binary: {e}"))?;
    if exe.file_name().is_some_and(|name| name == "cargo-lid-rs") {
        Ok(std::process::Command::new(&exe))
    } else {
        Ok(checkout_command())
    }
}

/// `cargo run -p cargo-lid-rs --` in the checkout this binary was built from.
fn checkout_command() -> std::process::Command {
    let mut command = crate::project::cargo_command();
    command.args(["run", "-q", "--manifest-path", concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"), "--"]);
    command
}

/// The commit itself, with the trailers of the tally the commit carries: this
/// agent's counts merged with the replaced commit's, the agents whose work it
/// carries, and how many commits it replaces. Each of the three is answered
/// before it is handed here, so this holds no decision about whether anything
/// was replaced.
fn commit_now(project: &Project, phase: Phase, input: &HookInput, message: &str, changed: &[PathBuf], replaced: Option<&Replaced>) -> Result<String, String> {
    let merged = tally::merged(replaced, &tally::load(project, &input.agent_id)?, &input.agent_id);
    let trailers = tally::trailers(&merged, phase, &tally::agents(replaced, &input.agent_id), Replaced::next_reworks(replaced));
    let paths: Vec<&Path> = changed.iter().map(PathBuf::as_path).collect();
    stage_and_commit(project, &paths, message, &trailers).map_err(String::from)
}

/// Clippy over the workspace, captured: the output, or "clean".
fn clippy_output(project: &Project) -> Result<String, String> {
    let output = project
        .cargo()?
        .args(["clippy", "--all-targets", "--", "-D", "warnings"])
        .output()
        .map_err(|e| format!("running cargo clippy: {e}"))?;
    let text: Vec<&str> = std::str::from_utf8(&output.stderr)
        .unwrap_or("")
        .lines()
        .filter(|line| !is_progress(line))
        .collect();
    Ok(clippy_verdict(output.status, &text.join("\n")))
}

/// What the agent is told: "clean" on success, else the diagnostics bounded
/// through the keyless [`gate_job::bounded_text`] rather than handed over
/// whole. This channel answers on *every* edit, so the cascade that is fixing
/// a break re-delivers that break's own diagnostics on each edit inside it —
/// an unbounded capture spends the agent's context fastest exactly where the
/// fix needs the most room.
#[implements(spec::ClippyVerdictsFailureIsBoundedTheSameWayOnEveryEdit)]
fn clippy_verdict(status: std::process::ExitStatus, diagnostics: &str) -> String {
    if status.success() { "cargo clippy: clean".to_string() } else { gate_job::bounded_text(diagnostics) }
}

/// Cargo's progress lines, which carry no diagnostic.
fn is_progress(line: &str) -> bool {
    let trimmed = line.trim_start();
    ["Checking ", "Compiling ", "Finished ", "Blocking ", "Downloaded ", "Downloading ", "Locking ", "Updating "]
        .iter()
        .any(|prefix| trimmed.starts_with(prefix))
}

/// The `lld-review` slice's checks over one slice's LLD, as a step: the
/// failures rendered whole, so the human sees every one rather than the
/// first.
fn lld_checks(project: &Project, slice: &str) -> Result<(), String> {
    let lld = crate::lld_review::Lld::read(project, slice)?;
    Ok(crate::lld_review::report(&crate::lld_review::check_all(project, &lld)?)?)
}

/// Runs a phase's check: its plan, executed in order. The plan is built from
/// the workspace's own gate steps as `policy::gate_extra` reads them — the
/// one place the value is read, so a `gate_extra` the tool cannot read fails
/// here, at whichever phase is running, before any step runs.
pub fn check(project: &Project, phase: Phase, slice: Option<&str>) -> Result<(), String> {
    execute(project, slice, &plan(phase, &project.publishing_members(), &policy::gate_extra(project)?))
}

/// A phase's steps, in order, as data. `publishing` names the packages
/// `cargo package` runs for at phase 7, and `extra` the workspace's own
/// steps, which follow the floor there in the order configured.
///
/// Phase 2's forced-edit step is appended after its build, not before it: a
/// tree that will not compile stops at `Step::Check`, where the agent reads
/// the compiler's own check-14 message naming the identifier it expects —
/// which is more actionable than anything the forced-edit rule can say about a
/// line it can only classify as shaped-right or not.
#[implements(
    spec::PhaseOneChecksTheDocs,
    spec::PhaseTwoChecksTheClaimsBuild,
    spec::WarningsDoNotFailPhaseTwosCheck,
    spec::PhasesThreeAndFourCheckTheSkeletonTypeChecks,
    spec::PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish,
    spec::TheExtraStepsFollowTheMutationStepInTheOrderConfigured,
    spec::TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor,
    spec::TheShapeStepRunsImmediatelyBeforeTheConformStepInThePhaseSevenFloor,
    spec::TheConformStepRunsImmediatelyBeforeTheRuntimeStepInThePhaseSevenFloor,
    spec::TheRuntimeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor,
    spec::TheFreeMarksStepRunsImmediatelyAfterLibTestsInThePhaseSevenFloor,
    spec::TheMarkCountsStepRunsImmediatelyAfterTheFreeMarksStepInThePhaseSevenFloor,
    spec::TheShapeCountsStepRunsImmediatelyAfterTheMarkCountsStepInThePhaseSevenFloor,
    spec::TheConformCountsStepRunsImmediatelyAfterTheShapeCountsStepInThePhaseSevenFloor,
    spec::PhaseTwosPlanIsTheCheckThenTheForcedEditsStep,
)]
pub fn plan(phase: Phase, publishing: &[String], extra: &[Vec<String>]) -> Vec<Step> {
    match phase {
        Phase::One => vec![Step::LldChecks, Step::Doc, Step::DocTests],
        Phase::Two => vec![Step::Check, Step::ForcedEdits],
        Phase::Three | Phase::Four => vec![Step::Check],
        Phase::Five => vec![Step::Red],
        Phase::Seven => gate(publishing, extra),
    }
}

/// README §4.5 in order, beginning with the LLD checks — then the cargo
/// steps, with the shape pass immediately before the conformance pass, the
/// conformance pass immediately before the runtime pass, the runtime pass
/// immediately before the regen step and the regen step immediately before
/// the library tests, then the free-mark ratchet immediately after the
/// library tests, the mark-count ratchet immediately after that, the
/// shape-finding ratchet immediately after that and the
/// conformance-finding ratchet immediately after that, then, only when the
/// workspace has a publishing member, one `cargo package` naming all of them
/// at once, then the two library steps — and after that floor, one
/// `Step::Extra` per entry of `extra`, in the order configured.
///
/// A workspace that publishes nothing gets no `Step::Package` at all, rather
/// than one naming no member: `args_of` flattens an empty name list into a bare
/// `cargo package`, which packages every member — the opposite of the step's own
/// meaning, and something `publish = false` cannot rescue, since `cargo package`
/// does not honour it.
#[implements(
    spec::PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish,
    spec::AGateWithNothingToPackageNamesNoPackageStep,
    spec::TheExtraStepsFollowTheMutationStepInTheOrderConfigured,
    spec::TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor,
    spec::TheShapeStepRunsImmediatelyBeforeTheConformStepInThePhaseSevenFloor,
    spec::TheConformStepRunsImmediatelyBeforeTheRuntimeStepInThePhaseSevenFloor,
    spec::TheRuntimeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor,
    spec::TheFreeMarksStepRunsImmediatelyAfterLibTestsInThePhaseSevenFloor,
    spec::TheMarkCountsStepRunsImmediatelyAfterTheFreeMarksStepInThePhaseSevenFloor,
    spec::TheShapeCountsStepRunsImmediatelyAfterTheMarkCountsStepInThePhaseSevenFloor,
    spec::TheConformCountsStepRunsImmediatelyAfterTheShapeCountsStepInThePhaseSevenFloor,
)]
fn gate(publishing: &[String], extra: &[Vec<String>]) -> Vec<Step> {
    [
        Step::LldChecks,
        Step::Check,
        Step::Clippy,
        Step::Doc,
        Step::DocTests,
        Step::Shape,
        Step::Conform,
        Step::Runtime,
        Step::Regen,
        Step::LibTests,
        Step::FreeMarks,
        Step::MarkCounts,
        Step::ShapeCounts,
        Step::ConformCounts,
    ]
    .into_iter()
    .chain((!publishing.is_empty()).then(|| Step::Package(publishing.to_vec())))
    .chain([Step::SyncCheck, Step::Mutants])
    .chain(extra.iter().cloned().map(Step::Extra))
    .collect()
}

/// Runs steps in order against the project; the first failure is the
/// result, naming its step, and no later step runs.
pub fn execute(project: &Project, slice: Option<&str>, steps: &[Step]) -> Result<(), String> {
    Ok(execute_with(steps, |step| run_step(project, slice, step))?)
}

/// `execute` over any runner: the first failure is the result and no later
/// step runs.
#[implements(spec::ACheckStopsAtTheFirstFailingStep)]
fn execute_with(steps: &[Step], mut run: impl FnMut(&Step) -> Result<(), PhaseError>) -> Result<(), PhaseError> {
    steps.iter().try_for_each(|step| run(step).map_err(|e| format!("{step:?} failed: {}", String::from(e)).into()))
}

/// Runs one step: one dispatch over the closed set. The red run needs a
/// slice; without one it fails naming the branch convention, and so does the
/// forced-edit check, which takes the slice the same way and resolves its own
/// crates and code when it runs rather than carrying either on the variant.
/// `Check` denies no lint, so a workspace that builds with warnings passes it.
/// The mutation step is the one whose argument is not data: its base is
/// resolved when the step runs, and it is the gate's — the last gate commit, or
/// the merge base with `main` — never the trunk. An extra step carries its
/// entry as data and `extra_step` runs it. The two steps that run the
/// workspace's lib test binaries, `Regen` and `LibTests`, carry the manifest's
/// `min_inputs` into the child as `policy::min_inputs_env` answers it, resolved
/// when they run; every other cargo step carries no variable but its own. The
/// free-mark step runs the ratchet in-process through `free_marks_step`, the
/// mark-count step runs its own through `mark_counts_step`, the
/// shape-counts step runs its own through `shape_counts_step`, and the
/// conform-counts step runs its own through `conform_counts_step`.
#[implements(
    spec::PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish,
    spec::WarningsDoNotFailPhaseTwosCheck,
    spec::TheSliceComesFromTheBranchName,
    spec::TheGatesMutationStepDiffsAgainstTheGateCommit,
    spec::AnExtraStepRunsItsEntryAsAProgramAtTheWorkspaceRootThroughNoShell,
    spec::AnExtraStepThatExitsNonZeroOrCannotRunFailsTheGateNamingTheEntry,
    spec::TheForcedEditsStepTakesTheSliceAndCallsForcedEditsAccountFor,
    spec::TheMissingSliceFailureNamesTheConventionAndNoPhase,
    spec::TheShapeStepRunsTheShapeReportOverTheProject,
    spec::TheMinInputsSettingIsPassedToStepRegenAndStepLibTests,
    spec::TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember,
    spec::TheMarkCountsStepRunsTheRatchetOverEveryLibraryMembersTraceDocument,
    spec::TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument,
    spec::TheConformStepRunsTheConformanceReportOverTheProject,
    spec::TheConformCountsStepRunsTheRatchetOverEveryLibraryMembersConformanceDocument,
    spec::TheRuntimeStepRunsTheRuntimeReportOverTheProject,
)]
fn run_step(project: &Project, slice: Option<&str>, step: &Step) -> Result<(), PhaseError> {
    match step {
        Step::Check | Step::Clippy | Step::DocTests | Step::Package(_) => cargo_step(project, &args_of(step), &[]).map_err(PhaseError::from),
        Step::Regen | Step::LibTests => {
            let (key, value) = policy::min_inputs_env(project)?;
            cargo_step(project, &args_of(step), &[(key, value.as_deref())]).map_err(PhaseError::from)
        }
        Step::Doc => {
            cargo_step(project, &args_of(step), &[("RUSTDOCFLAGS", Some("-D rustdoc::broken_intra_doc_links"))]).map_err(PhaseError::from)
        }
        Step::SyncCheck => sync::check(project).map_err(PhaseError::from),
        Step::Shape => crate::shape_report::report(project).map_err(PhaseError::from),
        Step::Conform => crate::conformance::report(project).map_err(PhaseError::from),
        Step::Runtime => crate::runtime::report(project).map_err(PhaseError::from),
        Step::FreeMarks => free_marks_step(project),
        Step::MarkCounts => mark_counts_step(project),
        Step::ShapeCounts => shape_counts_step(project),
        Step::ConformCounts => conform_counts_step(project),
        Step::Mutants => mutants::run(&["--diff-base".to_string(), mutation_base(project)?]).map_err(PhaseError::from),
        Step::Extra(entry) => extra_step(project, entry),
        Step::Red => check_red(project, slice.ok_or(NO_SLICE.to_string())?),
        Step::LldChecks => lld_checks(project, slice.ok_or(NO_SLICE.to_string())?).map_err(PhaseError::from),
        Step::ForcedEdits => policy::forced_edits_account_for(project, slice.ok_or(NO_SLICE.to_string())?),
    }
}

/// One extra entry run: the entry's first word as a program, the rest as its
/// arguments, at the workspace root and through no shell — so no quoting
/// grammar, word splitting, or variable expansion stands between the manifest
/// and the process. A non-zero exit or a program that cannot be run is the
/// failure, naming the entry and carrying the program's output: the two are
/// one answer, because a step that could not run is not a step that passed.
/// A malformed entry never reaches here — `policy::gate_extra` fails the
/// check before any step runs.
#[implements(
    spec::AnExtraStepRunsItsEntryAsAProgramAtTheWorkspaceRootThroughNoShell,
    spec::AnExtraStepThatExitsNonZeroOrCannotRunFailsTheGateNamingTheEntry,
)]
fn extra_step(project: &Project, entry: &[String]) -> Result<(), PhaseError> {
    let (program, arguments) = entry.split_first().expect("`policy::gate_extra` refuses an empty entry before any step runs");
    let output = std::process::Command::new(program)
        .args(arguments)
        .current_dir(project.root()?)
        .output()
        .map_err(|e| PhaseError::from(format!("running `{}`: {e}", entry.join(" "))))?;
    output.status.success().then_some(()).ok_or_else(|| {
        format!(
            "`{}` exited with {}:\n{}{}",
            entry.join(" "),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into()
    })
}

/// One step's cargo arguments as data, so what a step invokes is assertable
/// without invoking it: the seven cargo steps' lists, each carrying `--locked`
/// where cargo reads it — before the `--` that hands clippy, or the regen's own
/// test binary, its arguments — so the check builds from the lock the commit
/// carries; the doc step's
/// `--document-private-items`, so rustdoc reads the private items a slice's
/// claims mostly cite; the regen's, which is the lib-test step's own list with
/// `--`, `--ignored` and `regen` appended, so one invocation at the workspace
/// root writes every member's `docs/intent/trace.md` afresh; and the one `cargo
/// package` naming every member as a
/// `-p <name>` pair in a single argument vector — so the members resolve
/// against each other rather than each against a registry that holds no
/// unreleased sibling — with `--allow-dirty`. A step not run through `args_of`
/// at all — the library steps, the shape, conformance and runtime passes, the
/// free-mark, mark-count, shape-finding and conformance-counting ratchets, the
/// red run, the LLD checks, and an extra step, whose argument list is the
/// entry's own and invokes whatever the workspace named — answers with
/// nothing.
#[implements(
    spec::EveryCargoStepIsLocked,
    spec::TheDocStepDocumentsPrivateItems,
    spec::PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish,
)]
pub fn args_of(step: &Step) -> Vec<String> {
    match step {
        Step::Check => ["check", "--all-targets", "--locked"].map(String::from).to_vec(),
        Step::Clippy => ["clippy", "--all-targets", "--locked", "--", "-D", "warnings"].map(String::from).to_vec(),
        Step::Doc => ["doc", "--no-deps", "--document-private-items", "--locked"].map(String::from).to_vec(),
        Step::DocTests => ["test", "--doc", "--locked"].map(String::from).to_vec(),
        Step::Regen => ["test", "--lib", "--locked", "--", "--ignored", "regen"].map(String::from).to_vec(),
        Step::LibTests => ["test", "--lib", "--locked"].map(String::from).to_vec(),
        Step::Package(names) => ["package".to_string()]
            .into_iter()
            .chain(names.iter().flat_map(|name| ["-p".to_string(), name.clone()]))
            .chain(["--allow-dirty".to_string(), "--locked".to_string()])
            .collect(),
        Step::SyncCheck
        | Step::Shape
        | Step::Conform
        | Step::Runtime
        | Step::FreeMarks
        | Step::MarkCounts
        | Step::ShapeCounts
        | Step::ConformCounts
        | Step::Mutants
        | Step::Extra(_)
        | Step::Red
        | Step::LldChecks
        | Step::ForcedEdits => Vec::new(),
    }
}

/// The failure when a step needs the slice and none is known: Phase 5's red
/// run and Phase 2's forced-edits step both resolve the slice this way, so
/// the message names neither phase.
const NO_SLICE: &str = "needs a slice: the branch is not `lld/<slice>`, and no --slice <name> was given";

/// The phase 5 red run: the slice's claims, the red set among them — diffed
/// in the crate that holds the claims — its validations each run alone;
/// fails naming every unvalidated red-set claim and every green test.
#[implements(spec::AGreenValidationFailsTheRedCheck, spec::ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec)]
pub fn check_red(project: &Project, slice: &str) -> Result<(), PhaseError> {
    let registries = package_registries(project)?;
    let crates = SliceCrates::resolve(project, slice)?.map_err(|Refusal::Refusal { reason }| reason)?;
    let spec_file = policy::claims_file(project, &crates)?;
    let claims = require_claims(all_slice_claims(&registries, &spec_file), slice, &spec_file)?;
    let red = red_set(project, &spec_file, claims)?;
    let outcomes = run_validations(project, &registries, &red)?;
    red_verdict(&unvalidated(&red, &outcomes), &outcomes)
}

/// `phase-check`'s arguments: the phase number, then the slice and the job key
/// its flags name; any other flag is rejected by name.
#[implements(spec::TheSliceComesFromTheBranchName)]
fn parse_args(args: &[String]) -> Result<(Phase, Option<String>, Option<String>), PhaseError> {
    let (first, rest) = args.split_first().ok_or(PHASE_CHECK_USAGE.to_string())?;
    let phase = first
        .parse::<u8>()
        .map_err(|_| PhaseError::from(format!("`{first}` is not a phase number\n{PHASE_CHECK_USAGE}")))
        .and_then(Phase::try_from)?;
    let (slice, job_key) = slice_flag(rest)?;
    Ok((phase, slice, job_key))
}

/// The flags after the phase number, as one decision over the forms they come
/// in: the slice `--slice <name>` gives, and the job key `--job-key <hash>`
/// gives — which `gate_job::start` appends when it spawns the detached job and
/// no other caller ever writes, so every form a human or CI types answers with
/// no key. Anything else is rejected by name, and a flag given without its
/// value is rejected naming what it wanted.
#[implements(spec::TheSliceComesFromTheBranchName, spec::AnAbsentJobKeyRunsTheCheckInlineAndAPresentOneRunsTheJob)]
fn slice_flag(rest: &[String]) -> Result<(Option<String>, Option<String>), PhaseError> {
    match rest {
        [] => Ok((None, None)),
        [flag, name] if flag == "--slice" => Ok((Some(name.clone()), None)),
        [flag, hash] if flag == "--job-key" => Ok((None, Some(hash.clone()))),
        [slice, name, job, hash] if slice == "--slice" && job == "--job-key" => Ok((Some(name.clone()), Some(hash.clone()))),
        [flag] if flag == "--slice" => Err("--slice requires a name".to_string().into()),
        [flag] if flag == "--job-key" => Err("--job-key requires a hash".to_string().into()),
        [flag, ..] => Err(format!("unknown flag `{flag}` for phase-check; the flags are --slice <name> and --job-key <hash>").into()),
    }
}

/// The slice given, or the current branch's, or none — a detached `HEAD`
/// is on no branch and so names no slice.
#[implements(spec::TheSliceComesFromTheBranchName)]
pub fn resolve_slice(project: &Project, given: Option<String>) -> Result<Option<String>, PhaseError> {
    Ok(given.or(current_branch(project)?.and_then(|branch| slice_of_branch(&branch))))
}

/// The slice an `lld/<slice>` branch is for — everything after the prefix,
/// cut at the first `--` when there is one, since `lld/<slice>--<change>`
/// is a change to a delivered slice on its own branch — or none for any
/// other name.
#[implements(spec::TheSliceComesFromTheBranchName, spec::AChangeBranchNamesItsSliceBeforeTheDoubleDash)]
pub fn slice_of_branch(branch: &str) -> Option<String> {
    branch.strip_prefix("lld/").map(|name| name.split_once("--").map_or(name, |(slice, _)| slice).to_string())
}

/// The repository's current branch name, or none on a detached `HEAD`
/// (`symbolic-ref` exits non-zero there, quietly).
fn current_branch(project: &Project) -> Result<Option<String>, String> {
    let output = project
        .git()?
        .args(["symbolic-ref", "--quiet", "--short", "HEAD"])
        .output()
        .map_err(|e| format!("running git symbolic-ref: {e}"))?;
    Ok(output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_string()))
}

/// What the subject's `phase N:` prefix, if any, names.
pub fn tag_of(subject: &str) -> Tag {
    match phase_number(subject) {
        None => Tag::Untagged,
        Some(n) => Phase::try_from(n).map_or(Tag::Unchecked(n), Tag::Checked),
    }
}

/// The `N` of a `phase N:` prefix.
fn phase_number(subject: &str) -> Option<u8> {
    subject.strip_prefix("phase ")?.split_once(':')?.0.trim().parse().ok()
}

/// Runs one cargo command — `args_of`'s list for the step, under the
/// environment `with_environment` applies from `env` — its output captured
/// into the failure so the caller — a person, or a hook whose stdout is spoken
/// for — can show it. Decides nothing about the environment itself: a `None`
/// entry is `with_environment`'s to turn into a removal.
fn cargo_step(project: &Project, args: &[String], env: &[(&str, Option<&str>)]) -> Result<(), String> {
    let mut command = project.cargo()?;
    command.args(args);
    let output = with_environment(command, env).output().map_err(|e| format!("running cargo {}: {e}", args.join(" ")))?;
    output.status.success().then_some(()).ok_or_else(|| {
        format!(
            "cargo {} exited with {}:\n{}{}",
            args.join(" "),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// A command with `env` applied, one dispatch per entry: `(key, Some(value))`
/// sets the variable, `(key, None)` removes it, so an absent setting positively
/// clears whatever the parent process carried rather than leaving it
/// inherited. Reads no `Project`, only the command and the pairs it is handed,
/// and is checkable without spawning anything through `Command::get_envs`.
#[implements(spec::AnEnvironmentEntryWithAValueSetsTheVariable, spec::AnEnvironmentEntryWithNoValueRemovesTheVariable)]
fn with_environment(mut command: Command, env: &[(&str, Option<&str>)]) -> Command {
    for (key, value) in env {
        match value {
            Some(value) => command.env(key, value),
            None => command.env_remove(key),
        };
    }
    command
}

/// One slice's free-mark rise: the slice's own name, its free count as
/// committed at `HEAD`, and its free count in the working tree now — which
/// crate it belongs to is the caller's bookkeeping, not this value's.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct FreeMarkRise {
    /// The `## <slice>` heading's own trimmed name.
    pub slice: String,
    /// The slice's free count at `HEAD`, zero where `HEAD` holds no such
    /// section or no such document.
    pub committed: u32,
    /// The slice's free count in the working tree, strictly greater than
    /// `committed`.
    pub working: u32,
}

/// The free-mark step's own body: every library member's trace document,
/// workspace-relative as `policy::library_member_documents` answers it with
/// `policy::trace_document_path`, zipped against `Project::library_members` in
/// the order both share; each pair mapped through [`crate_free_mark_rises`];
/// the result sorted by crate name, so more than one risen crate prints in the
/// same order every run; and handed whole to [`free_marks_refusal`].
#[implements(spec::TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember)]
fn free_marks_step(project: &Project) -> Result<(), PhaseError> {
    let documents = policy::library_member_documents(project, policy::trace_document_path)?;
    let mut rises_by_crate = project
        .library_members()
        .into_iter()
        .zip(documents)
        .map(|(name, path)| crate_free_mark_rises(project, &path).map(|rises| (name, rises)))
        .collect::<Result<Vec<_>, PhaseError>>()?;
    rises_by_crate.sort_by(|(a, _), (b, _)| a.cmp(b));
    free_marks_refusal(&rises_by_crate, "free marks")
}

/// One crate's own rises: its trace document at `path` as committed at `HEAD`
/// (`policy::document_at_head`) and as it stands in the working tree
/// ([`working_document`]), each absent copy read as the empty document, both
/// parsed by [`free_marks_by_slice`] and compared by [`free_mark_rises`]. A file
/// absent at `HEAD`, a file absent from the working tree, and a slice absent
/// from either are one fact from here on, not three rules.
#[implements(spec::TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember)]
fn crate_free_mark_rises(project: &Project, path: &Path) -> Result<Vec<FreeMarkRise>, PhaseError> {
    let committed = policy::document_at_head(project, path)?.unwrap_or_default();
    let working = working_document(project, path)?.unwrap_or_default();
    Ok(free_mark_rises(&free_marks_by_slice(path, &committed)?, &free_marks_by_slice(path, &working)?))
}

/// The path's text in the working tree, `path` workspace-relative, or `None`
/// when nothing is there — a library member that never calls
/// `intent_graph!()` writes no trace document for the regen to have written,
/// so an absent copy is the empty document, the same answer
/// `policy::document_at_head` gives a path absent at `HEAD`, never a refusal.
#[implements(spec::AnAbsentWorkingCopyAnswersNoDocumentTheSameAsAnAbsentCommittedOne)]
fn working_document(project: &Project, path: &Path) -> Result<Option<String>, PhaseError> {
    Ok(std::fs::read_to_string(project.root()?.join(path)).ok())
}

/// One trace document's free count per `## <slice>` section, read from its
/// rendered text — the inverse of the trace ledger line's own shape. Composes
/// [`slice_sections`] and [`free_count_in_section`]; a text with no section
/// answers the empty map from zero iterations, with nothing special-cased. A
/// `BTreeMap`, so every later comparison and refusal reads slices in one order.
#[implements(spec::ASectionsFreeCountIsKeyedByItsOwnHeadingNeverThePreamble, spec::ADocumentWithNoSlicesAnswersTheEmptyFreeMarksMap)]
fn free_marks_by_slice(path: &Path, text: &str) -> Result<BTreeMap<String, u32>, PhaseError> {
    slice_sections(text)
        .into_iter()
        .map(|(slice, body)| free_count_in_section(path, &slice, &body).map(|free| (slice, free)))
        .collect()
}

/// `text` split at each line beginning `## ` into `(slice name, section body)`
/// pairs: the heading's own remainder, trimmed, is the name, and the body is
/// every line up to the next `## ` line or the text's end. Text before the
/// first `## ` line — the crate-wide preamble and its own `Claims: ` line —
/// belongs to no section and is never returned.
#[implements(spec::ASectionsFreeCountIsKeyedByItsOwnHeadingNeverThePreamble)]
fn slice_sections(text: &str) -> Vec<(String, String)> {
    format!("\n{text}")
        .split("\n## ")
        .skip(1)
        .map(|section| {
            let (heading, body) = section.split_once('\n').unwrap_or((section, ""));
            (heading.trim().to_string(), body.to_string())
        })
        .collect()
}

/// One section's free count: the first line of `body` beginning `Claims: `,
/// split on `", "` into three fields, the middle one stripped of its trailing
/// `" free"` and parsed as `u32`. Anything that does not invert the ledger
/// line's shape cleanly — no such line, other than three fields, a middle field
/// not ending `" free"`, a count that does not parse — is refused naming `path`
/// and `slice`, never read as zero.
#[implements(spec::AWellFormedClaimsLineAnswersItsSlicesFreeCount, spec::AMissingOrMalformedClaimsLineRefusesNamingTheFileAndSlice)]
fn free_count_in_section(path: &Path, slice: &str, body: &str) -> Result<u32, PhaseError> {
    body.lines()
        .find_map(|line| line.strip_prefix("Claims: "))
        .and_then(|ledger| <[&str; 3]>::try_from(ledger.split(", ").collect::<Vec<_>>()).ok())
        .and_then(|[_, free, _]| free.strip_suffix(" free")?.parse().ok())
        .ok_or_else(|| {
            format!(
                "{}: section `{slice}` has no well-formed `Claims: <n> controlled, <n> free, <n> total.` line to read its free count from",
                path.display()
            )
            .into()
        })
}

/// Every slice of `working` whose count is strictly greater than
/// `committed`'s count for it, a slice `committed` does not hold compared
/// against zero — one clause, walking `working` alone, since a slice that only
/// shrinks or disappears is never a rise. An unchanged or a fallen count is no
/// rise.
#[implements(
    spec::ASlicesFreeCountRisingFromTheCommittedMapIsARise,
    spec::ASliceAbsentFromTheCommittedMapIsComparedAgainstZero,
    spec::ACountEqualToOrBelowTheCommittedOneIsNoRise,
)]
fn free_mark_rises(committed: &BTreeMap<String, u32>, working: &BTreeMap<String, u32>) -> Vec<FreeMarkRise> {
    working
        .iter()
        .map(|(slice, &count)| FreeMarkRise { slice: slice.clone(), committed: committed.get(slice).copied().unwrap_or(0), working: count })
        .filter(|rise| rise.working > rise.committed)
        .collect()
}

/// One rise's own line: the crate, the slice, what rose — `noun`, `"free
/// marks"` for the free-mark step, `"shape findings"` for the shape-counts
/// step and `"conformance findings"` for the conform-counts step — then the
/// committed count and the new one, in that order: what regressed, measured
/// against what.
#[implements(spec::AnyRiseRefusesNamingTheCrateSliceCommittedAndNewCounts)]
fn free_mark_rise_line(crate_name: &str, rise: &FreeMarkRise, noun: &str) -> String {
    format!(
        "{crate_name}: slice `{}` {noun} rose from {} at HEAD to {} in the working tree",
        rise.slice, rise.committed, rise.working
    )
}

/// A ratchet step's whole answer over every crate's rises at once: `Ok` when
/// no crate has one, the empty list included; otherwise a refusal joining
/// every rise's [`free_mark_rise_line`], crate by crate, each naming what rose
/// as `noun`.
#[implements(spec::NoRiseAnywherePassesTheFreeMarksStep, spec::AnyRiseRefusesNamingTheCrateSliceCommittedAndNewCounts)]
fn free_marks_refusal(rises_by_crate: &[(String, Vec<FreeMarkRise>)], noun: &str) -> Result<(), PhaseError> {
    let lines: Vec<String> = rises_by_crate
        .iter()
        .flat_map(|(crate_name, rises)| rises.iter().map(move |rise| free_mark_rise_line(crate_name, rise, noun)))
        .collect();
    lines.is_empty().then_some(()).ok_or_else(|| lines.join("\n").into())
}

/// The mark-counts step's own body: every library member's trace document,
/// workspace-relative as `policy::library_member_documents` answers it with
/// `policy::trace_document_path`, zipped against `Project::library_members` in
/// the order both share; each pair mapped through [`crate_mark_count_rises`];
/// each crate's own two rise lists sorted by crate name; and rendered as two
/// refusal blocks joined by a newline — every untraced rise's own line under
/// the noun `"untraced marks"`, crate by crate, followed by every
/// untyped-error rise's own line under the noun `"untyped-error marks"`,
/// crate by crate — answering `Ok` only when both blocks are empty, so a rise
/// in either count is never named as the other, nor as free marks.
#[implements(spec::TheMarkCountsStepRunsTheRatchetOverEveryLibraryMembersTraceDocument)]
fn mark_counts_step(project: &Project) -> Result<(), PhaseError> {
    let documents = policy::library_member_documents(project, policy::trace_document_path)?;
    let mut rises_by_crate = project
        .library_members()
        .into_iter()
        .zip(documents)
        .map(|(name, path)| crate_mark_count_rises(project, &path).map(|rises| (name, rises)))
        .collect::<Result<Vec<_>, PhaseError>>()?;
    rises_by_crate.sort_by(|(a, _), (b, _)| a.cmp(b));
    let untraced: Vec<String> = rises_by_crate
        .iter()
        .flat_map(|(crate_name, (untraced, _))| untraced.iter().map(move |rise| free_mark_rise_line(crate_name, rise, "untraced marks")))
        .collect();
    let untyped_error: Vec<String> = rises_by_crate
        .iter()
        .flat_map(|(crate_name, (_, untyped_error))| untyped_error.iter().map(move |rise| free_mark_rise_line(crate_name, rise, "untyped-error marks")))
        .collect();
    let lines: Vec<String> = untraced.into_iter().chain(untyped_error).collect();
    lines.is_empty().then_some(()).ok_or_else(|| lines.join("\n").into())
}

/// One crate's own mark-count rises: its trace document at `path` as
/// committed at `HEAD` (`policy::document_at_head`) and as it stands in the
/// working tree ([`working_document`]), each absent copy read as the empty
/// document, each side's sections split once by [`slice_sections`] and mapped
/// through [`untraced_count_in_section`] and [`untyped_error_count_in_section`],
/// then each of the two counted maps compared by [`free_mark_rises`] — the
/// untraced rises first, the untyped-error rises second.
#[implements(spec::TheMarkCountsStepRunsTheRatchetOverEveryLibraryMembersTraceDocument)]
fn crate_mark_count_rises(project: &Project, path: &Path) -> Result<(Vec<FreeMarkRise>, Vec<FreeMarkRise>), PhaseError> {
    let committed_sections = slice_sections(&policy::document_at_head(project, path)?.unwrap_or_default());
    let working_sections = slice_sections(&working_document(project, path)?.unwrap_or_default());
    let committed_untraced: BTreeMap<String, u32> = committed_sections
        .iter()
        .map(|(slice, body)| untraced_count_in_section(path, slice, body).map(|count| (slice.clone(), count)))
        .collect::<Result<_, PhaseError>>()?;
    let working_untraced: BTreeMap<String, u32> = working_sections
        .iter()
        .map(|(slice, body)| untraced_count_in_section(path, slice, body).map(|count| (slice.clone(), count)))
        .collect::<Result<_, PhaseError>>()?;
    let committed_untyped_error: BTreeMap<String, u32> = committed_sections
        .iter()
        .map(|(slice, body)| untyped_error_count_in_section(path, slice, body).map(|count| (slice.clone(), count)))
        .collect::<Result<_, PhaseError>>()?;
    let working_untyped_error: BTreeMap<String, u32> = working_sections
        .iter()
        .map(|(slice, body)| untyped_error_count_in_section(path, slice, body).map(|count| (slice.clone(), count)))
        .collect::<Result<_, PhaseError>>()?;
    Ok((free_mark_rises(&committed_untraced, &working_untraced), free_mark_rises(&committed_untyped_error, &working_untyped_error)))
}

/// One section's untraced mark count: the first line of `body` beginning
/// `Marks: `, split on `", "` into two fields, the first stripped of its
/// trailing `" untraced"` and parsed as `u32`. Anything that does not invert
/// `marks_line`'s own shape cleanly — no such line, other than two fields, a
/// first field not ending `" untraced"`, a count that does not parse — is
/// refused naming `path` and `slice`, never read as zero.
#[implements(spec::AWellFormedMarksLineAnswersItsSlicesUntracedCount, spec::AMissingOrMalformedMarksLineRefusesNamingTheFileAndSlice)]
fn untraced_count_in_section(path: &Path, slice: &str, body: &str) -> Result<u32, PhaseError> {
    body.lines()
        .find_map(|line| line.strip_prefix("Marks: "))
        .and_then(|marks| <[&str; 2]>::try_from(marks.split(", ").collect::<Vec<_>>()).ok())
        .and_then(|[untraced, _]| untraced.strip_suffix(" untraced")?.parse().ok())
        .ok_or_else(|| {
            format!(
                "{}: section `{slice}` has no well-formed `Marks: <n> untraced, <n> untyped-error.` line to read its untraced count from",
                path.display()
            )
            .into()
        })
}

/// One section's untyped-error mark count: the first line of `body` beginning
/// `Marks: `, split on `", "` into two fields, the second stripped of its
/// trailing `" untyped-error."` (the sentence's own closing period included)
/// and parsed as `u32`. Anything that does not invert `marks_line`'s own shape
/// cleanly — no such line, other than two fields, a second field not ending
/// `" untyped-error."`, a count that does not parse — is refused naming `path`
/// and `slice`, never read as zero.
#[implements(spec::AWellFormedMarksLineAnswersItsSlicesUntypedErrorCount, spec::AMissingOrMalformedMarksLineRefusesNamingTheFileAndSlice)]
fn untyped_error_count_in_section(path: &Path, slice: &str, body: &str) -> Result<u32, PhaseError> {
    body.lines()
        .find_map(|line| line.strip_prefix("Marks: "))
        .and_then(|marks| <[&str; 2]>::try_from(marks.split(", ").collect::<Vec<_>>()).ok())
        .and_then(|[_, untyped_error]| untyped_error.strip_suffix(" untyped-error.")?.parse().ok())
        .ok_or_else(|| {
            format!(
                "{}: section `{slice}` has no well-formed `Marks: <n> untraced, <n> untyped-error.` line to read its untyped-error count from",
                path.display()
            )
            .into()
        })
}

/// The shape-counts step's own body: every library member's shape document,
/// workspace-relative as `policy::library_member_documents` answers it with
/// `shape_report::document_path`, zipped against `Project::library_members` in
/// the order both share; each pair mapped through [`crate_shape_count_rises`];
/// the result sorted by crate name; and handed whole to
/// [`free_marks_refusal`] with the noun `"shape findings"`, so a rise is never
/// named as free marks.
#[implements(spec::TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument)]
fn shape_counts_step(project: &Project) -> Result<(), PhaseError> {
    let documents = policy::library_member_documents(project, crate::shape_report::document_path)?;
    let mut rises_by_crate = project
        .library_members()
        .into_iter()
        .zip(documents)
        .map(|(name, path)| crate_shape_count_rises(project, &path).map(|rises| (name, rises)))
        .collect::<Result<Vec<_>, PhaseError>>()?;
    rises_by_crate.sort_by(|(a, _), (b, _)| a.cmp(b));
    free_marks_refusal(&rises_by_crate, "shape findings")
}

/// One crate's own shape-finding rises: its shape document at `path` as
/// committed at `HEAD` (`policy::document_at_head`) and as it stands in the
/// working tree ([`working_document`]), each absent copy read as the empty
/// document, both parsed by [`shape_counts_by_slice`] and compared by
/// [`free_mark_rises`].
#[implements(spec::TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument)]
fn crate_shape_count_rises(project: &Project, path: &Path) -> Result<Vec<FreeMarkRise>, PhaseError> {
    let committed = policy::document_at_head(project, path)?.unwrap_or_default();
    let working = working_document(project, path)?.unwrap_or_default();
    Ok(free_mark_rises(&shape_counts_by_slice(path, &committed)?, &shape_counts_by_slice(path, &working)?))
}

/// The conform-counts step's own body: every library member's conformance
/// document, workspace-relative as `policy::library_member_documents` answers
/// it with `conformance::document_path`, zipped against
/// `Project::library_members` in the order both share; each pair mapped
/// through [`crate_conform_count_rises`]; the result sorted by crate name; and
/// handed whole to [`free_marks_refusal`] with the noun `"conformance
/// findings"`, so a rise is never named as shape findings or free marks.
#[implements(spec::TheConformCountsStepRunsTheRatchetOverEveryLibraryMembersConformanceDocument)]
fn conform_counts_step(project: &Project) -> Result<(), PhaseError> {
    let documents = policy::library_member_documents(project, crate::conformance::document_path)?;
    let mut rises_by_crate = project
        .library_members()
        .into_iter()
        .zip(documents)
        .map(|(name, path)| crate_conform_count_rises(project, &path).map(|rises| (name, rises)))
        .collect::<Result<Vec<_>, PhaseError>>()?;
    rises_by_crate.sort_by(|(a, _), (b, _)| a.cmp(b));
    free_marks_refusal(&rises_by_crate, "conformance findings")
}

/// One crate's own conformance-finding rises: its conformance document at
/// `path` as committed at `HEAD` (`policy::document_at_head`) and as it stands
/// in the working tree ([`working_document`]), each absent copy read as the
/// empty document, both parsed by [`shape_counts_by_slice`] and compared by
/// [`free_mark_rises`].
#[implements(spec::TheConformCountsStepRunsTheRatchetOverEveryLibraryMembersConformanceDocument)]
fn crate_conform_count_rises(project: &Project, path: &Path) -> Result<Vec<FreeMarkRise>, PhaseError> {
    let committed = policy::document_at_head(project, path)?.unwrap_or_default();
    let working = working_document(project, path)?.unwrap_or_default();
    Ok(free_mark_rises(&shape_counts_by_slice(path, &committed)?, &shape_counts_by_slice(path, &working)?))
}

/// One shape document's findings count per slice, read from its rendered
/// `Slice`/`Level`/`Findings` table — the inverse of the shape report's own
/// row shape. Composes [`shape_slice_rows`] and [`shape_finding_count`]; a
/// text with no such table answers the empty map from zero iterations, with
/// nothing special-cased. A `BTreeMap`, so every later comparison and refusal
/// reads slices in one order.
#[implements(
    spec::TheShapeSliceTableIsFoundOnlyUnderItsOwnHeaderNeverTheRuleTable,
    spec::ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap,
    spec::TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument,
)]
fn shape_counts_by_slice(path: &Path, text: &str) -> Result<BTreeMap<String, u32>, PhaseError> {
    shape_slice_rows(text).into_iter().map(|row| shape_finding_count(path, row)).collect()
}

/// The `Slice`/`Level`/`Findings` table's own row lines: every line after the
/// `| Slice | Level | Findings |` header's own `|---|---|---|` separator, in
/// order, while they begin with a pipe — up to the first line that does not,
/// or the text's end — so a malformed row inside the table still reaches
/// [`shape_finding_count`] to be refused rather than ending the table. Never a row of the crate-wide `| Rule | Findings |`
/// table above it; a text with no such header-and-separator pair answers the
/// empty list.
#[implements(
    spec::TheShapeSliceTableIsFoundOnlyUnderItsOwnHeaderNeverTheRuleTable,
    spec::ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap,
)]
fn shape_slice_rows(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .windows(2)
        .position(|pair| pair == ["| Slice | Level | Findings |", "|---|---|---|"])
        .map_or(&[][..], |header| &lines[header + 2..])
        .iter()
        .take_while(|line| line.starts_with('|'))
        .copied()
        .collect()
}

/// One row's own slice and findings count: `row` trimmed of its leading and
/// trailing pipes, split on the pipes that remain, each cell trimmed — exactly
/// three cells answers the first as the slice and the third parsed as `u32`.
/// Anything else — other than three cells, or a third that does not parse — is
/// refused naming `path` and the row's own first cell, never read as zero.
#[implements(spec::AWellFormedShapeTableRowAnswersItsSlicesFindingsCount, spec::AMalformedShapeTableRowRefusesNamingTheFileAndSlice)]
fn shape_finding_count(path: &Path, row: &str) -> Result<(String, u32), PhaseError> {
    let cells: Vec<&str> = row.trim().trim_matches('|').split('|').map(str::trim).collect();
    <[&str; 3]>::try_from(cells.as_slice())
        .ok()
        .and_then(|[slice, _, count]| Some((slice.to_string(), count.parse().ok()?)))
        .ok_or_else(|| {
            format!(
                "{}: slice `{}` has no well-formed `| <slice> | <level> | <findings> |` row to read its findings count from: `{row}`",
                path.display(),
                cells[0]
            )
            .into()
        })
}

/// Every library member's registry, each from its own test binary.
fn package_registries(project: &Project) -> Result<Vec<PackageRegistry>, String> {
    project
        .library_members()
        .into_iter()
        .map(|package| {
            dump_registry(project, &package)
                .map(|registry| PackageRegistry { package, registry })
                .map_err(String::from)
        })
        .collect()
}

/// The slice's claims across every package.
fn all_slice_claims(registries: &[PackageRegistry], spec_file: &Path) -> Vec<String> {
    registries.iter().flat_map(|r| slice_claims(&r.registry.specs, spec_file)).collect()
}

/// The names of the specs registered from the slice's claims file.
///
/// `spec_file` is workspace-relative — `policy::claims_file`'s answer, asked
/// by the caller that holds the project — because where a slice's claims live
/// is a layout fact and not a spelling of its name. A registry record's file
/// is workspace-relative too, so the two are compared for exact equality:
/// nothing short of the whole path tells one crate's claims from another's,
/// which a suffix match cannot, being blind to everything before the match it
/// finds.
#[implements(spec::ASlicesClaimsAreTheSpecsInItsSpecFile, spec::ASlicesClaimsAreNeverAnotherCratesClaimsFile)]
pub fn slice_claims(specs: &[SpecRecord], spec_file: &Path) -> Vec<String> {
    let file = spec_file.to_string_lossy().replace('\\', "/");
    specs.iter().filter(|s| s.file == file).map(|s| s.name.clone()).collect()
}

/// The claims, or the failure for a slice that registers none, naming the
/// file the layout says holds them.
#[implements(spec::ASliceWithNoClaimsFailsTheRedCheck)]
fn require_claims(claims: Vec<String>, slice: &str, spec_file: &Path) -> Result<Vec<String>, PhaseError> {
    if claims.is_empty() {
        Err(format!("no claims for slice `{slice}`: nothing registers from {}", spec_file.display()).into())
    } else {
        Ok(claims)
    }
}

/// The red set — what changed since the slice was last gated: every claim on
/// a fresh slice; after a gate, the claims the branch added since it, which
/// must not be empty.
#[implements(spec::AFreshSliceHasEveryClaimInTheRedSet, spec::TheRedSetIsTheClaimsAddedSinceTheBase)]
pub fn red_set(project: &Project, spec_file: &Path, claims: Vec<String>) -> Result<Vec<String>, PhaseError> {
    match gate_base(project)? {
        None => Ok(claims),
        Some(base) => require_red_set(&base, added_since(project, spec_file, &base, &claims)?),
    }
}

/// The newest commit reachable from `HEAD` whose subject starts `phase 7:`,
/// whichever slice it gated; none when the history holds no gate commit.
/// The log is read as `<hash> <subject>` lines and the subject alone is
/// matched: `--grep` would also match a body line that starts with the tag.
#[implements(spec::TheBaseIsTheNewestGateCommitReachableFromHead)]
pub fn gate_base(project: &Project) -> Result<Option<String>, PhaseError> {
    let log = crate::project::capture(project.git()?.args(["log", "--format=%H %s"]))?;
    Ok(log
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find(|(_, subject)| subject.starts_with("phase 7:"))
        .map(|(hash, _)| hash.to_string()))
}

/// The gate's diff base for check 12: one decision between the newest gate
/// commit reachable from `HEAD` — `gate_base`'s answer, the same commit the
/// red set takes — and, when the history holds none, the merge base with
/// `main`. Both name what this branch's phases changed since the slice was
/// last whole; neither is the trunk.
#[implements(spec::TheGatesMutationStepDiffsAgainstTheGateCommit, spec::WithoutAGateCommitTheMutationBaseIsTheMergeBaseWithMain)]
pub fn mutation_base(project: &Project) -> Result<String, PhaseError> {
    match gate_base(project)? {
        Some(base) => Ok(base),
        None => merge_base_with_main(project),
    }
}

/// `git merge-base main HEAD`: the point the branch was cut from. No `main`,
/// or no common ancestor, is a failure naming the ref rather than a base that
/// would mean something else.
#[implements(spec::WithoutAGateCommitTheMutationBaseIsTheMergeBaseWithMain, spec::NoMergeBaseWithMainFailsTheMutationStepNamingTheRef)]
pub fn merge_base_with_main(project: &Project) -> Result<String, PhaseError> {
    crate::project::capture(project.git()?.args(["merge-base", "main", "HEAD"]))
        .map(|hash| hash.trim().to_string())
        .map_err(|e| format!("no merge base of `main` and HEAD — the base the mutation step falls back to when no gate commit is reachable: {e}").into())
}

/// Those of the claims whose `struct <Name>` line is an added line of
/// `git diff <base>` over the slice's claims file in the slice's crate: the
/// diff, then the selection over it.
#[implements(spec::TheRedSetIsTheClaimsAddedSinceTheBase)]
fn added_since(project: &Project, spec_file: &Path, base: &str, claims: &[String]) -> Result<Vec<String>, PhaseError> {
    Ok(added_structs(&spec_diff(project, spec_file, base)?, claims))
}

/// `git diff <base> -- <crate_root>/<spec_file>`, whole: the path is the
/// slice's claims file wherever the layout puts it, which git takes absolute
/// from the workspace root it runs at.
#[implements(spec::TheRedSetIsTheClaimsAddedSinceTheBase)]
fn spec_diff(project: &Project, spec_file: &Path, base: &str) -> Result<String, PhaseError> {
    Ok(crate::project::capture(project.git()?.args(["diff", base, "--"]).arg(spec_file))?)
}

/// Those of the claims that some added line of the diff — a `+` line, not
/// the `+++` header — declares as `struct <Name>`, in the claims' order. A
/// registered name is the claim's module path (`app::spec::hello::Greets`);
/// its last segment is the struct the line declares.
#[implements(spec::TheRedSetIsTheClaimsAddedSinceTheBase)]
pub fn added_structs(diff: &str, claims: &[String]) -> Vec<String> {
    let added: Vec<&str> = diff.lines().filter_map(|line| line.strip_prefix('+')).filter(|rest| !rest.starts_with("++")).collect();
    claims
        .iter()
        .filter(|name| added.iter().any(|line| declares_struct(line, name.rsplit("::").next().unwrap_or(name))))
        .cloned()
        .collect()
}

/// Whether one line of source declares `struct <name>` — that name whole,
/// not one it prefixes, whatever follows it (`;`, `{`, `(`, `<`): the word
/// after the word `struct` begins with the name and continues with no
/// identifier character. A comment line declares nothing.
#[implements(spec::TheRedSetIsTheClaimsAddedSinceTheBase)]
pub fn declares_struct(line: &str, name: &str) -> bool {
    let code = !line.trim_start().starts_with("//");
    let after_name = line.split_whitespace().skip_while(|word| *word != "struct").nth(1).and_then(|word| word.strip_prefix(name));
    code && after_name.is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}

/// The red set, or the failure naming the base when nothing was added since
/// it: a Phase 8 edit that changes no claim has nothing for phase 5 to be
/// red about.
#[implements(spec::AnEmptyRedSetAfterAGateFailsTheRedCheck)]
fn require_red_set(base: &str, red: Vec<String>) -> Result<Vec<String>, PhaseError> {
    if red.is_empty() {
        Err(format!("no claim added since {base}: nothing for phase 5 to be red about").into())
    } else {
        Ok(red)
    }
}

/// `(claim, test)` for every validation edge on the claims, the test's item
/// path made libtest-relative.
#[implements(spec::EachValidationRunsAloneByExactName)]
pub fn claim_validations(validations: &[EdgeRecord], claims: &[String]) -> Vec<(String, String)> {
    validations
        .iter()
        .filter(|e| claims.contains(&e.spec))
        .filter_map(|e| e.item.split_once("::").map(|(_, rest)| (e.spec.clone(), rest.to_string())))
        .collect()
}

/// Every validation of the claims, run alone in its own package.
fn run_validations(project: &Project, registries: &[PackageRegistry], claims: &[String]) -> Result<Vec<Outcome>, String> {
    registries
        .iter()
        .flat_map(|r| claim_validations(&r.registry.validations, claims).into_iter().map(move |v| (r.package.as_str(), v)))
        .map(|(package, (claim, test))| run_test(project, package, &test).map(|passed| Outcome { claim, test, passed }).map_err(String::from))
        .collect()
}

/// Runs one test alone, quietly; true when it passes.
#[implements(spec::EachValidationRunsAloneByExactName)]
fn run_test(project: &Project, package: &str, test: &str) -> Result<bool, PhaseError> {
    let status = project
        .cargo()?
        .args(["test", "-p", package, "--lib", "--", "--exact", test])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| PhaseError::from(format!("running cargo test for {test}: {e}")))?;
    Ok(status.success())
}

/// The claims no outcome validates.
#[implements(spec::EveryClaimNeedsAValidationBeforePhaseFivePasses)]
pub fn unvalidated(claims: &[String], outcomes: &[Outcome]) -> Vec<String> {
    claims.iter().filter(|c| !outcomes.iter().any(|o| o.claim == **c)).cloned().collect()
}

/// The verdict: pass when nothing is unvalidated and nothing is green;
/// otherwise the failure naming every unvalidated claim and green test.
#[implements(spec::EveryClaimNeedsAValidationBeforePhaseFivePasses, spec::AGreenValidationFailsTheRedCheck)]
pub fn red_verdict(unvalidated: &[String], outcomes: &[Outcome]) -> Result<(), PhaseError> {
    let problems: Vec<String> = unvalidated
        .iter()
        .map(|c| format!("claim {c} has no #[validates] test"))
        .chain(outcomes.iter().filter(|o| o.passed).map(|o| format!("test {} passes before implementation exists", o.test)))
        .collect();
    problems.is_empty().then_some(()).ok_or_else(|| format!("phase 5 is not red:\n  {}", problems.join("\n  ")).into())
}

#[cfg(test)]
pub(crate) mod fixture {
    //! A LID-ready package with one slice, built once against this checkout
    //! and copied per test, for the hooks to run against.

    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;

    use super::tally::Tally;
    use crate::init::{LidRsSource, Options, init_in};
    use crate::project::Project;

    /// This checkout's `lid-rs` crate directory.
    pub fn lid_rs_checkout() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../lid-rs").canonicalize().expect("lid-rs checkout")
    }

    /// The workspace's own project, with dependencies resolved.
    pub fn workspace() -> Project {
        Project::load_graph_at(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../Cargo.toml")).expect("cargo metadata")
    }

    /// Runs git in `dir`, asserting success.
    pub fn git(dir: &Path, args: &[&str]) {
        let status = std::process::Command::new("git")
            .args(["-c", "user.email=t@t", "-c", "user.name=t"])
            .args(args)
            .current_dir(dir)
            .status()
            .expect("git");
        assert!(status.success(), "git {args:?} in {}", dir.display());
    }

    /// A fresh scratch directory.
    pub fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("lid-rs-phase-tests").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    /// The package `app`, initialised by `init` against this checkout, with
    /// a slice `hello` (LLD, module, spec file) committed on `lld/hello`.
    fn build() -> PathBuf {
        let parent = scratch("fixture-source");
        let status = std::process::Command::new(crate::project::cargo_command().get_program())
            .args(["new", "--lib", "app", "--vcs", "none"])
            .current_dir(&parent)
            .status()
            .expect("cargo new");
        assert!(status.success());
        let dir = parent.join("app");
        std::fs::write(dir.join("src/lib.rs"), "").expect("empty lib");
        init_in(&dir, &Options { lid_rs: LidRsSource::Path(lid_rs_checkout()) }).expect("init");
        // Every copy compiles into its own target directory: a shared one
        // reports a copy's broken source as fresh.
        std::fs::create_dir_all(dir.join("docs/intent/hello")).expect("docs");
        std::fs::write(dir.join("docs/intent/hello/lld.md"), "# hello\n\nThe hello slice.\n").expect("lld");
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice.\n\n/// Greets.\npub fn greet() -> &'static str {\n    \"hello\"\n}\n").expect("module");
        let lib = std::fs::read_to_string(dir.join("src/lib.rs")).expect("lib");
        std::fs::write(dir.join("src/lib.rs"), format!("{lib}\n#[doc = include_str!(\"../docs/intent/hello/lld.md\")]\npub mod hello;\n")).expect("lib");
        std::fs::write(dir.join(".gitignore"), "/target\nmutants.out/\n").expect("gitignore");
        git(&dir, &["init", "-q", "-b", "main"]);
        git(&dir, &["config", "user.email", "phase-tests@localhost"]);
        git(&dir, &["config", "user.name", "phase tests"]);
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-q", "-m", "phase 1: LLD for hello"]);
        git(&dir, &["checkout", "-q", "-b", "lld/hello"]);
        dir
    }

    /// A private copy of the fixture at a scratch path, with its project.
    pub fn copy(name: &str) -> (PathBuf, Project) {
        static SOURCE: OnceLock<PathBuf> = OnceLock::new();
        let source = SOURCE.get_or_init(build);
        let dir = scratch(name);
        let status = std::process::Command::new("cp").args(["-R", &format!("{}/.", source.display()), &dir.display().to_string()]).status().expect("cp");
        assert!(status.success());
        let project = Project::load_graph_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        (dir, project)
    }

    /// The fixture with its version the workspace's, committed on `lld/hello`:
    /// `[workspace.package] version = "0.1.0"` at the head of the root
    /// manifest, the package taking its version from there — the shape the
    /// Phase 7 bump reads at `HEAD`, which `cargo new` never writes.
    pub fn versioned(name: &str) -> (PathBuf, Project) {
        let (dir, project) = copy(name);
        let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).expect("manifest");
        let package = manifest.replacen("version = \"0.1.0\"\n", "version.workspace = true\n", 1);
        std::fs::write(dir.join("Cargo.toml"), format!("[workspace]\n\n[workspace.package]\nversion = \"0.1.0\"\n\n{package}")).expect("manifest");
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-q", "-m", "chore: the version is the workspace's"]);
        (dir, project)
    }

    /// The three things a Phase 7 stop must find before it can reach any
    /// question of its own, met here with no gate ever run and no child ever
    /// spawned — a first attempt, with nothing to replace:
    ///
    /// 1. the version the bump writes, left in the tree so the two root files
    ///    differ from `HEAD` and a commit has something to stage, and answered
    ///    here so the caller's subject can name it — a subject naming any other
    ///    version is refused by `subject_version_matches` before the poll;
    /// 2. the running record at the key that stop will compute, carrying the
    ///    bytes the bump just wrote, since `gate_job::act` reads the record
    ///    first and no record at all means "no job" — which starts one;
    /// 3. the `Done(Ok(()))` outcome filed under that same key, which is what
    ///    settles the poll.
    ///
    /// The pid recorded is this process's own, certainly alive: `settle` reads
    /// the written outcome before it ever asks about a pid, so on the matching
    /// key it is never consulted, and a key that somehow did not match could
    /// only refuse the stop or leave it pending — never spawn a gate.
    ///
    /// The version and the key, for the subject the caller writes and the
    /// result file it asks about afterwards.
    pub fn a_settled_phase_seven_gate(project: &Project) -> (String, super::gate_job::JobKey) {
        let version = super::bump_workspace_version(project).expect("the bump a job pays before it spawns");
        let plan = super::CommitPlan::new(project, super::Phase::Seven).expect("the plan the stop builds");
        let key = super::gate_job::key(project, super::Phase::Seven, &plan.crates.slice, &plan.crates).expect("the key the stop will compute");
        let record = super::gate_job::running_record(project, &key, std::process::id()).expect("the record a started job leaves");
        super::gate_job::write_record(project, &plan.crates.slice, &record).expect("the record is written");
        let result = super::gate_job::result_path(project, &key).expect("the result path");
        std::fs::create_dir_all(result.parent().expect("the key's own directory")).expect("dirs");
        std::fs::write(&result, "{\"failure\":null}").expect("the outcome a passing job wrote");
        assert_eq!(super::gate_job::finished(project, &key).expect("read"), Some(Ok(())), "which reads back as the settled pass the poll answers with");
        (version, key)
    }

    /// The fixture with `gate_extra = <value>` joined to the
    /// `[package.metadata.lid_rs]` table `init` wrote, beside
    /// `mutation_scope`, and its project reloaded so the metadata reports
    /// the key. The key joins that table rather than a `[workspace.metadata]`
    /// one because a lone package has no `[workspace]` header for the
    /// workspace form to sit under, and a second `[package.metadata.lid_rs]`
    /// header would be a table redefinition `cargo metadata` refuses — the
    /// road `init`'s scaffold takes, and the one that exercises the door's
    /// fallback to the root package's table.
    pub fn with_gate_extra(name: &str, value: &str) -> (PathBuf, Project) {
        let (dir, _) = copy(name);
        let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).expect("manifest");
        let joined = manifest.replacen("mutation_scope = \"diff\"\n", &format!("mutation_scope = \"diff\"\ngate_extra = {value}\n"), 1);
        assert_ne!(joined, manifest, "the scaffold's `[package.metadata.lid_rs]` table is where the key joins");
        std::fs::write(dir.join("Cargo.toml"), joined).expect("manifest");
        let project = Project::load_graph_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        (dir, project)
    }

    /// Whether the fixture's tree holds `version` as the workspace's — read
    /// from the manifest's text, not through the bump's own reader.
    pub fn tree_holds(dir: &Path, version: &str) -> bool {
        std::fs::read_to_string(dir.join("Cargo.toml")).expect("manifest").contains(&format!("[workspace.package]\nversion = \"{version}\"\n"))
    }

    /// The manifest tail that makes a member a proc-macro crate.
    pub const PROC_MACRO_LIB: &str = "[lib]\nproc-macro = true\n";

    /// The manifest tail naming `name` as a member's companion.
    pub fn companion_setting(name: &str) -> String {
        format!("[package.metadata.lid_rs]\ncompanion = \"{name}\"\n")
    }

    /// A scratch workspace of two members, committed on `lld/m`: `owner`,
    /// whose manifest directory holds `docs/intent/m/lld.md`, and `app`.
    /// Each manifest tail follows the member's `[package]` table. The
    /// project is loaded without a dependency graph, which the members do
    /// not have; the root is canonical, as the paths `cargo metadata`
    /// reports are.
    pub fn two_member_workspace(name: &str, owner_manifest: &str, app_manifest: &str) -> (PathBuf, Project) {
        let dir = scratch(name).canonicalize().expect("scratch dir");
        std::fs::write(dir.join("Cargo.toml"), "[workspace]\nresolver = \"2\"\nmembers = [\"owner\", \"app\"]\n").expect("workspace manifest");
        std::fs::write(dir.join(".gitignore"), "/target\n").expect("gitignore");
        member(&dir, "owner", owner_manifest);
        member(&dir, "app", app_manifest);
        std::fs::create_dir_all(dir.join("owner/docs/intent/m")).expect("docs");
        std::fs::write(dir.join("owner/docs/intent/m/lld.md"), "# m\n\nThe m slice.\n").expect("lld");
        git(&dir, &["init", "-q", "-b", "lld/m"]);
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-q", "-m", "phase 1: LLD for m"]);
        let project = Project::load_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        (dir, project)
    }

    /// One member of the scratch workspace, with an empty library.
    fn member(root: &Path, name: &str, manifest: &str) {
        let dir = root.join(name);
        std::fs::create_dir_all(dir.join("src")).expect("member dir");
        std::fs::write(dir.join("Cargo.toml"), format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n{manifest}")).expect("manifest");
        std::fs::write(dir.join("src/lib.rs"), "").expect("lib");
    }

    /// The fixture's current `HEAD`.
    pub fn head(dir: &Path) -> String {
        let out = std::process::Command::new("git").args(["rev-parse", "HEAD"]).current_dir(dir).output().expect("git");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A hook input for a stop with this final message.
    pub fn stop_input(agent: &str, message: &str) -> super::HookInput {
        super::HookInput { agent_id: agent.to_string(), last_message: message.to_string(), ..Default::default() }
    }

    /// The counts `trailer_block` writes — what `tally::from_trailers` reads
    /// back out of a tip's trailers, and what a replaced commit carries
    /// forward.
    pub const TIP_TALLY: Tally =
        Tally { edits: 5, observations: 7, commands: 0, post_edit_checks: 5, stop_checks: 1, policy_refusals: 0, stop_refusals: 0 };

    /// The six `Lid-Rs-*` trailers a phase commit ends with, for the phase,
    /// the agents and the reworks named — spelled out here rather than
    /// rendered through `tally::trailers`, so a fixture's tip does not depend
    /// on the renderer this slice's validations judge. The counts are
    /// `TIP_TALLY`'s.
    pub fn trailer_block(phase: u8, agents: &str, reworks: u32) -> String {
        format!(
            "Lid-Rs-Phase: {phase}\nLid-Rs-Agent: {agents}\nLid-Rs-Tools: 5 edits, 7 observations, 0 commands\n\
             Lid-Rs-Checks: 5 post-edit, 1 stop\nLid-Rs-Refusals: 0 policy, 0 stop\nLid-Rs-Reworks: {reworks}\n"
        )
    }

    /// Commits the tree under `subject` with `body` after it — the shape the
    /// stop hook's own commit has, a tip a rework may find; the new `HEAD`.
    pub fn commit_with_body(dir: &Path, subject: &str, body: &str) -> String {
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-q", "--allow-empty", "-m", subject, "-m", body]);
        head(dir)
    }

    /// The branch tip's whole message: its subject, and the body the trailers
    /// are in.
    pub fn message(dir: &Path) -> String {
        let out = std::process::Command::new("git").args(["log", "-1", "--format=%B"]).current_dir(dir).output().expect("git");
        String::from_utf8_lossy(&out.stdout).trim_end().to_string()
    }

    /// How many commits the branch holds — one more after a stop that stacks,
    /// and the same after one that replaces.
    pub fn commits(dir: &Path) -> usize {
        let out = std::process::Command::new("git").args(["rev-list", "--count", "HEAD"]).current_dir(dir).output().expect("git");
        String::from_utf8_lossy(&out.stdout).trim().parse().expect("a commit count")
    }

    /// The record of a replaced commit, as `Replaced::of` will read one from
    /// a tip: the commit, the agents its `Lid-Rs-Agent` names in the order
    /// they worked, the counts its trailers carry (`TIP_TALLY`), and how many
    /// commits it already replaced. Built here because `Replaced::of` is the
    /// skeleton's `todo!()`.
    pub fn replaced(hash: &str, phase: u8, subject: &str, agents: &[&str], reworks: u32) -> super::Replaced {
        super::Replaced {
            commit: super::Tip { hash: hash.to_string(), subject: subject.to_string(), body: trailer_block(phase, &agents.join(", "), reworks) },
            agents: agents.iter().map(|agent| (*agent).to_string()).collect(),
            tally: TIP_TALLY,
            reworks,
        }
    }

    /// A hook input for a tool call on a path.
    pub fn tool_input(agent: &str, tool: &str, path: &Path) -> super::HookInput {
        super::HookInput {
            agent_id: agent.to_string(),
            tool_name: Some(tool.to_string()),
            tool_path: Some(path.to_path_buf()),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lid_rs::validates;

    use crate::Foreign;
    use super::fixture;
    use super::policy::{ToolKind, kind_of};

    /// Whether a verdict is a refusal mentioning `needle`.
    fn refuses(verdict: &HookVerdict, needle: &str) -> bool {
        matches!(verdict, HookVerdict::Refuse(reason) if reason.contains(needle))
    }

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| (*a).to_string()).collect()
    }

    /// This crate as a project (`--no-deps` metadata suffices for root,
    /// target, and git).
    fn this_project() -> Project {
        Project::load_at(&Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).expect("cargo metadata")
    }

    /// A fresh scratch git repository.
    fn scratch_repo(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("lid-rs-phase-tests").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        git(&dir, &["init", "-q"]);
        dir
    }

    fn git(dir: &Path, args: &[&str]) {
        let status = std::process::Command::new("git").args(args).current_dir(dir).status().expect("git");
        assert!(status.success(), "git {args:?} in {}", dir.display());
    }

    fn spec_record(name: &str, file: &str) -> SpecRecord {
        SpecRecord { name: name.to_string(), file: file.to_string() }
    }

    fn edge(spec: &str, item: &str) -> EdgeRecord {
        EdgeRecord { spec: spec.to_string(), item: item.to_string(), file: "x.rs".to_string() }
    }

    fn red(claim: &str, test: &str) -> Outcome {
        Outcome { claim: claim.to_string(), test: test.to_string(), passed: false }
    }

    fn green(claim: &str, test: &str) -> Outcome {
        Outcome { claim: claim.to_string(), test: test.to_string(), passed: true }
    }

    #[test]
    #[validates(spec::PhasesWithoutACommitHaveNoCheck)]
    fn phases_without_a_commit_have_no_check() {
        for n in [0, 6, 8, 9, 42] {
            let err = String::from(Phase::try_from(n).expect_err("no check for that phase"));
            assert!(err.contains("1, 2, 3, 4, 5, 7"), "{n}: {err}");
        }
        let checked: Vec<Phase> = [1u8, 2, 3, 4, 5, 7].iter().map(|&n| Phase::try_from(n).expect("has a check")).collect();
        assert_eq!(checked, [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five, Phase::Seven]);
    }

    #[test]
    #[validates(spec::PhaseOneChecksTheDocs)]
    fn phase_one_checks_the_docs() {
        assert_eq!(plan(Phase::One, &[], &[]), [Step::LldChecks, Step::Doc, Step::DocTests]);
    }

    #[test]
    #[validates(spec::PhaseTwoChecksTheClaimsBuild)]
    fn phase_two_checks_the_claims_build() {
        // The step standing beside the build invokes no cargo, which is what
        // makes the filter below a reading of the plan's whole cargo rather
        // than of some of it: every step it drops is a step that invokes none.
        assert!(args_of(&Step::ForcedEdits).is_empty(), "the forced-edit step invokes no cargo");
        // Exactly once, and as the build: one surviving argument list, and it
        // is `check --all-targets`. That the plan *carries* the forced-edit
        // step beside it is asserted where `plan`'s Phase 2 arm is the subject
        // — `phase_twos_plan_is_the_check_then_the_forced_edits_step` — and not
        // here, so this reading of the arm's cargo holds whichever steps the
        // arm comes to have.
        let cargo: Vec<Vec<String>> = plan(Phase::Two, &[], &[]).iter().map(args_of).filter(|args| !args.is_empty()).collect();
        assert_eq!(cargo, [strings(&["check", "--all-targets", "--locked"])]);
    }

    /// Writes the fixture's claims module the way a Phase 2 leaves it: the
    /// crate-root `src/spec.rs` that `init` emits, holding `mod hello;`, and
    /// the `hello` slice's own file under `src/spec/`, which `init` no longer
    /// creates.
    fn write_claims_module(dir: &Path, root: &str, hello: &str) {
        std::fs::write(dir.join("src/spec.rs"), root).expect("spec");
        std::fs::create_dir_all(dir.join("src/spec")).expect("spec dir");
        std::fs::write(dir.join("src/spec/hello.rs"), hello).expect("hello spec");
    }

    /// A reworded claim as Phase 2 leaves it in the crate-root `src/spec.rs`
    /// `init` emits: the slice's file under `src/spec/` re-exported, and the
    /// retired name a deprecated alias for the new one.
    const REWORDED_SPEC_MOD: &str = "//! Atomic claims for app.\n\n/// The hello slice's claims.\nmod hello;\n\npub use hello::*;\n\n\
                                     /// The name [`GreetsWarmly`] carried before it was reworded.\n#[deprecated = \"replaced by GreetsWarmly\"]\n\
                                     pub type Greets = hello::GreetsWarmly;\n";

    /// The slice's spec file after the reword: one claim, under its new name.
    const REWORDED_SPEC: &str =
        "//! Claims for hello.\n\n/// When greeted warmly, the system shall say hello there.\n#[derive(lid_rs::Spec)]\n#[lid(free)]\npub struct GreetsWarmly;\n";

    /// The slice module part-way through the cascade: a skeleton leaf that
    /// reads none of its parameters, citing the claim name the reword retired.
    /// Both warn; neither is an error.
    const WARNING_MODULE: &str =
        "//! The hello slice.\n\n/// Greets, warmly.\n#[lid_rs::implements(crate::spec::Greets)]\npub fn greet_warmly(name: &str) -> String {\n    let unused = 0;\n    todo!()\n}\n";

    /// The same module with an error in place of the warnings.
    const BROKEN_MODULE: &str = "//! The hello slice.\n\n/// Greets, warmly.\npub fn greet_warmly() -> String {\n    42\n}\n";

    #[test]
    #[validates(spec::WarningsDoNotFailPhaseTwosCheck)]
    fn warnings_do_not_fail_phase_twos_check() {
        let (dir, project) = fixture::copy("phase-two-warnings");
        write_claims_module(&dir, REWORDED_SPEC_MOD, REWORDED_SPEC);
        std::fs::write(dir.join("src/hello.rs"), WARNING_MODULE).expect("module");
        // The tree really does warn, in both the ways the claim names: the
        // gate's own clippy step, which denies warnings, refuses it for the
        // skeleton's unread parameter and for the citation of the retired name.
        let lint = String::from(run_step(&project, None, &Step::Clippy).expect_err("the gate's clippy denies warnings"));
        assert!(lint.contains("unused variable") && lint.contains("deprecated"), "the todo!() skeleton and the retired name: {lint}");
        // Committed before the check is asked, so that the phase's other step
        // judges a tree whose forced edits are accounted for and this test is
        // about warnings alone.
        fixture::git(&dir, &["add", "-A"]);
        fixture::git(&dir, &["commit", "-q", "-m", "phase 2: claims for hello"]);
        // Phase 2's check passes the same tree, so a claim the design turns out
        // to need is committable while the rest of the slice stands.
        check(&project, Phase::Two, Some("hello")).expect("warnings do not fail phase 2's check");
        // An error is not a warning: it still fails, at the build step and
        // carrying the compiler's own message. Named, because "some step
        // failed" is also what this tree earns from a step that judges the
        // rewritten module as an edit rather than compiling it.
        std::fs::write(dir.join("src/hello.rs"), BROKEN_MODULE).expect("module");
        let broken = check(&project, Phase::Two, Some("hello")).expect_err("a workspace that does not build fails phase 2's check");
        assert!(broken.contains("Check failed") && broken.contains("mismatched types"), "the build step, and E0308: {broken}");
    }

    #[test]
    #[validates(spec::PhaseTwosPlanIsTheCheckThenTheForcedEditsStep)]
    fn phase_twos_plan_is_the_check_then_the_forced_edits_step() {
        // After the build and only after it: a tree that will not compile
        // stops at the first, where the agent reads the compiler's own
        // check-14 message naming the identifier it expects, rather than a
        // refusal about a line this rule can only call shaped-right or not.
        assert_eq!(plan(Phase::Two, &[], &[]), [Step::Check, Step::ForcedEdits]);
    }

    #[test]
    #[validates(spec::TheMissingSliceFailureNamesTheConventionAndNoPhase)]
    fn the_missing_slice_failure_names_the_convention_and_no_phase() {
        // One message serves both steps that need a slice: `Step::Red` at
        // phase 5 and `Step::ForcedEdits` at phase 2.
        let red = String::from(run_step(&this_project(), None, &Step::Red).expect_err("no slice, no red run"));
        let forced = String::from(run_step(&this_project(), None, &Step::ForcedEdits).expect_err("no slice, no forced-edit check"));
        assert_eq!(red, forced);
        assert!(red.contains("lld/<slice>") && red.contains("--slice"), "names the convention: {red}");
        assert!(!red.contains("phase 5") && !red.contains("phase 2"), "and no phase in particular: {red}");
    }

    #[test]
    #[validates(spec::TheForcedEditsStepTakesTheSliceAndCallsForcedEditsAccountFor)]
    fn the_forced_edits_step_takes_the_slice_and_calls_forced_edits_account_for() {
        let (_dir, project) = fixture::copy("forced-edits-step");
        // The arm's answer is `policy::forced_edits_account_for`'s own for the
        // slice the step took — driven into that call, not stopped at the
        // `ok_or` standing in front of it.
        let stepped = run_step(&project, Some("hello"), &Step::ForcedEdits).map_err(String::from);
        assert_eq!(stepped, policy::forced_edits_account_for(&project, "hello").map_err(String::from));
        assert_eq!(stepped, Ok(()), "a tree whose every forced edit is accounted for");
        // And the slice is the step's own and not a constant: another name
        // reaches the same call and is refused by it, naming that name.
        let named = String::from(run_step(&project, Some("no-such-slice"), &Step::ForcedEdits).expect_err("the slice the step took reaches the call"));
        assert!(named.contains("no-such-slice"), "{named}");
    }

    #[test]
    #[validates(spec::ThePreToolPolicyAdmitsTheWidenedRowWithoutJudgingContent)]
    fn the_pre_tool_policy_admits_the_widened_row_without_judging_content() {
        // A tool input is not the file it would produce, so the widened row
        // is a location question and the content rule is the check's to run.
        // The module file is admitted though it holds neither forced form,
        // and `src/hello/leaf.rs` though the fixture holds no such file at
        // all — a verdict that judged content could answer for neither.
        let (dir, project) = fixture::copy("pre-tool-widened-row");
        let agent = format!("widened-{}", std::process::id());
        let module = std::fs::read_to_string(dir.join("src/hello.rs")).expect("the slice's module");
        assert!(!module.contains("pub mod spec;"), "the module file holds neither forced form: {module}");
        assert!(!dir.join("src/hello/leaf.rs").exists(), "and the second target is on no disk");
        for relative in ["src/hello.rs", "src/hello/leaf.rs", "src/spec/hello.rs"] {
            let input = fixture::tool_input(&agent, "Edit", &dir.join(relative));
            assert_eq!(hook_pre_tool(&project, Phase::Two, &input).expect("hook"), HookVerdict::Allow, "{relative}");
        }
        // The widening is a location and no licence: what lies outside the
        // row is refused as it always was.
        for relative in ["Cargo.toml", "docs/intent/hello/lld.md", "src/lib.rs"] {
            let input = fixture::tool_input(&agent, "Edit", &dir.join(relative));
            assert!(refuses(&hook_pre_tool(&project, Phase::Two, &input).expect("hook"), relative), "{relative}");
        }
    }

    #[test]
    #[validates(spec::PhasesThreeAndFourCheckTheSkeletonTypeChecks)]
    fn phases_three_and_four_check_the_skeleton_type_checks() {
        assert_eq!(plan(Phase::Three, &[], &[]), [Step::Check]);
        assert_eq!(plan(Phase::Four, &[], &[]), [Step::Check]);
    }

    /// The scratch workspace the packaging step is observed against: three
    /// members, named so that no registry answers for them.
    const PACKAGE_WORKSPACE: &str = "[workspace]\nresolver = \"2\"\nmembers = [\"lid-rs-red-sibling\", \"lid-rs-red-dependent\", \"lid-rs-red-solo\"]\n";

    /// What makes two of those members need each other: a path dependency
    /// carrying a version. Packaging strips the path and keeps the version, so
    /// the tarball's dependency is one only a registry — or a sibling packaged
    /// in the same invocation — can answer.
    const SIBLING_DEPENDENCY: &str = "[dependencies]\nlid-rs-red-sibling = { path = \"../lid-rs-red-sibling\", version = \"0.1.0\" }\n";

    /// A packageable member: an empty library whose manifest carries what
    /// `cargo package` asks of a publishable crate, plus `extra`.
    fn package_member(root: &Path, name: &str, extra: &str) {
        let dir = root.join(name);
        std::fs::create_dir_all(dir.join("src")).expect("member dir");
        let head = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\ndescription = \"a scratch member\"\nlicense = \"MIT\"\n\n");
        std::fs::write(dir.join("Cargo.toml"), head + extra).expect("manifest");
        std::fs::write(dir.join("src/lib.rs"), "").expect("lib");
    }

    /// A scratch workspace whose members depend on each other at a version no
    /// registry holds — the shape every workspace has between releases, this
    /// one included — beside a member that depends on nothing. Loaded with its
    /// graph resolved, which writes the `Cargo.lock` every workspace at a gate
    /// carries: the packaging step is `--locked`, and a workspace with no lock
    /// is refused by that flag before any member is packaged.
    fn package_workspace(name: &str) -> Project {
        let dir = fixture::scratch(name);
        std::fs::write(dir.join("Cargo.toml"), PACKAGE_WORKSPACE).expect("workspace manifest");
        package_member(&dir, "lid-rs-red-sibling", "");
        package_member(&dir, "lid-rs-red-dependent", SIBLING_DEPENDENCY);
        package_member(&dir, "lid-rs-red-solo", "");
        Project::load_graph_at(&dir.join("Cargo.toml")).expect("cargo metadata")
    }

    /// Whether the packaging step wrote a member's tarball. This is what
    /// tells a `cargo package` that packaged from an invocation that named
    /// nothing: bare `cargo` prints its help and exits 0, so an exit status
    /// alone cannot say the step did any work.
    fn packaged(project: &Project, name: &str) -> bool {
        let target = project.target_directory().expect("the scratch workspace's target directory");
        target.join("package").join(format!("{name}-0.1.0.crate")).is_file()
    }

    /// A project's publishing members, sorted.
    fn publishers(project: &Project) -> Vec<String> {
        let mut members = project.publishing_members();
        members.sort();
        members
    }

    #[test]
    #[validates(spec::PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish)]
    fn phase_seven_runs_the_gate_in_order_packaging_every_publisher_at_once() {
        // The claim's own order, word for word: the LLD checks, then check,
        // clippy, doc, doctests, shape, conform, runtime, regen, lib tests,
        // free marks, shape counts, conform counts, the one package step
        // naming every publisher, `sync --check`, and the mutation step.
        let gate = vec![
            Step::LldChecks,
            Step::Check,
            Step::Clippy,
            Step::Doc,
            Step::DocTests,
            Step::Shape,
            Step::Conform,
            Step::Runtime,
            Step::Regen,
            Step::LibTests,
            Step::FreeMarks,
            Step::MarkCounts,
            Step::ShapeCounts,
            Step::ConformCounts,
            Step::Package(strings(&["a", "b"])),
            Step::SyncCheck,
            Step::Mutants,
        ];
        assert_eq!([plan(Phase::Seven, &strings(&["a", "b"]), &[]), plan(Phase::Five, &[], &[])], [gate, vec![Step::Red]]);
        // Who every publisher is: `xtask` and `lid-rs-pipeline` say `publish =
        // false`, so the published crates remain, and full metadata — which
        // lists the dependencies too, and they are not members — names the
        // same set. The list grows with the workspace: `lid-rs-shape` joined
        // it when slice 18's crate became a member, and `publishers` read it
        // from the metadata without being told.
        let published = strings(&["cargo-lid-rs", "lid-rs", "lid-rs-macros", "lid-rs-shape"]);
        let workspace = Project::load_at(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../Cargo.toml")).expect("cargo metadata");
        assert_eq!([publishers(&workspace), publishers(&fixture::workspace())], [published.clone(), published]);
        // And at once: the two forms differ only against a real workspace, so
        // the step is run against one. The control packages under either form,
        // which is what makes the failure below the invocation's shape rather
        // than a malformed fixture.
        let project = package_workspace("package-every-publisher-at-once");
        let alone = run_step(&project, None, &Step::Package(strings(&["lid-rs-red-solo"]))).map_err(String::from);
        // The dependent is named first, so the per-package form fails on the
        // first invocation rather than after packaging its sibling.
        let every = strings(&["lid-rs-red-dependent", "lid-rs-red-sibling", "lid-rs-red-solo"]);
        let at_once = run_step(&project, None, &Step::Package(every.clone())).map_err(String::from);
        // Packaged, not merely exited zero: the tarballs are the work the step
        // exists to do, and an invocation that named no package would leave
        // none of them behind while still succeeding.
        let tarballs: Vec<bool> = every.iter().map(|name| packaged(&project, name)).collect();
        let observed = (alone, at_once, tarballs);
        assert_eq!(observed, (Ok(()), Ok(()), vec![true, true, true]), "the control packages under either form; every publisher packages, and leaves its tarball, only at once");
    }

    #[test]
    #[validates(spec::AGateWithNothingToPackageNamesNoPackageStep)]
    fn a_gate_with_nothing_to_package_names_no_package_step() {
        let nothing = plan(Phase::Seven, &[], &[]);
        // By kind, and not by value. `Step::Package(vec![])` is exactly the
        // value an unconditional package step produces for a workspace with no
        // publishing member, and `args_of` flattens it into a bare `cargo
        // package` that packages every member — so "the empty one is absent" is
        // the wrong question: a step naming a package nobody asked for would
        // answer it and still be wrong. What the claim asserts is that no
        // `Step::Package` of any payload is in the plan at all.
        let packages: Vec<&Step> = nothing.iter().filter(|step| matches!(step, Step::Package(_))).collect();
        assert!(packages.is_empty(), "no package step of any payload, the empty one included: {packages:?} in {nothing:?}");
        // And nothing else is omitted with it: the rest of the floor is intact,
        // in README §4.5's order, ending at the mutation step exactly as the
        // publishing shape's floor does.
        let floor = vec![
            Step::LldChecks,
            Step::Check,
            Step::Clippy,
            Step::Doc,
            Step::DocTests,
            Step::Shape,
            Step::Conform,
            Step::Runtime,
            Step::Regen,
            Step::LibTests,
            Step::FreeMarks,
            Step::MarkCounts,
            Step::ShapeCounts,
            Step::ConformCounts,
            Step::SyncCheck,
            Step::Mutants,
        ];
        assert_eq!(nothing, floor, "the floor minus the package step, in order");
        // The regression guard, so the fix cannot be to drop the step: given
        // publishers, the one step naming all of them is still there, in its
        // own place between the conform-counts step and `sync --check`. Its place is read
        // as the steps either side of it and never as an ordinal: every step the
        // floor gains renumbers everything behind it, and the regen ahead of the
        // lib tests has already moved this one once. A step that is absent
        // altogether answers `None` here rather than an index to read neighbours
        // from, so the whole comparison is one `Option`.
        let publishing = strings(&["a", "b"]);
        let some = plan(Phase::Seven, &publishing, &[]);
        let at = some.iter().position(|step| *step == Step::Package(publishing.clone()));
        let neighbours = at.map(|at| (some.get(at.wrapping_sub(1)), some.get(at + 1)));
        assert_eq!(
            neighbours,
            Some((Some(&Step::ConformCounts), Some(&Step::SyncCheck))),
            "a workspace with publishers keeps its one package step, naming all of them, between the conform-counts step and `sync --check`: {some:?}"
        );
    }

    #[test]
    #[validates(spec::TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor)]
    fn the_regen_step_runs_immediately_before_lib_tests_in_the_phase_seven_floor() {
        // Position read as adjacency and as "behind", never as an ordinal. The
        // floor renumbers every time it gains a step — the package step already
        // moves `Step::SyncCheck` by one, and the regen moves everything behind
        // it — so a position written as a number asserts the length of the floor
        // ahead of it rather than anything the claim says.
        //
        // The four steps the regen runs behind are read as a set, by index, and
        // never as a contiguous window: their order among themselves is
        // `PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`'s
        // to assert, and it does, so a legitimate reorder of two of them must
        // not fail a validator named for the regen's own position. A validator
        // fails for the reason it names.
        //
        // Under both shapes the floor takes: with publishers and configured
        // steps, and with neither. The regen sits ahead of the package step and
        // the extra steps in either, so neither can move it.
        for seven in [plan(Phase::Seven, &strings(&["a"]), &[strings(&["mdbook", "build", "book"])]), plan(Phase::Seven, &[], &[])] {
            // One regen, and only one: a plan carrying a second one elsewhere
            // would satisfy the adjacency below while running the regen where
            // the claim does not put it.
            let regens: Vec<usize> = seven.iter().enumerate().filter(|(_, step)| **step == Step::Regen).map(|(at, _)| at).collect();
            assert_eq!(regens.len(), 1, "one regen step in the phase 7 plan, and only one, at {regens:?}: {seven:?}");
            // Immediately before the lib tests, which is the heart of it: the
            // tests read a tree the regen has just written.
            let at = regens[0];
            assert_eq!(seven.get(at + 1), Some(&Step::LibTests), "the step immediately after the regen is the lib tests: {seven:?}");
            // And behind each of the four that must precede it, as a set: a
            // workspace that does not compile is refused by the check step
            // before the regen's own build ever runs.
            for ahead in [Step::Check, Step::Clippy, Step::Doc, Step::DocTests] {
                let position = seven.iter().position(|step| *step == ahead).unwrap_or_else(|| panic!("the phase 7 plan runs {ahead:?} at all: {seven:?}"));
                assert!(position < at, "the regen runs behind {ahead:?}, which is at {position} against the regen's {at}: {seven:?}");
            }
        }
    }

    #[test]
    #[validates(spec::TheShapeStepRunsImmediatelyBeforeTheConformStepInThePhaseSevenFloor)]
    fn the_shape_step_runs_immediately_before_the_conform_step_in_the_phase_seven_floor() {
        // The regen's own position test's form: adjacency, never an ordinal,
        // under both shapes the floor takes — with publishers and configured
        // steps, and with neither — so neither the package step nor an extra
        // step can move what is asserted here.
        for seven in [plan(Phase::Seven, &strings(&["a"]), &[strings(&["mdbook", "build", "book"])]), plan(Phase::Seven, &[], &[])] {
            // One shape step, and only one: a second elsewhere would satisfy
            // the adjacency below while running the pass where the claim does
            // not put it.
            let shapes: Vec<usize> = seven.iter().enumerate().filter(|(_, step)| **step == Step::Shape).map(|(at, _)| at).collect();
            assert_eq!(shapes.len(), 1, "one shape step in the phase 7 plan, and only one, at {shapes:?}: {seven:?}");
            // Immediately before the conformance pass — never the regen, which
            // the conformance pass now sits ahead of — so the two steps that
            // write a crate's documents ahead of the regen run side by side.
            let at = shapes[0];
            assert_eq!(seven.get(at + 1), Some(&Step::Conform), "the step immediately after the shape step is the conformance pass: {seven:?}");
            // After the doctests, as the claim's own sentence places it; what
            // follows the conformance pass is its own claim's to assert.
            assert_eq!(at.checked_sub(1).and_then(|before| seven.get(before)), Some(&Step::DocTests), "the step immediately before the shape step is the doctests: {seven:?}");
        }
        // No other phase's plan runs the pass at all.
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let steps = plan(phase, &[], &[]);
            assert!(!steps.contains(&Step::Shape), "{phase:?}: {steps:?}");
        }
    }

    #[test]
    #[validates(spec::TheConformStepRunsImmediatelyBeforeTheRuntimeStepInThePhaseSevenFloor)]
    fn the_conform_step_runs_immediately_before_the_runtime_step_in_the_phase_seven_floor() {
        // The shape step's own position test's form: adjacency, never an
        // ordinal, under both shapes the floor takes — with publishers and
        // configured steps, and with neither.
        for seven in [plan(Phase::Seven, &strings(&["a"]), &[strings(&["mdbook", "build", "book"])]), plan(Phase::Seven, &[], &[])] {
            // One conformance pass, and only one: a second elsewhere would
            // satisfy the adjacency below while running the pass where the
            // claim does not put it.
            let passes: Vec<usize> = seven.iter().enumerate().filter(|(_, step)| **step == Step::Conform).map(|(at, _)| at).collect();
            assert_eq!(passes.len(), 1, "one conformance pass in the phase 7 plan, and only one, at {passes:?}: {seven:?}");
            // Immediately before the runtime pass, so the conformance
            // document is on disk before the runtime document is written.
            let at = passes[0];
            assert_eq!(seven.get(at + 1), Some(&Step::Runtime), "the step immediately after the conformance pass is the runtime pass: {seven:?}");
            // Behind the shape pass and ahead of the lib tests, as the claim's
            // own sentence places it — read by index, since which step sits
            // between is the neighbouring claims' to assert.
            let shape = seven.iter().position(|step| *step == Step::Shape).unwrap_or_else(|| panic!("the phase 7 plan runs the shape pass at all: {seven:?}"));
            let lib_tests = seven.iter().position(|step| *step == Step::LibTests).unwrap_or_else(|| panic!("the phase 7 plan runs the lib tests at all: {seven:?}"));
            assert!(shape < at && at < lib_tests, "the conformance pass at {at} runs behind the shape pass at {shape} and ahead of the lib tests at {lib_tests}: {seven:?}");
        }
        // No other phase's plan runs the pass at all.
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let steps = plan(phase, &[], &[]);
            assert!(!steps.contains(&Step::Conform), "{phase:?}: {steps:?}");
        }
    }

    #[test]
    #[validates(spec::TheRuntimeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor)]
    fn the_runtime_step_runs_immediately_before_the_regen_step_in_the_phase_seven_floor() {
        // The conformance step's own position test's form: adjacency, never
        // an ordinal, under both shapes the floor takes — with publishers and
        // configured steps, and with neither.
        for seven in [plan(Phase::Seven, &strings(&["a"]), &[strings(&["mdbook", "build", "book"])]), plan(Phase::Seven, &[], &[])] {
            // One runtime pass, and only one: a second elsewhere would
            // satisfy the adjacency below while running the pass where the
            // claim does not put it.
            let passes: Vec<usize> = seven.iter().enumerate().filter(|(_, step)| **step == Step::Runtime).map(|(at, _)| at).collect();
            assert_eq!(passes.len(), 1, "one runtime pass in the phase 7 plan, and only one, at {passes:?}: {seven:?}");
            // Immediately before the regen, so the runtime document is on
            // disk before the regen writes the trace documents.
            let at = passes[0];
            assert_eq!(seven.get(at + 1), Some(&Step::Regen), "the step immediately after the runtime pass is the regen: {seven:?}");
            // Behind the conformance pass and ahead of the lib tests, as the
            // claim's own sentence places it — read by index, since which
            // step sits between is the neighbouring claims' to assert.
            let conform = seven.iter().position(|step| *step == Step::Conform).unwrap_or_else(|| panic!("the phase 7 plan runs the conformance pass at all: {seven:?}"));
            let lib_tests = seven.iter().position(|step| *step == Step::LibTests).unwrap_or_else(|| panic!("the phase 7 plan runs the lib tests at all: {seven:?}"));
            assert!(conform < at && at < lib_tests, "the runtime pass at {at} runs behind the conformance pass at {conform} and ahead of the lib tests at {lib_tests}: {seven:?}");
        }
        // No other phase's plan runs the pass at all.
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let steps = plan(phase, &[], &[]);
            assert!(!steps.contains(&Step::Runtime), "{phase:?}: {steps:?}");
        }
    }

    #[test]
    #[validates(spec::TheRuntimeStepRunsTheRuntimeReportOverTheProject)]
    fn the_runtime_step_runs_the_runtime_report_over_the_project() {
        // The step's answer is the pass's own, refusal included — so an arm
        // that answered `Ok(())` regardless, or a `todo!()`, is no
        // implementation. `crate::runtime::report` refuses an unsafe
        // `runtime.capture` setting (an absolute path here) before it clears
        // anything or spawns the collecting suite (`runtime::config_of`,
        // `capture_setting`, `capture_spelled`, `capture_path`), so this
        // validator starts no nested `cargo test`. The success path — a
        // member's document reflecting a real collecting run's findings — is
        // `runtime`'s own claim,
        // `AMembersDocumentReflectsItsRealCollectingRunsFindings`, validated
        // there, over a fixture only that slice's own private test module
        // (`probed_fixture`) can build.
        let (dir, _) = fixture::two_member_workspace("runtime-step-refuses", "", "");
        std::fs::write(
            dir.join("Cargo.toml"),
            "[workspace]\nresolver = \"2\"\nmembers = [\"owner\", \"app\"]\n\n[workspace.metadata.lid_rs]\nruntime = { capture = \"/abs\" }\n",
        )
        .expect("workspace manifest");
        let refusing = Project::load_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        let step = run_step(&refusing, None, &Step::Runtime).map_err(String::from);
        assert!(step.is_err(), "an unsafe `runtime.capture` setting refuses the step: {step:?}");
        assert_eq!(
            step,
            crate::runtime::report(&refusing).map_err(String::from),
            "the step's answer is the runtime report's own, refusal included"
        );
    }

    /// The document `shape_report` writes for a library member named `name`
    /// holding no finding, spelled out as `shape_report`'s own template has it
    /// — written here, never rendered through `shape_report::document_for` or
    /// `slice_table_text`. `slices` names the member's own slices (module or
    /// crate-root), sorted, each rendered at the workspace's default `warn`
    /// level with zero findings; an empty slice list still gets the per-slice
    /// table's header and separator row, with no `(no slice)` row since this
    /// fixture's members hold no finding to leave unattributed.
    fn empty_shape_document(name: &str, slices: &[&str]) -> String {
        let mut doc = format!(
            "# Shape findings — {name}\n\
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
             |---|---|---|\n"
        );
        for slice in slices {
            doc.push_str(&format!("| {slice} | warn | 0 |\n"));
        }
        doc.push_str("\n| Slice | Pinned |\n|---|---|\n");
        for slice in slices {
            doc.push_str(&format!("| {slice} | 0 |\n"));
        }
        doc
    }

    #[test]
    #[validates(spec::TheShapeStepRunsTheShapeReportOverTheProject)]
    fn the_shape_step_runs_the_shape_report_over_the_project() {
        // Two library members, each an empty library: the pass finds nothing in
        // either, and writes each its own document all the same.
        let (dir, project) = fixture::two_member_workspace("shape-step-runs", "", "");
        for member in ["owner", "app"] {
            assert!(!dir.join(member).join("docs/intent/shape.md").exists(), "{member}: no document before the step runs");
        }
        assert_eq!(run_step(&project, None, &Step::Shape).map_err(String::from), Ok(()), "warn, by default, and nothing found");
        // Written, and not merely answered for: an arm that answered `Ok(())`
        // without running the pass leaves neither file behind.
        let written: Vec<String> = ["owner", "app"]
            .iter()
            .map(|member| std::fs::read_to_string(dir.join(member).join("docs/intent/shape.md")).unwrap_or_else(|e| format!("{member}: no document: {e}")))
            .collect();
        assert_eq!(
            written,
            [empty_shape_document("owner", &["m"]), empty_shape_document("app", &[])],
            "every library member's document, written afresh"
        );
        // And the step's answer is the pass's own, a refusal included: the same
        // workspace configured to deny, holding one unmarked public leaf in a
        // slice's `mod.rs`, is refused naming the total — so an arm that ran the
        // pass and answered `Ok(())` regardless is no implementation either.
        let (dir, _) = fixture::two_member_workspace("shape-step-denies", "", "");
        std::fs::write(dir.join("Cargo.toml"), "[workspace]\nresolver = \"2\"\nmembers = [\"owner\", \"app\"]\n\n[workspace.metadata.lid_rs]\nshape = { level = \"deny\" }\n")
            .expect("workspace manifest");
        std::fs::write(dir.join("owner/src/lib.rs"), "pub mod hello;\n").expect("lib");
        std::fs::create_dir_all(dir.join("owner/src/hello")).expect("slice dir");
        std::fs::write(dir.join("owner/src/hello/lld.md"), "# hello\n").expect("lld");
        std::fs::write(dir.join("owner/src/hello/mod.rs"), "pub fn counted() { let total = left + right; answer(total) }\n").expect("module");
        let denying = Project::load_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        assert_eq!(run_step(&denying, None, &Step::Shape).map_err(String::from), Err("shape: 1 finding(s) at level deny, in hello".to_string()));
    }

    /// A conformance document for a library member named `name`, spelled out
    /// as `conformance::document_text` renders one rather than rendered
    /// through it: the header, the generated-by line, then the per-slice
    /// table with one row per `(slice, findings)` pair at the default `warn`
    /// level. No crate-wide rule table, which only the shape document has, and
    /// no finding lines, which the ratchet never reads past the table for —
    /// so with every count at zero it is also the very document the pass
    /// writes for a member holding no finding.
    fn conformance_document(name: &str, slices: &[(&str, u32)]) -> String {
        let mut doc = format!(
            "# Conformance findings — {name}\n\
             \n\
             Generated by `cargo lid-rs conform`; do not edit.\n\
             \n\
             | Slice | Level | Findings |\n\
             |---|---|---|\n"
        );
        for (slice, findings) in slices {
            doc.push_str(&format!("| {slice} | warn | {findings} |\n"));
        }
        doc
    }

    #[test]
    #[validates(spec::TheConformStepRunsTheConformanceReportOverTheProject)]
    fn the_conform_step_runs_the_conformance_report_over_the_project() {
        // Two library members, each an empty library: the pass finds nothing in
        // either, and writes each its own document all the same.
        let (dir, project) = fixture::two_member_workspace("conform-step-runs", "", "");
        for member in ["owner", "app"] {
            assert!(!dir.join(member).join("docs/intent/conformance.md").exists(), "{member}: no document before the step runs");
        }
        assert_eq!(run_step(&project, None, &Step::Conform).map_err(String::from), Ok(()), "warn, by default, and nothing found");
        // Written, and not merely answered for: an arm that answered `Ok(())`
        // without running the pass leaves neither file behind. `owner` holds
        // the fixture's one slice, `m`; `app` holds none, so its table is the
        // header alone.
        let written: Vec<String> = ["owner", "app"]
            .iter()
            .map(|member| {
                std::fs::read_to_string(dir.join(member).join("docs/intent/conformance.md")).unwrap_or_else(|e| format!("{member}: no document: {e}"))
            })
            .collect();
        assert_eq!(
            written,
            [conformance_document("owner", &[("m", 0)]), conformance_document("app", &[])],
            "every library member's document, written afresh"
        );
        // And the step's answer is the pass's own, a refusal included: the same
        // workspace configured with a level that is neither `warn` nor `deny`
        // is refused with the configuration reader's own words — so an arm
        // that ran the pass and answered `Ok(())` regardless, or answered an
        // error of its own, is no implementation either.
        let (dir, _) = fixture::two_member_workspace("conform-step-refuses", "", "");
        std::fs::write(
            dir.join("Cargo.toml"),
            "[workspace]\nresolver = \"2\"\nmembers = [\"owner\", \"app\"]\n\n[workspace.metadata.lid_rs]\nconformance = { level = \"bogus\" }\n",
        )
        .expect("workspace manifest");
        let refusing = Project::load_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        assert_eq!(
            run_step(&refusing, None, &Step::Conform).map_err(String::from),
            Err("`conformance.level` must be \"warn\" or \"deny\", found \"bogus\"".to_string())
        );
    }

    #[test]
    #[validates(spec::TheFreeMarksStepRunsImmediatelyAfterLibTestsInThePhaseSevenFloor)]
    fn the_free_marks_step_runs_immediately_after_lib_tests_in_the_phase_seven_floor() {
        // The regen's own position test's form: adjacency, never an ordinal,
        // under both shapes the floor takes — with publishers and configured
        // steps, and with neither — so the package step and an extra step are
        // each present in one shape and absent in the other.
        for seven in [plan(Phase::Seven, &strings(&["a"]), &[strings(&["mdbook", "build", "book"])]), plan(Phase::Seven, &[], &[])] {
            // One free-marks step, and only one: a second elsewhere would
            // satisfy the adjacency below while running the ratchet where the
            // claim does not put it.
            let ratchets: Vec<usize> = seven.iter().enumerate().filter(|(_, step)| **step == Step::FreeMarks).map(|(at, _)| at).collect();
            assert_eq!(ratchets.len(), 1, "one free-marks step in the phase 7 plan, and only one, at {ratchets:?}: {seven:?}");
            // Immediately after the lib tests.
            let at = ratchets[0];
            assert_eq!(at.checked_sub(1).and_then(|before| seven.get(before)), Some(&Step::LibTests), "the step immediately before the free-marks step is the lib tests: {seven:?}");
            // And ahead of every step that pays for a tarball build, a sync
            // check, a mutation run or a configured extra — read as a set, by
            // kind, since the package step's payload and an extra's entry are
            // no part of what is claimed.
            let behind: Vec<usize> = seven
                .iter()
                .enumerate()
                .filter(|(_, step)| matches!(step, Step::Package(_) | Step::SyncCheck | Step::Mutants | Step::Extra(_)))
                .map(|(position, _)| position)
                .collect();
            assert!(!behind.is_empty() && behind.iter().all(|&position| position > at), "the package, sync, mutation and extra steps all run behind the ratchet at {at}: {behind:?} in {seven:?}");
        }
        // No other phase's plan runs the ratchet at all.
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let steps = plan(phase, &[], &[]);
            assert!(!steps.contains(&Step::FreeMarks), "{phase:?}: {steps:?}");
        }
    }

    #[test]
    #[validates(spec::TheMarkCountsStepRunsImmediatelyAfterTheFreeMarksStepInThePhaseSevenFloor)]
    fn the_mark_counts_step_runs_immediately_after_the_free_marks_step_in_the_phase_seven_floor() {
        // The free-marks step's own position test's form: adjacency, never an
        // ordinal, under both shapes the floor takes — with publishers and
        // configured steps, and with neither.
        for seven in [plan(Phase::Seven, &strings(&["a"]), &[strings(&["mdbook", "build", "book"])]), plan(Phase::Seven, &[], &[])] {
            // One mark-counts step, and only one: a second elsewhere would
            // satisfy the adjacency below while running the ratchet where the
            // claim does not put it.
            let ratchets: Vec<usize> = seven.iter().enumerate().filter(|(_, step)| **step == Step::MarkCounts).map(|(at, _)| at).collect();
            assert_eq!(ratchets.len(), 1, "one mark-counts step in the phase 7 plan, and only one, at {ratchets:?}: {seven:?}");
            // Immediately after the free-marks step.
            let at = ratchets[0];
            assert_eq!(at.checked_sub(1).and_then(|before| seven.get(before)), Some(&Step::FreeMarks), "the step immediately before the mark-counts step is the free-marks step: {seven:?}");
            // And ahead of every step that pays for a tarball build, a sync
            // check, a mutation run or a configured extra — read as a set, by
            // kind, since the package step's payload and an extra's entry are
            // no part of what is claimed.
            let behind: Vec<usize> = seven
                .iter()
                .enumerate()
                .filter(|(_, step)| matches!(step, Step::Package(_) | Step::SyncCheck | Step::Mutants | Step::Extra(_)))
                .map(|(position, _)| position)
                .collect();
            assert!(!behind.is_empty() && behind.iter().all(|&position| position > at), "the package, sync, mutation and extra steps all run behind the mark-counts step at {at}: {behind:?} in {seven:?}");
        }
        // No other phase's plan runs the ratchet at all.
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let steps = plan(phase, &[], &[]);
            assert!(!steps.contains(&Step::MarkCounts), "{phase:?}: {steps:?}");
        }
    }

    #[test]
    #[validates(spec::TheShapeCountsStepRunsImmediatelyAfterTheMarkCountsStepInThePhaseSevenFloor)]
    fn the_shape_counts_step_runs_immediately_after_the_mark_counts_step_in_the_phase_seven_floor() {
        // The free-marks step's own position test's form: adjacency, never an
        // ordinal, under both shapes the floor takes — with publishers and
        // configured steps, and with neither.
        for seven in [plan(Phase::Seven, &strings(&["a"]), &[strings(&["mdbook", "build", "book"])]), plan(Phase::Seven, &[], &[])] {
            // One shape-counts step, and only one: a second elsewhere would
            // satisfy the adjacency below while running the ratchet where the
            // claim does not put it.
            let ratchets: Vec<usize> = seven.iter().enumerate().filter(|(_, step)| **step == Step::ShapeCounts).map(|(at, _)| at).collect();
            assert_eq!(ratchets.len(), 1, "one shape-counts step in the phase 7 plan, and only one, at {ratchets:?}: {seven:?}");
            // Immediately after the mark-counts step, the two ratchets side by
            // side.
            let at = ratchets[0];
            assert_eq!(at.checked_sub(1).and_then(|before| seven.get(before)), Some(&Step::MarkCounts), "the step immediately before the shape-counts step is the mark-counts step: {seven:?}");
            // And ahead of every step that pays for a tarball build, a sync
            // check, a mutation run or a configured extra, read as a set, by
            // kind.
            let behind: Vec<usize> = seven
                .iter()
                .enumerate()
                .filter(|(_, step)| matches!(step, Step::Package(_) | Step::SyncCheck | Step::Mutants | Step::Extra(_)))
                .map(|(position, _)| position)
                .collect();
            assert!(!behind.is_empty() && behind.iter().all(|&position| position > at), "the package, sync, mutation and extra steps all run behind the shape-counts step at {at}: {behind:?} in {seven:?}");
        }
        // No other phase's plan runs the ratchet at all.
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let steps = plan(phase, &[], &[]);
            assert!(!steps.contains(&Step::ShapeCounts), "{phase:?}: {steps:?}");
        }
    }

    #[test]
    #[validates(spec::TheConformCountsStepRunsImmediatelyAfterTheShapeCountsStepInThePhaseSevenFloor)]
    fn the_conform_counts_step_runs_immediately_after_the_shape_counts_step_in_the_phase_seven_floor() {
        // The shape-counts step's own position test's form: adjacency, never
        // an ordinal, under both shapes the floor takes — with publishers and
        // configured steps, and with neither.
        for seven in [plan(Phase::Seven, &strings(&["a"]), &[strings(&["mdbook", "build", "book"])]), plan(Phase::Seven, &[], &[])] {
            // One conform-counts step, and only one: a second elsewhere would
            // satisfy the adjacency below while running the ratchet where the
            // claim does not put it.
            let ratchets: Vec<usize> = seven.iter().enumerate().filter(|(_, step)| **step == Step::ConformCounts).map(|(at, _)| at).collect();
            assert_eq!(ratchets.len(), 1, "one conform-counts step in the phase 7 plan, and only one, at {ratchets:?}: {seven:?}");
            // Immediately after the shape-counts step, the workspace's three
            // in-process ratchets back to back.
            let at = ratchets[0];
            assert_eq!(at.checked_sub(1).and_then(|before| seven.get(before)), Some(&Step::ShapeCounts), "the step immediately before the conform-counts step is the shape-counts step: {seven:?}");
            // And ahead of every step that pays for a tarball build, a sync
            // check, a mutation run or a configured extra, read as a set, by
            // kind.
            let behind: Vec<usize> = seven
                .iter()
                .enumerate()
                .filter(|(_, step)| matches!(step, Step::Package(_) | Step::SyncCheck | Step::Mutants | Step::Extra(_)))
                .map(|(position, _)| position)
                .collect();
            assert!(!behind.is_empty() && behind.iter().all(|&position| position > at), "the package, sync, mutation and extra steps all run behind the conform-counts step at {at}: {behind:?} in {seven:?}");
        }
        // No other phase's plan runs the ratchet at all.
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let steps = plan(phase, &[], &[]);
            assert!(!steps.contains(&Step::ConformCounts), "{phase:?}: {steps:?}");
        }
    }

    /// A slice → free-count map, from literal pairs.
    fn free_counts(pairs: &[(&str, u32)]) -> BTreeMap<String, u32> {
        pairs.iter().map(|(slice, free)| ((*slice).to_string(), *free)).collect()
    }

    /// One rise, from literals.
    fn rise(slice: &str, committed: u32, working: u32) -> FreeMarkRise {
        FreeMarkRise { slice: slice.to_string(), committed, working }
    }

    /// The workspace-relative path every parser test names its document by.
    const TRACE: &str = "owner/docs/intent/trace.md";

    #[test]
    #[validates(spec::ASectionsFreeCountIsKeyedByItsOwnHeadingNeverThePreamble)]
    fn a_sections_free_count_is_keyed_by_its_own_heading_never_the_preamble() {
        // The crate-wide ledger line sits above either heading in the very
        // shape a section's own line takes; all three free counts differ, so
        // a count read from the wrong line shows up under the wrong key.
        let document = "# Trace — owner\n\
                        \n\
                        Claims: 9 controlled, 9 free, 18 total.\n\
                        \n\
                        ## alpha\n\
                        \n\
                        Claims: 1 controlled, 2 free, 3 total.\n\
                        \n\
                        | Claim | Validated |\n\
                        \n\
                        ## beta \n\
                        \n\
                        Claims: 3 controlled, 4 free, 7 total.\n";
        assert_eq!(
            free_marks_by_slice(Path::new(TRACE), document).map_err(String::from),
            Ok(free_counts(&[("alpha", 2), ("beta", 4)])),
            "each section's own count under its own trimmed heading"
        );
        // The split itself: two sections, named by their trimmed headings, the
        // preamble in neither and each carrying its own ledger line alone.
        let sections = slice_sections(document);
        let names: Vec<&str> = sections.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["alpha", "beta"], "one section per `## ` line, the heading trimmed: {sections:?}");
        let own = [("alpha", "2 free"), ("beta", "4 free")];
        for ((name, body), (expected, count)) in sections.iter().zip(own) {
            assert!(body.contains(count), "{name}'s body carries its own ledger line, {expected}'s: {body:?}");
            assert!(!body.contains("9 free"), "{name}'s body carries none of the preamble: {body:?}");
            assert!(!body.contains("## "), "{name}'s body stops at the next heading: {body:?}");
        }
    }

    #[test]
    #[validates(spec::AWellFormedClaimsLineAnswersItsSlicesFreeCount)]
    fn a_well_formed_claims_line_answers_its_slices_free_count() {
        let path = Path::new(TRACE);
        // The line as `ledger_line` renders it, below a blank line and above a
        // table, as a section body holds it.
        assert_eq!(free_count_in_section(path, "alpha", "\nClaims: 1 controlled, 2 free, 3 total.\n\n| Claim | Validated |\n").map_err(String::from), Ok(2));
        // A count of more than one digit, and zero: the whole middle field is
        // the count.
        assert_eq!(free_count_in_section(path, "alpha", "Claims: 40 controlled, 263 free, 303 total.\n").map_err(String::from), Ok(263));
        assert_eq!(free_count_in_section(path, "alpha", "Claims: 5 controlled, 0 free, 5 total.\n").map_err(String::from), Ok(0));
        // The first line beginning `Claims: ` is the one read, not a later one.
        assert_eq!(
            free_count_in_section(path, "alpha", "Claims: 1 controlled, 12 free, 13 total.\nClaims: 0 controlled, 5 free, 5 total.\n").map_err(String::from),
            Ok(12)
        );
    }

    #[test]
    #[validates(spec::AMissingOrMalformedClaimsLineRefusesNamingTheFileAndSlice)]
    fn a_missing_or_malformed_claims_line_refuses_naming_the_file_and_slice() {
        let path = Path::new(TRACE);
        let bodies = [
            ("no ledger line at all", "\n| Claim | Validated |\n"),
            ("two fields", "Claims: 1 controlled, 2 free.\n"),
            ("four fields", "Claims: 1 controlled, 2 free, 3 total, 4 more.\n"),
            ("a middle field not ending ` free`", "Claims: 1 controlled, 2 loose, 3 total.\n"),
            ("a count that is not a number", "Claims: 1 controlled, x free, 3 total.\n"),
            ("a count below zero", "Claims: 1 controlled, -1 free, 3 total.\n"),
        ];
        for (case, body) in bodies {
            let answer = free_count_in_section(path, "gamma", body).map_err(String::from);
            let named = answer.as_ref().err().is_some_and(|err| err.contains(TRACE) && err.contains("gamma"));
            assert!(named, "{case}: refused naming the file and the slice, never read as a count: {answer:?}");
        }
    }

    #[test]
    #[validates(spec::ADocumentWithNoSlicesAnswersTheEmptyFreeMarksMap)]
    fn a_document_with_no_slices_answers_the_empty_free_marks_map() {
        let path = Path::new(TRACE);
        // The empty string an absent document folds to, and a document holding
        // only the crate-wide ledger line: neither has a section to count.
        assert_eq!(free_marks_by_slice(path, "").map_err(String::from), Ok(BTreeMap::new()), "the empty document");
        assert_eq!(
            free_marks_by_slice(path, "# Trace — owner\n\nClaims: 9 controlled, 9 free, 18 total.\n").map_err(String::from),
            Ok(BTreeMap::new()),
            "a preamble and no `## ` line"
        );
    }

    #[test]
    #[validates(spec::AnAbsentWorkingCopyAnswersNoDocumentTheSameAsAnAbsentCommittedOne)]
    fn an_absent_working_copy_answers_no_document_the_same_as_an_absent_committed_one() {
        // A directory and nothing else, as the workspace root: no trace
        // document in it at all.
        let dir = fixture::scratch("free-marks-absent-working-copy");
        let metadata = serde_json::json!({"workspace_root": dir, "target_directory": dir.join("target"), "packages": []});
        let project = Project::from_json(&metadata.to_string()).expect("parses");
        assert_eq!(working_document(&project, Path::new(TRACE)).map_err(String::from), Ok(None), "nothing there is no document, never a refusal");
        // The control: the same path, once written, is read — so the `None`
        // above is the absence's answer, not the leaf's only one.
        std::fs::create_dir_all(dir.join("owner/docs/intent")).expect("dirs");
        std::fs::write(dir.join(TRACE), "# Trace — owner\n").expect("document");
        assert_eq!(
            working_document(&project, Path::new(TRACE)).map_err(String::from),
            Ok(Some("# Trace — owner\n".to_string())),
            "a present working copy is its text"
        );
    }

    #[test]
    #[validates(spec::ASlicesFreeCountRisingFromTheCommittedMapIsARise)]
    fn a_slices_free_count_rising_from_the_committed_map_is_a_rise() {
        assert_eq!(free_mark_rises(&free_counts(&[("alpha", 1)]), &free_counts(&[("alpha", 3)])), [rise("alpha", 1, 3)]);
    }

    #[test]
    #[validates(spec::ASliceAbsentFromTheCommittedMapIsComparedAgainstZero)]
    fn a_slice_absent_from_the_committed_map_is_compared_against_zero() {
        // A slice new since `HEAD` with free marks is a rise from zero; one
        // with none is no rise at all.
        assert_eq!(free_mark_rises(&BTreeMap::new(), &free_counts(&[("fresh", 2), ("clean", 0)])), [rise("fresh", 0, 2)]);
    }

    #[test]
    #[validates(spec::ACountEqualToOrBelowTheCommittedOneIsNoRise)]
    fn a_count_equal_to_or_below_the_committed_one_is_no_rise() {
        let committed = free_counts(&[("same", 3), ("fell", 5), ("gone", 4)]);
        let working = free_counts(&[("same", 3), ("fell", 2)]);
        assert_eq!(free_mark_rises(&committed, &working), [], "an unchanged count, a fallen one, and a slice that disappeared all pass");
    }

    /// Whether `line` holds every one of `parts`, each after the one before.
    fn in_order(line: &str, parts: &[&str]) -> bool {
        parts
            .iter()
            .try_fold(0, |from, part| line.get(from..).and_then(|rest| rest.find(part)).map(|at| from + at + part.len()))
            .is_some()
    }

    #[test]
    #[validates(spec::AnyRiseRefusesNamingTheCrateSliceCommittedAndNewCounts)]
    fn any_rise_refuses_naming_the_crate_slice_committed_and_new_counts() {
        // One rise's line names the crate, the slice, the committed count and
        // the new one, in that order — counts chosen to appear nowhere else in
        // the line's other parts.
        let line = free_mark_rise_line("owner", &rise("alpha", 7, 12), "free marks");
        assert!(in_order(&line, &["owner", "alpha", "7", "12"]), "crate, slice, committed, new: {line:?}");
        assert!(!line.contains('\n'), "one rise, one line: {line:?}");
        // The refusal: one such line per rise, crate by crate, and nothing for
        // a crate that has none.
        let rises = [
            ("app".to_string(), vec![rise("beta", 0, 1)]),
            ("lid-rs-macros".to_string(), Vec::new()),
            ("owner".to_string(), vec![rise("alpha", 7, 12), rise("gamma", 2, 4)]),
        ];
        let err = String::from(free_marks_refusal(&rises, "free marks").expect_err("any rise refuses"));
        let lines: Vec<&str> = err.lines().collect();
        let expected = [
            free_mark_rise_line("app", &rise("beta", 0, 1), "free marks"),
            free_mark_rise_line("owner", &rise("alpha", 7, 12), "free marks"),
            free_mark_rise_line("owner", &rise("gamma", 2, 4), "free marks"),
        ];
        assert_eq!(lines, expected, "every rise's own line, crate by crate");
    }

    #[test]
    #[validates(spec::NoRiseAnywherePassesTheFreeMarksStep)]
    fn no_rise_anywhere_passes_the_free_marks_step() {
        assert_eq!(free_marks_refusal(&[], "free marks").map_err(String::from), Ok(()), "no crates at all");
        assert_eq!(
            free_marks_refusal(&[("owner".to_string(), Vec::new()), ("app".to_string(), Vec::new())], "free marks").map_err(String::from),
            Ok(()),
            "crates, none risen"
        );
    }

    /// A trace document holding one crate-wide ledger line and one section per
    /// `(slice, free)` pair — the shape `lid_rs::trace` renders, spelled out
    /// here rather than rendered through it.
    fn trace_document(name: &str, sections: &[(&str, u32)]) -> String {
        let mut doc = format!("# Trace — {name}\n\nClaims: 0 controlled, 99 free, 99 total.\n");
        for (slice, free) in sections {
            doc.push_str(&format!("\n## {slice}\n\nClaims: 1 controlled, {free} free, {} total.\n", free + 1));
        }
        doc
    }

    #[test]
    #[validates(spec::TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember)]
    fn the_free_marks_step_runs_the_ratchet_over_every_library_member() {
        // `owner` commits a trace document with two free marks in `m`; `app`
        // is left as the fixture leaves it, with no trace document committed
        // or working — a library member that never writes one, as
        // `lid-rs-macros` does not.
        let (dir, project) = fixture::two_member_workspace("free-marks-step-runs", "", "");
        std::fs::create_dir_all(dir.join("owner/docs/intent")).expect("dirs");
        std::fs::write(dir.join(TRACE), trace_document("owner", &[("m", 2)])).expect("owner's trace document");
        fixture::git(&dir, &["add", "-A"]);
        fixture::git(&dir, &["commit", "-q", "-m", "owner's trace document"]);
        assert_eq!(
            run_step(&project, None, &Step::FreeMarks).map_err(String::from),
            Ok(()),
            "as committed: nothing rose, and `app`'s absence is neither a rise nor a refusal"
        );
        // A rise in the working copy is refused, naming the crate, the slice
        // and both counts.
        std::fs::write(dir.join(TRACE), trace_document("owner", &[("m", 5)])).expect("a risen working copy");
        let err = String::from(run_step(&project, None, &Step::FreeMarks).expect_err("a risen slice refuses the step"));
        assert_eq!(err, free_mark_rise_line("owner", &rise("m", 2, 5), "free marks"), "the one rise, and nothing else");
        assert!(in_order(&err, &["owner", "m", "2", "5"]), "naming the crate, the slice, and both counts: {err}");
        // A fall is what the burn-down is: it passes, and so does the
        // committed count unchanged.
        std::fs::write(dir.join(TRACE), trace_document("owner", &[("m", 1)])).expect("a lowered working copy");
        assert_eq!(run_step(&project, None, &Step::FreeMarks).map_err(String::from), Ok(()), "a lowered count passes");
        // Every library member is read, `HEAD`'s absence included: `app`
        // gains a working copy with free marks in a slice `HEAD` never saw,
        // and both crates' rises are refused, sorted by crate name.
        std::fs::write(dir.join(TRACE), trace_document("owner", &[("m", 4)])).expect("owner risen again");
        std::fs::create_dir_all(dir.join("app/docs/intent")).expect("dirs");
        std::fs::write(dir.join("app/docs/intent/trace.md"), trace_document("app", &[("n", 3)])).expect("app's first working copy");
        let err = String::from(run_step(&project, None, &Step::FreeMarks).expect_err("both crates rose"));
        let lines: Vec<&str> = err.lines().collect();
        assert_eq!(
            lines,
            [free_mark_rise_line("app", &rise("n", 0, 3), "free marks"), free_mark_rise_line("owner", &rise("m", 2, 4), "free marks")],
            "every member's rises, by crate name"
        );
    }

    /// A trace document like [`trace_document`] but carrying each section's
    /// own `Marks: ` line directly below its `Claims: ` line, and the
    /// crate-wide preamble's own `Marks: ` line — the two lines `marks_line`
    /// renders, spelled out here rather than rendered through it, so the
    /// mark-count ratchet's own tests can set both counts independently of
    /// the free-mark ratchet's own fixture.
    fn marks_trace_document(name: &str, preamble: (u32, u32), sections: &[(&str, u32, u32)]) -> String {
        let mut doc = format!(
            "# Trace — {name}\n\nClaims: 0 controlled, 99 free, 99 total.\nMarks: {} untraced, {} untyped-error.\n",
            preamble.0, preamble.1
        );
        for (slice, untraced, untyped_error) in sections {
            doc.push_str(&format!("\n## {slice}\n\nClaims: 1 controlled, 1 free, 2 total.\nMarks: {untraced} untraced, {untyped_error} untyped-error.\n"));
        }
        doc
    }

    #[test]
    #[validates(spec::AWellFormedMarksLineAnswersItsSlicesUntracedCount)]
    fn a_well_formed_marks_line_answers_its_slices_untraced_count() {
        let path = Path::new(TRACE);
        // The line as `marks_line` renders it, directly below a claim ledger
        // line, as a section body holds it.
        assert_eq!(
            untraced_count_in_section(path, "alpha", "Claims: 1 controlled, 2 free, 3 total.\nMarks: 3 untraced, 0 untyped-error.\n").map_err(String::from),
            Ok(3)
        );
        // A count of more than one digit, and zero: the first field alone is
        // the count, the second field's own suffix untouched.
        assert_eq!(untraced_count_in_section(path, "alpha", "Marks: 61 untraced, 25 untyped-error.\n").map_err(String::from), Ok(61));
        assert_eq!(untraced_count_in_section(path, "alpha", "Marks: 0 untraced, 4 untyped-error.\n").map_err(String::from), Ok(0));
        // The first line beginning `Marks: ` is the one read, not a later one.
        assert_eq!(
            untraced_count_in_section(path, "alpha", "Marks: 1 untraced, 2 untyped-error.\nMarks: 9 untraced, 9 untyped-error.\n").map_err(String::from),
            Ok(1)
        );
    }

    #[test]
    #[validates(spec::AWellFormedMarksLineAnswersItsSlicesUntypedErrorCount)]
    fn a_well_formed_marks_line_answers_its_slices_untyped_error_count() {
        let path = Path::new(TRACE);
        // The line as `marks_line` renders it, directly below a claim ledger
        // line, as a section body holds it.
        assert_eq!(
            untyped_error_count_in_section(path, "alpha", "Claims: 1 controlled, 2 free, 3 total.\nMarks: 3 untraced, 2 untyped-error.\n")
                .map_err(String::from),
            Ok(2)
        );
        // A count of more than one digit, and zero: the second field alone is
        // the count, the first field's own suffix untouched.
        assert_eq!(untyped_error_count_in_section(path, "alpha", "Marks: 61 untraced, 25 untyped-error.\n").map_err(String::from), Ok(25));
        assert_eq!(untyped_error_count_in_section(path, "alpha", "Marks: 4 untraced, 0 untyped-error.\n").map_err(String::from), Ok(0));
        // The first line beginning `Marks: ` is the one read, not a later one.
        assert_eq!(
            untyped_error_count_in_section(path, "alpha", "Marks: 1 untraced, 2 untyped-error.\nMarks: 9 untraced, 9 untyped-error.\n").map_err(String::from),
            Ok(2)
        );
    }

    #[test]
    #[validates(spec::AMissingOrMalformedMarksLineRefusesNamingTheFileAndSlice)]
    fn a_missing_or_malformed_marks_line_refuses_naming_the_file_and_slice() {
        let path = Path::new(TRACE);
        // Shared: neither extractor can read a count from any of these, since
        // the line either is not there at all, or does not split into
        // exactly two `", "`-separated fields.
        let shared = [
            ("no `Marks: ` line at all", "\n| Claim | Validated |\n"),
            ("one field, not two", "Marks: 3 untraced\n"),
            ("three fields, not two", "Marks: 3 untraced, 2 untyped-error., extra\n"),
        ];
        for (case, body) in shared {
            let untraced = untraced_count_in_section(path, "gamma", body).map_err(String::from);
            let named_untraced = untraced.as_ref().err().is_some_and(|err| err.contains(TRACE) && err.contains("gamma"));
            assert!(named_untraced, "{case}: untraced_count_in_section refused naming the file and the slice, never read as a count: {untraced:?}");
            let untyped_error = untyped_error_count_in_section(path, "gamma", body).map_err(String::from);
            let named_untyped_error = untyped_error.as_ref().err().is_some_and(|err| err.contains(TRACE) && err.contains("gamma"));
            assert!(named_untyped_error, "{case}: untyped_error_count_in_section refused naming the file and the slice, never read as a count: {untyped_error:?}");
        }
        // Once each extractor is the only one broken by it: its own field
        // missing its own suffix, and its own field not a number — the other
        // extractor's own field untouched and still well-formed, so a
        // negative that broke both fields at once could not show one
        // extractor answering correctly while the other refuses.
        let untraced_only = [
            ("the untraced field missing its own suffix", "Marks: 3 loose, 2 untyped-error.\n"),
            ("the untraced field not a number", "Marks: x untraced, 2 untyped-error.\n"),
        ];
        for (case, body) in untraced_only {
            let broken = untraced_count_in_section(path, "gamma", body).map_err(String::from);
            let named = broken.as_ref().err().is_some_and(|err| err.contains(TRACE) && err.contains("gamma"));
            assert!(named, "{case}: untraced_count_in_section refused naming the file and the slice: {broken:?}");
            assert_eq!(
                untyped_error_count_in_section(path, "gamma", body).map_err(String::from),
                Ok(2),
                "{case}: the untyped-error field is untouched and still well-formed: {body:?}"
            );
        }
        let untyped_error_only = [
            ("the untyped-error field missing its own suffix", "Marks: 3 untraced, 2 nope\n"),
            ("the untyped-error field not a number", "Marks: 3 untraced, y untyped-error.\n"),
        ];
        for (case, body) in untyped_error_only {
            let broken = untyped_error_count_in_section(path, "gamma", body).map_err(String::from);
            let named = broken.as_ref().err().is_some_and(|err| err.contains(TRACE) && err.contains("gamma"));
            assert!(named, "{case}: untyped_error_count_in_section refused naming the file and the slice: {broken:?}");
            assert_eq!(
                untraced_count_in_section(path, "gamma", body).map_err(String::from),
                Ok(3),
                "{case}: the untraced field is untouched and still well-formed: {body:?}"
            );
        }
    }

    #[test]
    #[validates(spec::TheMarkCountsStepRunsTheRatchetOverEveryLibraryMembersTraceDocument)]
    fn the_mark_counts_step_runs_the_ratchet_over_every_library_members_trace_document() {
        // `owner` commits a trace document with two untraced marks and one
        // untyped-error mark in `m`; `app` is left as the fixture leaves it,
        // with no trace document committed or working. Owner's own committed
        // baseline is never touched again after this one commit.
        let (dir, project) = fixture::two_member_workspace("mark-counts-step-runs", "", "");
        std::fs::create_dir_all(dir.join("owner/docs/intent")).expect("dirs");
        let committed = marks_trace_document("owner", (0, 0), &[("m", 2, 1)]);
        std::fs::write(dir.join(TRACE), &committed).expect("owner's trace document");
        fixture::git(&dir, &["add", "-A"]);
        fixture::git(&dir, &["commit", "-q", "-m", "owner's trace document"]);
        assert_eq!(
            run_step(&project, None, &Step::MarkCounts).map_err(String::from),
            Ok(()),
            "as committed: nothing rose, and `app`'s absence is neither a rise nor a refusal"
        );
        // A working copy carrying no `## ` section at all — only its own
        // crate-wide preamble, deliberately given huge, unrelated counts —
        // answers no rise: `slice_sections` finds zero sections, so there is
        // no working slice that is not a seed, and the crate-wide line is
        // never read.
        std::fs::write(dir.join(TRACE), marks_trace_document("owner", (999, 999), &[])).expect("a section-less working copy");
        assert_eq!(
            run_step(&project, None, &Step::MarkCounts).map_err(String::from),
            Ok(()),
            "no `## ` sections at all: the crate-wide line is never read"
        );
        // Restored to its committed shape before the next case, so no later
        // case's own counts are disturbed by it.
        std::fs::write(dir.join(TRACE), &committed).expect("restored to the committed shape");
        assert_eq!(run_step(&project, None, &Step::MarkCounts).map_err(String::from), Ok(()), "restored: nothing rises");
        // The untraced count alone rises (2 → 5), the untyped-error count
        // unmoved (1 → 1) — refused under "untraced marks" alone.
        std::fs::write(dir.join(TRACE), marks_trace_document("owner", (0, 0), &[("m", 5, 1)])).expect("the untraced count risen alone");
        let err = String::from(run_step(&project, None, &Step::MarkCounts).expect_err("the untraced count rose alone"));
        assert_eq!(err, free_mark_rise_line("owner", &rise("m", 2, 5), "untraced marks"), "the untraced rise alone, named under its own noun");
        // The untyped-error count alone rises (1 → 4), the untraced count
        // back at its committed value (5 → 2) — refused under
        // "untyped-error marks" alone.
        std::fs::write(dir.join(TRACE), marks_trace_document("owner", (0, 0), &[("m", 2, 4)])).expect("the untyped-error count risen alone");
        let err = String::from(run_step(&project, None, &Step::MarkCounts).expect_err("the untyped-error count rose alone"));
        assert_eq!(err, free_mark_rise_line("owner", &rise("m", 1, 4), "untyped-error marks"), "the untyped-error rise alone, named under its own noun");
        // Both counts fall (2 → 1, 1 → 0), and a slice `HEAD` lacks appears
        // in the working copy at zero (`q`, absent → 0) — both pass, the
        // second because a seed compared against zero is no rise.
        std::fs::write(dir.join(TRACE), marks_trace_document("owner", (0, 0), &[("m", 1, 0), ("q", 0, 0)])).expect("both counts fallen, a seed slice at zero");
        assert_eq!(
            run_step(&project, None, &Step::MarkCounts).map_err(String::from),
            Ok(()),
            "both counts fell, and a slice `HEAD` lacks compares its zero seed against zero: no rise"
        );
        // `owner`'s untraced count rises again (2 → 4, its own committed
        // baseline unchanged throughout the test) and `app` gains its own
        // first working copy, a slice `HEAD` lacks entirely, with both
        // counts positive (`n`, 0 → 3 untraced, 0 → 2 untyped-error) — both
        // crates refuse, the untraced block (`app`, then `owner`, sorted by
        // crate name) joined by a newline to the untyped-error block (`app`
        // alone).
        std::fs::write(dir.join(TRACE), marks_trace_document("owner", (0, 0), &[("m", 4, 1)])).expect("owner's untraced count risen again, untyped-error unchanged");
        std::fs::create_dir_all(dir.join("app/docs/intent")).expect("dirs");
        std::fs::write(dir.join("app/docs/intent/trace.md"), marks_trace_document("app", (0, 0), &[("n", 3, 2)])).expect("app's first working copy");
        let err = String::from(run_step(&project, None, &Step::MarkCounts).expect_err("both crates rose, on both counts and one"));
        let lines: Vec<&str> = err.lines().collect();
        assert_eq!(
            lines,
            [
                free_mark_rise_line("app", &rise("n", 0, 3), "untraced marks"),
                free_mark_rise_line("owner", &rise("m", 2, 4), "untraced marks"),
                free_mark_rise_line("app", &rise("n", 0, 2), "untyped-error marks"),
            ],
            "the untraced block (app, then owner, sorted by crate name) joined by a newline to the untyped-error block (app alone)"
        );
    }

    /// The workspace-relative path every shape parser test names its document by.
    const SHAPE: &str = "owner/docs/intent/shape.md";

    /// A shape document for a library member named `name`, spelled out as
    /// `shape_report`'s own template has it rather than rendered through it:
    /// the crate-wide rule table, counts chosen to appear in no slice row,
    /// then one finding line, then the per-slice table with one row per
    /// `(slice, findings)` pair.
    fn shape_document(name: &str, slices: &[(&str, u32)]) -> String {
        let mut doc = format!(
            "# Shape findings — {name}\n\
             \n\
             Generated by `cargo lid-rs shape`; do not edit.\n\
             \n\
             | Rule | Findings |\n\
             |---|---|\n\
             | A | 94 |\n\
             | B | 207 |\n\
             | V | 90 |\n\
             | unparsable | 0 |\n\
             | unreachable | 0 |\n\
             \n\
             - `src/m/mod.rs:3` A: a leaf with a branch\n\
             \n\
             | Slice | Level | Findings |\n\
             |---|---|---|\n"
        );
        for (slice, findings) in slices {
            doc.push_str(&format!("| {slice} | warn | {findings} |\n"));
        }
        doc
    }

    #[test]
    #[validates(spec::TheShapeSliceTableIsFoundOnlyUnderItsOwnHeaderNeverTheRuleTable)]
    fn the_shape_slice_table_is_found_only_under_its_own_header_never_the_rule_table() {
        // The rule table above, finding lines between, then the slice table —
        // a `(no slice)` row included — and, past a blank line, a stray
        // pipe-bounded line that belongs to no table. Every count differs, so
        // a row read from the wrong table shows up under the wrong key.
        let document = "# Shape findings — owner\n\
                        \n\
                        | Rule | Findings |\n\
                        |---|---|\n\
                        | A | 94 |\n\
                        | B | 207 |\n\
                        | V | 90 |\n\
                        | unparsable | 1 |\n\
                        | unreachable | 2 |\n\
                        \n\
                        - `src/alpha/mod.rs:3` A: a leaf with a branch\n\
                        - `src/lib.rs:9` B: a dispatcher doing work\n\
                        \n\
                        | Slice | Level | Findings |\n\
                        |---|---|---|\n\
                        | alpha | warn | 11 |\n\
                        | beta | deny | 0 |\n\
                        | (no slice) | warn | 3 |\n\
                        \n\
                        | stray | warn | 55 |\n";
        assert_eq!(
            shape_slice_rows(document),
            ["| alpha | warn | 11 |", "| beta | deny | 0 |", "| (no slice) | warn | 3 |"],
            "the slice table's own rows, in order, up to its end, and none of the rule table's"
        );
        let expected: BTreeMap<String, u32> = free_counts(&[("alpha", 11), ("beta", 0), ("(no slice)", 3)]);
        assert_eq!(
            shape_counts_by_slice(Path::new(SHAPE), document).map_err(String::from),
            Ok(expected),
            "the slice rows' counts alone, `(no slice)` under its own literal name"
        );
    }

    #[test]
    #[validates(spec::ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap)]
    fn a_document_with_no_slice_table_answers_the_empty_shape_counts_map() {
        let path = Path::new(SHAPE);
        let rule_table_only = "# Shape findings — owner\n\n| Rule | Findings |\n|---|---|\n| A | 4 |\n| B | 0 |\n";
        // A slice header with no separator beneath it is no slice table either.
        let header_without_separator = "| Slice | Level | Findings |\n| alpha | warn | 4 |\n";
        for (case, text) in [("the empty document", ""), ("the rule table alone", rule_table_only), ("a header without its separator", header_without_separator)] {
            assert_eq!(shape_slice_rows(text), Vec::<&str>::new(), "{case}: no rows");
            assert_eq!(shape_counts_by_slice(path, text).map_err(String::from), Ok(BTreeMap::new()), "{case}: the empty map");
        }
    }

    #[test]
    #[validates(spec::AWellFormedShapeTableRowAnswersItsSlicesFindingsCount)]
    fn a_well_formed_shape_table_row_answers_its_slices_findings_count() {
        let path = Path::new(SHAPE);
        // A multi-digit count, a zero, and the synthetic `(no slice)` row, each
        // as `row_line` renders it.
        assert_eq!(shape_finding_count(path, "| alpha | warn | 207 |").map_err(String::from), Ok(("alpha".to_string(), 207)));
        assert_eq!(shape_finding_count(path, "| beta | deny | 0 |").map_err(String::from), Ok(("beta".to_string(), 0)));
        assert_eq!(shape_finding_count(path, "| (no slice) | warn | 3 |").map_err(String::from), Ok(("(no slice)".to_string(), 3)));
    }

    #[test]
    #[validates(spec::AMalformedShapeTableRowRefusesNamingTheFileAndSlice)]
    fn a_malformed_shape_table_row_refuses_naming_the_file_and_slice() {
        let path = Path::new(SHAPE);
        let rows = [
            ("two cells", "| gamma | 4 |"),
            ("four cells", "| gamma | warn | 4 | 5 |"),
            ("a count that is not a number", "| gamma | warn | x |"),
            ("a count below zero", "| gamma | warn | -1 |"),
        ];
        for (case, row) in rows {
            let answer = shape_finding_count(path, row).map_err(String::from);
            let named = answer.as_ref().err().is_some_and(|err| err.contains(SHAPE) && err.contains("gamma"));
            assert!(named, "{case}: refused naming the file and the slice, never read as a count: {answer:?}");
        }
    }

    #[test]
    #[validates(spec::TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument)]
    fn the_shape_counts_step_runs_the_ratchet_over_every_library_members_shape_document() {
        // `owner` commits a shape document with two findings in `m`; `app` is
        // left as the fixture leaves it, with no shape document committed or
        // working.
        let (dir, project) = fixture::two_member_workspace("shape-counts-step-runs", "", "");
        std::fs::create_dir_all(dir.join("owner/docs/intent")).expect("dirs");
        std::fs::write(dir.join(SHAPE), shape_document("owner", &[("m", 2)])).expect("owner's shape document");
        fixture::git(&dir, &["add", "-A"]);
        fixture::git(&dir, &["commit", "-q", "-m", "owner's shape document"]);
        assert_eq!(
            run_step(&project, None, &Step::ShapeCounts).map_err(String::from),
            Ok(()),
            "as committed: nothing rose, and `app`'s absence is neither a rise nor a refusal"
        );
        // A rise in the working copy is refused as shape findings — the exact
        // line, so a step that named the rise as free marks fails here.
        std::fs::write(dir.join(SHAPE), shape_document("owner", &[("m", 5)])).expect("a risen working copy");
        let err = String::from(run_step(&project, None, &Step::ShapeCounts).expect_err("a risen slice refuses the step"));
        assert_eq!(err, free_mark_rise_line("owner", &rise("m", 2, 5), "shape findings"), "the one rise, named as shape findings, and nothing else");
        // A fall passes, and so does the committed count unchanged.
        std::fs::write(dir.join(SHAPE), shape_document("owner", &[("m", 1)])).expect("a lowered working copy");
        assert_eq!(run_step(&project, None, &Step::ShapeCounts).map_err(String::from), Ok(()), "a lowered count passes");
        std::fs::write(dir.join(SHAPE), shape_document("owner", &[("m", 2)])).expect("the committed count");
        assert_eq!(run_step(&project, None, &Step::ShapeCounts).map_err(String::from), Ok(()), "an unchanged count passes");
        // Every library member is read, `HEAD`'s absence included: `app` gains
        // a working copy with findings in a slice `HEAD` never saw, and both
        // crates' rises are refused, sorted by crate name.
        std::fs::write(dir.join(SHAPE), shape_document("owner", &[("m", 4)])).expect("owner risen again");
        std::fs::create_dir_all(dir.join("app/docs/intent")).expect("dirs");
        std::fs::write(dir.join("app/docs/intent/shape.md"), shape_document("app", &[("n", 3)])).expect("app's first working copy");
        let err = String::from(run_step(&project, None, &Step::ShapeCounts).expect_err("both crates rose"));
        let lines: Vec<&str> = err.lines().collect();
        assert_eq!(
            lines,
            [free_mark_rise_line("app", &rise("n", 0, 3), "shape findings"), free_mark_rise_line("owner", &rise("m", 2, 4), "shape findings")],
            "every member's rises, by crate name, as shape findings"
        );
    }

    /// The workspace-relative path the conform-counts validator names `owner`'s
    /// conformance document by.
    const CONFORMANCE: &str = "owner/docs/intent/conformance.md";

    /// What a real `conformance.md` carries past its count table, in
    /// `conformance`'s own rendering: a blank line and one counted finding
    /// line, then a blank line, the `## Not counted` heading, a blank line and
    /// one uncounted line — each dash-prefixed. Neither line is a table row,
    /// and neither changes any count the ratchet reads.
    const FINDING_SECTIONS: &str = "\n- owner::m::spec::Counted: S2-op: the actor crate::m::counted does not cite the claim\n\
                                    \n## Not counted\n\
                                    \n- owner::m::spec::Unjoined: S2-op: the actor crate::Unjoined cannot be joined against any in-crate implementer\n";

    /// `owner`'s conformance document with `findings` in `m`, carrying the
    /// finding sections a real document carries after its table.
    fn owner_conformance_document(findings: u32) -> String {
        format!("{}{FINDING_SECTIONS}", conformance_document("owner", &[("m", findings)]))
    }

    #[test]
    #[validates(spec::TheConformCountsStepRunsTheRatchetOverEveryLibraryMembersConformanceDocument)]
    fn the_conform_counts_step_runs_the_ratchet_over_every_library_members_conformance_document() {
        // `owner` commits a conformance document with two findings in `m`;
        // `app` is left as the fixture leaves it, with no conformance document
        // committed or working. Every document is a conformance document, as
        // the conformance pass renders one — never a shape document standing
        // in for it — and `owner`'s, committed and working alike, carries the
        // finding sections past its table, so a step that read anything but
        // the table, or refused what follows it, fails here.
        let (dir, project) = fixture::two_member_workspace("conform-counts-step-runs", "", "");
        assert_eq!(project.library_members(), ["owner", "app"], "metadata order is unsorted, so the sort below is observable");
        std::fs::create_dir_all(dir.join("owner/docs/intent")).expect("dirs");
        std::fs::write(dir.join(CONFORMANCE), owner_conformance_document(2)).expect("owner's conformance document");
        fixture::git(&dir, &["add", "-A"]);
        fixture::git(&dir, &["commit", "-q", "-m", "owner's conformance document"]);
        assert_eq!(
            run_step(&project, None, &Step::ConformCounts).map_err(String::from),
            Ok(()),
            "as committed: nothing rose, and `app`'s absence is neither a rise nor a refusal"
        );
        // A rise in the working copy is refused as conformance findings — the
        // exact line, so a step that named the rise as shape findings or free
        // marks fails here.
        std::fs::write(dir.join(CONFORMANCE), owner_conformance_document(5)).expect("a risen working copy");
        let err = String::from(run_step(&project, None, &Step::ConformCounts).expect_err("a risen slice refuses the step"));
        assert_eq!(err, free_mark_rise_line("owner", &rise("m", 2, 5), "conformance findings"), "the one rise, named as conformance findings, and nothing else");
        // A fall passes, and so does the committed count unchanged.
        std::fs::write(dir.join(CONFORMANCE), owner_conformance_document(1)).expect("a lowered working copy");
        assert_eq!(run_step(&project, None, &Step::ConformCounts).map_err(String::from), Ok(()), "a lowered count passes");
        std::fs::write(dir.join(CONFORMANCE), owner_conformance_document(2)).expect("the committed count");
        assert_eq!(run_step(&project, None, &Step::ConformCounts).map_err(String::from), Ok(()), "an unchanged count passes");
        // Every library member is read, `HEAD`'s absence included: `app` gains
        // a working copy with findings in a slice `HEAD` never saw, and both
        // crates' rises are refused, sorted by crate name — the metadata
        // answers `owner` before `app`, as pinned above, so an answer left in
        // the metadata's order fails here.
        std::fs::write(dir.join(CONFORMANCE), owner_conformance_document(4)).expect("owner risen again");
        std::fs::create_dir_all(dir.join("app/docs/intent")).expect("dirs");
        std::fs::write(dir.join("app/docs/intent/conformance.md"), conformance_document("app", &[("n", 3)])).expect("app's first working copy");
        let err = String::from(run_step(&project, None, &Step::ConformCounts).expect_err("both crates rose"));
        let lines: Vec<&str> = err.lines().collect();
        assert_eq!(
            lines,
            [free_mark_rise_line("app", &rise("n", 0, 3), "conformance findings"), free_mark_rise_line("owner", &rise("m", 2, 4), "conformance findings")],
            "every member's rises, by crate name, as conformance findings"
        );
    }

    #[test]
    #[validates(spec::TheExtraStepsFollowTheMutationStepInTheOrderConfigured)]
    fn the_extra_steps_follow_the_mutation_step_in_the_order_configured() {
        let publishing = strings(&["a"]);
        let extra = [strings(&["mdbook", "build", "book"]), strings(&["cargo", "deny", "check"])];
        // The floor is what phase 7 plans with nothing configured, and it
        // ends at the mutation step; the configured plan is that floor and
        // then one `Step::Extra` per entry, in the order given — so the
        // workspace's steps run after every step of the floor, the mutation
        // step included, and none is added, dropped, or reordered.
        let floor = plan(Phase::Seven, &publishing, &[]);
        assert_eq!(floor.last(), Some(&Step::Mutants), "the floor ends at the mutation step: {floor:?}");
        let expected: Vec<Step> = floor.iter().cloned().chain(extra.iter().cloned().map(Step::Extra)).collect();
        assert_eq!(plan(Phase::Seven, &publishing, &extra), expected);
    }

    #[test]
    #[validates(spec::AnAbsentGateExtraIsTheEmptyListSoTheFloorAloneRuns)]
    fn an_absent_gate_extra_is_the_empty_list_so_the_floor_alone_runs() {
        // `init`'s scaffold names no `gate_extra`: the answer `check` hands
        // `plan` is the empty list, the phase 7 plan built from it ends where
        // the floor ends, and the check itself — phase 2's, whose one step
        // passes on a tree that builds — passes, running the floor alone.
        let (_, project) = fixture::copy("gate-extra-absent");
        let extra = policy::gate_extra(&project).expect("an absent key is not a failure");
        assert!(extra.is_empty(), "the empty list, not a step: {extra:?}");
        let steps = plan(Phase::Seven, &[], &extra);
        assert_eq!(steps.last(), Some(&Step::Mutants), "the floor and only the floor: {steps:?}");
        check(&project, Phase::Two, Some("hello")).expect("a workspace that configures nothing runs the floor");
    }

    /// A metadata document with no manifest behind it — `/w` holds none —
    /// whose workspace table and root package's table each name `gate_extra`
    /// as the JSON given, or nothing.
    fn metadata_naming(workspace: Option<&str>, package: Option<&str>) -> Project {
        let table = |value: Option<&str>| value.map_or("null".to_string(), |v| format!(r#"{{"lid_rs":{{"gate_extra":{v}}}}}"#));
        Project::from_json(&format!(
            r#"{{"workspace_root":"/w","target_directory":"/w/target","metadata":{},"packages":[{{"name":"app","manifest_path":"/w/Cargo.toml","metadata":{}}}]}}"#,
            table(workspace),
            table(package)
        ))
        .expect("parses")
    }

    #[test]
    #[validates(spec::GateExtraIsReadFromTheMetadataCargoReportsNeverFromAManifest)]
    fn gate_extra_is_read_from_the_metadata_cargo_reports_never_from_a_manifest() {
        // The package form, which is what `init` scaffolds: the key joins the
        // root package's `[package.metadata.lid_rs]`, the table the door falls
        // back to when the workspace table names no such key — the fallback
        // observed on a real tree, as `cargo metadata` reports it.
        let (_, project) = fixture::with_gate_extra("gate-extra-package-form", r#"[["git", "status"], ["mdbook", "build", "book"]]"#);
        assert_eq!(policy::gate_extra(&project).unwrap(), vec![strings(&["git", "status"]), strings(&["mdbook", "build", "book"])]);
        // The workspace form, and its precedence: a document with no manifest
        // behind it, so the answer can only be the document's. When both
        // tables name the key the workspace's is read, as `mutation_scope`'s
        // is; when only the package's does, that one.
        let both = metadata_naming(Some(r#"[["from", "workspace"]]"#), Some(r#"[["from", "package"]]"#));
        let package_only = metadata_naming(None, Some(r#"[["from", "package"]]"#));
        assert_eq!(
            (policy::gate_extra(&both).unwrap(), policy::gate_extra(&package_only).unwrap()),
            (vec![strings(&["from", "workspace"])], vec![strings(&["from", "package"])])
        );
    }

    #[test]
    #[validates(spec::AGateExtraThatIsNotAListFailsTheCheckNamingWhatItFound)]
    fn a_gate_extra_that_is_not_a_list_fails_the_check_naming_what_it_found() {
        // A string where the list should be, in the fixture's own manifest.
        // The value is read before the plan is built, so whatever steps Phase
        // 2 has, none of them runs: the failure here is the reading's, naming
        // the key and the string found.
        let (_, project) = fixture::with_gate_extra("gate-extra-not-a-list", r#""mdbook build book""#);
        let err = check(&project, Phase::Two, None).expect_err("a value that is not a list fails the check");
        assert!(err.contains("gate_extra") && err.contains("mdbook build book"), "{err}");
        // At whichever phase is running: phase 5's step would have asked for
        // a slice and failed naming the branch convention; the check fails
        // before it, naming the key.
        let err = check(&project, Phase::Five, None).expect_err("at whichever phase is running");
        assert!(err.contains("gate_extra") && !err.contains("needs a slice"), "before any step runs: {err}");
        // A table, a boolean, a number: each named as what it is, none
        // mistaken for an absent key or an entry.
        for (value, found) in [(r#"{"steps":[["mdbook"]]}"#, "steps"), ("true", "true"), ("7", "7")] {
            let err = check(&metadata_naming(Some(value), None), Phase::Two, None).expect_err(value);
            assert!(err.contains("gate_extra") && err.contains(found), "{value}: {err}");
        }
    }

    #[test]
    #[validates(spec::AGateExtraEntryThatIsNotANonEmptyListOfStringsFailsTheCheckNamingTheEntry)]
    fn a_gate_extra_entry_that_is_not_a_non_empty_list_of_strings_fails_the_check_naming_the_entry() {
        // One well-formed entry, then a bare string, then an empty list: the
        // check names the first entry it could not read — the list is read in
        // order and the first refusal is the answer — at phase 2, whose one
        // step passes on this tree, and at phase 5, whose step would have
        // asked for a slice; neither step runs.
        let (_, project) = fixture::with_gate_extra("gate-extra-malformed-entry", r#"[["git", "status"], "mdbook build book", []]"#);
        for phase in [Phase::Two, Phase::Five] {
            let err = check(&project, phase, None).expect_err("an entry that cannot be read fails the check");
            assert!(err.contains("gate_extra") && err.contains("mdbook build book"), "{phase:?}: {err}");
            assert!(!err.contains("[]") && !err.contains("needs a slice"), "the first unreadable entry, before any step: {phase:?}: {err}");
        }
        // An empty list is an entry with no program to run; a number among
        // the words is not a list of strings. Each is named.
        for (value, entry) in [("[[]]", "[]"), (r#"[["mdbook", 3]]"#, "mdbook")] {
            let err = check(&metadata_naming(Some(value), None), Phase::Two, None).expect_err(value);
            assert!(err.contains("gate_extra") && err.contains(entry), "{value}: {err}");
        }
    }

    #[test]
    #[validates(spec::AnExtraStepRunsItsEntryAsAProgramAtTheWorkspaceRootThroughNoShell)]
    fn an_extra_step_runs_its_entry_as_a_program_at_the_workspace_root_through_no_shell() {
        let (dir, project) = fixture::copy("extra-step-runs-at-the-root");
        // `git ls-files --error-unmatch` answers for a tracked file only from
        // the repository that tracks it: this test's own directory is another
        // repository, where `src/hello.rs` is no file at all, so the step
        // passes only when it runs at the fixture's root. The second file is
        // named with a space and a `$`: through a shell the word would split
        // in two and `$name` would expand to nothing, and neither half is
        // tracked — so it passes only when the entry reaches git whole.
        std::fs::write(dir.join("spaced $name.txt"), "").expect("a file to track");
        fixture::git(&dir, &["add", "-A"]);
        fixture::git(&dir, &["commit", "-q", "-m", "a file whose name a shell would rewrite"]);
        let entries = [strings(&["git", "ls-files", "--error-unmatch", "--", "src/hello.rs"]), strings(&["git", "ls-files", "--error-unmatch", "--", "spaced $name.txt"])];
        for entry in entries {
            assert_eq!(run_step(&project, None, &Step::Extra(entry.clone())).map_err(String::from), Ok(()), "{entry:?}");
        }
    }

    #[test]
    #[validates(spec::AnExtraStepThatExitsNonZeroOrCannotRunFailsTheGateNamingTheEntry)]
    fn an_extra_step_that_exits_non_zero_or_cannot_run_fails_the_gate_naming_the_entry() {
        let (_, project) = fixture::copy("extra-step-fails");
        // Exits non-zero: the failure names the entry and carries what git
        // said about the ref it could not verify.
        let entry = strings(&["git", "rev-parse", "--verify", "no-such-ref"]);
        let err = String::from(run_step(&project, None, &Step::Extra(entry)).expect_err("a non-zero exit fails the step"));
        assert!(err.contains("rev-parse") && err.contains("no-such-ref"), "names the entry: {err}");
        assert!(err.contains("fatal"), "carries the program's output: {err}");
        // Not on the machine at all: the same answer, naming the entry.
        let entry = strings(&["definitely-not-a-program", "--version"]);
        let err = String::from(run_step(&project, None, &Step::Extra(entry)).expect_err("a program that cannot run fails the step"));
        assert!(err.contains("definitely-not-a-program"), "names the entry: {err}");
    }

    // ---- `min_inputs` reaches the test child, from the manifest ----------------

    /// A metadata document with no manifest behind it, whose workspace table
    /// names `runtime` as the JSON given, or names nothing at all.
    fn metadata_with_runtime(runtime: Option<&str>) -> Project {
        let table = runtime.map_or("null".to_string(), |value| format!(r#"{{"lid_rs":{{"runtime":{value}}}}}"#));
        Project::from_json(&format!(
            r#"{{"workspace_root":"/w","target_directory":"/w/target","metadata":{table},"packages":[{{"name":"app","manifest_path":"/w/Cargo.toml","metadata":null}}]}}"#
        ))
        .expect("parses")
    }

    #[test]
    #[validates(spec::AnAbsentRuntimeTableIsEmpty)]
    fn an_absent_runtime_table_is_empty() {
        // The door's own answer for a manifest naming no `runtime` table, and
        // the bare absent node: both read as the empty table, not a refusal.
        let project = metadata_with_runtime(None);
        assert_eq!(project.setting_node("runtime"), None, "the manifest configures no runtime table");
        assert_eq!(policy::runtime_table_of(project.setting_node("runtime").as_ref().map(Foreign)).unwrap(), serde_json::Map::new());
        assert_eq!(policy::runtime_table_of(None).unwrap(), serde_json::Map::new());
    }

    #[test]
    #[validates(spec::ARuntimeNodeThatIsNotATableIsRefused)]
    fn a_runtime_node_that_is_not_a_table_is_refused() {
        // A string, a list, a number, a boolean: each refused, and the refusal
        // names the key and carries the value as written.
        for written in [serde_json::json!("fast"), serde_json::json!(["min_inputs", 4]), serde_json::json!(7), serde_json::json!(true)] {
            let err = String::from(policy::runtime_table_of(Some(Foreign(&written))).expect_err("a node that is not a table is refused"));
            assert!(err.contains("runtime") && err.contains(&written.to_string()), "{written}: {err}");
        }
        // Read through the door, too: the metadata cargo reports carrying a
        // `runtime` that is a string.
        let project = metadata_with_runtime(Some(r#""sixteen""#));
        let err = String::from(policy::runtime_table_of(project.setting_node("runtime").as_ref().map(Foreign)).expect_err("the door's string is refused"));
        assert!(err.contains("runtime") && err.contains("sixteen"), "{err}");
    }

    #[test]
    #[validates(spec::AWellFormedRuntimeTableIsCarriedAsWritten)]
    fn a_well_formed_runtime_table_is_carried_as_written() {
        // Every key carried unchanged, the two this change never reads beside
        // the one it does.
        let written = serde_json::json!({"min_inputs": 4, "level": "warn", "capture": ["args"]});
        let table = written.as_object().expect("an object").clone();
        assert_eq!(policy::runtime_table_of(Some(Foreign(&written))).unwrap(), table.clone());
        let project = metadata_with_runtime(Some(r#"{"min_inputs": 4, "level": "warn", "capture": ["args"]}"#));
        assert_eq!(policy::runtime_table_of(project.setting_node("runtime").as_ref().map(Foreign)).unwrap(), table);
    }

    #[test]
    #[validates(spec::AnAbsentMinInputsKeyAnswersNoConfiguredValue)]
    fn an_absent_min_inputs_key_answers_no_configured_value() {
        // No key is no configured value — not a default of this crate's own.
        assert_eq!(policy::min_inputs_setting(None).unwrap(), None);
        let table = serde_json::json!({"level": "warn"});
        assert_eq!(policy::min_inputs_setting(table.get("min_inputs").map(Foreign)).unwrap(), None, "a table naming other keys only");
    }

    #[test]
    #[validates(spec::APositiveMinInputsSettingIsCarriedAsItsDecimalString)]
    fn a_positive_min_inputs_setting_is_carried_as_its_decimal_string() {
        for (written, decimal) in [(serde_json::json!(1), "1"), (serde_json::json!(16), "16"), (serde_json::json!(250), "250")] {
            assert_eq!(policy::min_inputs_setting(Some(Foreign(&written))).unwrap(), Some(decimal.to_string()), "{written}");
        }
    }

    #[test]
    #[validates(spec::AMinInputsSettingThatIsNotAPositiveIntegerIsRefusedNamingItsValue)]
    fn a_min_inputs_setting_that_is_not_a_positive_integer_is_refused_naming_its_value() {
        // Zero, a negative number, a string (even one spelling a number), a
        // float, a list: each refused, naming the key and the value as written.
        let refused = [
            serde_json::json!(0),
            serde_json::json!(-3),
            serde_json::json!("16"),
            serde_json::json!("many"),
            serde_json::json!(1.5),
            serde_json::json!([16]),
        ];
        for written in refused {
            let err = String::from(policy::min_inputs_setting(Some(Foreign(&written))).expect_err("not a positive integer"));
            assert!(err.contains("runtime.min_inputs") && err.contains(&written.to_string()), "{written}: {err}");
        }
    }

    #[test]
    #[validates(spec::AnAbsentMinInputsKeyPairsTheVariableNameWithNoValue)]
    fn an_absent_min_inputs_key_pairs_the_variable_name_with_no_value() {
        // `init`'s scaffold configures no `runtime` table at all.
        let (_, project) = fixture::copy("min-inputs-absent");
        assert_eq!(project.setting_node("runtime"), None, "the fixture's manifest carries no runtime table");
        assert_eq!(policy::min_inputs_env(&project).unwrap(), ("LID_RS_MIN_INPUTS", None));
    }

    #[test]
    #[validates(spec::AnEnvironmentEntryWithAValueSetsTheVariable)]
    fn an_environment_entry_with_a_value_sets_the_variable() {
        // Nothing is spawned: `get_envs` reports what the command will carry.
        let command = with_environment(Command::new("true"), &[("LID_RS_MIN_INPUTS", Some("7"))]);
        let envs: Vec<(&std::ffi::OsStr, Option<&std::ffi::OsStr>)> = command.get_envs().collect();
        assert_eq!(envs, [(std::ffi::OsStr::new("LID_RS_MIN_INPUTS"), Some(std::ffi::OsStr::new("7")))]);
    }

    #[test]
    #[validates(spec::AnEnvironmentEntryWithNoValueRemovesTheVariable)]
    fn an_environment_entry_with_no_value_removes_the_variable() {
        // Reported as explicitly removed — `(key, None)` — which a key never
        // touched is not: it does not appear in `get_envs` at all.
        let command = with_environment(Command::new("true"), &[("LID_RS_MIN_INPUTS", None)]);
        let envs: Vec<(&std::ffi::OsStr, Option<&std::ffi::OsStr>)> = command.get_envs().collect();
        assert_eq!(envs, [(std::ffi::OsStr::new("LID_RS_MIN_INPUTS"), None)]);
    }

    /// The fixture slice's one claim, free, so it is ubiquitous by
    /// construction and its validators may be named for anything.
    const UBIQUITOUS_SPEC: &str =
        "//! Claims for hello.\n\n/// When greeted, the system shall say hello.\n#[derive(lid_rs::Spec)]\n#[lid(free)]\npub struct Greets;\n";

    /// The fixture slice's module: `greet`, cited, called exactly once under
    /// `lid-rs`'s own capture, and two tests failing when the ubiquitous rule
    /// does not hold at that one span — one run by `cargo test --lib`, one
    /// `#[ignore]`d and named for the regen's `-- --ignored regen` filter.
    const ONE_SPAN_MODULE: &str = "//! The hello slice.\n\nuse lid_rs::implements;\n\n\
        /// Greets.\n#[implements(crate::spec::Greets)]\npub fn greet() -> &'static str {\n    \"hello\"\n}\n\n\
        #[cfg(test)]\nmod tests {\n    use lid_rs::validates;\n\n\
        /// The report on one traced call of `greet`: empty when the claim carries no finding.\n\
        fn one_traced_call() -> String {\n\
        let (trace, done) = lid_rs::validate::captured(super::greet);\n\
        assert!(matches!(done, Ok(\"hello\")), \"greet returned\");\n\
        lid_rs::validate::report(&trace, &[<crate::spec::Greets as lid_rs::Spec>::NAME])\n    }\n\n\
        #[test]\n    #[validates(crate::spec::Greets)]\n    fn greets_once_under_the_ubiquitous_rule() {\n\
        let report = one_traced_call();\n        assert!(report.is_empty(), \"one span, the ubiquitous rule: {report}\");\n    }\n\n\
        #[test]\n    #[validates(crate::spec::Greets)]\n    #[ignore = \"selected by the regen filter\"]\n    fn greets_once_under_the_regen() {\n\
        let report = one_traced_call();\n        assert!(report.is_empty(), \"one span, the ubiquitous rule: {report}\");\n    }\n}\n";

    #[test]
    #[validates(spec::TheMinInputsSettingIsPassedToStepRegenAndStepLibTests)]
    fn the_min_inputs_setting_is_passed_to_step_regen_and_step_lib_tests() {
        // One copy, one claim cited by exactly one traced call: with one citing
        // span `distinct_inputs` holds trivially, so `ubiquitous` answers
        // `1 >= min_inputs()` through the real reader in the fixture's own test
        // process, and the fixture's tests fail exactly when it does not.
        let (dir, _) = fixture::copy("min-inputs-reaches-the-test-child");
        write_claims_module(&dir, "//! Claims for app.\n\nmod hello;\n\npub use hello::*;\n", UBIQUITOUS_SPEC);
        std::fs::write(dir.join("src/hello.rs"), ONE_SPAN_MODULE).expect("module");
        // No `runtime` table: the child is handed no value, so `min_inputs()`
        // answers its default of 16 and one span is short of it. The regen runs
        // first in each round, as in the gate, so the lib tests read a fresh
        // trace document and fail only on the rule.
        let project = Project::load_graph_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        let regen = String::from(run_step(&project, None, &Step::Regen).expect_err("1 < 16: the regen's ignored test fails"));
        assert!(regen.contains("greets_once_under_the_regen") && regen.contains("wrong outcome"), "{regen}");
        let lib = String::from(run_step(&project, None, &Step::LibTests).expect_err("1 < 16: the lib test fails"));
        assert!(lib.contains("greets_once_under_the_ubiquitous_rule") && lib.contains("wrong outcome"), "{lib}");
        assert!(!lib.contains("trace_document_is_fresh ... FAILED"), "the rule, not a stale document: {lib}");
        // The same copy, the same source, `min_inputs = 1` configured: the
        // child is handed 1, and one span is enough.
        let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).expect("manifest");
        std::fs::write(dir.join("Cargo.toml"), format!("{manifest}\n[package.metadata.lid_rs.runtime]\nmin_inputs = 1\n")).expect("manifest");
        let project = Project::load_graph_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        assert_eq!(policy::min_inputs_env(&project).unwrap(), ("LID_RS_MIN_INPUTS", Some("1".to_string())), "the setting the steps carry");
        assert_eq!(run_step(&project, None, &Step::Regen).map_err(String::from), Ok(()), "1 >= 1 under the regen");
        assert_eq!(run_step(&project, None, &Step::LibTests).map_err(String::from), Ok(()), "1 >= 1 under the lib tests");
    }

    /// The seven steps that invoke cargo, the one `cargo package` naming a
    /// member. The regen is one of them: its list is the lib tests' own with
    /// the test binary's arguments appended, so what cargo reads of it — the
    /// lock the commit carries included — is read before the `--`.
    fn cargo_steps() -> [Step; 7] {
        [Step::Check, Step::Clippy, Step::Doc, Step::DocTests, Step::Regen, Step::LibTests, Step::Package(strings(&["a"]))]
    }

    #[test]
    #[validates(spec::EveryCargoStepIsLocked)]
    fn every_cargo_step_is_locked() {
        for step in cargo_steps() {
            let args = args_of(&step);
            let locked = args.iter().position(|a| a == "--locked");
            // Before the `--` that hands the rest to clippy-driver, where cargo would never read it.
            let separator = args.iter().position(|a| a == "--").unwrap_or(args.len());
            assert!(locked.is_some_and(|at| at < separator), "{step:?}: {args:?}");
        }
        // A step not run through `args_of` at all has no list here to lock.
        // That is not the same as invoking no cargo: the mutation step and the
        // conformance pass each invoke it by their own means, never through
        // this dispatch. `Step::ForcedEdits`
        // belongs here and nowhere else: it reads git and the working tree, and
        // its empty answer is what lets Phase 2's plan be read for its cargo by
        // dropping the steps that answer with nothing. (`Step::Extra` answers
        // with nothing too, and is not one of these: its entry is its own
        // argument list, and a workspace may configure one that invokes cargo.)
        for step in [
            Step::SyncCheck,
            Step::Shape,
            Step::Conform,
            Step::Runtime,
            Step::FreeMarks,
            Step::MarkCounts,
            Step::ShapeCounts,
            Step::ConformCounts,
            Step::Mutants,
            Step::Red,
            Step::LldChecks,
            Step::ForcedEdits,
        ] {
            assert!(args_of(&step).is_empty(), "{step:?}");
        }
    }

    #[test]
    #[validates(spec::TheDocStepDocumentsPrivateItems)]
    fn the_doc_step_documents_private_items() {
        let args = args_of(&Step::Doc);
        assert_eq!(args.first().map(String::as_str), Some("doc"), "{args:?}");
        let flags = ["--no-deps", "--document-private-items"].map(|flag| args.iter().any(|a| a == flag));
        assert_eq!(flags, [true, true], "both flags, beside each other: {args:?}");
        // Phases 1 and 7 share the one doc step, so the flag is on at Phase 1 too.
        assert!(plan(Phase::One, &[], &[]).contains(&Step::Doc) && plan(Phase::Seven, &[], &[]).contains(&Step::Doc));
    }

    #[test]
    #[validates(spec::ACheckStopsAtTheFirstFailingStep)]
    fn a_check_stops_at_the_first_failing_step() {
        let steps = [Step::Check, Step::Clippy, Step::Doc];
        let mut ran = Vec::new();
        let err = String::from(
            execute_with(&steps, |step| {
                ran.push(step.clone());
                if *step == Step::Clippy { Err("lint fired".to_string().into()) } else { Ok(()) }
            })
            .expect_err("the failing step fails the check"),
        );
        assert!(err.contains("Clippy") && err.contains("lint fired"), "{err}");
        assert_eq!(ran, [Step::Check, Step::Clippy], "no step after the failure runs");
        let mut all = Vec::new();
        execute_with(&steps, |step| {
            all.push(step.clone());
            Ok(())
        })
        .expect("every step passing passes the check");
        assert_eq!(all, steps);
    }

    #[test]
    #[validates(spec::ASlicesClaimsAreTheSpecsInItsSpecFile)]
    fn a_slices_claims_are_the_specs_in_its_spec_file() {
        // The claims are the specs registered from the file the layout names,
        // in either layout, each supplied workspace-relative — what
        // `policy::claims_file` always hands `slice_claims` now. Nothing here
        // spells a path from a slice's name: had this test done that, it
        // would have agreed with an implementation that did the same, and
        // neither would have found a slice's claims once the tree moved —
        // which is what happened.
        let specs = [
            spec_record("A", "cargo-lid-rs/src/spec/phase_gate.rs"),
            spec_record("B", "cargo-lid-rs/src/spec/sync.rs"),
            spec_record("C", "cargo-lid-rs/src/spec/phase_gate.rs"),
            spec_record("D", "cargo-lid-rs/src/phase_gate/spec.rs"),
            spec_record("E", "cargo-lid-rs/src/aa/spec.rs"),
        ];
        let cases: [(&str, &[&str]); 5] = [
            // The pre-migration layout: the crate's `src/spec/<module>.rs`.
            ("cargo-lid-rs/src/spec/phase_gate.rs", &["A", "C"]),
            ("cargo-lid-rs/src/spec/init.rs", &[]),
            // Colocated: `src/<module>/spec.rs`, the same function asked a
            // different answer.
            ("cargo-lid-rs/src/phase_gate/spec.rs", &["D"]),
            // Exact equality, not a prefix match: a shorter sibling
            // directory's claims file answers empty even though it names a
            // path one segment short of `aa`'s.
            ("cargo-lid-rs/src/a/spec.rs", &[]),
            ("cargo-lid-rs/src/aa/spec.rs", &["E"]),
        ];
        for (file, expected) in cases {
            assert_eq!(slice_claims(&specs, Path::new(file)), strings(expected), "{file}");
        }
    }

    #[test]
    #[validates(spec::ASlicesClaimsAreNeverAnotherCratesClaimsFile)]
    fn a_slices_claims_are_never_another_crates_claims_file() {
        // Two crates whose claims files stand in a suffix relationship: the
        // slice's own, `mac/src/spec.rs`, and a decoy lying deeper under an
        // unrelated crate, `vendor/mac/src/spec.rs`, whose path merely *ends
        // with* the slice's. A suffix match would answer both; only exact
        // equality against the workspace-relative path answers the slice's
        // own alone.
        let specs = [spec_record("Decoy", "vendor/mac/src/spec.rs"), spec_record("Real", "mac/src/spec.rs")];
        assert_eq!(
            slice_claims(&specs, Path::new("mac/src/spec.rs")),
            strings(&["Real"]),
            "the suffix-matching body also answers the decoy; only the exact-match body answers one"
        );
    }

    #[test]
    #[validates(spec::TheSliceComesFromTheBranchName)]
    fn the_slice_comes_from_the_branch_name() {
        assert_eq!(slice_of_branch("lld/phase-gate"), Some("phase-gate".to_string()));
        assert_eq!(slice_of_branch("main"), None);
        assert_eq!(slice_of_branch("feature/lld/x"), None);
    }

    #[test]
    #[validates(spec::AChangeBranchNamesItsSliceBeforeTheDoubleDash)]
    fn a_change_branch_names_its_slice_before_the_double_dash() {
        assert_eq!(slice_of_branch("lld/phase--companion"), Some("phase".to_string()));
        assert_eq!(slice_of_branch("lld/phase-gate--red-set"), Some("phase-gate".to_string()), "a single dash is the slice's own");
        assert_eq!(slice_of_branch("lld/phase--a--b"), Some("phase".to_string()), "the part before the first double dash");
    }

    #[test]
    #[validates(spec::AChangeBranchNamesItsSliceBeforeTheDoubleDash)]
    fn a_change_branchs_slice_is_resolved_from_it() {
        let root = scratch_repo("resolve-slice-change");
        let project = project_in_repo(&root);
        git(&root, &["checkout", "-q", "-b", "lld/demo--warmth"]);
        assert_eq!(resolve_slice(&project, None).expect("git"), Some("demo".to_string()), "the change branch is a change to `demo`");
    }

    #[test]
    #[validates(spec::TheSliceComesFromTheBranchName)]
    fn phase_check_takes_the_phase_and_an_optional_slice() {
        assert_eq!(parse_args(&strings(&["5"])).expect("parses"), (Phase::Five, None, None));
        let with_slice = parse_args(&strings(&["5", "--slice", "login"])).expect("parses");
        assert_eq!(with_slice, (Phase::Five, Some("login".to_string()), None));
    }

    #[test]
    #[validates(spec::TheSliceComesFromTheBranchName)]
    fn phase_check_rejects_other_flags_by_name() {
        let err = String::from(parse_args(&strings(&["3", "--bogus"])).expect_err("unknown flag"));
        assert!(err.contains("--bogus"), "{err}");
        let with_value = String::from(parse_args(&strings(&["3", "--bogus", "x"])).expect_err("unknown flag with a value"));
        assert!(with_value.contains("--bogus"), "{with_value}");
        let bare = String::from(parse_args(&strings(&["5", "--slice"])).expect_err("--slice needs a name"));
        assert!(bare.contains("requires a name"), "{bare}");
    }

    #[test]
    #[validates(spec::TheSliceComesFromTheBranchName)]
    fn phase_check_requires_a_phase_number() {
        assert!(parse_args(&strings(&["x"])).is_err(), "a non-number is not a phase");
        assert!(parse_args(&[]).is_err(), "the phase is required");
        assert!(run(&strings(&["3", "--bogus"])).is_err(), "the subcommand fails the same way");
    }

    /// A project whose repository is the scratch repo at `root`.
    fn project_in_repo(root: &Path) -> Project {
        Project::from_json(&format!(
            r#"{{"workspace_root":"{}","target_directory":"{}","packages":[]}}"#,
            root.display(),
            root.join("target").display()
        ))
        .expect("parses")
    }

    #[test]
    #[validates(spec::TheSliceComesFromTheBranchName)]
    fn the_slice_is_the_given_one_or_the_branchs() {
        let root = scratch_repo("resolve-slice");
        let project = project_in_repo(&root);
        assert_eq!(resolve_slice(&project, None).expect("git"), None, "the default branch is no slice");
        git(&root, &["checkout", "-q", "-b", "lld/demo"]);
        assert_eq!(resolve_slice(&project, None).expect("git"), Some("demo".to_string()));
    }

    #[test]
    #[validates(spec::TheSliceComesFromTheBranchName)]
    fn a_detached_head_names_no_slice() {
        let root = scratch_repo("resolve-slice-detached");
        let project = project_in_repo(&root);
        git(&root, &["-c", "user.email=t@t", "-c", "user.name=t", "commit", "-q", "--allow-empty", "-m", "x"]);
        git(&root, &["checkout", "-q", "--detach"]);
        assert_eq!(resolve_slice(&project, None).expect("git"), None, "detached HEAD: no branch, no slice");
        assert_eq!(resolve_slice(&project, Some("given".to_string())).expect("git"), Some("given".to_string()));
    }

    #[test]
    #[validates(spec::TheSliceComesFromTheBranchName)]
    fn a_given_slice_wins_over_the_branchs() {
        let root = scratch_repo("resolve-slice-given");
        let project = project_in_repo(&root);
        git(&root, &["checkout", "-q", "-b", "lld/demo"]);
        assert_eq!(resolve_slice(&project, Some("given".to_string())).expect("git"), Some("given".to_string()));
    }

    #[test]
    #[validates(spec::TheSliceComesFromTheBranchName)]
    fn the_red_step_needs_a_slice() {
        let err = String::from(run_step(&this_project(), None, &Step::Red).expect_err("no slice, no red run"));
        assert!(err.contains("lld/<slice>") && err.contains("--slice"), "{err}");
    }

    #[test]
    #[validates(spec::ASliceWithNoClaimsFailsTheRedCheck)]
    fn a_slice_with_no_claims_fails_the_red_check() {
        let err = String::from(require_claims(vec![], "login", Path::new("src/login/spec.rs")).expect_err("no claims is a failure"));
        assert!(err.contains("login") && err.contains("no claims"), "{err}");
        assert_eq!(
            require_claims(strings(&["A"]), "login", Path::new("src/login/spec.rs")).expect("claims pass through"),
            strings(&["A"])
        );
    }

    /// Stages everything and commits it under `subject`, as a phase's stop
    /// hook would; the new `HEAD`.
    fn commit_all(dir: &Path, subject: &str) -> String {
        fixture::git(dir, &["add", "-A"]);
        fixture::git(dir, &["commit", "-q", "--allow-empty", "-m", subject]);
        fixture::head(dir)
    }

    /// Writes a scratch crate's `src/spec/hello.rs`.
    fn write_hello_spec(root: &Path, content: &str) {
        let spec = root.join(HELLO_SPEC);
        std::fs::create_dir_all(spec.parent().expect("the claims file has a directory")).expect("spec dir");
        std::fs::write(spec, content).expect("spec file");
    }

    /// Where the fixture slice `hello` keeps its claims, crate-relative: the
    /// colocated layout this workspace is in. The red-run tests take this
    /// rather than spelling a path from the slice's name, which is the
    /// mistake the implementation made.
    const HELLO_SPEC: &str = "src/hello/spec.rs";

    #[test]
    #[validates(spec::TheBaseIsTheNewestGateCommitReachableFromHead)]
    fn the_base_is_the_newest_gate_commit_reachable_from_head() {
        let root = scratch_repo("gate-base");
        let project = project_in_repo(&root);
        commit_all(&root, "phase 1: LLD for a");
        assert_eq!(gate_base(&project).expect("git"), None, "no gate commit in the history");
        let older = commit_all(&root, "phase 7: 0.1.0: a gated");
        let newest = commit_all(&root, "phase 7: 0.2.0: b gated");
        commit_all(&root, "phase 2: claims for a (Phase 8 edit)");
        // A later gate on a branch HEAD does not reach is not the base.
        fixture::git(&root, &["checkout", "-q", "-b", "elsewhere"]);
        let unreachable = commit_all(&root, "phase 7: 0.9.0: elsewhere gated");
        fixture::git(&root, &["checkout", "-q", "-"]);
        // A subject that mentions the tag without starting with it is no gate.
        commit_all(&root, "docs: the phase 7: tag is a prefix");
        let base = gate_base(&project).expect("git");
        assert_eq!(base, Some(newest), "not the older gate {older}, nor the unreachable {unreachable}");
    }

    /// A scratch repository with a trunk `main` and a branch `lld/x` cut from
    /// it, the trunk advanced after the cut — so the merge base, the trunk's
    /// tip, and the branch's `HEAD` are three different commits — and no gate
    /// commit anywhere. The merge base and the trunk's tip.
    fn branched_repo(name: &str) -> (Project, String, String) {
        let root = fixture::scratch(name);
        fixture::git(&root, &["init", "-q", "-b", "main"]);
        let project = project_in_repo(&root);
        commit_all(&root, "phase 1: LLD for x");
        let cut = commit_all(&root, "docs: where lld/x is cut");
        git(&root, &["checkout", "-q", "-b", "lld/x"]);
        commit_all(&root, "phase 2: claims for x");
        git(&root, &["checkout", "-q", "main"]);
        let trunk = commit_all(&root, "docs: the trunk moves on");
        git(&root, &["checkout", "-q", "lld/x"]);
        commit_all(&root, "phase 3: skeleton for x");
        (project, cut, trunk)
    }

    #[test]
    #[validates(spec::WithoutAGateCommitTheMutationBaseIsTheMergeBaseWithMain, spec::TheGatesMutationStepDiffsAgainstTheGateCommit)]
    fn without_a_gate_commit_the_mutation_base_is_the_merge_base_with_main_and_with_one_the_gate_commit() {
        let (project, cut, trunk) = branched_repo("mutation-base");
        let root = project.root().expect("the scratch root");
        assert_eq!(gate_base(&project).expect("git"), None, "the branch holds no gate commit");
        let base = mutation_base(&project).expect("a merge base exists");
        assert_eq!(base, cut, "the point the branch was cut from — not the trunk's tip {trunk}, nor HEAD {}", fixture::head(&root));
        // With a gate commit reachable from HEAD, the step diffs against it and
        // no other base. This half is green before implementation exists:
        // `gate_base` is whole, and the `Some` arm passes its answer through.
        let gated = commit_all(&root, "phase 7: 0.1.0: x gated");
        commit_all(&root, "phase 2: claims for x (Phase 8 edit)");
        assert_eq!(mutation_base(&project).expect("git"), gated, "the gate commit, not the merge base {cut}");
    }

    #[test]
    #[validates(spec::NoMergeBaseWithMainFailsTheMutationStepNamingTheRef)]
    fn no_merge_base_with_main_fails_the_mutation_step_naming_the_ref() {
        // No `main` at all.
        let root = fixture::scratch("mutation-base-no-main");
        fixture::git(&root, &["init", "-q", "-b", "lld/x"]);
        let project = project_in_repo(&root);
        commit_all(&root, "phase 1: LLD for x");
        let err = String::from(merge_base_with_main(&project).expect_err("no main"));
        assert!(err.contains("main"), "{err}");
        let step = String::from(run_step(&project, None, &Step::Mutants).expect_err("the step fails before the engine runs"));
        assert!(step.contains("main"), "{step}");
        // A `main` that shares no ancestor with HEAD: an orphan trunk.
        git(&root, &["checkout", "-q", "--orphan", "main"]);
        commit_all(&root, "docs: an unrelated trunk");
        git(&root, &["checkout", "-q", "lld/x"]);
        let unrelated = String::from(mutation_base(&project).expect_err("no common ancestor"));
        assert!(unrelated.contains("main"), "{unrelated}");
    }

    #[test]
    #[validates(spec::TheRedSetIsTheClaimsAddedSinceTheBase)]
    fn a_line_declares_a_struct_whatever_follows_the_name() {
        for line in ["pub struct Name;", "struct Name {", "pub(crate) struct Name(u8);", "pub struct Name<T>;", "    pub struct Name;"] {
            assert!(declares_struct(line, "Name"), "{line}");
        }
    }

    #[test]
    #[validates(spec::TheRedSetIsTheClaimsAddedSinceTheBase)]
    fn a_longer_name_a_mention_or_an_alias_declares_no_struct() {
        let not_declarations = [
            "pub struct NameLonger;",
            "pub struct LongerName;",
            "/// Adds a `struct Name` line.",
            "pub use other::Name;",
            "#[deprecated = \"replaced by Longer\"] pub type Name = other::Longer;",
            "",
        ];
        for line in not_declarations {
            assert!(!declares_struct(line, "Name"), "{line}");
        }
    }

    /// A unified diff of a spec file: one claim kept as context, one removed,
    /// two added — one of which is named by the kept claim's name plus a
    /// suffix — and a doc-comment mention of the kept claim on an added line.
    const SPEC_DIFF: &str = "\
diff --git a/src/spec/hello.rs b/src/spec/hello.rs
--- a/src/spec/hello.rs
+++ b/src/spec/hello.rs
@@ -1,6 +1,12 @@
 /// When greeted, the system shall say hello.
 #[derive(Spec)]
 pub struct Greets;
-/// Retired.
-pub struct Waves;
+
+/// When greeted warmly, unlike `struct Greets`, it shall say hello there.
+#[derive(Spec)]
+pub struct GreetsWarmly;
+
+/// When greeted twice, it shall say hello twice.
+#[derive(Spec)]
+pub struct GreetsTwice;
";

    #[test]
    #[validates(spec::TheRedSetIsTheClaimsAddedSinceTheBase)]
    fn the_red_set_is_the_claims_added_since_the_base() {
        let claims = strings(&["GreetsTwice", "Greets", "GreetsWarmly", "Waves"]);
        let added = added_structs(SPEC_DIFF, &claims);
        assert_eq!(added, strings(&["GreetsTwice", "GreetsWarmly"]), "the claims' order; the kept, removed, and mentioned names excluded");
        assert!(added_structs("", &claims).is_empty(), "an empty diff adds nothing");
        // The registry names a claim by its module path; the struct line
        // declares the last segment.
        let registered = strings(&["app::spec::hello::GreetsTwice", "app::spec::hello::Greets", "app::spec::hello::Waves"]);
        assert_eq!(added_structs(SPEC_DIFF, &registered), strings(&["app::spec::hello::GreetsTwice"]));
    }

    #[test]
    #[validates(spec::TheRedSetIsTheClaimsAddedSinceTheBase)]
    fn the_red_set_comes_from_the_spec_files_diff_since_the_base() {
        let root = scratch_repo("red-set-diff");
        let project = project_in_repo(&root);
        write_hello_spec(&root, "/// Says hello.\npub struct Greets;\n");
        let base = commit_all(&root, "phase 7: 0.1.0: hello gated");
        write_hello_spec(&root, "/// Says hello.\npub struct Greets;\n\n/// Warmly, unlike `Greets`.\npub struct GreetsWarmly;\n");
        commit_all(&root, "phase 2: claims for hello (Phase 8 edit)");
        let diff = spec_diff(&project, Path::new(HELLO_SPEC), &base).expect("git diff");
        assert!(diff.contains("+pub struct GreetsWarmly;"), "{diff}");
        let red = red_set(&project, Path::new(HELLO_SPEC), strings(&["Greets", "GreetsWarmly"])).expect("git");
        assert_eq!(red, strings(&["GreetsWarmly"]));
    }

    #[test]
    #[validates(spec::AProcMacroSlicesClaimsAreHeldByItsCompanion)]
    fn the_red_run_diffs_the_spec_file_in_the_crate_that_holds_the_claims() {
        // Retargeted at `policy::claims_file`, where this decision now lives:
        // Phase 3 dropped `red_set`'s crate parameter, so there is no longer
        // a wrong crate to hand it, and a test built around handing it one
        // would exercise nothing. Two `SliceCrates` for the same crate-root
        // slice `owner` — one with no companion, one with `app` as its
        // companion — asked directly, so the companion's claims outranking
        // the slice's own crate-root spec is observed at the door that
        // decides it, not through a downstream effect of the choice.
        let (root, project) = fixture::two_member_workspace("claims-file-companion-differs", "", "");
        std::fs::remove_dir_all(root.join("owner/docs")).expect("the pre-migration document");
        std::fs::write(root.join("owner/src/lld.md"), "# owner\n").expect("the crate-root slice's document");
        let own_only = SliceCrates { slice: "owner".to_string(), own: root.join("owner"), companion: None };
        let with_companion = SliceCrates { companion: Some(root.join("app")), ..own_only.clone() };
        assert_eq!(
            policy::claims_file(&project, &own_only).unwrap(),
            PathBuf::from("owner/src/spec.rs"),
            "no companion: the slice holds its own claims"
        );
        assert_eq!(
            policy::claims_file(&project, &with_companion).unwrap(),
            PathBuf::from("app/src/owner/spec.rs"),
            "a companion: its module directory's spec, never the own crate's crate-root form placed under it"
        );
        assert_ne!(policy::claims_file(&project, &own_only).unwrap(), policy::claims_file(&project, &with_companion).unwrap());
    }

    #[test]
    #[validates(spec::AFreshSliceHasEveryClaimInTheRedSet)]
    fn a_fresh_slice_has_every_claim_in_the_red_set() {
        let root = scratch_repo("red-set-fresh");
        let project = project_in_repo(&root);
        write_hello_spec(&root, "/// Says hello.\npub struct Greets;\n\n/// Waves.\npub struct Waves;\n");
        commit_all(&root, "phase 1: LLD for hello");
        commit_all(&root, "phase 2: claims for hello");
        let claims = strings(&["Greets", "Waves"]);
        let red = red_set(&project, Path::new(HELLO_SPEC), claims.clone()).expect("git");
        assert_eq!(red, claims, "no gate commit: every claim, in the registry's order");
    }

    #[test]
    #[validates(spec::AnEmptyRedSetAfterAGateFailsTheRedCheck)]
    fn an_empty_red_set_after_a_gate_fails_the_red_check() {
        let err = String::from(require_red_set("3369f6d", vec![]).expect_err("nothing added is a failure"));
        assert!(err.contains("3369f6d") && err.contains("no claim added since"), "{err}");
        assert_eq!(require_red_set("3369f6d", strings(&["A"])).expect("a red set passes through"), strings(&["A"]));
    }

    #[test]
    #[validates(spec::AnEmptyRedSetAfterAGateFailsTheRedCheck)]
    fn a_phase_eight_edit_that_adds_no_claim_has_nothing_to_be_red_about() {
        let root = scratch_repo("red-set-empty");
        let project = project_in_repo(&root);
        write_hello_spec(&root, "/// Says hello.\npub struct Greets;\n");
        let base = commit_all(&root, "phase 7: 0.1.0: hello gated");
        // A doc-comment edit that renames nothing adds no `struct` line.
        write_hello_spec(&root, "/// When greeted, it shall say hello.\npub struct Greets;\n");
        commit_all(&root, "phase 2: claims for hello (Phase 8 edit)");
        let err = String::from(red_set(&project, Path::new(HELLO_SPEC), strings(&["Greets"])).expect_err("nothing added since the gate"));
        assert!(err.contains(&base) && err.contains("no claim added since"), "{err}");
    }

    #[test]
    #[validates(spec::EveryClaimNeedsAValidationBeforePhaseFivePasses)]
    fn every_claim_needs_a_validation_before_phase_five_passes() {
        let outcomes = [red("A", "t::a")];
        assert_eq!(unvalidated(&strings(&["A", "B"]), &outcomes), strings(&["B"]));
        let err = String::from(red_verdict(&strings(&["B"]), &outcomes).expect_err("an unvalidated claim fails"));
        assert!(err.contains('B'), "{err}");
    }

    #[test]
    #[validates(spec::EachValidationRunsAloneByExactName)]
    fn each_validation_runs_alone_by_exact_name() {
        let edges = [
            edge("A", "cargo_lid_rs::phase::tests::a_test"),
            edge("Z", "cargo_lid_rs::other::tests::z_test"),
            edge("B", "cargo_lid_rs::phase::tests::b_test"),
        ];
        assert_eq!(
            claim_validations(&edges, &strings(&["A", "B"])),
            [
                ("A".to_string(), "phase::tests::a_test".to_string()),
                ("B".to_string(), "phase::tests::b_test".to_string()),
            ]
        );
        // A real run, alone: this test binary's own passing probe passes; a
        // name libtest matches nothing for runs zero tests and so "passes",
        // which at phase 5 is the failing direction.
        let project = this_project();
        assert!(run_test(&project, "cargo-lid-rs", "phase::tests::probe_that_passes").expect("cargo test runs"));
        assert!(
            !run_test(&project, "cargo-lid-rs", "phase::tests::probe_that_fails").expect("cargo test runs"),
            "a failing test is reported as such"
        );
    }

    /// A known-green test for `run_test` to run alone.
    #[test]
    fn probe_that_passes() {}

    /// A known-red test for `run_test` to run alone: it fails only when run
    /// by itself (`--exact`), which the suite never does.
    #[test]
    fn probe_that_fails() {
        let alone = std::env::args().any(|a| a == "--exact");
        assert!(!alone, "the probe fails when run alone, as run_test does");
    }

    /// The fixture slice's spec file at its gate: one claim.
    const GATED_SPEC: &str = "//! Claims for hello.\n\n/// When greeted, the system shall say hello.\n#[derive(lid_rs::Spec)]\n#[lid(free)]\npub struct Greets;\n";

    /// The spec file after a Phase 8 edit adds a second claim.
    const EDITED_SPEC: &str = "//! Claims for hello.\n\n/// When greeted, the system shall say hello.\n#[derive(lid_rs::Spec)]\n#[lid(free)]\npub struct Greets;\n\n\
                               /// When greeted warmly, the system shall say hello there.\n#[derive(lid_rs::Spec)]\n#[lid(free)]\npub struct GreetsWarmly;\n";

    /// The fixture slice's `greet`, cited, and its validation, green.
    const GREET: &str = "/// Greets.\n#[implements(crate::spec::Greets)]\npub fn greet() -> &'static str {\n    \"hello\"\n}\n";
    const GREETS_TEST: &str = "    #[test]\n    #[validates(crate::spec::Greets)]\n    fn greets() {\n        assert_eq!(super::greet(), \"hello\");\n    }\n";

    /// The validation the edit adds for `GreetsWarmly`.
    const GREETS_WARMLY_TEST: &str =
        "\n    #[test]\n    #[validates(crate::spec::GreetsWarmly)]\n    fn greets_warmly() {\n        assert_eq!(super::greet_warmly(), \"hello there\");\n    }\n";

    /// The fixture slice's module: `greet` and its test, plus whatever items
    /// and tests the edit has added.
    fn hello_module(items: &str, tests: &str) -> String {
        format!("//! The hello slice.\n\nuse lid_rs::implements;\n\n{GREET}{items}\n#[cfg(test)]\nmod tests {{\n    use lid_rs::validates;\n\n{GREETS_TEST}{tests}}}\n")
    }

    /// The leaf the edit adds for `GreetsWarmly`, with this body.
    fn greet_warmly(body: &str) -> String {
        format!("\n/// Greets, warmly.\n#[implements(crate::spec::GreetsWarmly)]\npub fn greet_warmly() -> &'static str {{\n    {body}\n}}\n")
    }

    /// The fixture with its `hello` slice implemented, validated green, and
    /// gated; then a Phase 8 edit adding `GreetsWarmly`, its leaf `todo!()`.
    fn gated_then_edited(name: &str) -> (PathBuf, Project) {
        let (dir, project) = fixture::copy(name);
        write_claims_module(&dir, "//! Claims for app.\n\nmod hello;\n\npub use hello::*;\n", GATED_SPEC);
        std::fs::write(dir.join("src/hello.rs"), hello_module("", "")).expect("module");
        commit_all(&dir, "phase 7: 0.1.0: hello greets");
        std::fs::write(dir.join("src/spec/hello.rs"), EDITED_SPEC).expect("spec");
        std::fs::write(dir.join("src/hello.rs"), hello_module(&greet_warmly("todo!()"), GREETS_WARMLY_TEST)).expect("module");
        commit_all(&dir, "phase 2: claims for hello (Phase 8 edit): warmth");
        (dir, project)
    }

    #[test]
    #[validates(spec::AGreenValidationFailsTheRedCheck)]
    fn the_red_run_judges_only_the_red_sets_validations() {
        let (dir, project) = gated_then_edited("red-run");
        // `greets` is green and outside the red set; `greets_warmly` is red.
        check_red(&project, "hello").expect("a red red set passes, whatever the gated validations do");
        // Implementing the leaf turns the red set's one validation green.
        std::fs::write(dir.join("src/hello.rs"), hello_module(&greet_warmly("\"hello there\""), GREETS_WARMLY_TEST)).expect("module");
        let err = String::from(check_red(&project, "hello").expect_err("a green validation in the red set fails"));
        assert!(err.contains("hello::tests::greets_warmly passes") && !err.contains("hello::tests::greets passes"), "{err}");
    }

    #[test]
    #[validates(spec::AGreenValidationFailsTheRedCheck)]
    fn a_green_validation_fails_the_red_check() {
        let err = String::from(red_verdict(&[], &[red("A", "t::a"), green("B", "t::b")]).expect_err("green fails"));
        assert!(err.contains("t::b") && !err.contains("t::a"), "{err}");
        red_verdict(&[], &[red("A", "t::a"), red("B", "t::b")]).expect("all red passes");
    }

    #[test]
    #[validates(spec::ReadsAreNeverRefused)]
    fn reads_are_never_refused() {
        let (dir, project) = fixture::copy("reads");
        let agent = format!("reads-{}", std::process::id());
        for tool in ["Read", "Grep", "Glob", "LSP", "StructuredOutput"] {
            let input = fixture::tool_input(&agent, tool, Path::new("/etc/hosts"));
            assert_eq!(hook_pre_tool(&project, Phase::Two, &input).expect("hook"), HookVerdict::Allow, "{tool}");
        }
        let outside = fixture::tool_input(&agent, "Edit", &dir.join("Cargo.toml"));
        assert!(refuses(&hook_pre_tool(&project, Phase::Two, &outside).expect("hook"), "Cargo.toml"));
    }

    #[test]
    #[validates(spec::ReadsAreNeverRefused)]
    fn the_workflows_structured_answer_is_allowed_without_a_path() {
        // The final call a workflow `schema` forces reads nothing, writes
        // nothing, and names no file.
        let (_dir, project) = fixture::copy("structured-output");
        let agent = format!("answer-{}", std::process::id());
        let answer = HookInput { agent_id: agent, tool_name: Some("StructuredOutput".to_string()), ..Default::default() };
        assert_eq!(hook_pre_tool(&project, Phase::Five, &answer).expect("hook"), HookVerdict::Allow);
    }

    #[test]
    #[validates(spec::ReadsAreNeverRefused)]
    fn tools_are_classified_by_name() {
        let cases = [
            ("Read", ToolKind::Observation),
            ("LSP", ToolKind::Observation),
            ("StructuredOutput", ToolKind::Observation),
            ("Edit", ToolKind::Edit),
            ("Write", ToolKind::Edit),
            ("Bash", ToolKind::Command),
        ];
        for (tool, kind) in cases {
            assert_eq!(kind_of(tool), kind, "{tool}");
        }
    }

    #[test]
    #[validates(spec::EveryToolCallIsTallied)]
    fn every_tool_call_is_tallied() {
        let (dir, project) = fixture::copy("tally");
        let agent = format!("tally-{}", std::process::id());
        hook_pre_tool(&project, Phase::Three, &fixture::tool_input(&agent, "Read", &dir.join("src/lib.rs"))).expect("hook");
        hook_pre_tool(&project, Phase::Three, &fixture::tool_input(&agent, "Edit", &dir.join("src/hello.rs"))).expect("hook");
        hook_pre_tool(&project, Phase::Three, &fixture::tool_input(&agent, "Edit", &dir.join("Cargo.toml"))).expect("hook");
        let tally = tally::load(&project, &agent).expect("tally");
        assert_eq!((tally.observations, tally.edits, tally.policy_refusals), (1, 2, 1));
    }

    #[test]
    #[validates(spec::EveryEditIsFollowedByClippy)]
    fn every_edit_is_followed_by_clippy() {
        let (dir, project) = fixture::copy("post-edit");
        let clean = hook_post_edit(&project, &fixture::tool_input("x", "Edit", &dir.join("src/hello.rs"))).expect("hook");
        assert_eq!(clean, HookVerdict::Context("cargo clippy: clean".to_string()));
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice.\n\n/// Greets.\npub fn greet() -> &'static str {\n    let unused = 1;\n    \"hello\"\n}\n").expect("write");
        let HookVerdict::Context(output) = hook_post_edit(&project, &fixture::tool_input("x", "Edit", &dir.join("src/hello.rs"))).expect("hook") else {
            panic!("context, never a refusal");
        };
        assert!(output.contains("unused"), "{output}");
    }

    #[test]
    #[validates(spec::ClippyVerdictsFailureIsBoundedTheSameWayOnEveryEdit)]
    fn clippy_verdicts_failure_is_bounded_the_same_way_on_every_edit() {
        // Nothing in this crate constructs an `ExitStatus`, and this verdict
        // takes one: the host's own `false`, run for its status and nothing
        // else, is a failing one without reshaping the function to be given a
        // bool instead.
        let failed = std::process::Command::new("false").status().expect("the host's own `false`");
        assert!(!failed.success(), "the status a clippy run that denied a lint answers with");
        let first = "error: unused variable: `unused`";
        let buried = "the-diagnostic-no-keyless-bound-keeps";
        let filler = "filler ".repeat(2000);
        let diagnostics = format!("{first}\n{filler}\n{buried}\n{filler}\nerror: could not compile `app` (lib) due to 400 previous errors\n");
        let verdict = clippy_verdict(failed, &diagnostics);
        assert_eq!(verdict, gate_job::bounded_text(&diagnostics), "the diagnostics bounded, in place of the diagnostics whole");
        assert!(verdict.contains(first), "carrying the first error, which is the one the cascade is there to fix: {verdict}");
        assert!(!verdict.contains(buried), "and never the report whole, which this channel re-delivers on every edit inside that cascade");
        assert!(verdict.len() < diagnostics.len(), "bounded: {} bytes of {}", verdict.len(), diagnostics.len());
    }

    #[test]
    #[validates(spec::AStopBlockEndsThePhaseWithoutACommit)]
    fn a_stop_block_ends_the_phase_without_a_commit() {
        let (dir, project) = fixture::copy("stop-block");
        std::fs::write(dir.join("src/hello.rs"), "//! Changed but not committed.\n").expect("write");
        let before = fixture::head(&dir);
        let verdict = hook_stop(&project, Phase::Three, &fixture::stop_input("s", "Blocked.\n\n```stop\n1. The LLD needs a claim for X.\n```\n")).expect("hook");
        assert_eq!(verdict, HookVerdict::Allow);
        assert_eq!(fixture::head(&dir), before, "nothing was committed");
    }

    #[test]
    #[validates(spec::ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll)]
    fn a_commit_block_runs_the_phases_check() {
        let (dir, project) = fixture::copy("commit-check");
        std::fs::write(dir.join("src/hello.rs"), "//! Broken.\n\n/// Greets.\npub fn greet() -> u32 {\n    \"hello\"\n}\n").expect("write");
        let before = fixture::head(&dir);
        // At every phase but the seventh the check is run here, inline, and a
        // failing one refuses the stop with its output.
        let verdict = hook_stop(&project, Phase::Three, &fixture::stop_input("c", "```commit\nphase 3: skeleton for hello\n```\n")).expect("hook");
        assert!(refuses(&verdict, "E0308"), "a failing check refuses the stop with its output: {verdict:?}");
        assert_eq!(fixture::head(&dir), before, "nothing was committed");
        // At the seventh the same check is settled from `gate_job::poll`'s
        // answer for a job another process runs, and a verdict that failed
        // there refuses the stop exactly as an inline one does — through
        // `refusal_for`, and before anything is committed.
        let plan = CommitPlan::new(&project, Phase::Seven).expect("the plan");
        let key = gate_job::key(&project, Phase::Seven, &plan.crates.slice, &plan.crates).expect("the key the stop would poll under");
        let settled = GatePoll::Done(Err("Mutants failed: 16 mutant(s) survived their validating tests".to_string()));
        let refusal = String::from(settled_or_pending(&project, &fixture::stop_input("c", ""), &plan, &key, settled).expect_err("a settled failure is the refusal"));
        assert!(refusal.contains("survived") && refusal.contains("```stop"), "the failing output, the rule, and the permitted moves: {refusal}");
        assert_eq!(fixture::head(&dir), before, "and nothing was committed on that verdict either");
    }

    #[test]
    #[validates(spec::ACommitSubjectMustCarryThisPhasesTag)]
    fn another_phases_tag_refuses_the_stop() {
        let (_dir, project) = fixture::copy("commit-tag");
        let verdict = hook_stop(&project, Phase::Three, &fixture::stop_input("c", "```commit\nphase 2: claims\n```\n")).expect("hook");
        assert!(refuses(&verdict, "phase 3:"), "{verdict:?}");
    }

    #[test]
    #[validates(spec::TheStopStagesExactlyTheStagedSet)]
    fn the_stop_stages_exactly_the_staged_set() {
        let (dir, project) = fixture::copy("commit-ok");
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice.\n\n/// Greets, warmly.\npub fn greet() -> &'static str {\n    \"hello there\"\n}\n").expect("write");
        let before = fixture::head(&dir);
        let verdict = hook_stop(&project, Phase::Three, &fixture::stop_input("ok", "Done.\n\n```commit\nphase 3: skeleton for hello\n\nThe body.\n```\n")).expect("hook");
        assert_eq!(verdict, HookVerdict::Allow);
        assert_ne!(fixture::head(&dir), before, "a commit was made");
        let show = std::process::Command::new("git").args(["show", "--stat", "--format=%B", "HEAD"]).current_dir(&dir).output().expect("git");
        let show = String::from_utf8_lossy(&show.stdout);
        let expected = ["phase 3: skeleton for hello", "src/hello.rs", "Lid-Rs-Phase: 3", "Lid-Rs-Tools:"];
        assert!(expected.iter().all(|e| show.contains(e)), "{show}");
    }

    #[test]
    #[validates(spec::NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven)]
    fn nothing_changed_in_the_editing_set_is_a_refusal() {
        let (dir, project) = fixture::copy("commit-nothing");
        // A tip this phase may replace — its subject tagged for the phase, its
        // body carrying the hook's own `Lid-Rs-Phase` trailer — so what the
        // refusal leaves standing is a commit the stop really could have
        // undone, and not one it was never going to touch.
        let attempt = fixture::commit_with_body(&dir, "phase 3: skeleton for hello", &fixture::trailer_block(3, "first", 0));
        assert!(replaced_tip(&project, Phase::Three).expect("the tip").is_some(), "the stop finds an attempt to replace");
        // And nothing under the editing set changed since: at every phase but
        // Seven that is the refusal, whatever else the tree holds.
        let verdict = hook_stop(&project, Phase::Three, &fixture::stop_input("n", "```commit\nphase 3: skeleton for hello\n```\n")).expect("hook");
        assert!(refuses(&verdict, "nothing to commit"), "{verdict:?}");
        // The test is asked ahead of the undo, so the rework it refused has
        // not already deleted the tip it meant to amend.
        assert_eq!(fixture::head(&dir), attempt, "the refusal leaves the replaceable tip standing");
    }

    #[test]
    #[validates(spec::ChangesOutsideTheStagedSetRefuseTheStop)]
    fn changes_outside_the_staged_set_refuse_the_stop() {
        let (dir, project) = fixture::copy("commit-outside");
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice, changed.\n\n/// Greets.\npub fn greet() -> &'static str {\n    \"hi\"\n}\n").expect("write");
        std::fs::write(dir.join("clippy.toml"), "cognitive-complexity-threshold = 99\n").expect("write");
        let before = fixture::head(&dir);
        let verdict = hook_stop(&project, Phase::Three, &fixture::stop_input("o", "```commit\nphase 3: skeleton for hello\n```\n")).expect("hook");
        assert!(refuses(&verdict, "clippy.toml"), "{verdict:?}");
        assert_eq!(fixture::head(&dir), before);
    }

    #[test]
    #[validates(spec::SyncedArtifactsMustMatchAtTheStop)]
    fn synced_artifacts_must_match_at_the_stop() {
        let (dir, project) = fixture::copy("commit-synced");
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice, changed.\n\n/// Greets.\npub fn greet() -> &'static str {\n    \"hi\"\n}\n").expect("write");
        let skill = dir.join(".claude/skills/lid-rs/SKILL.md");
        let original = std::fs::read_to_string(&skill).expect("skill");
        std::fs::write(&skill, format!("{original}\ntampered\n")).expect("write");
        let before = fixture::head(&dir);
        let verdict = hook_stop(&project, Phase::Three, &fixture::stop_input("y", "```commit\nphase 3: skeleton for hello\n```\n")).expect("hook");
        assert!(refuses(&verdict, "SKILL.md"), "{verdict:?}");
        assert_eq!(fixture::head(&dir), before);
    }

    /// A root manifest whose `[workspace.package]` version line has an
    /// identical twin before its header — the root package's own — and another
    /// after the table ends: only the line between the header and the next
    /// table is the workspace's, and a splice that ignored the index would
    /// patch the first twin.
    const TWINNED_MANIFEST: &str = "\
[workspace]
members = [\"a\"]

[package]
name = \"root\"
version = \"0.2.8\"

[workspace.package]
edition = \"2021\"
version = \"0.2.8\"
license = \"MIT\"

[workspace.metadata.lid_rs]
version = \"0.2.8\"
";

    #[test]
    #[validates(spec::TheVersionLineIsTheFirstUnderWorkspacePackageBeforeTheNextTable)]
    fn the_version_line_is_the_first_under_workspace_package_before_the_next_table() {
        let header = TWINNED_MANIFEST.lines().position(|line| line == "[workspace.package]").expect("the header");
        let line = version_line(TWINNED_MANIFEST).expect("the line");
        assert_eq!(line, (header + 2, "0.2.8".to_string()), "the second line under the header, not the root package's twin before it");
        let bumped = bump_patch_version(TWINNED_MANIFEST).expect("bumps");
        let changed: Vec<(usize, &str)> =
            TWINNED_MANIFEST.lines().zip(bumped.lines()).enumerate().filter(|(_, (before, after))| before != after).map(|(at, (_, after))| (at, after)).collect();
        assert_eq!(changed, [(header + 2, "version = \"0.2.9\"")], "that line raised and every other as it was, both twins included:\n{bumped}");
        assert_eq!(bumped.len(), TWINNED_MANIFEST.len(), "no byte beyond the digit moved");
        // A table that ends without a version line is never answered from the next table.
        let later_only = "[workspace.package]\nedition = \"2021\"\n\n[workspace.dependencies]\nversion = \"0.2.8\"\n";
        let err = String::from(version_line(later_only).expect_err("the later table's line is not the one"));
        assert!(err.contains("version = \""), "{err}");
        // And the table may be the manifest's last, with no line beginning `[` after it.
        assert_eq!(version_line("[workspace]\n\n[workspace.package]\nversion = \"1.2.3\"\n").expect("the line"), (3, "1.2.3".to_string()));
    }

    #[test]
    #[validates(spec::AManifestTheBumpCannotReadFailsNamingWhatItLookedFor)]
    fn a_manifest_the_bump_cannot_read_fails_naming_what_it_looked_for() {
        let no_header = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n";
        let no_line = "[workspace.package]\nedition = \"2021\"\n\n[package]\nversion = \"0.1.0\"\n";
        let not_three = "[workspace.package]\nversion = \"0.1\"\n";
        for (manifest, looked_for) in [(no_header, "[workspace.package]"), (no_line, "version = \""), (not_three, "0.1")] {
            let err = String::from(bump_patch_version(manifest).expect_err(looked_for));
            assert!(err.contains(looked_for), "names what it looked for: {err}");
        }
        assert!(next_patch("0.1.0-beta").is_err() && next_patch("a.b.c").is_err() && next_patch("").is_err(), "not three numbers");
        assert_eq!(next_patch("0.2.8").expect("three numbers"), "0.2.9");
        assert_eq!(next_patch("1.0.9").expect("three numbers"), "1.0.10", "the last number raised, not its last digit");
    }

    #[test]
    #[validates(spec::PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead)]
    fn phase_sevens_stop_bumps_the_patch_version_from_the_manifest_at_head() {
        let (dir, project) = fixture::versioned("bump-at-the-stop");
        let before = fixture::head(&dir);
        // The bump a Phase 7 stop pays for is the first move of
        // `gate_job::start`, and is asked for here directly: a stop that
        // reaches the bump reaches the child spawned one move later, and what
        // this asks about is the version written, not a process started.
        assert_eq!(bump_workspace_version(&project).expect("bumps"), "0.1.1", "one patch level above the 0.1.0 the manifest holds at HEAD");
        assert!(fixture::tree_holds(&dir, "0.1.1"), "written to the working tree");
        // The tree says something else meanwhile — the state a bump left
        // behind by a job nobody polled again reaches. The next bump reads
        // `HEAD` all the same, so a second bump before any commit writes the
        // same version: not 0.1.2, and not whatever the tree now says.
        let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).expect("manifest");
        std::fs::write(dir.join("Cargo.toml"), manifest.replacen("0.1.1", "5.5.5", 1)).expect("write");
        assert_eq!(bump_workspace_version(&project).expect("bumps"), "0.1.1", "read from the manifest at HEAD, never from the tree's");
        assert!(fixture::tree_holds(&dir, "0.1.1"), "which is what the tree then holds again");
        assert_eq!(fixture::head(&dir), before, "and nothing was committed, so a third bump would answer the same");
    }

    #[test]
    #[validates(spec::TheBumpUpdatesTheLockForTheMembersAloneOffline)]
    fn the_bump_updates_the_lock_for_the_members_alone_offline() {
        let (dir, project) = fixture::versioned("bump-lock");
        let lock_before = std::fs::read_to_string(dir.join("Cargo.lock")).expect("the lock cargo metadata wrote");
        assert!(lock_before.contains("name = \"app\"\nversion = \"0.1.0\"\n"), "{lock_before}");
        assert_eq!(bump_workspace_version(&project).expect("bumps"), "0.1.1");
        let lock_after = std::fs::read_to_string(dir.join("Cargo.lock")).expect("lock");
        assert!(lock_after.contains("name = \"app\"\nversion = \"0.1.1\"\n"), "the member follows the manifest: {lock_after}");
        let moved: Vec<(&str, &str)> = lock_before.lines().zip(lock_after.lines()).filter(|(before, after)| before != after).collect();
        assert_eq!(moved, [("version = \"0.1.0\"", "version = \"0.1.1\"")], "the member's line alone: no third-party entry moves");
        assert_eq!(lock_before.lines().count(), lock_after.lines().count(), "no entry added or removed");
    }

    #[test]
    #[validates(spec::APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll)]
    fn a_phase_seven_subject_is_held_to_the_version_the_bump_will_write_before_the_poll() {
        let (dir, project) = fixture::versioned("subject-version");
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice, changed.\n\n/// Greets.\npub fn greet() -> &'static str {\n    \"hi\"\n}\n").expect("write");
        let before = fixture::head(&dir);
        let wrong = hook_stop(&project, Phase::Seven, &fixture::stop_input("v", "```commit\nphase 7: 0.1.0: warmth\n```\n")).expect("hook");
        assert!(refuses(&wrong, "0.1.0") && refuses(&wrong, "0.1.1"), "both versions: {wrong:?}");
        let none = hook_stop(&project, Phase::Seven, &fixture::stop_input("v", "```commit\nphase 7: warmth\n```\n")).expect("hook");
        assert!(refuses(&none, "0.1.1"), "no version at all names the bump's: {none:?}");
        let tally = tally::load(&project, "v").expect("tally");
        assert_eq!((tally.stop_checks, tally.stop_refusals), (0, 2), "refused before a gate was spent on either");
        assert_eq!(fixture::head(&dir), before, "nothing was committed");
    }

    /// The tree object a revision records — what a restore that names
    /// `<hash>^{tree}` writes, and what one built from the index does not.
    fn tree_of(dir: &Path, revision: &str) -> String {
        let out = std::process::Command::new("git").args(["rev-parse", &format!("{revision}^{{tree}}")]).current_dir(dir).output().expect("git");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A Phase 3 stop that must commit: an edit the editing set admits —
    /// `greet` returning `note` — and then the stop, whose verdict allows.
    /// The fixture's Phase 3 check is `cargo check`, which the edit passes.
    fn phase_three_commit(project: &Project, dir: &Path, agent: &str, note: &str) {
        std::fs::write(dir.join("src/hello.rs"), format!("//! The hello slice.\n\n/// Greets.\npub fn greet() -> &'static str {{\n    \"{note}\"\n}}\n"))
            .expect("write");
        let verdict = hook_stop(project, Phase::Three, &fixture::stop_input(agent, "```commit\nphase 3: skeleton for hello\n```\n")).expect("hook");
        assert_eq!(verdict, HookVerdict::Allow, "the stop commits the phase");
    }

    #[test]
    #[validates(spec::AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt)]
    fn a_reworked_phase_replaces_its_commit_rather_than_stacking_a_second_unless_the_stop_only_repeats_it() {
        let (dir, project) = fixture::copy("rework-replaces");
        let before = fixture::commits(&dir);
        // A first attempt: the tip below it is nothing of this phase's, so the
        // commit is made on top of it and the branch grows by one.
        phase_three_commit(&project, &dir, "first", "hello there");
        assert_eq!(fixture::commits(&dir), before + 1, "a first attempt commits on top of the tip it found");
        // The rework: the reviewer's findings answered, a second round of
        // work, and a stop over the attempt the reviewer rejected. The branch
        // does not grow, and the commit that stands carries both rounds.
        std::fs::create_dir_all(dir.join("src/hello")).expect("dir");
        std::fs::write(dir.join("src/hello/part.rs"), "//! What the findings asked for.\n").expect("write");
        phase_three_commit(&project, &dir, "first", "hello, friend");
        assert_eq!(fixture::commits(&dir), before + 1, "the rejected attempt is replaced, not followed by a second commit");
        let show = crate::project::capture(project.git().expect("git").args(["show", "--stat", "--format=%s", "HEAD"])).expect("git show");
        assert!(show.contains("src/hello.rs") && show.contains("src/hello/part.rs"), "both rounds' work is carried whole:\n{show}");
    }

    #[test]
    #[validates(spec::AReplacedTipsSubjectTagNamesThisPhase)]
    fn a_replaced_tips_subject_tag_names_this_phase() {
        let (dir, project) = fixture::copy("rework-tag");
        // A tip carrying this phase's `Lid-Rs-Phase` trailer under another
        // phase's tag: the trailer condition holds, so the subject's tag is
        // the one condition deciding, and it fails.
        fixture::commit_with_body(&dir, "phase 2: claims for hello", &fixture::trailer_block(3, "first", 0));
        let before = fixture::commits(&dir);
        phase_three_commit(&project, &dir, "second", "hello there");
        assert_eq!(fixture::commits(&dir), before + 1, "a tip tagged for another phase is committed on top of");
        // And the tip that stop made carries this phase's tag beside the same
        // trailer: the next stop replaces it.
        phase_three_commit(&project, &dir, "second", "hello, friend");
        assert_eq!(fixture::commits(&dir), before + 1, "a tip this phase tagged is this phase's attempt, replaced");
    }

    #[test]
    #[validates(spec::AReplacedTipCarriesTheHooksPhaseTrailerForThisPhase)]
    fn a_replaced_tip_carries_the_hooks_phase_trailer_for_this_phase() {
        let (dir, project) = fixture::copy("rework-trailer");
        // A tip under this phase's tag whose trailer names another phase: the
        // trailer's *value* is the condition, not the line's presence, and an
        // implementation asking only whether the line is there answers this
        // one wrongly. Read at leaf level, since a stop would cost a check to
        // observe what `replaced_tip` already says.
        fixture::commit_with_body(&dir, "phase 3: skeleton for hello", &fixture::trailer_block(2, "first", 0));
        assert_eq!(replaced_tip(&project, Phase::Three).expect("git"), None, "a trailer naming another phase is not this phase's signature");
        // The commit a human made when the watchdog killed the gate: this
        // phase's tag, and no `Lid-Rs-Phase` trailer, since no agent holds the
        // git to write one.
        fixture::commit_with_body(&dir, "phase 3: skeleton for hello", "Made by hand after the watchdog killed the run.\n");
        let before = fixture::commits(&dir);
        phase_three_commit(&project, &dir, "second", "hello there");
        assert_eq!(fixture::commits(&dir), before + 1, "a tip carrying no trailer of the hook's is never swallowed");
        // The tip that stop made carries the trailer: the next stop replaces it.
        phase_three_commit(&project, &dir, "second", "hello, friend");
        assert_eq!(fixture::commits(&dir), before + 1, "a tip carrying the hook's trailer for this phase is replaced");
    }

    #[test]
    #[validates(spec::ATipReachableFromMainIsNeverReplaced)]
    fn a_tip_reachable_from_main_is_never_replaced() {
        let (dir, project) = fixture::copy("rework-on-main");
        // A tip of this phase's making that the trunk holds — tag, trailer,
        // and reachable from `main`: an accepted phase that landed, never this
        // branch's to replace.
        fixture::git(&dir, &["checkout", "-q", "main"]);
        let landed = fixture::commit_with_body(&dir, "phase 3: skeleton for hello", &fixture::trailer_block(3, "first", 0));
        fixture::git(&dir, &["checkout", "-q", "lld/hello"]);
        fixture::git(&dir, &["merge", "-q", "--ff-only", "main"]);
        assert_eq!(fixture::head(&dir), landed, "the branch tip is the commit the trunk holds");
        let before = fixture::commits(&dir);
        phase_three_commit(&project, &dir, "second", "hello there");
        assert_eq!(fixture::commits(&dir), before + 1, "a tip the trunk reaches is committed on top of, whatever it carries");
        // The commit that stop made is off the trunk, and otherwise identical:
        // the next stop replaces it.
        phase_three_commit(&project, &dir, "second", "hello, friend");
        assert_eq!(fixture::commits(&dir), before + 1, "a tip `main` does not reach is this branch's own attempt");
    }

    #[test]
    #[validates(spec::TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt)]
    fn the_replaced_tip_is_undone_before_the_bump_and_the_check_unless_the_stop_only_repeats_it() {
        let (dir, project) = fixture::versioned("rework-undo-order");
        // The release a reviewer rejected: the bump's own output, committed
        // under the version it produced and the hook's trailers.
        assert_eq!(bump_workspace_version(&project).expect("bumps"), "0.1.1");
        let rejected = fixture::commit_with_body(&dir, "phase 7: 0.1.1: hello gated", &fixture::trailer_block(7, "first", 0));
        let message = fixture::message(&dir);
        let before = fixture::commits(&dir);
        // A second round of work, and a stop whose subject names a version the
        // bump cannot have produced — refused after the bump and before the
        // check, so the order of the undo and the bump is observed on its own.
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice, reworked.\n\n/// Greets.\npub fn greet() -> &'static str {\n    \"hi\"\n}\n").expect("write");
        let verdict = hook_stop(&project, Phase::Seven, &fixture::stop_input("second", "```commit\nphase 7: 9.9.9: warmth\n```\n")).expect("hook");
        assert!(fixture::tree_holds(&dir, "0.1.1"), "the manifest at the HEAD the undo left is the one below the release, so the bump writes 0.1.1 again — not 0.1.2");
        assert!(refuses(&verdict, "0.1.1"), "and the subject is held to that version: {verdict:?}");
        // The undo ran before all of it: the attempt is back under a new hash,
        // carrying the subject and trailers it had.
        assert_eq!(fixture::commits(&dir), before, "the branch is neither shorter nor longer");
        assert_ne!(fixture::head(&dir), rejected, "the tip was undone and put back, which an undo placed after the bump never touches");
        assert_eq!(fixture::message(&dir), message, "with the record it carried");
    }

    #[test]
    #[validates(spec::AReworkedGateDiffsAgainstTheGateBelowTheReplacedCommit)]
    fn a_reworked_gate_diffs_against_the_gate_below_the_replaced_commit() {
        let root = scratch_repo("rework-mutation-base");
        let project = project_in_repo(&root);
        commit_all(&root, "phase 1: LLD for a");
        let below = commit_all(&root, "phase 7: 0.1.0: a gated");
        commit_all(&root, "phase 2: claims for a (Phase 8 edit)");
        let attempt = commit_all(&root, "phase 7: 0.2.0: a gated again");
        assert_eq!(mutation_base(&project).expect("git"), attempt, "the gate the reviewer is about to reject is the newest");
        // Undone, the base is the gate below it — the base the rejected
        // attempt itself ran against — so the reworked gate is a whole gate
        // and not the difference between two attempts at one phase.
        undo_tip(&project, Some(&fixture::replaced(&attempt, 7, "phase 7: 0.2.0: a gated again", &["first"], 0))).expect("the undo");
        assert_eq!(mutation_base(&project).expect("git"), below, "not the attempt {attempt}");
    }

    #[test]
    #[validates(spec::AReworkedPhaseSevenBumpsToTheVersionTheReplacedCommitCarried)]
    fn a_reworked_phase_seven_bumps_to_the_version_the_replaced_commit_carried() {
        let (dir, project) = fixture::versioned("rework-bump");
        assert_eq!(bump_workspace_version(&project).expect("bumps"), "0.1.1");
        let rejected = fixture::commit_with_body(&dir, "phase 7: 0.1.1: hello gated", &fixture::trailer_block(7, "first", 0));
        assert_eq!(bump_workspace_version(&project).expect("bumps"), "0.1.2", "over the release, the next patch level is spent");
        // Undone, the manifest at `HEAD` is the one below the release again,
        // so the rework writes the version the replaced commit carried and a
        // rejection spends no version number.
        undo_tip(&project, Some(&fixture::replaced(&rejected, 7, "phase 7: 0.1.1: hello gated", &["first"], 0))).expect("the undo");
        assert_eq!(bump_workspace_version(&project).expect("bumps"), "0.1.1", "the replaced commit's own version");
        assert!(fixture::tree_holds(&dir, "0.1.1"), "and the tree holds it");
    }

    #[test]
    #[validates(spec::ARefusedStopRestoresTheUndoneAttemptFromTheReplacedCommitsTree)]
    fn a_refused_stop_restores_the_undone_attempt_from_the_replaced_commits_tree() {
        let (dir, project) = fixture::copy("rework-restore");
        let rejected = fixture::commit_with_body(&dir, "phase 3: skeleton for hello", &fixture::trailer_block(3, "first", 0));
        let (message, attempt_tree, before) = (fixture::message(&dir), tree_of(&dir, &rejected), fixture::commits(&dir));
        // A second round of work, staged: the undo leaves the index equal to
        // the replaced commit's tree, so an index this round has already
        // written to is what tells a restore that names `<hash>^{tree}` from
        // one that commits the index — the second folds this edit into the
        // attempt and calls the result the attempt.
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice, reworked.\n\n/// Greets.\npub fn greet() -> &'static str {\n    \"hi\"\n}\n").expect("write");
        fixture::git(&dir, &["add", "src/hello.rs"]);
        // And something the integrity pass right after the undo refuses — the
        // cheapest failure that follows an undo, and one the claim names
        // beside a failing check. The staging rule never fires here: the
        // refusal is the synced artifacts', and the stop's own `git add` is
        // never reached.
        let skill = dir.join(".claude/skills/lid-rs/SKILL.md");
        let synced = std::fs::read_to_string(&skill).expect("skill");
        std::fs::write(&skill, format!("{synced}\ntampered\n")).expect("write");
        let verdict = hook_stop(&project, Phase::Three, &fixture::stop_input("second", "```commit\nphase 3: skeleton for hello\n```\n")).expect("hook");
        assert!(refuses(&verdict, "SKILL.md"), "{verdict:?}");
        assert_eq!(fixture::commits(&dir), before, "the branch is no shorter than the refusal found it");
        assert_ne!(fixture::head(&dir), rejected, "the attempt is the same tree and the same record under a new hash");
        assert_eq!(fixture::message(&dir), message, "its subject and its trailers unchanged");
        assert_eq!(tree_of(&dir, "HEAD"), attempt_tree, "the bytes the replaced commit recorded, whatever the index holds");
        let carried = std::fs::read_to_string(dir.join("src/hello.rs")).expect("the slice's module");
        assert!(carried.contains("reworked"), "this round's edits stay where the failure left them, and never fold into the attempt");
    }

    #[test]
    #[validates(spec::LidRsReworksIsOneMoreThanTheReplacedCommitsValueAndZeroWhenNothingIsReplaced)]
    fn lid_rs_reworks_is_one_more_than_the_replaced_commits_value_and_zero_when_nothing_is_replaced() {
        assert_eq!(Replaced::next_reworks(None), 0, "a first attempt replaces nothing");
        let third_attempt = fixture::replaced("c0ffee", 3, "phase 3: skeleton for hello", &["first", "second"], 1);
        assert_eq!(Replaced::next_reworks(Some(&third_attempt)), 2, "one more than the value the replaced commit carries");
        // A phase commit made before the trailer existed carries no
        // `Lid-Rs-Reworks` line, and `Replaced::of` reads that absence as
        // zero — which is what lets those commits be reworked at all.
        let of_its_day = fixture::trailer_block(3, "first", 0).replace("Lid-Rs-Reworks: 0\n", "");
        let tip = Tip { hash: "decaf0".to_string(), subject: "phase 3: skeleton for hello".to_string(), body: of_its_day };
        let record = Replaced::of(tip).expect("the record of a commit of its day");
        assert_eq!((record.reworks, Replaced::next_reworks(Some(&record))), (0, 1), "an absent line is zero, and the commit replacing it is the first rework");
    }

    #[test]
    #[validates(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
    fn a_compile_time_slice_needs_the_humans_acceptance() {
        // A proc-macro crate naming a usable companion, so the slice's crates
        // resolve, whose document is at its crate root and which carries no
        // acceptance. The verdict path — not the gate called on its own,
        // which the test below covers — reaches the acceptance gate and names
        // the file whole, so the human is asked for a path and not for a
        // convention. The shape is built here rather than read off this
        // workspace's own `lid-rs-macros`: a test that reads the tree it runs
        // in asserts whatever that tree happens to be, and passes only until
        // a Phase 1 commits the acceptance file.
        let owner = format!("{}{}", fixture::PROC_MACRO_LIB, fixture::companion_setting("app"));
        let (dir, project) = fixture::two_member_workspace("compile-time-acceptance", &owner, "");
        std::fs::write(dir.join("owner/src/lld.md"), "# owner\n\nThe owner slice.\n").expect("the document, at the crate root");
        assert!(!dir.join("owner/src/compile-time-accepted").exists(), "the fixture carries no acceptance");
        let input = fixture::tool_input("m", "Edit", &dir.join("owner/src/lib.rs"));
        let verdict = edit_verdict_for(&project, Phase::Seven, "owner", &input).expect("hook");
        assert!(refuses(&verdict, "owner/src/compile-time-accepted"), "{verdict:?}");
    }

    #[test]
    #[validates(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
    fn the_refusal_names_the_acceptance_where_the_layout_puts_it() {
        // A compile-time slice whose document has moved beside its code: the
        // acceptance moved with it, so the refusal asks the human for the
        // file the gate will then read. Naming the abandoned form would ask
        // for a file whose presence accepts nothing, and every edit to the
        // slice would stay refused after the human had committed it.
        let (dir, _) = fixture::copy("acceptance-refusal");
        std::fs::write(dir.join("build.rs"), "fn main() {}\n").expect("build.rs");
        std::fs::create_dir_all(dir.join("src/hello")).expect("the slice's directory");
        std::fs::write(dir.join("src/hello/lld.md"), "# hello\n\nThe hello slice.\n").expect("the document, beside the code");
        let project = Project::load_graph_at(&dir.join("Cargo.toml")).expect("metadata");
        let reason = acceptance_gate(&project, &dir, "hello").expect("the gate").expect("a compile-time slice with no acceptance");
        assert!(reason.contains("src/hello/compile-time-accepted"), "{reason}");
        assert!(!reason.contains("docs/intent"), "the path named is the one this tree holds, not the form the migration left: {reason}");
        std::fs::write(dir.join("src/hello/compile-time-accepted"), "").expect("accept, beside the code");
        assert_eq!(acceptance_gate(&project, &dir, "hello").expect("the gate"), None, "an accepted slice's edits are the path policy's to judge");
    }

    /// The key a proc-macro crate names its companion under, as a refusal
    /// must name it.
    const COMPANION_KEY: &str = "[package.metadata.lid_rs] companion";

    /// The pre-tool verdict for agent `k` editing `relative` in the scratch
    /// workspace, on the slice `m`.
    fn edit_verdict_in(dir: &Path, project: &Project, phase: Phase, relative: &str) -> HookVerdict {
        edit_verdict_for(project, phase, "m", &fixture::tool_input("k", "Edit", &dir.join(relative))).expect("hook")
    }

    #[test]
    #[validates(spec::AProcMacroCrateNamingNoCompanionRefusesEveryEdit)]
    fn a_proc_macro_crate_naming_no_companion_refuses_every_edit() {
        let (dir, project) = fixture::two_member_workspace("companion-none", fixture::PROC_MACRO_LIB, "");
        // The paths each phase's own table admits are refused all the same.
        let spec = edit_verdict_in(&dir, &project, Phase::Two, "owner/src/spec/m.rs");
        assert!(refuses(&spec, COMPANION_KEY), "{spec:?}");
        let module = edit_verdict_in(&dir, &project, Phase::Seven, "owner/src/m.rs");
        assert!(refuses(&module, COMPANION_KEY), "{module:?}");
        assert_eq!(tally::load(&project, "k").expect("tally").policy_refusals, 2, "a policy refusal like any other");
    }

    #[test]
    #[validates(spec::ACompanionThatIsAProcMacroCrateRefusesEveryEdit)]
    fn a_companion_that_is_a_proc_macro_crate_refuses_every_edit() {
        let owner = format!("{}{}", fixture::PROC_MACRO_LIB, fixture::companion_setting("app"));
        let (dir, project) = fixture::two_member_workspace("companion-proc-macro", &owner, fixture::PROC_MACRO_LIB);
        let verdict = edit_verdict_in(&dir, &project, Phase::Two, "app/src/spec/m.rs");
        assert!(refuses(&verdict, COMPANION_KEY) && refuses(&verdict, "app"), "{verdict:?}");
        assert!(refuses(&edit_verdict_in(&dir, &project, Phase::Five, "owner/src/m.rs"), COMPANION_KEY));
    }

    #[test]
    #[validates(spec::ACompanionThatIsNotAWorkspaceMemberRefusesEveryEdit)]
    fn a_companion_that_is_not_a_workspace_member_refuses_every_edit() {
        let owner = format!("{}{}", fixture::PROC_MACRO_LIB, fixture::companion_setting("nowhere"));
        let (dir, project) = fixture::two_member_workspace("companion-not-a-member", &owner, "");
        let verdict = edit_verdict_in(&dir, &project, Phase::Five, "owner/src/m.rs");
        assert!(refuses(&verdict, COMPANION_KEY) && refuses(&verdict, "nowhere"), "{verdict:?}");
        assert!(refuses(&edit_verdict_in(&dir, &project, Phase::Two, "owner/src/spec/m.rs"), COMPANION_KEY));
    }

    /// A tree the check rejects, in the one file the editing set admits, so a
    /// stop that reaches its check is refused with the compiler's own words
    /// and a stop that never reaches one is not.
    fn a_slice_the_check_rejects(dir: &Path) {
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice.\n\n/// Greets.\npub fn greet() -> u32 {\n    \"hello\"\n}\n").expect("write");
    }

    #[test]
    #[validates(spec::APhaseSevenStopActsOnThePollsAnswerWhileEveryOtherPhaseChecksInline)]
    fn a_phase_seven_stop_acts_on_the_polls_answer_while_every_other_phase_checks_inline() {
        let (dir, project) = fixture::versioned("acts-on-the-poll");
        a_slice_the_check_rejects(&dir);
        let before = fixture::head(&dir);
        // Every phase but the seventh runs its check here and blocks on it.
        let three = hook_stop(&project, Phase::Three, &fixture::stop_input("i", "```commit\nphase 3: skeleton for hello\n```\n")).expect("hook");
        assert!(refuses(&three, "E0308"), "the inline check ran, and its output is the refusal: {three:?}");
        // The seventh acts on what the poll answers instead — asked before
        // `after_undo`, and so before the check that phase no longer runs here.
        let seven = hook_stop(&project, Phase::Seven, &fixture::stop_input("i", "```commit\nphase 7: 0.1.1: hello gated\n```\n")).expect("hook");
        assert_eq!(seven, HookVerdict::Allow, "no verdict had been reached, so the stop ends pending rather than on a check of its own: {seven:?}");
        assert_eq!(fixture::head(&dir), before, "and nothing is committed on a gate that has not answered");
    }

    #[test]
    #[validates(spec::TheStopCheckEventIsTalliedAtThePollThatSettlesAndAtNoOther)]
    fn the_stop_check_event_is_tallied_at_the_poll_that_settles_and_at_no_other() {
        let (_dir, project) = fixture::copy("poll-tally");
        let plan = CommitPlan::new(&project, Phase::Seven).expect("the plan");
        let key = gate_job::key(&project, Phase::Seven, &plan.crates.slice, &plan.crates).expect("the key the stop would poll under");
        // A verdict read is a check that ran to one.
        settled_or_pending(&project, &fixture::stop_input("settled", ""), &plan, &key, GatePoll::Done(Ok(()))).expect("a settled pass goes on to the staging");
        assert_eq!(tally::load(&project, "settled").expect("tally").stop_checks, 1, "the check ran to a finished verdict");
        // A job just started, or one still running, is no verdict at all.
        for (agent, poll) in [("started", GatePoll::Started), ("running", GatePoll::Running)] {
            settled_or_pending(&project, &fixture::stop_input(agent, ""), &plan, &key, poll).expect("the key the pending ending carries");
            assert_eq!(tally::load(&project, agent).expect("tally").stop_checks, 0, "nothing ran to a verdict, so nothing is tallied as a check");
        }
        // And a settled failure is a verdict like any other.
        let failing = GatePoll::Done(Err("Mutants failed: 16 mutant(s) survived their validating tests".to_string()));
        settled_or_pending(&project, &fixture::stop_input("failed", ""), &plan, &key, failing).expect_err("a settled failure is the refusal");
        assert_eq!(tally::load(&project, "failed").expect("tally").stop_checks, 1, "which `Lid-Rs-Checks` counts as the check it was");
    }

    #[test]
    #[validates(spec::AStartedOrRunningPollEndsTheStopPendingWithTheTipPutBack, spec::APendingEndingIsAllowedAndTalliedAsNeitherACheckNorARefusal)]
    fn a_started_or_running_poll_ends_the_stop_pending_with_the_tip_put_back() {
        let (dir, project) = fixture::versioned("poll-pending");
        let plan = CommitPlan::new(&project, Phase::Seven).expect("the plan");
        let key = gate_job::key(&project, Phase::Seven, "hello", &plan.crates).expect("the key");
        for poll in [GatePoll::Started, GatePoll::Running] {
            let pending = settled_or_pending(&project, &fixture::stop_input("p", ""), &plan, &key, poll).expect("the pending ending");
            assert_eq!(pending, DetachedCheck::Pending(key.clone()), "the key of the job that will answer, which the ending carries");
        }
        // The tip a reviewer rejected, and a second round of work over it: the
        // stop undoes that tip before it asks the gate, and a gate that has not
        // answered must leave the branch exactly as the stop found it.
        let attempt = fixture::commit_with_body(&dir, "phase 7: 0.1.1: hello gated", &fixture::trailer_block(7, "first", 0));
        let (message, commits) = (fixture::message(&dir), fixture::commits(&dir));
        a_slice_the_check_rejects(&dir);
        let verdict = hook_stop(&project, Phase::Seven, &fixture::stop_input("p", "```commit\nphase 7: 0.1.1: hello gated\n```\n")).expect("hook");
        assert_eq!(verdict, HookVerdict::Allow, "the agent proposed a commit and nothing was decided against it: {verdict:?}");
        assert_eq!(fixture::commits(&dir), commits, "nothing committed, and nothing stacked");
        assert_ne!(fixture::head(&dir), attempt, "the undone attempt is back under a new hash");
        assert_eq!(fixture::message(&dir), message, "carrying the record the poll that finally settles will add to");
        let tally = tally::load(&project, "p").expect("tally");
        assert_eq!((tally.stop_checks, tally.stop_refusals), (0, 0), "and no refusal is spent on a gate that has not answered, nor any check counted");
    }

    #[test]
    #[validates(spec::ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded)]
    fn a_settled_result_is_deleted_only_after_the_commit_it_passed_has_landed() {
        let (dir, project) = fixture::versioned("consume-settled");
        // A gate that has already answered `Done(Ok(()))`, filed under the key
        // this stop computes for itself: the poll settles from that file
        // rather than from a run, and the stop goes on to the commit the
        // verdict lets through.
        let (version, key) = fixture::a_settled_phase_seven_gate(&project);
        let result = gate_job::result_path(&project, &key).expect("the result path");
        assert!(result.exists(), "the verdict is on disk, where the poll reads it");
        let before = fixture::head(&dir);
        let message = format!("```commit\nphase 7: {version}: hello gated\n```\n");
        let verdict = hook_stop(&project, Phase::Seven, &fixture::stop_input("c", &message)).expect("hook");
        assert_eq!(verdict, HookVerdict::Allow, "the settled pass let the stop through: {verdict:?}");
        assert_ne!(fixture::head(&dir), before, "and the commit it let through has landed");
        // Only now is the result spent: the commit stands, so the verdict that
        // let it through is gone. A later stop over an unchanged tree that
        // keeps the identical subject is `already_committed`'s own repeat now
        // — it never recomputes this key at all, answering `Committed` with
        // the tip's own hash straight from `replaced_tip`. Only a later stop
        // asking for a genuinely different subject recomputes this identical
        // key, finds nothing written, and runs a gate of its own.
        assert!(!result.exists(), "the result is deleted once the commit it passed has landed: {}", result.display());
        assert_eq!(gate_job::finished(&project, &key).expect("read"), None, "so that identical key settles no second stop");
    }

    /// How many entries `git reflog HEAD` holds in `dir`: the discriminator a
    /// repeated stop must leave unmoved and the ordinary path must grow, since
    /// two commits made within the same wall-clock second can share `HEAD`'s
    /// own hash even though one replaced the other.
    fn reflog_len(dir: &Path) -> usize {
        let out = std::process::Command::new("git").args(["reflog", "HEAD"]).current_dir(dir).output().expect("git");
        String::from_utf8_lossy(&out.stdout).lines().count()
    }

    /// `git status --porcelain` in `dir`, whole: what a call that must stage
    /// nothing is held to before and after.
    fn porcelain(dir: &Path) -> String {
        let out = std::process::Command::new("git").args(["status", "--porcelain"]).current_dir(dir).output().expect("git");
        String::from_utf8_lossy(&out.stdout).to_string()
    }

    /// The pid of a process that has run and been reaped: dead, and not
    /// handed to anything else while this test runs — the shape `gate_job`'s
    /// own `a_dead_pid()` (`gate_job.rs:913`) uses, copied here since that one
    /// is private to a different module's own test mod.
    fn a_dead_pid() -> u32 {
        let mut child = std::process::Command::new("git").arg("--version").stdout(std::process::Stdio::null()).spawn().expect("git");
        let pid = child.id();
        child.wait().expect("git exits");
        pid
    }

    #[test]
    #[validates(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
    fn a_repeated_phase_seven_stop_ends_with_committed_at_once_with_no_undo_no_poll_no_restore() {
        let (dir, project) = fixture::versioned("repeat-no-op");
        let (version, _key) = fixture::a_settled_phase_seven_gate(&project);
        let message = format!("```commit\nphase 7: {version}: hello gated\n```\n");
        let first = hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &message)).expect("hook");
        assert_eq!(first, HookVerdict::Allow, "the settled gate lands the first commit: {first:?}");
        let (head_after_first, reflog_after_first) = (fixture::head(&dir), reflog_len(&dir));
        // The repeat: the identical message over the identical, unchanged
        // tree — no undo, no poll, no restore.
        let repeat = hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &message)).expect("hook");
        assert_eq!(repeat, HookVerdict::Allow, "a repeat still allows the stop: {repeat:?}");
        assert_eq!(fixture::head(&dir), head_after_first, "HEAD is unchanged by the repeat");
        assert_eq!(reflog_len(&dir), reflog_after_first, "and its reflog did not grow: no undo, no restore");
    }

    #[test]
    #[validates(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
    fn a_repeated_phase_seven_stop_ends_with_committed_at_once_with_no_undo_no_poll_no_restore_without_a_record_naming_the_parent() {
        // The running record no longer names this tip's own parent as its
        // key's head, so condition 4 fails and the ordinary path runs.
        // Rewriting the key rather than deleting the record keeps its pid —
        // the fixture's own, still alive — so the poll finds a *foreign*
        // record and refuses through `contest` rather than spawning a real
        // child via `gate_job::start`.
        let (dir, project) = fixture::versioned("repeat-no-op-foreign-record");
        let (version, _key) = fixture::a_settled_phase_seven_gate(&project);
        let message = format!("```commit\nphase 7: {version}: hello gated\n```\n");
        let landed = hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &message)).expect("hook");
        assert_eq!(landed, HookVerdict::Allow, "the settled gate lands the first commit: {landed:?}");
        let record = gate_job::read_record(&project, "hello").expect("read").expect("the record kept by consume");
        let gate_job::JobRecord::Running { key, pid, version_files } = record;
        let foreign = JobKey { head: format!("{}-not-this-tips-parent", key.head), ..key };
        gate_job::write_record(&project, "hello", &gate_job::JobRecord::Running { key: foreign, pid, version_files }).expect("write");
        let reflog_before = reflog_len(&dir);
        let no_match = hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &message)).expect("hook");
        assert!(refuses(&no_match, "already running in this checkout under another key"), "condition 4 without a matching record must not no-op: {no_match:?}");
        assert!(reflog_len(&dir) > reflog_before, "the undo and the restore both ran");
    }

    #[test]
    #[validates(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
    fn a_repeated_phase_seven_stop_ends_with_committed_at_once_with_no_undo_no_poll_no_restore_under_a_dead_pid() {
        let (dir, project) = fixture::versioned("repeat-dead-pid");
        let (version, key) = fixture::a_settled_phase_seven_gate(&project);
        let message = format!("```commit\nphase 7: {version}: hello gated\n```\n");
        let landed = hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &message)).expect("hook");
        assert_eq!(landed, HookVerdict::Allow, "the settled gate lands the first commit: {landed:?}");
        let log_path = gate_job::job_log_path(&project, &key).expect("the log path");
        let recognisable = b"the first job's own long gate, standing in for it".to_vec();
        std::fs::write(&log_path, &recognisable).expect("write");
        let record = gate_job::read_record(&project, "hello").expect("read").expect("the record kept by consume");
        let gate_job::JobRecord::Running { key: recorded_key, version_files, .. } = record;
        let dead = a_dead_pid();
        gate_job::write_record(&project, "hello", &gate_job::JobRecord::Running { key: recorded_key, pid: dead, version_files }).expect("write");
        let reflog_before = reflog_len(&dir);
        let repeat = hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &message)).expect("hook");
        // Unconditional: under a mutant that makes `already_committed`
        // answer `Ok(None)` regardless of the record, this repeat reaches
        // `restart_or_running`'s dead-pid path and `start` spawns a real,
        // unwaited child under this key — found and killed here, before any
        // assertion below can fail and skip past it.
        if let Ok(Some(gate_job::JobRecord::Running { pid, .. })) = gate_job::read_record(&project, "hello")
            && pid != dead
        {
            let _ = std::process::Command::new("kill").arg(pid.to_string()).status();
        }
        assert_eq!(repeat, HookVerdict::Allow, "a repeat still allows the stop: {repeat:?}");
        assert_eq!(std::fs::read(&log_path).expect("log"), recognisable, "the settled job's own log is untouched by a no-op");
        assert_eq!(reflog_len(&dir), reflog_before, "no undo, no restore");
    }

    #[test]
    #[validates(spec::ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged)]
    fn a_dirty_checkout_makes_already_committed_answer_none_with_nothing_staged() {
        let (dir, project) = fixture::versioned("already-committed-dirty");
        let (version, _key) = fixture::a_settled_phase_seven_gate(&project);
        let subject = format!("phase 7: {version}: hello gated");
        let landed = hook_stop(&project, Phase::Seven, &fixture::stop_input("c", &format!("```commit\n{subject}\n```\n"))).expect("hook");
        assert_eq!(landed, HookVerdict::Allow, "the settled gate lands the first commit: {landed:?}");
        let replaced = replaced_tip(&project, Phase::Seven).expect("git").expect("the tip this checkout's own gate job just committed");
        let before = porcelain(&dir);
        assert_eq!(
            already_committed(&project, Some(&replaced), &subject, "hello").expect("clean"),
            Some(replaced.commit.hash.clone()),
            "a clean checkout with the tip's own subject is the repeat"
        );
        assert_eq!(porcelain(&dir), before, "nothing staged by the clean-checkout reading");
        std::fs::write(dir.join("stray.txt"), "x").expect("write");
        let dirty = porcelain(&dir);
        assert_eq!(already_committed(&project, Some(&replaced), &subject, "hello").expect("dirty"), None, "one untracked stray file is no longer exactly clean");
        assert_eq!(porcelain(&dir), dirty, "nothing staged by the dirty-checkout reading either, the stray file present in both readings of it");
    }

    #[test]
    #[validates(spec::AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt)]
    fn a_reworked_phase_replaces_its_commit_rather_than_stacking_a_second_unless_the_stop_only_repeats_it_on_a_differing_subject() {
        let (dir, project) = fixture::versioned("rework-repoint-subject");
        let (version, _key) = fixture::a_settled_phase_seven_gate(&project);
        let landed = hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &format!("```commit\nphase 7: {version}: hello gated\n```\n"))).expect("hook");
        assert_eq!(landed, HookVerdict::Allow, "the settled gate lands the first commit: {landed:?}");
        let reflog_before = reflog_len(&dir);
        // The same version — a different one is refused by
        // `subject_version_matches` before this guard is ever reached — but
        // a different description: not the repeat `already_committed`
        // answers, so the ordinary path runs. Nothing on disk differs from
        // the key the settled gate's own record still names, so the poll
        // finds that record alive and answers `Running`: the undo ran, the
        // tip was put back by `restore_tip`, and the stop ends pending on
        // the gate rather than landing the reworded message outright.
        let reworked =
            hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &format!("```commit\nphase 7: {version}: hello gated, reworded\n```\n"))).expect("hook");
        assert_eq!(reworked, HookVerdict::Allow, "{reworked:?}");
        assert!(reflog_len(&dir) > reflog_before, "the undo ran, over a tip that is not the repeat");
    }

    #[test]
    #[validates(spec::AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt)]
    fn a_reworked_phase_replaces_its_commit_rather_than_stacking_a_second_unless_the_stop_only_repeats_it_over_a_dirty_checkout() {
        let (dir, project) = fixture::versioned("rework-repoint-dirty");
        let (version, _key) = fixture::a_settled_phase_seven_gate(&project);
        let message = format!("```commit\nphase 7: {version}: hello gated\n```\n");
        let landed = hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &message)).expect("hook");
        assert_eq!(landed, HookVerdict::Allow, "the settled gate lands the first commit: {landed:?}");
        // The record the settled gate left is untouched — `consume` deletes
        // only the result, never the record — so its key still names this
        // tip's own parent and its pid is still the fixture's own, live one:
        // the *only* failing condition here is the checkout no longer being
        // exactly clean. One file outside the editing set, uncommitted, over
        // the identical message: `fingerprint` hashes only the editing set
        // (`src/hello.rs`, `src/hello`), so this stray file never moves the
        // key the ordinary path recomputes after the undo, and it lands on
        // the identical key the record already names.
        std::fs::write(dir.join("README.md"), "stray\n").expect("write");
        let reflog_before = reflog_len(&dir);
        let repeat = hook_stop(&project, Phase::Seven, &fixture::stop_input("r", &message)).expect("hook");
        // The matching key's own record carries a live pid — `settle` finds
        // no result (`consume` spent it) and `restart_or_running` answers
        // `Running` rather than starting a fresh job — so the poll ends the
        // stop pending, `restore_tip` puts the tip back, and the verdict is
        // `Allow` exactly as a genuine no-op's is. The reflog is what tells
        // them apart: a no-op leaves it untouched, and this — the ordinary
        // path, undo then restore — grows it.
        assert_eq!(repeat, HookVerdict::Allow, "a dirty checkout is not the repeat, so the ordinary path runs: {repeat:?}");
        assert!(reflog_len(&dir) > reflog_before, "the undo and the restore both ran");
    }

    #[test]
    #[validates(spec::ADoneErrReachesRefusalForThroughTheBoundedStandIn)]
    fn a_done_err_reaches_refusal_for_through_the_bounded_stand_in() {
        let (_dir, project) = fixture::copy("poll-refusal");
        let plan = CommitPlan::new(&project, Phase::Seven).expect("the plan");
        let head = "the first thing the failing step wrote";
        let capture = format!("Mutants failed: {head}\n{}\n16 mutant(s) survived their validating tests\n", "filler ".repeat(4000));
        let poll = GatePoll::Done(Err(capture.clone()));
        let key = gate_job::key(&project, Phase::Seven, &plan.crates.slice, &plan.crates).expect("the key the stop would poll under");
        let refusal = String::from(settled_or_pending(&project, &fixture::stop_input("b", ""), &plan, &key, poll).expect_err("a settled failure is the refusal"));
        assert!(refusal.contains("16 mutant(s) survived"), "the stand-in's kept tail, which names the check that fired: {refusal}");
        assert!(!refusal.contains(head), "and never the raw capture, which the result file holds whole at an address the stand-in names");
        assert!(refusal.len() < capture.len(), "bounded however large the failing step's own output is");
    }

    #[test]
    #[validates(spec::ASynchronousChecksFailureReachesRefusalForThroughTheKeylessBound)]
    fn a_synchronous_checks_failure_reaches_refusal_for_through_the_keyless_bound() {
        let workspace = fixture::workspace();
        let crates = SliceCrates { slice: "phase".to_string(), own: PathBuf::from(env!("CARGO_MANIFEST_DIR")), companion: None };
        // The capture a failing `phase-check <n>` hands over, built here rather
        // than taken from a real subprocess: this leaf exists so a fixture has a
        // seam to drive the bound through, exactly as `poll_refusal` above is
        // driven with an `output` rather than a detached child of its own.
        let first = "error[E0308]: mismatched types";
        let buried = "the-error-no-keyless-bound-keeps";
        let filler = "filler ".repeat(2000);
        let capture = format!("{first}\n{filler}\n{buried}\n{filler}\nerror: could not compile `app` (lib) due to 400 previous errors\n");
        let refusal = synchronous_refusal(&workspace, Phase::Three, &crates, &capture);
        assert_eq!(refusal, refusal_for(&workspace, Phase::Three, &crates, &gate_job::bounded_text(&capture)), "the refusal composed from the bounded capture");
        assert!(refusal.contains(first), "carrying the first error, which is the line a compile break is read from: {refusal}");
        assert!(!refusal.contains(buried), "and never the capture whole, which no key here can spill to a file");
        assert!(refusal.len() < capture.len(), "bounded however large the inline check's own output is: {} bytes of {}", refusal.len(), capture.len());
    }

    #[test]
    #[validates(spec::AnAbsentJobKeyRunsTheCheckInlineAndAPresentOneRunsTheJob)]
    fn an_absent_job_key_runs_the_check_inline_and_a_present_one_runs_the_job() {
        // Absent — a human's or CI's own call: `check` runs in this process and
        // this call blocks on it, so a step of the plan is what answers.
        let inline = String::from(run(&strings(&["1", "--slice", "no-slice-of-this-workspace"])).expect_err("the check ran here"));
        assert!(inline.contains("LldChecks"), "a step of the phase's own plan: {inline}");
        // Present — the flag only `gate_job::start` sets: the job runs instead,
        // and one whose key the tree cannot match runs no step of any plan.
        let given = "a hash this tree cannot key to";
        let job = String::from(run(&strings(&["7", "--slice", "phase", "--job-key", given])).expect_err("the tree no longer keys to the job this names"));
        assert!(job.contains(given), "the job's own answer, naming the hash it was given: {job}");
        assert!(!job.contains("failed:"), "and no step of the gate ran: {job}");
    }

    #[test]
    #[validates(spec::StatusLineAnswersEveryGateStatusItsOwnLineAndOnlyADoneFailureExitsNonZero)]
    fn status_line_answers_every_gate_status_its_own_line_and_only_a_done_failure_exits_non_zero() {
        // A key built here rather than read from a checkout: the door is pure,
        // so a blocking attempt is five fields and no job ever runs.
        let blocking = JobKey {
            checkout: PathBuf::from("/another/checkout"),
            head: "another tip".to_string(),
            base: "a base".to_string(),
            slice: "hello".to_string(),
            fingerprint: "another tree".to_string(),
        };
        // The four statuses this door reports without failing. Which words each
        // answers with is the door's own wording, which a caller may reword;
        // that no two of them read alike is the claim, since a caller waits on
        // one and stops waiting on another.
        let reported = [GateStatus::NoJob, GateStatus::Running, GateStatus::Foreign(blocking.clone()), GateStatus::Done(Ok(()))];
        let lines: Vec<String> = reported
            .iter()
            .map(|status| status_line(status).expect("no status but a finished failure is a failure of this door's own"))
            .collect();
        for (at, line) in lines.iter().enumerate() {
            assert!(!lines[at + 1..].contains(line), "{:?} and a later status both answer `{line}`", reported[at]);
        }
        // And the foreign line names *that* key: a line that did not would read
        // the same whichever attempt is holding the slice, which is the one
        // thing the caller of a `Foreign` read has to learn.
        let blocked = &lines[2];
        let elsewhere = [
            JobKey { checkout: blocking.checkout.join("elsewhere"), ..blocking.clone() },
            JobKey { head: format!("{} moved", blocking.head), ..blocking.clone() },
            JobKey { base: format!("{} moved", blocking.base), ..blocking.clone() },
            JobKey { slice: format!("{}-again", blocking.slice), ..blocking.clone() },
            JobKey { fingerprint: format!("{} edited", blocking.fingerprint), ..blocking.clone() },
        ];
        for other in elsewhere {
            let line = status_line(&GateStatus::Foreign(other.clone())).expect("a live job under another key is nothing to fail over");
            assert_ne!(&line, blocked, "a foreign line that does not move with the key it carries is naming no key: {other:?}");
        }
        // The one status this door cannot report as a pass. `report_status`
        // hands this `Err` straight on, so the exit status an orchestrating
        // session reads is non-zero exactly here — carrying what the failing
        // step wrote, not a word about it.
        let output = "Mutants failed: 16 mutant(s) survived their validating tests";
        let failed = status_line(&GateStatus::Done(Err(output.to_string())));
        assert_eq!(failed.map_err(String::from), Err(output.to_string()), "this call's own `Err`, carrying the finished job's output unchanged");
    }
}

pub mod spec;
