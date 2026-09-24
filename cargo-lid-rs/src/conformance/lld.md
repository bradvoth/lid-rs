# conformance — `cargo lid-rs conform` runs check 20 (S2) over the workspace

## Context

Burn-down 4.2, part C of four (part A landed at `d81e59b`; part D is named
out of scope below; part B — S1 — is a second change, split from this one,
below). README §4.7 (`README.md:862-872`) states two Tier 1 checks that read
a claim's own content against the shape pass's signatures:

- **S1 — Return shape contradicts the verb** (check 19): "An implementer's
  return type matches none of the verb's templates." **Not this slice** —
  Decision "SPLIT," below.
- **S2 — Trigger absent from the entry** (check 20): "For a claim with a
  trigger or condition clause, no implementer has the linked noun in its
  parameter types." **This slice.** **Superseded 2026-09-24 (step 5, change
  B):** README's own text now reads the actor/subject split this slice's
  change B implements (`:872`); the quote above is Part A/B/C's own original
  reading, kept for the record, not the current target.

Both need `lid_rs_shape::signatures()`, discharged by slice 18
(`lid-rs/src/outcome/lld.md:558-564`). This slice builds `run`, the config
reader, the dump/parse, the crate-scope filter, the join, S2, and
`conform_status` — everything S1 will need except the recursive `syn`
matcher itself, which is `lld/conformance--s1`'s own change (Deferred,
below). `conform` reports **S2 findings and unjoinable edges only** until
that change lands; it never claims to check S1.

**What Part A transports.** `claim_dump_line` (`lid-rs/src/graph/mod.rs
:221-237`) formats `LID-DUMP\tCLAIM\t{name}\t{verb}\t{trigger}\t{template}...`
from `verb`/`trigger`/`templates` alone — **`object`/`owner` are not on the
line** (`lid-rs/src/claim/mod.rs:69-74` carries them; `lid-rs/src/graph/
lld.md:649-660` scopes the cut to conformance's own inputs). This slice reads
only `name` and `trigger` off that line — `verb` and the variable-width
`template` fields are S1's own inputs, not read or stored here (Decision,
"`ClaimRow` carries only `name`/`trigger`"). `{object}`/`{owner}`'s own wildcard
reading is S1's own concern (its worked failure, `-> Option<Account>` vs
*reject*, is a `Result`-vs-`Option` mismatch) and moves out with it.

