//! Claims for the `conformance` slice — `cargo lid-rs conform` runs check 20
//! (S2) over the workspace (`cargo-lid-rs/src/conformance/lld.md`).
//!
//! The slice reads each library member's registry dump, keeps the claims and
//! implementation edges its own crate owns, and checks each claim in two halves
//! that share one total and one `conformance.level`: S2-op asks whether the
//! claim's actor cites it, and S2-noun whether the claim's subject is among
//! that actor's parameter or receiver types, or among its implementers' where
//! the claim names no actor. The claims below are the
//! configuration, the dump's two line kinds, the crate scope, the join and its
//! report, what a subject names, the actor's resolved form, S2-op's verdict and
//! its wording, S2-noun's verdict and its wording, the order the two halves
//! report in, and the exit status.
//!
//! **One claim, one deciding leaf.** Each claim is stated of the leaf or the
//! flow dispatcher that decides it, never restated on a function composing
//! already-claimed leaves. `config_of`, `dump`, `outcome_of` and `report` carry
//! no claim here: each is a pure composition or, for `dump`, the one subprocess
//! call, and has no fact of its own a unit validator could observe. A
//! composition that does hold a fact of its own states it as its own claim: the
//! order `resolved_actor` applies its two steps in, the one outcome
//! `s2_op_matched` answers an edge for, and the order `s2_lines_for` puts the
//! two halves' lines in.
//!
//! **The join classifies; the outcome reports.** `join_for` answers how many
//! signatures an edge matches on its file and function name — one claim for
//! each of zero, one and several matches, and no further; that a zero or
//! multiple match is reported rather than checked is `join_outcome`'s claim,
//! and the exact wording of each report line is its own leaf's.
//!
//! **S2-op matches the actor by its exact path, among the claim's own citing
//! edges.** An edge counts for a claim only when it cites that claim
//! (`cites_claim`). The actor is rooted at the claim's own crate and stripped
//! of a method's capitalised owner segment (`resolved_actor`), then compared
//! whole with each citing edge's `item`, in whichever crate that edge lies. A
//! match is what S2-noun reads next. No match is a finding where one of the
//! claim's citing edges lies in its own crate, and an unjoinable line where
//! none does — a derive or a macro re-exported from its companion crate, whose
//! citing edges' items lie in that crate. A claim with no actor has no S2-op
//! line.
//!
//! **S2-noun reads the subject against the actor's own signature.** A subject
//! names a noun — the enum before it, where it names a variant — and a
//! signature satisfies it when one of its parameter types holds that noun as a
//! whole identifier token, or when its first parameter is `Self` and its owner
//! names that noun. Where S2-op matched an edge, that edge's signature alone is
//! read, and an unjoinable one reports its own line and no finding. Where the
//! claim names no actor, any uniquely joined implementer among its own citing
//! edges satisfies it, and the unjoinable lines it reports are those of its own
//! citing edges, no more and no fewer. Where an actor matched no edge, S2-noun
//! reports nothing, S2-op's line having already said what there is to say. A
//! claim with no subject has no S2-noun line.
//!
//! **What has no claim here.** S1 (check 19) is `lld/conformance--s1`'s own
//! change, and so are its claims. That `conform_status` takes no unjoinable
//! count is a fact about its signature, not a behaviour. The `conform`
//! subcommand's dispatch arm is uncited routing under the crate-root slice's
//! own `UnknownSubcommandsFailWithUsage`.
//!
//! These claims are written in the controlled language; none is marked free,
//! and the derive checks that language on each one as the crate compiles.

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
/// line `LID-DUMP\tCLAIM\t<name>\t<verb>\t<trigger>\t<actor>\t<subject>`
/// followed by any number of tab-separated template fields, the claims it
/// answers shall carry one [`ClaimRow`](crate::conformance::ClaimRow) whose
/// `name`, `actor` and `subject` are those three fields as written.
#[derive(Spec)]
pub struct AClaimLineParsesItsNameActorAndSubject;

/// The name [`AClaimLineParsesItsNameActorAndSubject`] carried while a claim
/// line was read for its name and its trigger alone. The alias registers no
/// claim, so the graph sees only the claim it points at; every citation of this
/// name warns with its replacement, and those citations are the later phases'
/// work list.
#[deprecated = "replaced by AClaimLineParsesItsNameActorAndSubject"]
pub type AClaimLineParsesItsNameAndTrigger = AClaimLineParsesItsNameActorAndSubject;

/// When [`claim_row_in`](fn@crate::conformance::claim_row_in) is given a line
/// whose fields after `CLAIM` number fewer than five, the answer it gives shall
/// be `None`.
#[derive(Spec)]
pub struct AClaimLineTooShortToCarryActorAndSubjectIsIgnored;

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

