//! Claims for the `conformance` slice — `cargo lid-rs conform` runs checks 19
//! (S1) and 20 (S2) over the workspace (`cargo-lid-rs/src/conformance/lld.md`).
//!
//! The slice reads each library member's registry dump, keeps the claims and
//! implementation edges its own crate owns, and checks each claim twice. S1
//! asks whether the return type of every implementer citing the claim matches
//! one of its verb's templates. S2 asks in two halves: S2-op whether the
//! claim's actor cites it, and S2-noun whether the claim's subject is among
//! that actor's parameter or receiver types, or among its implementers' where
//! the claim names no actor. S1 and S2 share one `conformance.level`, and at
//! `deny` the run fails on their combined total. The claims below are the
//! configuration, the dump's two line kinds, the crate scope, the join and its
//! report, what a subject names, the actor's resolved form, S2-op's verdict and
//! its wording, S2-noun's verdict and its wording, what each half of S2
//! contributes to a claim's lines, whether S1 applies to a claim at all, how a
//! template is bound, the return type an implementer is read as, the
//! structural match and its verdict, S1's lines and their wording, how one
//! claim's S1 and S2 lines combine, the exit status, and the committed
//! per-slice count document.
//!
//! **One claim, one deciding leaf.** Each claim is stated of the leaf or the
//! flow dispatcher that decides it, never restated on a function composing
//! already-claimed leaves. `config_of`, `dump`, `outcome_of` and `report` carry
//! no claim here: each is a pure composition or, for `dump`, the one subprocess
//! call, and has no fact of its own a unit validator could observe. A
//! composition that does hold a fact of its own states it as its own claim: the
//! order `resolved_actor` applies its two steps in, the one outcome
//! `s2_op_matched` answers an edge for, what `s2_lines_for` carries from each
//! half, and the field `claim_lines` puts each composed list in.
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
//! **S1 checks every citing edge's return type against the verb's
//! templates.** Before any signature is read, a claim that is negated, or whose
//! verb's templates are free — none, or exactly `*` — has no S1 line, and one
//! whose template needs `{object}` or `{owner}` while that field is empty has
//! one nothing-to-bind line and no finding (`s1_applicability`). Otherwise each
//! edge that cites the claim is joined and checked on its own, whatever S2-op
//! matched: an unjoinable edge reports its own line, and a joined signature's
//! return — `()` where none is written, `Self` replaced by its owner — is
//! compared with each template, `{object}` and `{owner}` bound to the field's
//! last segment with any `kind@` mark stripped. The comparison is structural,
//! over `syn::Type`: `_` matches anything, a path compares its last segment's
//! identifier and its generic arguments pairwise, a tuple and a reference
//! compare their parts, and any other shape falls back to derived equality. A
//! signature's verdict is the best of its templates' — a match over an
//! unmatchable template over no match. No match is a finding naming the
//! implementer; an unmatchable verdict is a line of its own, never a finding.
//! A claim's S1 unjoinable lines join S2-noun's without repeating one S2-noun
//! already reports.
//!
//! **What has no claim here.** That `conform_status` takes no unjoinable
//! count, and one total rather than S1's and S2's apart, is a fact about its
//! signature, not a behaviour; the sum is `combined_total`'s claim. The
//! `conform` subcommand's dispatch arm is uncited routing under the crate-root
//! slice's own `UnknownSubcommandsFailWithUsage`.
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
/// line `LID-DUMP\tCLAIM\t<name>\t<verb>\t<actor>\t<subject>\t<object>\t<owner>\t<negated>`
/// followed by any number of tab-separated template fields, the claims it
/// answers shall carry one [`ClaimRow`](crate::conformance::ClaimRow) whose
/// `name`, `actor`, `subject`, `object` and `owner` are five of those seven
/// fixed-position fields, each as written, whose `negated` is whether the
/// negation field reads `true` (`verb` is read but not stored), and whose
/// `templates` is the trailing, variable-width remainder.
#[derive(Spec)]
pub struct AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb;

/// The name [`AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb`]
/// carried while a claim line still read a `trigger` field between its
/// `verb` and its `actor`, eight fixed-position fields wide before its
/// templates. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its
/// replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb"]
pub type AClaimLineParsesItsNameRolesObjectOwnerAndNegation =
    AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb;

