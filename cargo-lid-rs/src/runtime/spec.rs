//! Claims for the `runtime` slice — `cargo lid-rs runtime` runs the
//! collecting suite and reports checks 23, 24 and 25, per library member
//! (`cargo-lid-rs/src/runtime/lld.md`). See that document for the full
//! design each claim below traces to.

use lid_rs::Spec;

// ---- The subcommand takes no argument, and never re-enters itself --------

/// When [`no_arguments`](fn@crate::runtime::no_arguments) is given an
/// argument list that is not empty, it shall refuse, naming the first
/// argument of that list.
#[derive(Spec)]
pub struct AnyArgumentIsRejectedByName;

/// When [`refuse_if_capturing`](fn@crate::runtime::refuse_if_capturing) is
/// given that `LID_RS_CAPTURE` is already set in this process's own
/// environment, it shall refuse, naming `LID_RS_CAPTURE`.
#[derive(Spec)]
pub struct ProcessAlreadyCapturingIsRefusedNamingTheVariable;

// ---- Configuration: `capture` --------------------------------------------

/// When [`capture_setting`](fn@crate::runtime::capture_setting) is given no
/// value, the setting it answers shall be `"target/lid/traces"`.
#[derive(Spec)]
pub struct AnAbsentCaptureKeyDefaultsToTargetLidTraces;

/// When [`capture_spelled`](fn@crate::runtime::capture_spelled) is given a
/// value that is not a JSON string, it shall refuse, naming `runtime.capture`
/// and the value as written.
#[derive(Spec)]
pub struct ACaptureValueThatIsNotAStringIsRefusedNamingIt;

/// When [`safe_capture_path`](fn@crate::runtime::safe_capture_path) is given
/// a path, the answer it gives shall be true exactly when that path is
/// non-empty and relative and holds only plain-name components.
#[derive(Spec)]
pub struct ASafeCapturePathIsNonEmptyRelativeAndPlainNamed;

/// When [`capture_path`](fn@crate::runtime::capture_path) is given a path
/// [`safe_capture_path`](fn@crate::runtime::safe_capture_path) accepts, the
/// setting it answers shall be that path unchanged.
#[derive(Spec)]
pub struct ASafeCapturePathIsCarriedAsWritten;

/// When [`capture_path`](fn@crate::runtime::capture_path) is given a path
/// [`safe_capture_path`](fn@crate::runtime::safe_capture_path) refuses, it
/// shall refuse, naming that path as written.
#[derive(Spec)]
pub struct AnUnsafeCaptureValueIsRefusedNamingIt;

/// When [`capture_dir`](fn@crate::runtime::capture_dir) is given a
/// configuration, the directory it answers shall be that configuration's
/// `capture` setting joined onto the project's own workspace root.
#[derive(Spec)]
pub struct TheCaptureDirectoryIsResolvedAgainstTheWorkspaceRoot;

// ---- Trace candidates: only `*.json`, directly inside the directory ------

/// When [`trace_candidates`](fn@crate::runtime::trace_candidates) is given a
/// directory holding regular `.json` files, the paths it answers shall be
/// every one of them.
#[derive(Spec)]
pub struct AJsonFileDirectlyInsideADirectoryIsATraceCandidate;

/// When [`trace_candidates`](fn@crate::runtime::trace_candidates) is given a
/// directory that does not exist, the paths it answers shall be empty.
#[derive(Spec)]
pub struct AMissingCaptureDirectoryAnswersNoTraceCandidates;

/// When [`clear_capture_dir`](fn@crate::runtime::clear_capture_dir) is given
/// a directory holding files, the ones removed shall be exactly its own
/// `.json` files, never a subdirectory and never a file of any other name.
#[derive(Spec)]
pub struct OnlyJsonFilesDirectlyInTheCaptureDirectoryAreRemoved;

// ---- The collecting run ---------------------------------------------------

/// When [`collecting_suite_args`](fn@crate::runtime::collecting_suite_args)
/// answers the collecting run's own arguments, they shall be exactly `test`,
/// `--lib`, `--workspace`, `--no-fail-fast`, `--locked`.
#[derive(Spec)]
pub struct TheCollectingSuiteRunsCargoTestLibWorkspaceNoFailFastLocked;

// ---- Reading a persisted trace file ---------------------------------------

/// When [`trace_file_of`](fn@crate::runtime::trace_file_of) is given a
/// well-formed trace file, the value it answers shall carry that file's own
/// `validator` and `findings` fields, unchanged.
#[derive(Spec)]
pub struct ATraceFileParsesItsValidatorAndFindings;

