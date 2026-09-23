# shape_report — `cargo lid-rs shape` runs the shape pass over the workspace

## Context and Design Philosophy

`lid-rs-shape` answers two questions about one crate's tokens — `classify`,
which reads every function's F1–F6 verdict, and `check`, which puts rules A, B
and V to that answer — and nothing in this workspace calls either
(`lid-rs-shape/src/lib.rs:235`, `:326`). README §3.7 and §4.6 both describe the
pass as gating checks 15, 16 and 18, at `shape.level`, over the whole
workspace (README.md:830-841); until something walks every crate and applies
that level, the pass is a library with no caller and the checks it names do
not run.

This slice is that caller. It is `cargo lid-rs shape` and nothing else: not
the `intent_graph!()`-emitted test form README also describes
(README.md:565-566), which would make `lid-rs` depend back on `lid-rs-shape`
through the macro's expansion and is `lid-rs-shape`'s own Deferred 7
(`lid-rs-shape/src/lld.md:403-406`) — a narrowing that slice's LLD already owns
and this one does not reopen.

**What a caller has to supply.** `classify` and `check` resolve nothing and
read no configuration of their own — `dispatch_arms`, `wrappers` and
`allow_macros` are all parameters, and `slice_mods` is "a question about a
project's layout that this pass cannot answer" (`lid-rs-shape/src/lib.rs:305-309`,
`:184-187`). `lid-rs-shape` also carries no `level`: "every claim of this
slice is written level-agnostically, as `Finding` production"
(`lid-rs-shape/src/lld.md:323`). Every one of those is this slice's to supply:
the four `[workspace.metadata.lid_rs.shape]` settings, the set of crates to
walk, the set of slice `mod.rs` files each crate holds, and the exit status a
finding costs.

**What a caller has to render.** `Finding` derives no `Serialize`, and
`lid-rs-shape` takes no serde dependency by design (`lid-rs-shape/src/lib.rs:113-174`
declares the enum with no such derive). A finding reaches a human only through
whatever this slice prints and writes — the same relationship `lld_review`
already has to `lid_rs_shape::Signature`, which it reads and renders without
that crate ever serialising anything.

**What this slice is not.** It does not lower a `cognitive-complexity-threshold`,
does not add a `gates.md` row or a `target/lid/shape.json` route through the
`catalog` slice's finding schema, does not commit anything, and does not give
one slice its own `level`. It also does not write the `shape.json` or
`shape-classify.json` files the pipeline's own catalog names for a `shape`
command (`lid-rs-pipeline/docs/intent/pipeline.md:220`) — see Deferred 8. Each
of these is Deferred, below, and each needs either the counts this slice is
the first thing to produce, or a manifest write no `shape_report` phase may
make.

## Behaviour

### `cargo lid-rs shape`

Takes no flag. Any argument at all is rejected by name, as every subcommand of
this tool rejects one — `sync`'s `mode_of` is the precedent
(`cargo-lid-rs/src/sync/mod.rs:39-44`): `[]` is the only argument list this
command accepts, and `[flag, ..]` fails naming `flag`. It loads the project
(`Project::load()`, which shells out to `cargo metadata`), computes the
workspace's `shape` configuration, walks every library member, and answers
`Ok(())` or a message naming why not.

**The subcommand itself is wired up at Phase 3, not here.** `dispatch` in
`cargo-lid-rs/src/lib.rs` gains a `Some("shape") => shape_report::run(&args[1..])`
arm, and `USAGE` gains a `shape` clause, the same way every other command's
arm exists — uncited routing under the crate-root slice's own
`spec::UnknownSubcommandsFailWithUsage`, never a claim of this slice's. See
the Decisions row "The `shape` subcommand's dispatch arm."

### Configuration: `[workspace.metadata.lid_rs.shape]`

The four keys README's example names (README.md:1214-1218), read once through
`Project::setting_node("shape")` (`cargo-lid-rs/src/project.rs:250-256`), which
answers the whole table as one JSON node and — like `configured_scope`'s
`mutation_scope` lookup (`cargo-lid-rs/src/project.rs:102-111`) — falls back
from the workspace's `[workspace.metadata.lid_rs]` to the root package's
`[package.metadata.lid_rs]` when the workspace names none: `setting_node`
tries `node_in(&self.doc, key)` first and, only when that answers `None`,
reads the same key from the package at the workspace root's manifest
(`cargo-lid-rs/src/project.rs:250-256`, `:301-305`). An absent table answers
`None` from both, which is this workspace's own state today: the root
manifest holds `mutation_scope` and no `[workspace.metadata.lid_rs.shape]`
table at all.

