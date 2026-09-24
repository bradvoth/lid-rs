//! Claims for the `conformance` slice — `cargo lid-rs conform` runs check 20
//! (S2) over the workspace (`cargo-lid-rs/src/conformance/lld.md`).
//!
//! The slice reads each library member's registry dump, keeps the claims and
//! implementation edges its own crate owns, joins each edge to the one
//! signature the shape pass read for it, and reports a claim whose trigger no
//! joined implementer carries. The claims below are the configuration, the
//! dump's two line kinds, the crate scope, the join and its report, S2's own
//! verdict and its wording, and the exit status.
//!
//! **One claim, one deciding leaf.** Each claim is stated of the leaf or the
//! flow dispatcher that decides it, never restated on a function composing
//! already-claimed leaves. `config_of`, `dump`, `outcome_of` and `report` carry
//! no claim here: each is a pure composition or, for `dump`, the one subprocess
//! call, and has no fact of its own a unit validator could observe.
//!
//! **The join classifies; the outcome reports.** `join_for` answers how many
//! signatures an edge matches on its file and function name — one claim for
//! each of zero, one and several matches, and no further; that a zero or
//! multiple match is reported rather than checked is `join_outcome`'s claim,
//! and the exact wording of each report line is its own leaf's.
//!
//! **S2 is per claim, over that claim's own citing edges, and a trigger may
//! name a function.** An edge joins for a claim only when it cites that claim
//! (`cites_claim`). A claim is satisfied by any uniquely joined implementer
//! among its own citing edges whose own name equals the trigger's last
//! segment, or whose parameter types hold that noun as a whole identifier
//! token — the LLD's ruling, a divergence from README §4.7's noun-only wording
//! recorded there for tenet 1. The unjoinable lines a claim reports are those
//! of its own citing edges, no more and no fewer.
//!
//! **What has no claim here.** S1 (check 19) is `lld/conformance--s1`'s own
//! change, and so are its claims. That `conform_status` takes no unjoinable
//! count is a fact about its signature, not a behaviour. The `conform`
//! subcommand's dispatch arm is uncited routing under the crate-root slice's
//! own `UnknownSubcommandsFailWithUsage`.
//!
//! These claims are written in the controlled language; none is marked free.
//! Until the module's `pub mod spec;` lands at Phase 3 this file is not
//! compiled, so the derive has not yet checked that language — it is held by
//! hand.

use lid_rs::Spec;

// ---- The subcommand takes no argument -----------------------------------------

/// When [`run`](fn@crate::conformance::run) is given an argument list that is
/// not empty, it shall refuse, naming the first argument of that list.
#[derive(Spec)]
pub struct AnyArgumentIsRejectedByName;

// ---- Configuration: the `conformance` node ------------------------------------

/// When [`table_of`](fn@crate::conformance::table_of) is given no node, the
/// table it answers shall be empty.
#[derive(Spec)]
pub struct AnAbsentConformanceNodeIsAnEmptyTable;

/// When [`table_of`](fn@crate::conformance::table_of) is given a node that
/// is a JSON object, the table it answers shall be that object's own
/// entries, unchanged.
#[derive(Spec)]
pub struct APresentConformanceObjectIsCarriedUnchanged;

/// When [`table_of`](fn@crate::conformance::table_of) is given a node that is
/// not a JSON object, it shall refuse, naming `conformance`.
#[derive(Spec)]
pub struct AConformanceNodeThatIsNotATableIsRefusedNamingIt;

// ---- Configuration: `level` ---------------------------------------------------

/// When [`level_of`](fn@crate::conformance::level_of) is given no value, the
/// level it answers shall be [`Level::Warn`](crate::conformance::Level::Warn).
#[derive(Spec)]
pub struct AnAbsentLevelIsWarn;

/// When [`level_spelled`](fn@crate::conformance::level_spelled) is given
/// the string `"warn"`, the level it answers shall be
/// [`Level::Warn`](crate::conformance::Level::Warn).
#[derive(Spec)]
pub struct TheStringWarnIsReadAsWarn;

/// When [`level_spelled`](fn@crate::conformance::level_spelled) is given
/// the string `"deny"`, the level it answers shall be
/// [`Level::Deny`](crate::conformance::Level::Deny).
#[derive(Spec)]
pub struct TheStringDenyIsReadAsDeny;

/// When [`level_spelled`](fn@crate::conformance::level_spelled) is given a
/// value that is neither the string `"warn"` nor the string `"deny"`, it
/// shall refuse, naming the value as written.
#[derive(Spec)]
pub struct AnyOtherLevelIsRefusedNamingIt;

// ---- The dump: its two line kinds ---------------------------------------------

/// When [`parse_dump_lines`](fn@crate::conformance::parse_dump_lines) reads a
/// line `LID-DUMP\tIMPL\t<spec>\t<item>\t<file>`, the edges it answers shall
/// carry one [`ImplEdge`](crate::conformance::ImplEdge) whose `spec`, `item`
/// and `file` are those three fields as written.
#[derive(Spec)]
pub struct AnImplLineParsesItsThreeFields;