/// When [`span_of`](fn@crate::runtime::span_of) is given one span's JSON
/// object, the value it answers shall carry that object's own `file` and
/// `name` fields, unchanged.
#[derive(Spec)]
pub struct ATraceFilesSpansParseTheirFileAndName;

/// When [`trace_file_of`](fn@crate::runtime::trace_file_of) is given a file
/// it cannot read or parse, it shall refuse, naming that file's own path.
#[derive(Spec)]
pub struct AnUnreadableOrMalformedTraceFileIsRefusedNamingThePath;

// ---- Completeness: only a registered validator's file counts -------------

/// When [`registered_validators`](fn@crate::runtime::registered_validators)
/// is given every `VALIDATIONS` edge, the set it answers shall carry each
/// edge's own `item`.
#[derive(Spec)]
pub struct ARegisteredValidatorIsOneNamedByAValidationsEdge;

/// When [`known_trace_files`](fn@crate::runtime::known_trace_files) is given
/// trace files and the registered validators, the ones it keeps shall be
/// exactly those whose own `validator` is among them.
#[derive(Spec)]
pub struct AStaleOrFixtureTraceFileIsDroppedSilently;

/// When [`known_candidates`](fn@crate::runtime::known_candidates) is given
/// trace candidates and the registered validators, the ones it keeps shall
/// be exactly those whose own file name, before `.json`, is among them —
/// excluded before either is ever parsed.
#[derive(Spec)]
pub struct AFileNamedForNoRegisteredValidatorIsExcludedBeforeParsing;

/// When [`missing_validators`](fn@crate::runtime::missing_validators) is
/// given the known trace files and the registered validators, the set it
/// answers shall be every registered validator none of those files names.
#[derive(Spec)]
pub struct TheMissingValidatorsAreTheRegisteredOnesNoKnownFileNames;

/// When [`missing_validators`](fn@crate::runtime::missing_validators) is
/// given the registry canary's own sentinel edge among the registered
/// validators, the set it answers shall carry no entry for it.
#[derive(Spec)]
pub struct TheCanarySentinelIsNeverCountedMissing;

/// When [`refuse_if_incomplete`](fn@crate::runtime::refuse_if_incomplete) is
/// given a non-empty set of missing validators, it shall refuse, naming every
/// one of them.
#[derive(Spec)]
pub struct AMissingTraceFileForARegisteredValidatorRefusesTheRunNamingIt;

// ---- The reached set, and checks 23/24 from `findings` text alone --------

/// When [`reached_set`](fn@crate::runtime::reached_set) is given every known
/// trace file, the set it answers shall be the union of every span's own
/// `(file, name)` across all of them.
#[derive(Spec)]
pub struct TheReachedSetIsTheUnionOfEverySpansFileAndName;

/// When [`line_finding`](fn@crate::runtime::line_finding) is given a line
/// beginning `"unreached: "`, the finding it answers shall be
/// [`LineFinding::Unreached`](crate::runtime::LineFinding::Unreached)
/// carrying the rest of that line.
#[derive(Spec)]
pub struct ALineBeginningUnreachedNamesACheck23Finding;

/// When [`line_finding`](fn@crate::runtime::line_finding) is given a line
/// beginning `"wrong outcome: "`, the finding it answers shall be
/// [`LineFinding::WrongOutcome`](crate::runtime::LineFinding::WrongOutcome)
/// carrying the rest of that line.
#[derive(Spec)]
pub struct ALineBeginningWrongOutcomeNamesACheck24Finding;

/// When [`line_finding`](fn@crate::runtime::line_finding) is given a line
/// beginning with neither literal prefix, the finding it answers shall be
/// `None`.
#[derive(Spec)]
pub struct ANeitherPrefixedLineIsNotAFinding;

/// When [`findings_of`](fn@crate::runtime::findings_of) is given a trace
/// file's own `findings` text, the list it answers shall carry every line
/// [`line_finding`](fn@crate::runtime::line_finding) names a finding, in the
/// text's own order, and no other line.
#[derive(Spec)]
pub struct EveryNamedLineOfAFindingsTextIsCarriedInOrder;

// ---- Attributing a claim to its owning crate and slice --------------------

/// When [`crate_module_prefix`](fn@crate::runtime::crate_module_prefix) is
/// given a package name, the prefix it answers shall be that name with every
/// `-` mapped to `_`.
#[derive(Spec)]
pub struct PackageHyphensBecomeUnderscores;

/// When [`last_segment`](fn@crate::runtime::last_segment) is given a path
/// holding `::`, the segment it answers shall be the part after that path's
/// final `::`.
#[derive(Spec)]
pub struct TheLastSegmentOfAPathIsAfterItsFinalDoubleColon;