**Superseded 2026-09-24 (step 5, change B).** `lid-rs/src/graph/lld.md`'s own
"Step 5 of the three-role decision, change A" widened the line above to
`LID-DUMP\tCLAIM\t{name}\t{verb}\t{trigger}\t{actor}\t{subject}\t{template}...`
— `actor` and `subject`, the operation link and the noun link the owner's
three-role decision (`lid-rs-macros/src/claim/lld.md`, "Three roles: actor,
subject, object") already splits every claim's head into, join the line at
fixed positions 3 and 4, `trigger` kept at position 2 for this slice's own
sake (change A's own "Why insert after `trigger`, not replace it or trail
it"). **This document is change B**: it reads `actor`/`subject` instead of
`trigger`, below ("Amendment 2026-09-24 (step 5, change B)"). `verb` and the
variable-width `template` fields remain unread here — still S1's own inputs.

**PO rulings taken before this document:**

1. **B and C are one slice** — `shape_report` owns its `Config`/`Level`
   end-to-end (`cargo-lid-rs/src/shape_report/mod.rs:16-40`).
2. **The join runs in `cargo-lid-rs`**, never inside `intent_graph!()`
   (`README.md:566-578`).
3. **Claim data comes from the dump**, never `trace.md` (`lid-rs/src/graph/
   lld.md:658-663`).
4. **The level**: `[workspace.metadata.lid_rs.conformance] level =
   "warn"|"deny"`, absent = warn, mirroring `shape_report`'s reader. No
   `.conformance` table exists today (`Cargo.toml:42-68`). Per-slice levels
   are out of scope (Decision, below).
5. **Part D** (a `Step::Conform` in `phase-check 3`) is the `phase` slice's
   own later change, out of scope.
6. **SPLIT: S1 is a second change, `lld/conformance--s1`, not this slice** —
   Decision "SPLIT," below.

**Amendment 2026-09-24 (step 5, change B) — PO rulings for this change:**

1. **One check 20, two halves.** S2-op (the actor) and S2-noun (the subject)
   print distinct lines and share one total and one `conformance.level`
   (README `:872`; wording settled below, "S2-op and S2-noun: two lines, one
   total").
2. **S2-op is matched by exact path**, never a last segment: a leading
   `crate::` roots at the claim's own crate, a `method@` actor's own type
   segment is dropped by convention (no mark kind on the dump line to read),
   and a `derive@`/`macro@` actor — naming a re-export no citing edge is ever
   registered under — is told apart from a real miss by a purely structural
   fact already in the dump: whether *any* of the claim's own citing edges
   lie in its own crate at all (below, "S2-op: matching the normalised actor").
3. **S2-noun reads the actor's own signature** via the landed `join_for`,
   falling back to the landed uniquely-joined-implementer search only where
   the claim names no actor (below, "S2-noun: reading the actor's own
   signature").
4. **The function-name disjunct is retired**, subsumed by S2-op.
5. **`trigger` is no longer read here.** `ClaimRow` drops it; `claim_row_in`'s
   guard is widened to reject a pre-change-A line too short to carry
   `actor`/`subject` — a genuinely two-or-more-template pre-change-A line is
   the same width and is out of scope by architecture instead (Decision, "A
   cross-version dump is out of scope," below).
6. **The companion-edge gap, the ambiguous `layout` joins, and S1 are
   deferred**, not designed here (Deferred, below).
7. **Every claim `spec.rs` carries is disposed of by name** — unchanged,
   renamed, retired, or new (below, "Per-claim disposition").
8. **Phase 3 empties only new leaves to `todo!()`**; a modified existing body
   is kept until its new validators are confirmed red against it, the same
   convention `lid-rs/src/graph/lld.md`'s own change A uses for
   `claim_dump_line`. `conform` is absent from every `cargo-lid-rs/src/phase/`
   file (`grep -rn conform cargo-lid-rs/src/phase/` — confirmed empty), so it
   is on no phase check's own path and emptying a leaf here cannot redden a
   check the gate already runs.

**Governing constraint: this slice must be shape-clean from birth, and rule A
fires on private leaves too.** This is a **new** slice; `cargo-lid-rs/docs/
intent/shape.md`'s baseline for a directory `cargo-lid-rs/src/conformance/`
that does not exist yet is 0 findings for A, B and V alike — the committed
document's per-slice model has no row for a slice it has never seen, and
`phase::mod.rs`'s `Step::ShapeCounts` refuses any rise over the committed
count (`ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap`,
`ASlicesFreeCountRisingFromTheCommittedMapIsARise`-shaped reasoning applied
to shape counts the same way it is to free marks). **Rule A does not check
visibility at all**: `rule_a(shape, dispatch_arms) = !shape.flow &&
shape.dispatch_arity >= dispatch_arms` (`lid-rs-shape/src/violations.rs
:34-42`) — no `shape.public` term anywhere in it. `cargo-lid-rs/docs/intent/
shape.md:98-104` already lists private functions as Rule A findings today —
`shape_report::level_of` and `shape_report::table_of`, both `fn` (not
`pub fn`), both "routing among 3 kinds as a leaf under F3" — which is exactly
why this document does not copy their shape (Decision, "Every 3+-way
decision is a flow dispatcher"). **PO ruling: design to zero findings; no
baseline exemption is proposed.** Consequently: **`cargo lid-rs shape` over
the whole tree is added as a Phase 3 and Phase 4 exit check** (Shape,
"Phase plan," below) — the same self-verification `cargo lid-rs lld-check`
already is for this document, run against the code once it exists, so a
mistake in this document's own reasoning is caught before Phase 5 rather
than at the gate.

## The shape-cleanliness design, and its crux

Three rules govern every function below (`README.md:530-560`, `lid-rs-shape/
src/rule.rs`, `lid-rs-shape/src/violations.rs`):

- **Rule A** (any function, public or private): a **leaf** (one that fails
  any of F1–F6) whose one decision structure routes among `dispatch_arms`
  (3, `Cargo.toml:51`-equivalent workspace setting) or more kinds is a
  finding. **A flow function is exempt regardless of its own arm count** —
  rule A's own guard is `!shape.flow`.
- **Rule B** (public only): a public **leaf** in this module is a finding
  unless `#[leaf]`. `run` is this module's only public item.
- **Rule V** (flow only): a **flow** function's parameters, and — only when
  the return is written `Result<T, _>` — its `T`, must not be `String`,
  `&str`, `bool`, an integer, a float, or `char` after unwrapping `&`,
  `&mut`, `Option`, `Result`, `Vec`, `Box`, `Arc` (`violations.rs:88-109`,
  `tested_name`). **A bare, non-`Result` return is never checked at all** —
  `ok_type` answers `None` for anything whose outer written type is not
  literally `Result` (`violations.rs:114-118`), so `denied_ok_type` never
  fires on it. Leaves are exempt from V entirely — its own doc comment:
  "Flow functions only... a leaf's signature is not its subject."

**The design rule this document applies everywhere**: a decision with three
or more outcomes is written as a **flow dispatcher** — one `match`, each arm
*exactly* one call, each call's own argument a bare path, a field access, a
reference to one, or a zero-argument accessor chain (F3, `rule.rs
:127-165`) — which delegates the real work to named, separately-claimed
leaves and, by satisfying F1–F6, is **flow** and therefore exempt from rule
A regardless of its arm count. A decision with at most two outcomes may
remain an ordinary private leaf (dispatch_arity ≤ 2 never reaches
`dispatch_arms`). Composition over a collection (iterate, filter, fold) is
written with the real per-item decision **already delegated** to a named
leaf called from inside the loop — the loop itself writes no top-level
`match`/`if` of 3+ arms, so it never contributes to `dispatch_arity`, which
is computed only over a function's own top-level statements
(`rule.rs:275-283`, `routed_arms`) and never descends into a closure.

**Two traps this design works around, found by tracing `rule.rs`/
`violations.rs` directly, not by inspection alone:**

1. **A value built by a nested call is never an admitted argument.**
   `is_admitted_argument` (`rule.rs:159-165`) accepts a path, a field access,
   a reference to one, or a *zero-argument* method call on an admitted
   receiver — never a general `Call`. `Ok(Level::Warn)` is admitted (its
   argument is the bare path `Level::Warn`); `Ok(Map::new())` is not (its
   argument is the call `Map::new()`). Every dispatcher arm below is
   written to pass only what the match already bound, by reference where
   needed, never a fresh construction.
2. **A bare, unparenthesised enum path is not "a call," so it cannot be a
   dispatcher arm.** `is_call` (`rule.rs:44-47`) admits `Call`, `MethodCall`,
   `Macro` — a unit variant written without parens (`Join::Zero`) is
   `Expr::Path`, and an arm that bare fails F2's "every arm is a single
   call." This is a fact about the checker, not a lever: a construct is
   never chosen *because* it flips a classification (Decision, "No
   classifier-steering," below). Where a function's real job is a genuine
   ≥3-way decision, this document writes it as a **named flow dispatcher**
   whose every arm calls a small leaf on a value the match already bound —
   `join_outcome`, below, is exactly this (S1's own change adds two more,
   `type_matches` and `parsed_verdict`, to the same rule — Deferred), and
   none hides its decision inside a fold's closure either (confirmed
   function by function as each is introduced). Where a function's real job
   is a small, self-contained computation — a two-way guard, a boolean built
   from `||`/comparisons, a struct literal — a bare-path or literal arm is
   simply what that computation looks like written plainly, and the leaf
   classification it earns is a description of the code, not a choice made
   about the checker.
3. **Any function, however trivial, that happens to satisfy F1–F6 becomes
   flow — including a one-line wrapper never intended as a "dispatcher."**
   `many_join(count: usize)` — a single-statement `Join::Many(count)` — is a
   perfectly admitted tail call and so is flow, and flow makes its `usize`
   parameter a rule V finding. The fix used throughout is: **give such
   wrappers a domain-typed parameter** (the slice or struct the caller
   already holds, e.g. `many_join(matches: &[&Signature])`, computing
   `.len()` internally) rather than a pre-extracted primitive — the
   function stays flow, but nothing in its signature is denied.

### The crux: `run`, the sole public item

`run` must be `pub` (`dispatch` calls it from `lib.rs`) and, being public,
must be either flow or `#[leaf]`. `shape_report::run`'s own body —
`no_arguments(args)?; report(&Project::load()?)` — is **already a Rule B
finding today** (`cargo-lid-rs/docs/intent/shape.md:304`, "a leaf under
F3"): `report(&Project::load()?)`'s argument is `&Project::load()?`, a
reference to a call, not to a path — `is_admitted_argument` rejects it, F3
fails, the function is a leaf, and nothing marks it `#[leaf]`. Copying this
shape would import a pre-existing, ungated defect into a slice whose
baseline is 0.

**Fix, and the one this document uses**: bind the intermediate value first.

```rust,ignore
pub fn run(args: &[String]) -> Result<(), String> {
    no_arguments(args)?;
    let project = Project::load()?;
    report(&project)
}
```

Now every statement is one of F1's three admitted forms (`no_arguments(args)?;`,
the `let`-call, the tail call), there is no decision structure, `&project`
is a reference to a bare path, no closure, no literal but none is written,
no macro. **Flow**, confirmed against `rule.rs`'s own fixture style: F1–F6
all answer false. Rule V then applies (flow functions only) to `args:
&[String]` and the `Ok` type `()`: `&[String]`, whitespace-stripped, is
`"&[String]"` — `unwrapped_once` (`violations.rs:139-146`) only recognises a
wrapper written as `Name<...>` (it `strip_suffix('>')` then `split_once('<')`
before checking the name against `wrappers`), and a slice's `[T]` brackets
are never that shape, so `&[String]` is tested **whole**, unwrapped, against
`DENIED` (`violations.rs:150-159`) — eighteen literal names, none of them
`"&[String]"`. `()` is likewise absent from `DENIED`. **`run(args: &[String])`
is rule-V-clean as written** — an accurate but narrow fact about today's
implementation (a slice's element type is invisible to V, not a deliberate
exemption), named again in Deferred.

**`run`'s signature is not a choice this document made.** `&[String]` is
`dispatch`'s own calling convention in `lib.rs` — every subcommand's `run`
takes the tail of `args` this same way (`shape_report::run(&args[1..])` is
the sibling this document already cites). `conformance::run` is written to
match it because a `dispatch` arm must call it, not because `&[String]`
happens to clear rule V; the clearance above is a fact discovered about an
inherited signature, checked and recorded, never a reason the signature was
picked.

`no_arguments(args: &[String]) -> Result<(), String>` mirrors `shape_report::
no_arguments`'s own two-arm match (`[] => Ok(())`, `[flag, ..] =>
Err(format!(...))`); the second arm's argument to `Err` is a macro call, not
a path, so the function is a leaf — with two arms, safely under
`dispatch_arms`, regardless.

## Behaviour

### `cargo lid-rs conform`

Takes no flag (`no_arguments`, above). Loads the project, computes `Config`,
walks every library member, prints every S2 finding and every unjoinable
edge, answers `Ok(())` or a refusal naming the total denying findings. **S1
is not run and no output claims to be S1** — this slice's own scope
(Decision "SPLIT"); `lld/conformance--s1` adds it to the same walk without
touching `run`'s own signature or behaviour otherwise. Wired up at Phase 3 —
"What lands by hand," below.

### Configuration: `[workspace.metadata.lid_rs.conformance]`

One key, read through `Project::setting_node("conformance")` — `level`,
`"warn"` when absent, `"deny"` when written, refused naming the value
otherwise; the `conformance` node present but not a table is refused naming
`conformance`. Read as a **flow dispatcher pair**, not `shape_report`'s
private `level_of`/`table_of` copied verbatim — copying them would import
their own existing Rule A findings (`shape.md:98-104` again) into a
zero-baseline slice. Each match arm below passes only a value the match
already bound (never a fresh call), so every arm is admitted and the
functions are flow:

```rust,ignore
fn table_of(node: Option<Value>) -> Result<Map<String, Value>, String> {
    match node {
        None => empty_table(),
        Some(Value::Object(table)) => Ok(table),
        Some(other) => malformed_conformance_node(&other),
    }
}

fn level_of(value: Option<&Value>) -> Result<Level, String> {
    match value {
        None => Ok(Level::Warn),
        Some(spelled) => level_spelled(spelled),
    }
}

fn level_spelled(spelled: &Value) -> Result<Level, String> {
    match spelled.as_str() {
        Some("warn") => Ok(Level::Warn),
        Some("deny") => Ok(Level::Deny),
        _ => malformed_level(spelled),
    }
}
```

`level_spelled`'s match patterns are string *literals* (`"warn"`, `"deny"`)
— patterns are `syn::Pat`, never visited by F5's literal scan (which walks
only `Expr` nodes reachable from a call's own arguments), so they cost the
function nothing. `spelled: &Value` (not `&str`) is what keeps both
functions rule-V-clean once they are flow: `Value` unwraps to nothing
`DENIED` names. `empty_table`, `malformed_conformance_node` and
`malformed_level` are ordinary private leaves (each needs a fresh call or a
`format!` inside, so each fails some rule and is a leaf) with no
decision of their own — arity 0, safe regardless.

**`aliases` is read by no code this slice ships** — `README.md:1244-1246`'s
own example, named "belongs to S1, and lands with it" by `lid-rs/src/
outcome/lld.md:567-569`; Decision "`aliases` is deferred."

`config_of(project: &Project) -> Result<Config, String>` composes
`table_of`/`level_of` into the one struct literal and cites neither's claim
again — **each claim is stated once, on the leaf that decides it; a pure
composition cites none of its own** (Decision "One claim, one deciding leaf,"
below, extending the "no dedicated unit validator" row). `config_of` carries
no claim of its own for that reason, not by oversight (Shape, "No
leaf-level claim for `config_of`," below).

### One capture per crate: `IMPL` and `CLAIM` lines, parsed together

One run of `LID_DUMP=1 cargo test -p {package} --lib -- --exact
intent_graph::registry_dump_for_tooling --nocapture`, via `Project::cargo()`
and the crate-internal `pub(crate) fn capture` (`cargo-lid-rs/src/project.rs
:206`, `:331`). **This slice does not call `mutants::dump_registry`** — its
`Registry` never carries `CLAIM` data (`parse_dump` destructures exactly
five fields and drops every `CLAIM` line, `mutants.rs:196-201`), so reusing
it would still need a second run; this slice parses both `IMPL` (five
fields) and `CLAIM` (variable width) lines itself, from the one run it
already has to make. There is no separate command-building helper in
`mutants.rs` to reuse or duplicate (`dump_registry` builds its `Command`
inline).

```rust,ignore
fn dump(project: &Project, package: &str) -> Result<String, String> { /* builds and captures the one command */ }

fn parse_dump_lines(output: &str) -> (Vec<ImplEdge>, Vec<ClaimRow>) {
    let impls = output.lines().filter_map(impl_edge_in).collect();
    let claims = output.lines().filter_map(claim_row_in).collect();
    (impls, claims)
}
```

`dump` needs a literal argument array (`["test", "-p", package, ...]`) and
so is a leaf; its own parameter `package: &str` costs nothing since V never
applies to it. **`dump` carries no claim at all** — a subprocess call has no
possible unit validator (`UnvalidatedSpecsFailTheGraphCheck`, Phase 7), and
a claim naming a behaviour nothing can validate is worse than no claim: it
fails the graph check outright. It is uncited composition, exactly like
`report`/`outcome_of` below (Decision, extending "no dedicated unit
validator"). A mutant inside it has no direct edge (`specs_for_fn` finds
none for an uncited function, `mapping.rs:65-73`), and the module/full-suite
fallback `specs_in_file` would otherwise reach for does not catch one
either — no in-process test reaches the subprocess `dump` runs. `dump` is
exempted from check 12 outright in `.cargo/mutants.toml`'s `exclude_re`
(Decision, "Measuring the subprocess composition").

`parse_dump_lines`'s tail is a tuple, never an admitted F1
form, so it too is a leaf; its two `filter_map` closures (`impl_edge_in`,
`claim_row_in`, each its own small leaf deciding *one* line's own kind by an
`if`, at most two arms) are never inspected for rule purposes because
neither is the *final* call of its own chain — `arguments_of` reads only the
outermost call's own explicit arguments (`.collect()`'s, which are none),
never a closure buried in the receiver it was chained onto. Splitting "is
this an `IMPL` line" and "is this a `CLAIM` line" into two independent
two-outcome filters, rather than one three-way classifier, is what keeps
each filter's own arity at or under two honestly, without relying on that
invisibility for anything a claim needs to assert.

`impl_edge_of`/`claim_row_of` are pure struct-literal leaves (arity 0).
`claim_row_of` read exactly two of a `CLAIM` line's fields — `name` at index
0, `trigger` at index 2 — and did not store index 1 (`verb`) or the
variable-width template fields that follow: **`ClaimRow` carries only
`name`/`trigger`** (Decision, below) — storing an unread field fails
`-D warnings`' dead-code lint the moment nothing reads it, and nothing in
this slice reads `verb` or a template. This paragraph is history as of the
amendment directly below it, kept for the record the way `lid-rs/src/graph/
lld.md` keeps its own superseded proposals.

**Amended 2026-09-24 (step 5, change B).** `ClaimRow` no longer carries
`trigger` at all — S2-op and S2-noun read `actor`/`subject` instead (below),
and nothing left in this slice reads `trigger`, so keeping the field would be
the same unread-field defect the paragraph above already refuses to create
for `verb`/`templates`. `claim_row_of(fields: &[&str]) -> ClaimRow` now reads
`fields[0]` (`name`), `fields[3]` (`actor`) and `fields[4]` (`subject`) — the
positions change A fixed them at (`lid-rs/src/graph/lld.md`, "The line: name,
verb, trigger, actor, subject, then the templates trailing") — and
`claim_row_in`'s own guard widens from `rest.len() >= 3` to `rest.len() >= 5`:
a free claim (three fields: `name`, `verb`, `trigger`, no template) or a
controlled claim with at most one template (four fields) from a tree built
before change A is now too short to carry `actor` at index 3 and `subject` at
index 4, and the widened guard rejects each by the same rule that already
rejects a malformed line today, rather than reading a stale, absent field as
empty. **A pre-change-A controlled claim with exactly two or more templates is
also five-or-more fields wide and is not caught by this guard at all** —
`claim_row_of` would read its own first template as `actor` and its second as
`subject`, silently wrong; this is not fixed by the guard, and is not fixed at
all (Decision, "A cross-version dump is out of scope," below — this workspace
never runs `conform` against a dump older than its own `Cargo.lock`, so the
case does not arise in practice, though the guard alone cannot rule it out).
`AClaimLineTooShortToCarryActorAndSubjectIsIgnored` (new, below) is the
guard's own claim, covering exactly the too-short case it does catch;
`parse_dump_lines`'s existing `ALineOfNeitherKindIsIgnored` covers a line that
never opened with `LID-DUMP\tCLAIM\t` at all, a different case.

### Crate scope: the lib target's own name, and which fields are filtered

`Crate.name` (`shape_report::Crate`, reused for the walk) is the **package**
name (`cargo-lid-rs`); a claim's own `name` and an edge's own `item` are
rooted at `module_path!()`, the **library crate's** name (`cargo_lid_rs`).
Confirmed empirically for this workspace: `cargo metadata --format-version 1
--no-deps` answers this package's `lib`-kind target as `{"kind": ["lib"],
"name": "cargo_lid_rs", ...}`, distinct from its `bin` target's
`"cargo-lid-rs"`. No `Project`/`Crate` door exposes a target's own name
today (`Project::library_members` reads only `/name` off the *package*,
`cargo-lid-rs/src/project.rs:116-121`), and exposing one means widening
`project.rs`, outside this slice's own path policy. `crate_module_prefix
(package_name: &str) -> String` therefore applies Cargo's default rule —
every `-` replaced with `_` — as its own small leaf (a literal `.replace`
argument forces it to be one; safe regardless). Correct for every member of
this workspace today; wrong the day one declares `[lib] name` — Deferred.

**Which field each filter reads, as its own pure leaf:**

```rust,ignore
fn owned_by_crate(name: &str, prefix: &str) -> bool {
    name.starts_with(&format!("{prefix}::"))
}
```

`ClaimRow.name` for a claim, `ImplEdge.spec` for an edge (**not** `.item`,
which is the *citing* function's own path and is never crate-prefixed the
same way — `.spec` is the cited claim's `Spec::NAME`, rooted exactly as
`ClaimRow.name` is) are each tested against `owned_by_crate`. Without this, a
crate's `--lib` dump links every claim reachable through its dependencies,
not only its own — `graph_orphans`/`orphaned_specs`'s own `crate_name::`
filter is the precedent (`lid-rs/src/graph/mod.rs:65-70`). `owned_by_crate`
is a leaf (`format!` forces it; a literal `"::"` inside it besides), arity 0,
its own claim: the prefix must be followed by a double colon, not merely be
a string prefix, so a crate named `cargo_lid_rs_extra` never matches a
`cargo_lid_rs` scope — tested on synthetic names
(`owned_by_crate("cargo_lid_rs::conform::run", "cargo_lid_rs")` is `true`;
`owned_by_crate("cargo_lid_rs_extra::x", "cargo_lid_rs")` is `false`), not on
a real dump.

`outcome_of(project: &Project, crate_: &shape_report::Crate) ->
Result<Outcome, String>` calls `lid_rs_shape::signatures(&crate_.root)` —
`crate_.root` is the crate's manifest directory, `shape_report::crates_of`'s
own answer via `Project::member_dir_named` (`shape_report/mod.rs:277-283`),
unchanged by this slice. **`outcome_of` carries no claim of its own** — it is
uncited composition over `dump`/`parse_dump_lines`/`owned_by_crate`/
`s2_lines_for` (**amended 2026-09-24, step 5, change B** — was
`s2_finding_for`), for the same "one claim, one deciding leaf" reason
`config_of` above states; check 12 exempts it exactly as it exempts `dump`
(Decision, "Measuring the subprocess composition") — it composes only over
`dump` and over leaves that are each claimed and validated elsewhere, so it
holds no branch a fallback test set would exercise differently.

### The join: `(file, function name)`, never a parsed name

`Edge.item` is `concat!(module_path!(), "::", stringify!(#ident))`
(`lid-rs-macros/src/expand.rs:475-478`) — no `impl` qualifier is ever
emitted, so two methods of the same name on two different types in one file
register identical `item`s; there is no qualifier to lose, because none was
ever there. `mapping.rs::specs_for_fn` already builds check 12's own join on
exactly `(file, function)` (`cargo-lid-rs/src/mapping.rs:66-73`) and accepts
the same blind spot silently, because its cost is one extra validator run;
conformance's cost is a wrong verdict, so zero and multiple matches are
reported, not guessed at (below).

`Edge.file` is `file!()` (`lid-rs-macros/src/expand.rs:492`) — relative to
the **workspace root**, confirmed by `shape_report::report`'s own rebasing
against `project.root()` and its `"app/src/lib.rs"` fixtures
(`shape_report/mod.rs:735-739`, `:1366-1368`). `Signature.file` is
`crate_root.join("src")...` (`lid-rs-shape/src/source.rs:33-34`), so
`rebased(file: &Path, root: &Path) -> String` strips `project.root()?` —
mirroring `shape_report::rebased`'s shape (`mod.rs:329-343`) against the
same root, as its own private copy (Decision, below).

**The join, as a flow dispatcher over three outcomes, no guessing:**

```rust,ignore
fn join_for<'a>(edge: &ImplEdge, signatures: &'a [Signature], root: &Path) -> Join<'a> {
    let matches = matching_signatures(edge, signatures, root);
    match matches.len() {
        0 => zero_join(),
        1 => one_join(&matches),
        _ => many_join(&matches),
    }
}
```

Every arm passes only `matches` itself (a bare path, or a reference to one)
— never an index or a fresh call — so all three are admitted single calls
and `join_for` is flow, regardless of its three-arm arity. `zero_join()`,
`one_join(matches: &[&Signature])` (indexes `matches[0]` internally),
`many_join(matches: &[&Signature])` (`.len()` internally) each take the
domain slice, not a pre-extracted primitive — the trap named above. Each of
the three arms is its own claim, as far as classifying the count goes: a
unique match joins the edge to that signature, a zero match answers
`Join::Zero`, and several matches answer `Join::Many` carrying the actual
count. Zero or more-than-one matches are named in a separate `unjoinable`
report, never a finding — constraint 2 forbids guessing which declaration a
citation meant; that *reporting* rather than checking is `join_outcome`'s
own separate decision, next, not restated here (Decision, "One claim, one
deciding leaf").

**One shared classification, written now so S1's own change can reuse it
unchanged.** S2 needs the three-way answer per edge — "no signature, report
it," "exactly one, here it is," "more than one, report it" — and S1 will need
the identical one, so it is written once, as a flow dispatcher over
`join_for`'s own result, not inline inside a fold (a fold's closure is
invisible to `dispatch_arity`, `rule.rs:275-283`; writing the decision inside
one would hide a genuine three-way decision from the graph a reader can
audit, which is the same category of evasion as the bare-arm trick above,
not a different one):

```rust,ignore
enum JoinOutcome<'a> {
    Unjoinable(String),
    Signature(&'a Signature),
}

fn join_outcome<'a>(joined: Join<'a>, claim: &ClaimRow, edge: &ImplEdge) -> JoinOutcome<'a> {
    match joined {
        Join::Zero => unjoinable_zero(claim, edge),
        Join::One(signature) => joined_signature(signature),
        Join::Many(count) => unjoinable_many(claim, edge, count),
    }
}
```

Every arm is a single call: `claim`/`edge` are bound paths, `signature` and
`count` are bound by the match itself (`Join::One(signature)`,
`Join::Many(count)`) — admitted regardless. `join_outcome` is flow (three
arms, rule-A-exempt); its parameters are `Join`/`&ClaimRow`/`&ImplEdge`, none
denied.

```rust,ignore
fn unjoinable_zero<'a>(claim: &ClaimRow, edge: &ImplEdge) -> JoinOutcome<'a> {
    JoinOutcome::Unjoinable(format!("{}: {} matches no signature", claim.name, edge.item))
}

fn unjoinable_many<'a>(claim: &ClaimRow, edge: &ImplEdge, count: usize) -> JoinOutcome<'a> {
    JoinOutcome::Unjoinable(format!("{}: {} matches {count} signatures, ambiguous", claim.name, edge.item))
}
```

Each needs a `format!`, so each is an ordinary leaf, and each carries its own
claim fixing that exact wording — a zero match names the claim and the
citing edge verbatim, a multiple match names the claim, the edge, and the
count verbatim — so Phase 6 writes this text once, from the claim, not by
guessing a phrasing the LLD left open. `joined_signature(signature:
&Signature) -> JoinOutcome` is a one-line wrapper that happens to satisfy
F1–F6 (flow) — its parameter is the domain `&Signature`, not `usize`/`&str`,
so that costs nothing, the same fix already used for `many_join`.
`unjoinable_line_of(outcome: &JoinOutcome) -> Option<String>` is the one
extractor S2 folds with — a plain two-arm leaf, and it gets its own claim
— every ≥2-arm decision does, not only the ≥3-arm ones flow exempts:
`unjoinable_line_of` claims that an unjoinable outcome, and only an
unjoinable outcome, becomes one of that report's lines. **No `signature_of`
here** — nothing in this slice calls it, so it would be dead code (Decision,
"`signature_of` has no caller in this slice"); `lld/conformance--s1`'s own
change (Deferred item 1) adds it back beside `s1_findings`, the consumer
that first needs to pull a `&Signature` out of a `JoinOutcome`.

### S1 is not this slice

Check 19 (S1) — the `syn::Type` structural matcher — is `lld/conformance
--s1`'s own change, split out by PO ruling (Decision "SPLIT"). Its compacted
design is Deferred item 1, below, so the shape it will take is recorded
without this document owning any of its claims, code, or Shape rows yet.

### S2: at most one finding per claim — and what a trigger names, here

**Superseded 2026-09-24 (step 5, change B).** This section is Part A/B/C's own
design, kept below as the historical record. Change A widened the dump line
to carry `actor` and `subject` (`lid-rs/src/graph/lld.md`, "Step 5 of the
three-role decision, change A"); this document's own change B, in the new
section below ("Amendment 2026-09-24 (step 5, change B): S2-op and S2-noun"),
reads them instead of `trigger`, retires the function-name disjunct this
section states, and replaces `s2_finding_for`/`s2_finding_line`/
`s2_finding_text` outright. `cites_claim`, further down this section, is
**not** superseded — S2-op and S2-noun both reuse it unchanged.

S1 is "every implementer... checked" (`README.md:876`); S2 reads "no
implementer has the linked noun" — singular verdict (`:872`), confirmed by
the worked example checking `Credentials` once, found on the entry point
(`:1541-1544`).

**A trigger in this workspace commonly names a function, not a noun type.**
`lid-rs-shape/src/spec.rs:144`'s own claim sentence reads "When `classify`
reads a function..." — `classify` is a function, not a type; `link`
(`lid-rs-macros/src/claim/mod.rs:607-611`) records any intra-doc link's
target uniformly, function or type. **Ruling: S2 is satisfied for a claim
if some uniquely-joined implementer's own function name equals the
trigger's last segment, or the noun appears as a whole identifier token in
some joined implementer's parameter types.** Recorded against README's text
as a divergence for tenet 1 (Deferred), not a private reading.

```rust,ignore
fn trigger_satisfied_by(signature: &Signature, noun: &str) -> bool {
    signature.function == noun || parameters_carry_noun(signature, noun)
}
```

A binary `||` expression is never an admitted F1 tail form (not a call, not
a decision structure), so this is a leaf by construction — its `&str`
parameter costs nothing. `parameters_carry_noun` (a closure passed directly
to `.any()`, hence a leaf) and `contains_noun(type_tokens: &str, noun: &str)
-> bool` (splits on `char::is_alphanumeric() || c == '_'` runs, answering
whether `noun` is one of them exactly — never a raw substring, so
`CredentialsStore` never satisfies a `Credentials` trigger, `README.md
:1939`'s own "noun to appear literally") are each leaves for the same
reason (a closure as the outermost call's own argument), arity 0.

S2's own real decision is not per-edge but per-claim — "did *any* joined
signature satisfy it" — a boolean built from `.any()`, never a three-way
match, so it needs no dispatcher of its own; the two-way pieces around it
are written plainly:

```rust,ignore
fn outcome_satisfies(outcome: &JoinOutcome, noun: &str) -> bool {
    match outcome {
        JoinOutcome::Unjoinable(_) => false,
        JoinOutcome::Signature(signature) => trigger_satisfied_by(signature, noun),
    }
}

fn s2_finding_line(satisfied: bool, claim: &ClaimRow) -> Option<String> {
    match satisfied {
        true => None,
        false => Some(s2_finding_text(claim)),
    }
}
```

`outcome_satisfies`'s `false` arm is not a contrivance: an unjoinable edge
carries no signature to ask, so "not satisfied" is the honest domain answer
for it, the same reading `join_outcome` above already gives an unjoinable
edge (it cannot be a finding either, only a report) — the arm is a bare
literal because that is what the answer *is*, and the function is a leaf for
that reason; its `noun: &str` costs nothing there. `s2_finding_line`'s `bool`
param is a two-arm match, never a rule-A candidate regardless of how it is
classified, so there was nothing here to protect by choosing one arm's shape
over another (Decision "No classifier-steering").

```rust,ignore
fn s2_finding_text(claim: &ClaimRow) -> String {
    format!("{}: no implementer carries the trigger {}", claim.name, claim.trigger)
}
```

`s2_finding_text` is the `format!` leaf that builds the line, and carries its
own claim fixing that exact wording — an S2 finding names the claim and its
own trigger verbatim — the same reason `unjoinable_zero`/`unjoinable_many`
carry one, above.

**Edges are scoped to the claim they cite, not every edge in the crate.** A
Phase 2 review found `s2_finding_for` mapping over every edge the crate's
dump carried for *any* claim: any implementer joined for *any* claim's
trigger, and every edge that failed to join was reported once per claim
rather than once. `ImplEdge.spec` and `ClaimRow.name` are both the same
field end to end — `SpecMeta::name`'s own doc comment states the two sides
"can never disagree about naming" because "every `Edge` produces its `spec`
field from the same associated const" (`lid-rs/src/registry/mod.rs:6-23`,
`:25-37`); `registry_dump_for_tooling`'s `CLAIM` line (`claim_dump_line`,
writing `meta.name`, `lid-rs/src/graph/mod.rs:221-238`) and its `IMPL` line
(writing `e.spec`, `lid-rs/src/graph/mod.rs:329`) put the identical
`<T as Spec>::NAME` on both sides of the dump, so the two fields are
comparable directly, with no name resolution of any kind:

```rust,ignore
fn cites_claim(edge: &ImplEdge, claim: &ClaimRow) -> bool {
    edge.spec == claim.name
}
```

A bare `==` comparison is never an admitted F1 tail form (not a call, not a
decision structure — the same fact `trigger_satisfied_by`'s `||` already
rests on, above), so `cites_claim` is a leaf by construction: no decision
structure of its own (arity 0, safe under rule A regardless of
`dispatch_arms`), private so rule B never reaches it, and a leaf is exempt
from rule V entirely regardless of its `bool` return — its own claim: an
edge joins for a claim only when it cites that claim.

`s2_finding_for(claim: &ClaimRow, edges: &[ImplEdge], signatures:
&[Signature], root: &Path) -> (Option<String>, Vec<String>)`: an empty
`claim.trigger` answers `(None, Vec::new())` (a two-way guard, safe);
otherwise `edges.iter().filter(|edge| cites_claim(edge, claim))` narrows to
the claim's own citing edges first, then `.map(|edge| join_outcome(join_for(
edge, signatures, root), claim, edge)).collect()` for the shared
classification, `.filter_map(unjoinable_line_of)` for the report — its own
claim: the report lines are exactly the unjoinable lines of the claim's own
citing edges, no more (an edge this claim does not cite is never in the
iterator to begin with) and no fewer — and `.any(|outcome|
outcome_satisfies(outcome, noun))` over the same joined values (`noun =
last_segment(&claim.trigger)`) feeding `s2_finding_line`. Leaf (a tuple
tail), arity 0 — no three-or-more-arm decision anywhere in this function's
own body, the three real ones (`cites_claim`'s filter, the shared join
classification, `outcome_satisfies`) already named above.

### Amendment 2026-09-24 (step 5, change B): S2-op and S2-noun

Change A (`lid-rs/src/graph/lld.md`) put `actor` and `subject` on the `CLAIM`
line at fixed positions 3 and 4, both empty-stringed where the claim carries
neither, exactly as `verb`/`trigger` already are. This section replaces
`trigger_satisfied_by`, `s2_finding_line`, `s2_finding_text` and
`s2_finding_for` above with the split README `:872` already names: **S2-op**
reads the actor, **S2-noun** reads the subject. `cites_claim`, `join_for`,
`matching_signatures`, `join_outcome`, `unjoinable_zero`, `unjoinable_many`,
`joined_signature`, `unjoinable_line_of`, `contains_noun` and
`outcome_satisfies` are all reused unchanged (the last with its own callee
swapped, below). **`parameters_carry_noun`'s own code is unchanged too, but
not its Phase 3/5 treatment (S5):** a new negative claim,
`ASubjectAbsentFromEveryParameterAnswersFalse`, is added on top of its
already-correct `.any()` body, and an already-correct body cannot be
Phase-5-confirmed red by calling it — so it takes the same temporary
`todo!()` window the cascade precedent uses for working code a new claim
lands on (`a-cascade-into-working-code-still-needs-todo!()`), restored
unchanged at Phase 7, not because its logic needs to change but because
Phase 5's own red confirmation has nothing else to fail against.

**S2-op and S2-noun: two lines, one total.** Each half prints its own line,
naming itself:

```text
{name}: S2-op: the actor {actor} does not cite the claim
{name}: S2-op: the actor {actor} cannot be joined against any in-crate implementer
{name}: S2-noun: the subject {subject} is in none of {actor}'s parameter or receiver types
{name}: S2-noun: the subject {subject} is in none of its implementers' parameter or receiver types
```

The first is an S2-op **finding** (the claim's own actor genuinely does not
cite it); the second is an S2-op **unjoinable** report — no in-crate edge
exists to compare the actor against at all, so nothing was checked (below).
The third is S2-noun with an actor; the fourth is S2-noun's own fallback,
where the claim names no actor and the search runs over every citing edge, as
it always has. Both halves write into the same `Outcome.s2`/`Outcome.unjoinable`
lists Part A/B/C already carries — **one total, one `conformance.level`** —
never a second pair of fields: README states check 20 once, and a claim that
fails both halves is one claim short of conformance, not two.

**S2-op: matching the normalised actor.** `Edge.item` is rooted at
`module_path!()` (Behaviour, "The join," above) and carries no `impl`
qualifier; a claim's `actor` is rooted at `crate::` when it names something in
the claim's own crate (every actor read while drafting this amendment does —
Facts, below) and carries no such qualifier either, once a `method@` link's
own type segment is dropped:

```rust,ignore
/// The actor rooted at the claim's own crate: a leading `crate::` replaced by
/// `prefix`, exactly as `module_path!()` roots an IMPL edge's `item`; any
/// other actor is unchanged.
fn crate_rooted_actor(actor: &str, prefix: &str) -> String {
    match actor.strip_prefix("crate::") {
        Some(rest) => format!("{prefix}::{rest}"),
        None => actor.to_string(),
    }
}

/// The actor with a `method@` link's own type segment dropped: the segment
/// before its last is removed where it starts with an upper-case letter.
fn without_method_owner(actor: &str) -> String {
    let segments: Vec<&str> = actor.split("::").collect();
    match segments.as_slice() {
        [head @ .., owner, function] if owner.starts_with(char::is_uppercase) => {
            format!("{}::{function}", head.join("::"))
        }
        _ => actor.to_string(),
    }
}

/// The actor as it would appear as an `IMPL` edge's own `item`.
fn resolved_actor(actor: &str, prefix: &str) -> String {
    crate_rooted_actor(&without_method_owner(actor), prefix)
}
```

Both `crate_rooted_actor` and `without_method_owner` invoke `format!`, so
each is a leaf regardless of its own match's arm count, but not always for
the same rule — **verified, not argued** (Decision, "Shape rows verified
against the real classifier," below): `crate_rooted_actor` fails **F3**
(`dispatch_arity: 2`, `first_failed: Some(3)`) — `format!("{prefix}::{rest}")`'s
own interpolated captures are read as arguments and found inadmissible
before F6 is ever reached, so F3 fires first even though the macro call would
also fail F6; `without_method_owner` fails **F6** (`dispatch_arity: 2`,
`first_failed: Some(6)`) — the same fact `owned_by_crate`/`malformed_level`
already rest on ("a body invoking a macro outside `allow_macros`" is a leaf,
and `format` is not in `allow_macros`), reached only because its own
`format!` call sits inside a match arm's block rather than being the tail
expression's own argument. Either way, their `&str` parameters cost nothing
once each is a leaf, and neither is a 3+-arm dispatcher a leaf need fear (2
arms each). `resolved_actor` composes the two, citing
`TheResolvedActorIsMethodOwnerStrippedThenCrateRooted` (Claims: new, below;
R4 — a pure composition of two already-claimed leaves nonetheless states its
own fact, that method-owner-stripping runs before crate-rooting, in a fixed
order a caller could get wrong). **Corrected at the p5 review (R-p5-2,
Decisions below): an earlier draft ran crate-rooting first.** The two orders
differ only for a two-segment `crate::f` actor under a capitalised crate
prefix — rooting first gives `App::f`, and `without_method_owner` then drops
`App` as if it were a method owner, which is wrong; stripping first leaves
`crate::f` unchanged (`crate` is lower-case) and only then roots it to
`App::f`, which is right. The two orders agree on every other input, so
stripping first is at least as correct everywhere and strictly more correct
there — a crate name is never a method owner.

**Why a capitalised segment, not the mark kind.** `ClaimMeta`/the dump carry
no record of *which* of `fn@`/`derive@`/`macro@`/`method@` marked an actor —
`Parts::actor`'s own type, `Link.operation: bool`, only remembers *that* one
did (`lid-rs-macros/src/claim/mod.rs:718-724`). A `method@` actor's owner
segment (`GroupOutcome` in `crate::mutants::GroupOutcome::is_vacuous`) and a
free function's enclosing module (`mutants` in `crate::mutants::is_vacuous`)
are told apart the only way available without widening the dump again: by
Rust's own convention that a module is never capitalised and a type always
is — confirmed against every `method@` actor read for the Facts measurement,
below (`Project::setting_node`, `GroupOutcome::is_vacuous`, `Form::of_slice`,
`ChangeKind::of`, all correctly stripped). **Rejected:** reading the mark kind
— the dump does not carry it, and widening it again is change A's own
follow-up to propose, not invented here; counting path segments — a module
path can hold any number of segments before the function (`cargo_lid_rs::
mutants::is_vacuous` is three long with no owner at all), so only the
segment's own casing, not its position, tells a type from a module.

**A `derive@`/`macro@` actor is told apart from a real miss structurally, with
no mark kind needed.** Every hand-registered proc-macro edge in this workspace
(`lid-rs/src/lib.rs`'s four `const _` blocks, "the standing exception for
proc-macro crates") cites a claim from an `item` rooted in `lid_rs_macros`,
never in the claim's own crate (`lid_rs`) — because the macro's real body
lives there and only its re-export (`crate::Outcome`, `crate::validates`, …)
is nameable as an actor from the claim's own crate. So: **a claim none of
whose own citing edges lie in its own crate at all can never be judged by
path, regardless of what its actor says** — not a fact about the actor's own
shape, but about the population of edges the crate-scoped walk already
carries (`owned_by_crate`, reused on `.item` instead of `.spec`, below).
Confirmed empirically: every one of the 15 claims read by hand out of the 84
with zero in-crate citing edges (Facts, below) is exactly a `derive@`/`macro@`
re-export actor (`crate::Outcome`, `crate::Spec`, `crate::implements`,
`crate::validates`, `crate::flow`, …), with none of those 15 misclassified in
either direction — the remaining 69 were not individually read. **Rejected:**
reading the mark kind —
this structural signal already resolves the ambiguity from data already on the
dump line, so widening it again is not a blocker this document must raise.

```rust,ignore
/// How the actor of one claim resolves against the claim's own citing edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
enum ActorJoin<'a> {
    /// The claim has citing edges, but none of them lie in its own crate: the
    /// actor cannot be judged (the derive/macro-companion case).
    NoInCrateEdge,
    /// At least one citing edge lies in the claim's own crate, but no citing
    /// edge's own item — in whichever crate it lies — equals the resolved
    /// actor.
    Unmatched,
    /// One citing edge's own item — in whichever crate it lies — equals the
    /// resolved actor.
    Matched(&'a ImplEdge),
}

fn actor_join<'a>(in_crate: &[&'a ImplEdge], found: Option<&'a ImplEdge>) -> ActorJoin<'a> {
    match found {
        Some(edge) => matched_join(edge),
        None => unmatched_join(in_crate),
    }
}

fn matched_join(edge: &ImplEdge) -> ActorJoin<'_> {
    ActorJoin::Matched(edge)
}

fn unmatched_join<'a>(in_crate: &[&'a ImplEdge]) -> ActorJoin<'a> {
    if in_crate.is_empty() { ActorJoin::NoInCrateEdge } else { ActorJoin::Unmatched }
}
```

`actor_join` mirrors `join_for`'s own shape exactly: one match, two arms, each
a single call on a value the match already bound (`edge`, `in_crate`) — flow,
regardless of its own two-arm arity, and its params (`&[&ImplEdge]`,
`Option<&ImplEdge>`) are domain-shaped, neither denied. `matched_join` is flow
for the same reason `joined_signature`/`many_join` already are (a bare tail
call happens to satisfy F1–F6); its `&ImplEdge` param costs nothing. `
unmatched_join`'s `if`/`else` arms are each a bare, unparenthesised unit-variant
path — `Join::Zero`'s own trap, above — so F2's "every arm is a single call"
fails and it is a leaf by construction, safe at arity 2 regardless.
`ActorJoin` derives `Traceable` because a claim below links one of its
variants as its own subject, the same reason `Join` already does.

```rust,ignore
/// One claim's actor outcome: nothing where it names none, `ActorJoin`
/// against the claim's own citing edges otherwise.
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
```

The early `if` with no `else` is not the decision structure F2 admits (only an
`if` *with* an `else` is), so F1 already finds a statement that is neither an
admitted call form nor that structure — a leaf regardless of the rest of the
body; its own `dispatch_arity` (the guard's implicit one branch) never nears
`dispatch_arms`. Its own claim: an empty actor is checked by neither half.
**Verified, not argued** (Decision, "Shape rows verified against the real
classifier," below): the real `lid_rs_shape::classify` run over this exact
body answers leaf, `first_failed: Some(1)` — the early guard, exactly the
paragraph above's own reasoning.

**Fatal defect found and fixed before this document reached a human at
all: `s2_op_join` must scope to the claim's own citing edges first.** An
earlier draft of this section filtered `edges` — the crate's *whole* edge
population, every citing edge of every claim in the crate (`outcome_of`'s own
`edges` binding, "Output and exit status," below) — straight to `in_crate` by
`owned_by_crate` alone, with no `cites_claim` step at all, and searched
`found` only inside that unscoped `in_crate`. Read against `actor_join`'s own
three-way meaning, that draft was wrong twice over: (1) **S2-op was satisfied
whenever the actor's resolved path equalled *any* in-crate edge's `item`,
whether or not that edge cited the claim being checked** — a function
implementing some unrelated claim B, whose path happens to equal claim A's own
actor, would have satisfied A's own S2-op though nothing about A was ever
checked; (2) **`ActorJoin::NoInCrateEdge` could fire only when the *entire
crate* held no in-crate edge at all** — a population that is essentially never
empty for a real crate holding any code, so the derive/macro-companion case
S2-op exists to name separately from a genuine miss could in practice never be
reported. Fixed the same way the landed slice's own Phase 2 review fixed
exactly this class of bug in `s2_finding_for` (Decision, "Edges are filtered
to a claim's own citing edges before joining," below, which this fix now also
covers): `citing` — `edges` filtered through the already-landed `cites_claim`
— is computed first, `found` is searched over `citing` regardless of which
crate the matching edge itself lies in (an actor may be joined by a
companion-crate implementer the day S2-op can read a second crate's
signatures — Deferred item 12 — even though it cannot yet), and `in_crate`
narrows `citing` (not `edges`) to the ones this crate itself owns, purely to
decide the `NoInCrateEdge`/`Unmatched` split.

**On this workspace's own dump the fix moves no measured number** (Facts,
below, "Re-measured against the fix"): every real actor read roots at
`crate::` (`resolved_actor`'s own precondition, confirmed empirically), so a
`target` string is always already crate-prefixed, and an edge whose `item`
equals a crate-prefixed `target` is by construction `owned_by_crate`-true —
meaning `found`, once genuinely present, was never going to lie outside
`in_crate` on real data either way. The defect is real regardless: it is a
fact about what the buggy code would have *permitted*, not about what today's
dump happens to exercise, and a claim added tomorrow whose actor happens to
name a path some *other* claim's edge already implements would have silently
passed S2-op under the old scoping, with no test able to catch it — check
12's own mutant plan is scoped to a claim's own cited leaves (this workspace's
own prior finding, "A narrow citation narrows the mutant plan") and would
never think to vary a *different* claim's edge to probe this one's finding.

**Why the citing filter, the in-crate filter, and the exact-item search are
all written inline here, not as their own named leaves the way
`matching_signatures` is.** `actor_join`/`unmatched_join` already take the
domain slice `&[&ImplEdge]`, never a raw primitive (Shape, below) — the
`many_join` fix already applied here, unchanged by this correction. Extracting
`citing`/`in_crate`/`found` into their own functions would need a `&ClaimRow`/
`&str` parameter apiece to do their own filtering, and a function whose own
top-level call chain ends `.collect()`/`.copied()`/`.find()` after a filtering
or finding closure risks becoming **flow** by the same route `many_join`'s own
trap warns against — unlike `many_join`, a raw `prefix`/`target` cannot be
swapped for a domain type without inventing one no claim needs. `s2_op_join`
is already a leaf on `claim.actor.is_empty()` alone (the paragraph above),
regardless of anything else its body does, so writing all three computations
as its own statements costs nothing further and takes no risk a separate
function would carry needlessly. `citing.iter().copied().find(|edge| edge.item
== target)` — with `.find` as the chain's own final call, its own single
argument the closure — would in any case fail F3 outright even were it
written as its own function (`is_admitted_argument` never admits a closure),
so the same construction is safe either way; it is written inline because
nothing here needs it named and tested on its own the way S2-noun's own
`subject_satisfied_by` does.

```rust,ignore
fn s2_op_finding(outcome: Option<ActorJoin>, claim: &ClaimRow) -> Option<String> {
    match outcome {
        Some(ActorJoin::Unmatched) => Some(s2_op_finding_text(claim)),
        _ => None,
    }
}

fn s2_op_unjoinable(outcome: Option<ActorJoin>, claim: &ClaimRow) -> Option<String> {
    match outcome {
        Some(ActorJoin::NoInCrateEdge) => Some(s2_op_unjoinable_text(claim)),
        _ => None,
    }
}

fn s2_op_matched(outcome: Option<ActorJoin<'_>>) -> Option<&ImplEdge> {
    match outcome {
        Some(ActorJoin::Matched(edge)) => Some(edge),
        _ => None,
    }
}

fn s2_op_finding_text(claim: &ClaimRow) -> String {
    format!("{}: S2-op: the actor {} does not cite the claim", claim.name, claim.actor)
}

fn s2_op_unjoinable_text(claim: &ClaimRow) -> String {
    format!("{}: S2-op: the actor {} cannot be joined against any in-crate implementer", claim.name, claim.actor)
}
```

Each of the three extractors is a plain 2-arm match (one named pattern, one
wildcard), safe under rule A regardless of classification, mirroring
`unjoinable_line_of`'s own shape; the two text leaves need `format!`, so each
is a leaf by the same F6 fact above, and each carries its own claim fixing its
exact wording — the same reason `unjoinable_zero`/`unjoinable_many` do.

**S2-noun: reading the actor's own signature.** Where S2-op matched exactly
one citing edge, S2-noun reads *that edge's own signature* — "the
dependency made explicit, not reached through `self`" (README `:872`) — via
the landed `join_for`, never searching every implementer the way the
fallback below does:

```rust,ignore
/// Whether a signature's own first parameter — the only position a receiver
/// is ever written at (`syn::Signature::inputs` places `self` first when the
/// function has one; `lid-rs-shape/src/signature.rs:32-34`'s own iteration
/// order carries that through unchanged) — is written `Self`.
fn receiver_is_self(signature: &Signature) -> bool {
    signature.parameters.first().is_some_and(|first| contains_noun(first, "Self"))
}

/// An owner's own name, comparable to a noun as a signature's parameter
/// types already are: whitespace removed (`Signature.owner` is a spaced
/// token string, `syn`'s own printer — `Returned < 'a >`), cut before its
/// first `<` (a generic's own parameters), reduced to its last segment (a
/// path owner — `crate :: m :: Foo`).
fn normalized_owner(owner: &str) -> String {
    let compact: String = owner.chars().filter(|character| !character.is_whitespace()).collect();
    let (named, _) = compact.split_once('<').unwrap_or((&compact, ""));
    last_segment(named).to_string()
}

/// Whether a signature's receiver is `self` and its own owner names `noun`:
/// the receiver's type is written `Self` in every position
/// (`lid-rs-shape/src/lib.rs:98-103`), so `owner`, not a parameter, is where
/// the type it is a method of is spelled.
fn owner_satisfies(signature: &Signature, noun: &str) -> bool {
    receiver_is_self(signature) && signature.owner.as_deref().is_some_and(|owner| normalized_owner(owner) == noun)
}

/// Whether a signature satisfies a subject: the subject's own noun is a
/// whole token among its parameter types, or its receiver is `self` and its
/// own owner names that noun.
fn subject_satisfied_by(signature: &Signature, noun: &str) -> bool {
    parameters_carry_noun(signature, noun) || owner_satisfies(signature, noun)
}
```

`receiver_is_self` needs `.first()`'s own `Option` chained into `.is_some_and`'s
closure, so it is a leaf regardless (F3 — a closure is never an admitted
argument); its `&Signature`/`bool` shapes cost it nothing. **Verified, not
argued** (Decision, "Shape rows verified against the real classifier,"
below): the real run answers leaf for all three — `receiver_is_self` at
`dispatch_arity: 0`, `first_failed: Some(3)`; `normalized_owner` at
`dispatch_arity: 0`, `first_failed: Some(3)` — **corrected from an earlier
draft's claimed `Some(1)`**, which reasoned from a hand trace of the `let
compact = ...` statement's own shape rather than from a real run; the actual
first-failing rule is F3, most likely `.unwrap_or((&compact, ""))`'s own tuple
argument (a tuple literal is not among `is_admitted_argument`'s admitted
forms, `lid-rs-shape/src/rule.rs:201-212`), the same rule `crate_rooted_actor`
fails on for its own `format!` call's interpolated arguments, above — `owner_satisfies` at `dispatch_arity: 0`, `first_failed: Some(1)`.
`subject_satisfied_by` replaces `trigger_satisfied_by` outright — same shape (a
bare `||`, never an admitted F1 tail, leaf by construction), but its second
disjunct is `owner_satisfies`, not "the signature's own function name equals
the noun": that disjunct is retired here, subsumed into S2-op's own exact-path
match (Decision, below) — a `method@` actor already resolves to the
implementer's own path, so a `self`-taking implementer whose *owner* matches
the subject satisfies S2-noun through a resolved dependency, not through
re-deriving what S2-op already decided from the function's own name.

**`receiver_is_self` narrows, but does not remove, an imprecision `Signature`
itself cannot resolve** (Decision, "A `Self`-typed first parameter cannot be
told apart from a receiver," below). `parameter_tokens` (`lid-rs-shape/src/
signature.rs:32-34`) maps every input — receiver or typed — through the same
`written_type`, discarding which one a given entry came from; only *position*
survives, and Rust's own grammar guarantees a receiver, when a function has
one, is always the first parameter. Checking `parameters.first()` rather than
"any parameter" (`parameters_carry_noun(signature, "Self")`, this function's
own earlier reading) removes the false match a *second or later* `Self`-typed
parameter would cause (`fn merge(&self, other: Self)` no longer satisfies
through `other`, and Phase 5's own fixtures prove it: "Self in a later
position with no receiver" is a required, not-satisfied case) but cannot
remove the residual case of an ordinary first parameter that is itself typed
`Self` on a function with no receiver at all (`fn convert(other: Self) ->
Report`, no `self`) — `Signature` carries no signal distinguishing the two,
and widening it to carry one is `lid-rs-shape`'s own slice to make, not this
document's (the same class of gap Deferred item 10 already names for rule V's
own wrapper recognition).

**The "false satisfaction, never a false finding" bound holds only once the
owner comparison is exact — R7's own reason `normalized_owner` exists at
all.** Before it, `owner_satisfies` compared `last_segment(owner)` — the raw
token string — directly against `noun`. `Signature.owner` is written by
`syn`'s own printer with spaces around every token (`Returned < 'a >`, a
generic self-referencing return type this workspace's own code contains) and
with every path segment intact (`crate :: m :: Foo`) — a raw, unnormalised
`last_segment` of either would almost never equal a clean noun like `Report`,
which is **under-satisfaction**, not over-satisfaction: a genuinely
self-receiving method on the right type would still fail to satisfy S2-noun,
producing exactly the false finding the bound below claims cannot happen.
`normalized_owner` closes that gap the same way `resolved_actor` already
closes the analogous one for S2-op's own actor comparison — stripped of
whitespace and generics, reduced to its last segment — leaving only the
receiver-position ambiguity above as the residual case. With `normalized_owner`
in place: `owner_satisfies` participates only in `subject_satisfied_by`'s own
OR, whose only effect is to make `outcome_satisfies` answer `true` — the *sole*
effect of which is suppressing a finding that would otherwise fire. The
residual imprecision can therefore only ever produce **a false satisfaction,
never a false finding**: S2-noun stays silent about a claim it should have
reported on, exactly the same shape of honest gap Deferred item 12 (the
companion-edge case) and Deferred item 13 (ambiguous `layout` joins) already
record for S2-op, never a claim wrongly told it failed.

```rust,ignore
/// The noun a subject names: the segment before a variant's own — where the
/// last two segments are both capitalised, the last is a variant and the one
/// before it is the enum the variant belongs to — and the subject's own last
/// segment otherwise.
fn subject_noun(subject: &str) -> &str {
    let segments: Vec<&str> = subject.split("::").collect();
    match segments.as_slice() {
        [.., owner, variant] if owner.starts_with(char::is_uppercase) && variant.starts_with(char::is_uppercase) => owner,
        _ => last_segment(subject),
    }
}

/// S2-noun for the one edge S2-op matched: an unjoinable outcome answers only
/// its own line, never a finding — the actor's own citation is already
/// unreadable, so nothing here can honestly be asked whether it satisfies.
fn s2_noun_via_actor(claim: &ClaimRow, edge: &ImplEdge, signatures: &[Signature], root: &Path) -> (Option<String>, Vec<String>) {
    match join_outcome(join_for(edge, signatures, root), claim, edge) {
        JoinOutcome::Unjoinable(line) => (None, vec![line]),
        JoinOutcome::Signature(signature) => {
            let noun = subject_noun(&claim.subject);
            (s2_noun_finding_line(subject_satisfied_by(signature, noun), claim, Some(claim.actor.as_str())), Vec::new())
        }
    }
}

/// One claim's S2-noun finding and unjoinable lines when it names no actor:
/// every joined implementer among its own citing edges, exactly as before
/// this amendment split S2-op out of the search.
fn s2_noun_fallback(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], root: &Path) -> (Option<String>, Vec<String>) {
    let noun = subject_noun(&claim.subject);
    let outcomes: Vec<JoinOutcome> = edges
        .iter()
        .filter(|edge| cites_claim(edge, claim))
        .map(|edge| join_outcome(join_for(edge, signatures, root), claim, edge))
        .collect();
    let satisfied = outcomes.iter().any(|outcome| outcome_satisfies(outcome, noun));
    (s2_noun_finding_line(satisfied, claim, None), outcomes.iter().filter_map(unjoinable_line_of).collect())
}

fn s2_noun_finding_line(satisfied: bool, claim: &ClaimRow, actor: Option<&str>) -> Option<String> {
    match satisfied {
        true => None,
        false => Some(s2_noun_finding_text(claim, actor)),
    }
}

fn s2_noun_finding_text(claim: &ClaimRow, actor: Option<&str>) -> String {
    match actor {
        Some(actor) => format!("{}: S2-noun: the subject {} is in none of {actor}'s parameter or receiver types", claim.name, claim.subject),
        None => format!("{}: S2-noun: the subject {} is in none of its implementers' parameter or receiver types", claim.name, claim.subject),
    }
}
```

**R-b2 (step 4(b)): a variant-shaped subject is read as its owning enum, not
as the variant.** `crate::conformance::Level::Warn` as a subject names the
noun `Level` — the type `conform_status(level: Level, …)` actually takes —
never `Warn`, which is not a type at all; `noun_assertion`'s own LLD states
the same reading for the identical shape. `subject_noun`'s single arm returns
`owner` — a bound path from the match itself — bare, not a call, the same
`Join::Zero`-shaped trap `without_method_owner`'s own match rests on, so it is
a leaf by construction (F2's "every arm is a single call" fails on the bound
first arm) regardless of `last_segment`'s own call in the fallback arm. Its
own claim: a variant-shaped subject's noun is the enum before it, not the
variant.

**`s2_noun_via_actor` no longer reuses `outcome_satisfies`/`unjoinable_line_of`
at all — it matches the join outcome directly, once, because it must answer
differently than the general S2 shape those two exist for.** The general shape
(`outcome_satisfies` answering `false` for an unjoinable outcome, feeding a
*finding*) is right for `s2_noun_fallback`, where an unjoinable edge is one
implementer among several and the claim can still be satisfied by another; it
is wrong for `s2_noun_via_actor`, where the "one edge" *is* the actor S2-op
already matched — an unjoinable outcome there means the actor's own citation
cannot be read at all, and reporting a *finding* on top of the unjoinable line
would tell the reader the subject is missing when the honest answer is that
nothing could be asked. Own claim: an unjoinable outcome on the actor's own
edge answers only that edge's own line, never a finding — a new claim, not a
restatement of `OnlyAnUnjoinableOutcomeBecomesAReportLine` (that claim is
about `unjoinable_line_of`'s own extraction, still true and still cited on
`join_outcome`'s own group; this one is about `s2_noun_via_actor` refusing to
also call `s2_noun_finding_line` when the answer is already spoken for). `
s2_noun_fallback` is the old `s2_finding_for`'s own body, `claim.trigger`
replaced by `claim.subject` (read through `subject_noun`, not `last_segment`
directly) throughout and its `noun` argument to `outcome_satisfies` now
resolving through `subject_satisfied_by` inside `outcome_satisfies` (below)
rather than `trigger_satisfied_by`; its own claims — renamed, aliased, Phase 8
(Per-claim disposition, below) — describe this delegation generically enough
to stay true of it unchanged. `s2_noun_finding_line`'s
`bool` match and `s2_noun_finding_text`'s `Option<&str>` match are each 2-arm,
safe regardless (`format!` in both `s2_noun_finding_text` arms forces it to be
a leaf under F6, as above). **Verified, not argued** (Shape, above, has both
rows): `subject_noun` leaf, `dispatch_arity: 2`, `first_failed: Some(2)` — its
own single-bound-path first arm is not a call. `s2_noun_via_actor` leaf,
`dispatch_arity: 2`, `first_failed: Some(2)` — its own `Signature` arm's body
is a block (a `let` then a tuple), not a single call, so F2 fails on that
*second* arm; an earlier draft of this document claimed `first_failed:
Some(1)` here, reasoning from an F1/F4 mix-up (F1 examines only a function's
own top-level tail expression, never a match arm's own body, and F4 — "no
closures or blocks" — would in any case be checked *after* F2, not before it;
the real classifier's own run corrected both the rule and the number).

```rust,ignore
fn outcome_satisfies(outcome: &JoinOutcome, noun: &str) -> bool {
    match outcome {
        JoinOutcome::Unjoinable(_) => false,
        JoinOutcome::Signature(signature) => subject_satisfied_by(signature, noun),
    }
}
```

`outcome_satisfies` itself is unchanged in shape (Behaviour, "S2: at most one
finding per claim," above) — only its callee, `subject_satisfied_by` in place
of `trigger_satisfied_by`. **Correction (R1):** its own two claims are not
left unrenamed — `outcome_satisfies` is called only from `s2_noun_fallback`
now (`s2_noun_via_actor` matches `join_outcome` directly and never calls it,
above), so it keeps citing the same pair of facts under their renamed,
fallback-anchored names, `AnySatisfyingFallbackImplementerIsNoFinding`/
`NoSatisfyingFallbackImplementerIsOneFindingForTheClaim` (Per-claim
disposition, above) — the same two functions jointly citing one pair of
claims that the old, un-split code already had (`outcome_satisfies` and
`s2_finding_for` both cited the un-renamed pair; `outcome_satisfies` and
`s2_noun_fallback` both cite the renamed pair now), not a citation left
pointing at a name `spec.rs` no longer carries.

**Composing S2-op and S2-noun per claim, and skipping S2-noun where S2-op
already spoke:**

```rust,ignore
fn s2_noun_lines(claim: &ClaimRow, op: Option<ActorJoin>, edges: &[ImplEdge], signatures: &[Signature], root: &Path) -> (Option<String>, Vec<String>) {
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

fn s2_lines_for(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], prefix: &str, root: &Path) -> (Vec<String>, Vec<String>) {
    let op = s2_op_join(claim, edges, prefix);
    let (op_finding, op_unjoinable) = (s2_op_finding(op, claim), s2_op_unjoinable(op, claim));
    let (noun_finding, noun_unjoinable) = s2_noun_lines(claim, op, edges, signatures, root);
    (op_finding.into_iter().chain(noun_finding).collect(), op_unjoinable.into_iter().chain(noun_unjoinable).collect())
}
```

`s2_noun_lines`'s two early `if`s (neither has an `else`) each fail F1 the same
way `s2_op_join`'s does, making it a leaf regardless of the final 2-arm match
that follows; its own claim: where S2-op matched no edge — whether because it
found none in-crate or because none matched — S2-noun emits nothing, since the
op line (a finding or an unjoinable report) already says everything there is
to say about that claim's own dependency. **Own claims (R4, split — S2: one
`shall` per sentence; renamed at the p5 review, R-p5-1 — Decisions,
below):** `S2LinesForCarriesEachHalfsFinding` — the findings `s2_lines_for`
answers are exactly S2-op's own finding, if any, together with S2-noun's own
finding, if any; `S2LinesForCarriesEachHalfsUnjoinableLines` — likewise for
the two unjoinable lists. **No order is observable, and none is claimed.**
S2-op emits a finding only for `ActorJoin::Unmatched` and an unjoinable line
only for `ActorJoin::NoInCrateEdge`; for both of those outcomes,
`S2NounSkipsWhereS2OpMatchedNoEdge` makes S2-noun emit nothing. So no claim's
own pair of lists ever holds an S2-op line and an S2-noun line together, in
either list, and a `s2_lines_for` body built with its own `chain` reversed
would pass both validators unchanged — the LLD's own prior text here ("A
caller reading `Outcome.s2`/`.unjoinable` back out can observe each
ordering") was false. Each successor states only that both halves' own
lines, where each has one, are included in the answer — a fact a unit can
still observe (a dropped half's own line missing from it), even though their
relative order is not.

### Facts (step 5, change B measurement)

**Method.** For each library crate (`lid-rs`, `cargo-lid-rs`, `lid-rs-shape`,
`lid-rs-pipeline`), from this worktree: `LID_DUMP=1 cargo test -q -p <pkg>
--lib -- --exact intent_graph::registry_dump_for_tooling --nocapture 2>/dev/null
| grep '^LID-DUMP'`. A Python script parsed `CLAIM`/`IMPL` lines by the widened
line's own fixed positions (`name`=`rest[0]`, `actor`=`rest[3]`,
`subject`=`rest[4]`), scoped both to each crate's own module prefix
(`owned_by_crate`'s own rule, reimplemented in the script rather than calling
the Rust code, since no binary this document ships yet exists to call), then
classified every controlled claim's actor exactly as the corrected `s2_op_
join`/`actor_join` above do, mirroring each function by name: `crate_rooted_
actor`/`without_method_owner`/`resolved_actor` unchanged from the pass below;
`cites_claim` as `edge.spec == claim.name`; `s2_op_join` itself as `citing` =
this crate's edges filtered by `cites_claim` **first**, `target` = `resolved_
actor`, `found` = the first `citing` edge (whichever crate it lies in) whose
`item` equals `target`, `in_crate` = `citing` narrowed by `owned_by_crate`,
then `Matched` if `found`, else `NoInCrateEdge` if `in_crate` is empty, else
`Unmatched` — `actor_join`/`unmatched_join`'s own three-way split, not the
one-step `in_crate`-then-search shortcut an earlier, defective draft of
`s2_op_join` took (Behaviour, "S2-op: matching the normalised actor," above,
"Fatal defect found and fixed"). The script is at `scratchpad/s2roles/
measure2.py` (this session's own scratch directory; not part of this
document's deliverable, reproducible from the method stated here).

**Re-measured against the fix: the totals below are unchanged.** The first
measurement (before the `cites_claim` fatal defect was found) already scoped
its own `citing`/`in_crate` computation per-claim rather than per-crate — it
was never actually exercising the buggy Rust draft's own unscoped population,
only *reported* as if it verified that draft, which is exactly the discrepancy
a review caught. Re-running the corrected script against the same four saved
dumps reproduces every number below exactly, for the structural reason given
above: every real actor roots at `crate::`, so a `target` is always
crate-prefixed, and any edge whose `item` equals it is `owned_by_crate`-true by
construction — `found` never lies outside `in_crate` on this workspace's own
data either way. The fix changes which claims *could* be wrongly satisfied on
a dump this workspace does not currently have (Behaviour, above), not which
are satisfied on the one it does.

| Metric | Value |
|---|---|
| Controlled claims across the four crates | 883 |
| Claims with a non-empty actor | 548 |
| `ActorJoin::Matched` (a citing edge's item equals the resolved actor, whichever crate it lies in) | 371 |
| `ActorJoin::Unmatched` (citing edges exist, none match) | 93 |
| `ActorJoin::NoInCrateEdge` (citing edges exist, none owned by the claim's own crate) | 84 |

**Per crate**, `claims` / `with actor` / `Matched` / `Unmatched` /
`NoInCrateEdge`: `lid-rs` 200/179/87/8/84; `cargo-lid-rs` 631/318/269/49/0;
`lid-rs-shape` 35/35/9/26/0; `lid-rs-pipeline` 17/16/6/10/0. Every
`NoInCrateEdge` case is in `lid-rs`, exactly where the proc-macro hand-edge
exception lives (`lid-rs/src/lib.rs`'s four `const _` blocks) — none in the
other three crates, which register no such exception.

**Every `NoInCrateEdge` claim sampled is a `derive@`/`macro@` re-export
actor, none misclassified.** All 15 read (the full set is 84, all in `lid-rs`)
have an actor of the shape `crate::Outcome`, `crate::Spec`, `crate::implements`,
`crate::validates`, `crate::implements_module`, `crate::flow`, or
`crate::leaf` — every one a re-export the derive/macro expands through, never a
`fn@`/`method@` actor. **Four `Unmatched` examples**, two each from `lid-rs`
and `cargo-lid-rs` (citing edges exist, none match, in whichever crate they
lie in — read from the dump, not invented):

```text
lid_rs::validate::spec::TheRenderedTreeNamesTheClaimBesideTheSpanThatCitesIt
  actor=crate::validate::render -> target=lid_rs::validate::render
  citing edges' items: [lid_rs::validate::line]
lid_rs::graph::spec::UncitedSpecsFailTheGraphCheck
  actor=crate::graph::graph_orphans -> target=lid_rs::graph::graph_orphans
  citing edges' items: [lid_rs::graph::orphaned_specs]
cargo_lid_rs::catalog::spec::TheStatusIsZeroWithNoFindingAndOneWithAFinding
  actor=crate::catalog::run_with -> target=cargo_lid_rs::catalog::run_with
  citing edges' items: [cargo_lid_rs::catalog::Status, cargo_lid_rs::catalog::report_of]
cargo_lid_rs::phase::spec::AnAbsentRuntimeTableIsEmpty
  actor=crate::project::Project::setting_node -> target=cargo_lid_rs::project::setting_node
  citing edges' items: [cargo_lid_rs::phase::policy::runtime_table_of]
```

These are not artifacts of the normalisation: `graph_orphans`/`run_with`/
`setting_node` genuinely do not carry `#[implements]` for these claims — a
leaf they each delegate to (`orphaned_specs`, `report_of`/`Status`,
`runtime_table_of`) does. This is README `:872`'s own worked concern ("an
entry point above leaf implementers cites the claim too") landing as real,
`warn`-level noise the day `conform` runs at `deny`: a cascade adding
`#[implements]` to these entry points is a later slice's own work, not this
one's — noted here as evidence the check has real teeth, not designed further.

**S2-op's method-owner drop, confirmed on the real dump.** Every `method@`
actor found (`GroupOutcome::is_vacuous`, `Form::of_slice`, `ChangeKind::of`,
three occurrences of `Project::setting_node`) has its owner segment correctly
dropped and its stripped path either matches an in-crate edge exactly (the
first three) or genuinely does not (`setting_node` itself never cites the
three claims that name it — a caller does, the same "entry point vs. leaf"
pattern above), confirming the heuristic against real data, not synthetic
fixtures alone.

**S2-noun is not measured here.** Computing it honestly needs
`lid_rs_shape::signatures()` joined against the dump's `IMPL` edges by file and
function — the same join `join_for`/`matching_signatures` already perform in
Rust, which this measurement's Python script does not reimplement (doing so
risks a second, divergent implementation of the exact join constraint 2
already governs). S2-noun's own real numbers are measured at Phase 7, by
`cargo lid-rs conform` itself once it exists — not guessed at here.

### Output and exit status

`Outcome` carries exactly two lists in this slice — `s2`, `unjoinable` — not
four: S1's own `s1`/`unmatchable` fields have nothing to write them yet
(`s1_findings` does not exist here), and an unwritten struct field is the
same dead-code failure an unread one is. `outcome_of` extends both from
`s2_finding_for`'s own `(Option<String>, Vec<String>)` per claim (the
`Option` flattened into at most one line). S1's own change adds its two
fields back beside a real writer for each, not before.