/// When [`parse_dump_lines`](fn@crate::conformance::parse_dump_lines) reads a
/// line `LID-DUMP\tCLAIM\t<name>\t<verb>\t<trigger>` followed by any number of
/// tab-separated template fields, the claims it answers shall carry one
/// [`ClaimRow`](crate::conformance::ClaimRow) whose `name` and `trigger` are
/// those two fields as written.
#[derive(Spec)]
pub struct AClaimLineParsesItsNameAndTrigger;

/// When [`parse_dump_lines`](fn@crate::conformance::parse_dump_lines) reads a
/// line that is neither an `IMPL` line nor a `CLAIM` line of the dump, the
/// edges and claims it answers shall carry nothing for that line.
#[derive(Spec)]
pub struct ALineOfNeitherKindIsIgnored;

// ---- Crate scope --------------------------------------------------------------

/// When [`owned_by_crate`](fn@crate::conformance::owned_by_crate) is given a
/// name and a prefix, the answer it gives shall be `true` exactly when the
/// name begins with that prefix followed immediately by `::`.
#[derive(Spec)]
pub struct ANameIsOwnedByACrateOnlyPastItsOwnDoubleColon;

/// When [`crate_module_prefix`](fn@crate::conformance::crate_module_prefix)
/// is given a package name, the prefix it answers shall be that name with
/// every `-` replaced by `_`.
#[derive(Spec)]
pub struct PackageHyphensBecomeUnderscores;

/// When [`last_segment`](fn@crate::conformance::last_segment) is given a path,
/// the text it answers shall be the part of that path after its final `::`, the
/// whole path where it holds no `::`.
#[derive(Spec)]
pub struct TheLastSegmentOfAPathIsAfterItsFinalDoubleColon;

/// When [`rebased`](fn@crate::conformance::rebased) is given a file that
/// lies under the root, the text it answers shall be that file's path
/// relative to the root.
#[derive(Spec)]
pub struct ASignaturesFileIsRebasedAgainstTheWorkspaceRoot;

// ---- The join -----------------------------------------------------------------

/// When [`join_for`](fn@crate::conformance::join_for) is given an edge that
/// exactly one signature matches, a signature matching when its file rebased
/// against the root equals the edge's `file` and its `function` equals the
/// last segment of the edge's `item`, the join it answers shall be
/// [`Join::One`](crate::conformance::Join::One) carrying that signature.
#[derive(Spec)]
pub struct AUniqueSignatureMatchJoinsTheEdge;

/// When [`join_for`](fn@crate::conformance::join_for) is given an edge that no
/// signature matches, a signature matching when its file rebased against the
/// root equals the edge's `file` and its `function` equals the last segment of
/// the edge's `item`, the join it answers shall be
/// [`Join::Zero`](crate::conformance::Join::Zero).
#[derive(Spec)]
pub struct ZeroMatchesAnswerJoinZero;

/// When [`join_for`](fn@crate::conformance::join_for) is given an edge that
/// more than one signature matches, a signature matching when its file
/// rebased against the root equals the edge's `file` and its `function`
/// equals the last segment of the edge's `item`, the join it answers shall be
/// [`Join::Many`](crate::conformance::Join::Many) carrying the number of
/// signatures that match.
#[derive(Spec)]
pub struct SeveralMatchesAnswerJoinManyCarryingTheCount;

/// When [`join_outcome`](fn@crate::conformance::join_outcome) is given a
/// join other than [`Join::One`](crate::conformance::Join::One), the outcome
/// it answers shall be
/// [`JoinOutcome::Unjoinable`](crate::conformance::JoinOutcome::Unjoinable).
#[derive(Spec)]
pub struct AZeroOrMultipleJoinIsReportedNotChecked;

/// When [`unjoinable_zero`](fn@crate::conformance::unjoinable_zero) is
/// given a claim and an edge, the outcome it answers shall carry the line
/// `<name>: <item> matches no signature`, `<name>` being the claim's `name`
/// and `<item>` the edge's `item`, each as written.
#[derive(Spec)]
pub struct AZeroMatchNamesTheClaimAndEdgeVerbatim;

/// When [`unjoinable_many`](fn@crate::conformance::unjoinable_many) is given a
/// claim, an edge and a count, the outcome it answers shall carry the line
/// `<name>: <item> matches <count> signatures, ambiguous`, `<name>` being the
/// claim's `name`, `<item>` the edge's `item` and `<count>` the count, each as
/// written.
#[derive(Spec)]
pub struct AMultipleMatchNamesTheClaimEdgeAndCountVerbatim;

/// When [`unjoinable_line_of`](fn@crate::conformance::unjoinable_line_of) is
/// given an outcome, the line it answers shall be the one a
/// [`JoinOutcome::Unjoinable`](crate::conformance::JoinOutcome::Unjoinable)
/// carries, none for a
/// [`JoinOutcome::Signature`](crate::conformance::JoinOutcome::Signature).
#[derive(Spec)]
pub struct OnlyAnUnjoinableOutcomeBecomesAReportLine;

