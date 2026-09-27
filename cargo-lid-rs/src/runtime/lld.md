# runtime

## Context

`cargo lid-rs runtime` is check 25's owner: "Some cited flow node appears in no
validator's trace" (README §4.8, row 25). It also gives checks 23 and 24 —
already decided by `lid_rs::validate::report`/`finding` inside every
`#[validates]` test and persisted per validator by `lid_rs::validate::persist`
— a reader that attributes each already-decided finding to a crate and a slice,
so a human has one page per crate to read rather than one JSON file per
validator. This slice never re-judges a check-23 or check-24 verdict; it reads
`findings` text `lid_rs::validate::report` already wrote and counts what is
there.

Owner decision Q20 A: traces are persisted only when `LID_RS_CAPTURE` is set,
and check 25 gets a new, owning `cargo-lid-rs` slice with its own HLD row —
this slice. Owner decision Q16 A: check 25 covers **cited** flow functions only
— `lid_rs_shape` classifies a function flow, and it carries `#[implements]` —
never every flow function the shape pass finds. Owner decision Q15 B: checks
23, 24 and 25 print their true findings and their counts are measured; there is
no never-rise rule on this document, and no warn-to-deny ramp — the flip, if one
is ever wanted, belongs to a separate gate step (Deferred, below).

This command's shape mirrors `shape`/`conform`: a subcommand, a per-crate
`docs/intent/runtime.md`, print-only. It is not `lid-rs-pipeline`'s `suite` —
`suite` is "`validate --all` plus everything else in the lib," evaluating
checks 10, 11 and 15–26 plus behaviour, far beyond this change. `runtime` is
the instrument `suite` would call for check 25; this slice neither reads nor
writes `lid-rs-pipeline/docs/intent/pipeline.md`, and it is not a catalog
check.

The run is six steps:

1. Read `[workspace.metadata.lid_rs.runtime] capture` through
   `phase::policy::runtime_table_of` — the reader `phase::policy` already
   carries for the same table's own `min_inputs` key, reused here rather than
   given a second parser (below). An absent key defaults to `target/lid/traces`
   (README §7's own default). A present value that is not a JSON string is
   refused, naming `runtime.capture` and the value as written; a present string
   that is empty, absolute, or holds any component that is not a plain name
   (`.` or `..`) is refused, naming that string as written — keeping the
   directory this command clears strictly inside the workspace root, and never
   equal to it. The safe value is resolved against the workspace root.
2. Clear that directory: remove every `*.json` file directly inside it, never a
   subdirectory and never a file of any other name. A failed removal (one file
   this process cannot delete) is swallowed, not refused — the file that
   survives is overwritten by this same run's own regenerated trace of the same
   name where one is written, or, where it names a validator since renamed or
   removed, is simply never read: step 4 below keeps only a file whose own
   `validator` names a currently registered validator.
3. Run the collecting suite:
   `cargo test --lib --workspace --no-fail-fast --locked`, with
   `LID_RS_CAPTURE` set to that directory and the manifest's own `min_inputs`
   carried the same way `phase::policy::min_inputs_env` already hands it to
   `Step::Regen`/`Step::LibTests`, inheriting stdio so the real output reaches
   the user. `--no-fail-fast` so one validator's own failing assertion never
   stops a sibling's from running and writing its own trace file — a
   `#[validates]` test calls `lid_rs::validate::report` before it unwinds
   (`lid-rs-macros/src/expand.rs`), so a failing validator still writes its
   file; only a build failure or a crashed test binary loses one. `--locked` so
   the run never silently updates `Cargo.lock`. The child's own exit status is
   answered, printed, and never consulted — completeness (step 4) is this
   command's verdict, not the child's status.
4. Read every `*.json` file directly inside the capture directory, and keep
   only those whose own `validator` names a registered `VALIDATIONS` edge — the
   exact crate-qualified form `lid_rs::validate::persist` already names its own
   file with. Any other file — a stale file a prior run's failed removal left
   with no current registered validator, or one a fixture wrote for its own
   purposes — is dropped in silence. Where any registered validator has no
   known file at all, the run refuses, naming every one of them, and writes no
   document for any crate; a run that reaches this point with none missing is
   complete.
5. Join the registry's `IMPLEMENTATIONS` edges (deduplicated to one entry per
   citing function, however many claims it cites) against the shape pass's flow
   set (every flow-classified shape across every library member, rebased
   against the workspace root), by file and function name. An edge matching no
   flow shape is not a flow node at all and is silently excluded — the
   overwhelming majority. One matching several is ambiguous, reported under a
   crate's own `## Not counted` section and excluded from checking. Only an
   edge matching exactly one flow shape is checked against the reached set —
   the union, over every known trace file, of every span's own `(file, name)`.
6. Write one `docs/intent/runtime.md` per library member: a per-slice count of
   checks 23, 24 and 25 (never split by pattern here — Deferred, below), the
   sorted list of unreached cited flow nodes, and, where any join was
   ambiguous, a `## Not counted` section. Findings are printed and written,
   never failed on.

Recursion is refused by construction, not merely avoided: `run` checks
`LID_RS_CAPTURE` in its own process's environment before doing anything else,
and refuses, naming the variable, when it is already set. The collecting run
this command spawns sets that variable only on the *child* it starts; a
re-entrant `run` somehow invoked inside that child — rather than the plain
`cargo test` binary `lid_rs::validate::persist` expects — is refused before it
clears a directory or starts a second suite recursively.

Gate-step integration — wiring this command into `phase-check 7`'s floor — is
explicitly out of scope for this slice (Deferred, below).

**The collecting run must never overlap another test or mutants run of this
workspace.** `cargo test --lib --workspace` builds fixtures under fixed
`$TMPDIR` paths shared by every worktree of this repository (`phase::fixture`
uses `std::env::temp_dir().join("lid-rs-phase-tests").join(name)`, no built-in
uniqueness); a second, concurrent test or `cargo mutants` run against the same
workspace can clobber those fixtures mid-run. Measured directly during this
slice's own spike: a concurrent `cargo mutants ... -p cargo-lid-rs --lib` run
in one worktree caused 35 `phase::tests` to fail in another worktree's own gate
at the same time. This slice's own new tests avoid contributing to that hazard
themselves — every one of them that touches the filesystem uses a
per-process-unique scratch directory,
`std::env::temp_dir().join("lid-rs-runtime-tests").join(format!("{name}-{}", std::process::id()))`,
never a fixed name — but nothing today serialises this command's own collecting
run against a `cargo test`/`cargo mutants` run happening in a *different*
worktree of the same repository, and this slice does not close that gap
(Deferred, below). A caller must not run `cargo lid-rs runtime` while any other
test or mutants run against this workspace is in flight.

## Facts

