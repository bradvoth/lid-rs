# Intent trace

Generated from this crate's registry by `cargo test --lib -- --ignored regen`, and
compared against the registry by check 26. Nothing on this page is hand-written.

A row carries what the registry holds, which is a claim's parts and never its
sentence. For a claim marked free the registry holds none of its parts, so a change
to a free claim's wording changes no row here; for a claim held to the controlled
language it changes the row that claim stands in.

Claims: 17 controlled, 0 free, 17 total.
Marks: 0 untraced, 9 untyped-error.

## lid_rs_pipeline

Claims: 17 controlled, 0 free, 17 total.
Marks: 0 untraced, 9 untyped-error.

| Claim | Pattern | Language | Implemented by | Validated by |
| --- | --- | --- | --- | --- |
| `lid_rs_pipeline::spec::ABranchThatNamesNoSliceIsRefusedNamingTheConvention` | EventDriven | held | lid_rs_pipeline::slice_named (lid-rs-pipeline/src/lib.rs:284), lid_rs_pipeline::status (lid-rs-pipeline/src/lib.rs:238) | lid_rs_pipeline::tests::a_branch_that_names_no_slice_is_refused_naming_the_convention (lid-rs-pipeline/src/lib.rs:1063) |
| `lid_rs_pipeline::spec::ABranchWithNoPhaseCommitOfItsOwnIsAnsweredWithItsBranchPoint` | EventDriven | held | lid_rs_pipeline::branch_log (lid-rs-pipeline/src/lib.rs:302), lid_rs_pipeline::newest_phase (lid-rs-pipeline/src/lib.rs:381), lid_rs_pipeline::status (lid-rs-pipeline/src/lib.rs:238) | lid_rs_pipeline::tests::a_branch_with_no_phase_commit_of_its_own_is_answered_with_its_branch_point (lid-rs-pipeline/src/lib.rs:925) |
| `lid_rs_pipeline::spec::ACommitTheBranchsBaseAlsoReachesIsNotThisBranchsPhase` | EventDriven | held | lid_rs_pipeline::branch_log (lid-rs-pipeline/src/lib.rs:302) | lid_rs_pipeline::tests::a_commit_the_branchs_base_also_reaches_is_not_this_branchs_phase (lid-rs-pipeline/src/lib.rs:872) |
| `lid_rs_pipeline::spec::ADirtyWorkingTreeIsReportedAndNotRefused` | EventDriven | held | lid_rs_pipeline::Status (lid-rs-pipeline/src/lib.rs:151), lid_rs_pipeline::uncommitted (lid-rs-pipeline/src/lib.rs:404) | lid_rs_pipeline::tests::a_dirty_working_tree_is_reported_and_not_refused (lid-rs-pipeline/src/lib.rs:989) |
| `lid_rs_pipeline::spec::ADocumentChangedAfterTheNewestPhaseCommitRestartsAtPhaseTwo` | EventDriven | held | lid_rs_pipeline::Restart (lid-rs-pipeline/src/lib.rs:128), lid_rs_pipeline::document_changed (lid-rs-pipeline/src/lib.rs:469), lid_rs_pipeline::reached_verdict (lid-rs-pipeline/src/lib.rs:443), lid_rs_pipeline::restart_of (lid-rs-pipeline/src/lib.rs:484), lid_rs_pipeline::since_newest_phase (lid-rs-pipeline/src/lib.rs:419), lid_rs_pipeline::watched_documents (lid-rs-pipeline/src/lib.rs:459) | lid_rs_pipeline::tests::a_document_changed_after_the_newest_phase_commit_restarts_at_phase_two (lid-rs-pipeline/src/lib.rs:968) |
| `lid_rs_pipeline::spec::AMalformedPhaseSubjectIsAFindingAgainstItsCommit` | EventDriven | held | lid_rs_pipeline::malformed_findings (lid-rs-pipeline/src/lib.rs:496), lid_rs_pipeline::phase_record (lid-rs-pipeline/src/lib.rs:338) | lid_rs_pipeline::tests::a_malformed_phase_subject_is_a_finding_against_its_commit (lid-rs-pipeline/src/lib.rs:1001) |
| `lid_rs_pipeline::spec::APhaseIsTheNumberOfItsSubjectsPhasePrefix` | EventDriven | held | lid_rs_pipeline::checked_phase (lid-rs-pipeline/src/lib.rs:357), lid_rs_pipeline::phase_record (lid-rs-pipeline/src/lib.rs:338) | lid_rs_pipeline::tests::a_phase_is_the_number_of_its_subjects_phase_prefix (lid-rs-pipeline/src/lib.rs:888) |
| `lid_rs_pipeline::spec::AToolTrailerTheBinaryDoesNotMatchIsAFinding` | EventDriven | held | lid_rs_pipeline::tool_findings (lid-rs-pipeline/src/lib.rs:539) | lid_rs_pipeline::tests::a_tool_trailer_the_binary_does_not_match_is_a_finding (lid-rs-pipeline/src/lib.rs:1018) |
| `lid_rs_pipeline::spec::AnUnresolvableSliceIsAFindingBesideTheStateAndNotARefusal` | EventDriven | held | lid_rs_pipeline::unresolvable_findings (lid-rs-pipeline/src/lib.rs:552) | lid_rs_pipeline::tests::an_unresolvable_slice_is_a_finding_beside_the_state_and_not_a_refusal (lid-rs-pipeline/src/lib.rs:1035) |
| `lid_rs_pipeline::spec::AnUnresolvableSliceLeavesTheRestartVerdictUnanswered` | EventDriven | held | lid_rs_pipeline::Status (lid-rs-pipeline/src/lib.rs:151), lid_rs_pipeline::restart_verdict (lid-rs-pipeline/src/lib.rs:431) | lid_rs_pipeline::tests::an_unresolvable_slice_leaves_the_restart_verdict_unanswered (lid-rs-pipeline/src/lib.rs:1048) |
| `lid_rs_pipeline::spec::EveryPhaseCommitOnTheBranchIsReportedWithItsTrailers` | EventDriven | held | lid_rs_pipeline::Status (lid-rs-pipeline/src/lib.rs:151), lid_rs_pipeline::branch_log (lid-rs-pipeline/src/lib.rs:302), lid_rs_pipeline::phase_commits (lid-rs-pipeline/src/lib.rs:320), lid_rs_pipeline::phase_record (lid-rs-pipeline/src/lib.rs:338), lid_rs_pipeline::trailers (lid-rs-pipeline/src/lib.rs:369) | lid_rs_pipeline::tests::every_phase_commit_on_the_branch_is_reported_with_its_trailers (lid-rs-pipeline/src/lib.rs:939) |
| `lid_rs_pipeline::spec::ThePhaseNextIsTheFirstOneTheBranchHasNoCommitFor` | EventDriven | held | lid_rs_pipeline::next_phase (lid-rs-pipeline/src/lib.rs:393) | lid_rs_pipeline::tests::the_phase_next_is_the_first_one_the_branch_has_no_commit_for (lid-rs-pipeline/src/lib.rs:908) |
| `lid_rs_pipeline::spec::TheRenderingIsBuiltFromTheReportAndNeverFromASecondReading` | EventDriven | held | lid_rs_pipeline::rendered_state (lid-rs-pipeline/src/lib.rs:612), lid_rs_pipeline::rendering (lid-rs-pipeline/src/lib.rs:591) | lid_rs_pipeline::tests::the_rendering_is_built_from_the_report_and_never_from_a_second_reading (lid-rs-pipeline/src/lib.rs:1129) |
| `lid_rs_pipeline::spec::TheRenderingNamesEveryFindingTheReportHolds` | EventDriven | held | lid_rs_pipeline::rendered_findings (lid-rs-pipeline/src/lib.rs:637), lid_rs_pipeline::rendering (lid-rs-pipeline/src/lib.rs:591) | lid_rs_pipeline::tests::the_rendering_names_every_finding_the_report_holds (lid-rs-pipeline/src/lib.rs:1141) |
| `lid_rs_pipeline::spec::TheReportCarriesTheStateAndTheFindingsTheReadingRaised` | EventDriven | held | lid_rs_pipeline::Report (lid-rs-pipeline/src/lib.rs:190), lid_rs_pipeline::status (lid-rs-pipeline/src/lib.rs:238) | lid_rs_pipeline::tests::the_report_carries_the_state_and_the_findings_the_reading_raised (lid-rs-pipeline/src/lib.rs:1077) |
| `lid_rs_pipeline::spec::TheReportIsWrittenToStatusJsonWhateverItFound` | EventDriven | held | lid_rs_pipeline::write_report (lid-rs-pipeline/src/lib.rs:573) | lid_rs_pipeline::tests::the_report_is_written_to_status_json_whatever_it_found (lid-rs-pipeline/src/lib.rs:1106) |
| `lid_rs_pipeline::spec::TheStateIsTheNewestPhaseCommitTheBranchMade` | EventDriven | held | lid_rs_pipeline::newest_phase (lid-rs-pipeline/src/lib.rs:381), lid_rs_pipeline::phase_commits (lid-rs-pipeline/src/lib.rs:320) | lid_rs_pipeline::tests::the_state_is_the_newest_phase_commit_the_branch_made (lid-rs-pipeline/src/lib.rs:855) |