**Amended 2026-09-24 (step 5, change B).** `outcome_of` now extends both lists
from `s2_lines_for`'s own `(Vec<String>, Vec<String>)` per claim — plural
because a claim can carry an S2-op line and, independently, an S2-noun line
(Behaviour, "Composing S2-op and S2-noun per claim," above) — flattened the
same way, just with `.flat_map` in place of `.filter_map`:

```rust,ignore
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
        s2: per_claim.iter().flat_map(|(findings, _)| findings.clone()).collect(),
        unjoinable: per_claim.into_iter().flat_map(|(_, lines)| lines).collect(),
    })
}
```

`prefix`, already computed here for the `.spec`/`.name` crate-scope filter, is
threaded one parameter further into `s2_lines_for` for S2-op's own actor
normalisation — no new binding, the same value reused. `outcome_of` keeps its
own claim-less composition status (Decision "One claim, one deciding leaf").

Every S2 finding, one line, plus every `unjoinable` line, in crate-walk then
per-claim order — no further sort is claimed (Decision, "No stable sort
order, yet"). `conform_status(level: Level, s2_total: usize) ->
Result<(), String>` answers `Ok(())` unless `level == Level::Deny` and
`s2_total > 0` — one `if`, but two claims, not one, share it: at `Warn`, any
total answers `Ok(())`, whatever it is; at `Deny`, a zero total *also*
answers `Ok(())` — the deny path's own zero-finding case is no different
from warn's — and only a total above zero refuses, naming it verbatim. It
takes no `unjoinable` count at all, so no unjoinable edge could make its own
answer wrong — a fact about the signature, not a behaviour to claim
(Decision, below); S1's own change widens this to `s1_total + s2_total`.
**No committed document** — Decision, "The committed ratchet document is
out of scope."

## Per-claim disposition

**Second predictive review, before Phase 2 runs.** This section answers PO
ruling 7 (Context, above) in full — every claim `cargo-lid-rs/src/conformance/
spec.rs` carries today, disposed of by name — and R2's own demand for a
per-validator table over every test in `mod.rs`'s test module, so Phase 2 and
Phase 3 have a checklist rather than a prose narrative to work from.

**Third predictive review, after p5 (R-p5-1..6).** A review of the p5
validators (`5d32e1b`) found claim-level defects; the PO's rulings are
Decisions & Alternatives rows below, each tagged `p5 review, R-p5-N`, and the
redo they call for is "Redo after the p5 review," under Phases, below. After
that redo: **26** claims stay unchanged; **11** are renamed or carry a
`#[deprecated]` alias — eight reaching main and staying that way (unchanged
by this review), three branch-only (this document's own withdrawn
`S2LinesForOrdersItsFindingsOpThenNoun`,
`S2LinesForOrdersItsUnjoinableLinesOpThenNoun` and
`TheResolvedActorIsCrateRootedThenMethodOwnerStripped`, none of which ever
reached main, each replaced by its own successor and deleted by hand once
nothing cites it, before Phase 7); and this document proposes **28** new
claims outright **plus 3 successors** — the three names just listed, replaced
in the Claims: new table, below, by the successor each is aliased to.
`AnS2NounFindingNamesTheClaimAndSubjectVerbatim` keeps its own name and its
row in the renamed table below; only its sentence is reworded in place
(R-p5-3), stating both of `s2_noun_finding_text`'s own exact wordings rather
than one weaker paraphrase of both — not a fourth rename or successor.

