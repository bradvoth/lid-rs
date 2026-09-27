//! Claims for the `phase` slice (`src/phase/lld.md`, beside this file): a
//! phase is run by an agent that can only edit, and its commit is the check
//! passing.

use lid_rs::Spec;

// ---- phase-check: which phases have a check -----------------------------------

/// When `phase-check` is given a phase with no check of its own — 0, 6, or
/// any number above 7 — it shall fail naming the phases that have one.
#[derive(Spec)]
#[lid(free)]
pub struct PhasesWithoutACommitHaveNoCheck;

/// When phase 1 is checked, the tool shall run the LLD's mechanical checks,
/// then rustdoc with broken intra-doc links denied, then the doctests, in
/// that order.
#[derive(Spec)]
#[lid(free)]
pub struct PhaseOneChecksTheDocs;

// The claim below is corrected in place and keeps its name and its mark. Its
// old sentence had phase 2's check run `cargo check --all-targets` "and
// nothing else", which the `Step::ForcedEdits` step now standing beside it on
// Phase 2's plan makes false — not merely imprecise — whether or not that step
// ever invokes cargo. Nothing in the corrected sentence is new behaviour:
// `Step::Check` has always been `["check", "--all-targets", "--locked"]`, and
// this claim's validator is the only assertion of that anywhere in the
// workspace, which is why the claim is corrected rather than retired in favour
// of `PhaseTwosPlanIsTheCheckThenTheForcedEditsStep`; that claim gates the step
// vector, and `EveryCargoStepIsLocked` gates the new step invoking no cargo, so
// each of the corrected sentence's clauses is already gated. A text corrected
// to match behaviour another claim already gates is a documentation defect
// under tenet 1 and no rename, by the rule the companion-seat claims-file
// correction below follows: renaming it would put a claim into the red set
// whose validator is green on arrival, which the red check refuses and no phase
// could then make red. What is left is Phase 5's — rewriting the validator to
// assert the fuller sentence, as work on a claim outside the red set that must
// stay green throughout.

/// When phase 2 is checked, the steps it runs shall invoke cargo exactly
/// once, as `cargo check --all-targets`, `Step::ForcedEdits` beside it
/// invoking none.
#[derive(Spec)]
#[lid(free)]
pub struct PhaseTwoChecksTheClaimsBuild;

/// When the workspace builds with warnings and no error — a skeleton's
/// `todo!()`, a citation of a claim name this phase retired — phase 2's
/// check shall pass, so a claim the design turns out to need is committable
/// while the rest of the slice stands.
#[derive(Spec)]
#[lid(free)]
pub struct WarningsDoNotFailPhaseTwosCheck;

/// When phase 3 or 4 is checked, the tool shall run `cargo check
/// --all-targets` and nothing else.
#[derive(Spec)]
#[lid(free)]
pub struct PhasesThreeAndFourCheckTheSkeletonTypeChecks;

// The claim below is the thirteenth rewording this file records, and the first
// of the no-publisher-no-package-step change's own red set of two — the second
// being the new claim two items down, which no sentence here covered. Its old
// text read the gate's steps as one fixed sequence, the package step as
// unconditional a member of it as `Step::Check` is. A workspace whose every
// member says `publish = false` is not outside that sentence's scope: it is a
// workspace this tool serves, and for it the sentence is false rather than
// merely silent, since no package step runs there at all. A rename with the
// retired name kept beside it as a `#[deprecated]` alias, by the rule the
// earlier twelve follow: the alias registers no claim, so the graph sees only
// the claim it points at, and every citation of the retired name warns with its
// replacement — five `#[implements]` sites in `mod.rs` and one `#[validates]`,
// the later phases' work list, and `project.rs`'s two, which sit in no phase's
// row and are a hand commit's.
//
// The mark stays, and it is what keeps that repoint cheap. The sentence is the
// same multi-clause enumeration the original carried the mark for — a list of
// steps in order, not one trigger and one response. Check 14's `misnamed` fires
// only when no cited path's expected name is found in the validator's
// identifier, and the assertion it then emits is that every cited claim is
// `FREE`: the existing validator's name is a *prefix of* the renamed claim's
// expected name rather than prefixed by it, so `admits` answers false the moment
// Phase 5 repoints the citation, and the mark is the only thing keeping that
// file compiling while the function keeps its old name. Dropping the mark would
// force a validator rename Phase 5 has no other reason to make.
//
// The new claim below the alias carries no mark: it is written in the
// controlled language and gets its own validator, named for it from the first
// commit. It says what the renamed sentence's last clause only concludes —
// that the omission is the absence of the variant, and not a `Step::Package`
// naming nothing, which is the value the old code produced and which `args_of`
// flattens into a bare `cargo package`. It is a sibling of the order claim and
// no restatement of it: that one is the rule about the gate's order and about
// what a package step names when one runs, this one the rule about what the
// variant itself must be when nothing publishes. It is stated over `plan`
// because `gate` takes no phase — `plan` holds the `Phase::Seven` arm and is
// the surface a validation drives, as
// `TheExtraStepsFollowTheMutationStepInTheOrderConfigured` is — though `gate` is
// what `#[implements]` names as the implementer of both.

// The claim below is also corrected in place, same name, no alias, and keeps
// its mark: its sentence listed the floor without the regen step that had
// already joined it, and the shape step would have widened that gap. It now
// lists the floor as `gate` writes it. Nothing it names is new behaviour
// beyond the shape step, which its validator's literal vector gains at Phase 5
// under the same edit the floor itself needs.
//
// It is corrected in place a second time, again same name, no alias, mark
// kept: the free-marks step joins the floor immediately after the lib tests,
// and the sentence gains "free marks" in the one place that order puts it. A
// sentence edit is no rename, so none of Phase 8's alias machinery applies;
// its validator's literal vector gains `Step::FreeMarks` under the same edit
// the floor itself needs, and no second validator edit is owed for the words.
//
// It is corrected in place a third time, again same name, no alias, mark kept:
// the shape-counts step joins the floor immediately after the free-marks step,
// and the sentence gains "shape counts" in the one place that order puts it.
// Its validator's literal vector gains `Step::ShapeCounts` under the same edit
// the floor itself needs, and again no second validator edit is owed.
//
// Corrected in place, same name, no alias — the fifth such correction of
// this `#[lid(free)]` claim; its own name never promised the floor's exact
// enumeration, so the sentence gains one more word rather than a new claim:
// "...shape, conform, runtime, regen, lib tests, free marks, shape counts,
// conform counts, then, only when the workspace has a publishing member,
// one `cargo package` naming all of them at once, then `sync --check`, then
// `mutants` — and when the workspace has none, that same order with no
// package step in it at all."

/// When phase 7 is checked, the tool shall run the README §4.5 gate in its
/// order, beginning with the LLD checks, then check, clippy, doc, doctests,
/// shape, conform, runtime, regen, lib tests, free marks, shape counts,
/// conform counts, then, only when the workspace has a publishing member, one
/// `cargo package` naming all of them at once, then `sync --check`, then
/// `mutants` — and when the workspace has none, that same order with no
/// package step in it at all.
#[derive(Spec)]
#[lid(free)]
pub struct PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish;

/// The name
/// [`PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`]
/// carried before the gate's own LLD checks joined its floor as its first
/// step. The alias registers no claim, so the graph sees only the claim it
/// points at; every citation of this name warns with its replacement, and
/// those citations are the later phases' work list.
#[deprecated = "replaced by PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish"]
pub type PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnceWhenAnyPublish =
    PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish;

/// The name
/// [`PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`]
/// carried while the package step was as unconditional a member of the gate's
/// order as the steps around it. The alias registers no claim, so the graph
/// sees only the claim it points at; every citation of this name warns with its
/// replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish"]
pub type PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnce =
    PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish;

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7 with no publishing
/// member, the vector it answers with shall carry no `Step::Package` at all —
/// so a workspace whose every member says `publish = false`, or whose metadata
/// names none, runs the rest of the floor and no `cargo package`, which without
/// a `-p` would package every member: the opposite of the step's own meaning.
#[derive(Spec)]
pub struct AGateWithNothingToPackageNamesNoPackageStep;

// The claim below is new, and no rewording of the gate-order claim above it.
// That sentence enumerates README §4.5's own steps and the order they run in,
// and every ordering it asserts stays true with a regen step inserted between
// the doctests and the lib tests: no step it names moves, none is dropped, and
// the package step's condition is untouched. So it is not renamed a third time.
// The precedent that looks like one is `Step::LldChecks` joining the floor,
// which falsified that sentence's own first clause — the gate no longer began
// with `Step::Check` — where this insertion falsifies no clause of it. What the
// sentence does not say, this claim says, which is what a new claim is for, and
// the two are siblings the way that one and
// `AGateWithNothingToPackageNamesNoPackageStep` already are.
//
// It is no rewording of the retired
// `AJobRunsTheTraceRegenAfterTheBumpAndBeforeTheChild` either, though it
// replaces it: that sentence names an ordering among `gate_job::start`'s own
// moves, and this one an ordering in a vector `plan` answers with, so no
// citation of the retired name can be repointed here — neither leaf that cited
// it survives the reversal. A rename would carry the old name's citations onto
// a claim about a different function.
//
// Stated over `plan` and implemented by `gate`, for the reason
// `TheExtraStepsFollowTheMutationStepInTheOrderConfigured` and the claim above
// are: `gate` takes no phase, so `plan`'s `Phase::Seven` arm is the surface a
// validation drives, while `gate` is where the floor is written and what
// `#[implements]` names.
//
// Asserted of data, so it reddens without running cargo: `plan` answers a
// `Vec<Step>`, and the position of one variant in that vector is read from the
// returned value. Phase 3 lands the `Step::Regen` variant and the arms the
// three exhaustive matches over `Step` then owe it, and leaves `gate`'s floor
// literal as it is — so a validator asserting this position is red against a
// plan that does not carry the step, and the one-link insertion at Phase 6 is
// what turns it green.
//
// Written in the controlled language and carrying no mark; its validator is
// named for it from the first commit.

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7, the vector it
/// answers with shall carry [`Step::Regen`](crate::phase::Step::Regen)
/// immediately before [`Step::LibTests`](crate::phase::Step::LibTests), behind
/// the check, clippy, doc and doctest steps, so the lib tests read a tree the
/// regen has just written and a workspace that does not compile is refused by
/// the check step before the regen's own build runs.
#[derive(Spec)]
pub struct TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor;

// The claim below is new, a sibling of the regen's position claim above and no
// rewording of it: the regen is still immediately before the lib tests and
// still behind the four steps that claim names. Stated over `plan` and
// implemented by `gate`, for the same reason. Written in the controlled
// language and carrying no mark; its validator is named for it from the first
// commit.

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7, the vector it
/// answers with shall carry [`Step::Shape`](crate::phase::Step::Shape)
/// immediately before `Step::Conform`, so the two steps that write a crate's
/// documents ahead of the regen run side by side, after the doctests and
/// ahead of `Step::Conform`'s own successor.
#[derive(Spec)]
pub struct TheShapeStepRunsImmediatelyBeforeTheConformStepInThePhaseSevenFloor;

/// The name
/// [`TheShapeStepRunsImmediatelyBeforeTheConformStepInThePhaseSevenFloor`]
/// carried while `Step::Shape` ran immediately before `Step::Regen`, with
/// nothing between them. The alias registers no claim, so the graph sees
/// only the claim it points at; every citation of this name warns with its
/// replacement.
#[deprecated = "replaced by TheShapeStepRunsImmediatelyBeforeTheConformStepInThePhaseSevenFloor"]
pub type TheShapeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor =
    TheShapeStepRunsImmediatelyBeforeTheConformStepInThePhaseSevenFloor;

/// When a step of a phase's sequence fails, the check shall stop there and
/// fail naming that step, running no later step.
#[derive(Spec)]
#[lid(free)]
pub struct ACheckStopsAtTheFirstFailingStep;

// ---- phase-check: what a step invokes -------------------------------------------
//
// A step's arguments are data — one function from a `Step` to the list
// `cargo_step` runs — so every rule about what a step invokes is a property
// of a returned list, which a validation asserts without running cargo. The
// two below are written in the controlled language and carry no mark.

// The first claim below is corrected in place and keeps its name. It states the
// universal and enumerates nothing: a count of the cargo steps sits inside a
// sentence that quantifies over them, so every step the gate gains falsifies
// the count without touching a word of what the sentence asserts — a second
// correction waiting on the next step, for a number no reader of the claim
// needs. Nothing in the corrected sentence is new behaviour: what it asserts is
// that every step invoking cargo carries `--locked`, which is unchanged, and
// the regen's own invocation reaches cargo only through `args_of`, so this
// claim covers it without widening. A text corrected to match behaviour the
// same sentence already gates is a documentation defect under tenet 1 and no
// rename, by the rule `PhaseTwoChecksTheClaimsBuild` above follows: renaming it
// would put a claim into the red set whose validator cannot be made red, since
// the validator enumerates whatever variants `Step` has and passes on every one
// of them from the moment the new arm exists. What is left is Phase 6's —
// extending that enumeration to the new variant, as work on a claim outside the
// red set that must stay green throughout.

/// When [`args_of`](fn@crate::phase::args_of) is asked for a step that invokes
/// cargo, the argument list it answers with shall carry `--locked`, whichever
/// step it is, so the check proves the workspace builds from the lock file the
/// commit carries rather than from one cargo rewrote on the way past.
#[derive(Spec)]
pub struct EveryCargoStepIsLocked;

/// When [`args_of`](fn@crate::phase::args_of) is asked for
/// [`Step::Doc`](crate::phase::Step::Doc), the argument list it answers with
/// shall carry `--document-private-items` beside `--no-deps`, so rustdoc reads
/// the private items a slice's claims mostly cite instead of skipping them.
#[derive(Spec)]
pub struct TheDocStepDocumentsPrivateItems;

// ---- phase-check 7: the gate's mutation base ------------------------------------
//
// The first of these is a sibling of `TheBaseIsTheNewestGateCommitReachableFromHead`
// and not a sharer of it: that claim is the red run's rule about which commit
// `gate_base` answers with, and this one is the gate's rule about what the
// mutation step does with the answer, so either could change without the
// other. All three are written in the controlled language and carry no mark.

/// When [`gate_base`](fn@crate::phase::gate_base) answers with a gate commit at
/// the gate's mutation step, [`run_step`](fn@crate::phase::run_step) shall run
/// the mutation engine with `--diff-base` naming that commit and no other base,
/// so check 12 is scoped to what this branch's phases changed since the slice
/// was last whole.
#[derive(Spec)]
pub struct TheGatesMutationStepDiffsAgainstTheGateCommit;

/// When [`mutation_base`](fn@crate::phase::mutation_base) is asked on a
/// history holding no `phase 7:` commit reachable from `HEAD`, the base it
/// answers with shall be the commit `git merge-base main HEAD` names — the
/// point the branch was cut from — and never the trunk itself.
#[derive(Spec)]
pub struct WithoutAGateCommitTheMutationBaseIsTheMergeBaseWithMain;

/// When [`merge_base_with_main`](fn@crate::phase::merge_base_with_main) finds
/// no `main` or no common ancestor of `main` and `HEAD`, the mutation step
/// shall fail naming `main` rather than run against a base that would mean
/// something else.
#[derive(Spec)]
pub struct NoMergeBaseWithMainFailsTheMutationStepNamingTheRef;

// ---- phase-check 7: the workspace's own gate steps ------------------------------
//
// README §4.5's list is the floor; a workspace declares the steps after it as
// `[workspace.metadata.lid_rs] gate_extra`, a list of commands each a list of
// strings, and `plan` carries them as `Step::Extra` after the mutation step.
// The three claims about the value — absent, not a list, an entry that is not
// a non-empty list of strings — are cited by `policy::gate_extra` and never by
// `Project::setting_node`: the raw door is a hand commit no phase can write, so
// a claim implemented only there would have no Phase 3 to leave it `todo!()`
// and no Phase 5 that could make it red. `args_of` answering nothing for an
// extra step is no claim of its own: it joins the arm the library steps and the
// red run already share. All seven are written in the controlled language and
// carry no mark.

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7 with the
/// workspace's configured `gate_extra` entries, the vector it answers with
/// shall carry one `Step::Extra` per entry in the order configured after
/// [`Step::Mutants`](crate::phase::Step::Mutants) — the last step of the floor
/// — so the workspace's own steps run last, against a tree the floor has
/// already accepted, and the floor's cheap and specific steps still fail first.
#[derive(Spec)]
pub struct TheExtraStepsFollowTheMutationStepInTheOrderConfigured;

/// When [`check`](fn@crate::phase::check) builds its plan for a project whose
/// metadata names no `gate_extra` key, the extra steps it hands
/// [`plan`](fn@crate::phase::plan) shall be the empty list —
/// `policy::gate_extra`'s answer for an absent key — so a workspace that
/// configures nothing runs the floor and only the floor, and no consumer's gate
/// changes by upgrading.
#[derive(Spec)]
pub struct AnAbsentGateExtraIsTheEmptyListSoTheFloorAloneRuns;

