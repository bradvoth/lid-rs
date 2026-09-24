//! Claims for the subcommand shell and check 12 (`src/lld.md`), and the retired
//! names of other slices' claims, kept while their deprecation windows stand.

use lid_rs::Spec;

// ---- Subcommand shell -------------------------------------------------------

/// When the first argument is the subcommand name cargo inserts when running
/// an external subcommand (`lid-rs`), the shell shall discard it and dispatch
/// on the remaining arguments, so the cargo, alias, and direct invocation
/// forms behave identically.
#[derive(Spec)]
#[lid(free)]
pub struct CargoInsertedSubcommandNameIsDiscarded;

/// When the subcommand is missing or unknown, the shell shall fail with a
/// usage message naming the subcommands it accepts.
#[derive(Spec)]
#[lid(free)]
pub struct UnknownSubcommandsFailWithUsage;

/// When the tool locates the project it operates on, it shall use the
/// `workspace_root` and `target_directory` reported by `cargo metadata`, so
/// invocation from any directory inside the project behaves as invocation
/// from its root.
#[derive(Spec)]
#[lid(free)]
pub struct TheProjectRootComesFromCargoMetadata;

// ---- Scope ------------------------------------------------------------------

/// When `mutation_scope` is absent from `[workspace.metadata.lid_rs]`, the
/// tool shall read it from the root package's `[package.metadata.lid_rs]`;
/// when it is absent there too, the scope shall be `diff` against `main`.
#[derive(Spec)]
#[lid(free)]
pub struct MutationScopeFallsBackFromWorkspaceToPackageToDiff;

/// When `--full` is given, the scope shall be the whole tree regardless of
/// configuration; when `--diff-base <ref>` is given, the scope shall be the
/// diff against that ref; any other flag shall be rejected by name.
#[derive(Spec)]
#[lid(free)]
pub struct ScopeFlagsOverrideTheConfiguredScope;

/// When mutation scope is `diff`, the generated diff shall be passed through
/// to the mutation engine's `--in-diff`.
#[derive(Spec)]
#[lid(free)]
pub struct DiffScopePassesThroughToTheEngine;

// ---- Registry collection ----------------------------------------------------

/// When registries are collected for mutation planning, each crate's edges
/// shall come from that crate's own `--lib` test binary, the only binary its
/// validation edges link into.
#[derive(Spec)]
#[lid(free)]
pub struct ValidationEdgesComeFromTheOwningCrateTestBinary;

/// When a workspace member declares no library target, registry collection
/// shall skip it rather than run `cargo test --lib` against it.
#[derive(Spec)]
#[lid(free)]
pub struct MembersWithoutALibraryTargetAreSkipped;

// ---- Mutant → test-set mapping and execution --------------------------------

/// When a mutant's function carries implementation edges, its mutation run
/// shall use exactly the tests validating the specs those edges cite; when
/// that set is empty, the full suite shall run instead, so zero reachable
/// tests can never mean zero tests run.
#[derive(Spec)]
#[lid(free)]
pub struct TracedMutantsRunOnlyTheirValidatingTests;

/// When a mutant has no function, or its function has no implementation
/// edge, its test set shall be the tests validating specs implemented in the
/// same file, or the full suite when none exist.
#[derive(Spec)]
#[lid(free)]
pub struct UntracedMutantsFallBackToModuleTests;

/// When any mutant survives its test set, the mutants command shall report
/// failure.
#[derive(Spec)]
#[lid(free)]
pub struct SurvivingMutantsFailTheGate;

/// When the engine's run for a group reports outcomes, only the mutants the
/// group selected shall be judged from it; any other mutant the engine
/// included shall be ignored there and judged in its own group.
#[derive(Spec)]
#[lid(free)]
pub struct AMutantsVerdictComesFromItsOwnGroupsRun;

/// When the engine's outcomes carry no verdict, or an unrecognised one, for a
/// mutant the group selected, the mutants command shall fail naming the
/// mutant, never treat it as caught.
#[derive(Spec)]
#[lid(free)]
pub struct AnEngineRunWithoutAVerdictIsAFailure;

/// When a group has survivors, the remaining groups shall still run, and the
/// failure shall name every survivor with the tests it survived.
#[derive(Spec)]
#[lid(free)]
pub struct EveryGroupRunsBeforeSurvivorsAreReported;

