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
`catalog` slice's finding schema, and does not commit anything. It also does
not write the `shape.json` or `shape-classify.json` files the pipeline's own
catalog names for a `shape` command (`lid-rs-pipeline/docs/intent/pipeline.md:220`)
— see Deferred 8. Each of these is Deferred, below, and each needs either the
counts this slice is the first thing to produce, or a manifest write no
`shape_report` phase may make.

**Burn-down 3.3d-2: this slice now does give one slice its own `level`.** The
"does not... give one slice its own `level`" clause above was true of this
slice's first version (3.3b); it stopped being true the moment the counts it
produces made a per-slice knob possible to design, which is what this change
builds (Configuration: "A fifth setting: `slices`," below). Tenet 1 governs
the correction: rather than let that clause silently disagree with the
`slices` sub-table below, it is corrected in place, and the git history is
the record that it once read otherwise.

**Two slices hold no finding at all, by attribution, not by a naive path
match.** Reading every committed `*/docs/intent/shape.md` and attributing
each finding by `layout::slice_owning`'s own rule (Behaviour, "Attribution,"
below), rather than by which directory a path happens to start with:
`noun_assertion` (`lid-rs-macros/src/noun_assertion/`, which holds only an
`lld.md` today, no code) and `registry` (`lid-rs/src/registry/`) each carry
zero. `lid-rs-macros`, the crate-root slice, does **not** — the two findings
whose file is `lid-rs/src/lid_rs_macros/mod.rs` are attributed to it, because
that directory is `lid-rs-macros`'s own companion presence inside `lid-rs`
(the companion rule, Behaviour: "Attribution"), so `lid-rs-macros` already
carries a count of 2. A path match that stopped at "does this file's path
start with `lid-rs-macros/`" would have missed this, since the file's path
starts with `lid-rs/`. `noun_assertion` and `registry` are the two slices a
first `deny` flip could name today (Deferred, below, "the first flips").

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

**A fifth setting: `slices`, a sub-table from a slice's name to its own
level.** `[workspace.metadata.lid_rs.shape.slices]` maps a slice name to
`"warn"` or `"deny"`, exactly the two spellings `level` itself accepts. A
slice this table does not name takes the workspace `level` — the table
narrows or widens individual slices against that default; it never replaces
it. This is burn-down step 3.3d-2, and it builds the mechanism README's own
ramp language promises ("flipping a slice to `deny` a one-line change once
its count has been zero for a while", README.md:568-569) without itself
making any such flip (Out of scope, below) — the counts this slice already
produces are what a later flip reads.

**Malformed `slices` entries are refused exactly as the four flat keys are,
and an unknown name is checked before its value is even examined.**
`slices` present but not a JSON object (a table) at all is a refusal naming
`slices`. For each entry the table does hold, the key is checked first: a
key naming something that is no slice of the workspace at all is a refusal
naming it, before the value under it is read at all — a typo in
`[workspace.metadata.lid_rs.shape.slices]` would otherwise silently leave the
misspelled slice at the workspace's own `level`, exactly the failure mode
`level`'s own malformed-value refusal exists to catch for a flat key,
and checking the name first means a malformed value under an unknown name is
still reported as the unknown name, not as a value error naming a slice that
does not exist. Only once the name is known-good is its value read: not the
string `"warn"` or the string `"deny"` is a refusal naming that key — the
slice's name — and the value as written, the same shape of refusal `level`
itself answers, so a `slices` table reads as many small `level`s rather than
a rule of its own. **The registry a key is checked against is the union of
every crate's `layout::slices_of`, over every crate `crates_of` walks** — new
door `workspace_slice_names` (Shape, below) — and not the attribution rule
(Attribution, below): a slice's own `slices_of` entry is what makes it a
slice of the workspace at all, and a crate-root slice a companion's file can
be attributed *to* (`lid-rs-macros`, this workspace's own live example, whose
own crate-root `slices_of` already lists it) is already in that union.

**A `slices` key must be spelled exactly as `layout` spells that slice —
and `layout` does not spell every slice the same way.** A migrated module
slice — one whose `lld.md` sits beside its code — is spelled as the
directory `slices_of` and `slice_owning` read it from: its module name,
underscored, e.g. `lld_review`, `noun_assertion`. An old-form module slice,
and a crate-root slice in either form, are spelled as the slice's own name,
hyphenated where it was written that way, e.g. `lld-review`,
`lid-rs-macros` — the literal name `slices_of` reads off `docs/intent/`, or
the package name `crate_root_slice` reads off the manifest
(`layout/lld.md:548-560`). Neither door normalizes between the two, so
neither does this one: `[workspace.metadata.lid_rs.shape.slices]` must use
whichever spelling that slice currently has, and a slice's own migration —
moving its `lld.md` beside its code — changes which spelling its key needs,
a fact stated here rather than solved, since solving it would be a third
spelling `layout` itself does not offer. **Stated outright: the other
spelling is refused, as an unknown name, not accepted as an alias.** A key
written `lld-review` while `lld_review` has already migrated is not in
`workspace_slice_names`'s union (which holds the migrated slice's own
current spelling, `lld_review`, and nothing else for it) and so is refused
by the unknown-name check above, exactly as a genuine typo would be —
`workspace_slice_names` does not carry both spellings for a slice, only the
one `slices_of` currently answers.

**One key governs one slice because a slice's name is unique across the
workspace — an assumption this door relies on, not one this LLD invents.**
`layout::Form::of_slice` itself is built on the same assumption:
`crate_holding` finds the *first* workspace member whose `slice_with_module`
answers a match and stops there (`layout/mod.rs:443-449`), so two slices
sharing one name across different crates would have the second silently
shadowed by the first every place `Form::of_slice` is asked — `slice_dir`,
`own_crate`, `lld_path` and every phase agent that resolves a slice by name
among them. `workspace_slice_names`' union is a `BTreeSet`, which the same
assumption justifies: were two crates to hold a slice of the same name, the
set would merge them into one key, silently governing both with one
`slices` entry, exactly as `layout` already does for every other by-name
resolution in this workspace.

**Rejected: a `deny = [..]` list.** A workspace `level` of `deny` with one
slice held back at `warn` cannot be written as a list of the slices to deny —
a list has no way to name a slice `warn` under a workspace `deny`, only to
add `deny` slices under a workspace `warn`. The `slices` sub-table reads
either direction: `{"level":"deny","slices":{"noun_assertion":"warn"}}` holds
one slice back from a `deny` floor, and `{"slices":{"registry":"deny"}}`
raises one slice above a `warn` floor, in the same shape of table either way.

**One workspace-wide `level` is now the default a `slices` entry narrows or
widens, not the only knob.** Until this change, `level` alone governed every
finding; README's own ramp language above described a per-slice knob this
slice did not build, on the grounds that designing it needed the per-crate
counts this slice was the first thing to produce. Those counts now exist,
committed at `*/docs/intent/shape.md` by every crate this slice walks, and
`slices` is the knob those counts were waited on — see the Decisions row
"Per-slice `level`" for the reasoning this supersedes.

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

### Attribution: a finding belongs to at most one slice

`layout` now answers this directly, landed at 0.3.28:
`layout::slice_owning(project, crate_root, file) -> Option<String>` and the
newly-public `layout::slices_of(project, crate_root) -> Vec<String>`
(`layout/mod.rs:607`, `:668`; `layout/lld.md:499-686`, "The slice owning a
file, and every slice a crate holds"). This section reads both doors and
states nothing about *how* a file is resolved to a slice beyond what they
already document — `slice_owning` cites six claims (`layout/spec.rs:298-333`)
over the rule, asked in this order:

1. A file under a module slice's own directory (a nested file under
   `src/<module>/`) belongs to that slice
   (`AFileUnderAModuleSlicesDirectoryIsOwnedByThatSlice`).
2. A module slice's own flat file (the pre-colocation `src/<module>.rs`)
   belongs to that slice (`AModuleSlicesFlatFileIsOwnedByThatSlice`).
3. Otherwise, a file under a companion directory belongs to the slice it is
   the presence of, in a different crate from the one being classified
   (`AFileInACompanionDirectoryIsOwnedByTheSliceItIsThePresenceOf`).
4. Otherwise, a file under the `src` of a crate that is itself a crate-root
   slice, in either form, belongs to that slice
   (`AFileUnderACrateRootSlicesSrcIsOwnedByThatSliceInEitherForm`).
5. Otherwise — a file under the crate's `src` matching none of the
   above — no slice owns it (`AFileOwnedByNoSliceAnswersNone`).
6. A file outside the crate's `src` at all is never asked about cases 1–5;
   no slice owns it either (`AFileOutsideTheCratesSrcIsOwnedByNoSlice`).

Cases 5 and 6 both answer `None`, for two different reasons `slice_owning`'s
own claims keep separate: 5 is a real candidate the door asked about and
found no slice for, 6 is a file the door never asked about at all because it
lies outside where any slice's code could be (`layout/mod.rs:644-667`,
`:687-691`).

