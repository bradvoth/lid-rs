#![doc = include_str!("lld.md")]
pub mod spec;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// Aliased: this slice's own `Outcome` struct (the per-crate findings report,
// below) already holds the type-namespace name `Outcome`, so the derive
// macro and trait `lid_rs::Outcome` re-exports under this alias instead of
// colliding with it (E0255).
use lid_rs::{Outcome as LidOutcome, Traceable, implements, leaf};
use lid_rs_shape::Signature;
use serde_json::{Map, Value};

use crate::Foreign;
use crate::layout;
use crate::project::{Project, capture};
use crate::shape_report;

/// The conformance slice's message error: the text a failing leaf composed,
/// for [`table_of`], [`empty_table`], [`malformed_conformance_node`],
/// [`level_of`], [`level_spelled`], [`malformed_level`], [`write_document`],
/// [`conform_status`], [`no_arguments`] and [`run`] — reading the
/// `conformance` configuration, writing a crate's own `conformance.md`,
/// answering the run's own deny verdict, and the subcommand's own argument
/// refusal.
///
/// A one-variant enum rather than a bare `String`, because the error bound
/// (README §6.5) requires the `Result` error type of every `#[implements]`-cited
/// fn to implement [`LidOutcome`] unless the fn carries `#[lid(untyped_error)]`.
/// `From` both ways keeps each `String` producer and consumer of the error
/// unchanged.
///
/// The variant's field is named, not positional, and that is chosen for the
/// shape pass: `From<String>`'s body is then a struct literal, which is not a
/// call form F1 admits, so the conversion is a leaf. A tuple constructor reads
/// as a call, since telling it from one would mean resolving the name; the
/// conversion would then be flow, and rule V would deny its `String`
/// parameter, which the trait fixes.
#[derive(Debug, LidOutcome)]
pub enum ConformanceError {
    /// The one way this error occurs: a message a failing leaf composed.
    Failed {
        /// The message text, unchanged from what the failing leaf composed.
        message: String,
    },
}

impl From<String> for ConformanceError {
    fn from(message: String) -> Self {
        Self::Failed { message }
    }
}

impl From<ConformanceError> for String {
    fn from(error: ConformanceError) -> Self {
        match error {
            ConformanceError::Failed { message } => message,
        }
    }
}

/// The two recognised spellings of `conformance.level`, and no third.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
enum Level {
    /// Findings are printed; the run never fails on them.
    Warn,
    /// A run with any S1 or S2 finding fails, naming their total.
    Deny,
}

/// The `[workspace.metadata.lid_rs.conformance]` settings, resolved to their
/// defaults where the manifest omits them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Config {
    /// What a finding costs the run.
    level: Level,
}

/// One `CLAIM` line of the registry dump: only the fields S1, S2-op and
/// S2-noun read.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
struct ClaimRow {
    /// The claim's `Spec::NAME`, rooted at its crate's module path.
    name: String,
    /// The claim's actor link target, empty where it names none.
    actor: String,
    /// The claim's subject link target, empty where it names none.
    subject: String,
    /// The claim's response object link target as written, empty where it
    /// names none.
    object: String,
    /// The object's link target with its last segment removed, as written,
    /// empty where it names none.
    owner: String,
    /// Whether `not` stood between the claim's modal and its verb.
    negated: bool,
    /// The verb's templates as the lexicon writes them: `*` for a behaviour
    /// verb, and none for a free claim.
    templates: Vec<String>,
}

/// One `IMPL` line of the registry dump.
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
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
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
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

/// Whether S1 checks one claim at all, answered before any signature is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
enum S1Gate {
    /// Negated, or the verb's templates are `*` or none: not this check's
    /// concern at all.
    Skip,
    /// The verb needs `{object}` or `{owner}` and the claim's field is empty:
    /// there is nothing to bind, reported once for the claim, not once per
    /// implementer.
    NothingToBind,
    /// Every implementer the claim's own citing edges reach is checked.
    Applies,
}

/// One template's verdict against one signature's return type, declared in the
/// order several templates' verdicts reduce by: a match outranks an
/// unmatchable template, which outranks no match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Traceable)]
enum TemplateVerdict {
    /// Both parsed, and the return type does not have the template's shape.
    NoMatch,
    /// The template or the return type could not be parsed as a type.
    Unmatchable,
    /// Both parsed, and the return type has the template's shape.
    Match,
}

/// One claim's contribution to each of the four lists of an [`Outcome`].
#[derive(Debug, Clone, PartialEq, Eq, Traceable)]
struct PerClaimLines {
    /// The claim's S1 findings: one per implementer whose return type matches
    /// none of the verb's templates.
    s1: Vec<String>,
    /// The claim's S2-op and S2-noun findings.
    s2: Vec<String>,
    /// The claim's S2 unjoinable lines, then each S1 unjoinable line S2-noun
    /// did not already report.
    unjoinable: Vec<String>,
    /// The claim's S1 lines that are neither findings nor unjoinable: its one
    /// nothing-to-bind line, or one per implementer whose return type could not
    /// be compared.
    unmatchable: Vec<String>,
}

/// One crate's S1 and S2 findings, unjoinable lines and unmatchable lines, and
/// its findings counted per slice.
#[derive(Debug, Clone, PartialEq, Eq, Default, Traceable)]
struct Outcome {
    /// Every S1 finding line: at most one per citing edge of each claim.
    s1: Vec<String>,
    /// Every S2-op and every S2-noun finding line: at most one of each per
    /// claim.
    s2: Vec<String>,
    /// Every S2-op unjoinable line, at most one per claim, every S2-noun
    /// unjoinable line, one per citing edge read that joins no single
    /// signature, and every S1 unjoinable line S2-noun did not already report.
    unjoinable: Vec<String>,
    /// Every S1 line that is neither a finding nor unjoinable: a claim's
    /// nothing-to-bind line, and an implementer's return type that could not
    /// be compared.
    unmatchable: Vec<String>,
    /// Each slice's S1 and S2 findings together: every slice
    /// [`layout::slices_of`](crate::layout::slices_of) answers for the crate,
    /// from `0`, each other slice a claim is attributed to, and `(no slice)`
    /// for a claim attributed to none.
    slice_counts: BTreeMap<String, usize>,
}

/// Reads the project's `conformance` configuration through
/// [`table_of`] and [`level_of`].
fn config_of(project: &Project) -> Result<Config, String> {
    let table = table_of(project.setting_node("conformance").as_ref().map(Foreign))?;
    Ok(Config { level: level_of(table.get("level").map(Foreign))? })
}

/// The `conformance` node as a table: absent is empty, an object is carried,
/// anything else is refused naming `conformance`.
#[implements(
    spec::AnAbsentConformanceNodeIsAnEmptyTable,
    spec::APresentConformanceObjectIsCarriedUnchanged,
    spec::AConformanceNodeThatIsNotATableIsRefusedNamingIt
)]
fn table_of(node: Option<Foreign<'_, Value>>) -> Result<Map<String, Value>, ConformanceError> {
    match node.as_deref() {
        None => empty_table(),
        Some(Value::Object(table)) => Ok(table.clone()),
        Some(other) => malformed_conformance_node(other.into()),
    }
}

/// The empty table an absent `conformance` node reads as.
#[implements(spec::AnAbsentConformanceNodeIsAnEmptyTable)]
fn empty_table() -> Result<Map<String, Value>, ConformanceError> {
    Ok(Map::new())
}

/// The refusal of a `conformance` node that is not a table, naming it.
#[implements(spec::AConformanceNodeThatIsNotATableIsRefusedNamingIt)]
fn malformed_conformance_node(other: Foreign<'_, Value>) -> Result<Map<String, Value>, ConformanceError> {
    Err(format!("`conformance` in [workspace.metadata.lid_rs] must be a table, found {}", *other).into())
}

/// The `level` key: absent is warn, a present value is read by
/// [`level_spelled`].
#[implements(spec::AnAbsentLevelIsWarn)]
fn level_of(value: Option<Foreign<'_, Value>>) -> Result<Level, ConformanceError> {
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
fn level_spelled(spelled: Foreign<'_, Value>) -> Result<Level, ConformanceError> {
    match spelled.as_str() {
        Some("warn") => Ok(Level::Warn),
        Some("deny") => Ok(Level::Deny),
        _ => malformed_level(spelled),
    }
}

/// The refusal of a `level` value that is neither `"warn"` nor `"deny"`,
/// naming it as written.
#[implements(spec::AnyOtherLevelIsRefusedNamingIt)]
fn malformed_level(spelled: Foreign<'_, Value>) -> Result<Level, ConformanceError> {
    Err(format!("`conformance.level` must be \"warn\" or \"deny\", found {}", *spelled).into())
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
    spec::AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb,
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

/// The claim row one line carries, where it is a `CLAIM` line of seven or more
/// fields after `CLAIM`.
#[implements(
    spec::AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb,
    spec::AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored,
    spec::ALineOfNeitherKindIsIgnored
)]
fn claim_row_in(line: &str) -> Option<ClaimRow> {
    let fields: Vec<&str> = line.split('\t').collect();
    match fields.as_slice() {
        ["LID-DUMP", "CLAIM", rest @ ..] if rest.len() >= 7 => Some(claim_row_of(rest)),
        _ => None,
    }
}

/// The edge an `IMPL` line's fields spell.
#[implements(spec::AnImplLineParsesItsThreeFields)]
fn impl_edge_of(fields: &[&str]) -> ImplEdge {
    ImplEdge { spec: fields[0].to_string(), item: fields[1].to_string(), file: fields[2].to_string() }
}

/// The claim row a `CLAIM` line's fields spell: `name`, `actor`, `subject`,
/// `object`, `owner` and `negated` at their fixed positions and the trailing
/// `templates`, with the `verb` read past.
#[implements(spec::AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb)]
fn claim_row_of(fields: &[&str]) -> ClaimRow {
    ClaimRow {
        name: fields[0].to_string(),
        actor: fields[2].to_string(),
        subject: fields[3].to_string(),
        object: fields[4].to_string(),
        owner: fields[5].to_string(),
        negated: fields[6] == "true",
        templates: fields[7..].iter().map(ToString::to_string).collect(),
    }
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

/// Whether S1 checks a claim: skipped where it is negated or its verb's
/// templates are free, nothing to bind where a template needs a field the claim
/// leaves empty, and checked otherwise.
#[implements(
    spec::ANegatedClaimHasNoS1Line,
    spec::AFreeVerbHasNoS1Line,
    spec::ABindingGapAnswersNothingToBind,
    spec::ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies
)]
fn s1_applicability(claim: &ClaimRow) -> S1Gate {
    if claim.negated {
        return S1Gate::Skip;
    }
    if !s1_applies(&claim.templates) {
        return S1Gate::Skip;
    }
    if s1_binding_gap(claim) {
        return S1Gate::NothingToBind;
    }
    S1Gate::Applies
}

/// Whether a verb's templates are ones S1 checks: neither none nor exactly
/// `*`.
#[implements(spec::ATemplatedVerbsOwnTemplatesMakeS1Applicable, spec::AFreeVerbsOwnTemplatesMakeS1Inapplicable)]
fn s1_applies(templates: &[String]) -> bool {
    !(templates.is_empty() || templates == ["*"])
}

/// Whether any of a claim's templates needs a field the claim leaves empty, by
/// [`template_needs_absent_field`].
#[implements(
    spec::ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind,
    spec::ATemplateWithBothFieldsPresentHasNoBindingGap
)]
fn s1_binding_gap(claim: &ClaimRow) -> bool {
    claim.templates.iter().any(|template| template_needs_absent_field(template, claim))
}

/// Whether one template names `{object}` while the claim's object is empty, or
/// `{owner}` while its owner is.
#[implements(
    spec::ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind,
    spec::ATemplateWithItsNeededFieldPresentIsNotABindingGap
)]
fn template_needs_absent_field(template: &str, claim: &ClaimRow) -> bool {
    (template.contains("{object}") && claim.object.is_empty()) || (template.contains("{owner}") && claim.owner.is_empty())
}

/// The line of a claim whose verb's template has nothing to bind, naming the
/// claim.
#[implements(spec::TheNothingToBindLineNamesTheClaimVerbatim)]
fn s1_nothing_to_bind_text(claim: &ClaimRow) -> String {
    format!("{}: S1: its verb's template has nothing to bind", claim.name)
}

/// The S1 lines of a claim whose template has nothing to bind: its one
/// nothing-to-bind line, among the unmatchable lines, and nothing else.
fn nothing_to_bind_lines(claim: &ClaimRow) -> (Vec<String>, Vec<String>, Vec<String>) {
    (Vec::new(), Vec::new(), vec![s1_nothing_to_bind_text(claim)])
}

/// A field with its leading `kind@` mark removed: the text after its `@`, and
/// the field unchanged where it carries none.
#[implements(spec::AFieldWithNoMarkIsUnchangedBeforeTakingItsLastSegment, spec::AMarkedFieldAnswersTheTextAfterTheMark)]
fn unmarked(field: &str) -> &str {
    match field.split_once('@') {
        Some((_, rest)) => rest,
        None => field,
    }
}

/// What a template's placeholder binds a field to: [`last_segment`] of the
/// field [`unmarked`].
#[implements(spec::AMarkIsStrippedBeforeTakingTheLastSegment)]
fn bound_field(field: &str) -> &str {
    last_segment(unmarked(field))
}

/// A template with `{object}` and `{owner}` each replaced by [`bound_field`]'s
/// answer for the claim's own field of that name.
#[implements(
    spec::AnObjectPlaceholderBecomesTheBoundObjectsLastSegment,
    spec::AnOwnerPlaceholderBecomesTheBoundOwnersLastSegment
)]
fn bound_template(template: &str, claim: &ClaimRow) -> String {
    template.replace("{object}", bound_field(&claim.object)).replace("{owner}", bound_field(&claim.owner))
}

/// A signature's written return, with `Self` read as [`normalized_owner`]'s
/// answer for its owner where it has one, and unchanged where it has none.
#[implements(spec::ASelfReturnSubstitutesTheSignaturesOwner, spec::AnOwnerlessSignaturesReturnIsUnchanged)]
fn owner_matched_returns(signature: &Signature) -> Option<String> {
    match (&signature.returns, &signature.owner) {
        (Some(returns), Some(owner)) => Some(self_substituted(returns, &normalized_owner(owner))),
        (returns, _) => returns.clone(),
    }
}

/// A written return type with every whole identifier `Self` replaced by
/// `owner`, and an identifier that only contains `Self` left as written.
#[implements(spec::AWholeIdentifierSelfIsReplacedByTheOwner, spec::OnlyTheWholeIdentifierSelfIsReplaced)]
fn self_substituted(returns: &str, owner: &str) -> String {
    let is_boundary = |character: char| !(character.is_alphanumeric() || character == '_');
    returns
        .split_inclusive(is_boundary)
        .map(|piece| {
            let word = piece.trim_end_matches(is_boundary);
            let rest = &piece[word.len()..];
            if word == "Self" { format!("{owner}{rest}") } else { piece.to_string() }
        })
        .collect()
}