Each of the four keys defaults independently when the table, or the key
within it, is absent — README's own values (README.md:1214-1218):

- `level` — `"warn"` when absent.
- `allow_macros` — `["todo", "unimplemented"]` when absent, so a layer-0
  skeleton's `todo!()` bodies read as flow under F6.
- `dispatch_arms` — `3` when absent: rule A's threshold, the arm count at
  which a leaf's dispatch becomes a finding.
- `wrappers` — `["&", "&mut", "Option", "Result", "Vec", "Box", "Arc"]` when
  absent: rule V's unwrap set.

**A value of the wrong shape is a refusal, never a silent default.** Absence
alone reaches a default; a key that is present and malformed never does:

- `level` present but not a JSON string, or a string that is neither
  `"warn"` nor `"deny"`, is a refusal naming `level` and the value as
  written.
- `dispatch_arms` present but not a non-negative integer is a refusal naming
  `dispatch_arms` and the value as written.
- `allow_macros` or `wrappers` present but not an array of strings —
  including an array holding one element that is not a string — is a
  refusal naming that key and the value as written.
- The `shape` node itself present but not a table (a JSON object) at all is
  a refusal naming `shape`.

**One workspace-wide `level`, not one per slice.** README's own ramp language
— "flipping a slice to `deny` a one-line change once its count has been zero
for a while" (README.md:568-569) — describes a per-slice knob this slice does
not build: designing where that knob lives needs the per-crate counts this
slice is the first thing to produce, so it waits on this slice's own output
(Deferred, below).

### Population: every library member, one crate at a time

The crates walked are `Project::library_members()`'s answer
(`cargo-lid-rs/src/project.rs:113-123`) — every workspace member with a
library target, filtered the same way `mutants::run` already filters the set
it iterates for a registry dump (`cargo-lid-rs/src/mutants.rs:172`) and the
same set each member's own `intent_graph!()`-emitted regeneration writes a
`trace.md` for, one crate's own ignored test at a time
(`lid-rs/src/graph/mod.rs:194-215`, called with that crate's own
`env!("CARGO_MANIFEST_DIR")` — there is no single loop over members for
`trace.md`; the union of what every member's own test writes is the same set
`library_members()` names). For each member name, its crate root is
`Project::member_dir_named(name)`'s answer
(`cargo-lid-rs/src/project.rs:158-167`) — the manifest directory, the
directory a `Cargo.toml` sits in, which is exactly what `classify`,
`signatures` and `layout::slice_mod_files` all mean by `crate_root`:
`lid-rs-shape`'s own reading starts from `crate_root.join("src").join("lib.rs")`
and `.join("main.rs")` (`lid-rs-shape/src/source.rs:24-34`), and
`layout::crate_src` answers the identical join
(`cargo-lid-rs/src/layout/mod.rs:815-817`). The same `crate_root` value is
handed to all three calls below; none of them wants `src` itself.

**A name `library_members()` answered with no matching `member_dir_named`
cannot arise from one `cargo metadata` document.** Both read the same
`packages()` list of the same document, fetched once by `Project::load()`
(`cargo-lid-rs/src/project.rs:284-291`): `library_members()` keeps a package
when `is_member` holds and it has a library target
(`cargo-lid-rs/src/project.rs:116-123`), and `member_dir_named` finds a
package by `is_member` and an exact name match
(`cargo-lid-rs/src/project.rs:161-167`) — so any name the first ever answers
is a name the second is guaranteed to find in that same document. `crates_of`
still reads the pairing as a `filter_map` rather than unwrapping or
refusing: a member with no manifest directory to resolve to is simply not in
the population, and no refusal is written for a state no input constructs.

### Per-crate outcome: `classify`, `signatures`, the slice `mod.rs` files, `check`

For one crate root:

1. `lid_rs_shape::classify(crate_root, &config.allow_macros)` answers a
   `Classification` and a `Vec<Finding>` of its own — every file the pass
   could not parse (`Finding::Unparsable`) and every module declaration whose
   `#[path]` names no string literal (`Finding::Unreachable`)
   (`lid-rs-shape/src/lib.rs:118-174`, `:230-243`). Both are gaps in the
   pass's own coverage, reported rather than silently dropped
   (`lid-rs-shape/src/lib.rs:151-163`), and both are carried into this
   crate's outcome — not `Unparsable` alone. See the Decisions row "Which of
   `classify`'s own findings are counted." The `Classification` value itself
   — `check`'s input, not a finding — is not retained past step 4; see
   Deferred 8.
2. `lid_rs_shape::signatures(crate_root)` answers every function's written
   parameter and return tokens (`lid-rs-shape/src/lib.rs:267-274`).
3. `layout::slice_mod_files(project, crate_root)` answers the `mod.rs` files
   of that crate's own module slices, plus its own `src/lib.rs` when the
   crate root is itself a crate-root slice
   (`cargo-lid-rs/src/layout/mod.rs:624-631`) — rule B's `slice_mods`
   argument.
4. `lid_rs_shape::check(&classification, &signatures, &slice_mods, config.dispatch_arms, &config.wrappers)`
   answers every rule A, B and V finding over that crate
   (`lid-rs-shape/src/lib.rs:326-338`).

A crate's outcome is `classify`'s own findings from step 1 together with
`check`'s findings from step 4 — nothing from step 1's `Classification` or
step 2's signatures reaches a human directly; they are inputs to step 4 and
carried no further.

**The workspace root is resolved once, in `report`.** `Project::root()`
(`cargo-lid-rs/src/project.rs:90-92`) can fail — the same `Result<PathBuf,
String>` every other reader of it propagates — and `report` propagates that
`Err` as its own refusal before visiting any crate, rather than asking
`outcome_of` to resolve it once per crate and carry a `Result` of its own.
The resolved root is then a plain argument to `outcome_of`, alongside
`project`, `config` and the member. See the Decisions row "Where the
workspace root is resolved."