/// The name [`AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb`]
/// carried while a claim line was read for its name and its trigger alone.
/// The alias registers no claim, so the graph sees only the claim it points
/// at; every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb"]
pub type AClaimLineParsesItsNameAndTrigger =
    AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb;

/// The name [`AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb`]
/// carried while a claim line was read for its name, its actor and its
/// subject alone. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its
/// replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb"]
pub type AClaimLineParsesItsNameActorAndSubject =
    AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb;

/// When [`claim_row_in`](fn@crate::conformance::claim_row_in) is given a
/// line whose fields after `CLAIM` number fewer than seven, the answer it
/// gives shall be `None`.
#[derive(Spec)]
pub struct AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored;

/// The name
/// [`AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored`]
/// carried while a claim line needed eight fields after `CLAIM`, through its
/// negation, with a `trigger` field still counted among them. The alias
/// registers no claim, so the graph sees only the claim it points at; every
/// citation of this name warns with its replacement, and those citations
/// are the later phases' work list.
#[deprecated = "replaced by AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored"]
pub type AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationIsIgnored =
    AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored;

/// The name
/// [`AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored`]
/// carried while a claim line needed only five fields after `CLAIM`,
/// through its subject, with a `trigger` field still counted among them.
/// The alias registers no claim, so the graph sees only the claim it points
/// at; every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored"]
pub type AClaimLineTooShortToCarryActorAndSubjectIsIgnored =
    AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored;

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

// ---- S1: whether a claim is checked at all ------------------------------------

/// When [`s1_applicability`](fn@crate::conformance::s1_applicability) is given
/// a claim marked negated, the gate it answers shall be
/// [`S1Gate::Skip`](crate::conformance::S1Gate::Skip).
#[derive(Spec)]
pub struct ANegatedClaimHasNoS1Line;

/// When [`s1_applicability`](fn@crate::conformance::s1_applicability) is given
/// a claim whose templates [`s1_applies`](fn@crate::conformance::s1_applies)
/// refuses, the gate it answers shall be
/// [`S1Gate::Skip`](crate::conformance::S1Gate::Skip).
#[derive(Spec)]
pub struct AFreeVerbHasNoS1Line;

/// When [`s1_applicability`](fn@crate::conformance::s1_applicability) is given
/// a non-negated claim whose templates are not free and which has a binding
/// gap, the gate it answers shall be
/// [`S1Gate::NothingToBind`](crate::conformance::S1Gate::NothingToBind).
#[derive(Spec)]
pub struct ABindingGapAnswersNothingToBind;

/// When [`s1_applicability`](fn@crate::conformance::s1_applicability) is given
/// a non-negated claim whose templates are not free and which has no binding
/// gap, the gate it answers shall be
/// [`S1Gate::Applies`](crate::conformance::S1Gate::Applies).
#[derive(Spec)]
pub struct ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies;

/// When [`s1_applies`](fn@crate::conformance::s1_applies) is given templates
/// that are neither empty nor exactly `["*"]`, the answer it gives shall be
/// `true`.
#[derive(Spec)]
pub struct ATemplatedVerbsOwnTemplatesMakeS1Applicable;

/// When [`s1_applies`](fn@crate::conformance::s1_applies) is given templates
/// that are empty or exactly `["*"]`, the answer it gives shall be `false`.
#[derive(Spec)]
pub struct AFreeVerbsOwnTemplatesMakeS1Inapplicable;

/// When [`s1_binding_gap`](fn@crate::conformance::s1_binding_gap) is given a
/// claim with a template naming `{object}` while the claim's `object` is empty,
/// or naming `{owner}` while the claim's `owner` is empty, the answer it gives
/// shall be `true`.
#[derive(Spec)]
pub struct ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind;

/// When
/// [`template_needs_absent_field`](fn@crate::conformance::template_needs_absent_field)
/// is given a template naming `{object}` while the claim's `object` is present,
/// or naming `{owner}` while the claim's `owner` is present, or naming neither,
/// the answer it gives shall be `false`.
#[derive(Spec)]
pub struct ATemplateWithItsNeededFieldPresentIsNotABindingGap;

/// When [`s1_binding_gap`](fn@crate::conformance::s1_binding_gap) is given a
/// claim whose templates need `{object}`, `{owner}`, or neither, and whichever
/// of those the claim's own templates need is present, the answer it gives
/// shall be `false`.
#[derive(Spec)]
pub struct ATemplateWithBothFieldsPresentHasNoBindingGap;