/// When [`check`](fn@crate::phase::check) reads the workspace's `gate_extra`,
/// the value `policy::gate_extra` parses shall be the
/// `[workspace.metadata.lid_rs]` table's entry as `cargo metadata` reports it —
/// falling back to the `[package.metadata.lid_rs]` table of the package whose
/// manifest is the workspace root's when the workspace table names no such key,
/// as `mutation_scope` is read — and never a manifest the tool parsed itself.
#[derive(Spec)]
pub struct GateExtraIsReadFromTheMetadataCargoReportsNeverFromAManifest;

/// When [`check`](fn@crate::phase::check) builds its plan from a `gate_extra`
/// whose value is not a list — a string, a table, a boolean, a number — the
/// check shall fail naming `gate_extra` and what it found instead, a value that
/// is neither an absent key nor an entry, at whichever phase is running and
/// before any step runs.
#[derive(Spec)]
pub struct AGateExtraThatIsNotAListFailsTheCheckNamingWhatItFound;

/// When [`check`](fn@crate::phase::check) builds its plan from a `gate_extra`
/// holding an entry that is not a non-empty list of strings — an empty list, a
/// bare string, a number among the words — the check shall fail naming
/// `gate_extra` and the entry it could not read, at whichever phase is running
/// and before any step runs, since a gate step that cannot be read is never a
/// gate step silently skipped.
#[derive(Spec)]
pub struct AGateExtraEntryThatIsNotANonEmptyListOfStringsFailsTheCheckNamingTheEntry;

/// When [`run_step`](fn@crate::phase::run_step) reaches a `Step::Extra`,
/// `extra_step` shall run the entry's first word as a program with the rest as
/// its arguments, at the workspace root and through no shell, so no quoting
/// grammar, word splitting, or variable expansion stands between the manifest
/// and the process.
#[derive(Spec)]
pub struct AnExtraStepRunsItsEntryAsAProgramAtTheWorkspaceRootThroughNoShell;

/// When [`run_step`](fn@crate::phase::run_step) runs an extra step whose
/// program exits non-zero or is not on the machine at all, the step shall
/// fail naming the entry and carrying the program's output, the two outcomes
/// being one answer because a step that could not run is not a step that
/// passed.
#[derive(Spec)]
pub struct AnExtraStepThatExitsNonZeroOrCannotRunFailsTheGateNamingTheEntry;

// ---- phase-check 5: the red run ----------------------------------------------

/// When the slice's claims are identified, they shall be the registered
/// specs whose source file is the slice's claims file, wherever the layout
/// puts that file, read from the registry dump, never from Rust source.
#[derive(Spec)]
#[lid(free)]
pub struct ASlicesClaimsAreTheSpecsInItsSpecFile;

/// When a registered spec is matched against the slice's claims file, a
/// spec whose own file merely *ends with* that path — lying deeper, under
/// another crate — shall not be among the slice's claims, and two
/// crate-root slices in different packages shall never share a claim.
#[derive(Spec)]
#[lid(free)]
pub struct ASlicesClaimsAreNeverAnotherCratesClaimsFile;

/// When `--slice` is absent, the slice shall be the current branch's name
/// with the `lld/` prefix removed; a detached `HEAD` or a branch not of that
/// form names no slice, which fails the phase 5 check naming the
/// convention; any other flag shall be rejected by name.
#[derive(Spec)]
#[lid(free)]
pub struct TheSliceComesFromTheBranchName;

/// When the branch's name after `lld/` contains `--`, the slice shall be the
/// part before the first `--` — `lld/phase--companion` is a change to the
/// slice `phase`, made on its own branch because the branch that built the
/// slice is kept and git admits no `lld/phase/companion` beside it.
#[derive(Spec)]
#[lid(free)]
pub struct AChangeBranchNamesItsSliceBeforeTheDoubleDash;

/// When the slice's spec file registers no claims, the phase 5 check shall
/// fail naming the slice, never pass vacuously.
#[derive(Spec)]
#[lid(free)]
pub struct ASliceWithNoClaimsFailsTheRedCheck;

/// When the red run locates its base, the base shall be the newest commit
/// reachable from `HEAD` whose subject starts `phase 7:`, whichever slice
/// that gate was for.
#[derive(Spec)]
#[lid(free)]
pub struct TheBaseIsTheNewestGateCommitReachableFromHead;

/// When a base exists, the red set shall be those of the slice's registered
/// claims whose `struct <Name>` line is an added line of `git diff <base>`
/// taken over the slice's claims file, wherever the layout puts that file.
#[derive(Spec)]
#[lid(free)]
pub struct TheRedSetIsTheClaimsAddedSinceTheBase;

/// When the slice's crate has a companion, the package that holds the
/// slice's claims — where the red run diffs the spec file and runs each
/// validation — shall be the companion, since a proc-macro crate registers
/// no claim and can cite none.
#[derive(Spec)]
#[lid(free)]
pub struct AProcMacroSlicesClaimsAreHeldByItsCompanion;

/// When the red run resolves a companion-held crate-root slice's claims
/// file, the answer shall be the workspace-relative path under the
/// companion's module directory — never the own crate's crate-root-form
/// `src/spec.rs` joined onto the companion, which names a file no claim
/// lives in.
#[derive(Spec)]
#[lid(free)]
pub struct ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec;

/// When no gate commit is reachable from `HEAD`, the red set shall be every
/// claim of the slice.
#[derive(Spec)]
#[lid(free)]
pub struct AFreshSliceHasEveryClaimInTheRedSet;

/// When a base exists and the red set is empty, the phase 5 check shall fail
/// naming the base, never pass vacuously.
#[derive(Spec)]
#[lid(free)]
pub struct AnEmptyRedSetAfterAGateFailsTheRedCheck;

/// When a claim in the red set has no validation edge, the phase 5 check
/// shall fail naming the claim.
#[derive(Spec)]
#[lid(free)]
pub struct EveryClaimNeedsAValidationBeforePhaseFivePasses;

/// When the red set's validations are run, each shall run alone as `cargo
/// test --lib -p <package> -- --exact <path>`, with the citing item's path
/// made libtest-relative, and its exit status shall be its outcome.
#[derive(Spec)]
#[lid(free)]
pub struct EachValidationRunsAloneByExactName;

/// When a validation of a red-set claim passes at phase 5, the check shall
/// fail naming the test; when every one fails, the check shall pass, whatever
/// the slice's other validations do.
#[derive(Spec)]
#[lid(free)]
pub struct AGreenValidationFailsTheRedCheck;

// ---- hook pre-tool: the path policy ------------------------------------------

/// When the policy locates the slice's crate, it shall be the workspace
/// package whose manifest directory holds the slice's document, wherever the
/// layout puts that document, found on the filesystem and never by parsing
/// Rust.
#[derive(Spec)]
#[lid(free)]
pub struct TheSlicesCrateIsTheOneHoldingItsLld;

// The claim below and its companion-seat twin further down are the tenth and
// eleventh rewordings this file records, and the two the declarations-seat
// change's own red set holds. The word "only" in each stopped being true —
// not merely imprecise — the moment Phase 2's row admitted an edit beyond the
// spec files: the `pub mod spec;` line the claims file itself forces in the
// file that declares the slice's modules, and the validator rename a dropped
// `#[lid(free)]` forces wherever `misnamed`'s assertion then fires. Each is
// renamed to cover both forced forms rather than the declaration alone, with
// the retired name kept beside it as a `#[deprecated]` alias, by the rule the
// earlier nine follow: the alias registers no claim, so the graph sees only
// the claim it points at, and every citation of the retired name warns with
// its replacement — the later phases' work list, not this phase's.
//
// Both keep `#[lid(free)]`, and not for the reason four of the staged-set
// rewordings keep it. Today the one validator of each is named *exactly* for
// the retired name it cites, so `expected_name` reads that literal segment,
// `admits` answers true, `misnamed` emits nothing, and `FREE` is never read:
// dropping the mark at this moment would fail nothing. The mark is for the
// moment after. Phase 5 owns the file those validators live in and repoints
// each citation to the new name while the function keeps its old one — at
// that instant `expected_name` answers the new claim's `snake_case`, no cited
// path matches the identifier, `misnamed`'s assertion fires, and `FREE` is
// the only thing keeping the file compiling. Repointing a citation is neither
// of this change's two forced forms, so it is not a rename Phase 2 could have
// made itself; the LLD hands that half to `cascade-seat`, and the mark is
// what holds the file together until it lands.

/// When a Phase 2 agent edits or writes under the slice's own crate, the
/// target shall be the slice's claims file — the layout's answer for the
/// slice, placed in that crate — `src/spec/mod.rs`, or, content-restricted to
/// the two forced forms, a Rust source file under the slice's directory and
/// under no other slice's directory in that crate, the slice's module file,
/// or `src/lib.rs` in place of the module file for a crate-root slice.
#[derive(Spec)]
#[lid(free)]
pub struct PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits;

/// The name [`PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits`]
/// carried while the two spec files were the whole of Phase 2's own-crate
/// row. The alias registers no claim, so the graph sees only the claim it
/// points at; every citation of this name warns with its replacement, and
/// those citations are the later phases' work list.
#[deprecated = "replaced by PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits"]
pub type PhaseTwoMayWriteOnlyTheOwnCratesSpecFiles =
    PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits;

// The four claims below — these two and their companion-seat twins — say what
// a phase may write under the slice's directory rather than naming the
// directory. Colocation puts the slice's document, its claims file, and every
// other file of its intent (a compile-time slice's acceptance) in that same
// directory, and a directory admits everything under it: naming it would hand
// Phases 3, 4, 5 and 7 the design document, the claims, and the human's
// acceptance. A phase's own artifact is Rust source, and of the Rust source
// beside the code only the claims file is another phase's, so that is the rule
// the directory entry was standing in for — and it refuses an intent file
// invented later without the policy learning its name.
//
// The two immediately below carry a second narrowing their companion-seat
// twins further down do not. All four say "under the slice's directory" and
// mean whatever directory the layout answers for the slice, which is the
// question to ask: a directory spelled from the slice's name is one a
// crate-root slice keeps no code in, and Phases 5 and 7, whose row carries no
// `src/lib.rs`, may then write nothing at all. But for a crate-root slice the
// layout's answer is its crate's `src`, and `cargo-lid-rs` holds eight module
// slices under its own — so asking the layout and stopping there would trade a
// lockout for the wider breach. What these two names add is therefore the
// subtraction and not the question: the slice's directory, and no other
// slice's directory in that crate. The companion twins keep their wording,
// a companion being a slice's presence in another crate — always a module
// directory, never a crate root, and so never over another slice's code.

/// When a Phase 3 or 4 agent edits or writes under the slice's own crate, the
/// target shall be the slice's module file, `src/lib.rs`, or a Rust source
/// file under the slice's directory and under no other slice's directory in
/// that crate — wherever the layout puts each of them — other than the slice's
/// claims file, and nothing else in that crate.
#[derive(Spec)]
#[lid(free)]
pub struct PhasesThreeAndFourMayWriteTheOwnCratesSliceCodeAndLibraryRootNotItsIntentNorAnotherSlices;

/// When a Phase 5 or 7 agent edits or writes under the slice's own crate, the
/// target shall be the slice's module file or a Rust source file under the
/// slice's directory and under no other slice's directory in that crate —
/// wherever the layout puts each of them — other than the slice's claims file,
/// and nothing else in that crate.
#[derive(Spec)]
#[lid(free)]
pub struct PhasesFiveAndSevenMayWriteOnlyTheOwnCratesSliceCodeNotItsIntentNorAnotherSlices;

/// When a target path contains a parent component or resolves outside both
/// the slice's crate and its companion, the policy shall refuse it before
/// any allowed set is consulted.
#[derive(Spec)]
#[lid(free)]
pub struct PathsOutsideTheSlicesCratesAreRefusedBeforeThePolicy;

// ---- hook pre-tool: a proc-macro crate's companion ---------------------------

/// When the slice's crate declares no `proc-macro` target, its companion
/// shall be none, whatever its package metadata carries.
#[derive(Spec)]
#[lid(free)]
pub struct AnOrdinaryCrateHasNoCompanion;

/// When the slice's crate is a proc-macro crate whose package metadata, as
/// `cargo metadata` reports it, names a workspace member under
/// `lid_rs.companion`, the companion shall be that member's manifest
/// directory — read from the metadata, never by parsing the manifest.
#[derive(Spec)]
#[lid(free)]
pub struct TheCompanionIsTheMemberTheProcMacroCratesMetadataNames;

/// When the slice's crate is a proc-macro crate whose package metadata names
/// no `lid_rs.companion`, the policy shall refuse every edit naming
/// `[package.metadata.lid_rs] companion`, since no phase of such a slice can
/// produce a claim.
#[derive(Spec)]
#[lid(free)]
pub struct AProcMacroCrateNamingNoCompanionRefusesEveryEdit;

/// When the named companion is itself a proc-macro crate, the policy shall
/// refuse every edit naming the key, as it does for a missing companion.
#[derive(Spec)]
#[lid(free)]
pub struct ACompanionThatIsAProcMacroCrateRefusesEveryEdit;

/// When the named companion is not a workspace member, the policy shall
/// refuse every edit naming the key, as it does for a missing companion.
#[derive(Spec)]
#[lid(free)]
pub struct ACompanionThatIsNotAWorkspaceMemberRefusesEveryEdit;

/// When the slice's crate has a companion and the target path resolves under
/// the companion, the policy shall judge it by the phase's companion table,
/// relative to the companion — the allowed set is the union of the two
/// tables, each relative to its crate.
#[derive(Spec)]
#[lid(free)]
pub struct APathUnderTheCompanionIsJudgedByTheCompanionsTable;

// The claim below is corrected in place and keeps its name and its mark. Its
// old sentence said the companion seat's claims file was "the same answer the
// layout gives for the slice, placed in the companion", which
// `TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec` refuses — but that
// behaviour is already delivered and gated under that claim, so a rename
// would put a claim into the red set whose validator is green on arrival,
// which the red check refuses and no phase could make red. A text corrected to
// match behaviour another claim already gates is a documentation defect and
// no rename. The one thing left is Phase 5's: its validator asserts the raw
// claims path through `allowed_paths`, the own-crate answer this claim
// refuses, and is rewritten to reach the row through
// `workspace_paths`/`allowed`, the answer the widened row will give, so it
// is red across the ordinary window between the Phase 3 skeleton and the
// Phase 6 implementation — the same window `changed_entries` puts
// twenty-three other validations in — rather than green work on a claim
// outside the red set.

// The claim below is the companion-seat twin of
// `PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits`, reworded for the
// same reason and by the same rule (above). Its widened half is Phase 5's own
// footprint in the companion *minus* `tests/ui`: a compile-failure fixture and
// its `.stderr` are neither forced form, so no Phase 2 agent gains a path to
// one.

/// When a Phase 2 agent edits or writes under the companion, the target
/// shall be the `spec.rs` in the companion's module directory named for the
/// slice — the companion seat's claims file, whatever form the slice's own
/// crate takes, and never the layout's own-crate answer placed under the
/// companion — `src/spec/mod.rs` there, or, content-restricted to the two
/// forced forms, the slice's module file and directory in the companion,
/// `tests/ui` excluded.
#[derive(Spec)]
#[lid(free)]
pub struct PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits;

/// The name [`PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits`]
/// carried while the two spec files were the whole of Phase 2's companion
/// row. The alias registers no claim, so the graph sees only the claim it
/// points at; every citation of this name warns with its replacement, and
/// those citations are the later phases' work list.
#[deprecated = "replaced by PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits"]
pub type PhaseTwoMayWriteOnlyTheCompanionsSpecFiles =
    PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits;

/// When [`seat_claims`](fn@crate::phase::policy::seat_claims) is asked for
/// the companion seat, the claims file it answers with shall be the
/// `spec.rs` in the companion's module directory named for the slice,
/// whatever form the slice's own crate takes, and never the layout's
/// own-crate answer placed under the companion.
#[derive(Spec)]
pub struct TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec;

/// When a Phase 3 or 4 agent edits or writes under the companion, the target
/// shall be the slice's module file there, `src/lib.rs` — where the
/// hand-authored edges citing the slice's claims go — or a Rust source file
/// under the slice's directory other than its claims file, which the
/// companion is the crate that holds, and nothing else in the companion.
#[derive(Spec)]
#[lid(free)]
pub struct PhasesThreeAndFourMayWriteTheCompanionsSliceCodeAndLibraryRootNotItsClaims;