**Attribution runs after `outcome_of`'s rebasing, by re-joining the
workspace root — not before it, and not by widening `outcome_of` or
`Outcome`.** `slice_owning` wants `file` "absolute, joined onto `crate_root`"
— the form a finding carries *before* `relative_to` rewrites it
(`layout/mod.rs:649-650`'s own doc). Rather than compute attribution inside
`outcome_of`, alongside the rebasing, and thread a slice through a widened
`Outcome`, this LLD reconstructs the absolute path from the *already
rebased* finding by rejoining the resolved workspace root:
`root.join(finding_file)`. This is exact, not approximate, because of how
`Path::join` behaves on an absolute argument: it *replaces* the base rather
than appending to it. So for a finding under the root, `finding_file` is
`original.strip_prefix(root)` (`rebased`'s own body, unchanged), and
`root.join(finding_file)` reconstructs `original` exactly; for a finding
`AFileOutsideTheRootIsCarriedUnchanged` leaves untouched — already absolute —
`root.join(finding_file)` answers `finding_file` unchanged, again exactly,
because a `Path::join` of an absolute path onto anything discards the
anything. Both of `outcome_of`'s two existing cases invert correctly through
the same one-line reconstruction, with no case analysis of its own needed
here. **This keeps `outcome_of`'s and `Outcome`'s signatures exactly as they
are today:** attribution is a new, separate function computed *from* an
`Outcome` already built, never a field folded into one.

**The new per-finding door, wiring only — the six-claim rule above is
`slice_owning`'s claim, not a new one of this slice's:**

```text
fn slice_of(project: &Project, crate_root: &Path, root: &Path, finding: &Finding) -> Option<String>
```

`slice_of` reconstructs `finding`'s absolute file as above (reading it out
of `finding` the same way the existing, unchanged `parts_of` already does —
`parts_of(finding).file`, no new match arm on `Finding`'s five variants) and
answers `layout::slice_owning(project, crate_root, &absolute)` directly. This
slice's own claim is only that the reconstruction is correct — the ownership
rule itself is `layout`'s six claims on `slice_owning`, listed above, already
proved where they are stated, and not restated here.

**An `Unreachable` finding is attributed by the file holding the `mod`
declaration, not by the unreached file the `#[path]` names.**
`Finding::Unreachable`'s own `file` field is the file the unresolvable
`#[path]` attribute sits in — the declaring file, which is always under some
slice's own directory or the crate's `src` directly, never the (unknown, by
definition unreachable) file the attribute would have pointed to — so
`slice_of` attributes it exactly as it would any other finding in that same
declaring file, by case 1–4 above. A finding whose `#[path]` attribute *does*
resolve, naming a real file that lies outside the crate's `src` entirely
(`lid-rs-shape` follows such a literal without complaint, Behaviour:
"Per-crate outcome"), falls to case 6: that file is never asked about, so it
is credited to no slice, and appears under the document's `(no slice)` row
(below) rather than under whichever slice's directory the `mod` declaration
naming it happens to sit in.

**The answer is a slice of the *workspace*, not necessarily one this crate's
own `slices_of` lists — the two live findings are exactly this case.** A file
under `lid-rs/src/lid_rs_macros/` is classified while walking `lid-rs`, but
`slice_owning` answers `lid-rs-macros` for it — a slice of the `lid-rs-macros`
crate, not of `lid-rs` (`layout/lld.md:578-587`, "The answer is a slice of
the workspace"). The finding is still counted in *this* crate's outcome and
still appears in *this* crate's `docs/intent/shape.md` (Behaviour: "The
document," below) — only the slice it is credited to belongs elsewhere. This
is why `lid-rs-macros` itself carries a nonzero count today (Context, above),
even though nothing in `lid-rs-macros`'s own `src` has a finding of its own.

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
**As of this amendment alone** — the rule-P cascade, below, inserts `P`
between `B` and `V` in this rule list; `line_for`'s own line format (below)
is unchanged and needs no separate amendment, since it already spells
`<rule>` from `parts_of`'s own answer rather than naming a rule itself.

### Sort order: a total order, no ties

Findings sort by four keys, in this order: rule (`A`, then `B`, then `V`,
then `unparsable`, then `unreachable`); then file, compared as the
workspace-relative path's `/`-joined string rather than the platform's own
separator, so the order does not depend on which OS wrote the document; then
item, the function or module name (`Finding::Unparsable`'s absent name
sorting before any present one); then `saw`. `saw` as the fourth key is what
makes the order total: two findings already agreeing on rule, file and item
would otherwise tie, and a tie is exactly the non-determinism the sort exists
to remove. **As of this amendment alone** — the rule-P cascade, below, gives
`Finding::RuleP` its own rank between `RuleB`'s and `RuleV`'s, so the first
key's own order becomes `A`, `B`, `P`, `V`, `unparsable`, `unreachable`.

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
`Counts`' tally for that rule. **As of this amendment alone** — the rule-P
cascade, below, adds a sixth row, `| P | <n> |`, between `B`'s row and `V`'s;
the header, the generated notice, and every other row are unchanged. When the
crate holds at least one finding, one blank line follows the table, then one
line per finding in the sort order above:

```text
- <rule> `<file>` `<item>` — <saw>
```

— the printed line's own format (above) with a leading `- `. **This is the
whole of `document_for`, and `document_for`'s signature and behaviour are
exactly what they are today — unwidened:** the header, the rule-count table,
and the finding lines, nothing else, exactly as before this change, so every
one of `document_for`'s five existing claims stays true unreworded (Claims,
below). **As of the rule-P amendment alone** (below) — this is no longer
true of one of the five: `document_for`'s own rule-count table gains a sixth
row once that amendment's own Phase 7 lands, and `TheCountTableHasOneRowPer
RuleInAFixedOrder` is renamed for it. The other four claims named just below,
and this paragraph's own description of the header and the finding lines,
stay true unreworded even then.

**A second table is appended by a new function, `document_text`, which wraps
`document_for` rather than widening it:**

```text
fn document_text(name: &str, counts: &Counts, outcome: &Outcome, rows: &[SliceRow], workspace_level: Level, unattributed: usize) -> String
```

— `format!("{}\n{}", document_for(name, counts, outcome), slice_table_text(rows, workspace_level, unattributed))`.
`document_for`'s own output already ends in exactly one newline (unchanged);
the one extra `\n` this concatenation adds is the blank line the per-slice
table's own header wants, and `slice_table_text`'s own output (below) ends in
exactly one newline too, so the whole file still ends in exactly one — the
same invariant, now stated of `document_text` rather than of `document_for`,
which is what `write_document` is actually handed (Behaviour, below). **As of
this amendment alone** — the pinned-count burn-down, below, appends a
further blank line and `pinned_table_text`'s own output after this
concatenation, so `document_text`'s trailing newline is, once that
amendment lands, `pinned_table_text`'s, not `slice_table_text`'s.

**The per-slice table itself, `slice_table_text`'s bytes:**

```text
| Slice | Level | Findings |
|---|---|---|
| <slice> | <level> | <n> |
```

— one row per `SliceRow` in `rows`, already sorted by `<slice>` lexically by
the caller (`slice_table_of`, below), so that a slice's row is always at the
same place whether or not it holds any finding. `<level>` is that row's own
effective level, already resolved by `slice_table_of`; `<n>` is that row's
own count. **A final row, `| (no slice) | <workspace level> | <n> |`, is
appended only when `unattributed > 0`** — so a crate every one of whose
findings is attributed to some slice never grows a row for an empty case, and
the row that does appear always carries a nonzero count, unlike a slice's own
row, which appears whether its count is zero or not.

**`<level>` is spelled `warn` or `deny`, lowercase, as `[workspace.metadata.
lid_rs.shape]` itself is configured — never `Level`'s `Debug` output
(`Warn`/`Deny`).** `slice_table_text` owns a small, private rendering step —
a `Level` to the exact `&'static str` its own config key would have been
written as — because `#[derive(Debug)]`'s spelling is an implementation
detail of the enum's variant names, not a contract this document's bytes may
depend on; `derive`-driven text has already changed in this workspace under
a rename with no warning (Never: "Suppress compiler or linter warnings" is
the adjacent discipline, not this one, but the reasoning is the same —
nothing this document's bytes assert may ride on a derive nobody promised to
keep spelling that way). The same lowercase spelling governs the `(no slice)`
row's own `<workspace level>` too — one rendering step, not two.

**The row set is the union of two sets, not one — every slice this crate
holds, `layout::slices_of(project, crate_root)`, *plus* every other slice
some finding of this crate is attributed to.** The two live
findings are exactly the case the first set alone would miss: `lid-rs`'s own
`slices_of` never lists `lid-rs-macros`, yet `lid-rs`'s own document must
carry a `lid-rs-macros` row, at whatever count those two findings give it,
because they are findings of the crate `lid-rs`'s own outcome holds — this is
`slice_table_of`'s whole reason to take `outcome` as well as `crate_root`. A
slice can appear with count `0` from the first set and also be found with a
nonzero count from the second (a crate that both holds a slice of its own
*and* is credited with another crate's finding) — the two sets are unioned
into one row per name, not concatenated into two.

**When the crate holds no finding at all**, the rule-count table's last row
(`| unreachable | <n> |`) — still `document_for`'s own last line, unchanged —
is no longer the whole *file's* last content: `document_text` always appends
the per-slice table after it (with no `(no slice)` row, since no finding
exists to be attributed to none, but at least the header and separator row,
even for a crate whose own `slices_of` is empty — Decisions, "An empty
per-slice table"). The file's last content, as of this amendment alone, is
therefore always `slice_table_text`'s own last line — the pinned-count
burn-down, below, appends a further table after it, so once that amendment
lands the file's last content is `pinned_table_text`'s own last line
instead.

### Exit status: `shape_status` supersedes `exit_status`, which is deleted

**`exit_status` and its private `status_for` (`mod.rs:380-391`) do not
survive this change.** Leaving a claimed function off the run's own path —
correct, tested, but never called by `run` for anything — is not this
workspace's convention: every claimed item here is part of what actually
runs, not a museum piece kept because deleting it costs a phase. `report`
answers `shape_status`'s answer, below, and `exit_status`/`status_for` are
deleted at Phase 6, once nothing else calls them.

**A new function, `shape_status`, decides the run — a function of the
workspace `level`, every crate's slice rows, and the workspace-wide count of
unattributed findings, not a widened `exit_status`:**

```text
fn shape_status(workspace_level: Level, rows: &[SliceRow], unattributed_total: usize) -> Result<(), ShapeReportError>
```

`rows` is every `SliceRow` of every crate's `slice_table_of`, flattened —
the same slice can appear more than once across crates (a slice's own,
zero-count row in its own crate's table, and a nonzero row for it in another
crate's, the two-live-findings case again), and `shape_status` sums their
counts and de-duplicates their names rather than assuming one row per name.
The run fails when any row's own `level` is `Level::Deny` and its `count` is
more than zero, or when `unattributed_total` is more than zero and
`workspace_level` is `Level::Deny` — never when only `workspace_level` is
`Level::Deny` while every row with a finding reads `Level::Warn` through its
own `slices` entry, and never when only some slice's own level is `Level::Deny`
while every row naming it reads `count: 0`.

**`shape_status` carries `exit_status`'s own two claims forward, restated
over rows rather than raw findings — it does not add a third behaviour.**
"Warn everywhere never fails": given a workspace `level` of `warn`, with a
`slices` table naming no slice `deny`, `shape_status` still always answers
`Ok(())`, whatever the rows and the unattributed total carry — the same
unconditional answer `WarnNeverFails` stated of `exit_status`. "A denying
slice, or `(no slice)` under a denying workspace level, with a finding,
fails naming the count": given any row whose effective level is `deny` and
whose count is nonzero, or an unattributed finding under a `deny` workspace
level, `shape_status` refuses, naming the total count of denying findings
and each denying slice with a finding, in sorted order — the same "counts
that exist somewhere fail and are named" shape `DenyFailsNamingTheTotalOnAnyFinding`
stated of `exit_status`, now scoped to *denying* findings rather than every
finding, and naming slices rather than only a bare total. There is no third
level, for a slice's own entry in `slices` any more than for the workspace's
own `level`: an unrecognised string, or any other malformed configuration
value, is refused before `shape_status` is ever reached (Configuration,
above).

**Decided only after every crate's document has been written**, exactly as
before this change: `report` still writes every `document_text` before
computing the run's final status (Decisions: "A crate's document is always
written," unchanged).

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the slice lives | A module slice, `shape_report`, inside `cargo-lid-rs`; the subcommand is `shape` | The crate-root slice's `lib.rs`; a slice named `shape` | Every other command (`sync`, `init`, `mutants`, `lld-check`, `phase-check`) is its own module slice, and `lib.rs`'s `dispatch` only routes to one. `shape` reads as `lid-rs-shape`'s own crate-root slice, which already owns that name; `shape_report` names what this slice adds — the report over the pass's answer — and not the pass itself. |
| Configuration source | The four `[workspace.metadata.lid_rs.shape]` keys, read through `Project::setting_node("shape")`, each defaulted independently to README's stated value when absent | Hard-coded constants for `allow_macros`, `dispatch_arms` and `wrappers` | README states all four as configuration (README.md:1214-1218), and `lid-rs-shape` itself takes them as parameters precisely so a project can change them (`lid-rs-shape/src/lld.md:317`). A constant would silently disagree with a project's own manifest. |
| `setting_node`'s fallback | Confirmed: it falls back workspace → root package, exactly as `configured_scope`'s `mutation_scope` lookup does | Assuming no fallback and reading the workspace table only | Read directly: `Project::setting_node` tries `node_in(&self.doc, key)` and only when that is `None` reads the same key from the root package's manifest (`cargo-lid-rs/src/project.rs:250-256`) — the identical two-step `workspace_setting().or_else(root_package_setting())` `configured_scope` performs (`cargo-lid-rs/src/project.rs:102-111`), just through the raw-node door instead of the string one. A single-package project — `init`'s scaffold among them — can therefore carry `[package.metadata.lid_rs.shape]` and be read the same way a workspace's `[workspace.metadata.lid_rs.shape]` would be. |
| Malformed configuration | A refusal naming the key and the value as written — `level` non-string or unrecognised, `dispatch_arms` not a non-negative integer, `allow_macros`/`wrappers` not an array of strings (including a non-string element), the `shape` node itself not a table (naming `shape`) | Falling back to README's default on a malformed value | A typo — `level = "denny"`, `dispatch_arms = "3"`, a stray number inside `wrappers` — would otherwise silently weaken the gate to its most permissive reading, exactly where a project meant to tighten it. Absence alone is not malformed and still reaches the default, stated above: only a present, wrongly-shaped value is refused. |
| Per-slice `level` | **Superseded by burn-down 3.3d-2 (below and in Configuration, above).** Originally deferred: this slice read one workspace-wide `level` only | Building the per-slice flip README's ramp language describes now | Recorded here for history: README's own words are the flip, not the mechanism, and this slice needed the per-crate counts it is the first thing to produce before designing against them. Those counts now exist, committed at `*/docs/intent/shape.md`, and 3.3d-2 is the knob designed against them — see the `slices` sub-table (Configuration, above) and the new Decisions rows below. |
| Configuration: the `slices` sub-table | `[workspace.metadata.lid_rs.shape.slices]`, a slice name to `"warn"`/`"deny"`, absent entries taking the workspace `level`; malformed exactly as the four flat keys (naming the key and the value as written), and a name naming no slice of the workspace also refused, naming it | A `deny = [..]` list of slices to deny | A list cannot express a slice held at `warn` under a workspace `deny` — only the reverse. Refusing an unknown slice name, rather than silently carrying it, matches `level`'s own malformed-value reasoning: a typo would otherwise leave the misspelled slice at the workspace default with nothing to say so. |
| The unknown-slice-name check's registry | The union of `layout::slices_of(project, crate.root)` over every `crates_of(project)` — new door `workspace_slice_names` | Checking a `slices` key against `slice_owning`'s attributions instead; against `slice_dir`/`own_crate`'s success (calling one per key) | `slices_of` is the enumeration of names a slice actually *is*; `slice_owning` answers one file's slice, not "is this name valid" — it has no enumeration to check a bare name against. `slice_dir`/`own_crate` would work per key but cost one call per key rather than one enumeration reused for every key, and would answer a refusal shaped for a missing crate, not for "no slice of this name" — a message this door would have to rebuild. |
| The spelling a `slices` key must use | Whichever spelling `layout` currently answers for that slice — underscored module spelling once migrated, hyphenated name otherwise — stated, not normalized | Normalizing every key to one canonical spelling before comparing; accepting either spelling as an alias for the same slice | `layout` itself refuses to normalize between the two (`layout/lld.md:548-560`), because doing so would have to guess which spelling a caller meant; normalizing here would be exactly the second implementation of that judgment call README constraint 2 forbids. The cost, stated rather than hidden: a slice's own migration can change which spelling its `slices` key needs, and the other spelling is refused as unknown, not accepted, once that happens. |
| One `slices` key governs one slice — slice names are unique across the workspace | Assumed, and verified rather than newly relied on: `layout::Form::of_slice`'s own `crate_holding` already stops at the first workspace member matching a name (`layout/mod.rs:443-449`), so `layout` itself is built on the same uniqueness | Allowing `slices` to carry a name shared by two crates' slices, governing both | Were two slices ever to share a name, `Form::of_slice` would already silently resolve every by-name lookup — `slice_dir`, `own_crate`, `lld_path`, every phase agent — to whichever crate its search order finds first; `workspace_slice_names`'s `BTreeSet` inherits the same collapse rather than inventing a new one. This LLD does not need to prevent the collision; `layout` already assumes it does not happen. |
| Attribution: a finding's slice, and where the rule lives | Answered by `layout::slice_owning` (landed 0.3.28), wrapped by this slice's own `slice_of` for the absolute-path reconstruction alone — never a second implementation of `Form`'s rules inside `shape_report` | Matching a finding's file against `src/<slice>` path prefixes computed here | `layout` is the one place a directory's or a file's shape is resolved (README constraint 2), and a second implementation here could disagree with `Form`'s over a companion directory or a crate-root slice's own files, exactly the two cases this change's own measurement found (Context, above; re-verified against 0.3.28, below). |
| The attribution point: after rebasing, by rejoining the root | `slice_of` reconstructs the absolute path from an already-rebased `Outcome` finding via `root.join(finding_file)`, and calls `layout::slice_owning` with it | Attributing before rebasing, inside `outcome_of`, and threading a slice through a widened `Outcome` | `Path::join`'s own semantics on an absolute argument (replace, not append) make the reconstruction exact for both of `outcome_of`'s existing cases — under the root and outside it alike — with no new branch. This keeps `outcome_of` and `Outcome` at their current signatures, entirely unwidened, which the before-rebasing alternative could not. |
| `exit_status`/`status_for` are deleted, not kept as an unused-but-correct pair | `shape_status` supersedes `exit_status` entirely; `report` never calls `exit_status`, and it and `status_for` (`mod.rs:380-391`) are deleted at Phase 6, once nothing cites them | Keeping `exit_status` as a correct, independently testable function `report` simply stops calling; widening it to take `Config` and per-finding attribution directly | A claimed function this workspace's own `run` never reaches is not this codebase's convention — every claim here describes a decision live code makes, not a decision a retired path used to make. Widening `exit_status` itself, rather than adding `shape_status`, would also make its per-finding, blind-to-slice claims false outright, which is worse than deleting it. |
| Retiring `exit_status`'s two claims: the route | A second Phase 2, run after Phase 3, deletes `WarnNeverFails` and `DenyFailsNamingTheTotalOnAnyFinding` from `spec.rs` outright (no `#[deprecated]` alias); their validators are deleted at Phase 5 | Deleting the claim structs at the first Phase 2, before Phase 3; keeping them as a `#[deprecated]` alias | The first Phase 2 cannot delete a claim struct that `exit_status`/`status_for`'s own `#[implements]` still cites — the crate would stop compiling before Phase 3 ever touches those functions. Phase 3 removes the citing code; only once nothing cites a retired claim can a claims-only Phase 2 pass delete it. No alias, because nothing needs `WarnNeverFails`/`DenyFailsNamingTheTotalOnAnyFinding` to keep resolving under an old name — the two facts they stated survive as `shape_status`'s own new claims, not as a renamed pointer to code that no longer exists. |
| `document_for` is kept, not widened — a new function, `document_text`, wraps it | `document_for(name, counts, outcome)` stays exactly as it is today, its five claims untouched; a new `document_text` concatenates its output with the new `slice_table_text`'s | Widening `document_for` to take the per-slice rows directly | `write_document` already takes rendered text and does not care which function rendered it, so nothing about `write_document`'s own contract needs to change either — unlike `exit_status`, `document_for` keeps being called, just not as the last step before a write. |
| Population | `Project::library_members()`, one crate root at a time via `Project::member_dir_named` | Every workspace member, including ones with no library target; a hard-coded crate list | `library_members()` is already the set every other per-crate pass in this tool walks — the registry dump (`mutants.rs:172`) and, individually, each crate's own `trace.md` regeneration. A member with no library target has nothing `cargo test --lib` builds and nothing this pass could classify either; `lid-rs-shape` itself answers the empty classification for a crate with no `src` (`lid-rs-shape/src/lib.rs:180-182`), so admitting such a member would cost a call that always answers nothing. |
| `crate_root`'s meaning | Verified: the manifest directory, the one holding `Cargo.toml` — never `src` | Assuming `crate_root` already meant `src` and passing `member_dir_named`'s answer joined with `src` | `lid-rs-shape/src/source.rs:24-34` joins `crate_root.join("src")` itself, and `layout::crate_src` performs the identical join (`cargo-lid-rs/src/layout/mod.rs:815-817`). Passing an already-joined `src` path would have every read attempt `src/src/lib.rs` and find nothing. |
| Which of `classify`'s own findings are counted | Both `Unparsable` and `Unreachable`, as a fifth and sixth line of counts (`unparsable`, `unreachable`) beside rules A, B and V | Only `Unparsable` | `classify`'s own `Vec<Finding>` can answer either variant (`lid-rs-shape/src/source.rs:80-87` raises `Unreachable` from a `#[path]` attribute naming no literal), and `lid-rs-shape` treats a module the pass cannot follow as coverage "it must not claim" (`Finding::Unreachable`'s own doc comment, `lid-rs-shape/src/lib.rs:164-173`). Dropping `Unreachable`, or folding it into `unparsable`, would silently discard a finding `lid-rs-shape` went out of its way to report rather than skip. |
| A name `library_members()` answers with no `member_dir_named` match | Skipped by `crates_of`'s `filter_map`; no refusal | `member_dir_named(name).expect(...)`, or `crates_of -> Result<Vec<Crate>, String>` | Both accessors read the same single `cargo metadata` document (`Project::load()`'s one fetch) with the same `is_member` predicate, so a name the first answers is always found by the second — this state cannot be constructed from real input. A `Result` or an `expect` would be a branch and an error path for something no test could ever put the code into. |
| Where the workspace root is resolved | Once, in `report`, before any crate is visited; passed into `outcome_of` as a plain argument | `outcome_of -> Result<Outcome, String>`, resolving the root itself per crate; refusing a finding whose file does not lie under the root | Resolving once is one failure point instead of one per crate for a value that cannot change between crates in a single run. Refusing an out-of-root file would break a legal crate: `lid-rs-shape` follows a `#[path]` literal exactly as written and states no bound on where it points, so a crate using one legitimately would make this tool refuse to run over it — writing the file unchanged is the correct answer, not a fault. |
| Output ordering | Rule, then file (its workspace-relative `/`-joined string), then function-or-module item, then `saw` — a total order with no ties | Sorting by rule, file and item alone | `trace.md`'s own claims sort a registry's rows before rendering for the same reason: "a freshness comparison requires that one registry render one byte sequence" (`lid-rs/src/trace/mod.rs:233-234`, `:274-275`). A three-key order can still tie when two findings agree on rule, file and item; `saw` as a fourth key removes even that. |
| `shape.md`'s exact bytes | `document_for`'s own three parts unchanged, then a new function's output appended: a blank line and a three-column Markdown table of the row-set union (below), sorted by slice name, plus, only when some finding is attributed to none, a final `(no slice)` row — the whole file still ending in exactly one trailing newline. **As of this amendment alone** — the pinned-count burn-down, below, appends a fourth part, a further blank line and a second, two-column table, after this one. | Widening `document_for` itself to render the per-slice table; appending it before the finding lines rather than after them | Phase 4's descent and Phase 5's failing-first tests both need one fixed shape to build a fixture against, and a correction landing only in prose while a governing table or a later phase's code keeps a different answer is a known failure in this workspace. A new function doing the appending, rather than `document_for` growing a fourth part, is what keeps `document_for` itself unwidened (Decisions, above); the per-slice table follows the rule-count table and finding lines exactly, which this LLD reads as *after* them, not between them. |
| The per-slice table's row set: the union of two sets, not one | `layout::slices_of(project, crate_root)` (this crate's own, zero included) *union* every other slice a finding of this crate's outcome is attributed to (e.g. `lid-rs-macros` in `lid-rs`'s own document) — sorted by name, plus a final `(no slice)` row only when needed | Rows only for `slices_of(crate_root)`; rows only for slices that appear in a finding | `slices_of(lid-rs)` never lists `lid-rs-macros`, so a row set drawn from it alone would silently drop the two live findings' own slice from `lid-rs`'s document even though those findings are counted in `lid-rs`'s own outcome. `slices_of` alone still supplies every zero-count slice a later flip needs to see holding at zero (Out of scope, below); neither set alone is both. |
| The Level column's rendering | A small, private `Level -> &'static str` mapping `slice_table_text` owns, spelling exactly `warn`/`deny` as configured | `format!("{level:?}")`, `Level`'s `Debug` output | `Debug`'s spelling (`Warn`/`Deny`) is the enum's variant names, an implementation detail no claim may depend on; the document's own bytes must spell the level the same way a human wrote it in the manifest, and a rename of the enum's variants must not silently change a committed document's bytes. |
| An empty per-slice table | A crate whose own `slices_of` is empty and which is credited with no other crate's finding still gets the header and separator row, with zero data rows | Omitting the per-slice table entirely for such a crate | Matches the existing "every crate gets a document" reasoning (below): a crate scaffolded before its first slice's Phase 1, or a workspace with only a handful of slices so far, is a true small answer, not a special case worth a second code path. No crate in this workspace is in this state today (every library member holds at least one slice), so it is stated rather than exercised. |
| Where `shape.md` sits | `docs/intent/shape.md`, a sibling of that crate's `docs/intent/trace.md` | A new section inside `trace.md` itself; a single workspace-wide document | `lid-rs` cannot depend on `lid-rs-shape` (`lid-rs-shape/src/lld.md:314`: a dependency in that direction would make `lid-rs` depend back on itself through `intent_graph!()`'s emission), so no code in `lid-rs`'s own `trace`/`graph` modules can read this pass's counts to fold them into `trace.md`. A single workspace-wide document would not let one crate's document be read, or eventually committed, independently of the rest. |
| A crate's document is always written | Whether or not that crate holds any finding, and always before `report` computes an exit status | Writing a document only when a crate has a finding; deciding the exit status first and skipping the write on a `deny` refusal | An absent document and an empty one must stay distinguishable, the same reasoning `write_trace_document` already carries — "written whether or not the rendering changed... and whether or not it is empty" (`lid-rs/src/graph/mod.rs:170-174`). Writing after the status would mean a `deny` run's refusal costs the workspace its own committed counts for the run that most needs them visible; writing first means the exit code is the only thing `warn` and `deny` ever disagree about. |
| A failed write | A refusal naming the path that could not be created or written, exactly as `write_trace_document` answers the identical two failures (`lid-rs/src/graph/mod.rs:211-214`) | Panicking; silently skipping that crate's document and continuing | A library item that unwrapped a filesystem error would panic for every caller, not only for this one; `write_trace_document`'s own reasoning is that a read-only mount, a missing permission, or a path that is not a directory are ordinary recoverable errors, never a panic. Skipping silently would leave `deny`'s exit code the only signal that anything went wrong, with no way to say which crate's document failed to land. |
| `shape_status`: the run's real exit status | Per row, not per level: fails when any `SliceRow`'s own `level` is `deny` and its `count` is nonzero, or `unattributed_total` is nonzero under a `deny` workspace `level`; naming the total denying count and every denying slice (`(no slice)` once, if any) | A third status; `deny` failing per crate rather than once for the run; widening `exit_status` itself to take this role | README states exactly two levels (README.md:1215) and describes `warn` as visible-but-non-blocking (README.md:566-569); a third status has no README sentence to implement. Failing once for the whole run, naming the total and the denying slices, is what `run`'s own `Result<(), ShapeReportError>` signature can carry in one message. A new function keeps `exit_status`'s own claims from ever describing a `Config`-aware behaviour it never has — the Decisions row "`exit_status`/`status_for` are deleted" above is where that function's own fate is decided, not here. |
| The `deny` refusal's exact wording | Names the total count of denying findings, then each denying slice with a finding, in sorted order, `(no slice)` included where it applies | Naming only the total, as `exit_status` did; naming slices in an unspecified or discovery order | A bare total tells an operator *that* something failed but not *where* to look; once `slices` can make one slice `deny` while the workspace reads `warn` (or the reverse), the total no longer identifies which slice's own ramp regressed. Sorted order is the same determinism reason `sorted`'s own four-key order exists for findings (Behaviour: "Sort order") — a message whose slice list could come out in a different order between two runs over the same input would be exactly the non-determinism that order exists to remove. De-duplication is needed first, before sorting, because the same slice's row can appear in more than one crate's `slice_table_of` (the two-live-findings case: `lid-rs-macros` holds a zero-count row in its own crate and a nonzero one in `lid-rs`'s). |
| `run`'s shape | `run(args) -> Result<(), ShapeReportError>` rejects any argument, loads the project, and delegates to a testable core that takes an already-loaded `Project` | An injected `Runner`, as `catalog::run`/`catalog::run_with` and `phase::execute`/`execute_with` split | Those two splits exist because their commands really spawn a subprocess whose output a validation cannot observe without spawning one. `classify`, `signatures` and `check` are ordinary library calls over real files; `lid-rs-shape`'s own tests already exercise them against scratch directories with no process spawned (`lid-rs-shape/src/lib.rs:437-454`), and `Project::from_json` (`cargo-lid-rs/src/project.rs:83-86`) is the identical seam every other command in this crate is already tested through — Phase 5 writes its own metadata JSON through it rather than reusing another slice's test helper. Nothing here needs a second seam a fixture cannot already reach through. |
| The `shape` subcommand's dispatch arm | Added at Phase 3, to `dispatch` in `cargo-lid-rs/src/lib.rs`, with a `shape` clause in `USAGE` — uncited routing under the existing `spec::UnknownSubcommandsFailWithUsage`, no new claim | A claim over the new arm itself | Every other command's arm is the same shape of uncited routing — `coach`'s arm was added the same way (`69e8dc9`) — and `phase::policy::own_table` already admits `src/lib.rs` at Phases 3 and 4 (`cargo-lid-rs/src/phase/policy.rs:524`, `:542`). The risk this carries: check 12 cannot see a *missing* match arm — a dropped arm still compiles and produces no mutant to flip — so the arm's presence is the Phase 7 reviewer's to confirm by reading, not the gate's to catch. |
| Pinned-leaf count: a second table or a fourth column (burn-down "shape.md counts and reports a pinned leaf") | A second, separate two-column `Slice`/`Pinned` table after the existing one, blank-line separated; the existing table's bytes unchanged | A fourth `Pinned` column on the existing table | `cargo-lid-rs/src/phase/mod.rs`'s `shape_slice_rows` matches the existing header by an exact two-line string (`:1927`) and `shape_finding_count` requires exactly three cells (`:1943`); widening either silently empties the `Step::ShapeCounts` ratchet (a pass, not a refusal) and forces the `phase` slice's own amendment as this one's precondition. A second table touches neither. |
| Whether the pinned table gets a `(no slice)` row | No | Mirroring the existing table's `(no slice)` row unconditionally | A pinned leaf's file is always one of the two forms `layout::slice_mod_files` itself names — a module slice's own `mod.rs` or a crate-root slice's `lib.rs` (`layout/mod.rs:635-641`), never a companion's presence file — and `slice_owning` resolves both before it ever reaches the companion case; only rule A, rule V, `Unparsable` or `Unreachable` findings — none sharing that constraint — can ever be unattributed, so nothing would ever populate the row. |

## Claims this change makes false

**Three claims, of 41, are retired. The rest are unchanged** — the direct
consequence of a design that keeps `Outcome`, `Finding` and `document_for`'s
current signatures and behaviour exactly as they are, and deletes
`exit_status`/`status_for` rather than widening or keeping them uncalled, so
every claim about a function this change does not touch stays exactly as
true as it was before. **As of this amendment alone** — the pinned-count
burn-down, below, does later widen `Outcome`, `sorted`, `slice_of` and
`document_text`, each noted at its own Shape-table row and its own "Claims
this change makes false" sub-section, below.

| Claim | Disposition | Why |
|---|---|---|
| `TheRunAnswersTheExitStatusOfItsLevelAndOutcomes` | **Retired.** It stated that `report`'s own answer is `exit_status`'s, for the configured level and every outcome. `report` no longer calls `exit_status` at all — `shape_status` does that job now — so the claim describes a call `report` no longer makes. | Replaced by a new claim, on `report`, naming `shape_status` instead: "the run answers `shape_status`'s answer, over the workspace `level`, every crate's `slice_table_of`, and the summed `unattributed_count`." Its validator, `the_run_answers_the_exit_status_of_its_level_and_outcomes` (`mod.rs:1205-1224`), is deleted at Phase 5, once the new claim has its own validator (Decisions: "Retiring `exit_status`'s two claims: the route"). |
| `WarnNeverFails`, `DenyFailsNamingTheTotalOnAnyFinding` | **Retired, both.** They are stated of `exit_status` alone, and `exit_status` is deleted, not kept (Decisions: "`exit_status`/`status_for` are deleted, not kept as an unused-but-correct pair") — a deleted function has no claim left to be true of. | Restated as `shape_status`'s own two claims (Behaviour: "Exit status"): warn everywhere never fails; a denying slice, or `(no slice)` under a denying workspace level, with a finding, fails naming the count. Their validators, `warn_never_fails` (`mod.rs:1117-1125`) and `deny_fails_naming_the_total_on_any_finding` (`mod.rs:1128-1145`), are deleted at Phase 5, paired with `exit_status`/`status_for`'s own deletion at Phase 6 and the second Phase 2 that deletes these two claim structs after Phase 3 (Decisions, above). |
| `TheCountTableHasOneRowPerRuleInAFixedOrder`, `FindingLinesFollowTheTableInSortedOrder`, `ADocumentWithNoFindingEndsAtItsTable`, `TheDocumentEndsInExactlyOneNewline`, `TheDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice` | **Unchanged, all five, as of *this* amendment.** `document_for`'s signature and body do not change at all; the per-slice table is appended by a new function, `document_text`, that wraps `document_for`'s unchanged output rather than growing it. `ADocumentWithNoFindingEndsAtItsTable` in particular stays true of `document_for` specifically — its own output, not the whole file `write_document` receives. **As of the later rule-P amendment (below), one of the five is renamed**: `TheCountTableHasOneRowPerRuleInAFixedOrder` becomes `TheCountTableHasOneRowPerRuleInAFixedOrderIncludingRuleP` once that amendment's own Phase 7 gives `document_for` a sixth row; the other four stay exactly as this row states, even then. | `document_for` is called with the same three arguments, in the same places, and answers the same bytes it always did; nothing in this change touches its body. |
| `TheLevelWarnIsReadAsWarn`, `TheLevelDenyIsReadAsDeny`, `AnAbsentLevelIsWarn`, `AnAbsentAllowMacrosIsTodoAndUnimplemented`, `AnAbsentDispatchArmsIsThree`, `AnAbsentWrappersIsReadmesUnwrapSet`, `APresentWellFormedSettingIsCarriedAsWritten`, `AMalformedLevelIsRefusedNamingItsValue`, `AMalformedDispatchArmsIsRefusedNamingItsValue`, `AListSettingThatIsNotAnArrayOfStringsIsRefusedNamingItsValue`, `AShapeNodeThatIsNotATableIsRefused` | Unchanged. `slices` is a fifth, independent key; none of the four existing keys' reading, defaulting or malformed-value behaviour changes. Their shared test helper, `config()` (`mod.rs:505-507`), stops compiling the moment `Config` gains `slices` — a Phase 3 edit (the helper gains an empty `slices: BTreeMap::new()`), not a claim change. | `config_of`'s new work is additive: a new key with its own default (the empty table), its own two malformed cases, and the unknown-name refusal (Configuration, above), stated as new claims, not as amendments to the existing eleven. |
| `ThePopulationIsEveryLibraryMemberAtItsManifestDirectory` | Unchanged. | `crates_of` is untouched by this change. |
| `AnOutcomeCarriesEveryRuleFindingOfTheCrate`, `AnOutcomeCarriesAnUnparsableFile`, `AnOutcomeCarriesAnUnreachableModule`, `AFindingsFileIsCarriedRelativeToTheRoot`, `AFileOutsideTheRootIsCarriedUnchanged` | **Unchanged.** `Outcome.findings` stays `Vec<Finding>`; `outcome_of`'s own body does not change at all. Attribution is computed afterward, from the finished `Outcome`, by a new function (`slice_of`), never folded into `Outcome` or `outcome_of` (Behaviour, "Attribution"). | Keeping `Outcome` and `outcome_of` exactly as they are is what makes these five claims unchanged rather than reworded around a widened type. |
| `EachCountIsTheNumberOfFindingsUnderItsRule` | Unchanged. `counts_of`'s argument type and body do not change. | Tallies over `Outcome.findings: Vec<Finding>` exactly as before. |
| `SortingKeepsEveryFinding`, `FindingsSortFirstByRule`, `FindingsOfOneRuleSortByTheirFilesSlashJoinedString`, `FindingsAgreeingOnRuleAndFileSortByItem`, `FindingsAgreeingOnRuleFileAndItemSortBySaw` | Unchanged, as of *this* amendment. `sorted`'s signature and body do not change. **As of the later rule-P amendment (below): `FindingsSortFirstByRule` is renamed to `FindingsSortFirstByRuleIncludingRuleP`** once `parts_of` gives `Finding::RuleP` its own rank; the other four stay exactly as this row states. | A finding's slice is not a sort key, and `sorted` takes `Vec<Finding>` exactly as before. |
| `AFindingsLineIsItsRuleFileItemAndSaw`, `AnUnparsableFindingsLineCarriesADashForItsItem` | Unchanged, as of *this* amendment. `line_for` still takes `&Finding` and its output format is untouched. **As of the later rule-P amendment (below): `AFindingsLineIsItsRuleFileItemAndSaw` is renamed to `AFindingsLineIsItsRuleFileItemAndSawIncludingRuleP`**, since `Finding::RuleP` also names a function and renders through this same function; `AnUnparsableFindingsLineCarriesADashForItsItem` is unaffected — `Finding::Unparsable` gains no sibling. | |
| `TheDocumentIsDocsIntentShapeMdUnderTheCrateRoot`, `WritingTheDocumentCreatesItsDirectoryOnDemand`, `AFailedWriteIsRefusedNamingThePath` | Unchanged. `document_path` and `write_document` are untouched; `write_document` is handed `document_text`'s output in place of `document_for`'s directly, but its own contract ("write this text at this path") does not care which function rendered the text. | |
| `AnUnresolvableRootIsRefusedBeforeAnyCrate` | Unchanged. | |
| `AMalformedConfigurationRefusesTheRun` | Unchanged in statement — `config_of`'s refusal still propagates through `report`. Its validator, `a_malformed_configuration_refuses_the_run` (`mod.rs:1166-1174`), gains new fixture cases at Phase 5: a malformed `slices` value and an unknown `slices` key, alongside the existing malformed `dispatch_arms` case. | The claim does not name which of `config_of`'s malformed cases it must be shown with; adding fixtures for the new ones is Phase 5's normal widening of an existing validator's coverage, not a claim change. |
| `EveryCrateGetsItsDocument`, `DocumentsAreWrittenBeforeADenyRefusal` | **Unchanged in statement, but their validators' fixtures change.** `report`'s write-before-status ordering is untouched; only which function renders each crate's document text changes. Their validators, `every_crate_gets_its_document` and `documents_are_written_before_a_deny_refusal` (`mod.rs:1176-1203`), compare the written file against `EMPTY_DOCUMENT_OF_CLEAN`/`DOCUMENT_OF_DIRTY` (`mod.rs:589-616`); once `report` writes `document_text`'s output, both constants gain the per-slice table (`with_public_leaves` makes `hello` a slice of `dirty`, so `DOCUMENT_OF_DIRTY` gains a `hello` row; `clean` holds no slice, so `EMPTY_DOCUMENT_OF_CLEAN` gains the header and separator row alone). | **Phase 5 updates both constants, not Phase 6 — stated here so Phase 6 does not meet these two tests red for the wrong reason.** Neither claim is new, so this edit is outside the red set Phase 5 otherwise reddens against; it is still made, because the fixture bytes it compares against are stale the moment `document_text` exists, independent of whether the claim itself changed. |

**Two doc comments this change falsifies, corrected at Phase 3** (not a
claim change — no claim cites either sentence directly): `Level::Deny`'s own
doc comment, "Any finding across the population fails the run, naming the
total" (`mod.rs:17`), no longer describes `Deny`'s effect once a finding's
*slice* decides whether it counts; and `Config`'s own doc comment, "The four
`[workspace.metadata.lid_rs.shape]` settings" (`mod.rs:21`), undercounts once
`slices` is the fifth.

**New claims this change adds** (Phase 2's to state precisely): the `slices`
key's own defaulting, its two malformed cases, and its unknown-name refusal
against `workspace_slice_names`, checked before the value under a known name
is read (Configuration, above); `slice_of`'s absolute-path reconstruction
(Attribution, above — the six-case ownership rule itself is `layout`'s own
claims on `slice_owning`, not restated here); `slice_table_of`'s row-set-union
and count/level rules, and `unattributed_count`'s counting rule (Decisions:
"The per-slice table's row set"); `slice_table_text`'s bytes, including the
lowercase `Level` spelling (Decisions: "The Level column's rendering"), and
`document_text`'s composition (Behaviour: "The document"); `shape_status`'s
two restated claims and its refusal-naming rule (Behaviour: "Exit status");
and the one replacement for `TheRunAnswersTheExitStatusOfItsLevelAndOutcomes`,
above. Every new claim's own subject is `pub` (Shape, below); a private
helper this change introduces that no claim doc-links directly — none is
needed beyond the existing, unchanged `parts_of` — would carry `#[implements]`
without being one, exactly as `parts_of` and `key_of` already do today.

## Open Questions & Future Decisions

**The blocking door has landed (0.3.28) — this LLD no longer defers or
blocks on it.** `layout::slice_owning` and the newly-public
`layout::slices_of` (`layout/mod.rs:607`, `:668`) are exactly the two doors
Behaviour's "Attribution" section (above) reads from, and this LLD's own
design — `slice_of`, `slice_table_of`, `unattributed_count`,
`workspace_slice_names`, `slice_table_text`, `document_text`, `shape_status`
(Shape, below) — is built on them directly. Nothing in this slice's own
Phase 3 is blocked on another slice's code any longer.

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
4. **Resolved by burn-down 3.3d-2, this change** (Decisions: "Per-slice
   `level`"): a per-slice `level` flip, as README's ramp language describes,
   is now the `slices` sub-table (Configuration, above), built on the
   `layout` doors that landed at 0.3.28 (Behaviour: "Attribution").
5. **The first flips themselves** — actually setting `noun_assertion` and
   `registry` to `deny` in `[workspace.metadata.lid_rs.shape.slices]`, the
   two slices this change's own measurement finds at zero (Context, above;
   `lid-rs-macros` is excluded — it already carries a count of 2 through
   companion attribution) — are out of scope of this change: they ride a
   later documentation commit, because no phase of this or any slice may
   write the root `Cargo.toml`, and because a flip made here would be this
   LLD deciding a fact about the tree's current state rather than building
   the mechanism that reads it. The documentation commit making the flip
   should re-run the same measurement at the time it is made, since a slice
   sitting at zero here is not guaranteed to still be zero once this change
   and any other work in flight have landed. **The spellings the two would
   take as `slices` keys**, per the spelling rule above (Configuration):
   `registry` is a migrated module slice, its own single-word directory name
   either way; `noun_assertion` is also a migrated module slice — its
   `lld.md` already sits at `lid-rs-macros/src/noun_assertion/lld.md`, beside
   where its code will be, not under `docs/intent/` — so its key is its
   directory's own spelling, `noun_assertion`, already underscored.
6. A `gates.md` row and a `catalog` route for checks 15, 16 and 18, so a
   `shape` finding could carry a `check` number and a `fix` the way
   `catalog::Finding` already does for `check`, `lint`, `doc`, `package` and
   `sync`. Undecided today because a `shape` finding has no `fix` sentence
   written yet — `references/gates.md` names no rows for checks 15, 16 or 18,
   so every finding routed there would carry `fix: None`.
7. Lowering `cognitive-complexity-threshold` toward rule C's uniform
   value — README §3.7's fifth rule, over the same F1–F6 classification this
   slice reports on but applies to no complexity lint of its own. This
   change does not touch it either: the `slices` sub-table governs `shape`'s
   own findings, never clippy's own threshold, and nothing here changes that
   separation.
8. The `intent_graph!()`-emitted test form README also describes
   (README.md:565-566) — `lid-rs-shape`'s own Deferred 7
   (`lid-rs-shape/src/lld.md:403-406`), which waits on a dev-dependency
   decision this slice does not reopen.
9. `shape.json` and `shape-classify.json`, which the pipeline's own catalog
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
10. **`phase`'s own `shape_slice_rows` reads a present `shape.md` with no
    matching header as zero findings, silently, not as a refusal**
    (`ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap`,
    `cargo-lid-rs/src/phase/spec.rs:2318-2323`) — a *future* change to that
    exact header string (`cargo-lid-rs/src/phase/mod.rs:1927`) would disable
    `Step::ShapeCounts`'s ratchet across the whole workspace without ever
    failing loudly. Not this amendment's own change — "Burn-down: shape.md
    counts and reports a pinned leaf," below, avoids touching that header
    entirely, which is why its own "Rejected" alternative is named there —
    but the fragility is real and belongs to the `phase` slice's own Phase 1,
    not to this one.

## Burn-down: shape.md counts and reports a pinned leaf

**Amendment 2026-09-23.** README states rule B as "Every `pub fn` in a
slice's `mod.rs` is flow, or carries `#[leaf]`, which is counted and
reported" (README.md:551-553). `Shape::marked_leaf`'s own doc says a marked
leaf "is allowed *and counted*, and the count reaches a reader only through
the `Classification` this shape sits in" (`lid-rs-shape/src/lib.rs:24-25`),
but nothing under `cargo-lid-rs/src` reads it — `grep -rn marked_leaf
cargo-lid-rs/src` finds nothing, recorded as `lid-rs/src/graph/lld.md`'s
"Burn-down: the shape ramp's four findings are pinned," Deferred item 5, and
again by `vocab`'s matching burn-down (`lid-rs/src/vocab/lld.md`).

**PO ruling: a second, separate per-slice table, not a new column.**
`shape.md` gains `| Slice | Pinned |` / `|---|---|`, one row per slice in
the same order as the existing `| Slice | Level | Findings |` table, placed
after it with one blank line between them. **The existing table's bytes do
not change at all** — `slice_table_text` keeps rendering exactly its
current output.

**Rejected: a fourth column on the existing table (this LLD's own earlier
draft).** `cargo-lid-rs/src/phase/mod.rs`'s `shape_slice_rows` locates that
table by an *exact* two-line match, `pair == ["| Slice | Level | Findings
|", "|---|---|---|"]` (`:1927`), and `shape_finding_count` then requires
*exactly three* cells (`:1943`). Widening the header or a row would make
that match fail forever — a silent pass, not a refusal
(`ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap` already answers
the empty map for a text with no matching header) — and would force
`phase`'s own parser to change first, a second slice's amendment as this
one's precondition. A separate table changes nothing this slice does not
own.

**The new table is invisible to the ratchet, by the same code the rejected
design would have broken.** `shape_slice_rows` stops at the first line that
is not `starts_with('|')` (`:1930`); the blank line before the new table is
exactly such a line, so its row-collection never reaches the new table even
though both tables are pipe-bounded. Independently, its header match
(`:1927`) is exact-string comparison against `"| Slice | Level | Findings
|"`, and `"| Slice | Pinned |"` is a different string that can never satisfy
it. Neither guard is new — both already exist, for the reason "Rejected"
states above.

**Q1/Q2, unchanged from the prior draft.** The data: `outcome_of`
(`cargo-lid-rs/src/shape_report/mod.rs:286-298`) already binds
`classification` from `lid_rs_shape::classify`, uses it once for `check`,
and drops it — `Classification.shapes: Vec<Shape>`'s `public`/`flow`/
`marked_leaf` fields are already exactly what a pinned count needs, reached
inside `outcome_of`'s own body, no `lid-rs-shape` change required. The
predicate, given its own named leaf, `is_pinned` (Shape, below): rule B's own
`violating` predicate (`lid-rs-shape/src/violations.rs:62`), `shape.public &&
!shape.flow && !shape.marked_leaf && slice_mods.contains(&shape.file)`, with
the mark's polarity flipped — not its complement, which would also negate
the other three conjuncts — giving `shape.public && !shape.flow &&
shape.marked_leaf && slice_mods.contains(&shape.file)`. Five claims follow:
the positive case, and four negative companions, one per conjunct — a flow
function is not pinned, a private function is not pinned, **an unmarked
public non-flow leaf in a slice `mod.rs` is not pinned**, and a public
non-flow `#[leaf]` function whose file is *not* one of `slice_mods` is not
pinned. Neither of the last two is optional: without a validator for each,
check 12 has nothing to catch a mutant that deletes `&& shape.marked_leaf`
from `is_pinned`'s body (which would then silently count every ordinary rule
B finding as pinned too) or one that deletes `&& slice_mods.contains(..)`
(which would then pin every marked leaf in the crate, slice or not).

**The design.**

- `Outcome` gains `pinned: Vec<PathBuf>` — one entry per pinned leaf,
  rebased relative to `root` exactly as a finding's file is. `outcome_of`'s
  signature is unchanged; its body keeps `classification` alive one
  statement longer, filters it through the new `is_pinned` (above), and
  rebases each surviving file. `sorted`'s signature is unchanged too, but its
  literal `Outcome { findings }` (`mod.rs:393`) must carry `pinned` through
  untouched — `report` runs every outcome through `sorted` (`mod.rs:665`)
  before either table is ever built (Shape, below).
- `SliceRow` gains `pinned: usize`. `slice_table_of`'s signature is
  unchanged; its body folds `outcome.pinned` through the same attribution
  and union it already builds for `count`, via a new shared leaf,
  `slice_of_file(project, crate_root, root, file: &Path) -> Option<String>`,
  which `slice_of` is restated to call after reading a finding's file out of
  it — one attribution rule for a finding and a pinned leaf, never two.
- A new function, `pinned_table_text(rows: &[SliceRow]) -> String`, renders
  the second table alone: the header and separator, then one
  `| <slice> | <p> |` row per `SliceRow` in `rows`, in the order given,
  ending in exactly one newline.
- `document_text`'s signature is unchanged — it already takes `rows`. Its
  body appends one more blank line and `pinned_table_text(rows)`'s output
  after `slice_table_text`'s, itself called exactly as it is today.

**Every `Outcome { .. }` literal in the file breaks, and none of it is a
claim change.** `Outcome` gaining a required field is a compile-time cascade,
not a semantic one: `grep -n 'Outcome {' cargo-lid-rs/src/shape_report/mod.rs`
finds some 25 sites, `mod.rs:297` and `:393` (the two production
constructions, inside `outcome_of` and `sorted`) alongside roughly twenty
test literals, plus the `row()` helper (`mod.rs:1057-1059`, mirrored by a
`pinned` parameter) and the three byte-exact document constants —
`DOCUMENT_OF_DIRTY_UNDER_WARN`, `DOCUMENT_OF_DIRTY_UNDER_DENY` and
`REPORTED_DOCUMENT_OF_CLEAN` (`mod.rs:900-970`, compared against at `:1614`,
`:1629` and `:2082`) — which Phase 5 must extend with the new second table,
exactly as the earlier amendment named `config()` (lld.md:663) for its own
cascade. All of this is Phase 3/5 mechanics, not new claims: every literal
still asserts what it always asserted, one field wider.

```text
| Slice | Level | Findings |
|---|---|---|
| <slice> | <level> | <n> |

| Slice | Pinned |
|---|---|
| <slice> | <p> |
```

**Every slice gets a row, including one at `0`.** Symmetry with the
existing table, where a slice with no finding still gets a `0` row. **The two
tables align by slice name, not by position** — the pinned table carries no
`(no slice)` row (below), so whenever the first table's own `unattributed >
0` grows it a `(no slice)` row of its own, the first table has one more row
than the second and a reader must match rows by name, never by index.

**No `(no slice)` row in the pinned table.** A pinned leaf's file is, by the
predicate above, always a `slice_mods` entry — the same constraint a `RuleB`
finding is under. `slice_mods` (`layout::slice_mod_files`) names only two
forms of file: a module slice's own `mod.rs` and a crate-root slice's
`lib.rs` (`layout/mod.rs:635-641`) — **not** a companion directory's presence
file, which `slice_mod_files`'s own doc comment excludes by name ("a
directory with no `lld.md` beside its `mod.rs` — a companion's — is never
named in the first place," `layout/mod.rs:626`). Both forms `slice_mods`
does name are exactly the first and third questions `slice_owning` asks, in
order, before it ever reaches the companion case — so a pinned leaf's file
always resolves there, before attribution can fall through to `None`. An
unattributed finding can only arise from rule A, rule V, `Unparsable` or
`Unreachable`, none of which shares this constraint, so a pinned leaf cannot
be unattributed and there is nothing for a `(no slice)` row to report.

**Claims this change makes false.**
`TheSliceTableHasOneRowPerSliceRowInTheOrderGiven` (`spec.rs:451-457`) is
**not** falsified: `slice_table_text`'s own rendering is untouched, so its
literal wording stays exactly true.
`TheSliceTableFollowsTheFindingDocumentAfterABlankLine` (`spec.rs:485-492`)
**is** falsified: it states `document_text`'s whole text as exactly
`document_for`'s output, one blank line, then `slice_table_text`'s — a
closed equality a fourth part (blank line, `pinned_table_text`) contradicts.
`EachCratesDocumentIsItsDocumentText` (`spec.rs:568-576`) is unaffected: it
states the written text equals `document_text`'s answer, not what that
answer contains.

**New claims proposed** (Phase 2's to state precisely):

- `document_text`'s widened composition, as a **new struct with a new
  name** — not `TheSliceTableFollowsTheFindingDocumentAfterABlankLine`
  reworded in place. Phase 5's red set is anchored to struct lines added
  since the last gate; a reworded struct keeps its old name and its old
  validator, which would then assert the new wording without ever entering
  that red set (a phase-check-5 false green with a stale-in-spirit pass).
  `TheSliceTableFollowsTheFindingDocumentAfterABlankLine` becomes a
  `#[deprecated]` alias to the new struct, at Phase 2, no alias chains
  (the Phase-8 rename convention, applied here at Phase 2 because the rename
  is the claim derivation itself, not a later cascade).
- `pinned_table_text`'s own row and header shape (mirroring
  `TheSliceTableHasOneRowPerSliceRowInTheOrderGiven` but for two cells and no
  `(no slice)` case).
- `is_pinned`'s five predicate claims: the positive case, and four negative
  companions, one per conjunct — a flow function is not pinned, a private
  function is not pinned, an unmarked public non-flow leaf in a slice
  `mod.rs` is not pinned, and a public non-flow `#[leaf]` function outside
  every `slice_mods` entry is not pinned.
- `Outcome.pinned`'s rebasing — **one claim, not two.** Restated as the
  under-the-root half of `AFindingsFileIsCarriedRelativeToTheRoot` alone.
  Its outside-the-root counterpart, `AFileOutsideTheRootIsCarriedUnchanged`,
  gets none: a pinned leaf's file is always a `slice_mods` entry under
  `crate_root`'s own `src` (`layout::slice_mod_files`'s body joins every
  path it builds onto `crate_root`, `layout/mod.rs:635-641`), so an
  "outside the root" pinned file is not a case with no test yet — it is a
  case with no possible input, which Phase 5 could never make red.