Measured on `lld/runtime--spike` (a throwaway worktree,
`git worktree add .claude/worktrees/runtime--spike -b lld/runtime--spike lld/runtime`,
rebased onto `main` at `3182c8d` before this document's own figures below were
taken, removed once this slice's phases land).

- **The registry dump's `IMPL` line carries three fields, not four.**
  `cargo-lid-rs/src/mapping.rs`'s `EdgeRecord { spec, item, file }` and the
  `println!("LID-DUMP\tIMPL\t{}\t{}\t{}", e.spec, e.item, e.file)` in
  `lid-rs/src/graph/mod.rs` both carry `spec`, `item` and `file` only — no line
  number. Measured by direct read of both call sites.
- **File strings need no rebasing on the dump/span side.** An `EdgeRecord.file`
  and a persisted span's own `file` are both workspace-relative and compare
  equal directly, because both are produced by `file!()` at the same
  `#[implements]`/`#[validates]` macro-expansion site
  (`lid-rs-macros/src/expand.rs`'s `edge_registration` and `span_around`) — the
  same source position, the same string, with nothing to rebase between them.
  Only `lid_rs_shape::Shape.file` (built from `crate_root.join("src")...`, an
  absolute path) needs rebasing against the workspace root before the join,
  which `flow_node_of`/`rebased` does.
- **A span's name is the bare identifier.** No module path, no `Self`/owner
  prefix, for a free function or a method alike. Measured at the source:
  `lid-rs-macros/src/expand.rs`'s `span_around`/`async_span_around` both pass
  `ident.to_string()`. This is why the join keys on a citing edge's own *last*
  `::` segment (`last_segment`), never a parsed qualified name (README
  constraint 2).
- **Rule V checks a parameter, or a `Result`'s own `Ok` type, and only those.**
  Measured by direct read of `lid-rs-shape/src/lib.rs`'s own rule V doc: "a
  flow function whose parameter, or whose `Ok` type, is written as a name the
  rule denies is a finding" — a bare, non-`Result` return is never checked at
  all, and rule V never applies to a leaf function in the first place. This is
  why `collecting_suite_args() -> Vec<String>` and
  `crate_module_prefix(package_name: &str) -> String` (a leaf) both pass with a
  denied name in plain sight, and why the earlier design's `impl AsRef<str>` on
  `findings_of` was never a fix, only a name that happened not to match rather
  than a type rule V actually admits: `findings_of` is measured leaf (Shape,
  below), so a plain `&str` parameter needs no disguise; where a decision
  genuinely is flow, the fix is a real type — a `Result`'s `Ok` answers
  `PathBuf` rather than `String` (`capture_spelled`, `capture_path`), never a
  wrapper chosen to read past the check.
- **`flow_set` is cited and flow, without contradiction.** Measured by running
  `lid_rs_shape::classify` directly against the spike's own crate root and
  filtering to `src/runtime/`: `flow_set` classifies `flow=true`, and it
  carries
  `#[implements(spec::TheFlowSetIsEveryFlowShapesRebasedFileAndFunction)]` —
  cited and flow are the same fact here, not two answers to reconcile.
- **The registry canary's own sentinel is a real, by-design exception.** The
  first real run against this slice's own capture refused: "runtime: no trace
  file for: lid_rs::registry::canary::sentinel." Measured cause:
  `lid-rs/src/registry/canary.rs` hand-registers a `VALIDATIONS` edge with no
  corresponding runnable test — its own comment reads "names no runnable test,"
  proof the section survives linking — so no collecting run will ever write it
  a trace file. This slice's own completeness check would otherwise refuse on
  every run, forever, over a file that can never exist. Fixed by a named,
  documented exception (`CANARY_SENTINEL`, `is_canary_sentinel`) and its own
  claim, `TheCanarySentinelIsNeverCountedMissing` — a genuine finding from real
  measurement against the actual registry, not a pre-supposed one.
- **Shape: 0 findings, 1 pinned.** `cargo-lid-rs/docs/intent/shape.md`'s own
  committed table, after a real `cargo lid-rs shape` run against the spike:
  `| runtime | warn | 0 |` in the slice table and `| runtime | 1 |` in the
  Pinned table. The one pinned item is `document_path`: public, non-flow,
  marked `#[leaf]`, and its file (`mod.rs`) is this slice's own — exactly rule
  B's escape. `run_collecting_suite` is also marked `#[leaf]` but is private,
  so it never enters the Pinned count (`shape_report`'s own condition is public
  and non-flow and marked and a slice's own `mod.rs`). Separately, and out of
  this slice's own scope: `phase::policy::runtime_table_of` — the function this
  slice reuses under PO ruling 2026-09-26 (runtime review) A5 rather than re-implementing — itself
  carries a pre-existing rule-A finding ("routing among 3 kinds as a leaf under
  F3"), attributed to the `phase` slice, not to `runtime`; `phase` ramps at
  `warn` like every established slice, so this is not a new-slice zero-baseline
  violation, and this slice's own reuse of it neither creates nor clears that
  finding.
- **Clippy and rustdoc, over the whole workspace.**
  `cargo clippy -q --all-targets -- -D warnings`: exit 0, measured directly
  against the spike.
  `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -q --no-deps --document-private-items`:
  exit 0, measured directly against the spike (three pre-existing "redundant
  explicit link" warnings in `lld_review/mod.rs` are on record separately as a
  style call, not a defect, and are unrelated to this slice).
- **Conform, checked against this slice's own claims.** `cargo lid-rs conform`
  run against the spike, alone, with a private `$TMPDIR`: 0 findings for
  `runtime` — measured directly (`cargo-lid-rs/docs/intent/conformance.md`'s
  `| runtime | warn | 0 |` row; the full run log's finding lines never name
  `runtime`). Both S2-op findings this slice's claims were once written
  against are gone: the capture claims now cite `capture_spelled`, the
  function actually carrying `#[implements]`, as the `fn@` actor.
- **The collecting run's wall time, and the real first output.** Measured
  directly in a throwaway worktree from the committed spike (`79526a2`), a
  fresh private `$TMPDIR`, no other test or mutants run in flight:
  `TMPDIR=<fresh> cargo run -q -p cargo-lid-rs -- runtime` exits 0. Timed with
  `/usr/bin/time -p`: real 73.73 s, user 163.95 s, sys 52.44 s; the collecting
  suite itself, printed by this command's own `report`, ran in 65.6 s. Every
  library member's own `docs/intent/runtime.md` is written. `lid-rs`'s own
  document carries five unreached cited flow nodes, all in `lid_rs::validate`:
  `cited_claims`, `event_driven`, `min_inputs_from`, `unreached` and
  `unwanted`; every other member's own check-25 column is zero, and no
  member's document carries a `## Not counted` section. Each member's own
  check-23/24 totals, from the same run: `cargo-lid-rs` — `cargo-lid-rs` 0/25,
  `catalog` 0/0, `coach` 0/91, `conformance` 0/0, `headless_canopy_agent`
  8/152, `init` 0/16, `layout` 0/0, `lld_review` 0/49, `phase` 2/89, `runtime`
  0/0, `shape_report` 0/0, `sync` 0/7; `lid-rs` — `claim` 62/0, `graph` 0/0,
  `lid-rs-macros` 15/0, `noun_assertion` 20/0, `outcome` 8/0, `registry` 1/0,
  `trace` 0/0, `validate` 76/0 (and 5/25, above), `vocab` 3/0;
  `lid-rs-macros` — `claim` 0/0, `lid-rs-macros` 0/0, `noun_assertion` 0/0;
  `lid-rs-shape` — `lid-rs-shape` 0/1; `lid-rs-pipeline` — `lid-rs-pipeline`
  0/0; `xtask` — `xtask` 0/4.
- **The mutants figure needs a green baseline in the same `$TMPDIR`.**
  `phase::fixture::copy` builds its fixture at a fixed
  `$TMPDIR/lid-rs-phase-tests/fixture-source` path shared across processes
  (Decisions, "Per-process-unique scratch paths"); a copy an earlier
  `cargo-mutants` run left behind in the same `$TMPDIR` points into that run's
  own deleted directory and fails every test that reaches it before any
  mutant is applied. The check-12 figure below is measured only after deleting and
  recreating a fresh `$TMPDIR` and confirming every crate green there first,
  in that order, every time.
- **The green baseline, and the measured mutation run.** Before every run:
  delete and recreate a private `$TMPDIR`. First, a green baseline:
  `TMPDIR=<fresh> cargo test -q --lib --workspace --no-fail-fast`, every crate
  0 failed: `cargo-lid-rs 909 passed, 0 failed`, `lid-rs 156 passed, 0 failed`,
  `lid-rs-macros 0 passed, 0 failed`, `lid-rs-shape 23 passed, 0 failed`,
  `lid-rs-pipeline 41 passed, 0 failed`, `xtask 10 passed, 0 failed`. That
  run's own first `test result: FAILED. 6 passed; 1 failed` line is not a red
  workspace test: it is the *nested* output of `app v0.1.0`, the fixture
  project `phase::fixture::copy` builds under
  `$TMPDIR/lid-rs-phase-tests/runtime-report-<pid>` for
  `a_members_document_reflects_its_real_collecting_runs_findings` (the
  end-to-end validator, Validation below) — the only test in this module that
  calls `report` for real, whose own `run_collecting_suite` inherits stdio
  (Facts, "the collecting run", above), so that fixture's own inner
  `cargo test` prints straight through. Its one failure,
  `intent_graph::trace_document_is_fresh`, fails because `phase::fixture::copy`
  renames the copied crate to `app`, changing every persisted trace file's own
  crate-qualified validator name away from what the fixture's bundled,
  committed `trace.md` names — a renaming artifact of the fixture copy itself,
  not a defect this slice's own code has. Then the measured mutation run:
  `cargo run -q -p cargo-lid-rs -- mutants --diff-base main`, over the
  committed spike (`136946f`), against `main` at `3182c8d`: the run exits 0;
  one representative group line reads
  `group 0 (Traced(["runtime::tests::a_capture_value_that_is_not_a_string_is_refused_naming_it"])): 2 caught, 0 unviable, 0 survived`.
  Summed over all 48 group lines: **152 mutants tested — 137 caught, 15
  unviable, 0 survived, 0 missed.** Every unviable mutant fails to compile
  rather than running and passing: `cargo-mutants` tries
  `Ok(Default::default())`/`Default::default()`/`vec![Default::default()]` over
  a return type this slice deliberately gave no `Default` impl (`Config`,
  `CollectingRun`, `Span`, `TraceFile`, `LineFinding`, `CitedItem`, `FlowJoin`,
  `CrateFindings`, `Option<&'a shape_report::Crate>`).
- **The Phase 7 gate cost.** Two of the run's 48 groups' own plans include
  `runtime::tests::a_members_document_reflects_its_real_collecting_runs_findings`:
  a `Traced` group naming only this test (1 mutant: 1 caught, 0 unviable, 0
  survived) and the module's own `ModuleFallback` group, which this test
  shares with every other test in the module that backs no dedicated claim
  (31 mutants: 28 caught, 3 unviable, 0 survived) — 32 mutants in total run
  this one fixture. One fixture build's own cost, timed alone:
  `TMPDIR=<fresh> cargo test -q -p cargo-lid-rs --lib -- runtime::tests::a_members_document_reflects_its_real_collecting_runs_findings`,
  real 11.80 s (`/usr/bin/time -p`), the test itself reporting "finished in
  4.86 s".
- **Ambiguous joins: zero, confirmed by the real run.** No crate's own
  `docs/intent/runtime.md` — in this slice's own `#[validates]` fixtures, or
  in the real, whole-workspace run above — carries a `## Not counted` section
  outside the dedicated unit tests for `FlowJoin::Many`; the mechanism is
  claimed and validated
  (`AnEdgeMatchingSeveralFlowShapesIsReportedAmbiguousNotChecked`).

## Design

```rust,ignore
// Configuration: `[workspace.metadata.lid_rs.runtime] capture`, defaulting
// to `target/lid/traces` (README §7). Reuses
// `phase::policy::runtime_table_of` for the table itself (PO ruling
// 2026-09-26, runtime review, A5) rather than a second parser for the same
// `metadata.lid_rs.runtime` node `phase::policy` already reads for its own
// `min_inputs` key.
struct Config { capture: PathBuf }
fn config_of(project: &Project) -> Result<Config, String>;
const RUNTIME_KEY: &str = "runtime";
const CAPTURE_KEY: &str = "capture";
const DEFAULT_CAPTURE: &str = "target/lid/traces";
fn capture_setting(value: Option<&Value>) -> Result<PathBuf, String>;
fn capture_spelled(spelled: &Value) -> Result<PathBuf, String>; // string, or not
fn default_capture() -> PathBuf;
fn malformed_capture_value(other: &Value) -> Result<PathBuf, String>;
fn capture_path(path: PathBuf) -> Result<PathBuf, String>; // safe, or not
fn safe_capture_path(path: &Path) -> bool; // non-empty, relative, every component plain
fn unsafe_capture_value(path: PathBuf) -> Result<PathBuf, String>;
fn capture_dir(project: &Project, config: &Config) -> Result<PathBuf, String>;

// Trace candidates: only `*.json`, directly inside the directory, never a
// subdirectory. A missing directory answers the empty list.
fn trace_candidates(dir: &Path) -> Vec<PathBuf>;
fn clear_capture_dir(dir: &Path); // swallows a per-file removal error

// The collecting run: `cargo test --lib --workspace --no-fail-fast
// --locked` with `LID_RS_CAPTURE` set and `min_inputs` carried the way
// `phase::policy::min_inputs_env` already hands it to `Step::LibTests`;
// timed, exit status answered but never consulted.
const CAPTURE_VARIABLE: &str = "LID_RS_CAPTURE";
fn collecting_suite_args() -> Vec<String>;
struct CollectingRun { elapsed_seconds: f64, status: std::process::ExitStatus } // no Default: an unviable mutant, not a missed one
enum MinInputsEnv { Set(String), Remove } // no Default: an unviable mutant, not a missed one
// Pulled out of `run_collecting_suite`'s own body (a real subprocess spawn
// makes that function otherwise untestable without one) so this one decision
// is a plain, directly validated leaf; `run_collecting_suite`'s own match on
// the result is left as mechanical dispatch, one call per arm.
fn min_inputs_env_action(value: Option<String>) -> MinInputsEnv;
fn run_collecting_suite(project: &Project, dir: &Path) -> Result<CollectingRun, String>;

// Reading one persisted trace file: the format `lid_rs::validate::persist`
// already writes. Checks 23/24 come only from `findings` text, never
// recomputed from `spans`.
struct TraceFile { validator: String, findings: String, spans: Vec<Span> }
struct Span { file: String, name: String } // the bare identifier; see Facts
fn span_of(value: &Value) -> Result<Span, String>;
fn trace_file_of(path: &Path) -> Result<TraceFile, String>;

// Completeness: only a registered validator's own file counts. A stale file,
// or one a fixture wrote for its own purposes, is dropped in silence; a
// missing one for a *registered* validator refuses the whole run.
fn registered_validators(validations: &[EdgeRecord]) -> BTreeSet<String>;
// Excluded BEFORE `trace_file_of` parses anything: a candidate's own file
// name — everything before the literal `.json` suffix,
// `lid_rs::validate::trace_file_name`'s own format exactly — must name a
// registered validator, or `known_candidates` drops it in silence. A stale
// or foreign `*.json` file this excludes here can never refuse the run; only
// a malformed file that *is* named for a registered validator does, from
// `trace_file_of`'s own error path.
fn known_candidates(paths: Vec<PathBuf>, registered: &BTreeSet<String>) -> Vec<PathBuf>;
fn candidate_is_registered(path: &Path, registered: &BTreeSet<String>) -> bool;
// A second, content-level filter after parsing: a kept file's own `validator`
// field (not just its name) must also be registered.
fn known_trace_files(files: Vec<TraceFile>, registered: &BTreeSet<String>) -> Vec<TraceFile>;
const CANARY_SENTINEL: &str = "lid_rs::registry::canary::sentinel";
fn is_canary_sentinel(validator: &str) -> bool;
fn missing_validators(known: &[TraceFile], registered: &BTreeSet<String>) -> BTreeSet<String>; // never the canary sentinel
fn refuse_if_incomplete(missing: &BTreeSet<String>) -> Result<(), String>;
fn missing_validators_message(missing: &BTreeSet<String>) -> String;

// The reached set, and checks 23/24 read from `findings` text alone.
fn reached_set(files: &[TraceFile]) -> BTreeSet<(String, String)>;
enum LineFinding { Unreached(String), WrongOutcome(String) }
fn line_finding(line: &str) -> Option<LineFinding>; // "unreached: "/"wrong outcome: " prefixes
fn findings_of(text: &str) -> Vec<LineFinding>;
fn finding_claim(finding: &LineFinding) -> &str;

// Attributing a claim to its owning crate and slice.
fn crate_module_prefix(package_name: &str) -> String;
fn last_segment(path: &str) -> &str;
fn claim_first_segment(claim: &str) -> &str;
fn claim_owning_crate<'a>(claim: &str, members: &'a [shape_report::Crate]) -> Option<&'a shape_report::Crate>;
fn absolute(root: &Path, file: impl AsRef<Path>) -> PathBuf;
fn claim_slice(project: &Project, root: &Path, crate_root: &Path, claim: &str, specs: &[SpecRecord]) -> Option<String>;

// Check 25's join: cited items (deduplicated `IMPLEMENTATIONS` edges)
// against the flow set (every flow-classified shape, rebased), by file and
// last segment (README constraint 2 — never a parsed name).
struct CitedItem { file: String, item: String }
fn cited_items(impls: &[EdgeRecord]) -> BTreeSet<CitedItem>;
fn flow_node_of(shape: &lid_rs_shape::Shape, root: &Path) -> (String, String);
fn rebased(file: &Path, root: &Path) -> String;
fn flow_set(project: &Project, root: &Path, allow_macros: &[String]) -> Vec<(String, String)>;
enum FlowJoin { Zero, One, Many(usize) }
fn flow_join_for(item: &CitedItem, flows: &[(String, String)]) -> FlowJoin;
fn zero_flow_join() -> FlowJoin;
fn one_flow_join() -> FlowJoin;
fn many_flow_join(matches: &[&(String, String)]) -> FlowJoin; // a matched slice, not a bare usize
fn ambiguous_line(item: &CitedItem, count: usize) -> String;
fn check25_finding(item: &CitedItem, reached: &BTreeSet<(String, String)>) -> Option<String>;
fn flow_node_slice(project: &Project, crate_root: &Path, root: &Path, item: &CitedItem) -> String;

// The per-crate document: a slice-counts table, the sorted unreached-flow
// list, and (where non-empty) a "Not counted" section for ambiguous joins.
struct SliceCounts { c23: usize, c24: usize, c25: usize }
fn document_path(crate_root: &Path) -> PathBuf; // pub, #[leaf]: docs/intent/runtime.md
fn write_document(crate_root: &Path, text: &str) -> Result<(), String>;
fn zeroed_slice_counts(project: &Project, crate_root: &Path) -> BTreeMap<String, SliceCounts>;
fn counts_row_line(slice: &str, counts: SliceCounts) -> String;
fn no_slice_counts_row(counts: &BTreeMap<String, SliceCounts>) -> String;
fn slice_counts_table(counts: &BTreeMap<String, SliceCounts>) -> String;
fn unreached_flow_section(lines: Vec<String>) -> String;
fn not_counted_section(lines: Vec<String>) -> String;
fn document_text(name: &str, slice_counts: &BTreeMap<String, SliceCounts>, unreached: Vec<String>, not_counted: Vec<String>) -> String;

// Wiring: one registry dump (`mutants::collect_registries`, which loops
// internally over every library member and aggregates — see Decisions,
// "Registry scope") and one flow set for the whole workspace, read once and
// shared; then one document per crate, its own findings attributed by file.
struct CrateFindings { slice_counts: BTreeMap<String, SliceCounts>, unreached: Vec<String>, not_counted: Vec<String> }
struct RuntimeCtx<'a> { project: &'a Project, root: &'a Path, members: &'a [shape_report::Crate], specs: &'a [SpecRecord], flows: &'a [(String, String)], reached: &'a BTreeSet<(String, String)> }
fn finding_owned_by(finding: &LineFinding, member: &shape_report::Crate, members: &[shape_report::Crate]) -> bool;
fn count_one_finding(entry: &mut SliceCounts, finding: &LineFinding);
fn check_23_24_counts(ctx: &RuntimeCtx, member: &shape_report::Crate, findings: &[LineFinding]) -> BTreeMap<String, SliceCounts>;
fn check_25_counts(ctx: &RuntimeCtx, member: &shape_report::Crate, cited: &BTreeSet<CitedItem>, slice_counts: &mut BTreeMap<String, SliceCounts>) -> (Vec<String>, Vec<String>);
fn count_one_flow_node(ctx: &RuntimeCtx, member: &shape_report::Crate, item: &CitedItem, slice_counts: &mut BTreeMap<String, SliceCounts>, unreached: &mut Vec<String>);
fn crate_findings(ctx: &RuntimeCtx, member: &shape_report::Crate, findings: &[LineFinding], cited: &BTreeSet<CitedItem>) -> CrateFindings;
fn owning_crate_name(file: &str, root: &Path, members: &[shape_report::Crate]) -> Option<String>;
// `report`'s own call list, in order: `config_of`, `capture_dir`,
// `clear_capture_dir`, `run_collecting_suite`,
// `crate::mutants::collect_registries`, `registered_validators`,
// `known_candidates` (over `trace_candidates`), `trace_file_of` (once per
// candidate), `known_trace_files`, `refuse_if_incomplete` (over
// `missing_validators`), `reached_set`, `findings_of`, `project.root`,
// `shape_report::crates_of`, `shape_report::config_of`, `cited_items`,
// `flow_set`; then, once per library member: `crate_findings`,
// `write_document` (over `document_text`).
fn report(project: &Project) -> Result<(), String>; // pub(crate); the whole pipeline
fn no_arguments(args: &[String]) -> Result<(), String>;
fn refuse_if_capturing(already_set: Option<String>) -> Result<(), String>; // recursion guard; see Context
pub fn run(args: &[String]) -> Result<(), String>;
```

## Shape

Every row is the real, measured answer from `lid_rs_shape::classify` run
directly against the spike's own crate root (a temporary, `#[ignore]`d unit
test dumping every `Shape` under `src/runtime/`, removed once these figures
were taken), cross-checked against the real, gated `cargo lid-rs shape` run
(Facts, above): 0 findings measured, 1 pinned item, both under
`cargo-lid-rs/src/runtime/`. `cargo lid-rs shape` (a branch build of
`cargo-lid-rs`, not the installed one) runs again as a Phase 4 exit check,
once every leaf below this layer exists to classify; the PO runs it by hand
before the Phase 7 commit turn, since the installed binary's own shape pass
runs in-process and would otherwise write `shape.md` from a stale build
(the "Hook gate writes shape.md with the installed binary" gap).

Five leaves below are written the exact way they are only because a
different, more natural phrasing would flip their own classification —
each body form is the whole reason for its row:
- `known_candidates`: `paths.into_iter().filter(|path| candidate_is_registered(path, registered)).collect()` —
  a bare iterator chain ending in `.collect()`, no intermediate `let`.
- `known_trace_files`: `files.into_iter().filter(|file| registered.contains(&file.validator)).collect()` —
  the same chain shape, over the parsed form instead of the path.
- `capture_setting`: two match arms only (`Some`/`None`), each a tail call,
  so this decision never reaches `capture_spelled`'s own arm count and the
  two together stay below `dispatch_arms = 3`.
- `absolute`: `root.join(file)` where `file: impl AsRef<Path>` — the generic
  parameter itself, not the call shape, is what keeps this a leaf (a
  concrete `&Path` parameter would make it flow).
- `capture_dir`: `Ok(project.root()?.join(...))` — the `?` nests a call
  inside the `Ok(...)` constructor, which forces leaf regardless of how
  trivial the rest of the expression is.

| Item | Flow/Leaf | Role |
|---|---|---|
| `cargo_lid_rs::runtime` | — | This slice's module. |
| `Config`, `CollectingRun`, `TraceFile`, `Span`, `CitedItem`, `FlowJoin`, `SliceCounts`, `CrateFindings`, `RuntimeCtx`, `LineFinding`, `MinInputsEnv` | — | Plain data and one small enum each; no shape row of their own. |
| `config_of` | leaf | Composes `runtime_table_of`/`capture_setting`; carries no claim of its own (one claim, one deciding leaf). |
| `capture_setting` | leaf, 2-arm | Kept at two arms so neither this decision nor `capture_spelled`'s reaches `dispatch_arms = 3` (Decision, below, matching `conformance::level_of`/`level_spelled`). |
| `capture_spelled` | **flow**, 2-arm | Measured: `&Value` param, `Result<PathBuf, String>` return — `Ok` type `PathBuf`, not the denied `String`. |
| `default_capture` | **flow** | Single call `PathBuf::from(DEFAULT_CAPTURE)`. Measured: no param, non-`Result` return, exempt from rule V regardless. |
| `malformed_capture_value` | leaf | Needs `format!`. |
| `capture_path` | **flow**, 2-arm | Measured: `PathBuf` param, `Result<PathBuf, String>` return — neither denied. |
| `safe_capture_path` | leaf | A boolean expression chained with `&&`, not a bare call. |
| `unsafe_capture_value` | leaf | Needs `format!`. |
| `capture_dir` | leaf | `Ok(project.root()?.join(...))` — nested call, forced leaf. |
| `trace_candidates` | **flow** | Measured: `&Path` param, `Vec<PathBuf>` return (non-`Result`, exempt). |
| `clear_capture_dir` | leaf | A `for` loop over `trace_candidates`; swallows its own per-file error by design (Context, above). |
| `collecting_suite_args` | **flow** | Measured: no param, `Vec<String>` return — non-`Result`, exempt from rule V regardless of the denied name `String` inside it (Facts, above). |
| `min_inputs_env_action` | leaf, 2-arm | Measured directly (a temporary, `#[ignore]`d dump test against the spike, removed once this row was written): `Shape { function: "min_inputs_env_action", public: false, flow: false, first_failed: Some(2), dispatch_arity: 2, marked_leaf: false, marked_flow: false }`. One `match`, so F2's first half (at most one decision structure) holds; its two arms each construct `MinInputsEnv::Set(value)`/`MinInputsEnv::Remove` — a tuple or unit-variant literal, not "a single call" F2's second half requires, the same reading `lid-rs-shape/src/lld.md`'s own dispatch-cascade burn-down gives for `relative_to`/`counted`/`parts_of`/`under` there ("every arm is a struct or tuple literal, not 'a single call,' so F2 already fails them"). F2 is this body's first failed rule regardless of its low, below-threshold arm count. This is why the earlier read of this function as flow (an unmeasured assumption this review round corrected) was wrong: pulled out of `run_collecting_suite`'s own body specifically so this decision would be "a plain, directly validated leaf" — its own doc comment already says so (Design, above) — and the shape pass agrees, independently. Stubbed at Phase 3 as `let _ = (value,); todo!("min_inputs_env_action")`, red for its own behaviour from that point on, the same as every other leaf. |
| `run_collecting_suite` | leaf, `#[leaf]` (pinned, private) | The one subprocess call; carries no claim of its own — reached only by the end-to-end validator (Decision, "Check 12 and the end-to-end validator," below). |
| `span_of` | leaf | Two `?`-chained lookups, not a single tail call. |
| `trace_file_of` | leaf | A local closure (`field`) and multiple statements. |
| `registered_validators` | **flow** | Measured: `&[EdgeRecord]` param, `BTreeSet<String>` return (non-`Result`, exempt). |
| `known_trace_files` | **flow** | Measured: `Vec<TraceFile>`/`&BTreeSet<String>` params, `Vec<TraceFile>` return — none denied. |
| `is_canary_sentinel` | leaf | A bare `==` expression, not a call. |
| `missing_validators` | **flow** | Measured: `&[TraceFile]`/`&BTreeSet<String>` params, `BTreeSet<String>` return (non-`Result`, exempt). |
| `refuse_if_incomplete` | leaf, 2-arm | Below threshold regardless; needs `missing_validators_message`. |
| `missing_validators_message` | leaf | Needs `format!`/`join`. |
| `reached_set` | **flow** | Measured: `&[TraceFile]` param, `BTreeSet<(String, String)>` return (non-`Result`, exempt). |
| `line_finding` | leaf | An early `return` plus a trailing `.map`; more than one shape. |
| `findings_of` | leaf | A `for` loop with an `if let` — not an admitted call-form and not the one admitted decision structure, so F1 fails and this is leaf; a plain `&str` parameter needs no disguise as a result (Facts, above). |
| `finding_claim` | leaf, 1-arm (or-pattern) | Single match arm; below threshold regardless. |
| `crate_module_prefix` | leaf | Literal `.replace` arguments. |
| `last_segment` | leaf | `.map_or` with a closure. |
| `claim_first_segment` | leaf | Same shape as `last_segment`. |
| `claim_owning_crate` | leaf | `let` then `.find` with a closure. |
| `absolute` | leaf | `root.join(file)` where `file: impl AsRef<Path>` — a generic parameter, outside rule V's plain-name test either way. |
| `claim_slice` | leaf | `?`-chained `.find` then a call; more than one shape. |
| `cited_items` | **flow** | Measured: `&[EdgeRecord]` param, `BTreeSet<CitedItem>` return (non-`Result`, exempt). |
| `flow_node_of` | leaf | A tuple of a call and a field read, not one call. |
| `rebased` | leaf | `.map_or_else` with two closures. |
| `flow_set` | **flow** | Measured: `&Project`/`&Path`/`&[String]` params, `Vec<(String, String)>` return (non-`Result`, exempt); cited and flow together (Facts, above). |
| `flow_join_for` | **flow**, 3-arm | Measured: `&CitedItem`/`&[(String, String)]` params, `FlowJoin` return — none denied; every arm a single call on a bound `matches.len()`. |
| `zero_flow_join` | leaf | Bare unit variant, no call. |
| `one_flow_join` | leaf | Same. |
| `many_flow_join` | **flow** | Measured: `&[&(String, String)]` param — not the denied `usize` — `FlowJoin` return. |
| `ambiguous_line` | leaf | Needs `format!`. |
| `check25_finding` | leaf | An `if`/`else` over a `.contains` call, not a bare match. |
| `flow_node_slice` | leaf | `.unwrap_or_else` with a closure. |
| `document_path` | leaf, `#[leaf]` (pinned), `pub` | One join call; the one Pinned item this slice carries (Facts, above). `pub` for neither of today's own callers — `write_document` and the `#[cfg(test)]` module are both this same module, needing no visibility at all — but for `phase::policy::tolerated_document_paths`, which already takes `shape_report::document_path` and `conformance::document_path` by path the identical way (measured directly against the spike's own source); `runtime::document_path` joining that list is exactly Deferred 6, and a caller outside this module cannot name a private item. |
| `write_document` | leaf | Multiple statements. |
| `zeroed_slice_counts` | **flow** | Measured: `&Project`/`&Path` params, `BTreeMap<String, SliceCounts>` return (non-`Result`, exempt). |
| `counts_row_line`, `no_slice_counts_row`, `slice_counts_table`, `unreached_flow_section`, `not_counted_section`, `document_text` | leaf | Pure formatting; no claim needs a decision here beyond what each already cites. |
| `finding_owned_by`, `count_one_finding`, `check_23_24_counts`, `check_25_counts`, `count_one_flow_node`, `crate_findings`, `owning_crate_name` | leaf | Each folds or composes over more than one statement; `count_one_finding`'s own `match` is two arms, below threshold. |
| `report` | leaf | A `for` loop over every library member — not an admitted call-form — wiring every step above; carries the one end-to-end claim (Decision, below). |
| `no_arguments` | leaf, 2-arm | Below threshold regardless. |
| `refuse_if_capturing` | leaf, 2-arm | Below threshold regardless. |
| `run` | **flow** | Measured: `&[String]` param, `Result<(), String>` return — `Ok` type `()`, not denied; `pub`, but flow, not leaf, so rule B does not apply. |

## Claims

`#[derive(Spec)]` unit structs in `cargo-lid-rs/src/runtime/spec.rs`, in the
house form `cargo-lid-rs/src/conformance/spec.rs` sets: a doc comment reading
"When `fn` …, it shall …", the trigger ending at the first comma outside
backticks, descriptive CamelCase names. Every claim below has exactly one
`#[validates]` test citing it (Validation, below); "one claim, one deciding
leaf" claims nothing of the plain compositions (`config_of`, `crate_findings`,
`check_23_24_counts`, and the document-formatting helpers) — `report` and
`flow_set` compose over several steps too, but each is cited and each carries
its own dedicated `#[validates]` test, so neither belongs in this list.