/// When a Phase 5 or 7 agent edits or writes under the companion, the target
/// shall be the slice's module file there, a Rust source file under the
/// slice's directory other than its claims file, or a file under `tests/ui/`
/// — the one place a compile-failure fixture can live — and nothing else in
/// the companion.
#[derive(Spec)]
#[lid(free)]
pub struct PhasesFiveAndSevenMayWriteTheCompanionsSliceCodeAndUiFixturesNotItsClaims;

/// When an edit or write is refused, the reason shall quote the
/// `discipline.md` row for that moment and name what the phase may do
/// instead: proceed within its allowed paths, or end with the decision.
#[derive(Spec)]
#[lid(free)]
pub struct ARefusedEditQuotesTheDisciplineRow;

/// When a phase agent calls a tool that does not edit — Read, Grep, Glob,
/// LSP, or the workflow's `StructuredOutput` — the hook shall allow it
/// whatever the path.
#[derive(Spec)]
#[lid(free)]
pub struct ReadsAreNeverRefused;

/// When any tool call reaches the hook, the agent's tally shall count it by
/// kind — edit, observation, command — and count every refusal, under the
/// agent's id.
#[derive(Spec)]
#[lid(free)]
pub struct EveryToolCallIsTallied;

// ---- hook post-edit: clippy after every edit ---------------------------------

/// When an Edit or Write completes, the hook shall run clippy on the
/// workspace with warnings denied and hand its output, or "clean", back as
/// additional context, refusing nothing.
#[derive(Spec)]
#[lid(free)]
pub struct EveryEditIsFollowedByClippy;

// ---- hook stop: the check, then the commit -----------------------------------

/// When the agent's final message carries neither a `commit` block nor a
/// `stop` block, or carries both, the stop shall be refused with the
/// format.
#[derive(Spec)]
#[lid(free)]
pub struct AFinalMessageCarriesExactlyOneEnding;

/// When the final message carries a `stop` block, the hook shall commit
/// nothing and allow the stop.
#[derive(Spec)]
#[lid(free)]
pub struct AStopBlockEndsThePhaseWithoutACommit;

/// When a `commit` block's subject does not begin with the agent's own
/// `phase <n>:` tag, the stop shall be refused naming the expected tag.
#[derive(Spec)]
#[lid(free)]
pub struct ACommitSubjectMustCarryThisPhasesTag;

// The claim below is the seventh rewording this file records, and the one that
// belongs to the detached gate's red set rather than to the rework rows' —
// the two counts are disjoint by scope, so a reader counting every rewording
// here finds seven. Its old sentence said the hook "shall run the phase's
// check", which stops being true the moment a Phase 7 stop can instead start,
// or read the outcome of, a check another process ran. A rename with the
// retired name kept beside it as a `#[deprecated]` alias, by the rule the
// earlier six follow; the mark stays because its one validator keeps the
// retired name, and check 14 exempts a validator's name solely while every
// claim it cites is marked free.

/// When the final message carries a `commit` block with this phase's tag,
/// the hook shall settle that phase's check before anything is committed —
/// run inline by `checked` at every phase but the seventh, and at Phase 7
/// read from `gate_job::poll`'s answer for a job another process runs — and a
/// check that fails shall refuse the stop.
#[derive(Spec)]
#[lid(free)]
pub struct ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll;

/// The name [`ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll`]
/// carried while every phase's stop ran its check inline. The alias registers
/// no claim, so the graph sees only the claim it points at; every citation of
/// this name warns with its replacement, and those citations are the later
/// phases' work list.
#[deprecated = "replaced by ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll"]
pub type ACommitBlockRunsThePhasesCheck = ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll;

/// When a check fails, the refusal's reason shall be, in order, the failing
/// step's output, the `gates.md` row for the check that fired, and what the
/// phase's policy permits.
#[derive(Spec)]
#[lid(free)]
pub struct ARefusalCarriesTheOutputTheRuleAndThePermittedMoves;

/// When a clippy lint in the failing output is one the gate relies on, it
/// shall name its check — `cognitive_complexity` 7,
/// `fn_params_excessive_bools` 8, `too_many_lines` 9,
/// `wildcard_enum_match_arm` 6, `missing_docs` 3 — and a red-run failure
/// shall name the Phase 5 rule, a survivor check 12.
#[derive(Spec)]
#[lid(free)]
pub struct AFailingOutputNamesItsCheck;

/// When the synced artifacts differ from the dependency's, before or after
/// the check, the stop shall be refused naming them, and nothing shall be
/// committed.
#[derive(Spec)]
#[lid(free)]
pub struct SyncedArtifactsMustMatchAtTheStop;

// ---- hook stop: the staged set and the editing set --------------------------
//
// Two sets, because the writers differ. The *editing* set is the phase's
// allowed paths of both seats — what the agent could have written. The
// *staged* set is that plus, at Phase 7 only, the two workspace-root files
// the hook's own bump wrote. The stop stages the staged set and filters
// integrity against it; the editing verdict, the permitted moves a refusal
// quotes, and the nothing-to-commit test keep reading the editing set, so a
// bare version bump is never a commit and the refusal never offers
// `Cargo.toml` as somewhere to fix a gate.
//
// Five claims below are rewordings, each a rename with the retired name kept
// beside it as a `#[deprecated]` alias: the alias registers no claim, so the
// graph sees only the claim it points at, and every citation of the old name
// warns with its replacement — the later phases' work list. Four of the five
// keep `#[lid(free)]` for one reason only: a validator of each is named for
// something other than its claim, and check 14 exempts a validator's name
// solely while every claim it cites is marked free. The alias resolves such a
// citation to the reworded claim, so holding it would fail `cargo check` in a
// file this phase may not edit. The reworded sentences are nevertheless
// written in the controlled language, so the mark is dropped the moment those
// validators are renamed for the new names. The fifth is held: its one
// validator is named for it.
//
// The last of those five is reworded a second time here, and narrowed rather
// than widened: Phase 7 delivers the gate's own verdict and not an edit, so
// `nothing_to_commit`'s Phase 7 arm asks the editing set nothing it can refuse
// over, and the refusal is every phase's but Seven's. Its `#[lid(free)]` is
// carried forward unchanged onto the new name and stays load-bearing there:
// the validators that cite it — `nothing_changed_in_the_editing_set_is_a_refusal`
// and `nothing_changed_in_the_editing_set_is_a_refusal_read_from_the_changes_within_it`
// — are *prefixes* of the new name rather than that name plus a suffix, which
// is the one shape check 14 admits, so the assertion a citation projects holds
// only while the claim is free. The retired name becomes a second
// `#[deprecated]` alias beside the first, and both retired names point at the
// live struct: a second rewording repoints the aliases a first one left,
// rather than chaining one onto the other. Chaining was measured and rejected
// — rustc's suppression of a `deprecated` lint fired from inside a deprecated
// item does not reach a type alias's right-hand side, so an alias naming
// another alias earns the lint at its own definition, where no citation
// exists for a later phase to repoint and the gate's `-D warnings` step is
// the first thing that would ever say so. Neither retired name is deleted:
// dropping an alias no citation names any more is the `cascade-seat` slice's
// work.
//
// The Phase 7 exemption is a claim of its own beside the narrowed refusal, and
// the two are complementary halves of one match rather than one fact written
// twice: a body that deleted the test at every phase would satisfy the
// exemption and falsify the refusal, and today's uniform refusal satisfies the
// refusal and falsifies the exemption. Each therefore needs a validator of its
// own, or a mutant collapsing the match to a single arm survives unnoticed.

// The claim below is corrected in place, same name, no alias, and keeps its
// mark: its sentence narrows by one exception rather than changing its
// subject. A regenerated document a refused or by-hand Phase 7 left behind is
// tolerated at every phase — not staged — so the next stop is not refused over
// a file no phase agent may edit or revert. The tolerance is its own claim,
// directly after, and the two are complementary halves of one filter, each
// needing a validator of its own.

/// When
/// [`outside_policy_clean`](fn@crate::phase::integrity::outside_policy_clean)
/// finds a path outside the phase's staged set, and outside
/// [`tolerated_document_paths`](fn@crate::phase::policy::tolerated_document_paths)'s
/// own answer, changed after the check, the stop shall be refused naming that
/// path, and nothing committed.
#[derive(Spec)]
#[lid(free)]
pub struct ChangesOutsideTheStagedSetRefuseTheStop;

/// When
/// [`outside_policy_clean`](fn@crate::phase::integrity::outside_policy_clean)
/// finds a library member's `docs/intent/trace.md` or `docs/intent/shape.md`
/// changed at a phase whose staged set does not carry it, the stop shall not be
/// refused over that document — which, being outside the staged set, is still
/// never committed there.
#[derive(Spec)]
pub struct ARegeneratedDocumentChangedOutsideItsStagedPhaseDoesNotRefuseTheStop;

/// The name [`ChangesOutsideTheStagedSetRefuseTheStop`] carried while the set
/// the integrity check filtered against was the phase's allowed paths alone.
/// The alias registers no claim, so the graph sees only the claim it points
/// at; every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by ChangesOutsideTheStagedSetRefuseTheStop"]
pub type ChangesOutsideThePolicyRefuseTheStop = ChangesOutsideTheStagedSetRefuseTheStop;

/// When
/// [`outside_policy_clean`](fn@crate::phase::integrity::outside_policy_clean)
/// runs for a slice whose crate has a companion, the `git status` it reads
/// shall be filtered against the staged set of both crates — each seat's table
/// relative to its crate — so a change under the companion's table is the
/// phase's own and any other is named.
#[derive(Spec)]
pub struct IntegrityFiltersAgainstBothCratesStagedPaths;

/// The name [`IntegrityFiltersAgainstBothCratesStagedPaths`] carried while
/// the set the integrity check filtered against was the phase's allowed
/// paths alone. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its
/// replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by IntegrityFiltersAgainstBothCratesStagedPaths"]
pub type IntegrityFiltersAgainstBothCratesAllowedPaths = IntegrityFiltersAgainstBothCratesStagedPaths;

/// When the check and both integrity checks pass at
/// [`hook_stop`](fn@crate::phase::hook_stop), the commit it makes shall
/// carry exactly the changes within the staged set — the phase's allowed
/// paths plus what the hook itself wrote — under the block's message.
#[derive(Spec)]
#[lid(free)]
pub struct TheStopStagesExactlyTheStagedSet;

/// The name [`TheStopStagesExactlyTheStagedSet`] carried while what the stop
/// staged was the phase's allowed paths alone. The alias registers no claim,
/// so the graph sees only the claim it points at; every citation of this
/// name warns with its replacement, and those citations are the later
/// phases' work list.
#[deprecated = "replaced by TheStopStagesExactlyTheStagedSet"]
pub type OnlyThePoliciesPathsAreStaged = TheStopStagesExactlyTheStagedSet;

/// When [`staged_paths`](fn@crate::phase::policy::staged_paths) is asked for
/// a slice whose crate has a companion, the set it answers with shall carry
/// the phase's allowed paths of both crates — each seat's table relative to
/// its crate — beside what the hook wrote, and nothing else.
#[derive(Spec)]
#[lid(free)]
pub struct TheStopStagesBothCratesStagedPaths;

/// The name [`TheStopStagesBothCratesStagedPaths`] carried while what the
/// stop staged was the phase's allowed paths alone. The alias registers no
/// claim, so the graph sees only the claim it points at; every citation of
/// this name warns with its replacement, and those citations are the later
/// phases' work list.
#[deprecated = "replaced by TheStopStagesBothCratesStagedPaths"]
pub type TheStopStagesBothCratesAllowedPaths = TheStopStagesBothCratesStagedPaths;

/// When [`hook_stop`](fn@crate::phase::hook_stop) asks `nothing_to_commit` at
/// any phase but Seven and finds no change under that phase's editing set —
/// its allowed paths, and nothing the bump wrote — it shall refuse the stop as
/// having nothing to commit, ahead of the tip's replacement and the undo.
#[derive(Spec)]
#[lid(free)]
pub struct NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven;

/// The name [`NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`]
/// carried while the refusal was every phase's, Seven included. The alias
/// registers no claim, so the graph sees only the claim it points at; every
/// citation of this name warns with its replacement, and those citations are
/// the later phases' work list.
#[deprecated = "replaced by NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven"]
pub type NothingChangedInTheEditingSetIsARefusal =
    NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven;

/// When [`hook_stop`](fn@crate::phase::hook_stop) asks `nothing_to_commit`
/// at a Phase 7 stop, the answer it reads shall be `Ok(())` whatever the
/// editing set holds — an empty set refusing nothing there — so the stop
/// goes on to `replaced_tip` and, unless
/// [`already_committed`](fn@crate::phase::already_committed) answers that
/// tip a repeat, the undo and the poll it would have reached with an edit
/// in hand.
#[derive(Spec)]
pub struct APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt;

/// The name [`APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt`]
/// carried while a repeated stop was not yet told apart from a rework. The
/// alias registers no claim, so the graph sees only the claim it points at;
/// every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt"]
pub type APhaseSevenStopAsksNothingOfTheEditingSet =
    APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt;

/// The name [`NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`]
/// carried while the phase's allowed paths were the only set the stop knew.
/// The alias registers no claim, so the graph sees only the claim it points
/// at; every citation of this name warns with its replacement, and those
/// citations are the later phases' work list. A retired name points at the
/// live claim and never at another retired name: an alias naming a deprecated
/// item earns the lint at its own definition, which no later phase can clear.
#[deprecated = "replaced by NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven"]
pub type NothingToCommitIsARefusal = NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven;

/// When [`staged_paths`](fn@crate::phase::policy::staged_paths) is asked
/// for Phase 7, the set it answers with shall carry the workspace root's
/// `Cargo.toml` and `Cargo.lock` beside the phase's allowed paths, and at
/// every other phase the allowed paths alone.
#[derive(Spec)]
pub struct TheBumpsRootFilesJoinTheStagedSetAtPhaseSevenOnly;

// The claim below is a sibling of the one above and no widening of it. That one
// is about the two workspace-root files the bump writes, fixed by name and
// needing no member list — which is why `hook_written_paths(phase)` takes no
// `Project` and gains none here. This one is about the documents the
// workspace-wide regen writes — the regen `Step::Regen` runs, in the Phase 7
// floor immediately before its lib tests — which sit under the manifest
// directories `project.library_members()` answers with, read afresh every call.
// `staged_paths` chains `regenerated_document_paths` as a third term rather than
// one function growing a second reason to change, and the two facts stay
// separable.
//
// The member set is every library member and not the slice's own crates,
// because `staged_paths` has a second reader: `outside_policy_clean` filters
// every changed path against this same set, and `changed_paths` counts an
// untracked file as changed. One workspace-wide regen invocation writes every
// member's document at once, so a set narrowed to the slice's own crate would
// refuse the very stop that had just written the others. Nothing needs to
// filter for a document that does not exist: `changed_within` intersects this
// set against `git status --porcelain` before anything is staged, so a
// document that was never written is never a changed path, and a member whose
// own document did not change is never carried.
//
// Written in the controlled language and carrying no mark: its validator is
// named for it from the first commit.

/// When [`staged_paths`](fn@crate::phase::policy::staged_paths) is asked for
/// Phase 7, the set it answers with shall carry each of
/// `project.library_members()`'s own `docs/intent/trace.md`, under that member's
/// manifest directory, beside the phase's allowed paths and the bump's root
/// files, and at every other phase none of those documents — so the stop stages
/// what a workspace-wide regen wrote wherever in the workspace it wrote it.
#[derive(Spec)]
pub struct TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly;

// The claim below is new, a sibling of the trace documents' claim above and no
// widening of it: that sentence still says only what it says, of
// `docs/intent/trace.md` alone, though the function it is cited on now answers
// both documents. The shape step writes its documents under the same member
// directories, at the same Phase-7-only stop, and the walk that finds them is
// the same leaf given a different mapping. Written in the controlled language
// and carrying no mark; its validator is named for it from the first commit.

/// When [`staged_paths`](fn@crate::phase::policy::staged_paths) is asked for
/// Phase 7, the set it answers with shall carry each of
/// `project.library_members()`'s own `docs/intent/shape.md`, under that member's
/// manifest directory, beside the phase's allowed paths and the bump's root
/// files, and at every other phase none of those documents — so the stop stages
/// what the shape step wrote wherever in the workspace it wrote it.
#[derive(Spec)]
pub struct TheRegeneratedShapeDocumentsJoinTheStagedSetAtPhaseSevenOnly;

/// When
/// [`bumped_files_untouched`](fn@crate::phase::integrity::bumped_files_untouched)
/// finds `Cargo.toml` or `Cargo.lock` at the workspace root differing after the
/// check from what the bump wrote, the stop shall be refused naming that file, and
/// nothing committed.
#[derive(Spec)]
pub struct TheBumpedRootFilesMustStillEqualWhatTheBumpWrote;