/// When [`claim_owning_crate`](fn@crate::runtime::claim_owning_crate) is
/// given a claim name and the library members, the crate it answers shall be
/// the one whose own module prefix equals that name's first `::` segment.
#[derive(Spec)]
pub struct AClaimsOwningCrateIsItsNamesFirstSegment;

/// When [`claim_slice`](fn@crate::runtime::claim_slice) is given a claim the
/// dumped specs name, the slice it answers shall be
/// `layout::slice_owning`'s own answer for that claim's own defining file.
#[derive(Spec)]
pub struct AClaimIsAttributedToTheSliceOwningItsDefiningFile;

/// When [`owning_crate_name`](fn@crate::runtime::owning_crate_name) is given
/// a workspace-relative file and the library members, the name it answers
/// shall be the one member whose own root the file's absolute path starts
/// with, or `None` where no member's does.
#[derive(Spec)]
pub struct TheOwningCrateNameIsTheOneMemberWhoseRootTheFileStartsWith;

/// When [`finding_owned_by`](fn@crate::runtime::finding_owned_by) is given a
/// finding and a member, the answer it gives shall be true exactly when
/// [`claim_owning_crate`](fn@crate::runtime::claim_owning_crate) names that
/// member for the finding's own claim.
#[derive(Spec)]
pub struct AFindingIsOwnedByTheMemberItsClaimsOwningCrateNames;

// ---- The cited/flow join for check 25 -------------------------------------

/// When [`cited_items`](fn@crate::runtime::cited_items) is given every
/// `IMPLEMENTATIONS` edge, the set it answers shall carry exactly one entry
/// for a citing function however many claims it cites.
#[derive(Spec)]
pub struct ACitedSetHasOneEntryPerFileAndItemHoweverManyClaimsItImplements;

/// When [`flow_set`](fn@crate::runtime::flow_set) is given every library
/// member, the set it answers shall carry every flow-classified shape's own
/// file, rebased against the workspace root, paired with its own function
/// name.
#[derive(Spec)]
pub struct TheFlowSetIsEveryFlowShapesRebasedFileAndFunction;

/// When [`flow_join_for`](fn@crate::runtime::flow_join_for) is given a cited
/// item and a flow set carrying no shape at its own file and function, the
/// join it answers shall be [`FlowJoin::Zero`](crate::runtime::FlowJoin::Zero).
#[derive(Spec)]
pub struct AnEdgeMatchingNoFlowShapeIsNotAFlowNode;

/// When [`flow_join_for`](fn@crate::runtime::flow_join_for) is given a cited
/// item and a flow set carrying exactly one shape at its own file and
/// function, the join it answers shall be
/// [`FlowJoin::One`](crate::runtime::FlowJoin::One).
#[derive(Spec)]
pub struct AnEdgeMatchingExactlyOneFlowShapeIsTheFlowNodeToCheck;

/// When [`flow_join_for`](fn@crate::runtime::flow_join_for) is given a cited
/// item and a flow set carrying several shapes at its own file and function,
/// the join it answers shall be [`FlowJoin::Many`](crate::runtime::FlowJoin::Many)
/// carrying their count.
#[derive(Spec)]
pub struct AnEdgeMatchingSeveralFlowShapesIsReportedAmbiguousNotChecked;

/// When [`check25_finding`](fn@crate::runtime::check25_finding) is given a
/// cited flow node whose own `(file, function)` the reached set carries, the
/// finding it answers shall be `None`.
#[derive(Spec)]
pub struct ACitedFlowNodeInTheReachedSetIsNoFinding;

/// When [`check25_finding`](fn@crate::runtime::check25_finding) is given a
/// cited flow node whose own `(file, function)` the reached set does not
/// carry, the finding it answers shall be `Some`, carrying that node's own
/// path.
#[derive(Spec)]
pub struct ACitedFlowNodeNotInTheReachedSetIsAFinding;

/// When [`flow_node_slice`](fn@crate::runtime::flow_node_slice) is given a
/// cited flow node, the slice it answers shall be `layout::slice_owning`'s
/// own answer for that node's own file, or `(no slice)` where none owns it.
#[derive(Spec)]
pub struct AFlowNodeIsAttributedToTheSliceOwningItsFile;

/// When [`min_inputs_env_action`](fn@crate::runtime::min_inputs_env_action)
/// is given the project's own `min_inputs` value, the answer it gives shall
/// carry that value where there is one, and answer removal where there is
/// none.
#[derive(Spec)]
pub struct MinInputsIsSetWhenConfiguredAndRemovedOtherwise;