// ---- S1: binding a template ---------------------------------------------------

/// When [`bound_field`](fn@crate::conformance::bound_field) is given a field
/// carrying a leading `kind@` mark, the segment it answers shall be
/// [`last_segment`](fn@crate::conformance::last_segment)'s own answer for the
/// field with that mark removed.
#[derive(Spec)]
pub struct AMarkIsStrippedBeforeTakingTheLastSegment;

/// When [`unmarked`](fn@crate::conformance::unmarked) is given a field with no
/// `@`, the field it answers shall equal that field, unchanged.
#[derive(Spec)]
pub struct AFieldWithNoMarkIsUnchangedBeforeTakingItsLastSegment;

/// When [`unmarked`](fn@crate::conformance::unmarked) is given a field carrying
/// a leading `kind@` mark, the field it answers shall be the text after that
/// mark's `@`.
#[derive(Spec)]
pub struct AMarkedFieldAnswersTheTextAfterTheMark;

/// When [`bound_template`](fn@crate::conformance::bound_template) is given a
/// template naming `{object}`, the text it answers shall carry
/// [`bound_field`](fn@crate::conformance::bound_field)'s own answer for the
/// claim's `object` in that placeholder's place.
#[derive(Spec)]
pub struct AnObjectPlaceholderBecomesTheBoundObjectsLastSegment;

/// When [`bound_template`](fn@crate::conformance::bound_template) is given a
/// template naming `{owner}`, the text it answers shall carry
/// [`bound_field`](fn@crate::conformance::bound_field)'s own answer for the
/// claim's `owner` in that placeholder's place.
#[derive(Spec)]
pub struct AnOwnerPlaceholderBecomesTheBoundOwnersLastSegment;

// ---- S1: the return type an implementer is read as ----------------------------

/// When [`template_matches`](fn@crate::conformance::template_matches) is given
/// no written return type, the actual type it compares against the template
/// shall be `()`.
#[derive(Spec)]
pub struct ANoWrittenReturnIsReadAsUnit;

/// When [`template_matches`](fn@crate::conformance::template_matches) is
/// given a template whose arrow has no following space, the verdict it
/// answers shall equal the verdict it answers for that same claim and
/// return when the arrow does have one.
#[derive(Spec)]
pub struct AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace;

/// When
/// [`owner_matched_returns`](fn@crate::conformance::owner_matched_returns) is
/// given a signature that carries an owner, the return type it answers shall
/// be that signature's own written return with `Self` replaced by
/// [`normalized_owner`](fn@crate::conformance::normalized_owner)'s own answer
/// for that owner.
#[derive(Spec)]
pub struct ASelfReturnSubstitutesTheSignaturesOwner;

/// When
/// [`owner_matched_returns`](fn@crate::conformance::owner_matched_returns) is
/// given a signature that carries no owner, the return type it answers shall
/// equal that signature's own written return, unchanged.
#[derive(Spec)]
pub struct AnOwnerlessSignaturesReturnIsUnchanged;

/// When [`self_substituted`](fn@crate::conformance::self_substituted) is given
/// a written return type where `Self` appears as a whole identifier token and
/// an owner, the text it answers shall carry that owner in place of every such
/// occurrence.
#[derive(Spec)]
pub struct AWholeIdentifierSelfIsReplacedByTheOwner;

/// When [`self_substituted`](fn@crate::conformance::self_substituted) is given
/// a written return type where `Self` appears only as part of a longer
/// identifier, the text it answers shall carry that identifier, unchanged.
#[derive(Spec)]
pub struct OnlyTheWholeIdentifierSelfIsReplaced;

// ---- S1: the structural match -------------------------------------------------

/// When [`parsed_verdict`](fn@crate::conformance::parsed_verdict) is given a
/// template or an actual type that failed to parse, the verdict it answers
/// shall be
/// [`TemplateVerdict::Unmatchable`](crate::conformance::TemplateVerdict::Unmatchable).
#[derive(Spec)]
pub struct AParseFailureOnEitherSideIsUnmatchable;

