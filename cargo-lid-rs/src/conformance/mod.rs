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

/// One `CLAIM` line of the registry dump: only the fields S2 reads.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ClaimRow {
    /// The claim's `Spec::NAME`, rooted at its crate's module path.
    name: String,
    /// The claim's trigger or condition link target, empty where it has none.
    trigger: String,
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

/// One crate's S2 findings and unjoinable lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Outcome {
    /// One line per claim no joined implementer satisfies.
    s2: Vec<String>,
    /// One line per citing edge that joins no single signature.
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
    spec::AClaimLineParsesItsNameAndTrigger,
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

/// The claim row one line carries, where it is a `CLAIM` line.
#[implements(spec::AClaimLineParsesItsNameAndTrigger, spec::ALineOfNeitherKindIsIgnored)]
fn claim_row_in(line: &str) -> Option<ClaimRow> {
    let fields: Vec<&str> = line.split('\t').collect();
    match fields.as_slice() {
        ["LID-DUMP", "CLAIM", rest @ ..] if rest.len() >= 3 => Some(claim_row_of(rest)),
        _ => None,
    }
}

/// The edge an `IMPL` line's fields spell.
#[implements(spec::AnImplLineParsesItsThreeFields)]
fn impl_edge_of(fields: &[&str]) -> ImplEdge {
    ImplEdge { spec: fields[0].to_string(), item: fields[1].to_string(), file: fields[2].to_string() }
}

/// The claim row a `CLAIM` line's fields spell: `name` and `trigger` only.
#[implements(spec::AClaimLineParsesItsNameAndTrigger)]
fn claim_row_of(fields: &[&str]) -> ClaimRow {
    ClaimRow { name: fields[0].to_string(), trigger: fields[2].to_string() }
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
#[implements(spec::AWholeTokenMatchIsRequiredNotASubstring, spec::NounInAParameterSatisfies)]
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

/// Whether a signature satisfies a trigger naming `noun`: by its own name, or
/// by a parameter type.
#[implements(spec::OwnFunctionNameEqualToNounSatisfies, spec::NounInAParameterSatisfies)]
fn trigger_satisfied_by(signature: &Signature, noun: &str) -> bool {
    signature.function == noun || parameters_carry_noun(signature, noun)
}

/// Whether one join outcome satisfies a trigger naming `noun`; an unjoinable
/// one has no signature to ask.
#[implements(spec::AnySatisfyingImplementerIsNoFinding, spec::NoSatisfyingImplementerIsOneFindingForTheClaim)]
fn outcome_satisfies(outcome: &JoinOutcome, noun: &str) -> bool {
    match outcome {
        JoinOutcome::Unjoinable(_) => false,
        JoinOutcome::Signature(signature) => trigger_satisfied_by(signature, noun),
    }
}

/// A claim's S2 finding: none where it is satisfied, its line where not.
#[implements(spec::AnySatisfyingImplementerIsNoFinding, spec::NoSatisfyingImplementerIsOneFindingForTheClaim)]
fn s2_finding_line(satisfied: bool, claim: &ClaimRow) -> Option<String> {
    match satisfied {
        true => None,
        false => Some(s2_finding_text(claim)),
    }
}

/// The line of a claim's S2 finding.
#[implements(spec::AnS2FindingNamesTheClaimAndItsTriggerVerbatim)]
fn s2_finding_text(claim: &ClaimRow) -> String {
    format!("{}: no implementer carries the trigger {}", claim.name, claim.trigger)
}

/// One claim's S2 finding, if any, and the unjoinable lines of its own citing
/// edges.
#[implements(
    spec::EmptyTriggerHasNoS2Finding,
    spec::AnySatisfyingImplementerIsNoFinding,
    spec::NoSatisfyingImplementerIsOneFindingForTheClaim,
    spec::TheReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges
)]
fn s2_finding_for(
    claim: &ClaimRow,
    edges: &[ImplEdge],
    signatures: &[Signature],
    root: &Path,
) -> (Option<String>, Vec<String>) {
    if claim.trigger.is_empty() {
        return (None, Vec::new());
    }
    let noun = last_segment(&claim.trigger);
    let outcomes: Vec<JoinOutcome> = edges
        .iter()
        .filter(|edge| cites_claim(edge, claim))
        .map(|edge| join_outcome(join_for(edge, signatures, root), claim, edge))
        .collect();
    let satisfied = outcomes.iter().any(|outcome| outcome_satisfies(outcome, noun));
    (s2_finding_line(satisfied, claim), outcomes.iter().filter_map(unjoinable_line_of).collect())
}

