# cargo-lid-rs — check 12 for any project that depends on `lid-rs`

## Context and Design Philosophy

Check 12 proves a `#[validates]` test *depends on* the code it cites: mutate
the implementation and the test must fail. Until now the orchestration lived in
this workspace's `xtask`, which is `publish = false` and reads its own
location from `CARGO_MANIFEST_DIR` — a project that depends on `lid-rs` from
crates.io could run eleven of the twelve checks and had no way to run the
last one short of copying `xtask` and maintaining the fork. `cargo-lid-rs`
is that orchestration, published: `cargo install cargo-lid-rs`, then
`cargo lid-rs mutants` in any project whose crates invoke `intent_graph!()`.

The crate is a thin `main` over a library, so its logic sits under
`cargo test --lib` and its doctests run ([§4.1](https://bradvoth.github.io/lid-rs/spec/gates.html)). It depends on `lid-rs`
as an ordinary consumer: its own claims live in `src/spec/`, its code carries
`#[implements]`, and its `intent_graph!()` instance checks the result. That
makes it the *published* downstream-consumer proof — the one that exercises
macro path resolution and linker-section behaviour from outside the
workspace, which `xtask` can only do from inside it.

This workspace runs the same binary from source, `cargo run -p cargo-lid-rs
-- mutants`, so the code under the gate is always the working tree's, never
a stale installed copy; a consumer's gate line is `cargo lid-rs mutants`.

## Subcommand shell

Cargo invokes an external subcommand as `cargo-lid-rs lid-rs <args…>` — the
subcommand name arrives as the first argument — while `cargo run -p
cargo-lid-rs --` and direct invocation deliver `<args…>` alone. The shell discards a leading `lid-rs`
and dispatches on what remains; today the only subcommand is `mutants`.

The project the tool operates on is located through `cargo metadata`, never
through the binary's own location: `workspace_root` from the metadata
document is the root, and the metadata is fetched once per run and threaded
to what needs it. Running from any directory inside the project therefore
behaves the same as running from its root.

## Mutant → test-set mapping

`cargo mutants --list --json` yields `(file, function_name)` per mutant;
edges carry `(file, item)` where `item` is `module::path::fn`. A mutant's
function is matched by `edge.file == mutant.file && edge.item` ending in
`::function_name` — file equality disambiguates same-named functions in
different modules; same-named functions in the same file share a test set,
which over-approximates safely.

A mutant need not have a function at all: the engine mutates the arithmetic
of a `const` or `static` initialiser too, and lists it with a null
`function`. Such a mutant is untraced by construction — no `#[implements]`
can cite an item that is not a function — so it takes the module fallback,
which is the right answer for an item whose module is its file.

- **Traced mutant**: implementation edges found → specs → validation edges →
  test filters (edge `item` minus the leading `crate::` segment, since
  libtest names are crate-relative). Run with `--cargo-test-arg=--lib` plus
  `--exact` filters.
- **Untraced mutant**: the tests validating specs implemented in the same
  file — the mutant list carries no module path, so file identity stands in
  for the enclosing module; when the file implements none, the full suite
  ([§6.1](https://bradvoth.github.io/lid-rs/spec/traced.html)).
- Mutants are grouped by identical test set, one `cargo mutants` run per
  group. `-F` takes a regex, so the group is selected by an anchored
  alternation of its escaped mutant names. `--baseline skip` drops the
  engine's own pre-mutation suite run: the gate already ran the full suite
  earlier ([§4.5](https://bradvoth.github.io/lid-rs/spec/gates.html) order).

## Verdicts

The engine's exit status and its `-F` selection are not trusted to describe
what a group's run proved. Each group runs into a fresh output directory
(`<output_root>/<n>` — `run`'s own default is `<target>/lid-mutants`, a
caller-supplied root otherwise (Scratch paths, below) — removed before the
run so no earlier verdict can be read as this run's), and the tool judges the
group's mutants — only those
— from the `outcomes.json` the engine writes there: `MissedMutant` and
`Timeout` are survivors, any other summary but `CaughtMutant`/`Unviable` is
an error, and a mutant the engine reports *no* verdict for is a failure,
never a pass. `CaughtMutant` and `Unviable` both let a group pass, but they
are not the same evidence — see "Reporting vacuity", below, for what a group
made only of the latter means and how it is now surfaced. Mutants the engine
included that the group did not ask for are ignored in that run; they are
judged in their own group. Every group runs before survivors are reported,
so one run names them all, each with the tests it survived.

This exists because a consumer found the engine over-including: cargo-mutants'
struct-literal field-deletion mutants are pushed without the `allows_mutant`
check that applies `-F`, so every group's run carried them and the first
group's tests — unrelated to them — "missed" them.

## Reporting vacuity

`CaughtMutant` and `Unviable` both let a group pass, but they are not the
same evidence: the former is a mutant the tests killed, proving the citation
is exercised; the latter is one the engine could not even build or run —
proof of nothing, for or against. Collapsing both into `Ok(None)`, as
`fate_of` (renamed from `survivor_of`; see Decisions) did, made a group
where every mutant was `Unviable` indistinguishable downstream from one
where every mutant was `CaughtMutant`: both produced an empty survivor list,
and `run_groups` returned `Ok(())` for either, having proved nothing about
the first. A real gate run on this repository (burn-down item 2.8) had 3
caught, 5 unviable, and 5 of its 7 groups entirely vacuous — a legitimate,
correct change whose gate passed having proved almost nothing about it —
while another run (2.19) had 21 caught, 0 missed, 1 unviable. Check 12's
purpose is non-vacuity by scoped mutation
([§4.3](https://bradvoth.github.io/lid-rs/spec/gates.html)); a group that
never challenges a citation with a buildable mutant does not satisfy that
purpose, and until now the gate said nothing about it either way.

`fate_of` returns which of the three outcomes happened (`Fate`) instead of
erasing two of them into `None`, and `group_verdicts` returns the full
`Vec<Fate>` for the group rather than filtering it down to survivors alone —
the shape a caller needs in order to tell caught from unviable at all.
`run_group` folds that `Vec<Fate>` into a `GroupOutcome` and returns it in
place of the `Vec<Survivor>` it returns today, and `run_groups_with` carries
one `GroupOutcome` per group, in group order, to `run_groups`, in place of
the flattened pool of survivors it accumulates today — a flattened survivor
list alone cannot tell `outcome_lines` or `gate_result` a caught mutant from
an unviable one, only a survivor from neither. (These three signatures are
not yet in the Shape table below: Phase 3 has not written them, and a row
naming a return that does not exist yet is indistinguishable, to Phase 1's
own check, from one that is simply wrong. They are added to Shape in the
hand commit that follows Phase 3, once the signatures they describe are
real — see Decisions, below.)

**A group is vacuous when every one of its selected mutants came back
`Unviable`** — `caught == 0` and no survivor (`GroupOutcome::is_vacuous`,
Shape below). A group with some caught and some unviable mutants is *not*
vacuous: at least one buildable mutant reached the tests and was killed,
which is exactly what the citation is supposed to prove. A group that also
carries a survivor is not called vacuous either, whatever its caught/unviable
split — it already fails the gate on its own terms, and vacuous is a
distinction among *passing* groups, not a second name for failing ones.

A group with zero mutants selected at all cannot occur: `group_by_plan` only
ever creates an entry when a mutant maps to it
(`groups.entry(plan).or_default().push(...)`), so every `GroupOutcome` this
tool produces has at least one mutant behind it. The only true zero-mutant
case is the *whole run* having no groups at all — nothing anywhere mapped to
any plan — and that is a different, top-level fact, not a degenerate group:
"0 mutants in scope," worded to match the skill's own name for this case (a
gate that prints nothing is a result to report, not silence).

**An unviable-only group is reported, and does not fail the gate.**
Unviability is a property of the mutant the engine could generate, not a
defect in the author's work; failing the gate on it would have blocked
2.8's correct change and taught authors to route around the gate — the
rejected alternative recorded in Decisions, below. The defect being fixed is
the silence, not the unviability: `run_groups` prints one line per group
(`outcome_lines`, run after every group has finished but before the
pass/fail decision, so it covers every group whether or not any survived)
stating that group's full tally — caught, unviable, and survivors, always
all three, never only the vacuous ones — and, only when the group is
vacuous, that no mutant was viable against its citation. When there are no
groups at all it prints the single line `"0 mutants in scope"` instead.
`gate_result` makes the pass/fail decision from the same `GroupOutcome`s
`outcome_lines` reports from: `Ok(())` when none carries a survivor, `Err`
naming every one otherwise — extracted out of `run_groups` so the decision
is a pure, unit-testable match, and so that printing the report could not by
itself change what the gate decides. `Survivor` gains a `Clone` derive so
`gate_result` can collect each group's survivors back out of the
`GroupOutcome`s it was handed, which now own them.

## Registry collection

Each crate's `#[validates]` edges exist only in that crate's own `--lib` test
binary ([§5.2](https://bradvoth.github.io/lid-rs/spec/registry.html) applies recursively: they are absent from this tool's binary
and from `lid-rs` as linked into anything else). `intent_graph!()` therefore
emits an inert `registry_dump_for_tooling` test that prints the registries as
tab-separated lines when `LID_DUMP=1`; the tool runs it per workspace member
and parses the output into edge records. A member without the graph checks
dumps nothing and contributes nothing. A member with no library target is
skipped before the attempt: `cargo test --lib` on a binary-only package is an
error, not an empty run, and downstream workspaces routinely contain such
packages.

## Scope

`mutation_scope` is read from `[workspace.metadata.lid_rs]`; a project that
is a single package without a `[workspace]` table configures it in
`[package.metadata.lid_rs]` instead, and the tool consults the root package
when the workspace table has no entry. Unset means `diff`. Diff scope
generates `git diff <base>` (default base `main`; CI passes
`--diff-base origin/main`; `--full` overrides the scope entirely) and passes
it via `--in-diff`. Diff interpretation is the engine's contract, not
re-implemented here.

## Scratch paths

`write_diff_file` and `run_groups` each resolved one fixed location under
`project.target_directory()?` — `lid-mutants.diff` for the diff,
`lid-mutants` for the per-group output root — on the assumption that one
checkout runs one `mutants::run` at a time. A phase's detached gate job
breaks that assumption without ever starting a second process: it calls this
crate's own code in-process, and a fresh attempt can start while a
still-running one from the same checkout has not yet finished. Two calls
sharing either fixed path do not merely race for it — `run_group` empties its
own subdirectory of the output root before every group and reads
`outcomes.json` back from it afterward, so a fresh call's cleanup can delete
a stale call's still-being-written directory, and either call can then read
the other's `outcomes.json` as its own — the exact guarantee the removal
exists to give, defeated silently: a survived mutant reads as caught, not as
a crash.

`mutants::run(args)` stays the argument-parsing door its two existing callers
already use, unchanged: it loads the project, asks `default_paths` for the
pair of historical names under the target directory, and calls `run_at` with
them. `run_at(project,
args, diff_path, output_root)` holds the whole implementation and is the door
for a caller that already has a `Project` and two distinct paths of its own —
a phase's detached gate job supplies both, keyed to the job rather than fixed
to the checkout, so two of its own attempts on one checkout never share
either. Taking `&Project` rather than loading a second one avoids paying for
`cargo metadata` again on behalf of a caller that already fetched one to
decide what those two paths, or what scope, should be.

## Shape

| Item | Role |
|---|---|
| `mutants::run(args: &[String]) -> Result<(), String>` | The argument-parsing door: loads the project, asks `default_paths` for the diff file and output root under its target directory, and calls `run_at` with them. Unchanged for its two existing callers. |
| `mutants::default_paths(target: &Path) -> (PathBuf, PathBuf)` | The pure leaf holding the two historical scratch names: returns `(target.join("lid-mutants.diff"), target.join("lid-mutants"))`, in the order `run` passes them to `run_at`. Takes the target directory rather than a `Project`, so it shells out to nothing and a plain unit test calls it directly. |
| `mutants::run_at(project: &Project, args: &[String], diff_path: &Path, output_root: &Path) -> Result<(), String>` | The whole implementation: parses scope from `args` exactly as `run` always has, writes the diff to `diff_path` for `Diff` scope, lists and groups mutants, and runs the groups under `output_root`. The door a caller already holding a `Project` and both paths calls directly. |
| `write_diff_file(scope: &Scope, project: &Project, path: &Path) -> Result<Option<PathBuf>, CargoLidRsError>` | Writes `git diff <base>` to `path` for `Diff` scope, `None` for `Full`; `path` is the caller's own, no longer a join this function performs. |
| `run_groups(project: &Project, groups: &BTreeMap<TestPlan, Vec<String>>, diff: Option<&Path>, output_root: &Path) -> Result<(), CargoLidRsError>` | Runs every group under `output_root.join(<n>)`; `output_root` is the caller's own, no longer a join this function performs. Prints `outcome_lines`'s report before deciding pass/fail through `gate_result` — every group's tally is reported, whether or not it is vacuous. |
| `mutants::run_groups_with(groups: &BTreeMap<TestPlan, Vec<String>>, run: impl FnMut(usize, &TestPlan, &[String]) -> Result<GroupOutcome, String>) -> Result<Vec<GroupOutcome>, CargoLidRsError>` | Runs every group through `run`, called once per group with its own index, `TestPlan`, and mutant names, carrying one `GroupOutcome` per group in the order they ran, so one call reports them all; only an engine failure (an `Err` from `run`) stops early, before every group has run. The callback's own error stays `String`: `run`'s two callers each pass a closure built from an unmarked fn, and only this function's own returned `Result` crosses the error bound. |
| `run_group(project: &Project, plan: &TestPlan, names: &[String], diff: Option<&Path>, output: &Path) -> Result<GroupOutcome, String>` | One engine invocation for a group into a fresh `output` directory, judged from the outcomes the engine writes there and folded into that group's own tally; the exit status itself is not consulted, since it would conflate the group's own mutants with any the engine added beside them. |
| `mutants::group_verdicts(names: &[String], verdicts: &BTreeMap<String, String>, plan: &TestPlan) -> Result<Vec<Fate>, CargoLidRsError>` | The fate of every mutant the group selected, judged from the engine's own verdicts; mutants the engine included but the group did not select are not judged here. |
| `mutants::Fate` (enum: `Caught`, `Unviable`, `Survivor(Survivor)`) | One mutant's fate from its own verdict — what `fate_of` used to collapse `Caught` and `Unviable` into a single `Ok(None)` now names, so a caller can tell the two apart. |
| `mutants::fate_of(name: &str, verdict: Option<&str>, plan: &TestPlan) -> Result<Fate, CargoLidRsError>` | Renamed from `survivor_of` (Decisions, below) — the same four-way match on the verdict string (no verdict → `Err`; `CaughtMutant`/`Unviable` → `Ok`; `MissedMutant`/`Timeout` → `Ok(Fate::Survivor(_))`; anything else → `Err`) — now returns which fate it was instead of erasing two of the three into one value. |
| `mutants::GroupOutcome { caught: usize, unviable: usize, survivors: Vec<Survivor> }` | One group's tally, folded from its `Vec<Fate>`. |
| `mutants::GroupOutcome::is_vacuous(&self) -> bool` | `caught == 0 && survivors.is_empty()` — every selected mutant came back `Unviable`; a group with any caught mutant, or any survivor, is not vacuous. |
| `mutants::outcome_lines(groups: &BTreeMap<TestPlan, Vec<String>>, outcomes: &[GroupOutcome]) -> Vec<String>` | The report text: the single line `"0 mutants in scope"` when `groups` is empty, else one line per group giving its full tally and, only when `is_vacuous`, that no mutant was viable against its citation. Pure — a unit test reads the lines without running an engine. |
| `mutants::gate_result(outcomes: &[GroupOutcome]) -> Result<(), CargoLidRsError>` | The pass/fail decision, extracted out of `run_groups` so it is unit-testable without an engine: `Ok(())` when no `GroupOutcome` carries a survivor, `Err(survivor_report(...))` naming every one otherwise. Vacuity never changes this decision, only what `outcome_lines` prints. |
| `CargoLidRsError` (enum: `Failed { message: String }`) | The crate root's message error (README §6.5): one variant, deriving `Outcome`, with `From<String>` and `From<CargoLidRsError> for String` both ways. Every marked fn above, and `dispatch`, `Project::root`, `Project::target_directory`, `Project::cargo` and `Project::git` in `project.rs`, return it in place of `String`. |
| `Foreign<'a, T: ?Sized>(&'a T)` | A crate-private, `Copy` borrowed view of a type this crate does not own, so that a cited fn's parameter of such a type can meet the `Traceable` bound; `Clone`/`Copy` and `Deref<Target = T>` are written by hand, and `Traceable` by hand with `NOUN = "Foreign"` regardless of `T`. A cited fn takes a parameter of a type this crate does not own as `Foreign<'_, T>`, or `Option<Foreign<'_, T>>`, in place of a reference. `From<&T>` wraps a reference, so a dispatching arm passes `inner.into()`. |

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Home for check 12 | A published `cargo-lid-rs` crate; `xtask` keeps only the gate self-test | Publish `xtask` whole; have `cargo lid-rs init` emit an `xtask` copy into each project; keep check 12 workspace-only | The self-test's fixtures are this repository's evidence, not a consumer's tool. An emitted copy is a fork in every project. Workspace-only leaves the spec prescribing a gate its consumers cannot run — the spec would be lying ([§4.5](https://bradvoth.github.io/lid-rs/spec/gates.html)). |
| Project location | `workspace_root` from `cargo metadata` | `CARGO_MANIFEST_DIR` (the `xtask` way); current directory; walking up for `Cargo.toml` | `CARGO_MANIFEST_DIR` is baked in at the tool's own build and points at wherever it was compiled. The metadata document is already fetched for scope and members; it is the authority cargo itself uses, and it makes the tool cwd-independent for free. |
| Invocation in this workspace | `cargo run -p cargo-lid-rs -- mutants` | A cargo alias `lid-rs = "run -p cargo-lid-rs --"` (one gate line everywhere); `cargo install --path` then `cargo lid-rs mutants`; `cargo xtask mutants` delegating to the library | The alias was tried: it shadows an installed `cargo-lid-rs`, and cargo warns that alias-over-external shadowing "will become a hard error in the future" (rust-lang/cargo#10049) — anyone developing the tool also installs it. Installing first runs whatever binary was last installed, not the working tree. Delegation through `xtask` keeps a second entry point alive for no consumer. `cargo run` exercises the shipped binary from source; only cargo's argument prefix is left to its unit test. |
| Cargo's inserted argument | Discard a leading `lid-rs`; otherwise treat the arguments as given | Require the cargo form only; separate binaries for the two shapes | `cargo run` and direct execution deliver the arguments bare; cargo's external-subcommand protocol prefixes the name. Tolerating both is one comparison, and lets the workspace's from-source gate and a consumer's installed binary run the same shell. |
| Scope configuration for single packages | Workspace metadata first, then the root package's metadata, then `diff` | Require a `[workspace]` table; package metadata only | `cargo new` does not emit a `[workspace]` table, and asking every single-crate project to add an empty one to configure a mutation scope is friction with no gate behind it. Package-only would break every existing workspace user, including this one. |
| Members without a library | Skipped at collection | Attempt and tolerate the error; require `--lib` targets | `cargo test --lib` on a binary-only package fails with an error indistinguishable from a broken build; tolerating errors would also hide a real broken build. Membership is visible in the metadata's `targets`, so the decision is made from data, not from a failed subprocess. |
| Argument parsing | `std::env` loop | `clap` | One subcommand and two flags do not justify a dependency tree (tenet 3); `init` will be judged the same way when it arrives. |
| JSON / metadata parsing | `serde_json` untyped `Value` | `toml` crate; typed serde derives | One parsing dependency; `cargo metadata` re-serves `[workspace.metadata.lid_rs]` as JSON. Untyped access keeps the surface small. |
| Registry access | Per-crate dump via the `intent_graph!()`-emitted test, parsed from tab-separated lines | Linking the traced crate into the tool; parsing source | Disproven by the first real run in `xtask`: `#[cfg(test)]` validation edges never link into another binary, so every traced plan came back empty. Line format over JSON: no serializer in `lid-rs`, no escaping surface. Parsing source violates constraint 2. |
| Empty narrowed test set | Degrades to the full suite | Running the (empty) filtered set; erroring out | Running zero tests lets every mutant survive, which is itself a vacuous pass (constraint 3). Erroring would block brownfield crates where check 11 doesn't yet gate. |
| Mutant identity | `(file, ends-with ::fn_name)` join | Qualified names from cargo-mutants (not provided); span-based matching | The JSON provides file + unqualified name; file equality plus suffix match is exact for everything but same-file same-name fns, which merge into one safe over-approximated test set. |
| Verdict source | The group's own mutants, read from the engine's `outcomes.json` for that run | The engine's exit status; trusting `-F` to bound the run | Found in a consumer (`dmdr`): cargo-mutants 27.1.0's struct-field genre bypasses `-F` (upstream `visit.rs`), so stowaways rode along in every group and the exit status reported *their* survival against the wrong tests. Judging by name from the engine's own record is exact whatever the engine included. |
| Output directory | Fresh `<output_root>/<n>` per group via `--output`, `output_root` the caller's own (`run`'s own default: `<target>/lid-mutants`) | The engine's default `mutants.out` in the project root; a fixed `<target>/lid-mutants` regardless of caller | A stale `outcomes.json` from an earlier run would be indistinguishable from this run's; per-group directories keep every group's evidence for inspection and leave the project root alone. Fixing the root regardless of caller stops working once two calls run against one checkout at once — a phase's detached gate job does exactly that — where a fresh call's own cleanup can delete a stale call's still-being-written directory before either process's outcome is read; the root is a parameter for the same reason the per-group index already is. **Claims:** shares `ScratchPathsComeFromTheCaller`, below. |
| No verdict for a selected mutant | Failure naming the mutant | Treat as caught; treat as survivor | An engine that crashed or never built the mutant has proved nothing; silently passing is the vacuous pass constraint 3 forbids, and calling it a survivor misattributes a tooling failure to the tests. |
| Failure timing | All groups run, then every survivor is reported | Stop at the first group with a survivor | One run names every real survivor; stopping early hides the rest behind the first and costs a run per discovery. |
| Baseline handling | `--baseline skip` | Default baseline run per group | The gate runs the full suite before mutation ([§4.5](https://bradvoth.github.io/lid-rs/spec/gates.html) order); re-running it per group multiplies wall-clock for no information. |
| Test scope per mutant | `--test-workspace true` | Engine default (test only the mutated package) | Found by a surviving mutant: a broken `derive` in the proc-macro crate is killed only by `lid-rs`'s tests, and the package-scoped default never runs them. Cross-crate kill paths are the norm. |
| Where the diff file and the output root come from | `run_at(project, args, diff_path, output_root)` takes both as `&Path` parameters and holds the whole implementation; `run(args)` loads the project, asks `default_paths` for the pair of historical fixed paths under its target directory, and calls `run_at` with them | `--diff-file`/`--output-root` flags on `args`, parsed the way `--diff-base` already is; an `Option<&Path>` on each path that falls back to the fixed join when absent; a two-field struct bundling both paths; reloading the project inside the new function instead of taking the caller's | A caller that already holds two `PathBuf`s and calls this code as an ordinary function has no argv to put them on; a flag would only have it print each path to a string for this file to parse back, adding a way to mistype a path that today's one flag, `--diff-base`, does not have. `Option<&Path>` gives every leaf a branch neither of today's two callers exercises both sides of: one never supplies an override, the other always does — a decision kept for a caller that does not exist yet. A struct for two fields names the pair and nothing past it, worth adding at a third scratch value, not this one. Taking `&Project` rather than reloading avoids a second `cargo metadata` shell-out for a value the caller already fetched to decide what those paths, or what scope, should be — the same avoidance `dump_registry`'s and `collect_registries`' own `&Project` parameters already buy. The compatibility promise behind the historical names is itself a decision, and a decision needs a claim naming it; a claim needs an item a test can call, and two joins inline in an argument-parsing door that shells out to `cargo metadata` and then runs the whole mutation engine is not callable by any unit test. `default_paths` gives the promise a pure leaf: a plain unit test calls it directly, and a mutant over either string literal breaks an assertion on its return value instead of surviving unchallenged. **Claims:** `ScratchPathsComeFromTheCaller`, `TheDefaultsAreTheHistoricalScratchPaths`. |
| Reporting an unviable-only group | Reported distinctly, per group (`GroupOutcome`/`outcome_lines`, Shape above), and does not fail the gate | Fail the gate on any all-`Unviable` group; keep `CaughtMutant`/`Unviable` merged as today and require a human to re-read the engine's raw `outcomes.json` by hand to notice one; report only a workspace-wide total (N caught, M unviable) with no per-group breakdown | Unviability is a property of the mutant the engine could generate, not a defect in the author's work — burn-down item 2.8 was a legitimate, correct change whose gate was 5-of-7 vacuous, and failing it would have blocked correct work and taught authors to route around the gate. But silence is also wrong: check 12 exists to prove a validating test depends on the code it cites, and a vacuous group proves nothing, so it must be visible. A workspace-wide total would hide exactly *which* citation is unproven, which is the only actionable fact a group-level report gives; failing outright would punish the author for a fact about the engine, not about their claim. |
| `survivor_of`'s name | Renamed to `fate_of`, in place, no `#[deprecated]` alias | Keep the name `survivor_of` and have it return a type wider than a survivor; add a second, parallel function alongside it for the `Caught`/`Unviable` cases | The function's own doc comment already called what it computes "one mutant's fate from its verdict" — the behaviour genuinely widens, from erasing two of three cases into `None` to naming all three, so the old name would describe less than the function now does; "correct in place" (the default for a Phase 8 change) means correcting the name to the behaviour it already had in prose, not preserving a name that undersells it. It is a private `fn` cited by no `#[implements]`/`#[validates]` outside this file's own tests — not a `spec.rs` claim — so the standing Phase 2/8 claim-rename mechanics (a `#[deprecated]` type alias standing in for the old path, the check-14 forced-rename form for a reworded validator) do not apply to it: `cargo check` catches every call site the same commit updates, which is a stronger, mechanical safety net than a claim rename gets, not a weaker one. |
| Shape rows for items the current source does not yet declare | Write them now, as the intended final shape, in this Phase 1 commit | Leave every row matching current source unchanged until Phase 3 lands, editing the LLD only afterward | `ShapeAgrees` only fires on a row whose first cell names a function the slice's own source *already declares*; a brand-new item (`Fate`, `GroupOutcome`, `GroupOutcome::is_vacuous`, `outcome_lines`, `gate_result`) or a name the source does not yet use at all (`fate_of`, a rename — `survivor_of` is what source still declares) has nothing in source to disagree with, so its row costs nothing to write now and carries the design a phase earlier than waiting would. Confirmed by running `cargo lid-rs phase-check 1 --slice cargo-lid-rs`: every one of these rows passed silently; the only failures were the three rows below, whose names already exist in source under a different return. |
| Shape rows for `group_verdicts`, `run_group` and `run_groups_with` | Withheld from this amendment's Shape table entirely at Phase 1; discharged in the hand commit that followed Phase 3's landing, once source declared the returns these rows needed to agree with (2026-09-16, after `1aa4363`) | Write them now with the intended (future) return, accepting the `ShapeAgrees` failure; write them now with today's (current) return, matching source but contradicting the prose | All three names already exist in source today, each returning something shaped like `Result<Vec<Survivor>, String>` — unlike the rows above, `ShapeAgrees` *does* have a real signature to compare these against, and a row stating the future return fails `phase-check 1` outright: found live, three failures, one at each of these rows' original lines. Writing the current return instead would pass the check but leave the table saying `Vec<Survivor>` while `## Reporting vacuity`'s prose says `Vec<Fate>` / `GroupOutcome` two paragraphs above it — a document contradicting itself is worse than one silent about a fact for two commits. Phase 2 derives claims from prose whether or not a Shape row exists for the item the claim is about, so nothing here goes unclaimable in the meantime. The constraint is Phase 1's own timing, not a fact about these three functions specifically — a future slice's Phase 1 amending an existing return will hit it again. |
| `rustdoc::private_intra_doc_links` in this crate | Not denied and not suppressed here, while `lid-rs`, `lid-rs-macros`, `lid-rs-shape`, `lid-rs-pipeline` and `xtask` deny it in their own crate root | **B:** make the claim modules `pub(crate)` and change `lid-rs-macros` to render `Implements`/`Validates` doc lines as plain code spans, never links. **C:** a ratchet at the current count. **D:** `#![allow(rustdoc::private_intra_doc_links)]` on this crate. | The count's cause is the three-role claim model (README §3.5): a claim's doc comment links its actor, usually a private `fn`, from the public `spec` module — 275 of the count, `spec.rs` doc comments (conformance 224, phase 44, `lld_review` 7) — plus 42 from public items' docs linking private helpers (`phase/policy.rs` 16, `headless_canopy_agent/*` 14, `catalog/mod.rs` 5, `lld_review/mod.rs` 3, `phase/gate_job.rs` 2, `mutants.rs` 2). Measured after the accidental `[dump]` link at `conformance/lld.md:3157` was escaped: **317**, `-p cargo-lid-rs --document-private-items`, version 0.3.59, 2026-09-25. The count moves with every new claim whose actor is private, and nothing here counts it (Alternative C fails for exactly that reason: a ratchet against a number the three-role model guarantees keeps rising is not a gate). `cargo-lid-rs` is also a library — `lid-rs-pipeline` depends on it, and it is packaged — so a public-only docs.rs build shows every one of these as a broken link; that is the cost this row accepts. **B** was measured before any macro change: flipping the claim modules to `pub(crate)` took this crate from 287 to 794 warnings (750 of them the rendered `Implements`/`Validates` lines themselves) and left 44 `#[deprecated]` aliases dead code, failing clippy — removing the links is a behaviour change in a published crate, and every consumer loses the navigation. **D** is rejected outright: this workspace never suppresses a firing lint to make code pass. Owner decision 2026-09-25 Q9 = A. |
| How a parameter of a type this crate does not own meets the `Traceable` bound, 2026-09-29 | A second, crate-private borrowed wrapper, `Foreign<'a, T: ?Sized>(&'a T)`, hand-implementing `Clone`, `Copy`, `Deref<Target = T>` and `Traceable` with `NOUN = "Foreign"` — one copy per crate that needs it, not shared with `lid-rs-shape`'s own. The two by-value parameters, `shape_report::table_of` and `policy::runtime_table_of`, take `Option<Foreign<'_, Value>>` like every other wrapped parameter and clone the table out of the borrowed node at the one arm that reads the table out, `Ok(table.clone())`; each caller passes `project.setting_node(KEY).as_ref().map(Foreign)` rather than the owned node itself | Importing `lid_rs_shape::Foreign`, which is `pub(crate)` there and would need to become a public export of a published crate for this crate's own internal convenience; a shared `lid_rs::Foreign` in the vocab slice, a public API addition to `lid-rs` and a phase change with a claim, for a helper only two workspace crates need; for the two by-value parameters, a second, owned wrapper (two types for one purpose), and keeping their two `#[lid(untraced)]` marks, a counted ramp that exists to be removed | `derive(Traceable)` refuses a type parameter (`lid-rs-macros/src/noun_assertion/mod.rs`), so the impl is hand-written, the same reason `lid-rs-shape`'s own copy is. `Traceable` is not sealed; only `Noun` is, through `Declared`. The vocab recording convention's own rule for a wrapper's `NOUN` holds here too: `const NOUN` cannot format `T::NOUN` without a dependency tenet 3 refuses, so a generic impl's `NOUN` is one literal regardless of `T`, and `"Foreign"` follows it — the parameter's own name, not the wrapper's, is what tells one recording from another. **Visibility measured, not assumed:** `runtime_table_of` and `min_inputs_setting` carry `Foreign` in their own `pub` signatures, but neither `cargo check` nor `cargo clippy -- -D warnings` objects to a private type there, so `Foreign` and its field stay `pub(crate)` — the least visibility the compiler accepts. For the two by-value parameters, borrowing and cloning the table at that one arm costs one small-table clone per config read, no more than the parse that produced the node already paid, and keeps every wrapped parameter of this crate under the one wrapper rather than a second, owned one for just these two. |

## Open Questions & Future Decisions

### Deferred
1. `cargo lid-rs init` / `new` — project scaffolding, its own slice and LLD
   beside this one.
2. `--shard` support for large diffs (the engine supports `--sharding`; not
   needed at this repository's scale).
3. Nextest as the test tool once a consumer needs it (`--test-tool` exists).
4. Cargo-mutants cannot mutate a single `match` arm — replacing a whole
   return value yields one `Unviable` mutant where a new arm would yield
   none, so a vacuous group can be structurally unavoidable even over
   fully-exercised code. This is an upstream engine limitation, not
   something this tool's grouping or reporting can fix by construction; it
   belongs in a README methodology note on how to read a vacuous group over
   such code, not in this change.

## References

- README [§4.3](https://bradvoth.github.io/lid-rs/spec/gates.html) (non-vacuity by scoped mutation), [§4.5](https://bradvoth.github.io/lid-rs/spec/gates.html) (gate order),
  [§6.1](https://bradvoth.github.io/lid-rs/spec/traced.html) (untraced fallback).
- [`cargo-mutants` documentation](https://mutants.rs) — flags relied on:
  `--list --json`, `-F`, `--in-diff`, `--cargo-test-arg`, `--baseline`,
  `--test-workspace`.
- [The Cargo Book: external subcommands and aliases](https://doc.rust-lang.org/cargo/reference/config.html#alias) —
  the argument protocol the shell tolerates and the alias precedence the
  workspace relies on.