/// When [`check_25_counts`](fn@crate::runtime::check_25_counts) is given a
/// cited item the flow set carries no shape at its own file and function
/// for, the counts and the unreached list it answers shall be unchanged.
#[derive(Spec)]
pub struct AZeroFlowJoinLeavesTheCountsAndTheUnreachedListUnchanged;

/// When [`check_25_counts`](fn@crate::runtime::check_25_counts) is given a
/// cited item the flow set carries several shapes at its own file and
/// function for, the not-counted list it answers shall carry
/// [`ambiguous_line`](fn@crate::runtime::ambiguous_line)'s own line for it,
/// leaving its own counts unchanged.
#[derive(Spec)]
pub struct AManyFlowJoinIsCarriedNotCountedLeavingTheCountsUnchanged;

/// When [`count_one_flow_node`](fn@crate::runtime::count_one_flow_node) is
/// given a cited flow node whose own `(file, function)` the reached set
/// carries, the counts and the unreached list it updates shall be
/// unchanged.
#[derive(Spec)]
pub struct ACitedFlowNodeWithNoFindingLeavesTheCountsAndTheUnreachedListUnchanged;

/// When [`count_one_flow_node`](fn@crate::runtime::count_one_flow_node) is
/// given a cited flow node whose own `(file, function)` the reached set
/// does not carry, it shall carry the finding's own line onto the unreached
/// list it updates, raising that node's own slice's `c25` by one.
#[derive(Spec)]
pub struct ACitedFlowNodeWithAFindingRaisesC25AndIsCarriedUnreached;

// ---- The per-crate counts and document ------------------------------------

/// When [`zeroed_slice_counts`](fn@crate::runtime::zeroed_slice_counts) is
/// given a crate's root, the map it answers shall carry every layout slice
/// that crate holds, each starting at a zeroed count.
#[derive(Spec)]
pub struct EveryLayoutSliceBeginsItsCrateAtZero;

/// When [`count_one_finding`](fn@crate::runtime::count_one_finding) is given
/// a finding, the entry it updates shall carry that finding's own check
/// total one higher than before — `c23` for unreached, `c24` for wrong
/// outcome.
#[derive(Spec)]
pub struct AnUnreachedOrWrongOutcomeFindingIncrementsItsOwnCount;

/// When [`no_slice_counts_row`](fn@crate::runtime::no_slice_counts_row) is
/// given a crate's own slice counts, the row it answers shall be present
/// exactly when the `(no slice)` entry is not all zero, and empty otherwise.
#[derive(Spec)]
pub struct TheNoSliceRowAppearsExactlyWhenTheUnattributedFoldIsNonzero;

/// When [`unreached_flow_section`](fn@crate::runtime::unreached_flow_section)
/// is given unreached-flow-node lines, the text it answers shall carry them
/// sorted lexically, and be empty where there are none.
#[derive(Spec)]
pub struct TheUnreachedListIsSortedLexically;

/// When [`not_counted_section`](fn@crate::runtime::not_counted_section) is
/// given ambiguous-join lines, the text it answers shall carry them sorted
/// under a `## Not counted` heading exactly when the list is not empty, and
/// be empty otherwise.
#[derive(Spec)]
pub struct TheNotCountedSectionAppearsExactlyWhenAmbiguousJoinsExist;

/// When [`document_path`](fn@crate::runtime::document_path) is given a
/// crate's root, the path it answers shall be `docs/intent/runtime.md` under
/// that root.
#[derive(Spec)]
pub struct TheDocumentIsDocsIntentRuntimeMdUnderTheCrateRoot;

/// When [`write_document`](fn@crate::runtime::write_document) is given a
/// crate root and a document's text, the file at that root's
/// `docs/intent/runtime.md` shall be that text, its `docs/intent` directory
/// created where it does not exist.
#[derive(Spec)]
pub struct WritingTheRuntimeDocumentCreatesItsDirectoryOnDemand;

/// When [`write_document`](fn@crate::runtime::write_document) cannot write
/// the document, it shall refuse, naming the document's own path.
#[derive(Spec)]
pub struct AFailedRuntimeWriteIsRefusedNamingThePath;

// ---- The end-to-end run ---------------------------------------------------

/// When [`report`](fn@crate::runtime::report) runs a real collecting suite
/// over a project, the `docs/intent/runtime.md` it writes for a member shall
/// carry its own real check-25 counts and its own real unreached-flow-node
/// line, from spans a real, persisted trace file recorded — narrowed to
/// check 25 alone, below: a check-23 or check-24 finding needs a claim with
/// no validator, or one whose own `Outcome` disagrees with what it records,
/// which neither this fixture nor a cheap one manufactures (Decisions).
#[derive(Spec)]
pub struct AMembersDocumentReflectsItsRealCollectingRunsFindings;
