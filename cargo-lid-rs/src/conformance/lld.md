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
  parameter types." **This slice.**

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
below, extending the "no dedicated unit validator" row). `config_of` has no
entry of its own in the leaf→claims list below for that reason, not by
oversight.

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
`claim_row_of` reads exactly two of a `CLAIM` line's fields — `name` at
index 0, `trigger` at index 2 — and does not store index 1 (`verb`) or the
variable-width template fields that follow: **`ClaimRow` carries only
`name`/`trigger`** (Decision, below) — storing an unread field fails
`-D warnings`' dead-code lint the moment nothing reads it, and nothing in
this slice reads `verb` or a template.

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
`s2_finding_for`, for the same "one claim, one deciding leaf" reason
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

S1 is "every implementer... checked" (`README.md:876`); S2 reads "no
implementer has the linked noun" — singular verdict (`:872`), confirmed by
the worked example checking `Credentials` once, found on the entry point
(`:1541-1544`).

**A trigger in this workspace commonly names a function, not a noun type.**
`lid-rs-shape/src/spec.rs:144`, `/// When [`classify`](crate::classify)
reads a function...` — `classify` is a function; `link`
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

### Output and exit status

`Outcome` carries exactly two lists in this slice — `s2`, `unjoinable` — not
four: S1's own `s1`/`unmatchable` fields have nothing to write them yet
(`s1_findings` does not exist here), and an unwritten struct field is the
same dead-code failure an unread one is. `outcome_of` extends both from
`s2_finding_for`'s own `(Option<String>, Vec<String>)` per claim (the
`Option` flattened into at most one line). S1's own change adds its two
fields back beside a real writer for each, not before.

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

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| SPLIT: S1 is a second change | This slice ships `run`, config, dump/parse, the crate-scope filter, the join, S2, `conform_status` — no `syn` dependency; S1 (the `syn::Type` matcher) is `lld/conformance--s1`, its design kept compacted in Deferred item 1 | One slice for both checks, as originally drafted | A third review counted ~42 claims across the original draft — roughly twice a typical slice's size — and found the risk concentrated in one place: Phase 5's red run and check 12's mutant plan both scale with the claim count, and the recursive `syn` structural matcher is the riskiest part of the whole document to get right the first time. Splitting it out leaves this slice at ~30 claims, close to a typical slice's size, with S1's own change free to be reviewed and gated on its own. |
| Every 3+-way decision is a flow dispatcher, not a copied `shape_report` leaf | Each such function's arms pass only bound values (paths/references), making it flow and rule-A-exempt | Mirror `shape_report::level_of`/`table_of` verbatim | `cargo-lid-rs/docs/intent/shape.md:98-104` already lists both as Rule A findings today — copying their shape imports a pre-existing defect into a slice whose baseline is 0. |
| `run`'s body binds the intermediate `project` first | `no_arguments(args)?; let project = Project::load()?; report(&project)` | `shape_report::run`'s own `no_arguments(args)?; report(&Project::load()?)` | The latter's argument is a reference to a call, not a path — `is_admitted_argument` rejects it, F3 fails, and it is *already* an unmarked Rule B finding in HEAD's `shape.md:304`. This is the crux this document resolves with evidence, not assumption. |
| Config readers take domain types (`&Value`), not `&str` | `level_spelled(spelled: &Value)`, `table_of(node: Option<Value>)` | Extract `&str`/pattern-matched primitives before calling | Making these flow (to escape rule A's arity check) makes rule V apply to them; `&str` is denied, `&Value` is not — the fix is the parameter type, not the control flow. |
| The join key | `(file, function)`, rebased against the **workspace** root | Fold in `Signature.owner`; parse `Edge.item`'s module path; rebase against a manifest directory | `Edge.item` carries no `impl` qualifier at all (`expand.rs:475-478`); `Edge.file` (`file!()`) is workspace-root-relative, confirmed by `shape_report::report`'s own rebasing and its `"app/src/lib.rs"` fixtures. |
| Zero/multiple join matches | Reported in a separate `unjoinable` list, no finding, no guess | Skip silently; pick the first match | Silence hides an unverifiable citation; guessing among several signatures is the "parse Rust source to resolve a name" constraint 2 forbids. |
| S2 scope and meaning | Per claim; satisfied by an implementer's own function name equalling the trigger, or the noun in a parameter | Per implementer, matching S1's own scope (README's literal text); noun-only | The worked example checks the trigger once per claim (`:1541-1544`) — README's own scope. The function-name disjunct is added because this workspace's own claims name function triggers (`lid-rs-shape/src/spec.rs:144`), a divergence for tenet 1 (Deferred). |
| `ClaimRow` carries only `name`/`trigger` | `verb` and the template fields are read from the line's own tokens but not stored | Parse and store all four fields now, fixing the full `CLAIM` line format as this slice's own claim | Nothing here reads `verb` or a template — an unread struct field fails `-D warnings`' dead-code lint the moment it exists. Fixing the full line format is S1's own claim to make, made against the fields S1 actually consumes, not guessed at here. |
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
| No classifier-steering | A construct is chosen for what the code naturally does; a genuinely-flow function whose signature carries a denied primitive is fixed by a domain type, by taking the value it was extracted from, or by naming the decision out as its own flow dispatcher — never by an atypical construct (manual slicing over `strip_prefix`, an unneeded guard, a bare-path arm in place of a real call) picked because of how the shape pass would read it | An earlier draft's `stripped_arrow` (hand-sliced instead of `strip_prefix`, to force a non-call arm) and its framing of a since-removed `template_matches`/`verdict_of` as "deliberately" left as leaves | Choosing a construct because of its effect on classification is evading rule V, not satisfying it — the same class as suppressing a lint (PO ruling). `join_outcome`, `outcome_satisfies`, `s2_finding_line`, above, are this slice's own corrected shapes; S1's own change (Deferred item 1) inherits the same rule for `type_matches`/`parsed_verdict`. |
| One claim, one deciding leaf; a pure composition cites none | `config_of`, `dump`, `outcome_of`, `report` carry no claim of their own — the leaf→claims list simply has no entry for them | Let a composing function restate or summarize the claims of the leaves it calls | A restated claim is a second place the same fact can go stale, and `UnvalidatedSpecsFailTheGraphCheck` (Phase 7) refuses a claim with no possible validator outright — a subprocess call or a pure composition over already-claimed leaves has neither a unit to validate it nor a fact of its own to state. |
| Measuring the subprocess composition | `dump`, `outcome_of` and `report` are exempted from check 12 in `.cargo/mutants.toml`'s `exclude_re` | Cite them anyway, accepting they have no possible validator; mock the subprocess to unit-test `dump`; rely on check 12's module/full-suite fallback for a mutant inside them, same as any untraced code (`mapping.rs::plan_for_mutant`'s own fallback) | A claim `UnvalidatedSpecsFailTheGraphCheck` (Phase 7) refuses outright is worse than no claim, and a real `cargo test` subprocess in a unit test is slow and fragile — the same tradeoff `mutants::dump_registry` already makes uncontested in this codebase. The fallback was expected to cover a mutant inside them the way it covers other untraced code, but the gate disproved it: job `6029f0a` left four survivors across the three functions — `dump` runs a real subprocess no in-process test reaches, and `outcome_of`/`report` compose only over `dump` and over leaves already claimed and validated elsewhere, so neither holds a branch a module or full-suite run exercises differently. The exemption is written as an `exclude_re`, not `#[mutants::skip]`, for the same reason `coach::read_line`'s is (`cargo-lid-rs/src/coach/lld.md` § Decisions & Alternatives, "Measuring the terminal read"): the attribute needs the `mutants` crate in `[dependencies]`, which tenet 3 refuses while a constrained option works. |
| `empty_table`'s equivalent mutant | Exempted from check 12 in `.cargo/mutants.toml`'s `exclude_re` | Inline `Ok(Map::new())` into `table_of`'s `None` arm, deleting `empty_table` | Its only mutant, `Ok(Default::default())`, is equivalent — `Map::default()` is `Map::new()` — so no test can ever distinguish the two; the survivor names nothing a claim could state. Inlining removes the function but not the problem: `Ok(Map::new())`'s own argument to `Ok` is the call `Map::new()`, not a bound value, and a call is not an admitted argument (`is_admitted_argument`, `lid-rs-shape/src/rule.rs:201-212`) — `table_of`'s `None` arm would stop being admitted, `table_of` would lose flow status, and its existing three arms would trip rule A as a leaf. |
| Edges are filtered to a claim's own citing edges before joining | `cites_claim(edge: &ImplEdge, claim: &ClaimRow) -> bool` (`edge.spec == claim.name`); `s2_finding_for` filters `edges` through it before calling `join_for`/`join_outcome` for that claim | Filter or group edges by claim inside `outcome_of` | `outcome_of` carries no claim of its own (Decision, "One claim, one deciding leaf") — deciding which edges belong to which claim there would be a decision with nowhere to record it. `s2_finding_for` is already the per-claim decision's own home, so `cites_claim` is that decision's own leaf, citable and validatable, exactly where the join it gates lives — a Phase 2 review found the join running unfiltered, joining any implementer to any claim. |
| `signature_of` has no caller in this slice | Deleted; `lld/conformance--s1`'s own change (Deferred item 1) adds it back beside `s1_findings`, its first real consumer | Route `outcome_satisfies` through it instead of matching `JoinOutcome` directly | Nothing here calls it — an unread signature extractor is exactly the dead-code shape `-D warnings` refuses. Rerouting `outcome_satisfies` through it would reshape a leaf that is already correct and settled, purely to manufacture the extractor a caller — solving the wrong problem. |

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
   reading.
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
| `Level` | — | `Warn` or `Deny`, and no third. Not [`shape_report::Level`](crate::shape_report::Level). |
| `Config` | — | `level: Level`. |
| `Value` | — | `serde_json::Value`, a private `use`, not re-exported; read directly rather than pre-extracted to `&str` (Decision, "Config readers take domain types"). |
| `config_of(project: &Project) -> Result<Config, String>` | leaf (struct-literal tail) | Composes `table_of`/`level_of`, citing neither's claim again (Decision, "One claim, one deciding leaf"); arity 0. |
| `table_of(node: Option<Value>) -> Result<Map<String, Value>, String>` | **flow**, 3-arm dispatcher | Every arm a single call on a bound value (Behaviour, "Configuration"). Params/Ok-type audited: `Option<Value>` and `Map<String,Value>`, neither denied. |
| `empty_table() -> Result<Map<String, Value>, String>` | leaf | `Ok(Map::new())` — nested call, forced leaf; arity 0. |
| `malformed_conformance_node(other: &Value) -> Result<Map<String, Value>, String>` | leaf | Needs `format!`; arity 0. |
| `level_of(value: Option<&Value>) -> Result<Level, String>` | **flow**, 2-arm | Audited: `Option<&Value>` unwraps to `&Value`, not denied; Ok-type `Level`, not denied. |
| `level_spelled(spelled: &Value) -> Result<Level, String>` | **flow**, 3-arm dispatcher over string-literal *patterns* (invisible to F5) | Audited: `&Value` param, `Level` Ok-type, neither denied. |
| `malformed_level(spelled: &Value) -> Result<Level, String>` | leaf | Needs `format!`; arity 0. |
| `ClaimRow` | — | `name`, `trigger`: `String` — only what S2 reads (Decision, "`ClaimRow` carries only `name`/`trigger`"); `verb` and `templates` are S1's own fields, added back by its own change. |
| `ImplEdge` | — | `spec`, `item`, `file`: `String` — owned here, not [`mapping::EdgeRecord`](crate::mapping::EdgeRecord). |
| `dump(project: &Project, package: &str) -> Result<String, String>` | leaf (literal argument array) | The one subprocess call; carries no claim, exempted from check 12 (Decision, "Measuring the subprocess composition"). |
| `parse_dump_lines(output: &str) -> (Vec<ImplEdge>, Vec<ClaimRow>)` | leaf (tuple tail) | Two independent `filter_map`s, each closure invisible to F3 (not the chain's final call); arity 0. |
| `impl_edge_in(line: &str) -> Option<ImplEdge>` | leaf | ≤2 arms. |
| `claim_row_in(line: &str) -> Option<ClaimRow>` | leaf | ≤2 arms. |
| `impl_edge_of(fields: &[&str]) -> ImplEdge` | leaf (struct literal) | Arity 0. |
| `claim_row_of(fields: &[&str]) -> ClaimRow` | leaf (struct literal) | Reads `fields[0]`/`fields[2]` only (`name`/`trigger`); `fields[1]` (`verb`) and any further template fields are read past, not stored. Arity 0. |
| `owned_by_crate(name: &str, prefix: &str) -> bool` | leaf (`format!`) | The claim-name/edge-spec crate-prefix filter, its own leaf (Decision). Arity 0. |
| `crate_module_prefix(package_name: &str) -> String` | leaf (literal `.replace` args) | Cargo's default lib-name rule; arity 0. |
| `last_segment(path: &str) -> &str` | leaf | Text after the final `::`; reused for a trigger's own noun. Arity 0. |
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
| `parameters_carry_noun(signature: &Signature, noun: &str) -> bool` | leaf (closure to `.any()`) | Arity 0. |
| `contains_noun(type_tokens: &str, noun: &str) -> bool` | leaf (closure to `.split()`/`.any()`) | Whole-identifier-token match, never a substring. Arity 0. |
| `trigger_satisfied_by(signature: &Signature, noun: &str) -> bool` | leaf (`\|\|` is no F1 tail form) | Own-function-name-equals-noun, or noun-in-a-parameter. Arity 0. |
| `outcome_satisfies(outcome: &JoinOutcome, noun: &str) -> bool` | leaf (bare `false` arm) | Unjoinable has no signature to ask, so `false` is the domain answer, not a picked shape. Arity 0 (2 arms). |
| `s2_finding_line(satisfied: bool, claim: &ClaimRow) -> Option<String>` | leaf (bare `None` arm) | A 2-arm `bool` match, safe under rule A regardless of classification (Decision, "No classifier-steering"). Arity 0. |
| `s2_finding_text(claim: &ClaimRow) -> String` | leaf (`format!`) | Own claim, fixing the exact wording. Arity 0. |
| `s2_finding_for(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], root: &Path) -> (Option<String>, Vec<String>)` | leaf (tuple tail) | Empty-trigger guard (≤2 arms); filters `edges` through `cites_claim` before `join_outcome`/`outcome_satisfies`/`s2_finding_line` — already-named, none re-matched here. Arity 0. |
| `Outcome` | — | `s2`, `unjoinable`: `Vec<String>` — S1's own `s1`/`unmatchable` fields are added back by its own change, with a real writer (Behaviour, "Output and exit status"). |
| `outcome_of(project: &Project, crate_: &`[`shape_report::Crate`](crate::shape_report::Crate)`) -> Result<Outcome, String>` | leaf (composition) | `dump` + `parse_dump_lines`, `owned_by_crate`-scoped, folds `s2_finding_for`. Carries no claim (Decision). Arity 0. |
| `report(project: &Project) -> Result<(), String>` | leaf (composition) | `config_of`, [`shape_report::crates_of`](crate::shape_report::crates_of) (reused — carries `ThePopulationIsEveryLibraryMemberAtItsManifestDirectory` already, cited there, not restated here), `outcome_of` per crate, prints, `conform_status`. Carries no claim of its own (Decision). Arity 0. |
| `conform_status(level: Level, s2_total: usize) -> Result<(), String>` | leaf (`format!` in the refusal arm) | Takes no `unjoinable` count — a signature fact, not a claim (Decision). Arity 0 (a single `if`). |
| `no_arguments(args: &[String]) -> Result<(), String>` | leaf (`Err(format!(...))`) | Two arms, safely under `dispatch_arms`. |
| `run(args: &[String]) -> Result<(), String>` | **flow** (the crux) | `pub`. `no_arguments(args)?; let project = Project::load()?; report(&project)`. Audited: `&[String]`/`()` neither denied (Behaviour, "The crux"). |

**Leaf → claims it cites** (a list, not a second `## Shape` table —
`table_at` reads every pipe row up to the next heading as one table, header
and separator included, so a second one here would corrupt the first's row
count):

- `table_of`/`empty_table`/`malformed_conformance_node` —
  an-absent-node-is-an-empty-table, a-present-object-is-carried-unchanged,
  a-non-table-node-is-refused-naming-it
- `level_of`/`level_spelled`/`malformed_level` — absent-level-is-warn,
  the-string-warn-is-read-as-warn, the-string-deny-is-read-as-deny,
  any-other-string-is-refused-naming-it
- `parse_dump_lines`, `impl_edge_in`, `claim_row_in`, `impl_edge_of`,
  `claim_row_of` — an-impl-line-parses-its-three-fields,
  a-claim-line-parses-its-name-and-trigger, a-line-of-neither-kind-is-ignored
- `owned_by_crate` — a-name-is-owned-by-a-crate-only-past-its-own-double-colon
- `crate_module_prefix` — package-hyphens-become-underscores
- `last_segment` — the-last-segment-of-a-path-is-after-its-final-double-colon
- `rebased` — a-signatures-file-is-rebased-against-the-workspace-root
- `join_for`/`matching_signatures`/`zero_join`/`one_join`/`many_join` —
  a-unique-signature-match-joins-the-edge, zero-matches-answer-join-zero,
  several-matches-answer-join-many-carrying-the-count (classifying the
  match count this far is as far as this group's own claim goes;
  *reporting* a zero or multiple match is `join_outcome`'s own decision,
  next, not restated here — Decision "One claim, one deciding leaf")
- `join_outcome`/`joined_signature` —
  a-zero-or-multiple-join-is-reported-not-checked
- `unjoinable_zero` — a-zero-match-names-the-claim-and-edge-verbatim
- `unjoinable_many` — a-multiple-match-names-the-claim-edge-and-count-verbatim
- `unjoinable_line_of` — only-an-unjoinable-outcome-becomes-a-report-line
- `cites_claim` — an-edge-joins-for-a-claim-only-when-it-cites-that-claim
- `contains_noun`/`parameters_carry_noun` —
  a-whole-token-match-is-required-not-a-substring
- `trigger_satisfied_by` — own-function-name-equal-to-noun-satisfies,
  noun-in-a-parameter-satisfies
- `s2_finding_for`/`outcome_satisfies`/`s2_finding_line` —
  empty-trigger-has-no-s2-finding, any-satisfying-implementer-is-no-finding,
  no-satisfying-implementer-is-one-finding-for-the-claim,
  the-report-lines-are-exactly-the-unjoinable-lines-of-the-claims-own-citing-edges
- `s2_finding_text` — an-s2-finding-names-the-claim-and-its-trigger-verbatim
- `conform_status` — findings-at-warn-never-fail-the-run,
  findings-at-deny-with-zero-total-answer-ok,
  findings-at-deny-fail-naming-the-total
- `no_arguments`/`run` — any-argument-is-rejected-by-name

**No entry above for `config_of`, `dump`, `outcome_of`, `report`**: each is a
pure composition (or, for `dump`, a subprocess call) that cites no claim of
its own — Decision "One claim, one deciding leaf" and "Measuring the
subprocess composition." An absent entry here means exactly that, not
an omission.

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

**Phase plan.** `cargo lid-rs shape` over the whole tree is added as a
**Phase 3 and Phase 4 exit check** for this slice, beside `cargo check`:
this document's own shape-cleanliness reasoning is exactly the kind of
thing a hand trace can get wrong in a way only the real classifier catches,
and the check already exists, is idempotent, and writes nothing this slice
does not already write to by hand (`shape.md` is regenerated, not part of
this slice's own commit). A finding at either exit fails the phase exactly
as a failing `cargo check` does.

## References

- `README.md:862-902`, `:904-907`, `:1244-1246`, `:1349-1354`, `:1536-1544`,
  `:1938-1939` — checks 19-22, the false-positive paragraph and the
  `[workspace.metadata.lid_rs.conformance]` example, the worked example, the
  honest-limits statement.
- `lid-rs/src/graph/mod.rs:221-345`; `lid-rs/src/graph/lld.md:649-762` —
  `claim_dump_line`, "Stage 4.2 A."
- `lid-rs/src/outcome/lld.md:558-569` — Deferred 1 and 3.
- `lid-rs/src/registry/mod.rs:6-23`; `lid-rs/src/claim/mod.rs:57-78` —
  `SpecMeta`, `ClaimMeta`.
- `lid-rs-shape/src/spec.rs:144` — the function-trigger example grounding
  the S2 ruling.
- `lid-rs-macros/src/claim/mod.rs:607-611`; `src/expand.rs:205-368`,
  `:475-495` — `link`, `citation`/`cite_fn`/`item_path_expr`/
  `edge_registration`. (`lid-rs-macros/lexicon.toml` and
  `src/claim/lexicon.rs:98-186`'s template grammar are `lld/conformance
  --s1`'s own references, not read by this slice.)
- `lid-rs-shape/src/lib.rs:82-98`, `:268-306`; `src/source.rs:9-34` —
  `Signature`, `signatures`, `crate_roots`.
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