/// One crate's S2 findings and unjoinable lines, over its own claims and
/// edges.
fn outcome_of(project: &Project, crate_: &shape_report::Crate) -> Result<Outcome, String> {
    let root = project.root()?;
    let prefix = crate_module_prefix(&crate_.name);
    let (impls, claims) = parse_dump_lines(&dump(project, &crate_.name)?);
    let signatures = lid_rs_shape::signatures(&crate_.root);
    let edges: Vec<ImplEdge> = impls.into_iter().filter(|edge| owned_by_crate(&edge.spec, &prefix)).collect();
    let per_claim: Vec<(Option<String>, Vec<String>)> = claims
        .iter()
        .filter(|claim| owned_by_crate(&claim.name, &prefix))
        .map(|claim| s2_finding_for(claim, &edges, &signatures, &root))
        .collect();
    Ok(Outcome {
        s2: per_claim.iter().filter_map(|(finding, _)| finding.clone()).collect(),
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

    use std::path::PathBuf;

    use lid_rs::validates;
    use serde_json::json;

    use super::*;

    // ---- Fixtures ----------------------------------------------------------------

    /// The synthetic workspace root every signature below is read under.
    const ROOT: &str = "/ws";
    /// The workspace-relative file the `login` implementer is cited from.
    const FILE: &str = "app/src/auth/mod.rs";
    /// A second workspace-relative file.
    const OTHER_FILE: &str = "app/src/store/mod.rs";
    /// The claim most fixtures are about.
    const REJECTS: &str = "app::auth::spec::Rejects";
    /// A second claim of the same crate, cited by edges that must not count.
    const KEEPS: &str = "app::store::spec::Keeps";
    /// A trigger naming a noun type, by its full link path.
    const CREDENTIALS: &str = "crate::auth::Credentials";

    /// The synthetic workspace root, as a path.
    fn root() -> &'static Path {
        Path::new(ROOT)
    }

    /// A claim row with that name and trigger.
    fn claim(name: &str, trigger: &str) -> ClaimRow {
        ClaimRow { name: name.to_string(), trigger: trigger.to_string() }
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
    #[validates(spec::AClaimLineParsesItsNameAndTrigger)]
    fn a_claim_line_parses_its_name_and_trigger() {
        let output = "LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::Credentials\t-> Result<(), String>\t-> Option<{object}>\n\
                      LID-DUMP\tCLAIM\tapp::store::spec::Free\t\t\n\
                      LID-DUMP\tCLAIM\tapp::store::spec::Keeps\tfail\tcrate::shape::classify\n";
        assert_eq!(
            parse_dump_lines(output),
            (
                Vec::new(),
                vec![
                    claim(REJECTS, CREDENTIALS),
                    claim("app::store::spec::Free", ""),
                    claim(KEEPS, "crate::shape::classify"),
                ],
            ),
        );
    }

    #[test]
    #[validates(spec::ALineOfNeitherKindIsIgnored)]
    fn a_line_of_neither_kind_is_ignored() {
        let output = "running 1 test\n\
                      LID-DUMP\tSPEC\tapp::auth::spec::Rejects\tapp/src/auth/spec.rs\t12\n\
                      LID-DUMP\tIMPL\tapp::auth::spec::Rejects\tapp::auth::login\tapp/src/auth/mod.rs\n\
                      LID-DUMP\tVALID\tapp::store::spec::Keeps\tapp::store::tests::keeps\tapp/src/store/mod.rs\n\
                      LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::Credentials\n\
                      LID-DUMP\tIMPL\tapp::auth::spec::Rejects\tapp::auth::login\n\
                      LID-DUMP\tIMPL\tapp::auth::spec::Rejects\tapp::auth::login\tapp/src/auth/mod.rs\textra\n\
                      LID-DUMP\tCLAIM\tapp::store::spec::Keeps\tfail\n\
                      \n\
                      test intent_graph::registry_dump_for_tooling ... ok\n";
        assert_eq!(
            parse_dump_lines(output),
            (vec![edge(REJECTS, "app::auth::login", FILE)], vec![claim(REJECTS, CREDENTIALS)]),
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
        let row = claim(REJECTS, CREDENTIALS);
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
            unjoinable_zero(&claim(REJECTS, CREDENTIALS), &edge(REJECTS, "app::auth::login", FILE)),
            JoinOutcome::Unjoinable("app::auth::spec::Rejects: app::auth::login matches no signature".to_string()),
        );
        assert_eq!(
            unjoinable_zero(&claim(KEEPS, ""), &edge(KEEPS, "app::store::save", OTHER_FILE)),
            JoinOutcome::Unjoinable("app::store::spec::Keeps: app::store::save matches no signature".to_string()),
        );
    }

    #[test]
    #[validates(spec::AMultipleMatchNamesTheClaimEdgeAndCountVerbatim)]
    fn a_multiple_match_names_the_claim_edge_and_count_verbatim() {
        assert_eq!(
            unjoinable_many(&claim(REJECTS, CREDENTIALS), &edge(REJECTS, "app::auth::login", FILE), 2),
            JoinOutcome::Unjoinable("app::auth::spec::Rejects: app::auth::login matches 2 signatures, ambiguous".to_string()),
        );
        assert_eq!(
            unjoinable_many(&claim(KEEPS, ""), &edge(KEEPS, "app::store::save", OTHER_FILE), 7),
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
        let row = claim(REJECTS, CREDENTIALS);
        assert_eq!(
            [
                cites_claim(&edge(REJECTS, "app::auth::login", FILE), &row),
                cites_claim(&edge(KEEPS, "app::auth::login", FILE), &row),
                cites_claim(&edge(KEEPS, REJECTS, FILE), &row),
            ],
            [true, false, false],
        );
    }

    // ---- What a trigger names -----------------------------------------------------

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
    #[validates(spec::OwnFunctionNameEqualToNounSatisfies)]
    fn own_function_name_equal_to_noun_satisfies() {
        let parameters = &["&CredentialsStore", "u32"];
        assert_eq!(
            [
                trigger_satisfied_by(&signature(FILE, "classify", parameters), "classify"),
                trigger_satisfied_by(&signature(FILE, "classify_all", parameters), "classify"),
                trigger_satisfied_by(&signature(FILE, "reclassify", &[]), "classify"),
            ],
            [true, false, false],
        );
    }

    #[test]
    #[validates(spec::NounInAParameterSatisfies)]
    fn noun_in_a_parameter_satisfies() {
        assert_eq!(
            [
                trigger_satisfied_by(&signature(FILE, "login", &["&Credentials"]), "Credentials"),
                trigger_satisfied_by(&signature(FILE, "login", &["u32", "Option<Credentials>"]), "Credentials"),
                trigger_satisfied_by(&signature(FILE, "login", &["&CredentialsStore", "u32"]), "Credentials"),
                trigger_satisfied_by(&signature(FILE, "login", &[]), "Credentials"),
            ],
            [true, true, false, false],
        );
    }

    // ---- S2: at most one finding per claim ----------------------------------------

    #[test]
    #[validates(spec::EmptyTriggerHasNoS2Finding)]
    fn empty_trigger_has_no_s2_finding() {
        let edges = [edge(REJECTS, "app::auth::login", FILE), edge(REJECTS, "app::auth::logout", FILE)];
        let signatures = [signature(FILE, "logout", &[]), signature(FILE, "logout", &["u32"])];
        assert_eq!(s2_finding_for(&claim(REJECTS, ""), &edges, &signatures, root()), (None, Vec::new()));
    }

    #[test]
    #[validates(spec::AnySatisfyingImplementerIsNoFinding)]
    fn any_satisfying_implementer_is_no_finding() {
        let edges = [
            edge(REJECTS, "app::auth::lookup", FILE),
            edge(REJECTS, "app::auth::login", FILE),
            edge("app::shape::spec::Reads", "app::shape::classify", OTHER_FILE),
        ];
        let signatures = [
            signature(FILE, "lookup", &["&CredentialsStore"]),
            signature(FILE, "login", &["&Credentials"]),
            signature(OTHER_FILE, "classify", &["&str"]),
        ];
        assert_eq!(s2_finding_for(&claim(REJECTS, CREDENTIALS), &edges, &signatures, root()), (None, Vec::new()));
        assert_eq!(
            s2_finding_for(&claim("app::shape::spec::Reads", "crate::shape::classify"), &edges, &signatures, root()),
            (None, Vec::new()),
        );
    }

    #[test]
    #[validates(spec::NoSatisfyingImplementerIsOneFindingForTheClaim)]
    fn no_satisfying_implementer_is_one_finding_for_the_claim() {
        let finding = "app::auth::spec::Rejects: no implementer carries the trigger crate::auth::Credentials";
        let row = claim(REJECTS, CREDENTIALS);
        let only_another_claims_edge_satisfies = [edge(REJECTS, "app::store::lookup", OTHER_FILE), edge(KEEPS, "app::auth::login", FILE)];
        let signatures = [signature(OTHER_FILE, "lookup", &["&CredentialsStore"]), signature(FILE, "login", &["&Credentials"])];
        assert_eq!(
            s2_finding_for(&row, &only_another_claims_edge_satisfies, &signatures, root()),
            (Some(finding.to_string()), Vec::new()),
        );
        let ambiguous = [signature(FILE, "login", &["&Credentials"]), signature(FILE, "login", &["Credentials"])];
        assert_eq!(
            s2_finding_for(&row, &[edge(REJECTS, "app::auth::login", FILE)], &ambiguous, root()),
            (
                Some(finding.to_string()),
                vec!["app::auth::spec::Rejects: app::auth::login matches 2 signatures, ambiguous".to_string()],
            ),
        );
    }

    #[test]
    #[validates(spec::TheReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges)]
    fn the_report_lines_are_exactly_the_unjoinable_lines_of_the_claims_own_citing_edges() {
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
            s2_finding_for(&claim(REJECTS, CREDENTIALS), &edges, &signatures, root()).1,
            strings(&[
                "app::auth::spec::Rejects: app::auth::logout matches no signature",
                "app::auth::spec::Rejects: app::auth::check matches 2 signatures, ambiguous",
            ]),
        );
    }

    #[test]
    #[validates(spec::AnS2FindingNamesTheClaimAndItsTriggerVerbatim)]
    fn an_s2_finding_names_the_claim_and_its_trigger_verbatim() {
        assert_eq!(
            s2_finding_text(&claim(REJECTS, CREDENTIALS)),
            "app::auth::spec::Rejects: no implementer carries the trigger crate::auth::Credentials",
        );
        assert_eq!(
            s2_finding_text(&claim(KEEPS, "crate::shape::classify")),
            "app::store::spec::Keeps: no implementer carries the trigger crate::shape::classify",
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
