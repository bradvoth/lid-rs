# Intent trace

Generated from this crate's registry by `cargo test --lib -- --ignored regen`, and
compared against the registry by check 26. Nothing on this page is hand-written.

A row carries what the registry holds, which is a claim's parts and never its
sentence. For a claim marked free the registry holds none of its parts, so a change
to a free claim's wording changes no row here; for a claim held to the controlled
language it changes the row that claim stands in.

Claims: 17 controlled, 0 free, 17 total.
Marks: 0 untraced, 0 untyped-error.

## lid_rs_pipeline

Claims: 17 controlled, 0 free, 17 total.
Marks: 0 untraced, 0 untyped-error.

| Claim | Pattern | Language | Implemented by | Validated by |
| --- | --- | --- | --- | --- |
| `lid_rs_pipeline::spec::ABranchThatNamesNoSliceIsRefusedNamingTheConvention` | EventDriven | held | lid_rs_pipeline::slice_named (lid-rs-pipeline/src/lib.rs:342), lid_rs_pipeline::status (lid-rs-pipeline/src/lib.rs:297) | lid_rs_pipeline::tests::a_branch_that_names_no_slice_is_refused_naming_the_convention (lid-rs-pipeline/src/lib.rs:1115) |
| `lid_rs_pipeline::spec::ABranchWithNoPhaseCommitOfItsOwnIsAnsweredWithItsBranchPoint` | EventDriven | held | lid_rs_pipeline::branch_log (lid-rs-pipeline/src/lib.rs:359), lid_rs_pipeline::newest_phase (lid-rs-pipeline/src/lib.rs:438), lid_rs_pipeline::status (lid-rs-pipeline/src/lib.rs:297) | lid_rs_pipeline::tests::a_branch_with_no_phase_commit_of_its_own_is_answered_with_its_branch_point (lid-rs-pipeline/src/lib.rs:977) |
| `lid_rs_pipeline::spec::ACommitTheBranchsBaseAlsoReachesIsNotThisBranchsPhase` | EventDriven | held | lid_rs_pipeline::branch_log (lid-rs-pipeline/src/lib.rs:359) | lid_rs_pipeline::tests::a_commit_the_branchs_base_also_reaches_is_not_this_branchs_phase (lid-rs-pipeline/src/lib.rs:924) |
| `lid_rs_pipeline::spec::ADirtyWorkingTreeIsReportedAndNotRefused` | EventDriven | held | lid_rs_pipeline::Status (lid-rs-pipeline/src/lib.rs:153), lid_rs_pipeline::uncommitted (lid-rs-pipeline/src/lib.rs:461) | lid_rs_pipeline::tests::a_dirty_working_tree_is_reported_and_not_refused (lid-rs-pipeline/src/lib.rs:1041) |
| `lid_rs_pipeline::spec::ADocumentChangedAfterTheNewestPhaseCommitRestartsAtPhaseTwo` | EventDriven | held | lid_rs_pipeline::Restart (lid-rs-pipeline/src/lib.rs:130), lid_rs_pipeline::document_changed (lid-rs-pipeline/src/lib.rs:523), lid_rs_pipeline::reached_verdict (lid-rs-pipeline/src/lib.rs:499), lid_rs_pipeline::restart_of (lid-rs-pipeline/src/lib.rs:537), lid_rs_pipeline::since_newest_phase (lid-rs-pipeline/src/lib.rs:476), lid_rs_pipeline::watched_documents (lid-rs-pipeline/src/lib.rs:514) | lid_rs_pipeline::tests::a_document_changed_after_the_newest_phase_commit_restarts_at_phase_two (lid-rs-pipeline/src/lib.rs:1020) |
| `lid_rs_pipeline::spec::AMalformedPhaseSubjectIsAFindingAgainstItsCommit` | EventDriven | held | lid_rs_pipeline::malformed_findings (lid-rs-pipeline/src/lib.rs:549), lid_rs_pipeline::phase_record (lid-rs-pipeline/src/lib.rs:395) | lid_rs_pipeline::tests::a_malformed_phase_subject_is_a_finding_against_its_commit (lid-rs-pipeline/src/lib.rs:1053) |
| `lid_rs_pipeline::spec::APhaseIsTheNumberOfItsSubjectsPhasePrefix` | EventDriven | held | lid_rs_pipeline::checked_phase (lid-rs-pipeline/src/lib.rs:414), lid_rs_pipeline::phase_record (lid-rs-pipeline/src/lib.rs:395) | lid_rs_pipeline::tests::a_phase_is_the_number_of_its_subjects_phase_prefix (lid-rs-pipeline/src/lib.rs:940) |
| `lid_rs_pipeline::spec::AToolTrailerTheBinaryDoesNotMatchIsAFinding` | EventDriven | held | lid_rs_pipeline::tool_findings (lid-rs-pipeline/src/lib.rs:592) | lid_rs_pipeline::tests::a_tool_trailer_the_binary_does_not_match_is_a_finding (lid-rs-pipeline/src/lib.rs:1070) |
| `lid_rs_pipeline::spec::AnUnresolvableSliceIsAFindingBesideTheStateAndNotARefusal` | EventDriven | held | lid_rs_pipeline::unresolvable_findings (lid-rs-pipeline/src/lib.rs:605) | lid_rs_pipeline::tests::an_unresolvable_slice_is_a_finding_beside_the_state_and_not_a_refusal (lid-rs-pipeline/src/lib.rs:1087) |
| `lid_rs_pipeline::spec::AnUnresolvableSliceLeavesTheRestartVerdictUnanswered` | EventDriven | held | lid_rs_pipeline::Status (lid-rs-pipeline/src/lib.rs:153), lid_rs_pipeline::restart_verdict (lid-rs-pipeline/src/lib.rs:488) | lid_rs_pipeline::tests::an_unresolvable_slice_leaves_the_restart_verdict_unanswered (lid-rs-pipeline/src/lib.rs:1100) |
| `lid_rs_pipeline::spec::EveryPhaseCommitOnTheBranchIsReportedWithItsTrailers` | EventDriven | held | lid_rs_pipeline::Status (lid-rs-pipeline/src/lib.rs:153), lid_rs_pipeline::branch_log (lid-rs-pipeline/src/lib.rs:359), lid_rs_pipeline::phase_commits (lid-rs-pipeline/src/lib.rs:377), lid_rs_pipeline::phase_record (lid-rs-pipeline/src/lib.rs:395), lid_rs_pipeline::trailers (lid-rs-pipeline/src/lib.rs:426) | lid_rs_pipeline::tests::every_phase_commit_on_the_branch_is_reported_with_its_trailers (lid-rs-pipeline/src/lib.rs:991) |
| `lid_rs_pipeline::spec::ThePhaseNextIsTheFirstOneTheBranchHasNoCommitFor` | EventDriven | held | lid_rs_pipeline::next_phase (lid-rs-pipeline/src/lib.rs:450) | lid_rs_pipeline::tests::the_phase_next_is_the_first_one_the_branch_has_no_commit_for (lid-rs-pipeline/src/lib.rs:960) |
| `lid_rs_pipeline::spec::TheRenderingIsBuiltFromTheReportAndNeverFromASecondReading` | EventDriven | held | lid_rs_pipeline::rendered_state (lid-rs-pipeline/src/lib.rs:664), lid_rs_pipeline::rendering (lid-rs-pipeline/src/lib.rs:643) | lid_rs_pipeline::tests::the_rendering_is_built_from_the_report_and_never_from_a_second_reading (lid-rs-pipeline/src/lib.rs:1181) |
| `lid_rs_pipeline::spec::TheRenderingNamesEveryFindingTheReportHolds` | EventDriven | held | lid_rs_pipeline::rendered_findings (lid-rs-pipeline/src/lib.rs:689), lid_rs_pipeline::rendering (lid-rs-pipeline/src/lib.rs:643) | lid_rs_pipeline::tests::the_rendering_names_every_finding_the_report_holds (lid-rs-pipeline/src/lib.rs:1193) |
| `lid_rs_pipeline::spec::TheReportCarriesTheStateAndTheFindingsTheReadingRaised` | EventDriven | held | lid_rs_pipeline::Report (lid-rs-pipeline/src/lib.rs:192), lid_rs_pipeline::status (lid-rs-pipeline/src/lib.rs:297) | lid_rs_pipeline::tests::the_report_carries_the_state_and_the_findings_the_reading_raised (lid-rs-pipeline/src/lib.rs:1129) |
| `lid_rs_pipeline::spec::TheReportIsWrittenToStatusJsonWhateverItFound` | EventDriven | held | lid_rs_pipeline::write_report (lid-rs-pipeline/src/lib.rs:626) | lid_rs_pipeline::tests::the_report_is_written_to_status_json_whatever_it_found (lid-rs-pipeline/src/lib.rs:1158) |
| `lid_rs_pipeline::spec::TheStateIsTheNewestPhaseCommitTheBranchMade` | EventDriven | held | lid_rs_pipeline::newest_phase (lid-rs-pipeline/src/lib.rs:438), lid_rs_pipeline::phase_commits (lid-rs-pipeline/src/lib.rs:377) | lid_rs_pipeline::tests::the_state_is_the_newest_phase_commit_the_branch_made (lid-rs-pipeline/src/lib.rs:907) |