// ---- hook stop 7: the version bump --------------------------------------------
//
// A `phase 7:` commit is where a slice becomes a release candidate, and
// packaging a version a registry already holds is a publish that cannot
// happen. So the workspace version is raised from the manifest at `HEAD` —
// which is what makes a refused stop's second bump answer the same version.
// *Where* that bump runs in a stop's order is `gate_job::start`'s business
// and no claim here: it is the first of that leaf's five moves, one statement
// ahead of the spawn, so a clause about when it runs would be provable only
// by driving a stop through to a real child. What the bump writes needs no
// such drive, and that is what the first claim below says. Every claim here
// is written in the controlled language and carries no mark. The
// subject-version refusal is a sibling of
// `ACommitSubjectMustCarryThisPhasesTag`, which is about the tag and says
// nothing about a version.

/// When [`bump_workspace_version`](fn@crate::phase::bump_workspace_version)
/// runs, the version it writes to the working tree shall be one patch level
/// above the workspace `version` the root manifest holds as committed at
/// `HEAD`, so a second bump before any commit writes the same version again.
#[derive(Spec)]
pub struct PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead;

/// When [`version_line`](fn@crate::phase::version_line) scans the root
/// manifest, the line it answers with shall be the first line beginning
/// `version = "` after the workspace package table's header and before the
/// next line that opens a table, so a later table's `version` is never the
/// one patched.
#[derive(Spec)]
pub struct TheVersionLineIsTheFirstUnderWorkspacePackageBeforeTheNextTable;

/// When [`bump_patch_version`](fn@crate::phase::bump_patch_version) is
/// given a manifest with no workspace package header or with no `version =
/// "` line under that header before the next table or with a version that
/// is not three dot-separated numbers, it shall fail naming what it looked
/// for and patch no other line.
#[derive(Spec)]
pub struct AManifestTheBumpCannotReadFailsNamingWhatItLookedFor;

/// When [`bump_workspace_version`](fn@crate::phase::bump_workspace_version)
/// has written the raised manifest, it shall run `cargo update --workspace
/// --offline` and nothing wider, so `Cargo.lock` follows the members' new
/// version while no third-party entry moves.
#[derive(Spec)]
pub struct TheBumpUpdatesTheLockForTheMembersAloneOffline;

// The claim below is the ninth rewording this file records, and the only one
// belonging to neither red set. Its old sentence ended "after the bump and
// before the check runs" — an order the code reverses rather than narrows,
// since `gate_commit` asks this check before the poll, and so before the
// bump `gate_job::start` runs — which is what makes it a rename with the
// retired name kept beside it as a `#[deprecated]` alias, by the rule the
// earlier eight follow, rather than a clause dropped in place. No reddening
// case is owed for it: `subject_version_matches` and
// `version_the_bump_will_write` both predate the detached gate, are
// implemented, and are already validated against the order the sentence now
// states, so no skeleton stands under them to answer it wrongly.

/// When the version [`subject_version`](fn@crate::phase::subject_version)
/// reads from a Phase 7 `commit` block's subject is not the one
/// `version_the_bump_will_write` computes from the manifest at `HEAD` without
/// running the bump, the stop shall be refused naming both versions — before
/// the poll, and so before any job begins.
#[derive(Spec)]
pub struct APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll;

/// The name [`APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll`]
/// carried while the subject was compared after the bump had already run. The
/// alias registers no claim, so the graph sees only the claim it points at;
/// every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll"]
pub type APhaseSevenSubjectMustCarryTheBumpedVersion =
    APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll;

// The claim below is the sixth rewording this file records — a rename with the
// retired name kept beside it as a `#[deprecated]` alias, by the rule the
// earlier five follow. The old sentence named five trailers where the block
// now has six, and "the agent" where a replacement's `Lid-Rs-Agent` may name
// two. Its one validator is named for it, so no mark is needed; the sentence
// is written in the controlled language. Its validation is stop-driven, since
// the renderer decides nothing and would satisfy any assertion made of it
// alone: a stop that replaces a tip and reads `Lid-Rs-Reworks: 1` off the
// commit that comes out is what makes it red.

/// When [`hook_stop`](fn@crate::phase::hook_stop) commits a phase, its message
/// shall end with the six trailers `tally::trailers` renders — `Lid-Rs-Phase`,
/// `Lid-Rs-Agent`, `Lid-Rs-Tools`, `Lid-Rs-Checks`, `Lid-Rs-Refusals`, and
/// `Lid-Rs-Reworks` — `Lid-Rs-Agent` naming every agent whose work the commit
/// carries with two or more separated by `", "`, and `Lid-Rs-Reworks` the
/// number of commits this one replaced, so a phase made twice still names the
/// whole record of how it was made.
#[derive(Spec)]
pub struct APhaseCommitEndsWithTheSixTrailersNamingEveryAgentAndTheReworks;

/// The name [`APhaseCommitEndsWithTheSixTrailersNamingEveryAgentAndTheReworks`]
/// carried while the block had five trailers and one agent. The alias
/// registers no claim, so the graph sees only the claim it points at; every
/// citation of this name warns with its replacement, and those citations are
/// the later phases' work list.
#[deprecated = "replaced by APhaseCommitEndsWithTheSixTrailersNamingEveryAgentAndTheReworks"]
pub type TheTallyIsWrittenAsTrailers = APhaseCommitEndsWithTheSixTrailersNamingEveryAgentAndTheReworks;

// ---- hook stop: a rework replaces its phase's commit ----------------------------
//
// A phase has one commit, whatever it took to make it: a stop over a tip this
// phase made and a reviewer rejected replaces that tip rather than following
// it. `tip` reads the branch tip once and `Replaced::of` turns the reading into
// the record a replacement needs; `replaced_tip` holds the decision alone, over
// three conditions; `undo_tip` runs before the bump and the check, so every
// reading after it sees the commit below the replaced one without being told a
// rework is in flight; `restore_tip` puts the attempt back when anything after
// the undo refuses; and the three tally leaves merge the two rounds' record.
// The three conditions are three claims and not one, because they fail
// independently — a `phase 7:` commit a human made when the watchdog killed a
// gate carries the tag and no trailer, and swallowing it is the worst thing
// this decision could do. "After the nothing-to-commit test" is no claim of
// its own, and it is prose for Phases Two through Five alone: Phase 7's own
// arm asks the editing set nothing, so there is no test at that phase for the
// undo to be placed after. Where it still holds it is observed through
// `NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`'s own scenario
// in this slice's module, `nothing_changed_in_the_editing_set_is_a_refusal`,
// which plants a replaceable tip and asserts the refusal leaves it standing —
// the sole witness of that ordering, since the `integrity` scenario that used
// to carry the Phase 7 half of the same claim answers a different claim now.
// Every claim here is written in the controlled language and carries no mark.

/// When [`gate_commit`](fn@crate::phase::gate_commit) runs over a branch tip
/// that `replaced_tip` answers as replaceable and the stop is not the
/// repeat [`already_committed`](fn@crate::phase::already_committed)
/// answers, the commit the stop makes shall be that tip's replacement and
/// not a second commit stacked after it — the rejected attempt gone from
/// the branch and its work carried whole — so the branch holds one commit
/// for the phase whatever it took to make it.
#[derive(Spec)]
pub struct AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt;

/// The name [`AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt`]
/// carried while a repeated stop was not yet told apart from a rework. The
/// alias registers no claim, so the graph sees only the claim it points at;
/// every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt"]
pub type AReworkedPhaseReplacesItsCommitRatherThanStackingASecond =
    AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt;

/// When [`gate_commit`](fn@crate::phase::gate_commit) asks `replaced_tip`
/// whether the branch tip is this phase's attempt to replace, the tip it
/// answers with shall carry this phase's `phase <n>:` tag in its subject —
/// `tag_of` answering `Tag::Checked` of this phase — a tip tagged for another
/// phase being none, left where it is and committed on top of as a first
/// attempt's tip is.
#[derive(Spec)]
pub struct AReplacedTipsSubjectTagNamesThisPhase;

/// When [`gate_commit`](fn@crate::phase::gate_commit) asks `replaced_tip`
/// whether the branch tip is this phase's attempt to replace, the tip it
/// answers with shall carry a `Lid-Rs-Phase` trailer naming this phase —
/// `trailer_of`'s answer for the body, the hook's own signature that no agent
/// holds the git to write — so a commit made by hand under the tag and
/// carrying no trailer is left standing and never swallowed.
#[derive(Spec)]
pub struct AReplacedTipCarriesTheHooksPhaseTrailerForThisPhase;

/// When [`gate_commit`](fn@crate::phase::gate_commit) asks `replaced_tip`
/// about a branch tip that `on_the_trunk` finds reachable from `main`, the
/// answer shall be none whatever tag and trailer the tip carries — a commit
/// the trunk holds is never this branch's to replace — while a repository with
/// no `main` reaches nothing from it and leaves the first two conditions to
/// decide.
#[derive(Spec)]
pub struct ATipReachableFromMainIsNeverReplaced;

/// When [`gate_commit`](fn@crate::phase::gate_commit) holds a replaceable
/// tip and the stop is not the repeat
/// [`already_committed`](fn@crate::phase::already_committed) answers, it
/// shall run `undo_tip` — `git reset --soft HEAD~1`, the commit gone and
/// every change it carried kept in the index — before the Phase 7 bump and
/// before the check, so the bump and every reading after it see the commit
/// below the one being replaced without being told a rework is in flight.
#[derive(Spec)]
pub struct TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt;

/// The name [`TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt`]
/// carried while a repeated stop was not yet told apart from a rework. The
/// alias registers no claim, so the graph sees only the claim it points at;
/// every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt"]
pub type TheReplacedTipIsUndoneBeforeTheBumpAndTheCheck =
    TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt;

/// When `undo_tip` has undone a replaceable `phase 7:` tip and
/// [`mutation_base`](fn@crate::phase::mutation_base) is asked for the gate's
/// diff base, the base it answers with shall be the newest gate commit
/// reachable from the `HEAD` that remains — the gate below the one being
/// replaced, the base the rejected attempt ran against — so a reworked gate's
/// mutation step covers everything the slice changed and not the difference
/// between two attempts at one phase.
#[derive(Spec)]
pub struct AReworkedGateDiffsAgainstTheGateBelowTheReplacedCommit;

/// When `undo_tip` has undone a replaceable `phase 7:` tip and
/// [`bump_workspace_version`](fn@crate::phase::bump_workspace_version) then
/// runs, the version it writes shall be the one the replaced commit carried —
/// one patch level above the manifest at the `HEAD` that remains, which is the
/// commit below the release — so a rejection spends no version number and the
/// subject the agent writes is the same across attempts.
#[derive(Spec)]
pub struct AReworkedPhaseSevenBumpsToTheVersionTheReplacedCommitCarried;

/// When `tally::merged` is handed a replaced commit whose `Lid-Rs-Agent`
/// already names this agent and this agent's own
/// [`Tally`](crate::phase::tally::Tally), the tally it answers with shall be
/// this agent's alone — a resumed worker keeps its id and its tally counted
/// the rejected attempt too — so none of the replaced commit's counts is added
/// to a record that already covers it and no call is counted twice.
#[derive(Spec)]
pub struct AResumedAgentsCountsAreNotAddedToTheCommitThatAlreadyCoversThem;

/// When `tally::merged` is handed a replaced commit whose `Lid-Rs-Agent` does
/// not name this agent and this agent's own
/// [`Tally`](crate::phase::tally::Tally), the tally it answers with shall be
/// the replaced commit's counts — read back from its trailers by
/// `tally::from_trailers` — added count for count to this agent's, since a
/// fresh worker's tally started at zero and the commit is the durable record
/// of the attempt before it.
#[derive(Spec)]
pub struct AFreshAgentsCountsAreAddedToTheReplacedCommits;

/// When `tally::agents` is asked which agents the commit
/// [`gate_commit`](fn@crate::phase::gate_commit) is about to make carries,
/// the list it answers with shall be the replaced commit's agents in the
/// order they worked with this agent appended when it is not already among
/// them — every agent whose work the commit carries, in order, none of them
/// twice, and this agent alone when nothing was replaced — which is the
/// `Lid-Rs-Agent` line the trailers render.
#[derive(Spec)]
pub struct LidRsAgentNamesEveryAgentThatMadeTheCommitInOrderNoneTwice;

/// When `Replaced::next_reworks` is asked for the `Lid-Rs-Reworks` the commit
/// [`gate_commit`](fn@crate::phase::gate_commit) is about to make carries, the
/// number it answers with shall be one more than the replaced commit's own
/// value — which `Replaced::of` reads as zero when that commit carries no such
/// line, as every phase commit made before the trailer existed does — and zero
/// when nothing is replaced, so a phase that took four tries never reads like
/// one that took one.
#[derive(Spec)]
pub struct LidRsReworksIsOneMoreThanTheReplacedCommitsValueAndZeroWhenNothingIsReplaced;

/// When a failure after the undo turns the stop
/// [`gate_commit`](fn@crate::phase::gate_commit) is making into a refusal, it
/// shall run `restore_tip` before the refusal returns — for a failing check, a
/// failing integrity pass, and a staging that refuses alike — re-creating the
/// undone attempt from the replaced commit's own tree object with the subject
/// and body the `Tip` holds, `git commit-tree <hash>^{tree} -p <hash>^ -F
/// <message>` then `git update-ref HEAD <new>`, so the branch tip is the same
/// tree and the same record under a new hash, this round's edits stay where
/// the failure left them, and the next stop finds the attempt replaceable
/// rather than stacking after all.
#[derive(Spec)]
pub struct ARefusedStopRestoresTheUndoneAttemptFromTheReplacedCommitsTree;

/// When `tally::from_trailers` reads a commit body holding a trailer line
/// [`tally::trailers`](fn@crate::phase::tally::trailers) could not have
/// written, it shall fail naming that line — an absent `Lid-Rs-Agent` or
/// count line, a count that is not a number — and never read it as zero, so
/// the replaced commit's work is never filed under counts nobody kept.
#[derive(Spec)]
pub struct ATrailerLineTheRendererCouldNotHaveWrittenFailsNamingTheLine;

/// When [`gate_commit`](fn@crate::phase::gate_commit) finds `replaced_tip`
/// answering a replaceable tip, [`already_committed`](fn@crate::phase::already_committed)
/// finding the checkout exactly clean against it, the requested message's
/// first line equal to the tip's own, and the gate job's running record
/// naming that tip's parent as its key's head, the stop shall end with
/// `GateCommit::Committed` carrying that tip's own hash at once — no
/// `undo_tip`, no `gate_job::poll`, no `gate_job::start` and no
/// `restore_tip`.
#[derive(Spec)]
pub struct ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore;

/// When [`already_committed`](fn@crate::phase::already_committed) is handed
/// a replaceable tip over a checkout whose changed entries include any
/// entry — modified, deleted or untracked — the answer it gives shall be
/// none, with nothing staged.
#[derive(Spec)]
pub struct ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged;

// ---- the gate runs detached: one job, one record, one poll, one key ------------
//
// No execution substrate holds a call open for the length of the Phase 7 plan:
// Claude Code ends a subagent that makes no stream progress for 600 seconds,
// the canopy client's tool credential lasts ten minutes with no renewal, and
// `phase-check 7` end to end is 1087 seconds here. So the whole plan — every
// step `plan` returns, in the order it returns them, `gate_extra` included —
// runs as one detached job, and a Phase 7 stop either reads a finished result
// under a key it computes fresh and commits exactly as it always did, or
// starts the job and ends `Pending`, a third ending that commits nothing and
// refuses nothing. The claims below are that job's key and fingerprint, its
// record and its scratch paths, its own runner, the decisions a poll makes
// over what the record says, the read-only door an orchestrating session
// reads instead of a worker's word about the gate, and the bounded stand-in a
// failing job's refusal carries in place of a capture that once reached
// 1.3 MB. Every one is written in the controlled language and carries no mark.
//
// Three things this design records are stated limits and no claim of any of
// these: a bump left behind by a job nobody polls again, a published-version
// collision the key does not close, and a result file the code the check
// executes could write for itself.

/// When [`gate_commit`](fn@crate::phase::gate_commit) reaches the check at
/// a Phase 7 stop, the answer it acts on shall be `gate_job::poll`'s over
/// the whole plan — asked before `after_undo` is ever called — while at
/// every other phase it goes on to `after_undo` and the inline `checked`
/// call unchanged.
#[derive(Spec)]
pub struct APhaseSevenStopActsOnThePollsAnswerWhileEveryOtherPhaseChecksInline;

/// When [`gate_commit`](fn@crate::phase::gate_commit) reads a settled `Done`
/// from the poll at a Phase 7 stop, the tally that stop leaves shall carry one
/// `Event::StopCheck` for the verdict it read and none for a stop whose poll
/// answered `Started` or `Running`, so `Lid-Rs-Checks` names how many times a
/// phase's check ran to a finished verdict.
#[derive(Spec)]
pub struct TheStopCheckEventIsTalliedAtThePollThatSettlesAndAtNoOther;