**Rewriting a finding's path is what `outcome_of` does with that root, and it
is total, not fallible.** Every `Finding`'s file (`Unparsable`'s and
`Unreachable`'s, alongside the three rule variants') is the absolute path
`lid-rs-shape` read it from, since `crate_root` is itself absolute —
`cargo metadata`'s `manifest_path` is absolute, and `Project::member_dir_named`
answers its parent verbatim. `outcome_of` rewrites each one relative to the
resolved root. **A file that does not lie under the root is a stated outcome,
not a refusal.** `lid-rs-shape` follows a `#[path]` literal exactly as the
source writes it and states no bound on where that literal points
(`lid-rs-shape/src/source.rs:126-135`'s own "undecided and is not decided
here"); a crate that names a file outside the workspace root with such a
literal is a legal crate this pass already reads without complaint. A
finding whose file cannot be made relative to the root is written with its
path exactly as `lid-rs-shape` gave it, unchanged.

### Printing: every finding, one line each, in a fixed order

Every finding of every crate is printed, one line each, before any document
is written. A finding's printed line is:

```text
<rule> `<file>` `<item>` — <saw>
```

— its rule (`A`, `B`, `V`, `unparsable`, or `unreachable`), its
workspace-relative file backtick-quoted, the function or module the finding
names backtick-quoted (`-` in place of the backtick-quoted name for
`Finding::Unparsable`, which names neither a function nor a module), and what
the pass saw. It is the same line the document writes for that finding
(below), without the leading `- `. Findings are printed crate by crate, in
`library_members()`'s order, and within a crate in the sorted order the
document uses (below) — so the terminal and the committed document never
disagree about one crate's own ordering, even though nothing here promises an
order across crates beyond the one `library_members()` happens to answer.

### Sort order: a total order, no ties

Findings sort by four keys, in this order: rule (`A`, then `B`, then `V`,
then `unparsable`, then `unreachable`); then file, compared as the
workspace-relative path's `/`-joined string rather than the platform's own
separator, so the order does not depend on which OS wrote the document; then
item, the function or module name (`Finding::Unparsable`'s absent name
sorting before any present one); then `saw`. `saw` as the fourth key is what
makes the order total: two findings already agreeing on rule, file and item
would otherwise tie, and a tie is exactly the non-determinism the sort exists
to remove.

### The document: `<crate>/docs/intent/shape.md`

Every crate in the population gets a document, written whether or not it
holds any finding, and written before `report` computes an exit status — so a
`deny` run that ends in a refusal still leaves every crate's own counts on
disk; the exit code, not the documents, is the only thing `warn` and `deny`
disagree about. The path is `docs/intent/shape.md` under the crate's own
root, beside that crate's `trace.md` at `docs/intent/trace.md`
(`lid-rs/src/trace/mod.rs:18`, `:66-68`) — a sibling document under the same
directory, not a section added to `trace.md` itself: `lid-rs` cannot depend on
`lid-rs-shape` (`lid-rs-shape/src/lld.md:314`), so nothing in `lid-rs`'s own
`trace`/`graph` modules could ever read this pass's counts, and a document
this slice writes on its own has no such cycle to avoid. The parent directory
is created on demand, as `write_trace_document` creates `trace.md`'s
(`lid-rs/src/graph/mod.rs:211-213`). A write that fails — the directory
cannot be created, or the file cannot be written — is a refusal naming the
path, exactly as `write_trace_document` answers the identical two failures
(`lid-rs/src/graph/mod.rs:211-214`).

**The document's bytes, stated literally.** This is what `document_for`
renders, for a crate named `<crate name>` with counts `<n>` per rule:

```text
# Shape findings — <crate name>

Generated by `cargo lid-rs shape`; do not edit.

| Rule | Findings |
|---|---|
| A | <n> |
| B | <n> |
| V | <n> |
| unparsable | <n> |
| unreachable | <n> |
```

`<crate name>` is the member's own name (`Crate::name`), and each `<n>` is
`Counts`' tally for that rule. When the crate holds at least one finding, one
blank line follows the table, then one line per finding in the sort order
above:

```text
- <rule> `<file>` `<item>` — <saw>
```

— the printed line's own format (above) with a leading `- `. When the crate
holds no finding at all, the table's last row (`| unreachable | <n> |`) is the
document's last content. Either way the file ends with exactly one trailing
newline and nothing after it: no second blank line, and no extra newline
beyond the one every content line already ends in.

### Exit status: `warn` never fails, `deny` fails on any finding

Both are decided only after every crate's document has been written (above).
`warn` answers `Ok(())` whatever was found, across every crate — the ramp
README describes: counts are visible without blocking anything
(README.md:566-569). `deny` answers `Ok(())` only when no crate in the
population holds any finding at all, and otherwise a message naming the total
count of findings across the whole population. There is no third level: an
unrecognised `level` string, or any other malformed configuration value, is
refused before either path is reached (Configuration, above).

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the slice lives | A module slice, `shape_report`, inside `cargo-lid-rs`; the subcommand is `shape` | The crate-root slice's `lib.rs`; a slice named `shape` | Every other command (`sync`, `init`, `mutants`, `lld-check`, `phase-check`) is its own module slice, and `lib.rs`'s `dispatch` only routes to one. `shape` reads as `lid-rs-shape`'s own crate-root slice, which already owns that name; `shape_report` names what this slice adds — the report over the pass's answer — and not the pass itself. |
| Configuration source | The four `[workspace.metadata.lid_rs.shape]` keys, read through `Project::setting_node("shape")`, each defaulted independently to README's stated value when absent | Hard-coded constants for `allow_macros`, `dispatch_arms` and `wrappers` | README states all four as configuration (README.md:1214-1218), and `lid-rs-shape` itself takes them as parameters precisely so a project can change them (`lid-rs-shape/src/lld.md:317`). A constant would silently disagree with a project's own manifest. |
| `setting_node`'s fallback | Confirmed: it falls back workspace → root package, exactly as `configured_scope`'s `mutation_scope` lookup does | Assuming no fallback and reading the workspace table only | Read directly: `Project::setting_node` tries `node_in(&self.doc, key)` and only when that is `None` reads the same key from the root package's manifest (`cargo-lid-rs/src/project.rs:250-256`) — the identical two-step `workspace_setting().or_else(root_package_setting())` `configured_scope` performs (`cargo-lid-rs/src/project.rs:102-111`), just through the raw-node door instead of the string one. A single-package project — `init`'s scaffold among them — can therefore carry `[package.metadata.lid_rs.shape]` and be read the same way a workspace's `[workspace.metadata.lid_rs.shape]` would be. |
| Malformed configuration | A refusal naming the key and the value as written — `level` non-string or unrecognised, `dispatch_arms` not a non-negative integer, `allow_macros`/`wrappers` not an array of strings (including a non-string element), the `shape` node itself not a table (naming `shape`) | Falling back to README's default on a malformed value | A typo — `level = "denny"`, `dispatch_arms = "3"`, a stray number inside `wrappers` — would otherwise silently weaken the gate to its most permissive reading, exactly where a project meant to tighten it. Absence alone is not malformed and still reaches the default, stated above: only a present, wrongly-shaped value is refused. |
| Per-slice `level` | Deferred: this slice reads one workspace-wide `level` only | Building the per-slice flip README's ramp language describes now | README's own words are the flip, not the mechanism: "flipping a slice to `deny` a one-line change once its count has been zero for a while" needs a per-crate count to design against, and this slice is the first thing that produces one. Designing the knob before the count exists would be guessing at its shape. |
| Population | `Project::library_members()`, one crate root at a time via `Project::member_dir_named` | Every workspace member, including ones with no library target; a hard-coded crate list | `library_members()` is already the set every other per-crate pass in this tool walks — the registry dump (`mutants.rs:172`) and, individually, each crate's own `trace.md` regeneration. A member with no library target has nothing `cargo test --lib` builds and nothing this pass could classify either; `lid-rs-shape` itself answers the empty classification for a crate with no `src` (`lid-rs-shape/src/lib.rs:180-182`), so admitting such a member would cost a call that always answers nothing. |
| `crate_root`'s meaning | Verified: the manifest directory, the one holding `Cargo.toml` — never `src` | Assuming `crate_root` already meant `src` and passing `member_dir_named`'s answer joined with `src` | `lid-rs-shape/src/source.rs:24-34` joins `crate_root.join("src")` itself, and `layout::crate_src` performs the identical join (`cargo-lid-rs/src/layout/mod.rs:815-817`). Passing an already-joined `src` path would have every read attempt `src/src/lib.rs` and find nothing. |
| Which of `classify`'s own findings are counted | Both `Unparsable` and `Unreachable`, as a fifth and sixth line of counts (`unparsable`, `unreachable`) beside rules A, B and V | Only `Unparsable` | `classify`'s own `Vec<Finding>` can answer either variant (`lid-rs-shape/src/source.rs:80-87` raises `Unreachable` from a `#[path]` attribute naming no literal), and `lid-rs-shape` treats a module the pass cannot follow as coverage "it must not claim" (`Finding::Unreachable`'s own doc comment, `lid-rs-shape/src/lib.rs:164-173`). Dropping `Unreachable`, or folding it into `unparsable`, would silently discard a finding `lid-rs-shape` went out of its way to report rather than skip. |
| A name `library_members()` answers with no `member_dir_named` match | Skipped by `crates_of`'s `filter_map`; no refusal | `member_dir_named(name).expect(...)`, or `crates_of -> Result<Vec<Crate>, String>` | Both accessors read the same single `cargo metadata` document (`Project::load()`'s one fetch) with the same `is_member` predicate, so a name the first answers is always found by the second — this state cannot be constructed from real input. A `Result` or an `expect` would be a branch and an error path for something no test could ever put the code into. |
| Where the workspace root is resolved | Once, in `report`, before any crate is visited; passed into `outcome_of` as a plain argument | `outcome_of -> Result<Outcome, String>`, resolving the root itself per crate; refusing a finding whose file does not lie under the root | Resolving once is one failure point instead of one per crate for a value that cannot change between crates in a single run. Refusing an out-of-root file would break a legal crate: `lid-rs-shape` follows a `#[path]` literal exactly as written and states no bound on where it points, so a crate using one legitimately would make this tool refuse to run over it — writing the file unchanged is the correct answer, not a fault. |
| Output ordering | Rule, then file (its workspace-relative `/`-joined string), then function-or-module item, then `saw` — a total order with no ties | Sorting by rule, file and item alone | `trace.md`'s own claims sort a registry's rows before rendering for the same reason: "a freshness comparison requires that one registry render one byte sequence" (`lid-rs/src/trace/mod.rs:233-234`, `:274-275`). A three-key order can still tie when two findings agree on rule, file and item; `saw` as a fourth key removes even that. |
| `shape.md`'s exact bytes | A literal header naming the crate, a fixed sentence, a two-column Markdown table of the five rule counts, then — only when a finding exists — one line per finding, and exactly one trailing newline | Leaving the byte-for-byte rendering to whichever phase implements `document_for` | Phase 4's descent and Phase 5's failing-first tests both need one fixed shape to build a fixture against, and a correction landing only in prose while a governing table or a later phase's code keeps a different answer is a known failure in this workspace. Stating the bytes here removes the freedom that gap would otherwise use. |
| Where `shape.md` sits | `docs/intent/shape.md`, a sibling of that crate's `docs/intent/trace.md` | A new section inside `trace.md` itself; a single workspace-wide document | `lid-rs` cannot depend on `lid-rs-shape` (`lid-rs-shape/src/lld.md:314`: a dependency in that direction would make `lid-rs` depend back on itself through `intent_graph!()`'s emission), so no code in `lid-rs`'s own `trace`/`graph` modules can read this pass's counts to fold them into `trace.md`. A single workspace-wide document would not let one crate's document be read, or eventually committed, independently of the rest. |
| A crate's document is always written | Whether or not that crate holds any finding, and always before `report` computes an exit status | Writing a document only when a crate has a finding; deciding the exit status first and skipping the write on a `deny` refusal | An absent document and an empty one must stay distinguishable, the same reasoning `write_trace_document` already carries — "written whether or not the rendering changed... and whether or not it is empty" (`lid-rs/src/graph/mod.rs:170-174`). Writing after the status would mean a `deny` run's refusal costs the workspace its own committed counts for the run that most needs them visible; writing first means the exit code is the only thing `warn` and `deny` ever disagree about. |
| A failed write | A refusal naming the path that could not be created or written, exactly as `write_trace_document` answers the identical two failures (`lid-rs/src/graph/mod.rs:211-214`) | Panicking; silently skipping that crate's document and continuing | A library item that unwrapped a filesystem error would panic for every caller, not only for this one; `write_trace_document`'s own reasoning is that a read-only mount, a missing permission, or a path that is not a directory are ordinary recoverable errors, never a panic. Skipping silently would leave `deny`'s exit code the only signal that anything went wrong, with no way to say which crate's document failed to land. |
| Exit status | `warn`: always `Ok(())`. `deny`: `Ok(())` only with zero findings workspace-wide, otherwise a message naming the total count | A third status; `deny` failing per crate rather than once for the run | README states exactly two levels (README.md:1215) and describes `warn` as visible-but-non-blocking (README.md:566-569); a third status has no README sentence to implement. Failing once for the whole run, naming the total, is what `run`'s own `Result<(), String>` signature can carry in one message — a `run` that partially failed for some crates and not others has no single exit code to answer with anyway. |
| `run`'s shape | `run(args) -> Result<(), String>` rejects any argument, loads the project, and delegates to a testable core that takes an already-loaded `Project` | An injected `Runner`, as `catalog::run`/`catalog::run_with` and `phase::execute`/`execute_with` split | Those two splits exist because their commands really spawn a subprocess whose output a validation cannot observe without spawning one. `classify`, `signatures` and `check` are ordinary library calls over real files; `lid-rs-shape`'s own tests already exercise them against scratch directories with no process spawned (`lid-rs-shape/src/lib.rs:437-454`), and `Project::from_json` (`cargo-lid-rs/src/project.rs:83-86`) is the identical seam every other command in this crate is already tested through — Phase 5 writes its own metadata JSON through it rather than reusing another slice's test helper. Nothing here needs a second seam a fixture cannot already reach through. |
| The `shape` subcommand's dispatch arm | Added at Phase 3, to `dispatch` in `cargo-lid-rs/src/lib.rs`, with a `shape` clause in `USAGE` — uncited routing under the existing `spec::UnknownSubcommandsFailWithUsage`, no new claim | A claim over the new arm itself | Every other command's arm is the same shape of uncited routing — `coach`'s arm was added the same way (`69e8dc9`) — and `phase::policy::own_table` already admits `src/lib.rs` at Phases 3 and 4 (`cargo-lid-rs/src/phase/policy.rs:524`, `:542`). The risk this carries: check 12 cannot see a *missing* match arm — a dropped arm still compiles and produces no mutant to flip — so the arm's presence is the Phase 7 reviewer's to confirm by reading, not the gate's to catch. |

