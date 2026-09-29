//! The per-phase path policy (`docs/intent/phase/lld.md` § `hook pre-tool`):
//! which files a phase agent may write, where the slice's crate and its
//! companion are, and what kind of execution editing it entails.

use std::ops::Range;
use std::path::{Path, PathBuf};

use lid_rs::{Outcome, Traceable, implements};
use serde_json::{Map, Value};

use super::{Phase, PhaseError};
use crate::Foreign;
use crate::layout;
use crate::project::Project;
use super::spec;

/// What a tool call does, for the policy and the tally.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    /// `Edit`, `Write`, `MultiEdit`, `NotebookEdit`: subject to the policy.
    Edit,
    /// `Read`, `Grep`, `Glob`, `LSP`, and the workflow's `StructuredOutput`
    /// — the answer a `schema` forces, which reads and writes nothing:
    /// never refused.
    Observation,
    /// `Bash` and anything else that runs: absent from the agents' tools.
    Command,
}

/// The policy's answer for one target path.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Within the phase's allowed set.
    Allowed,
    /// Outside it, with the reason the agent is given.
    Refused(String),
}

/// A policy refusal that is not about one path — the slice's crates
/// themselves cannot be written in any phase — as distinct from a hook that
/// cannot decide, which is an error. The pre-tool hook maps it to a denied
/// edit like any other: tallied, quoting the discipline row.
///
/// The variant takes the type's own name, as the workspace's canaries do
/// (`CanaryStripped::CanaryStripped`), the precedent `Stop::Stop` already
/// follows. Its field is named, not positional, so a construction is a
/// struct literal and stays a leaf under the shape pass, where a tuple form
/// would read as a call.
#[derive(Debug, Clone, PartialEq, Eq, Outcome)]
pub enum Refusal {
    /// The one way the policy refuses: why, for the agent — what the policy
    /// found and the key it names.
    Refusal {
        /// Why, for the agent: what the policy found and the key it names.
        reason: String,
    },
}

/// Whether editing this slice executes the agent's code at compile time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionClass {
    /// Nothing the agent writes runs before Phase 5.
    Ordinary,
    /// The slice's crate has a `proc-macro` or `custom-build` target — named.
    CompileTime(String),
}

/// Which of a slice's crates a path is judged against — one table each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
pub enum Seat {
    /// The slice's own crate, whose manifest directory holds its LLD.
    Own,
    /// The companion a proc-macro crate's manifest names, where the slice's
    /// claims, its citing module, and its fixtures live.
    Companion,
}

/// The crates a phase may write for one slice, resolved once per hook call.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct SliceCrates {
    /// The slice, as the branch names it.
    pub slice: String,
    /// The slice's own crate.
    pub own: PathBuf,
    /// Its companion, when the slice's crate is a proc-macro crate.
    pub companion: Option<PathBuf>,
}

impl SliceCrates {
    /// The slice's crates: its own, and the companion its manifest names.
    /// The outer error is a hook that cannot decide — no package holds the
    /// slice's LLD; the inner is the policy's refusal of a proc-macro crate
    /// with no usable companion, which the pre-tool hook denies the edit
    /// with and the stop hook and `phase-check` fail with.
    pub fn resolve(project: &Project, slice: &str) -> Result<Result<Self, Refusal>, String> {
        let own = slice_crate(project, slice)?;
        Ok(companion(project, &own).map(|companion| Self { slice: slice.to_string(), own, companion }))
    }

    /// The crate that holds the slice's claims — where the red run diffs the
    /// spec file: the companion when there is one, else the slice's own.
    #[implements(spec::AProcMacroSlicesClaimsAreHeldByItsCompanion)]
    pub fn claims_crate(&self) -> &Path {
        self.companion.as_deref().unwrap_or(&self.own)
    }

    /// The seat that holds the slice's claims: `Seat::Companion` when there is
    /// one, else `Seat::Own` — the same has-a-companion decision `claims_crate`
    /// already answers as a `Path`, answered here as the `Seat`
    /// `seat_claims`/`seat_code` key on, so `policy::claims_file` needs no
    /// second reading of it.
    #[implements(spec::AProcMacroSlicesClaimsAreHeldByItsCompanion)]
    pub fn claims_seat(&self) -> Seat {
        match self.companion {
            Some(_) => Seat::Companion,
            None => Seat::Own,
        }
    }

    /// The seats a phase writes in, each with its crate: the slice's own,
    /// then the companion when there is one — the order the stop stages and
    /// the integrity check filters in.
    #[implements(spec::TheStopStagesBothCratesStagedPaths, spec::IntegrityFiltersAgainstBothCratesStagedPaths)]
    pub fn seats(&self) -> Vec<(Seat, &Path)> {
        std::iter::once((Seat::Own, self.own.as_path()))
            .chain(self.companion.as_deref().map(|companion| (Seat::Companion, companion)))
            .collect()
    }

    /// The seat a target lies under, with the target relative to that seat's
    /// crate (`within_crate`, tried for the own crate and then the
    /// companion); none when the target has a parent component or lies under
    /// neither, which is refused before any table is consulted.
    #[implements(spec::PathsOutsideTheSlicesCratesAreRefusedBeforeThePolicy, spec::APathUnderTheCompanionIsJudgedByTheCompanionsTable)]
    pub fn seat_of(&self, target: &Path) -> Option<(Seat, PathBuf)> {
        within_crate(&self.own, target)
            .map(|relative| (Seat::Own, relative))
            .or_else(|| self.companion.as_deref().and_then(|companion| within_crate(companion, target)).map(|relative| (Seat::Companion, relative)))
    }
}

/// The kind of a tool by its name.
pub fn kind_of(tool_name: &str) -> ToolKind {
    match tool_name {
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => ToolKind::Edit,
        "Read" | "Grep" | "Glob" | "LSP" | "StructuredOutput" => ToolKind::Observation,
        _ => ToolKind::Command,
    }
}

/// The slice's crate: the workspace package whose manifest directory holds
/// the slice's document, in whichever layout that package keeps it — the
/// `docs/intent/<slice>/lld.md` it has not moved, or the `lld.md` beside the
/// code of the module or the crate named for the slice once it has. A tree
/// with some slices moved and some not is the migration's normal state, and
/// the policy answers for a slice in either.
///
/// Which package that is is the layout slice's question, and this asks it:
/// `layout::own_crate` is the one place the shapes a slice's directory can
/// have are told apart, and a second reading of the tree here would be that
/// decision in two places — the layout would then move for one caller and not
/// for the other, on exactly the mixed tree the migration presents. The
/// refusal is that door's too, so an operator reads one sentence whichever
/// resolver refused, and it names both forms the document was looked for in
/// rather than only the old one.
#[implements(spec::TheSlicesCrateIsTheOneHoldingItsLld)]
pub fn slice_crate(project: &Project, slice: &str) -> Result<PathBuf, PhaseError> {
    layout::own_crate(project, slice).map_err(PhaseError::from)
}

/// The `[package.metadata.lid_rs]` key that names a proc-macro crate's
/// companion.
const COMPANION_KEY: &str = "companion";

/// The companion the slice's crate names, when it is a proc-macro crate —
/// all from the metadata document, never by parsing the manifest. None for
/// an ordinary crate, whatever its metadata carries; for a proc-macro crate,
/// the member its key names, or the refusal for a key that names none, a
/// package that is not a member, or one that is itself a proc-macro crate.
#[implements(spec::AnOrdinaryCrateHasNoCompanion)]
pub fn companion(project: &Project, crate_root: &Path) -> Result<Option<PathBuf>, Refusal> {
    if is_proc_macro(project, crate_root) { named_companion(project, crate_root).map(Some) } else { Ok(None) }
}

/// A proc-macro crate's companion: the package its
/// `[package.metadata.lid_rs] companion` setting names
/// (`Project::package_setting_at`), or the refusal for a crate that names
/// none — no phase of such a slice can produce a claim.
#[implements(spec::TheCompanionIsTheMemberTheProcMacroCratesMetadataNames, spec::AProcMacroCrateNamingNoCompanionRefusesEveryEdit)]
fn named_companion(project: &Project, crate_root: &Path) -> Result<PathBuf, Refusal> {
    match project.package_setting_at(crate_root, COMPANION_KEY) {
        None => Err(companion_refusal("names no package")),
        Some(name) => member_companion(project, &name),
    }
}

/// The named companion as a workspace member: its manifest directory
/// (`Project::member_dir_named`), or the refusal for a name that is not a
/// member's.
#[implements(spec::TheCompanionIsTheMemberTheProcMacroCratesMetadataNames, spec::ACompanionThatIsNotAWorkspaceMemberRefusesEveryEdit)]
fn member_companion(project: &Project, name: &str) -> Result<PathBuf, Refusal> {
    match project.member_dir_named(name) {
        None => Err(companion_refusal(&format!("names `{name}`, which is not a workspace member"))),
        Some(dir) => usable_companion(project, name, dir),
    }
}

/// The member as a companion that can hold claims: its directory, or the
/// refusal for a member that is itself a proc-macro crate.
#[implements(spec::ACompanionThatIsAProcMacroCrateRefusesEveryEdit)]
fn usable_companion(project: &Project, name: &str, dir: PathBuf) -> Result<PathBuf, Refusal> {
    if is_proc_macro(project, &dir) { Err(companion_refusal(&format!("names `{name}`, which is itself a proc-macro crate"))) } else { Ok(dir) }
}

/// Whether the crate at `crate_root` declares a `proc-macro` target
/// (`Project::target_kinds_at`) — the crate that registers no claim and can
/// cite none.
#[implements(spec::AnOrdinaryCrateHasNoCompanion, spec::ACompanionThatIsAProcMacroCrateRefusesEveryEdit)]
fn is_proc_macro(project: &Project, crate_root: &Path) -> bool {
    project.target_kinds_at(crate_root).iter().any(|kind| kind == "proc-macro")
}

/// The policy's refusal of a proc-macro crate without a usable companion:
/// names the key, `[package.metadata.lid_rs] companion`, what it does
/// (`what`), and why that refuses every edit — no phase of such a slice can
/// produce a claim.
#[implements(
    spec::AProcMacroCrateNamingNoCompanionRefusesEveryEdit,
    spec::ACompanionThatIsAProcMacroCrateRefusesEveryEdit,
    spec::ACompanionThatIsNotAWorkspaceMemberRefusesEveryEdit,
)]
fn companion_refusal(what: &str) -> Refusal {
    Refusal::Refusal {
        reason: format!(
            "`[package.metadata.lid_rs] {COMPANION_KEY}` {what}. The slice's crate is a proc-macro crate, which registers no claim and \
             can cite none, so no phase of this slice can produce a claim: every edit is refused until the manifest names a workspace \
             member that is not itself a proc-macro crate as the companion."
        ),
    }
}

/// The `metadata.lid_rs` key that declares a workspace's own gate steps.
const GATE_EXTRA_KEY: &str = "gate_extra";

/// The workspace's own gate steps, parsed from the node
/// `Project::setting_node` answers for `gate_extra` — the
/// `[workspace.metadata.lid_rs]` table's as `cargo metadata` reports it,
/// falling back to the root package's `[package.metadata.lid_rs]` as
/// `mutation_scope` is read, and never a manifest the tool parsed. One
/// decision over the shape of that answer: an absent key is the empty list,
/// so a workspace that configures nothing runs the floor and only the floor;
/// a list is its entries, each read by `extra_entry`, whose failure for an
/// entry that is not a non-empty list of strings is this one's; and a value
/// that is not a list at all — null, a boolean, a number, a string, a table —
/// fails the check naming `gate_extra` and what it found, since it is neither
/// an absent key nor an entry. The same two-sided shape `companion` has over
/// `package_setting_at`: the raw door implements no claim, and the reading
/// of the node is here.
///
/// `check` builds every phase's plan through here, so a value the tool cannot
/// read fails at whichever phase is running, before any step runs; the entries
/// are read in order and the first entry that cannot be read is the failure.
#[implements(
    spec::GateExtraIsReadFromTheMetadataCargoReportsNeverFromAManifest,
    spec::AnAbsentGateExtraIsTheEmptyListSoTheFloorAloneRuns,
    spec::AGateExtraThatIsNotAListFailsTheCheckNamingWhatItFound,
    spec::AGateExtraEntryThatIsNotANonEmptyListOfStringsFailsTheCheckNamingTheEntry,
)]
pub fn gate_extra(project: &Project) -> Result<Vec<Vec<String>>, PhaseError> {
    match project.setting_node(GATE_EXTRA_KEY) {
        None => Ok(Vec::new()),
        Some(Value::Array(entries)) => entries.iter().map(Foreign).map(extra_entry).collect(),
        Some(found @ (Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Object(_))) => {
            Err(format!("`{GATE_EXTRA_KEY}` must be a list of steps, each a list of strings; found {found}").into())
        }
    }
}

/// One entry of a configured `gate_extra` as the words of a command — a
/// non-empty list of strings, the first the program and the rest its
/// arguments — or the failure naming `gate_extra` and the entry it could not
/// read: an empty list, a bare string, a number among the words. A gate step
/// that cannot be read is never a gate step silently skipped.
#[implements(
    spec::GateExtraIsReadFromTheMetadataCargoReportsNeverFromAManifest,
    spec::AGateExtraEntryThatIsNotANonEmptyListOfStringsFailsTheCheckNamingTheEntry,
)]
fn extra_entry(value: Foreign<'_, Value>) -> Result<Vec<String>, PhaseError> {
    value
        .as_array()
        .filter(|words| !words.is_empty())
        .and_then(|words| words.iter().map(|word| word.as_str().map(str::to_string)).collect())
        .ok_or_else(|| format!("`{GATE_EXTRA_KEY}` holds an entry that is not a non-empty list of strings: {}", *value).into())
}

/// The `runtime` node `Project::setting_node` answers, as a table: an absent
/// node is the empty table, so a workspace that configures none reads every
/// runtime key as absent; a table is carried as written; any other node — a
/// string, a list, a number, a boolean, null — is refused naming `runtime` and
/// the value as written. The same three-way shape `shape_report::table_of`
/// has for `shape`.
#[implements(spec::AnAbsentRuntimeTableIsEmpty, spec::AWellFormedRuntimeTableIsCarriedAsWritten, spec::ARuntimeNodeThatIsNotATableIsRefused)]
pub fn runtime_table_of(node: Option<Foreign<'_, Value>>) -> Result<Map<String, Value>, PhaseError> {
    match node.as_deref() {
        None => Ok(Map::new()),
        Some(Value::Object(table)) => Ok(table.clone()),
        Some(written) => Err(format!("`{RUNTIME_KEY}` in [workspace.metadata.lid_rs] must be a table, found {written}").into()),
    }
}

/// The `metadata.lid_rs` key whose table carries the runtime settings.
const RUNTIME_KEY: &str = "runtime";

/// The `runtime` table's `min_inputs` entry: absent is `Ok(None)`, no
/// configured value, leaving the default to `lid_rs::validate::min_inputs_from`
/// so this crate carries no second copy of it; a positive integer is carried as
/// its decimal string; anything else — zero, a negative number, a string, a
/// float, a list — is refused naming `runtime.min_inputs` and the value as
/// written, since a floor of zero would pass check 24's count rule on a claim
/// no span ever reached.
#[implements(
    spec::AnAbsentMinInputsKeyAnswersNoConfiguredValue,
    spec::APositiveMinInputsSettingIsCarriedAsItsDecimalString,
    spec::AMinInputsSettingThatIsNotAPositiveIntegerIsRefusedNamingItsValue,
)]
pub fn min_inputs_setting(node: Option<Foreign<'_, Value>>) -> Result<Option<String>, PhaseError> {
    match node {
        None => Ok(None),
        Some(written) => written
            .as_u64()
            .filter(|floor| *floor >= 1)
            .map(|floor| Some(floor.to_string()))
            .ok_or_else(|| format!("`{RUNTIME_KEY}.{MIN_INPUTS_KEY}` must be a positive integer, found {}", *written).into()),
    }
}

/// The `runtime` table's key for check 24's floor on distinct inputs.
const MIN_INPUTS_KEY: &str = "min_inputs";

/// The variable the lib test child reads `min_inputs` from.
const MIN_INPUTS_VARIABLE: &str = "LID_RS_MIN_INPUTS";

/// The manifest's `min_inputs` as the environment entry the lib test steps
/// carry: `runtime_table_of(project.setting_node("runtime"))` then
/// `min_inputs_setting` over its `min_inputs` entry, always paired with the
/// literal `"LID_RS_MIN_INPUTS"` — `Some` when a value is configured, `None`
/// when none is. Answers data only; whether `None` sets or removes anything is
/// `with_environment`'s decision. Called from `run_step`'s `Step::Regen` /
/// `Step::LibTests` arm when those steps run, not eagerly from `check`.
#[implements(spec::AnAbsentMinInputsKeyPairsTheVariableNameWithNoValue, spec::TheMinInputsSettingIsPassedToStepRegenAndStepLibTests)]
pub fn min_inputs_env(project: &Project) -> Result<(&'static str, Option<String>), PhaseError> {
    let runtime = runtime_table_of(project.setting_node(RUNTIME_KEY).as_ref().map(Foreign))?;
    Ok((MIN_INPUTS_VARIABLE, min_inputs_setting(runtime.get(MIN_INPUTS_KEY).map(Foreign))?))
}

/// A crate's `src`: the directory a crate-root slice's code is, and the one
/// every module slice's directory sits under. It is named because the rule
/// below now turns on it — a slice's directory that *is* a crate's `src` has
/// no module file beside it to put in a row.
const CRATE_SRC: &str = "src";

/// Where a slice's code is in one crate: the directory a phase's rows name,
/// and the directories under it that are other slices' of that same crate.
///
/// One value, because the rule is one — a phase writes the slice's code,
/// which is what lies under the slice's directory and under no other slice's
/// directory in that crate. For a slice that is a module of its crate the
/// second half is empty and this is the directory the rows always carried.
/// For a crate-root slice the directory is its crate's `src`, which is where
/// that slice's code is and also where every module slice the crate holds
/// sits: `cargo-lid-rs` is such a slice and holds eight, so the directory
/// alone would hand its phases all eight, and the directory spelled from the
/// slice's name — which is what the policy did before — names a directory
/// holding none of its code at all, leaving Phases 5 and 7 nothing to write.
///
/// The two travel together so that they cannot come apart. `allowed_paths`
/// builds a row's entries from this value and `seat_verdict` judges the target
/// against the same one, as both did from the single `module_dir` before; a
/// directory taken from one door and a subtraction from another could be
/// passed without each other, and the half that goes missing is silently the
/// wider permission rather than a failure anything observes.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
pub struct SliceCode {
    /// The slice's directory, crate-relative.
    dir: PathBuf,
    /// The other slices' directories under it, crate-relative: empty unless
    /// the slice's directory is its crate's `src`.
    other_slices: Vec<PathBuf>,
}

impl SliceCode {
    /// The slice's code in its own crate: the layout's answer for the slice's
    /// directory, made crate-relative, and the other slices' directories that
    /// crate holds under it.
    ///
    /// This is the door the project is needed for, and the caller asks it once
    /// per hook call beside `layout::spec_file`, for the same reason: the
    /// policy holds no `Project` where it judges a path, so what the layout
    /// answers is resolved where the project is and threaded in.
    #[implements(
        spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
        spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
    )]
    pub fn of_own_crate(project: &Project, crates: &SliceCrates) -> Result<Self, PhaseError> {
        let dir = crate_relative(&crates.own, &layout::slice_dir(project, &crates.slice)?)?;
        Ok(Self { other_slices: other_slice_dirs(project, &crates.own, &dir), dir })
    }

    /// The code of a slice that is a module of its crate: `src/<module>`, with
    /// no other slice's directory under it — a module slice's directory holds
    /// that slice's code and nothing else's.
    ///
    /// This is the companion seat's whole answer: a companion is one slice's
    /// presence in another crate, always a module directory and never a crate
    /// root, whatever shape the slice's own crate has, so the second table is
    /// unchanged by the subtraction above and needs no resolution to build.
    #[implements(
        spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
        spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
    )]
    fn of_module(slice: &str) -> Self {
        Self { dir: module_dir(slice), other_slices: Vec::new() }
    }

    /// The entries a phase's row carries for this code: the slice's module
    /// file, where it has one, and the slice's directory.
    #[implements(
        spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
        spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
        spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
        spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
    )]
    fn entries(&self) -> Vec<PathBuf> {
        self.module_file().into_iter().chain(std::iter::once(self.dir.clone())).collect()
    }

    /// The slice's module file beside its directory: `src/<module>.rs` for a
    /// slice that is a module of its crate, and none for one whose directory
    /// is its crate's `src`.
    ///
    /// A crate-root slice's module file is the `src/lib.rs` its directory
    /// holds, which the rows admit as Rust source of the slice's own like any
    /// other file there; the `src.rs` a sibling spelling would name is beside
    /// the crate's `src` rather than in it, is no slice's module file, and is
    /// a path outside the slice's code that a row must not carry.
    #[implements(
        spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
        spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
        spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
        spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
    )]
    fn module_file(&self) -> Option<PathBuf> {
        (self.dir.as_path() != Path::new(CRATE_SRC)).then(|| self.dir.with_extension("rs"))
    }

    /// Whether a crate-relative target lies under the slice's directory, where
    /// the rule the directory entry stands in for decides what is the phase's.
    fn under_the_slices_dir(&self, relative: &Path) -> bool {
        relative.starts_with(&self.dir)
    }

    /// Whether a crate-relative target lies under another slice's directory in
    /// the same crate: that slice's code, which is no phase of this slice's to
    /// write however wide the entry that admitted it.
    #[implements(
        spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
        spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
    )]
    fn under_another_slices_dir(&self, relative: &Path) -> bool {
        matches_any(relative, &self.other_slices)
    }
}

/// A path under a crate, made relative to it: the crate-relative terms every
/// row and every verdict is written in, for what the layout answers as a path
/// on disk — or the failure naming both, for a directory that is not under the
/// crate it was resolved for.
#[implements(
    spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
    spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
)]
fn crate_relative(crate_root: &Path, path: &Path) -> Result<PathBuf, PhaseError> {
    path.strip_prefix(crate_root).map(Path::to_path_buf).map_err(|_| {
        format!(
            "`{}` is not under the crate `{}` it was resolved for, so no row and no verdict can be written in that crate's terms",
            path.display(),
            crate_root.display()
        )
        .into()
    })
}

/// The directories under a slice's own that are other slices' of the same
/// crate, crate-relative: none under a module slice's directory, which holds
/// that slice's code alone, and the module slices the crate holds under a
/// crate-root slice's directory, which is the `src` they sit in.
///
/// Which directories those are is the layout's answer and never a second
/// reading of the tree for what a slice is: a candidate's name is put back to
/// the door that resolves a slice's directory, and a directory that door
/// answers with is that slice's.
///
/// This is the LLD's reading 1 — a crate-root slice's code is its crate's
/// `src` minus the module-slice directories that crate holds — and it is this
/// one function, so the readings the Open Question left standing beside it are
/// a change here and nowhere else.
#[implements(
    spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
    spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
)]
fn other_slice_dirs(project: &Project, crate_root: &Path, dir: &Path) -> Vec<PathBuf> {
    let under = crate_root.join(dir);
    std::fs::read_dir(&under)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| layout::slice_dir(project, name).is_ok_and(|found| found == under.join(name)))
        .map(|name| dir.join(name))
        .collect()
}

