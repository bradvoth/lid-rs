#![doc = include_str!("lld.md")]
pub mod spec;

use std::path::Path;

use lid_rs::{Traceable, implements};
use lid_rs_shape::Signature;
use serde_json::{Map, Value};

use crate::project::{Project, capture};
use crate::shape_report;

/// The two recognised spellings of `conformance.level`, and no third.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
enum Level {
    /// Findings are printed; the run never fails on them.
    Warn,
    /// A run with any S2 finding fails, naming the total.
    Deny,
}

/// The `[workspace.metadata.lid_rs.conformance]` settings, resolved to their
/// defaults where the manifest omits them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Config {
    /// What a finding costs the run.
    level: Level,
}

/// One `CLAIM` line of the registry dump: only the fields S2-op and S2-noun
/// read.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ClaimRow {
    /// The claim's `Spec::NAME`, rooted at its crate's module path.
    name: String,
    /// The claim's actor link target, empty where it names none.
    actor: String,
    /// The claim's subject link target, empty where it names none.
    subject: String,
}

/// One `IMPL` line of the registry dump.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ImplEdge {
    /// The cited claim's `Spec::NAME`.
    spec: String,
    /// The citing function's path, `module_path!()` and its name.
    item: String,
    /// The citing function's file, relative to the workspace root.
    file: String,
}

/// How many signatures one edge matches on its file and function name.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
enum Join<'a> {
    /// No signature matches.
    Zero,
    /// Exactly one signature matches: this one.
    One(&'a Signature),
    /// More than one signature matches: this many.
    Many(usize),
}

/// One edge's join, classified for S2 (and S1): a line to report, or the one
/// signature to check.
#[derive(Debug, Clone, PartialEq, Eq)]
enum JoinOutcome<'a> {
    /// The edge joins no single signature; the line reporting it.
    Unjoinable(String),
    /// The edge joins exactly this signature.
    Signature(&'a Signature),
}

/// How the actor of one claim resolves against the claim's own citing edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
enum ActorJoin<'a> {
    /// None of the claim's own citing edges lies in its own crate: the actor
    /// cannot be judged (the derive/macro-companion case).
    NoInCrateEdge,
    /// At least one citing edge lies in the claim's own crate, but no citing
    /// edge's own item — in whichever crate it lies — equals the resolved
    /// actor.
    Unmatched,
    /// One citing edge's own item — in whichever crate it lies — equals the
    /// resolved actor.
    Matched(&'a ImplEdge),
}

/// One crate's S2-op and S2-noun findings and unjoinable lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Outcome {
    /// Every S2-op and every S2-noun finding line: at most one of each per
    /// claim.
    s2: Vec<String>,
    /// Every S2-op unjoinable line, at most one per claim, and every S2-noun
    /// unjoinable line, one per citing edge read that joins no single
    /// signature.
    unjoinable: Vec<String>,
}

/// Reads the project's `conformance` configuration through
/// [`table_of`] and [`level_of`].
fn config_of(project: &Project) -> Result<Config, String> {
    let table = table_of(project.setting_node("conformance"))?;
    Ok(Config { level: level_of(table.get("level"))? })
}

/// The `conformance` node as a table: absent is empty, an object is carried,
/// anything else is refused naming `conformance`.
#[implements(
    spec::AnAbsentConformanceNodeIsAnEmptyTable,
    spec::APresentConformanceObjectIsCarriedUnchanged,
    spec::AConformanceNodeThatIsNotATableIsRefusedNamingIt
)]
fn table_of(node: Option<Value>) -> Result<Map<String, Value>, String> {
    match node {
        None => empty_table(),
        Some(Value::Object(table)) => Ok(table),
        Some(other) => malformed_conformance_node(&other),
    }
}

/// The empty table an absent `conformance` node reads as.
#[implements(spec::AnAbsentConformanceNodeIsAnEmptyTable)]
fn empty_table() -> Result<Map<String, Value>, String> {
    Ok(Map::new())
}

/// The refusal of a `conformance` node that is not a table, naming it.
#[implements(spec::AConformanceNodeThatIsNotATableIsRefusedNamingIt)]
fn malformed_conformance_node(other: &Value) -> Result<Map<String, Value>, String> {
    Err(format!("`conformance` in [workspace.metadata.lid_rs] must be a table, found {other}"))
}

/// The `level` key: absent is warn, a present value is read by
/// [`level_spelled`].
#[implements(spec::AnAbsentLevelIsWarn)]
fn level_of(value: Option<&Value>) -> Result<Level, String> {
    match value {
        None => Ok(Level::Warn),
        Some(spelled) => level_spelled(spelled),
    }
}

/// A present `level` value: `"warn"`, `"deny"`, or refused naming it.
#[implements(
    spec::TheStringWarnIsReadAsWarn,
    spec::TheStringDenyIsReadAsDeny,
    spec::AnyOtherLevelIsRefusedNamingIt
)]
fn level_spelled(spelled: &Value) -> Result<Level, String> {
    match spelled.as_str() {
        Some("warn") => Ok(Level::Warn),
        Some("deny") => Ok(Level::Deny),
        _ => malformed_level(spelled),
    }
}

/// The refusal of a `level` value that is neither `"warn"` nor `"deny"`,
/// naming it as written.
#[implements(spec::AnyOtherLevelIsRefusedNamingIt)]
fn malformed_level(spelled: &Value) -> Result<Level, String> {
    Err(format!("`conformance.level` must be \"warn\" or \"deny\", found {spelled}"))
}

/// The one registry-dump run for `package`, captured whole.
fn dump(project: &Project, package: &str) -> Result<String, String> {
    capture(
        project
            .cargo()?
            .args([
                "test",
                "-p",
                package,
                "--lib",
                "--",
                "--exact",
                "intent_graph::registry_dump_for_tooling",
                "--nocapture",
            ])
            .env("LID_DUMP", "1"),
    )
}

/// Every `IMPL` edge and every `CLAIM` row in a dump's output.
#[implements(
    spec::AnImplLineParsesItsThreeFields,
    spec::AClaimLineParsesItsNameActorAndSubject,
    spec::ALineOfNeitherKindIsIgnored
)]
fn parse_dump_lines(output: &str) -> (Vec<ImplEdge>, Vec<ClaimRow>) {
    let impls = output.lines().filter_map(impl_edge_in).collect();
    let claims = output.lines().filter_map(claim_row_in).collect();
    (impls, claims)
}

/// The edge one line carries, where it is an `IMPL` line.
#[implements(spec::AnImplLineParsesItsThreeFields, spec::ALineOfNeitherKindIsIgnored)]
fn impl_edge_in(line: &str) -> Option<ImplEdge> {
    let fields: Vec<&str> = line.split('\t').collect();
    match fields.as_slice() {
        ["LID-DUMP", "IMPL", rest @ ..] if rest.len() == 3 => Some(impl_edge_of(rest)),
        _ => None,
    }
}

/// The claim row one line carries, where it is a `CLAIM` line of five or more
/// fields.
#[implements(
    spec::AClaimLineParsesItsNameActorAndSubject,
    spec::AClaimLineTooShortToCarryActorAndSubjectIsIgnored,
    spec::ALineOfNeitherKindIsIgnored
)]
fn claim_row_in(line: &str) -> Option<ClaimRow> {
    let fields: Vec<&str> = line.split('\t').collect();
    match fields.as_slice() {
        ["LID-DUMP", "CLAIM", rest @ ..] if rest.len() >= 5 => Some(claim_row_of(rest)),
        _ => None,
    }
}

/// The edge an `IMPL` line's fields spell.
#[implements(spec::AnImplLineParsesItsThreeFields)]
fn impl_edge_of(fields: &[&str]) -> ImplEdge {
    ImplEdge { spec: fields[0].to_string(), item: fields[1].to_string(), file: fields[2].to_string() }
}

/// The claim row a `CLAIM` line's fields spell: `name`, `actor` and `subject`,
/// with the `verb`, the `trigger` and any template read past.
#[implements(spec::AClaimLineParsesItsNameActorAndSubject)]
fn claim_row_of(fields: &[&str]) -> ClaimRow {
    ClaimRow { name: fields[0].to_string(), actor: fields[3].to_string(), subject: fields[4].to_string() }
}

/// Whether `name` lies in the crate whose module prefix is `prefix`.
#[implements(spec::ANameIsOwnedByACrateOnlyPastItsOwnDoubleColon)]
fn owned_by_crate(name: &str, prefix: &str) -> bool {
    name.starts_with(&format!("{prefix}::"))
}

/// The module prefix a package's library is rooted at, by Cargo's default
/// rule.
#[implements(spec::PackageHyphensBecomeUnderscores)]
fn crate_module_prefix(package_name: &str) -> String {
    package_name.replace('-', "_")
}

/// The part of a path after its final `::`.
#[implements(spec::TheLastSegmentOfAPathIsAfterItsFinalDoubleColon)]
fn last_segment(path: &str) -> &str {
    path.rsplit_once("::").map_or(path, |(_, last)| last)
}

/// A signature's file relative to the workspace root.
#[implements(spec::ASignaturesFileIsRebasedAgainstTheWorkspaceRoot)]
fn rebased(file: &Path, root: &Path) -> String {
    file.strip_prefix(root)
        .map_or_else(|_| file.to_string_lossy().into_owned(), |relative| relative.to_string_lossy().into_owned())
}

/// How many of `signatures` one edge matches, classified.
#[implements(
    spec::AUniqueSignatureMatchJoinsTheEdge,
    spec::ZeroMatchesAnswerJoinZero,
    spec::SeveralMatchesAnswerJoinManyCarryingTheCount
)]
fn join_for<'a>(edge: &ImplEdge, signatures: &'a [Signature], root: &Path) -> Join<'a> {
    let matches = matching_signatures(edge, signatures, root);
    match matches.len() {
        0 => zero_join(),
        1 => one_join(&matches),
        _ => many_join(&matches),
    }
}