## Open Questions & Future Decisions

### Deferred

1. Committing `docs/intent/shape.md` for every library member, and adding a
   row for it to whatever manifest tracks a workspace's generated documents —
   burn-down step 3.3c's, and a documentation commit rather than a code
   change.
2. README §3.7's own words — "`warn` counts committed in `trace.md`"
   (README.md:566-576) — no longer match what this slice builds: the counts
   land in `shape.md`, not `trace.md` (Decisions: "Where `shape.md` sits").
   Tenet 1 makes this a doc bug once this slice lands, and the correction
   rides the same burn-down 3.3c documentation commit as item 1.
3. Adding `shape` to the gate floor (`phase::plan`) and a freshness check
   comparable to check 26's for `trace.md` — burn-down step 3.3d's, which
   needs this slice's own counts to design a ramp against.
4. A per-slice `level` flip, as README's ramp language describes — burn-down
   step 3.3d's, deferred in the Decisions table above for the same reason.
5. A `gates.md` row and a `catalog` route for checks 15, 16 and 18, so a
   `shape` finding could carry a `check` number and a `fix` the way
   `catalog::Finding` already does for `check`, `lint`, `doc`, `package` and
   `sync`. Undecided today because a `shape` finding has no `fix` sentence
   written yet — `references/gates.md` names no rows for checks 15, 16 or 18,
   so every finding routed there would carry `fix: None`.