// ---- What a subject names -----------------------------------------------------

/// When [`contains_noun`](fn@crate::conformance::contains_noun) is given type
/// tokens and a noun, the answer it gives shall be `true` exactly when the
/// noun equals one of the tokens' maximal runs of alphanumeric characters and
/// underscores.
#[derive(Spec)]
pub struct AWholeTokenMatchIsRequiredNotASubstring;

/// When [`subject_satisfied_by`](fn@crate::conformance::subject_satisfied_by)
/// is given a signature and a noun, the answer it gives shall be `true` when
/// one of the signature's parameter types holds that noun as a whole identifier
/// token.
#[derive(Spec)]
pub struct ASubjectInAParameterSatisfies;

/// The name [`ASubjectInAParameterSatisfies`] carried while the noun sought in
/// a signature's parameter types was read from the claim's trigger. The alias
/// registers no claim, so the graph sees only the claim it points at; every
/// citation of this name warns with its replacement, and those citations are
/// the later phases' work list.
#[deprecated = "replaced by ASubjectInAParameterSatisfies"]
pub type NounInAParameterSatisfies = ASubjectInAParameterSatisfies;

/// When [`parameters_carry_noun`](fn@crate::conformance::parameters_carry_noun)
/// is given a signature none of whose parameter types holds the noun, the
/// answer it gives shall be `false`.
#[derive(Spec)]
pub struct ASubjectAbsentFromEveryParameterAnswersFalse;

/// When [`owner_satisfies`](fn@crate::conformance::owner_satisfies) is given a
/// signature whose own first parameter is written `Self` and whose own owner,
/// normalised, names the noun, the answer it gives shall be `true`.
#[derive(Spec)]
pub struct SelfReceiverWithMatchingOwnerSatisfies;

/// When [`receiver_is_self`](fn@crate::conformance::receiver_is_self) is given
/// a signature whose first parameter is not written `Self` but whose second
/// parameter is, the answer it gives shall be `false`.
#[derive(Spec)]
pub struct SelfAtALaterPositionDoesNotSatisfy;

/// When [`normalized_owner`](fn@crate::conformance::normalized_owner) is given
/// an owner, the name it answers shall be that owner with whitespace removed,
/// cut before its first `<`, and reduced to its last segment.
#[derive(Spec)]
pub struct AnOwnersWhitespaceAndGenericsAreStrippedBeforeComparing;

/// When [`subject_noun`](fn@crate::conformance::subject_noun) is given a
/// subject whose last two segments are both capitalised, the noun it answers
/// shall be the segment before the last.
#[derive(Spec)]
pub struct AVariantShapedSubjectNamesItsOwningEnum;

/// When [`subject_noun`](fn@crate::conformance::subject_noun) is given a
/// subject whose last two segments are not both capitalised, the noun it
/// answers shall be the subject's own last segment.
#[derive(Spec)]
pub struct ANonVariantSubjectNamesItsOwnLastSegment;

// ---- The actor, in the form an edge's item takes ------------------------------

/// When [`crate_rooted_actor`](fn@crate::conformance::crate_rooted_actor) is
/// given an actor beginning `crate::`, the path it answers shall be that actor
/// with `crate` replaced by the given prefix.
#[derive(Spec)]
pub struct ALeadingCrateBecomesTheClaimsOwnCrate;

/// When [`crate_rooted_actor`](fn@crate::conformance::crate_rooted_actor) is
/// given an actor not beginning `crate::`, the path it answers shall equal that
/// actor, unchanged.
#[derive(Spec)]
pub struct ANonCrateRootedActorIsUnchanged;

/// When [`without_method_owner`](fn@crate::conformance::without_method_owner)
/// is given a path whose second-to-last segment begins with an upper-case
/// letter, the path it answers shall be that path with that segment removed.
#[derive(Spec)]
pub struct AMethodActorsCapitalisedOwnerSegmentIsDropped;

/// When [`without_method_owner`](fn@crate::conformance::without_method_owner)
/// is given a path whose second-to-last segment does not begin with an
/// upper-case letter, the path it answers shall equal that path, unchanged.
#[derive(Spec)]
pub struct ALowerCaseSecondToLastSegmentIsUnchanged;

/// When [`resolved_actor`](fn@crate::conformance::resolved_actor) is given an
/// actor and a prefix, the path it answers shall be
/// [`crate_rooted_actor`](fn@crate::conformance::crate_rooted_actor)'s own
/// answer for
/// [`without_method_owner`](fn@crate::conformance::without_method_owner)'s own
/// answer for that same actor, and that same prefix.
#[derive(Spec)]
pub struct TheResolvedActorIsMethodOwnerStrippedThenCrateRooted;