**V1: every function and type named below is plain backticked text, never a
live intra-doc link.** `lld.md` is included whole into `cargo-lid-rs`'s own
rustdoc (`#![doc = include_str!("lld.md")]`), and every name in this
section's tables names code this document itself is proposing — most of it
not yet written, so a real link would be unresolved by construction until
Phase 3 lands it, and `phase-check 1` demands zero rustdoc errors from the
hand Phase 1 commit onward. The rule, stated once, in a double-backtick code
span so its own single backticks stay literal and it cannot resolve as a link
itself: `` Phase 2 writes each backticked function in a claim sentence as
[`name`](fn@crate::conformance::name), and each linked type as
[`T`](crate::conformance::T). `` — turning today's plain backticks into real,
resolvable links only once Phase 3 has given each name something to resolve
to.

### Claims: unchanged (26)

`AnyArgumentIsRejectedByName`, `AnAbsentConformanceNodeIsAnEmptyTable`,
`APresentConformanceObjectIsCarriedUnchanged`,
`AConformanceNodeThatIsNotATableIsRefusedNamingIt`, `AnAbsentLevelIsWarn`,
`TheStringWarnIsReadAsWarn`, `TheStringDenyIsReadAsDeny`,
`AnyOtherLevelIsRefusedNamingIt`, `AnImplLineParsesItsThreeFields`,
`ALineOfNeitherKindIsIgnored` (its own **validator's fixture** changes at
Phase 5 — the claim itself does not, Per-validator table below),
`ANameIsOwnedByACrateOnlyPastItsOwnDoubleColon`, `PackageHyphensBecomeUnderscores`,
`TheLastSegmentOfAPathIsAfterItsFinalDoubleColon`,
`ASignaturesFileIsRebasedAgainstTheWorkspaceRoot`, `AUniqueSignatureMatchJoinsTheEdge`,
`ZeroMatchesAnswerJoinZero`, `SeveralMatchesAnswerJoinManyCarryingTheCount`,
`AZeroOrMultipleJoinIsReportedNotChecked`, `AZeroMatchNamesTheClaimAndEdgeVerbatim`,
`AMultipleMatchNamesTheClaimEdgeAndCountVerbatim`,
`OnlyAnUnjoinableOutcomeBecomesAReportLine`,
`AnEdgeJoinsForAClaimOnlyWhenItCitesThatClaim`, `AWholeTokenMatchIsRequiredNotASubstring`,
`FindingsAtWarnNeverFailTheRun`, `FindingsAtDenyWithZeroTotalAnswerOk`,
`FindingsAtDenyFailNamingTheTotal` — none of these 26 link `ClaimRow`, and the
three once flagged as needing a Traceable addition need none: `AnImplLineParsesItsThreeFields`'s
`ImplEdge` link and `OnlyAnUnjoinableOutcomeBecomesAReportLine`'s two `JoinOutcome`
links all sit in the response, after `shall`, never in the clause that check
13's `subject()` reads. The one clause link among the three —
`AZeroOrMultipleJoinIsReportedNotChecked`'s own `Join::One`, before its first
comma — makes `Join`, not `JoinOutcome`, that claim's real subject, and `Join`
already derives `Traceable` for that reason (Shape below), unrelated to this
change. No type gains a new derive here; untouched otherwise.

### Claims: renamed, `#[deprecated]` alias (never chained), R1/R10/V2 corrected, R-p5-1/R-p5-2 add three

Every rename below gets a direct alias, **including the two this document
previously called "straight renames" with none** (R10: a citation still
living in `mod.rs` between Phase 2 and Phase 3/5 needs something to compile
against). No alias points at another alias — a citation is always repointed to
the real, final name, never to an intermediate one. **Every alias lands as a
Rust type alias (`#[deprecated] pub type Old = New;`), never a `#[derive(
Spec)]` struct kept with a deprecation on it** (V2): Phases 3, 4, 5 and 7 may
not write `spec.rs` at all (`phase/policy.rs:584-585`), so whatever Phase 2
writes there is final for the rest of the slice; a struct still deriving
`Spec` is a still-registered claim, and one with no `#[implements]` citing it
— which every renamed-away struct becomes the moment its old citation moves
or its citing function is deleted — fails check 10 at the gate with no later
phase able to fix it. A type alias is not itself a registered claim, so it
carries nothing for check 10 to ask an implementer of; only the real,
`Spec`-deriving struct at the alias's target does.