6. Lowering `cognitive-complexity-threshold` toward rule C's uniform value —
   README §3.7's fifth rule, over the same F1–F6 classification this slice
   reports on but applies to no complexity lint of its own.
7. The `intent_graph!()`-emitted test form README also describes
   (README.md:565-566) — `lid-rs-shape`'s own Deferred 7
   (`lid-rs-shape/src/lld.md:403-406`), which waits on a dev-dependency
   decision this slice does not reopen.
8. `shape.json` and `shape-classify.json`, which the pipeline's own catalog
   names as `shape`'s writes (`lid-rs-pipeline/docs/intent/pipeline.md:220`)
   and which `mutants`, `regen` and `site` are described as consuming from
   (`:239-241`); `lid-rs-shape`'s own LLD assumes the same file exists
   (`lid-rs-shape/src/lld.md:225-226`). This slice writes neither: it prints
   and writes `shape.md` alone, and discards `classify`'s `Classification`
   once `check` has consumed it (Behaviour, "Per-crate outcome," step 1).
   Verified nothing in the tree consumes either file today —
   `grep -rn "shape-classify\|shape\.json" cargo-lid-rs/src lid-rs-pipeline/src`
   finds no match in either tree; the only occurrence anywhere in the
   workspace is this document's own prose, above. The JSON outputs are
   deferred to whichever slice first builds `mutants`, `regen` or `site`'s
   own consumption of the classification, since only that slice can say what
   shape it needs the file in.