// ---- S2-op: the actor among the claim's own citing edges ----------------------

/// When [`actor_join`](fn@crate::conformance::actor_join) is given a found edge
/// (`Some`), the outcome it answers shall be
/// [`ActorJoin::Matched`](crate::conformance::ActorJoin::Matched) carrying that
/// edge.
#[derive(Spec)]
pub struct AFoundEdgeIsMatched;

/// The name of a retired claim: that a signature whose own function name
/// equalled the noun a claim's trigger named satisfied S2. S2-op's exact-path
/// match of the actor took that check's place, and [`AFoundEdgeIsMatched`]
/// inherits its citation slot, not its fact. The alias registers no claim, so
/// the graph sees only the claim it points at; every citation of this name
/// warns with its replacement, and those citations are the later phases' work
/// list.
#[deprecated = "replaced by AFoundEdgeIsMatched"]
pub type OwnFunctionNameEqualToNounSatisfies = AFoundEdgeIsMatched;

/// When [`actor_join`](fn@crate::conformance::actor_join) is given no found
/// edge and an empty in-crate set, the outcome it answers shall be
/// [`ActorJoin::NoInCrateEdge`](crate::conformance::ActorJoin::NoInCrateEdge).
#[derive(Spec)]
pub struct NoInCrateEdgeIsUnjoinableForS2Op;

/// When [`actor_join`](fn@crate::conformance::actor_join) is given no found
/// edge and a non-empty in-crate set, the outcome it answers shall be
/// [`ActorJoin::Unmatched`](crate::conformance::ActorJoin::Unmatched).
#[derive(Spec)]
pub struct AnUnmatchedInCrateEdgeFailsS2Op;

/// When [`s2_op_join`](fn@crate::conformance::s2_op_join) is given a claim
/// whose `actor` is empty, the outcome it answers shall be `None`.
#[derive(Spec)]
pub struct AnEmptyActorHasNoS2OpLine;

/// When [`s2_op_join`](fn@crate::conformance::s2_op_join) is given edges among
/// which one citing a *different* claim has an item equal to the resolved
/// actor, the outcome it answers shall not be
/// [`ActorJoin::Matched`](crate::conformance::ActorJoin::Matched) through that
/// edge.
#[derive(Spec)]
pub struct AnEdgeCitingAnotherClaimNeverMatchesForThisClaim;

/// When [`s2_op_join`](fn@crate::conformance::s2_op_join) searches its claim's
/// own citing edges for a match, the value it compares each edge's `item`
/// against shall be [`resolved_actor`](fn@crate::conformance::resolved_actor)'s
/// own answer for the claim's `actor`, never the actor as written.
#[derive(Spec)]
pub struct S2OpComparesTheActorInItsResolvedForm;

/// When [`s2_op_join`](fn@crate::conformance::s2_op_join) is given a citing
/// edge whose item equals the resolved actor but which is not owned by the
/// claim's own crate, the outcome it answers shall be
/// [`ActorJoin::Matched`](crate::conformance::ActorJoin::Matched) carrying that
/// edge.
#[derive(Spec)]
pub struct AMatchInAnotherCrateStillMatches;

/// When [`s2_op_join`](fn@crate::conformance::s2_op_join) finds no matching
/// edge, the outcome it answers shall be
/// [`ActorJoin::NoInCrateEdge`](crate::conformance::ActorJoin::NoInCrateEdge)
/// when none of the claim's own citing edges is owned by its crate, and
/// [`ActorJoin::Unmatched`](crate::conformance::ActorJoin::Unmatched)
/// otherwise.
#[derive(Spec)]
pub struct TheInCrateTestOnlySplitsUnjoinableFromFinding;

/// When [`s2_op_matched`](fn@crate::conformance::s2_op_matched) is given an
/// actor outcome, the edge it answers shall be `Some` carrying that edge
/// exactly for [`ActorJoin::Matched`](crate::conformance::ActorJoin::Matched),
/// and `None` for every other outcome, including no outcome at all.
#[derive(Spec)]
pub struct OnlyAMatchedActorJoinAnswersItsEdge;

/// When [`s2_op_finding`](fn@crate::conformance::s2_op_finding) is given an
/// actor outcome, the line it answers shall be `Some` only for
/// [`ActorJoin::Unmatched`](crate::conformance::ActorJoin::Unmatched).
#[derive(Spec)]
pub struct OnlyAnUnmatchedActorBecomesAnS2OpFinding;