- `SliceRow.pinned`'s own tally rule.
- A new **report-level, end-to-end** claim on `report` itself: a crate whose
  slice `mod.rs` holds a public, non-flow function marked `#[leaf]` reports
  that slice's Pinned row as `1` in the written `shape.md`. Its fixture must
  add a `#[leaf]`-marked function — `with_public_leaves` (`mod.rs:840-846`)
  and every other report-level fixture write an *unmarked* public leaf on
  purpose (a rule B finding, per its own doc comment), so none of today's
  fixtures exercises the marked case at all.

**Phases.** 1 (this amendment) → 2 (the claims above, plus the rename) → 3
(skeleton: the two struct fields, `is_pinned`, `slice_of_file`,
`pinned_table_text`) → 5 (failing-first tests over the widened fixtures,
including the new `#[leaf]` fixture) → 7 (implement the leaves, gate,
commit). No Phase 4: every changed or new item is already a leaf or a body
edit to an existing one, not a new multi-layer call chain.

## Amendment: rule P's four `todo!()` arms get real bodies

**Amendment 2026-09-23.** `lid-rs-shape`'s own change branch,
`lld/lid-rs-shape--rule-p`, added `Finding::RuleP { file, function, saw }` and
`Shape::marked_flow` (`8a49ff2`; LLD at `e3d6bdf`), and a hand `cascade:`
commit on top of it, `c8bd4f6`, kept this crate compiling by putting
`Finding::RuleP { .. } => todo!()` arms into this slice's own `relative_to`
(`mod.rs:321`), `counted` (`:361`), `parts_of` (`:392`) and the test helper
`named` (`:996`) — `lid-rs-shape/src/lld.md`'s own "What lands by hand," item
8, is where that split was planned and where its own reasoning lives; it is
not restated here except where this slice's own claims depend on it. This
change, `lld/shape_report--rule-p`, stacked on top of both, replaces those
four arms with real behaviour. Neither branch lands on `main` alone: `main`
receives one squash of both once this slice's own Phase 7 gate passes
(`lid-rs-shape/src/lld.md:865-872`).