/// One template's verdict against a written return type: the template bound
/// for the claim by [`bound_template`], no written return read as `()`, and
/// both parsed as types and judged by [`parsed_verdict`].
#[implements(spec::ANoWrittenReturnIsReadAsUnit, spec::AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace)]
fn template_matches(template: &str, claim: &ClaimRow, returns: Option<&str>) -> TemplateVerdict {
    let bound = bound_template(template, claim);
    let normalized = bound.strip_prefix("->").unwrap_or(&bound);
    let actual = returns.unwrap_or("()");
    let parsed_template = syn::parse_str::<syn::Type>(normalized).ok();
    let parsed_actual = syn::parse_str::<syn::Type>(actual).ok();
    parsed_verdict(parsed_template.as_ref().map(Foreign), parsed_actual.as_ref().map(Foreign))
}

/// The verdict on a template and a return type as parsed: unmatchable where
/// either failed to parse, and otherwise a match where [`type_matches`] accepts
/// them and no match where it refuses them.
#[implements(
    spec::AParseFailureOnEitherSideIsUnmatchable,
    spec::AParsedPairIsMatchedStructurally,
    spec::AParsedPairThatDoesNotStructurallyMatchIsNoMatch
)]
fn parsed_verdict(
    parsed_template: Option<Foreign<'_, syn::Type>>,
    parsed_actual: Option<Foreign<'_, syn::Type>>,
) -> TemplateVerdict {
    match (parsed_template, parsed_actual) {
        (Some(template), Some(actual)) if type_matches(template, actual) => matching_verdict(),
        (Some(_), Some(_)) => nomatch_verdict(),
        _ => unmatchable_verdict(),
    }
}

/// The verdict on a return type that has the template's shape.
fn matching_verdict() -> TemplateVerdict {
    TemplateVerdict::Match
}

/// The verdict on a return type that does not have the template's shape.
fn nomatch_verdict() -> TemplateVerdict {
    TemplateVerdict::NoMatch
}

/// The verdict on a template or a return type that could not be parsed.
fn unmatchable_verdict() -> TemplateVerdict {
    TemplateVerdict::Unmatchable
}

/// Whether a written type has the shape a template writes: a template written
/// `_` matches anything, two paths are judged by [`path_matches`], two tuples by
/// [`tuple_matches`], two references by [`reference_matches`], and any other
/// pair by [`token_equal`].
#[implements(
    spec::AnInferredTemplateMatchesAnyActualType,
    spec::DifferingTypeShapesNeverMatch,
    spec::MatchingPathsCompareTheirLastSegmentAndArguments,
    spec::UnhandledTypeShapesCompareByDerivedEquality
)]
fn type_matches(template: Foreign<'_, syn::Type>, actual: Foreign<'_, syn::Type>) -> bool {
    match (&*template, &*actual) {
        (syn::Type::Infer(_), _) => always_matches(),
        (syn::Type::Path(templated), syn::Type::Path(written)) => path_matches(templated.into(), written.into()),
        (syn::Type::Tuple(templated), syn::Type::Tuple(written)) => tuple_matches(templated.into(), written.into()),
        (syn::Type::Reference(templated), syn::Type::Reference(written)) => reference_matches(templated.into(), written.into()),
        _ => token_equal(template, actual),
    }
}

/// The answer for a template written `_`: a match, whatever the written type.
fn always_matches() -> bool {
    true
}

/// The last segment of a path.
fn last_path_segment(path: &syn::Path) -> &syn::PathSegment {
    path.segments.last().unwrap()
}

/// Whether two paths' last segments have the same identifier and generic
/// arguments [`arguments_match`] accepts.
#[implements(spec::MatchingPathsCompareTheirLastSegmentAndArguments, spec::DifferingLastSegmentIdentifiersNeverMatch)]
fn path_matches(templated: Foreign<'_, syn::TypePath>, written: Foreign<'_, syn::TypePath>) -> bool {
    let template_segment = last_path_segment(&templated.path);
    let written_segment = last_path_segment(&written.path);
    template_segment.ident == written_segment.ident
        && arguments_match(Foreign(&template_segment.arguments), Foreign(&written_segment.arguments))
}

/// The type arguments among angle-bracketed generic arguments, in order, with
/// every lifetime and const argument dropped.
#[implements(spec::AngleBracketedArgumentsExtractOnlyTypeArguments)]
fn angle_bracketed_types(angle: Foreign<'_, syn::AngleBracketedGenericArguments>) -> Vec<&syn::Type> {
    angle
        .0
        .args
        .iter()
        .filter_map(|argument| if let syn::GenericArgument::Type(inner) = argument { Some(inner) } else { None })
        .collect()
}

/// The type arguments of a path segment's arguments: none for no arguments and
/// for parenthesized ones, and [`angle_bracketed_types`]'s answer for
/// angle-bracketed ones.
#[implements(spec::TheGenericArgumentPositionDispatchesOnPathArguments)]
fn generic_arguments(arguments: Foreign<'_, syn::PathArguments>) -> Vec<&syn::Type> {
    match arguments.0 {
        syn::PathArguments::None => Vec::new(),
        syn::PathArguments::AngleBracketed(angle) => angle_bracketed_types(angle.into()),
        syn::PathArguments::Parenthesized(_) => Vec::new(),
    }
}

/// Whether two path segments' type arguments are equal in count and
/// [`type_matches`] accepts every pair, in order.
#[implements(spec::UnequalGenericArgumentCountsNeverMatch, spec::EqualCountGenericArgumentsMatchPairwise)]
fn arguments_match(template: Foreign<'_, syn::PathArguments>, written: Foreign<'_, syn::PathArguments>) -> bool {
    let template_types = generic_arguments(template);
    let written_types = generic_arguments(written);
    template_types.len() == written_types.len()
        && template_types
            .iter()
            .zip(written_types.iter())
            .all(|(templated, actual)| type_matches(Foreign(*templated), Foreign(*actual)))
}

/// Whether two tuples hold as many elements and [`type_matches`] accepts every
/// pair, in order; `()` is the tuple of none.
#[implements(spec::MatchingTuplesCompareTheirElementsPairwiseIncludingUnit, spec::MismatchedTupleArityNeverMatches)]
fn tuple_matches(template: Foreign<'_, syn::TypeTuple>, written: Foreign<'_, syn::TypeTuple>) -> bool {
    template.elems.len() == written.elems.len()
        && template
            .elems
            .iter()
            .zip(written.elems.iter())
            .all(|(templated, actual)| type_matches(Foreign(templated), Foreign(actual)))
}

/// Whether two references agree in mutability and [`type_matches`] accepts
/// their inner types.
#[implements(spec::AReferenceMatchesOnlyWithTheSameMutability, spec::MatchingReferencesPeelToTheirInnerTypes)]
fn reference_matches(template: Foreign<'_, syn::TypeReference>, written: Foreign<'_, syn::TypeReference>) -> bool {
    template.mutability.is_some() == written.mutability.is_some()
        && type_matches(Foreign(&*template.elem), Foreign(&*written.elem))
}

/// Whether two types are equal by `syn`'s derived structural equality: the
/// comparison of every pair of shapes [`type_matches`] does not name.
#[implements(spec::UnhandledTypeShapesCompareByDerivedEquality)]
fn token_equal(template: Foreign<'_, syn::Type>, actual: Foreign<'_, syn::Type>) -> bool {
    *template == *actual
}

/// One signature's verdict for a claim: the greatest of its templates' verdicts
/// against the signature's return as [`owner_matched_returns`] reads it.
#[implements(spec::AMatchOutranksAnUnmatchableTemplateWhichOutranksNoMatch)]
fn s1_verdict(claim: &ClaimRow, signature: &Signature) -> TemplateVerdict {
    claim
        .templates
        .iter()
        .map(|template| template_matches(template, claim, owner_matched_returns(signature).as_deref()))
        .max()
        .unwrap_or(TemplateVerdict::NoMatch)
}

/// The line of an S1 finding, naming the claim and the implementer whose
/// return type matches none of the verb's templates.
#[implements(spec::AnS1FindingNamesTheClaimAndImplementerVerbatim)]
fn s1_finding_text(claim: &ClaimRow, edge: &ImplEdge) -> String {
    format!("{}: S1: {}'s return type matches none of the verb's templates", claim.name, edge.item)
}

/// The line of an implementer whose return type could not be compared to the
/// verb's templates, naming the claim and the implementer.
#[implements(spec::AnS1UnmatchableLineNamesTheClaimAndImplementerVerbatim)]
fn s1_unmatchable_text(claim: &ClaimRow, edge: &ImplEdge) -> String {
    format!("{}: S1: {}'s return type could not be compared to the verb's templates", claim.name, edge.item)
}

/// S1 lines carrying nothing: no finding, no unjoinable line and no
/// unmatchable line.
fn empty_s1_lines() -> (Vec<String>, Vec<String>, Vec<String>) {
    (vec![], vec![], vec![])
}

/// S1 lines carrying one implementer's finding and nothing else.
fn s1_finding_lines(claim: &ClaimRow, edge: &ImplEdge) -> (Vec<String>, Vec<String>, Vec<String>) {
    (vec![s1_finding_text(claim, edge)], Vec::new(), Vec::new())
}

/// S1 lines carrying one implementer's unmatchable line and nothing else.
fn s1_unmatchable_lines(claim: &ClaimRow, edge: &ImplEdge) -> (Vec<String>, Vec<String>, Vec<String>) {
    (Vec::new(), Vec::new(), vec![s1_unmatchable_text(claim, edge)])
}

/// One joined signature's S1 lines, by its verdict: nothing for a match, its
/// finding for no match, and its unmatchable line for an unmatchable verdict.
#[implements(
    spec::AJoinedSignatureThatMatchesIsNoS1Finding,
    spec::AJoinedSignatureThatDoesNotMatchIsAnS1Finding,
    spec::AnUnmatchableJoinedSignatureIsReportedNeverAFinding
)]
fn s1_lines_for_verdict(verdict: TemplateVerdict, claim: &ClaimRow, edge: &ImplEdge) -> (Vec<String>, Vec<String>, Vec<String>) {
    match verdict {
        TemplateVerdict::Match => empty_s1_lines(),
        TemplateVerdict::NoMatch => s1_finding_lines(claim, edge),
        TemplateVerdict::Unmatchable => s1_unmatchable_lines(claim, edge),
    }
}

/// One joined signature's S1 lines: [`s1_lines_for_verdict`] on
/// [`s1_verdict`]'s answer for it.
fn s1_lines_for_signature(claim: &ClaimRow, edge: &ImplEdge, signature: &Signature) -> (Vec<String>, Vec<String>, Vec<String>) {
    s1_lines_for_verdict(s1_verdict(claim, signature), claim, edge)
}

/// S1 lines carrying one edge's unjoinable line and nothing else.
fn unjoinable_s1_lines(line: String) -> (Vec<String>, Vec<String>, Vec<String>) {
    (Vec::new(), vec![line], Vec::new())
}

/// One citing edge's S1 lines: an edge that joins no single signature answers
/// only its own unjoinable line, and a joined one its signature's lines.
#[implements(spec::AnUnjoinableEdgeGivesS1NothingToCheck)]
fn s1_lines_for_edge(
    claim: &ClaimRow,
    edge: &ImplEdge,
    signatures: &[Signature],
    root: &Path,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    match join_outcome(join_for(edge, signatures, root), claim, edge) {
        JoinOutcome::Unjoinable(line) => unjoinable_s1_lines(line),
        JoinOutcome::Signature(signature) => s1_lines_for_signature(claim, edge, signature),
    }
}

/// Two sets of S1 lines as one: each list of `one` after the same list of
/// `into`.
fn merge_s1_lines(
    into: (Vec<String>, Vec<String>, Vec<String>),
    one: (Vec<String>, Vec<String>, Vec<String>),
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (mut findings, mut unjoinable, mut unmatchable) = into;
    findings.extend(one.0);
    unjoinable.extend(one.1);
    unmatchable.extend(one.2);
    (findings, unjoinable, unmatchable)
}

/// A claim's S1 lines once S1 applies to it: every edge citing it checked on
/// its own, and the lines of all of them merged in edge order.
#[implements(
    spec::EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding,
    spec::ANonCitingEdgeContributesNoS1Line,
    spec::EveryCitingEdgeIsCheckedNotOnlyTheFirst
)]
fn s1_applies_lines(
    claim: &ClaimRow,
    edges: &[ImplEdge],
    signatures: &[Signature],
    root: &Path,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    edges
        .iter()
        .filter(|edge| cites_claim(edge, claim))
        .map(|edge| s1_lines_for_edge(claim, edge, signatures, root))
        .fold(empty_s1_lines(), merge_s1_lines)
}

/// One claim's S1 findings, unjoinable lines and unmatchable lines: nothing
/// where [`s1_applicability`] skips it, its nothing-to-bind line where it has
/// nothing to bind, and every citing edge's lines where S1 applies.
#[implements(
    spec::ASkippedClaimProducesNoS1Lines,
    spec::ANothingToBindGateProducesExactlyOneUnmatchableLine,
    spec::EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding,
    spec::ANonCitingEdgeContributesNoS1Line,
    spec::EveryCitingEdgeIsCheckedNotOnlyTheFirst
)]
fn s1_lines_for(
    claim: &ClaimRow,
    edges: &[ImplEdge],
    signatures: &[Signature],
    root: &Path,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    match s1_applicability(claim) {
        S1Gate::Skip => empty_s1_lines(),
        S1Gate::NothingToBind => nothing_to_bind_lines(claim),
        S1Gate::Applies => s1_applies_lines(claim, edges, signatures, root),
    }
}

/// One claim's unjoinable lines: S2-noun's, in their order, then each of S1's
/// that S2-noun's do not already hold, in theirs.
#[implements(spec::CombiningKeepsEachDistinctUnjoinableLineOnce)]
fn combine_unjoinable(s1: &[String], s2_noun: &[String]) -> Vec<String> {
    let extra: Vec<String> = s1.iter().filter(|line| !s2_noun.contains(line)).cloned().collect();
    let mut combined = s2_noun.to_vec();
    combined.extend(extra);
    combined
}

/// One claim's S1 and S2 lines: each check's findings in its own list, S1's
/// unmatchable lines unchanged, and the two checks' unjoinable lines combined
/// by [`combine_unjoinable`].
#[implements(spec::PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines)]
fn claim_lines(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], prefix: &str, root: &Path) -> PerClaimLines {
    let (s2_findings, s2_unjoinable) = s2_lines_for(claim, edges, signatures, prefix, root);
    let (s1_findings, s1_unjoinable, unmatchable) = s1_lines_for(claim, edges, signatures, root);
    PerClaimLines { s1: s1_findings, s2: s2_findings, unjoinable: combine_unjoinable(&s1_unjoinable, &s2_unjoinable), unmatchable }
}