/// Every signature matching one edge on its file and function name.
#[implements(
    spec::AUniqueSignatureMatchJoinsTheEdge,
    spec::ZeroMatchesAnswerJoinZero,
    spec::SeveralMatchesAnswerJoinManyCarryingTheCount
)]
fn matching_signatures<'a>(edge: &ImplEdge, signatures: &'a [Signature], root: &Path) -> Vec<&'a Signature> {
    let function = last_segment(&edge.item);
    signatures
        .iter()
        .filter(|signature| signature.function == function && rebased(&signature.file, root) == edge.file)
        .collect()
}

/// The join of an edge no signature matches.
#[implements(spec::ZeroMatchesAnswerJoinZero)]
fn zero_join<'a>() -> Join<'a> {
    Join::Zero
}

/// The join of an edge exactly one signature matches.
#[implements(spec::AUniqueSignatureMatchJoinsTheEdge)]
fn one_join<'a>(matches: &[&'a Signature]) -> Join<'a> {
    Join::One(matches[0])
}

/// The join of an edge several signatures match, carrying their count.
#[implements(spec::SeveralMatchesAnswerJoinManyCarryingTheCount)]
fn many_join<'a>(matches: &[&'a Signature]) -> Join<'a> {
    Join::Many(matches.len())
}

/// One join, classified: a zero or multiple join is reported, a unique one is
/// the signature to check.
#[implements(spec::AZeroOrMultipleJoinIsReportedNotChecked)]
fn join_outcome<'a>(joined: Join<'a>, claim: &ClaimRow, edge: &ImplEdge) -> JoinOutcome<'a> {
    match joined {
        Join::Zero => unjoinable_zero(claim, edge),
        Join::One(signature) => joined_signature(signature),
        Join::Many(count) => unjoinable_many(claim, edge, count),
    }
}

/// The report line of an edge no signature matches.
#[implements(spec::AZeroMatchNamesTheClaimAndEdgeVerbatim)]
fn unjoinable_zero<'a>(claim: &ClaimRow, edge: &ImplEdge) -> JoinOutcome<'a> {
    JoinOutcome::Unjoinable(format!("{}: {} matches no signature", claim.name, edge.item))
}

/// The report line of an edge `count` signatures match.
#[implements(spec::AMultipleMatchNamesTheClaimEdgeAndCountVerbatim)]
fn unjoinable_many<'a>(claim: &ClaimRow, edge: &ImplEdge, count: usize) -> JoinOutcome<'a> {
    JoinOutcome::Unjoinable(format!("{}: {} matches {count} signatures, ambiguous", claim.name, edge.item))
}

/// The outcome of an edge that joins exactly `signature`.
#[implements(spec::AZeroOrMultipleJoinIsReportedNotChecked)]
fn joined_signature(signature: &Signature) -> JoinOutcome<'_> {
    JoinOutcome::Signature(signature)
}

/// The report line an unjoinable outcome carries, and none for a signature.
#[implements(spec::OnlyAnUnjoinableOutcomeBecomesAReportLine)]
fn unjoinable_line_of(outcome: &JoinOutcome) -> Option<String> {
    match outcome {
        JoinOutcome::Unjoinable(line) => Some(line.clone()),
        JoinOutcome::Signature(_) => None,
    }
}

/// Whether `edge` cites `claim`.
#[implements(spec::AnEdgeJoinsForAClaimOnlyWhenItCitesThatClaim)]
fn cites_claim(edge: &ImplEdge, claim: &ClaimRow) -> bool {
    edge.spec == claim.name
}

/// Whether any of a signature's parameter types holds `noun` as a whole
/// identifier token.
#[implements(
    spec::AWholeTokenMatchIsRequiredNotASubstring,
    spec::ASubjectInAParameterSatisfies,
    spec::ASubjectAbsentFromEveryParameterAnswersFalse
)]
fn parameters_carry_noun(signature: &Signature, noun: &str) -> bool {
    signature.parameters.iter().any(|parameter| contains_noun(parameter, noun))
}

/// Whether `noun` is one of `type_tokens`' identifier tokens, whole.
#[implements(spec::AWholeTokenMatchIsRequiredNotASubstring)]
fn contains_noun(type_tokens: &str, noun: &str) -> bool {
    type_tokens
        .split(|character: char| !character.is_alphanumeric() && character != '_')
        .any(|token| token == noun)
}

/// The actor rooted at the claim's own crate: a leading `crate::` replaced by
/// `prefix`, exactly as `module_path!()` roots an `IMPL` edge's `item`; any
/// other actor unchanged.
#[implements(spec::ALeadingCrateBecomesTheClaimsOwnCrate, spec::ANonCrateRootedActorIsUnchanged)]
fn crate_rooted_actor(actor: &str, prefix: &str) -> String {
    match actor.strip_prefix("crate::") {
        Some(rest) => format!("{prefix}::{rest}"),
        None => actor.to_string(),
    }
}

/// The path with a `method@` actor's owner segment dropped: the segment before
/// its last, where that segment begins with an upper-case letter; any other
/// path unchanged.
#[implements(
    spec::AMethodActorsCapitalisedOwnerSegmentIsDropped,
    spec::ALowerCaseSecondToLastSegmentIsUnchanged
)]
fn without_method_owner(actor: &str) -> String {
    let segments: Vec<&str> = actor.split("::").collect();
    match segments.as_slice() {
        [head @ .., owner, function] if owner.starts_with(char::is_uppercase) => {
            format!("{}::{function}", head.join("::"))
        }
        _ => actor.to_string(),
    }
}

/// The actor as an `IMPL` edge's own `item` would spell it: stripped by
/// [`without_method_owner`], then rooted by [`crate_rooted_actor`].
#[implements(spec::TheResolvedActorIsMethodOwnerStrippedThenCrateRooted)]
fn resolved_actor(actor: &str, prefix: &str) -> String {
    crate_rooted_actor(&without_method_owner(actor), prefix)
}

/// One claim's actor outcome, from the citing edge found for its actor, if
/// any, and those of its citing edges its own crate owns.
#[implements(
    spec::AFoundEdgeIsMatched,
    spec::NoInCrateEdgeIsUnjoinableForS2Op,
    spec::AnUnmatchedInCrateEdgeFailsS2Op
)]
fn actor_join<'a>(in_crate: &[&'a ImplEdge], found: Option<&'a ImplEdge>) -> ActorJoin<'a> {
    match found {
        Some(edge) => matched_join(edge),
        None => unmatched_join(in_crate),
    }
}

/// The actor outcome of the citing edge found for the actor.
#[implements(spec::AFoundEdgeIsMatched)]
fn matched_join(edge: &ImplEdge) -> ActorJoin<'_> {
    ActorJoin::Matched(edge)
}

/// The actor outcome where no citing edge was found for the actor: unjoinable
/// where its own crate owns none of the claim's citing edges, unmatched where
/// it owns any.
#[implements(spec::NoInCrateEdgeIsUnjoinableForS2Op, spec::AnUnmatchedInCrateEdgeFailsS2Op)]
fn unmatched_join<'a>(in_crate: &[&'a ImplEdge]) -> ActorJoin<'a> {
    if in_crate.is_empty() { ActorJoin::NoInCrateEdge } else { ActorJoin::Unmatched }
}

/// One claim's actor outcome: none where it names no actor, and otherwise how
/// its resolved actor compares with the items of its own citing edges.
#[implements(
    spec::AnEmptyActorHasNoS2OpLine,
    spec::AnEdgeCitingAnotherClaimNeverMatchesForThisClaim,
    spec::S2OpComparesTheActorInItsResolvedForm,
    spec::AMatchInAnotherCrateStillMatches,
    spec::TheInCrateTestOnlySplitsUnjoinableFromFinding
)]
fn s2_op_join<'a>(claim: &ClaimRow, edges: &'a [ImplEdge], prefix: &str) -> Option<ActorJoin<'a>> {
    if claim.actor.is_empty() {
        return None;
    }
    let citing: Vec<&ImplEdge> = edges.iter().filter(|edge| cites_claim(edge, claim)).collect();
    let target = resolved_actor(&claim.actor, prefix);
    let found = citing.iter().copied().find(|edge| edge.item == target);
    let in_crate: Vec<&ImplEdge> = citing.iter().copied().filter(|edge| owned_by_crate(&edge.item, prefix)).collect();
    Some(actor_join(&in_crate, found))
}

/// A claim's S2-op finding: its line for an unmatched actor, and none for any
/// other outcome.
#[implements(spec::OnlyAnUnmatchedActorBecomesAnS2OpFinding)]
fn s2_op_finding(outcome: Option<ActorJoin>, claim: &ClaimRow) -> Option<String> {
    match outcome {
        Some(ActorJoin::Unmatched) => Some(s2_op_finding_text(claim)),
        _ => None,
    }
}

/// A claim's S2-op unjoinable line: its line where its own crate owns none of
/// its citing edges, and none for any other outcome.
#[implements(spec::NoInCrateEdgeBecomesAnS2OpUnjoinableLine)]
fn s2_op_unjoinable(outcome: Option<ActorJoin>, claim: &ClaimRow) -> Option<String> {
    match outcome {
        Some(ActorJoin::NoInCrateEdge) => Some(s2_op_unjoinable_text(claim)),
        _ => None,
    }
}

/// The edge a matched actor outcome carries, and none for any other outcome
/// or for no outcome at all.
#[implements(spec::OnlyAMatchedActorJoinAnswersItsEdge)]
fn s2_op_matched(outcome: Option<ActorJoin<'_>>) -> Option<&ImplEdge> {
    match outcome {
        Some(ActorJoin::Matched(edge)) => Some(edge),
        _ => None,
    }
}

/// The line of a claim's S2-op finding, naming the claim and its actor.
#[implements(spec::AnS2OpFindingNamesTheClaimAndActorVerbatim)]
fn s2_op_finding_text(claim: &ClaimRow) -> String {
    format!("{}: S2-op: the actor {} does not cite the claim", claim.name, claim.actor)
}