// ---- Vacuity: the group no viable mutant ever challenged ---------------------
//
// `CaughtMutant` and `Unviable` both let a group pass and are not the same
// evidence: the first is a mutant the tests killed, proving the citation is
// exercised; the second is one the engine could not build, proof of nothing.
// The claims below are that distinction, the per-group tally it makes possible,
// the definition of a vacuous group, and what the report and the pass/fail
// decision each do with it. They are the first claims in this file written in
// the controlled language rather than marked `#[lid(free)]`, and they link the
// items `## Reporting vacuity` and `## Shape` name, several of which Phase 3
// has yet to write.
//
// Nothing below is claimed about printing. `run_groups` writes the report to
// standard output, which no in-process test can observe, so every claim here is
// about the pure functions it prints from: the lines `outcome_lines` answers
// with, and the result `gate_result` answers with. That the one is printed
// before the other is consulted is stated in the LLD and held by no claim.

/// When [`fate_of`](fn@crate::mutants::fate_of) is given the
/// verdict `CaughtMutant` for a mutant the group selected, the
/// [`Fate`](crate::mutants::Fate) it carries shall be
/// [`Caught`](crate::mutants::Fate::Caught).
#[derive(Spec)]
pub struct ACaughtVerdictIsTheCaughtFate;

/// When [`fate_of`](fn@crate::mutants::fate_of) is given the verdict
/// `Unviable` for a mutant the group selected, the
/// [`Fate`](crate::mutants::Fate) it carries shall be
/// [`Unviable`](crate::mutants::Fate::Unviable).
#[derive(Spec)]
pub struct AnUnviableVerdictIsTheUnviableFate;

/// When [`group_verdicts`](fn@crate::mutants::group_verdicts) is given the
/// engine's verdicts for a group, it shall carry one
/// [`Fate`](crate::mutants::Fate) for each mutant that group selected, whether
/// that mutant was caught, unviable, or a survivor.
#[derive(Spec)]
pub struct AGroupsFatesCoverEverySelectedMutant;

/// When [`run_groups_with`](fn@crate::mutants::run_groups_with) has run
/// every group, it shall carry one
/// [`GroupOutcome`](crate::mutants::GroupOutcome) per group, in the order it
/// ran them.
#[derive(Spec)]
pub struct EveryGroupsOutcomeIsCarriedInGroupOrder;

/// When a [`GroupOutcome`](crate::mutants::GroupOutcome) carries no caught
/// mutant and no survivor,
/// [`is_vacuous`](method@crate::mutants::GroupOutcome::is_vacuous) shall be true
/// of it.
#[derive(Spec)]
pub struct AGroupWithNoCaughtMutantAndNoSurvivorIsVacuous;

/// When a [`GroupOutcome`](crate::mutants::GroupOutcome) carries a caught mutant
/// or a survivor,
/// [`is_vacuous`](method@crate::mutants::GroupOutcome::is_vacuous) shall not be
/// true of it.
#[derive(Spec)]
pub struct AGroupWithACaughtMutantOrASurvivorIsNotVacuous;

/// When [`gate_result`](fn@crate::mutants::gate_result) is given a
/// [`GroupOutcome`](crate::mutants::GroupOutcome) that carries no survivor, it
/// shall be `Ok` however many of that group's mutants were unviable and however
/// few were caught.
#[derive(Spec)]
pub struct AVacuousGroupDoesNotFailTheGate;

/// When [`outcome_lines`](fn@crate::mutants::outcome_lines) is given
/// several groups and a [`GroupOutcome`](crate::mutants::GroupOutcome) for
/// each of them, it shall carry one line per group naming that group's own
/// count of caught mutants, of unviable mutants, and of survivors.
#[derive(Spec)]
pub struct EachGroupsLineNamesThatGroupsOwnTally;

/// When [`outcome_lines`](fn@crate::mutants::outcome_lines) is given a
/// [`GroupOutcome`](crate::mutants::GroupOutcome) whose
/// [`is_vacuous`](method@crate::mutants::GroupOutcome::is_vacuous) is true, the
/// line it carries for that group shall report that no mutant of that group was
/// viable.
#[derive(Spec)]
pub struct AVacuousGroupsLineReportsThatNoMutantWasViable;