/// When [`parsed_verdict`](fn@crate::conformance::parsed_verdict) is given a
/// template and an actual type that both parsed and that
/// [`type_matches`](fn@crate::conformance::type_matches) accepts, the verdict
/// it answers shall be
/// [`TemplateVerdict::Match`](crate::conformance::TemplateVerdict::Match).
#[derive(Spec)]
pub struct AParsedPairIsMatchedStructurally;

/// When [`parsed_verdict`](fn@crate::conformance::parsed_verdict) is given a
/// template and an actual type that both parsed but that
/// [`type_matches`](fn@crate::conformance::type_matches) refuses, the verdict
/// it answers shall be
/// [`TemplateVerdict::NoMatch`](crate::conformance::TemplateVerdict::NoMatch).
#[derive(Spec)]
pub struct AParsedPairThatDoesNotStructurallyMatchIsNoMatch;

/// When [`type_matches`](fn@crate::conformance::type_matches) is given a
/// template written `_`, the answer it gives shall be `true`, whatever the
/// actual type.
#[derive(Spec)]
pub struct AnInferredTemplateMatchesAnyActualType;

/// When [`type_matches`](fn@crate::conformance::type_matches) is given a
/// template and an actual type of different `syn::Type` variants, neither
/// written `_`, the answer it gives shall be `false`.
#[derive(Spec)]
pub struct DifferingTypeShapesNeverMatch;

/// When [`type_matches`](fn@crate::conformance::type_matches) is given a
/// template and an actual type both written as a path, the answer it gives
/// shall be `true` only when their last segments' identifiers are equal and
/// [`arguments_match`](fn@crate::conformance::arguments_match) accepts their
/// generic arguments.
#[derive(Spec)]
pub struct MatchingPathsCompareTheirLastSegmentAndArguments;

/// When [`path_matches`](fn@crate::conformance::path_matches) is given a
/// template and an actual type whose last segments' identifiers differ, the
/// answer it gives shall be `false`.
#[derive(Spec)]
pub struct DifferingLastSegmentIdentifiersNeverMatch;

/// When [`generic_arguments`](fn@crate::conformance::generic_arguments) is
/// given a path segment's own arguments, the types it answers shall be empty
/// for `PathArguments::None` and for `PathArguments::Parenthesized`, and
/// [`angle_bracketed_types`](fn@crate::conformance::angle_bracketed_types)'s
/// own answer for `PathArguments::AngleBracketed`.
#[derive(Spec)]
pub struct TheGenericArgumentPositionDispatchesOnPathArguments;

/// When
/// [`angle_bracketed_types`](fn@crate::conformance::angle_bracketed_types) is
/// given angle-bracketed generic arguments, the types it answers shall be
/// exactly its `GenericArgument::Type` entries, in order, with every lifetime
/// and const argument dropped.
#[derive(Spec)]
pub struct AngleBracketedArgumentsExtractOnlyTypeArguments;

/// When [`arguments_match`](fn@crate::conformance::arguments_match) is given a
/// template and a written path segment's own arguments whose extracted types
/// differ in count, the answer it gives shall be `false`.
#[derive(Spec)]
pub struct UnequalGenericArgumentCountsNeverMatch;

/// When [`arguments_match`](fn@crate::conformance::arguments_match) is given a
/// template and a written path segment's own arguments whose extracted types
/// are equal in count, the answer it gives shall be `true` only when
/// [`type_matches`](fn@crate::conformance::type_matches) accepts every pair in
/// order.
#[derive(Spec)]
pub struct EqualCountGenericArgumentsMatchPairwise;

/// When [`tuple_matches`](fn@crate::conformance::tuple_matches) is given a
/// template and an actual type both written as a tuple, the answer it gives
/// shall be `true` only when they hold the same number of elements and
/// [`type_matches`](fn@crate::conformance::type_matches) accepts every pair in
/// order, `()` included.
#[derive(Spec)]
pub struct MatchingTuplesCompareTheirElementsPairwiseIncludingUnit;

/// When [`tuple_matches`](fn@crate::conformance::tuple_matches) is given a
/// template and an actual type both written as a tuple with differing element
/// counts, the answer it gives shall be `false`.
#[derive(Spec)]
pub struct MismatchedTupleArityNeverMatches;

/// When [`reference_matches`](fn@crate::conformance::reference_matches) is
/// given a template and an actual type whose references differ in mutability,
/// the answer it gives shall be `false`.
#[derive(Spec)]
pub struct AReferenceMatchesOnlyWithTheSameMutability;