/// The line of a claim whose actor cannot be joined against any in-crate
/// implementer, naming the claim and its actor.
#[implements(spec::AnS2OpUnjoinableLineNamesTheClaimAndActorVerbatim)]
fn s2_op_unjoinable_text(claim: &ClaimRow) -> String {
    format!("{}: S2-op: the actor {} cannot be joined against any in-crate implementer", claim.name, claim.actor)
}

/// Whether a signature's own first parameter — the only position a receiver
/// is ever written at — is written `Self`.
#[implements(spec::SelfReceiverWithMatchingOwnerSatisfies, spec::SelfAtALaterPositionDoesNotSatisfy)]
fn receiver_is_self(signature: &Signature) -> bool {
    signature.parameters.first().is_some_and(|first| contains_noun(first, "Self"))
}

/// An owner's own name, comparable to a noun as a parameter's type tokens
/// are: whitespace removed, cut before its first `<`, and reduced to its last
/// segment.
#[implements(spec::AnOwnersWhitespaceAndGenericsAreStrippedBeforeComparing)]
fn normalized_owner(owner: &str) -> String {
    let compact: String = owner.chars().filter(|character| !character.is_whitespace()).collect();
    let (named, _) = compact.split_once('<').unwrap_or((&compact, ""));
    last_segment(named).to_string()
}

/// Whether a signature's receiver is `self` and its own owner, normalised,
/// names `noun`.
#[implements(spec::SelfReceiverWithMatchingOwnerSatisfies)]
fn owner_satisfies(signature: &Signature, noun: &str) -> bool {
    receiver_is_self(signature) && signature.owner.as_deref().is_some_and(|owner| normalized_owner(owner) == noun)
}

/// Whether a signature satisfies a subject naming `noun`: by a parameter
/// type, or by a `self` receiver whose owner names it.
#[implements(spec::ASubjectInAParameterSatisfies)]
fn subject_satisfied_by(signature: &Signature, noun: &str) -> bool {
    parameters_carry_noun(signature, noun) || owner_satisfies(signature, noun)
}

/// Whether one join outcome satisfies a subject naming `noun`; an unjoinable
/// one has no signature to ask.
#[implements(
    spec::AnySatisfyingFallbackImplementerIsNoFinding,
    spec::NoSatisfyingFallbackImplementerIsOneFindingForTheClaim
)]
fn outcome_satisfies(outcome: &JoinOutcome, noun: &str) -> bool {
    match outcome {
        JoinOutcome::Unjoinable(_) => false,
        JoinOutcome::Signature(signature) => subject_satisfied_by(signature, noun),
    }
}

/// The noun a subject names: the enum a variant belongs to, where the last
/// two segments are both capitalised, and the subject's own last segment
/// otherwise.
#[implements(spec::AVariantShapedSubjectNamesItsOwningEnum, spec::ANonVariantSubjectNamesItsOwnLastSegment)]
fn subject_noun(subject: &str) -> &str {
    let segments: Vec<&str> = subject.split("::").collect();
    match segments.as_slice() {
        [.., owner, variant] if owner.starts_with(char::is_uppercase) && variant.starts_with(char::is_uppercase) => owner,
        _ => last_segment(subject),
    }
}

/// S2-noun for the one edge S2-op matched: an unjoinable join answers only
/// its own line and no finding, a joined signature whether it satisfies the
/// subject.
#[implements(spec::AnUnjoinableActorEdgeReportsOnlyTheUnjoinableLine)]
fn s2_noun_via_actor(
    claim: &ClaimRow,
    edge: &ImplEdge,
    signatures: &[Signature],
    root: &Path,
) -> (Option<String>, Vec<String>) {
    match join_outcome(join_for(edge, signatures, root), claim, edge) {
        JoinOutcome::Unjoinable(line) => (None, vec![line]),
        JoinOutcome::Signature(signature) => {
            let noun = subject_noun(&claim.subject);
            (s2_noun_finding_line(subject_satisfied_by(signature, noun), claim, Some(claim.actor.as_str())), Vec::new())
        }
    }
}

/// S2-noun for a claim that names no actor: any joined implementer among its
/// own citing edges may satisfy the subject, and the unjoinable lines are
/// those of its own citing edges.
#[implements(
    spec::AnySatisfyingFallbackImplementerIsNoFinding,
    spec::NoSatisfyingFallbackImplementerIsOneFindingForTheClaim,
    spec::TheFallbacksReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges
)]
fn s2_noun_fallback(
    claim: &ClaimRow,
    edges: &[ImplEdge],
    signatures: &[Signature],
    root: &Path,
) -> (Option<String>, Vec<String>) {
    let noun = subject_noun(&claim.subject);
    let outcomes: Vec<JoinOutcome> = edges
        .iter()
        .filter(|edge| cites_claim(edge, claim))
        .map(|edge| join_outcome(join_for(edge, signatures, root), claim, edge))
        .collect();
    let satisfied = outcomes.iter().any(|outcome| outcome_satisfies(outcome, noun));
    (s2_noun_finding_line(satisfied, claim, None), outcomes.iter().filter_map(unjoinable_line_of).collect())
}

/// A claim's S2-noun finding: none where its subject is satisfied, its line
/// where not.
#[implements(spec::OnlyAnUnsatisfiedSubjectBecomesAnS2NounFinding)]
fn s2_noun_finding_line(satisfied: bool, claim: &ClaimRow, actor: Option<&str>) -> Option<String> {
    match satisfied {
        true => None,
        false => Some(s2_noun_finding_text(claim, actor)),
    }
}

/// The line of a claim's S2-noun finding, naming the claim, its subject, and
/// the actor where one was read.
#[implements(spec::AnS2NounFindingNamesTheClaimAndSubjectVerbatim)]
fn s2_noun_finding_text(claim: &ClaimRow, actor: Option<&str>) -> String {
    match actor {
        Some(actor) => format!(
            "{}: S2-noun: the subject {} is in none of {actor}'s parameter or receiver types",
            claim.name, claim.subject
        ),
        None => format!(
            "{}: S2-noun: the subject {} is in none of its implementers' parameter or receiver types",
            claim.name, claim.subject
        ),
    }
}

/// One claim's S2-noun finding and unjoinable lines: nothing for an empty
/// subject, the fallback where it names no actor, the matched edge's own
/// signature where S2-op matched one, and nothing where S2-op matched none.
#[implements(
    spec::AnEmptySubjectHasNoS2NounLine,
    spec::S2NounFallsBackWhenNoActor,
    spec::S2NounReadsTheMatchedEdgesSignatureWhenTheActorMatched,
    spec::S2NounSkipsWhereS2OpMatchedNoEdge
)]
fn s2_noun_lines(
    claim: &ClaimRow,
    op: Option<ActorJoin>,
    edges: &[ImplEdge],
    signatures: &[Signature],
    root: &Path,
) -> (Option<String>, Vec<String>) {
    if claim.subject.is_empty() {
        return (None, Vec::new());
    }
    if op.is_none() {
        return s2_noun_fallback(claim, edges, signatures, root);
    }
    match s2_op_matched(op) {
        Some(edge) => s2_noun_via_actor(claim, edge, signatures, root),
        None => (None, Vec::new()),
    }
}

/// One claim's S2 findings and unjoinable lines: each half's finding, if any,
/// and each half's unjoinable lines, carried together.
#[implements(spec::S2LinesForCarriesEachHalfsFinding, spec::S2LinesForCarriesEachHalfsUnjoinableLines)]
fn s2_lines_for(
    claim: &ClaimRow,
    edges: &[ImplEdge],
    signatures: &[Signature],
    prefix: &str,
    root: &Path,
) -> (Vec<String>, Vec<String>) {
    let op = s2_op_join(claim, edges, prefix);
    let (op_finding, op_unjoinable) = (s2_op_finding(op, claim), s2_op_unjoinable(op, claim));
    let (noun_finding, noun_unjoinable) = s2_noun_lines(claim, op, edges, signatures, root);
    (op_finding.into_iter().chain(noun_finding).collect(), op_unjoinable.into_iter().chain(noun_unjoinable).collect())
}

/// One crate's S2-op and S2-noun findings and unjoinable lines, over its own
/// claims and edges.
fn outcome_of(project: &Project, crate_: &shape_report::Crate) -> Result<Outcome, String> {
    let root = project.root()?;
    let prefix = crate_module_prefix(&crate_.name);
    let (impls, claims) = parse_dump_lines(&dump(project, &crate_.name)?);
    let signatures = lid_rs_shape::signatures(&crate_.root);
    let edges: Vec<ImplEdge> = impls.into_iter().filter(|edge| owned_by_crate(&edge.spec, &prefix)).collect();
    let per_claim: Vec<(Vec<String>, Vec<String>)> = claims
        .iter()
        .filter(|claim| owned_by_crate(&claim.name, &prefix))
        .map(|claim| s2_lines_for(claim, &edges, &signatures, &prefix, &root))
        .collect();
    Ok(Outcome {
        s2: per_claim.iter().flat_map(|(findings, _)| findings).cloned().collect(),
        unjoinable: per_claim.into_iter().flat_map(|(_, lines)| lines).collect(),
    })
}

/// Runs S2 over every library member, prints every line, and answers
/// [`conform_status`].
fn report(project: &Project) -> Result<(), String> {
    let config = config_of(project)?;
    let outcomes = shape_report::crates_of(project)
        .iter()
        .map(|member| outcome_of(project, member))
        .collect::<Result<Vec<Outcome>, String>>()?;
    outcomes
        .iter()
        .flat_map(|outcome| outcome.s2.iter().chain(&outcome.unjoinable))
        .for_each(|line| println!("{line}"));
    conform_status(config.level, outcomes.iter().map(|outcome| outcome.s2.len()).sum())
}

/// The run's exit status: a refusal naming the total only at deny with any
/// S2 finding.
#[implements(
    spec::FindingsAtWarnNeverFailTheRun,
    spec::FindingsAtDenyWithZeroTotalAnswerOk,
    spec::FindingsAtDenyFailNamingTheTotal
)]
fn conform_status(level: Level, s2_total: usize) -> Result<(), String> {
    if level == Level::Deny && s2_total > 0 {
        Err(format!("{s2_total} S2 findings at conformance level deny"))
    } else {
        Ok(())
    }
}