/// When [`poll`](fn@crate::phase::gate_job::poll) answers `Started` or
/// `Running` at a Phase 7 stop, [`gate_commit`](fn@crate::phase::gate_commit)
/// shall end with `GateCommit::Pending` carrying that key — the tip it undid
/// put back, nothing staged and nothing committed — so a job still running
/// leaves the branch as the stop found it.
#[derive(Spec)]
pub struct AStartedOrRunningPollEndsTheStopPendingWithTheTipPutBack;

/// When [`commit_phase`](fn@crate::phase::commit_phase) is handed a
/// `Pending` ending, the verdict it answers with shall be
/// `HookVerdict::Allow` — the value a `Committed` ending produces — with
/// no numbered decisions, no proposed message, no refusal reason, and
/// neither `Event::StopCheck` nor `Event::StopRefusal` tallied for it.
#[derive(Spec)]
pub struct APendingEndingIsAllowedAndTalliedAsNeitherACheckNorARefusal;

// The claim below is what a settled result's lifetime comes to, and its name
// states the timing because a draft of the design had it the other way round:
// the delete follows `commit_now`'s own success, never the poll that settled.
// What guards a rework at Phases Two through Five — an editing set that must
// hold a change before the undo runs — Phase 7 has not, since its own arm asks
// the editing set nothing, so a rework that edited nothing computes the
// identical key: the undo puts `HEAD` back at exactly the commit that key was
// already taken at, and the base and the fingerprint are unchanged. Spending
// the result is therefore what tells a reworked gate from the one it replaces,
// and the key `detached_gate` computed before the undo is the only one that
// names it — a key recomputed after the commit names a `HEAD` no poll ever
// settled under. The delete's own failure is a stated limit and no claim: the
// commit already stands by the time it runs, and the stop has no channel left
// to refuse over.

/// When [`gate_commit`](fn@crate::phase::gate_commit) has committed a Phase 7
/// stop that a settled `Done(Ok(()))` let through, the result that settled it
/// shall be deleted at the key `detached_gate` computed before the undo — spent
/// once `commit_now` has returned that commit and at no earlier moment — so a
/// later stop computing the identical key finds nothing written and runs a gate
/// of its own.
#[derive(Spec)]
pub struct ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded;

/// When [`key`](fn@crate::phase::gate_job::key) computes the key a poll holds
/// a record to, the value it answers with shall carry the checkout's canonical
/// path, the branch tip's hash, `mutation_base`'s answer, the slice's name and
/// `fingerprint`'s answer, so one attempt's result is told from another's.
#[derive(Spec)]
pub struct TheKeyCarriesTheCheckoutTheTipTheBaseTheSliceAndTheFingerprint;

/// When [`act`](fn@crate::phase::gate_job::act) is handed a record whose key
/// differs from the fresh key in any one part — the checkout, the tip, the
/// base, the slice or the fingerprint — the outcome written under that other
/// key shall be no `Done` of this poll's, so an edit made after a job started
/// is never settled by the result that job was started for.
#[derive(Spec)]
pub struct AKeyDifferingInAnyOnePartIsNeverThisPollsDone;

/// When [`key`](fn@crate::phase::gate_job::key) fingerprints the phase's
/// editing set, the entries it hands `fingerprint` shall be
/// `policy::workspace_paths(project, phase, crates)`'s answer — which is why
/// `key` takes the phase and the crates beside the project and the slice — so
/// two phases whose editing sets differ hold one tree to two keys.
#[derive(Spec)]
pub struct TheKeyFingerprintsThePhasesOwnEditingSetTakingThePhaseAndTheCrates;

/// When [`fingerprint`](fn@crate::phase::gate_job::fingerprint) walks the
/// entries `policy::workspace_paths` admits, the value it answers with shall
/// be a hash of every regular file's path relative to the project root and
/// that file's bytes — a directory walked recursively and a file read once —
/// sorted by path and concatenated.
#[derive(Spec)]
pub struct TheFingerprintHashesEveryFileUnderTheAdmittedEntriesSortedByPath;

/// When a file git does not track is written under a directory
/// [`fingerprint`](fn@crate::phase::gate_job::fingerprint) admits, the value
/// it answers with shall be other than the one it answered before that file
/// existed, so a leaf the phase wrote and has not staged is part of the key.
#[derive(Spec)]
pub struct AnUntrackedFileUnderAnAdmittedDirectoryChangesTheFingerprint;

/// When [`record_path`](fn@crate::phase::gate_job::record_path) is asked
/// where a checkout keeps the running record for a slice, the path it answers
/// with shall be `<target>/lid-rs/gate/<the checkout's canonicalised path,
/// hashed>/<slice>.json` — nested by checkout as the tally's own
/// `<target>/lid-rs/agents/` is nested by agent.
#[derive(Spec)]
pub struct TheRunningRecordIsNestedUnderTheCheckoutAndNamedForTheSlice;

/// When two checkouts of one slice ask
/// [`poll`](fn@crate::phase::gate_job::poll) at the same time, the record each
/// of them reads and writes shall be its own checkout's alone, neither
/// overwriting the other's `Running` entry and neither left unable to read
/// back the result its own job wrote.
#[derive(Spec)]
pub struct TwoCheckoutsOfOneSliceReadAndWriteOnlyTheirOwnRecord;

// The claim below is the eighth rewording this file records, and the second
// of the detached gate's own — the seventh being the commit block's, above.
// Its old sentence had `start` capturing the two files' bytes "at the moment
// it bumps them", which is only true of a leaf that bumps and captures in one
// breath; the bump and the capture are now two leaves' work at two moments,
// and the record is a value `running_record` builds from what it is given. A
// rename with the retired name kept beside it as a `#[deprecated]` alias, by
// the rule the earlier seven follow. No mark: the one validator citing it is
// named for the claim beside it, which check 14 admits.

/// When [`running_record`](fn@crate::phase::gate_job::running_record) is
/// asked for the record a key and a pid make, the `Running` value it
/// answers with shall carry that key and that pid unchanged, and
/// `integrity::contents_of`'s answer for `Cargo.toml` and `Cargo.lock` — in
/// that call's own order — as its `version_files`, read back after the bump
/// with nothing spawned.
#[derive(Spec)]
pub struct TheRunningRecordCarriesTheKeyThePidAndTheBumpsBytesInReadOrder;

/// The name [`TheRunningRecordCarriesTheKeyThePidAndTheBumpsBytesInReadOrder`]
/// carried while `start` captured those bytes at the moment it bumped them,
/// before the record was a value built where nothing runs. The alias
/// registers no claim, so the graph sees only the claim it points at; every
/// citation of this name warns with its replacement, and those citations are
/// the later phases' work list.
#[deprecated = "replaced by TheRunningRecordCarriesTheKeyThePidAndTheBumpsBytesInReadOrder"]
pub type TheRunningRecordCarriesTheBytesTheBumpWrote =
    TheRunningRecordCarriesTheKeyThePidAndTheBumpsBytesInReadOrder;

/// When [`start`](fn@crate::phase::gate_job::start) begins a job under a key,
/// it shall run `bump_workspace_version` once for that job — never for a key
/// whose job is already running or already read as `Done` — then spawn the
/// whole plan as an unwaited child and write, through `write_record`, the
/// record `running_record` built for it, before returning.
#[derive(Spec)]
pub struct AJobBeginsWithOneBumpAnUnwaitedChildAndTheRunningRecord;

// The claim below is new and no rewording of the one above, which still says
// exactly what `start` does: where the spawned child's own output goes is a
// fact that sentence never made. A child that inherits the hook's streams
// writes to a process that has already exited — blocking on an undrained pipe
// or panicking on a closed one before it reaches its result file — so the
// child's streams are the job's own log, beside `result.json` under the key's
// directory. Written in the controlled language and carrying no mark.

/// When [`start`](fn@crate::phase::gate_job::start) spawns a job's child,
/// that child's stdout and stderr shall be the one file
/// [`job_log_path`](fn@crate::phase::gate_job::job_log_path) answers for the
/// job's key, created fresh for that spawn, and never the hook process's own
/// streams.
#[derive(Spec)]
pub struct AJobsChildWritesItsOutputToTheJobsLogAndNeverToTheHooksStreams;

/// When [`child_command`](fn@crate::phase::gate_job::child_command) is asked
/// for a phase, a slice and a key, the command it answers with shall carry
/// `phase-check`, the phase's number, `--slice`, the slice, `--job-key` and
/// the key's hash as the last six arguments of its line — appended to whatever
/// `self_command()` already carries, whose program and leading arguments this
/// claim leaves unexamined.
#[derive(Spec)]
pub struct TheChildsLineEndsWithPhaseCheckTheSliceAndTheJobKey;

/// When [`paths_for`](fn@crate::phase::gate_job::paths_for) and `result_path`
/// are asked for a key, the paths they answer with shall be derived from that
/// key alone — the diff file, the output root, and `result.json`, under
/// `<target>/lid-rs/gate/<the key's hash>/` — so a record and the job it names
/// agree without either of them storing a path.
#[derive(Spec)]
pub struct TheJobsScratchPathsAndItsResultPathAreDerivedFromTheKeyAlone;

/// When [`prepared_paths`](fn@crate::phase::gate_job::prepared_paths) is
/// asked for the mutation step's keyed diff file and output root, the key's
/// own directory shall be on disk by the time the pair
/// [`paths_for`](fn@crate::phase::gate_job::paths_for) derives is answered,
/// so `keyed_mutants` hands `mutants::run_at` a home that already exists
/// rather than one whose absence only `write_diff_file`'s own plain write,
/// under `Scope::Diff`, would otherwise discover as a failure.
#[derive(Spec)]
pub struct TheMutationStepsKeyedHomeExistsBeforeItWritesThere;

/// When [`run_job`](fn@crate::phase::gate_job::run_job) runs the plan for a
/// `--job-key` hash, the key it runs under shall be one it recomputed itself
/// through `gate_job::key` from `project`, `phase`, `slice` and the `crates`
/// any other invocation resolves the same way, its own hash held to the flag's
/// before any step of `plan` runs.
#[derive(Spec)]
pub struct TheJobRunsUnderAKeyItRecomputedAndHeldToTheFlagsHash;

/// When the hash [`run_job`](fn@crate::phase::gate_job::run_job) recomputes
/// differs from the one `--job-key` carried, it shall run no step of `plan`
/// and write to neither the given hash's own directory nor the fresh key's,
/// leaving the recorded pid to answer dead and the next poll to start a fresh
/// job under whatever key the tree computes then.
#[derive(Spec)]
pub struct AKeyMismatchInTheChildRunsNoStepAndWritesNoResult;

/// When [`run_job`](fn@crate::phase::gate_job::run_job) runs the plan for a key,
/// the runner it hands `execute_with` shall run every step but `Step::Mutants`
/// through `run_step` unchanged and `Step::Mutants` through `mutants::run_at`
/// with `prepared_paths`'s diff and output-root paths, so the keyed paths are the
/// one decision `run_job` makes and `run_step` gains no branch.
#[derive(Spec)]
pub struct TheJobsRunnerDivertsTheMutationStepAloneToTheKeyedPaths;

/// When [`alive`](fn@crate::phase::gate_job::alive) cannot ask the host
/// whether a pid is running, the poll shall fail naming the question it could
/// not ask, never reading a host that cannot answer as a job that is dead,
/// since dead is the answer that starts the whole gate again.
#[derive(Spec)]
pub struct AlivesOwnFailureFailsThePollAndNeverRestartsTheJob;

/// When [`settle`](fn@crate::phase::gate_job::settle) is handed a record under
/// this key, it shall run `finished` first — a written outcome answering
/// `Done` before anything asks whether the pid is alive — and leave that pid's
/// liveness to `restart_or_running` only when no outcome is written.
#[derive(Spec)]
pub struct SettleReadsTheWrittenResultBeforeItAsksWhetherThePidIsAlive;

/// When [`restart_or_running`](fn@crate::phase::gate_job::restart_or_running)
/// is reached for a record under this key whose result `settle` found
/// unwritten, the answer it gives shall be `Running` while that pid is alive
/// and `Started` once it is dead — the attempt having died before finishing,
/// a fresh job runs under that same key.
#[derive(Spec)]
pub struct RestartOrRunningAnswersRunningForALivePidAndRestartsUnderTheSameKeyForADeadOne;

/// When [`contest`](fn@crate::phase::gate_job::contest) finds the pid of a
/// record under another key alive, it shall refuse the start outright naming
/// that other key, neither waiting for that job to finish nor restarting it
/// under the current key, since two gate runs at once on one machine is a cost
/// nobody asked for.
#[derive(Spec)]
pub struct ALiveForeignRecordRefusesTheStartNamingTheOtherKey;

/// When [`contest`](fn@crate::phase::gate_job::contest) finds the pid of a
/// record under another key dead, it shall run a fresh job under the current
/// key and answer `Started`, a stale record blocking nothing.
#[derive(Spec)]
pub struct ADeadForeignRecordStartsAFreshJobUnderTheCurrentKey;

/// When [`status`](fn@crate::phase::gate_job::status) answers over a live job
/// recorded under another key, the answer it gives shall carry that other key
/// — `GateStatus::Foreign`, a fourth variant beside `NoJob`, `Running` and
/// `Done` — so a reader learns which attempt it waits on rather than that
/// nothing is running.
#[derive(Spec)]
pub struct AStatusOverALiveForeignJobCarriesTheOtherKey;

/// When [`status`](fn@crate::phase::gate_job::status) classifies what the
/// record and the fresh key say, it shall run the three-way split `act` runs
/// — no record, a matching key, a foreign key — and reach `start` on no
/// branch of it, spawning nothing and writing nothing.
#[derive(Spec)]
pub struct TheStatusDoorSharesActsThreeWaySplitAndReachesStartOnNoBranch;

/// When [`matching_status`](fn@crate::phase::gate_job::matching_status) is
/// handed a record under this key, the answer it gives shall be `Done` for an
/// outcome already written, `Running` for a pid still alive with none written,
/// and `NoJob` where `restart_or_running` would start a fresh job.
#[derive(Spec)]
pub struct MatchingStatusAnswersNoJobWhereAPollWouldRestart;

/// When [`foreign_status`](fn@crate::phase::gate_job::foreign_status) is
/// handed a record under another key, the answer it gives shall be `Foreign`
/// naming that key while the pid is alive and `NoJob` once it is dead, a stale
/// record being nothing for a caller to wait on.
#[derive(Spec)]
pub struct ForeignStatusAnswersForeignWhileThatPidLivesAndNoJobOnceItIsDead;

/// When [`status_line`](fn@crate::phase::status_line) is handed a
/// `GateStatus`, the answer it gives shall be that variant's own line — one
/// apiece for `NoJob`, `Running`, `Foreign(other)` naming that other key, and
/// `Done(Ok(()))`, no two of the four alike — and, for `Done(Err(output))`,
/// this call's own `Err` carrying `output` unchanged, so a finished failure is
/// the one status this door cannot report as a pass.
#[derive(Spec)]
pub struct StatusLineAnswersEveryGateStatusItsOwnLineAndOnlyADoneFailureExitsNonZero;

/// When [`run_job`](fn@crate::phase::gate_job::run_job) reaches the end of
/// the plan, the outcome it writes once to `result_path` shall be
/// `Done(Result<(), String>)` as structured data — the pass, or the first
/// failing step's captured output — and no marker a reader must find in
/// captured text.
#[derive(Spec)]
pub struct TheDetachedChildWritesItsOutcomeAsStructuredDataNotAMarkerInText;

/// When [`bounded_output`](fn@crate::phase::gate_job::bounded_output) stands
/// in for a failing step's whole capture, the text it answers with shall carry
/// that step's own header up to and including `" failed: "`, the last 8 KiB of
/// the output after it, and a closing line naming `result_path`'s path for
/// what the bound cut off.
#[derive(Spec)]
pub struct TheBoundedStandInCarriesTheFailingHeaderTheLastTailAndThePath;

/// When a Phase 7 stop reads `Done(Err(output))` from
/// [`poll`](fn@crate::phase::gate_job::poll), the text it hands
/// `refusal_for` shall be `bounded_output`'s stand-in and never the raw
/// capture, so the refusal a poll produces is bounded however large the
/// failing step's own output is.
#[derive(Spec)]
pub struct ADoneErrReachesRefusalForThroughTheBoundedStandIn;

/// When [`refusal_for`](fn@crate::phase::ending::refusal_for) runs
/// `check_of_output` over that bounded stand-in, the refusal it composes shall
/// name the check that fired — a clippy lint name, or the red-run and check-12
/// markers the kept tail holds — rather than falling through to its
/// unnamed-failure answer.
#[derive(Spec)]
pub struct TheBoundedStandInStillNamesTheCheckThatFired;