### Phase 2: exact text

The Phase 2 source: every claim struct in `cargo-lid-rs/src/runtime/spec.rs`,
copied verbatim — doc comment, `#[derive(Spec)]`, and struct line — in the
file's own order, with its own group header comments.

```rust,ignore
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
```

### Claims, in prose

- `AnyArgumentIsRejectedByName` — When `no_arguments` is given an argument
  list that is not empty, it shall refuse, naming the first argument of that
  list.
- `ProcessAlreadyCapturingIsRefusedNamingTheVariable` — When
  `refuse_if_capturing` is given that `LID_RS_CAPTURE` is already set in this
  process's own environment, it shall refuse, naming `LID_RS_CAPTURE`.
- `AnAbsentCaptureKeyDefaultsToTargetLidTraces` — When `capture_setting` is
  given no value, the setting it answers shall be `"target/lid/traces"`.
- `ACaptureValueThatIsNotAStringIsRefusedNamingIt` — When `capture_spelled` is
  given a value that is not a JSON string, it shall refuse, naming
  `runtime.capture` and the value as written.
- `ASafeCapturePathIsNonEmptyRelativeAndPlainNamed` — When `safe_capture_path`
  is given a path, the answer it gives shall be true exactly when that path is
  non-empty and relative and holds only plain-name components.
- `ASafeCapturePathIsCarriedAsWritten` — When `capture_path` is given a path
  `safe_capture_path` accepts, the setting it answers shall be that path
  unchanged.
- `AnUnsafeCaptureValueIsRefusedNamingIt` — When `capture_path` is given a path
  `safe_capture_path` refuses, it shall refuse, naming that path as written.
- `TheCaptureDirectoryIsResolvedAgainstTheWorkspaceRoot` — When `capture_dir`
  is given a configuration, the directory it answers shall be that
  configuration's `capture` setting joined onto the project's own workspace
  root.
- `AJsonFileDirectlyInsideADirectoryIsATraceCandidate` — When
  `trace_candidates` is given a directory holding regular `.json` files, the
  paths it answers shall be every one of them.
- `AMissingCaptureDirectoryAnswersNoTraceCandidates` — When `trace_candidates`
  is given a directory that does not exist, the paths it answers shall be
  empty.
- `OnlyJsonFilesDirectlyInTheCaptureDirectoryAreRemoved` — When
  `clear_capture_dir` is given a directory holding files, the ones removed
  shall be exactly its own `.json` files, never a subdirectory and never a file
  of any other name.
- `TheCollectingSuiteRunsCargoTestLibWorkspaceNoFailFastLocked` — When
  `collecting_suite_args` answers the collecting run's own arguments, they
  shall be exactly `test`, `--lib`, `--workspace`, `--no-fail-fast`,
  `--locked`.
- `ATraceFileParsesItsValidatorAndFindings` — When `trace_file_of` is given a
  well-formed trace file, the value it answers shall carry that file's own
  `validator` and `findings` fields, unchanged.
- `ATraceFilesSpansParseTheirFileAndName` — When `span_of` is given one span's
  JSON object, the value it answers shall carry that object's own `file` and
  `name` fields, unchanged.