/// When [`reference_matches`](fn@crate::conformance::reference_matches) is
/// given a template and an actual type whose references agree in mutability,
/// the answer it gives shall be
/// [`type_matches`](fn@crate::conformance::type_matches)'s own answer for their
/// inner types.
#[derive(Spec)]
pub struct MatchingReferencesPeelToTheirInnerTypes;

/// When [`type_matches`](fn@crate::conformance::type_matches) is given a
/// template and an actual type neither `_`, a path, a tuple, nor a reference,
/// the answer it gives shall be `template == actual`, `syn::Type`'s own derived
/// structural equality (`extra-traits`, enabled).
#[derive(Spec)]
pub struct UnhandledTypeShapesCompareByDerivedEquality;

// ---- S1: a signature's verdict and the lines it gives -------------------------

/// When [`s1_verdict`](fn@crate::conformance::s1_verdict) is given a claim with
/// more than one template whose individual verdicts differ, the verdict it
/// answers shall be the greatest of them,
/// [`TemplateVerdict::Match`](crate::conformance::TemplateVerdict::Match)
/// outranking
/// [`TemplateVerdict::Unmatchable`](crate::conformance::TemplateVerdict::Unmatchable)
/// outranking
/// [`TemplateVerdict::NoMatch`](crate::conformance::TemplateVerdict::NoMatch).
#[derive(Spec)]
pub struct AMatchOutranksAnUnmatchableTemplateWhichOutranksNoMatch;

/// When
/// [`s1_lines_for_verdict`](fn@crate::conformance::s1_lines_for_verdict) is
/// given [`TemplateVerdict::Match`](crate::conformance::TemplateVerdict::Match),
/// the lines it answers shall carry neither a finding nor an unmatchable line.
#[derive(Spec)]
pub struct AJoinedSignatureThatMatchesIsNoS1Finding;

/// When
/// [`s1_lines_for_verdict`](fn@crate::conformance::s1_lines_for_verdict) is
/// given
/// [`TemplateVerdict::NoMatch`](crate::conformance::TemplateVerdict::NoMatch),
/// the lines it answers shall carry
/// [`s1_finding_text`](fn@crate::conformance::s1_finding_text)'s own line for
/// that claim and edge, and nothing else.
#[derive(Spec)]
pub struct AJoinedSignatureThatDoesNotMatchIsAnS1Finding;

/// When
/// [`s1_lines_for_verdict`](fn@crate::conformance::s1_lines_for_verdict) is
/// given
/// [`TemplateVerdict::Unmatchable`](crate::conformance::TemplateVerdict::Unmatchable),
/// the lines it answers shall carry
/// [`s1_unmatchable_text`](fn@crate::conformance::s1_unmatchable_text)'s own
/// line for that claim and edge, never a finding.
#[derive(Spec)]
pub struct AnUnmatchableJoinedSignatureIsReportedNeverAFinding;

/// When [`s1_finding_text`](fn@crate::conformance::s1_finding_text) is given a
/// claim and the edge whose signature failed to match, the line it answers
/// shall be
/// `<name>: S1: <item>'s return type matches none of the verb's templates`,
/// each named field as written.
#[derive(Spec)]
pub struct AnS1FindingNamesTheClaimAndImplementerVerbatim;

/// When [`s1_unmatchable_text`](fn@crate::conformance::s1_unmatchable_text) is
/// given a claim and the edge whose signature could not be compared, the line
/// it answers shall be
/// `<name>: S1: <item>'s return type could not be compared to the verb's templates`,
/// each named field as written.
#[derive(Spec)]
pub struct AnS1UnmatchableLineNamesTheClaimAndImplementerVerbatim;

// ---- S1: every citing edge, per claim -----------------------------------------

/// When [`s1_lines_for_edge`](fn@crate::conformance::s1_lines_for_edge) is
/// given an edge whose join outcome is unjoinable, the lines it answers shall
/// carry that outcome's own line and no finding.
#[derive(Spec)]
pub struct AnUnjoinableEdgeGivesS1NothingToCheck;

/// When [`s1_applies_lines`](fn@crate::conformance::s1_applies_lines) is given
/// several citing edges each of whose joined signature's verdict is
/// `TemplateVerdict::NoMatch`, the findings it answers shall carry one finding
/// per such edge.
#[derive(Spec)]
pub struct EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding;