/// One phase's allowed set for one seat, as paths relative to that seat's
/// crate; a directory entry admits what is under it, and the slice's own
/// directory admits only the files `admits_file` says are the phase's.
/// `Seat::Own` is the LLD's first path table, `Seat::Companion` its second.
///
/// `code` is that seat's answer to where the slice's code is, which is what
/// the rows' directory and module-file entries are built from — never the
/// slice's name, which for a crate-root slice names neither.
#[implements(spec::APathUnderTheCompanionIsJudgedByTheCompanionsTable)]
pub fn allowed_paths(phase: Phase, seat: Seat, claims: &Path, code: &SliceCode) -> Vec<PathBuf> {
    match seat {
        Seat::Own => own_table(phase, claims, code),
        Seat::Companion => companion_table(phase, claims, code),
    }
}

/// The claims file one seat is judged against and stages: for the slice's own
/// crate the layout's answer, `claims`, which the caller resolved; for the
/// companion the `spec.rs` in its module directory named for the slice —
/// `code.dir.join("spec.rs")`, `code` being the companion's — whatever form the
/// slice's own crate takes, and never the own-crate answer placed under the
/// companion, which for a crate-root slice names a file no claim lives in.
/// The one place the two readings meet, so a row and the verdict judging it
/// cannot part.
#[implements(spec::TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec)]
pub fn seat_claims(seat: Seat, claims: &Path, code: &SliceCode) -> PathBuf {
    match seat {
        Seat::Own => claims.to_path_buf(),
        Seat::Companion => code.dir.join("spec.rs"),
    }
}

/// The slice's claims file as one workspace-relative path — what `check_red`
/// diffs, matches, and reports on: the seat that holds the claims
/// (`crates.claims_seat()`), that seat's own claims file (`seat_claims`,
/// keyed off `layout::spec_file`'s crate-relative answer and that seat's
/// `SliceCode`), made workspace-relative under that seat's crate
/// (`crates.claims_crate()`, `crate_prefix`). Composes answers already
/// resolved elsewhere; decides nothing of its own.
#[implements(spec::ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec)]
pub fn claims_file(project: &Project, crates: &SliceCrates) -> Result<PathBuf, PhaseError> {
    let own = SliceCode::of_own_crate(project, crates)?;
    let seat = crates.claims_seat();
    let code = seat_code(seat, &crates.slice, &own);
    let claims = seat_claims(seat, &layout::spec_file(project, &crates.slice)?, &code);
    let prefix = crate_prefix(&project.root()?, crates.claims_crate())?;
    Ok(prefix.join(claims))
}

/// One seat's answer to where the slice's code is: for the slice's own crate
/// the layout's, which the caller resolved and threaded in; for the companion
/// the module directory spelled from the slice's name, a companion's directory
/// being a module's whatever shape the slice's own crate has.
#[implements(spec::APathUnderTheCompanionIsJudgedByTheCompanionsTable)]
fn seat_code(seat: Seat, slice: &str, own: &SliceCode) -> SliceCode {
    match seat {
        Seat::Own => own.clone(),
        Seat::Companion => SliceCode::of_module(slice),
    }
}

/// The LLD's first path table — what a phase may write in the slice's own
/// crate — one row per phase. Phase 1 is the human's: no agent writes in it.
#[implements(
    spec::PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits,
    spec::ThePreToolPolicyAdmitsTheWidenedRowWithoutJudgingContent,
    spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
    spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
)]
fn own_table(phase: Phase, claims: &Path, code: &SliceCode) -> Vec<PathBuf> {
    match phase {
        Phase::One => Vec::new(),
        Phase::Two => spec_files(claims).into_iter().chain(module_and(code, &[])).collect(),
        Phase::Three | Phase::Four => module_and(code, &["src/lib.rs"]),
        Phase::Five | Phase::Seven => module_and(code, &[]),
    }
}

/// The LLD's second path table — what a phase may write in the companion
/// — one row per phase: the first table's rows, and at Phases 5 and 7 the
/// `tests/ui` fixtures too. Phase 1 is the human's here as well.
#[implements(
    spec::PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits,
    spec::ThePreToolPolicyAdmitsTheWidenedRowWithoutJudgingContent,
    spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
    spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
)]
fn companion_table(phase: Phase, claims: &Path, code: &SliceCode) -> Vec<PathBuf> {
    match phase {
        Phase::One => Vec::new(),
        Phase::Two => spec_files(claims).into_iter().chain(module_and(code, &[])).collect(),
        Phase::Three | Phase::Four => module_and(code, &["src/lib.rs"]),
        Phase::Five | Phase::Seven => module_and(code, &["tests/ui"]),
    }
}

/// Phase 2's row of either table: the slice's claims file as the layout puts
/// it, and `src/spec/mod.rs`.
///
/// The claims file is the layout's answer and not a spelling of the slice's
/// name. Before colocation the two agreed, and the rule was written as the
/// spelling; afterwards they disagree for every migrated slice, and the
/// spelling names a file that does not exist — which refuses Phase 2 its own
/// artifact while admitting a path that, were it written, would put the slice
/// alone in the old layout. The claim this row implements already says "the
/// layout's answer for the slice"; this asks for it.
///
/// `src/spec/mod.rs` stays because a crate that still holds retired names
/// keeps them there, and a rename's alias belongs where the old path
/// resolved.
#[implements(spec::PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits, spec::PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits)]
fn spec_files(claims: &Path) -> Vec<PathBuf> {
    vec![claims.to_path_buf(), PathBuf::from("src/spec/mod.rs")]
}

/// The slice's code in this seat's crate — its module file, where it has one,
/// and its directory — followed by `extras`, crate-relative: the rows of
/// Phases 3 to 7 in either table.
///
/// The directory entry is where the code of a slice is, and under the
/// colocated layout it is where the slice's intent is too. This row says
/// which directory a phase writes in; `admits_file` below says which of the
/// files in it are that phase's, and the two are built from the one
/// `SliceCode` so that the entry and the rule cannot come apart.
#[implements(
    spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
    spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
    spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
    spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
)]
fn module_and(code: &SliceCode, extras: &[&str]) -> Vec<PathBuf> {
    let mut paths = code.entries();
    paths.extend(extras.iter().map(PathBuf::from));
    paths
}

/// A module's directory, crate-relative: `src/<module>`, the slice name in
/// snake_case as the spec file's is.
///
/// This is the companion's directory and the only place the policy still
/// spells one from the slice's name, because a companion's is a module's
/// whatever shape the slice's own crate has. The slice's own crate's is the
/// layout's answer: a crate-root slice keeps no code in a directory of this
/// name, so spelling one here named a directory holding none of that slice's
/// code — and Phases 5 and 7, whose row carries no `src/lib.rs`, could then
/// write nothing at all.
#[implements(
    spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
    spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
)]
fn module_dir(slice: &str) -> PathBuf {
    Path::new(CRATE_SRC).join(slice.replace('-', "_"))
}

/// The verdict for a target: refused before any table when it has a parent
/// component or lies under neither of the slice's crates; otherwise judged
/// by the table of the seat it lies under, relative to that crate, and — for
/// a target under the slice's directory — by the rule the directory entry
/// stands in for.
///
/// `claims` is the slice's claims file, crate-relative, as the layout puts
/// it: `layout::spec_file`'s answer, asked by the caller that holds the
/// project. One answer judges both seats, which is what the layout answering
/// relative to no crate is for — the crate whose layout is read is the one
/// holding the slice's document, and the companion holds the same file at the
/// same place while holding no document at all. Reading it from the crate a
/// target lies under would make the companion's copy of a colocated slice's
/// claims writable by every phase.
///
/// `own` is where the slice's code is in its own crate, asked of
/// [`SliceCode::of_own_crate`] by that same caller and for the same reason.
/// Only the own seat's is threaded: the companion's is a module directory
/// whatever shape the slice's own crate has, so `seat_code` spells it here
/// and no project is needed for it.
#[implements(spec::PathsOutsideTheSlicesCratesAreRefusedBeforeThePolicy, spec::APathUnderTheCompanionIsJudgedByTheCompanionsTable)]
pub fn allowed(phase: Phase, crates: &SliceCrates, claims: &Path, own: &SliceCode, target: &Path) -> Verdict {
    match crates.seat_of(target) {
        None => Verdict::Refused(format!("`{}` has a parent component or lies outside the slice's crates", target.display())),
        Some((seat, relative)) => seat_verdict(phase, seat, &seat_code(seat, &crates.slice, own), claims, &relative),
    }
}

/// The verdict for a target in the seat it lies under: that seat's table, and
/// the rule the table's directory entry stands in for, both built from the one
/// `code` — so the directory a row admits and the directory the rule judges
/// are the same directory, and the other slices the rule subtracts are exactly
/// the ones that entry would otherwise hand over. The claims file is the
/// seat's too (`seat_claims`): the layout's answer for the own seat, the module
/// directory's `spec.rs` for the companion.
#[implements(spec::APathUnderTheCompanionIsJudgedByTheCompanionsTable, spec::TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec)]
fn seat_verdict(phase: Phase, seat: Seat, code: &SliceCode, claims: &Path, relative: &Path) -> Verdict {
    let claims = seat_claims(seat, claims, code);
    verdict_of(relative, &allowed_paths(phase, seat, &claims, code), code, &claims)
}

/// The phase's allowed paths of both crates — each seat's table relative to
/// its crate, made relative to the workspace root git runs at — which the
/// stop hook filters integrity against and stages.
#[implements(spec::TheStopStagesBothCratesStagedPaths)]
pub fn workspace_paths(project: &Project, phase: Phase, crates: &SliceCrates) -> Result<Vec<PathBuf>, PhaseError> {
    let root = project.root()?;
    let claims = crate::layout::spec_file(project, &crates.slice)?;
    let own = SliceCode::of_own_crate(project, crates)?;
    let per_seat: Vec<Vec<PathBuf>> = crates
        .seats()
        .into_iter()
        .map(|(seat, crate_root)| seat_workspace_paths(&root, phase, seat, crate_root, &claims, &seat_code(seat, &crates.slice, &own)))
        .collect::<Result<_, _>>()?;
    Ok(per_seat.concat())
}

/// One seat's table, workspace-relative: each entry under the crate's own
/// prefix, the claims file being that seat's (`seat_claims`) — so the file the
/// companion seat stages is the one its verdict judged by.
#[implements(spec::TheStopStagesBothCratesStagedPaths, spec::TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec)]
fn seat_workspace_paths(
    root: &Path,
    phase: Phase,
    seat: Seat,
    crate_root: &Path,
    claims: &Path,
    code: &SliceCode,
) -> Result<Vec<PathBuf>, PhaseError> {
    let prefix = crate_prefix(root, crate_root)?;
    let claims = seat_claims(seat, claims, code);
    Ok(allowed_paths(phase, seat, &claims, code).into_iter().map(|entry| prefix.join(entry)).collect())
}

/// A crate's manifest directory relative to the workspace root, or the
/// failure naming both when it is not under the root.
#[implements(spec::TheStopStagesBothCratesStagedPaths)]
fn crate_prefix(root: &Path, crate_root: &Path) -> Result<PathBuf, PhaseError> {
    crate_root
        .strip_prefix(root)
        .map(Path::to_path_buf)
        .map_err(|_| format!("`{}` is not under the workspace root `{}`, so nothing in it can be staged", crate_root.display(), root.display()).into())
}

/// The staged set: `workspace_paths` — the phase's allowed paths of both
/// seats, workspace-relative — plus `hook_written_paths` and
/// [`regenerated_document_paths`], and nothing else.
/// What the stop stages and the integrity check filters against; never what
/// the editing verdict, the permitted moves a refusal quotes, or the
/// nothing-to-commit test consults, all of which stay `workspace_paths`.
#[implements(
    spec::TheStopStagesBothCratesStagedPaths,
    spec::TheBumpsRootFilesJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheStopStagesExactlyTheStagedSet,
    spec::IntegrityFiltersAgainstBothCratesStagedPaths,
    spec::TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheRegeneratedShapeDocumentsJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheRegeneratedConformanceDocumentsJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheRegeneratedRuntimeDocumentsJoinTheStagedSetAtPhaseSevenOnly,
)]
pub fn staged_paths(project: &Project, phase: Phase, crates: &SliceCrates) -> Result<Vec<PathBuf>, PhaseError> {
    Ok(workspace_paths(project, phase, crates)?
        .into_iter()
        .chain(hook_written_paths(phase))
        .chain(regenerated_document_paths(project, phase)?)
        .collect())
}

/// What the hook itself writes, workspace-relative: the root `Cargo.toml` and
/// `Cargo.lock` the bump wrote at Phase 7, and nothing at every other phase.
#[implements(spec::TheBumpsRootFilesJoinTheStagedSetAtPhaseSevenOnly)]
pub fn hook_written_paths(phase: Phase) -> Vec<PathBuf> {
    match phase {
        Phase::Seven => ["Cargo.toml", "Cargo.lock"].map(PathBuf::from).to_vec(),
        Phase::One | Phase::Two | Phase::Three | Phase::Four | Phase::Five => Vec::new(),
    }
}

/// What the workspace-wide trace regen, the shape step, the conformance step
/// and the runtime step may write, workspace-relative: at Phase 7,
/// [`tolerated_document_paths`]'s answer; at every other phase, none.
///
/// One decision and nothing else — which phase's stop is the one those steps
/// run under. Unlike [`hook_written_paths`] beside it, whose arms are two
/// literal names and therefore data, the Phase 7 arm here is real work: a
/// member list read from the metadata document, each name resolved to a
/// directory, each directory made relative to the workspace root. That work is
/// a fact about the workspace's members and not about a phase, so it lives in
/// its own leaves and this one only chooses the phase that asks for it.
///
/// It takes no `SliceCrates` because what the steps write is not scoped to the
/// slice — a set narrowed to the slice's own crate would leave every other
/// member's freshly written document outside the integrity check's filter,
/// refusing the very stop that wrote it.
#[implements(
    spec::TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheRegeneratedShapeDocumentsJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheRegeneratedConformanceDocumentsJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheRegeneratedRuntimeDocumentsJoinTheStagedSetAtPhaseSevenOnly,
)]
pub fn regenerated_document_paths(project: &Project, phase: Phase) -> Result<Vec<PathBuf>, PhaseError> {
    match phase {
        Phase::Seven => tolerated_document_paths(project),
        Phase::One | Phase::Two | Phase::Three | Phase::Four | Phase::Five => Ok(Vec::new()),
    }
}

/// Every library member's document under one mapping, workspace-relative:
/// `document` applied to the manifest directory `Project::member_dir_named`
/// answers with for each of `project.library_members()`'s names, made relative
/// to `project.root()` the way every other staged path is (`crate_prefix`).
///
/// The tightest set `Project` already answers without hard-listing a crate or
/// scanning source: a member with no library target writes none of the
/// documents, and one whose document never changes is dropped later, where
/// `changed_within` intersects this answer against `git status --porcelain`,
/// rather than here by narrowing.
///
/// Parameterized over a mapping rather than a path, so the trace documents,
/// the shape documents, the conformance documents and the runtime documents
/// are one walk over one member list, not four copies of it. It takes no
/// `Phase` and names none: the list is the same whenever it is asked for a
/// given `document`, and which phase asks, and with which mapping, are the
/// callers' own decisions.
/// Fallible for the root lookup, for a member directory outside the root, and
/// for a member name the metadata document resolves to no directory — named in
/// the failure by the member alone, since a document dropped here is one
/// `outside_policy_clean` later refuses the stop over.
#[implements(
    spec::TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheRegeneratedShapeDocumentsJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheRegeneratedConformanceDocumentsJoinTheStagedSetAtPhaseSevenOnly,
    spec::TheRegeneratedRuntimeDocumentsJoinTheStagedSetAtPhaseSevenOnly,
)]
pub fn library_member_documents(project: &Project, document: fn(&Path) -> PathBuf) -> Result<Vec<PathBuf>, PhaseError> {
    let root = project.root()?;
    project
        .library_members()
        .iter()
        .map(|name| {
            project
                .member_dir_named(name)
                .ok_or_else(|| format!("no directory for library member `{name}`, so none of its documents has a path to stage").into())
                .and_then(|dir| crate_prefix(&root, &document(&dir)))
        })
        .collect()
}

/// The trace one of the four mappings handed to
/// [`library_member_documents`]: `lid_rs::trace::DOCUMENT` joined under the
/// crate root it is given — a named function, so it can be passed by name
/// where the shape one passes `shape_report::document_path`, the
/// conformance one passes `conformance::document_path`, and the runtime one
/// passes `runtime::document_path`.
#[implements(spec::TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly)]
pub fn trace_document_path(crate_root: &Path) -> PathBuf {
    crate_root.join(lid_rs::trace::DOCUMENT)
}

/// The regenerated documents, workspace-relative, at any phase: every library
/// member's trace document, every library member's shape document, every
/// library member's conformance document and every library member's runtime
/// document, the four [`library_member_documents`] calls chained in that
/// order.
///
/// Phase-independent, so `outside_policy_clean` can tolerate a regenerated
/// document changed outside its staged phase without asking what phase it is;
/// [`regenerated_document_paths`] answers with this list at Phase 7 alone,
/// which is what keeps staging itself Phase-7-only.
#[implements(
    spec::ARegeneratedDocumentChangedOutsideItsStagedPhaseDoesNotRefuseTheStop,
    spec::AChangedConformanceDocumentOutsideItsStagedPhaseDoesNotRefuseTheStop,
    spec::AChangedRuntimeDocumentOutsideItsStagedPhaseDoesNotRefuseTheStop,
)]
pub fn tolerated_document_paths(project: &Project) -> Result<Vec<PathBuf>, PhaseError> {
    Ok(library_member_documents(project, trace_document_path)?
        .into_iter()
        .chain(library_member_documents(project, crate::shape_report::document_path)?)
        .chain(library_member_documents(project, crate::conformance::document_path)?)
        .chain(library_member_documents(project, crate::runtime::document_path)?)
        .collect())
}

/// Whether a crate-relative path is in the phase's set: an entry admits it,
/// and the file it names is one this phase writes where it lies.
fn verdict_of(relative: &Path, allowed: &[PathBuf], code: &SliceCode, claims: &Path) -> Verdict {
    if matches_any(relative, allowed) && admits_file(relative, code, claims, allowed) {
        Verdict::Allowed
    } else {
        Verdict::Refused(format!("`{}` is not in this phase's allowed set", relative.display()))
    }
}

/// Whether the file a target names is one the phase may write where it lies:
/// nothing under another slice's directory is, whatever entry admitted it,
/// and the rest is the question below.
///
/// The subtraction is here rather than in the entries because `git add --
/// <paths>` cannot express "everything under this directory except these":
/// the refusal narrows now, and the staging that must narrow with it is the
/// open half the LLD records.
#[implements(
    spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
    spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
    spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
    spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
)]
fn admits_file(relative: &Path, code: &SliceCode, claims: &Path, allowed: &[PathBuf]) -> bool {
    !code.under_another_slices_dir(relative) && this_slices_file(relative, code, claims, allowed)
}

/// Whether a target that is no other slice's is one the phase may write where
/// it lies: under the slice's directory the rule below decides, and anywhere
/// else the entry that admitted it has already said all there is to say — the
/// module file and the library root are files of their own, and the
/// companion's `tests/ui` holds a compile-failure fixture and the `.stderr`
/// beside it, which is not Rust source and is not held to being any.
#[implements(
    spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
    spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
    spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
    spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
)]
fn this_slices_file(relative: &Path, code: &SliceCode, claims: &Path, allowed: &[PathBuf]) -> bool {
    if code.under_the_slices_dir(relative) { source_this_phase_may_write(relative, claims, allowed) } else { true }
}

/// Whether a file under the slice's directory is Rust source this phase may
/// write: the claims file is excluded unless the phase's table names it.
///
/// Colocation put the claims file inside the slice's directory, where before
/// it was the crate's `src/spec/<module>.rs` and under no slice's directory
/// at all. The exclusion below exists to keep Phases 3 to 7 out of Phase 2's
/// artifact, and while the file lay outside the directory it never met Phase
/// 2's own row. Now it does, so an exclusion that did not ask whose row it was
/// refuses Phase 2 the one file it exists to write. The table is the authority
/// on what a phase writes; this asks it rather than naming Phase 2, so a
/// later phase that gains the claims file is admitted by saying so in its row
/// and no second place has to agree.
#[implements(
    spec::PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits,
    spec::PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits,
    spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
    spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
    spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
    spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
)]
fn source_this_phase_may_write(relative: &Path, claims: &Path, allowed: &[PathBuf]) -> bool {
    if names_claims(allowed, claims) { is_rust_source(relative) } else { rust_source_but_the_claims(relative, claims) }
}

/// Whether the phase's table names the claims file itself — an exact entry,
/// never a directory that happens to contain it, which is how every row from
/// Phase 3 on reaches the file without being entitled to it.
fn names_claims(allowed: &[PathBuf], claims: &Path) -> bool {
    allowed.iter().any(|entry| entry == claims)
}

/// Whether the target is Rust source.
fn is_rust_source(relative: &Path) -> bool {
    relative.extension().is_some_and(|extension| extension == "rs")
}

/// Whether a file under the slice's directory is a phase's to write: Rust
/// source, and not the slice's claims file.
///
/// The rule is positive, so what colocation puts beside a slice's code and is
/// no phase's — the design document Phase 1 settles, and the human's
/// acceptance of running this slice's code at compile time — is refused
/// without the policy learning either name, and so is the intent file
/// invented after this was written. Only the claims file has to be named,
/// because it is Rust source like the code around it, and it is named by the
/// layout rather than by this rule: before the migration it is the crate's
/// `src/spec/<module>.rs`, which is under no slice's directory, and a
/// `spec.rs` beside the code is then nobody's claims file and this phase's
/// source like any other.
#[implements(
    spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices,
    spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices,
    spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims,
    spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims,
)]
fn rust_source_but_the_claims(relative: &Path, claims: &Path) -> bool {
    is_rust_source(relative) && relative != claims
}

/// The target relative to the crate root, or none when it has a parent
/// component or lies outside the crate.
fn within_crate(crate_root: &Path, target: &Path) -> Option<PathBuf> {
    use std::path::Component;
    let clean = target.components().all(|c| !matches!(c, Component::ParentDir));
    (clean && target.is_absolute()).then(|| target.strip_prefix(crate_root).ok().map(Path::to_path_buf)).flatten()
}

/// Whether a relative path is one of, or under, the allowed entries.
fn matches_any(relative: &Path, allowed: &[PathBuf]) -> bool {
    allowed.iter().any(|entry| relative == entry || relative.starts_with(entry))
}

/// The reason an edit is refused: the discipline rows tagged for the phase,
/// from the synced skill, and what the phase may do instead.
#[implements(spec::ARefusedEditQuotesTheDisciplineRow)]
pub fn refusal_reason(project: &Project, phase: Phase, relative: &Path, allowed: &[PathBuf]) -> String {
    let rows = discipline_rows(project, phase).unwrap_or_default();
    let permitted: Vec<String> = allowed.iter().map(|p| format!("`{}`", p.display())).collect();
    format!(
        "`{}` is not Phase {}'s to write.\n\nThe skill's rule for this moment:\n{}\n\nIn this phase you may write only {}. \
         Proceed within those paths, or end with a ```stop block naming the decision this needs.",
        relative.display(),
        number_of(phase),
        rows.join("\n"),
        permitted.join(", ")
    )
}