/// One crate's S1 and S2 findings, unjoinable lines and unmatchable lines,
/// over its own claims and edges: each claim's lines paired with the claim
/// they are for, and handed to [`outcome_from`].
fn outcome_of(project: &Project, crate_: &shape_report::Crate) -> Result<Outcome, String> {
    let root = project.root()?;
    let prefix = crate_module_prefix(&crate_.name);
    let (impls, claims) = parse_dump_lines(&dump(project, &crate_.name)?);
    let signatures = lid_rs_shape::signatures(&crate_.root);
    let edges: Vec<ImplEdge> = impls.into_iter().filter(|edge| owned_by_crate(&edge.spec, &prefix)).collect();
    let per_claim: Vec<(ClaimRow, PerClaimLines)> = claims
        .iter()
        .filter(|claim| owned_by_crate(&claim.name, &prefix))
        .map(|claim| (claim.clone(), claim_lines(claim, &edges, &signatures, &prefix, &root)))
        .collect();
    Ok(outcome_from(project, &crate_.root, &per_claim))
}

/// Where a crate's conformance document sits: `docs/intent/conformance.md`
/// under its root.
#[implements(spec::TheDocumentIsDocsIntentConformanceMdUnderTheCrateRoot)]
#[leaf]
pub fn document_path(crate_root: &Path) -> PathBuf {
    crate_root.join("docs").join("intent").join("conformance.md")
}

/// Writes a crate's conformance document text at [`document_path`], creating
/// `docs/intent` on demand; a failure is a refusal naming the path.
#[implements(
    spec::WritingTheConformanceDocumentCreatesItsDirectoryOnDemand,
    spec::AFailedConformanceWriteIsRefusedNamingThePath
)]
fn write_document(crate_root: &Path, text: &str) -> Result<(), ConformanceError> {
    let path = document_path(crate_root);
    // `document_path` joins onto `crate_root`, so the parent always exists as a
    // value; the fallback is `crate_root` rather than an error arm no input can
    // reach.
    let parent = path.parent().unwrap_or(crate_root);
    std::fs::create_dir_all(parent).map_err(|e| format!("creating the directory for {}: {e}", path.display()))?;
    std::fs::write(&path, text).map_err(|e| format!("writing {}: {e}", path.display()).into())
}

/// The slice a claim is attributed to:
/// [`layout::slice_owning`](crate::layout::slice_owning)'s answer for
/// `src/<segment>` under `crate_root`, the segment being the second
/// `::`-separated component of the claim's name; `None` where the name has no
/// second component, or where no slice owns that directory.
#[implements(spec::TheClaimsModuleSegmentDeterminesItsSlice)]
fn claim_slice(project: &Project, crate_root: &Path, claim: &ClaimRow) -> Option<String> {
    let segment = claim.name.split("::").nth(1)?;
    layout::slice_owning(project, crate_root, &crate_root.join("src").join(segment))
}

/// A level as the configuration spells it: `warn` or `deny`, never `Level`'s
/// `Debug` output.
#[implements(spec::TheConformanceLevelColumnIsSpelledAsConfigured)]
fn spelled(level: Level) -> &'static str {
    match level {
        Level::Warn => "warn",
        Level::Deny => "deny",
    }
}

/// A crate's findings per slice: every slice
/// [`layout::slices_of`](crate::layout::slices_of) answers for the crate at
/// `0`, then each claim's S1 and S2 findings added to the slice
/// [`claim_slice`] answers for it, or to `(no slice)` where it answers none.
#[implements(
    spec::EveryLayoutSliceHasAConformanceCountStartingAtZero,
    spec::ASlicesConformanceCountIsItsClaimsS1AndS2FindingsTogether,
    spec::AClaimNamingASliceTheCrateHoldsNoDocumentForStillGetsACount,
    spec::AClaimAttributedToNoSliceFoldsIntoTheNoSliceCount
)]
fn slice_counts_from(project: &Project, crate_root: &Path, per_claim: &[(ClaimRow, PerClaimLines)]) -> BTreeMap<String, usize> {
    let own: BTreeMap<String, usize> =
        layout::slices_of(project, crate_root).into_iter().map(|slice| (slice, 0)).collect();
    per_claim.iter().fold(own, |mut counts, (claim, lines)| {
        let slice = claim_slice(project, crate_root, claim).unwrap_or_else(|| "(no slice)".to_string());
        *counts.entry(slice).or_default() += lines.s1.len() + lines.s2.len();
        counts
    })
}

/// The count table's bytes: its header and separator, one [`row_line`] per
/// entry of `counts` other than `(no slice)`, each at `level`, and
/// [`no_slice_row`]'s answer after every one of them.
#[implements(
    spec::TheConformanceCountTableHasOneRowPerSliceAtTheGivenLevel,
    spec::TheNoSliceRowComesLastInTheCountTable
)]
fn slice_counts_table(counts: &BTreeMap<String, usize>, level: Level) -> String {
    let lines: String = counts
        .iter()
        .filter(|(slice, _)| slice.as_str() != "(no slice)")
        .map(|(slice, count)| row_line(slice, level, *count))
        .collect();
    format!("| Slice | Level | Findings |\n|---|---|---|\n{lines}{}", no_slice_row(counts, level))
}

/// One row of the count table: the slice, its level spelled by [`spelled`],
/// and its count, ending in a newline.
fn row_line(slice: &str, level: Level, count: usize) -> String {
    format!("| {slice} | {} | {count} |\n", spelled(level))
}

/// The closing `(no slice)` row at `level` where `counts` holds that entry
/// above zero, and nothing where it holds none or holds it at `0`.
#[implements(spec::TheNoSliceRowCarriesItsCountAboveZero, spec::NoUnattributedClaimMeansNoNoSliceRow)]
fn no_slice_row(counts: &BTreeMap<String, usize>, level: Level) -> String {
    let unattributed = counts.get("(no slice)").copied().unwrap_or(0);
    if unattributed > 0 { row_line("(no slice)", level, unattributed) } else { String::new() }
}

/// A crate's S1 and S2 finding lines as the document carries them: nothing
/// where there are none, and otherwise a blank line, then each line in sorted
/// order, prefixed with `- `.
#[implements(
    spec::TheFindingLinesSectionIsABlankLineThenEachSortedLineDashPrefixed,
    spec::ADocumentWithNoCountedFindingHasNoFindingSection
)]
fn finding_lines_section(mut lines: Vec<String>) -> String {
    lines.sort();
    if lines.is_empty() {
        String::new()
    } else {
        format!("\n{}", lines.iter().map(|line| format!("- {line}\n")).collect::<String>())
    }
}

/// A crate's unjoinable and unmatchable lines as the document carries them:
/// nothing where there are none, and otherwise a blank line, the heading
/// `## Not counted`, a blank line, then each line in sorted order, prefixed
/// with `- `.
#[implements(spec::UncountedLinesFollowUnderTheirOwnHeadingSorted, spec::NoUncountedLineMeansNoUncountedHeading)]
fn uncounted_lines_section(mut lines: Vec<String>) -> String {
    lines.sort();
    if lines.is_empty() {
        String::new()
    } else {
        format!("\n## Not counted\n\n{}", lines.iter().map(|line| format!("- {line}\n")).collect::<String>())
    }
}

/// The whole of a crate's `conformance.md`: its header and generated notice,
/// [`slice_counts_table`] over the outcome's `slice_counts`,
/// [`finding_lines_section`] over its S1 and S2 lines, then
/// [`uncounted_lines_section`] over its unjoinable and unmatchable lines,
/// ending in exactly one newline.
#[implements(
    spec::TheConformanceDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice,
    spec::TheFullDocumentOrderIsHeaderTableCountedThenUncounted,
    spec::S1AndS2LinesAreCountedUnjoinableAndUnmatchableAreNot,
    spec::TheConformanceDocumentEndsInExactlyOneNewline
)]
fn document_text(name: &str, level: Level, outcome: &Outcome) -> String {
    format!(
        "# Conformance findings — {name}\n\
         \n\
         Generated by `cargo lid-rs conform`; do not edit.\n\
         \n\
         {}{}{}",
        slice_counts_table(&outcome.slice_counts, level),
        finding_lines_section(outcome.s1.iter().chain(&outcome.s2).cloned().collect()),
        uncounted_lines_section(outcome.unjoinable.iter().chain(&outcome.unmatchable).cloned().collect()),
    )
}

/// One crate's [`Outcome`]: every claim's S1 findings, S2 findings, unjoinable
/// lines and unmatchable lines, each flattened in claim order, and
/// [`slice_counts_from`]'s answer over the same claims as its `slice_counts`.
#[implements(spec::TheOutcomeIsThePerClaimLinesFlattenedAcrossEveryClaim)]
fn outcome_from(project: &Project, crate_root: &Path, per_claim: &[(ClaimRow, PerClaimLines)]) -> Outcome {
    Outcome {
        s1: per_claim.iter().flat_map(|(_, lines)| &lines.s1).cloned().collect(),
        s2: per_claim.iter().flat_map(|(_, lines)| &lines.s2).cloned().collect(),
        unjoinable: per_claim.iter().flat_map(|(_, lines)| &lines.unjoinable).cloned().collect(),
        unmatchable: per_claim.iter().flat_map(|(_, lines)| &lines.unmatchable).cloned().collect(),
        slice_counts: slice_counts_from(project, crate_root, per_claim),
    }
}

/// Runs S1 and S2 over every library member, prints every line, writes each
/// member's [`document_text`] through [`write_document`] before any refusal,
/// and answers [`conform_status`] on [`combined_total`]'s count of their
/// findings.
pub(crate) fn report(project: &Project) -> Result<(), String> {
    let config = config_of(project)?;
    let members = shape_report::crates_of(project);
    let outcomes = members
        .iter()
        .map(|member| outcome_of(project, member))
        .collect::<Result<Vec<Outcome>, String>>()?;
    outcomes
        .iter()
        .flat_map(|outcome| outcome.s1.iter().chain(&outcome.s2).chain(&outcome.unjoinable).chain(&outcome.unmatchable))
        .for_each(|line| println!("{line}"));
    members
        .iter()
        .zip(&outcomes)
        .try_for_each(|(member, outcome)| write_document(&member.root, &document_text(&member.name, config.level, outcome)))?;
    let s1_total: usize = outcomes.iter().map(|outcome| outcome.s1.len()).sum();
    let s2_total: usize = outcomes.iter().map(|outcome| outcome.s2.len()).sum();
    Ok(conform_status(config.level, combined_total(s1_total, s2_total))?)
}

/// The count the deny threshold is compared with: S1's findings and S2's,
/// together.
#[implements(spec::TheDenyThresholdCountsS1AndS2FindingsTogether)]
fn combined_total(s1_total: usize, s2_total: usize) -> usize {
    s1_total + s2_total
}

/// The run's exit status: a refusal naming the total only at deny with any
/// finding, the total being [`combined_total`]'s count of S1's and S2's.
#[implements(
    spec::FindingsAtWarnNeverFailTheRun,
    spec::FindingsAtDenyWithZeroTotalAnswerOk,
    spec::FindingsAtDenyFailNamingTheCombinedTotal
)]
fn conform_status(level: Level, total: usize) -> Result<(), ConformanceError> {
    if level == Level::Deny && total > 0 {
        Err(format!("{total} S1+S2 findings at conformance level deny").into())
    } else {
        Ok(())
    }
}

/// Accepts only the empty argument list, refusing any other by its first
/// argument's name.
#[implements(spec::AnyArgumentIsRejectedByName)]
fn no_arguments(args: &[String]) -> Result<(), ConformanceError> {
    match args {
        [] => Ok(()),
        [flag, ..] => Err(format!("unknown argument `{flag}` for conform; it takes none").into()),
    }
}

/// Runs `conform` for the project the current directory belongs to; any
/// argument is rejected by name.
#[implements(spec::AnyArgumentIsRejectedByName)]
pub fn run(args: &[String]) -> Result<(), ConformanceError> {
    no_arguments(args)?;
    let project = Project::load()?;
    report(&project).map_err(ConformanceError::from)
}

#[cfg(test)]
mod tests {
    //! One validation per claim of `spec.rs`.
    //!
    //! Nothing here spawns a process. Nothing touches the filesystem either,
    //! save the validations of `write_document`, `claim_slice`,
    //! `slice_counts_from` and `outcome_from`, each under a scratch directory
    //! of its own: `write_document`'s write a crate's document there, and are
    //! refused under a crate root that is a file; the other three read real
    //! layout through a `Project` parsed from a `cargo metadata` document
    //! written here, over the scratch workspace `companion_fixture` builds — a
    //! library, `host`, holding the module slices `zeta` and `mid` and the
    //! presence of a proc-macro crate, `host-macros`, whose manifest names
    //! `host` as its companion. Everywhere else every edge, claim row and
    //! signature is written by hand, every dump is a literal string, and every
    //! signature's file lies under the synthetic root `/ws`, so the join is
    //! exercised on rebasing alone.
    //!
    //! Every expectation is a literal, save the `slice_counts` of
    //! `outcome_from`'s answer, which its claim states as `slice_counts_from`'s
    //! own answer over the same claims; and each fixture varies the dimension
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
    //!
    //! For S1: a negated claim, a free verb's templates and a lone `*`, a
    //! template needing an object or an owner the claim leaves empty, and each
    //! of those gates given edges that would otherwise give every kind of line;
    //! a mark before a path and before a bare identifier; an object and an
    //! owner that differ, neither `_`, so a swapped or dropped placeholder
    //! shows; `Self` as a whole token and inside `SelfRef`, `TSelf` and
    //! `SelfDestruct`; each side of a comparison failing to parse; `_`, paths
    //! differing in their last segment and in their argument count, tuples of
    //! different arity, references differing only in mutability, and shapes
    //! the matcher does not name; templates whose verdicts differ, in both
    //! orders; and a claim's citing edges one by one — two that do not match,
    //! one that does beside one that does not, one citing another claim, one
    //! joining no single signature, and the actor's own unjoinable edge, which
    //! S2-noun reports too.
    //!
    //! For the count document: a claim in a companion's presence, one in a
    //! module slice, a crate-root claim whose segment no slice of its crate
    //! claims, one whose segment no slice owns, and one whose name has no
    //! second segment at all; a slice's unjoinable and unmatchable lines beside
    //! its findings; a `(no slice)` entry above zero, at zero and absent,
    //! beside an ordinary entry it sorts before; a level other than the
    //! default; lines handed out of their sorted order; and an outcome holding
    //! a line of each of its four kinds, from two claims whose own order is not
    //! their lines' sorted order.