/// When [`s1_applies_lines`](fn@crate::conformance::s1_applies_lines) is given
/// an edge that does not cite the claim, the lines it answers shall carry
/// nothing for that edge.
#[derive(Spec)]
pub struct ANonCitingEdgeContributesNoS1Line;

/// When [`s1_applies_lines`](fn@crate::conformance::s1_applies_lines) is given
/// more than one citing edge, the findings it answers shall carry a finding for
/// every one whose own joined signature's verdict is
/// [`TemplateVerdict::NoMatch`](crate::conformance::TemplateVerdict::NoMatch),
/// not stopping at the first citing edge.
#[derive(Spec)]
pub struct EveryCitingEdgeIsCheckedNotOnlyTheFirst;

/// When [`s1_lines_for`](fn@crate::conformance::s1_lines_for) is given a claim
/// that [`s1_applicability`](fn@crate::conformance::s1_applicability) answers
/// `S1Gate::Skip` for, the lines it answers shall carry no finding, no
/// unjoinable line, and no unmatchable line.
#[derive(Spec)]
pub struct ASkippedClaimProducesNoS1Lines;

/// When [`s1_lines_for`](fn@crate::conformance::s1_lines_for) is given a claim
/// that [`s1_applicability`](fn@crate::conformance::s1_applicability) answers
/// `S1Gate::NothingToBind` for, the lines it answers shall carry no finding, no
/// unjoinable line, and exactly one unmatchable-position line:
/// [`s1_nothing_to_bind_text`](fn@crate::conformance::s1_nothing_to_bind_text)'s
/// own line for that claim.
#[derive(Spec)]
pub struct ANothingToBindGateProducesExactlyOneUnmatchableLine;

/// When
/// [`s1_nothing_to_bind_text`](fn@crate::conformance::s1_nothing_to_bind_text)
/// is given a claim, the line it answers shall be
/// `<name>: S1: its verb's template has nothing to bind`, the named field the
/// claim's own as written.
#[derive(Spec)]
pub struct TheNothingToBindLineNamesTheClaimVerbatim;

// ---- S1 and S2, per claim -----------------------------------------------------

/// When [`combine_unjoinable`](fn@crate::conformance::combine_unjoinable) is
/// given S1's own unjoinable lines and S2-noun's own for one claim, the lines
/// it answers shall be S2-noun's own lines, in S2-noun's own order, followed by
/// each of S1's own lines that S2-noun's own do not already contain, in S1's
/// own order, keeping any duplicate within either list as many times as it
/// appears.
#[derive(Spec)]
pub struct CombiningKeepsEachDistinctUnjoinableLineOnce;

/// When [`claim_lines`](fn@crate::conformance::claim_lines) is given a claim,
/// its own citing edges and the crate's signatures, the
/// [`PerClaimLines`](crate::conformance::PerClaimLines) it answers shall carry
/// [`s2_lines_for`](fn@crate::conformance::s2_lines_for)'s own finding as `s2`,
/// [`s1_lines_for`](fn@crate::conformance::s1_lines_for)'s own findings as
/// `s1`, [`s1_lines_for`](fn@crate::conformance::s1_lines_for)'s own
/// unmatchable lines as `unmatchable` unchanged, and
/// [`combine_unjoinable`](fn@crate::conformance::combine_unjoinable)'s own
/// answer over the two unjoinable lists as `unjoinable`.
#[derive(Spec)]
pub struct PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines;

// ---- The exit status ----------------------------------------------------------

/// When [`combined_total`](fn@crate::conformance::combined_total) is given an
/// S1 total and an S2 total, the count it answers shall be their sum.
#[derive(Spec)]
pub struct TheDenyThresholdCountsS1AndS2FindingsTogether;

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
/// [`Level::Deny`](crate::conformance::Level::Deny) and a total above zero, it
/// shall refuse with `<total> S1+S2 findings at conformance level deny`, naming
/// that total.
#[derive(Spec)]
pub struct FindingsAtDenyFailNamingTheCombinedTotal;

/// The name [`FindingsAtDenyFailNamingTheCombinedTotal`] carried while the
/// total refused at `deny` was S2's alone and the claim stated no wording for
/// the refusal. The alias registers no claim, so the graph sees only the claim
/// it points at; every citation of this name warns with its replacement, and
/// those citations are the later phases' work list.
#[deprecated = "replaced by FindingsAtDenyFailNamingTheCombinedTotal"]
pub type FindingsAtDenyFailNamingTheTotal = FindingsAtDenyFailNamingTheCombinedTotal;