/// When [`s2_op_unjoinable`](fn@crate::conformance::s2_op_unjoinable) is given
/// an actor outcome, the line it answers shall be `Some` only for
/// [`ActorJoin::NoInCrateEdge`](crate::conformance::ActorJoin::NoInCrateEdge).
#[derive(Spec)]
pub struct NoInCrateEdgeBecomesAnS2OpUnjoinableLine;

/// When [`s2_op_finding_text`](fn@crate::conformance::s2_op_finding_text) is
/// given a claim, the line it answers shall be
/// `<name>: S2-op: the actor <actor> does not cite the claim`, each named field
/// the claim's own as written.
#[derive(Spec)]
pub struct AnS2OpFindingNamesTheClaimAndActorVerbatim;

/// When [`s2_op_unjoinable_text`](fn@crate::conformance::s2_op_unjoinable_text)
/// is given a claim, the line it answers shall be
/// `<name>: S2-op: the actor <actor> cannot be joined against any in-crate implementer`,
/// each named field the claim's own as written.
#[derive(Spec)]
pub struct AnS2OpUnjoinableLineNamesTheClaimAndActorVerbatim;

// ---- S2-noun: the subject against the actor's own signature -------------------

/// When [`s2_noun_lines`](fn@crate::conformance::s2_noun_lines) is given a
/// claim whose `subject` is empty, the pair it answers shall carry neither a
/// finding nor an unjoinable line.
#[derive(Spec)]
pub struct AnEmptySubjectHasNoS2NounLine;

/// The name [`AnEmptySubjectHasNoS2NounLine`] carried while S2 was one search
/// read from the claim's trigger, and an empty trigger was what skipped it. The
/// alias registers no claim, so the graph sees only the claim it points at;
/// every citation of this name warns with its replacement, and those citations
/// are the later phases' work list.
#[deprecated = "replaced by AnEmptySubjectHasNoS2NounLine"]
pub type EmptyTriggerHasNoS2Finding = AnEmptySubjectHasNoS2NounLine;

/// When [`s2_noun_lines`](fn@crate::conformance::s2_noun_lines) is given a
/// claim whose actor outcome is absent, the pair it answers shall be
/// [`s2_noun_fallback`](fn@crate::conformance::s2_noun_fallback)'s own answer.
#[derive(Spec)]
pub struct S2NounFallsBackWhenNoActor;

/// When [`s2_noun_lines`](fn@crate::conformance::s2_noun_lines) is given a
/// claim whose actor outcome is
/// [`ActorJoin::Matched`](crate::conformance::ActorJoin::Matched), the pair it
/// answers shall be
/// [`s2_noun_via_actor`](fn@crate::conformance::s2_noun_via_actor)'s own answer
/// for that edge.
#[derive(Spec)]
pub struct S2NounReadsTheMatchedEdgesSignatureWhenTheActorMatched;

/// When [`s2_noun_lines`](fn@crate::conformance::s2_noun_lines) is given a
/// claim whose actor outcome is
/// [`ActorJoin::Unmatched`](crate::conformance::ActorJoin::Unmatched) or
/// [`ActorJoin::NoInCrateEdge`](crate::conformance::ActorJoin::NoInCrateEdge),
/// the pair it answers shall carry neither a finding nor an unjoinable line.
#[derive(Spec)]
pub struct S2NounSkipsWhereS2OpMatchedNoEdge;

/// When [`s2_noun_via_actor`](fn@crate::conformance::s2_noun_via_actor) is
/// given an edge whose join outcome is unjoinable, the pair it answers shall
/// carry that outcome's own line and no finding.
#[derive(Spec)]
pub struct AnUnjoinableActorEdgeReportsOnlyTheUnjoinableLine;

/// When [`s2_noun_fallback`](fn@crate::conformance::s2_noun_fallback) is given
/// a claim whose `subject` is not empty and an edge that
/// [`cites_claim`](fn@crate::conformance::cites_claim) accepts for that claim
/// and that joins exactly one signature
/// [`subject_satisfied_by`](fn@crate::conformance::subject_satisfied_by)
/// accepts for the noun [`subject_noun`](fn@crate::conformance::subject_noun)
/// answers for that `subject`, the finding it answers shall be `None`.
#[derive(Spec)]
pub struct AnySatisfyingFallbackImplementerIsNoFinding;

/// The name [`AnySatisfyingFallbackImplementerIsNoFinding`] carried while every
/// claim's S2 search ran over all of its citing edges for the noun its trigger
/// named. The alias registers no claim, so the graph sees only the claim it
/// points at; every citation of this name warns with its replacement, and
/// those citations are the later phases' work list.
#[deprecated = "replaced by AnySatisfyingFallbackImplementerIsNoFinding"]
pub type AnySatisfyingImplementerIsNoFinding = AnySatisfyingFallbackImplementerIsNoFinding;