    use std::path::PathBuf;

    use lid_rs::validates;
    use serde_json::json;

    use super::*;
    use crate::phase::fixture;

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
    /// A response object naming a noun type, by its full link path.
    const SESSION: &str = "crate::auth::Session";
    /// The owner of [`SESSION`]: its link path with its last segment removed.
    const AUTH: &str = "crate::auth";
    /// A response object naming an enum's variant, by its marked link path.
    const BACKEND: &str = "variant@crate::errors::AuthError::Backend";
    /// The owner of [`BACKEND`]: the enum the variant belongs to.
    const AUTH_ERROR: &str = "crate::errors::AuthError";
    /// The lexicon's templates for the verb `return`.
    const RETURN: &[&str] = &["-> Result<{object}, _>", "-> {object}"];
    /// The lexicon's template for the verb `reject`.
    const REJECT: &[&str] = &["-> Result<_, {owner}>"];
    /// The lexicon's templates for the verbs `emit` and `log`.
    const EMIT: &[&str] = &["-> Result<(), _>", "-> ()"];
    /// S1's finding for the `lookup` implementer of [`REJECTS`], read against
    /// [`RETURN`] bound to [`SESSION`].
    const LOOKUP_FINDING: &str =
        "app::auth::spec::Rejects: S1: app::auth::lookup's return type matches none of the verb's templates";
    /// S1's finding for the `resume` implementer of [`REJECTS`], read against
    /// [`RETURN`] bound to [`SESSION`].
    const RESUME_FINDING: &str =
        "app::auth::spec::Rejects: S1: app::auth::resume's return type matches none of the verb's templates";
    /// S1's unmatchable line for the `restore` implementer of [`REJECTS`],
    /// whose return does not parse.
    const RESTORE_UNMATCHABLE: &str =
        "app::auth::spec::Rejects: S1: app::auth::restore's return type could not be compared to the verb's templates";
    /// The join's line for the `login` edge of [`REJECTS`], which no signature
    /// in [`s1_signatures`] matches.
    const LOGIN_UNJOINABLE: &str = "app::auth::spec::Rejects: app::auth::login matches no signature";
    /// The join's line for the `check` edge of [`REJECTS`], which two
    /// signatures in [`s1_signatures`] match.
    const CHECK_AMBIGUOUS: &str = "app::auth::spec::Rejects: app::auth::check matches 2 signatures, ambiguous";