/// When [`run`](fn@crate::phase::run) parses a `phase-check` invocation,
/// the branch it takes shall be `check` called in-process and blocked on
/// while `--job-key` is absent — a human's or CI's own call — and
/// `gate_job::run_job` for the key given while it is present, a flag only
/// `gate_job::start` sets.
#[derive(Spec)]
pub struct AnAbsentJobKeyRunsTheCheckInlineAndAPresentOneRunsTheJob;

// ---- execution class -----------------------------------------------------------

/// When the slice's crate declares a `proc-macro` or `custom-build` target,
/// its execution class shall be compile-time, naming which; otherwise it
/// shall be ordinary.
#[derive(Spec)]
#[lid(free)]
pub struct ACompileTimeSliceIsDisclosed;

/// When the slice is compile-time and the `compile-time-accepted` file of
/// its intent — wherever the layout puts that file in the slice's own crate
/// — does not exist, the policy shall refuse every edit, naming the file the
/// human commits to accept it.
#[derive(Spec)]
#[lid(free)]
pub struct ACompileTimeSliceNeedsTheHumansAcceptance;

// ---- sync: the mirrored artifacts ------------------------------------------------

/// When `sync` runs, it shall mirror each artifact the resolved `lid-rs`
/// ships — the `skill/`, `workflow/`, and `agent/` directories — to its
/// place in the project, and `--check` shall hold every one to the skill's
/// any-difference rule.
#[derive(Spec)]
#[lid(free)]
pub struct SyncMirrorsEveryArtifactTheDependencyShips;

// ---- phase-check 2: the forced edits Phase 2's own artifact requires elsewhere ----
//
// Phase 2's path row is the one row narrower than "the whole slice," and two
// of Phase 2's own edits force a second edit outside it: writing the claims
// file forces `pub mod spec;` in the file that declares the slice's modules,
// and dropping `#[lid(free)]` from a claim forces renaming every validator
// misnamed against it, because `misnamed` emits an assertion that every cited
// claim is free. Both are widened at `PreToolUse` — content-restricted, not
// location-restricted — and verified at the stop by a second step of phase
// 2's plan, `Step::ForcedEdits`, which re-reads every changed entry the rule
// admits and refuses the phase on any the two forms do not cover.
//
// The eighteen claims below are new, and with the two rewordings above they
// are this change's whole red set of twenty — the declarations-seat change's,
// as it gated at `a069ba2`. A later widening of the declaration form carries
// four claims of its own, one of them a rewording of a claim in this block;
// its three new ones are under their own heading at the end of this file, and
// none of the four is counted here. Every one of the twenty is written in the
// controlled language and carries no mark: each gets its own validator, named
// for it, so nothing here needs check 14's exemption. Three of them are the
// three rules of `is_forced_rename_line`, kept apart because each is
// independently defeatable and each *is* the security property — a rule that
// merged them would be satisfied by a line that defeated two of the three.
//
// Two things this mechanism leaves open are stated limits and no claim of any
// of these: a `quote!` block or a string literal whose own physical line reads
// as a plain-identifier function declaration passes the rename rule
// unexamined, and a validator every one of whose cited claims is already free
// compiles under any name at all, so a rename there is checked by neither this
// rule nor the compiler.

/// When [`forced_edit_scope`](fn@crate::phase::policy::forced_edit_scope) is
/// asked whether a changed crate-relative path is judged by this rule at all,
/// the answer it gives shall be `matches_any` against Phase 2's widened row
/// and not `matches_any` against `spec_files(claims)` — two clauses and no
/// third, the staging predicate that decides what a commit carries rather than
/// `verdict_of`, which decides what the agent may write.
#[derive(Spec)]
pub struct ForcedEditScopeIsTheStagedWidenedRowLessTheSpecFiles;

/// When
/// [`forced_declaration_file`](fn@crate::phase::policy::forced_declaration_file)
/// is asked which file a seat's forced declaration belongs in, the path it answers
/// with shall be `src/lib.rs` for a crate-root seat, else
/// `code.dir.join("mod.rs")` where that file exists on disk, else
/// `code.dir.with_extension("rs")` — resolved by existence in that order, never by
/// `SliceCode::module_file`'s formula alone, which names a file zero of this
/// crate's eight module slices have.
#[derive(Spec)]
pub struct TheForcedDeclarationFileIsResolvedByExistenceInThatOrder;

/// When [`seat_forced_edits`](fn@crate::phase::policy::seat_forced_edits)
/// resolves the declaration file every call of `judge_changed_entry` is
/// handed, the path it passes shall be `forced_declaration_file`'s
/// crate-relative answer joined onto this seat's `crate_prefix` — converted
/// once per seat, before the loop over entries — so a real `pub mod spec;`
/// insertion reaches the declaration branch rather than a line-count refusal.
#[derive(Spec)]
pub struct TheSeatConvertsTheDeclarationFileIntoTheEntriesOwnDomain;

// The claim below is corrected in place and keeps its name, by the same rule
// `PhaseTwoChecksTheClaimsBuild` at the head of this file follows. Its subject
// is `insertion_positions` — which line a declaration file's insertion may be —
// and the blank-line widening (this file's last block) leaves that function's
// body untouched, byte for byte. What the widening moved elsewhere is the
// *remainder* question, which was never `insertion_positions`' own to answer,
// so the sentence is trimmed to what that function still decides. Renaming it
// would enrol a claim whose subject does not change in the widening's red set,
// where Phase 5 would owe a failing validation no assertion could produce,
// since `insertion_positions` never goes back to `todo!()`. What is left is
// Phase 5's: its existing validator's four calls into
// `a_declaration_inserted_and_the_rest_admitted` exercise the remainder
// question this claim no longer makes, and move to the two new claims' own
// validators, where being red between Phases 3 and 6 is expected.

/// When [`insertion_positions`](fn@crate::phase::policy::insertion_positions)
/// is asked which of a declaration file's `after` lines the forced insertion
/// may be, the candidates it shall name are every index whose line reads `pub
/// mod spec;` byte for byte at column zero — no leading whitespace, which
/// would name a different, private item nested inside an inner `mod` block —
/// and nothing about the remainder removing one of them leaves, which is
/// another claim's question entirely.
#[derive(Spec)]
pub struct OnlyAnExactPubModSpecAtColumnZeroIsTheAdmittedInsertion;

/// When
/// [`is_forced_rename_line`](fn@crate::phase::policy::is_forced_rename_line)
/// reads a changed line pair, the lines it admits shall carry `fn` as the
/// first token of each, modulo leading whitespace and the modifiers `pub`,
/// `pub(...)`, `async`, `unsafe`, `const` and `extern "..."`, so a template's
/// `quote!(fn #name(` or `format!("fn {}(",` — whose first token is neither —
/// is refused outright and the line's own first token is the only candidate a
/// line with two `fn`s ever offers.
#[derive(Spec)]
pub struct AForcedRenameLineCarriesFnAsItsFirstToken;

/// When
/// [`is_forced_rename_line`](fn@crate::phase::policy::is_forced_rename_line)
/// reads the name token following `fn` on each side, the two names it admits
/// shall be plain Rust identifiers — a letter or underscore, then letters,
/// digits or underscores, ending at the first byte that is none of those — so
/// an interpolation placeholder passes on neither side.
#[derive(Spec)]
pub struct AForcedRenameLinesTwoNamesAreBothPlainRustIdentifiers;

/// When
/// [`is_forced_rename_line`](fn@crate::phase::policy::is_forced_rename_line)
/// compares the bytes of the two lines it has admitted as function
/// declarations, every byte they differ by shall be inside the name token
/// itself, so a generic list, an argument list, or anything else following the
/// name is identical on both sides and the rename is the whole of the change.
#[derive(Spec)]
pub struct EveryByteAForcedRenameDiffersByLiesInsideTheNameToken;

// The claim below is the twelfth rewording this file records, and the only
// rewording in the red set of the widening that lets a declaration land among
// blank lines (this file's last block, where that widening's three new claims
// are). Its old sentence — neither equal counts nor a declaration file whose
// `after` is exactly one line longer refuses — is false, not merely narrow:
// `4b036c7` took `lid-rs-shape/src/lib.rs` from one line to four, the
// doc-comment line, two blank lines, then the declaration, which is neither
// shape the old sentence named and is exactly the edit this arm exists to
// admit. A rename with the retired name kept beside it as a `#[deprecated]`
// alias, by the rule the earlier eleven follow: the alias registers no claim,
// so the graph sees only the claim it points at, and every citation of the
// retired name warns with its replacement — the later phases' work list, not
// this phase's.

/// When [`admits_forced_edit`](fn@crate::phase::policy::admits_forced_edit) has split both sides into raw lines and finds
/// their counts unequal in a file that is not the declaration file, it shall refuse naming the two raw line counts —
/// equal raw counts being the rename arm's, tested first, and the declaration file whose raw counts are unequal being
/// [`a_declaration_inserted_and_the_rest_admitted`](fn@crate::phase::policy::a_declaration_inserted_and_the_rest_admitted)'s
/// own question, three arms and no fourth, so no file but the declaration file may ever gain or lose a line at all.
#[derive(Spec)]
pub struct UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts;

/// The name [`UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts`]
/// carried while the declaration file's own arm was reached only when `after`
/// held exactly one line more than `before`. The alias registers no claim, so
/// the graph sees only the claim it points at; every citation of this name
/// warns with its replacement, and those citations are the later phases' work
/// list.
#[deprecated = "replaced by UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts"]
pub type ALineCountNeitherArmCoversRefusesNamingBothCounts =
    UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts;

/// When [`ChangeKind::of`](fn@crate::phase::policy::ChangeKind::of) classifies
/// an entry's status as `Created` or `Deleted` — `?` or `A` in either column,
/// `D` in either column, or `R` or `C` in the index column —
/// `judge_changed_entry` shall refuse that entry by name before any line of it
/// is read, a renamed- or copied-in file having no `before` under its new name
/// to read.
#[derive(Spec)]
pub struct ACreatedOrDeletedEntryIsRefusedBeforeAnyLineIsRead;

/// When [`changed_under`](fn@crate::phase::policy::changed_under) names no
/// entry for a seat, the answer `seat_forced_edits` gives shall be that seat's
/// pass, reached with no file read at all — every changed path having lain
/// outside this crate's prefix or been refused by `forced_edit_scope` as the
/// claims file itself is, which is the ordinary Phase 2 run.
#[derive(Spec)]
pub struct ASeatNothingInScopeNamesPassesWithNoFileRead;

/// When a Phase 2 agent's edit reaches
/// [`hook_pre_tool`](fn@crate::phase::hook_pre_tool) naming a path inside the
/// widened row, the verdict it answers with shall be the row's own, with no
/// reading of the file's content, since a tool input is not the file it would
/// produce and the content rule is the check's to run.
#[derive(Spec)]
pub struct ThePreToolPolicyAdmitsTheWidenedRowWithoutJudgingContent;

/// When [`check`](fn@crate::phase::check) runs phase 2 over a tree holding an
/// in-scope changed entry neither forced form admits, the check shall fail
/// naming that entry, so what the commit will carry is judged once against the
/// content rule the widened row was admitted under.
#[derive(Spec)]
pub struct PhaseTwosCheckFailsOnAnInScopeEntryNeitherFormAdmits;

/// When [`forced_edit_refusal`](fn@crate::phase::policy::forced_edit_refusal)
/// builds the refusal a leaf's failure earns, the text it answers with shall
/// carry that leaf's own detail — the first line pair it could not admit, the
/// two line counts, or the one line a declaration may add — in
/// `refusal_reason`'s own shape, the discipline row for the moment beside what
/// the phase may do instead.
#[derive(Spec)]
pub struct AForcedEditRefusalCarriesTheLeafsDetailInRefusalReasonsShape;

/// When [`run_step`](fn@crate::phase::run_step) reaches a step that needs a
/// slice and has none, the failure `NO_SLICE` carries shall name the branch
/// convention alone and no phase in particular, one message serving
/// `Step::ForcedEdits` at phase 2 and `Step::Red` at phase 5 alike.
#[derive(Spec)]
pub struct TheMissingSliceFailureNamesTheConventionAndNoPhase;

/// When [`plan`](fn@crate::phase::plan) is asked for phase 2, the vector it
/// answers with shall be `Step::Check` then `Step::ForcedEdits` in that order,
/// so a tree that will not compile stops at the first and the agent reads the
/// compiler's own check-14 message, which names the identifier it expects,
/// rather than a refusal about a line this rule can only call shaped-right or
/// not.
#[derive(Spec)]
pub struct PhaseTwosPlanIsTheCheckThenTheForcedEditsStep;

/// When [`run_step`](fn@crate::phase::run_step) reaches `Step::ForcedEdits`,
/// it shall run `policy::forced_edits_account_for` for the slice the step
/// took, the variant carrying no data of its own and this arm resolving
/// neither `SliceCrates` nor `SliceCode`, which are that call's own work at
/// run time.
#[derive(Spec)]
pub struct TheForcedEditsStepTakesTheSliceAndCallsForcedEditsAccountFor;

// The claim below gives `run_step`'s `Step::Shape` arm the requirement every
// other named arm of that match already carries, so an arm answering `Ok(())`
// without running the pass is a falsifiable implementation rather than an
// unwritten one. The pass runs in-process over the loaded project, as the sync
// step's does; it invokes no cargo. Written in the controlled language and
// carrying no mark.

/// When [`run_step`](fn@crate::phase::run_step) reaches
/// [`Step::Shape`](crate::phase::Step::Shape) for a project, the step's answer
/// shall be [`shape_report::report`](fn@crate::shape_report::report)'s own
/// result for that project — every library member's `docs/intent/shape.md`
/// written afresh on the way, as that pass writes them.
#[derive(Spec)]
pub struct TheShapeStepRunsTheShapeReportOverTheProject;

/// When
/// [`forced_edits_account_for`](fn@crate::phase::policy::forced_edits_account_for)
/// resolves what one seat is judged by, the pair that reaches `judge_changed_entry`
/// shall be `seat_code`'s answer for that seat, resolved by this caller and passed
/// down as `seat_forced_edits`' own `code` parameter, beside the `claims`
/// `seat_forced_edits` resolves for itself through `seat_claims` — the division
/// `workspace_paths` and `seat_workspace_paths` already keep, and never the own
/// seat's answers reused for the companion, which would judge a proc-macro slice's
/// scope against the wrong directory and fail open.
#[derive(Spec)]
pub struct ASeatsCodeComesFromTheCallerAndItsClaimsFromTheSeatBody;

/// When
/// [`forced_edits_account_for`](fn@crate::phase::policy::forced_edits_account_for)
/// finds `project.root()` and the git repository's top level disagreeing once both
/// are canonicalised, it shall refuse naming both canonical paths before any seat is
/// resolved, a check that reports success having judged nothing being worse than one
/// that will not run.
#[derive(Spec)]
pub struct ADivergedGitRootRefusesThePhaseBeforeAnySeat;

// ---- the declaration may land among blank lines ------------------------------
//
// The declaration arm above shipped admitting a declaration file only when
// `after` held exactly one raw line more than `before`. That refuses this
// repository's one real instance of the edit: `4b036c7` took
// `lid-rs-shape/src/lib.rs` from one line to four — the doc-comment line, two
// blank lines, then `pub mod spec;` — and the commit landed by hand instead,
// outside any phase. The widened rule is per gap, not per file: for each
// candidate line `insertion_positions` names, with the remainder being `after`
// minus that one raw line, the two blank-run vectors must be equal in length
// and index-wise non-decreasing, and only then do the non-blank sequences face
// the pairwise rename walk. A blank line may be added at any gap and removed
// at none, so a blank line that merely *moves* — spent at one gap to pay for
// one added at another — is refused, which an aggregate count would admit.
//
// Three claims below are new. With the rewording of
// `UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts` above they
// are this widening's whole red set of four. It is disjoint from the twenty
// the declarations-seat change spent: those twenty gated at `a069ba2`, under
// the rule this widening replaces, and no member of this set is one of them.
//
// The gap property is two claims and not one conjunction, for the reason
// `is_forced_rename_line`'s three are three: each half is independently
// defeatable, and the two traces this rule turns on — `4b036c7` admitted, the
// moved blank line refused — leave the non-blank sequences identical on both
// sides, so a conjunctive claim's validator would still pass with the rename
// half deleted outright. Each new claim gets its own validator, named for it,
// so none needs check 14's exemption.

/// When
/// [`a_remainders_gaps_and_content_admit_it`](fn@crate::phase::policy::a_remainders_gaps_and_content_admit_it)
/// weighs one candidate's remainder against the raw `before`, the two vectors
/// [`blank_run_lengths`](fn@crate::phase::policy::blank_run_lengths) answers for them shall be equal in length
/// and index-wise non-decreasing from `before` to the remainder — the equal length being the content-parity test
/// itself and no formality, a list of `n` non-blank lines having exactly `n + 1` gaps — refusing an unequal
/// length by naming the two gap counts and a fallen gap by naming that gap's index and its two counts, so a
/// blank line may be added at any gap and removed at none.
#[derive(Spec)]
pub struct ARemaindersGapsMatchBeforesCountAndNeverFall;