/// The `discipline.md` rows whose phase column names this phase.
fn discipline_rows(project: &Project, phase: Phase) -> Result<Vec<String>, String> {
    Ok(table_rows_tagged(&read_synced(project, "references/discipline.md")?, &number_of(phase).to_string()))
}

/// A file of the synced skill, read from the project's copy.
pub(super) fn read_synced(project: &Project, relative: &str) -> Result<String, String> {
    let path = project.root()?.join(crate::sync::SKILL_IN_PROJECT).join(relative);
    std::fs::read_to_string(&path).map_err(|e| format!("reading the synced skill file {}: {e}", path.display()))
}

/// The rows of a Markdown table whose first cell contains `tag` as a
/// whole word, without the header and separator rows.
pub(super) fn table_rows_tagged(markdown: &str, tag: &str) -> Vec<String> {
    markdown
        .lines()
        .filter(|line| line.starts_with('|'))
        .skip(2)
        .filter(|line| first_cell(line).split(',').any(|entry| entry.trim() == tag))
        .map(str::to_string)
        .collect()
}

/// The first cell of a Markdown table row.
fn first_cell(row: &str) -> &str {
    row.trim_start_matches('|').split('|').next().unwrap_or("").trim()
}

/// The number a phase is written as in the skill's tables.
pub(super) fn number_of(phase: Phase) -> u8 {
    match phase {
        Phase::One => 1,
        Phase::Two => 2,
        Phase::Three => 3,
        Phase::Four => 4,
        Phase::Five => 5,
        Phase::Seven => 7,
    }
}

/// The slice's execution class, from the crate's target kinds.
#[implements(spec::ACompileTimeSliceIsDisclosed)]
pub fn execution_class(project: &Project, crate_root: &Path) -> Result<ExecutionClass, PhaseError> {
    let kinds = project.target_kinds_at(crate_root);
    Ok(kinds
        .iter()
        .find(|kind| kind.as_str() == "proc-macro" || kind.as_str() == "custom-build")
        .map_or(ExecutionClass::Ordinary, |kind| ExecutionClass::CompileTime(kind.clone())))
}

/// The name the human's acceptance of a compile-time slice is filed under,
/// in whichever layout the slice is in.
pub(crate) const ACCEPTANCE_FILE: &str = "compile-time-accepted";

/// Whether the human has accepted a compile-time slice: whether the file the
/// layout ([`crate::layout::intent_file`]) answers with is there — beside the
/// slice's code once the slice's document has moved there, and under
/// `docs/intent/<slice>` in the slice's own crate until then.
///
/// The layout is asked where that file is rather than told. A door that
/// joined `docs/intent/<slice>` onto the crate itself would, the moment a
/// slice migrated, read a slice the human *has* accepted as unaccepted and
/// refuse every edit to it — and would go on reading a file left at the
/// abandoned path as an acceptance of a slice whose intent no longer lives
/// there. The crate is the layout's to resolve too: a slice's intent is in
/// the crate its phases write, and an intent file has no companion form for a
/// caller to place.
///
/// A layout that can place no file for the slice is the error and never
/// `true`: an acceptance that cannot be located is not an acceptance. The
/// caller's `?` carries that refusal out of the hook to `fail_closed`, which
/// denies the edit — the permissive reading is the one failure mode this gate
/// exists to prevent, a compile-time slice's code run after every edit
/// without the human having said so. The pre-tool hook resolves the slice's
/// crates before it asks this door, so there the refusal has already been
/// made; the answer here is what keeps it a refusal wherever else the door is
/// asked.
#[implements(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
pub fn compile_time_accepted(project: &Project, slice: &str) -> Result<bool, PhaseError> {
    Ok(layout::intent_file(project, slice, ACCEPTANCE_FILE)?.exists())
}

// The forced-edit rule (`lld.md` § Forced edits). Phase 2's row is the one row
// narrower than "the whole slice," so two of Phase 2's own edits force a
// second edit outside it: the `pub mod spec;` that compiles the claims file it
// just wrote, and the rename of a validator misnamed against a claim whose
// `#[lid(free)]` mark it just dropped. The row is widened at `PreToolUse` — a
// location question, answered by the two tables above — and what the commit
// will carry is judged here, once, at the phase's own stop. Nothing below
// reads the registry or asks what a claim is called: whether a *new* name is
// the right one is `cargo check --all-targets` and check 14's alone, and this
// rule only asks whether a changed line is shaped like one of the two forced
// forms and nothing else.

/// `Step::ForcedEdits`' own work: every changed entry of every seat this
/// slice has accounted for by one of the two forced forms, or the first
/// refusal, named.
///
/// The fourth path domain is checked before any seat — `git status
/// --porcelain` reports against the git repository's top level, and
/// `crate_prefix` strips a prefix computed against Cargo's workspace root, so
/// two roots that have diverged would have every entry dropped as "another
/// crate's" and the phase pass having judged nothing. A check that reports
/// success having verified nothing is worse than one that will not run, so
/// [`git_root_matches_workspace`] refuses first.
///
/// Each seat's own `code` is resolved here, by the caller, exactly as
/// [`workspace_paths`] resolves it for [`seat_workspace_paths`]; each seat's
/// own `claims` is resolved inside [`seat_forced_edits`] in turn. Reusing the
/// own seat's answers for the companion would judge a proc-macro slice's scope
/// against the wrong directory, and would fail *open* for precisely the case
/// the companion row is widened for.
#[implements(
    spec::ADivergedGitRootRefusesThePhaseBeforeAnySeat,
    spec::ASeatsCodeComesFromTheCallerAndItsClaimsFromTheSeatBody,
    spec::PhaseTwosCheckFailsOnAnInScopeEntryNeitherFormAdmits,
)]
pub fn forced_edits_account_for(project: &Project, slice: &str) -> Result<(), PhaseError> {
    git_root_matches_workspace(project)?;
    let root = project.root()?;
    let claims = layout::spec_file(project, slice)?;
    let crates = SliceCrates::resolve(project, slice)?.map_err(|Refusal::Refusal { reason }| reason)?;
    let own = SliceCode::of_own_crate(project, &crates)?;
    crates
        .seats()
        .into_iter()
        .try_for_each(|(seat, crate_root)| seat_forced_edits(project, &root, seat, crate_root, &claims, &seat_code(seat, &crates.slice, &own)))
}

/// That Cargo's workspace root and the git repository's top level are the same
/// directory, both put through [`std::fs::canonicalize`] first; otherwise the
/// refusal naming both canonical paths, or the one that would not canonicalise.
///
/// Canonicalised rather than compared as raw strings: a symlinked checkout or
/// a `/private`-prefix normalisation is not a divergence, and this refusal
/// runs unconditionally on every Phase 2 this tool ever checks, not only where
/// the two roots happen to coincide textually.
#[implements(spec::ADivergedGitRootRefusesThePhaseBeforeAnySeat)]
pub fn git_root_matches_workspace(project: &Project) -> Result<(), PhaseError> {
    let workspace = canonical(&project.root()?)?;
    let repository = canonical(&git_top_level(project)?)?;
    (workspace == repository).then_some(()).ok_or_else(|| {
        format!(
            "the cargo workspace root `{}` and the git repository's top level `{}` are not the same directory, \
             so a path git reports cannot be made relative to the crate it belongs to and this check would pass having judged nothing",
            workspace.display(),
            repository.display()
        )
        .into()
    })
}

/// The git repository's top level, as `git rev-parse --show-toplevel` answers
/// it for the project's own root — the fourth path domain, git's own, which
/// `git status --porcelain` reports every entry against.
#[implements(spec::ADivergedGitRootRefusesThePhaseBeforeAnySeat)]
fn git_top_level(project: &Project) -> Result<PathBuf, PhaseError> {
    crate::project::capture(project.git()?.args(["rev-parse", "--show-toplevel"])).map(|out| PathBuf::from(out.trim())).map_err(PhaseError::from)
}

/// A path with every symlink and normalisation resolved, or the failure naming
/// it: what both roots are put through before they are compared, so a symlinked
/// checkout or a `/private` prefix is not read as a divergence.
#[implements(spec::ADivergedGitRootRefusesThePhaseBeforeAnySeat)]
fn canonical(path: &Path) -> Result<PathBuf, PhaseError> {
    std::fs::canonicalize(path).map_err(|e| format!("canonicalising `{}`: {e}", path.display()).into())
}

/// One seat's changed entries, each judged: the per-seat body
/// `forced_edits_account_for` no longer carries itself, factored out exactly as
/// [`seat_workspace_paths`] factors [`workspace_paths`]'.
///
/// It resolves this seat's own `claims` ([`seat_claims`]) and its
/// `crate_prefix`, and converts [`forced_declaration_file`]'s *crate*-relative
/// answer into the workspace-relative domain [`changed_under`]'s entries carry
/// — once per seat, before the loop — because [`judge_changed_entry`] compares
/// the two directly and a crate-relative `src/lib.rs` would never equal a
/// workspace-relative `cargo-lid-rs/src/lib.rs`, leaving the declaration
/// branch unreachable and a real insertion refused as a line-count mismatch.
///
/// A seat [`changed_under`] names nothing for is that seat's pass, reached with
/// no file read at all — the ordinary Phase 2 run, which touches only the
/// claims file [`forced_edit_scope`] excludes by construction. Any `Err` a
/// judgment returns is framed by [`forced_edit_refusal`] before it propagates,
/// so the leaf's bare detail reaches the agent inside [`refusal_reason`]'s own
/// shape.
#[implements(
    spec::TheSeatConvertsTheDeclarationFileIntoTheEntriesOwnDomain,
    spec::ASeatNothingInScopeNamesPassesWithNoFileRead,
    spec::ASeatsCodeComesFromTheCallerAndItsClaimsFromTheSeatBody,
    spec::PhaseTwosCheckFailsOnAnInScopeEntryNeitherFormAdmits,
)]
pub fn seat_forced_edits(project: &Project, root: &Path, seat: Seat, crate_root: &Path, claims: &Path, code: &SliceCode) -> Result<(), PhaseError> {
    let claims = seat_claims(seat, claims, code);
    let prefix = crate_prefix(root, crate_root)?;
    let declaration_file = prefix.join(forced_declaration_file(crate_root, code));
    let allowed = allowed_paths(Phase::Two, seat, &claims, code);
    changed_under(project, &prefix, seat, &claims, code)?
        .iter()
        .try_for_each(|(entry, kind)| {
            judge_changed_entry(project, entry, *kind, &declaration_file)
                .map_err(|detail| forced_edit_refusal(project, Phase::Two, entry, &allowed, &String::from(detail)).into())
        })
}

/// The changed entries this seat's forced-edit rule judges: what
/// [`super::integrity::changed_entries`] names, less every entry outside this
/// crate (another crate's, dropped) and every entry [`forced_edit_scope`] does
/// not admit, each survivor classified by [`ChangeKind::of`].
///
/// `prefix` is [`crate_prefix`]'s answer, the same conversion
/// [`workspace_paths`] already applies to reach the crate-relative terms
/// [`forced_edit_scope`] is written in. Dropping an entry outside it is sound
/// only because [`git_root_matches_workspace`] has already refused a tree where
/// "outside the prefix" could instead mean "computed against the wrong root".
/// The path kept in the answer is the workspace-relative one, which is the form
/// [`read_declaration`] needs.
#[implements(spec::ASeatNothingInScopeNamesPassesWithNoFileRead)]
pub fn changed_under(project: &Project, prefix: &Path, seat: Seat, claims: &Path, code: &SliceCode) -> Result<Vec<(PathBuf, ChangeKind)>, PhaseError> {
    Ok(super::integrity::changed_entries(project)?
        .into_iter()
        .filter(|(_, path)| in_this_seats_scope(path, prefix, seat, claims, code))
        .map(|(status, path)| (path, ChangeKind::of(&status)))
        .collect())
}

/// Whether one changed, workspace-relative path is this seat's to judge: under
/// this crate's `prefix` — an entry outside it is another crate's, dropped —
/// and, in the crate-relative terms the rule is written in,
/// [`forced_edit_scope`]'s to admit.
///
/// The prefix is stripped here and nowhere else in this rule, which is what
/// keeps the two domains from meeting: git's answer goes in, and what comes out
/// is the question [`forced_edit_scope`] asks.
#[implements(spec::ASeatNothingInScopeNamesPassesWithNoFileRead)]
fn in_this_seats_scope(path: &Path, prefix: &Path, seat: Seat, claims: &Path, code: &SliceCode) -> bool {
    path.strip_prefix(prefix).is_ok_and(|relative| forced_edit_scope(relative, seat, claims, code))
}

/// What one changed entry's porcelain status classifies into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
pub enum ChangeKind {
    /// The file `HEAD` already holds and the working tree still does: the one
    /// kind either forced form has a shape for.
    Modified,
    /// A file coming into being under this name, with no `before` to read.
    Created,
    /// A file going out of being.
    Deleted,
}

impl ChangeKind {
    /// One entry's kind, read from the two-letter porcelain status
    /// [`super::integrity::changed_entries`] carries beside its path: `?` or
    /// `A` in either column is `Created`; `D` in either column is `Deleted`;
    /// `R` or `C` in the index column is `Created` too; anything else this rule
    /// names at all is `Modified`.
    ///
    /// A renamed- or copied-in file is `Created` and not `Modified` because it
    /// has no `before` blob under its *new* name: reading it as `Modified`
    /// would have `git show HEAD:<new path>` fail with a raw git error, where
    /// `Created` gives the same refusal by name every other new file gets.
    #[implements(spec::ACreatedOrDeletedEntryIsRefusedBeforeAnyLineIsRead)]
    pub fn of(status: &str) -> Self {
        let mut chars = status.chars();
        let (index, worktree) = (chars.next().unwrap_or(' '), chars.next().unwrap_or(' '));
        if index == '?' || worktree == '?' || index == 'A' || worktree == 'A' || index == 'R' || index == 'C' {
            ChangeKind::Created
        } else if index == 'D' || worktree == 'D' {
            ChangeKind::Deleted
        } else {
            ChangeKind::Modified
        }
    }
}

/// The *status* dispatch, not to be confused with [`admits_forced_edit`]'s
/// *shape* dispatch: `Created` or `Deleted` refuses by name before any line of
/// the entry is read, no forced form covering a file coming into being or going
/// out of it; `Modified` is [`modified_entry_admitted`]'s, which reads the entry
/// once and asks what its two texts are.
///
/// Each arm is one call and nothing else, so this function decides and does no
/// work of its own — the refusal's own wording is [`no_forced_form_for`]'s, and
/// the reading and the declaration comparison are [`modified_entry_admitted`]'s.
///
/// `entry` and `declaration_file` are both workspace-relative — the caller's
/// obligation, discharged once per seat by [`seat_forced_edits`], never
/// resolved here. Nothing on this path decides which file the declaration
/// belongs in; it is compared, never resolved.
#[implements(spec::ACreatedOrDeletedEntryIsRefusedBeforeAnyLineIsRead)]
pub fn judge_changed_entry(project: &Project, entry: &Path, kind: ChangeKind, declaration_file: &Path) -> Result<(), PhaseError> {
    match kind {
        ChangeKind::Created | ChangeKind::Deleted => Err(no_forced_form_for(entry, kind).into()),
        ChangeKind::Modified => modified_entry_admitted(project, entry, declaration_file),
    }
}

/// The refusal an entry coming into being or going out of it earns, naming the
/// entry and what became of it: neither forced form is a shape a file can take
/// on or lose, only one a file that already existed at `HEAD` can change by.
///
/// It is the whole of that arm's work, so the dispatch above decides and does
/// nothing else. The detail is bare — no discipline row, no permitted paths —
/// which [`forced_edit_refusal`] frames once the seat propagates it.
#[implements(spec::ACreatedOrDeletedEntryIsRefusedBeforeAnyLineIsRead)]
fn no_forced_form_for(entry: &Path, kind: ChangeKind) -> String {
    format!("`{}` is {kind:?}, which no forced form covers", entry.display())
}

/// A modified entry's own judgment: the entry read once ([`read_declaration`])
/// and its two texts asked of [`admits_forced_edit`].
///
/// The declaration flag is the plain equality this entry's path bears to the
/// seat's `declaration_file` — both workspace-relative, the seat having already
/// converted the one that was not.
#[implements(spec::TheSeatConvertsTheDeclarationFileIntoTheEntriesOwnDomain, spec::PhaseTwosCheckFailsOnAnInScopeEntryNeitherFormAdmits)]
fn modified_entry_admitted(project: &Project, entry: &Path, declaration_file: &Path) -> Result<(), PhaseError> {
    let Declaration { before, after } = read_declaration(project, entry)?;
    admits_forced_edit(&before, &after, entry == declaration_file)
}

/// What one modified entry reads as: the file at `HEAD` and the file as it
/// stands now.
///
/// There is no absent-`before` value inside this struct: [`read_declaration`]
/// fails before constructing one rather than filling `before` with a
/// placeholder when there is nothing to read. [`ChangeKind::of`]'s
/// `Created`/`Deleted` classification, from the *index* column alone, runs
/// first, so an index-column rename or copy never reaches here. A
/// worktree-column rename or copy still classifies `Modified` and does reach
/// here even when `HEAD` holds no blob under this entry's new name —
/// [`read_declaration`]'s `git show` then fails on it, and no `Declaration`
/// is built for that entry at all, the error propagating instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    /// The file's content at `HEAD`.
    pub before: String,
    /// The file's content in the working tree now.
    pub after: String,
}

/// One entry's before/after pair, read once: `git show HEAD:<file>` for the
/// first and the working file for the second, `file` already workspace-relative
/// ([`changed_under`]'s own domain).
///
/// On a Phase 2 rework this runs after `undo_tip`'s `git reset --soft HEAD~1`,
/// so `HEAD` is the commit *below* the replaced attempt and `after` carries
/// both rounds' edits together. That is the right base: the replacement commit
/// is what lands, and it is judged as one edit against the commit it will sit
/// on.
pub fn read_declaration(project: &Project, file: &Path) -> Result<Declaration, String> {
    let before = crate::project::capture(project.git()?.args(["show", &format!("HEAD:./{}", file.display())]))?;
    let after = std::fs::read_to_string(project.root()?.join(file)).map_err(|e| format!("reading {}: {e}", file.display()))?;
    Ok(Declaration { before, after })
}

/// The path's text as committed at `HEAD`, `path` workspace-relative — one
/// decision, three ways, over what [`head_ls_tree`]'s probe answers: a `HEAD`
/// that does not resolve at all is refused, naming the path and git's own
/// stderr, never folded into "absent"; a `HEAD` that resolves but holds no blob
/// at the path answers `None`, the committed-at-zero half of the free-mark
/// ratchet; and a present path is handed to `git show HEAD:./<path>` —
/// [`read_declaration`]'s own call generalized to any path, `./` kept because
/// `Project::git` runs at the workspace root — its text answered as `Some`.
///
/// The probe exists because `git show`'s own exit code cannot tell an absent
/// path from an unresolvable `HEAD`: both exit 128, where `git ls-tree HEAD --
/// ./<path>` exits 0 with nothing printed for the first and non-zero for the
/// second.
#[implements(
    spec::APathPresentAtHeadAnswersSomeOfItsText,
    spec::AFileAbsentAtHeadCountsAsNoCommittedTraceDocument,
    spec::HeadItselfFailingToResolveRefusesRatherThanAnsweringZero,
)]
pub fn document_at_head(project: &Project, path: &Path) -> Result<Option<String>, PhaseError> {
    let probe = head_ls_tree(project, path)?;
    match (probe.status.success(), probe.stdout.is_empty()) {
        (false, _) => Err(format!(
            "`HEAD` does not resolve, so {} has no committed copy to compare against: {}",
            path.display(),
            String::from_utf8_lossy(&probe.stderr).trim()
        )
        .into()),
        (true, true) => Ok(None),
        (true, false) => {
            crate::project::capture(project.git()?.args(["show", &format!("HEAD:./{}", path.display())])).map(Some).map_err(PhaseError::from)
        }
    }
}

/// `git ls-tree HEAD -- ./<path>`, its output returned whole: IO only, its own
/// failure reserved for a host `git` cannot be spawned on at all — the standing
/// `gate_job`'s `kill -0` probe has beside the decision that reads its status.
/// What the status and output mean is [`document_at_head`]'s decision, not
/// this function's.
fn head_ls_tree(project: &Project, path: &Path) -> Result<std::process::Output, String> {
    project
        .git()?
        .args(["ls-tree", "HEAD", "--", &format!("./{}", path.display())])
        .output()
        .map_err(|e| format!("running git ls-tree HEAD for {}: {e}", path.display()))
}

/// The *shape* dispatch, with one step of work ahead of it — both sides split
/// into raw lines — then a three-way branch and no fourth: equal raw counts →
/// [`every_differing_pair_is_a_rename`] over those raw lines;
/// `is_declaration_file`, whatever the raw counts →
/// [`a_declaration_inserted_and_the_rest_admitted`], handed the raw lists
/// wholesale; anything else → [`line_count_refusal`], naming both raw counts.
/// Every arm is one call, so the only work here is the splitting the branch
/// reads, and the refusal's own wording is a leaf's like the other two arms'
/// answers.
///
/// The order of the first two arms is load-bearing, not a matter of style.
/// Were `is_declaration_file` tested first, a rename-only edit to a `mod.rs`
/// that already declares `pub mod spec;` — equal raw counts, the declaration
/// untouched on both sides — would be routed to the declaration leaf, whose
/// [`insertion_positions`] cannot tell an already-present declaration from a
/// newly added one: it would name the existing line a candidate, remove it,
/// and leave a remainder one non-blank line short, refused for an edit that is
/// a plain admitted rename and nothing else.
///
/// It composes both forms over one file's lines rather than choosing one for
/// the whole file, because all eight of this crate's module slices declare
/// `pub mod spec;` and hold their `#[cfg(test)]` validators in the same
/// `mod.rs`: a mark-drop changes that one file for both reasons at once, and a
/// per-file either/or would refuse the mechanism's own central case. A length
/// difference anywhere but the declaration file is no forced form at all — no
/// other file may ever gain or lose a line.
///
/// The declaration arm carries no raw-length guard of its own — not because
/// none is needed, but because [`a_remainders_gaps_and_content_admit_it`]
/// checks the property in full, length-equality included, and
/// `after.len() > before.len()` is an arithmetic consequence of that property
/// rather than an independent fact about the input. A guard here could refuse
/// no input the leaf would not already refuse, and a clause no input can
/// distinguish from its own absence is a surviving mutant by construction.
#[implements(spec::UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts)]
pub fn admits_forced_edit(before: &str, after: &str, is_declaration_file: bool) -> Result<(), PhaseError> {
    let before: Vec<&str> = before.lines().collect();
    let after: Vec<&str> = after.lines().collect();
    if before.len() == after.len() {
        every_differing_pair_is_a_rename(&before, &after).map_err(PhaseError::from)
    } else if is_declaration_file {
        a_declaration_inserted_and_the_rest_admitted(&before, &after).map_err(PhaseError::from)
    } else {
        Err(line_count_refusal(before.len(), after.len()).into())
    }
}