// ---- The committed per-slice count document -----------------------------------

/// When [`document_path`](fn@crate::conformance::document_path) is given a
/// crate root, the path it answers shall be `docs/intent/conformance.md`
/// under that root.
#[derive(Spec)]
pub struct TheDocumentIsDocsIntentConformanceMdUnderTheCrateRoot;

/// When [`write_document`](fn@crate::conformance::write_document) is given a
/// crate root and a document's text, the file at that root's
/// `docs/intent/conformance.md` shall be that text, its `docs/intent`
/// directory created where it does not exist.
#[derive(Spec)]
pub struct WritingTheConformanceDocumentCreatesItsDirectoryOnDemand;

/// When [`write_document`](fn@crate::conformance::write_document) cannot
/// write a crate's document, it shall refuse, naming the path it could not
/// write.
#[derive(Spec)]
pub struct AFailedConformanceWriteIsRefusedNamingThePath;

/// When [`claim_slice`](fn@crate::conformance::claim_slice) is given a
/// claim, the slice name it answers shall be
/// [`layout::slice_owning`](fn@crate::layout::slice_owning)'s own answer for
/// the crate-root-relative `src/<segment>` directory named by the claim's
/// own name's second `::`-separated segment — the segment right after the
/// crate name, present whether or not it names an intermediate module
/// (`spec` itself is one such segment, for a crate-root claim).
#[derive(Spec)]
pub struct TheClaimsModuleSegmentDeterminesItsSlice;

/// When [`spelled`](fn@crate::conformance::spelled) renders a
/// [`Level`](crate::conformance::Level) for the count table's `Level`
/// column, the word it writes shall be `warn` for
/// [`Level::Warn`](crate::conformance::Level::Warn) and `deny` for
/// [`Level::Deny`](crate::conformance::Level::Deny), as the configuration
/// spells them.
#[derive(Spec)]
pub struct TheConformanceLevelColumnIsSpelledAsConfigured;

/// When [`slice_counts_from`](fn@crate::conformance::slice_counts_from)
/// builds a crate's counts, they shall carry an entry at `0` for every slice
/// [`layout::slices_of`](fn@crate::layout::slices_of) answers for that
/// crate, a slice holding no claim included.
#[derive(Spec)]
pub struct EveryLayoutSliceHasAConformanceCountStartingAtZero;

/// When [`slice_counts_from`](fn@crate::conformance::slice_counts_from)
/// folds one claim's own lines into its slice's count, the amount it adds
/// shall be that claim's S1 findings and its S2 findings, together.
#[derive(Spec)]
pub struct ASlicesConformanceCountIsItsClaimsS1AndS2FindingsTogether;

/// When [`slice_counts_from`](fn@crate::conformance::slice_counts_from) is
/// given a claim whose own [`claim_slice`](fn@crate::conformance::claim_slice)
/// answer names a slice [`layout::slices_of`](fn@crate::layout::slices_of)
/// does not answer for the crate, the counts it builds shall carry an entry
/// for that slice too.
#[derive(Spec)]
pub struct AClaimNamingASliceTheCrateHoldsNoDocumentForStillGetsACount;

/// When [`slice_counts_from`](fn@crate::conformance::slice_counts_from) is
/// given a claim whose own name yields no second `::`-separated segment, or
/// whose own [`claim_slice`](fn@crate::conformance::claim_slice) answer is
/// `None`, the counts it builds shall carry that claim's own S1 and S2
/// findings under the key `(no slice)`.
#[derive(Spec)]
pub struct AClaimAttributedToNoSliceFoldsIntoTheNoSliceCount;

/// When [`slice_counts_table`](fn@crate::conformance::slice_counts_table)
/// renders counts, the text it returns shall carry the rows
/// `| Slice | Level | Findings |` and `|---|---|---|`, then one row
/// `| <slice> | <level> | <n> |` per entry of the given counts other than
/// `(no slice)`, every row naming the same given level, before anything
/// [`no_slice_row`](fn@crate::conformance::no_slice_row) may add.
#[derive(Spec)]
pub struct TheConformanceCountTableHasOneRowPerSliceAtTheGivenLevel;