**The four arms, mechanically.**

- `relative_to`: `Finding::RuleP { file, function, saw } => Finding::RuleP {
  file: rebased(&file, root), function, saw }` — the identical shape
  `RuleA`'s, `RuleB`'s and `RuleV`'s own arms already have. Its two claims,
  `AFindingsFileIsCarriedRelativeToTheRoot` and
  `AFileOutsideTheRootIsCarriedUnchanged` (`spec.rs:264-275`), are stated of
  "a finding's file," not enumerated by variant, so neither is renamed;
  Phase 5 widens each validator's fixture with a `Finding::RuleP` case.
- `counted`: `Finding::RuleP { .. } => Counts { p: counts.p + 1, ..counts }`,
  mirroring `RuleA`'s, `RuleB`'s and `RuleV`'s own arms — this one line is
  this slice's own Phase 7 leaf work. The field it reads, `Counts.p:
  usize` (`mod.rs:80-92`), declared between `b` and `v` — README's own
  check-number order, 15 (A), 16 (B), 17 (P), 18 (V) (README.md:855-859) —
  is **not** part of that Phase 7 arm: it is a type-level interface change,
  the same shape as `Finding::RuleP` and `Shape::marked_flow` themselves
  (`lid-rs-shape/src/lld.md`'s own "What lands by hand," item 8), and lands
  the same way, by a hand `cascade:` commit **before this slice's own
  Phase 3**. `Counts` keeps deriving `Default`, so every literal built with
  a `..Counts::default()` base (`mod.rs:1743`, `:2300`) already compiles
  unchanged; the same cascade also adds `p: 0` to this slice's own three
  pre-existing *full* `Counts { .. }` literals that name every field and so
  have no such base to inherit it from — `mod.rs:1507`, `:1681` and `:1706`
  (the vacuity requirement, below, on why `:1507`'s own `p` is not `0`).
  Landing the field
  and these three sites together, in one hand commit, is what lets `cargo
  check --all-targets` compile at this slice's own Phase 3 — the identical
  reasoning `lid-rs-shape/src/lld.md`'s own cascade already gives for why
  its two `leaf()` fixtures needed the same treatment for
  `Shape::marked_flow`.
- `parts_of`: `Finding::RuleP { file, function, saw } => Parts { rank: 2,
  rule: "P", file, item: Some(function), saw }`, which shifts `RuleV`'s own
  `rank` from `2` to `3`, `Unparsable`'s from `3` to `4`, and
  `Unreachable`'s from `4` to `5` — the same check-number order, continued
  past check 18 by the two rules README does not number. `Parts::rank`'s own
  field doc, "The rule's place in the order `A`, `B`, `V`, `unparsable`,
  `unreachable`" (`mod.rs:370`), is corrected to name `P` in its place — a
  doc-comment fix made alongside this arm's own Phase 7 implementation, not
  a claim, the same treatment `Level::Deny`'s and `Config`'s own doc
  comments already got (Claims this change makes false, above).
- `named` (`mod.rs:989-1004`, `#[cfg(test)]`, carrying no `#[implements]`
  and never a mutation target): `Finding::RuleP { file, function, .. } =>
  ("P", file.clone(), Some(function.clone()))` — mirrors `RuleA`'s, `RuleB`'s
  and `RuleV`'s own arms exactly.