/// The refusal a before and after whose raw line counts neither arm covers
/// earns, naming both counts: a length difference anywhere but the declaration
/// file is no forced form at all, since no other file may ever gain or lose a
/// line.
///
/// Reached only by the dispatch's third arm — a file that is not the
/// declaration file and whose raw line count changed — never by the
/// declaration-file arm, whose own refusal names the one line a declaration may
/// add instead ([`a_declaration_inserted_and_the_rest_admitted`]).
#[implements(spec::UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts)]
pub fn line_count_refusal(before: usize, after: usize) -> String {
    format!("{before} lines became {after}, which no forced form covers")
}

/// A leaf's own work, not a decision: the two line slices walked in lock step,
/// refusing at the first pair neither identical nor admitted by
/// [`is_forced_rename_line`] and naming it; `Ok(())` once every pair has been
/// checked. Unbounded in how many pairs may differ — one reword can drop the
/// mark from several claims whose validators share a file.
///
/// Precondition this function does not check itself: `before` and `after`
/// must already be the same length — established by
/// [`admits_forced_edit`]'s own equal-counts arm over raw lines, or by
/// [`a_remainders_gaps_and_content_admit_it`]'s own call over
/// [`non_blank_lines`] of `before` and of the remainder, reached only once
/// that function's own gap test has established the two are equal in
/// length. `zip` stops
/// at the shorter slice, so a call made with unequal lengths answers `Ok(())`
/// having checked only the common prefix, silently passing every line beyond
/// it unexamined. Both current callers guard this; the guarantee is theirs,
/// not this function's own.
pub fn every_differing_pair_is_a_rename(before: &[&str], after: &[&str]) -> Result<(), String> {
    before.iter().zip(after.iter()).try_for_each(|(&b, &a)| {
        (b == a || is_forced_rename_line(b, a)).then_some(()).ok_or_else(|| format!("`{b}` became `{a}`, which is not a rename"))
    })
}

/// A leaf's own work: for each index [`insertion_positions`] names over the raw
/// `after`, the candidate's `remainder` — `after` with that one raw line
/// removed — offered to [`a_remainders_gaps_and_content_admit_it`]; `Ok(())` on
/// the first candidate that succeeds, and the refusal naming the one line a
/// declaration may add once every candidate has failed, including when there is
/// no candidate at all.
///
/// The detail is that one line alone, since two line slices carry no file to
/// name; the file itself is [`forced_edit_refusal`]'s to add, from its own
/// `relative`, never this leaf's, which has no parameter that could hold one.
///
/// This function makes no decision of its own and so carries no citation:
/// trying each candidate in turn and returning the first success is a search,
/// and the decision it searches *for* — does *this* candidate's remainder
/// qualify — belongs entirely to the leaf beneath it. An uncited function still
/// falls to the module's own fallback test plan, which is broader than a
/// citation's would be rather than narrower, so a mutant in the loop is still
/// planned against.
pub fn a_declaration_inserted_and_the_rest_admitted(before: &[&str], after: &[&str]) -> Result<(), String> {
    insertion_positions(after)
        .into_iter()
        .find_map(|index| a_remainders_gaps_and_content_admit_it(before, &without(after, index)).ok())
        .ok_or_else(|| format!("no candidate admits inserting `{FORCED_DECLARATION}`, the one line a declaration may add"))
}

/// `lines` with the entry at `index` removed, the rest in their original
/// order: [`a_declaration_inserted_and_the_rest_admitted`]'s own way of
/// turning one of [`insertion_positions`]' raw indices into a candidate
/// remainder, without reading or judging any of the lines it keeps.
fn without<'a>(lines: &[&'a str], index: usize) -> Vec<&'a str> {
    lines.iter().enumerate().filter(|&(i, _)| i != index).map(|(_, &line)| line).collect()
}

/// The decision [`a_declaration_inserted_and_the_rest_admitted`] delegates to
/// per candidate: one flow decision built from two named sub-questions in
/// sequence, taking `before` raw and one candidate's `remainder` — `after` with
/// that one line already removed.
///
/// First, whether [`blank_run_lengths`] of the two are equal in length and,
/// index by index, the remainder's entry is never less than `before`'s, so a
/// blank line may be added at any gap and removed at none. Equal length there
/// is no formality standing in for a content check — it *is* that check: a list
/// of `n` non-blank lines has exactly `n + 1` gaps by [`blank_run_lengths`]'s
/// own construction, so the two gap vectors agree in length exactly when
/// [`non_blank_lines`] of the two do. The one question earns two distinct
/// refusals, because the two ways of failing it admit no other shared detail:
/// an unequal length names the two gap counts themselves, which is where a
/// deleted or appended non-blank line surfaces; a single fallen gap names
/// *which* gap index fell and its two counts, the overall lengths agreeing in
/// that case so that naming them would say nothing.
///
/// Then, only once both hold — the length-equality half thereby guaranteeing
/// [`non_blank_lines`] of `before` and of the remainder are equal in length
/// too — [`every_differing_pair_is_a_rename`] over those two, returned as this
/// function's own answer. The ordering is load-bearing: it is what discharges
/// the equal-length precondition that function states but does not check,
/// whose `zip` would otherwise pass the longer slice's tail over unexamined.
#[implements(spec::ARemaindersGapsMatchBeforesCountAndNeverFall, spec::ARemaindersNonBlankLinesMustStillEachBeAnAdmittedRename)]
pub fn a_remainders_gaps_and_content_admit_it(before: &[&str], remainder: &[&str]) -> Result<(), PhaseError> {
    gaps_admit_it(&blank_run_lengths(before), &blank_run_lengths(remainder))?;
    every_differing_pair_is_a_rename(&non_blank_lines(before), &non_blank_lines(remainder)).map_err(PhaseError::from)
}

/// The gap question itself, in its two named sub-questions: equal in length
/// ([`equal_gap_counts`]), then, only once that holds, never fallen at any
/// index ([`no_gap_fell`]). The two are asked in this order because a fallen
/// gap has nothing to say about vectors that disagree in length to begin
/// with — [`no_gap_fell`]'s own `zip` would otherwise silently stop at the
/// shorter vector, exactly the failure [`every_differing_pair_is_a_rename`]'s
/// own doc comment warns of one layer up.
fn gaps_admit_it(before: &[usize], remainder: &[usize]) -> Result<(), String> {
    equal_gap_counts(before, remainder)?;
    no_gap_fell(before, remainder)
}

/// Whether two gap vectors are equal in length — the content-parity test a
/// list of `n` non-blank lines' `n + 1` gaps makes it — or the refusal naming
/// the two gap counts themselves, in the order the caller gave them.
fn equal_gap_counts(before: &[usize], remainder: &[usize]) -> Result<(), String> {
    (before.len() == remainder.len()).then_some(()).ok_or_else(|| format!("{} gaps became {}", before.len(), remainder.len()))
}

/// Whether no gap in `remainder` is smaller than its counterpart in `before`,
/// index by index — assuming, as its caller guarantees, that the two are
/// already equal in length — or the refusal naming the one gap that fell and
/// its two counts, before and after, in that order.
fn no_gap_fell(before: &[usize], remainder: &[usize]) -> Result<(), String> {
    before
        .iter()
        .zip(remainder)
        .enumerate()
        .try_for_each(|(index, (&b, &r))| (r >= b).then_some(()).ok_or_else(|| format!("gap {index} fell from {b} to {r}")))
}

/// A leaf's own work, not a decision: `lines` walked once, counting the run of
/// blank lines before the first non-blank line, between each consecutive pair
/// of non-blank lines, and after the last, returned in order — one more entry
/// than [`non_blank_lines`] of the same list has lines.
///
/// No branch of its own beyond the counting walk, so like
/// [`every_differing_pair_is_a_rename`] it carries no citation: it is exercised
/// end to end by whichever claim calls the function that calls it.
pub fn blank_run_lengths(lines: &[&str]) -> Vec<usize> {
    lines.split(|line| !is_blank_line(line)).map(<[&str]>::len).collect()
}

/// A leaf's own work, not a decision: `lines` filtered to the ones
/// [`is_blank_line`] does not admit, order preserved, nothing else asked of
/// them.
///
/// The lifetime is written out rather than elided: two elided input lifetimes —
/// the slice's own and that of the `&str`s it holds — leave the compiler no
/// single one to give the returned borrows, so eliding it is `E0106` and not a
/// style choice. One filter and one predicate is no branch, so this carries no
/// citation either.
pub fn non_blank_lines<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines.iter().copied().filter(|line| !is_blank_line(line)).collect()
}

/// The one definition of "blank" this slice has: `line.trim().is_empty()`, true
/// for an empty line and for one carrying only whitespace, false for a line
/// holding any other byte however little of it there is.
///
/// Consulted only from inside [`non_blank_lines`] and [`blank_run_lengths`]; no
/// site above either of them calls it directly. It reads a line's bytes and
/// never the token the line sits inside, so a blank line inside a multi-line
/// string literal — where a blank line is data, not taste — reads blank here
/// exactly as one between two items does.
#[implements(spec::ABlankLineIsEmptyOrWhitespaceOnly)]
pub fn is_blank_line(line: &str) -> bool {
    line.trim().is_empty()
}

/// Every index in `after` whose line reads `pub mod spec;` byte for byte at
/// column zero.
///
/// No leading whitespace is tolerated: an indented `mod spec;` declares a
/// different, private item nested inside an inner `mod` block, which is not the
/// forced form at all. Several candidates are possible, so the search answers
/// them all and its caller tries each in turn.
#[implements(spec::OnlyAnExactPubModSpecAtColumnZeroIsTheAdmittedInsertion)]
pub fn insertion_positions(after: &[&str]) -> Vec<usize> {
    after.iter().enumerate().filter(|(_, line)| **line == FORCED_DECLARATION).map(|(i, _)| i).collect()
}

/// The line the forced declaration is, byte for byte at column zero.
const FORCED_DECLARATION: &str = "pub mod spec;";

/// Whether one changed line pair is a validator rename and nothing else: `fn`
/// the first token of each line — modulo leading whitespace and the modifiers
/// `pub`, `pub(...)`, `async`, `unsafe`, `const` and `extern "..."` — a plain
/// Rust identifier, `[A-Za-z_][A-Za-z0-9_]*`, after it on both sides, and every
/// byte the two lines differ by inside that name token.
///
/// The first-token rule is what settles "which `fn` on a line with two": there
/// is only ever one candidate, and a template's `quote!(fn #name(` or
/// `format!("fn {}(",` begins with neither `fn` nor a modifier and is refused
/// outright. The name token ends at the first non-identifier byte, so a generic
/// list may follow — `fn foo<T: Clone>(` is admitted — and those generics, like
/// the argument list after them, must be identical on both sides.
///
/// It asks nothing about *what* the new name is: no registry, no claim path, no
/// citation. Judging whether a name is the right one belongs to `cargo check
/// --all-targets` and check 14, the only place in this design a claim name is
/// ever asked about. Residual, stated rather than hidden: a `quote!` block or a
/// string literal whose own physical line reads as a plain-identifier function
/// declaration passes this unexamined.
///
/// The three rules live in three items beneath this one — [`name_start`],
/// [`identifier_length`] and [`differs_only_within`], composed through
/// [`name_span`] — because each is independently defeatable and each is a claim
/// of its own: a single body holding all three would let a mutant that defeats
/// one of them be killed by a test written for another.
#[implements(
    spec::AForcedRenameLineCarriesFnAsItsFirstToken,
    spec::AForcedRenameLinesTwoNamesAreBothPlainRustIdentifiers,
    spec::EveryByteAForcedRenameDiffersByLiesInsideTheNameToken,
)]
pub fn is_forced_rename_line(before: &str, after: &str) -> bool {
    name_span(before).zip(name_span(after)).is_some_and(|(before_name, after_name)| differs_only_within(before, after, &before_name, &after_name))
}

/// The byte range a function declaration's own name occupies on a line, or none
/// when the line is not shaped as one: [`name_start`] answers where the name
/// begins and [`identifier_length`] how far it runs, which is nothing at all
/// when what follows `fn` is not a plain Rust identifier.
///
/// The two rules are separate items because each is independently defeatable
/// and each *is* the security property: a rule that merged them would be
/// satisfied by a line defeating either one. `str::get` rather than an index,
/// so a start inside a multi-byte character answers none here rather than
/// panicking in a check that runs at every Phase 2 stop.
#[implements(spec::AForcedRenameLineCarriesFnAsItsFirstToken, spec::AForcedRenameLinesTwoNamesAreBothPlainRustIdentifiers)]
fn name_span(line: &str) -> Option<Range<usize>> {
    let start = name_start(line)?;
    Some(start..start + identifier_length(line.get(start..)?)?)
}

/// Where a function declaration's own name begins on a line, in bytes: `fn`
/// must be the line's first token, modulo leading whitespace and the modifiers
/// `pub`, `pub(...)`, `async`, `unsafe`, `const` and `extern "..."`, and the
/// answer is the first byte after the whitespace following it.
///
/// None for a line whose first token is anything else — `quote!(fn #name(` and
/// `format!("fn {}(",` begin with neither `fn` nor a modifier — which is also
/// what settles "which `fn` on a line with two": the line's own first token is
/// the only candidate there ever is.
///
/// The loop carries `rest`, a `&str` rebound to a strictly shorter suffix of
/// `line` on every pass — never a `usize` index advanced by arithmetic — so
/// termination is structural rather than incidental: each arm that loops again
/// consumes at least the matched word's own bytes before rebinding `rest`,
/// and a mutation that skipped that consumption would fail to compile the
/// slice it rebinds to, not spin. Only the `fn` arm still turns a suffix back
/// into a byte offset, once, by subtracting its remaining length from
/// `line`'s own. It is not the only arithmetic here: the `pub` and `extern`
/// arms each advance past a matched closing delimiter with `close + 1`, an
/// index computed from `str::find`, safe because `find` on an ASCII
/// delimiter always returns a char boundary.
#[implements(spec::AForcedRenameLineCarriesFnAsItsFirstToken)]
fn name_start(line: &str) -> Option<usize> {
    let mut rest = line;
    loop {
        rest = rest.trim_start();
        let len = identifier_length(rest)?;
        let word = &rest[..len];
        let after_word = &rest[len..];
        match word {
            "fn" => {
                let after_space = after_word.trim_start();
                return Some(line.len() - after_space.len());
            }
            "pub" => {
                let mut next = after_word;
                if let Some(after_paren) = next.strip_prefix('(') {
                    let close = after_paren.find(')')?;
                    next = &after_paren[close + 1..];
                }
                rest = next;
            }
            "async" | "unsafe" | "const" => rest = after_word,
            "extern" => {
                let after_space = after_word.trim_start();
                let quoted = after_space.strip_prefix('"')?;
                let close = quoted.find('"')?;
                rest = &quoted[close + 1..];
            }
            _ => return None,
        }
    }
}

/// How far a plain Rust identifier runs at the start of `rest`, in bytes: a
/// letter or underscore, then letters, digits or underscores, ending at the
/// first byte that is none of those — so a generic list may follow the name,
/// and `foo<T: Clone>(` answers three.
///
/// None when the first byte is neither a letter nor an underscore, which is
/// what refuses an interpolation placeholder (`#name`) or a format hole (`{}`)
/// as a name on either side.
#[implements(spec::AForcedRenameLinesTwoNamesAreBothPlainRustIdentifiers)]
fn identifier_length(rest: &str) -> Option<usize> {
    let mut chars = rest.char_indices();
    let (_, first) = chars.next()?;
    (first.is_ascii_alphabetic() || first == '_').then_some(())?;
    Some(chars.find(|(_, c)| !(c.is_ascii_alphanumeric() || *c == '_')).map_or(rest.len(), |(i, _)| i))
}

/// Whether two lines already shaped as function declarations differ only inside
/// their own name tokens: the bytes before each name are identical and so are
/// the bytes after it, so the generics, the argument list and everything else
/// the line carries are unchanged and the rename is the whole of the change.
#[implements(spec::EveryByteAForcedRenameDiffersByLiesInsideTheNameToken)]
fn differs_only_within(before: &str, after: &str, before_name: &Range<usize>, after_name: &Range<usize>) -> bool {
    before[..before_name.start] == after[..after_name.start] && before[before_name.end..] == after[after_name.end..]
}

/// Whether a changed, crate-relative path is judged by the forced-edit rule at
/// all: admitted by the **staging** predicate for Phase 2's widened row, and
/// not admitted by that same predicate for the claims file alone.
///
/// Two clauses, and no third. It asks [`matches_any`] — what
/// [`staged_paths`]/`integrity::outside_policy_clean` already judge a commit's
/// contents by — and never [`verdict_of`], which answers whether the agent may
/// *write* a file: the risk this rule controls is what a commit carries. The
/// two predicates differ exactly on the files `admits_file` refuses that
/// `matches_any` does not — a colocated `lld.md` foremost — and widening the
/// row without switching to `matches_any` would let one through unjudged.
/// "In scope" here means read and judged, so a sibling slice's file, swept in
/// for a crate-root seat by the bare `src` prefix, is in scope and refused by
/// name; subtracting it would exempt it from the one check compensating for
/// `git add`'s inability to express a subtraction. The claims file and
/// `src/spec/mod.rs` are excluded by the second clause alone, never read.
#[implements(spec::ForcedEditScopeIsTheStagedWidenedRowLessTheSpecFiles)]
pub fn forced_edit_scope(relative: &Path, seat: Seat, claims: &Path, code: &SliceCode) -> bool {
    let widened_row = allowed_paths(Phase::Two, seat, claims, code);
    matches_any(relative, &widened_row) && !matches_any(relative, &spec_files(claims))
}

/// The one file consequence (1) targets for one seat, crate-relative:
/// `src/lib.rs` for a crate-root seat, whose `code.dir` *is* its crate's `src`;
/// else the `mod.rs` under the slice's directory where that file is on disk;
/// else the sibling `<dir>.rs` [`SliceCode::module_file`]'s own formula names.
///
/// Resolved by existence rather than by that formula, and in that order.
/// `src/<slice>.rs` exists for **zero** of the eight module slices this crate
/// holds; every one declares its children in `src/<slice>/mod.rs`. The formula
/// has never been wrong in a way anything could observe, because
/// [`allowed_paths`] chains it with the bare directory entry, which
/// prefix-matches the real `mod.rs` whatever the sibling formula names — sound
/// as a member of a union, unsound as the file *identity* this rule compares
/// each changed entry against, which is what makes this the first place its
/// narrowness is load-bearing. The order matters: the existence test has no
/// antecedent condition and so always matches once tried, so the structural
/// crate-root test is asked first or `src/lib.rs` is never reached at all.
#[implements(spec::TheForcedDeclarationFileIsResolvedByExistenceInThatOrder)]
pub fn forced_declaration_file(crate_root: &Path, code: &SliceCode) -> PathBuf {
    if code.dir == Path::new(CRATE_SRC) {
        return PathBuf::from("src/lib.rs");
    }
    let mod_rs = code.dir.join("mod.rs");
    if crate_root.join(&mod_rs).exists() { mod_rs } else { code.dir.with_extension("rs") }
}