/// When [`slice_counts_table`](fn@crate::conformance::slice_counts_table)
/// renders counts, [`no_slice_row`](fn@crate::conformance::no_slice_row)'s
/// own answer, wherever it is not empty, shall end the text it returns,
/// after every ordinary row.
#[derive(Spec)]
pub struct TheNoSliceRowComesLastInTheCountTable;

/// When [`no_slice_row`](fn@crate::conformance::no_slice_row) is given
/// counts whose `(no slice)` entry is above zero, the row it answers shall
/// carry that count, naming `(no slice)` at the given level.
#[derive(Spec)]
pub struct TheNoSliceRowCarriesItsCountAboveZero;

/// When [`no_slice_row`](fn@crate::conformance::no_slice_row) is given
/// counts holding no `(no slice)` entry, or one at `0`, the text it answers
/// shall be empty.
#[derive(Spec)]
pub struct NoUnattributedClaimMeansNoNoSliceRow;

/// When [`finding_lines_section`](fn@crate::conformance::finding_lines_section)
/// is given a crate's own S1 and S2 finding lines, the text it answers shall
/// be one blank line followed by one line per finding in sorted order, each
/// unchanged and prefixed with `- `.
#[derive(Spec)]
pub struct TheFindingLinesSectionIsABlankLineThenEachSortedLineDashPrefixed;

/// When [`finding_lines_section`](fn@crate::conformance::finding_lines_section)
/// is given no finding line, the text it answers shall be empty.
#[derive(Spec)]
pub struct ADocumentWithNoCountedFindingHasNoFindingSection;

/// When [`uncounted_lines_section`](fn@crate::conformance::uncounted_lines_section)
/// is given a crate's own unjoinable and unmatchable lines, the text it
/// answers shall be a blank line, the heading `## Not counted`, a blank
/// line, then one line per given line in sorted order, each unchanged and
/// prefixed with `- `.
#[derive(Spec)]
pub struct UncountedLinesFollowUnderTheirOwnHeadingSorted;

/// When [`uncounted_lines_section`](fn@crate::conformance::uncounted_lines_section)
/// is given no unjoinable or unmatchable line, the text it answers shall be
/// empty.
#[derive(Spec)]
pub struct NoUncountedLineMeansNoUncountedHeading;

/// When [`document_text`](fn@crate::conformance::document_text) renders the
/// document for a crate named `<crate name>`, its first line shall be `#
/// Conformance findings — <crate name>`, followed by a blank line, then the
/// line ```Generated by `cargo lid-rs conform`; do not edit.``` and a second
/// blank line.
#[derive(Spec)]
pub struct TheConformanceDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice;

/// When [`document_text`](fn@crate::conformance::document_text) renders a
/// document, the text it answers shall carry, in order: the header and
/// generated notice; the count table; the counted finding lines, where
/// there are any; and, only where an unjoinable or unmatchable line exists,
/// the `## Not counted` heading and its own lines — never interleaved, and
/// never out of this order.
#[derive(Spec)]
pub struct TheFullDocumentOrderIsHeaderTableCountedThenUncounted;

/// When [`document_text`](fn@crate::conformance::document_text) renders an
/// [`Outcome`](crate::conformance::Outcome), it shall carry each of its four
/// kinds of line in exactly one of its two sections: S1 and S2 in the
/// counted section, unjoinable and unmatchable in `## Not counted`.
#[derive(Spec)]
pub struct S1AndS2LinesAreCountedUnjoinableAndUnmatchableAreNot;

/// When [`document_text`](fn@crate::conformance::document_text) renders a
/// document, the text it answers shall end in exactly one newline, with no
/// blank line after its last line.
#[derive(Spec)]
pub struct TheConformanceDocumentEndsInExactlyOneNewline;

/// When [`outcome_from`](fn@crate::conformance::outcome_from) is given a
/// crate's own claims paired with their lines, the
/// [`Outcome`](crate::conformance::Outcome) it answers shall carry every
/// claim's own S1 findings, S2 findings, unjoinable lines and unmatchable
/// lines, flattened across all of them, each in claim order, and its own
/// [`slice_counts_from`](fn@crate::conformance::slice_counts_from) answer
/// as its own `slice_counts`.
#[derive(Spec)]
pub struct TheOutcomeIsThePerClaimLinesFlattenedAcrossEveryClaim;