| Old name | New name | Cited on | New sentence |
|---|---|---|---|
| `AClaimLineParsesItsNameAndTrigger` | `AClaimLineParsesItsNameActorAndSubject` | `parse_dump_lines` | "When `parse_dump_lines` reads a line `LID-DUMP\tCLAIM\t<name>\t<verb>\t<trigger>\t<actor>\t<subject>` followed by any number of tab-separated template fields, the claims it answers shall carry one `ClaimRow` whose `name`, `actor` and `subject` are those three fields as written." |
| `NounInAParameterSatisfies` | `ASubjectInAParameterSatisfies` | `subject_satisfied_by` | "When `subject_satisfied_by` is given a signature and a noun, the answer it gives shall be `true` when one of the signature's parameter types holds that noun as a whole identifier token." |
| `EmptyTriggerHasNoS2Finding` | `AnEmptySubjectHasNoS2NounLine` | `s2_noun_lines` | "When `s2_noun_lines` is given a claim whose `subject` is empty, the pair it answers shall carry neither a finding nor an unjoinable line." |
| `AnySatisfyingImplementerIsNoFinding` | `AnySatisfyingFallbackImplementerIsNoFinding` (R1: named `s2_finding_for`/`trigger_satisfied_by`, both deleted) | `s2_noun_fallback` | "When `s2_noun_fallback` is given a claim whose `subject` is not empty and an edge that `cites_claim` accepts for that claim and that joins exactly one signature `subject_satisfied_by` accepts for the noun `subject_noun` answers for that `subject`, the finding it answers shall be `None`." |
| `NoSatisfyingImplementerIsOneFindingForTheClaim` | `NoSatisfyingFallbackImplementerIsOneFindingForTheClaim` (R1) | `s2_noun_fallback` | "When `s2_noun_fallback` is given a claim whose `subject` is not empty and no edge that `cites_claim` accepts for that claim and that joins exactly one signature `subject_satisfied_by` accepts for the noun `subject_noun` answers for that `subject`, the finding it answers shall be `s2_noun_finding_text`'s line for that claim, given no actor." |
| `TheReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges` | `TheFallbacksReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges` (R1) | `s2_noun_fallback` | "When `s2_noun_fallback` is given a claim whose `subject` is not empty, the unjoinable lines it answers shall be exactly the lines `unjoinable_line_of` answers for the edges `cites_claim` accepts for that claim, one per such edge that joins no single signature." |
| `AnS2FindingNamesTheClaimAndItsTriggerVerbatim` | `AnS2NounFindingNamesTheClaimAndSubjectVerbatim` (**p5 review, R-p5-3**: the claim's own name and its rename here are unaffected; its sentence is reworded in place below, stating both of `s2_noun_finding_text`'s own exact wordings — the claim was strictly weaker than its own Shape row and its two validators, which already pinned both exact lines) | `s2_noun_finding_text` | "When `s2_noun_finding_text` is given a claim and, where it has one, its actor, the line it answers shall be `<name>: S2-noun: the subject <subject> is in none of <actor>'s parameter or receiver types` where it is given an actor and `<name>: S2-noun: the subject <subject> is in none of its implementers' parameter or receiver types` where it is not, each named field the claim's own as written." |
| `OwnFunctionNameEqualToNounSatisfies` | `AFoundEdgeIsMatched` (**V2, settling round 2's own open question**: S2-op's exact-path match subsumes the retired function-name-equality check — the original ruling this document was drafted against — so the old claim is aliased to `actor_join`'s own `Matched` claim, its closest surviving descendant, the same non-identical-descendant pattern the five S2-noun-anchored rows above already use) | `actor_join` | "When `actor_join` is given a found edge (`Some`), the outcome it answers shall be `ActorJoin::Matched` carrying that edge." |
| `TheResolvedActorIsCrateRootedThenMethodOwnerStripped` (**p5 review, R-p5-2; branch-only** — this document's own claim, proposed under this name and never landed on main; its alias is deleted by hand once `cargo check` shows nothing cites it, before Phase 7, Decisions below) | `TheResolvedActorIsMethodOwnerStrippedThenCrateRooted` | `resolved_actor` | "When `resolved_actor` is given an actor and a prefix, the path it answers shall be `crate_rooted_actor`'s own answer for `without_method_owner`'s own answer for that same actor, and that same prefix." |
| `S2LinesForOrdersItsFindingsOpThenNoun` (**p5 review, R-p5-1; branch-only**, same reason) | `S2LinesForCarriesEachHalfsFinding` | `s2_lines_for` | "When `s2_lines_for` is given a claim, the findings it answers shall be exactly S2-op's own finding, if any, together with S2-noun's own finding, if any." |
| `S2LinesForOrdersItsUnjoinableLinesOpThenNoun` (**p5 review, R-p5-1; branch-only**, same reason) | `S2LinesForCarriesEachHalfsUnjoinableLines` | `s2_lines_for` | "When `s2_lines_for` is given a claim, the unjoinable lines it answers shall be exactly S2-op's own unjoinable line, if any, together with S2-noun's own unjoinable lines." |

**`parameters_carry_noun`'s own citation is repointed at Phase 3, directly to
`ASubjectInAParameterSatisfies`** — never to `NounInAParameterSatisfies` (an
alias by then), satisfying "no alias points at another alias" for a *code*
citation the same way it already holds for an *alias* target — and gains a
second citation, `ASubjectAbsentFromEveryParameterAnswersFalse` (S5), the
same commit its body moves to a temporary `todo!()` (Behaviour, "Amendment,"
above; Shape, below). Every other
`#[implements]` citation naming one of the eight old names above is repointed
the same way, in the same Phase 3 commit that deletes `trigger_satisfied_by`/
`s2_finding_line`/`s2_finding_text`/`s2_finding_for` (Behaviour, "Layer-0
skeleton," below) — `trigger_satisfied_by`'s own citation of
`OwnFunctionNameEqualToNounSatisfies` (`mod.rs:342`) is deleted along with the
function itself, not repointed to anything, since nothing about
function-name-equality survives for it to repoint to; the alias exists so
that, from Phase 2's own commit onward, the old name is a type alias, never a
still-registered `#[derive(Spec)]` struct check 10 could find with no
implementer.

### Claims: new (R3/R4/R6/R7/R8/R11/S3/S5/S6)

| Name | Cited on | Sentence |
|---|---|---|
| `AClaimLineTooShortToCarryActorAndSubjectIsIgnored` (S6: names `claim_row_in`, counts precisely) | `claim_row_in` | "When `claim_row_in` is given a line whose fields after `CLAIM` number fewer than five, the answer it gives shall be `None`." |
| `NoInCrateEdgeIsUnjoinableForS2Op` | `actor_join`/`unmatched_join` | "When `actor_join` is given no found edge and an empty in-crate set, the outcome it answers shall be `ActorJoin::NoInCrateEdge`." |
| `AnUnmatchedInCrateEdgeFailsS2Op` | `actor_join`/`unmatched_join` | "When `actor_join` is given no found edge and a non-empty in-crate set, the outcome it answers shall be `ActorJoin::Unmatched`." |
| `AnEmptyActorHasNoS2OpLine` | `s2_op_join` | "When `s2_op_join` is given a claim whose `actor` is empty, the outcome it answers shall be `None`." |
| `AnEdgeCitingAnotherClaimNeverMatchesForThisClaim` (R3) | `s2_op_join` | "When `s2_op_join` is given edges among which one citing a *different* claim has an item equal to the resolved actor, the outcome it answers shall not be `ActorJoin::Matched` through that edge." |
| `S2OpComparesTheActorInItsResolvedForm` (R3) | `s2_op_join` | "When `s2_op_join` searches its claim's own citing edges for a match, the value it compares each edge's `item` against shall be `resolved_actor`'s own answer for the claim's `actor`, never the actor as written." |
| `AMatchInAnotherCrateStillMatches` (R3) | `s2_op_join` | "When `s2_op_join` is given a citing edge whose item equals the resolved actor but which is not owned by the claim's own crate, the outcome it answers shall be `ActorJoin::Matched` carrying that edge." |
| `TheInCrateTestOnlySplitsUnjoinableFromFinding` (R3) | `s2_op_join` | "When `s2_op_join` finds no matching edge, the outcome it answers shall be `ActorJoin::NoInCrateEdge` when none of the claim's own citing edges is owned by its crate, and `ActorJoin::Unmatched` otherwise." |
| `OnlyAnUnmatchedActorBecomesAnS2OpFinding` | `s2_op_finding` | "When `s2_op_finding` is given an actor outcome, the line it answers shall be `Some` only for `ActorJoin::Unmatched`." |
| `NoInCrateEdgeBecomesAnS2OpUnjoinableLine` | `s2_op_unjoinable` | "When `s2_op_unjoinable` is given an actor outcome, the line it answers shall be `Some` only for `ActorJoin::NoInCrateEdge`." |
| `AnS2OpFindingNamesTheClaimAndActorVerbatim` | `s2_op_finding_text` | "When `s2_op_finding_text` is given a claim, the line it answers shall be `<name>: S2-op: the actor <actor> does not cite the claim`, each named field the claim's own as written." |
| `AnS2OpUnjoinableLineNamesTheClaimAndActorVerbatim` | `s2_op_unjoinable_text` | "When `s2_op_unjoinable_text` is given a claim, the line it answers shall be `<name>: S2-op: the actor <actor> cannot be joined against any in-crate implementer`, each named field the claim's own as written." |
| `ALeadingCrateBecomesTheClaimsOwnCrate` | `crate_rooted_actor` | "When `crate_rooted_actor` is given an actor beginning `crate::`, the path it answers shall be that actor with `crate` replaced by the given prefix." |
| `ANonCrateRootedActorIsUnchanged` (S5) | `crate_rooted_actor` | "When `crate_rooted_actor` is given an actor not beginning `crate::`, the path it answers shall equal that actor, unchanged." |
| `AMethodActorsCapitalisedOwnerSegmentIsDropped` | `without_method_owner` | "When `without_method_owner` is given a path whose second-to-last segment begins with an upper-case letter, the path it answers shall be that path with that segment removed." |
| `ALowerCaseSecondToLastSegmentIsUnchanged` (S5) | `without_method_owner` | "When `without_method_owner` is given a path whose second-to-last segment does not begin with an upper-case letter, the path it answers shall equal that path, unchanged." |
| `TheResolvedActorIsMethodOwnerStrippedThenCrateRooted` (R4; **successor, p5 review R-p5-2** — replaces this document's own withdrawn `TheResolvedActorIsCrateRootedThenMethodOwnerStripped`, aliased to it branch-only, Claims: renamed above) | `resolved_actor` | "When `resolved_actor` is given an actor and a prefix, the path it answers shall be `crate_rooted_actor`'s own answer for `without_method_owner`'s own answer for that same actor, and that same prefix." |
| `OnlyAMatchedActorJoinAnswersItsEdge` (R4) | `s2_op_matched` | "When `s2_op_matched` is given an actor outcome, the edge it answers shall be `Some` carrying that edge exactly for `ActorJoin::Matched`, and `None` for every other outcome, including no outcome at all." |
| `SelfReceiverWithMatchingOwnerSatisfies` | `receiver_is_self`/`owner_satisfies` | "When `owner_satisfies` is given a signature whose own first parameter is written `Self` and whose own owner, normalised, names the noun, the answer it gives shall be `true`." |
| `SelfAtALaterPositionDoesNotSatisfy` (S5) | `receiver_is_self` | "When `receiver_is_self` is given a signature whose first parameter is not written `Self` but whose second parameter is, the answer it gives shall be `false`." |
| `ASubjectAbsentFromEveryParameterAnswersFalse` (S5, pairs with `ASubjectInAParameterSatisfies`) | `parameters_carry_noun` | "When `parameters_carry_noun` is given a signature none of whose parameter types holds the noun, the answer it gives shall be `false`." |
| `AnOwnersWhitespaceAndGenericsAreStrippedBeforeComparing` (R7) | `normalized_owner` | "When `normalized_owner` is given an owner, the name it answers shall be that owner with whitespace removed, cut before its first `<`, and reduced to its last segment." |
| `AVariantShapedSubjectNamesItsOwningEnum` (R6) | `subject_noun` | "When `subject_noun` is given a subject whose last two segments are both capitalised, the noun it answers shall be the segment before the last." |
| `ANonVariantSubjectNamesItsOwnLastSegment` (S5) | `subject_noun` | "When `subject_noun` is given a subject whose last two segments are not both capitalised, the noun it answers shall be the subject's own last segment." |
| `AnUnjoinableActorEdgeReportsOnlyTheUnjoinableLine` (R8) | `s2_noun_via_actor` | "When `s2_noun_via_actor` is given an edge whose join outcome is unjoinable, the pair it answers shall carry that outcome's own line and no finding." |
| `OnlyAnUnsatisfiedSubjectBecomesAnS2NounFinding` (S3) | `s2_noun_finding_line` | "When `s2_noun_finding_line` is given whether the joined signature satisfies the subject, the line it answers shall be `Some` only when it does not." |
| `S2NounFallsBackWhenNoActor` (R3) | `s2_noun_lines` | "When `s2_noun_lines` is given a claim whose actor outcome is absent, the pair it answers shall be `s2_noun_fallback`'s own answer." |
| `S2NounReadsTheMatchedEdgesSignatureWhenTheActorMatched` (R3) | `s2_noun_lines` | "When `s2_noun_lines` is given a claim whose actor outcome is `ActorJoin::Matched`, the pair it answers shall be `s2_noun_via_actor`'s own answer for that edge." |
| `S2NounSkipsWhereS2OpMatchedNoEdge` | `s2_noun_lines` | "When `s2_noun_lines` is given a claim whose actor outcome is `ActorJoin::Unmatched` or `ActorJoin::NoInCrateEdge`, the pair it answers shall carry neither a finding nor an unjoinable line." |
| `S2LinesForCarriesEachHalfsFinding` (R4; **successor, p5 review R-p5-1** — replaces this document's own withdrawn `S2LinesForOrdersItsFindingsOpThenNoun`, aliased to it branch-only, Claims: renamed above) | `s2_lines_for` | "When `s2_lines_for` is given a claim, the findings it answers shall be exactly S2-op's own finding, if any, together with S2-noun's own finding, if any." |
| `S2LinesForCarriesEachHalfsUnjoinableLines` (R4; **successor, p5 review R-p5-1** — replaces this document's own withdrawn `S2LinesForOrdersItsUnjoinableLinesOpThenNoun`, aliased to it branch-only, Claims: renamed above) | `s2_lines_for` | "When `s2_lines_for` is given a claim, the unjoinable lines it answers shall be exactly S2-op's own unjoinable line, if any, together with S2-noun's own unjoinable lines." |

`Signature` is never linked in a clause above (R11) — every reference to it is
plain backticks; it is `lid_rs_shape`'s own type, and only a `Noun`-deriving
type of *this* slice's own may stand as a claim's subject.

### Per-validator table: every test in `mod.rs`'s `#[cfg(test)] mod tests`

| Test | Disposition | Claim(s) after |
|---|---|---|
| `any_argument_is_rejected_by_name` | keep | `AnyArgumentIsRejectedByName` |
| `an_absent_conformance_node_is_an_empty_table` | keep | `AnAbsentConformanceNodeIsAnEmptyTable` |
| `a_present_conformance_object_is_carried_unchanged` | keep | `APresentConformanceObjectIsCarriedUnchanged` |
| `a_conformance_node_that_is_not_a_table_is_refused_naming_it` | keep | `AConformanceNodeThatIsNotATableIsRefusedNamingIt` |
| `an_absent_level_is_warn` | keep | `AnAbsentLevelIsWarn` |
| `the_string_warn_is_read_as_warn` | keep | `TheStringWarnIsReadAsWarn` |
| `the_string_deny_is_read_as_deny` | keep | `TheStringDenyIsReadAsDeny` |
| `any_other_level_is_refused_naming_it` | keep | `AnyOtherLevelIsRefusedNamingIt` |
| `an_impl_line_parses_its_three_fields` | keep | `AnImplLineParsesItsThreeFields` |
| `a_claim_line_parses_its_name_and_trigger` | **repoint + rename** → `a_claim_line_parses_its_name_actor_and_subject`, Phase 5 (deleted at Phase 3 with the old `ClaimRow` shape it asserts on, rewritten at Phase 5 against 5+-field lines) | `AClaimLineParsesItsNameActorAndSubject` |
| `a_line_of_neither_kind_is_ignored` | **edit, Phase 5** — its own embedded `LID-DUMP\tCLAIM\tapp::auth::spec::Rejects\treturn\tcrate::auth::Credentials\n` line is 3 fields, parsed *and kept* under today's `>= 3` guard; under `>= 5` it is silently *not* a claim line's fixture any more (R2's own example) — the line must widen to 5+ fields to keep demonstrating "a good `CLAIM` line survives among ignored malformed ones," the test's own point | `ALineOfNeitherKindIsIgnored` (unchanged) |
| `a_name_is_owned_by_a_crate_only_past_its_own_double_colon` | keep | `ANameIsOwnedByACrateOnlyPastItsOwnDoubleColon` |
| `package_hyphens_become_underscores` | keep | `PackageHyphensBecomeUnderscores` |
| `the_last_segment_of_a_path_is_after_its_final_double_colon` | keep | `TheLastSegmentOfAPathIsAfterItsFinalDoubleColon` |
| `a_signatures_file_is_rebased_against_the_workspace_root` | keep | `ASignaturesFileIsRebasedAgainstTheWorkspaceRoot` |
| `a_unique_signature_match_joins_the_edge` | keep | `AUniqueSignatureMatchJoinsTheEdge` |
| `zero_matches_answer_join_zero` | keep | `ZeroMatchesAnswerJoinZero` |
| `several_matches_answer_join_many_carrying_the_count` | keep | `SeveralMatchesAnswerJoinManyCarryingTheCount` |
| `a_zero_or_multiple_join_is_reported_not_checked` | keep | `AZeroOrMultipleJoinIsReportedNotChecked` |
| `a_zero_match_names_the_claim_and_edge_verbatim` | keep | `AZeroMatchNamesTheClaimAndEdgeVerbatim` |
| `a_multiple_match_names_the_claim_edge_and_count_verbatim` | keep | `AMultipleMatchNamesTheClaimEdgeAndCountVerbatim` |
| `only_an_unjoinable_outcome_becomes_a_report_line` | keep | `OnlyAnUnjoinableOutcomeBecomesAReportLine` |
| `an_edge_joins_for_a_claim_only_when_it_cites_that_claim` | keep | `AnEdgeJoinsForAClaimOnlyWhenItCitesThatClaim` |
| `a_whole_token_match_is_required_not_a_substring` | keep | `AWholeTokenMatchIsRequiredNotASubstring` |
| `own_function_name_equal_to_noun_satisfies` | **delete, Phase 3** — calls `trigger_satisfied_by` directly, deleted; replacement written at Phase 5, over `actor_join`/`matched_join`, not a signature-name check at all (the old claim it cited is now a `#[deprecated]` type alias to the replacement's own claim, V2, not a struct this test could still cite even if kept) | `AFoundEdgeIsMatched` (replacement: e.g. `a_found_edge_is_matched`) |
| `noun_in_a_parameter_satisfies` | **repoint + rename** → `a_subject_in_a_parameter_satisfies`, Phase 5 — its own body calls `trigger_satisfied_by` directly (deleted), so Phase 3 removes the body and Phase 5 rewrites it calling `subject_satisfied_by`, same fixture shape | `ASubjectInAParameterSatisfies` |
| `empty_trigger_has_no_s2_finding` | **delete, Phase 3** — calls `s2_finding_for` directly, deleted; replacement at Phase 5 over `s2_noun_lines`'s own empty-subject guard | `AnEmptySubjectHasNoS2NounLine` (replacement: `an_empty_subject_has_no_s2_noun_line`) |
| `any_satisfying_implementer_is_no_finding` | **delete, Phase 3** — calls `s2_finding_for`; replacement over `s2_noun_fallback` | `AnySatisfyingFallbackImplementerIsNoFinding` (replacement: `any_satisfying_fallback_implementer_is_no_finding`) |
| `no_satisfying_implementer_is_one_finding_for_the_claim` | **delete, Phase 3** — calls `s2_finding_for`; replacement over `s2_noun_fallback` | `NoSatisfyingFallbackImplementerIsOneFindingForTheClaim` (replacement: `no_satisfying_fallback_implementer_is_one_finding_for_the_claim`) |
| `the_report_lines_are_exactly_the_unjoinable_lines_of_the_claims_own_citing_edges` | **delete, Phase 3** — calls `s2_finding_for`; replacement over `s2_noun_fallback` | `TheFallbacksReportLinesAreExactlyTheUnjoinableLinesOfTheClaimsOwnCitingEdges` (replacement: `the_fallbacks_report_lines_are_exactly_the_unjoinable_lines_of_the_claims_own_citing_edges`) |
| `an_s2_finding_names_the_claim_and_its_trigger_verbatim` | **repoint + rename** → `an_s2_noun_finding_names_the_claim_and_subject_verbatim`, Phase 5 — calls `s2_finding_text` directly (deleted); Phase 3 removes the body, Phase 5 rewrites it over `s2_noun_finding_text` | `AnS2NounFindingNamesTheClaimAndSubjectVerbatim` |
| `findings_at_warn_never_fail_the_run` | keep | `FindingsAtWarnNeverFailTheRun` |
| `findings_at_deny_with_zero_total_answer_ok` | keep | `FindingsAtDenyWithZeroTotalAnswerOk` |
| `findings_at_deny_fail_naming_the_total` | keep | `FindingsAtDenyFailNamingTheTotal` |
| `the_resolved_actor_is_crate_rooted_then_method_owner_stripped` | **repoint + rename, p5b (p5 review, R-p5-2)** → `the_resolved_actor_is_method_owner_stripped_then_crate_rooted`; gains the distinguishing fixture, actor `crate::run` with prefix `App` answering `App::run` | `TheResolvedActorIsMethodOwnerStrippedThenCrateRooted` |
| `s2_lines_for_orders_its_findings_op_then_noun` | **repoint + rename, p5b (p5 review, R-p5-1)** → `s2_lines_for_carries_each_halfs_finding`; same fixtures, no longer read as proving an order between the two halves | `S2LinesForCarriesEachHalfsFinding` |
| `s2_lines_for_orders_its_unjoinable_lines_op_then_noun` | **repoint + rename, p5b (p5 review, R-p5-1)** → `s2_lines_for_carries_each_halfs_unjoinable_lines`; same fixtures, no longer read as proving an order between the two halves | `S2LinesForCarriesEachHalfsUnjoinableLines` |
| `self_at_a_later_position_does_not_satisfy` | **gains a fixture, p5b (p5 review, R-p5-4)** — a first parameter `&SelfRef`, second parameter `Self`, answering `false`: a whole-token `Self` told apart from a substring match; no claim change | `SelfAtALaterPositionDoesNotSatisfy` (unchanged) |

**New validators with no predecessor test**, written at Phase 5 against the
new claims table above and none other: `NoInCrateEdgeIsUnjoinableForS2Op`,
`AnUnmatchedInCrateEdgeFailsS2Op`, `AnEmptyActorHasNoS2OpLine`,
`AnEdgeCitingAnotherClaimNeverMatchesForThisClaim`,
`S2OpComparesTheActorInItsResolvedForm`, `AMatchInAnotherCrateStillMatches`,
`TheInCrateTestOnlySplitsUnjoinableFromFinding`,
`OnlyAnUnmatchedActorBecomesAnS2OpFinding`,
`NoInCrateEdgeBecomesAnS2OpUnjoinableLine`,
`AnS2OpFindingNamesTheClaimAndActorVerbatim`,
`AnS2OpUnjoinableLineNamesTheClaimAndActorVerbatim`,
`ALeadingCrateBecomesTheClaimsOwnCrate`, `AMethodActorsCapitalisedOwnerSegmentIsDropped`,
`OnlyAMatchedActorJoinAnswersItsEdge`, `SelfReceiverWithMatchingOwnerSatisfies`,
`AnOwnersWhitespaceAndGenericsAreStrippedBeforeComparing`,
`AVariantShapedSubjectNamesItsOwningEnum`, `AnUnjoinableActorEdgeReportsOnlyTheUnjoinableLine`,
`S2NounFallsBackWhenNoActor`, `S2NounReadsTheMatchedEdgesSignatureWhenTheActorMatched`,
`S2NounSkipsWhereS2OpMatchedNoEdge`,
`AClaimLineTooShortToCarryActorAndSubjectIsIgnored`. **Not this list, after the
p5 review (R-p5-1/R-p5-2):** `TheResolvedActorIsMethodOwnerStrippedThenCrateRooted`,
`S2LinesForCarriesEachHalfsFinding` and `S2LinesForCarriesEachHalfsUnjoinableLines`
— each now repoints an existing p5 validator instead, at p5b (Per-validator
table, above), rather than getting a fresh no-predecessor test.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| SPLIT: S1 is a second change | This slice ships `run`, config, dump/parse, the crate-scope filter, the join, S2, `conform_status` — no `syn` dependency; S1 (the `syn::Type` matcher) is `lld/conformance--s1`, its design kept compacted in Deferred item 1 | One slice for both checks, as originally drafted | A third review counted ~42 claims across the original draft — roughly twice a typical slice's size — and found the risk concentrated in one place: Phase 5's red run and check 12's mutant plan both scale with the claim count, and the recursive `syn` structural matcher is the riskiest part of the whole document to get right the first time. Splitting it out leaves this slice at ~30 claims, close to a typical slice's size, with S1's own change free to be reviewed and gated on its own. |
| Every 3+-way decision is a flow dispatcher, not a copied `shape_report` leaf | Each such function's arms pass only bound values (paths/references), making it flow and rule-A-exempt | Mirror `shape_report::level_of`/`table_of` verbatim | `cargo-lid-rs/docs/intent/shape.md:98-104` already lists both as Rule A findings today — copying their shape imports a pre-existing defect into a slice whose baseline is 0. |
| `run`'s body binds the intermediate `project` first | `no_arguments(args)?; let project = Project::load()?; report(&project)` | `shape_report::run`'s own `no_arguments(args)?; report(&Project::load()?)` | The latter's argument is a reference to a call, not a path — `is_admitted_argument` rejects it, F3 fails, and it is *already* an unmarked Rule B finding in HEAD's `shape.md:304`. This is the crux this document resolves with evidence, not assumption. |
| Config readers take domain types (`&Value`), not `&str` | `level_spelled(spelled: &Value)`, `table_of(node: Option<Value>)` | Extract `&str`/pattern-matched primitives before calling | Making these flow (to escape rule A's arity check) makes rule V apply to them; `&str` is denied, `&Value` is not — the fix is the parameter type, not the control flow. |
| The join key | `(file, function)`, rebased against the **workspace** root | Fold in `Signature.owner`; parse `Edge.item`'s module path; rebase against a manifest directory | `Edge.item` carries no `impl` qualifier at all (`expand.rs:475-478`); `Edge.file` (`file!()`) is workspace-root-relative, confirmed by `shape_report::report`'s own rebasing and its `"app/src/lib.rs"` fixtures. |
| Zero/multiple join matches | Reported in a separate `unjoinable` list, no finding, no guess | Skip silently; pick the first match | Silence hides an unverifiable citation; guessing among several signatures is the "parse Rust source to resolve a name" constraint 2 forbids. |
| S2 scope and meaning | Per claim; satisfied by an implementer's own function name equalling the trigger, or the noun in a parameter | Per implementer, matching S1's own scope (README's literal text); noun-only | **Superseded 2026-09-24 (step 5, change B)** — see "S2-op and S2-noun scope and meaning," below; kept for the record. The worked example checks the trigger once per claim (`:1541-1544`) — README's own scope. The function-name disjunct is added because this workspace's own claims name function triggers (`lid-rs-shape/src/spec.rs:144`), a divergence for tenet 1 (Deferred). |
| `ClaimRow` carries only `name`/`trigger` | `verb` and the template fields are read from the line's own tokens but not stored | Parse and store all four fields now, fixing the full `CLAIM` line format as this slice's own claim | **Superseded 2026-09-24 (step 5, change B)** — see "`ClaimRow` drops `trigger` for `actor`/`subject`," below; kept for the record. Nothing here reads `verb` or a template — an unread struct field fails `-D warnings`' dead-code lint the moment it exists. Fixing the full line format is S1's own claim to make, made against the fields S1 actually consumes, not guessed at here. |
| A second `level_of`/`table_of`/`rebased`, not shared ones | `conformance` owns small private copies | Extract shared `Project` helpers | `shape_report` "carries its own `Config`" (PO ruling 1) precisely so no phase touches another slice's module; three-to-five-line duplicates are cheaper than the coupling — Deferred once a third caller wants the shape. |
| One capture, parsed twice | `IMPL` and `CLAIM` lines both parsed from one run this slice makes itself | Call `mutants::dump_registry` for edges, a second run for claims | `dump_registry`'s `Registry` never carries `CLAIM` data; reusing it needs a second run anyway, so parsing both kinds from the one run already needed duplicates only the trivial five-field split, not a subprocess. |
| The crate-prefix filter is its own pure leaf (`owned_by_crate`), tested on synthetic names | A named function with its own claim, called from both `ClaimRow.name` and `ImplEdge.spec` filtering | Leave the `.starts_with(&format!(...))` check inline at each call site | An inline check has no name a claim can cite and no unit a validator can call without a real dump; a synthetic-name test is cheap and exact, and the boundary bug it guards (a differently-named crate sharing a prefix) is exactly the kind a real dump may never happen to exercise. |
| The crate-prefix heuristic, not the metadata field | `crate_module_prefix` replaces `-` with `_` | Expose the lib target's real `cargo metadata` name (confirmed present: `"cargo_lid_rs"`) through a new `Project`/`Crate` door | The field exists in `cargo metadata`'s JSON but no door this slice can reach without widening `project.rs`, outside this slice's path policy. Correct today; wrong under an explicit `[lib] name` — Deferred. |
| `aliases` is deferred, not read | `Config` carries `level` alone | Read and apply `aliases` now | Applying an alias means re-running the structural match against the alias's own written text — a second matching pass this document has not designed. README calls the false positive "loud, not silent" and acceptable at `warn`. |
| Per-slice levels are deferred | One workspace-wide `level` | Build `.conformance.slices` now | `shape.slices` needed a committed per-crate document with real counts first; this slice ships no committed document, so there is no ramp to narrow yet. |
| The committed ratchet document is out of scope | `conform` prints and exits; no `conformance.md` is written | Ship it now, mirroring `shape.md` | A real, known cost: README says a `warn` level is only a ramp if a count is committed. `shape_report` staged the identical choice across two changes; combining a rendering/writing subsystem with the S1/S2 matching logic risks "is this one slice?" |
| No stable sort order, yet | Crate-walk, then per-claim order | Reuse `shape_report::key_of`'s total order | That sort exists to make a printed report and a written document agree; with no document, a claimed order asserts nothing this slice checks. |
| Crate scope (walk and filter fields) | Every library member via `shape_report::crates_of`, reused unchanged; `ClaimRow.name` and `ImplEdge.spec` filtered by `owned_by_crate` | Reimplement the walk; filter `.item` instead of `.spec` | `crates_of` already carries `ThePopulationIsEveryLibraryMemberAtItsManifestDirectory` — reused, no new claim. `.item` is the *citing* function's own path, not the cited claim's `NAME`; filtering it would scope by the wrong crate on every cross-crate implementation. |
| Visibility: everything private except `run` | `run` is `pub` and flow (see the crux); every other item is private | Mark every public leaf `#[leaf]`, mirroring `shape_report`'s wide `pub` surface | `shape_report`'s `pub` surface exists because other modules call into it (`phase::mod.rs` calls `shape_report::document_path`); nothing outside this module calls anything but `run`. Private costs nothing a claim needs — `cargo doc --document-private-items` (already in the gate) resolves a claim's doc-link to a private item, and `#[cfg(test)]` validators live inside the module regardless. |
| No classifier-steering | A construct is chosen for what the code naturally does; a genuinely-flow function whose signature carries a denied primitive is fixed by a domain type, by taking the value it was extracted from, or by naming the decision out as its own flow dispatcher — never by an atypical construct (manual slicing over `strip_prefix`, an unneeded guard, a bare-path arm in place of a real call) picked because of how the shape pass would read it | An earlier draft's `stripped_arrow` (hand-sliced instead of `strip_prefix`, to force a non-call arm) and its framing of a since-removed `template_matches`/`verdict_of` as "deliberately" left as leaves | Choosing a construct because of its effect on classification is evading rule V, not satisfying it — the same class as suppressing a lint (PO ruling). `join_outcome`, `outcome_satisfies`, `s2_noun_finding_line` (**amended 2026-09-24, step 5, change B** — was `s2_finding_line`), above, are this slice's own corrected shapes; S1's own change (Deferred item 1) inherits the same rule for `type_matches`/`parsed_verdict`. |
| One claim, one deciding leaf; a pure composition cites none | `config_of`, `dump`, `outcome_of`, `report` carry no claim of their own — the leaf→claims list simply has no entry for them | Let a composing function restate or summarize the claims of the leaves it calls | A restated claim is a second place the same fact can go stale, and `UnvalidatedSpecsFailTheGraphCheck` (Phase 7) refuses a claim with no possible validator outright — a subprocess call or a pure composition over already-claimed leaves has neither a unit to validate it nor a fact of its own to state. |
| Measuring the subprocess composition | `dump`, `outcome_of` and `report` are exempted from check 12 in `.cargo/mutants.toml`'s `exclude_re` | Cite them anyway, accepting they have no possible validator; mock the subprocess to unit-test `dump`; rely on check 12's module/full-suite fallback for a mutant inside them, same as any untraced code (`mapping.rs::plan_for_mutant`'s own fallback) | A claim `UnvalidatedSpecsFailTheGraphCheck` (Phase 7) refuses outright is worse than no claim, and a real `cargo test` subprocess in a unit test is slow and fragile — the same tradeoff `mutants::dump_registry` already makes uncontested in this codebase. The fallback was expected to cover a mutant inside them the way it covers other untraced code, but the gate disproved it: job `6029f0a` left four survivors across the three functions — `dump` runs a real subprocess no in-process test reaches, and `outcome_of`/`report` compose only over `dump` and over leaves already claimed and validated elsewhere, so neither holds a branch a module or full-suite run exercises differently. The exemption is written as an `exclude_re`, not `#[mutants::skip]`, for the same reason `coach::read_line`'s is (`cargo-lid-rs/src/coach/lld.md` § Decisions & Alternatives, "Measuring the terminal read"): the attribute needs the `mutants` crate in `[dependencies]`, which tenet 3 refuses while a constrained option works. |
| `empty_table`'s equivalent mutant | Exempted from check 12 in `.cargo/mutants.toml`'s `exclude_re` | Inline `Ok(Map::new())` into `table_of`'s `None` arm, deleting `empty_table` | Its only mutant, `Ok(Default::default())`, is equivalent — `Map::default()` is `Map::new()` — so no test can ever distinguish the two; the survivor names nothing a claim could state. Inlining removes the function but not the problem: `Ok(Map::new())`'s own argument to `Ok` is the call `Map::new()`, not a bound value, and a call is not an admitted argument (`is_admitted_argument`, `lid-rs-shape/src/rule.rs:201-212`) — `table_of`'s `None` arm would stop being admitted, `table_of` would lose flow status, and its existing three arms would trip rule A as a leaf. |
| Edges are filtered to a claim's own citing edges before joining or matching | `cites_claim(edge: &ImplEdge, claim: &ClaimRow) -> bool` (`edge.spec == claim.name`); `s2_noun_fallback` (**amended 2026-09-24, step 5, change B** — was `s2_finding_for`) filters `edges` through it before calling `join_for`/`join_outcome` for that claim; **`s2_op_join` (amended again, PO-1 fix)** filters `edges` through it into `citing` before searching for a match or deciding `in_crate`, in place of an earlier draft that searched `edges` unfiltered | Filter or group edges by claim inside `outcome_of` | `outcome_of` carries no claim of its own (Decision, "One claim, one deciding leaf") — deciding which edges belong to which claim there would be a decision with nowhere to record it. `s2_noun_fallback` and `s2_op_join` are each already the per-claim decision's own home, so `cites_claim` is that decision's own leaf, citable and validatable, exactly where the join or match it gates lives — a Phase 2 review found `s2_finding_for`'s join running unfiltered, joining any implementer to any claim, and a later review of this document found `s2_op_join`'s own match running unfiltered the same way (Behaviour, "Fatal defect found and fixed," above) before either reached a human's own read. |
| `signature_of` has no caller in this slice | Deleted; `lld/conformance--s1`'s own change (Deferred item 1) adds it back beside `s1_findings`, its first real consumer | Route `outcome_satisfies` through it instead of matching `JoinOutcome` directly | Nothing here calls it — an unread signature extractor is exactly the dead-code shape `-D warnings` refuses. Rerouting `outcome_satisfies` through it would reshape a leaf that is already correct and settled, purely to manufacture the extractor a caller — solving the wrong problem. |
| **(step 5, change B)** S2-op and S2-noun scope and meaning | Two independent checks sharing one total: S2-op matches the actor, by exact path, against the claim's own citing edges (whichever crate each lies in); S2-noun reads the subject against the actor's own joined signature, falling back to every citing edge's joined signature only where the claim names no actor | Keep one combined check reading `trigger`; score S2-noun against every citing edge even when an actor is named; match against every edge in the crate rather than the claim's own citing edges (the fatal defect found and fixed, above) | README `:872` states the split by name (S2-op/S2-noun) and states S2-noun's own scope as "the actor's parameter or receiver types... not reached through `self`" — reading every implementer once an actor exists would silently widen the check past what the claim's own actor commits to. A claim's own citing edges, not the crate's whole population, is what "the actor... cite the claim" (S2-op's own finding text) can honestly mean. |
| `ClaimRow` drops `trigger` for `actor`/`subject` | `ClaimRow { name, actor, subject }`; `claim_row_in`'s guard widens to `rest.len() >= 5` | Keep `trigger` alongside the new fields; leave the guard at `rest.len() >= 3` | Nothing left in this slice reads `trigger` once S2-op/S2-noun replace the old search — an unread field fails `-D warnings`. The widened guard rejects a line shorter than five fields outright (a pre-change-A `CLAIM` line with **no** template at all is four fields, `name`/`verb`/`trigger` plus nothing, and is genuinely too short); **it does not, and cannot, distinguish a pre-change-A line carrying exactly two templates** — also five fields (`name`, `verb`, `trigger`, and two templates) — from a change-A-shaped line at the field-count level alone (Decision, "A cross-version dump is out of scope," below, is why this is not fixed here). |
| A cross-version dump is out of scope | `claim_row_in` reads `rest[3]`/`rest[4]` as `actor`/`subject` on any line of five or more fields, trusting that a five-field line is change-A-shaped | Disambiguate a pre-change-A five-field line from a change-A one by some further rule (e.g. requiring a `fn@`/`derive@`/`macro@`/`method@` prefix on `rest[3]`, absent from a raw template) | `conform` ships inside `cargo-lid-rs`, built from the same workspace commit as every crate whose dump it reads (`lid-rs`, `cargo-lid-rs`, `lid-rs-shape`, `lid-rs-pipeline` are workspace members, not independently versioned or installed) — a dump line pre-dating change A can only be produced by a binary older than this workspace's own `Cargo.lock`, which `conform` never runs against. The two-template-and-five-field case is real and is not caught, but it is unreachable on any dump this tool will ever actually read; disambiguating it anyway would be solving a problem this workspace's own single-version architecture already forecloses, at the cost of a rule this document would then owe a claim and a fixture for. |
| S2-op matched by exact path, actor rooted at the claim's own crate, a `method@` owner segment dropped by casing | `crate_rooted_actor`/`without_method_owner`, composed as `resolved_actor` | Match by the actor's last segment alone; leave `crate::` unrooted and compare `Edge.item`'s own suffix | Last-segment matching is the landed trigger rule this change retires precisely because it is ambiguous across modules — the PO ruling this document was drafted against. `Edge.item` is always crate-rooted (`module_path!()`); an unrooted actor could never equal it for any real claim. |
| A claim names what its own function observes (R11) | A claim's own sentence, and its own name, are checked against what its cited function's body can actually see and compare — never against what an earlier draft *intended* the surrounding call graph to have already established | Name a claim for the overall behaviour a group of functions jointly produces, even where one member of the group never itself touches the fact the name asserts | An earlier draft of this document named `actor_join`'s `Matched` claim `AnInCrateEdgeMatchingTheActorSatisfiesS2Op` — but `actor_join` never compares anything against the actor; that comparison (`edge.item == target`) already happened inside its caller, `s2_op_join`, before `actor_join` is ever called with the answer. A reader citing the claim on `actor_join` alone, without also reading `s2_op_join`, would be told a fact `actor_join`'s own body cannot support. Renamed to `AFoundEdgeIsMatched` — what `actor_join` can actually observe, a found edge or its absence — and `S2OpComparesTheActorInItsResolvedForm` (Claims: new, above) states the actor comparison itself, on `s2_op_join`, where it is actually made. |
| A `derive@`/`macro@` actor is reported UNJOINABLE by whether *any of the claim's own citing edges* lies in its own crate, not by reading a mark kind | `ActorJoin::NoInCrateEdge`, tested inline in `s2_op_join` over `citing` — the claim's own edges — not `edges` — the crate's whole population (`owned_by_crate` reused on `.item`) | Widen the dump again to carry the actor's own mark kind; match `derive@`/`macro@`-shaped actor text (e.g. a bare crate-root path); test the whole crate's edge population rather than the claim's own citing edges (the fatal defect found and fixed, above) | The dump does not carry the mark kind today (`Link.operation` is a bare `bool`, `lid-rs-macros/src/claim/mod.rs:718-724`) — widening it is change A's own follow-up to propose, not this document's to invent. The structural signal already available (the claim's own citing edges, none in-crate) exactly identifies every one of the 15 `NoInCrateEdge` claims actually read by hand as a hand-registered proc-macro claim, out of the full set of 84 the Facts measurement counted (Facts, above — 15 read, not all 84), with no case among those 15 misclassified in either direction — and, scoped to the whole crate rather than the claim's own edges, could in practice never fire at all (the fatal defect). |
| The citing filter, the in-crate filter, and the exact-item search are written inline in `s2_op_join`, not as named leaves | `s2_op_join`'s own body computes all three, already a leaf on its empty-actor guard alone | `citing_edges`/`in_crate_edges`/`actor_edge` as their own functions, mirroring `matching_signatures` | Each would need a `&ClaimRow`/bare `prefix`/`target: &str` parameter with no domain type to substitute (unlike `many_join`'s own `usize`-avoiding fix); `s2_op_join` is unconditionally a leaf already, so nothing is gained by extracting them and a real rule-V question is avoided instead of resolved. |
| The function-name disjunct is retired, subsumed into S2-op | `subject_satisfied_by` drops the "signature's own function name equals the noun" arm `trigger_satisfied_by` had; `owner_satisfies` (self-receiver, owner names the subject) replaces it | Keep both disjuncts on the noun check, now reading `subject` in place of `trigger` | A `method@` actor already resolves to its own implementer's exact path (S2-op); re-deriving "the function's own name equals the subject" inside S2-noun would recheck the same fact through a second, weaker path (a name match, not a path match) for no claim this document can state that S2-op does not already state better. |
| S2-op and S2-noun print two lines, share one total | Both write into `Outcome.s2`/`.unjoinable`, no new fields | A second pair of `Outcome` fields (`s2_op`, `s2_noun`) and a second total | PO ruling: "one check 20, two halves" — README states check 20 once; a claim failing both halves is one claim short of conformance, not two, and `conform_status`'s own signature (`s2_total: usize`) is unwidened by this change. |
| S2-noun skips entirely where S2-op named an actor but matched no edge | `s2_noun_lines` answers `(None, Vec::new())` for `ActorJoin::Unmatched`/`NoInCrateEdge`, never falling back to searching every citing edge | Fall back to the full search whenever S2-op fails, actor or not | The fallback search is README's own *no-actor* scope ("with no actor, \[sought\] among its implementers"); running it after a *named* actor failed to cite would silently substitute a different implementer for the one the claim's own actor commits to, and double-report the same defect S2-op's own line already names. |
| **(step 5, change B revision)** Shape rows are verified against the real classifier, not argued from the rule text alone | Every new or changed function in this revision was written in its natural form (no construct picked to steer a classification) into a scratch crate depending on `lid-rs-shape` by path, then run through the real `lid_rs_shape::classify`/`check`; each row below states the measured `flow`/`leaf` and `first_failed`, in the style `lid-rs-macros/src/noun_assertion/lld.md`'s own Shape table already uses ("verified: …") | Keep hand-tracing `rule.rs`/`violations.rs` prose only, as the first draft of this section did | A hand trace of this exact section previously misread `actor_join`'s own bare `bool` parameter as safe (mirroring `many_join`'s `usize`-avoiding fix) when `bool` is itself one of rule V's `DENIED` names — the real classifier caught it immediately (`RuleV { function: "actor_join", saw: "the parameter written `bool`, denied as `bool`" }`) where the hand trace had not; a second hand-traced number (`crate_rooted_actor`'s claimed `F6`) was also wrong, corrected to the measured `F3` below. The Decision "No classifier-steering" already forbids picking a construct *for* its classification; this one adds that the classification itself must be measured, not reasoned about, once a real tool exists to measure it. |
| A `Self`-typed first parameter cannot be told apart from a genuine receiver | `receiver_is_self` reads only `signature.parameters.first()`, narrowing but not eliminating the ambiguity; the residual case is recorded, not hidden | Read `parameters_carry_noun(signature, "Self")` over every parameter (the first draft's own reading); widen `Signature` itself to record which entry, if any, was the receiver | `lid-rs-shape/src/signature.rs:32-46`'s `parameter_tokens`/`written_type` map every input — `syn::FnArg::Receiver` and `syn::FnArg::Typed` alike — through the same string extraction, keeping neither the binding pattern nor which variant produced it; only position survives, and Rust's own grammar places a receiver first when a function has one. Checking every position let a non-receiver `fn merge(&self, other: Self)`-style second parameter falsely satisfy through `other`; checking only the first removes that case. The residual — a receiver-less function whose own first parameter happens to be typed `Self` — needs `Signature` itself widened to resolve, which is `lid-rs-shape`'s own slice to make (the same class of gap Deferred item 10 already names for rule V's own wrapper recognition), not invented here. Its consequence is bounded: `owner_satisfies` feeds only the OR `subject_satisfied_by` builds from it, whose sole effect is to suppress a finding — the residual case can produce a false satisfaction, never a false finding. |
| The two split claims' aliases point to their S2-noun successor | `#[deprecated]` alias, never chained: `EmptyTriggerHasNoS2Finding` → `AnEmptySubjectHasNoS2NounLine`; `AnS2FindingNamesTheClaimAndItsTriggerVerbatim` → `AnS2NounFindingNamesTheClaimAndSubjectVerbatim` | Alias each to its S2-op successor instead (`AnEmptyActorHasNoS2OpLine`, `AnS2OpFindingNamesTheClaimAndActorVerbatim`); leave both unaliased, letting Phase 2 hand-edit every citation of the old names in one pass | The alias exists only to keep existing citations compiling until each is repointed to its own real new home — it states no claim of equivalence between old and new. The retired trigger rule searched every joined implementer's own parameters for the trigger; S2-noun's fallback (`s2_noun_fallback`) still does exactly that, replacing `trigger` with `subject` — its closer descendant by behaviour, not merely by name. Aliasing to the S2-op side would point a noun-shaped citation at an actor-matching claim sharing none of its own meaning. **S7 correction:** the reason to alias rather than hand-edit every citation at Phase 2 is not that Phase 2 *cannot* reach `mod.rs` — it can, through its own `forced_edit_scope` (`policy.rs:1780-1782`), whose widened row already includes the module file alongside `spec.rs`. The real reason is the recipe `phase-8.md:6-13` itself prescribes: an alias lets each citation be repointed by the phase that is naturally already touching that line — Phase 3 rewriting the function's own body, Phase 5 rewriting the validator that calls it — one at a time, in the commit that already has a reason to change that line, rather than a single Phase 2 sweep that touches lines no other part of Phase 2's own work otherwise needs. |
| A retired claim with no living fact still becomes a type alias, never a kept `#[deprecated]` struct (V2) | `OwnFunctionNameEqualToNounSatisfies` is a direct, non-chained `#[deprecated]` type alias to `AFoundEdgeIsMatched` | Keep it as a `#[derive(Spec)]` struct, `#[deprecated]`, deleted at Phase 3 once its sole citation (`trigger_satisfied_by`) is removed | Phases 3, 4, 5 and 7 may not write `spec.rs` at all (`phase/policy.rs:584-585`) — Phase 2's own commit is the only chance to settle this claim's shape for the rest of the slice. A `#[derive(Spec)]` struct is a registered claim regardless of `#[deprecated]`; the moment its one citation is deleted (Phase 3) it becomes a claim with no implementer, and check 10 fails at the gate with no later phase able to add one back. A type alias carries no registration of its own — check 10 has nothing to ask an implementer of — so the same "point directly at the real name, never chained" recipe (`phase-8.md:6-13`) that already governs every other rename here settles this one too, even though nothing about the old claim's own fact literally survives; the alias records which claim inherits its citation slot, not an equivalence of meaning. |
| **(S1, supersedes R5/V3) Every new-or-changed body goes to `todo!()`, uniformly, Phase 3 through Phase 7 — no exception** | `claim_row_of`, `claim_row_in` and `outcome_satisfies` are reset to `todo!()` like every other new-or-changed body; each skeleton names its own parameters in its `todo!()` panic message (Layer-0 skeleton constraint — a bare `todo!()` classifies as flow, not a leaf) | R5/V3's own three kept bodies (PO ruling 8, superseded), justified by a per-claim red path table proving each still reddens | **The PO reverses their own prior V3 acceptance.** R5/V3's reasoning was sound on its own premise — resetting the three costs churn with no claim gaining coverage a `todo!()` reset would not already give it — but it answered a question that does not arise here: `conform` is on no phase-check's own path (`grep -rn conform cargo-lid-rs/src/phase` is empty), so no phase check *executes* any of the three either way, kept or reset. With nothing to protect, the kept-body exception buys only the freedom to skip re-proving three functions at Phase 6 — at the cost of the very red-path table this row required, which drifted from the steps it was meant to summarize twice across rounds 3 and 4. Simplifying removes the drift's own cause: uniform `todo!()` makes every new-or-renamed claim's validator red by construction, with no function-by-function kept/reset table to keep in sync. An unchanged claim's validator calling into a now-`todo!()` function goes collaterally red between Phase 3 and Phase 7 — accepted, the same churn R5/V3 already conceded, closed when Phase 7 implements the leaf. The per-claim red path table this row's predecessor required collapses to one governing sentence (Phases, below). |
| **(p5 review, R-p5-1)** `s2_lines_for`'s two claims restate inclusion, not order | `S2LinesForOrdersItsFindingsOpThenNoun`/`S2LinesForOrdersItsUnjoinableLinesOpThenNoun` renamed to `S2LinesForCarriesEachHalfsFinding`/`S2LinesForCarriesEachHalfsUnjoinableLines` (Claims: renamed and Claims: new, above), each a direct `#[deprecated]` alias, branch-only, deleted once nothing cites it, before Phase 7 | Retiring the two claims outright, leaving the S2-op/S2-noun composition unguarded against a dropped half; rewording each in place under its own old name, which would still name an order | S2-op emits a finding only for `ActorJoin::Unmatched` and an unjoinable line only for `ActorJoin::NoInCrateEdge`; for both, `S2NounSkipsWhereS2OpMatchedNoEdge` makes S2-noun emit nothing — no claim's own pair of lists ever holds lines from both halves, and a `s2_lines_for` body with its own `chain` reversed passes both order validators unchanged. The LLD's own text asserting each ordering was observable (Behaviour, "Composing S2-op and S2-noun," above) was false; the successors state only that each half's own line is included where it has one. |
| **(p5 review, R-p5-2)** `resolved_actor` strips the method owner before crate-rooting, not after | `resolved_actor(actor, prefix) = crate_rooted_actor(&without_method_owner(actor), prefix)`; claim renamed `TheResolvedActorIsCrateRootedThenMethodOwnerStripped` → `TheResolvedActorIsMethodOwnerStrippedThenCrateRooted`, direct `#[deprecated]` alias, branch-only; its validator gains, at p5b, the fixture actor `crate::run` with prefix `App`, answering `App::run` | Keeping the original order and pinning its wrong answer as correct; keeping the order untested, with no fixture able to distinguish the two orders | The two orders differ only for a two-segment `crate::f` actor under a capitalised crate prefix. Rooting first gives `App::f`, and `without_method_owner` then drops `App` as if it were a method owner — wrong. Stripping first leaves `crate::f` unchanged (`crate` is lower-case), then roots it to `App::f` — right. For every other input the two orders agree, so stripping first is at least as correct everywhere and strictly more correct there; a crate name is never a method owner. |
| **(p5 review, R-p5-3)** `AnS2NounFindingNamesTheClaimAndSubjectVerbatim` reworded in place to state both exact wordings | The claim keeps its own name; its sentence now states both of `s2_noun_finding_text`'s own exact lines (with an actor, and the fallback's own), the way `AnS2OpFindingNamesTheClaimAndActorVerbatim` already states its one line | Leaving the claim's weaker "name the claim and the `subject` verbatim, and the actor verbatim where given" wording, with the Shape row and the two validators pinning exact detail the claim itself never states | An ungated claim may be reworded in place with no rename — precedented elsewhere in this document. The claim was strictly weaker than its own Shape row (~1942, before this amendment) and its own validators already assert; PO ruling: reword now rather than leave a claim untrue of its own validators' exactness. |
| **(p5 review, R-p5-4)** `receiver_is_self`'s validator gains a whole-token-vs-substring fixture | `SelfAtALaterPositionDoesNotSatisfy`'s validator gains, at p5b, a fixture whose first parameter is `&SelfRef` and whose second is `Self`, answering `false` — no claim change | Leaving the validator to exercise only a plain non-`Self` first parameter, never one that merely contains `Self` as a substring of a different type name | `receiver_is_self` reads `contains_noun(first, "Self")` — a whole-token match — but no existing fixture told a whole-token `Self` apart from a type name like `SelfRef` that merely contains the substring; the claim's own wording ("is not written `Self`") is already exact, so only the fixture is added. |
| **(p5 review, R-p5-5)** The "Collateral reddening" paragraph names both validators `claim_row_in`'s `todo!()` reddens through `parse_dump_lines` | The paragraph now names `a_line_of_neither_kind_is_ignored` and `an_impl_line_parses_its_three_fields` | Leaving the paragraph naming only `a_line_of_neither_kind_is_ignored` | `parse_dump_lines` runs `claim_row_in` over every line via its own unconditional `filter_map`, so once `claim_row_in` is `todo!()` any call to it panics on the first line regardless of that line's own kind — `an_impl_line_parses_its_three_fields`'s own fixture (two `IMPL` lines, no `CLAIM` line) triggers the same panic `a_line_of_neither_kind_is_ignored`'s mixed fixture does. Naming only one was an LLD accuracy defect, found by review. |
| **(p5 review, R-p5-6)** The three branch-only aliases are deleted by hand before Phase 7 | `S2LinesForOrdersItsFindingsOpThenNoun`, `S2LinesForOrdersItsUnjoinableLinesOpThenNoun` and `TheResolvedActorIsCrateRootedThenMethodOwnerStripped` — this document's own withdrawn names, aliased to their successors at p2b — are deleted as `#[deprecated]` type aliases by a hand commit after p5b, once `cargo check` shows nothing cites them, before Phase 7; the eight earlier aliases (Claims: renamed, above) name claims that reached main and stay | Keeping all eleven aliases indefinitely, the same as the eight that reached main | The three new names exist only on this branch — they never reached main, so no consumer outside this branch's own history can cite them, and nothing in this document's own final commit needs them to keep compiling once each citation is repointed. Keeping them would be dead aliasing with no citation left to protect. |

## Open Questions & Future Decisions

### Deferred

1. **`lld/conformance--s1`'s own plan** (check 19, the return-shape matcher —
   SPLIT out of this slice, Decision above). It reuses this slice's `run`,
   config, dump/parse, `owned_by_crate`, `cites_claim`, `join_for`/
   `join_outcome` unchanged, and adds the following, compacted here so the
   design is not lost, not so this document owns any of it yet.

   **The hand step.** `syn.workspace = true` in `cargo-lid-rs/Cargo.toml`,
   landed by hand before *that change's own* Phase 2 (deriving its claims
   needs `syn::Type` nameable in the skeleton its own Phase 1 predicts) — not
   Phase 3, since a change to an existing module starts later than a fresh
   slice's Phase 0/1. `syn` is already a workspace dependency
   (`Cargo.toml:22`) used directly by `lid-rs-shape`/`lid-rs-macros`
   (`lid-rs-shape/Cargo.toml:17`) but not yet by `cargo-lid-rs`
   (`cargo-lid-rs/Cargo.toml:14-21`) — a zero-new-download addition under
   tenet 3, reusing this workspace's own precedent for parsing a written Rust
   type rather than a hand-rolled bracket-depth splitter (the "nesting-blind
   split" defect class this workspace already paid for once).

   **Wildcards.** `{object}`/`{owner}` placeholders are substituted with `_`
   before `syn::Type` parsing, never transported as literal tokens —
   reopening Part A's gated line format to carry them is a Phase 8 edit to a
   different slice; S1's own name and its worked failure (`Result` vs
   `Option`) show the wildcard reading is intended, not a workaround.

   **`normalized_template(template: &str) -> String`** strips the arrow
   prefix idiomatically (`.strip_prefix("-> ").unwrap_or(template)`, never
   hand-sliced to force a non-call arm — Decision "No classifier-steering"),
   then substitutes `{object}`/`{owner}` → `_` via two `.replace()` calls
   whose literal patterns force it to be a leaf, an unavoidable fact about
   string substitution, not a picked shape. Its own claim, both halves.

   **`template_matches(template: &str, returns: Option<&str>) ->
   TemplateVerdict`** composes `normalized_template`, an inline
   `returns.unwrap_or("()")` (absent return read as unit — pulling this
   one-liner into its own named callee would flip the function to flow and
   expose `&str`/`Option<&str>` to rule V, checked empirically, not assumed),
   and two `syn::parse_str::<syn::Type>(..).ok()` calls, tail calling
   `parsed_verdict`. Leaf (the inline literal `"()"` forces it regardless of
   anything else); own claim, no-written-return-is-unit and
   parse-failure-is-unmatchable.

   **`parsed_verdict(parsed_template: Option<syn::Type>, parsed_actual:
   Option<syn::Type>) -> TemplateVerdict`** is the genuine three-way decision
   "matched, no match, or unreadable," a **named flow dispatcher**:
   `(Some(t), Some(a)) if type_matches(&t, &a) => matching_verdict()`,
   `(Some(_), Some(_)) => nomatch_verdict()`, `_ => unmatchable_verdict()` —
   a guard costs nothing (`syn::Arm::guard` is never inspected by F2), each
   arm a single zero-argument call. Audited: `Option<syn::Type>` unwraps to
   `syn::Type`, absent from `DENIED`.

   **`type_matches(template: &syn::Type, actual: &syn::Type) -> bool`** is a
   five-arm flow dispatcher over `syn::Type::{Infer, Path, Tuple, Reference}`
   plus a fallback, each arm one call taking the two already-bound paths;
   `infer_matches`/`path_matches`/`tuple_matches`/`reference_matches`/
   `token_equal` do the real recursive work (path: last segment of the head,
   then generic arguments pairwise; tuple: elements pairwise; reference:
   peel to the inner type; fallback: token-stream equality), each a leaf by
   construction (loops, recursion), each safe regardless of arity.

   **`s1_verdict(claim_templates: &[String], signature: &Signature) ->
   TemplateVerdict`** is `claim_templates.iter().map(|t|
   template_matches(t, signature.returns.as_deref())).max().unwrap_or
   (TemplateVerdict::NoMatch)`, `TemplateVerdict` deriving `Ord` in
   declaration order `NoMatch < Unmatchable < Match` so `.max()` reads "any
   Match wins, else any Unmatchable, else NoMatch." Flow (a single
   `.max().unwrap_or(...)` tail call); its domain `&Signature` parameter, not
   a pre-extracted `Option<&str>`, is what keeps it V-clean once flow.
   `s1_applies(templates: &[String]) -> bool` is the free/wildcard guard,
   `!(templates.is_empty() || templates == ["*"])`; a leaf (the array
   comparison forces one), harmless.

   **`verdict_line(verdict: TemplateVerdict, claim: &ClaimRow, signature:
   &Signature) -> S1Line`** is the second genuine three-way decision (a
   `Match` is nothing to report, `NoMatch` a finding, `Unmatchable` a
   separate report), the same named-flow-dispatcher treatment as
   `parsed_verdict`, never inline inside a fold.

   **`s1_findings(claim: &ClaimRow, edges: &[ImplEdge], signatures:
   &[Signature], root: &Path) -> (Vec<String>, Vec<String>, Vec<String>)`**:
   `s1_applies` guards the claim; edges are filtered through this slice's own
   `cites_claim` first, same as S2's; per edge, this slice's own
   `join_outcome` then, on a signature (extracted via `signature_of`, deleted
   from this slice as dead code and added back here beside its first
   consumer — Decision, "`signature_of` has no caller in this slice"),
   `s1_verdict`/`verdict_line`; no step is a
   three-or-more-arm match of its own. Extends
   `Outcome.s1`/`.unjoinable`/`.unmatchable` (both fields added back to
   `Outcome` alongside this, their first real writer) and widens
   `conform_status` to `s1_total + s2_total`.

   "No classifier-steering" applies throughout, the same rule this slice's
   own `join_outcome`/`outcome_satisfies`/`s2_finding_line` already answer
   to.

   **Amended 2026-09-24 (step 5, change B).** `ClaimRow` is now `{name, actor,
   subject}`, not `{name, trigger}` — S1's own change adds `templates: Vec
   <String>` (or the field it settles on) beside those three, not beside a
   `trigger` this document no longer carries. `s2_finding_line` no longer
   exists (Behaviour, "S2-op and S2-noun" above, replaced by
   `s2_op_finding`/`s2_noun_finding_line`); S1's own "No classifier-steering"
   citation moves to `s2_noun_finding_line`/`subject_satisfied_by`.
2. **The committed `<crate>/docs/intent/conformance.md` ratchet document**
   and the ramp language it needs — `shape_report`'s own staged precedent.
3. **Per-slice `[workspace.metadata.lid_rs.conformance.slices]`** — waits on
   item 2.
4. **A `Step::Conform` in `phase-check 3`** (Part D) — the `phase` slice's
   own later change.
5. **A `Project`/`Crate` door exposing a package's real lib-target name**,
   replacing `crate_module_prefix`'s heuristic — needed the day a member
   declares an explicit `[lib] name`.
6. **Shared `Project::level_setting`/`rebased` helpers**, once a third slice
   needs the same shape.
7. **README §4.7's S2 wording assumes noun triggers**; this document's
   ruling widens it to function-name triggers too, evidenced by `lid-rs-
   shape/src/spec.rs:144`. Tenet 1: reconcile the prose, not just this
   reading. **Amended 2026-09-24 (step 5, change B):** the function-name
   disjunct this item describes is retired (Decision, "The function-name
   disjunct is retired, subsumed into S2-op"); what remains to reconcile
   against README `:872` is the S2-op/S2-noun split itself, which this
   document's own change already brings the code into line with — item 7 is
   satisfied for the split, still open for whether README's own prose needs a
   words-only edit naming the split explicitly.
8. **A `gates.md` row and a `catalog` route for checks 19/20**, mirroring
   `shape_report`'s Deferred 6 — undecided until a `conform` finding has a
   `fix` sentence.
9. **Adding `conform` to the gate floor** — waits on item 2's counts.
10. **`&[String]`/slice element types are invisible to rule V's `DENIED`
    check** — a real gap in `unwrapped_once`'s angle-bracket-only wrapper
    recognition (`violations.rs:139-146`), not a deliberate exemption; noted
    here rather than fixed, since fixing it is `lid-rs-shape`'s own slice.
11. **A catalog change giving `conform` and `shape` a runner, dropping both
    `UNBUILT` rows together** (`cargo-lid-rs/src/catalog/mod.rs:218-219`),
    on its own branch (`lld/catalog--conform-shape` or similar), with the
    `REASONS`/`BUILT` fixture updates that entails
    (`catalog/mod.rs:1036-1060`). Rejected: deleting the `conform` row at
    this slice's own landing — it breaks two of the catalog slice's own
    fixtures (no seat of this slice may edit another slice's tests) and
    claims a runner that does not exist; `shape`'s own row, unbuilt since
    `cargo lid-rs shape` shipped, is this deferral's own precedent.
12. **(step 5, change B) The companion-edge gap** — listed, not designed. The
    Facts measurement, above, found in-crate S2-op matching failing for
    reasons this change does not fix: (a) `lid_rs_shape::signatures(&crate_
    .root)` reads only the claim's own crate, so an actor whose real
    implementer lives in a *companion* crate (the proc-macro/library split
    `lid-rs-macros`/`lid-rs-shape` follow) can never join; (b) the file key
    `lid-rs/src/lib.rs` never equals the macro crate's own file, so even a
    hand-registered edge that *did* name an in-crate item would still fail
    `matching_signatures`'s own file rebasing. **Sourcing (R13):** the PO's own
    count of 88 zero-match edges from these two causes combined is an earlier
    review's own figure, not reproduced by this document's own Facts
    measurement (above) or its script — it answers a different question
    (`join_for`'s existing file+function join over ALL edges, every crate,
    every cause of a zero match) from the 84 this document measured
    specifically (zero-*in-crate-citing-edge* claims, S2-op's own actor
    population, this document's `measure2.py`). The two numbers are not
    expected to agree and neither is derived from the other; both name the
    same underlying gap from two different vantage points, recorded here
    rather than reconciled into one figure this document has no way to
    verify.
13. **(step 5, change B) The 21 ambiguous `layout` joins** (the same earlier
    review's own count as item 12's 88, over `layout`'s own file specifically —
    not reproduced by this document's own Facts measurement either, recorded
    on the same terms) — a method and a
    free function sharing a name in one file, `Edge.item` carrying no `impl`
    qualifier to break the tie (Behaviour, "The join," above, the same known
    blind spot `mapping.rs::specs_for_fn` already accepts) — listed, not
    designed; `Join::Many`'s own unjoinable report already covers each one
    without guessing.
14. **(step 5, change B) S1 remains parked** on `lld/conformance--s1`
    (`1ef0231`); its own template field index shifts from `rest[3..]` to
    `rest[5..]` under change A's widened line — recorded in `lid-rs/src/
    graph/lld.md`'s own "What follows," not restated here since this slice's
    own `ClaimRow` carries no `templates` field for that change to move.

## Shape

**Visibility and classification.** Every item is private except `run`
(`pub`, flow). A private item may still carry `#[implements]` and be a
claim's intra-doc-link target — `cargo doc --document-private-items`
(already in the gate) resolves it. Each row below names **flow** or
**leaf**; a **flow** row's parameter/return types are audited against rule
V in the prose above wherever the row is a 3+-arm dispatcher (rule A's
reason for existing at all). Rows whose real signature carries an explicit
lifetime (`join_for`, `matching_signatures`, `join_outcome`,
`unjoinable_zero`, `unjoinable_many` — each unconstrained by a single input
reference, so it cannot be elided) omit it from the row's own text —
`lld-check`'s `path_segments` (`lld_review/mod.rs:865-867`) splits an
identifier's name on `(` and then `::`, and a bare `<'a>` left in that name
is carried into the split segment unresolved, so the row would never match
the real declaration and `ShapeAgrees` would silently skip it; the argument
count and return the row states are unaffected by the omission.

| Item | Flow/Leaf | Role |
|---|---|---|
| `cargo_lid_rs::conformance` | — | This slice's module. |
| `Level` | — | `Warn` or `Deny`, and no third. Not `shape_report::Level`. |
| `Config` | — | `level: Level`. |
| `Value` | — | `serde_json::Value`, a private `use`, not re-exported; read directly rather than pre-extracted to `&str` (Decision, "Config readers take domain types"). |
| `config_of(project: &Project) -> Result<Config, String>` | leaf (struct-literal tail) | Composes `table_of`/`level_of`, citing neither's claim again (Decision, "One claim, one deciding leaf"); arity 0. |
| `table_of(node: Option<Value>) -> Result<Map<String, Value>, String>` | **flow**, 3-arm dispatcher | Every arm a single call on a bound value (Behaviour, "Configuration"). Params/Ok-type audited: `Option<Value>` and `Map<String,Value>`, neither denied. |
| `empty_table() -> Result<Map<String, Value>, String>` | leaf | `Ok(Map::new())` — nested call, forced leaf; arity 0. |
| `malformed_conformance_node(other: &Value) -> Result<Map<String, Value>, String>` | leaf | Needs `format!`; arity 0. |
| `level_of(value: Option<&Value>) -> Result<Level, String>` | **flow**, 2-arm | Audited: `Option<&Value>` unwraps to `&Value`, not denied; Ok-type `Level`, not denied. |
| `level_spelled(spelled: &Value) -> Result<Level, String>` | **flow**, 3-arm dispatcher over string-literal *patterns* (invisible to F5) | Audited: `&Value` param, `Level` Ok-type, neither denied. |
| `malformed_level(spelled: &Value) -> Result<Level, String>` | leaf | Needs `format!`; arity 0. |
| `ClaimRow` | — | `name`, `actor`, `subject`: `String` (**amended 2026-09-24, step 5, change B** — was `name`, `trigger`; Decision "`ClaimRow` drops `trigger` for `actor`/`subject`") — only what S2-op/S2-noun read; `verb` and `templates` are S1's own fields, added back by its own change. |
| `ImplEdge` | — | `spec`, `item`, `file`: `String` — owned here, not `mapping::EdgeRecord`. |
| `dump(project: &Project, package: &str) -> Result<String, String>` | leaf (literal argument array) | The one subprocess call; carries no claim, exempted from check 12 (Decision, "Measuring the subprocess composition"). |
| `parse_dump_lines(output: &str) -> (Vec<ImplEdge>, Vec<ClaimRow>)` | leaf (tuple tail) | Two independent `filter_map`s, each closure invisible to F3 (not the chain's final call); arity 0. |
| `impl_edge_in(line: &str) -> Option<ImplEdge>` | leaf | ≤2 arms. |
| `claim_row_in(line: &str) -> Option<ClaimRow>` | leaf | ≤2 arms. **Amended 2026-09-24 (step 5, change B):** guard widens from `rest.len() >= 3` to `rest.len() >= 5`, rejecting a pre-change-A line too short to carry `actor`/`subject` (a free claim, or a controlled one with at most one template) — **not** a pre-change-A controlled claim with two or more templates, which is also five-or-more fields and is out of scope by architecture, not by this guard (Decision, "A cross-version dump is out of scope"). |
| `impl_edge_of(fields: &[&str]) -> ImplEdge` | leaf (struct literal) | Arity 0. |
| `claim_row_of(fields: &[&str]) -> ClaimRow` | leaf (struct literal) | **Amended 2026-09-24 (step 5, change B).** Reads `fields[0]`, `fields[3]`, `fields[4]` (`name`/`actor`/`subject`); `fields[1]`/`fields[2]` (`verb`/`trigger`) and any further template fields are read past, not stored. Arity 0. |
| `owned_by_crate(name: &str, prefix: &str) -> bool` | leaf (`format!`) | The claim-name/edge-spec crate-prefix filter, its own leaf (Decision). Arity 0. |
| `crate_module_prefix(package_name: &str) -> String` | leaf (literal `.replace` args) | Cargo's default lib-name rule; arity 0. |
| `last_segment(path: &str) -> &str` | leaf | Text after the final `::`; reused for a subject's own noun and an owner's (**amended 2026-09-24, step 5, change B** — was a trigger's). Arity 0. |
| `rebased(file: &Path, root: &Path) -> String` | leaf | Strips the **workspace** root; arity 0. |
| `Join` (no lifetime in the row) | — | `Zero`, `One(&Signature)`, `Many(usize)`. |
| `join_for(edge: &ImplEdge, signatures: &[Signature], root: &Path) -> Join` | **flow**, 3-arm dispatcher | Every arm passes `matches` itself, never an index (Behaviour, "The join"). Real signature carries `<'a>`; omitted in this row (see the Shape preamble). |
| `matching_signatures(edge: &ImplEdge, signatures: &[Signature], root: &Path) -> Vec<&Signature>` | leaf (filter closure) | Arity 0. Real signature carries `<'a>`, omitted here. |
| `zero_join() -> Join` | leaf (unit-variant tail) | Arity 0. |
| `one_join(matches: &[&Signature]) -> Join` | leaf | Indexes `matches[0]` internally; domain-typed parameter, never a bare `usize`/index. Arity 0. |
| `many_join(matches: &[&Signature]) -> Join` | **flow** (a bare tail call happens to satisfy F1–F6) | `.len()` computed internally; domain-typed parameter is what keeps this V-clean once flow (the trap named above). Arity 0. |
| `JoinOutcome` (no lifetime in the row) | — | `Unjoinable(String)`, `Signature(&Signature)` — S1 and S2's one shared classification of `Join` (Behaviour, "One shared classification"). |
| `join_outcome(joined: Join, claim: &ClaimRow, edge: &ImplEdge) -> JoinOutcome` | **flow**, 3-arm dispatcher | Every arm a single call on a bound value. Audited: `Join`/`&ClaimRow`/`&ImplEdge`, none denied. Real signature carries `<'a>`, omitted here. |
| `unjoinable_zero(claim: &ClaimRow, edge: &ImplEdge) -> JoinOutcome` | leaf (`format!`) | Own claim, fixing the exact wording. Real signature carries `<'a>`, omitted here. Arity 0. |
| `unjoinable_many(claim: &ClaimRow, edge: &ImplEdge, count: usize) -> JoinOutcome` | leaf (`format!`) | Own claim, fixing the exact wording. Real signature carries `<'a>`, omitted here. Arity 0. |
| `joined_signature(signature: &Signature) -> JoinOutcome` | **flow** (bare tail call happens to satisfy F1–F6) | Domain `&Signature` parameter, the `many_join` fix again; its own lifetime is elided from the one input reference, so the row's signature is the real one. Arity 0. |
| `unjoinable_line_of(outcome: &JoinOutcome) -> Option<String>` | leaf | Own claim: only an unjoinable outcome becomes one of the report's lines. Arity 0 (2 arms). |
| `cites_claim(edge: &ImplEdge, claim: &ClaimRow) -> bool` | leaf (`==` is no F1 tail form) | Own claim: an edge joins for a claim only when it cites that claim (Behaviour, "Edges are scoped to the claim they cite"). `bool` return is a leaf's, so rule V does not apply. Arity 0. |
| `parameters_carry_noun(signature: &Signature, noun: &str) -> bool` | leaf (closure to `.any()`) | Own claim added (S5), `ASubjectAbsentFromEveryParameterAnswersFalse` — code unchanged, but held at `todo!()` from Phase 3 to Phase 7 anyway (Behaviour, "Amendment," above) so Phase 5 can confirm it red. Arity 0. |
| `contains_noun(type_tokens: &str, noun: &str) -> bool` | leaf (closure to `.split()`/`.any()`) | Whole-identifier-token match, never a substring. Arity 0. |
| `crate_rooted_actor(actor: &str, prefix: &str) -> String` | leaf, F3 (verified: `dispatch_arity: 2`, `first_failed: Some(3)`) — the `format!` call's own interpolated arguments are inadmissible before F6 is ever asked; **corrected from an earlier draft's claimed F6** | **New, step 5 change B.** Roots a leading `crate::` at the claim's own crate; own claim. Arity ≤2. |
| `without_method_owner(actor: &str) -> String` | leaf, F6 (verified: `dispatch_arity: 2`, `first_failed: Some(6)`) | Drops a `method@` link's own capitalised owner segment; own claim. Arity ≤2. |
| `resolved_actor(actor: &str, prefix: &str) -> String` | leaf, F3 (verified: `dispatch_arity: 0`, `first_failed: Some(3)`) — a reference to a call is no admitted argument; unaffected by the p5-review reorder below — either order is a single tail call whose first argument is a reference to the other's call, the same inadmissible shape | **Own claim (R4, corrected at the p5 review, R-p5-2 — Decisions below):** `TheResolvedActorIsMethodOwnerStrippedThenCrateRooted` — composes `without_method_owner` then `crate_rooted_actor`, in that fixed order (reversed from an earlier draft, which rooted first). Arity 0. |
| `ActorJoin` (no lifetime in the row) | — | `NoInCrateEdge`, `Unmatched`, `Matched(&ImplEdge)` — S2-op's own three-way classification of a claim's actor against the claim's own citing edges. Derives `Traceable`: a claim below links `ActorJoin::Matched`/`::NoInCrateEdge` as its own subject, the same reason `Join` does. |
| `actor_join(in_crate: &[&ImplEdge], found: Option<&ImplEdge>) -> ActorJoin` | **flow**, 2-arm dispatcher (verified: `flow: true`, `first_failed: None`, `dispatch_arity: 2`) | Every arm a single call on a bound value (Behaviour, "S2-op: matching the normalised actor"). Params audited: `&[&ImplEdge]` tested whole against `DENIED` (a slice, not a `Name<...>` wrapper, `run`'s own precedent), `Option<&ImplEdge>` unwraps to `&ImplEdge`; neither denied. **A `bool` pair (`found`/an `in_crate: bool`) was tried and rejected here** — the real classifier flagged it under rule V (`bool` is itself a `DENIED` name, not merely a wrapper around one), which no hand trace of this row caught (Decision, "Shape rows verified against the real classifier"); the domain slice kept instead is what `many_join`'s own fix already established. Real signature carries `<'a>`, omitted here (Shape preamble). |
| `matched_join(edge: &ImplEdge) -> ActorJoin` | **flow** (verified: `flow: true`, `first_failed: None`) — a bare tail call happens to satisfy F1–F6 | The `many_join`/`joined_signature` fix again — domain `&ImplEdge` parameter. Arity 0. |
| `unmatched_join(in_crate: &[&ImplEdge]) -> ActorJoin` | leaf, F2 (verified: `dispatch_arity: 2`, `first_failed: Some(2)`) — `Join::Zero`'s own bare-arm trap: neither `if`/`else` arm is a call | **Amended (R13):** a bare `<'_>` return here is `E0106` — `&[&ImplEdge]` carries two elidable lifetimes (the slice's own and the inner reference's), so elision cannot pick one; the real signature names both explicitly, `fn unmatched_join<'a>(in_crate: &[&'a ImplEdge]) -> ActorJoin<'a>`, and is `cargo check`-compiled, not merely classified (Decision, "Shape rows verified against the real classifier," extended). Arity 2, safe regardless. |
| `s2_op_join(claim: &ClaimRow, edges: &[ImplEdge], prefix: &str) -> Option<ActorJoin>` | leaf, F1 (verified: `dispatch_arity: 1`, `first_failed: Some(1)`) — an `if` with no `else` is neither an admitted call form nor F2's decision structure | Empty-actor guard; the citing filter, the in-crate filter, and the exact-item search are written inline here rather than as their own leaves (Decision, "The citing filter, the in-crate filter, and the exact-item search are written inline"). **Amended (PO-1/PO-2 fix):** filters `edges` through `cites_claim` into `citing` first (Behaviour, "Fatal defect found and fixed"), searches `found` over `citing` regardless of crate, then narrows `citing` by `owned_by_crate` into `in_crate`. Real signature carries `<'a>`, omitted here. Arity ≤1 of its own (the guard); `actor_join`'s own arity is not this function's. |
| `s2_op_finding(outcome: Option<ActorJoin>, claim: &ClaimRow) -> Option<String>` | leaf, F2 (verified: `dispatch_arity: 2`, `first_failed: Some(2)`) — bare `None` wildcard arm | Own claim, `OnlyAnUnmatchedActorBecomesAnS2OpFinding`: `ActorJoin::Unmatched` is the only S2-op finding case — its own claim, not shared with `s2_op_unjoinable` (Decision, "Shape rows verified against the real classifier"; Claims: new, above). Arity 0 (2 arms). |
| `s2_op_unjoinable(outcome: Option<ActorJoin>, claim: &ClaimRow) -> Option<String>` | leaf, F2 (verified: `dispatch_arity: 2`, `first_failed: Some(2)`) — bare `None` wildcard arm | Own claim, `NoInCrateEdgeBecomesAnS2OpUnjoinableLine`: `ActorJoin::NoInCrateEdge` is the only S2-op unjoinable case — its own claim, not shared with `s2_op_finding`. Arity 0 (2 arms). |
| `s2_op_matched(outcome: Option<ActorJoin>) -> Option<&ImplEdge>` | leaf, F2 (verified: `dispatch_arity: 2`, `first_failed: Some(2)`) — bare `None` wildcard arm | **Own claim (R4):** `OnlyAMatchedActorJoinAnswersItsEdge` — extracts the one edge S2-noun reads next, `Some` only for `ActorJoin::Matched`, `None` otherwise including no outcome at all. Arity 0 (2 arms). |
| `s2_op_finding_text(claim: &ClaimRow) -> String` | leaf, F6 (verified: `dispatch_arity: 0`, `first_failed: Some(6)`) | Own claim, fixing the exact wording. Arity 0. |
| `s2_op_unjoinable_text(claim: &ClaimRow) -> String` | leaf, F6 (verified: `dispatch_arity: 0`, `first_failed: Some(6)`) | Own claim, fixing the exact wording. Arity 0. |
| `normalized_owner(owner: &str) -> String` | leaf, F3 (verified: `dispatch_arity: 0`, `first_failed: Some(3)`) — most likely `.unwrap_or((&compact, ""))`'s own tuple argument, an inadmissible form; **corrected from an earlier draft's claimed `Some(1)`** | **New (R7).** Own claim, `AnOwnersWhitespaceAndGenericsAreStrippedBeforeComparing` — whitespace removed, cut before the first `<`, reduced to the last segment. Arity 0. |
| `receiver_is_self(signature: &Signature) -> bool` | leaf, F3 (verified: `dispatch_arity: 0`, `first_failed: Some(3)`) — `.is_some_and`'s own closure argument | **New (PO-8).** Own claim, `SelfReceiverWithMatchingOwnerSatisfies` (shared with `owner_satisfies`, below): whether the signature's first parameter — the only position a receiver is ever written at — is itself typed `Self`. Narrows, does not remove, the imprecision `Signature` cannot resolve (Decision, "A `Self`-typed first parameter cannot be told apart from a receiver"). Arity 0. |
| `owner_satisfies(signature: &Signature, noun: &str) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `&&` is no F1 tail form | Own claim, `SelfReceiverWithMatchingOwnerSatisfies` (shared with `receiver_is_self`, above): a `self`-receiving signature whose own owner names the subject satisfies it. **Amended (PO-8):** calls `receiver_is_self`, not `parameters_carry_noun(signature, "Self")` over every parameter. Arity 0. |
| `subject_satisfied_by(signature: &Signature, noun: &str) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `\|\|` is no F1 tail form | **Amended 2026-09-24 (step 5, change B)** — replaces `trigger_satisfied_by`; noun-in-a-parameter, or `owner_satisfies`, never the signature's own function name (that disjunct is retired, subsumed into S2-op). Arity 0. |
| `outcome_satisfies(outcome: &JoinOutcome, noun: &str) -> bool` | leaf, F2 (verified: `dispatch_arity: 2`, `first_failed: Some(2)`) — bare `false` arm | Unjoinable has no signature to ask, so `false` is the domain answer, not a picked shape. **Amended 2026-09-24 (step 5, change B):** its `Signature` arm now calls `subject_satisfied_by`, not `trigger_satisfied_by`. **Corrected (R1):** its own claims are renamed, not unchanged — `AnySatisfyingFallbackImplementerIsNoFinding`/`NoSatisfyingFallbackImplementerIsOneFindingForTheClaim` (Per-claim disposition, above), the only remaining caller being `s2_noun_fallback`. Arity 0 (2 arms). |
| `subject_noun(subject: &str) -> &str` | leaf, F2 (verified: `dispatch_arity: 2`, `first_failed: Some(2)`) — the bound-path first arm (`owner`) is not a call, the same `Join::Zero`-shaped trap `without_method_owner`'s own match rests on | **New (R6).** Own claim, `AVariantShapedSubjectNamesItsOwningEnum` — a variant-shaped subject (last two segments both capitalised) reads as its owning enum. Arity ≤2. |
| `s2_noun_via_actor(claim: &ClaimRow, edge: &ImplEdge, signatures: &[Signature], root: &Path) -> (Option<String>, Vec<String>)` | leaf, F2 (verified: `dispatch_arity: 2`, `first_failed: Some(2)`) — the `Signature` arm's own body is a block (a `let` then a tuple), not a single call, so F2's "every arm is a single call" fails on the *second* arm; **corrected from an earlier draft's claimed F1/`Some(1)`**, which described the wrong rule (F1 examines only the function's own top-level tail form, not a match arm's) | **Amended (R8).** No longer calls `outcome_satisfies`/`unjoinable_line_of` (Behaviour, "`s2_noun_via_actor` no longer reuses," above) — matches `join_outcome` directly: `JoinOutcome::Unjoinable` answers only its own line, `JoinOutcome::Signature` reads `subject_satisfied_by` against `subject_noun`'s own noun. Own claim, `AnUnjoinableActorEdgeReportsOnlyTheUnjoinableLine`. Arity ≤2. |
| `s2_noun_fallback(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], root: &Path) -> (Option<String>, Vec<String>)` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — tuple tail | The old `s2_finding_for`'s own body, `claim.subject` in place of `claim.trigger`; keeps its own claims (below). Arity 0. |
| `s2_noun_finding_line(satisfied: bool, claim: &ClaimRow, actor: Option<&str>) -> Option<String>` | leaf, F2 (verified: `dispatch_arity: 2`, `first_failed: Some(2)`) — bare `None` arm | A 2-arm `bool` match, safe under rule A regardless of classification (Decision, "No classifier-steering"). Arity 0. |
| `s2_noun_finding_text(claim: &ClaimRow, actor: Option<&str>) -> String` | leaf, F6 (verified: `dispatch_arity: 2`, `first_failed: Some(6)`) — `format!` in both arms | Own claim, fixing each of the two exact wordings (with an actor, and the fallback's own). Arity 0 (2 arms). |
| `s2_noun_lines(claim: &ClaimRow, op: Option<ActorJoin>, edges: &[ImplEdge], signatures: &[Signature], root: &Path) -> (Option<String>, Vec<String>)` | leaf, F1 (verified: `dispatch_arity: 2`, `first_failed: Some(1)`) — two `if`s with no `else` | Empty-subject guard, then: no actor falls back, an actor matching no edge emits nothing (own claim), an actor matching one edge reads it. Arity ≤2. |
| `s2_lines_for(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], prefix: &str, root: &Path) -> (Vec<String>, Vec<String>)` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) | **Own claims (R4, split — S2; renamed at the p5 review, R-p5-1 — Decisions below):** `S2LinesForCarriesEachHalfsFinding`/`S2LinesForCarriesEachHalfsUnjoinableLines` — composes `s2_op_join`/`s2_op_finding`/`s2_op_unjoinable`/`s2_noun_lines`, including each half's own line where present; no order between the two halves is claimed, since S2-noun never emits alongside S2-op (`S2NounSkipsWhereS2OpMatchedNoEdge`, above) and no claim can ever observe one. Arity 0. |
| `Outcome` | — | `s2`, `unjoinable`: `Vec<String>` — **amended 2026-09-24 (step 5, change B):** `s2` now carries both S2-op and S2-noun finding lines, `unjoinable` both S2-op and S2-noun unjoinable lines, one claim's own citing edges' worth at most, no field split by half (PO ruling, "One check 20, two halves"). S1's own `s1`/`unmatchable` fields are added back by its own change, with a real writer (Behaviour, "Output and exit status"). **`s2`'s own doc comment ("One line per claim no joined implementer satisfies") is stale under this change** — a claim can now contribute up to two lines (S2-op's own finding, S2-noun's own finding) — and is reworded at **Phase 3**, the same commit that changes what fills the field. |
| `outcome_of(project: &Project, crate_: &shape_report::Crate) -> Result<Outcome, String>` | leaf (composition) | `dump` + `parse_dump_lines`, `owned_by_crate`-scoped, folds `s2_lines_for` (**amended 2026-09-24, step 5, change B** — was `s2_finding_for`; `prefix` now threaded one call further). Carries no claim (Decision). Arity 0. |
| `report(project: &Project) -> Result<(), String>` | leaf (composition) | `config_of`, `shape_report::crates_of` (reused — carries `ThePopulationIsEveryLibraryMemberAtItsManifestDirectory` already, cited there, not restated here), `outcome_of` per crate, prints, `conform_status`. Carries no claim of its own (Decision). Arity 0. |
| `conform_status(level: Level, s2_total: usize) -> Result<(), String>` | leaf (`format!` in the refusal arm) | Takes no `unjoinable` count — a signature fact, not a claim (Decision). Arity 0 (a single `if`). |
| `no_arguments(args: &[String]) -> Result<(), String>` | leaf (`Err(format!(...))`) | Two arms, safely under `dispatch_arms`. |
| `run(args: &[String]) -> Result<(), String>` | **flow** (the crux) | `pub`. `no_arguments(args)?; let project = Project::load()?; report(&project)`. Audited: `&[String]`/`()` neither denied (Behaviour, "The crux"). |

**Which claim each leaf carries** is stated once, in the Per-claim
disposition tables above (Claims: unchanged/renamed/new) and their own
"Cited on" columns — not repeated here as a second list, to avoid the two
falling out of step (as an earlier draft's own "Leaf → claims" list did: a
`(new)` label on an already-renamed claim, and a claim cited nowhere,
`AnS2NounFallbackFindingNamesTheClaimAndSubjectVerbatim`, that this document
never in fact defined). `s2_noun_finding_text` carries one claim covering
both its wordings, `AnS2NounFindingNamesTheClaimAndSubjectVerbatim` (Claims:
renamed, above) — not two.

**No leaf-level claim for `config_of`, `dump`, `outcome_of`, `report`**:
each is a pure composition (or, for `dump`, a subprocess call) that cites no
claim of its own — Decision "One claim, one deciding leaf" and "Measuring
the subprocess composition." `resolved_actor`, `s2_op_matched` and
`s2_lines_for` are compositions that do carry their own claims (Claims: new,
above): a composition over already-claimed leaves can still state its own
fact — a fixed order (`resolved_actor`'s own two steps), which single case
among several an `Option` answers `Some` for (`s2_op_matched`), or that each
half's own line is carried through when present (`s2_lines_for`, restated as
inclusion rather than order at the p5 review, R-p5-1) — when that fact is
itself something a caller could observe going wrong that no single leaf's
own claim already pins down.

**What lands by hand, and in what order.**

1. **`pub mod conformance;` in `cargo-lid-rs/src/lib.rs`, and a
   `Some("conform") => conformance::run(&args[1..])` arm in `dispatch` with
   a matching `conform` clause in `USAGE`, both at Phase 3, the same commit
   as the crate's own skeleton.** `own_table` admits `src/lib.rs` at Phases
   3 and 4 (`phase/policy.rs:580` onward); `shape_report`'s own Decisions
   row confirms this is what actually happened for its arm. The arm
   type-checks against a `todo!()`-bodied `conformance::run`, so there is no
   ordering problem: both land together, not as a later cascade. No `syn`
   dependency is needed at this slice's own Phase 3 — that lands with
   `lld/conformance--s1` instead (Deferred item 1).
2. **The `("conform", Unbuilt::Slice("slice 19"))` row in `UNBUILT`**
   (`cargo-lid-rs/src/catalog/mod.rs:219`) **is not touched by this slice's
   landing** — PO ruling: see Deferred item 11, which drops it together
   with `shape`'s own long-standing row once the catalog itself gains a
   runner for both.
3. **(step 5, change B) A main-session docs commit, after the gate: README
   `:2004-2006`'s own status text.** That sentence currently reads S2 (20) as
   "existing but not yet gating," "reading each claim's one trigger link (no
   gate step yet)," and separately lists "S2-op and S2-noun" under "Not
   built." Once this change's own gate passes, the edit moves S2-op and
   S2-noun from "Not built" into the existing-but-not-yet-gating sentence in
   place of the retired trigger wording — `cargo lid-rs conform` at
   `conformance.level`, `warn` by default, reading each claim's own actor and
   subject — and removes them from the "Not built" list, **line-neutral per
   hunk** so the surrounding limits list does not reflow, the same convention
   `lid-rs-shape/src/lld.md`'s own README correction uses. README `:872`'s own
   check-20 description already names the S2-op/S2-noun split as the target;
   this edit brings §12's status text into line with it, not with a new
   reading — Deferred item 7's own reconciliation is this landing item.
   **The same status text also gains one limiting sentence (PO-7):** a
   `derive@`/`macro@` actor's own S2-op is reported `NoInCrateEdge` — an
   unjoinable line, never a finding — until the companion-edge gap (Deferred
   item 12) closes, since `lid_rs_shape::signatures` reads only the claim's
   own crate and the macro's real body lives in its companion crate; this is
   the honest limit of what this change delivers for a hand-registered
   proc-macro claim, not a defect this slice's own gate need clear.

**Phase plan.** `cargo lid-rs shape` over the whole tree was a **Phase 3 and
Phase 4 exit check** for this slice's own original build, beside `cargo
check`: this document's own shape-cleanliness reasoning is exactly the kind
of thing a hand trace can get wrong in a way only the real classifier
catches, and the check already exists, is idempotent, and writes nothing
this slice does not already write to by hand (`shape.md` is regenerated, not
part of this slice's own commit). **For step 5, change B (S1): a Phase 3
exit check alone** — this change's own sequence is 1 → 2 → 3 → 5 → 7, with
no Phase 4 (Phases, below), so there is no second exit to run it at. A
finding at that exit fails the phase exactly as a failing `cargo check`
does, over this change's own new code.

### Phases (step 5, change B)

`conform` carries no `#[implements]`/`#[validates]` on any phase-check's own
path — `grep -rn conform cargo-lid-rs/src/phase/` is empty (confirmed on this
branch) — so nothing here can redden a check the gate already runs.

**1 (this amendment) → 2 (derive claims) → 3 (layer-0 skeleton, uniform
`todo!()`) → 5 (failing-first tests) → 7 (gate, commit) → 8 (this LLD's own
next edit). No Phase 4** (as in change A, `lid-rs/src/graph/lld.md`): this
change touches dozens of leaves, not one, but every one of them is written
for the first time, deleted, or reset at Phase 3 — there is no existing
layer to descend into a second time, because Phase 3 is where the whole
layer is written (**S1, supersedes R5/V3** — Decisions, above, reversing
this document's own prior V3 acceptance of three kept bodies).

- **Phase 2. Derive claims** (`cargo-lid-rs/src/conformance/spec.rs`),
  following **Per-claim disposition, above, exactly** (the authoritative
  list — not restated here a third time, to avoid the two copies going
  stale independently): the 31 new claims (Claims: new, above) and the
  eight `#[deprecated]` type aliases (Claims: renamed, above; V2 — never a
  kept `#[derive(Spec)]` struct), each pointing directly at its own final
  replacement, never chained (`lid-rs/skill/references/phase-8.md:6-13`), so
  that every renamed name's own old citations in `mod.rs` still compile
  against its alias until Phase 3 repoints or deletes them. **`spec.rs`'s
  own module doc** (`//!` at the file's head, lines 1-41) is edited in this
  same commit: its second and third paragraphs describe a single
  `trigger`-based S2 search, which change B replaces — Phase 2 rewords them
  to the actor/subject, S2-op/S2-noun reading this document's Behaviour
  section states, the same phase that edits every claim sentence below
  them.
- **Phase 3. Layer-0 skeleton, uniform `todo!()`, no kept bodies (S1).** One
  commit:
  - `ClaimRow` gains `actor: String`/`subject: String` and loses
    `trigger: String`, directly — no additive-field cascade staging a prior
    round proposed and this ruling drops (Decisions, above): nothing needs
    `trigger` to keep compiling once this same commit also deletes every
    function that reads it.
  - Every `ClaimRow` literal (`claim_row_of`) and the
    `claim(name, actor, subject) -> ClaimRow` test helper
    (`mod.rs:510-512`) move to the full three-field form immediately; the
    helper's **11 callers** (17 call sites, Per-validator table, above) are
    each already being touched or deleted in this same commit, so there is
    no window where a two-argument caller must keep compiling against a
    three-argument helper.
  - `claim_row_of`, `claim_row_in` and `outcome_satisfies` — the three
    functions a prior round proposed keeping running (R5/V3, superseded) —
    are reset to `todo!()` like every other new-or-changed body; each
    still-live disjunct of theirs a Phase 5 validator must reach (the old
    `fields[0]`/`name` read, the line-opens-with-`CLAIM` check, the
    `Unjoinable => false` arm) is retyped through the reset the same as any
    fresh skeleton's, not preserved as running code.
  - `trigger_satisfied_by`, `s2_finding_line`, `s2_finding_text`,
    `s2_finding_for` are deleted outright, together with the validators
    that call them directly and have no repoint-and-rename path of their
    own (Per-validator table's five "delete, Phase 3" rows, above); the
    three "repoint + rename, Phase 5" rows there have their own bodies
    removed here too, rewritten at Phase 5 under the new name, not deleted
    outright. `trigger_satisfied_by`'s own citation of the now-aliased
    `OwnFunctionNameEqualToNounSatisfies` (`mod.rs:342`) is deleted along
    with the function itself, not repointed to anything, since nothing
    about function-name-equality survives for it to repoint to.
  - `outcome_of`'s own per-claim call moves from `s2_finding_for` to
    `s2_lines_for` — a real, written flow composition (`s2_op_join`/
    `s2_op_finding`/`s2_op_unjoinable`/`s2_noun_lines`'s own calls), not a
    `todo!()`: composing already-`todo!()`-bodied functions is ordinary
    flow, the same as any fresh skeleton's own dispatcher. `Outcome.s2`'s
    own doc comment is reworded here too (Shape, above) — it is this commit
    that changes what fills the field, so it is this commit's own edit to
    make, not Phase 2's (which owns `spec.rs`, not `mod.rs`).
  - `parameters_carry_noun` also moves to a temporary `todo!()`, though its
    own code does not otherwise change (Behaviour, "Amendment," above; S5)
    — an already-correct body cannot be Phase-5-confirmed red for the new
    claim it gains, `ASubjectAbsentFromEveryParameterAnswersFalse`, so it
    takes the same window the cascade precedent uses for working code a new
    claim lands on, restored unchanged at Phase 7.
  - Every other new function (`crate_rooted_actor`, `without_method_owner`,
    `resolved_actor`, `ActorJoin`/`actor_join`/`matched_join`/
    `unmatched_join`, `s2_op_join`, `s2_op_finding`, `s2_op_unjoinable`,
    `s2_op_matched`, `s2_op_finding_text`, `s2_op_unjoinable_text`,
    `receiver_is_self`, `owner_satisfies`, `normalized_owner`,
    `subject_noun`, `subject_satisfied_by`, `s2_noun_via_actor`,
    `s2_noun_fallback`, `s2_noun_finding_line`, `s2_noun_finding_text`,
    `s2_noun_lines`) gets a signature, its `#[implements]`, and a `todo!()`
    body **naming its own parameters in the panic message** — a bare
    `todo!()` classifies as flow (Layer-0 skeleton constraint), and a
    signature this wide would then read as roughly eleven rule-V findings
    rather than eleven ordinary leaves-to-be.
  - Every citation is repointed to its own final name in this same commit
    — `parameters_carry_noun`'s own citation moves directly to
    `ASubjectInAParameterSatisfies`, never through the now-aliased
    `NounInAParameterSatisfies` (no alias points at another alias, for a
    code citation the same way it already holds for an alias target); every
    other `#[implements]` citation naming one of the eight old names above
    is repointed the same way (Per-claim disposition, above).

  `cargo check --all-targets` and `cargo lid-rs shape` (Phase plan, above)
  both pass at this phase's own exit.

  **Collateral reddening (S1): accepted, not specially guarded against.** A
  validator of an unchanged claim (Claims: unchanged, above) that happens to
  exercise a function this phase resets to `todo!()` — directly, or by
  composition, the way `parse_dump_lines` composes `claim_row_in` — goes red
  between this phase and Phase 7 exactly as a freshly-`todo!()`'d new claim
  does. Phase-check 5's own red set is anchored to the claims this change
  adds or renames, so a collaterally broken unchanged test outside that set
  passes the check silently either way, the same as any other mid-slice
  window (`gate-is-red-between-phases-3-and-5`). **Corrected at the p5 review
  (R-p5-5): two unchanged claims are made red this way, not one.**
  `parse_dump_lines` runs `claim_row_in` over every line of its own input,
  unconditionally, via its own `filter_map` — once `claim_row_in` is
  `todo!()`, calling `parse_dump_lines` with any non-empty output panics on
  its first line regardless of that line's own kind. `ALineOfNeitherKindIsIgnored`
  — whose own validator (`a_line_of_neither_kind_is_ignored`) calls
  `parse_dump_lines` with a mixed fixture — is one case; `AnImplLineParsesItsThreeFields`
  — whose own validator (`an_impl_line_parses_its_three_fields`) calls
  `parse_dump_lines` with two `IMPL`-only lines and reads only the `.0` half
  of its answer — is the other, reddened the identical way even though its
  own fixture carries no `CLAIM` line at all: `claim_row_in` still runs
  against each `IMPL` line through the same `filter_map` and still panics.
  `ALineOfNeitherKindIsIgnored` remains the one case already tracked by name
  for the unrelated reason (R2, Per-validator table, above) that its own
  fixture's `CLAIM` line must widen to five-plus fields regardless of
  `todo!()`, to keep demonstrating that a good `CLAIM` line survives among
  ignored malformed ones.
- **Phase 5. Failing-first `#[validates]` tests, confirmed red.** Each
  validator calls its own cited function, whose body is `todo!()` at this
  point — that single sentence is the whole red path, with no per-claim
  table needed the way R5/V3's own kept-body exception once required
  (Decisions, above): uniform `todo!()` makes the sentence true by
  construction for every claim without exception, new or renamed alike,
  including all eight renamed claims and `parameters_carry_noun`'s own new
  one. Fixtures vary each new dimension named in the PO ruling: for S2-op —
  matching, non-matching, a `method@` actor, a `derive@`-shaped
  (zero-in-crate) actor, an empty actor, **and a citing edge for a
  *different* claim whose own item equals this claim's actor** (the PO-1
  fatal-defect regression: the buggy draft would have matched this fixture,
  the fixed `s2_op_join` must not); for S2-noun — the subject in a
  parameter, via the receiver's owner, **via a non-receiver first parameter
  also typed `Self`** (PO-8's own residual, false-satisfaction case — a
  fixture proving it, not just naming it), **a subject absent from every
  parameter** (S5, pairing `ASubjectInAParameterSatisfies` with a fixture it
  cannot vacuously pass), absent, an empty subject, the no-actor fallback;
  and S5's remaining three negative fixtures, one apiece: a non-variant
  subject (`subject_noun`), a lower-case second-to-last actor segment
  (`without_method_owner`), a non-`crate::`-rooted actor
  (`crate_rooted_actor`), and `Self` written at a second, non-receiver
  parameter position (`receiver_is_self`).
- **Redo after the p5 review (R-p5-1..6).** A review of `5d32e1b`'s own
  validators found the claim-level defects Decisions, below, records; before
  Phase 7:
  - **p2b.** `spec.rs` gets three renames, each a direct `#[deprecated]`
    alias from its own withdrawn name (`S2LinesForOrdersItsFindingsOpThenNoun`,
    `S2LinesForOrdersItsUnjoinableLinesOpThenNoun`,
    `TheResolvedActorIsCrateRootedThenMethodOwnerStripped` → their successors,
    Claims: renamed, above), and one in-place reword
    (`AnS2NounFindingNamesTheClaimAndSubjectVerbatim`, same name, both exact
    wordings stated).
  - **p3b.** Repoints the `#[implements]` on `s2_lines_for` and
    `resolved_actor` to the new names. `resolved_actor` stays `todo!()`,
    naming its own parameters; `s2_lines_for`'s own written composition is
    unchanged.
  - **p5b.** Renames and repoints the three validators
    (`the_resolved_actor_is_crate_rooted_then_method_owner_stripped`,
    `s2_lines_for_orders_its_findings_op_then_noun`,
    `s2_lines_for_orders_its_unjoinable_lines_op_then_noun` — Per-validator
    table, above), and adds the `crate::run`/`App` fixture (R-p5-2) and the
    `&SelfRef`/`Self` fixture (R-p5-4). Each renamed claim is red at p5b:
    `resolved_actor` through its own `todo!()`, `s2_lines_for` through
    `s2_op_join`'s own `todo!()`.
  - **A hand commit** deletes the three branch-only aliases, once `cargo
    check` shows nothing cites them.
  - **Then Phase 7,** as below.
- **Phase 7. Implement the leaves, gate, commit.** Every `todo!()` from
  Phase 3, not re-listed here a second time (R5: an earlier draft named a
  subset of the same functions again, risking the two lists drifting apart)
  — **corrected:** `actor_join` dispatches on **two** arms (`Some`/`None`),
  not three; its own enum, `ActorJoin`, has three *variants*, a different
  count from its own function's own match arity (Shape, above,
  `dispatch_arity: 2`).
- **Phase 8.** Change = this LLD's own next edit.

## References

- `README.md:862-902`, `:904-907`, `:1244-1246`, `:1349-1354`, `:1536-1544`,
  `:1938-1939` — checks 19-22, the false-positive paragraph and the
  `[workspace.metadata.lid_rs.conformance]` example, the worked example, the
  honest-limits statement.
- `README.md:386-440` — §3.5, the controlled claim language and its three
  roles (actor, subject, object); the S2-op/S2-noun split's own grounding
  (step 5, change B).
- `lid-rs/src/graph/mod.rs:221-345`; `lid-rs/src/graph/lld.md:649-762`,
  `:930-1036` — `claim_dump_line`, "Stage 4.2 A," and "Step 5 of the
  three-role decision, change A" (the widened `CLAIM` line this document's own
  change B reads).
- `lid-rs/src/outcome/lld.md:558-569` — Deferred 1 and 3.
- `lid-rs/src/registry/mod.rs:6-23`; `lid-rs/src/claim/mod.rs:57-78` —
  `SpecMeta`, `ClaimMeta` (`actor`/`subject` fields, `:67-72`).
- `lid-rs-shape/src/spec.rs:144` — the function-trigger example grounding
  the S2 ruling.
- `lid-rs-macros/src/claim/mod.rs:607-611`, `:586-624`, `:718-758`;
  `src/expand.rs:205-368`, `:475-495` — `link`, `actor`/`subject`/`roles`,
  `Link`/`Link::read` (the mark-kind-erasing `operation: bool`), `citation`/
  `cite_fn`/`item_path_expr`/`edge_registration`. (`lid-rs-macros/lexicon.toml`
  and `src/claim/lexicon.rs:98-186`'s template grammar are `lld/conformance
  --s1`'s own references, not read by this slice.)
- `lid-rs-shape/src/lib.rs:75-104`, `:268-306`; `src/source.rs:9-34`;
  `src/signature.rs:32-46` — `Signature` (`parameters`/`owner`, `:87-103`),
  `signatures`, `crate_roots`, `written_type` (a receiver's own type is
  written `Self`/`&Self`/`&mut Self` into `parameters`, `:44`, with no signal
  kept for which entry, if any, was the receiver — the PO-8 imprecision's own
  source, `receiver_is_self` above).
- `lid-rs-shape/src/lib.rs:252-260`, `:284-291`, `:352-364` — `classify`,
  `signatures`, `check`: the three entry points this document's own
  scratch-crate verification called directly (Decision, "Shape rows verified
  against the real classifier").
- `lid-rs-macros/src/noun_assertion/lld.md:573-579` — the "verified: …" Shape
  table convention this document's own change B revision adopts.
- `lid-rs/src/lib.rs:64-141` — the four hand-registered `const _` blocks
  citing `lid_rs_macros::…` items, "the standing exception for proc-macro
  crates": the concrete evidence a `derive@`/`macro@` actor's own citing edge
  is never in-crate.
- `lid-rs-shape/src/rule.rs` (whole file) — F1–F6, `is_call`,
  `is_admitted_argument`, `is_decision_structure`, `dispatch_arity`: the
  mechanics every flow/leaf classification above is traced against.
- `lid-rs-shape/src/violations.rs` (whole file) — rules A, B, V;
  `unwrapped_once`, `tested_name`, `DENIED`, `ok_type`: the mechanics every
  rule-V audit above is traced against.
- `cargo-lid-rs/Cargo.toml:14-21`; root `Cargo.toml:22` — this slice's own
  dependencies (no `syn`; that pin is `lld/conformance--s1`'s own addition,
  reusing the workspace's existing one).
- `cargo-lid-rs/src/mutants.rs:150-217`; `src/mapping.rs:9-84` —
  `dump_registry`/`parse_dump` (unchanged, uncalled); `EdgeRecord`,
  `plan_for_mutant`, `specs_for_fn` (the join's precedent; its module/
  full-suite fallback for uncited code does not reach a subprocess, which is
  why `dump`/`outcome_of`/`report` are exempted in `.cargo/mutants.toml`
  instead — Decision, "Measuring the subprocess composition").
- `cargo-lid-rs/src/project.rs:89-91`, `:116-121`, `:206`, `:250-256`,
  `:326-345` — `Project::root`, `library_members`, `cargo`, `setting_node`,
  `cargo_command`, `capture`.
- `cargo-lid-rs/src/shape_report/mod.rs:16-40`, `:277-343`, `:676-793`,
  `:735-739`, `:1366-1368` — `Level`, `Config`, `Crate`, `crates_of`,
  `rebased`, `shape_status`, `run`/`no_arguments`, the workspace-root
  rebasing fixtures.
- `cargo-lid-rs/docs/intent/shape.md:98-104`, `:304` — the real, committed
  evidence for `level_of`/`table_of`'s existing Rule A findings and
  `shape_report::run`'s existing Rule B finding — the crux's own evidence.
- `cargo-lid-rs/src/catalog/mod.rs:208-230`; `:1036-1060` — `UNBUILT` and its
  `REASONS`/`BUILT` fixtures; the `conform` row survives this slice's
  landing untouched (Deferred item 11).
- `cargo-lid-rs/src/phase/mod.rs` — `Step::ShapeCounts`,
  `ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap`: the zero
  baseline this document is built to never trip; the phase plan's new exit
  check lands beside this step's own gate-time run.
- `cargo-lid-rs/src/phase/policy.rs:580` onward — `own_table`.
- `cargo-lid-rs/src/lld_review/mod.rs:865-867` — `path_segments`: why a row
  with a bare `<'a>` is skipped by `ShapeAgrees`.
- `Cargo.toml:42-68` — the current `[workspace.metadata.lid_rs]` tree.