- `AnUnreadableOrMalformedTraceFileIsRefusedNamingThePath` — When
  `trace_file_of` is given a file it cannot read or parse, it shall refuse,
  naming that file's own path.
- `ARegisteredValidatorIsOneNamedByAValidationsEdge` — When
  `registered_validators` is given every `VALIDATIONS` edge, the set it answers
  shall carry each edge's own `item`.
- `AStaleOrFixtureTraceFileIsDroppedSilently` — When `known_trace_files` is
  given trace files and the registered validators, the ones it keeps shall be
  exactly those whose own `validator` is among them.
- `AFileNamedForNoRegisteredValidatorIsExcludedBeforeParsing` — When
  `known_candidates` is given trace candidates and the registered validators,
  the ones it keeps shall be exactly those whose own file name, before
  `.json`, is among them — excluded before either is ever parsed.
- `TheMissingValidatorsAreTheRegisteredOnesNoKnownFileNames` — When
  `missing_validators` is given the known trace files and the registered
  validators, the set it answers shall be every registered validator none of
  those files names.
- `TheCanarySentinelIsNeverCountedMissing` — When `missing_validators` is given
  the registry canary's own sentinel edge among the registered validators, the
  set it answers shall carry no entry for it.
- `AMissingTraceFileForARegisteredValidatorRefusesTheRunNamingIt` — When
  `refuse_if_incomplete` is given a non-empty set of missing validators, it
  shall refuse, naming every one of them.
- `TheReachedSetIsTheUnionOfEverySpansFileAndName` — When `reached_set` is
  given every known trace file, the set it answers shall be the union of every
  span's own `(file, name)` across all of them.
- `ALineBeginningUnreachedNamesACheck23Finding` — When `line_finding` is given
  a line beginning `"unreached: "`, the finding it answers shall be
  `LineFinding::Unreached` carrying the rest of that line.
- `ALineBeginningWrongOutcomeNamesACheck24Finding` — When `line_finding` is
  given a line beginning `"wrong outcome: "`, the finding it answers shall be
  `LineFinding::WrongOutcome` carrying the rest of that line.
- `ANeitherPrefixedLineIsNotAFinding` — When `line_finding` is given a line
  beginning with neither literal prefix, the finding it answers shall be
  `None`.
- `EveryNamedLineOfAFindingsTextIsCarriedInOrder` — When `findings_of` is
  given a trace file's own `findings` text, the list it answers shall carry
  every line `line_finding` names a finding, in the text's own order, and no
  other line.
- `PackageHyphensBecomeUnderscores` — When `crate_module_prefix` is given a
  package name, the prefix it answers shall be that name with every `-` mapped
  to `_`.
- `TheLastSegmentOfAPathIsAfterItsFinalDoubleColon` — When `last_segment` is
  given a path holding `::`, the segment it answers shall be the part after
  that path's final `::`.
- `AClaimsOwningCrateIsItsNamesFirstSegment` — When `claim_owning_crate` is
  given a claim name and the library members, the crate it answers shall be the
  one whose own module prefix equals that name's first `::` segment.
- `AClaimIsAttributedToTheSliceOwningItsDefiningFile` — When `claim_slice` is
  given a claim the dumped specs name, the slice it answers shall be
  `layout::slice_owning`'s own answer for that claim's own defining file.
- `TheOwningCrateNameIsTheOneMemberWhoseRootTheFileStartsWith` — When
  `owning_crate_name` is given a workspace-relative file and the library
  members, the name it answers shall be the one member whose own root the
  file's absolute path starts with, or `None` where no member's does.
- `AFindingIsOwnedByTheMemberItsClaimsOwningCrateNames` — When
  `finding_owned_by` is given a finding and a member, the answer it gives
  shall be true exactly when `claim_owning_crate` names that member for the
  finding's own claim.
- `ACitedSetHasOneEntryPerFileAndItemHoweverManyClaimsItImplements` — When
  `cited_items` is given every `IMPLEMENTATIONS` edge, the set it answers shall
  carry exactly one entry for a citing function however many claims it cites.
- `TheFlowSetIsEveryFlowShapesRebasedFileAndFunction` — When `flow_set` is
  given every library member, the set it answers shall carry every
  flow-classified shape's own file, rebased against the workspace root, paired
  with its own function name.
- `AnEdgeMatchingNoFlowShapeIsNotAFlowNode` — When `flow_join_for` is given a
  cited item and a flow set carrying no shape at its own file and function, the
  join it answers shall be `FlowJoin::Zero`.
- `AnEdgeMatchingExactlyOneFlowShapeIsTheFlowNodeToCheck` — When
  `flow_join_for` is given a cited item and a flow set carrying exactly one
  shape at its own file and function, the join it answers shall be
  `FlowJoin::One`.
- `AnEdgeMatchingSeveralFlowShapesIsReportedAmbiguousNotChecked` — When
  `flow_join_for` is given a cited item and a flow set carrying several shapes
  at its own file and function, the join it answers shall be `FlowJoin::Many`
  carrying their count.
- `ACitedFlowNodeInTheReachedSetIsNoFinding` — When `check25_finding` is given
  a cited flow node whose own `(file, function)` the reached set carries, the
  finding it answers shall be `None`.
- `ACitedFlowNodeNotInTheReachedSetIsAFinding` — When `check25_finding` is
  given a cited flow node whose own `(file, function)` the reached set does not
  carry, the finding it answers shall be `Some`, carrying that node's own
  path.
- `AFlowNodeIsAttributedToTheSliceOwningItsFile` — When `flow_node_slice` is
  given a cited flow node, the slice it answers shall be
  `layout::slice_owning`'s own answer for that node's own file, or `(no slice)`
  where none owns it.
- `MinInputsIsSetWhenConfiguredAndRemovedOtherwise` — When
  `min_inputs_env_action` is given the project's own `min_inputs` value, the
  answer it gives shall carry that value where there is one, and answer
  removal where there is none.
- `AZeroFlowJoinLeavesTheCountsAndTheUnreachedListUnchanged` — When
  `check_25_counts` is given a cited item the flow set carries no shape at its
  own file and function for, the counts and the unreached list it answers
  shall be unchanged.
- `AManyFlowJoinIsCarriedNotCountedLeavingTheCountsUnchanged` — When
  `check_25_counts` is given a cited item the flow set carries several shapes
  at its own file and function for, the not-counted list it answers shall
  carry `ambiguous_line`'s own line for it, leaving its own counts unchanged.
- `ACitedFlowNodeWithNoFindingLeavesTheCountsAndTheUnreachedListUnchanged` —
  When `count_one_flow_node` is given a cited flow node whose own
  `(file, function)` the reached set carries, the counts and the unreached
  list it updates shall be unchanged.
- `ACitedFlowNodeWithAFindingRaisesC25AndIsCarriedUnreached` — When
  `count_one_flow_node` is given a cited flow node whose own `(file, function)`
  the reached set does not carry, it shall carry the finding's own line onto
  the unreached list it updates, raising that node's own slice's `c25` by one.
- `EveryLayoutSliceBeginsItsCrateAtZero` — When `zeroed_slice_counts` is given
  a crate's root, the map it answers shall carry every layout slice that crate
  holds, each starting at a zeroed count.
- `AnUnreachedOrWrongOutcomeFindingIncrementsItsOwnCount` — When
  `count_one_finding` is given a finding, the entry it updates shall carry
  that finding's own check total one higher than before — `c23` for
  unreached, `c24` for wrong outcome.
- `TheNoSliceRowAppearsExactlyWhenTheUnattributedFoldIsNonzero` — When
  `no_slice_counts_row` is given a crate's own slice counts, the row it
  answers shall be present exactly when the `(no slice)` entry is not all
  zero, and empty otherwise.
- `TheUnreachedListIsSortedLexically` — When `unreached_flow_section` is given
  unreached-flow-node lines, the text it answers shall carry them sorted
  lexically, and be empty where there are none.
- `TheNotCountedSectionAppearsExactlyWhenAmbiguousJoinsExist` — When
  `not_counted_section` is given ambiguous-join lines, the text it answers
  shall carry them sorted under a `## Not counted` heading exactly when the
  list is not empty, and be empty otherwise.
- `TheDocumentIsDocsIntentRuntimeMdUnderTheCrateRoot` — When `document_path` is
  given a crate's root, the path it answers shall be `docs/intent/runtime.md`
  under that root.
- `WritingTheRuntimeDocumentCreatesItsDirectoryOnDemand` — When
  `write_document` is given a crate root and a document's text, the file at
  that root's `docs/intent/runtime.md` shall be that text, its `docs/intent`
  directory created where it does not exist.
- `AFailedRuntimeWriteIsRefusedNamingThePath` — When `write_document` cannot
  write the document, it shall refuse, naming the document's own path.