/// When [`s2_noun_fallback`](fn@crate::conformance::s2_noun_fallback) is given
/// a claim whose `subject` is not empty and no edge that
/// [`cites_claim`](fn@crate::conformance::cites_claim) accepts for that claim
/// and that joins exactly one signature
/// [`subject_satisfied_by`](fn@crate::conformance::subject_satisfied_by)
/// accepts for the noun [`subject_noun`](fn@crate::conformance::subject_noun)
/// answers for that `subject`, the finding it answers shall be
/// [`s2_noun_finding_text`](fn@crate::conformance::s2_noun_finding_text)'s line
/// for that claim, given no actor.
#[derive(Spec)]
pub struct NoSatisfyingFallbackImplementerIsOneFindingForTheClaim;

/// The name [`NoSatisfyingFallbackImplementerIsOneFindingForTheClaim`] carried
/// while every claim's S2 search ran over all of its citing edges for the noun
/// its trigger named. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its replacement,
/// and those citations are the later phases' work list.
#[deprecated = "replaced by NoSatisfyingFallbackImplementerIsOneFindingForTheClaim"]
pub type NoSatisfyingImplementerIsOneFindingForTheClaim =
    NoSatisfyingFallbackImplementerIsOneFindingForTheClaim;

/// When [`s2_noun_fallback`](fn@crate::conformance::s2_noun_fallback) is given
/// a claim whose `subject` is not empty, the unjoinable lines it answers shall
/// be exactly the lines
/// [`unjoinable_line_of`](fn@crate::conformance::unjoinable_line_of) answers
/// for the edges [`cites_claim`](fn@crate::conformance::cites_claim) accepts
/// for that claim, one per such edge that joins no single signature.
#[derive(Spec)]
pub struct TheFallbacksReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges;

/// The name
/// [`TheFallbacksReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges`]
/// carried while every claim's S2 search ran over all of its citing edges for
/// the noun its trigger named. The alias registers no claim, so the graph sees
/// only the claim it points at; every citation of this name warns with its
/// replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by TheFallbacksReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges"]
pub type TheReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges =
    TheFallbacksReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges;

/// When [`s2_noun_finding_line`](fn@crate::conformance::s2_noun_finding_line)
/// is given whether the joined signature satisfies the subject, the line it
/// answers shall be `Some` only when it does not.
#[derive(Spec)]
pub struct OnlyAnUnsatisfiedSubjectBecomesAnS2NounFinding;

/// When [`s2_noun_finding_text`](fn@crate::conformance::s2_noun_finding_text)
/// is given a claim and, where it has one, its actor, the line it answers shall
/// be
/// `<name>: S2-noun: the subject <subject> is in none of <actor>'s parameter or receiver types`
/// where it is given an actor and
/// `<name>: S2-noun: the subject <subject> is in none of its implementers' parameter or receiver types`
/// where it is not, each named field the claim's own as written.
#[derive(Spec)]
pub struct AnS2NounFindingNamesTheClaimAndSubjectVerbatim;

/// The name [`AnS2NounFindingNamesTheClaimAndSubjectVerbatim`] carried while an
/// S2 finding named the claim's trigger, before S2 split into S2-op and
/// S2-noun. The alias registers no claim, so the graph sees only the claim it
/// points at; every citation of this name warns with its replacement, and
/// those citations are the later phases' work list.
#[deprecated = "replaced by AnS2NounFindingNamesTheClaimAndSubjectVerbatim"]
pub type AnS2FindingNamesTheClaimAndItsTriggerVerbatim =
    AnS2NounFindingNamesTheClaimAndSubjectVerbatim;

// ---- S2-op, then S2-noun, per claim -------------------------------------------

/// When [`s2_lines_for`](fn@crate::conformance::s2_lines_for) is given a claim,
/// the findings it answers shall be exactly S2-op's own finding, if any,
/// together with S2-noun's own finding, if any.
#[derive(Spec)]
pub struct S2LinesForCarriesEachHalfsFinding;

/// When [`s2_lines_for`](fn@crate::conformance::s2_lines_for) is given a claim,
/// the unjoinable lines it answers shall be exactly S2-op's own unjoinable
/// line, if any, together with S2-noun's own unjoinable lines.
#[derive(Spec)]
pub struct S2LinesForCarriesEachHalfsUnjoinableLines;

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