/// When
/// [`a_remainders_gaps_and_content_admit_it`](fn@crate::phase::policy::a_remainders_gaps_and_content_admit_it)
/// has found the two gap vectors equal in length and never falling, the answer it gives shall be
/// [`every_differing_pair_is_a_rename`](fn@crate::phase::policy::every_differing_pair_is_a_rename)'s over
/// [`non_blank_lines`](fn@crate::phase::policy::non_blank_lines) of `before` and of the remainder, so a
/// non-blank line differing by more than its own name token refuses though no gap fell, and that walk — whose
/// `zip` passes silently over a longer slice's tail — is reached only with the equal-length inputs the gap test
/// has already established.
#[derive(Spec)]
pub struct ARemaindersNonBlankLinesMustStillEachBeAnAdmittedRename;

/// When [`is_blank_line`](fn@crate::phase::policy::is_blank_line) reads a
/// line, the lines it calls blank shall be the empty one and the one carrying
/// only whitespace — `line.trim().is_empty()`, the single definition of blank
/// this slice has — and no line holding any other byte, however little of it
/// there is.
#[derive(Spec)]
pub struct ABlankLineIsEmptyOrWhitespaceOnly;

// ---- the synchronous channels are bounded --------------------------------------
//
// Two agent-visible channels hand over a captured tool output whole. One is the
// synchronous `phase-check <n>` refusal, composed by `checked` at every phase
// whose stop settles its check inline; the other is the clippy text
// `clippy_verdict` returns as additional context after every edit. Neither has a
// `JobKey`, so neither can spill what it cuts to a file the way the detached
// gate's `bounded_output` does. What both reuse instead is `TAIL_BYTES` itself,
// spent as one budget through the keyless `gate_job::bounded_text` —
// `HEAD_BYTES` (`TAIL_BYTES / 4`) kept from the front, `TAIL_BYTES - HEAD_BYTES`
// from the back, and an elision marker naming the cut byte count between them.
// One limit, split, not a second limit invented for a second pair of callers.
//
// The four claims below are new, and they are this change's whole red set.
//
// Two of them are `bounded_text`'s two dispatch arms, and not one conjunction:
// a mutant collapsing either arm into the other — truncating text that already
// fits, or passing an oversized capture through whole — is caught by the
// validator of the arm it was not, where a single claim over both would leave
// one of those mutants nothing to fail. `first_bytes` and the widened
// `last_bytes(text, n)` carry no claim of their own, for the reason
// `last_bytes`'s own fixed-`TAIL_BYTES` form carries none today: each cuts to a
// character boundary and decides nothing else.
//
// Neither arm's claim states that boundary rule, which is the only decision
// either cutter holds. A boundary mutant therefore dies only against a fixture
// whose cut point falls inside a multi-byte character; an all-ASCII fixture
// leaves it alive with both validators green.
//
// `clippy_verdict`'s claim is collected here rather than beside the post-edit
// clippy claim it joins, so that the set `check_red` reddens is countable in one
// place instead of reconstructed from the places each claim would otherwise sit.
// Each of the four gets its own validator, named for it, so none needs check
// 14's exemption and none carries a mark.

/// When [`bounded_text`](fn@crate::phase::gate_job::bounded_text) is handed
/// text longer than `TAIL_BYTES`, the string it answers with shall carry
/// `first_bytes(text, HEAD_BYTES)`, then a marker naming how many bytes it
/// elided, then `last_bytes(text, TAIL_BYTES - HEAD_BYTES)` — the capture's two
/// ends with a count of what stood between them in place of the middle.
#[derive(Spec)]
pub struct TextOverTheBudgetKeepsItsFirstBytesItsLastBytesAndAnElidedByteCount;

/// When [`bounded_text`](fn@crate::phase::gate_job::bounded_text) is handed text
/// no longer than `TAIL_BYTES`, the string it answers with shall be that text
/// unchanged — no marker, and neither end sliced from a text short enough for
/// the two ends to overlap.
#[derive(Spec)]
pub struct TextAtOrUnderTheBudgetPassesThroughBoundedTextUnchanged;

/// When a failing synchronous `phase-check` reaches
/// [`refusal_for`](fn@crate::phase::ending::refusal_for) through
/// `synchronous_refusal`, the text that call is handed shall be
/// `gate_job::bounded_text`'s answer for the check's own captured output and
/// never that capture whole, so the refusal an inline check produces is bounded
/// however large that check's output is.
#[derive(Spec)]
pub struct ASynchronousChecksFailureReachesRefusalForThroughTheKeylessBound;

/// When [`hook_post_edit`](fn@crate::phase::hook_post_edit) hands the agent the
/// verdict of a failing clippy run, the diagnostics `clippy_verdict` returns
/// shall be `gate_job::bounded_text`'s answer for the filtered output and never
/// that output whole, so a break re-reported on every edit of the cascade
/// fixing it spends a bounded share of the context that fix needs.
#[derive(Spec)]
pub struct ClippyVerdictsFailureIsBoundedTheSameWayOnEveryEdit;

// ---- phase-check 7: `min_inputs` reaches the test child, from the manifest ------
//
// `lid-rs` reads `LID_RS_MIN_INPUTS` at run time and cannot write it: the
// manifest door, `Project::setting_node`, is this crate's alone. What this crate
// owes is reading `[workspace.metadata.lid_rs.runtime] min_inputs` and handing it
// to the two steps that run the workspace's lib test binaries, `Step::Regen` and
// `Step::LibTests` — one compiled binary under two test filters.
//
// The ten claims below are new, and they are this change's whole red set. They
// sit on four new leaves and one new arm, one decision to a leaf:
// `policy::runtime_table_of` decides whether the `runtime` node is a table (three
// claims, one per arm, the shape `shape_report::table_of` already has);
// `policy::min_inputs_setting` decides whether the `min_inputs` key is a positive
// integer (three claims, one per arm); `policy::min_inputs_env` composes the two
// into a fact about the manifest alone (one claim, a data assertion on its
// return); and `with_environment`, beside `cargo_step` in `mod.rs`, is the one
// place a `Some` becomes `.env` and a `None` becomes `.env_remove` (two claims,
// one per arm, each checkable through `Command::get_envs` with nothing spawned).
// The last claim is the wiring itself, cited on `run_step`'s new arm and on
// `min_inputs_env`, and validated end to end through a `phase::fixture` copy
// whose own test runs `lid-rs`'s real `ubiquitous` at one span.
//
// None is cited on `Project::setting_node`, for the reason the `gate_extra`
// claims above are not: the raw door is a hand commit no phase can write, so a
// claim implemented only there would have no Phase 3 to leave it `todo!()`.
// Every item these claims name but `run_step` and the `Step` variants is written
// at Phase 3, so those are named in code spans and never linked: a link to an
// item that does not yet exist fails the doc gate. The language still wants the
// trigger to be a link, so each trigger links the existing thing the new leaf is
// handed — `Project::setting_node`'s answer, a `serde_json::Value`, a
// `Project`, a `std::process::Command` — which is what a validator constructs.
// All ten are written in the controlled language and carry no mark; each gets
// its own validator, named for it.

/// When `policy::runtime_table_of` is handed
/// [`setting_node`](method@crate::project::Project::setting_node)'s answer for
/// a manifest carrying no `runtime` table, the table it answers with shall be
/// the empty table, so a workspace that configures none reads every runtime key
/// as absent rather than failing the gate.
#[derive(Spec)]
pub struct AnAbsentRuntimeTableIsEmpty;

/// When `policy::runtime_table_of` is handed
/// [`setting_node`](method@crate::project::Project::setting_node)'s answer for
/// a `runtime` node that is not a table — a string, a list, a number, a boolean
/// — it shall refuse, naming `runtime` and the value as written.
#[derive(Spec)]
pub struct ARuntimeNodeThatIsNotATableIsRefused;

/// When `policy::runtime_table_of` is handed
/// [`setting_node`](method@crate::project::Project::setting_node)'s answer
/// for a `runtime` table, the table it answers with shall be that table as
/// written, every key and value carried unchanged.
#[derive(Spec)]
pub struct AWellFormedRuntimeTableIsCarriedAsWritten;

/// When [`policy::min_inputs_setting`](fn@crate::phase::policy::min_inputs_setting) is handed no
/// `Value` because the `runtime` table holds no
/// `min_inputs` key, its answer shall be `Ok(None)`, no configured value,
/// leaving the default to `lid_rs::validate::min_inputs_from` so this crate
/// carries no second copy of `MIN_INPUTS`.
#[derive(Spec)]
pub struct AnAbsentMinInputsKeyAnswersNoConfiguredValue;

/// When [`policy::min_inputs_setting`](fn@crate::phase::policy::min_inputs_setting) is handed a
/// `Value` that is a positive integer, its answer shall be
/// `Ok(Some(...))` carrying that integer's decimal string.
#[derive(Spec)]
pub struct APositiveMinInputsSettingIsCarriedAsItsDecimalString;

/// When [`policy::min_inputs_setting`](fn@crate::phase::policy::min_inputs_setting) is handed a
/// `Value` that is not a positive integer — zero, a
/// negative number, a string, a float, a list — it shall refuse, naming
/// `runtime.min_inputs` and the value as written, since a floor of zero would
/// pass check 24's count rule on a claim no span ever reached.
#[derive(Spec)]
pub struct AMinInputsSettingThatIsNotAPositiveIntegerIsRefusedNamingItsValue;

/// When `policy::min_inputs_env` reads a
/// [`Project`](crate::project::Project) whose manifest configures no
/// `runtime.min_inputs`, the pair it answers with shall be
/// `("LID_RS_MIN_INPUTS", None)` — the variable's name, still paired, with no
/// value — and never an answer that omits the pair.
#[derive(Spec)]
pub struct AnAbsentMinInputsKeyPairsTheVariableNameWithNoValue;

/// When [`with_environment`](fn@crate::phase::with_environment) is handed a
/// `Command` and an entry `(key, Some(value))`, the
/// `Command` it answers with shall carry that key set to that value, reported
/// by `Command::get_envs` as `(key, Some(value))`.
#[derive(Spec)]
pub struct AnEnvironmentEntryWithAValueSetsTheVariable;

/// When [`with_environment`](fn@crate::phase::with_environment) is handed a
/// `Command` and an entry `(key, None)`, the `Command`
/// it answers with shall carry that key as removed, reported by
/// `Command::get_envs` as `(key, None)`, so the child never inherits the parent
/// process's own value for it.
#[derive(Spec)]
pub struct AnEnvironmentEntryWithNoValueRemovesTheVariable;

/// When [`run_step`](fn@crate::phase::run_step) runs
/// [`Step::Regen`](crate::phase::Step::Regen) or
/// [`Step::LibTests`](crate::phase::Step::LibTests) for a project, the cargo
/// child it spawns shall carry `LID_RS_MIN_INPUTS` as `policy::min_inputs_env`
/// answers it for that project, so a lib test reaching `lid-rs`'s `ubiquitous`
/// judges the count rule at the manifest's configured floor.
#[derive(Spec)]
pub struct TheMinInputsSettingIsPassedToStepRegenAndStepLibTests;

// ---- phase-check 7: the free-mark count may never rise --------------------------
//
// Check 26 cannot refuse a rise: `Step::Regen` rewrites every library member's
// `docs/intent/trace.md` immediately before `Step::LibTests` compares it, so
// the comparison is a file against itself. The ratchet reads each crate's
// document twice — as committed at `HEAD` and as the working tree now holds
// it — and refuses when any `## <slice>` section's free count is strictly
// greater in the working copy. Per slice, never per crate: the crate-wide
// `Claims: ` line above the first section is never read, since a crate total
// hides a mark moving between slices. A slice or a whole document absent from
// `HEAD` is compared against zero, so a new slice may not start free either.
//
// The fifteen claims below are new, and they are this change's whole red set
// but for the gate-order claim's second in-place correction above. They sit on
// the parser (`slice_sections`, `free_count_in_section`, composed by
// `free_marks_by_slice`: four claims), the comparison (`free_mark_rises`:
// three, the third so a `>` widened to `>=` cannot survive), the refusal
// (`free_marks_refusal`, `free_mark_rise_line`: two), the two reads
// (`policy::document_at_head`: three; `working_document`: one), the step's own
// arm with `crate_free_mark_rises` and `free_marks_step` (one), and its place in
// the floor (one, beside the regen's and the shape step's).
//
// Every item these claims name but `run_step`, `plan`, `Project` and the
// existing `Step` variants is written at Phase 3, so those are named in code
// spans and never linked: a link to an item that does not yet exist fails the
// doc gate. Each trigger links the existing thing the new leaf is handed — a
// `Path`, a `BTreeMap`, a `Vec`, a `Project` — which is what a validator
// constructs. All fifteen are written in the controlled language and carry no
// mark; a burn-down closing free marks elsewhere is no place to open new ones.

/// When a trace document's text at a `Path` is split into
/// sections by [`slice_sections`](fn@crate::phase::slice_sections) and read by `free_marks_by_slice`, the map it
/// answers with shall carry each `## ` section's free count under that
/// section's own trimmed heading, and never a count read from the text before
/// the first `## ` line, which belongs to no section.
#[derive(Spec)]
pub struct ASectionsFreeCountIsKeyedByItsOwnHeadingNeverThePreamble;

/// When [`free_count_in_section`](fn@crate::phase::free_count_in_section) is handed a `Path`, a slice
/// and a section body whose first line beginning `Claims: ` has the shape
/// `Claims: {controlled} controlled, {free} free, {total} total.`
/// that `ledger_line` renders, its answer shall be `Ok` carrying that line's
/// `{free}` count, the middle of its three `", "`-separated fields stripped of
/// `" free"` and parsed as `u32`.
#[derive(Spec)]
pub struct AWellFormedClaimsLineAnswersItsSlicesFreeCount;

/// When [`free_count_in_section`](fn@crate::phase::free_count_in_section) is handed a `Path`, a slice
/// and a section body with no line beginning `Claims: `, or whose first such
/// line does not split into three `", "`-separated fields, or whose middle
/// field does not end in `" free"`, or whose count does not parse as `u32`, it
/// shall refuse naming that path and that slice, never reading the section's
/// free count as zero.
#[derive(Spec)]
pub struct AMissingOrMalformedClaimsLineRefusesNamingTheFileAndSlice;

/// When [`free_marks_by_slice`](fn@crate::phase::free_marks_by_slice) is handed a `Path` and a text
/// with no line beginning `## `, its answer shall be `Ok` carrying the empty
/// map — for the empty string an absent document folds to, as for a text
/// holding only a crate-wide `Claims: ` line.
#[derive(Spec)]
pub struct ADocumentWithNoSlicesAnswersTheEmptyFreeMarksMap;

/// When `working_document` reads a [`Project`](crate::project::Project) whose
/// root holds nothing at the path it is handed, its answer shall be
/// `Ok(None)`, the same answer `policy::document_at_head` gives a path absent
/// at `HEAD`, so a library member that never writes a `docs/intent/trace.md`
/// contributes no rise and no refusal.
#[derive(Spec)]
pub struct AnAbsentWorkingCopyAnswersNoDocumentTheSameAsAnAbsentCommittedOne;

/// When [`free_mark_rises`](fn@crate::phase::free_mark_rises) compares a working
/// `BTreeMap` holding a slice whose count is
/// strictly greater than the committed map's count for it, the list it answers
/// with shall carry a `FreeMarkRise` naming that slice, its committed count and
/// its working count.
#[derive(Spec)]
pub struct ASlicesFreeCountRisingFromTheCommittedMapIsARise;

/// When [`free_mark_rises`](fn@crate::phase::free_mark_rises) compares a working
/// `BTreeMap` holding a slice the committed map
/// does not hold at all, that slice shall be compared against a committed
/// count of zero, so a positive working count is a `FreeMarkRise` whose
/// `committed` is zero and a working count of zero is no rise.
#[derive(Spec)]
pub struct ASliceAbsentFromTheCommittedMapIsComparedAgainstZero;

/// When [`free_mark_rises`](fn@crate::phase::free_mark_rises) compares a working
/// `BTreeMap` whose count for a slice is equal to
/// or below the committed map's count for it, the list it answers with shall
/// carry no `FreeMarkRise` for that slice, an unchanged count and a fallen one
/// both passing.
#[derive(Spec)]
pub struct ACountEqualToOrBelowTheCommittedOneIsNoRise;