**Rendering: one new row, and nothing else — `line_for` needs no change at
all.** `document_for`'s literal template (Behaviour: "The document," above)
gains one row, `| P | {} |` between `| B | {} |` and `| V | {} |`,
interpolating `counts.p`; its signature stays `(name, counts, outcome) ->
String`, the same unwidened-signature shape `Outcome`/`outcome_of` and
`SliceRow`/`slice_table_of` already took for the pinned-leaf amendment
(Shape, above). `line_for` (`mod.rs:432-436`) already renders `parts.rule`
generically — it does not itself name `A`, `B` or `V` anywhere in its own
body — so once `parts_of`'s new arm exists, a `Finding::RuleP` already
prints and writes as `` P `<file>` `<function>` — <saw> ``, the same form
every other rule's line already has, with no edit to `line_for` itself.

**The `| Slice | Level | Findings |` table's `Findings` column already
includes P findings, with no code change to `slice_table_of` or `SliceRow`.**
That column's `count` is the number of `outcome.findings` `slice_of`
attributes to the row's slice (Decisions: "The per-slice table's row set,"
above) — computed generically over `Outcome.findings: Vec<Finding>`, never
grouped or filtered by rule. The moment `relative_to` and `parts_of` compile
for `Finding::RuleP` (above), a rule-P finding already flows through that
count exactly as an A, B or V finding would.