## Shape

| Item | Role |
|---|---|
| `cargo_lid_rs::shape_report` | This slice's module: the workspace's `shape` configuration, the walk over every library member, and the two documents each crate gets — one printed run, one written file. |
| `cargo_lid_rs::shape_report::Level` | `Warn` or `Deny` — the two recognised spellings of `shape.level`, and no third. |
| `cargo_lid_rs::shape_report::Config` | The four `shape` settings, each already resolved to its default: `level: Level`, `allow_macros: Vec<String>`, `dispatch_arms: usize`, `wrappers: Vec<String>`. |
| `config_of(project) -> Result<Config, String>` | Reads `[workspace.metadata.lid_rs.shape]` through `Project::setting_node("shape")`, applies README's default to each key the table or the whole table omits, and refuses naming the key and the value as written for any of the four malformed cases (Behaviour: "Configuration"). |
| `cargo_lid_rs::shape_report::Crate` | One library member: its `name: String` and its manifest directory `root: PathBuf`, the pair `crates_of` answers for each. |
| `crates_of(project) -> Vec<Crate>` | `Project::library_members()`, each paired with `Project::member_dir_named`'s answer via `filter_map`, dropping a name with no match (which cannot arise) — the population, in `library_members()`'s own order. |
| `cargo_lid_rs::shape_report::Outcome` | One crate's findings, all workspace-relative: `classify`'s own gap findings and `check`'s rule findings, together. |
| `outcome_of(project, config, member, root) -> Outcome` | Runs `classify`, `signatures`, `layout::slice_mod_files` and `check` for one crate root, and rewrites every finding's file relative to `root`, unchanged where it does not lie under it. |
| `cargo_lid_rs::shape_report::Counts` | How many of an `Outcome`'s findings fall under each of `a`, `b`, `v`, `unparsable`, `unreachable`. |
| `counts_of(outcome) -> Counts` | One tally over one `Outcome`. |
| `sorted(outcome) -> Outcome` | The same findings, ordered by rule, then the workspace-relative file's `/`-joined string, then function-or-module item, then `saw` — a total order with no ties — what both the printed lines and the document read from. |
| `line_for(finding) -> String` | One finding as one bare line — no leading `- ` — its rule, its file, its function or module where it names one (`-` for `Finding::Unparsable`), and what the pass saw. Shared by the terminal, which prints it as-is, and the document, which prefixes it with `- `. |
| `document_path(crate_root) -> PathBuf` | `crate_root` joined onto `docs/intent/shape.md`. |
| `document_for(name, counts, outcome) -> String` | The whole document for a crate named `name`: the literal header, `counts`' five-row table, then — only when `outcome` holds a finding — a blank line and `sorted(outcome)`'s lines, each prefixed `- `. Exactly one trailing newline. |
| `write_document(crate_root, text) -> Result<(), String>` | Creates `docs/intent`'s directory on demand and writes `document_for`'s text there, whether or not it changed; a directory or file that cannot be written is a refusal naming the path. |
| `exit_status(level, outcomes) -> Result<(), String>` | `Level::Warn` answers `Ok(())` always; `Level::Deny` answers `Ok(())` with zero findings across every `Outcome` and otherwise a message naming the total. |
| `report(project) -> Result<(), String>` | The testable core: resolves `Project::root()` once, propagating its `Err`; `config_of`, `crates_of`, an `Outcome` per crate; prints every finding, writes every crate's document regardless of what `exit_status` will answer, then computes `exit_status` last. Takes an already-loaded `Project`, so a fixture drives it with no subprocess spawned. |
| `run(args) -> Result<(), String>` | The entry point: rejects any argument by name, loads the project, and calls `report`. |