// ---- Edges are scoped to the claim they cite ----------------------------------

/// When [`cites_claim`](fn@crate::conformance::cites_claim) is given an edge
/// and a claim, the answer it gives shall be `true` exactly when the edge's
/// `spec` equals the claim's `name`.
#[derive(Spec)]
pub struct AnEdgeJoinsForAClaimOnlyWhenItCitesThatClaim;

// ---- What a trigger names -----------------------------------------------------

/// When [`contains_noun`](fn@crate::conformance::contains_noun) is given type
/// tokens and a noun, the answer it gives shall be `true` exactly when the
/// noun equals one of the tokens' maximal runs of alphanumeric characters and
/// underscores.
#[derive(Spec)]
pub struct AWholeTokenMatchIsRequiredNotASubstring;

/// When [`trigger_satisfied_by`](fn@crate::conformance::trigger_satisfied_by)
/// is given a signature none of whose parameter types holds the noun as a
/// whole identifier token, the answer it gives shall be `true` exactly when
/// the signature's `function` equals the noun.
#[derive(Spec)]
pub struct OwnFunctionNameEqualToNounSatisfies;

/// When [`trigger_satisfied_by`](fn@crate::conformance::trigger_satisfied_by)
/// is given a signature whose `function` differs from the noun, the answer it
/// gives shall be `true` exactly when one of the signature's parameter types
/// holds the noun as a whole identifier token.
#[derive(Spec)]
pub struct NounInAParameterSatisfies;

// ---- S2: at most one finding per claim ----------------------------------------

/// When [`s2_finding_for`](fn@crate::conformance::s2_finding_for) is given a
/// claim whose `trigger` is empty, the pair it answers shall carry neither a
/// finding nor an unjoinable line.
#[derive(Spec)]
pub struct EmptyTriggerHasNoS2Finding;

/// When [`s2_finding_for`](fn@crate::conformance::s2_finding_for) is given a
/// claim whose `trigger` is not empty and an edge that
/// [`cites_claim`](fn@crate::conformance::cites_claim) accepts for that claim
/// and that joins exactly one signature
/// [`trigger_satisfied_by`](fn@crate::conformance::trigger_satisfied_by)
/// accepts for the [`last_segment`](fn@crate::conformance::last_segment) of
/// that `trigger`, the finding it answers shall be `None`.
#[derive(Spec)]
pub struct AnySatisfyingImplementerIsNoFinding;

/// When [`s2_finding_for`](fn@crate::conformance::s2_finding_for) is given a
/// claim whose `trigger` is not empty and no edge that
/// [`cites_claim`](fn@crate::conformance::cites_claim) accepts for that claim
/// and that joins exactly one signature
/// [`trigger_satisfied_by`](fn@crate::conformance::trigger_satisfied_by)
/// accepts for the [`last_segment`](fn@crate::conformance::last_segment) of
/// that `trigger`, the finding it answers shall be
/// [`s2_finding_text`](fn@crate::conformance::s2_finding_text)'s line for that
/// claim.
#[derive(Spec)]
pub struct NoSatisfyingImplementerIsOneFindingForTheClaim;

/// When [`s2_finding_for`](fn@crate::conformance::s2_finding_for) is given a
/// claim whose `trigger` is not empty, the unjoinable lines it answers shall be
/// exactly the lines
/// [`unjoinable_line_of`](fn@crate::conformance::unjoinable_line_of) answers
/// for the edges [`cites_claim`](fn@crate::conformance::cites_claim) accepts
/// for that claim, one per such edge that joins no single signature.
#[derive(Spec)]
pub struct TheReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges;

/// When [`s2_finding_text`](fn@crate::conformance::s2_finding_text) is
/// given a claim, the line it answers shall be `<name>: no implementer
/// carries the trigger <trigger>`, `<name>` and `<trigger>` being the
/// claim's own fields as written.
#[derive(Spec)]
pub struct AnS2FindingNamesTheClaimAndItsTriggerVerbatim;

// ---- The exit status ----------------------------------------------------------

/// When [`conform_status`](fn@crate::conformance::conform_status) is given
/// [`Level::Warn`](crate::conformance::Level::Warn), the answer it gives shall
/// be `Ok(())` whatever S2 total it is given.
#[derive(Spec)]
pub struct FindingsAtWarnNeverFailTheRun;

/// When [`conform_status`](fn@crate::conformance::conform_status) is given
/// [`Level::Deny`](crate::conformance::Level::Deny) and an S2 total of zero,
/// the answer it gives shall be `Ok(())`.
#[derive(Spec)]
pub struct FindingsAtDenyWithZeroTotalAnswerOk;

/// When [`conform_status`](fn@crate::conformance::conform_status) is given
/// [`Level::Deny`](crate::conformance::Level::Deny) and an S2 total above zero,
/// it shall refuse, naming that total.
#[derive(Spec)]
pub struct FindingsAtDenyFailNamingTheTotal;