/// Accepts only the empty argument list, refusing any other by its first
/// argument's name.
#[implements(spec::AnyArgumentIsRejectedByName)]
fn no_arguments(args: &[String]) -> Result<(), String> {
    match args {
        [] => Ok(()),
        [flag, ..] => Err(format!("unknown argument `{flag}` for conform; it takes none")),
    }
}

/// Runs `conform` for the project the current directory belongs to; any
/// argument is rejected by name.
#[implements(spec::AnyArgumentIsRejectedByName)]
pub fn run(args: &[String]) -> Result<(), String> {
    no_arguments(args)?;
    let project = Project::load()?;
    report(&project)
}

#[cfg(test)]
mod tests {
    //! One validation per claim of `spec.rs`.
    //!
    //! Nothing here spawns a process or touches the filesystem: every edge,
    //! claim row and signature is written by hand, every dump is a literal
    //! string, and every signature's file lies under the synthetic root
    //! `/ws`, so the join is exercised on rebasing alone.
    //!
    //! Every expectation is a literal, and each fixture varies the dimension
    //! its claim is about: an edge citing another claim beside one citing the
    //! claim, a signature matching on the file but not the name and on the name
    //! but not the file, a type token that holds the noun only as a substring,
    //! and both levels at a zero and a nonzero total.
    //!
    //! For S2-op: an actor rooted at `crate::` and one that is not, a method's
    //! capitalised owner segment and a lower-case module before the function,
    //! an actor its own edge matches and one no edge matches, an edge citing
    //! another claim whose item equals the actor, a match in another crate, a
    //! derive-shaped actor whose citing edges all lie in another crate, and an
    //! empty actor. For S2-noun: the subject in a parameter and only as a
    //! substring of one, the subject through a `self` receiver's owner, `Self`
    //! at a later position, a subject absent from every parameter, a
    //! variant-shaped subject and one that is not, an empty subject, the
    //! fallback with and without a satisfying implementer, an actor edge that
    //! joins no single signature, and an actor that matched no edge.

    use std::path::PathBuf;

    use lid_rs::validates;
    use serde_json::json;

    use super::*;

    // ---- Fixtures ----------------------------------------------------------------

    /// The synthetic workspace root every signature below is read under.
    const ROOT: &str = "/ws";
    /// The module prefix of the synthetic crate `app`, every claim below being
    /// rooted at it.
    const PREFIX: &str = "app";
    /// The workspace-relative file the `login` implementer is cited from.
    const FILE: &str = "app/src/auth/mod.rs";
    /// A second workspace-relative file.
    const OTHER_FILE: &str = "app/src/store/mod.rs";
    /// A file of the companion crate `app-macros`, whose items are rooted at
    /// `app_macros`, not at [`PREFIX`].
    const MACRO_FILE: &str = "app-macros/src/lib.rs";
    /// The claim most fixtures are about.
    const REJECTS: &str = "app::auth::spec::Rejects";
    /// A second claim of the same crate, cited by edges that must not count.
    const KEEPS: &str = "app::store::spec::Keeps";
    /// An actor naming the `login` implementer, by its full link path.
    const LOGIN: &str = "crate::auth::login";
    /// A subject naming a noun type, by its full link path.
    const CREDENTIALS: &str = "crate::auth::Credentials";