/// When [`outcome_lines`](fn@crate::mutants::outcome_lines) is given a
/// [`GroupOutcome`](crate::mutants::GroupOutcome) whose
/// [`is_vacuous`](method@crate::mutants::GroupOutcome::is_vacuous) is false,
/// the line it carries for that group shall not report that no mutant of that
/// group was viable.
#[derive(Spec)]
pub struct AGroupThatIsNotVacuousIsNotReportedAsOne;

/// When [`outcome_lines`](fn@crate::mutants::outcome_lines) is given no groups
/// at all, it shall carry the single line `0 mutants in scope`.
#[derive(Spec)]
pub struct ARunWithNoGroupsReportsZeroMutantsInScope;

// ---- Scratch paths ----------------------------------------------------------

/// When `write_diff_file` or `run_groups` is given a scratch path, every file
/// and directory it writes shall be that path or a location inside it, never
/// one joined under the project's target directory, so two attempts over one
/// checkout are kept apart by the caller that names their paths.
#[derive(Spec)]
#[lid(free)]
pub struct ScratchPathsComeFromTheCaller;

/// When `default_paths` is asked for a target directory's scratch paths, it
/// shall return the pair `<target>/lid-mutants.diff` and `<target>/lid-mutants`
/// that this tool has always written under, in the order `run` passes them to
/// `run_at`, so a caller supplying no paths of its own writes exactly where
/// every earlier run wrote.
#[derive(Spec)]
#[lid(free)]
pub struct TheDefaultsAreTheHistoricalScratchPaths;

// ---- Retired names, kept while their deprecation windows stand ----------------
//
// These alias claims of other slices, which now live beside their own code.
// They register nothing; a citation of one warns with its replacement.





/// The name [`crate::coach::spec::TheCoachDeclaresExactlyTheReadGrepDraftAndAskTools`] carried
/// while the coach's tool set was three. The alias registers no claim, so the
/// graph sees only the claim it points at; every citation of this name warns
/// with its replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by TheCoachDeclaresExactlyTheReadGrepDraftAndAskTools"]
pub type TheCoachDeclaresExactlyTheReadDraftAndAskTools = crate::coach::spec::TheCoachDeclaresExactlyTheReadGrepDraftAndAskTools;






// The names below are the ones the `phase` slice's claims carried before a
// proc-macro crate's slice had a companion. Each alias registers no claim,
// so the graph sees only the claim it points at; every citation of the old
// name warns with its replacement, and those citations are the later phases'
// work list.

/// The name [`crate::phase::spec::PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits`] carried while the
/// slice's crate was the only crate a phase could write.
#[deprecated = "replaced by PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits"]
pub type PhaseTwoMayWriteOnlyTheSlicesSpecFiles = crate::phase::spec::PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits;

/// The name [`crate::phase::spec::PathsOutsideTheSlicesCratesAreRefusedBeforeThePolicy`] carried
/// while there was one crate to be outside of.
#[deprecated = "replaced by PathsOutsideTheSlicesCratesAreRefusedBeforeThePolicy"]
pub type PathsOutsideTheSlicesCrateAreRefusedBeforeThePolicy = crate::phase::spec::PathsOutsideTheSlicesCratesAreRefusedBeforeThePolicy;

// The four names below are the ones the `phase` slice's path-table claims
// carried while a phase's allowed set named the slice's *directory*. Colocation
// puts the slice's document, its claims file and its acceptance file in that
// directory, so each of those names asserted a permission over artifacts no
// phase may write. Older aliases of the first two names are gone rather than
// re-pointed: no citation named them, and an alias no citation names is
// deleted by the next Phase 2 on the slice. That has now happened twice — the
// pair from before a companion, and the pair these names carried while a
// phase's set named the slice's directory rather than the code in it, retired
// when `lld/phase--crate-root-paths` narrowed both to exclude another slice's
// code.

/// The name [`crate::phase::spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims`]
/// carried while a phase's set named the slice's directory in the companion
/// rather than the code in it.
#[deprecated = "replaced by PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims"]
pub type PhasesThreeAndFourMayWriteTheCompanionsSliceModuleAndLibraryRoot =
    crate::phase::spec::PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims;

/// The name [`crate::phase::spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims`]
/// carried while a phase's set named the slice's directory in the companion
/// rather than the code in it.
#[deprecated = "replaced by PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims"]
pub type PhasesFiveAndSevenMayWriteTheCompanionsSliceModuleAndUiFixtures =
    crate::phase::spec::PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims;