    /// The synthetic workspace root, as a path.
    fn root() -> &'static Path {
        Path::new(ROOT)
    }

    /// A claim row with that name, actor and subject, and none of the fields
    /// only S1 reads: no object and no owner, not negated, and no templates.
    fn claim(name: &str, actor: &str, subject: &str) -> ClaimRow {
        ClaimRow {
            name: name.to_string(),
            actor: actor.to_string(),
            subject: subject.to_string(),
            object: String::new(),
            owner: String::new(),
            negated: false,
            templates: Vec::new(),
        }
    }

    /// A claim row for S1 with that name, object, owner and templates, naming
    /// no actor and no subject, and not negated. A fixture that negates the
    /// claim, or needs its actor or subject too, overrides the field with
    /// struct-update syntax over this row.
    fn s1_claim(name: &str, object: &str, owner: &str, templates: &[&str]) -> ClaimRow {
        ClaimRow { object: object.to_string(), owner: owner.to_string(), templates: strings(templates), ..claim(name, "", "") }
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

    /// `declared` with `returns` written as its return type.
    fn returning(declared: Signature, returns: &str) -> Signature {
        Signature { returns: Some(returns.to_string()), ..declared }
    }

    /// `written` parsed as the `syn` node a fixture needs; every fixture is
    /// written to parse.
    fn parsed<T: syn::parse::Parse>(written: &str) -> T {
        syn::parse_str(written).expect("a fixture parses as the node it is written for")
    }

    /// Angle-bracketed path arguments, written as `written`.
    fn angled(written: &str) -> syn::PathArguments {
        syn::PathArguments::AngleBracketed(parsed(written))
    }

    /// The signatures S1's per-edge fixtures join against, all in [`FILE`]:
    /// `open`, a method of `Session` returning `Self`, which reads as
    /// [`SESSION`]; `lookup` and `resume`, whose returns match neither of
    /// [`RETURN`]'s templates bound to it; `check`, declared twice, returning
    /// neither; and `restore`, whose return does not parse. None is named
    /// `login`.
    fn s1_signatures() -> [Signature; 6] {
        [
            returning(method(FILE, "Session", "open", &["&str"]), "Self"),
            returning(signature(FILE, "lookup", &[]), "Option<Session>"),
            returning(signature(FILE, "resume", &[]), "Result<Account, Error>"),
            returning(signature(FILE, "check", &[]), "Option<Session>"),
            returning(signature(FILE, "check", &["u32"]), "Option<Session>"),
            returning(signature(FILE, "restore", &[]), "Option<"),
        ]
    }

    /// One claim, named `name` and naming no role, paired with those S1
    /// findings, S2 findings, unjoinable lines and unmatchable lines.
    fn claimed(
        name: &str,
        s1: &[&str],
        s2: &[&str],
        unjoinable: &[&str],
        unmatchable: &[&str],
    ) -> (ClaimRow, PerClaimLines) {
        let lines =
            PerClaimLines { s1: strings(s1), s2: strings(s2), unjoinable: strings(unjoinable), unmatchable: strings(unmatchable) };
        (claim(name, "", ""), lines)
    }

    /// Per-slice counts, written as `(slice, count)` pairs.
    fn counts(entries: &[(&str, usize)]) -> BTreeMap<String, usize> {
        entries.iter().map(|(slice, count)| ((*slice).to_string(), *count)).collect()
    }

    /// Where `text` stands in `document`, which holds it exactly once.
    fn once_at(document: &str, text: &str) -> usize {
        assert_eq!(document.matches(text).count(), 1, "{text:?} stands exactly once in {document}");
        document.find(text).expect("a text standing once is found")
    }

    // ---- Fixtures: a scratch workspace, read through its own layout ---------------

    /// A fresh, canonical scratch directory.
    fn scratch(name: &str) -> PathBuf {
        fixture::scratch(name).canonicalize().expect("the scratch root")
    }

    /// Writes one file under `root`, creating the directories above it.
    fn write_at(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("the path has a parent")).expect("create the directories");
        std::fs::write(path, content).expect("write the file");
    }

    /// One member's package node: its manifest directory `dir`, its one
    /// target's kind, and the `[package.metadata.lid_rs] companion` it names,
    /// where it names one.
    fn package_node(name: &str, dir: &Path, kind: &str, companion: Option<&str>) -> String {
        let package_metadata = companion
            .map_or_else(|| "null".to_string(), |companion| format!(r#"{{"lid_rs":{{"companion":"{companion}"}}}}"#));
        format!(
            r#"{{"name":"{name}","manifest_path":"{}","metadata":{package_metadata},"targets":[{{"kind":["{kind}"],"name":"{name}"}}]}}"#,
            dir.join("Cargo.toml").display()
        )
    }

    /// The `cargo metadata` document for a workspace at `root` holding those
    /// package nodes, with that `shape` node.
    fn metadata_of(root: &Path, packages: &[String], shape: Option<&str>) -> String {
        let workspace_metadata =
            shape.map_or_else(|| "null".to_string(), |shape| format!(r#"{{"lid_rs":{{"shape":{shape}}}}}"#));
        format!(
            r#"{{"workspace_root":"{}","target_directory":"{}","metadata":{workspace_metadata},"packages":[{}]}}"#,
            root.display(),
            root.join("target").display(),
            packages.join(",")
        )
    }

    /// The project at `root` holding those package nodes, naming no `shape`.
    fn project_of(root: &Path, packages: &[String]) -> Project {
        Project::from_json(&metadata_of(root, packages, None)).expect("the metadata document parses")
    }

    /// A scratch workspace of two members: `host`, a library that is itself no
    /// slice and holds the module slices `zeta` and `mid`; and `host-macros`,
    /// a proc-macro crate that is a crate-root slice and whose manifest names
    /// `host` as its companion, so that `host/src/host_macros` is its presence
    /// in `host` — the shape `lid-rs-macros` has in `lid-rs`.
    fn companion_fixture(name: &str) -> (PathBuf, Project) {
        let root = scratch(name);
        for (relative, content) in [
            ("host-macros/src/lld.md", "# host-macros\n"),
            ("host-macros/src/lib.rs", "//! The host-macros crate.\n"),
            ("host/src/lib.rs", "pub mod zeta;\npub mod mid;\nmod host_macros;\n"),
            ("host/src/zeta/lld.md", "# zeta\n"),
            ("host/src/mid/lld.md", "# mid\n"),
            ("host/src/host_macros/mod.rs", "//! Host-macros' presence in host.\n"),
            ("host/src/host_macros/spec.rs", "//! Claims of host-macros.\n"),
            ("host/src/host_macros/expand.rs", "//! A leaf citing host-macros' claims.\n"),
        ] {
            write_at(&root, relative, content);
        }
        let project = project_of(
            &root,
            &[
                package_node("host", &root.join("host"), "lib", None),
                package_node("host-macros", &root.join("host-macros"), "proc-macro", Some("host")),
            ],
        );
        (root, project)
    }

    // ---- The subcommand takes no argument -----------------------------------------

    #[test]
    #[validates(spec::AnyArgumentIsRejectedByName)]
    fn any_argument_is_rejected_by_name() {
        let one = String::from(run(&strings(&["--verbose"])).expect_err("an argument is refused"));
        let two = String::from(run(&strings(&["--first", "--second"])).expect_err("arguments are refused"));
        assert!(one.contains("--verbose"), "the refusal names the argument: {one}");
        assert!(two.contains("--first"), "the refusal names the first argument: {two}");
        assert!(no_arguments(&[]).is_ok(), "the empty list is accepted");
    }

    // ---- Configuration: the `conformance` node ------------------------------------

    #[test]
    #[validates(spec::AnAbsentConformanceNodeIsAnEmptyTable)]
    fn an_absent_conformance_node_is_an_empty_table() {
        assert_eq!(table_of(None).unwrap(), Map::new());
    }

    #[test]
    #[validates(spec::APresentConformanceObjectIsCarriedUnchanged)]
    fn a_present_conformance_object_is_carried_unchanged() {
        let written = json!({"level": "deny", "aliases": {"Account": "Customer"}});
        let unknown = json!({"unknown": 7});
        assert_eq!(table_of(Some(Foreign(&written))).unwrap(), object(&written));
        assert_eq!(table_of(Some(Foreign(&unknown))).unwrap(), object(&unknown));
    }

    #[test]
    #[validates(spec::AConformanceNodeThatIsNotATableIsRefusedNamingIt)]
    fn a_conformance_node_that_is_not_a_table_is_refused_naming_it() {
        for node in [json!("strict"), json!([1, 2]), json!(7), json!(true)] {
            let refused = String::from(table_of(Some(Foreign(&node))).expect_err("a node that is not a table is refused"));
            assert!(refused.contains("conformance"), "{node}: {refused}");
        }
    }

    // ---- Configuration: `level` ---------------------------------------------------

    #[test]
    #[validates(spec::AnAbsentLevelIsWarn)]
    fn an_absent_level_is_warn() {
        assert_eq!(level_of(None).unwrap(), Level::Warn);
        assert_eq!(level_of(Some(Foreign(&json!("deny")))).unwrap(), Level::Deny, "a present value is read, not defaulted");
    }

    #[test]
    #[validates(spec::TheStringWarnIsReadAsWarn)]
    fn the_string_warn_is_read_as_warn() {
        assert_eq!(level_spelled(Foreign(&json!("warn"))).unwrap(), Level::Warn);
    }

    #[test]
    #[validates(spec::TheStringDenyIsReadAsDeny)]
    fn the_string_deny_is_read_as_deny() {
        assert_eq!(level_spelled(Foreign(&json!("deny"))).unwrap(), Level::Deny);
    }

    #[test]
    #[validates(spec::AnyOtherLevelIsRefusedNamingIt)]
    fn any_other_level_is_refused_naming_it() {
        for (value, written) in [(json!("denny"), "denny"), (json!("Deny"), "Deny"), (json!(42), "42"), (json!(false), "false")] {
            let refused = String::from(level_spelled(Foreign(&value)).expect_err("any other level is refused"));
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
    #[validates(spec::AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb)]
    fn a_claim_line_parses_its_name_roles_object_owner_and_negation_past_the_verb() {
        // Every stored field differs from every other and from the verb, so a
        // field read from the wrong position is a different row. The first
        // line carries two templates, the second is negated and carries `*`
        // alone, and the third is a free claim's: seven fields after `CLAIM`,
        // its name, five empty and `false`, and no template.
        let output = "LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::login\tcrate::auth::Credentials\tcrate::auth::Session\tcrate::auth\tfalse\t-> Result<{object}, _>\t-> {object}\n\
                      LID-DUMP\tCLAIM\tapp::store::spec::Keeps\tfail\tcrate::store::save\tcrate::store::Store\tvariant@crate::store::Refusal::Full\tcrate::store::Refusal\ttrue\t*\n\
                      LID-DUMP\tCLAIM\tapp::auth::spec::Free\t\t\t\t\t\tfalse\n";
        let keeps = s1_claim(KEEPS, "variant@crate::store::Refusal::Full", "crate::store::Refusal", &["*"]);
        assert_eq!(
            parse_dump_lines(output),
            (
                Vec::new(),
                vec![
                    ClaimRow { actor: LOGIN.to_string(), subject: CREDENTIALS.to_string(), ..s1_claim(REJECTS, SESSION, AUTH, RETURN) },
                    ClaimRow {
                        actor: "crate::store::save".to_string(),
                        subject: "crate::store::Store".to_string(),
                        negated: true,
                        ..keeps
                    },
                    claim("app::auth::spec::Free", "", ""),
                ],
            ),
        );
    }

    #[test]
    #[validates(spec::AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored)]
    fn a_claim_line_too_short_to_carry_its_roles_object_owner_and_negation_past_the_verb_is_ignored() {
        // Four, five and six fields after `CLAIM` are too short; the seventh,
        // the negation, completes the line.
        let through_subject = "LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::login\tcrate::auth::Credentials";
        assert_eq!(
            [
                claim_row_in(through_subject),
                claim_row_in(&format!("{through_subject}\tcrate::auth::Session")),
                claim_row_in(&format!("{through_subject}\tcrate::auth::Session\tcrate::auth")),
                claim_row_in(&format!("{through_subject}\tcrate::auth::Session\tcrate::auth\tfalse")),
            ],
            [
                None,
                None,
                None,
                Some(ClaimRow { actor: LOGIN.to_string(), subject: CREDENTIALS.to_string(), ..s1_claim(REJECTS, SESSION, AUTH, &[]) }),
            ],
        );
    }

    #[test]
    #[validates(spec::ALineOfNeitherKindIsIgnored)]
    fn a_line_of_neither_kind_is_ignored() {
        let output = "running 1 test\n\
                      LID-DUMP\tSPEC\tapp::auth::spec::Rejects\tapp/src/auth/spec.rs\t12\n\
                      LID-DUMP\tIMPL\tapp::auth::spec::Rejects\tapp::auth::login\tapp/src/auth/mod.rs\n\
                      LID-DUMP\tVALID\tapp::store::spec::Keeps\tapp::store::tests::keeps\tapp/src/store/mod.rs\n\
                      LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::login\tcrate::auth::Credentials\t\t\tfalse\n\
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

    // ---- S1: whether a claim is checked at all ------------------------------------

    #[test]
    #[validates(spec::ANegatedClaimHasNoS1Line)]
    fn a_negated_claim_has_no_s1_line() {
        // The second claim also leaves its object empty: negation is read
        // before the binding gap.
        assert_eq!(
            [
                s1_applicability(&ClaimRow { negated: true, ..s1_claim(REJECTS, SESSION, AUTH, RETURN) }),
                s1_applicability(&ClaimRow { negated: true, ..s1_claim(REJECTS, "", AUTH, RETURN) }),
            ],
            [S1Gate::Skip, S1Gate::Skip],
        );
    }

    #[test]
    #[validates(spec::AFreeVerbHasNoS1Line)]
    fn a_free_verb_has_no_s1_line() {
        assert_eq!(
            [
                s1_applicability(&s1_claim(REJECTS, SESSION, AUTH, &[])),
                s1_applicability(&s1_claim(REJECTS, "", "", &["*"])),
            ],
            [S1Gate::Skip, S1Gate::Skip],
        );
    }

    #[test]
    #[validates(spec::ABindingGapAnswersNothingToBind)]
    fn a_binding_gap_answers_nothing_to_bind() {
        assert_eq!(
            [
                s1_applicability(&s1_claim(REJECTS, "", AUTH, RETURN)),
                s1_applicability(&s1_claim(REJECTS, BACKEND, "", REJECT)),
            ],
            [S1Gate::NothingToBind, S1Gate::NothingToBind],
        );
    }

    #[test]
    #[validates(spec::ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies)]
    fn a_non_negated_templated_claim_with_no_binding_gap_answers_applies() {
        // `emit`'s templates need neither field, so leaving both empty is no gap.
        assert_eq!(
            [
                s1_applicability(&s1_claim(REJECTS, SESSION, AUTH, RETURN)),
                s1_applicability(&s1_claim(REJECTS, BACKEND, AUTH_ERROR, REJECT)),
                s1_applicability(&s1_claim(REJECTS, "", "", EMIT)),
            ],
            [S1Gate::Applies, S1Gate::Applies, S1Gate::Applies],
        );
    }

    #[test]
    #[validates(spec::ATemplatedVerbsOwnTemplatesMakeS1Applicable)]
    fn a_templated_verbs_own_templates_make_s1_applicable() {
        // The last holds `*` beside a template, and so is not exactly `["*"]`.
        assert_eq!(
            [
                s1_applies(&strings(RETURN)),
                s1_applies(&strings(REJECT)),
                s1_applies(&strings(EMIT)),
                s1_applies(&strings(&["*", "-> ()"])),
            ],
            [true, true, true, true],
        );
    }

    #[test]
    #[validates(spec::AFreeVerbsOwnTemplatesMakeS1Inapplicable)]
    fn a_free_verbs_own_templates_make_s1_inapplicable() {
        assert_eq!([s1_applies(&[]), s1_applies(&strings(&["*"]))], [false, false]);
    }

    #[test]
    #[validates(spec::ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind)]
    fn a_template_needing_an_absent_object_or_owner_has_nothing_to_bind() {
        // The third claim's first template needs nothing; its second needs the
        // object the claim leaves empty.
        let no_object = s1_claim(REJECTS, "", AUTH, RETURN);
        let no_owner = s1_claim(REJECTS, BACKEND, "", REJECT);
        let second_needs_it = s1_claim(REJECTS, "", AUTH, &["-> ()", "-> {object}"]);
        assert_eq!(
            [
                s1_binding_gap(&no_object),
                s1_binding_gap(&no_owner),
                s1_binding_gap(&second_needs_it),
                template_needs_absent_field("-> {object}", &no_object),
                template_needs_absent_field("-> Result<_, {owner}>", &no_owner),
            ],
            [true, true, true, true, true],
        );
    }

    #[test]
    #[validates(spec::ATemplateWithItsNeededFieldPresentIsNotABindingGap)]
    fn a_template_with_its_needed_field_present_is_not_a_binding_gap() {
        // Each claim leaves empty the one field its template does not name, so a
        // placeholder read against the other field answers `true`.
        let object_only = s1_claim(REJECTS, SESSION, "", RETURN);
        let owner_only = s1_claim(REJECTS, "", AUTH_ERROR, REJECT);
        let neither = s1_claim(REJECTS, "", "", EMIT);
        assert_eq!(
            [
                template_needs_absent_field("-> {object}", &object_only),
                template_needs_absent_field("-> Result<{object}, _>", &object_only),
                template_needs_absent_field("-> Result<_, {owner}>", &owner_only),
                template_needs_absent_field("-> ()", &neither),
            ],
            [false, false, false, false],
        );
    }

    #[test]
    #[validates(spec::ATemplateWithBothFieldsPresentHasNoBindingGap)]
    fn a_template_with_both_fields_present_has_no_binding_gap() {
        assert_eq!(
            [
                s1_binding_gap(&s1_claim(REJECTS, SESSION, "", RETURN)),
                s1_binding_gap(&s1_claim(REJECTS, BACKEND, AUTH_ERROR, REJECT)),
                s1_binding_gap(&s1_claim(REJECTS, "", "", EMIT)),
                s1_binding_gap(&s1_claim(REJECTS, SESSION, AUTH, &["-> ()", "-> Result<{object}, {owner}>"])),
            ],
            [false, false, false, false],
        );
    }

    // ---- S1: binding a template ---------------------------------------------------

    #[test]
    #[validates(spec::AMarkIsStrippedBeforeTakingTheLastSegment)]
    fn a_mark_is_stripped_before_taking_the_last_segment() {
        // The first catches a body that stops at `unmarked`; the second, a body
        // that never calls it, `last_segment` finding no `::` in `variant@B`.
        assert_eq!([bound_field("variant@crate::a::B"), bound_field("variant@B")], ["B", "B"]);
    }

    #[test]
    #[validates(spec::AFieldWithNoMarkIsUnchangedBeforeTakingItsLastSegment)]
    fn a_field_with_no_mark_is_unchanged_before_taking_its_last_segment() {
        assert_eq!([unmarked("crate::a::B"), unmarked("B"), unmarked("")], ["crate::a::B", "B", ""]);
    }

    #[test]
    #[validates(spec::AMarkedFieldAnswersTheTextAfterTheMark)]
    fn a_marked_field_answers_the_text_after_the_mark() {
        assert_eq!(
            [unmarked("variant@crate::a::B"), unmarked("fn@crate::auth::open"), unmarked("variant@B")],
            ["crate::a::B", "crate::auth::open", "B"],
        );
    }

    #[test]
    #[validates(spec::AnObjectPlaceholderBecomesTheBoundObjectsLastSegment)]
    fn an_object_placeholder_becomes_the_bound_objects_last_segment() {
        // The object and the owner differ and neither is `_`: a swapped, a
        // dropped or a wildcarded placeholder each answers something else.
        let row = s1_claim(REJECTS, SESSION, AUTH_ERROR, RETURN);
        let marked = s1_claim(REJECTS, "variant@crate::auth::Outcome::Opened", "crate::auth::Outcome", RETURN);
        assert_eq!(
            [
                bound_template("-> Result<{object}, _>", &row),
                bound_template("-> {object}", &row),
                bound_template("-> Result<{object}, {owner}>", &row),
                bound_template("-> {object}", &marked),
            ],
            ["-> Result<Session, _>", "-> Session", "-> Result<Session, AuthError>", "-> Opened"],
        );
    }

    #[test]
    #[validates(spec::AnOwnerPlaceholderBecomesTheBoundOwnersLastSegment)]
    fn an_owner_placeholder_becomes_the_bound_owners_last_segment() {
        // As above, the object and the owner differ and neither is `_`; the
        // last claim's owner keeps the mark its object's link carried.
        let row = s1_claim(REJECTS, BACKEND, AUTH_ERROR, REJECT);
        let marked = s1_claim(REJECTS, BACKEND, "variant@crate::errors::AuthError", REJECT);
        assert_eq!(
            [
                bound_template("-> Result<_, {owner}>", &row),
                bound_template("-> Result<{object}, {owner}>", &row),
                bound_template("-> Result<_, {owner}>", &marked),
            ],
            ["-> Result<_, AuthError>", "-> Result<Backend, AuthError>", "-> Result<_, AuthError>"],
        );
    }

    // ---- S1: the return type an implementer is read as ----------------------------

    #[test]
    #[validates(spec::ANoWrittenReturnIsReadAsUnit)]
    fn a_no_written_return_is_read_as_unit() {
        // The last fixture writes a return, and it is read as written.
        let emits = s1_claim(REJECTS, "", "", EMIT);
        let returns = s1_claim(REJECTS, SESSION, AUTH, RETURN);
        assert_eq!(
            [
                template_matches("-> ()", &emits, None),
                template_matches("-> Result<(), _>", &emits, None),
                template_matches("-> {object}", &returns, None),
                template_matches("-> Result<{object}, _>", &returns, Some("Result<Session, Error>")),
            ],
            [TemplateVerdict::Match, TemplateVerdict::NoMatch, TemplateVerdict::NoMatch, TemplateVerdict::Match],
        );
    }

    #[test]
    #[validates(spec::AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace)]
    fn an_arrow_with_no_following_space_answers_the_same_verdict_as_one_with_a_space() {
        let claim = s1_claim(REJECTS, SESSION, AUTH, RETURN);
        assert_eq!(
            [template_matches("->{object}", &claim, Some("Session")), template_matches("-> {object}", &claim, Some("Session"))],
            [TemplateVerdict::Match, TemplateVerdict::Match],
        );
    }

    #[test]
    #[validates(spec::ASelfReturnSubstitutesTheSignaturesOwner)]
    fn a_self_return_substitutes_the_signatures_owner() {
        // The second owner is written as `syn`'s printer spaces a generic path,
        // and reads as its normalised last segment.
        let open = method(FILE, "Session", "open", &["&str"]);
        let generic = method(FILE, "crate :: auth :: Session < 'a >", "open", &["&str"]);
        assert_eq!(
            [
                owner_matched_returns(&returning(open.clone(), "Self")),
                owner_matched_returns(&returning(generic, "Result < Self , Error >")),
                owner_matched_returns(&returning(open.clone(), "Option < u32 >")),
                owner_matched_returns(&open),
            ],
            [
                Some("Session".to_string()),
                Some("Result < Session , Error >".to_string()),
                Some("Option < u32 >".to_string()),
                None,
            ],
        );
    }

    #[test]
    #[validates(spec::AnOwnerlessSignaturesReturnIsUnchanged)]
    fn an_ownerless_signatures_return_is_unchanged() {
        let open = signature(FILE, "open", &["&str"]);
        assert_eq!(
            [owner_matched_returns(&returning(open.clone(), "Result < Session , Error >")), owner_matched_returns(&open)],
            [Some("Result < Session , Error >".to_string()), None],
        );
    }

    #[test]
    #[validates(spec::AWholeIdentifierSelfIsReplacedByTheOwner)]
    fn a_whole_identifier_self_is_replaced_by_the_owner() {
        assert_eq!(
            [
                self_substituted("Self", "Session"),
                self_substituted("Box<Self>", "Session"),
                self_substituted("&Self", "Session"),
                self_substituted("Option<Self>", "Session"),
                self_substituted("Result < Self , Self >", "Session"),
                self_substituted("Result<Self, SelfRef>", "Session"),
            ],
            [
                "Session",
                "Box<Session>",
                "&Session",
                "Option<Session>",
                "Result < Session , Session >",
                "Result<Session, SelfRef>",
            ],
        );
    }

    #[test]
    #[validates(spec::OnlyTheWholeIdentifierSelfIsReplaced)]
    fn only_the_whole_identifier_self_is_replaced() {
        assert_eq!(
            [
                self_substituted("SelfRef", "Session"),
                self_substituted("TSelf", "Session"),
                self_substituted("SelfDestruct", "Session"),
                self_substituted("Option<TSelf>", "Session"),
                self_substituted("Self_", "Session"),
            ],
            ["SelfRef", "TSelf", "SelfDestruct", "Option<TSelf>", "Self_"],
        );
    }

    // ---- S1: the structural match -------------------------------------------------

    #[test]
    #[validates(spec::AParseFailureOnEitherSideIsUnmatchable)]
    fn a_parse_failure_on_either_side_is_unmatchable() {
        let unparseable = syn::parse_str::<syn::Type>("not(valid").ok();
        assert_eq!(
            [
                parsed_verdict(unparseable.as_ref().map(Foreign), Some(Foreign(&parsed("String")))),
                parsed_verdict(Some(Foreign(&parsed("String"))), unparseable.as_ref().map(Foreign)),
                parsed_verdict(unparseable.as_ref().map(Foreign), syn::parse_str::<syn::Type>("Option<").ok().as_ref().map(Foreign)),
            ],
            [TemplateVerdict::Unmatchable, TemplateVerdict::Unmatchable, TemplateVerdict::Unmatchable],
        );
    }

    #[test]
    #[validates(spec::AParsedPairIsMatchedStructurally)]
    fn a_parsed_pair_is_matched_structurally() {
        // The second pair is not equal: `_` matches `Error` only structurally.
        assert_eq!(
            [
                parsed_verdict(Some(Foreign(&parsed("String"))), Some(Foreign(&parsed("String")))),
                parsed_verdict(Some(Foreign(&parsed("Result<Session, _>"))), Some(Foreign(&parsed("Result<Session, Error>")))),
            ],
            [TemplateVerdict::Match, TemplateVerdict::Match],
        );
    }

    #[test]
    #[validates(spec::AParsedPairThatDoesNotStructurallyMatchIsNoMatch)]
    fn a_parsed_pair_that_does_not_structurally_match_is_no_match() {
        assert_eq!(
            [
                parsed_verdict(Some(Foreign(&parsed("String"))), Some(Foreign(&parsed("usize")))),
                parsed_verdict(Some(Foreign(&parsed("Result<(), _>"))), Some(Foreign(&parsed("io::Result<()>")))),
            ],
            [TemplateVerdict::NoMatch, TemplateVerdict::NoMatch],
        );
    }

    #[test]
    #[validates(spec::AnInferredTemplateMatchesAnyActualType)]
    fn an_inferred_template_matches_any_actual_type() {
        let inferred: syn::Type = parsed("_");
        assert_eq!(
            [
                type_matches(Foreign(&inferred), Foreign(&parsed("String"))),
                type_matches(Foreign(&inferred), Foreign(&parsed("()"))),
                type_matches(Foreign(&inferred), Foreign(&parsed("&mut Session"))),
                type_matches(Foreign(&inferred), Foreign(&parsed("Option<Session>"))),
                type_matches(Foreign(&inferred), Foreign(&parsed("[u8; 4]"))),
                type_matches(Foreign(&inferred), Foreign(&parsed("_"))),
            ],
            [true, true, true, true, true, true],
        );
    }

    #[test]
    #[validates(spec::DifferingTypeShapesNeverMatch)]
    fn differing_type_shapes_never_match() {
        assert_eq!(
            [
                type_matches(Foreign(&parsed("Session")), Foreign(&parsed("()"))),
                type_matches(Foreign(&parsed("()")), Foreign(&parsed("Session"))),
                type_matches(Foreign(&parsed("&Session")), Foreign(&parsed("Session"))),
                type_matches(Foreign(&parsed("Session")), Foreign(&parsed("&Session"))),
                type_matches(Foreign(&parsed("Vec<u8>")), Foreign(&parsed("[u8]"))),
            ],
            [false, false, false, false, false],
        );
    }

    #[test]
    #[validates(spec::MatchingPathsCompareTheirLastSegmentAndArguments)]
    fn matching_paths_compare_their_last_segment_and_arguments() {
        // `Result<{object}, _>` bound to `Session`, against a matching return,
        // one qualified differently, one with a different argument, and the
        // alias `io::Result`, which takes one argument, not two. The two after
        // `auth::Session` nest a tuple and a reference holding `_` in their arguments.
        assert_eq!(
            [
                type_matches(Foreign(&parsed("Result<Session, _>")), Foreign(&parsed("Result<Session, Error>"))),
                type_matches(Foreign(&parsed("Result<Session, _>")), Foreign(&parsed("std::result::Result<Session, io::Error>"))),
                type_matches(Foreign(&parsed("Result<Session, _>")), Foreign(&parsed("Result<Account, Error>"))),
                type_matches(Foreign(&parsed("Result<(), _>")), Foreign(&parsed("io::Result<()>"))),
                type_matches(Foreign(&parsed("Session")), Foreign(&parsed("auth::Session"))),
                type_matches(Foreign(&parsed("Result<(Session, _), _>")), Foreign(&parsed("Result<(Session, Error), Error>"))),
                type_matches(Foreign(&parsed("Option<&_>")), Foreign(&parsed("Option<&Session>"))),
                path_matches(Foreign(&parsed("Result<Session, _>")), Foreign(&parsed("Result<Session, Error>"))),
                path_matches(Foreign(&parsed("Result<(), _>")), Foreign(&parsed("io::Result<()>"))),
            ],
            [true, true, false, false, true, true, true, true, false],
        );
    }

    #[test]
    #[validates(spec::DifferingLastSegmentIdentifiersNeverMatch)]
    fn differing_last_segment_identifiers_never_match() {
        // The last two agree on their generic arguments or their first segment.
        assert_eq!(
            [
                path_matches(Foreign(&parsed("Session")), Foreign(&parsed("Account"))),
                path_matches(Foreign(&parsed("Result<Session, _>")), Foreign(&parsed("Option<Session>"))),
                path_matches(Foreign(&parsed("Session")), Foreign(&parsed("Session::Account"))),
                path_matches(Foreign(&parsed("Vec<u8>")), Foreign(&parsed("Box<u8>"))),
                path_matches(Foreign(&parsed("auth::Session")), Foreign(&parsed("auth::Account"))),
            ],
            [false, false, false, false, false],
        );
    }

    #[test]
    #[validates(spec::TheGenericArgumentPositionDispatchesOnPathArguments)]
    fn the_generic_argument_position_dispatches_on_path_arguments() {
        // The parenthesized arguments hold a type, `u32`, that is not answered.
        let parenthesized = syn::PathArguments::Parenthesized(parsed("(u32) -> bool"));
        let angle = angled("<'a, Session, Account>");
        let (session, account): (syn::Type, syn::Type) = (parsed("Session"), parsed("Account"));
        assert_eq!(
            [
                generic_arguments(Foreign(&syn::PathArguments::None)),
                generic_arguments(Foreign(&parenthesized)),
                generic_arguments(Foreign(&angle)),
            ],
            [Vec::new(), Vec::new(), vec![&session, &account]],
        );
    }

    #[test]
    #[validates(spec::AngleBracketedArgumentsExtractOnlyTypeArguments)]
    fn angle_bracketed_arguments_extract_only_type_arguments() {
        let mixed: syn::AngleBracketedGenericArguments = parsed("<'a, Session, 3, Account>");
        let lifetimes: syn::AngleBracketedGenericArguments = parsed("<'a, 'b>");
        let reordered: syn::AngleBracketedGenericArguments = parsed("<Account, { N }, Session>");
        let (session, account): (syn::Type, syn::Type) = (parsed("Session"), parsed("Account"));
        assert_eq!(
            [
                angle_bracketed_types(Foreign(&mixed)),
                angle_bracketed_types(Foreign(&lifetimes)),
                angle_bracketed_types(Foreign(&reordered)),
            ],
            [vec![&session, &account], Vec::new(), vec![&account, &session]],
        );
    }

    #[test]
    #[validates(spec::UnequalGenericArgumentCountsNeverMatch)]
    fn unequal_generic_argument_counts_never_match() {
        // Each pair agrees wherever both have an argument: only the count tells
        // them apart. The first is `Result<(), _>` against `io::Result<()>`.
        assert_eq!(
            [
                arguments_match(Foreign(&angled("<(), _>")), Foreign(&angled("<()>"))),
                arguments_match(Foreign(&angled("<Session, _>")), Foreign(&angled("<Session, Error, u32>"))),
                arguments_match(Foreign(&syn::PathArguments::None), Foreign(&angled("<Session>"))),
                arguments_match(Foreign(&angled("<_>")), Foreign(&syn::PathArguments::None)),
            ],
            [false, false, false, false],
        );
    }

    #[test]
    #[validates(spec::EqualCountGenericArgumentsMatchPairwise)]
    fn equal_count_generic_arguments_match_pairwise() {
        // The lifetime is no type argument, so the last pair is one type each.
        assert_eq!(
            [
                arguments_match(Foreign(&angled("<Session, _>")), Foreign(&angled("<Session, Error>"))),
                arguments_match(Foreign(&angled("<Session, Error>")), Foreign(&angled("<Error, Session>"))),
                arguments_match(Foreign(&angled("<_, Session>")), Foreign(&angled("<Error, Account>"))),
                arguments_match(Foreign(&syn::PathArguments::None), Foreign(&syn::PathArguments::None)),
                arguments_match(Foreign(&angled("<'a, Session>")), Foreign(&angled("<Session>"))),
            ],
            [true, false, false, true, true],
        );
    }

    #[test]
    #[validates(spec::MatchingTuplesCompareTheirElementsPairwiseIncludingUnit)]
    fn matching_tuples_compare_their_elements_pairwise_including_unit() {
        assert_eq!(
            [
                tuple_matches(Foreign(&parsed("()")), Foreign(&parsed("()"))),
                tuple_matches(Foreign(&parsed("(Session, _)")), Foreign(&parsed("(Session, Error)"))),
                tuple_matches(Foreign(&parsed("(Session, Error)")), Foreign(&parsed("(Session, Account)"))),
                tuple_matches(Foreign(&parsed("(_, Session)")), Foreign(&parsed("(Error, Account)"))),
            ],
            [true, true, false, false],
        );
    }

    #[test]
    #[validates(spec::MismatchedTupleArityNeverMatches)]
    fn mismatched_tuple_arity_never_matches() {
        // The second pair agrees on every element both tuples hold.
        assert_eq!(
            [
                tuple_matches(Foreign(&parsed("()")), Foreign(&parsed("(u32, bool)"))),
                tuple_matches(Foreign(&parsed("(Session, _)")), Foreign(&parsed("(Session, Error, u32)"))),
                tuple_matches(Foreign(&parsed("(u32, bool)")), Foreign(&parsed("()"))),
            ],
            [false, false, false],
        );
    }

    #[test]
    #[validates(spec::AReferenceMatchesOnlyWithTheSameMutability)]
    fn a_reference_matches_only_with_the_same_mutability() {
        // Every pair's inner types match: only the mutability tells them apart.
        assert_eq!(
            [
                reference_matches(Foreign(&parsed("&Foo")), Foreign(&parsed("&mut Foo"))),
                reference_matches(Foreign(&parsed("&mut Foo")), Foreign(&parsed("&Foo"))),
                reference_matches(Foreign(&parsed("&mut _")), Foreign(&parsed("&Foo"))),
                reference_matches(Foreign(&parsed("&_")), Foreign(&parsed("&mut Foo"))),
            ],
            [false, false, false, false],
        );
    }

    #[test]
    #[validates(spec::MatchingReferencesPeelToTheirInnerTypes)]
    fn matching_references_peel_to_their_inner_types() {
        // A lifetime is not the inner type, and `_` inside is read structurally.
        assert_eq!(
            [
                reference_matches(Foreign(&parsed("&Foo")), Foreign(&parsed("&Foo"))),
                reference_matches(Foreign(&parsed("&mut _")), Foreign(&parsed("&mut Foo"))),
                reference_matches(Foreign(&parsed("&Foo")), Foreign(&parsed("&Bar"))),
                reference_matches(Foreign(&parsed("&'a Session")), Foreign(&parsed("&Session"))),
                reference_matches(Foreign(&parsed("&Result<Session, _>")), Foreign(&parsed("&Result<Session, Error>"))),
            ],
            [true, true, false, true, true],
        );
    }

    #[test]
    #[validates(spec::UnhandledTypeShapesCompareByDerivedEquality)]
    fn unhandled_type_shapes_compare_by_derived_equality() {
        // `[_]` is not `[u8]`: `_` matches anything only where the matcher
        // reads it, and it does not read inside a slice.
        assert_eq!(
            [
                type_matches(Foreign(&parsed("[u8; 4]")), Foreign(&parsed("[u8; 4]"))),
                type_matches(Foreign(&parsed("[u8; 4]")), Foreign(&parsed("[u8; 8]"))),
                type_matches(Foreign(&parsed("[_]")), Foreign(&parsed("[u8]"))),
                type_matches(Foreign(&parsed("!")), Foreign(&parsed("!"))),
                type_matches(Foreign(&parsed("*const u8")), Foreign(&parsed("*mut u8"))),
                token_equal(Foreign(&parsed("[u8; 4]")), Foreign(&parsed("[u8; 4]"))),
                token_equal(Foreign(&parsed("[u8]")), Foreign(&parsed("[u16]"))),
            ],
            [true, false, false, true, false, true, false],
        );
    }

    // ---- S1: a signature's verdict and the lines it gives -------------------------

    #[test]
    #[validates(spec::AMatchOutranksAnUnmatchableTemplateWhichOutranksNoMatch)]
    fn a_match_outranks_an_unmatchable_template_which_outranks_no_match() {
        // `-> Option<` never parses. Each pair of templates is tried in both
        // orders, so neither the first nor the last template decides.
        let session = returning(signature(FILE, "open", &[]), "Session");
        let optional = returning(signature(FILE, "lookup", &[]), "Option<Session>");
        let reversed = s1_claim(REJECTS, SESSION, AUTH, &["-> {object}", "-> Result<{object}, _>"]);
        let unparseable_first = s1_claim(REJECTS, SESSION, AUTH, &["-> Option<", "-> {object}"]);
        let unparseable_last = s1_claim(REJECTS, SESSION, AUTH, &["-> {object}", "-> Option<"]);
        assert_eq!(
            [
                s1_verdict(&s1_claim(REJECTS, SESSION, AUTH, RETURN), &session),
                s1_verdict(&reversed, &session),
                s1_verdict(&unparseable_first, &session),
                s1_verdict(&unparseable_last, &session),
                s1_verdict(&unparseable_first, &optional),
                s1_verdict(&unparseable_last, &optional),
            ],
            [
                TemplateVerdict::Match,
                TemplateVerdict::Match,
                TemplateVerdict::Match,
                TemplateVerdict::Match,
                TemplateVerdict::Unmatchable,
                TemplateVerdict::Unmatchable,
            ],
        );
    }

    #[test]
    #[validates(spec::AJoinedSignatureThatMatchesIsNoS1Finding)]
    fn a_joined_signature_that_matches_is_no_s1_finding() {
        let row = s1_claim(REJECTS, SESSION, AUTH, RETURN);
        assert_eq!(
            s1_lines_for_verdict(TemplateVerdict::Match, &row, &edge(REJECTS, "app::auth::open", FILE)),
            (Vec::new(), Vec::new(), Vec::new()),
        );
    }

    #[test]
    #[validates(spec::AJoinedSignatureThatDoesNotMatchIsAnS1Finding)]
    fn a_joined_signature_that_does_not_match_is_an_s1_finding() {
        let row = s1_claim(REJECTS, SESSION, AUTH, RETURN);
        assert_eq!(
            s1_lines_for_verdict(TemplateVerdict::NoMatch, &row, &edge(REJECTS, "app::auth::lookup", FILE)),
            (strings(&[LOOKUP_FINDING]), Vec::new(), Vec::new()),
        );
    }

    #[test]
    #[validates(spec::AnUnmatchableJoinedSignatureIsReportedNeverAFinding)]
    fn an_unmatchable_joined_signature_is_reported_never_a_finding() {
        let row = s1_claim(REJECTS, SESSION, AUTH, RETURN);
        assert_eq!(
            s1_lines_for_verdict(TemplateVerdict::Unmatchable, &row, &edge(REJECTS, "app::auth::restore", FILE)),
            (Vec::new(), Vec::new(), strings(&[RESTORE_UNMATCHABLE])),
        );
    }

    #[test]
    #[validates(spec::AnS1FindingNamesTheClaimAndImplementerVerbatim)]
    fn an_s1_finding_names_the_claim_and_implementer_verbatim() {
        assert_eq!(
            [
                s1_finding_text(&s1_claim(REJECTS, SESSION, AUTH, RETURN), &edge(REJECTS, "app::auth::lookup", FILE)),
                s1_finding_text(&s1_claim(KEEPS, "", "", EMIT), &edge(KEEPS, "app::store::Store::save", OTHER_FILE)),
            ],
            [
                "app::auth::spec::Rejects: S1: app::auth::lookup's return type matches none of the verb's templates",
                "app::store::spec::Keeps: S1: app::store::Store::save's return type matches none of the verb's templates",
            ],
        );
    }

    #[test]
    #[validates(spec::AnS1UnmatchableLineNamesTheClaimAndImplementerVerbatim)]
    fn an_s1_unmatchable_line_names_the_claim_and_implementer_verbatim() {
        assert_eq!(
            [
                s1_unmatchable_text(&s1_claim(REJECTS, SESSION, AUTH, RETURN), &edge(REJECTS, "app::auth::restore", FILE)),
                s1_unmatchable_text(&s1_claim(KEEPS, "", "", EMIT), &edge(KEEPS, "app::store::Store::save", OTHER_FILE)),
            ],
            [
                "app::auth::spec::Rejects: S1: app::auth::restore's return type could not be compared to the verb's templates",
                "app::store::spec::Keeps: S1: app::store::Store::save's return type could not be compared to the verb's templates",
            ],
        );
    }

    // ---- S1: every citing edge, per claim -----------------------------------------

    #[test]
    #[validates(spec::AnUnjoinableEdgeGivesS1NothingToCheck)]
    fn an_unjoinable_edge_gives_s1_nothing_to_check() {
        // Both `check` signatures return a type neither template matches, so an
        // edge read past its join would give findings.
        let row = s1_claim(REJECTS, SESSION, AUTH, RETURN);
        let signatures = s1_signatures();
        assert_eq!(
            [
                s1_lines_for_edge(&row, &edge(REJECTS, "app::auth::login", FILE), &signatures, root()),
                s1_lines_for_edge(&row, &edge(REJECTS, "app::auth::check", FILE), &signatures, root()),
            ],
            [
                (Vec::new(), strings(&[LOGIN_UNJOINABLE]), Vec::new()),
                (Vec::new(), strings(&[CHECK_AMBIGUOUS]), Vec::new()),
            ],
        );
    }

    #[test]
    #[validates(spec::EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding)]
    fn each_citing_edges_no_match_verdict_becomes_its_own_s1_finding() {
        let row = s1_claim(REJECTS, SESSION, AUTH, RETURN);
        let edges = [edge(REJECTS, "app::auth::lookup", FILE), edge(REJECTS, "app::auth::resume", FILE)];
        let signatures = s1_signatures();
        let two_findings = (strings(&[LOOKUP_FINDING, RESUME_FINDING]), Vec::new(), Vec::new());
        assert_eq!(s1_applies_lines(&row, &edges, &signatures, root()), two_findings);
        assert_eq!(s1_lines_for(&row, &edges, &signatures, root()), two_findings);
    }

    #[test]
    #[validates(spec::ANonCitingEdgeContributesNoS1Line)]
    fn a_non_citing_edge_contributes_no_s1_line() {
        // Citing this claim, `lookup`, `login` and `restore` would each give a
        // line; here they cite another, alone and beside one citing this one.
        let row = s1_claim(REJECTS, SESSION, AUTH, RETURN);
        let lookup = edge(KEEPS, "app::auth::lookup", FILE);
        let login = edge(KEEPS, "app::auth::login", FILE);
        let restore = edge(KEEPS, "app::auth::restore", FILE);
        let others = [lookup.clone(), login.clone(), restore.clone()];
        let beside = [lookup, edge(REJECTS, "app::auth::resume", FILE), login, restore];
        let signatures = s1_signatures();
        let resume_alone = (strings(&[RESUME_FINDING]), Vec::new(), Vec::new());
        assert_eq!(s1_applies_lines(&row, &others, &signatures, root()), (Vec::new(), Vec::new(), Vec::new()));
        assert_eq!(s1_applies_lines(&row, &beside, &signatures, root()), resume_alone);
        assert_eq!(s1_lines_for(&row, &others, &signatures, root()), (Vec::new(), Vec::new(), Vec::new()));
        assert_eq!(s1_lines_for(&row, &beside, &signatures, root()), resume_alone);
    }

    #[test]
    #[validates(spec::EveryCitingEdgeIsCheckedNotOnlyTheFirst)]
    fn every_citing_edge_is_checked_not_only_the_first() {
        // `open` returns `Self` on `Session`, which matches; the edges after it,
        // and after the first finding, are read all the same.
        let row = s1_claim(REJECTS, SESSION, AUTH, RETURN);
        let open = edge(REJECTS, "app::auth::open", FILE);
        let lookup = edge(REJECTS, "app::auth::lookup", FILE);
        let match_then_miss = [open.clone(), lookup.clone()];
        let miss_match_miss = [lookup, open, edge(REJECTS, "app::auth::resume", FILE)];
        let signatures = s1_signatures();
        let one_finding = (strings(&[LOOKUP_FINDING]), Vec::new(), Vec::new());
        let two_findings = (strings(&[LOOKUP_FINDING, RESUME_FINDING]), Vec::new(), Vec::new());
        assert_eq!(s1_applies_lines(&row, &match_then_miss, &signatures, root()), one_finding);
        assert_eq!(s1_applies_lines(&row, &miss_match_miss, &signatures, root()), two_findings);
        assert_eq!(s1_lines_for(&row, &match_then_miss, &signatures, root()), one_finding);
        assert_eq!(s1_lines_for(&row, &miss_match_miss, &signatures, root()), two_findings);
    }

    #[test]
    #[validates(spec::ASkippedClaimProducesNoS1Lines)]
    fn a_skipped_claim_produces_no_s1_lines() {
        // Wherever S1 applies, these edges give a finding, an unjoinable line
        // and an unmatchable line.
        let edges = [
            edge(REJECTS, "app::auth::lookup", FILE),
            edge(REJECTS, "app::auth::login", FILE),
            edge(REJECTS, "app::auth::restore", FILE),
        ];
        let signatures = s1_signatures();
        assert_eq!(
            [
                s1_lines_for(&ClaimRow { negated: true, ..s1_claim(REJECTS, SESSION, AUTH, RETURN) }, &edges, &signatures, root()),
                s1_lines_for(&s1_claim(REJECTS, SESSION, AUTH, &[]), &edges, &signatures, root()),
                s1_lines_for(&s1_claim(REJECTS, SESSION, AUTH, &["*"]), &edges, &signatures, root()),
            ],
            [
                (Vec::new(), Vec::new(), Vec::new()),
                (Vec::new(), Vec::new(), Vec::new()),
                (Vec::new(), Vec::new(), Vec::new()),
            ],
        );
    }

    #[test]
    #[validates(spec::ANothingToBindGateProducesExactlyOneUnmatchableLine)]
    fn a_nothing_to_bind_gate_produces_exactly_one_unmatchable_line() {
        // Wherever S1 applies, these edges give a finding, an unjoinable line
        // and an unmatchable line: the claim answers one line, not one each.
        let edges = [
            edge(REJECTS, "app::auth::lookup", FILE),
            edge(REJECTS, "app::auth::login", FILE),
            edge(REJECTS, "app::auth::restore", FILE),
        ];
        let signatures = s1_signatures();
        let line = strings(&["app::auth::spec::Rejects: S1: its verb's template has nothing to bind"]);
        assert_eq!(
            [
                s1_lines_for(&s1_claim(REJECTS, "", AUTH, RETURN), &edges, &signatures, root()),
                s1_lines_for(&s1_claim(REJECTS, BACKEND, "", REJECT), &edges, &signatures, root()),
            ],
            [(Vec::new(), Vec::new(), line.clone()), (Vec::new(), Vec::new(), line)],
        );
    }

    #[test]
    #[validates(spec::TheNothingToBindLineNamesTheClaimVerbatim)]
    fn the_nothing_to_bind_line_names_the_claim_verbatim() {
        assert_eq!(
            [
                s1_nothing_to_bind_text(&s1_claim(REJECTS, "", AUTH, RETURN)),
                s1_nothing_to_bind_text(&s1_claim(KEEPS, BACKEND, "", REJECT)),
            ],
            [
                "app::auth::spec::Rejects: S1: its verb's template has nothing to bind",
                "app::store::spec::Keeps: S1: its verb's template has nothing to bind",
            ],
        );
    }

    // ---- S1 and S2, per claim -----------------------------------------------------

    #[test]
    #[validates(spec::CombiningKeepsEachDistinctUnjoinableLineOnce)]
    fn combining_keeps_each_distinct_unjoinable_line_once() {
        // The second pair holds its shared line in opposite orders; the third
        // repeats a line within each list.
        let logout = "app::auth::spec::Rejects: app::auth::logout matches no signature";
        let [login, check] = [LOGIN_UNJOINABLE, CHECK_AMBIGUOUS];
        assert_eq!(
            [
                combine_unjoinable(&strings(&[login, check]), &strings(&[login])),
                combine_unjoinable(&strings(&[check, login, logout]), &strings(&[logout, login])),
                combine_unjoinable(&strings(&[check, check, login]), &strings(&[login, login])),
                combine_unjoinable(&[], &strings(&[login])),
                combine_unjoinable(&strings(&[check]), &[]),
            ],
            [
                strings(&[login, check]),
                strings(&[logout, login, check]),
                strings(&[login, login, check, check]),
                strings(&[login]),
                strings(&[check]),
            ],
        );
    }

    #[test]
    #[validates(spec::PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines)]
    fn per_claim_lines_composes_s1_and_s2_findings_with_their_deduped_unjoinable_lines() {
        // The actor's own edge, `login`, joins no signature: S2-noun reads it
        // alone and S1 reads it too, and its line appears once, first. S1 alone
        // reads `check`, whose line follows though its edge comes first. `open`
        // matches, `lookup` and `resume` do not, `restore`'s return does not
        // parse, and the last edge cites another claim.
        let row = ClaimRow { actor: LOGIN.to_string(), subject: CREDENTIALS.to_string(), ..s1_claim(REJECTS, SESSION, AUTH, RETURN) };
        let edges = [
            edge(REJECTS, "app::auth::check", FILE),
            edge(REJECTS, "app::auth::open", FILE),
            edge(REJECTS, "app::auth::lookup", FILE),
            edge(REJECTS, "app::auth::login", FILE),
            edge(REJECTS, "app::auth::resume", FILE),
            edge(REJECTS, "app::auth::restore", FILE),
            edge(KEEPS, "app::auth::lookup", FILE),
        ];
        assert_eq!(
            claim_lines(&row, &edges, &s1_signatures(), PREFIX, root()),
            PerClaimLines {
                s1: strings(&[LOOKUP_FINDING, RESUME_FINDING]),
                s2: Vec::new(),
                unjoinable: strings(&[LOGIN_UNJOINABLE, CHECK_AMBIGUOUS]),
                unmatchable: strings(&[RESTORE_UNMATCHABLE]),
            },
        );
    }

    #[test]
    #[validates(spec::PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines)]
    fn per_claim_lines_composes_s1_and_s2_findings_with_their_deduped_unjoinable_lines_with_no_actor() {
        // With no actor, S2-noun's fallback reads every citing edge, as S1 does:
        // the same two unjoinable lines, each once. No joined implementer takes
        // `Credentials`, so S2-noun has a finding, and each list holds a line.
        let row = ClaimRow { subject: CREDENTIALS.to_string(), ..s1_claim(REJECTS, SESSION, AUTH, RETURN) };
        let edges = [
            edge(REJECTS, "app::auth::login", FILE),
            edge(REJECTS, "app::auth::lookup", FILE),
            edge(REJECTS, "app::auth::check", FILE),
            edge(REJECTS, "app::auth::restore", FILE),
        ];
        assert_eq!(
            claim_lines(&row, &edges, &s1_signatures(), PREFIX, root()),
            PerClaimLines {
                s1: strings(&[LOOKUP_FINDING]),
                s2: strings(&[
                    "app::auth::spec::Rejects: S2-noun: the subject crate::auth::Credentials is in none of its implementers' parameter or receiver types",
                ]),
                unjoinable: strings(&[LOGIN_UNJOINABLE, CHECK_AMBIGUOUS]),
                unmatchable: strings(&[RESTORE_UNMATCHABLE]),
            },
        );
    }

    // ---- The exit status ----------------------------------------------------------

    #[test]
    #[validates(spec::TheDenyThresholdCountsS1AndS2FindingsTogether)]
    fn the_deny_threshold_counts_s1_and_s2_findings_together() {
        // S1's total alone, S2's alone, and both: neither addend is dropped.
        assert_eq!([combined_total(3, 0), combined_total(0, 5), combined_total(2, 3)], [3, 5, 5]);
    }

    #[test]
    #[validates(spec::FindingsAtWarnNeverFailTheRun)]
    fn findings_at_warn_never_fail_the_run() {
        assert_eq!(
            [conform_status(Level::Warn, 0), conform_status(Level::Warn, 1), conform_status(Level::Warn, 9)]
                .map(|r| r.map_err(String::from)),
            [Ok(()), Ok(()), Ok(())],
        );
    }

    #[test]
    #[validates(spec::FindingsAtDenyWithZeroTotalAnswerOk)]
    fn findings_at_deny_with_zero_total_answer_ok() {
        assert!(conform_status(Level::Deny, 0).is_ok());
    }

    #[test]
    #[validates(spec::FindingsAtDenyFailNamingTheCombinedTotal)]
    fn findings_at_deny_fail_naming_the_combined_total() {
        assert_eq!(
            [conform_status(Level::Deny, 1), conform_status(Level::Deny, 3), conform_status(Level::Deny, 12)]
                .map(|r| r.map_err(String::from)),
            [
                Err("1 S1+S2 findings at conformance level deny".to_string()),
                Err("3 S1+S2 findings at conformance level deny".to_string()),
                Err("12 S1+S2 findings at conformance level deny".to_string()),
            ],
        );
    }

    // ---- The committed count document: where it is, and writing it ---------------

    #[test]
    #[validates(spec::TheDocumentIsDocsIntentConformanceMdUnderTheCrateRoot)]
    fn the_document_is_docs_intent_conformance_md_under_the_crate_root() {
        assert_eq!(
            document_path(Path::new("/ws/lid-rs-shape")),
            PathBuf::from("/ws/lid-rs-shape/docs/intent/conformance.md"),
        );
    }

    #[test]
    #[validates(spec::WritingTheConformanceDocumentCreatesItsDirectoryOnDemand)]
    fn writing_the_conformance_document_creates_its_directory_on_demand() {
        // The scratch crate root is fresh: it holds no `docs` at all.
        let crate_root = scratch("conformance-write-document");
        let written = crate_root.join("docs").join("intent").join("conformance.md");
        assert!(write_document(&crate_root, "first\n").is_ok(), "`docs/intent` is created");
        assert_eq!(std::fs::read_to_string(&written).expect("the document is written"), "first\n");
        assert!(write_document(&crate_root, "second\n").is_ok(), "an existing document is rewritten");
        assert_eq!(std::fs::read_to_string(&written).expect("the document is rewritten"), "second\n");
    }

    #[test]
    #[validates(spec::AFailedConformanceWriteIsRefusedNamingThePath)]
    fn a_failed_conformance_write_is_refused_naming_the_path() {
        // The crate root is a file, so no `docs/intent` can be created under it.
        let root = scratch("conformance-failed-write");
        write_at(&root, "blocked", "a file where the crate root would be\n");
        let crate_root = root.join("blocked");
        let refused = String::from(write_document(&crate_root, "text\n").expect_err("nothing can be written under a file"));
        let path = crate_root.join("docs").join("intent").join("conformance.md").display().to_string();
        assert!(refused.contains(&path), "the refusal names {path}: {refused}");
    }

    // ---- The committed count document: attribution --------------------------------

    #[test]
    #[validates(spec::TheClaimsModuleSegmentDeterminesItsSlice)]
    fn the_claims_module_segment_determines_its_slice() {
        // A companion's presence, a module slice, and a crate-root claim whose
        // segment, `spec`, names a directory no slice of `host-macros` claims.
        let (root, project) = companion_fixture("conformance-claim-slice");
        let (host, host_macros) = (root.join("host"), root.join("host-macros"));
        assert_eq!(
            [
                claim_slice(&project, &host, &claim("host::host_macros::spec::Foo", "", "")),
                claim_slice(&project, &host, &claim("host::zeta::spec::Bar", "", "")),
                claim_slice(&project, &host_macros, &claim("host_macros::spec::Baz", "", "")),
            ],
            [Some("host-macros".to_string()), Some("zeta".to_string()), Some("host-macros".to_string())],
        );
    }

    #[test]
    #[validates(spec::EveryLayoutSliceHasAConformanceCountStartingAtZero)]
    fn every_layout_slice_has_a_conformance_count_starting_at_zero() {
        let (root, project) = companion_fixture("conformance-slices-at-zero");
        assert_eq!(slice_counts_from(&project, &root.join("host"), &[]), counts(&[("mid", 0), ("zeta", 0)]));
    }

    #[test]
    #[validates(spec::ASlicesConformanceCountIsItsClaimsS1AndS2FindingsTogether)]
    fn a_slices_conformance_count_is_its_claims_s1_and_s2_findings_together() {
        // Two claims in `zeta`: one S1 finding and two S2 findings between them,
        // beside one unjoinable and one unmatchable line; and one claim in
        // `mid` holding a single S1 finding. A fold of S1 alone answers zeta 1;
        // of S2 alone, or of S2 with either uncounted list, mid 0; of all four
        // lists zeta 5; and one that sets a slice's count rather than adding to
        // it answers a single claim's for zeta.
        let (root, project) = companion_fixture("conformance-s1-and-s2-count");
        let per_claim = [
            claimed("host::zeta::spec::First", &["s1"], &["s2-op"], &["unjoinable"], &[]),
            claimed("host::zeta::spec::Second", &[], &["s2-noun"], &[], &["unmatchable"]),
            claimed("host::mid::spec::Third", &["s1"], &[], &[], &[]),
        ];
        assert_eq!(slice_counts_from(&project, &root.join("host"), &per_claim), counts(&[("mid", 1), ("zeta", 3)]));
    }

    #[test]
    #[validates(spec::AClaimNamingASliceTheCrateHoldsNoDocumentForStillGetsACount)]
    fn a_claim_naming_a_slice_the_crate_holds_no_document_for_still_gets_a_count() {
        // `host-macros` is a slice of another crate, present in `host` only as
        // its companion directory.
        let (root, project) = companion_fixture("conformance-companion-count");
        let per_claim = [claimed("host::host_macros::spec::Expanded", &["s1"], &["s2"], &[], &[])];
        assert_eq!(
            slice_counts_from(&project, &root.join("host"), &per_claim),
            counts(&[("host-macros", 2), ("mid", 0), ("zeta", 0)]),
        );
    }

    #[test]
    #[validates(spec::AClaimAttributedToNoSliceFoldsIntoTheNoSliceCount)]
    fn a_claim_attributed_to_no_slice_folds_into_the_no_slice_count() {
        // `spec` is no slice of `host`, which is itself no slice, so the first
        // claim's segment resolves to none. The second's name has no second
        // segment at all, and is counted under `host-macros`, a crate-root
        // slice: taken whole as a segment, its name would resolve there, to
        // `host-macros` itself. Each counts differently, so neither can stand
        // for the other.
        let (root, project) = companion_fixture("conformance-no-slice-count");
        let (host, host_macros) = (root.join("host"), root.join("host-macros"));
        let unplaced = [claimed("host::spec::Foo", &["s1"], &["s2"], &[], &[])];
        let unnamed = [claimed("onlyoneword", &["s1"], &[], &[], &[])];
        assert_eq!(
            [slice_counts_from(&project, &host, &unplaced), slice_counts_from(&project, &host_macros, &unnamed)],
            [counts(&[("(no slice)", 2), ("mid", 0), ("zeta", 0)]), counts(&[("(no slice)", 1), ("host-macros", 0)])],
        );
    }

    // ---- The committed count document: the count table -----------------------------

    #[test]
    #[validates(spec::TheConformanceLevelColumnIsSpelledAsConfigured)]
    fn the_conformance_level_column_is_spelled_as_configured() {
        assert_eq!([spelled(Level::Warn), spelled(Level::Deny)], ["warn", "deny"]);
    }

    #[test]
    #[validates(spec::TheConformanceCountTableHasOneRowPerSliceAtTheGivenLevel)]
    fn the_conformance_count_table_has_one_row_per_slice_at_the_given_level() {
        assert_eq!(
            slice_counts_table(&counts(&[("catalog", 2), ("phase", 0)]), Level::Deny),
            "| Slice | Level | Findings |\n\
             |---|---|---|\n\
             | catalog | deny | 2 |\n\
             | phase | deny | 0 |\n",
        );
    }

    #[test]
    #[validates(spec::TheNoSliceRowComesLastInTheCountTable)]
    fn the_no_slice_row_comes_last_in_the_count_table() {
        // `(no slice)` sorts before every ordinary slice, so a table that took
        // it for an ordinary entry would name it first as well as last. The
        // table renders at deny, so a closing row asked of `no_slice_row` at
        // any other level than the table's own is seen.
        let above_zero = slice_counts_table(&counts(&[("(no slice)", 3), ("catalog", 2), ("phase", 0)]), Level::Deny);
        assert_eq!(above_zero.matches("(no slice)").count(), 1, "{above_zero}");
        assert_eq!(above_zero.lines().last(), Some("| (no slice) | deny | 3 |"), "{above_zero}");
        let at_zero = slice_counts_table(&counts(&[("(no slice)", 0), ("catalog", 2)]), Level::Warn);
        assert!(!at_zero.contains("(no slice)"), "{at_zero}");
    }

    #[test]
    #[validates(spec::TheNoSliceRowCarriesItsCountAboveZero)]
    fn the_no_slice_row_carries_its_count_above_zero() {
        // An ordinary entry beside it, and a level other than the default, so a
        // row summing every entry or ignoring the level is seen.
        let row = no_slice_row(&counts(&[("catalog", 2), ("(no slice)", 3)]), Level::Deny);
        assert_eq!(row, "| (no slice) | deny | 3 |\n");
    }

    #[test]
    #[validates(spec::NoUnattributedClaimMeansNoNoSliceRow)]
    fn no_unattributed_claim_means_no_no_slice_row() {
        // The first holds only an ordinary entry, which a row read from the
        // counts' first entry would render.
        assert_eq!(
            [
                no_slice_row(&counts(&[("catalog", 2)]), Level::Warn),
                no_slice_row(&counts(&[("(no slice)", 0)]), Level::Warn),
            ],
            [String::new(), String::new()],
        );
    }

    // ---- The committed count document: its sections --------------------------------

    #[test]
    #[validates(spec::TheFindingLinesSectionIsABlankLineThenEachSortedLineDashPrefixed)]
    fn the_finding_lines_section_is_a_blank_line_then_each_sorted_line_dash_prefixed() {
        // Handed neither sorted nor reverse-sorted, so a body that keeps the
        // order given, or reverses it, is seen.
        assert_eq!(
            finding_lines_section(strings(&["b: S2-op: …", "c: S2-noun: …", "a: S1: …"])),
            "\n- a: S1: …\n- b: S2-op: …\n- c: S2-noun: …\n",
        );
    }

    #[test]
    #[validates(spec::ADocumentWithNoCountedFindingHasNoFindingSection)]
    fn a_document_with_no_counted_finding_has_no_finding_section() {
        assert_eq!(finding_lines_section(Vec::new()), "");
    }

    #[test]
    #[validates(spec::UncountedLinesFollowUnderTheirOwnHeadingSorted)]
    fn uncounted_lines_follow_under_their_own_heading_sorted() {
        // Handed neither sorted nor reverse-sorted, so a body that keeps the
        // order given, or reverses it, is seen.
        assert_eq!(
            uncounted_lines_section(strings(&["b: S2-op: …", "c: S2-noun: …", "a: S1: …"])),
            "\n## Not counted\n\n- a: S1: …\n- b: S2-op: …\n- c: S2-noun: …\n",
        );
    }

    #[test]
    #[validates(spec::NoUncountedLineMeansNoUncountedHeading)]
    fn no_uncounted_line_means_no_uncounted_heading() {
        assert_eq!(uncounted_lines_section(Vec::new()), "");
    }

    // ---- The committed count document: the whole of it -----------------------------

    #[test]
    #[validates(spec::TheConformanceDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice)]
    fn the_conformance_document_opens_with_the_crates_header_and_the_generated_notice() {
        let document = document_text("demo", Level::Warn, &Outcome::default());
        assert_eq!(
            document.lines().take(4).collect::<Vec<_>>(),
            ["# Conformance findings — demo", "", "Generated by `cargo lid-rs conform`; do not edit.", ""],
            "{document}",
        );
    }

    #[test]
    #[validates(spec::TheConformanceDocumentEndsInExactlyOneNewline)]
    fn the_conformance_document_ends_in_exactly_one_newline() {
        // Three documents, each ending on a different part: the empty outcome
        // on the table's separator row; a `(no slice)` entry beside an ordinary
        // one, and no line, on the closing `(no slice)` row, whose `|` must
        // stand right before the one newline, as the separator's must; and a
        // line of every kind beside the same counts on the last line of
        // `## Not counted`, after which no blank line may follow.
        let unattributed_counts = counts(&[("(no slice)", 1), ("catalog", 2)]);
        let empty = document_text("demo", Level::Warn, &Outcome::default());
        let unattributed =
            document_text("demo", Level::Warn, &Outcome { slice_counts: unattributed_counts.clone(), ..Outcome::default() });
        let full = document_text(
            "demo",
            Level::Warn,
            &Outcome {
                s1: strings(&["x: S1: counted"]),
                s2: strings(&["y: S2-op: counted"]),
                unjoinable: strings(&["a: joins no signature"]),
                unmatchable: strings(&["b: S1: could not be compared"]),
                slice_counts: unattributed_counts,
            },
        );
        assert!(empty.ends_with("|\n"), "{empty:?}");
        assert!(unattributed.ends_with("|\n"), "{unattributed:?}");
        assert!(full.ends_with('\n') && !full.ends_with("\n\n"), "{full:?}");
    }

    #[test]
    #[validates(
        spec::TheFullDocumentOrderIsHeaderTableCountedThenUncounted,
        spec::S1AndS2LinesAreCountedUnjoinableAndUnmatchableAreNot
    )]
    fn the_full_document_order_is_header_table_counted_then_uncounted() {
        // One line of each of the four kinds, and one slice counted, so every
        // part of the document is present; each part must stand exactly once.
        let [s1_line, s2_line, unjoinable_line, unmatchable_line] =
            ["x: S1: counted", "y: S2-op: counted", "a: joins no signature", "b: S1: could not be compared"];
        let outcome = Outcome {
            s1: strings(&[s1_line]),
            s2: strings(&[s2_line]),
            unjoinable: strings(&[unjoinable_line]),
            unmatchable: strings(&[unmatchable_line]),
            slice_counts: counts(&[("catalog", 1)]),
        };
        let document = document_text("demo", Level::Warn, &outcome);
        let [header, notice, table, row, s1, s2, heading, unjoinable, unmatchable] = [
            "# Conformance findings — demo".to_string(),
            "Generated by `cargo lid-rs conform`; do not edit.".to_string(),
            "| Slice | Level | Findings |".to_string(),
            "| catalog | warn | 1 |".to_string(),
            format!("- {s1_line}"),
            format!("- {s2_line}"),
            "## Not counted".to_string(),
            format!("- {unjoinable_line}"),
            format!("- {unmatchable_line}"),
        ]
        .map(|text| once_at(&document, &text));
        assert!(header < notice && notice < table && table < row, "the header, its notice, then the table: {document}");
        assert!(row < s1.min(s2) && s1.max(s2) < heading, "S1 and S2 after the table, before `## Not counted`: {document}");
        assert!(heading < unjoinable.min(unmatchable), "unjoinable and unmatchable under `## Not counted`: {document}");
    }

    // ---- The committed count document: the outcome it is rendered from -------------

    #[test]
    #[validates(spec::TheOutcomeIsThePerClaimLinesFlattenedAcrossEveryClaim)]
    fn the_outcome_is_the_per_claim_lines_flattened_across_every_claim() {
        // Two claims in two slices, each kind of line at a count of its own in
        // each claim — `zeta`'s 1, 2, 3 and 0, `mid`'s 2, 0, 1 and 3 — so no
        // fold of any other kinds than S1 and S2 answers the counts
        // `slice_counts_from` does. The first claim's lines sort after the
        // second's, so a sort in place of claim order is seen, as is a line
        // read into another kind's list.
        let (root, project) = companion_fixture("conformance-outcome-from");
        let host = root.join("host");
        let per_claim = [
            claimed(
                "host::zeta::spec::Zulu",
                &["z: S1"],
                &["z: S2 1", "z: S2 2"],
                &["z: unjoinable 1", "z: unjoinable 2", "z: unjoinable 3"],
                &[],
            ),
            claimed(
                "host::mid::spec::Alpha",
                &["a: S1 1", "a: S1 2"],
                &[],
                &["a: unjoinable"],
                &["a: unmatchable 1", "a: unmatchable 2", "a: unmatchable 3"],
            ),
        ];
        assert_eq!(
            outcome_from(&project, &host, &per_claim),
            Outcome {
                s1: strings(&["z: S1", "a: S1 1", "a: S1 2"]),
                s2: strings(&["z: S2 1", "z: S2 2"]),
                unjoinable: strings(&["z: unjoinable 1", "z: unjoinable 2", "z: unjoinable 3", "a: unjoinable"]),
                unmatchable: strings(&["a: unmatchable 1", "a: unmatchable 2", "a: unmatchable 3"]),
                slice_counts: slice_counts_from(&project, &host, &per_claim),
            },
        );
    }
}