    /// The synthetic workspace root, as a path.
    fn root() -> &'static Path {
        Path::new(ROOT)
    }

    /// A claim row with that name, actor and subject.
    fn claim(name: &str, actor: &str, subject: &str) -> ClaimRow {
        ClaimRow { name: name.to_string(), actor: actor.to_string(), subject: subject.to_string() }
    }

    /// An edge citing `spec` from `item`, declared in the workspace-relative
    /// `file`.
    fn edge(spec: &str, item: &str, file: &str) -> ImplEdge {
        ImplEdge { spec: spec.to_string(), item: item.to_string(), file: file.to_string() }
    }

    /// The signature of `function`, read from the workspace-relative `file`
    /// under [`ROOT`], with those parameter types.
    fn signature(file: &str, function: &str, parameters: &[&str]) -> Signature {
        Signature {
            file: root().join(file),
            function: function.to_string(),
            parameters: strings(parameters),
            returns: None,
            owner: None,
        }
    }

    /// The signature of `function`, a method of `owner` — written as `syn`'s
    /// printer spaces it — read from the workspace-relative `file` under
    /// [`ROOT`], with those parameter types, a receiver's among them.
    fn method(file: &str, owner: &str, function: &str, parameters: &[&str]) -> Signature {
        Signature { owner: Some(owner.to_string()), ..signature(file, function, parameters) }
    }

    /// Owned copies of `values`.
    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(ToString::to_string).collect()
    }

    /// The entries of a JSON object written as a fixture.
    fn object(value: &Value) -> Map<String, Value> {
        value.as_object().cloned().unwrap_or_default()
    }

    // ---- The subcommand takes no argument -----------------------------------------

    #[test]
    #[validates(spec::AnyArgumentIsRejectedByName)]
    fn any_argument_is_rejected_by_name() {
        let one = run(&strings(&["--verbose"])).expect_err("an argument is refused");
        let two = run(&strings(&["--first", "--second"])).expect_err("arguments are refused");
        assert!(one.contains("--verbose"), "the refusal names the argument: {one}");
        assert!(two.contains("--first"), "the refusal names the first argument: {two}");
        assert_eq!(no_arguments(&[]), Ok(()), "the empty list is accepted");
    }

    // ---- Configuration: the `conformance` node ------------------------------------

    #[test]
    #[validates(spec::AnAbsentConformanceNodeIsAnEmptyTable)]
    fn an_absent_conformance_node_is_an_empty_table() {
        assert_eq!(table_of(None), Ok(Map::new()));
    }

    #[test]
    #[validates(spec::APresentConformanceObjectIsCarriedUnchanged)]
    fn a_present_conformance_object_is_carried_unchanged() {
        let written = json!({"level": "deny", "aliases": {"Account": "Customer"}});
        let unknown = json!({"unknown": 7});
        assert_eq!(table_of(Some(written.clone())), Ok(object(&written)));
        assert_eq!(table_of(Some(unknown.clone())), Ok(object(&unknown)));
    }

    #[test]
    #[validates(spec::AConformanceNodeThatIsNotATableIsRefusedNamingIt)]
    fn a_conformance_node_that_is_not_a_table_is_refused_naming_it() {
        for node in [json!("strict"), json!([1, 2]), json!(7), json!(true)] {
            let refused = table_of(Some(node.clone())).expect_err("a node that is not a table is refused");
            assert!(refused.contains("conformance"), "{node}: {refused}");
        }
    }

    // ---- Configuration: `level` ---------------------------------------------------

    #[test]
    #[validates(spec::AnAbsentLevelIsWarn)]
    fn an_absent_level_is_warn() {
        assert_eq!(level_of(None), Ok(Level::Warn));
        assert_eq!(level_of(Some(&json!("deny"))), Ok(Level::Deny), "a present value is read, not defaulted");
    }

    #[test]
    #[validates(spec::TheStringWarnIsReadAsWarn)]
    fn the_string_warn_is_read_as_warn() {
        assert_eq!(level_spelled(&json!("warn")), Ok(Level::Warn));
    }

    #[test]
    #[validates(spec::TheStringDenyIsReadAsDeny)]
    fn the_string_deny_is_read_as_deny() {
        assert_eq!(level_spelled(&json!("deny")), Ok(Level::Deny));
    }

    #[test]
    #[validates(spec::AnyOtherLevelIsRefusedNamingIt)]
    fn any_other_level_is_refused_naming_it() {
        for (value, written) in [(json!("denny"), "denny"), (json!("Deny"), "Deny"), (json!(42), "42"), (json!(false), "false")] {
            let refused = level_spelled(&value).expect_err("any other level is refused");
            assert!(refused.contains(written), "{value}: {refused}");
        }
    }

    // ---- The dump: its two line kinds ---------------------------------------------

    #[test]
    #[validates(spec::AnImplLineParsesItsThreeFields)]
    fn an_impl_line_parses_its_three_fields() {
        let output = "LID-DUMP\tIMPL\tapp::auth::spec::Rejects\tapp::auth::login\tapp/src/auth/mod.rs\n\
                      LID-DUMP\tIMPL\tapp::store::spec::Keeps\tapp::store::save\tapp/src/store/mod.rs\n";
        assert_eq!(
            parse_dump_lines(output),
            (vec![edge(REJECTS, "app::auth::login", FILE), edge(KEEPS, "app::store::save", OTHER_FILE)], Vec::new()),
        );
    }

    #[test]
    #[validates(spec::AClaimLineParsesItsNameActorAndSubject)]
    fn a_claim_line_parses_its_name_actor_and_subject() {
        let output = "LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::Password\tcrate::auth::login\tcrate::auth::Credentials\n\
                      LID-DUMP\tCLAIM\tapp::store::spec::Keeps\tsave\tcrate::store::Record\tcrate::store::Store::save\tcrate::store::Store\t-> Result<(), String>\n\
                      LID-DUMP\tCLAIM\tapp::store::spec::Answers\tanswer\t\t\t\t-> Option<{object}>\t-> Result<{object}, _>\n";
        assert_eq!(
            parse_dump_lines(output),
            (
                Vec::new(),
                vec![
                    claim(REJECTS, LOGIN, CREDENTIALS),
                    claim(KEEPS, "crate::store::Store::save", "crate::store::Store"),
                    claim("app::store::spec::Answers", "", ""),
                ],
            ),
        );
    }

    #[test]
    #[validates(spec::AClaimLineTooShortToCarryActorAndSubjectIsIgnored)]
    fn a_claim_line_too_short_to_carry_actor_and_subject_is_ignored() {
        assert_eq!(
            [
                claim_row_in("LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::Password"),
                claim_row_in("LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::Password\t-> Result<(), String>"),
                claim_row_in("LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::Password\tcrate::auth::login\tcrate::auth::Credentials"),
            ],
            [None, None, Some(claim(REJECTS, LOGIN, CREDENTIALS))],
        );
    }

    #[test]
    #[validates(spec::ALineOfNeitherKindIsIgnored)]
    fn a_line_of_neither_kind_is_ignored() {
        let output = "running 1 test\n\
                      LID-DUMP\tSPEC\tapp::auth::spec::Rejects\tapp/src/auth/spec.rs\t12\n\
                      LID-DUMP\tIMPL\tapp::auth::spec::Rejects\tapp::auth::login\tapp/src/auth/mod.rs\n\
                      LID-DUMP\tVALID\tapp::store::spec::Keeps\tapp::store::tests::keeps\tapp/src/store/mod.rs\n\
                      LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::Credentials\tcrate::auth::login\tcrate::auth::Credentials\n\
                      LID-DUMP\tIMPL\tapp::auth::spec::Rejects\tapp::auth::login\n\
                      LID-DUMP\tIMPL\tapp::auth::spec::Rejects\tapp::auth::login\tapp/src/auth/mod.rs\textra\n\
                      LID-DUMP\tCLAIM\tapp::store::spec::Keeps\tfail\n\
                      \n\
                      test intent_graph::registry_dump_for_tooling ... ok\n";
        assert_eq!(
            parse_dump_lines(output),
            (vec![edge(REJECTS, "app::auth::login", FILE)], vec![claim(REJECTS, LOGIN, CREDENTIALS)]),
        );
    }

    // ---- Crate scope --------------------------------------------------------------

    #[test]
    #[validates(spec::ANameIsOwnedByACrateOnlyPastItsOwnDoubleColon)]
    fn a_name_is_owned_by_a_crate_only_past_its_own_double_colon() {
        assert_eq!(
            [
                owned_by_crate("cargo_lid_rs::conform::run", "cargo_lid_rs"),
                owned_by_crate("cargo_lid_rs_extra::x", "cargo_lid_rs"),
                owned_by_crate("cargo_lid_rs", "cargo_lid_rs"),
                owned_by_crate("cargo_lid_rs:x", "cargo_lid_rs"),
                owned_by_crate("lid_rs::graph::x", "cargo_lid_rs"),
                owned_by_crate("lid_rs::graph::x", "lid_rs"),
            ],
            [true, false, false, false, false, true],
        );
    }

    #[test]
    #[validates(spec::PackageHyphensBecomeUnderscores)]
    fn package_hyphens_become_underscores() {
        assert_eq!(
            [crate_module_prefix("cargo-lid-rs"), crate_module_prefix("lid_rs"), crate_module_prefix("a--b")],
            ["cargo_lid_rs", "lid_rs", "a__b"],
        );
    }

    #[test]
    #[validates(spec::TheLastSegmentOfAPathIsAfterItsFinalDoubleColon)]
    fn the_last_segment_of_a_path_is_after_its_final_double_colon() {
        assert_eq!(
            [last_segment(CREDENTIALS), last_segment("classify"), last_segment("a::b::c::run")],
            ["Credentials", "classify", "run"],
        );
    }

    #[test]
    #[validates(spec::ASignaturesFileIsRebasedAgainstTheWorkspaceRoot)]
    fn a_signatures_file_is_rebased_against_the_workspace_root() {
        let file = Path::new("/ws/app/src/lib.rs");
        assert_eq!(rebased(file, Path::new("/ws")), "app/src/lib.rs");
        assert_eq!(rebased(file, Path::new("/ws/app")), "src/lib.rs");
    }

    // ---- The join -----------------------------------------------------------------

    #[test]
    #[validates(spec::AUniqueSignatureMatchJoinsTheEdge)]
    fn a_unique_signature_match_joins_the_edge() {
        let cited = edge(REJECTS, "app::auth::login", FILE);
        let signatures = [
            signature(OTHER_FILE, "login", &[]),
            signature(FILE, "login", &["&Credentials"]),
            signature(FILE, "logout", &[]),
        ];
        assert_eq!(join_for(&cited, &signatures, root()), Join::One(&signatures[1]));
    }

    #[test]
    #[validates(spec::ZeroMatchesAnswerJoinZero)]
    fn zero_matches_answer_join_zero() {
        let cited = edge(REJECTS, "app::auth::login", FILE);
        let outside = Signature { file: PathBuf::from("/elsewhere/app/src/auth/mod.rs"), ..signature(FILE, "login", &[]) };
        let signatures = [signature(OTHER_FILE, "login", &[]), signature(FILE, "logout", &[]), outside];
        assert_eq!(join_for(&cited, &signatures, root()), Join::Zero);
        assert_eq!(join_for(&cited, &[], root()), Join::Zero);
    }

    #[test]
    #[validates(spec::SeveralMatchesAnswerJoinManyCarryingTheCount)]
    fn several_matches_answer_join_many_carrying_the_count() {
        let cited = edge(REJECTS, "app::auth::login", FILE);
        let two = [signature(FILE, "login", &[]), signature(OTHER_FILE, "login", &[]), signature(FILE, "login", &["&Credentials"])];
        let three = [signature(FILE, "login", &[]), signature(FILE, "login", &["u32"]), signature(FILE, "login", &["&Credentials"])];
        assert_eq!(join_for(&cited, &two, root()), Join::Many(2));
        assert_eq!(join_for(&cited, &three, root()), Join::Many(3));
    }

    #[test]
    #[validates(spec::AZeroOrMultipleJoinIsReportedNotChecked)]
    fn a_zero_or_multiple_join_is_reported_not_checked() {
        let row = claim(REJECTS, LOGIN, CREDENTIALS);
        let cited = edge(REJECTS, "app::auth::login", FILE);
        let joined = signature(FILE, "login", &["&Credentials"]);
        assert_eq!(
            join_outcome(Join::Zero, &row, &cited),
            JoinOutcome::Unjoinable("app::auth::spec::Rejects: app::auth::login matches no signature".to_string()),
        );
        assert_eq!(
            join_outcome(Join::Many(2), &row, &cited),
            JoinOutcome::Unjoinable("app::auth::spec::Rejects: app::auth::login matches 2 signatures, ambiguous".to_string()),
        );
        assert_eq!(join_outcome(Join::One(&joined), &row, &cited), JoinOutcome::Signature(&joined));
    }

    #[test]
    #[validates(spec::AZeroMatchNamesTheClaimAndEdgeVerbatim)]
    fn a_zero_match_names_the_claim_and_edge_verbatim() {
        assert_eq!(
            unjoinable_zero(&claim(REJECTS, LOGIN, CREDENTIALS), &edge(REJECTS, "app::auth::login", FILE)),
            JoinOutcome::Unjoinable("app::auth::spec::Rejects: app::auth::login matches no signature".to_string()),
        );
        assert_eq!(
            unjoinable_zero(&claim(KEEPS, "", ""), &edge(KEEPS, "app::store::save", OTHER_FILE)),
            JoinOutcome::Unjoinable("app::store::spec::Keeps: app::store::save matches no signature".to_string()),
        );
    }

    #[test]
    #[validates(spec::AMultipleMatchNamesTheClaimEdgeAndCountVerbatim)]
    fn a_multiple_match_names_the_claim_edge_and_count_verbatim() {
        assert_eq!(
            unjoinable_many(&claim(REJECTS, LOGIN, CREDENTIALS), &edge(REJECTS, "app::auth::login", FILE), 2),
            JoinOutcome::Unjoinable("app::auth::spec::Rejects: app::auth::login matches 2 signatures, ambiguous".to_string()),
        );
        assert_eq!(
            unjoinable_many(&claim(KEEPS, "", ""), &edge(KEEPS, "app::store::save", OTHER_FILE), 7),
            JoinOutcome::Unjoinable("app::store::spec::Keeps: app::store::save matches 7 signatures, ambiguous".to_string()),
        );
    }

    #[test]
    #[validates(spec::OnlyAnUnjoinableOutcomeBecomesAReportLine)]
    fn only_an_unjoinable_outcome_becomes_a_report_line() {
        let line = "app::auth::spec::Rejects: app::auth::login matches no signature";
        let joined = signature(FILE, "login", &[]);
        assert_eq!(unjoinable_line_of(&JoinOutcome::Unjoinable(line.to_string())), Some(line.to_string()));
        assert_eq!(unjoinable_line_of(&JoinOutcome::Signature(&joined)), None);
    }

    // ---- Edges are scoped to the claim they cite ----------------------------------

    #[test]
    #[validates(spec::AnEdgeJoinsForAClaimOnlyWhenItCitesThatClaim)]
    fn an_edge_joins_for_a_claim_only_when_it_cites_that_claim() {
        let row = claim(REJECTS, LOGIN, CREDENTIALS);
        assert_eq!(
            [
                cites_claim(&edge(REJECTS, "app::auth::login", FILE), &row),
                cites_claim(&edge(KEEPS, "app::auth::login", FILE), &row),
                cites_claim(&edge(KEEPS, REJECTS, FILE), &row),
            ],
            [true, false, false],
        );
    }

    // ---- What a subject names -----------------------------------------------------

    #[test]
    #[validates(spec::AWholeTokenMatchIsRequiredNotASubstring)]
    fn a_whole_token_match_is_required_not_a_substring() {
        assert_eq!(
            [
                contains_noun("&Credentials", "Credentials"),
                contains_noun("Option<&mut crate::auth::Credentials>", "Credentials"),
                contains_noun("CredentialsStore", "Credentials"),
                contains_noun("&[Credentials_v2]", "Credentials"),
                contains_noun("Credential", "Credentials"),
                contains_noun("HashMap<u32, Credentials>", "Credentials"),
            ],
            [true, true, false, false, false, true],
        );
    }

    #[test]
    #[validates(spec::ASubjectInAParameterSatisfies)]
    fn a_subject_in_a_parameter_satisfies() {
        assert_eq!(
            [
                subject_satisfied_by(&signature(FILE, "login", &["&Credentials"]), "Credentials"),
                subject_satisfied_by(&signature(FILE, "login", &["u32", "Option<Credentials>"]), "Credentials"),
                subject_satisfied_by(&signature(FILE, "login", &["&CredentialsStore", "u32"]), "Credentials"),
            ],
            [true, true, false],
        );
    }

    #[test]
    #[validates(spec::ASubjectAbsentFromEveryParameterAnswersFalse)]
    fn a_subject_absent_from_every_parameter_answers_false() {
        assert_eq!(
            [
                parameters_carry_noun(&signature(FILE, "login", &[]), "Credentials"),
                parameters_carry_noun(&signature(FILE, "login", &["u32", "&str"]), "Credentials"),
                parameters_carry_noun(&method(FILE, "Credentials", "check", &["& Self", "u32"]), "Credentials"),
                parameters_carry_noun(&signature(FILE, "login", &["u32", "&Credentials"]), "Credentials"),
            ],
            [false, false, false, true],
        );
    }

    #[test]
    #[validates(spec::SelfReceiverWithMatchingOwnerSatisfies)]
    fn self_receiver_with_matching_owner_satisfies() {
        // A receiver taken by value and a first parameter typed `Self` on a
        // function with no receiver both read `Self` at position one: the
        // second fixture is either, and satisfies as either.
        assert_eq!(
            [
                owner_satisfies(&method(FILE, "Credentials", "check", &["& Self", "u32"]), "Credentials"),
                owner_satisfies(&method(FILE, "crate :: auth :: Credentials", "into_token", &["Self"]), "Credentials"),
                owner_satisfies(&method(FILE, "Credentials < 'a >", "rotate", &["& mut Self"]), "Credentials"),
                owner_satisfies(&method(FILE, "Credentials", "merge", &["u32", "Self"]), "Credentials"),
                owner_satisfies(&method(FILE, "Store", "check", &["& Self", "u32"]), "Credentials"),
            ],
            [true, true, true, false, false],
        );
    }

    #[test]
    #[validates(spec::SelfAtALaterPositionDoesNotSatisfy)]
    fn self_at_a_later_position_does_not_satisfy() {
        assert_eq!(
            [
                receiver_is_self(&method(FILE, "Credentials", "merge", &["u32", "Self"])),
                receiver_is_self(&method(FILE, "Credentials", "merge", &["&Credentials", "& Self"])),
                receiver_is_self(&method(FILE, "Credentials", "merge", &["&SelfRef", "Self"])),
                receiver_is_self(&method(FILE, "Credentials", "merge", &["& Self", "Self"])),
            ],
            [false, false, false, true],
        );
    }

    #[test]
    #[validates(spec::AnOwnersWhitespaceAndGenericsAreStrippedBeforeComparing)]
    fn an_owners_whitespace_and_generics_are_stripped_before_comparing() {
        assert_eq!(
            [
                normalized_owner("Report"),
                normalized_owner("Returned < 'a >"),
                normalized_owner("crate :: m :: Foo"),
                normalized_owner("crate :: m :: Wrapper < crate :: n :: Inner >"),
            ],
            ["Report", "Returned", "Foo", "Wrapper"],
        );
    }

    #[test]
    #[validates(spec::AVariantShapedSubjectNamesItsOwningEnum)]
    fn a_variant_shaped_subject_names_its_owning_enum() {
        assert_eq!(
            [subject_noun("crate::conformance::Level::Warn"), subject_noun("crate::auth::Outcome::Rejected")],
            ["Level", "Outcome"],
        );
    }

    #[test]
    #[validates(spec::ANonVariantSubjectNamesItsOwnLastSegment)]
    fn a_non_variant_subject_names_its_own_last_segment() {
        assert_eq!(
            [subject_noun(CREDENTIALS), subject_noun("Credentials"), subject_noun("crate::store::Store::save")],
            ["Credentials", "Credentials", "save"],
        );
    }

    // ---- The actor, in the form an edge's item takes ------------------------------

    #[test]
    #[validates(spec::ALeadingCrateBecomesTheClaimsOwnCrate)]
    fn a_leading_crate_becomes_the_claims_own_crate() {
        assert_eq!(
            [crate_rooted_actor(LOGIN, PREFIX), crate_rooted_actor("crate::project::Project::setting_node", "cargo_lid_rs")],
            ["app::auth::login", "cargo_lid_rs::project::Project::setting_node"],
        );
    }

    #[test]
    #[validates(spec::ANonCrateRootedActorIsUnchanged)]
    fn a_non_crate_rooted_actor_is_unchanged() {
        assert_eq!(
            [
                crate_rooted_actor("app_macros::expand::rejects", PREFIX),
                crate_rooted_actor("crates::auth::login", PREFIX),
                crate_rooted_actor("app::crate::login", PREFIX),
            ],
            ["app_macros::expand::rejects", "crates::auth::login", "app::crate::login"],
        );
    }

    #[test]
    #[validates(spec::AMethodActorsCapitalisedOwnerSegmentIsDropped)]
    fn a_method_actors_capitalised_owner_segment_is_dropped() {
        assert_eq!(
            [
                without_method_owner("cargo_lid_rs::project::Project::setting_node"),
                without_method_owner("app::mutants::GroupOutcome::is_vacuous"),
            ],
            ["cargo_lid_rs::project::setting_node", "app::mutants::is_vacuous"],
        );
    }

    #[test]
    #[validates(spec::ALowerCaseSecondToLastSegmentIsUnchanged)]
    fn a_lower_case_second_to_last_segment_is_unchanged() {
        assert_eq!(
            [
                without_method_owner("app::mutants::is_vacuous"),
                without_method_owner("app::auth::Credentials"),
                without_method_owner("app::Outer::inner::run"),
            ],
            ["app::mutants::is_vacuous", "app::auth::Credentials", "app::Outer::inner::run"],
        );
    }

    #[test]
    #[validates(spec::TheResolvedActorIsMethodOwnerStrippedThenCrateRooted)]
    fn the_resolved_actor_is_method_owner_stripped_then_crate_rooted() {
        // The last fixture is the one input the two compositions answer
        // differently: `crate::run` under the capitalised prefix `App`.
        // Stripped first, `crate` is lower-case and stays, then becomes `App`;
        // rooted first, `App` would then be dropped as a method's owner.
        assert_eq!(
            [
                resolved_actor("crate::project::Project::setting_node", "cargo_lid_rs"),
                resolved_actor(LOGIN, PREFIX),
                resolved_actor("app_macros::expand::Rejects::derive", PREFIX),
                resolved_actor("crate::run", "App"),
            ],
            ["cargo_lid_rs::project::setting_node", "app::auth::login", "app_macros::expand::derive", "App::run"],
        );
    }

    // ---- S2-op: the actor among the claim's own citing edges ----------------------

    #[test]
    #[validates(spec::AFoundEdgeIsMatched)]
    fn a_found_edge_is_matched() {
        let login = edge(REJECTS, "app::auth::login", FILE);
        let check = edge(REJECTS, "app::auth::check", FILE);
        let derive = edge(REJECTS, "app_macros::outcome::derive", MACRO_FILE);
        assert_eq!(actor_join(&[&check, &login], Some(&login)), ActorJoin::Matched(&login));
        assert_eq!(actor_join(&[], Some(&derive)), ActorJoin::Matched(&derive));
    }

    #[test]
    #[validates(spec::NoInCrateEdgeIsUnjoinableForS2Op)]
    fn no_in_crate_edge_is_unjoinable_for_s2_op() {
        assert_eq!(actor_join(&[], None), ActorJoin::NoInCrateEdge);
    }

    #[test]
    #[validates(spec::AnUnmatchedInCrateEdgeFailsS2Op)]
    fn an_unmatched_in_crate_edge_fails_s2_op() {
        let login = edge(REJECTS, "app::auth::login", FILE);
        let check = edge(REJECTS, "app::auth::check", FILE);
        assert_eq!(actor_join(&[&check], None), ActorJoin::Unmatched);
        assert_eq!(actor_join(&[&check, &login], None), ActorJoin::Unmatched);
    }

    #[test]
    #[validates(spec::AnEmptyActorHasNoS2OpLine)]
    fn an_empty_actor_has_no_s2_op_line() {
        let edges = [edge(REJECTS, "app::auth::login", FILE), edge(REJECTS, "app::auth::check", FILE)];
        assert_eq!(s2_op_join(&claim(REJECTS, "", CREDENTIALS), &edges, PREFIX), None);
        assert_eq!(s2_op_join(&claim(REJECTS, LOGIN, CREDENTIALS), &edges, PREFIX), Some(ActorJoin::Matched(&edges[0])));
    }

    #[test]
    #[validates(spec::AnEdgeCitingAnotherClaimNeverMatchesForThisClaim)]
    fn an_edge_citing_another_claim_never_matches_for_this_claim() {
        let edges = [edge(KEEPS, "app::auth::login", FILE), edge(REJECTS, "app::auth::check", FILE)];
        assert_eq!(s2_op_join(&claim(REJECTS, LOGIN, CREDENTIALS), &edges, PREFIX), Some(ActorJoin::Unmatched));
        assert_eq!(s2_op_join(&claim(KEEPS, LOGIN, ""), &edges, PREFIX), Some(ActorJoin::Matched(&edges[0])));
    }

    #[test]
    #[validates(spec::S2OpComparesTheActorInItsResolvedForm)]
    fn s2_op_compares_the_actor_in_its_resolved_form() {
        let edges = [
            edge(REJECTS, "app::auth::check", FILE),
            edge(REJECTS, "app::auth::login", FILE),
            edge(KEEPS, "app::store::save", OTHER_FILE),
        ];
        let as_written = [edge(REJECTS, LOGIN, FILE), edge(REJECTS, "app::auth::check", FILE)];
        assert_eq!(s2_op_join(&claim(REJECTS, LOGIN, CREDENTIALS), &edges, PREFIX), Some(ActorJoin::Matched(&edges[1])));
        assert_eq!(
            s2_op_join(&claim(KEEPS, "crate::store::Store::save", "crate::store::Store"), &edges, PREFIX),
            Some(ActorJoin::Matched(&edges[2])),
        );
        assert_eq!(s2_op_join(&claim(REJECTS, LOGIN, CREDENTIALS), &as_written, PREFIX), Some(ActorJoin::Unmatched));
    }

    #[test]
    #[validates(spec::AMatchInAnotherCrateStillMatches)]
    fn a_match_in_another_crate_still_matches() {
        let actor = "app_macros::expand::rejects";
        let alone = [edge(REJECTS, actor, MACRO_FILE)];
        let beside_an_in_crate_edge = [edge(REJECTS, "app::auth::check", FILE), edge(REJECTS, actor, MACRO_FILE)];
        assert_eq!(s2_op_join(&claim(REJECTS, actor, CREDENTIALS), &alone, PREFIX), Some(ActorJoin::Matched(&alone[0])));
        assert_eq!(
            s2_op_join(&claim(REJECTS, actor, CREDENTIALS), &beside_an_in_crate_edge, PREFIX),
            Some(ActorJoin::Matched(&beside_an_in_crate_edge[1])),
        );
    }

    #[test]
    #[validates(spec::TheInCrateTestOnlySplitsUnjoinableFromFinding)]
    fn the_in_crate_test_only_splits_unjoinable_from_finding() {
        let row = claim(REJECTS, "crate::Outcome", CREDENTIALS);
        let only_elsewhere = [edge(REJECTS, "app_macros::outcome::derive", MACRO_FILE), edge(KEEPS, "app::store::save", OTHER_FILE)];
        let one_in_crate = [edge(REJECTS, "app_macros::outcome::derive", MACRO_FILE), edge(REJECTS, "app::auth::check", FILE)];
        assert_eq!(s2_op_join(&row, &only_elsewhere, PREFIX), Some(ActorJoin::NoInCrateEdge));
        assert_eq!(s2_op_join(&row, &one_in_crate, PREFIX), Some(ActorJoin::Unmatched));
    }

    #[test]
    #[validates(spec::OnlyAMatchedActorJoinAnswersItsEdge)]
    fn only_a_matched_actor_join_answers_its_edge() {
        let cited = edge(REJECTS, "app::auth::login", FILE);
        assert_eq!(
            [
                s2_op_matched(Some(ActorJoin::Matched(&cited))),
                s2_op_matched(Some(ActorJoin::Unmatched)),
                s2_op_matched(Some(ActorJoin::NoInCrateEdge)),
                s2_op_matched(None),
            ],
            [Some(&cited), None, None, None],
        );
    }

    #[test]
    #[validates(spec::OnlyAnUnmatchedActorBecomesAnS2OpFinding)]
    fn only_an_unmatched_actor_becomes_an_s2_op_finding() {
        let row = claim(REJECTS, LOGIN, CREDENTIALS);
        let cited = edge(REJECTS, "app::auth::login", FILE);
        assert_eq!(
            [
                s2_op_finding(Some(ActorJoin::Unmatched), &row),
                s2_op_finding(Some(ActorJoin::NoInCrateEdge), &row),
                s2_op_finding(Some(ActorJoin::Matched(&cited)), &row),
                s2_op_finding(None, &row),
            ],
            [Some("app::auth::spec::Rejects: S2-op: the actor crate::auth::login does not cite the claim".to_string()), None, None, None],
        );
    }

    #[test]
    #[validates(spec::NoInCrateEdgeBecomesAnS2OpUnjoinableLine)]
    fn no_in_crate_edge_becomes_an_s2_op_unjoinable_line() {
        let row = claim(REJECTS, "crate::Outcome", CREDENTIALS);
        let cited = edge(REJECTS, "app_macros::outcome::derive", MACRO_FILE);
        assert_eq!(
            [
                s2_op_unjoinable(Some(ActorJoin::Unmatched), &row),
                s2_op_unjoinable(Some(ActorJoin::NoInCrateEdge), &row),
                s2_op_unjoinable(Some(ActorJoin::Matched(&cited)), &row),
                s2_op_unjoinable(None, &row),
            ],
            [
                None,
                Some("app::auth::spec::Rejects: S2-op: the actor crate::Outcome cannot be joined against any in-crate implementer".to_string()),
                None,
                None,
            ],
        );
    }

    #[test]
    #[validates(spec::AnS2OpFindingNamesTheClaimAndActorVerbatim)]
    fn an_s2_op_finding_names_the_claim_and_actor_verbatim() {
        assert_eq!(
            [
                s2_op_finding_text(&claim(REJECTS, LOGIN, CREDENTIALS)),
                s2_op_finding_text(&claim(KEEPS, "crate::store::Store::save", "crate::store::Store")),
            ],
            [
                "app::auth::spec::Rejects: S2-op: the actor crate::auth::login does not cite the claim",
                "app::store::spec::Keeps: S2-op: the actor crate::store::Store::save does not cite the claim",
            ],
        );
    }

    #[test]
    #[validates(spec::AnS2OpUnjoinableLineNamesTheClaimAndActorVerbatim)]
    fn an_s2_op_unjoinable_line_names_the_claim_and_actor_verbatim() {
        assert_eq!(
            [
                s2_op_unjoinable_text(&claim(REJECTS, "crate::Outcome", CREDENTIALS)),
                s2_op_unjoinable_text(&claim(KEEPS, "crate::validates", "")),
            ],
            [
                "app::auth::spec::Rejects: S2-op: the actor crate::Outcome cannot be joined against any in-crate implementer",
                "app::store::spec::Keeps: S2-op: the actor crate::validates cannot be joined against any in-crate implementer",
            ],
        );
    }

    // ---- S2-noun: the subject against the actor's own signature -------------------

    #[test]
    #[validates(spec::AnEmptySubjectHasNoS2NounLine)]
    fn an_empty_subject_has_no_s2_noun_line() {
        let edges = [edge(REJECTS, "app::auth::login", FILE)];
        let signatures = [signature(FILE, "logout", &["u32"])];
        assert_eq!(s2_noun_lines(&claim(REJECTS, "", ""), None, &edges, &signatures, root()), (None, Vec::new()));
        assert_eq!(
            s2_noun_lines(&claim(REJECTS, LOGIN, ""), Some(ActorJoin::Matched(&edges[0])), &edges, &signatures, root()),
            (None, Vec::new()),
        );
    }

    #[test]
    #[validates(spec::S2NounFallsBackWhenNoActor)]
    fn s2_noun_falls_back_when_no_actor() {
        let row = claim(REJECTS, "", CREDENTIALS);
        let unsatisfied = [edge(REJECTS, "app::auth::lookup", FILE), edge(REJECTS, "app::auth::logout", FILE)];
        let satisfied = [
            edge(REJECTS, "app::auth::lookup", FILE),
            edge(REJECTS, "app::auth::logout", FILE),
            edge(REJECTS, "app::auth::login", FILE),
        ];
        let signatures = [signature(FILE, "lookup", &["&CredentialsStore"]), signature(FILE, "login", &["&Credentials"])];
        let unjoinable = strings(&["app::auth::spec::Rejects: app::auth::logout matches no signature"]);
        assert_eq!(
            s2_noun_lines(&row, None, &unsatisfied, &signatures, root()),
            (
                Some(
                    "app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of its implementers' parameter or receiver types"
                        .to_string(),
                ),
                unjoinable.clone(),
            ),
        );
        assert_eq!(s2_noun_lines(&row, None, &satisfied, &signatures, root()), (None, unjoinable));
    }

    #[test]
    #[validates(spec::S2NounReadsTheMatchedEdgesSignatureWhenTheActorMatched)]
    fn s2_noun_reads_the_matched_edges_signature_when_the_actor_matched() {
        let edges = [
            edge(REJECTS, "app::auth::login", FILE),
            edge(REJECTS, "app::auth::lookup", FILE),
            edge(REJECTS, "app::auth::logout", FILE),
        ];
        let signatures = [signature(FILE, "login", &["u32"]), signature(FILE, "lookup", &["&Credentials"])];
        assert_eq!(
            s2_noun_lines(&claim(REJECTS, LOGIN, CREDENTIALS), Some(ActorJoin::Matched(&edges[0])), &edges, &signatures, root()),
            (
                Some(
                    "app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of crate::auth::login's parameter or receiver types"
                        .to_string(),
                ),
                Vec::new(),
            ),
        );
        let saves = [edge(KEEPS, "app::store::save", OTHER_FILE)];
        let receiver = [method(OTHER_FILE, "Store", "save", &["& Self", "Record"])];
        assert_eq!(
            s2_noun_lines(
                &claim(KEEPS, "crate::store::Store::save", "crate::store::Store"),
                Some(ActorJoin::Matched(&saves[0])),
                &saves,
                &receiver,
                root(),
            ),
            (None, Vec::new()),
        );
    }

    #[test]
    #[validates(spec::S2NounSkipsWhereS2OpMatchedNoEdge)]
    fn s2_noun_skips_where_s2_op_matched_no_edge() {
        let row = claim(REJECTS, LOGIN, CREDENTIALS);
        let edges = [edge(REJECTS, "app::auth::check", FILE), edge(REJECTS, "app::auth::logout", FILE)];
        let signatures = [signature(FILE, "check", &["u32"])];
        assert_eq!(s2_noun_lines(&row, Some(ActorJoin::Unmatched), &edges, &signatures, root()), (None, Vec::new()));
        assert_eq!(s2_noun_lines(&row, Some(ActorJoin::NoInCrateEdge), &edges, &signatures, root()), (None, Vec::new()));
    }

    #[test]
    #[validates(spec::AnUnjoinableActorEdgeReportsOnlyTheUnjoinableLine)]
    fn an_unjoinable_actor_edge_reports_only_the_unjoinable_line() {
        let row = claim(REJECTS, LOGIN, CREDENTIALS);
        let cited = edge(REJECTS, "app::auth::login", FILE);
        let ambiguous = [signature(FILE, "login", &["u32"]), signature(FILE, "login", &["&str"])];
        assert_eq!(
            s2_noun_via_actor(&row, &cited, &[signature(FILE, "logout", &["&Credentials"])], root()),
            (None, strings(&["app::auth::spec::Rejects: app::auth::login matches no signature"])),
        );
        assert_eq!(
            s2_noun_via_actor(&row, &cited, &ambiguous, root()),
            (None, strings(&["app::auth::spec::Rejects: app::auth::login matches 2 signatures, ambiguous"])),
        );
    }

    #[test]
    #[validates(spec::AnySatisfyingFallbackImplementerIsNoFinding)]
    fn any_satisfying_fallback_implementer_is_no_finding() {
        let denies = "app::conformance::spec::Denies";
        let conformance = "app/src/conformance/mod.rs";
        let edges = [
            edge(REJECTS, "app::auth::lookup", FILE),
            edge(REJECTS, "app::auth::login", FILE),
            edge(KEEPS, "app::store::save", OTHER_FILE),
            edge(denies, "app::conformance::conform_status", conformance),
        ];
        let signatures = [
            signature(FILE, "lookup", &["&CredentialsStore"]),
            signature(FILE, "login", &["&Credentials"]),
            method(OTHER_FILE, "Store < 'a >", "save", &["& Self", "Record"]),
            signature(conformance, "conform_status", &["Level", "usize"]),
        ];
        assert_eq!(s2_noun_fallback(&claim(REJECTS, "", CREDENTIALS), &edges, &signatures, root()), (None, Vec::new()));
        assert_eq!(s2_noun_fallback(&claim(KEEPS, "", "crate::store::Store"), &edges, &signatures, root()), (None, Vec::new()));
        assert_eq!(
            s2_noun_fallback(&claim(denies, "", "crate::conformance::Level::Deny"), &edges, &signatures, root()),
            (None, Vec::new()),
        );
    }

    #[test]
    #[validates(spec::NoSatisfyingFallbackImplementerIsOneFindingForTheClaim)]
    fn no_satisfying_fallback_implementer_is_one_finding_for_the_claim() {
        let finding = "app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of its implementers' parameter or receiver types";
        let row = claim(REJECTS, "", CREDENTIALS);
        let only_another_claims_edge_satisfies = [edge(REJECTS, "app::store::lookup", OTHER_FILE), edge(KEEPS, "app::auth::login", FILE)];
        let signatures = [signature(OTHER_FILE, "lookup", &["&CredentialsStore"]), signature(FILE, "login", &["&Credentials"])];
        assert_eq!(
            s2_noun_fallback(&row, &only_another_claims_edge_satisfies, &signatures, root()),
            (Some(finding.to_string()), Vec::new()),
        );
        let ambiguous = [signature(FILE, "login", &["&Credentials"]), signature(FILE, "login", &["Credentials"])];
        assert_eq!(
            s2_noun_fallback(&row, &[edge(REJECTS, "app::auth::login", FILE)], &ambiguous, root()),
            (
                Some(finding.to_string()),
                vec!["app::auth::spec::Rejects: app::auth::login matches 2 signatures, ambiguous".to_string()],
            ),
        );
    }

    #[test]
    #[validates(spec::TheFallbacksReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges)]
    fn the_fallbacks_report_lines_are_exactly_the_unjoinable_lines_of_the_claims_own_citing_edges() {
        let edges = [
            edge(REJECTS, "app::auth::logout", FILE),
            edge(REJECTS, "app::auth::login", FILE),
            edge(KEEPS, "app::store::save", OTHER_FILE),
            edge(REJECTS, "app::auth::check", FILE),
        ];
        let signatures = [
            signature(FILE, "login", &["&Credentials"]),
            signature(FILE, "check", &[]),
            signature(FILE, "check", &["u32"]),
        ];
        assert_eq!(
            s2_noun_fallback(&claim(REJECTS, "", CREDENTIALS), &edges, &signatures, root()).1,
            strings(&[
                "app::auth::spec::Rejects: app::auth::logout matches no signature",
                "app::auth::spec::Rejects: app::auth::check matches 2 signatures, ambiguous",
            ]),
        );
    }

    #[test]
    #[validates(spec::OnlyAnUnsatisfiedSubjectBecomesAnS2NounFinding)]
    fn only_an_unsatisfied_subject_becomes_an_s2_noun_finding() {
        let row = claim(REJECTS, LOGIN, CREDENTIALS);
        assert_eq!(
            [
                s2_noun_finding_line(true, &row, Some(LOGIN)),
                s2_noun_finding_line(false, &row, Some(LOGIN)),
                s2_noun_finding_line(true, &row, None),
                s2_noun_finding_line(false, &row, None),
            ],
            [
                None,
                Some("app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of crate::auth::login's parameter or receiver types".to_string()),
                None,
                Some("app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of its implementers' parameter or receiver types".to_string()),
            ],
        );
    }

    #[test]
    #[validates(spec::AnS2NounFindingNamesTheClaimAndSubjectVerbatim)]
    fn an_s2_noun_finding_names_the_claim_and_subject_verbatim() {
        let method_actor = "crate::store::Store::save";
        assert_eq!(
            [
                s2_noun_finding_text(&claim(REJECTS, LOGIN, CREDENTIALS), Some(LOGIN)),
                s2_noun_finding_text(&claim(REJECTS, LOGIN, CREDENTIALS), None),
                s2_noun_finding_text(&claim(KEEPS, method_actor, "crate::conformance::Level::Warn"), Some(method_actor)),
            ],
            [
                "app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of crate::auth::login's parameter or receiver types",
                "app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of its implementers' parameter or receiver types",
                "app::store::spec::Keeps: S2-noun: the subject crate::conformance::Level::Warn is in none of crate::store::Store::save's parameter or receiver types",
            ],
        );
    }

    // ---- S2-op and S2-noun together, per claim ------------------------------------

    #[test]
    #[validates(spec::S2LinesForCarriesEachHalfsFinding)]
    fn s2_lines_for_carries_each_halfs_finding() {
        // Each fixture is a claim for which exactly one half has a finding, and
        // the whole list is compared, so a composition that drops either half's
        // finding, or adds one neither half made, fails: an unmatched actor
        // (S2-op's finding alone), a matched actor whose signature lacks the
        // subject (S2-noun's alone), and no actor (S2-noun's fallback alone).
        let check = [edge(REJECTS, "app::auth::check", FILE)];
        let login = [edge(REJECTS, "app::auth::login", FILE)];
        let lookup = [edge(REJECTS, "app::auth::lookup", FILE)];
        let signatures = [
            signature(FILE, "check", &["u32"]),
            signature(FILE, "login", &["u32"]),
            signature(FILE, "lookup", &["&CredentialsStore"]),
        ];
        assert_eq!(
            s2_lines_for(&claim(REJECTS, LOGIN, CREDENTIALS), &check, &signatures, PREFIX, root()).0,
            strings(&["app::auth::spec::Rejects: S2-op: the actor crate::auth::login does not cite the claim"]),
        );
        assert_eq!(
            s2_lines_for(&claim(REJECTS, LOGIN, CREDENTIALS), &login, &signatures, PREFIX, root()).0,
            strings(&["app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of crate::auth::login's parameter or receiver types"]),
        );
        assert_eq!(
            s2_lines_for(&claim(REJECTS, "", CREDENTIALS), &lookup, &signatures, PREFIX, root()).0,
            strings(&["app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of its implementers' parameter or receiver types"]),
        );
    }

    #[test]
    #[validates(spec::S2LinesForCarriesEachHalfsUnjoinableLines)]
    fn s2_lines_for_carries_each_halfs_unjoinable_lines() {
        // Each fixture is a claim for which exactly one half has unjoinable
        // lines, and the whole list is compared, so a composition that drops
        // either half's lines, or adds one neither half made, fails: a
        // derive-shaped actor with no in-crate citing edge (S2-op's line
        // alone), a matched actor whose edge joins no signature (S2-noun's
        // alone), and no actor (S2-noun's fallback lines alone).
        let derive = [edge(REJECTS, "app_macros::outcome::derive", MACRO_FILE)];
        let login = [edge(REJECTS, "app::auth::login", FILE)];
        let fallback = [edge(REJECTS, "app::auth::logout", FILE), edge(REJECTS, "app::auth::check", FILE)];
        let signatures = [signature(FILE, "check", &[]), signature(FILE, "check", &["u32"])];
        assert_eq!(
            s2_lines_for(&claim(REJECTS, "crate::Outcome", CREDENTIALS), &derive, &signatures, PREFIX, root()).1,
            strings(&["app::auth::spec::Rejects: S2-op: the actor crate::Outcome cannot be joined against any in-crate implementer"]),
        );
        assert_eq!(
            s2_lines_for(&claim(REJECTS, LOGIN, CREDENTIALS), &login, &signatures, PREFIX, root()).1,
            strings(&["app::auth::spec::Rejects: app::auth::login matches no signature"]),
        );
        assert_eq!(
            s2_lines_for(&claim(REJECTS, "", CREDENTIALS), &fallback, &signatures, PREFIX, root()).1,
            strings(&[
                "app::auth::spec::Rejects: app::auth::logout matches no signature",
                "app::auth::spec::Rejects: app::auth::check matches 2 signatures, ambiguous",
            ]),
        );
    }

    // ---- The exit status ----------------------------------------------------------

    #[test]
    #[validates(spec::FindingsAtWarnNeverFailTheRun)]
    fn findings_at_warn_never_fail_the_run() {
        assert_eq!(
            [conform_status(Level::Warn, 0), conform_status(Level::Warn, 1), conform_status(Level::Warn, 9)],
            [Ok(()), Ok(()), Ok(())],
        );
    }

    #[test]
    #[validates(spec::FindingsAtDenyWithZeroTotalAnswerOk)]
    fn findings_at_deny_with_zero_total_answer_ok() {
        assert_eq!(conform_status(Level::Deny, 0), Ok(()));
    }

    #[test]
    #[validates(spec::FindingsAtDenyFailNamingTheTotal)]
    fn findings_at_deny_fail_naming_the_total() {
        for total in [3_usize, 12] {
            let refused = conform_status(Level::Deny, total).expect_err("a nonzero total at deny is refused");
            assert!(refused.contains(&total.to_string()), "{total}: {refused}");
        }
    }
}