/// The refusal a failed forced-edit judgment earns: [`refusal_reason`]'s own
/// shape — the discipline row tagged for the phase, what the phase may still
/// write, and what to do instead — with `detail`, the leaf's own bare string,
/// standing in for the generic "is not Phase N's to write" opening.
///
/// A sibling of [`refusal_reason`] rather than a widened version of it: the
/// `lld-review` shape check holds a row describing that function to the four
/// arguments the source already declares, so widening it could never agree with
/// its own Shape row. No item before this one joined those four arguments to
/// the line pair or the line counts the leaves compute.
#[implements(spec::AForcedEditRefusalCarriesTheLeafsDetailInRefusalReasonsShape)]
pub fn forced_edit_refusal(project: &Project, phase: Phase, relative: &Path, allowed: &[PathBuf], detail: &str) -> String {
    let rows = discipline_rows(project, phase).unwrap_or_default();
    let permitted: Vec<String> = allowed.iter().map(|p| format!("`{}`", p.display())).collect();
    format!(
        "`{}`: {detail}\n\nThe skill's rule for this moment:\n{}\n\nIn this phase you may write only {}. \
         Proceed within those paths, or end with a ```stop block naming the decision this needs.",
        relative.display(),
        rows.join("\n"),
        permitted.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phase::fixture;
    use lid_rs::validates;

    fn paths(list: &[&str]) -> Vec<PathBuf> {
        list.iter().map(PathBuf::from).collect()
    }

    /// The slice `hello` in an ordinary crate at `/w/app`, with no companion.
    fn own_only() -> SliceCrates {
        SliceCrates { slice: "hello".to_string(), own: PathBuf::from("/w/app"), companion: None }
    }

    /// The slice `hello` in a proc-macro crate at `/w/mac` whose companion
    /// is `/w/app`.
    fn with_companion() -> SliceCrates {
        SliceCrates { slice: "hello".to_string(), own: PathBuf::from("/w/mac"), companion: Some(PathBuf::from("/w/app")) }
    }

    /// The claims file of the notional fixtures' slice `hello`. Their crates
    /// are paths and not a tree, so no directory of that slice holds a
    /// document and the layout they stand in is the pre-migration one, whose
    /// claims file is the crate's `src/spec/<module>.rs` — under no slice's
    /// directory, so nothing beside the slice's code is another phase's.
    /// `colocated` below is the tree where it is.
    const NOTIONAL_CLAIMS: &str = "src/spec/hello.rs";

    /// Where a slice's code is, spelled for a slice that is a module of its
    /// crate: `src/<module>`, with no other slice's directory under it. It is
    /// what the layout's door answers for such a slice, so a test that spells
    /// it asks about the judging half alone — which is why both shapes are
    /// also asked through the door itself, [`resolved_code`] below.
    fn module_code(slice: &str) -> SliceCode {
        SliceCode::of_module(slice)
    }

    /// The slice's code as the layout answers it, for a fixture whose tree is
    /// on disk: `SliceCode::of_own_crate`, the door the hook asks.
    ///
    /// A crate-root slice's directory is its crate's `src`, and the module
    /// slices that crate holds sit inside it; neither fact is observable
    /// through a `SliceCode` a test spells for itself, and a test that spelled
    /// one would be asking whether the judging half still judges rather than
    /// whether the directory and the subtraction are the layout's.
    fn resolved_code(project: &Project, crates: &SliceCrates) -> SliceCode {
        SliceCode::of_own_crate(project, crates).expect("the layout answers for the slice's code")
    }

    /// Whether a phase refuses a target for these crates, whose slice keeps
    /// its claims in `claims` and its code where `code` says.
    fn refused_with(crates: &SliceCrates, claims: &Path, code: &SliceCode, phase: Phase, target: &Path) -> bool {
        matches!(allowed(phase, crates, claims, code, target), Verdict::Refused(_))
    }

    /// Whether a phase refuses a target for these crates, whose slice keeps
    /// its claims in `claims`.
    fn refused_for(crates: &SliceCrates, claims: &str, phase: Phase, target: &str) -> bool {
        refused_with(crates, Path::new(claims), &module_code(&crates.slice), phase, Path::new(target))
    }

    /// Whether a phase refuses a target under `/w/app`, the one crate.
    fn refused(phase: Phase, target: &str) -> bool {
        refused_for(&own_only(), NOTIONAL_CLAIMS, phase, target)
    }

    /// Asserts whether each target is refused for the notional crates at this
    /// phase.
    fn check_refusals(crates: &SliceCrates, phase: Phase, cases: &[(&str, bool)]) {
        for (target, expected) in cases {
            assert_eq!(refused_for(crates, NOTIONAL_CLAIMS, phase, target), *expected, "{phase:?} {target}");
        }
    }

    /// `check_refusals_under` with the slice's code asked of the layout too,
    /// and each case put to every phase sharing one row.
    ///
    /// The code below is `resolved_code`'s and not a spelled `src/<module>`,
    /// which is the whole of what a crate-root slice's fixture is for: the
    /// directory the row admits and the other slices' directories it
    /// subtracts are both the layout's answer, and a test that spelled either
    /// would pass while the door that answers them did not exist.
    fn check_refusals_resolved(project: &Project, crates: &SliceCrates, phases: &[Phase], cases: &[(&str, bool)]) {
        let root = project.root().expect("the fixture's workspace root");
        let claims = layout::spec_file(project, &crates.slice).expect("the fixture's crate holds the slice's document");
        let code = resolved_code(project, crates);
        for (phase, (target, expected)) in phases.iter().flat_map(|phase| cases.iter().map(move |case| (*phase, case))) {
            assert_eq!(refused_with(crates, &claims, &code, phase, &root.join(target)), *expected, "{phase:?} {target}");
        }
    }

    /// `check_refusals` for a fixture whose tree is on disk: the targets are
    /// named relative to the workspace root, and the slice's claims file is
    /// the layout's own answer for that tree — the door the hook asks, so the
    /// crate whose layout is read is the fixture's and not this test's idea
    /// of it.
    fn check_refusals_under(project: &Project, crates: &SliceCrates, phase: Phase, cases: &[(&str, bool)]) {
        let root = project.root().expect("the fixture's workspace root");
        let claims = layout::spec_file(project, &crates.slice).expect("the fixture's crate holds the slice's document");
        let claims = claims.display().to_string();
        for (target, expected) in cases {
            let under = root.join(target).display().to_string();
            assert_eq!(refused_for(crates, &claims, phase, &under), *expected, "{phase:?} {target}");
        }
    }

    /// The slice `m` in the colocated layout, in a two-member workspace: its
    /// directory under `owner` is code and intent at once — `lld.md`,
    /// `spec.rs` and the human's `compile-time-accepted` beside the module
    /// and a leaf — and `app`, the companion, holds the same slice's claims
    /// file, the module citing them, and a `tests/ui` fixture. The
    /// pre-migration document is removed, so the slice is in one layout and
    /// not in both.
    ///
    /// The tree is real because which file of a directory is the slice's
    /// claims file is a layout question, and the layout is read from where
    /// the slice's document is. A notional path answers the pre-migration
    /// layout, where no directory of a slice holds its intent at all, and a
    /// test asking about one cannot see the widening colocation causes.
    ///
    /// The project is returned with the crates because it is what the layout
    /// is asked through: the workspace root the targets are named under, and
    /// the slice's claims file, are both read from it rather than assumed
    /// here — the same two answers the hook has when it judges an edit.
    fn colocated(name: &str) -> (Project, SliceCrates) {
        let (root, project) = fixture::two_member_workspace(name, "", "");
        std::fs::remove_dir_all(root.join("owner/docs")).expect("the pre-migration document");
        write_tree(&root, &[
            ("owner/src/m/lld.md", "# m\n"),
            ("owner/src/m/mod.rs", "//! The m slice.\n"),
            ("owner/src/m/spec.rs", "//! Claims of m.\n"),
            ("owner/src/m/leaf.rs", "//! A leaf of m.\n"),
            ("owner/src/m/compile-time-accepted", ""),
            ("app/src/m/mod.rs", "//! m's presence in app.\n"),
            ("app/src/m/spec.rs", "//! Claims of m.\n"),
            ("app/src/m/leaf.rs", "//! A leaf of m.\n"),
            ("app/tests/ui/fail.rs", "fn main() {}\n"),
        ]);
        let crates = SliceCrates { slice: "m".to_string(), own: root.join("owner"), companion: Some(root.join("app")) };
        (project, crates)
    }

    /// The crate-root form, in a crate that also holds a module slice: the
    /// member `owner` is the slice `owner`, its `src/lld.md` making the crate
    /// itself the slice its package is named for, and `owner/src/inner` is
    /// the module slice `inner` that the same crate holds. The pre-migration
    /// document `two_member_workspace` leaves is removed, so each slice is in
    /// one layout and not in both.
    ///
    /// This is the shape the policy had never been asked about, and the only
    /// one in which the two halves of the rule differ: the slice's directory
    /// is its crate's `src`, so another slice's directory lies *inside* it
    /// and the directory entry alone hands that slice's code over. The
    /// workspace's own `cargo-lid-rs` is this shape with eight module slices
    /// under it; `owner` holds one, which is the same fact.
    ///
    /// `app` stays as the two-member fixture makes it — a member holding no
    /// document at all — so the crate the layout resolves for the slice is
    /// found among members rather than assumed to be the only one.
    fn rooted(name: &str) -> (Project, SliceCrates) {
        let (root, project) = fixture::two_member_workspace(name, "", "");
        std::fs::remove_dir_all(root.join("owner/docs")).expect("the pre-migration document");
        write_tree(&root, &[
            ("owner/src/lld.md", "# owner\n"),
            ("owner/src/lib.rs", "//! The owner crate, which is the slice.\n"),
            ("owner/src/spec.rs", "//! Claims of owner.\n"),
            ("owner/src/leaf.rs", "//! A leaf of owner.\n"),
            ("owner/src/inner/lld.md", "# inner\n"),
            ("owner/src/inner/mod.rs", "//! The inner slice.\n"),
            ("owner/src/inner/leaf.rs", "//! A leaf of inner.\n"),
        ]);
        let crates = SliceCrates { slice: "owner".to_string(), own: root.join("owner"), companion: None };
        (project, crates)
    }

    /// Writes a fixture's tree under `root`, making the directories above
    /// each file: the one place either fixture puts its files, so that the
    /// two differ in their trees and in nothing else.
    fn write_tree(root: &Path, tree: &[(&str, &str)]) {
        for (relative, content) in tree {
            let path = root.join(relative);
            std::fs::create_dir_all(path.parent().expect("the path has a parent")).expect("create the directories");
            std::fs::write(path, content).expect("write the file");
        }
    }

    #[test]
    #[validates(spec::TheSlicesCrateIsTheOneHoldingItsLld)]
    fn the_slices_crate_is_the_one_holding_its_lld() {
        let workspace = fixture::workspace();
        let expected = Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().expect("dir");
        assert_eq!(slice_crate(&workspace, "phase").expect("found").canonicalize().expect("dir"), expected);
        let macros = slice_crate(&workspace, "lid-rs-macros").expect("found");
        assert!(macros.ends_with("lid-rs-macros"), "{}", macros.display());
        let err = String::from(slice_crate(&workspace, "skill").expect_err("a workspace-only slice has no crate"));
        assert!(err.contains("skill"), "{err}");
    }

    #[test]
    #[validates(spec::TheSlicesCrateIsTheOneHoldingItsLld)]
    fn the_slices_crate_is_found_wherever_the_layout_puts_its_document() {
        // `owner` holds `docs/intent/m/lld.md`; `app` is given a slice whose
        // document has already moved beside its code. Both stand at once
        // throughout the migration, so a policy that knew only the old form
        // would lose every slice the migration has already touched — and the
        // real workspace above, where nothing has moved yet, cannot show it.
        let (dir, project) = fixture::two_member_workspace("policy-either-layout", "", "");
        std::fs::create_dir_all(dir.join("app/src/moved")).expect("the slice's directory");
        std::fs::write(dir.join("app/src/moved/lld.md"), "# moved\n").expect("the moved document");
        assert_eq!(
            (slice_crate(&project, "m").expect("found"), slice_crate(&project, "moved").expect("found")),
            (dir.join("owner"), dir.join("app"))
        );
        // And a slice no member holds is refused naming both forms looked for,
        // not only the one the migration is leaving.
        let unheld = String::from(slice_crate(&project, "nobody").expect_err("no member holds a document named `nobody`"));
        assert!(unheld.contains("docs/intent/nobody/lld.md") && unheld.contains("beside the code"), "{unheld}");
    }

    #[test]
    #[validates(spec::PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits)]
    fn phase_two_may_write_only_the_own_crates_spec_files() {
        // The two spec files, and after them the location the two forced
        // forms need: the slice's module file, where the `pub mod spec;` the
        // claims file compels goes, and the slice's directory, where a
        // validator a dropped mark compels renaming may be in any file.
        assert_eq!(
            allowed_paths(Phase::Two, Seat::Own, Path::new(NOTIONAL_CLAIMS), &module_code("hello")),
            paths(&["src/spec/hello.rs", "src/spec/mod.rs", "src/hello.rs", "src/hello"])
        );
        check_refusals(&own_only(), Phase::Two, &[
            ("/w/app/src/spec/hello.rs", false),
            ("/w/app/src/hello.rs", false),
            ("/w/app/src/hello/part.rs", false),
            ("/w/app/src/hello/fixture.json", true),
            ("/w/app/docs/intent/hello/lld.md", true),
            ("/w/app/tests/ui/fail.rs", true),
        ]);
        // With a companion, the own crate is still judged by its own row.
        check_refusals(&with_companion(), Phase::Two, &[("/w/mac/src/spec/mod.rs", false), ("/w/mac/src/lib.rs", true)]);
        // Colocated, the row is the layout's answer and not the slice's name
        // spelled into the old path — and the claims file lies inside the
        // slice's directory, where the rule keeping later phases out of it
        // would refuse Phase 2 the one file it exists to write. Asserting
        // this against a notional path cannot see either: the fixture is a
        // tree so that the layout is read rather than assumed.
        let (project, crates) = colocated("phase_two_colocated");
        assert_eq!(
            allowed_paths(
                Phase::Two,
                Seat::Own,
                &layout::spec_file(&project, "m").expect("the slice's claims file"),
                &module_code(&crates.slice)
            ),
            paths(&["src/m/spec.rs", "src/spec/mod.rs", "src/m.rs", "src/m"])
        );
        // The declaration file and a validator's file are both Rust source
        // under the slice's directory, and both are this row's; the intent
        // colocation puts beside them is nobody's, whatever the entry admits.
        check_refusals_under(&project, &crates, Phase::Two, &[
            ("owner/src/m/spec.rs", false),
            ("owner/src/m/mod.rs", false),
            ("owner/src/m/leaf.rs", false),
            ("owner/src/m/lld.md", true),
            ("owner/src/m/compile-time-accepted", true),
        ]);
        // And the exclusion still holds where the row does not name the file:
        // Phases 3 to 7 reach it through the directory entry and are refused.
        check_refusals_under(&project, &crates, Phase::Three, &[("owner/src/m/spec.rs", true)]);
        check_refusals_under(&project, &crates, Phase::Five, &[("owner/src/m/spec.rs", true)]);
        // A crate-root seat's widened half is its crate's `src`, and the
        // module slice that crate holds under it is still that slice's:
        // widening Phase 2's row hands it no other slice's code.
        let (rooted_project, rooted_crates) = rooted("phase_two_crate_root");
        check_refusals_resolved(&rooted_project, &rooted_crates, &[Phase::Two], &[
            ("owner/src/spec.rs", false),
            ("owner/src/lib.rs", false),
            ("owner/src/inner/mod.rs", true),
            ("owner/src/lld.md", true),
        ]);
    }

    #[test]
    #[validates(spec::PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices)]
    fn phases_three_and_four_may_write_the_own_crates_slice_code_and_library_root_not_its_intent_nor_another_slices() {
        // The crate-root form: the half of this claim the rename added, and
        // the form no test had ever reached. The slice's directory is its
        // crate's `src`, so the module slice the same crate holds sits inside
        // it — `inner`'s module and its leaf are `inner`'s however wide the
        // entry that admitted them — while the intent beside the code and the
        // claims file the layout names there are refused as in any shape, and
        // the crate's own `src/lib.rs` and leaves are this slice's code.
        let (project, crates) = rooted("policy-crate-root-three-four");
        let crate_root_cases = [
            ("owner/src/inner/mod.rs", true),
            ("owner/src/inner/leaf.rs", true),
            ("owner/src/lld.md", true),
            ("owner/src/spec.rs", true),
            ("owner/src/leaf.rs", false),
            ("owner/src/lib.rs", false),
        ];
        check_refusals_resolved(&project, &crates, &[Phase::Three, Phase::Four], &crate_root_cases);
        // That shape's row, asserted below beside the module shape's.
        // `src/spec.rs` is the claims file the layout answers for a crate-root
        // slice; no row but Phase 2's turns on it.
        let crate_root_row = allowed_paths(Phase::Three, Seat::Own, Path::new("src/spec.rs"), &resolved_code(&project, &crates));
        // A module slice is unchanged by the subtraction — its directory
        // holds no other slice's — and is asked here through the same door,
        // so that what the row admits under it is read from the layout and
        // not spelled: the design document Phase 1 settles, the claims Phase
        // 2 owns, and the human's acceptance of running this slice's code at
        // compile time are none of them this phase's, and the Rust source
        // beside them and the library root declaring the module are.
        let (module_project, module_crates) = colocated("policy-own-code-three-four");
        let own = SliceCrates { companion: None, ..module_crates };
        let module_cases = [
            ("owner/src/m/lld.md", true),
            ("owner/src/m/spec.rs", true),
            ("owner/src/m/compile-time-accepted", true),
            ("owner/src/m/mod.rs", false),
            ("owner/src/m/leaf.rs", false),
            ("owner/src/lib.rs", false),
        ];
        check_refusals_resolved(&module_project, &own, &[Phase::Three, Phase::Four], &module_cases);
        // The rows themselves, one per shape: a module slice's module file,
        // directory and library root, and a crate-root slice's `src` with no
        // module file at all — the `src.rs` a sibling spelling would name is
        // beside that directory rather than in it and is no slice's.
        let module = module_code("hello");
        let module_row = paths(&["src/hello.rs", "src/hello", "src/lib.rs"]);
        assert_eq!(
            (crate_root_row, allowed_paths(Phase::Three, Seat::Own, Path::new(NOTIONAL_CLAIMS), &module)),
            (paths(&["src", "src/lib.rs"]), module_row.clone())
        );
        assert_eq!(allowed_paths(Phase::Four, Seat::Own, Path::new(NOTIONAL_CLAIMS), &module), module_row);
        // Before the migration the claims file is the crate's
        // `src/spec/<module>.rs`, under no slice's directory: a `spec.rs`
        // beside the code is then nobody's claims file and this phase's Rust
        // source like any other, and a sibling whose name merely begins with
        // the slice's is no part of the slice's directory.
        check_refusals(&own_only(), Phase::Three, &[
            ("/w/app/src/hello/policy.rs", false),
            ("/w/app/src/hello/spec.rs", false),
            ("/w/app/src/spec/hello.rs", true),
            ("/w/app/src/hello_extra.rs", true),
        ]);
    }

    #[test]
    #[validates(spec::PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices)]
    fn phases_five_and_seven_may_write_only_the_own_crates_slice_code_not_its_intent_nor_another_slices() {
        // The crate-root form, where this row had no escape at all: it
        // carries no `src/lib.rs`, so a directory spelled from the slice's
        // name left these phases nothing to write, and the layout's directory
        // taken whole would hand them every module slice the crate holds.
        // `owner/src/lib.rs` is admitted here — not by a row entry, but as
        // Rust source of the slice whose code that crate's `src` is.
        let (project, crates) = rooted("policy-crate-root-five-seven");
        let crate_root_cases = [
            ("owner/src/inner/mod.rs", true),
            ("owner/src/inner/leaf.rs", true),
            ("owner/src/lld.md", true),
            ("owner/src/spec.rs", true),
            ("owner/src/leaf.rs", false),
            ("owner/src/lib.rs", false),
        ];
        check_refusals_resolved(&project, &crates, &[Phase::Five, Phase::Seven], &crate_root_cases);
        // That shape's row is the one directory and nothing else: no module
        // file, and no library root of its own. `src/spec.rs` is the claims
        // file the layout answers for it; no row but Phase 2's turns on it.
        let crate_root_row = allowed_paths(Phase::Five, Seat::Own, Path::new("src/spec.rs"), &resolved_code(&project, &crates));
        // A module slice, through the same door: its intent is no phase's,
        // its code is these phases', and the library root — the slice's own
        // for the shape above — is Phases 3 and 4's row here.
        let (module_project, module_crates) = colocated("policy-own-code-five-seven");
        let own = SliceCrates { companion: None, ..module_crates };
        let module_cases = [
            ("owner/src/m/lld.md", true),
            ("owner/src/m/spec.rs", true),
            ("owner/src/m/compile-time-accepted", true),
            ("owner/src/lib.rs", true),
            ("owner/src/m/mod.rs", false),
            ("owner/src/m/leaf.rs", false),
        ];
        check_refusals_resolved(&module_project, &own, &[Phase::Five, Phase::Seven], &module_cases);
        let module = module_code("hello");
        let module_row = paths(&["src/hello.rs", "src/hello"]);
        assert_eq!(
            (crate_root_row, allowed_paths(Phase::Five, Seat::Own, Path::new(NOTIONAL_CLAIMS), &module)),
            (paths(&["src"]), module_row.clone())
        );
        assert_eq!(allowed_paths(Phase::Seven, Seat::Own, Path::new(NOTIONAL_CLAIMS), &module), module_row);
        // The module file is this row's; the document under the old layout's
        // path in the slice's own crate is not.
        check_refusals(&own_only(), Phase::Seven, &[("/w/app/src/hello.rs", false), ("/w/app/docs/intent/hello/lld.md", true)]);
        // And the own crate's row admits no fixtures, even when the companion's does.
        check_refusals(&with_companion(), Phase::Five, &[("/w/mac/tests/ui/fail.rs", true), ("/w/mac/src/hello/part.rs", false)]);
    }

    #[test]
    #[validates(spec::PathsOutsideTheSlicesCratesAreRefusedBeforeThePolicy)]
    fn paths_outside_the_slices_crates_are_refused_before_the_policy() {
        let targets = ["/w/app/src/hello/../../Cargo.toml", "/w/app/src/hello/../spec/hello.rs", "/etc/passwd", "/w/other/src/hello.rs", "src/hello.rs"];
        for target in targets {
            assert!(refused(Phase::Three, target), "{target}");
        }
    }

    #[test]
    #[validates(spec::PathsOutsideTheSlicesCratesAreRefusedBeforeThePolicy)]
    fn a_path_under_neither_crate_is_refused_before_either_table() {
        // Under neither crate, or reached through a parent component from
        // either — even one that resolves inside — is refused as outside.
        let targets = ["/w/other/src/hello.rs", "/w/app/src/hello/../../Cargo.toml", "/w/mac/../app/src/hello.rs", "/w/app/../mac/src/hello.rs"];
        for target in targets {
            let crates = with_companion();
            let code = module_code(&crates.slice);
            let Verdict::Refused(why) = allowed(Phase::Three, &crates, Path::new(NOTIONAL_CLAIMS), &code, Path::new(target)) else {
                panic!("{target} was allowed")
            };
            assert!(why.contains("outside the slice's crates"), "{target}: {why}");
        }
    }

    #[test]
    #[validates(spec::PathsOutsideTheSlicesCratesAreRefusedBeforeThePolicy)]
    fn a_target_is_seated_and_made_crate_relative_without_parent_components() {
        let crates = with_companion();
        let cases = [
            ("/w/mac/src/hello.rs", Some((Seat::Own, PathBuf::from("src/hello.rs")))),
            ("/w/app/tests/ui/fail.rs", Some((Seat::Companion, PathBuf::from("tests/ui/fail.rs")))),
            ("/w/mac/src/../Cargo.toml", None),
            ("/w/app/../mac/src/hello.rs", None),
        ];
        for (target, expected) in cases {
            assert_eq!(crates.seat_of(Path::new(target)), expected, "{target}");
        }
        assert_eq!(own_only().seat_of(Path::new("/w/other/src/hello.rs")), None, "no companion: under the own crate or nowhere");
    }

    #[test]
    #[validates(spec::APathUnderTheCompanionIsJudgedByTheCompanionsTable)]
    fn a_path_under_the_companion_is_judged_by_the_companions_table() {
        let crates = with_companion();
        // At Phase 5 the two rows differ: fixtures are the companion's to write.
        check_refusals(&crates, Phase::Five, &[("/w/app/tests/ui/fail.rs", false), ("/w/mac/tests/ui/fail.rs", true)]);
        // Each row is relative to its own crate: the union, not one set. The
        // companion's Phase 2 row names its module directory's `spec.rs`
        // (`seat_claims`), whatever the own crate's claims file is, and its
        // library root is no part of that row.
        check_refusals(&crates, Phase::Two, &[("/w/app/src/hello/spec.rs", false), ("/w/app/src/lib.rs", true)]);
        assert_ne!(
            allowed_paths(Phase::Five, Seat::Own, Path::new(NOTIONAL_CLAIMS), &module_code("hello")),
            allowed_paths(Phase::Five, Seat::Companion, Path::new(NOTIONAL_CLAIMS), &module_code("hello"))
        );
    }

    #[test]
    #[validates(spec::PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits)]
    fn phase_two_may_write_only_the_companions_spec_files() {
        // The row is reached through the doors that resolve the seat's
        // claims file — `workspace_paths` for the staged set, `allowed` for
        // the verdict — never through `allowed_paths` with a claims path of
        // this test's choosing, which would assert the own-crate answer the
        // claim refuses. A module slice under a companion: the companion's
        // row is its module directory's `spec.rs` and `src/spec/mod.rs`, and
        // the verdict admits those two there and nothing else.
        let (project, crates) = colocated("policy-companion-spec-two");
        assert_eq!(
            workspace_paths(&project, Phase::Two, &crates).expect("both under the root"),
            paths(&[
                "owner/src/m/spec.rs",
                "owner/src/spec/mod.rs",
                "owner/src/m.rs",
                "owner/src/m",
                "app/src/m/spec.rs",
                "app/src/spec/mod.rs",
                "app/src/m.rs",
                "app/src/m",
            ])
        );
        // The widened half here is the slice's module file and directory in
        // the companion, and `tests/ui` is excluded from it: a compile-failure
        // fixture and its `.stderr` are neither forced form, so no Phase 2
        // gains a path to one.
        let cases = [
            ("app/src/m/spec.rs", false),
            ("app/src/spec/mod.rs", false),
            ("app/src/m/mod.rs", false),
            ("app/src/m/leaf.rs", false),
            ("app/src/lib.rs", true),
            ("app/tests/ui/fail.rs", true),
        ];
        check_refusals_under(&project, &crates, Phase::Two, &cases);
        // A hyphenated slice: the companion's file is its module directory's,
        // spelled in snake_case, and neither the slice's name spelled under
        // `src/spec/` nor the own crate's claims file placed under the
        // companion is the row's.
        let crates = SliceCrates { slice: "phase-gate".to_string(), ..with_companion() };
        check_refusals(&crates, Phase::Two, &[("/w/app/src/phase_gate/spec.rs", false), ("/w/app/src/spec/phase_gate.rs", true), ("/w/app/src/spec/hello.rs", true)]);
    }

    #[test]
    #[validates(spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims)]
    fn phases_three_and_four_may_write_the_companions_slice_module_and_library_root() {
        let expected = paths(&["src/hello.rs", "src/hello", "src/lib.rs"]);
        assert_eq!(allowed_paths(Phase::Three, Seat::Companion, Path::new(NOTIONAL_CLAIMS), &module_code("hello")), expected);
        assert_eq!(allowed_paths(Phase::Four, Seat::Companion, Path::new(NOTIONAL_CLAIMS), &module_code("hello")), expected);
        // `src/lib.rs` is where the hand-authored edges go; fixtures and claims are not this row's.
        check_refusals(&with_companion(), Phase::Four, &[("/w/app/src/lib.rs", false)]);
        check_refusals(&with_companion(), Phase::Three, &[("/w/app/tests/ui/fail.rs", true), ("/w/app/src/spec/hello.rs", true)]);
        // And what the row admits under the slice's directory is Rust source:
        // an asset there is refused, the companion holding no row for one.
        check_refusals(&with_companion(), Phase::Three, &[("/w/app/src/hello/fixture.json", true)]);
    }

    #[test]
    #[validates(spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims)]
    fn phases_five_and_seven_may_write_the_companions_slice_module_and_ui_fixtures() {
        let expected = paths(&["src/hello.rs", "src/hello", "tests/ui"]);
        assert_eq!(allowed_paths(Phase::Five, Seat::Companion, Path::new(NOTIONAL_CLAIMS), &module_code("hello")), expected);
        assert_eq!(allowed_paths(Phase::Seven, Seat::Companion, Path::new(NOTIONAL_CLAIMS), &module_code("hello")), expected);
        // The fixtures are `tests/ui` alone; the library root is not this row's.
        check_refusals(&with_companion(), Phase::Seven, &[("/w/app/tests/ui/fail.rs", false), ("/w/app/tests/other.rs", true)]);
        check_refusals(&with_companion(), Phase::Five, &[("/w/app/src/hello/part.rs", false), ("/w/app/src/lib.rs", true)]);
        // And what the row admits under the slice's directory is Rust source:
        // an asset there is refused, `tests/ui` being where a fixture lives.
        check_refusals(&with_companion(), Phase::Five, &[("/w/app/src/hello/fixture.json", true)]);
    }

    #[test]
    #[validates(spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims)]
    fn phases_three_and_four_may_write_the_companions_slice_code_and_library_root_not_its_claims() {
        let (project, crates) = colocated("policy-companion-code-three-four");
        let cases = [
            // The claims the companion holds for this slice — the layout's
            // answer for it, placed there rather than in the slice's own
            // crate — are Phase 2's, and the directory entry admitted them.
            ("app/src/m/spec.rs", true),
            // The rule is positive: what these phases write under the
            // slice's directory is Rust source, so an asset is refused
            // without the policy learning its name.
            ("app/src/m/fixture.json", true),
            // Fixtures are Phases 5 and 7's row, not this one's.
            ("app/tests/ui/fail.rs", true),
            ("app/src/m/mod.rs", false),
            ("app/src/m/leaf.rs", false),
            ("app/src/lib.rs", false),
        ];
        check_refusals_under(&project, &crates, Phase::Three, &cases);
        check_refusals_under(&project, &crates, Phase::Four, &cases);
    }

    #[test]
    #[validates(spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims)]
    fn phases_five_and_seven_may_write_the_companions_slice_code_and_ui_fixtures_not_its_claims() {
        let (project, crates) = colocated("policy-companion-code-five-seven");
        let cases = [
            ("app/src/m/spec.rs", true),
            ("app/src/m/fixture.json", true),
            // The library root is Phases 3 and 4's row, not this one's.
            ("app/src/lib.rs", true),
            ("app/src/m/mod.rs", false),
            ("app/src/m/leaf.rs", false),
            // `tests/ui` is the one place a compile-failure fixture lives,
            // and what it admits is not held to being Rust source.
            ("app/tests/ui/fail.rs", false),
            ("app/tests/ui/fail.stderr", false),
        ];
        check_refusals_under(&project, &crates, Phase::Five, &cases);
        check_refusals_under(&project, &crates, Phase::Seven, &cases);
    }

    #[test]
    #[validates(spec::TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec)]
    fn the_companion_seats_claims_file_is_its_module_directorys_spec() {
        // The one place the two readings meet.
        assert_eq!(seat_claims(Seat::Own, Path::new("src/spec.rs"), &module_code("owner")), PathBuf::from("src/spec.rs"));
        assert_eq!(seat_claims(Seat::Companion, Path::new("src/spec.rs"), &module_code("owner")), PathBuf::from("src/owner/spec.rs"));
        assert_eq!(seat_claims(Seat::Companion, Path::new("src/m/spec.rs"), &module_code("m")), PathBuf::from("src/m/spec.rs"), "for a module slice the two agree");
        // A crate-root slice under a companion — `lid-rs-macros` under
        // `lid-rs`: the layout's own-crate answer is the crate's `src/spec.rs`,
        // which placed under the companion names a file no claim lives in.
        let (project, rooted_crates) = rooted("policy-companion-claims-file");
        let crates = SliceCrates { companion: Some(project.root().expect("the fixture's root").join("app")), ..rooted_crates };
        assert_eq!(
            workspace_paths(&project, Phase::Two, &crates).expect("both under the root"),
            paths(&[
                "owner/src/spec.rs",
                "owner/src/spec/mod.rs",
                "owner/src",
                "app/src/owner/spec.rs",
                "app/src/spec/mod.rs",
                "app/src/owner.rs",
                "app/src/owner",
            ]),
            "the companion's row is its module directory's `spec.rs`, never `app/src/spec.rs`"
        );
        // And the verdict judges by the same file: Phase 2 writes it and no
        // later phase does, while the own-crate answer placed under the
        // companion is no row's there.
        check_refusals_resolved(&project, &crates, &[Phase::Two], &[("app/src/owner/spec.rs", false), ("app/src/spec.rs", true)]);
        check_refusals_resolved(&project, &crates, &[Phase::Three, Phase::Five, Phase::Seven], &[("app/src/owner/spec.rs", true), ("app/src/owner/leaf.rs", false)]);
    }

    #[test]
    #[validates(spec::ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec)]
    fn a_crate_root_slices_companion_held_claims_file_is_the_companions_module_spec_not_its_own_crate_root_spec() {
        // `rooted()` cannot stand in here: it hardcodes both member
        // directories and their package names to `owner`/`app`
        // (`fixture::two_member_workspace`), and a crate-root slice's name
        // *is* its package name — so its slice is always `owner`, with no
        // hyphen to convert. The one real instance of this defect,
        // `lid-rs-macros`, is hyphenated, and its claims live under the
        // underscored `lid_rs_macros` — a conversion `module_dir` performs
        // and a direct `companion.join("src").join(slice)` would skip
        // without a test noticing. Built by hand instead, renaming the
        // fixture's own package after loading it so the slice is hyphenated
        // too, `mac-macros`, which tells those two implementations apart.
        let (root, _project) = fixture::two_member_workspace("policy-claims-file-companion-hyphen", "", "");
        std::fs::remove_dir_all(root.join("owner/docs")).expect("the pre-migration document");
        let manifest = std::fs::read_to_string(root.join("owner/Cargo.toml")).expect("manifest");
        std::fs::write(root.join("owner/Cargo.toml"), manifest.replacen("name = \"owner\"", "name = \"mac-macros\"", 1)).expect("manifest");
        write_tree(&root, &[
            ("owner/src/lld.md", "# mac-macros\n"),
            ("owner/src/lib.rs", "//! The mac-macros crate, which is the slice.\n"),
            ("owner/src/spec.rs", "//! Claims of mac-macros.\n"),
        ]);
        let project = Project::load_at(&root.join("Cargo.toml")).expect("cargo metadata, reloaded for the renamed package");
        let crates = SliceCrates { slice: "mac-macros".to_string(), own: root.join("owner"), companion: Some(root.join("app")) };
        let answer = claims_file(&project, &crates).expect("a companion crate resolves the claims file");
        assert_eq!(
            answer,
            PathBuf::from("app/src/mac_macros/spec.rs"),
            "the companion's module spec, underscored as `module_dir` spells it"
        );
        assert_ne!(
            answer,
            PathBuf::from("app/src/mac-macros/spec.rs"),
            "not the slice's own hyphenated name joined directly, skipping module_dir's conversion"
        );
        assert_ne!(
            answer,
            PathBuf::from("app/src/spec.rs"),
            "not the own crate's crate-root form placed under the companion, which names a file no claim lives in"
        );
    }

    #[test]
    #[validates(spec::AProcMacroSlicesClaimsAreHeldByItsCompanion)]
    fn a_proc_macro_slices_claims_are_held_by_its_companion() {
        assert_eq!(with_companion().claims_crate(), Path::new("/w/app"), "the companion, not the macro crate");
        let ordinary = SliceCrates { slice: "hello".to_string(), own: PathBuf::from("/w/lib"), companion: None };
        assert_eq!(ordinary.claims_crate(), Path::new("/w/lib"), "an ordinary crate holds its own");
    }

    #[test]
    #[validates(spec::AnOrdinaryCrateHasNoCompanion)]
    fn an_ordinary_crate_has_no_companion() {
        // Both members carry the setting; only `app` declares the target.
        let app = format!("{}{}", fixture::PROC_MACRO_LIB, fixture::companion_setting("owner"));
        let (dir, project) = fixture::two_member_workspace("companion-ordinary", &fixture::companion_setting("app"), &app);
        assert_eq!(companion(&project, &dir.join("owner")), Ok(None), "the setting counts only for a proc-macro crate");
        assert_eq!(companion(&project, &dir.join("app")), Ok(Some(dir.join("owner"))), "none is for the crate without the target, not for every crate");
        let crates = SliceCrates::resolve(&project, "m").expect("the LLD is held").expect("no refusal");
        assert_eq!(crates, SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: None });
    }

    #[test]
    #[validates(spec::TheCompanionIsTheMemberTheProcMacroCratesMetadataNames)]
    fn the_companion_is_the_member_the_proc_macro_crates_metadata_names() {
        let owner = format!("{}{}", fixture::PROC_MACRO_LIB, fixture::companion_setting("app"));
        let (dir, project) = fixture::two_member_workspace("companion-named", &owner, "");
        assert_eq!(companion(&project, &dir.join("owner")), Ok(Some(dir.join("app"))));
        let crates = SliceCrates::resolve(&project, "m").expect("the LLD is held").expect("no refusal");
        assert_eq!(crates, SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: Some(dir.join("app")) });
    }

    #[test]
    #[validates(spec::TheStopStagesBothCratesStagedPaths)]
    fn the_stop_stages_both_crates_staged_paths() {
        let (dir, project) = fixture::two_member_workspace("stage-both", "", "");
        let crates = SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: Some(dir.join("app")) };
        // The module is written before the row is asked for, because the own
        // seat's row is now the layout's answer for where the slice's code is:
        // a crate holding no module named for the slice is a crate-root slice,
        // whose directory is its `src`. The fixture held the slice's document
        // and none of its code, and the row it was given was the slice's name
        // spelled into a path, which said nothing about the tree. It is the
        // same file the staging assertion below needs changed, written once.
        std::fs::write(dir.join("owner/src/m.rs"), "//! m\n").expect("the module that makes `m` a module of `owner`");
        let both = paths(&["owner/src/m.rs", "owner/src/m", "app/src/m.rs", "app/src/m", "app/tests/ui"]);
        assert_eq!(workspace_paths(&project, Phase::Five, &crates).expect("both under the root"), both);
        // The staged set is both crates' allowed paths beside what the hook
        // wrote — nothing at Phase 5, the two root files and every library
        // member's regenerated trace, shape, conformance and runtime documents
        // at Phase 7 — and nothing else.
        assert_eq!(staged_paths(&project, Phase::Five, &crates).expect("both under the root"), both);
        // Enumerated whole, the eight regenerated documents included, rather
        // than relaxed to a containment check: an expectation that names every
        // member of the set is what made this term visible when the staging
        // pipeline gained it, and is worth the edit it costs the next one.
        //
        // Both sides are sorted before the comparison, and the sort is load
        // bearing — not a tidying artefact for a later reader to remove. The
        // order the metadata answers a workspace's members in is fixed by no
        // claim, so an order-dependent comparison here would assert something
        // the design does not decide; sorting asserts the set and nothing
        // about its order. Every path is still written here as a literal, and
        // none is taken from the leaf under test, which would make the
        // document half of this assertion answer itself.
        let mut at_seven: Vec<PathBuf> = both
            .iter()
            .cloned()
            .chain(paths(&[
                "Cargo.toml",
                "Cargo.lock",
                "owner/docs/intent/trace.md",
                "app/docs/intent/trace.md",
                "owner/docs/intent/shape.md",
                "app/docs/intent/shape.md",
                "owner/docs/intent/conformance.md",
                "app/docs/intent/conformance.md",
                "owner/docs/intent/runtime.md",
                "app/docs/intent/runtime.md",
            ]))
            .collect();
        at_seven.sort();
        let mut staged = staged_paths(&project, Phase::Seven, &crates).expect("both under the root");
        staged.sort();
        assert_eq!(staged, at_seven);
        // What the commit stages is the changes within that set, and nothing else.
        std::fs::create_dir_all(dir.join("app/tests/ui")).expect("dir");
        std::fs::write(dir.join("app/tests/ui/fail.rs"), "").expect("write");
        std::fs::write(dir.join("app/src/lib.rs"), "// changed\n").expect("write");
        assert_eq!(crate::phase::integrity::changed_within(&project, &both).expect("status"), paths(&["app/tests/ui/fail.rs", "owner/src/m.rs"]));
        let own = SliceCrates { companion: None, ..crates };
        assert_eq!(workspace_paths(&project, Phase::Five, &own).expect("under the root"), paths(&["owner/src/m.rs", "owner/src/m"]));
        // A crate not under the root can stage nothing, and the failure names both.
        assert_eq!(crate_prefix(Path::new("/w"), Path::new("/w/app")).expect("under the root"), PathBuf::from("app"));
        let err = String::from(crate_prefix(Path::new("/w"), Path::new("/elsewhere/app")).expect_err("not under the root"));
        assert!(err.contains("/elsewhere/app") && err.contains("/w"), "names both: {err}");
    }

    #[test]
    #[validates(spec::TheBumpsRootFilesJoinTheStagedSetAtPhaseSevenOnly)]
    fn the_bumps_root_files_join_the_staged_set_at_phase_seven_only() {
        assert_eq!(hook_written_paths(Phase::Seven), paths(&["Cargo.toml", "Cargo.lock"]));
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            assert!(hook_written_paths(phase).is_empty(), "{phase:?}: Phases 2 to 5 commit no release");
        }
        // Through the sets the stop reads, on the fixture's one crate.
        let (dir, project) = fixture::copy("staged-root-files");
        let crates = SliceCrates { slice: "hello".to_string(), own: dir, companion: None };
        let allowed = paths(&["src/hello.rs", "src/hello"]);
        // The whole set, spelled out: the phase's allowed paths, the bump's two
        // root files, and the regenerated documents — of which this fixture's
        // one library member, the root crate itself, has the only four: its
        // trace document, then its shape document, then its conformance
        // document, then its runtime document. Named rather than relaxed
        // to a containment check, so a term the staging pipeline gains cannot
        // join the set unremarked. Compared in order, unlike the two-member
        // assertion above: one member answers one document of each kind, so no
        // order the metadata happens to choose is being asserted here.
        assert_eq!(
            staged_paths(&project, Phase::Seven, &crates).expect("under the root"),
            paths(&[
                "src/hello.rs",
                "src/hello",
                "Cargo.toml",
                "Cargo.lock",
                "docs/intent/trace.md",
                "docs/intent/shape.md",
                "docs/intent/conformance.md",
                "docs/intent/runtime.md",
            ])
        );
        assert_eq!(staged_paths(&project, Phase::Five, &crates).expect("under the root"), allowed);
        assert_eq!(workspace_paths(&project, Phase::Seven, &crates).expect("under the root"), allowed, "the editing set carries neither, at Phase 7 as at any other");
    }

    #[test]
    #[validates(spec::TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly)]
    fn the_regenerated_trace_documents_join_the_staged_set_at_phase_seven_only() {
        // Two members, each with a library target, so each is a member the
        // workspace-wide invocation may write a document for — and two of
        // them, so a set that carried only the slice's own crate's document
        // would come out one short.
        let (dir, project) = fixture::two_member_workspace("staged-regen-documents", "", "");
        let mut members = project.library_members();
        members.sort();
        assert_eq!(members, ["app", "owner"], "both members hold a library target");
        // The work leaf, handed the trace mapping: each member's own
        // `docs/intent/trace.md`, under that member's manifest directory,
        // workspace-relative. Sorted for the comparison because the order the
        // metadata answers members in is no part of what is claimed.
        let documents = library_member_documents(&project, trace_document_path).expect("both members lie under the workspace root");
        let mut sorted = documents.clone();
        sorted.sort();
        assert_eq!(sorted, paths(&["app/docs/intent/trace.md", "owner/docs/intent/trace.md"]), "each member's own document, under that member's manifest directory");
        assert!(documents.iter().all(|document| document.is_relative()), "workspace-relative, as every staged path is, and never a host path: {documents:?}");
        // Phase 7 is asked for those documents — beside the shape, conformance
        // and runtime documents, which are their own claims' — and every other
        // phase for none.
        let mut regenerated = regenerated_document_paths(&project, Phase::Seven).expect("both members lie under the root");
        regenerated.sort();
        assert_eq!(
            regenerated,
            paths(&[
                "app/docs/intent/conformance.md",
                "app/docs/intent/runtime.md",
                "app/docs/intent/shape.md",
                "app/docs/intent/trace.md",
                "owner/docs/intent/conformance.md",
                "owner/docs/intent/runtime.md",
                "owner/docs/intent/shape.md",
                "owner/docs/intent/trace.md",
            ]),
            "Phase 7's answer carries every member's trace document"
        );
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let none = regenerated_document_paths(&project, phase).expect("both members lie under the root");
            assert!(none.is_empty(), "{phase:?}: no stop but Phase 7's runs the regen, so none of those documents is that stop's to stage: {none:?}");
        }
        // Through the set the stop actually stages, on the slice `m` in
        // `owner`: the documents join it at Phase 7 beside the phase's allowed
        // paths and the bump's root files, and join no other phase's at all.
        // The module is written first because the own seat's row is the
        // layout's answer for where the slice's code is.
        std::fs::write(dir.join("owner/src/m.rs"), "//! m\n").expect("the module that makes `m` a module of `owner`");
        let crates = SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: None };
        let allowed = workspace_paths(&project, Phase::Seven, &crates).expect("under the root");
        let mut at_seven: Vec<PathBuf> = allowed
            .iter()
            .cloned()
            .chain(paths(&[
                "Cargo.toml",
                "Cargo.lock",
                "app/docs/intent/trace.md",
                "owner/docs/intent/trace.md",
                "app/docs/intent/shape.md",
                "owner/docs/intent/shape.md",
                "app/docs/intent/conformance.md",
                "owner/docs/intent/conformance.md",
                "app/docs/intent/runtime.md",
                "owner/docs/intent/runtime.md",
            ]))
            .collect();
        at_seven.sort();
        let mut staged = staged_paths(&project, Phase::Seven, &crates).expect("under the root");
        staged.sort();
        assert_eq!(staged, at_seven, "the allowed paths, the bump's root files, and the regenerated documents");
        let at_five = staged_paths(&project, Phase::Five, &crates).expect("under the root");
        assert!(!at_five.iter().any(|path| path.ends_with("docs/intent/trace.md")), "and no regenerated document is in a Phase 5 stop's staged set: {at_five:?}");
        assert_eq!(at_five, workspace_paths(&project, Phase::Five, &crates).expect("under the root"), "which there carries the phase's allowed paths and nothing else");
        // A member the metadata names and no manifest directory answers for
        // is named in the failure, never quietly dropped: a document left out
        // of the staged set is one `outside_policy_clean` refuses the stop
        // over later.
        let ghost = Project::from_json(r#"{"workspace_root":"/w","target_directory":"/w/target","packages":[{"name":"ghost","targets":[{"kind":["lib"]}]}]}"#)
            .expect("parses");
        assert_eq!(ghost.library_members(), ["ghost"], "a member with a library target and no manifest directory to resolve to");
        let err = String::from(library_member_documents(&ghost, trace_document_path).expect_err("a member that resolves to no directory has no document to stage"));
        assert!(err.contains("no directory for library member `ghost`"), "naming the member it could not place: {err}");
    }

    #[test]
    #[validates(spec::TheRegeneratedShapeDocumentsJoinTheStagedSetAtPhaseSevenOnly)]
    fn the_regenerated_shape_documents_join_the_staged_set_at_phase_seven_only() {
        // Two members, each with a library target, so each is a member the
        // shape step writes a document for — and two of them, so a set that
        // carried only the slice's own crate's document would come out short.
        let (dir, project) = fixture::two_member_workspace("staged-shape-documents", "", "");
        std::fs::write(dir.join("owner/src/m.rs"), "//! m\n").expect("the module that makes `m` a module of `owner`");
        let crates = SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: None };
        // At Phase 7: each member's own `docs/intent/shape.md`, under that
        // member's manifest directory and workspace-relative, beside the
        // phase's allowed paths, the bump's root files and the trace,
        // conformance and runtime documents. Every path a literal; sorted on
        // both sides, because the order the metadata answers members in is no
        // part of the claim.
        let mut at_seven = staged_paths(&project, Phase::Seven, &crates).expect("under the root");
        at_seven.sort();
        assert_eq!(
            at_seven,
            paths(&[
                "Cargo.lock",
                "Cargo.toml",
                "app/docs/intent/conformance.md",
                "app/docs/intent/runtime.md",
                "app/docs/intent/shape.md",
                "app/docs/intent/trace.md",
                "owner/docs/intent/conformance.md",
                "owner/docs/intent/runtime.md",
                "owner/docs/intent/shape.md",
                "owner/docs/intent/trace.md",
                "owner/src/m",
                "owner/src/m.rs",
            ]),
            "the allowed paths, the bump's root files, and every kind of regenerated document"
        );
        // At every other phase, none of those documents: the shape step runs
        // under no stop but Phase 7's.
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let none = regenerated_document_paths(&project, phase).expect("both members lie under the root");
            assert!(none.is_empty(), "{phase:?}: no regenerated document is that stop's to stage: {none:?}");
        }
        // Through the set a Phase 5 stop actually stages: the phase's allowed
        // paths, and no shape document among them.
        assert_eq!(staged_paths(&project, Phase::Five, &crates).expect("under the root"), paths(&["owner/src/m.rs", "owner/src/m"]));
    }

    #[test]
    #[validates(spec::TheRegeneratedConformanceDocumentsJoinTheStagedSetAtPhaseSevenOnly)]
    fn the_regenerated_conformance_documents_join_the_staged_set_at_phase_seven_only() {
        // Two members, each with a library target, so each is a member the
        // conformance pass writes a document for — and two of them, so a set
        // that carried only the slice's own crate's document would come out
        // short.
        let (dir, project) = fixture::two_member_workspace("staged-conformance-documents", "", "");
        std::fs::write(dir.join("owner/src/m.rs"), "//! m\n").expect("the module that makes `m` a module of `owner`");
        let crates = SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: None };
        // The work leaf, handed the conformance mapping: each member's own
        // `docs/intent/conformance.md`, under that member's manifest directory,
        // workspace-relative. Sorted for the comparison because the order the
        // metadata answers members in is no part of what is claimed.
        let documents = library_member_documents(&project, crate::conformance::document_path).expect("both members lie under the workspace root");
        let mut conformance = documents.clone();
        conformance.sort();
        assert_eq!(
            conformance,
            paths(&["app/docs/intent/conformance.md", "owner/docs/intent/conformance.md"]),
            "each member's own document, under that member's manifest directory"
        );
        assert!(documents.iter().all(|document| document.is_relative()), "workspace-relative, as every staged path is, and never a host path: {documents:?}");
        // Phase 7 is asked for every one of those documents, and every other
        // phase for none of them.
        let regenerated = regenerated_document_paths(&project, Phase::Seven).expect("both members lie under the root");
        let missing: Vec<&PathBuf> = conformance.iter().filter(|document| !regenerated.contains(document)).collect();
        assert!(missing.is_empty(), "Phase 7's answer carries every member's conformance document, and lacks {missing:?}: {regenerated:?}");
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let other = regenerated_document_paths(&project, phase).expect("both members lie under the root");
            assert!(
                !other.iter().any(|document| conformance.contains(document)),
                "{phase:?}: no stop but Phase 7's runs the conformance pass, so none of its documents is that stop's to stage: {other:?}"
            );
        }
        // Through the set the stop actually stages: at Phase 7, the documents
        // beside the phase's allowed paths and the bump's root files — and the
        // other regenerated documents, which are their own claims'. Every path
        // a literal; sorted on both sides, because the order the metadata
        // answers members in is no part of the claim.
        let mut at_seven = staged_paths(&project, Phase::Seven, &crates).expect("under the root");
        at_seven.sort();
        assert_eq!(
            at_seven,
            paths(&[
                "Cargo.lock",
                "Cargo.toml",
                "app/docs/intent/conformance.md",
                "app/docs/intent/runtime.md",
                "app/docs/intent/shape.md",
                "app/docs/intent/trace.md",
                "owner/docs/intent/conformance.md",
                "owner/docs/intent/runtime.md",
                "owner/docs/intent/shape.md",
                "owner/docs/intent/trace.md",
                "owner/src/m",
                "owner/src/m.rs",
            ]),
            "the allowed paths, the bump's root files, and the conformance documents beside the other regenerated ones"
        );
        // And a Phase 5 stop stages the phase's allowed paths, and no
        // conformance document among them.
        assert_eq!(staged_paths(&project, Phase::Five, &crates).expect("under the root"), paths(&["owner/src/m.rs", "owner/src/m"]));
    }

    #[test]
    #[validates(spec::TheRegeneratedRuntimeDocumentsJoinTheStagedSetAtPhaseSevenOnly)]
    fn the_regenerated_runtime_documents_join_the_staged_set_at_phase_seven_only() {
        // Two members, each with a library target, so each is a member the
        // runtime pass writes a document for — and two of them, so a set
        // that carried only the slice's own crate's document would come out
        // short.
        let (dir, project) = fixture::two_member_workspace("staged-runtime-documents", "", "");
        std::fs::write(dir.join("owner/src/m.rs"), "//! m\n").expect("the module that makes `m` a module of `owner`");
        let crates = SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: None };
        // The work leaf, handed the runtime mapping: each member's own
        // `docs/intent/runtime.md`, under that member's manifest directory,
        // workspace-relative. Sorted for the comparison because the order the
        // metadata answers members in is no part of what is claimed.
        let documents = library_member_documents(&project, crate::runtime::document_path).expect("both members lie under the workspace root");
        let mut runtime = documents.clone();
        runtime.sort();
        assert_eq!(
            runtime,
            paths(&["app/docs/intent/runtime.md", "owner/docs/intent/runtime.md"]),
            "each member's own document, under that member's manifest directory"
        );
        assert!(documents.iter().all(|document| document.is_relative()), "workspace-relative, as every staged path is, and never a host path: {documents:?}");
        // Phase 7 is asked for every one of those documents, and every other
        // phase for none of them.
        let regenerated = regenerated_document_paths(&project, Phase::Seven).expect("both members lie under the root");
        let missing: Vec<&PathBuf> = runtime.iter().filter(|document| !regenerated.contains(document)).collect();
        assert!(missing.is_empty(), "Phase 7's answer carries every member's runtime document, and lacks {missing:?}: {regenerated:?}");
        for phase in [Phase::One, Phase::Two, Phase::Three, Phase::Four, Phase::Five] {
            let other = regenerated_document_paths(&project, phase).expect("both members lie under the root");
            assert!(
                !other.iter().any(|document| runtime.contains(document)),
                "{phase:?}: no stop but Phase 7's runs the runtime pass, so none of its documents is that stop's to stage: {other:?}"
            );
        }
        // Through the set the stop actually stages: at Phase 7, the documents
        // beside the phase's allowed paths and the bump's root files — and the
        // other regenerated documents, which are their own claims'. Every path
        // a literal; sorted on both sides, because the order the metadata
        // answers members in is no part of the claim.
        let mut at_seven = staged_paths(&project, Phase::Seven, &crates).expect("under the root");
        at_seven.sort();
        assert_eq!(
            at_seven,
            paths(&[
                "Cargo.lock",
                "Cargo.toml",
                "app/docs/intent/conformance.md",
                "app/docs/intent/runtime.md",
                "app/docs/intent/shape.md",
                "app/docs/intent/trace.md",
                "owner/docs/intent/conformance.md",
                "owner/docs/intent/runtime.md",
                "owner/docs/intent/shape.md",
                "owner/docs/intent/trace.md",
                "owner/src/m",
                "owner/src/m.rs",
            ]),
            "the allowed paths, the bump's root files, and the runtime documents beside the other regenerated ones"
        );
        // And a Phase 5 stop stages the phase's allowed paths, and no
        // runtime document among them.
        assert_eq!(staged_paths(&project, Phase::Five, &crates).expect("under the root"), paths(&["owner/src/m.rs", "owner/src/m"]));
    }

    #[test]
    #[validates(spec::ARefusedEditQuotesTheDisciplineRow)]
    fn a_refused_edit_quotes_the_discipline_row() {
        let workspace = fixture::workspace();
        let reason = refusal_reason(&workspace, Phase::Seven, Path::new("docs/intent/phase/lld.md"), &paths(&["src/phase.rs", "src/phase"]));
        let expected = ["Phase 8 event", "src/phase.rs", "```stop"];
        assert!(expected.iter().all(|e| reason.contains(e)), "the row tagged 7 and what the phase may do: {reason}");
    }

    #[test]
    #[validates(spec::ARefusedEditQuotesTheDisciplineRow)]
    fn table_rows_are_selected_by_phase_tag() {
        let rows = table_rows_tagged("| Phase(s) | When | Do this |\n|---|---|---|\n| 6, 7 | a | b |\n| 2, 3 | c | d |\n| 7 | e | f |\n", "7");
        assert_eq!(rows.len(), 2);
        assert!(rows[0].contains("| a |") && rows[1].contains("| e |"));
    }

    #[test]
    #[validates(spec::ACompileTimeSliceIsDisclosed)]
    fn a_proc_macro_crate_is_a_compile_time_slice() {
        let workspace = fixture::workspace();
        let macros = Path::new(env!("CARGO_MANIFEST_DIR")).join("../lid-rs-macros");
        assert_eq!(execution_class(&workspace, &macros).expect("class"), ExecutionClass::CompileTime("proc-macro".to_string()));
        let this = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        assert_eq!(execution_class(&workspace, &this).expect("class"), ExecutionClass::Ordinary);
    }

    #[test]
    #[validates(spec::ACompileTimeSliceIsDisclosed)]
    fn a_build_script_makes_a_compile_time_slice() {
        let (dir, _) = fixture::copy("build-script");
        std::fs::write(dir.join("build.rs"), "fn main() {}\n").expect("build.rs");
        let with_build = Project::load_graph_at(&dir.join("Cargo.toml")).expect("metadata");
        assert_eq!(execution_class(&with_build, &dir).expect("class"), ExecutionClass::CompileTime("custom-build".to_string()));
    }

    #[test]
    #[validates(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
    fn acceptance_is_the_intent_file_of_a_slice_that_has_not_migrated() {
        let (dir, project) = fixture::copy("acceptance");
        assert!(!compile_time_accepted(&project, "hello").expect("the layout places the slice's acceptance"));
        std::fs::write(dir.join("docs/intent/hello/compile-time-accepted"), "").expect("accept");
        assert!(compile_time_accepted(&project, "hello").expect("the layout places the slice's acceptance"));
    }

    #[test]
    #[validates(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
    fn a_migrated_slices_acceptance_is_the_file_beside_its_code() {
        // The same slice with its document moved beside its code: the
        // acceptance moves with it. A policy that knew only `docs/intent`
        // would read a slice the human has accepted as unaccepted and refuse
        // every edit to it, and would take a file left behind at the old path
        // for an acceptance of a slice whose intent no longer lives there.
        let (dir, project) = fixture::copy("acceptance-colocated");
        std::fs::create_dir_all(dir.join("src/hello")).expect("the slice's directory");
        std::fs::write(dir.join("src/hello/lld.md"), "# hello\n\nThe hello slice.\n").expect("the document, beside the code");
        std::fs::write(dir.join("docs/intent/hello/compile-time-accepted"), "").expect("the old form of the file");
        assert!(!compile_time_accepted(&project, "hello").expect("placed"), "an acceptance left at the old path accepts nothing");
        std::fs::write(dir.join("src/hello/compile-time-accepted"), "").expect("accept, beside the code");
        assert!(compile_time_accepted(&project, "hello").expect("placed"), "accepted where the layout says the acceptance belongs");
    }

    #[test]
    #[validates(spec::ACompileTimeSliceNeedsTheHumansAcceptance)]
    fn an_acceptance_the_layout_cannot_place_is_not_an_acceptance() {
        // Fail closed: a slice no workspace member holds a document for has
        // nowhere its acceptance could be, so the answer is the layout's
        // refusal — which the hook's `?` turns into a denied edit — and never
        // `true`.
        let (_dir, project) = fixture::copy("acceptance-unresolved");
        let refusal = String::from(compile_time_accepted(&project, "no-such-slice").expect_err("no member holds a document for it"));
        assert!(refusal.contains("no-such-slice"), "{refusal}");
    }

    // ---- the forced-edit rule ------------------------------------------------
    //
    // The rule judges what a commit will carry, so every fixture below whose
    // test reads git commits its tree first: an entry is what changed since
    // `HEAD`, and a fixture left dirty names entries no test asked about.

    /// The `colocated` fixture with everything it wrote committed, so that a
    /// test names exactly the entries it goes on to change: its workspace
    /// root, its project, and the slice's crates.
    fn committed_colocated(name: &str) -> (PathBuf, Project, SliceCrates) {
        let (project, crates) = colocated(name);
        let root = project.root().expect("the fixture's workspace root");
        fixture::git(&root, &["add", "-A"]);
        fixture::git(&root, &["commit", "-q", "-m", "phase 2: claims for m"]);
        (root, project, crates)
    }

    /// A proc-macro crate that is its own crate-root slice, beside the
    /// companion holding that slice's presence as a module: `owner` is the
    /// slice `owner`, whose manifest names `app`, and `app` holds
    /// `src/owner/`. The two seats' answers differ in every part — the own
    /// seat's directory is a crate's `src` and the companion's is a module's
    /// — which is what makes reusing either for the other observable.
    fn proc_macro_with_companion(name: &str) -> (PathBuf, Project, SliceCrates) {
        let manifest = format!("{}{}", fixture::PROC_MACRO_LIB, fixture::companion_setting("app"));
        let (root, project) = fixture::two_member_workspace(name, &manifest, "");
        std::fs::remove_dir_all(root.join("owner/docs")).expect("the pre-migration document");
        write_tree(&root, &[
            ("owner/src/lld.md", "# owner\n"),
            ("owner/src/lib.rs", "//! The owner crate, which is the slice.\n"),
            ("owner/src/spec.rs", "//! Claims of owner.\n"),
            ("app/src/owner/mod.rs", "//! owner's presence in app.\n"),
            ("app/src/owner/spec.rs", "//! Claims of owner.\n"),
            ("app/src/owner/leaf.rs", "//! A leaf of owner.\n"),
            ("app/src/other.rs", "//! Another module of app.\n"),
        ]);
        fixture::git(&root, &["add", "-A"]);
        fixture::git(&root, &["commit", "-q", "-m", "phase 2: claims for owner"]);
        let crates = SliceCrates::resolve(&project, "owner").expect("the LLD is held").expect("no refusal");
        (root, project, crates)
    }

    #[test]
    #[validates(spec::ForcedEditScopeIsTheStagedWidenedRowLessTheSpecFiles)]
    fn forced_edit_scope_is_the_staged_widened_row_less_the_spec_files() {
        let (project, crates) = colocated("forced-edit-scope");
        let claims = layout::spec_file(&project, &crates.slice).expect("the slice's claims file");
        let code = module_code(&crates.slice);
        let judged = |relative: &str| forced_edit_scope(Path::new(relative), Seat::Own, &claims, &code);
        // Admitted by the widened row and neither spec file: read and judged.
        assert!(judged("src/m/mod.rs") && judged("src/m/leaf.rs") && judged("src/m.rs"));
        // The staging predicate and never the editing verdict: a colocated
        // `lld.md` is admitted by `matches_any` and refused by `admits_file`,
        // so a rule asking the second would let one into a commit unjudged.
        assert!(judged("src/m/lld.md"), "the two predicates differ exactly here");
        // The two spec files, excluded by the second clause and never read.
        assert!(!judged("src/m/spec.rs") && !judged("src/spec/mod.rs"));
        // Outside the row: another crate's or another phase's, and no part of
        // this rule's question.
        assert!(!judged("Cargo.toml") && !judged("src/lib.rs") && !judged("docs/intent/m/lld.md"));
        // A crate-root seat's bare `src` sweeps in a sibling slice's file: in
        // scope, to be refused by name, never subtracted — subtracting it
        // would exempt it from the one check compensating for `git add`'s
        // inability to express a subtraction.
        let (rooted_project, rooted_crates) = rooted("forced-edit-scope-crate-root");
        let rooted_claims = layout::spec_file(&rooted_project, &rooted_crates.slice).expect("the claims file");
        let rooted_code = resolved_code(&rooted_project, &rooted_crates);
        assert!(forced_edit_scope(Path::new("src/inner/mod.rs"), Seat::Own, &rooted_claims, &rooted_code));
        assert!(!forced_edit_scope(Path::new("src/spec.rs"), Seat::Own, &rooted_claims, &rooted_code));
    }

    #[test]
    #[validates(spec::TheForcedDeclarationFileIsResolvedByExistenceInThatOrder)]
    fn the_forced_declaration_file_is_resolved_by_existence_in_that_order() {
        // A crate-root seat answers `src/lib.rs`, and the structural test is
        // asked first: this crate holds no `src/mod.rs`, so an existence test
        // asked before it would answer the sibling `src.rs` — a path beside
        // the slice's directory that is no slice's file at all.
        let (rooted_project, rooted_crates) = rooted("forced-declaration-crate-root");
        let rooted_code = resolved_code(&rooted_project, &rooted_crates);
        assert_eq!(forced_declaration_file(&rooted_crates.own, &rooted_code), PathBuf::from("src/lib.rs"));
        // A module seat whose `mod.rs` is on disk answers that file, and
        // never the sibling `src/<slice>.rs` the module-file formula names —
        // which zero of this crate's eight module slices have.
        let (_project, crates) = colocated("forced-declaration-mod-rs");
        assert_eq!(forced_declaration_file(&crates.own, &module_code(&crates.slice)), PathBuf::from("src/m/mod.rs"));
        // A module seat with no such file answers the sibling, which is where
        // that slice really declares its children. Resolved by existence, so
        // the same directory answers differently once the file is there.
        let dir = fixture::scratch("forced-declaration-sibling");
        std::fs::create_dir_all(dir.join("src/hello")).expect("the slice's directory");
        assert_eq!(forced_declaration_file(&dir, &module_code("hello")), PathBuf::from("src/hello.rs"));
        std::fs::write(dir.join("src/hello/mod.rs"), "").expect("the module file");
        assert_eq!(forced_declaration_file(&dir, &module_code("hello")), PathBuf::from("src/hello/mod.rs"));
    }

    #[test]
    #[validates(spec::AForcedRenameLineCarriesFnAsItsFirstToken)]
    fn a_forced_rename_line_carries_fn_as_its_first_token() {
        // `fn` as the line's first token, modulo leading whitespace and each
        // named modifier; the name begins after the whitespace following it.
        let declarations = [
            "fn a() {}",
            "    fn a() {}",
            "pub fn a() {}",
            "pub(crate) fn a() {}",
            "pub(super) fn a() {}",
            "async fn a() {}",
            "unsafe fn a() {}",
            "const fn a() {}",
            "pub async unsafe fn a() {}",
            "extern \"C\" fn a() {}",
        ];
        for line in declarations {
            assert_eq!(line.get(name_start(line).expect(line)..), Some("a() {}"), "{line}");
        }
        // A line whose own first token is neither `fn` nor a modifier is
        // refused outright, whatever it carries further along — which is also
        // what settles which `fn` a line holding two of them offers. `fn` is a
        // *token* and not a prefix: `fnord` is a different token, before a
        // modifier as after one, and a rule that only stripped those two
        // letters would find a name inside every identifier beginning with
        // them.
        for line in [
            "    quote!(fn a() {})", "    format!(\"fn {}(\", name)", "let f: fn(u8) = a;", "// fn a() {}",
            "fnord() {}", "pub fnord() {}",
        ] {
            assert_eq!(name_start(line), None, "{line}");
        }
        // `fn(` and bare `fn` end at the same tokenhood boundary as any other
        // identifier does — `(` and end-of-line both end a token — so `fn` is
        // still the line's first token in each and rule 1 admits it, stopping
        // right after it. Whether a name actually follows is rule 2's claim
        // (`AForcedRenameLinesTwoNamesAreBothPlainRustIdentifiers`), not this
        // one's.
        assert_eq!("fn(".get(name_start("fn(").expect("fn(")..), Some("("), "fn(");
        assert_eq!("fn".get(name_start("fn").expect("fn")..), Some(""), "fn");
        // Through the rule: a template whose two sides differ by a plain
        // identifier is refused where a real declaration's is admitted, and so
        // is the changed *call* a prefix test would have read as one.
        assert!(is_forced_rename_line("fn greets() {}", "fn greets_warmly() {}"));
        assert!(!is_forced_rename_line("    quote!(fn greets() {})", "    quote!(fn greets_warmly() {})"));
        assert!(!is_forced_rename_line("fnord() {}", "fnbar() {}"), "a changed call is no declaration");
        assert!(is_forced_rename_line("fn outer(f: fn(u8)) {}", "fn renamed(f: fn(u8)) {}"), "the first token is the only candidate");
    }

    #[test]
    #[validates(spec::AForcedRenameLinesTwoNamesAreBothPlainRustIdentifiers)]
    fn a_forced_rename_lines_two_names_are_both_plain_rust_identifiers() {
        // A letter or underscore, then letters, digits or underscores, ending
        // at the first byte that is none of those — so a generic list may
        // follow the name and `foo<T: Clone>(` answers three. `[A-Za-z0-9_]`
        // and not `char::is_alphanumeric`: `é` is a letter to the second and
        // to no part of the claim, so `gréets` ends after two bytes rather
        // than running the seven it occupies.
        for (rest, length) in
            [("greets_warmly() {}", Some(13)), ("a() {}", Some(1)), ("_x9(", Some(3)), ("foo<T: Clone>(", Some(3)), ("gréets() {}", Some(2))]
        {
            assert_eq!(identifier_length(rest), length, "{rest}");
        }
        // Not a plain identifier: an interpolation placeholder, a format
        // hole, a name beginning with a digit, one beginning with a letter
        // outside the claim's alphabet, nothing at all.
        for rest in ["#name(", "{}(", "{name}(", "2fa(", "éclair(", "("] {
            assert_eq!(identifier_length(rest), None, "{rest}");
        }
        // Through the rule: a placeholder passes on neither side, so a pair
        // differing only by one is no rename.
        assert!(!is_forced_rename_line("fn #name() {}", "fn #other() {}"));
        assert!(!is_forced_rename_line("fn greets() {}", "fn #name() {}"));
        assert!(!is_forced_rename_line("fn 2fa() {}", "fn 3fa() {}"));
        assert!(!is_forced_rename_line("fn(u8) {}", "fn(u16) {}"), "no name at all is no rename");
        assert!(is_forced_rename_line("fn foo<T: Clone>(x: T) {}", "fn bar<T: Clone>(x: T) {}"), "a generic list may follow");
        // And the alphabet is the claim's: the name token stops at `é`, so the
        // bytes the two lines differ by lie outside it and the pair is no
        // rename — where a name read with `char::is_alphanumeric` would have
        // swallowed them and admitted it.
        assert!(!is_forced_rename_line("fn gréets() {}", "fn gréats() {}"), "a non-ASCII byte is outside the name token");
    }

    #[test]
    #[validates(spec::EveryByteAForcedRenameDiffersByLiesInsideTheNameToken)]
    fn every_byte_a_forced_rename_differs_by_lies_inside_the_name_token() {
        // The bytes before each name are identical and so are the bytes after
        // it, so the rename is the whole of the change.
        assert!(differs_only_within("fn a(x: u8) {}", "fn bb(x: u8) {}", &(3..4), &(3..5)));
        assert!(differs_only_within("fn a<T: Clone>(x: T)", "fn bb<T: Clone>(x: T)", &(3..4), &(3..5)));
        // A difference outside the name token — a changed parameter, a
        // changed return type, a changed modifier — is no rename, though both
        // names are plain identifiers and both lines are declarations.
        assert!(!differs_only_within("fn a(x: u8) {}", "fn a(x: u16) {}", &(3..4), &(3..4)));
        assert!(!differs_only_within("fn a() -> u8 {", "fn bb() -> u16 {", &(3..4), &(3..5)));
        assert!(!differs_only_within("pub fn a() {}", "fn a() {}", &(7..8), &(3..4)));
        // Through the rule, where the two spans are the leaves' own answers.
        assert!(!is_forced_rename_line("fn a(x: u8) {}", "fn a(x: u16) {}"), "a changed parameter is no rename");
        assert!(!is_forced_rename_line("fn a() -> u8 {", "fn b() -> u16 {"), "a changed return type is no rename");
        assert!(is_forced_rename_line("fn a(x: u8) {}", "fn bb(x: u8) {}"));
    }

    #[test]
    #[validates(spec::OnlyAnExactPubModSpecAtColumnZeroIsTheAdmittedInsertion)]
    fn only_an_exact_pub_mod_spec_at_column_zero_is_the_admitted_insertion() {
        assert_eq!(insertion_positions(&["//! m", "pub mod spec;", "pub mod leaf;"]), vec![1]);
        assert_eq!(insertion_positions(&["pub mod spec;", "pub mod spec;"]), vec![0, 1], "every candidate, for the caller to try in turn");
        // Byte for byte at column zero: an indented `pub mod spec;` declares a
        // different, private item nested inside an inner `mod` block, and a
        // line with a trailing space is not that line either.
        assert!(insertion_positions(&["mod inner {", "    pub mod spec;", "}"]).is_empty());
        assert!(insertion_positions(&["pub mod spec; "]).is_empty());
        assert!(insertion_positions(&["mod spec;", "pub mod  spec;"]).is_empty());
        // The remainder removing a candidate leaves is another claim's
        // question entirely, and this one asks nothing about it.
    }

    #[test]
    #[validates(spec::ARemaindersGapsMatchBeforesCountAndNeverFall)]
    fn a_remainders_gaps_match_befores_count_and_never_fall() {
        // `4b036c7` itself, the edit this widening exists to admit, weighed at
        // the leaf that decides it rather than at the search above it:
        // `before` is one doc line and nothing else, gaps `(0, 0)`; the
        // candidate's remainder is that line and the two blank lines the
        // declaration landed after, gaps `(0, 2)`. Equal in length, and no gap
        // falls — admitted.
        let doc = "#![doc = include_str!(\"lld.md\")]";
        a_remainders_gaps_and_content_admit_it(&[doc], &[doc, "", ""]).expect("a gap may grow anywhere");
        // The moved blank line: `before` carries one between its two non-blank
        // lines, gaps `(0, 1, 0)`; the remainder carries none there and one at
        // the end, gaps `(0, 0, 1)`. Index 1 falls from 1 to 0, and the growth
        // at index 2 does not refund it — the property is per gap, not
        // aggregate. The refusal names that gap and its two counts in that
        // order: a refusal reading `0 to 1` describes the edit this rule
        // admits rather than the one it is refusing.
        let moved = String::from(
            a_remainders_gaps_and_content_admit_it(&["//! doc", "", "fn a() {}"], &["//! doc", "fn a() {}", ""]).expect_err("a blank line moved"),
        );
        assert!(moved.contains("gap 1") && moved.contains("1 to 0"), "names which gap fell and its two counts: {moved}");
        // The length half, which neither trace above touches — both have
        // equal-length gap vectors and exercise monotonicity alone. Three
        // non-blank lines against one: gaps `(0, 0, 0, 0)` against `(0, 0)`. A
        // check that walked only the shared prefix admits this, and with it two
        // whole declarations vanishing inside one admitted edit.
        let unequal = String::from(
            a_remainders_gaps_and_content_admit_it(&["#![doc]", "pub mod alpha;", "pub mod beta;"], &["#![doc]"]).expect_err("two declarations gone"),
        );
        assert!(unequal.contains("4 gaps became 2"), "names the two gap counts, each as what it is: {unequal}");
        // The same property through the search above it, which is how the door
        // is actually closed: every candidate `insertion_positions` names is
        // offered to the leaf, the first `Ok` is the file's answer, and once
        // every candidate has failed — or there was never one — the refusal
        // names the one line a declaration may add.
        a_declaration_inserted_and_the_rest_admitted(&[doc], &[doc, "", "", FORCED_DECLARATION]).expect("a gap may grow anywhere");
        let inserted = a_declaration_inserted_and_the_rest_admitted(&["//! m", "pub mod leaf;"], &["//! m", FORCED_DECLARATION, "pub mod leaf;"]);
        inserted.expect("a declaration landing with no blank line anywhere");
        let rewritten = a_declaration_inserted_and_the_rest_admitted(&["#![doc]", "pub mod alpha;", "pub mod beta;"], &["#![doc]", FORCED_DECLARATION]);
        let moved_through = a_declaration_inserted_and_the_rest_admitted(&["//! doc", "", "fn a() {}"], &["//! doc", "fn a() {}", "", FORCED_DECLARATION]);
        let indented = a_declaration_inserted_and_the_rest_admitted(&["mod inner {", "}"], &["mod inner {", "    pub mod spec;", "}"]);
        for refusal in [
            rewritten.expect_err("a rewrite"),
            moved_through.expect_err("a blank line moved"),
            indented.expect_err("no candidate at all"),
        ] {
            assert!(refusal.contains(FORCED_DECLARATION), "{refusal}");
        }
    }

    #[test]
    #[validates(spec::ARemaindersNonBlankLinesMustStillEachBeAnAdmittedRename)]
    fn a_remainders_non_blank_lines_must_still_each_be_an_admitted_rename() {
        // Neither side holds a blank line, so the gap test passes trivially,
        // `(0, 0)` against `(0, 0)`, and only the pairwise walk over the
        // non-blank lines can refuse this: the one line differs by a changed
        // return type and body, not by its name token. Every other trace this
        // rule turns on leaves the two non-blank sequences identical, where a
        // missing walk is indistinguishable from a walk that ran.
        let carried = String::from(a_remainders_gaps_and_content_admit_it(&["fn a() {}"], &["fn a() -> i32 { 1 }"]).expect_err("a changed return type"));
        assert!(carried.contains("which is not a rename"), "the walk's own refusal, naming the pair: {carried}");
        // The rename it admits, for the same reason and at the same leaf: one
        // file changing for both reasons at once — a declaration landing while
        // a validator is renamed — is the mechanism's own central case.
        let with_a_rename = a_remainders_gaps_and_content_admit_it(&["//! m", "fn greets() {}"], &["//! m", "fn greets_warmly() {}"]);
        with_a_rename.expect("a rename among the remainder's non-blank lines");
        // The walk is reached only once the gap test holds, so the two slices
        // it is handed are equal in length by then and its `zip` has no tail to
        // pass over unexamined. Asked the other way round, the unequal case
        // below would answer for the prefix alone and call it a rename
        // question; it is refused before the walk is ever reached.
        let unequal = String::from(
            a_remainders_gaps_and_content_admit_it(&["#![doc]", "pub mod alpha;", "pub mod beta;"], &["#![doc]"]).expect_err("unequal non-blank counts"),
        );
        assert!(!unequal.contains("which is not a rename"), "the gap test refuses first: {unequal}");
        // And through the search above it, where the remainder is `after`
        // minus the one candidate line rather than handed over ready-made.
        let admitted =
            a_declaration_inserted_and_the_rest_admitted(&["//! m", "fn greets() {}"], &["//! m", FORCED_DECLARATION, "fn greets_warmly() {}"]);
        let refused = a_declaration_inserted_and_the_rest_admitted(&["//! m", "fn a(x: u8) {}"], &["//! m", FORCED_DECLARATION, "fn a(x: u16) {}"]);
        admitted.expect("the rename carried through the search");
        assert!(refused.expect_err("the remainder is no rename").contains(FORCED_DECLARATION), "a changed parameter is no rename");
    }

    #[test]
    #[validates(spec::ABlankLineIsEmptyOrWhitespaceOnly)]
    fn a_blank_line_is_empty_or_whitespace_only() {
        // `line.trim().is_empty()`: the empty line and the one carrying only
        // whitespace, of whatever kind and however much of it — a space, a
        // tab, a carriage return a line list carried through, or a run of
        // them mixed.
        for line in ["", " ", "\t", "  \t  ", "\r"] {
            assert!(is_blank_line(line), "{line:?}");
        }
        // And no line holding any other byte, however little of it there is or
        // however much whitespace surrounds it.
        for line in ["x", " x ", ";", "\t}", "//", FORCED_DECLARATION] {
            assert!(!is_blank_line(line), "{line:?}");
        }
    }

    #[test]
    #[validates(spec::UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts)]
    fn unequal_raw_counts_outside_the_declaration_file_refuse_naming_both_counts() {
        // A file that is not the declaration file may never gain a line, not
        // even exactly one, and may never lose one either: the third arm is
        // every other file's, and the declaration arm that one file's alone.
        let gained = String::from(admits_forced_edit("a\nb\n", "a\nb\nc\n", false).expect_err("no other file may gain a line"));
        let lost = String::from(admits_forced_edit("a\nb\nc\n", "a\nb\n", false).expect_err("nor lose one"));
        // The rendered phrase and not the two digits loose in it: the two cases
        // carry their counts in opposite orders, so a refusal that named them
        // the wrong way round — the count after where the count before
        // belongs — would satisfy a test that only asked whether each digit
        // appears.
        for (refusal, phrase) in [(&gained, "2 lines became 3"), (&lost, "3 lines became 2")] {
            assert!(refusal.contains(phrase), "names both counts, each as what it is: {refusal}");
        }
        // The declaration file's arm, whatever its raw counts: how far apart
        // they are is that file's leaf to judge and not this dispatch's, so an
        // `after` three lines longer reaches it exactly as one line longer
        // does — which is what `4b036c7`, a doc line becoming a doc line, two
        // blank lines and the declaration, needs of it.
        admits_forced_edit("a\nb\n", "pub mod spec;\na\nb\n", true).expect("the declaration arm admits its own insertion");
        admits_forced_edit("#![doc]\n", "#![doc]\n\n\npub mod spec;\n", true).expect("…and one that lands among blank lines");
        // Arm order, which is load-bearing rather than a matter of style: a
        // `mod.rs` that already declares `pub mod spec;` and changes by one
        // rename has equal raw counts and belongs to the rename arm. Were
        // `is_declaration_file` tested first, `insertion_positions` would name
        // the declaration already there, the leaf would remove it, and the
        // remainder would be one non-blank line short — a plain admitted
        // rename refused.
        let already = "//! m\npub mod spec;\nfn greets() {}\n";
        let renamed = "//! m\npub mod spec;\nfn greets_warmly() {}\n";
        admits_forced_edit(already, renamed, true).expect("equal raw counts are the rename arm's, declaration file or not");
    }

    #[test]
    #[validates(spec::ACreatedOrDeletedEntryIsRefusedBeforeAnyLineIsRead)]
    fn a_created_or_deleted_entry_is_refused_before_any_line_is_read() {
        let statuses = [
            ("??", ChangeKind::Created),
            ("A ", ChangeKind::Created),
            (" A", ChangeKind::Created),
            ("R ", ChangeKind::Created),
            ("C ", ChangeKind::Created),
            ("D ", ChangeKind::Deleted),
            (" D", ChangeKind::Deleted),
            ("M ", ChangeKind::Modified),
            (" M", ChangeKind::Modified),
            ("MM", ChangeKind::Modified),
            (" R", ChangeKind::Modified),
        ];
        for (status, kind) in statuses {
            assert_eq!(ChangeKind::of(status), kind, "{status:?}");
        }
        // Refused by name before any line is read: the entry named here is on
        // no disk and in no commit, so a judgment that read it would answer
        // as git or as I/O rather than as this refusal.
        let (_, project) = fixture::two_member_workspace("created-or-deleted", "", "");
        let absent = Path::new("owner/src/m/never-existed.rs");
        for kind in [ChangeKind::Created, ChangeKind::Deleted] {
            let err = String::from(judge_changed_entry(&project, absent, kind, Path::new("owner/src/m/mod.rs")).expect_err("no forced form covers it"));
            assert!(err.contains("never-existed.rs") && err.contains(&format!("{kind:?}")), "{kind:?}: {err}");
        }
    }

    #[test]
    #[validates(spec::ASeatNothingInScopeNamesPassesWithNoFileRead)]
    fn a_seat_nothing_in_scope_names_passes_with_no_file_read() {
        let (root, project, crates) = committed_colocated("seat-nothing-in-scope");
        let claims = layout::spec_file(&project, &crates.slice).expect("the slice's claims file");
        let code = module_code(&crates.slice);
        // The ordinary Phase 2 run: the claims file is written and nothing
        // else of this crate's has changed. `forced_edit_scope` excludes that
        // file by construction, and a file of another crate's is dropped for
        // lying outside this seat's prefix, so the seat names no entry.
        std::fs::write(root.join("owner/src/m/spec.rs"), "//! Claims of m.\n\n/// A claim.\npub struct C;\n").expect("the claims file");
        std::fs::write(root.join("app/src/lib.rs"), "// another crate's\n").expect("another crate's file");
        let own_claims = seat_claims(Seat::Own, &claims, &code);
        let named = changed_under(&project, Path::new("owner"), Seat::Own, &own_claims, &code).expect("the seat's entries");
        assert!(named.is_empty(), "nothing in scope: {named:?}");
        seat_forced_edits(&project, &root, Seat::Own, &root.join("owner"), &claims, &code).expect("that seat's pass");
        // The positive direction: an entry that *is* in this seat's scope is
        // named, with the change kind its status carries, while the claims
        // file (excluded by `forced_edit_scope`) and the other crate's file
        // (outside the prefix) — both already changed above — stay unnamed.
        // A stub `changed_under` returning `Ok(vec![])`, or a stub
        // `in_this_seats_scope` returning `false`, would satisfy the empty
        // case above and still satisfy it here; only a real scope computation
        // finds this one entry.
        std::fs::write(root.join("owner/src/m/leaf.rs"), "//! A leaf of m, changed.\n").expect("a leaf, modified");
        let named = changed_under(&project, Path::new("owner"), Seat::Own, &own_claims, &code).expect("the seat's entries");
        assert_eq!(
            named,
            vec![(PathBuf::from("owner/src/m/leaf.rs"), ChangeKind::Modified)],
            "the in-scope leaf is named with its kind, and nothing else is: {named:?}"
        );
    }

    #[test]
    #[validates(spec::TheSeatConvertsTheDeclarationFileIntoTheEntriesOwnDomain)]
    fn the_seat_converts_the_declaration_file_into_the_entries_own_domain() {
        let (root, project, crates) = committed_colocated("seat-declaration-domain");
        let claims = layout::spec_file(&project, &crates.slice).expect("the slice's claims file");
        let code = module_code(&crates.slice);
        let owner = root.join("owner");
        // A real insertion, in the file `forced_declaration_file` names. The
        // entry `changed_under` carries is `owner/src/m/mod.rs` and that
        // answer is `src/m/mod.rs`, so unless the seat joins this crate's
        // prefix onto it the two never compare equal, the declaration branch
        // is unreachable, and this is refused as a line-count mismatch.
        std::fs::write(owner.join("src/m/mod.rs"), "//! The m slice.\npub mod spec;\n").expect("the declaration");
        seat_forced_edits(&project, &root, Seat::Own, &owner, &claims, &code).expect("the declaration is admitted");
        // And the conversion is an identity for no other file: a leaf of the
        // same slice that gained the same line is refused by name.
        std::fs::write(owner.join("src/m/leaf.rs"), "//! A leaf of m.\npub mod spec;\n").expect("a leaf");
        let err = String::from(
            seat_forced_edits(&project, &root, Seat::Own, &owner, &claims, &code).expect_err("only the declaration file may gain a line"),
        );
        assert!(err.contains("leaf.rs"), "{err}");
    }

    #[test]
    #[validates(spec::ASeatsCodeComesFromTheCallerAndItsClaimsFromTheSeatBody)]
    fn a_seats_code_comes_from_the_caller_and_its_claims_from_the_seat_body() {
        let (root, project, _crates) = proc_macro_with_companion("seat-code-and-claims");
        let app = root.join("app");
        // The companion seat's `claims` is its own — the `spec.rs` in its
        // module directory — resolved inside the seat body. The caller's
        // own-crate answer is `src/spec.rs`; reused here it would leave this
        // file admitted by the row, in scope, read, and refused.
        std::fs::write(app.join("src/owner/spec.rs"), "//! Claims of owner.\n\n/// A claim.\npub struct C;\n").expect("the claims file");
        // The companion seat's `code` is `seat_code`'s answer for that seat,
        // resolved by the caller: a module directory, where the own seat's is
        // that crate's whole `src`. Reused here it would sweep every module
        // of the companion into scope — failing open for exactly the
        // proc-macro case the companion row is widened for.
        std::fs::write(app.join("src/other.rs"), "//! Another module of app.\n// changed\n").expect("another module");
        forced_edits_account_for(&project, "owner").expect("the companion's own module is out of scope");
        // What that seat's own directory holds is in scope all the same, and
        // a change neither forced form admits there is refused by name.
        std::fs::write(app.join("src/owner/leaf.rs"), "//! A leaf of owner.\n// changed\n").expect("a leaf");
        let err = String::from(forced_edits_account_for(&project, "owner").expect_err("in the companion's own directory"));
        assert!(err.contains("leaf.rs"), "{err}");
    }

    #[test]
    #[validates(spec::ADivergedGitRootRefusesThePhaseBeforeAnySeat)]
    fn a_diverged_git_root_refuses_the_phase_before_any_seat() {
        // A cargo workspace nested inside a git repository whose top level is
        // above it. `git status --porcelain` reports against the repository
        // and `crate_prefix` strips a prefix computed against Cargo's root,
        // so every entry would be dropped as another crate's and the phase
        // would pass having judged nothing.
        let outer = fixture::scratch("diverged-git-root").canonicalize().expect("the scratch directory");
        fixture::git(&outer, &["init", "-q", "-b", "lld/m"]);
        let nested = outer.join("inner");
        std::fs::create_dir_all(nested.join("src")).expect("the nested workspace");
        let manifest = "[workspace]\nresolver = \"2\"\n\n[package]\nname = \"inner\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
        std::fs::write(nested.join("Cargo.toml"), manifest).expect("manifest");
        std::fs::write(nested.join("src/lib.rs"), "").expect("lib");
        let inner = Project::load_at(&nested.join("Cargo.toml")).expect("cargo metadata");
        let err = String::from(git_root_matches_workspace(&inner).expect_err("the two roots disagree"));
        assert!(err.contains(&nested.display().to_string()) && err.contains(&outer.display().to_string()), "names both: {err}");
        // Before any seat is resolved: this workspace holds no slice `m` at
        // all, so a check that resolved seats first would answer with the
        // layout's refusal rather than with this one.
        let second = String::from(forced_edits_account_for(&inner, "m").expect_err("the same git-root refusal, before any seat"));
        assert_eq!(second, err);
        // And a workspace whose two roots agree passes the question.
        let (_, project) = fixture::two_member_workspace("git-root-agrees", "", "");
        git_root_matches_workspace(&project).expect("the two roots agree");
    }

    #[test]
    #[validates(spec::AForcedEditRefusalCarriesTheLeafsDetailInRefusalReasonsShape)]
    fn a_forced_edit_refusal_carries_the_leafs_detail_in_refusal_reasons_shape() {
        let workspace = fixture::workspace();
        let allowed = paths(&["src/phase/spec.rs", "src/spec/mod.rs", "src/phase.rs", "src/phase"]);
        let detail = "3 lines became 5, which no forced form covers";
        let reason = forced_edit_refusal(&workspace, Phase::Two, Path::new("src/phase/mod.rs"), &allowed, detail);
        // `refusal_reason`'s own shape: the `discipline.md` rows tagged for
        // the phase, what the phase may still write, and what to do instead.
        let expected = ["A slice cites its own claims", "src/phase/spec.rs", "```stop", detail, "src/phase/mod.rs"];
        assert!(expected.iter().all(|part| reason.contains(part)), "{reason}");
        // The detail stands in for the generic opening rather than being
        // appended to it, so the agent reads what the leaf found first.
        assert!(!reason.contains("is not Phase 2's to write"), "the leaf's detail is the opening: {reason}");
    }

    #[test]
    #[validates(spec::PhaseTwosCheckFailsOnAnInScopeEntryNeitherFormAdmits)]
    fn phase_twos_check_fails_on_an_in_scope_entry_neither_form_admits() {
        // Driven through `check` and not through a leaf: what the commit will
        // carry is judged once, by the step the phase's plan gained, against
        // the content rule the widened row was admitted under.
        let (dir, project) = fixture::copy("phase-two-forced-edits");
        let module = std::fs::read_to_string(dir.join("src/hello.rs")).expect("the slice's module");
        std::fs::write(dir.join("src/hello.rs"), format!("{module}\n// a line no forced form admits\n")).expect("module");
        let err = crate::phase::check(&project, Phase::Two, Some("hello")).expect_err("an in-scope entry neither form admits");
        assert!(err.contains("src/hello.rs"), "{err}");
    }

    #[test]
    #[validates(spec::APathPresentAtHeadAnswersSomeOfItsText)]
    fn a_path_present_at_head_answers_some_of_its_text() {
        // `two_member_workspace` writes the slice's LLD and commits it, so the
        // path is present at `HEAD` with a text this test knows byte for byte.
        let (dir, project) = fixture::two_member_workspace("free-marks-present-at-head", "", "");
        let path = Path::new("owner/docs/intent/m/lld.md");
        let written = std::fs::read_to_string(dir.join(path)).expect("the fixture's own LLD");
        assert_eq!(document_at_head(&project, path).unwrap(), Some(written.clone()), "the committed text, whole and untrimmed");
        // Read at `HEAD`, not from the working tree: an edit left uncommitted
        // changes the file on disk and leaves the answer where it was.
        std::fs::write(dir.join(path), "# m\n\nAn uncommitted edit.\n").expect("edit the working copy");
        assert_eq!(document_at_head(&project, path).unwrap(), Some(written), "the text as committed, never the working copy");
    }

    #[test]
    #[validates(spec::AFileAbsentAtHeadCountsAsNoCommittedTraceDocument)]
    fn a_file_absent_at_head_counts_as_no_committed_trace_document() {
        // `HEAD` resolves — the fixture commits once — but holds no trace
        // document for either member: the committed-at-zero half of the
        // ratchet, answered as `None` rather than refused.
        let (dir, project) = fixture::two_member_workspace("free-marks-absent-at-head", "", "");
        let path = Path::new("owner/docs/intent/trace.md");
        assert_eq!(document_at_head(&project, path).unwrap(), None, "a path `HEAD` holds no blob at");
        // Still `None` with the file written but not committed: what `HEAD`
        // holds is the question, not what the working tree does.
        std::fs::create_dir_all(dir.join("owner/docs/intent")).expect("dirs");
        std::fs::write(dir.join(path), "# Trace\n").expect("an uncommitted document");
        assert_eq!(document_at_head(&project, path).unwrap(), None, "an uncommitted file is absent at `HEAD`");
    }

    #[test]
    #[validates(spec::HeadItselfFailingToResolveRefusesRatherThanAnsweringZero)]
    fn head_itself_failing_to_resolve_refuses_rather_than_answering_zero() {
        // A repository with no commit ever made: `HEAD` names a branch with
        // nothing on it, so there is nothing for it to resolve to. The minimal
        // manifest and library are only so `cargo metadata` can load a project.
        let dir = fixture::scratch("free-marks-no-head");
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"nohead\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n").expect("manifest");
        std::fs::create_dir_all(dir.join("src")).expect("src");
        std::fs::write(dir.join("src/lib.rs"), "").expect("lib");
        fixture::git(&dir, &["init", "-q"]);
        let project = Project::load_at(&dir.join("Cargo.toml")).expect("cargo metadata");
        let path = Path::new("docs/intent/trace.md");
        let err = String::from(document_at_head(&project, path).expect_err("an unresolvable `HEAD` is refused, never read as an absent document"));
        // Naming the path it was asked about, and carrying git's own stderr,
        // which every `git` failure opens with `fatal:`.
        assert!(err.contains("docs/intent/trace.md"), "naming the path: {err}");
        assert!(err.contains("fatal"), "carrying git's own stderr: {err}");
    }
}