/// When [`free_marks_refusal`](fn@crate::phase::free_marks_refusal) is handed crates whose every
/// `Vec` of `FreeMarkRise` is empty, its answer shall be
/// `Ok(())` — the empty list of crates included — so a gate at which nothing
/// rose passes this step.
#[derive(Spec)]
pub struct NoRiseAnywherePassesTheFreeMarksStep;

/// When [`free_marks_refusal`](fn@crate::phase::free_marks_refusal) is handed crates of which any
/// `Vec` of `FreeMarkRise` is non-empty, it shall refuse with
/// one line per rise, crate by crate, each rendered by `free_mark_rise_line`
/// naming the crate, the slice, the committed count and the new count in that
/// order.
#[derive(Spec)]
pub struct AnyRiseRefusesNamingTheCrateSliceCommittedAndNewCounts;

/// When `policy::document_at_head` asks a
/// [`Project`](crate::project::Project)'s `HEAD` for a path that `HEAD` holds,
/// its answer shall be `Ok(Some(text))`, `text` being that path's committed
/// content as `git show HEAD:./<path>` prints it.
#[derive(Spec)]
pub struct APathPresentAtHeadAnswersSomeOfItsText;

/// When `policy::document_at_head` asks a
/// [`Project`](crate::project::Project) whose `HEAD` resolves for a path that
/// `HEAD` holds no blob at, its answer shall be `Ok(None)`, so a trace
/// document new since the last gate commit reads every one of its slices as
/// committed at zero.
#[derive(Spec)]
pub struct AFileAbsentAtHeadCountsAsNoCommittedTraceDocument;

/// When `policy::document_at_head` asks a
/// [`Project`](crate::project::Project) whose `HEAD` does not resolve at all,
/// as in a repository with no commit ever made, it shall refuse naming the path
/// and git's own stderr, and never answer `Ok(None)`, which would pass every
/// rise as a count over zero.
#[derive(Spec)]
pub struct HeadItselfFailingToResolveRefusesRatherThanAnsweringZero;

/// When [`run_step`](fn@crate::phase::run_step) reaches `Step::FreeMarks` for
/// a [`Project`](crate::project::Project), the step's answer shall be
/// `free_marks_refusal`'s own result over every library member's rises, sorted
/// by crate name, each crate's `docs/intent/trace.md` as committed at `HEAD`
/// compared per slice against its working copy, and an absent copy on either
/// side read as the empty document.
#[derive(Spec)]
pub struct TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember;

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7, the vector it
/// answers with shall carry `Step::FreeMarks` immediately after
/// [`Step::LibTests`](crate::phase::Step::LibTests), ahead of the package,
/// `sync --check` and mutation steps, so a rise refuses the gate before the
/// tarball build and the mutation run are paid for.
#[derive(Spec)]
pub struct TheFreeMarksStepRunsImmediatelyAfterLibTestsInThePhaseSevenFloor;

// ---- phase-check 7: the shape finding count may never rise ----------------------
//
// The free-mark ratchet's sequel over `docs/intent/shape.md`. `Step::Shape`
// refuses only a denying slice with a finding, so a slice at `warn` may climb
// gate after gate with nothing refusing it. The ratchet reads each library
// member's shape document twice — as committed at `HEAD` and as the working
// tree now holds it, after `Step::Shape` has rewritten it earlier in the same
// floor — and refuses when any row of the per-slice `Slice`/`Level`/`Findings`
// table carries a strictly greater count in the working copy. Per slice, never
// per crate, and never the crate-wide `Rule`/`Findings` table above it. The
// synthetic `(no slice)` row is a slice like any other here: which table a row
// sits in decides whether it counts, never its name.
//
// The six claims below are new, and with the gate-order claim's third in-place
// correction above they are this change's whole red set. They sit on the
// parser (`shape_slice_rows` and `shape_finding_count`, composed by
// `shape_counts_by_slice`: four claims), the step's own arm with
// `crate_shape_count_rises` and `shape_counts_step` (one), and its place in the
// floor (one). The two reads, `FreeMarkRise`, the comparison and the refusal
// are the free-mark half's, reused under the claims already above; the refusal
// and its line gain a noun parameter at Phase 3, which changes neither claim's
// wording, so neither is re-derived here.
//
// Every item these claims name but `run_step`, `plan`, `Project`, `Path` and
// the existing `Step` variants is written or widened at Phase 3, so those are
// named in code spans and never linked. All six are written in the controlled
// language and carry no mark; a burn-down closing free marks elsewhere is no
// place to open new ones.

/// When [`shape_slice_rows`](fn@crate::phase::shape_slice_rows) is handed a shape document's `str` text holding
/// both the `| Rule | Findings |` table and the `| Slice | Level | Findings |`
/// table, the rows it answers with shall be exactly the lines after the slice
/// table's own `|---|---|---|` separator, up to the first line that does not
/// both begin and end with a pipe, and never a row of the rule table, so the
/// map `shape_counts_by_slice` answers from them holds the slice table's counts
/// alone.
#[derive(Spec)]
pub struct TheShapeSliceTableIsFoundOnlyUnderItsOwnHeaderNeverTheRuleTable;

/// When [`shape_counts_by_slice`](fn@crate::phase::shape_counts_by_slice) is handed a `Path` and a
/// text with no `| Slice | Level | Findings |` header line immediately followed
/// by its `|---|---|---|` separator, its answer shall be `Ok` carrying the
/// empty map — for the empty string an absent document folds to, as for a text
/// holding only the `| Rule | Findings |` table.
#[derive(Spec)]
pub struct ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap;

/// When [`shape_finding_count`](fn@crate::phase::shape_finding_count) is handed a `Path` and a row
/// that, trimmed of its leading and trailing pipes and split on the pipes that
/// remain, has exactly three cells whose third, trimmed, parses as `u32`, its
/// answer shall be `Ok` carrying the first cell, trimmed, as the slice and the
/// third cell's count.
#[derive(Spec)]
pub struct AWellFormedShapeTableRowAnswersItsSlicesFindingsCount;

/// When [`shape_finding_count`](fn@crate::phase::shape_finding_count) is handed a `Path` and a row
/// that does not split into exactly three cells, or whose third cell does not
/// parse as `u32`, it shall refuse naming that path and the row's own first
/// cell, never reading the row's count as zero.
#[derive(Spec)]
pub struct AMalformedShapeTableRowRefusesNamingTheFileAndSlice;

/// When [`run_step`](fn@crate::phase::run_step) reaches `Step::ShapeCounts` for
/// a [`Project`](crate::project::Project), the step's answer shall be
/// `free_marks_refusal`'s own result over every library member's rises, sorted
/// by crate name, each crate's `docs/intent/shape.md` as committed at `HEAD`
/// compared per slice against its working copy on its `Slice`/`Level`/`Findings`
/// table alone, an absent copy on either side read as the empty document, and
/// every rise named as shape findings, never as free marks.
#[derive(Spec)]
pub struct TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument;

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7, the vector it
/// answers with shall carry `Step::ShapeCounts` immediately after
/// [`Step::MarkCounts`](crate::phase::Step::MarkCounts), ahead of the package,
/// `sync --check` and mutation steps, so a rise refuses the gate before the
/// tarball build and the mutation run are paid for.
#[derive(Spec)]
pub struct TheShapeCountsStepRunsImmediatelyAfterTheMarkCountsStepInThePhaseSevenFloor;

/// The name
/// [`TheShapeCountsStepRunsImmediatelyAfterTheMarkCountsStepInThePhaseSevenFloor`]
/// carried while `Step::ShapeCounts` ran immediately after `Step::FreeMarks`, with
/// nothing between them. The alias registers no claim, so the graph sees
/// only the claim it points at; every citation of this name warns with its
/// replacement.
#[deprecated = "replaced by TheShapeCountsStepRunsImmediatelyAfterTheMarkCountsStepInThePhaseSevenFloor"]
pub type TheShapeCountsStepRunsImmediatelyAfterTheFreeMarksStepInThePhaseSevenFloor =
    TheShapeCountsStepRunsImmediatelyAfterTheMarkCountsStepInThePhaseSevenFloor;

/// When [`run_step`](fn@crate::phase::run_step) reaches
/// [`Step::Conform`](crate::phase::Step::Conform) for a project, the step's
/// answer shall be [`conformance::report`](fn@crate::conformance::report)'s
/// own result for that project — every library member's
/// `docs/intent/conformance.md` written afresh on the way, as that pass
/// writes them.
#[derive(Spec)]
pub struct TheConformStepRunsTheConformanceReportOverTheProject;

/// When [`run_step`](fn@crate::phase::run_step) reaches
/// [`Step::ConformCounts`](crate::phase::Step::ConformCounts) for a project,
/// the step's answer shall be `free_marks_refusal`'s own result over every
/// library member's rises, sorted by crate name, each crate's
/// `docs/intent/conformance.md` as committed at `HEAD` compared per slice
/// against its working copy on its `Slice`/`Level`/`Findings` table alone, an
/// absent copy on either side read as the empty document, and every rise
/// named as conformance findings, never as shape findings or free marks.
#[derive(Spec)]
pub struct TheConformCountsStepRunsTheRatchetOverEveryLibraryMembersConformanceDocument;

// Renamed: `TheConformStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor`'s
// own sentence is false the moment `Step::Runtime` sits between `Step::Conform`
// and `Step::Regen`. Kept as a `#[deprecated]` type alias under the old name,
// mirroring `TheShapeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor`'s
// own precedent exactly.

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7, the vector it
/// answers with shall carry `Step::Conform` immediately before
/// [`Step::Runtime`](crate::phase::Step::Runtime), so the conformance
/// document is on disk before the runtime document is written, behind
/// `Step::Shape` and ahead of the regen and the lib tests.
#[derive(Spec)]
pub struct TheConformStepRunsImmediatelyBeforeTheRuntimeStepInThePhaseSevenFloor;

/// The name
/// [`TheConformStepRunsImmediatelyBeforeTheRuntimeStepInThePhaseSevenFloor`]
/// carried while `Step::Conform` ran immediately before `Step::Regen`, with
/// nothing between them. The alias registers no claim, so the graph sees
/// only the claim it points at; every citation of this name warns with its
/// replacement.
#[deprecated = "replaced by TheConformStepRunsImmediatelyBeforeTheRuntimeStepInThePhaseSevenFloor"]
pub type TheConformStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor =
    TheConformStepRunsImmediatelyBeforeTheRuntimeStepInThePhaseSevenFloor;

// New: the runtime step's own placement, its own dispatch, and its own
// staging/tolerance — the identical three-claim shape `Step::Conform`'s own
// landing gave, with no fourth (ratchet) claim, per owner decision Q15 B.

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7, the vector it
/// answers with shall carry [`Step::Runtime`](crate::phase::Step::Runtime)
/// immediately before [`Step::Regen`](crate::phase::Step::Regen), so the
/// runtime document is on disk before the regen step writes the trace
/// documents, behind `Step::Conform` and ahead of the lib tests.
#[derive(Spec)]
pub struct TheRuntimeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor;

/// When [`run_step`](fn@crate::phase::run_step) reaches
/// [`Step::Runtime`](crate::phase::Step::Runtime) for a project, the step's
/// answer shall be [`runtime::report`](fn@crate::runtime::report)'s own
/// result for that project — every library member's
/// `docs/intent/runtime.md` written afresh on the way, as that pass writes
/// them.
#[derive(Spec)]
pub struct TheRuntimeStepRunsTheRuntimeReportOverTheProject;

/// When [`staged_paths`](fn@crate::phase::policy::staged_paths) is asked for
/// Phase 7, the set it answers with shall carry each of
/// `project.library_members()`'s own `docs/intent/runtime.md`, under that
/// member's manifest directory, beside the phase's allowed paths and the
/// bump's root files, and at every other phase none of those documents — so
/// the stop stages what `Step::Runtime` wrote wherever in the workspace it
/// wrote it.
#[derive(Spec)]
pub struct TheRegeneratedRuntimeDocumentsJoinTheStagedSetAtPhaseSevenOnly;

/// When
/// [`outside_policy_clean`](fn@crate::phase::integrity::outside_policy_clean)
/// finds a library member's `docs/intent/runtime.md` changed at a phase
/// whose staged set does not carry it, the stop shall not be refused over
/// that document — which, being outside the staged set, is still never
/// committed there.
#[derive(Spec)]
pub struct AChangedRuntimeDocumentOutsideItsStagedPhaseDoesNotRefuseTheStop;

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7, the vector it
/// answers with shall carry `Step::ConformCounts` immediately after
/// [`Step::ShapeCounts`](crate::phase::Step::ShapeCounts), ahead of the
/// package, `sync --check` and mutation steps, so a rise refuses the gate
/// before the tarball build and the mutation run are paid for.
#[derive(Spec)]
pub struct TheConformCountsStepRunsImmediatelyAfterTheShapeCountsStepInThePhaseSevenFloor;

/// When [`staged_paths`](fn@crate::phase::policy::staged_paths) is asked for
/// Phase 7, the set it answers with shall carry each of
/// `project.library_members()`'s own `docs/intent/conformance.md`, under that
/// member's manifest directory, beside the phase's allowed paths and the
/// bump's root files, and at every other phase none of those documents — so
/// the stop stages what `Step::Conform` wrote wherever in the workspace it
/// wrote it.
#[derive(Spec)]
pub struct TheRegeneratedConformanceDocumentsJoinTheStagedSetAtPhaseSevenOnly;

/// When
/// [`outside_policy_clean`](fn@crate::phase::integrity::outside_policy_clean)
/// finds a library member's `docs/intent/conformance.md` changed at a phase
/// whose staged set does not carry it, the stop shall not be refused over
/// that document — which, being outside the staged set, is still never
/// committed there.
#[derive(Spec)]
pub struct AChangedConformanceDocumentOutsideItsStagedPhaseDoesNotRefuseTheStop;

// ---- phase-check 7: the mark counts may never rise -------------------------------

/// When [`untraced_count_in_section`](fn@crate::phase::untraced_count_in_section)
/// is handed a `Path`, a slice and a section body whose first line beginning
/// `Marks: ` has the shape `Marks: {untraced} untraced, {untyped_error}
/// untyped-error.` that `marks_line` renders, its answer shall be `Ok`
/// carrying that line's `{untraced}` count, the first of its two `", "`-
/// separated fields stripped of `" untraced"` and parsed as `u32`.
#[derive(Spec)]
pub struct AWellFormedMarksLineAnswersItsSlicesUntracedCount;

/// When
/// [`untyped_error_count_in_section`](fn@crate::phase::untyped_error_count_in_section)
/// is handed a `Path`, a slice and a section body whose first line beginning
/// `Marks: ` has the shape `Marks: {untraced} untraced, {untyped_error}
/// untyped-error.` that `marks_line` renders, its answer shall be `Ok`
/// carrying that line's `{untyped_error}` count, the second of its two `",
/// "`-separated fields stripped of `" untyped-error."` and parsed as `u32`.
#[derive(Spec)]
pub struct AWellFormedMarksLineAnswersItsSlicesUntypedErrorCount;

/// When [`untraced_count_in_section`](fn@crate::phase::untraced_count_in_section)
/// or
/// [`untyped_error_count_in_section`](fn@crate::phase::untyped_error_count_in_section)
/// is handed a `Path`, a slice and a section body with no line beginning
/// `Marks: `, or whose first such line does not split into two `", "`-
/// separated fields, or whose relevant field does not end in the suffix that
/// function reads, or whose count does not parse as `u32`, it shall refuse
/// naming that path and that slice, never reading the section's count as
/// zero.
#[derive(Spec)]
pub struct AMissingOrMalformedMarksLineRefusesNamingTheFileAndSlice;

/// When [`run_step`](fn@crate::phase::run_step) reaches `Step::MarkCounts` for
/// a [`Project`](crate::project::Project), the step's answer shall be `Ok(())`
/// exactly when neither the untraced count nor the untyped-error count rose
/// for any library member's `docs/intent/trace.md`, each compared per slice
/// against its committed copy at `HEAD` (an absent copy on either side read
/// as the empty document), and otherwise `Err` joining, by a newline, every
/// untraced rise's own line under the noun `"untraced marks"` followed by
/// every untyped-error rise's own line under the noun `"untyped-error
/// marks"`, each block sorted by crate name — so a rise in either count is
/// never named as the other, nor as free marks.
#[derive(Spec)]
pub struct TheMarkCountsStepRunsTheRatchetOverEveryLibraryMembersTraceDocument;

/// When [`plan`](fn@crate::phase::plan) is asked for phase 7, the vector it
/// answers with shall carry `Step::MarkCounts` immediately after
/// [`Step::FreeMarks`](crate::phase::Step::FreeMarks), ahead of the package,
/// `sync --check` and mutation steps, so a rise refuses the gate before the
/// tarball build and the mutation run are paid for.
#[derive(Spec)]
pub struct TheMarkCountsStepRunsImmediatelyAfterTheFreeMarksStepInThePhaseSevenFloor;