- `AMembersDocumentReflectsItsRealCollectingRunsFindings` — When `report` runs
  a real collecting suite over a project, the `docs/intent/runtime.md` it
  writes for a member shall carry its own real check-25 counts and its own
  real unreached-flow-node line, from spans a real, persisted trace file
  recorded — narrowed to check 25 alone (Decisions, "The end-to-end claim is
  narrowed to check 25"): a check-23 or check-24 finding needs a claim with no
  validator, or one whose own `Outcome` disagrees with what it records, which
  neither this fixture nor a cheap one manufactures.

54 claims.

**The claim-compile check.** `cargo check -p cargo-lid-rs --all-targets`,
run against the committed spike (`136946f`) with a private, fresh `$TMPDIR` —
measured directly: the log's own last line
before the exit code reads
``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.34s``,
exit 0. All 54 `#[derive(Spec)]` structs above compile.

## Validation

Every claim above has exactly one `#[validates]` test naming it in
`cargo-lid-rs/src/runtime/mod.rs`'s own `#[cfg(test)] mod tests`, snake-cased
from the claim it cites (check 14: a naming rule, not one validator per claim).
Confirmed against `todo!()` at Phase 3: each test asserts a specific answer (a
`PathBuf`, a `Vec`, a `BTreeSet`, an error's own substring, a `FlowJoin`
variant) that a `todo!()` body cannot produce, so every claim goes red before
Phase 6. No test in this module is written without a `#[validates]` citing it —
every function that once had a bare `#[test]` (the pure-formatting helpers, the
attribution helpers) is either cited by the claim it backs
(`no_slice_counts_row`, `unreached_flow_section`, `not_counted_section`, and
the attribution chain each carry their own claim above) or is exercised only
inside another claim's own test, with no test of its own.

**A rule against recursion.** No test in this module calls `run`, calls
`report` against the real workspace, or calls `run_collecting_suite` against
the real workspace — `AnyArgumentIsRejectedByName`'s own validator calls
`no_arguments` directly, not `run`, and the one end-to-end validator below
copies a small fixture rather than ever pointing the collecting suite at this
repository's own tree.

**The end-to-end validator.**
`a_members_document_reflects_its_real_collecting_runs_findings` (citing
`AMembersDocumentReflectsItsRealCollectingRunsFindings`) follows
`phase::tests::the_min_inputs_setting_is_passed_to_step_regen_and_step_lib_tests`'s
own precedent: it copies a small fixture project with `phase::fixture::copy`,
under a per-process-unique name
(`format!("runtime-report-{}", std::process::id())`, never a fixed `$TMPDIR`
name), calls `report(&project)` for real, and asserts the written
`docs/intent/runtime.md` both starts with the expected heading and mentions
`cargo lid-rs runtime`. `report` is itself cited
(`AMembersDocumentReflectsItsRealCollectingRunsFindings`), and this end-to-end
test is its own dedicated validator. `flow_set` is cited too
(`TheFlowSetIsEveryFlowShapesRebasedFileAndFunction`), but by a separate,
dedicated test (`the_flow_set_is_every_flow_shapes_rebased_file_and_function`)
that asserts a known real shape's own rebased tuple, not by this end-to-end
test. What this one test alone reaches is `run_collecting_suite` and the
formatting/attribution leaves that carry no claim of their own —
`config_of`, `crate_findings`, `check_23_24_counts`, `slice_counts_table`,
`absolute` — none of which has a dedicated `#[validates]` test, so check 12's
module-fallback rule (every test in the module runs against an uncited
function's mutants) finds this one, and only this one, calling each of them for
real. The other functions this test reaches —
`check_25_counts`, `count_one_flow_node`, `owning_crate_name`, `findings_of`,
`finding_owned_by` — now each carry their own claim and their own dedicated
`#[validates]` test, reached by the end-to-end test only incidentally, the
same way any other cited leaf is.

**Five validators strengthened past the reference spike's.** A
validator-vacuity review found five of the 54 tests above where a plausible
wrong body still passes; each is fixed by one change to the existing test's
own fixture, varying one thing, adding no new claim. `runtime::tests` is the
reference spike's own module (`79526a2`), byte for byte, except for these
five:

- `an_unreached_or_wrong_outcome_finding_increments_its_own_count`
  (`AnUnreachedOrWrongOutcomeFindingIncrementsItsOwnCount`, "one higher than
  before"): its `specs` gain a second
  `SpecRecord { name: "lid_rs::spec::OtherThing", file: "also/does/not/exist.rs" }`,
  its `findings` gain a second
  `LineFinding::Unreached("lid_rs::spec::OtherThing")` — a distinct claim
  resolving to the same `"(no slice)"` slice as the first — and the
  assertion becomes `SliceCounts { c23: 2, c24: 1, c25: 0 }`.
- `a_missing_trace_file_for_a_registered_validator_refuses_the_run_naming_it`
  (`AMissingTraceFileForARegisteredValidatorRefusesTheRunNamingIt`, "naming
  every one of them"): `missing` gains a second entry, `"a::tests::three"`,
  and a second assertion that the refusal contains it too.
- `the_no_slice_row_appears_exactly_when_the_unattributed_fold_is_nonzero`
  (`TheNoSliceRowAppearsExactlyWhenTheUnattributedFoldIsNonzero`, "not all
  zero"): two more cases, each struct-updated from `SliceCounts::default()`
  with one field raised — `SliceCounts { c24: 1, ..SliceCounts::default() }`
  and `SliceCounts { c25: 1, ..SliceCounts::default() }` — each asserting
  `no_slice_counts_row` still answers the row.
- `every_named_line_of_a_findings_text_is_carried_in_order`
  (`EveryNamedLineOfAFindingsTextIsCarriedInOrder`, "in the text's own
  order"): a second text with the same two prefixed lines in the opposite
  order, `"wrong outcome: a::Two\nunreached: a::One\n"`, asserting
  `findings_of` keeps that order rather than sorting by kind.
- `an_unreadable_or_malformed_trace_file_is_refused_naming_the_path`
  (`AnUnreadableOrMalformedTraceFileIsRefusedNamingThePath`, "cannot read or
  parse"): a second path, `dir.join("missing.json")`, never created (so
  `trace_file_of` takes its read-failure arm, not its parse-failure arm),
  asserting the refusal names it too.

Measured in a throwaway worktree from the reference spike `79526a2`, since
removed: each of the five strengthened tests is green against the real,
committed bodies. Each also turns red against the wrong body the review
proposed for it — `count_one_finding` setting `c23`/`c24` in place of
incrementing them
(`assertion `left == right` failed / left: SliceCounts { c23: 1, c24: 1, c25:
0 } / right: SliceCounts { c23: 2, c24: 1, c25: 0 }`),
`missing_validators_message` naming only `missing.iter().next()`
(`runtime: no trace file for: a::tests::three`), `no_slice_counts_row`
testing only `c23 == 0` for "all zero"
(`left: "" / right: "| (no slice) | 0 | 1 | 0 |\n"`), `findings_of` sorting
its collected findings so `Unreached` precedes `WrongOutcome`
(`left: [Unreached("a::One"), WrongOutcome("a::Two")] / right:
[WrongOutcome("a::Two"), Unreached("a::One")]`), and `trace_file_of`'s
read-failure arm dropping the path while its parse-failure arm is unchanged
(`reading: No such file or directory (os error 2)`) — while each ORIGINAL,
unstrengthened test still passed under that very same wrong body, confirming
the vacuity. `cargo test -q -p cargo-lid-rs --lib --locked -- runtime::`,
over the strengthened module and the real bodies together:
`test result: ok. 54 passed; 0 failed; 0 ignored; 0 measured; 857 filtered
out`.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Command shape | A subcommand mirroring `shape`/`conform`: per-crate `docs/intent/runtime.md`, print-only, no warn-to-deny ramp | Modelling it on `lid-rs-pipeline`'s `suite` (a session, state, resumption) | A read-only report over already-decided verdicts is not a session; `suite`'s shape would pull `pipeline.md`/the catalog into a slice that must not touch either. |
| Who runs the collecting suite | This command runs it itself, timing it internally with `std::time::Instant` | Requiring a caller to have already run `cargo test --lib --workspace` under `LID_RS_CAPTURE` | From a directory of files alone this slice cannot tell "correct" from "stale" — only running the suite itself guarantees the traces it reads are current. |
| The capture directory is bounded | `capture` is refused, naming the value, when empty, absolute, or holding a non-plain-name component; clearing removes only `*.json` files directly inside it | Accepting any string and resolving it as given; clearing the directory recursively | An unbounded string could name the workspace root itself or walk outside it with `..`; a recursive clear could remove a directory a human placed there for another reason. Both risks are structural, not hypothetical, once this command runs unattended. The bound is lexical: every component `Path::components` yields is `Normal` (`safe_capture_path`), checked on the written path's own text, before any filesystem access — a symlink named as a plain component is accepted here and followed wherever `std::fs::read_dir`/`remove_file` later resolve it, exactly as any other relative path would be; this slice does not itself resolve or reject symlinks. |
| Reusing `phase::policy::runtime_table_of` | This slice's own `config_of` calls the already-landed, already-claimed `phase::policy::runtime_table_of` for the `runtime` table itself, reading only its own `capture` key locally | A second `runtime_table_of`/`empty_runtime_table`/`malformed_runtime_node` local to this slice | `phase::policy` already reads the same `[workspace.metadata.lid_rs.runtime]` node for its own `min_inputs` key and already carries the claims for "absent", "not a table", and "a present object" over that exact node; a second parser for the same node is the second implementation of the same reading, not a new claim. |
| Gate-step integration | Out of scope for this slice (Deferred) | Wiring `cargo lid-rs runtime` into `phase-check 7`'s floor now | The floor's own list and its 600 s watchdog budget are `phase`'s to change, a later `phase` change, not this slice's. |
| Completeness is the verdict, not the child's exit status | The command refuses only when a registered validator has no trace file at all; the collecting suite's own exit status is printed, never consulted | Treating a non-zero exit status from the collecting suite as this command's own failure | `#[validates]` calls `report` before it unwinds, so a failing validator still writes its trace file; an unrelated, pre-existing test failure elsewhere in the workspace must not stop this command from reading every trace every other, passing validator wrote. Completeness — every registered validator has a file — is the one condition this slice can and does check. |
| The registry canary's sentinel is a named exception | `CANARY_SENTINEL`, `is_canary_sentinel`, and the claim `TheCanarySentinelIsNeverCountedMissing` exclude it from `missing_validators`, naming `lid_rs::registry::canary::sentinel` literally | Leaving it unhandled, so every run refuses forever; widening the canary itself to carry a real test | The canary's whole point (`lid-rs/src/registry/canary.rs`) is a `VALIDATIONS` edge with no runnable test, proving the section survives linking; giving it one would defeat that proof. Naming a registry canary item literally by its path is already this workspace's own precedent, not a new pattern: `cargo-lid-rs/src/mutants.rs`'s own `registries_come_from_the_owning_crate_test_binary` test names `lid_rs::registry::canary::tests::canary_confirms_registry_presence` literally to prove `collect_registries` walked the owning crate's own test binary. The exception here is named and cited the same way, not a silent carve-out. |
| The join (check 25) | Cited set: the registry's own `IMPLEMENTATIONS` edges, deduplicated to one entry per `(file, item)`. Flow set: every flow-classified shape across every library member, rebased. Reached set: every known trace file's own spans, unioned. A cited item matching no flow shape is excluded, one matching several is reported ambiguous and excluded, and only a uniquely-matched one is checked | Assuming the dump and the persisted spans already agree on file-string form, or that a span's name carries a qualifying prefix | Measured first instead (Facts, above): both sides come from the same `file!()` macro-expansion site, and a span's name is the bare identifier — `conformance::rebased`'s own history is exactly a case where an unverified assumption about file-string form broke at Phase 6. |
| Document format | A slice-counts table (checks 23, 24, 25, never split by pattern — Deferred), a sorted unreached-flow-node list, and, where non-empty, a `## Not counted` section for ambiguous joins | A single flat findings list with no per-slice rollup; a per-pattern table read from each crate's own `docs/intent/trace.md` | Cheaper to write, harder for a human to act on; `shape`/`conformance` already answered the per-slice-table question. The per-pattern table is deferred outright (below), not read from a second source, once the registry dump itself was found to carry no pattern and `trace.md` was found to lag (below). |
| Defer the per-pattern check-24 split | `runtime.md` counts checks 23 and 24 per slice, with no pattern buckets at all | Reading each pattern from every crate's own committed `docs/intent/trace.md` | The registry dump carries no pattern; the only other source, `trace.md`, lags any claim newer than it and falls to a silent `Ubiquitous` default on a lookup miss — the one cross-check available could not tell a real hit from that default. Parsing `trace.md` for this was rejected outright: it is a second, informal reader of what the registry dump should carry directly. Deferred until the `CLAIM` dump line itself carries a claim's own pattern, a `graph`-slice change out of this slice's own reach. |
| Rule V and real types, not disguises | A flow decision's `Ok` type or parameter is a real type the rule admits (`PathBuf` in place of `String`); a decision that is genuinely a plain string or byte sequence and needs no rule-V workaround is written leaf instead, so rule V never applies to it at all (`findings_of`, a `for` loop, plain `&str`) | `impl AsRef<str>` in place of `&str` on a flow function | Rule V denies the *written* name, not the resolved one — `impl AsRef<str>` reads past the literal check without changing what the function actually is, which is exactly the "second implementation of the rule's own intent" the workspace's tenets warn against. A function whose real job is string handling and holds no flow decision is more honestly leaf; one that is genuinely a decision gets a genuine type. |
| Check 12 and the end-to-end validator | One fixture-backed validator, `a_members_document_reflects_its_real_collecting_runs_findings`, reaches `run_collecting_suite`, `report`, `flow_set` and the formatting leaves for check 12's own module-fallback rule, following `phase::tests::the_min_inputs_setting_is_passed_to_step_regen_and_step_lib_tests` | A dedicated `.cargo/mutants.toml` exclusion for each of these compositions, matching `conformance::dump`'s own precedent | `conformance::dump` truly cannot be reached in-process — it is a bare subprocess spawn with no fixture around it. This slice's own top-level compositions *can* be reached, cheaply, by copying one small fixture crate and running the real pipeline over it once; an exclusion here would claim something untrue about what the mechanism allows. |
| Per-process-unique scratch paths | Every filesystem-touching test in this module builds its own directory under `std::env::temp_dir().join("lid-rs-runtime-tests").join(format!("{name}-{}", std::process::id()))`, and the end-to-end validator copies its fixture under a name carrying `std::process::id()` too | Reusing `phase::fixture`'s own fixed-name `copy`/`scratch` helpers unchanged | `phase::fixture::copy`/`scratch` build under a fixed path with no built-in uniqueness (measured by direct read); two of this slice's own tests running concurrently in different processes, or alongside another worktree's own gate, would otherwise collide on the same directory — exactly the class of hazard this document's own Context section names for the collecting run itself. |
| Registry scope | `mutants::collect_registries(project)`, called once by this slice's own `report`; internally it loops over every library member, calling `dump_registry` once per crate and merging the results into one aggregate `Registry` | Believing the call is a single flat, workspace-wide dump with no per-crate structure inside it; dumping per crate directly from this slice's own code, scoped and filtered the way `conformance::dump` is | Measured by direct read of `cargo-lid-rs/src/mutants.rs`: `collect_registries` already does the per-member looping and the aggregation, so this slice's own call site is one line either way — the earlier description of "one dump, workspace-wide" was true of the call site and false of what runs underneath it, and the corrected description is what this row now states. Re-dumping per crate directly would run the whole `--lib` suite's own registry dump once per library member for no further benefit, since one aggregate covers every crate's own findings once, attributed afterward by file. |
| The end-to-end claim is narrowed to check 25 alone | `AMembersDocumentReflectsItsRealCollectingRunsFindings`'s own text asserts only check 25's counts and the unreached-flow-node line its one fixture (Validation, above) actually produces — `(0, 0, 1)` | Asserting all three checks' own counts from the same fixture; building a second, dedicated fixture that also manufactures a check-23 or check-24 finding | A check-23 or check-24 finding needs a claim with no validator at all, or one whose own `Outcome` disagrees with what it records — neither this end-to-end fixture nor a cheap one manufactures such a claim, so the claim's own text is narrowed to what its one validator actually asserts rather than a broader claim nothing here checks (PO ruling 2026-09-27 (runtime review 2) Blocking 6). |
| `run`'s own exemption | `.cargo/mutants.toml` excludes `runtime::run` from mutation, its own comment pointing back at this row (What lands by hand, above) | Giving `run` its own dedicated test that calls it directly; leaving it unexcluded and accepting whatever check 12 reports | `run` is the collecting run's own entry point, and its only decisions — `no_arguments` and `refuse_if_capturing` — are each already claimed and validated on their own; a mutant of `run` itself would recurse into a full `cargo test --lib --workspace` under this slice's own no-recursion rule, which no test may do. The precedent is `conformance::dump`/`conformance::report`'s own exemption (`.cargo/mutants.toml`, "Measuring the subprocess composition"): a bare subprocess composition holding no branch of the slice's own, reached by no in-process test. |
| Validator vacuity | The five fixture changes (Validation, above) | Leaving them to check 12 | A validator-vacuity review found a plausible wrong body each of these five validators would still pass; none of the five is a shape `cargo-mutants` produces on its own — a `set` in place of an increment, naming only the first entry of a set, testing a single field for "all zero", sorting collected findings by kind, and a read-failure arm that drops its own path while its neighbour arm is unchanged are each a specific, reviewer-proposed body, not one of `cargo-mutants`'s own return-value or arithmetic mutators. Measured in a throwaway worktree from the reference spike `79526a2`, since removed (Validation, above, gives each assertion message): every strengthened test is green on the real body and red on its own wrong body, every original test still passes under that same wrong body, and `cargo test -q -p cargo-lid-rs --lib --locked -- runtime::` over the strengthened module and the real bodies together reports `test result: ok. 54 passed; 0 failed`. |

## Deferred

1. **Gate-step integration.** Wiring `cargo lid-rs runtime` into
   `phase-check 7`'s floor, so an unreached cited flow node or a check-24
   finding can eventually fail a phase. Cause: the floor's own list and its 600
   s watchdog budget are `phase`'s to change, not this slice's. That step must
   see zero self-findings once it lands, and it does: `run` carries no
   citation of its own (Decisions, "`run`'s own exemption"), so it can never
   appear in `cited_items`, and this command's own module can raise no
   check-25 finding against itself.
2. **A warn-to-deny ramp for `runtime`.** `shape`/`conform` each ramp from `warn`
   to `deny`; this command has neither (owner decision Q15 B — no caller reads
   this command's own exit status for a verdict). Cause: without gate-step
   integration (Deferred 1), a ramp this command itself enforced would have
   nothing to enforce it against.
3. **A per-claim-pattern split of checks 23/24.** Cause: the registry dump
   carries no pattern, and `trace.md` lags any claim newer than it and cannot
   be told apart from its own silent default on a miss. Deferred until the
   `CLAIM` dump line itself carries a claim's own pattern — a `graph`-slice
   change, out of this slice's own reach.
4. **`FlowJoin::Many` exercised by live, whole-workspace data.** The mechanism
   is claimed and validated by a dedicated unit test; the real, whole-workspace
   run measured above (Facts) produced none — every crate's own
   `docs/intent/runtime.md` is silent on "Not counted". Still deferred as a
   design matter, not a measurement: nothing today makes two cited items share
   one flow shape, so the arm remains reachable only by construction, never by
   this workspace's own present data.
5. **Serialising this command's collecting run against other worktrees' own
   test runs.** Measured directly (Context, above): a concurrent
   `cargo mutants` run in one worktree failed 35 `phase::tests` in another
   worktree's own gate, both sharing this repository's fixed `$TMPDIR` fixture
   paths. `cargo-mutants` serialises overlapping runs against the *same*
   worktree with its own lock file; nothing today serialises
   `cargo lid-rs runtime`'s own collecting run against a
   `cargo test`/`cargo mutants` run in a *different* worktree of the same
   repository. Cause: a workspace-wide lock (a file under the shared repository
   root, not under any one worktree) is a change to how every test-spawning
   command in this crate works, not something this slice's own reader should
   own alone.
6. **`runtime::document_path`'s own tolerance at a phase stop.**
   `phase::policy::tolerated_document_paths` chains exactly three regenerated
   documents — `trace_document_path`, `shape_report::document_path`,
   `conformance::document_path` (measured directly against the spike's own
   source) — and `runtime::document_path` joins none of them. Consequence,
   named in full: until a later phase change adds it, running
   `cargo lid-rs runtime` inside an in-progress checkout leaves every library
   member's own changed `docs/intent/runtime.md` outside every phase's own
   staged set, and the next phase stop's `outside_policy_clean` refuses over
   it — the same refusal a stray, unstaged edit would cause, with no phase
   agent's own path policy admitting a revert. Cause: the tolerance list
   belongs to the same later `phase`-slice change Deferred 1 names for
   gate-step integration, which owns `phase::policy` and `phase::integrity`
   both; this slice's own reader neither owns nor widens that list. Until it
   lands, `cargo lid-rs runtime` is run only against a checkout equal to
   `main` (never mid-phase), and its output committed at once — exactly the
   discipline the seed commit below already follows.

## Per-phase sequence

Phase 2 derives the 54 claims above from this document (already spiked; Phase 2
checks and lands `spec.rs` as written). Between Phases 2 and 3, a hand commit
lands `cargo-lid-rs/src/runtime/mod.rs` with `#![doc = include_str!("lld.md")]`
and `pub mod spec;`, and `pub mod runtime;` in `cargo-lid-rs/src/lib.rs` — check
13 is dormant until this lands, the same precedent `validate`'s own
emission-timing amendment recorded (What lands by hand, below). Phase 3
skeletons every signature in Design with `#[implements]` and `todo!()`,
including the `Some("runtime") => runtime::run(&args[1..])` dispatch arm and
the `runtime` clause in `USAGE` in that same file, which `phase::policy`'s own
`own_table` already admits Phase 3 touching —
`registry_dump_for_tooling` reads the `SPECS`/`IMPLEMENTATIONS`/`VALIDATIONS`
distributed slices the macros populate at link time, never by calling a
skeletoned function, so nothing in this slice is on that dump path and every
signature may skeleton the same way.

**The skeleton cascade's own dead-code warnings, and why phase-check 3
tolerates them.** Measured directly against the re-measurement's own
throwaway worktree, with every leaf and std-only-flow function stubbed
(above): `cargo check -p cargo-lid-rs --all-targets --locked` reports 33
distinct dead-code/unused-import findings and exits 0 — 32 on the library
target (`unused import: crate::layout`, `unused import: crate::phase`, and 30
"never constructed"/"never used" items: `Config`, `DEFAULT_CAPTURE`,
`RUNTIME_KEY`, `CAPTURE_KEY`, `config_of`, `CollectingRun`,
`run_collecting_suite`, `MinInputsEnv`, `TraceFile`, `Span`,
`candidate_is_registered`, `CANARY_SENTINEL`, `is_canary_sentinel`,
`missing_validators_message`, `LineFinding`, `finding_claim`,
`claim_first_segment`, `absolute`, `CitedItem`, `flow_node_of`, `rebased`,
`FlowJoin`, `SliceCounts`, `counts_row_line`, `slice_counts_table`,
`document_text`, `CrateFindings`, `RuntimeCtx`, `check_23_24_counts`,
`crate_findings`), plus one more on the library-test target alone (the six
fields of `RuntimeCtx` reported "never read," since `check_23_24_counts` and
`crate_findings` — its only readers — are themselves among the 32). This
cascade is expected, not a defect: the same "Phase 3 reset leaves dead code
until Phase 7" precedent this workspace already set (`a86f3e7`) applies here
— every one of these items is wired to a real caller once Phase 4's descent
and Phase 6's leaf implementations land, and none is suppressed
(`#[allow(dead_code)]` or otherwise) to quiet it early. It does not stop
phase-check 3: `cargo-lid-rs/src/phase/mod.rs:1470` gives Phase 3 (and 4)'s
own plan as `vec![Step::Check]` alone, and `mod.rs:1645` gives `Step::Check`'s
own arguments as `["check", "--all-targets", "--locked"]` — no `-D warnings`.
Clippy's own `-D warnings` (`mod.rs:1646`,
`["clippy", "--all-targets", "--locked", "--", "-D", "warnings"]`) is a
`Step::Clippy`, which appears only in `gate()`'s own Phase-7 floor
(`mod.rs:1502-1513`), never in Phase 3 or 4's plan — so a warning, dead-code
or otherwise, cannot stop a phase-check 3 run; only Phase 7, once every leaf
is implemented and nothing is left dead, has to answer for it, and by then
none of the 33 remains.

Phase 4 descends
breadth-first: configuration, then the collecting run and trace reading, then
completeness, then the cited/flow join and attribution, then the document and
wiring. Phase 5 writes the 54 `#[validates]` tests (already spiked, except
that five of them carry the fixture changes a validator-vacuity review added
— named in Validation, above; confirmed red against `todo!()` by
construction, since each asserts a specific value). Phase 6 implements the
leaves the spike already proved out. Phase 7's own
seat ends its turn with a `READY:` line, not the commit line, once every
leaf is implemented; before resuming it, the PO runs the trace regen (above)
and adds `.cargo/mutants.toml`'s one entry excluding `runtime::run` (What
lands by hand, above), confirming it first with `cargo mutants --list` (a
private `$TMPDIR`) over the committed tree — showing no `runtime::run`
mutant — before the gate's own check-12 run ever sees one, in the same hand
commit as the regenerated `trace.md`. The PO then resumes the seat, which
runs the gate (`lld-check`, `cargo check`, clippy, rustdoc,
`cargo test --doc`, `cargo test --lib`, `cargo package`, `sync --check`,
`mutants`, `mdbook build book`) and commits.

**Which phase writes each body.** Phase 4's breadth-first descent fills in a
flow function's own body wherever it composes over another slice-local
function still below it — but eight flow functions have no such callee: their
whole body is one self-contained standard-library expression, or composes
only over functions this slice does not itself define, with nothing local
underneath for Phase 4 to descend into. `trace_candidates`,
`collecting_suite_args`, `registered_validators`, `known_trace_files`,
`reached_set`, `cited_items`, `known_candidates` (which composes only over
`candidate_is_registered`, itself the same shape one layer down), and
`zeroed_slice_counts` (which composes only over the already-landed
`layout::slices_of` and `SliceCounts::default()`, neither one this slice's
own) all stay `todo!()` through Phase 4 and Phase 5, exactly as a leaf would,
and their own claims are red at Phase 5 for that reason — not a Phase 4
omission, but Phase 4 having nothing of this slice's own left to wire them
to. `zeroed_slice_counts`'s one caller inside this slice, `check_23_24_counts`,
is itself leaf (Shape, above), so it is stubbed `todo!()` at Phase 3 the same
way every leaf is; a `todo!()` return unifies with any type, so nothing on
`check_23_24_counts`'s own call path — the only place this slice calls
`zeroed_slice_counts` — needs `zeroed_slice_counts`'s real return value to
compile, at Phase 3 or at any later phase before Phase 6.

**The red set, measured per claim — all 54, real.** A throwaway worktree,
since removed, built from the committed spike at `79526a2`, was set to
the exact Phase 3/4 state
this document prescribes: every function the Shape table lists `leaf`, plus
the seven std-only flow functions the "Which phase writes each body"
paragraph above named at the time, reverted to
`let _ = (<params>,); todo!("<name>")` — a distinct message per function, its
own name. Every other function (the flow-classified compositions the Shape
table lists `**flow**`,
other than those seven) kept its real, already-written body unchanged, per
this document's own rule that Phase 4 wires a flow function's composition
regardless of whether the leaves beneath it exist yet. That first pass
measured `test result: FAILED. 2 passed; 52 failed` and found two claims
green — a real design gap this review round closed by adding
`zeroed_slice_counts` to the std-only-flow list (now eight, "Which phase
writes each body," above) and `min_inputs_env_action`'s missing row to the
Shape table (above), both now stubbed at Phase 3 like every other leaf or
std-only-flow function.

**Re-measured with both fixes in place.** A second throwaway worktree, since
removed, built from the same committed spike at `79526a2`, applied the same
54 stubs plus these two — 56 in total.
`TMPDIR=<fresh> cargo check -p cargo-lid-rs --all-targets --locked`: exit 0
(Phase 3 step, below, names the warnings this cascade causes and confirms
they do not stop it).
`TMPDIR=<fresh> cargo test -q -p cargo-lid-rs --lib --no-fail-fast -- runtime::`,
captured (not `--nocapture`, so failures group by test name): the run's own
summary line now reads
`test result: FAILED. 0 passed; 54 failed; 0 ignored; 0 measured; 857 filtered out` —
a diff against the first pass's own 52-name failure list shows exactly two
lines added, `every_layout_slice_begins_its_crate_at_zero` and
`min_inputs_is_set_when_configured_and_removed_otherwise`, and nothing else
changed: no other claim's own red-or-neighbour status moved, confirming the
fix reddened exactly the two claims it targeted and nothing else. Every one
of the 54 claims' own validator, and every neighbour it panics through where
it isn't its own, from this second, corrected measurement:

| Claim | Validator | Implementer(s) | Status | Panics in |
|---|---|---|---|---|
| `ACitedFlowNodeInTheReachedSetIsNoFinding` | `a_cited_flow_node_in_the_reached_set_is_no_finding` | `check25_finding` | red | `check25_finding` (own) |
| `ACitedFlowNodeNotInTheReachedSetIsAFinding` | `a_cited_flow_node_not_in_the_reached_set_is_a_finding` | `check25_finding` | red | `check25_finding` (own) |
| `ACitedFlowNodeWithAFindingRaisesC25AndIsCarriedUnreached` | `a_cited_flow_node_with_a_finding_raises_c25_and_is_carried_unreached` | `count_one_flow_node` | red | `count_one_flow_node` (own) |
| `ACitedFlowNodeWithNoFindingLeavesTheCountsAndTheUnreachedListUnchanged` | `a_cited_flow_node_with_no_finding_leaves_the_counts_and_the_unreached_list_unchanged` | `count_one_flow_node` | red | `count_one_flow_node` (own) |
| `ACitedSetHasOneEntryPerFileAndItemHoweverManyClaimsItImplements` | `a_cited_set_has_one_entry_per_file_and_item_however_many_claims_it_implements` | `cited_items` | red | `cited_items` (own) |
| `AClaimIsAttributedToTheSliceOwningItsDefiningFile` | `a_claim_is_attributed_to_the_slice_owning_its_defining_file` | `claim_slice` | red | `claim_slice` (own) |
| `AClaimsOwningCrateIsItsNamesFirstSegment` | `a_claims_owning_crate_is_its_names_first_segment` | `claim_owning_crate` | red | `claim_owning_crate` (own) |
| `AFailedRuntimeWriteIsRefusedNamingThePath` | `a_failed_runtime_write_is_refused_naming_the_path` | `write_document` | red | `write_document` (own) |
| `AFileNamedForNoRegisteredValidatorIsExcludedBeforeParsing` | `a_file_named_for_no_registered_validator_is_excluded_before_parsing` | `known_candidates` | red | `known_candidates` (own) |
| `AFindingIsOwnedByTheMemberItsClaimsOwningCrateNames` | `a_finding_is_owned_by_the_member_its_claims_owning_crate_names` | `finding_owned_by` | red | `finding_owned_by` (own) |
| `AFlowNodeIsAttributedToTheSliceOwningItsFile` | `a_flow_node_is_attributed_to_the_slice_owning_its_file` | `flow_node_slice` | red | `flow_node_slice` (own) |
| `AJsonFileDirectlyInsideADirectoryIsATraceCandidate` | `a_json_file_directly_inside_a_directory_is_a_trace_candidate` | `trace_candidates` | red | `trace_candidates` (own) |
| `ALineBeginningUnreachedNamesACheck23Finding` | `a_line_beginning_unreached_names_a_check23_finding` | `line_finding` | red | `line_finding` (own) |
| `ALineBeginningWrongOutcomeNamesACheck24Finding` | `a_line_beginning_wrong_outcome_names_a_check24_finding` | `line_finding` | red | `line_finding` (own) |
| `AManyFlowJoinIsCarriedNotCountedLeavingTheCountsUnchanged` | `a_many_flow_join_is_carried_not_counted_leaving_the_counts_unchanged` | `check_25_counts` | red | `check_25_counts` (own) |
| `AMembersDocumentReflectsItsRealCollectingRunsFindings` | `a_members_document_reflects_its_real_collecting_runs_findings` | `report` | red | `report` (own) |
| `AMissingCaptureDirectoryAnswersNoTraceCandidates` | `a_missing_capture_directory_answers_no_trace_candidates` | `trace_candidates` | red | `trace_candidates` (own) |
| `AMissingTraceFileForARegisteredValidatorRefusesTheRunNamingIt` | `a_missing_trace_file_for_a_registered_validator_refuses_the_run_naming_it` | `refuse_if_incomplete` | red | `refuse_if_incomplete` (own) |
| `ANeitherPrefixedLineIsNotAFinding` | `a_neither_prefixed_line_is_not_a_finding` | `line_finding` | red | `line_finding` (own) |
| `ARegisteredValidatorIsOneNamedByAValidationsEdge` | `a_registered_validator_is_one_named_by_a_validations_edge` | `registered_validators` | red | `registered_validators` (own) |
| `ASafeCapturePathIsNonEmptyRelativeAndPlainNamed` | `a_safe_capture_path_is_non_empty_relative_and_plain_named` | `safe_capture_path` | red | `safe_capture_path` (own) |
| `AStaleOrFixtureTraceFileIsDroppedSilently` | `a_stale_or_fixture_trace_file_is_dropped_silently` | `known_trace_files` | red | `known_trace_files` (own) |
| `ATraceFileParsesItsValidatorAndFindings` | `a_trace_file_parses_its_validator_and_findings` | `trace_file_of` | red | `trace_file_of` (own) |
| `ATraceFilesSpansParseTheirFileAndName` | `a_trace_files_spans_parse_their_file_and_name` | `span_of` | red | `span_of` (own) |
| `AZeroFlowJoinLeavesTheCountsAndTheUnreachedListUnchanged` | `a_zero_flow_join_leaves_the_counts_and_the_unreached_list_unchanged` | `check_25_counts` | red | `check_25_counts` (own) |
| `AnAbsentCaptureKeyDefaultsToTargetLidTraces` | `an_absent_capture_key_defaults_to_target_lid_traces` | `capture_setting,default_capture` | red | `capture_setting` (own) |
| `AnUnreadableOrMalformedTraceFileIsRefusedNamingThePath` | `an_unreadable_or_malformed_trace_file_is_refused_naming_the_path` | `trace_file_of` | red | `trace_file_of` (own) |
| `AnyArgumentIsRejectedByName` | `any_argument_is_rejected_by_name` | `no_arguments` | red | `no_arguments` (own) |
| `EveryNamedLineOfAFindingsTextIsCarriedInOrder` | `every_named_line_of_a_findings_text_is_carried_in_order` | `findings_of` | red | `findings_of` (own) |
| `OnlyJsonFilesDirectlyInTheCaptureDirectoryAreRemoved` | `only_json_files_directly_in_the_capture_directory_are_removed` | `clear_capture_dir` | red | `clear_capture_dir` (own) |
| `PackageHyphensBecomeUnderscores` | `package_hyphens_become_underscores` | `crate_module_prefix` | red | `crate_module_prefix` (own) |
| `ProcessAlreadyCapturingIsRefusedNamingTheVariable` | `process_already_capturing_is_refused_naming_the_variable` | `refuse_if_capturing` | red | `refuse_if_capturing` (own) |
| `TheCaptureDirectoryIsResolvedAgainstTheWorkspaceRoot` | `the_capture_directory_is_resolved_against_the_workspace_root` | `capture_dir` | red | `capture_dir` (own) |
| `TheCollectingSuiteRunsCargoTestLibWorkspaceNoFailFastLocked` | `the_collecting_suite_runs_cargo_test_lib_workspace_no_fail_fast_locked` | `collecting_suite_args` | red | `collecting_suite_args` (own) |
| `TheDocumentIsDocsIntentRuntimeMdUnderTheCrateRoot` | `the_document_is_docs_intent_runtime_md_under_the_crate_root` | `document_path` | red | `document_path` (own) |
| `TheLastSegmentOfAPathIsAfterItsFinalDoubleColon` | `the_last_segment_of_a_path_is_after_its_final_double_colon` | `last_segment` | red | `last_segment` (own) |
| `TheNoSliceRowAppearsExactlyWhenTheUnattributedFoldIsNonzero` | `the_no_slice_row_appears_exactly_when_the_unattributed_fold_is_nonzero` | `no_slice_counts_row` | red | `no_slice_counts_row` (own) |
| `TheNotCountedSectionAppearsExactlyWhenAmbiguousJoinsExist` | `the_not_counted_section_appears_exactly_when_ambiguous_joins_exist` | `not_counted_section` | red | `not_counted_section` (own) |
| `TheOwningCrateNameIsTheOneMemberWhoseRootTheFileStartsWith` | `the_owning_crate_name_is_the_one_member_whose_root_the_file_starts_with` | `owning_crate_name` | red | `owning_crate_name` (own) |
| `TheReachedSetIsTheUnionOfEverySpansFileAndName` | `the_reached_set_is_the_union_of_every_spans_file_and_name` | `reached_set` | red | `reached_set` (own) |
| `TheUnreachedListIsSortedLexically` | `the_unreached_list_is_sorted_lexically` | `unreached_flow_section` | red | `unreached_flow_section` (own) |
| `WritingTheRuntimeDocumentCreatesItsDirectoryOnDemand` | `writing_the_runtime_document_creates_its_directory_on_demand` | `write_document` | red | `write_document` (own) |
| `ACaptureValueThatIsNotAStringIsRefusedNamingIt` | `a_capture_value_that_is_not_a_string_is_refused_naming_it` | `capture_spelled,malformed_capture_value` | red | `capture_setting` (neighbour) |
| `ASafeCapturePathIsCarriedAsWritten` | `a_safe_capture_path_is_carried_as_written` | `capture_path` | red | `capture_setting` (neighbour) |
| `AnEdgeMatchingExactlyOneFlowShapeIsTheFlowNodeToCheck` | `an_edge_matching_exactly_one_flow_shape_is_the_flow_node_to_check` | `flow_join_for,one_flow_join` | red | `last_segment` (neighbour) |
| `AnEdgeMatchingNoFlowShapeIsNotAFlowNode` | `an_edge_matching_no_flow_shape_is_not_a_flow_node` | `flow_join_for,zero_flow_join` | red | `last_segment` (neighbour) |
| `AnEdgeMatchingSeveralFlowShapesIsReportedAmbiguousNotChecked` | `an_edge_matching_several_flow_shapes_is_reported_ambiguous_not_checked` | `flow_join_for,many_flow_join,ambiguous_line` | red | `last_segment` (neighbour) |
| `AnUnreachedOrWrongOutcomeFindingIncrementsItsOwnCount` | `an_unreached_or_wrong_outcome_finding_increments_its_own_count` | `count_one_finding` | red | `check_23_24_counts` (neighbour) |
| `AnUnsafeCaptureValueIsRefusedNamingIt` | `an_unsafe_capture_value_is_refused_naming_it` | `capture_path,unsafe_capture_value` | red | `capture_setting` (neighbour) |
| `TheCanarySentinelIsNeverCountedMissing` | `the_canary_sentinel_is_never_counted_missing` | `missing_validators` | red | `is_canary_sentinel` (neighbour) |
| `TheFlowSetIsEveryFlowShapesRebasedFileAndFunction` | `the_flow_set_is_every_flow_shapes_rebased_file_and_function` | `flow_set` | red | `flow_node_of` (neighbour) |
| `TheMissingValidatorsAreTheRegisteredOnesNoKnownFileNames` | `the_missing_validators_are_the_registered_ones_no_known_file_names` | `missing_validators` | red | `is_canary_sentinel` (neighbour) |
| `EveryLayoutSliceBeginsItsCrateAtZero` | `every_layout_slice_begins_its_crate_at_zero` | `zeroed_slice_counts` | red | `zeroed_slice_counts` (own) |
| `MinInputsIsSetWhenConfiguredAndRemovedOtherwise` | `min_inputs_is_set_when_configured_and_removed_otherwise` | `min_inputs_env_action` | red | `min_inputs_env_action` (own) |

Totals: 54 claims — 44 red, own; 10 red, through a neighbour; 0 green.

**Two claims measured green at the first pass — both a documentation gap,
not an accepted exception, and both now closed.** Neither function was
missing a real callee; each was simply absent from the list of bodies this
document defers to the Phase 7 seat, so the first stub pass left its real,
working body in place by omission and its validator necessarily passed
against real code — exactly the state phase-check 5 exists to refuse, not a
state this document may bless as green by design:
- `EveryLayoutSliceBeginsItsCrateAtZero`: `zeroed_slice_counts` is flow and
  composes only over `layout::slices_of` (an already-landed function outside
  this slice) and `SliceCounts::default()` — nothing of this slice's own was
  left `todo!()` on its own call path, so the first pass's stub set never
  touched it. Fixed by naming it in "Which phase writes each body" (above)
  alongside the other std-only-flow functions, so it is stubbed at Phase 3
  and stays `todo!()` through Phase 5 like the rest of that list. Confirmed
  red, own, in the re-measurement above:
  `panicked at cargo-lid-rs/src/runtime/mod.rs:594:5: not yet implemented: zeroed_slice_counts`.
- `MinInputsIsSetWhenConfiguredAndRemovedOtherwise`: `min_inputs_env_action`
  was deliberately pulled out of `run_collecting_suite`'s own body (Design,
  above) specifically so this decision would be "a plain, directly validated
  leaf" — its own doc comment already says so — but it was missing from the
  Shape table entirely (the real gap this measurement first found), so the
  stub script had nothing to match and left its real body in place too.
  Fixed by measuring it directly with the shape pass rather than assuming its
  classification (Shape, above: leaf, not flow — `first_failed: Some(2)`,
  F2's "every arm a single call" half, not the arm-count half) and adding its
  row and its Phase-3 stub. Confirmed red, own, in the re-measurement above:
  `panicked at cargo-lid-rs/src/runtime/mod.rs:213:5: not yet implemented: min_inputs_env_action`.

The ten neighbour cases above split five ways, one per neighbour function,
each with its own reason its claim's own implementer cannot run first:
- `ACaptureValueThatIsNotAStringIsRefusedNamingIt`,
  `ASafeCapturePathIsCarriedAsWritten`, and
  `AnUnsafeCaptureValueIsRefusedNamingIt` are red through `capture_setting`:
  `config_of` calls `capture_setting` before anything reaches
  `capture_spelled`, `malformed_capture_value`, `capture_path`, or
  `unsafe_capture_value` (Design, above) — `capture_setting` is every one of
  their own callers' own first step, so a stubbed `capture_setting` panics
  before any of them runs, whichever the test targets.
- `AnEdgeMatchingExactlyOneFlowShapeIsTheFlowNodeToCheck`,
  `AnEdgeMatchingNoFlowShapeIsNotAFlowNode`, and
  `AnEdgeMatchingSeveralFlowShapesIsReportedAmbiguousNotChecked` are red
  through `last_segment`: `flow_join_for`'s own first statement is
  `let function = last_segment(&item.item);` (measured directly against the
  spike's own source) — before its own `match` ever reaches
  `zero_flow_join`, `one_flow_join`, or `many_flow_join`/`ambiguous_line`, so
  a stubbed `last_segment` panics on every call into `flow_join_for`
  regardless of which arm the test means to exercise.
- `AnUnreachedOrWrongOutcomeFindingIncrementsItsOwnCount` is red through
  `check_23_24_counts`: it is `count_one_finding`'s own caller inside this
  slice, and it is itself leaf (Shape, above), so its whole body — not merely
  a line inside it — is one `todo!()` at this state; a test reaching
  `count_one_finding` only by calling `check_23_24_counts` panics on that
  wrapper before `count_one_finding` ever runs. Measured directly in the
  re-measurement above:
  `panicked at .../mod.rs:696:5: not yet implemented: check_23_24_counts`,
  unaffected by `zeroed_slice_counts`'s own new stub
  (Design, above) precisely because `check_23_24_counts`'s entire body, real
  internal call to `zeroed_slice_counts` included, is replaced wholesale by
  its own `todo!()` at this state — nothing inside a stubbed function's body
  ever runs, so which further calls it once made is moot.
- `TheCanarySentinelIsNeverCountedMissing` and
  `TheMissingValidatorsAreTheRegisteredOnesNoKnownFileNames` are red through
  `is_canary_sentinel`: `missing_validators`'s own `.filter` closure calls it
  on every registered validator to decide whether to keep it (Design, above),
  so a stubbed `is_canary_sentinel` panics the first time that closure runs,
  before `missing_validators` can answer either claim's own question.
- `TheFlowSetIsEveryFlowShapesRebasedFileAndFunction` is red through
  `flow_node_of`: `flow_set`'s own `.map` calls it once per classified shape
  (Design, above), so a stubbed `flow_node_of` panics on the first shape
  `flow_set` maps over, before its own claim can be checked.

None of these five is given its own dedicated `todo!()` leaf beyond what it
already has, and giving one is not required — the ruling that settled this
allows either remedy, and adding a leaf here solely to move a red result
would be steering the classifier rather than reporting what it measures.
Check 12 already guards every one of these ten claims' own implementers'
real behaviour once Phase 6 lands, independently of which neighbour blocks
their validator today: the real, measured mutation run (Facts, above)
reports 0 survived over every one of them —
`capture_spelled`/`malformed_capture_value`
(group 0, `Traced(["...a_capture_value_that_is_not_a_string_is_refused_naming_it"])`:
2 caught, 0 unviable, 0 survived), `capture_path`/`unsafe_capture_value` (group 16,
combined with `an_unsafe_capture_value_is_refused_naming_it`: 1 caught, 0
unviable, 0 survived; group 27, that claim alone: 1 caught, 0 unviable, 0
survived), `flow_join_for` and its three arms (group 23, all three
`AnEdgeMatching…` tests together: 5 caught, 1 unviable, 0 survived; group 24,
`zero_flow_join` alone: 0 caught, 1 unviable, 0 survived — no mutant was
viable against its citation; group 25, `many_flow_join`/`ambiguous_line`
alone: 2 caught, 1 unviable, 0 survived), `count_one_finding` (group 26: 5
caught, 0 unviable, 0 survived), `missing_validators` (group 35, both canary
and missing-validator tests together: 6 caught, 0 unviable, 0 survived), and
`flow_set` (group 39: 5 caught, 0 unviable, 0 survived). Each already-cited
claim's own validator exercises its own implementer for real once that
implementer's own neighbour is real too, which is exactly what Phase 6
supplies, and check 12 is the instrument that confirms that real behaviour
once it does, not a dedicated leaf invented here to make today's report read
differently.

## What lands by hand

Between Phases 2 and 3, not part of any phase agent's own commit — following
`conformance`'s own precedent exactly, and no wider:

- `pub mod runtime;` in `cargo-lid-rs/src/lib.rs`.
- `cargo-lid-rs/src/runtime/mod.rs` carrying `#![doc = include_str!("lld.md")]`
  and `pub mod spec;` — check 13 (a claim's own module must be reachable) is
  dormant until this lands, and Phase 2 cannot otherwise be checked.

The `Some("runtime") => runtime::run(&args[1..])` dispatch arm and the
`runtime` clause in `USAGE` are **not** part of this hand commit: they move to
Phase 3, which `phase::policy`'s own `own_table` already admits touching
`cargo-lid-rs/src/lib.rs` for (the same file the dispatch match and `USAGE`
constant live in) — Phase 3 is where `run`'s own skeleton and citation land,
and the dispatch arm calling it is the same layer.

The hand commit's own `pub mod runtime;` line shifts every line below it in
`cargo-lid-rs/src/lib.rs`; `cargo-lid-rs/docs/intent/trace.md`'s freshness
test reads that file's current registry against its own committed copy, so it
goes red between this hand commit and Phase 7's regen. That is expected — the
same window `validate`'s own trace-persistence amendment left open, and
measured directly in this slice's own spike: adding or renaming a claim
citation anywhere in this crate reddens `trace_document_is_fresh` until
`cargo test --lib -- --ignored regen` is run and its output committed.

`.cargo/mutants.toml` carries one entry for this slice, added by hand
alongside the code that needs it, not by a phase agent: `run`'s own exclusion
(Decisions, "`run`'s own exemption," above) — the same file `conformance`'s
and `noun_assertion`'s own exemptions already share, following their own
precedent rather than opening a second exemption mechanism for one slice.
**Who lands it, and when:** the PO, in the hand commit made at Phase 7's own
`READY:` stop — after the seat implements every leaf and before the PO resumes
it for the gate's own check-12 run — the same commit that carries the
regenerated `docs/intent/trace.md` (`cargo test --lib -- --ignored regen`,
named above), on `conformance`'s own `empty_s1_lines` precedent ("a PO hand
commit ahead of Phase 7 … before the gate's own check-12 run"). The PO confirms
the entry first with `cargo mutants --list` (a private `$TMPDIR`) over the
committed tree, showing no `runtime::run` mutant, before resuming the seat: a
mutant of `run` recurses into a full `cargo test --lib --workspace`, so the
gate's own check 12 must never see one. The exact entry, its own comment
pointing back at that Decisions row:

```toml
    # `runtime::run`: the collecting run's own entry point, holding no branch
    # of its own (every decision it makes is delegated to `no_arguments` and
    # `refuse_if_capturing`, each claimed and validated on its own). No test
    # may call it — the no-recursion rule — so it carries no citation of its
    # own either, following `conformance::dump`/`report`'s own precedent
    # above for a subprocess composition no in-process test reaches.
    # See `cargo-lid-rs/src/runtime/lld.md` § Decisions & Alternatives,
    # "`run`'s own exemption".
    'runtime/mod\.rs.*\brun\b',
```

## Landing obligations

A documentation commit, separate from this slice's own phase commits (the same
convention `validate`'s own trace-persistence amendment followed), makes these
changes once `runtime` is gated. Every README/HLD hunk below quotes 3182c8d's
own current lines exactly, line breaks and full URLs included, as "replace
lines X–Y with"; §12's own hunk is flagged separately below, since two other
pending changes also touch it.

- **HLD row 24**, added after row 23 (the rows are in delivery order and the
  numbers are stable — `hld.md`'s own rule). The table has three columns
  (`# | Slice (user-visible operation) | Delivers`, `hld.md:178`), not two
  separate Delivered/Not-delivered cells; row 24's own three cells, matching
  that shape and README row 25's own wording:
  - `24`
  - "A cited flow node no validator's trace reaches is a finding"
  - "`cargo lid-rs runtime` — clears and re-runs the collecting suite
    (`cargo test --lib --workspace --no-fail-fast --locked` under
    `LID_RS_CAPTURE`), reads every `*.json` trace file naming a registered
    validator (refusing, naming each one, where any registered validator has
    none), joins the registry's cited functions against the shape pass's flow
    set by file and function name, and writes each library member's own
    `docs/intent/runtime.md`: a per-slice count of checks 23, 24 and 25 and
    the sorted list of unreached cited flow nodes. **Not delivered:**
    gate-step integration (`phase-check 7`'s floor does not yet run it,
    Deferred 1), a per-claim-pattern split of checks 23/24 (Deferred 3), a
    warn-to-deny ramp (Deferred 2), `FlowJoin::Many` exercised by live data
    (Deferred 4), and `runtime::document_path`'s own tolerance at a phase
    stop (Deferred 6)."
- **HLD row 20**'s own **Not delivered** clause, given here in full with
  nothing elided, replacing the current one: "**Not delivered:** `Traceable`
  recording on spans (check 24's ubiquitous rule, whose distinct recorded
  inputs wait on it), `lid_rs::spawn`, and `runtime.level` — check 25's rule,
  union and join are `cargo lid-rs runtime` (row 24)." This drops "check 25"
  and "check 25's reader of those files, which a later `cargo-lid-rs` slice
  writes" from the old clause, since row 24 now owns both.
- **`hld.md`'s own summary line** ("Slices 1–22 are delivered, each with the
  deferrals its row names; 23 is delivered as `status` alone. Slices 16–23 are
  the convergence of this workspace...") becomes: "Slices 1–22 are delivered,
  each with the deferrals its row names; 23 is delivered as `status` alone; 24
  is delivered as `cargo lid-rs runtime`, its own deferrals named in its row.
  Slices 16–24 are the convergence of this workspace..." — the rest of that
  paragraph is unchanged.
- **`hld.md` lines 216 and 220** (the dependency-ordering paragraph on why
  slice 20 — `validate` — was pulled ahead of 18): replace line 220, "`Outcome`
  impl, with check 25 then landing beside 18; the page (21) needs" with
  "`Outcome` impl. Check 25 itself did not land beside 18: deferred out of
  validate's own row 20 for the cyclic-dependency reason its Deferred item 3
  states, it landed only as `runtime` (24), once 19 through 23 already had.
  The page (21) needs" — lines 216–219 are unchanged; the paragraph's own
  "runtime (20)" there names row 20 (`validate`, "observable at runtime"), not
  this slice, and needs no correction.
- **README §4.8** (`README.md:918`), replace "| 25 | **Unreached flow node** |
  Some flow node appears in no validator's trace. The one check that needs the
  union of all traces, so only the full `--lib` run can evaluate it. |" with
  "| 25 | **Unreached flow node** | Some cited flow node appears in no
  validator's trace. The one check that needs the union of all traces, so only
  the full `--lib` run can evaluate it — `cargo lid-rs runtime` (row 24 of the
  HLD). |" — adding "cited" (owner decision Q16 A) and naming the command.
- **README §6.6** (`README.md:1182-1183`), replace "open no span. Check 25
  reads it for flow nodes nothing reached; the slice page\n([§11.2](https://bradvoth.github.io/lid-rs/spec/layout.html)) renders it." with
  "open no span. Check 25 (`cargo lid-rs runtime`) reads it for *cited* flow
  nodes nothing reached; the slice page\n([§11.2](https://bradvoth.github.io/lid-rs/spec/layout.html)) renders it."
- **README §7** (`README.md:1276`), replace "Conformance's own counts are
  committed the same way, at `docs/intent/conformance.md`; runtime has no
  committed ledger yet." with "Conformance's own counts are committed the same
  way, at `docs/intent/conformance.md`; runtime's own findings are committed
  the same way too, at each crate's own `docs/intent/runtime.md`, first seeded
  by a hand commit once the slice lands — the same precedent `shape.md` and
  `conformance.md`'s own first commits set."
- **README §11.1** (`README.md:1802`), replace the current line with two
  lines, the first unchanged; both keep the same three-space column gap
  after the filename that every other row in this listing uses (checked
  directly, `sed -n '1802p' README.md`). Current:

  ```text
      shape.md, conformance.md   generated per crate, committed; both regenerated by the Phase 7 gate (§11.2)
  ```

  Replacement:

  ```text
      shape.md, conformance.md   generated per crate, committed; both regenerated by the Phase 7 gate (§11.2)
      runtime.md                 generated per crate, committed; no gate step regenerates it yet (§11.2, Deferred 1)
  ```

  `runtime.md` joins the list of committed per-crate documents, distinguished
  from the other two by not yet being gate-regenerated.
- **README §11.2** (`README.md:1897-1904`), the passage ending "...a
  `Step::ConformCounts` ratchet reads it back the same way `Step::ShapeCounts`
  already does for\n`shape.md`. And `cargo\ntest`'s output is the requirements
  checklist..." gains one sentence before "And `cargo test`'s...": "Runtime's
  own findings are committed the same way too, one document per crate at
  `docs/intent/runtime.md`, written by `cargo lid-rs runtime` and first seeded
  by a hand commit once the slice lands; no gate step regenerates it yet."
- **README §12**: "Exists but does not yet gate, each waiting on the step
  named: checks 23–24 (printed at warn; parameter recording not built); ..."
  becomes "Exists but does not yet gate, each waiting on the step named: checks
  23–25 (printed at warn for 23 and 24; check 25 is `cargo lid-rs runtime`, not
  yet wired into `phase-check 7`'s floor; parameter recording not built); ..."
  and "Not built: `fail` and `refuse` as failure verbs (79 claims wait on
  them), check 25, `conformance.aliases` and `runtime.level` ..." loses "check
  25,", becoming "Not built: `fail` and `refuse` as failure verbs (79 claims
  wait on them), `conformance.aliases` and `runtime.level` ...". **This
  paragraph is also edited by two other pending changes** (measured directly:
  main at 3182c8d already inserted "the registry's `MARKS` holds only its
  canary mark." into the same paragraph, ahead of the clause this hunk
  targets) — re-base this hunk on §12's own current text at this change's own
  landing, rather than assuming the quotes above still match verbatim; the two
  target substrings themselves are unchanged as of 3182c8d and this hunk
  needs no adjustment yet.
- **`lid-rs/src/validate/spec.rs`**'s module doc, the sentence "Nothing claims
  `lid_rs::spawn`, the root-keyed global layer, check 25 — its rule, union and
  join all belong to a later `cargo-lid-rs` slice's reader — or the
  `cargo lid-rs validate` command — Deferred 1, 2, 3 and 9, ..." becomes:
  "Nothing claims `lid_rs::spawn`, the root-keyed global layer, or the
  `cargo lid-rs validate` command — Deferred 1, 2 and 9, each in a crate or a
  runtime no phase of this branch may reach. Check 25's rule, union and join
  are now claimed in `cargo-lid-rs/src/runtime/spec.rs` (HLD row 24); its own
  gate-step integration remains deferred (Deferred 3, narrowed) ...".
- **`lid-rs/src/validate/lld.md`**, Deferred item 3, given here in full,
  replacing the current text (which carries two internal plan-label
  citations, "2026-09-26 (K1)" and "K2", both dropped here — not a legitimate
  owner-decision citation, and superseded by this slice's own real landing):
  "3. **Narrowed by the `runtime` slice** (`cargo-lid-rs/src/runtime/lld.md`,
  HLD row 24), not closed. Cause, originally: it needs the union of every
  validator's trace and the flow/leaf classification, which is
  `lid-rs-shape`'s — a crate that depends on `lid-rs`, so the edge is
  `error: cyclic package dependency`, spiked at `trace/lld.md:323`. Narrowed
  once already by the trace-persistence amendment: the persisted files item 4
  named are what the union now reads from. Narrowed again, here: the rule,
  the union and the join are now claimed and delivered in
  `cargo-lid-rs/src/runtime/spec.rs` — HLD row 24 is check 25's own row,
  discharging 'check 25 has no owner slice at all.' `lid-rs-site` was told it
  'needs slice 20's captured traces' (`trace/lld.md:322`), which it has had
  since the trace-persistence amendment (item 4, closed) — this slice changes
  nothing about that consequence. What remains deferred: wiring
  `cargo lid-rs runtime` into the phase-7 floor, so an unreached cited flow
  node can eventually fail a gate — the floor's own list and its 600 s
  watchdog budget are `phase`'s to change, not `runtime`'s own."
- **`lid-rs/src/validate/lld.md`**, Deferred item 4, closed in full (the
  "2026-09-26 (K1)" label dropped): "4. **Persisting traces to
  `capture = \"target/lid/traces\"`.** Cause: separated from 3 because it is
  a behaviour and 3 is a check. It is the precondition for both check 25 and
  `lid-rs-site`'s worked examples, and it is a filesystem write on every test
  in the workspace — which is a decision, not a detail. **Closed**:
  `persist`, gated on `LID_RS_CAPTURE`, is what a validator's own `report`
  call does; the
  `runtime` slice (`cargo-lid-rs/src/runtime/lld.md`, HLD row 24) is what sets
  `LID_RS_CAPTURE`, on the child process it spawns, never on a plain
  `cargo test` — an uninstrumented `cargo test` still writes nothing.
  `runtime`'s own end-to-end validator exercises the whole path for real, over
  a fixture crate's own nested `cargo test`, closing what item 14 below asked
  for."
- **`lid-rs/src/validate/lld.md`**, Deferred item 14, closed in full (the
  "2026-09-26 (K1)" label dropped): "14. **`report`'s own reads of
  `LID_RS_CAPTURE`, `CARGO_PKG_NAME` and the running thread's name, and their
  wiring into `persist`, could not be validated end-to-end inside `lid-rs`.**
  Cause: all three are process-global state Phase 5's notes forbid a case
  from setting — the same reasoning burn-down 3.1 already gave for
  `LID_RS_MIN_INPUTS` (Deferred 12), extended here to the two further reads
  this amendment added. Every one of `persist`'s own claims was validated
  against hand-built plain values passed directly, never against what
  `report`'s own three inline reads actually answer under a real
  `cargo test`. **Closed by `cargo-lid-rs`'s `runtime` slice** (HLD row 24): its own
  end-to-end validator, `AMembersDocumentReflectsItsRealCollectingRunsFindings`,
  is exactly the gate run this item asked for — `LID_RS_CAPTURE` set over a
  fixture crate's own nested `cargo test`, reading back a real, persisted
  trace file at the path this amendment's own claims predicted."
- **The seed commit**, its own landing step, after Phase 7 and separate from
  the documentation commit above: a `docs:` commit, made by the PO on a
  checkout equal to `main`, running the real `cargo lid-rs runtime` once and
  committing every library member's own freshly written `docs/intent/runtime.md`
  — the same precedent `shape.md` and `conformance.md`'s own first commits
  set (owner decision Q15 B). Required before any later phase stop runs
  `cargo lid-rs runtime` again: Deferred 6 above is exactly the refusal a
  changed-but-uncommitted `runtime.md` causes at the next stop otherwise.