## References

- `lid-rs-shape/src/lib.rs` — `classify`, `signatures`, `check`, `Finding`,
  `Classification`, `Signature`: the pass this slice calls.
- `lid-rs-shape/src/source.rs` — `crate_roots`, `declared_file`: what
  `crate_root` means, and the unbounded `#[path]` literal.
- `lid-rs-shape/src/lld.md` lines 183–230, 315–335, 400–420 — the one entry
  point this slice is, the ramp's own open gap, and the population this
  document measures against.
- README.md lines 530–575, 830–841, 1208–1220 — F1–F6, rules A/B/P/V/C, the
  checks table, and the `[workspace.metadata.lid_rs.shape]` example.
- `lid-rs-pipeline/docs/intent/pipeline.md` §5.1 (lines 220, 239–241) — the
  pipeline's own `shape` command contract, and Deferred 8.
- `cargo-lid-rs/src/project.rs` — `setting_node`, `configured_scope`,
  `library_members`, `member_dir_named`, `member_manifest_dirs`, `root`,
  `from_json`.
- `cargo-lid-rs/src/layout/mod.rs` — `slice_mod_files`, `crate_src`.
- `cargo-lid-rs/src/phase/policy.rs` — `own_table`: Phases 3 and 4 may edit
  `src/lib.rs`.
- `lid-rs/src/graph/mod.rs` — `write_trace_document`, `trace_is_stale`: the
  analogous per-crate committed document.
- `lid-rs/src/trace/mod.rs` — `DOCUMENT`, `document_path`, `sections`: where
  a crate's own generated document sits relative to its root, and why its
  rows are sorted before rendering.