**The ratchet sees neither the new row nor, today, any new finding.**
`cargo-lid-rs/src/phase/mod.rs`'s `shape_slice_rows` locates the ratchet's
own table by an *exact* two-line match against `"| Slice | Level | Findings
|"`/`"|---|---|---|"` (`:1927`) and stops at the first line that does not
begin with a pipe; the crate-wide `| Rule | Findings |` table sits above
that header, inside its own pipe-bounded block only until the blank line
separates the two, so a sixth row there is invisible to the ratchet for
the identical reason its existing five rows already are
(`cargo-lid-rs/src/phase/spec.rs:2309-2317`'s own claim, "never a row of the
rule table"). Independently, **no function in any workspace crate's `src/`
carries either spelling of `#[flow]` today** — verified by the same grep
`lid-rs-shape/src/lld.md`'s own amendment already ran (`lid-rs-shape/src/
lld.md:1096-1099`) — so rule P answers zero findings on landing and no
`SliceRow`'s own count rises on any crate. No amendment to `phase`'s own
parser is needed, and this slice's own `ShapeCounts` row is unaffected.

**One byte-exact cross-slice test breaks — a planned hand `cascade:` commit,
timed after this slice's own Phase 7 seat writes the six-row template and
before its stop starts the gate, not a phase of this slice to make.**
`cargo-lid-rs/src/phase/mod.rs`'s `empty_shape_document(name, slices)`
(`:2852-2877`) is not a synthetic fixture like the ratchet's own parser
tests (below): it is compared, byte for byte, against the *real* document
`Step::Shape` writes when it runs `shape_report::report` for real, in
`the_shape_step_runs_the_shape_report_over_the_project`
(`:2879-2900`) — the one test in this workspace that exercises the shape
pass end to end and reads its output back off disk. Its literal five-row
rule table carries no `| P | 0 |` row; the moment `document_for`'s template
renders six, this test's `assert_eq!` fails on a crate holding no finding at
all. `policy::allowed_paths` scopes every phase of this slice to
`shape_report`'s own module, never to `phase`'s, the same constraint
`lid-rs-shape/src/lld.md`'s own "What lands by hand," item 8, states for
this slice's file from the other side — so no phase of `lld/shape_report
--rule-p` may edit it; a Phase 3 stop touching `phase/mod.rs` would be
refused for the identical reason even if timing put it there
(`outside_policy_clean`, `cargo-lid-rs/src/phase/integrity.rs:40`). **Planned:**
`document_for`'s own six-row template is not written until this slice's
Phase 7 (Phases, below — its body is unchanged, or `todo!()`-adjacent, at
Phase 3), so this fixture cannot be corrected any earlier than that without
asserting a row `document_for` does not yet render. The main session makes a
hand `cascade:` commit, on this branch, **after the Phase 7 seat writes the
six-row template and before its stop starts the gate**, inserting one line,
`"| P | 0 |\n"`, between `empty_shape_document`'s own `"| B | 0 |\n"` and
`"| V | 0 |\n"` — the fixture's every case holds zero findings of every
rule, so the new cell is always `0`. Landed at that moment, `cargo test
--lib` — the gate's own step, not a phase agent's — sees the two crates'
shape-rendering code and this cross-slice test agreeing for the first time
they both exist finished; landed any earlier, it would assert a row that is
not there yet, and landed any later, the gate the Phase 7 seat's own stop
starts would fail on a test outside `shape_report`'s policy for it to fix.

**Every other literal shape-table fixture in `phase/mod.rs` is synthetic and
none of them needs a `P` row.** `shape_document` (`:3210-3233`), the inline
literals inside `the_shape_slice_table_is_found_only_under_its_own_header
_never_the_rule_table` (`:3242-3261`), and `a_document_with_no_slice_table
_answers_the_empty_shape_counts_map`'s own `rule_table_only`
(`:3275`) are hand-written strings written to exercise `shape_slice_rows`,
`shape_finding_count` and `shape_counts_by_slice` directly — never generated
by `document_for` and never compared against its output. The parser under
test skips the rule table by its header alone (above), so a four-row,
five-row or six-row rule table above the slice table it actually reads
parses identically. Adding a `P` row to any of them would test nothing this
change touches, and is not planned.

**This slice's own four byte-exact document constants gain the same one
line at Phase 5, and are collateral red until Phase 7 — the same shape as
the three tests named above, not a claim change of their own.**
`EMPTY_DOCUMENT_OF_CLEAN` (`:1007-1017`, read by `a_document_with_no_finding
_ends_at_its_table`, `ADocumentWithNoFindingEndsAtItsTable`),
`REPORTED_DOCUMENT_OF_CLEAN` (`:1022-1038`), `DOCUMENT_OF_DIRTY_UNDER_WARN`
(`:1044-1064`) and `DOCUMENT_OF_DIRTY_UNDER_DENY` (`:1068-1088`, the three
read by `report`-level end-to-end tests around `:1799`, `:1814` and
`:2338`) each gain `"| P | 0 |\n"` between their own `B` and `V` rows at
Phase 5 — the same cascade the pinned-leaf amendment already named for
`config()` and the `Outcome { .. }` literals (Burn-down, above). Every one
of these fixtures holds zero `#[flow]`-marked functions, so every new cell
reads `0`; every one of them is also compared against `document_for`'s (or
`document_text`'s) real output, so, like the three tests named above, each
goes red the moment its own literal is widened and stays red until this
slice's own Phase 7 gives `document_for` its sixth row.

**Every crate's own committed `docs/intent/shape.md` goes stale, and needs
its own hand `docs:` commit before landing — the gate does not catch it.**
Once `document_for`'s template lands, every library member's committed
document is stale from that moment — the same staleness `lid-rs-shape/src/
lld.md`'s own amendment already names for its `saw` text's arm-count change
(`lid-rs-shape/src/lld.md:856-863`), generalised from one crate's `saw` line
to every crate's rule table. But the gate's own `Step::Shape` does **not**
run the branch's own binary: `run_step`'s own arm, `Step::Shape =>
crate::shape_report::report(project)` (`cargo-lid-rs/src/phase/mod.rs:1499`),
calls `report` **in process**, inside whichever `cargo-lid-rs` the phase
hook has installed — the same gap this workspace already knows about
("hooks run the installed `cargo-lid-rs`, not the working tree," this
repo's own `CLAUDE.md`, and "Hook gate writes `shape.md` with the installed
binary"). Nothing else in the gate re-renders these documents either:
`Step::ShapeCounts`'s ratchet only *reads* the rule table's neighbour, the
`Slice`/`Level`/`Findings` table (above), and never writes anything. So a
passing gate is **not** sufficient evidence that every crate's `shape.md` is
current — the installed binary still renders the old five-row template
throughout this slice's own Phase 7, gate included. **Planned:** after this slice's own Phase 7 gate passes, and before the two
branches squash onto `main`, run `cargo run -p cargo-lid-rs -- shape` by
hand — the branch's own build, not the installed hook binary — and commit
every crate's regenerated `docs/intent/shape.md` as its own `docs:` commit.

**Three claims, not two, become false.** Two enumerate the fixed order of
rules by name; a third, not previously named as at risk, enumerates the
finding variants a shared line format covers by name. All three are
Phase 8 renames, per the phase's own convention (`#[deprecated]` alias to
the new name, no chains) applied at Phase 2 — the same timing the pinned-leaf
amendment's own rename used, because here too the rename *is* the claim
derivation, not a later cascade. **Checked first: neither this document's
one existing alias (`spec.rs:514`, `TheSliceTableFollowsTheFindingDocument
AfterABlankLine` → `ThePinnedTableFollowsTheSliceTableAfterABlankLine`) nor
any other entry in `spec.rs` is already an alias of any of the three** —
`grep -n deprecated cargo-lid-rs/src/shape_report/spec.rs` finds exactly the
one line just named, unrelated to all three.

| Claim | States today | Why P falsifies it | Proposed new name (Phase 2's to word) |
|---|---|---|---|
| `FindingsSortFirstByRule` (`spec.rs:295-299`) | The rule order is `A`, then `B`, then `V`, then `unparsable`, then `unreachable`. | `Finding::RuleP` now sorts between `RuleB` and `RuleV` (`parts_of`'s new `rank`, above); the stated order omits it and is therefore not the order `sorted` produces. | `FindingsSortFirstByRuleIncludingRuleP` |
| `TheCountTableHasOneRowPerRuleInAFixedOrder` (`spec.rs:363-369`) | The table has one row for each of `A`, `B`, `V`, `unparsable` and `unreachable`, in that order. | `document_for`'s template gains a sixth row, `P`, between `B` and `V` (above); the stated row set is now short one row. | `TheCountTableHasOneRowPerRuleInAFixedOrderIncludingRuleP` |
| `AFindingsLineIsItsRuleFileItemAndSaw` (`spec.rs:320-325`) | A finding that names a function or module renders as `` <rule> `<file>` `<item>` — <saw> ``, its `<rule>` being `A`, `B`, `V` or `unreachable`. | `Finding::RuleP` also names a function and renders through the same `line_for` (above); its own test, `a_findings_line_is_its_rule_file_item_and_saw` (`mod.rs:1611-1626`), samples four fixed cases via helper constructors rather than matching `Finding` exhaustively, so it stays green without ever exercising the fifth variant the claim's own wording now omits. | `AFindingsLineIsItsRuleFileItemAndSawIncludingRuleP` |

**Why the third claim, not just the two `lid-rs-shape/src/lld.md` named.**
That document's own "Existing gated claims" paragraph
(`lid-rs-shape/src/lld.md:1088-1094`) names only `FindingsSortFirstByRule`
and `TheCountTableHasOneRowPerRuleInAFixedOrder` as the two claims of this
*different* slice that its own change makes false — read literally, both
are about *tables* (the sort order and the count table), and
`AFindingsLineIsItsRuleFileItemAndSaw` is about a single rendered line, easy
to overlook because `line_for`'s own body needs no edit at all (above). But
the claim's own wording is a closed enumeration exactly like the other two's,
and `grep`-verifying its test (above) confirms the closed set is asserted
without being exhaustively checked — the same shape of gap
"Corrections miss the Decisions table" (this workspace's own recorded
lesson) warns about, here in a claim's own doc comment rather than a table.

**New claims proposed for Phase 2** (wording not binding):

- `EachCountIsTheNumberOfFindingsUnderItsRule` (`spec.rs:279-285`) is
  **unchanged, not renamed.** Its own wording is already generic — "each
  field of the `Counts`... shall be the number of that outcome's findings
  under the field's own rule" — naming no field by name except the
  `Unreachable`/`unparsable` carve-out, so `p`'s own tally is already
  covered by the existing statement. Phase 5 adds `Finding::RuleP` values to
  its existing fixture at `mod.rs:1507-1509` (`counted`'s own
  `a_different_count_under_every_rule...`-style test, "so no two fields can
  be swapped unseen"), the same normal widening
  `AMalformedConfigurationRefusesTheRun` (Claims this change makes false,
  above) already took for a different malformed case. **The fixture's own
  `p` value must be distinct from every other field's value, and at least
  2.** Distinct, for the reason the fixture's own comment already gives for
  its other five values: a mutant that writes `counted`'s `RuleP` arm to the
  wrong field (say `v`'s, not `p`'s) is caught only when the two fields'
  expected counts differ. Nonzero, because folding `Finding::RuleP { .. } =>
  Counts { p: counts.p + 1, ..counts }` zero times and folding the mutant
  `counts.p * 1` zero times both leave `p` at `Counts::default()`'s `0` —
  indistinguishable, and vacuous besides, since no `RuleP` finding would be
  in the fixture at all. `1` is already `a`'s own value in this fixture, so
  the smallest value meeting both constraints — distinct from `1`, `2`,
  `3`, `4` and `5`, and nonzero — is `6`; PO ruling: at least `2` as the
  floor, since Phase 5 is free to renumber all six fields' values instead of
  only adding a sixth (Mutation scope, below, on the `*` mutant this catches).
- The three renamed claims' own new wording, naming the six-row / six-way
  order `A`, `B`, `P`, `V`, `unparsable`, `unreachable` in place of the five
  named today, and, for the line-format claim, listing `P` beside `A`, `B`,
  `V` and `unreachable` among the variants a shared line format covers.
- No claim for `relative_to`'s or `named`'s own new arms beyond the above:
  neither is newly citable by a claim's own doc-linked wording (Shape,
  above, on why `parts_of` and `relative_to` stay uncited by name), and
  `named` is test-only.

**Mutation scope: the same reasoning `lid-rs-shape`'s own amendment already
worked out for these same four functions, now that their arms are real
rather than `todo!()` — except `counted`'s own arithmetic, which is a new
candidate and not covered by that reasoning.** `lid-rs-shape/src/lld.md`'s
"What actually happens to a mutant on an already-`todo!()` arm" (above)
reasoned through exactly `relative_to`, `counted` and `parts_of` (and this
crate's own analogue, `under`, standing in for `named` there), for the
**whole-function-replacement** mutant each of them gets. Making an arm real
changes nothing about *that* part of the reasoning, because it turns on each
function's **return type**, not on whether its body is real: `relative_to`
still returns `Finding` and `parts_of` still returns the private
`Parts<'_>`, neither implementing `Default`, so cargo-mutants'
whole-function-replacement candidate for each is still `Unviable` and each
group still passes vacuously (`AVacuousGroupDoesNotFailTheGate`,
`mutants.rs:514-521`) — proving nothing about the new arm specifically,
exactly as before. `named` remains `#[cfg(test)]` and is never a mutation
target. `document_for`'s own whole-function mutant (`String` implements
`Default`) was already viable and already caught by its own existing
validators before this change; the renamed `TheCountTableHasOneRowPerRuleIn
AFixedOrderIncludingRuleP`'s wider, six-row fixture keeps catching the
identical mutant afterward.

**`counted` is different: its new arm's own body, not just the function's
whole-body replacement, is a mutation target.** `counted`'s
whole-function mutant (`Counts` derives `Default`, so it is viable) is
still killed by `EachCountIsTheNumberOfFindingsUnderItsRule`'s own
validator regardless of this arm, as before. But `Finding::RuleP { .. } =>
Counts { p: counts.p + 1, ..counts }` is new *code*, not a new arm alone —
"Check 12 cannot see a new match arm" (this workspace's own recorded
finding) is about cargo-mutants' inability to generate a mutant for a
*deleted* or *missing* arm, never about the arithmetic a *present* arm's
own body performs, which cargo-mutants mutates like any other expression:
`counts.p + 1` gives at least the candidates `counts.p - 1` and `counts.p *
1`, both new, because this expression did not exist before this change.
Both are killed by the same widened `EachCountIsTheNumberOfFindingsUnderIts
Rule` fixture (Decide, below, on why that fixture's own `p` value must be
distinct and at least 2) — a `-` mutant folded from `Counts::default()`
underflows `usize` and panics (caught, as any panic fails the test), and a
`*` mutant folds to a constant `0` regardless of how many `Finding::RuleP`
values are folded (caught whenever the fixture's expected `p` is nonzero,
which the same fixture already must be).

**Rebase before Phase 7, and its one cost.** The same standing practice
`lid-rs-shape/src/lld.md`'s own "Mutation scope while the cascade's
`todo!()` arms are unreplaced" already names (`lid-rs-shape/src/
lld.md:1113-1116`) — `mutation_scope = "diff"` is a two-dot `git diff main`,
so the branch is rebased onto `main` immediately before this slice's own
Phase 7, or the run over-scopes to whatever `main` moved on top of. Because
`lld/lid-rs-shape--rule-p` has not yet landed on `main` at that point (Phases,
below — the two branches squash together, once), this slice's own two-dot
diff still carries that branch's own rule-P code (`verdict::attribute_named`,
`marked_flow`, `violations::rule_p`) alongside this slice's four leaves —
`cargo lid-rs mutants` re-mutates it too. That code already carries its own
validators (`lid-rs-shape/src/spec.rs`'s ten rule-P claims), so this costs
this slice's own Phase 7 run time, not correctness — the same distinction
`lid-rs-shape/src/lld.md`'s own paragraph already draws for the reverse
direction (its Phase 7 re-mutating this slice's then-`todo!()` arms).

**Phases.** 1 (this amendment) → 2 (**`spec.rs` only**: the three renames
above; no fixture, no other new claim) → **hand `cascade:` commit, before
Phase 3** (`Counts.p: usize`, plus `p: 0` in `mod.rs`'s three full `Counts
{ .. }` literals at `:1507`, `:1681` and `:1706` — the "`counted`" bullet,
above) → 3 (skeleton: nothing left to skeleton that the cascade above did
not already land — `cargo check --all-targets` passes from the cascade
alone; `document_for`'s own body and the four `todo!()` arms are both
**untouched**, still five rows and still panicking) → 5 (failing-first
tests: rename the three validators to match the renamed claims (check 14),
each gaining a `rule_p(file, function, saw)` fixture case mirroring
`rule_b`'s; widen `EachCountIsTheNumberOfFindingsUnderItsRule`'s fixture per
the vacuity requirement above; **also** update three further, unrelated
tests' own byte-exact literals to the six-row table — `finding_lines_follow
_the_table_in_sorted_order` (`mod.rs:~1709-1724`), `each_crates_document_is
_its_document_text` (`:~1836-1849`) and `the_pinned_table_follows_the_slice
_table_after_a_blank_line` (`:~2304-2327`) — each already asserting a full
document's bytes for an unrelated claim that does not itself change; **also**
add the same one line to this slice's own four document constants
(`EMPTY_DOCUMENT_OF_CLEAN`, `REPORTED_DOCUMENT_OF_CLEAN`,
`DOCUMENT_OF_DIRTY_UNDER_WARN`, `DOCUMENT_OF_DIRTY_UNDER_DENY`, above);
confirm every one of the eleven red against the still-five-row `document_for`
and the still-`todo!()` arms, a panic counting as red exactly as it does
under `lid-rs-shape`'s own Phase 5, above. **The seven collateral fixtures
(three tests plus four constants) stay red through Phase 6 and into Phase
7's own gate**, not because their own claim is wrong, but because
`document_for` does not yet render what they now assert — named here so
Phase 7 does not read that redness as a regression) →
7 (implement the four leaves — `relative_to`, `counted`, `parts_of`,
`named` — **and**, the same phase's own Phase 6 work, widen `document_for`'s
literal template to six rows, turning the seven collateral fixtures green
alongside the renamed validators' own; then, after this seat writes that
template and before its stop starts the gate, the main session lands the
`empty_shape_document` hand `cascade:` commit (above); then the gate runs,
mutants included (Mutation scope, above)). Separately, once that gate
passes and before the two branches squash onto `main`: the `docs:` commit
regenerating every crate's `shape.md` with the branch's own binary (above).
No Phase 4: every changed item is a body edit to an existing leaf, not a
new multi-layer call chain.

## Shape

**Every item below is `pub`, matching every item this module's claims already
cite** — `config_of`, `crates_of`, `outcome_of`, `counts_of`, `sorted`,
`line_for`, `document_path`, `document_for`, `write_document`, `report` and
`run` are all `pub` today, and every new item a new claim's doc comment
doc-links directly is `pub` for the same reason: a claim's own sentence must
resolve as an intra-doc link, which needs the item public. A helper no claim
doc-links directly may stay private while still carrying `#[implements]` for
traceability — the existing, unchanged `parts_of` and `key_of` are exactly
that today, and this change adds no new helper of that shape beyond the
small, private `Level`-to-lowercase-`&str` step `slice_table_text` owns
(Decisions: "The Level column's rendering"), which no claim doc-links either.

| Item | Role |
|---|---|
| `cargo_lid_rs::shape_report` | This slice's module: the workspace's `shape` configuration, the walk over every library member, and the two documents each crate gets — one printed run, one written file. |
| `cargo_lid_rs::shape_report::Level` | `Warn` or `Deny` — the two recognised spellings of `shape.level`, and no third. |
| `cargo_lid_rs::shape_report::Config` | The five `shape` settings, each already resolved to its default: `level: Level`, `allow_macros: Vec<String>`, `dispatch_arms: usize`, `wrappers: Vec<String>`, and — new — `slices: BTreeMap<String, Level>`, a slice name's own entry read only where `slices` names it, keyed exactly as `layout` spells that slice (Configuration, above). |
| `config_of(project) -> Result<Config, ShapeReportError>` | **Signature unchanged.** Reads `[workspace.metadata.lid_rs.shape]` through `Project::setting_node("shape")`, applies README's default to each key the table or the whole table omits, and refuses naming the key and the value as written for any of the five malformed cases (Behaviour: "Configuration") — new: a `slices` entry naming no slice of the workspace is also refused, naming it, checked against `workspace_slice_names` (below). |
| `cargo_lid_rs::shape_report::Crate` | Unchanged: one library member: its `name: String` and its manifest directory `root: PathBuf`, the pair `crates_of` answers for each. |
| `crates_of(project) -> Vec<Crate>` | Unchanged: `Project::library_members()`, each paired with `Project::member_dir_named`'s answer via `filter_map`, dropping a name with no match (which cannot arise) — the population, in `library_members()`'s own order. |
| `cargo_lid_rs::shape_report::Outcome` | **Widening, once Phase 3 lands (was: unchanged, at the `slices` amendment).** Old cell: "One crate's findings, all workspace-relative: `classify`'s own gap findings and `check`'s rule findings, together — still `findings: Vec<Finding>`, not a per-finding `Attributed` wrapper." New: gains `pinned: Vec<PathBuf>`, one entry per pinned leaf (Burn-down: "shape.md counts and reports a pinned leaf," above), rebased relative to the root exactly as a finding's file is. |
| `outcome_of(project, config, member, root) -> Outcome` | **Signature unchanged; body widening, once Phase 3 lands.** Old cell: "Runs `classify`, `signatures`, `layout::slice_mod_files` and `check` for one crate root, and rewrites every finding's file relative to `root`, unchanged where it does not lie under it — exactly as before this change. Attribution is computed afterward, from the `Outcome` this answers, never inside it." New: additionally keeps `classification` alive one statement longer, filters `classification.shapes` by the new `is_pinned` (below), and rebases each such file the same way. `outcome_of`'s own body only calls `is_pinned`; it carries none of the predicate's five claims itself, so its five existing validators stay green unchanged. |
| `is_pinned(shape: &Shape, slice_mods: &[PathBuf]) -> bool` | New, once Phase 3 lands: `shape.public && !shape.flow && shape.marked_leaf && slice_mods.contains(&shape.file)` — rule B's own `violating` predicate (`lid-rs-shape/src/violations.rs:62`) with the mark's polarity flipped, not its complement: the same three conjuncts, `!shape.marked_leaf` read as `shape.marked_leaf`. Carries all five predicate claims — the positive case and its four negative companions, one per conjunct (Burn-down, above). |
| `cargo_lid_rs::shape_report::Counts` | **Widening, by a hand `cascade:` commit before this slice's own Phase 3 (was: unchanged).** Old cell: "Unchanged." New: gains `p: usize`, Rule P's own tally, declared between `a`/`b` and `v` — README's own check-number order (Amendment: "rule P's four `todo!()` arms get real bodies," above). Still derives `Default`. Landed before Phase 3, not by it: a type-level interface change, the same shape as `Finding::RuleP` itself, needed by nothing this slice's own Phase 3 skeletons (no function signature changes shape). |
| `counts_of(outcome) -> Counts` | Unchanged. Its own signature and body do not change; only the private `counted` it folds with widens (Amendment, above). |
| `sorted(outcome) -> Outcome` | **Body widening, once Phase 3 lands (was: unchanged).** Old cell: "Unchanged." New: its literal build, `Outcome { findings }` (`mod.rs:393`), must carry `pinned` through unchanged as well. `report` runs every outcome through `sorted` (`mod.rs:665`) before either table is built, and `Outcome { findings, pinned: Vec::new() }` compiles just as cleanly as `Outcome { findings, pinned }` — the compiler cannot tell the two apart, only the new report-level end-to-end claim (Burn-down, above) can. |
| `line_for(finding) -> String` | Unchanged. |
| `document_path(crate_root) -> PathBuf` | Unchanged. |
| `document_for(name, counts, outcome) -> String` | **Signature unchanged; body widening, once this slice's own Phase 7 lands — unchanged through Phases 3 and 5.** Old cell: "**Unchanged — not widened.** The literal header, `counts`' five-row table, then — only when `outcome` holds a finding — a blank line and `sorted(outcome)`'s lines, each prefixed `- `. Exactly one trailing newline. Still the whole of what this function renders." New: the literal template gains a sixth row, `\| P \| {} \|`, between `B`'s row and `V`'s, interpolating `counts.p` (Amendment: "rule P's four `todo!()` arms get real bodies," above) — still the same three-argument signature, still the whole of what this function renders, four of its five existing claims still true unreworded (only `TheCountTableHasOneRowPerRuleInAFixedOrder` is renamed, same section). Its own body is untouched at Phase 3 — `Counts.p` lands by a hand cascade before Phase 3 instead (this table's own `Counts` row, above) — so the renamed `TheCountTableHasOneRowPerRuleInAFixedOrderIncludingRuleP`'s six-row fixture is red from Phase 5 until this Phase 7 body change lands. |
| `write_document(crate_root, text) -> Result<(), ShapeReportError>` | Unchanged: writes whatever text it is handed — `document_text`'s output now, in place of `document_for`'s directly (below) — at the crate's `docs/intent/shape.md`. |
| ~~`exit_status(level, outcomes) -> Result<(), String>`~~ | **Deleted at Phase 6**, along with its private `status_for` (`mod.rs:380-391`), once `shape_status` supersedes it and nothing else cites either (Decisions: "`exit_status`/`status_for` are deleted, not kept as an unused-but-correct pair"). Not part of this slice's Shape once deleted; listed here only to mark its removal. |
| `slice_of(project, crate_root, root, finding) -> Option<String>` | **Body widening, once Phase 3 lands (was: new, at the `slices` amendment).** Old cell: "reconstructs `finding`'s absolute file as `root.join(parts_of(finding).file)` and answers `layout::slice_owning(project, crate_root, &that)` (Behaviour: "Attribution"). The six-case ownership rule itself is `layout`'s own claim, not restated here." New: restated as `slice_of_file(project, crate_root, root, parts_of(finding).file)` — the reconstruction moves to the new leaf below, shared by a finding and a pinned leaf alike. |
| `slice_of_file(project, crate_root, root, file: &Path) -> Option<String>` | New, once Phase 3 lands: `layout::slice_owning(project, crate_root, &root.join(file))` — the one line `slice_of` used to do inline, now shared with pinned-leaf attribution (Burn-down, above). Cites `slice_of`'s own attribution claim (unchanged) *and* `SliceRow.pinned`'s tally rule and the report-level end-to-end pinned-count claim (below): a mutant here that misattributes a pinned leaf breaks no finding-attribution validator, only those two, so check 12 needs both cited to plan against it. |
| `cargo_lid_rs::shape_report::SliceRow` | **Widening, once Phase 3 lands (was: new, at the `slices` amendment).** Old cell: "one row of the per-slice table — `slice: String`, `level: Level` (the effective level), `count: usize`." New: gains `pinned: usize`, the number of the row's slice's pinned leaves — read only by the new second table (below), never by `slice_table_text`. |
| `slice_table_of(project, config, crate_root, root, outcome) -> Vec<SliceRow>` | **Signature unchanged; body widening, once Phase 3 lands.** Old cell: "the row-set union — `layout::slices_of(project, crate_root)` (this crate's own, zero included) plus every distinct `Some` answer `slice_of` gives across `outcome.findings` — each named once, its `count` the number of `outcome.findings` `slice_of` attributes to it, its `level` `config.slices.get(name).copied().unwrap_or(config.level)`, sorted by name (Decisions: "The per-slice table's row set")." New: additionally folds `outcome.pinned` through the identical union and attribution, populating each row's `pinned` field the same way `count` is populated. |
| `unattributed_count(project, crate_root, root, outcome) -> usize` | Unchanged — scoped to findings; no pinned counterpart is needed (Burn-down: "No `(no slice)` row in the pinned table," above). |
| `workspace_slice_names(project) -> BTreeSet<String>` | New: the union of `layout::slices_of(project, &crate.root)` over every `crates_of(project)` — the registry `config_of`'s unknown-`slices`-name refusal checks against (Decisions: "The unknown-slice-name check's registry"). |
| `slice_table_text(rows, workspace_level, unattributed) -> String` | **Unchanged — not widened, once Phase 3 lands.** The per-slice table's own bytes alone — the header and separator row, one row per `SliceRow` in `rows` (already sorted), each `level` spelled lowercase (a small private `Level -> &'static str` step this function owns, never `Level`'s `Debug`), then, only when `unattributed > 0`, a final `(no slice)` row at `workspace_level`, spelled the same way — ending in exactly one trailing newline, with no leading blank line (Behaviour: "The document"). This change adds no fourth cell to it (Decisions: "Pinned-leaf count: a second table or a fourth column"). |
| `pinned_table_text(rows: &[SliceRow]) -> String` | New, once Phase 3 lands: the second table's bytes alone — the header and separator row, then one `| <slice> | <p> |` row per `SliceRow` in `rows`, in the order given, `<p>` its `pinned` field — ending in exactly one trailing newline, no `(no slice)` row (Burn-down, above). Cites its own row/header-shape claim alone. |
| `document_text(name, counts, outcome, rows, workspace_level, unattributed) -> String` | **Signature unchanged; body widening, once Phase 3 lands.** Old cell: "the whole file `write_document` is handed — `document_for(name, counts, outcome)`'s unchanged output, a separating blank line, then `slice_table_text(rows, workspace_level, unattributed)`'s — still ending in exactly one trailing newline overall." New: appends one more blank line and `pinned_table_text(rows)`'s output after `slice_table_text`'s, itself called exactly as it is today. |
| `shape_status(workspace_level, rows, unattributed_total) -> Result<(), ShapeReportError>` | New: the run's real pass/fail, superseding `exit_status`. `rows` is every crate's `slice_table_of` output, flattened (the same slice name may repeat across crates; counts sum, names de-duplicate). `Ok(())` unless some row's `level` is `Level::Deny` with `count > 0`, or `unattributed_total > 0` under a `Level::Deny` workspace level; otherwise a refusal naming the total denying count and each denying slice with a finding, in sorted order, `(no slice)` included where it applies (Behaviour: "Exit status"). |
| `report(project) -> Result<(), ShapeReportError>` | **Signature unchanged (at this amendment).** Resolves `Project::root()` once, propagating its `Err`; `config_of`, `crates_of`, an `Outcome` per crate — all exactly as before; prints every finding exactly as before; for each crate, computes `slice_table_of` and `unattributed_count`, writes `document_text`'s output via `write_document` regardless of what the run will answer; then answers `shape_status`'s answer over the workspace `level`, every crate's `slice_table_of` flattened, and the summed `unattributed_count` — in place of calling `exit_status` last. Takes an already-loaded `Project`, so a fixture drives it with no subprocess spawned. |
| `run(args) -> Result<(), ShapeReportError>` | Unchanged: the entry point rejects any argument by name, loads the project, and calls `report`. |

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
- `cargo-lid-rs/src/layout/mod.rs:607` (`slices_of`), `:668` (`slice_owning`)
  — the two doors Behaviour's "Attribution" section is built on, landed
  0.3.28; `slice_owning`'s own claims (`layout/spec.rs:298-333`) are what
  prove the four-case ownership rule, not restated by this slice.
- `cargo-lid-rs/src/layout/lld.md` lines 499–686, "The slice owning a file,
  and every slice a crate holds — shape_report's join door" — the section
  that names this slice by name, states the two-spellings fact (lines
  548–560) and the workspace-not-crate-local fact (lines 578–587) this LLD's
  Configuration and Attribution sections both read from directly.
- `cargo-lid-rs/src/phase/policy.rs` — `own_table`: Phases 3 and 4 may edit
  `src/lib.rs`.
- `lid-rs/src/graph/mod.rs` — `write_trace_document`, `trace_is_stale`: the
  analogous per-crate committed document.
- `lid-rs/src/trace/mod.rs` — `DOCUMENT`, `document_path`, `sections`: where
  a crate's own generated document sits relative to its root, and why its
  rows are sorted before rendering.
