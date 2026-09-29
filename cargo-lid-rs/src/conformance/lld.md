# conformance — `cargo lid-rs conform` runs checks 19 (S1) and 20 (S2) over the workspace

## Context

Burn-down 4.2, part C of four (part A landed at `d81e59b`; part D is named
out of scope below; part B — S1 — is a second change, split from this one,
below). README §4.7 (`README.md:862-872`) states two Tier 1 checks that read
a claim's own content against the shape pass's signatures:

- **S1 — Return shape contradicts the verb** (check 19): "An implementer's
  return type matches none of the verb's templates." **Was not this slice**
  — Decision "SPLIT," below. **Superseded 2026-09-24 (step 6b): this document
  now builds S1 too** — see "Amendment 2026-09-24 (step 6b): S1 — return
  shape contradicts the verb," below. The quote above is checks 19/20's own
  original README reading (`:871`, pre-three-role); S1 now reads the claim's
  `object`/`owner`/`negated`/`templates` fields the three-role decision and
  step 6a's dump widening add, not a bare "trigger."
- **S2 — Trigger absent from the entry** (check 20): "For a claim with a
  trigger or condition clause, no implementer has the linked noun in its
  parameter types." **This slice.** **Superseded 2026-09-24 (step 5, change
  B):** README's own text now reads the actor/subject split this slice's
  change B implements (`:872`); the quote above is Part A/B/C's own original
  reading, kept for the record, not the current target.

Both need `lid_rs_shape::signatures()`, discharged by slice 18
(`lid-rs/src/outcome/lld.md:558-564`). Change B built `run`, the config
reader, the dump/parse, the crate-scope filter, the join, S2, and
`conform_status` — everything S1 needed except the recursive `syn` matcher
itself. **Superseded 2026-09-24 (step 6b):** that matcher is this document's
own new Behaviour amendment, below; `conform` reports **S1 findings, S2
findings, and unjoinable/unmatchable edges** once this change lands — it no
longer stops at S2.

## Amendment 2026-09-24 (step 6b): S1 lands, the SPLIT is discharged

`lld/conformance--s1-roles`, off `lld/conformance--s2-roles` at `13a424a`
(README `:871`; step 6b of the owner's three-role decision). The Decision
"SPLIT" (below) is now **discharged**, not reversed: it correctly kept S1 off
change B's own critical path while the three-role decision (actor/subject/
object/owner) was still being cut into the graph; step 6a
(`lld/graph--claim-object`, landed at `643e92d`, before this document's own
fifth predictive review) widened the `CLAIM` dump line to carry `object`,
`owner`, `negated` and the verb's own `templates` after `subject`, which is
exactly what S1 needs and what change B correctly declined to wait for. The
**PARKED** `lld/conformance--s1` draft
(`1ef0231`, "wip: conformance--s1 Phase 1 draft — PARKED pending the owner's
two-form trigger/object model") is superseded outright by this document, for
the same reason change B superseded Part A/B/C's own trigger-reading S2
prose: it predates the three-role model this workspace has since adopted.
Its own six review findings are carried forward and resolved or shown moot
below (Decisions, "Parked draft's review findings, resolved").

**What Part A transports (historical — the line as it stood before change A,
change B and step 6a each widened it further, all landed by this document's
own fifth predictive review).** `claim_dump_line` (`lid-rs/src/graph/mod.rs
:221-237`) formatted `LID-DUMP\tCLAIM\t{name}\t{verb}\t{trigger}\t{template}...`
from `verb`/`trigger`/`templates` alone — under Part A, **`object`/`owner`
were not yet on the line** (`lid-rs/src/claim/mod.rs:69-74` carried them;
`lid-rs/src/graph/lld.md:649-660` scopes the cut to conformance's own
inputs; step 6a has since added both, above). This slice reads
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

**Amendment 2026-09-24 (step 6b) — PO rulings for this change:**

1. **`ClaimRow` gains `object`, `owner`, `negated` and `templates`.** The
   `CLAIM`-line guard becomes eight fields after `CLAIM` (through `negated`;
   `templates` trails, zero-or-more). `AClaimLineParsesItsNameActorAndSubject`
   and `AClaimLineTooShortToCarryActorAndSubjectIsIgnored` are renamed to
   claims stating the full shape, direct `#[deprecated]` aliases at Phase 8,
   never chained: `AClaimLineParsesItsNameAndTrigger` (change A's own alias,
   still pointing at the first of these two) is repointed straight at this
   document's own final name, not at the intermediate one it names today.
   (The guard narrows again, to seven fields, once `trigger` itself retires
   — "Change C of the three-role decision: the CLAIM line is read without a
   trigger," below.)
2. **Which signature S1 reads. Superseded (R-S1-1, fifth predictive
   review):** this item's own actor-matched/fallback reading is exactly what
   README `:876` ("every implementer of a claim is checked, not just the
   entry point") rules out — kept below for the historical record only. The
   current design: S1 joins and checks **every** edge that cites the claim,
   independently of whatever S2-op did or did not match (Behaviour, "Every
   citing edge, independently of S2-op," above). ~~Where S2-op matched an
   edge: that edge's own joined signature — the identical join S2-noun
   already reads, not a second one. Where the claim names no actor: the
   fallback over the claim's own uniquely-joined citing implementers,
   satisfied when *any* matches, mirroring S2-noun's own fallback. Where
   S2-op matched no edge (`Unmatched` or `NoInCrateEdge`): S1 answers
   nothing — silent, the same as S2-noun.~~
3. **Applicability.** A negated claim gets no S1 line. A free verb (`*` or
   empty templates) gets no S1 line. A template needing `{object}`/`{owner}`
   while that field is empty gets one "nothing to bind" line — never a
   finding, never read as a wildcard.
4. **Binding.** `{object}`/`{owner}` bind the field's own last path segment,
   any leading `kind@` mark stripped first.
5. **Matching** is structural `syn::Type` comparison, never token equality
   except as the residual fallback: `_` matches anything; a path matches on
   its last segment's identifier plus its generic arguments, pairwise, equal
   counts required; a tuple (unit included) and a reference compare
   structurally; every dispatch this needs (`PathArguments`, generic-argument
   extraction, the count rule) is its own item and its own claim.
   `syn`'s `extra-traits` feature is **enabled** (Decisions, "`syn`'s
   `extra-traits` feature is enabled," below, R-S1-10 — reversing this
   item's own original reading) — the fallback comparison uses `syn::Type`'s
   own derived `PartialEq` directly; `quote` is not added to
   `cargo-lid-rs/Cargo.toml` at all.
6. **Level and total.** S1 shares `conformance.level` with S2 (README `:862`
   scopes the whole of §4.7, both checks, to that one knob) and the exit
   status is refused on `combined_total(s1_total, s2_total)` — `s1_total +
   s2_total` (R-S1-6), the sum this document's own change-B text already
   previewed ("Output and exit status," above), confirmed and claimed here
   rather than left as a stray sentence. S1's own lines carry an `S1:` label,
   in the style of `S2-op:`/`S2-noun:`.
7. **The parked draft's six review findings** are each resolved or shown
   moot (Decisions, "Parked draft's review findings, resolved," below).
8. **Process** mirrors change B: uniform `todo!()` from Phase 3 to Phase 7
   (S1, supersedes R5/V3, above, applies again — `conform` is still on no
   phase-check's own path, reconfirmed by the same `grep -rn conform
   cargo-lid-rs/src/phase/`, empty); phases 1 → 2 → 3 → 5 → 7, no Phase 4;
   every claim sentence compiled as `#[derive(Spec)]` in a scratch crate
   before this document reached a human; every new Shape row measured
   against the real `lid_rs_shape::classify`/`check` in a scratch fixture
   that also passes `cargo check`, holding the slice's own zero baseline.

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
pub fn run(args: &[String]) -> Result<(), ConformanceError> {
    no_arguments(args)?;
    let project = Project::load()?;
    report(&project).map_err(ConformanceError::from)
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

`no_arguments(args: &[String]) -> Result<(), ConformanceError>` mirrors `shape_report::
no_arguments`'s own two-arm match (`[] => Ok(())`, `[flag, ..] =>
Err(format!(...))`); the second arm's argument to `Err` is a macro call, not
a path, so the function is a leaf — with two arms, safely under
`dispatch_arms`, regardless.

## Behaviour

### `cargo lid-rs conform`

Takes no flag (`no_arguments`, above). Loads the project, computes `Config`,
walks every library member, prints every S1 finding, every S2 finding, and
every unjoinable or unmatchable edge, answers `Ok(())` or a refusal naming
the combined total of denying findings (`combined_total`, below — S1 plus
S2). **S1 now runs and its own lines are labelled `S1:`** — this document's
own change (Decision "SPLIT," discharged, above; `run`'s own signature is
unchanged, only its body's own walk gains S1's own calls). Wired up at
Phase 3 — "What lands by hand," below. **Amended 2026-09-25 (counts-doc):**
`conform` now also writes six tracked files as a side effect, one committed
`docs/intent/conformance.md` per library member (Amendment 2026-09-25,
"counts-doc," below) — stdout's own printed lines are unchanged.

### Configuration: `[workspace.metadata.lid_rs.conformance]`

One key, read through `Project::setting_node("conformance")` — `level`,
`"warn"` when absent, `"deny"` when written, refused naming the value
otherwise; the `conformance` node present but not a table is refused naming
`conformance`. Read as a **flow dispatcher pair**, not `shape_report`'s
private `level_of`/`table_of` copied verbatim — copying them would import
their own existing Rule A findings (`shape.md:98-104` again) into a
zero-baseline slice. `serde_json::Value` is foreign to this crate, so a
parameter of it cannot itself carry `Traceable`; `Foreign<'a, T:
?Sized>(&'a T)`, `cargo-lid-rs/src/lib.rs`'s crate-private borrowed wrapper,
carries it instead (`cargo-lid-rs/src/lld.md`'s own Shape row for `Foreign`).
Each arm either passes a value the match already bound or, where the arm
needs the map underneath an already-confirmed shape, reads it off a
zero-argument accessor chain rooted at that bound value — never a fresh
construction — so every arm is admitted and the functions are flow:

```rust,ignore
fn table_of(node: Option<Foreign<'_, Value>>) -> Result<Map<String, Value>, ConformanceError> {
    match node.as_deref() {
        None => empty_table(),
        Some(Value::Object(table)) => Ok(table.clone()),
        Some(other) => malformed_conformance_node(other.into()),
    }
}

fn level_of(value: Option<Foreign<'_, Value>>) -> Result<Level, ConformanceError> {
    match value {
        None => Ok(Level::Warn),
        Some(spelled) => level_spelled(spelled),
    }
}

fn level_spelled(spelled: Foreign<'_, Value>) -> Result<Level, ConformanceError> {
    match spelled.as_str() {
        Some("warn") => Ok(Level::Warn),
        Some("deny") => Ok(Level::Deny),
        _ => malformed_level(spelled),
    }
}
```

`table_of` matches `node.as_deref()` (`Option<&Value>`, `Option::as_deref`
through `Foreign`'s own `Deref`) rather than `node` itself, binding
`Value::Object`'s own payload directly in the positive arm —
`Some(Value::Object(table)) => Ok(table.clone())` — and passing the refused
arm's bound `other: &Value` on as `other.into()` (`Foreign<'a, T>`'s own
`From<&'a T>`, Behaviour, "Configuration," this section, above). `level_spelled`'s
match patterns are string *literals* (`"warn"`, `"deny"`) — patterns are
`syn::Pat`, never visited by F5's literal scan (which walks only `Expr` nodes
reachable from a call's own arguments), so they cost the function nothing.
`Foreign<'_, Value>` (not `&str`) is what keeps both functions rule-V-clean
once they are flow: `Foreign` is not itself one of `shape`'s configured
wrappers (the root manifest's `[workspace.metadata.lid_rs.shape] wrappers`), so `tested_name` stops unwrapping at `Option`'s
own layer and reads no further — `Foreign<'_, Value>` names nothing `DENIED`
holds either way. `empty_table`, `malformed_conformance_node` and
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

**Superseded 2026-09-24 (step 6b).** This section is Part A/B/C's own SPLIT
ruling, kept below as the historical record — S1 *was* out of scope until
step 6a widened the dump line to carry `object`/`owner`/`negated`/`templates`.
This document's own new section, below ("Amendment 2026-09-24 (step 6b): S1
— return shape contradicts the verb"), builds it. Deferred item 1's own
compacted design (below) is superseded by that section too — its `{object}`/
`{owner}` → `_` wildcard reading is exactly the design flaw the parked draft's
own lld-review caught (S1 could never fire for the `return` verb under it);
the new section binds `{object}`/`{owner}` to the claim's own data instead,
per README `:871`'s own words, "never read as a wildcard."

Check 19 (S1) — the `syn::Type` structural matcher — was `lld/conformance
--s1`'s own change, split out by PO ruling (Decision "SPLIT"). Its compacted
design was Deferred item 1, below, recorded without this document owning any
of its claims, code, or Shape rows.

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

### Amendment 2026-09-24 (step 6b): S1 — return shape contradicts the verb

Check 19 (README `:871`): "an implementer's return type matches none of the
verb's templates, with `{object}` bound to the claim's object type and never
read as a wildcard." README `:876`, "On S1's scope," is explicit and
controls over this document's own earlier, wrong reading (R-S1-1, below,
reverses the PO's own prior ruling 2 — tenet 1, the spec follows reality it
failed to predict, applies to this document's own prior draft too):
"Every implementer of a claim is checked, not just the entry point" — one
finding *per implementer*, not a single fallback verdict, and a leaf
returning `Option<_>` on a `reject` path must fire wherever it is cited, not
only where an actor happens to resolve. S1's own per-claim answer is
therefore a **set**: one finding per citing edge whose joined signature does
not match, an unmatchable line per citing edge whose signature could not
even be compared, and — before either, and only once per claim — a
claim-level "nothing to bind" line where the verb's own template needs data
the claim does not carry. The four templated verbs, from
`lid-rs-macros/lexicon.toml`: `return` (`["-> Result<{object}, _>", "->
{object}"]`), `reject` (`["-> Result<_, {owner}>"]`), `emit`/`log` (`["->
Result<(), _>", "-> ()"]`, no placeholder at all); every other verb's own
template is `"*"` — a free claim, never checked. Today's workspace carries
**zero** claims on a templated verb, in any library crate (Facts, below,
measured 2026-09-24) — not the four this document's own earlier draft
carried as unverified background.

**Every citing edge, independently of S2-op (R-S1-1, reversing PO ruling
2).** S1 does not read S2-op's own actor resolution at all, and has no
"actor matched / fallback" split: every edge citing the claim
(`cites_claim`, gathered from the crate's own edges exactly as S2-noun's own
fallback already gathers them — `s2_noun_fallback`'s own `edges.iter()
.filter(|edge| cites_claim(edge, claim))`, the identical gather, called
again rather than shared, Decision "S1 reuses `join_for`/`join_outcome`,"
below) is joined with `join_for`/`join_outcome` and checked **on its own**:
- An unjoinable edge answers only its own join line, never a finding — the
  same rule S2-noun's own edges already follow.
- A joined signature whose verdict is `TemplateVerdict::NoMatch` answers
  **one finding for that implementer**, naming the claim and that edge's own
  `item` — never a claim-wide fallback finding naming no implementer at all.
- A joined signature whose verdict is `TemplateVerdict::Unmatchable` answers
  an S1 line for that implementer, never a finding.
- A claim with zero joinable implementers — no citing edge at all, or every
  citing edge unjoinable — answers no finding: this follows from the same
  per-edge match with no separate rule of its own (an edge that never joins
  a signature never reaches `s1_verdict` at all, so it can never produce a
  finding), not a specially-coded empty-input case.

S1 is otherwise wholly independent of S2-op's own actor resolution: there is
no "S1 is silent where S2-op matched no edge" rule any more —
`S2NounSkipsWhereS2OpMatchedNoEdge` remains true of S2-noun alone, and does
not generalise to S1, which never reads `ActorJoin` at all. The per-*template*
order within one signature is unaffected and kept exactly as designed below
(`Match` outranks `Unmatchable` outranks `NoMatch`, `s1_verdict`'s own
`.max()`) — it is observable with synthetic templates independently of how
many edges a claim has, confirmed by the predictive review.

**Applicability, before any signature is read (PO ruling 3).** Three claim-
level gates, in order, each answered without looking at a single edge:

```rust,ignore
#[derive(Debug, Clone, Copy, PartialEq, Eq, Traceable)]
enum S1Gate {
    /// Negated, or the verb's own templates are `"*"`/empty: not this
    /// check's concern at all.
    Skip,
    /// The verb needs `{object}` or `{owner}` and the claim's own field is
    /// empty: there is nothing to bind, and this is reported once, not
    /// once per implementer.
    NothingToBind,
    /// Every implementer this claim's own edges reach is checked.
    Applies,
}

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
```

Each `if` has no `else`, so F1 fails on the first one regardless of which
fires — a leaf by the same `s2_op_join`/`s2_noun_lines`-shaped guard trap
already established, safe at any arm count. All three of `s1_applicability`'s
own outcomes are claimed on `s1_applicability` itself, not only `Skip`
(R-S1-4): the two `Skip` reasons are each already their own claim
(`ANegatedClaimHasNoS1Line`/`AFreeVerbHasNoS1Line`, Claims, below), and
`NothingToBind`/`Applies` each gain one too
(`ABindingGapAnswersNothingToBind`/`ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies`,
below) — every branch of a leaf that dispatches, exactly the dispatch/work
rule's own "every decision must exist as a claim," applied to a leaf whose
`if`-chain shape (not a `match`) does not exempt it. `s1_applies(templates: &[String])
-> bool` is `!(templates.is_empty() || templates == ["*"])`, Deferred item 1's
own leaf, unchanged. `s1_binding_gap(claim: &ClaimRow) -> bool` is
`claim.templates.iter().any(|template| template_needs_absent_field(template,
claim))`; `template_needs_absent_field(template: &str, claim: &ClaimRow) ->
bool` is `(template.contains("{object}") && claim.object.is_empty()) ||
(template.contains("{owner}") && claim.owner.is_empty())` — a bare `||`/`&&`
expression, no admitted F1 tail, leaf regardless (the same shape
`subject_satisfied_by`/`owner_satisfies` already are). `s1_nothing_to_bind_text
(claim: &ClaimRow) -> String` fixes the one claim-level line's own wording:
`format!("{}: S1: its verb's template has nothing to bind", claim.name)` —
`format!` forces a leaf, own claim.

**Binding: the last segment, marks stripped (PO ruling 4).** `{object}` and
`{owner}` never bind the field's own raw text — a `variant@` mark can survive
in `owner` (this document's own brief, "INPUTS AFTER STEP 6a"), and a path's
own qualifying segments are not the noun a template means:

```rust,ignore
fn unmarked(field: &str) -> &str {
    match field.split_once('@') {
        Some((_, rest)) => rest,
        None => field,
    }
}

fn bound_field(field: &str) -> &str {
    last_segment(unmarked(field))
}
```

`unmarked`'s two arms are each a bare bound `&str` — not a call — so F2 fails
on the first arm (the same trap `Join::Zero`'s bare arm, `without_method_owner`
`'`s fallback arm, and `subject_noun`'s bound-`owner` arm already are), leaf
regardless of its two-arm arity. **`unmarked` gains its own second claim,
the marked arm (round-3 PO correction):** `AMarkedFieldAnswersTheTextAfterTheMark`,
direct on `unmarked` itself, fixtured `unmarked("variant@crate::a::B")` →
`"crate::a::B"` — `unmarked` is new code this amendment introduces, not
pre-existing landed behaviour, so its own "actually strips when marked"
direction needs its own claim and fixture the same as every other new
function's both directions do (R-S1-14/R-S1-5a's own convention), beside the
existing no-mark claim (S5, `AFieldWithNoMarkIsUnchangedBeforeTakingItsLastSegment`).
`bound_field`'s tail, `last_segment
(unmarked(field))`, is a single call whose own argument is a nested call —
`resolved_actor`'s own exact shape, and its own exact rule: leaf via F3, a
reference — here a plain value, same inadmissibility — to a call is not an
admitted argument. `last_segment` is reused unchanged (Behaviour, "The join,"
above); it is never called on a raw, marked field anywhere in this document
except through `unmarked` first. **`AMarkIsStrippedBeforeTakingTheLastSegment`'s
own validator carries two fixtures (round-3 PO correction: both, not one —
the second predictive review's own A-11 ruling named only the first and
reasoned backwards about the second):**

1. `bound_field("variant@crate::a::B")` → `"B"`, the mark before a genuinely
   multi-segment path, the same shape `` [`Backend`](variant@crate::AuthError::Backend) ``
   already establishes as this codebase's own real mark syntax
   (`lid-rs-macros/src/claim/lld.md:116`) — `unmarked` first strips to
   `"crate::a::B"`, and only then does `last_segment` take the part after
   its own final `::`, `"B"`. **Catches a body that skips `last_segment`**
   (stops at `unmarked` alone, answering `"crate::a::B"` instead).
2. `bound_field("variant@B")` → `"B"`, the mark before a bare identifier
   with no further `::`. **Catches a body that skips `unmarked`** (calls
   `last_segment` on the raw marked field directly): `last_segment
   ("variant@B")` is `"variant@B"` unchanged — `rsplit_once("::")` finds no
   `"::"` at all in that string, so the whole thing is returned, not `"B"`.

Verified by direct computation, not assumed (A-11's own first draft asserted
the opposite of both facts — that fixture 1 alone caught "skip `unmarked`"
and that no fixture caught it at all — the general lesson `measure-with-an-
instrument-that-sees-the-question` (workspace memory) already names). Neither
fixture alone catches both wrong bodies: fixture 1's own mark sits entirely
before the first `::`, so stripping it or not changes nothing `last_segment`
can see; fixture 2 has no `::` at all, so skipping `last_segment` changes
nothing `unmarked` already computed. Together, the two wrong bodies are each
caught by one fixture the other does not need.

**Bound templates: substitute, then structurally compare (PO ruling 5).**
**Amended 2026-09-25 (arrow-whitespace): the strip below is the arrow alone,
not the arrow and one literal space — Amendment 2026-09-25 (arrow-whitespace,
further down) states why and cites the claim.**

```rust,ignore
fn bound_template(template: &str, claim: &ClaimRow) -> String {
    template.replace("{object}", bound_field(&claim.object)).replace("{owner}", bound_field(&claim.owner))
}

fn template_matches(template: &str, claim: &ClaimRow, returns: Option<&str>) -> TemplateVerdict {
    let bound = bound_template(template, claim);
    let normalized = bound.strip_prefix("->").unwrap_or(&bound);
    let actual = returns.unwrap_or("()");
    let parsed_template = syn::parse_str::<syn::Type>(normalized).ok();
    let parsed_actual = syn::parse_str::<syn::Type>(actual).ok();
    parsed_verdict(parsed_template.as_ref().map(Foreign), parsed_actual.as_ref().map(Foreign))
}
```

By the time `template_matches` runs, `s1_applicability` has already answered
`Applies` — every placeholder this template could carry has a non-empty field
to bind, so `bound_field` is never asked to bind emptiness here (own claim,
below, is stated on `s1_binding_gap` directly, not re-derived here).
`bound_template`'s own two chained `.replace` calls, and `template_matches`'s
own inline `returns.unwrap_or("()")` — a written return of `None` reads as
`()`, own claim — each force a leaf by the same nested-call-argument shape
`bound_field` already established; neither is flow, so their `&str`/`&ClaimRow`
parameters cost nothing. `syn::parse_str::<syn::Type>(..).ok()`, called twice,
converts a parse failure to `None` rather than propagating `syn::Error` — this
document reads no error detail, only whether parsing succeeded, so `Result`
would carry a variant nothing here inspects. **`bound_template` gets its own
two claims (R-S1-3):** `{object}` becomes the bound object's own last
segment, and `{owner}` becomes the bound owner's, each independently — a
fixture with `object` and `owner` set to two *different* names, neither `_`,
is the validator both claims share the shape of: it fails wherever a
template's own `.replace("{object}", ...)` is dropped, wherever `"{owner}"`
is substituted with `_` instead of the bound owner, and wherever the two
substitutions are swapped — three distinct wrong implementations one
fixture already tells apart, none of them passing it by accident.

**`Self` in a written return type reads as the signature's own owner
(R-S1-9).** README's own worked example (an inherent `impl Session { fn
open(..) -> Self }`, a `return` claim reading `object = "Session"`) is only
honoured if `-> Self` is read as `-> Session` before matching — `Self` is
never itself a noun a template's own `{object}`/`{owner}` could name, and
`syn::Type`'s own path comparison in `path_matches` (below) would otherwise
compare the literal identifier `Self` against the bound object's own name and
always fail. **A trait's own default-bodied method reads `Self` as the
trait's own name, not an implementing type's, and this is accepted as
harmless (A-4, second predictive review):** `Signature.owner` for such a
method is the trait's own name (`lid-rs-shape/src/lib.rs:701`), not any
type that later implements the trait, since `owner_matched_returns` never
distinguishes the two — both are just a `String`. A `-> Self` on a trait's
own default body therefore substitutes the trait's own name, which the
downstream comparison then most often answers `NoMatch` for against a
claim naming a concrete implementing type — the safe failure direction (a
missed match, never a false one), and README's own worked example, an
inherent `impl`, is unaffected either way (Decision, "A trait's own
default-bodied method...," below):

```rust,ignore
fn owner_matched_returns(signature: &Signature) -> Option<String> {
    match (&signature.returns, &signature.owner) {
        (Some(returns), Some(owner)) => Some(self_substituted(returns, &normalized_owner(owner))),
        (returns, _) => returns.clone(),
    }
}

fn self_substituted(returns: &str, owner: &str) -> String {
    let is_boundary = |c: char| !(c.is_alphanumeric() || c == '_');
    returns
        .split_inclusive(is_boundary)
        .map(|piece| {
            let word = piece.trim_end_matches(is_boundary);
            let rest = &piece[word.len()..];
            if word == "Self" { format!("{owner}{rest}") } else { piece.to_string() }
        })
        .collect()
}
```

Two own claims on `owner_matched_returns`: a signature carrying an owner
substitutes it for `Self` (using `normalized_owner`, the same whitespace-
and-generics-stripped, last-segment form S2-noun's own `owner_satisfies`
already reads, so `-> Self` on `impl module::Session<'_>` reads `Session`,
not the full path); a signature carrying no owner (a free function) answers
its own written return unchanged — `Self` cannot appear there at all by
Rust's own grammar, so there is nothing to substitute, not a gap this design
declines to close. One own claim on `self_substituted` itself: only the
*whole identifier* `Self` is replaced, not a substring of a longer one — a
written return of `SelfDestruct` (or a generic parameter named `TSelf`)
stays untouched, `split_inclusive` on non-identifier boundaries the same
whole-token discipline `contains_noun`'s own word-splitting already uses,
never a bare `.replace("Self", ..)` across the whole string. `s1_verdict`
(below) calls `template_matches(template, claim,
owner_matched_returns(signature).as_deref())` in place of
`signature.returns.as_deref()` directly — the one call site this
substitution changes.

```rust,ignore
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Traceable)]
enum TemplateVerdict {
    NoMatch,
    Unmatchable,
    Match,
}

fn parsed_verdict(
    parsed_template: Option<Foreign<'_, syn::Type>>,
    parsed_actual: Option<Foreign<'_, syn::Type>>,
) -> TemplateVerdict {
    match (parsed_template, parsed_actual) {
        (Some(t), Some(a)) if type_matches(t, a) => matching_verdict(),
        (Some(_), Some(_)) => nomatch_verdict(),
        _ => unmatchable_verdict(),
    }
}
```

`parsed_verdict` is the genuine three-way decision (matched, no match,
unreadable), written as a **named flow dispatcher**, Deferred item 1's own
design, unchanged: every arm one zero-argument call
(`matching_verdict()`/`nomatch_verdict()`/`unmatchable_verdict()`, each a
bare unit-variant tail — a leaf on its own, called from an admitted arm
regardless). **The guard costs nothing, and is not classifier-steering
(finding 7).** `syn::Arm::guard` is never inspected by F2 ("every arm is a
single call") — the guard is not what makes this admitted; the *arm's own
body*, `matching_verdict()`, is what F2 reads, guard or none. The guard is
here because it is the plain, idiomatic way to write "these two arms differ
only by a runtime predicate over already-bound values" — the alternative, an
`if`/`else` *inside* the arm's own body, would fail F2 outright (a block is
not a single call), forcing three explicit match arms in its place for no
reason but to dodge a guard; nothing about *this* shape was picked because a
guard happens to be invisible to the checker, the same standard "No
classifier-steering" already holds `join_outcome`/`type_matches` to. `syn`'s
own types are as foreign to this crate as `serde_json`'s (Behaviour,
"Configuration," above): `Foreign<'a, T: ?Sized>(&'a T)` carries every one a
cited fn here takes, `syn::Type` included. `Option<Foreign<'_, syn::Type>>`
unwraps once, to `Foreign<'_, syn::Type>` — `Foreign` is not itself one of
`shape`'s configured wrappers, so unwrapping stops there, and the name is
absent from `DENIED` either way; the bare `TemplateVerdict` return is
unchecked (never `Result`). `TemplateVerdict`
derives `Traceable` (R-S1-8): `s1_lines_for_signature`'s own `verdict:
TemplateVerdict` parameter position (below) is a claim's subject wherever
one is stated on a specific arm, the same reason `ActorJoin`/`Join` already
derive it — a claim linking `TemplateVerdict::NoMatch` as its own subject
needs the type to be a workspace noun, not merely `PartialEq`.

**`parsed_verdict`'s own three claims are fixtured to call it directly
(round-3 PO correction): `parsed_verdict` is new code this amendment
introduces, not pre-existing behaviour, so its own dispatch cannot be left
to whatever `template_matches`'s own single fixture happens to reach.**
`AParseFailureOnEitherSideIsUnmatchable`'s own validator calls
`parsed_verdict` twice, direct: once with an unparseable template
(`syn::parse_str::<syn::Type>("not(valid").ok()`, `None`) paired with a
parseable actual, and once with a parseable template paired with an
unparseable actual — both giving `TemplateVerdict::Unmatchable`, covering
"either side," not only one. `AParsedPairIsMatchedStructurally`'s own
validator calls `parsed_verdict` direct with a parsed template and actual
that `type_matches` accepts (e.g. both `String`), answering
`TemplateVerdict::Match`. `AParsedPairThatDoesNotStructurallyMatchIsNoMatch`'s
own validator calls `parsed_verdict` direct with a parsed template and
actual that `type_matches` refuses (e.g. `String` against `usize`),
answering `TemplateVerdict::NoMatch`. The three fixtures together reach
every one of `parsed_verdict`'s own three arms directly, so a swapped arm
(e.g. `Match`/`NoMatch` transposed) or a guard dropped entirely is caught at
`parsed_verdict` itself, not merely wherever `template_matches`'s own
fixture happened to land.

**The structural matcher (PO ruling 5, "matching"; finding 2, in full).**

A `syn::Type` payload cannot itself be handed on as `Foreign<'_, syn::Path…>`
— a pattern binds a raw reference, not a wrapper — but `Foreign<'a, T:
?Sized>` implements `From<&'a T>` (Behaviour, "Configuration," above; `lib.rs`
Shape, this workspace's own), and a trait method call on a bound path is
exactly the accessor-chain form `is_admitted_argument` already accepts (a
zero-argument `MethodCall`, recursive on its own receiver): `templated.into()`
is admitted the same way `template.elems.iter()` already is, while
`Foreign(templated)` — a tuple-struct constructor call, not a method call —
is not. Each arm of
`type_matches` therefore binds the inner node in its own pattern, exactly as
`syn::Type`'s own variants let it, and passes `.into()`:

```rust,ignore
fn type_matches(template: Foreign<'_, syn::Type>, actual: Foreign<'_, syn::Type>) -> bool {
    match (&*template, &*actual) {
        (syn::Type::Infer(_), _) => always_matches(),
        (syn::Type::Path(templated), syn::Type::Path(written)) => path_matches(templated.into(), written.into()),
        (syn::Type::Tuple(templated), syn::Type::Tuple(written)) => tuple_matches(templated.into(), written.into()),
        (syn::Type::Reference(templated), syn::Type::Reference(written)) => reference_matches(templated.into(), written.into()),
        _ => token_equal(template, actual),
    }
}
```

Five arms — `_` matching anything (own claim), a path, a tuple, a reference,
and the fallback — each a single call: **flow**, rule-A-exempt regardless of
its own five-arm arity (verified, Shape, below). The scrutinee reads through
`Deref` (`&*template`), a transient borrow that costs nothing here because no
arm returns a reference into it (unlike `angle_bracketed_types`, below, whose
own borrow must outlive the call — Behaviour, "The `PathArguments`
dispatch," below). `always_matches() -> bool { true }` is the domain-typed-
wrapper fix (`many_join`'s own trap) applied to a function that would
otherwise need no parameter at all — it takes none, so nothing is at risk;
it exists so the `Infer` arm's own body is a call, not a bare `true` literal,
which `is_call` does not admit as an arm (Decision, "No classifier-steering,"
extended). `path_matches`, `tuple_matches`, `reference_matches`, `token_equal`
are each described next.

```rust,ignore
fn last_path_segment(path: &syn::Path) -> &syn::PathSegment {
    path.segments.last().unwrap()
}

fn path_matches(templated: Foreign<'_, syn::TypePath>, written: Foreign<'_, syn::TypePath>) -> bool {
    let template_segment = last_path_segment(&templated.path);
    let written_segment = last_path_segment(&written.path);
    template_segment.ident == written_segment.ident
        && arguments_match(Foreign(&template_segment.arguments), Foreign(&written_segment.arguments))
}
```

`path_matches`'s own `&&` is no F1 tail, leaf regardless (`subject_satisfied_by`
's own shape); a syntactic path comparison, never a resolved one — constraint
2's own carve-out, "classifying a body's shape, reading a signature's type
tokens... is not resolution," applies to comparing two written paths' last
segments exactly as it already does to `subject_noun`/`normalized_owner`. A
type alias (`io::Result<T>`, one argument) is therefore never confused with
`Result<T, E>` (two) — README's own named false positive, "loud, not silent,"
undiminished by this design; `[workspace.metadata.lid_rs.conformance]
aliases` remains the documented escape (Decision, "`aliases` is deferred,"
above; S1 does not read it either — Deferred, below).

**The `PathArguments` dispatch and the generic-argument extraction (finding
2's own two named gaps, given their own item and claim each):**

`angle_bracketed_types` and `generic_arguments` both return a borrow into
their own parameter (`Vec<&syn::Type>`), so the field the returned references
come from must be read at the wrapper's own lifetime, not `Deref`'s: calling
`Deref::deref(&self)` ties its output to the borrow of `&self`, not to the
`'a` `Foreign` itself carries — measured through `Deref` as E0515, clean
through the field (`lid-rs-shape/src/lld.md`, Decisions, on its own
`Foreign`). `angle_bracketed_types`
reads `angle.0`, the wrapper's own field, in place of the bare `angle` a
caller elsewhere would `Deref` through. `generic_arguments` matches on
`arguments.0` directly, the same field, at the same `'a`; match ergonomics
bind `AngleBracketed`'s own inner node in the pattern at that lifetime, so
`angle.into()` (`Foreign<'a, T>`'s own `From<&'a T>`, Behaviour, "Configuration,"
above) carries `'a` on to `angle_bracketed_types` rather than the transient
borrow a `Deref` read would have given it — the identical bound-path-then-
`.into()` form `type_matches` uses, above.

```rust,ignore
fn angle_bracketed_types(angle: Foreign<'_, syn::AngleBracketedGenericArguments>) -> Vec<&syn::Type> {
    angle.0.args.iter().filter_map(|argument| {
        if let syn::GenericArgument::Type(inner) = argument { Some(inner) } else { None }
    }).collect()
}

fn generic_arguments(arguments: Foreign<'_, syn::PathArguments>) -> Vec<&syn::Type> {
    match arguments.0 {
        syn::PathArguments::None => Vec::new(),
        syn::PathArguments::AngleBracketed(angle) => angle_bracketed_types(angle.into()),
        syn::PathArguments::Parenthesized(_) => Vec::new(),
    }
}

fn arguments_match(template: Foreign<'_, syn::PathArguments>, written: Foreign<'_, syn::PathArguments>) -> bool {
    let template_types = generic_arguments(template);
    let written_types = generic_arguments(written);
    template_types.len() == written_types.len()
        && template_types.iter().zip(written_types.iter()).all(|(t, w)| type_matches(Foreign(*t), Foreign(*w)))
}
```

`generic_arguments` is the three-way dispatch over `PathArguments` finding 2
named as missing an item: `None` and `Parenthesized` (the `Fn(..) -> ..`
bound syntax, never valid in a return-type position outside a `dyn`/`impl`
context this crate's own paths do not reach through a bare `Type::Path`) both
answer no type arguments; `AngleBracketed` delegates, through `.into()`, the
same admission `type_matches`'s own arms use. `Vec::new()`, called
with no arguments at all, is admitted regardless (nothing to check); all
three arms single calls, **flow**, rule-A-exempt at three arms (verified,
Shape, below). `angle_bracketed_types` is the generic-argument extraction:
its own `.filter_map`'s closure keeps only `GenericArgument::Type`, dropping
every lifetime and const argument, invisible to F3 the same way
`parse_dump_lines`'s own two filters already are (not the chain's final
call); **flow** (verified) — `.collect()`'s own zero explicit arguments cost
nothing. `arguments_match` is the count rule finding 2 named as unclaimed:
equal counts first (`io::Result<()>`, one argument, against `Result<(), _>`,
two, fails here, before any pairwise comparison is even attempted — README's
own named case, `:865`), then pairwise `type_matches` — a bare `&&`, no F1
tail, leaf regardless; each `Vec<&syn::Type>` element is read twice through
before `Foreign` wraps it (`.iter()` over a `Vec<&syn::Type>` yields
`&&syn::Type`, one more indirection than `Foreign` takes), the same single
extra deref `tuple_matches`'s own closure does not need, its own `Vec` never
being one of references-to-references.

```rust,ignore
fn tuple_matches(template: Foreign<'_, syn::TypeTuple>, written: Foreign<'_, syn::TypeTuple>) -> bool {
    template.elems.len() == written.elems.len()
        && template.elems.iter().zip(written.elems.iter()).all(|(t, w)| type_matches(Foreign(t), Foreign(w)))
}
```

The same equal-count-then-pairwise shape as `arguments_match`, over a tuple's
own elements rather than a path's own generic arguments — `()`, the unit
type, is a tuple with zero elements, so two unit types agree trivially (both
counts zero, the `.all()` over an empty pair vacuously `true`) — own claim,
stated to include `()` by name since it is this crate's own most common
tuple shape (`Result<(), _>`, `-> ()`).

**The reference fix (finding 7's own "`&mut` is ignored silently"):**

```rust,ignore
fn reference_matches(template: Foreign<'_, syn::TypeReference>, written: Foreign<'_, syn::TypeReference>) -> bool {
    template.mutability.is_some() == written.mutability.is_some()
        && type_matches(Foreign(&*template.elem), Foreign(&*written.elem))
}
```

Mutability is compared *before* peeling to the inner type, not after and not
at all — the parked draft's own gap: a template `&T` would have silently
matched a written `&mut T`, or the reverse, since peeling straight to
`type_matches(&template.elem, &written.elem)` never asked. `elem`'s own field
type is `Box<syn::Type>`, so peeling wraps `&*template.elem` (the `Box`'s own
inner reference), not `&template.elem`, which would wrap the box itself. Two
own claims,
one per half of the `&&`: mismatched mutability never matches, whatever the
inner types; matching mutability defers to `type_matches` on the inner types,
peeled.

```rust,ignore
fn token_equal(template: Foreign<'_, syn::Type>, actual: Foreign<'_, syn::Type>) -> bool {
    *template == *actual
}
```

The residual fallback, for every `syn::Type` variant `type_matches` does not
name (`Array`, `Slice`, `Ptr`, `BareFn`, `TraitObject`, `ImplTrait`, `Never`,
`Paren`, `Group`, `Verbatim`, and a template/actual pair of *different*
variants — a template written as a path can never equal an actual tuple
under `syn::Type`'s own derived `PartialEq`, so this arm also silently
covers the honest "different shapes never match" case without a sixth
explicit arm). `token_equal`'s own `&&`-free body is a single `==`
comparison over the two `Deref`-read `syn::Type`s (`*template == *actual`,
`PartialEq::eq` taking each by its own re-borrow), no admitted F1 tail, leaf;
`syn`'s own derived `PartialEq` —
not a `quote`-rendered token string — is the comparison route (R-S1-10;
Decision below, "`syn`'s `extra-traits` feature is enabled"), now that
extra-traits is taken for its Debug/PartialEq benefit workspace-wide
(below) — there is no remaining reason to hand-roll a rendering-based
comparison once the derive already gives the same fact for free. `quote`
is not added to `cargo-lid-rs/Cargo.toml` at all: nothing in this document
renders tokens any more.

**Reducing several templates to one verdict for one signature (PO ruling 5;
finding 4's own "`.max()` precedence," now claimed).** R-S1-1 removes the
second, *implementer*-folding level this document's own prior draft had here
(`s1_verdict_of_outcome`/`s1_fallback_verdict`) — every implementer now gets
its own verdict and its own line (above), so nothing folds several
implementers' verdicts into one any more:

```rust,ignore
fn s1_verdict(claim: &ClaimRow, signature: &Signature) -> TemplateVerdict {
    claim.templates.iter().map(|template| template_matches(template, claim, owner_matched_returns(signature).as_deref())).max().unwrap_or(TemplateVerdict::NoMatch)
}
```

`TemplateVerdict`'s own declared order, `NoMatch < Unmatchable < Match`, read
through `.max()`: own claim, stated once here — any template that matches
wins outright (a verb like `return` names two templates; satisfying either
is enough), else any template that could not be compared outranks a template
that was read and legitimately did not, else no match. This is the one place
in this design several *things* still reduce to one verdict: several
templates of the *same* signature, never several signatures of the same
claim. **Flow** (a single `.max().unwrap_or(...)` tail call,
`TemplateVerdict::NoMatch` a bare bound path, admitted); its own
`&Signature`/`&ClaimRow` parameters are domain, costing nothing once flow.
`owner_matched_returns(signature)` (R-S1-9, above) replaces
`signature.returns.as_deref()` as the actual-return text every template is
compared against — the one call site that substitution changes.

**Turning a verdict into lines (own claims throughout, mirroring `join_outcome`
's own three-way treatment and `s2_noun_finding_line`'s two-way one):**

```rust,ignore
fn s1_finding_text(claim: &ClaimRow, edge: &ImplEdge) -> String {
    format!("{}: S1: {}'s return type matches none of the verb's templates", claim.name, edge.item)
}

fn s1_unmatchable_text(claim: &ClaimRow, edge: &ImplEdge) -> String {
    format!("{}: S1: {}'s return type could not be compared to the verb's templates", claim.name, edge.item)
}

fn empty_s1_lines() -> (Vec<String>, Vec<String>, Vec<String>) {
    (Vec::new(), Vec::new(), Vec::new())
}

fn s1_finding_lines(claim: &ClaimRow, edge: &ImplEdge) -> (Vec<String>, Vec<String>, Vec<String>) {
    (vec![s1_finding_text(claim, edge)], Vec::new(), Vec::new())
}

fn s1_unmatchable_lines(claim: &ClaimRow, edge: &ImplEdge) -> (Vec<String>, Vec<String>, Vec<String>) {
    (Vec::new(), Vec::new(), vec![s1_unmatchable_text(claim, edge)])
}

fn s1_lines_for_verdict(verdict: TemplateVerdict, claim: &ClaimRow, edge: &ImplEdge) -> (Vec<String>, Vec<String>, Vec<String>) {
    match verdict {
        TemplateVerdict::Match => empty_s1_lines(),
        TemplateVerdict::NoMatch => s1_finding_lines(claim, edge),
        TemplateVerdict::Unmatchable => s1_unmatchable_lines(claim, edge),
    }
}

fn s1_lines_for_signature(claim: &ClaimRow, edge: &ImplEdge, signature: &Signature) -> (Vec<String>, Vec<String>, Vec<String>) {
    s1_lines_for_verdict(s1_verdict(claim, signature), claim, edge)
}
```

The triple `(findings, unjoinable, unmatchable)` is this document's own
per-claim S1 shape — `unjoinable` carried alongside so the per-edge walk
(next) can return one tuple type throughout. Every tuple-tail helper above is
a leaf via F1 (a tuple is not an admitted form, the same shape
`s2_noun_via_actor`'s own `(Option<String>, Vec<String>)` already is);
`s1_lines_for_verdict` is a three-arm dispatch, every arm a single call on a
*bound parameter* — **flow**, rule-A-exempt at three arms, and the one
function where `TemplateVerdict` is a parameter rather than a return type,
its own `verdict: TemplateVerdict` position the claim-subject slot R-S1-8's
`Traceable` derive is for (above). `s1_lines_for_signature` composes
`s1_verdict`/`s1_lines_for_verdict`, a single call passed straight to
another — leaf via F3 (the same nested-call-argument shape `bound_field`
already is), carrying no claim of its own (one claim, one deciding leaf: the
verdict-to-lines mapping is `s1_lines_for_verdict`'s own fact, not a second
one restated by the function that merely computes the verdict first).

**Every citing edge, checked on its own (R-S1-1, replacing the actor/fallback
split this document's own prior draft wrongly proposed):**

```rust,ignore
fn unjoinable_s1_lines(line: String) -> (Vec<String>, Vec<String>, Vec<String>) {
    (Vec::new(), vec![line], Vec::new())
}

fn s1_lines_for_edge(claim: &ClaimRow, edge: &ImplEdge, signatures: &[Signature], root: &Path) -> (Vec<String>, Vec<String>, Vec<String>) {
    match join_outcome(join_for(edge, signatures, root), claim, edge) {
        JoinOutcome::Unjoinable(line) => unjoinable_s1_lines(line),
        JoinOutcome::Signature(signature) => s1_lines_for_signature(claim, edge, signature),
    }
}
```

An unjoinable edge answers only that edge's own join line, never a finding
— own claim, the identical reading `AnUnjoinableActorEdgeReportsOnlyTheUnjoinableLine`
already states for S2-noun, restated here because it is a different
function's own observation (R11), now about *any* citing edge, not only the
one S2-op happened to resolve. `s1_lines_for_edge` is a leaf: its own match
*subject*, `join_outcome(join_for(edge, signatures, root), claim, edge)`,
nests a call (`join_for(..)`) inside a call's own argument — verified, not
argued (Decision, "Shape rows verified against the real classifier," below):
the real classifier answers `first_failed: Some(3)` here, one rule later
than `s2_noun_via_actor`'s own `Some(2)` — that function's *second arm* is
already a block (failing F2 first); this one's two arms are each a single
admitted call, so F2 passes and F3 is reached next, failing on the nested-
call scrutinee — a fact this document would not have gotten right by hand
(Decision, extended). This is the exact body the prior draft's own
`s1_via_actor` already had; R-S1-1 renames it and calls it once per citing
edge instead of once for the actor's own edge alone — no new shape risk, the
same function under a name that no longer says "actor."

**Folding every citing edge's own lines into the claim's one answer
(R-S1-1):**

```rust,ignore
fn merge_s1_lines(mut into: (Vec<String>, Vec<String>, Vec<String>), one: (Vec<String>, Vec<String>, Vec<String>)) -> (Vec<String>, Vec<String>, Vec<String>) {
    into.0.extend(one.0);
    into.1.extend(one.1);
    into.2.extend(one.2);
    into
}

fn s1_applies_lines(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], root: &Path) -> (Vec<String>, Vec<String>, Vec<String>) {
    edges
        .iter()
        .filter(|edge| cites_claim(edge, claim))
        .map(|edge| s1_lines_for_edge(claim, edge, signatures, root))
        .fold(empty_s1_lines(), merge_s1_lines)
}

fn s1_lines_for(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], root: &Path) -> (Vec<String>, Vec<String>, Vec<String>) {
    match s1_applicability(claim) {
        S1Gate::Skip => empty_s1_lines(),
        S1Gate::NothingToBind => nothing_to_bind_lines(claim),
        S1Gate::Applies => s1_applies_lines(claim, edges, signatures, root),
    }
}
```

(`nothing_to_bind_lines(claim: &ClaimRow) -> (Vec<String>, Vec<String>,
Vec<String>)` is `(Vec::new(), Vec::new(), vec![s1_nothing_to_bind_text
(claim)])`, a tuple-tail leaf, defined beside `s1_applicability` above.)
`s1_lines_for` no longer takes an `Option<ActorJoin>` at all — S1 reads
nothing S2-op computed (R-S1-1) — so its own signature drops that parameter
outright rather than accepting and ignoring it; `claim_lines` (below) is
updated the same way. `s1_applies_lines` gathers every one of the claim's
own citing edges exactly as `s2_noun_fallback`'s own `edges.iter().filter
(|edge| cites_claim(edge, claim))` already does — called again on the same
edges rather than sharing one gathered `Vec` (Decision, "S1 reuses
`join_for`/`join_outcome`," below, extended to this gather too, for the
identical reason: a pure filter reproduces the identical output, not a
second implementation), maps each to `s1_lines_for_edge`'s own three-tuple,
and folds them into one with `merge_s1_lines` — a plain concatenation, not a
dedupe (a claim's own two distinct citing edges that both fail keep two
distinct findings; only the cross-check unjoinable line against S2-noun's
own, below, is ever deduped). **Zero joinable implementers give no
finding** by construction: a claim citing no edge folds an empty iterator
into `empty_s1_lines()` unchanged, and a claim whose every citing edge is
unjoinable only ever reaches `unjoinable_s1_lines`, never
`s1_lines_for_signature` — there is no third, separately-coded "nothing
joined" rule for `merge_s1_lines`/`s1_applies_lines` to get wrong. Neither
function carries a claim of its own: `merge_s1_lines` states no fact beyond
what `Vec::extend` already means, and `s1_applies_lines`'s only fact —
"every citing edge is checked, not only one" — is README `:876`'s own
sentence, already the claim on `cites_claim`/`s1_lines_for_edge`'s own
citation, not a third restatement of it (one claim, one deciding leaf).
`s1_lines_for` is a three-arm dispatch over `S1Gate`, every arm one call,
**flow**, rule-A-exempt.

**Combining S1's own unjoinable lines with S2-noun's (PO ruling 2's own
closing sentence; finding 1, resolved; wording corrected, R-S1-2).** S1's
per-edge walk calls `join_for`/`join_outcome` again over edges S2-noun's own
`s2_noun_via_actor`/`s2_noun_fallback` already joined (Decision, "S1 reuses
`join_for`/`join_outcome`, not a shared value," below) — both checks are pure
functions of the same claim and the same edges, so where a join genuinely
fails, S1 and S2-noun reach the *identical* `JoinOutcome::Unjoinable(text)`,
and `unjoinable_zero`/`unjoinable_many`'s own text carries no per-check label
(Behaviour, "The join," above) — byte-identical lines from both checks for
the same claim and edge. The parked draft's own keep-first dedupe inside
`outcome_of` was exactly this problem, solved as an unclaimed, unmeasured
decision (finding 1) that also collapsed a same-pass duplicate a claim never
licensed removing. Here it is a named leaf with its own claim instead — **new code, first
written by this document (A-3, second predictive review corrects the prior
text's "already landed" framing): nothing like `combine_unjoinable` exists on
main today** (`conform`'s landed `s2_of`/`outcome_of`, above, simply
`.chain()`s the two halves at line 663 with no dedupe step at all — S1 itself
does not exist pre-this-document, so there was never anything for S2 alone to
dedupe against). "Parked finding 1" names a defect the PARKED, never-merged
draft's *own* review found in *its own*, different, inline keep-first dedupe
inside its own `outcome_of` — a different function, on a branch that was
itself abandoned, not a version of `combine_unjoinable` that reached main.
This document's `combine_unjoinable` is this defect's first-ever fix, settled
here, not a rework of prior landed behaviour:

```rust,ignore
fn combine_unjoinable(s1: &[String], s2_noun: &[String]) -> Vec<String> {
    let extra: Vec<String> = s1.iter().filter(|line| !s2_noun.contains(line)).cloned().collect();
    let mut combined = s2_noun.to_vec();
    combined.extend(extra);
    combined
}
```

Own claim, stating exactly what this body does and no more (R-S1-2): the
answer is `s2_noun`'s own lines, in `s2_noun`'s own order, followed by each
of `s1`'s own lines that `s2_noun` does not already contain, in `s1`'s own
order — a duplicate *within* either input list is kept as many times as it
appears (this body never dedupes one list against itself, only `s1` against
`s2_noun`), and no line `s2_noun` already carries is ever repeated from
`s1`. The fixture: a claim whose actor resolves to one specific citing edge
(so S2-noun's own via-actor path reads that edge alone) while the claim also
has *other* citing edges beyond it — under R-S1-1's own per-edge design, S1
checks all of them, so it can answer more lines than S2-noun ever does for
the same claim. Two shapes of that fixture exercise `combine_unjoinable`
directly, and a third exercises it through `claim_lines` (below), the
composition the order is "now observable through" (R-S1-2): the actor's own
edge unjoinable makes S2-noun and S1 report the identical line for it
(deduped to one), while S1's *other* citing edges each contribute their own,
genuinely new, line after it.
`combine_unjoinable` takes slices (`&[String]`, the same shape `run`'s own
`args` already is, invisible to `DENIED`), never owned `Vec<String>` — a
`Vec<String>` parameter would unwrap to `String`, denied, the one real risk
this design avoids by taking a reference instead of ownership; **verified,
not argued** (Shape, below): the real classifier answers leaf,
`first_failed: Some(1)` (a bare `combined` tail, not a call), so the point is
moot in practice, but the parameter shape is chosen so it stays moot under a
future edit too.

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

### Facts (S1) — measured 2026-09-24, `lld/conformance--s1-roles` on `643e92d`

**Measured, not estimated (PO instruction, 2026-09-24).** Step 6a
(`lld/graph--claim-object`) has landed on `main` at `643e92d`: the `CLAIM`
line now carries `object`, `owner` and `negated` after `subject`, so S1's own
applicability and matching can both be run for real rather than described as
a method only. Unlike S2-noun's own Facts (above), which stops at a Python
script because computing S2-noun's real join honestly needs `syn` and this
document declined to reimplement it twice, the PO's own instruction here is
the opposite: build the scratch crate and run the real join and the real
`syn` matcher, function by function, exactly as this document's own sketches
write them (Behaviour, above) — the risk constraint 2 actually forbids is a
*second, divergent* implementation of name resolution, not a faithful
transcription of a design already reviewed here, run once as a rehearsal.

**Method, as run.** Two steps, both from this worktree:

1. **The dump.** For each library crate (`lid-rs`, `cargo-lid-rs`,
   `lid-rs-shape`, `lid-rs-pipeline`): `LID_DUMP=1 cargo test -q -p <pkg>
   --lib -- --exact intent_graph::registry_dump_for_tooling --nocapture
   2>/dev/null | grep '^LID-DUMP'`, captured to a file per crate. Confirmed
   on the real output, not assumed: a package's own dump carries every claim
   and edge reachable from *its own test binary's* full dependency closure,
   not only its own crate — `lid-rs-pipeline`'s own dump alone names 914
   `CLAIM` lines under four different crate prefixes (`cargo_lid_rs`,
   `lid_rs`, `lid_rs_pipeline`, `lid_rs_shape`), because it depends on all
   three. `owned_by_crate` (already landed) is therefore load-bearing, not
   optional, exactly as `outcome_of`'s own real body already scopes both
   `claims` and `edges` by it (`conformance/mod.rs:673,676`) — this
   measurement scopes both the same two ways, not claims alone.
2. **The mirror.** A scratch binary crate, `scratchpad/s1facts/mirror`,
   depending on `lid-rs-shape` by path and on `syn`/`quote` (workspace
   versions), transcribing every S1 function this document sketches
   (`s1_applicability`, `s1_applies`, `s1_binding_gap`,
   `template_needs_absent_field`, `unmarked`/`bound_field`/`bound_template`,
   `normalized_owner`/`self_substituted`/`owner_matched_returns` (R-S1-9),
   `template_matches`, `parsed_verdict`, `type_matches`, `path_matches`,
   `generic_arguments`/`angle_bracketed_types`/`arguments_match`,
   `tuple_matches`, `reference_matches`, `token_equal`, `s1_verdict`,
   `s1_lines_for_verdict`/`s1_lines_for_signature`/`s1_lines_for_edge`/
   `merge_s1_lines`/`s1_applies_lines`/`s1_lines_for` (R-S1-1's own per-edge
   walk, replacing the actor/fallback split this document's own earlier draft
   wrongly had), and the text-forming leaves) verbatim from the `rust,ignore`
   blocks above, beside the already-**landed** join functions copied
   unchanged from `conformance/mod.rs` (`join_for`, `matching_signatures`,
   `zero_join`/`one_join`/`many_join`, `join_outcome`,
   `unjoinable_zero`/`unjoinable_many`, `joined_signature`,
   `unjoinable_line_of`, `cites_claim`, `owned_by_crate`,
   `crate_module_prefix`, `last_segment`, `rebased`) — the same join S1
   reuses a second time (Decision, "S1 reuses `join_for`/`join_outcome`,"
   below), read from source rather than re-derived. For each crate: parse
   the captured dump, scope claims and edges by `owned_by_crate`, call
   `lid_rs_shape::signatures(&crate_root)` for that crate's own root, then
   run `s1_applicability` over every own claim and, for each `Applies`,
   `s1_applies_lines` over every one of the claim's own citing edges (R-S1-1
   — no `s2_op_join` at all, S1 reads nothing S2-op computed) — the identical
   call sequence `s1_lines_for` documents above. Re-run after R-S1-1's
   redesign, against the identical captured dumps: **unchanged**, still zero
   `Applies` everywhere (the redesign only changes what happens once
   `Applies` fires, which today never happens). Before trusting a real-data
   result, an
   11-case self-test (not workspace data, `mod matcher_self_test` in the
   same scratch crate) exercises each templated verb's own two templates
   (`return` via both `Result<{object}, _>` and bare `{object}`, `reject`
   via `Result<_, {owner}>`, `emit`/`log` via `Result<(), _>` and bare `()`
   including the "no written return reads as `()`" rule), the mutability
   check (`&mut Foo` vs `&Foo`), the generic-argument count rule
   (`io::Result<()>` vs `Result<(), _>`), an unparseable actual return
   (`Unmatchable`), and mark-stripping (`Level::Deny@Level` binds `Level`)
   — all eleven pass, `cargo test -q` in the scratch crate.

**Result.** Zero templated-verb claims exist in this workspace today, in any
of the four library crates — not four:

| Crate | Own claims | Negated (Skip) | Free-or-`"*"` verb (Skip) | Nothing-to-bind | Applies |
|---|---|---|---|---|---|
| `lid-rs` | 200 | 36 | 164 | 0 | 0 |
| `cargo-lid-rs` | 662 | 5 | 657 | 0 | 0 |
| `lid-rs-shape` | 35 | 0 | 35 | 0 | 0 |
| `lid-rs-pipeline` | 17 | 0 | 17 | 0 | 0 |
| **Total** | **914** | **41** | **873** | **0** | **0** |

With zero `Applies`, every downstream count is zero too: **S1 findings: 0.
Unmatchable lines: 0. Nothing-to-bind lines: 0.** The 873 free-or-wildcard
figure cross-validates against an independent `awk` classification of the
same raw dumps (657 = 303 fully-`#[lid(free)]` plus 354 `templates == ["*"]`
for `cargo-lid-rs` alone), two independent parses of the same text agreeing
exactly, not one script trusted alone.

**The surprise, and why (PO instruction: say why, don't fix the number).**
This document's own WHAT-S1-CHECKS brief carried "four claims on a templated
verb, all `return`, none negated" as background, explicitly not verified at
the time it was written (above, superseded). The real number is zero, and
the reason is neither a wrong claim, a wrong signature, nor a matcher gap —
it is a fact about today's claim corpus the brief's author had no dump to
check against. `cargo-lid-rs/src/headless_canopy_agent/spec.rs` does carry
sentences reading "it shall return its text..." / "it shall return the paths
under the root..." (`ReadReturnsNumberedLinesOrADirectorysEntries`,
`GlobReturnsMatchingPathsSorted`, and 80 sibling claims in that one file, 82
in total) — but **every claim in that file is marked `#[lid(free)]`**,
confirmed on the real dump: its own `CLAIM` line carries an empty verb,
trigger, actor, subject, object and owner, `false` as its negation, and *no
trailing templates field at all*
(a 10-field line — exactly meeting this document's own widened guard, which
needs 10 or more, 8 after `CLAIM`, `rest.len() >= 8`, not "11 or more," a
stale figure corrected here, A-9, second predictive review). `#[lid(free)]`
is a full escape from role derivation, independent of what English the doc
comment happens to use — a sentence that *reads* like "return" is never
parsed as the verb `return` unless the derive actually ran the controlled-
language grammar over it, which `#[lid(free)]` explicitly opts out of. This
is not a design gap this measurement exposes: `S1Gate::Skip`'s own doc
comment already names "the verb's own templates are `\"*\"`/empty" as one
Skip condition beside negation, so `s1_applies`'s existing
`!(templates.is_empty() || templates == ["*"])` body (Behaviour, above,
unchanged by this measurement) already treats a `#[lid(free)]` claim's empty
templates correctly — the self-test's own eleven cases exercise the matcher
S1 would run, not this gate, precisely because the gate already had no real
claim reaching it to test. S1 is real, and dormant: it is exercised the
moment any claim in this workspace is written in the controlled language
with a templated verb and a bound `{object}`/`{owner}`, which none currently
is.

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

**Amended 2026-09-24 (step 6b).** `Outcome` widens to four lists — `s1`,
`s2`, `unjoinable`, `unmatchable` — their first real writer, replacing the
paragraph above's own "nothing to write them yet." A small struct,
`PerClaimLines { s1, s2, unjoinable, unmatchable }` (each `Vec<String>`),
holds one claim's own contribution to all four before `outcome_of` flattens
them — plain data, like `ClaimRow`/`ImplEdge`/`Config`, no claim of its own:

```rust,ignore
fn claim_lines(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], prefix: &str, root: &Path) -> PerClaimLines {
    let (s2_findings, s2_unjoinable) = s2_lines_for(claim, edges, signatures, prefix, root);
    let (s1_findings, s1_unjoinable, unmatchable) = s1_lines_for(claim, edges, signatures, root);
    PerClaimLines { s1: s1_findings, s2: s2_findings, unjoinable: combine_unjoinable(&s1_unjoinable, &s2_unjoinable), unmatchable }
}

fn outcome_of(project: &Project, crate_: &shape_report::Crate) -> Result<Outcome, String> {
    let root = project.root()?;
    let prefix = crate_module_prefix(&crate_.name);
    let (impls, claims) = parse_dump_lines(&dump(project, &crate_.name)?);
    let signatures = lid_rs_shape::signatures(&crate_.root);
    let edges: Vec<ImplEdge> = impls.into_iter().filter(|edge| owned_by_crate(&edge.spec, &prefix)).collect();
    let per_claim: Vec<PerClaimLines> = claims
        .iter()
        .filter(|claim| owned_by_crate(&claim.name, &prefix))
        .map(|claim| claim_lines(claim, &edges, &signatures, &prefix, &root))
        .collect();
    Ok(Outcome {
        s1: per_claim.iter().flat_map(|lines| lines.s1.clone()).collect(),
        s2: per_claim.iter().flat_map(|lines| lines.s2.clone()).collect(),
        unjoinable: per_claim.iter().flat_map(|lines| lines.unjoinable.clone()).collect(),
        unmatchable: per_claim.into_iter().flat_map(|lines| lines.unmatchable).collect(),
    })
}
```

`claim_lines` no longer calls `s2_op_join` at all (R-S1-1: S1 reads nothing
S2-op computed) — it calls `s2_lines_for` (which still resolves its own
`ActorJoin` internally, unchanged) and `s1_lines_for` (which now reads only
`claim`/`edges`/`signatures`/`root`, above), and owns its own claim (R-S1-4):
**own claim, `PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines`**
— the `PerClaimLines` it answers carries `s2_lines_for`'s own finding as
`s2`, `s1_lines_for`'s own findings as `s1`, `s1_lines_for`'s own unmatchable
lines as `unmatchable` unchanged, and `combine_unjoinable`'s own answer over
the two unjoinable lists as `unjoinable` — a genuinely new, observable fact
(a caller could see the wrong field land in the wrong list, or the two
unjoinable lists combined the wrong way round, or simply concatenated
instead of deduped) that no single leaf it calls already states on its own;
this is *not* "one claim, one deciding leaf"'s exempted case, unlike
`outcome_of`'s own flattening (below), because `claim_lines` is where the
two checks' own separate outputs first meet. `outcome_of` stays an uncited
composition (Decision, "One claim, one deciding leaf") — it only flattens
what `claim_lines` already assembled, stating no fact of its own.

Every S1 finding, every S2 finding, one line each, plus the combined
`unjoinable` list and every `unmatchable` line, in crate-walk then per-claim
order — no further sort is claimed (Decision, "No stable sort order, yet",
unchanged). **`conform_status`'s own signature is unchanged (R-S1-6,
reversing this document's own prior draft, which wrongly widened it)** — it
still reads `conform_status(level: Level, total: usize) -> Result<(),
ConformanceError>`, exactly the signature already on `main`, so `ShapeAgrees` (which
matches a Shape row's fragment against *current* source, Behaviour "Facts,"
above) holds through the gate without a second Phase-1 edit. The *caller*
now passes the sum of S1's own total and S2's own, computed by a small,
newly cited leaf:

```rust,ignore
fn combined_total(s1_total: usize, s2_total: usize) -> usize {
    s1_total + s2_total
}
```

**Own claim, `TheDenyThresholdCountsS1AndS2FindingsTogether`** (PO ruling 6,
finding 4 resolved), cited on `combined_total` — the function that actually
sums, not on `conform_status`, whose own body never sees the two totals
separately. `conform_status` itself keeps its own three claims, but **only
one of the three is renamed (R-S1-12, correcting this document's own second
over-application of R-S1-6)**: at `Warn`, whatever `total` `combined_total`
answers is `Ok(())` — `FindingsAtWarnNeverFailTheRun`, **unchanged, no
rename**, since "whatever ... total it is given" was already true and stays
true; at `Deny`, a `total` of zero *also* answers `Ok(())` —
`FindingsAtDenyWithZeroTotalAnswerOk`, **unchanged, no rename**, for the
identical reason ("an S2 total of zero" is one instance of "a total of
zero," never contradicted by summing S1 in); only a `total` above zero
refuses — `FindingsAtDenyFailNamingTheTotal` **is** renamed, to
`FindingsAtDenyFailNamingTheCombinedTotal`, because *this* one's own
observable output (the refusal's own wording) genuinely changes. **The
refusal's exact new wording**: `Err(format!("{total} S1+S2 findings at
conformance level deny"))` — `total` already named, its own two addends
folded before `conform_status` ever sees them, so the message names one
number the same way it always has, with a label that now says what the
number is a sum of. `conform_status` takes no `unjoinable`/`unmatchable`
count at all, so neither could make its own answer wrong — a fact about the
signature, not a behaviour to claim (Decision, below, extends the existing
row). **No committed document** — Decision, "The committed ratchet document
is out of scope," unchanged.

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

**Fourth predictive review, step 6b (S1 lands).** This document now also
disposes of S1's own claims: **5** more claims are renamed, each a direct
`#[deprecated]` alias (Claims: renamed (S1), below) — three because their own
*wording* names "S2 total" specifically and now must name the combined
total instead, even though `conform_status`'s own signature stays unchanged
(R-S1-6) — two because `ClaimRow`'s own line shape widens past
`actor`/`subject` to `object`/`owner`/`negated`/`templates`; and **38**
new claims (Claims: new (S1), below, at the time). Combined with change B's
own count: **26** unchanged, **16** renamed/aliased, **66** new — the
fourth review's own totals, corrected by the fifth, next.

**Fifth predictive review, S1's design corrected before Phase 2 (R-S1-1
through R-S1-11).** A predictive review of the fourth review's own S1 design
found it contradicted README `:876` outright (R-S1-1: every citing edge is
checked, not an actor-matched-or-fallback split) and several claim-level
gaps (R-S1-2 through R-S1-9). R-S1-1 alone deletes ten claims that existed
only for the actor/fallback split (`S1FallsBackWhenNoActor`,
`S1ReadsTheMatchedEdgesSignatureWhenTheActorMatched`,
`S1IsSilentWhereS2OpMatchedNoEdge`, `AnySatisfyingFallbackSignatureIsNoS1Finding`,
`NoSatisfyingFallbackSignatureIsOneS1FindingForTheClaim`,
`AnUnmatchableFallbackVerdictIsReportedNeverAFinding`,
`AnS1FallbackFindingNamesTheClaimVerbatim`,
`AnS1FallbackUnmatchableLineNamesTheClaimVerbatim`,
`TheFallbacksVerdictIsTheGreatestOfItsJoinedSignatures`,
`TheFallbacksUnjoinableLinesComeFromItsOwnJoinedEdges`); the remaining
twenty-eight of the fourth review's own thirty-eight are kept (one renamed
in place, `AnUnjoinableActorEdgeGivesS1NothingToCheck` →
`AnUnjoinableEdgeGivesS1NothingToCheck`, three re-cited on
`s1_lines_for_verdict` in place of `s1_lines_for_signature`, and
`CombiningKeepsEachDistinctUnjoinableLineOnce` reworded, R-S1-2); R-S1-3,
R-S1-4, R-S1-5(a), R-S1-9 and R-S1-13 add eighteen more
(`AnObjectPlaceholderBecomesTheBoundObjectsLastSegment`,
`AnOwnerPlaceholderBecomesTheBoundOwnersLastSegment`,
`ABindingGapAnswersNothingToBind`,
`ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies`,
`ASkippedClaimProducesNoS1Lines`, `TheNothingToBindLineNamesTheClaimVerbatim`,
`ANothingToBindGateProducesExactlyOneUnmatchableLine`,
`ASelfReturnSubstitutesTheSignaturesOwner`,
`AnOwnerlessSignaturesReturnIsUnchanged`, `OnlyTheWholeIdentifierSelfIsReplaced`,
`DifferingLastSegmentIdentifiersNeverMatch`, `MismatchedTupleArityNeverMatches`,
`ATemplatedVerbsOwnTemplatesMakeS1Applicable`,
`ATemplateWithBothFieldsPresentHasNoBindingGap`,
`EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding`,
`ANonCitingEdgeContributesNoS1Line`, `EveryCitingEdgeIsCheckedNotOnlyTheFirst`, and
`PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines`); **R-S1-14
(second predictive review) adds four more**
(`AFreeVerbsOwnTemplatesMakeS1Inapplicable`,
`ATemplateWithItsNeededFieldPresentIsNotABindingGap`,
`AWholeIdentifierSelfIsReplacedByTheOwner`, `DifferingTypeShapesNeverMatch`);
**a round-3 PO correction adds one more**, `AMarkedFieldAnswersTheTextAfterTheMark`
(closing `unmarked`'s own "never strip" direction, wrongly logged as a
pre-existing, out-of-scope gap in the second predictive review's own mutant-
kill table) —
twenty-eight kept plus twenty-three new makes **fifty-one** new claims for S1
(up from thirty-eight: three of the twenty-three close the "`s1_lines_for`'s
every arm"/wording/output-list gaps R-S1-4 named directly, three more
close README `:876`'s own previously-unclaimed guarantee, R-S1-13, four
more close the actor-and-leaf dual-citation and missing-direction gaps
R-S1-14 found, and one more closes `unmarked`'s own missing direction,
round-3 — above the twelve the drafting pass had already added).
**R-S1-12 (second
predictive review) drops S1's own renamed count from 5 to 3**:
`FindingsAtWarnNeverFailTheRun` and `FindingsAtDenyWithZeroTotalAnswerOk`
are restored to unchanged, vacuously renamed no more — only
`FindingsAtDenyFailNamingTheTotal` (→`FindingsAtDenyFailNamingTheCombinedTotal`)
gains new wording, because only its own observable output changes (Claims:
renamed (S1), above). Combined with change B's own count: **25**
unchanged (A-5, second predictive review: not 26 — `FindingsAtDenyFailNamingTheTotal`
was change B's own, now one of S1's three renames, so it moves out of the
unchanged bucket rather than sitting in both), **14** renamed/aliased
(eleven base plus three S1, not five), **79** new (sixty-six minus
thirty-eight plus fifty-one). Every touched
claim's own sentence — the 3 renamed's new or restored wording and every one
of the 50 new — compiled as `#[derive(Spec)]` in a scratch crate before this
document reached a human (Claims: new (S1), below, states where).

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
to. **Fixed (R-S1-8): "each linked type" means only this workspace's own
nouns** — a type this slice itself declares and derives `Traceable` on
(`Join`, `JoinOutcome`, `ActorJoin`, `TemplateVerdict`, `S1Gate`), never a
type from an external crate. `syn::PathArguments`, `syn::GenericArgument` and
`syn::Type`, named throughout the S1 sketches below, are plain code spans in
every claim sentence and every prose reference alike, and stay that way after
Phase 2 too — they are not this workspace's own nouns (the same reasoning
`Signature`'s own "never linked" rule above already states, R11, extended
here to `syn`'s own types by the identical R-b3 precedent: an external
crate's type is measured and compared, never claimed as this slice's own
dependency).

### Claims: unchanged (25)

**(A-5, second predictive review: `FindingsAtDenyFailNamingTheTotal` removed
from this list — it renames, R-S1-6/R-S1-12, Claims: renamed (S1), below;
listing it here as unchanged was stale, left over from before that rename
was decided)** `AnyArgumentIsRejectedByName`, `AnAbsentConformanceNodeIsAnEmptyTable`,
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
`FindingsAtWarnNeverFailTheRun`, `FindingsAtDenyWithZeroTotalAnswerOk`
— none of these 25 link `ClaimRow`, and the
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

### Claims: renamed (S1, step 6b) — three, each a direct `#[deprecated]` alias, never chained

`AClaimLineParsesItsNameAndTrigger` — change A's own alias, still pointing at
`AClaimLineParsesItsNameActorAndSubject` today — is repointed straight at
`AClaimLineParsesItsNameRolesObjectOwnerAndNegation`, never through the
intermediate name it names today (no alias points at another alias).

| Old name | New name | Cited on | New sentence |
|---|---|---|---|
| `AClaimLineParsesItsNameActorAndSubject` | `AClaimLineParsesItsNameRolesObjectOwnerAndNegation` | `parse_dump_lines` | "When `parse_dump_lines` reads a line `LID-DUMP\tCLAIM\t<name>\t<verb>\t<trigger>\t<actor>\t<subject>\t<object>\t<owner>\t<negated>` followed by any number of tab-separated template fields, the claims it answers shall carry one `ClaimRow` whose `name`, `actor`, `subject`, `object`, `owner` and `negated` are six of those eight fixed-position fields, each as written (`verb` and `trigger` are read but not stored), and whose `templates` is the trailing, variable-width remainder." |
| `AClaimLineTooShortToCarryActorAndSubjectIsIgnored` | `AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationIsIgnored` | `claim_row_in` | "When `claim_row_in` is given a line whose fields after `CLAIM` number fewer than eight, the answer it gives shall be `None`." |
| `FindingsAtDenyFailNamingTheTotal` | `FindingsAtDenyFailNamingTheCombinedTotal` | `conform_status` | "When `conform_status` is given `Level::Deny` and a total above zero, it shall refuse with `<total> S1+S2 findings at conformance level deny`, naming that total." |

**R-S1-12 (second predictive review), reversing this document's own second
over-application of R-S1-6:** only the last of the three renames, because
only its own sentence's *observable output* — the refusal's own wording —
genuinely changes once the run's own total is S1's and S2's combined
(R-S1-6: `conform_status`'s own signature is unchanged; its caller sums the
two before calling it). `FindingsAtWarnNeverFailTheRun` and
`FindingsAtDenyWithZeroTotalAnswerOk` are **not** renamed and carry **no
alias** — they are restored to "Claims: unchanged" (above, where the
"Claims: unchanged (25)" list already, correctly, still has them; only
`FindingsAtDenyFailNamingTheTotal`, the one of the three that does rename,
is removed from that list, A-5 second predictive review):
`conform_status` is given only an opaque `total` and never observes whether
it is "combined," so "whatever ... total it is given" and "an ... total of
zero" stay word-for-word true of what each claim's own function can actually
see, whatever `total` turns out to mean upstream. Renaming a claim whose own
sentence never changes truth value is vacuous — the same bar every other
rename in this document is held to (R11), not a cosmetic tidy. Their
**bodies** still reset to `todo!()` at Phase 3 along with `conform_status`'s
(Phases, below) — a claim's own wording being unchanged does not exempt its
validator from the uniform `todo!()` convention (S1, supersedes R5/V3,
above) — so both go collaterally red between Phase 3 and Phase 7 exactly as
an unrelated unchanged claim elsewhere in this document already does
(Behaviour, "Collateral reddening," below), never because their own claim
changed. `conform_status`'s own Shape row is therefore **not** touched by
this amendment's signature at all — R-S1-6 reverses the fourth review's own
widening of it — but its **body** row is (Shape, above).

### Claims: new (S1, step 6b) — fifty-one (R-S1-1 through R-S1-14, round-3 PO correction, correct the fourth review's own thirty-eight)

| Name | Cited on | Sentence |
|---|---|---|
| `TheDenyThresholdCountsS1AndS2FindingsTogether` (R-S1-6, re-cited from `conform_status`) | `combined_total` | "When `combined_total` is given an S1 total and an S2 total, the count it answers shall be their sum." |
| `ANegatedClaimHasNoS1Line` | `s1_applicability` | "When `s1_applicability` is given a claim marked negated, the gate it answers shall be `S1Gate::Skip`." |
| `AFreeVerbHasNoS1Line` | `s1_applicability` | "When `s1_applicability` is given a claim whose templates `s1_applies` refuses, the gate it answers shall be `S1Gate::Skip`." |
| `ABindingGapAnswersNothingToBind` (R-S1-4) | `s1_applicability` | "When `s1_applicability` is given a non-negated claim whose templates are not free and which has a binding gap, the gate it answers shall be `S1Gate::NothingToBind`." |
| `ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies` (R-S1-4) | `s1_applicability` | "When `s1_applicability` is given a non-negated claim whose templates are not free and which has no binding gap, the gate it answers shall be `S1Gate::Applies`." |
| `ASkippedClaimProducesNoS1Lines` (R-S1-4, closing "`s1_lines_for`'s every arm"; R-S1-15 rewords the subject to `ClaimRow`, `S1Gate::Skip` demoted to a plain code span) | `s1_lines_for` | "When `s1_lines_for` is given a claim that `s1_applicability` answers `S1Gate::Skip` for, the lines it answers shall carry no finding, no unjoinable line, and no unmatchable line." |
| `TheNothingToBindLineNamesTheClaimVerbatim` (R-S1-4, closing "the exact wording of `s1_nothing_to_bind_text`") | `s1_nothing_to_bind_text` | "When `s1_nothing_to_bind_text` is given a claim, the line it answers shall be `<name>: S1: its verb's template has nothing to bind`, the named field the claim's own as written." |
| `ANothingToBindGateProducesExactlyOneUnmatchableLine` (R-S1-4, closing "which output list the nothing-to-bind line lands in"; R-S1-15 rewords the subject to `ClaimRow`, `S1Gate::NothingToBind` demoted to a plain code span) | `s1_lines_for` | "When `s1_lines_for` is given a claim that `s1_applicability` answers `S1Gate::NothingToBind` for, the lines it answers shall carry no finding, no unjoinable line, and exactly one unmatchable-position line: `s1_nothing_to_bind_text`'s own line for that claim." |
| `ATemplatedVerbsOwnTemplatesMakeS1Applicable` (R-S1-5a) | `s1_applies` | "When `s1_applies` is given templates that are neither empty nor exactly `[\"*\"]`, the answer it gives shall be `true`." |
| `AFreeVerbsOwnTemplatesMakeS1Inapplicable` (R-S1-14, `s1_applies`'s own false direction, direct — distinct from `AFreeVerbHasNoS1Line`, `s1_applicability`'s own fact) | `s1_applies` | "When `s1_applies` is given templates that are empty or exactly `[\"*\"]`, the answer it gives shall be `false`." |
| `ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind` | `s1_binding_gap` | "When `s1_binding_gap` is given a claim with a template naming `{object}` while the claim's `object` is empty, or naming `{owner}` while the claim's `owner` is empty, the answer it gives shall be `true`." |
| `ATemplateWithItsNeededFieldPresentIsNotABindingGap` (R-S1-14, `template_needs_absent_field`'s own false direction, direct — distinct from `ATemplateWithBothFieldsPresentHasNoBindingGap`, `s1_binding_gap`'s own fact over the whole `.any()`) | `template_needs_absent_field` | "When `template_needs_absent_field` is given a template naming `{object}` while the claim's `object` is present, or naming `{owner}` while the claim's `owner` is present, or naming neither, the answer it gives shall be `false`." |
| `ATemplateWithBothFieldsPresentHasNoBindingGap` (R-S1-5a) | `s1_binding_gap` | "When `s1_binding_gap` is given a claim whose templates need `{object}`, `{owner}`, or neither, and whichever of those the claim's own templates need is present, the answer it gives shall be `false`." |
| `AMarkIsStrippedBeforeTakingTheLastSegment` | `bound_field` | "When `bound_field` is given a field carrying a leading `kind@` mark, the segment it answers shall be `last_segment`'s own answer for the field with that mark removed." |
| `AFieldWithNoMarkIsUnchangedBeforeTakingItsLastSegment` (S5) | `unmarked` | "When `unmarked` is given a field with no `@`, the field it answers shall equal that field, unchanged." |
| `AMarkedFieldAnswersTheTextAfterTheMark` (round-3 PO correction: `unmarked` is new code this amendment introduces, not pre-existing, so its own "strip the mark" direction needs its own claim and validator, cited direct, closing what the second predictive review had wrongly logged as a pre-existing, out-of-scope gap) | `unmarked` | "When `unmarked` is given a field carrying a leading `kind@` mark, the field it answers shall be the text after that mark's `@`." |
| `AnObjectPlaceholderBecomesTheBoundObjectsLastSegment` (R-S1-3) | `bound_template` | "When `bound_template` is given a template naming `{object}`, the text it answers shall carry `bound_field`'s own answer for the claim's `object` in that placeholder's place." |
| `AnOwnerPlaceholderBecomesTheBoundOwnersLastSegment` (R-S1-3) | `bound_template` | "When `bound_template` is given a template naming `{owner}`, the text it answers shall carry `bound_field`'s own answer for the claim's `owner` in that placeholder's place." |
| `ANoWrittenReturnIsReadAsUnit` | `template_matches` | "When `template_matches` is given no written return type, the actual type it compares against the template shall be `()`." |
| `ASelfReturnSubstitutesTheSignaturesOwner` (R-S1-9) | `owner_matched_returns` | "When `owner_matched_returns` is given a signature that carries an owner, the return type it answers shall be that signature's own written return with `Self` replaced by `normalized_owner`'s own answer for that owner." |
| `AnOwnerlessSignaturesReturnIsUnchanged` (R-S1-9) | `owner_matched_returns` | "When `owner_matched_returns` is given a signature that carries no owner, the return type it answers shall equal that signature's own written return, unchanged." |
| `AWholeIdentifierSelfIsReplacedByTheOwner` (R-S1-14, the positive direction, direct on `self_substituted` — distinct from `ASelfReturnSubstitutesTheSignaturesOwner`, `owner_matched_returns`'s own composed fact; reworded to the lexicon's own `carry`, verified in the scratch crate — `have` is not a defined verb, `lid-rs-macros/lexicon.toml`) | `self_substituted` | "When `self_substituted` is given a written return type where `Self` appears as a whole identifier token and an owner, the text it answers shall carry that owner in place of every such occurrence." |
| `OnlyTheWholeIdentifierSelfIsReplaced` (R-S1-9) | `self_substituted` | "When `self_substituted` is given a written return type where `Self` appears only as part of a longer identifier, the text it answers shall carry that identifier, unchanged." |
| `AParseFailureOnEitherSideIsUnmatchable` | `parsed_verdict` | "When `parsed_verdict` is given a template or an actual type that failed to parse, the verdict it answers shall be `TemplateVerdict::Unmatchable`." |
| `AParsedPairIsMatchedStructurally` | `parsed_verdict` | "When `parsed_verdict` is given a template and an actual type that both parsed and that `type_matches` accepts, the verdict it answers shall be `TemplateVerdict::Match`." |
| `AParsedPairThatDoesNotStructurallyMatchIsNoMatch` (S5) | `parsed_verdict` | "When `parsed_verdict` is given a template and an actual type that both parsed but that `type_matches` refuses, the verdict it answers shall be `TemplateVerdict::NoMatch`." |
| `AnInferredTemplateMatchesAnyActualType` | `type_matches` | "When `type_matches` is given a template written `_`, the answer it gives shall be `true`, whatever the actual type." |
| `DifferingTypeShapesNeverMatch` (R-S1-14, a false-direction claim direct on `type_matches` — a template and actual of different `syn::Type` variants, neither `_`) | `type_matches` | "When `type_matches` is given a template and an actual type of different `syn::Type` variants, neither written `_`, the answer it gives shall be `false`." |
| `MatchingPathsCompareTheirLastSegmentAndArguments` (R-S1-14a: actor is `type_matches`, its own first `fn@` link — also cited on `path_matches`, R-S1-14b, so a mutant inside either function has a killing validator) | `type_matches`, also `path_matches` | "When `type_matches` is given a template and an actual type both written as a path, the answer it gives shall be `true` only when their last segments' identifiers are equal and `arguments_match` accepts their generic arguments." |
| `DifferingLastSegmentIdentifiersNeverMatch` (R-S1-5a) | `path_matches` | "When `path_matches` is given a template and an actual type whose last segments' identifiers differ, the answer it gives shall be `false`." |
| `TheGenericArgumentPositionDispatchesOnPathArguments` (finding 2) | `generic_arguments` | "When `generic_arguments` is given a path segment's own arguments, the types it answers shall be empty for `PathArguments::None` and for `PathArguments::Parenthesized`, and `angle_bracketed_types`'s own answer for `PathArguments::AngleBracketed`." |
| `AngleBracketedArgumentsExtractOnlyTypeArguments` (finding 2) | `angle_bracketed_types` | "When `angle_bracketed_types` is given angle-bracketed generic arguments, the types it answers shall be exactly its `GenericArgument::Type` entries, in order, with every lifetime and const argument dropped." |
| `UnequalGenericArgumentCountsNeverMatch` (finding 2) | `arguments_match` | "When `arguments_match` is given a template and a written path segment's own arguments whose extracted types differ in count, the answer it gives shall be `false`." |
| `EqualCountGenericArgumentsMatchPairwise` (S5) | `arguments_match` | "When `arguments_match` is given a template and a written path segment's own arguments whose extracted types are equal in count, the answer it gives shall be `true` only when `type_matches` accepts every pair in order." |
| `MatchingTuplesCompareTheirElementsPairwiseIncludingUnit` | `tuple_matches` | "When `tuple_matches` is given a template and an actual type both written as a tuple, the answer it gives shall be `true` only when they hold the same number of elements and `type_matches` accepts every pair in order, `()` included." |
| `MismatchedTupleArityNeverMatches` (R-S1-5a) | `tuple_matches` | "When `tuple_matches` is given a template and an actual type both written as a tuple with differing element counts, the answer it gives shall be `false`." |
| `AReferenceMatchesOnlyWithTheSameMutability` (finding 7) | `reference_matches` | "When `reference_matches` is given a template and an actual type whose references differ in mutability, the answer it gives shall be `false`." |
| `MatchingReferencesPeelToTheirInnerTypes` (S5) | `reference_matches` | "When `reference_matches` is given a template and an actual type whose references agree in mutability, the answer it gives shall be `type_matches`'s own answer for their inner types." |
| `UnhandledTypeShapesCompareByDerivedEquality` (R-S1-10, reworded in place from "...comparing their rendered tokens"; R-S1-14a: actor is `type_matches`, its own first `fn@` link — also cited on `token_equal`, R-S1-14b) | `type_matches`, also `token_equal` | "When `type_matches` is given a template and an actual type neither `_`, a path, a tuple, nor a reference, the answer it gives shall be `template == actual`, `syn::Type`'s own derived structural equality (`extra-traits`, enabled)." |
| `AMatchOutranksAnUnmatchableTemplateWhichOutranksNoMatch` (finding 4) | `s1_verdict` | "When `s1_verdict` is given a claim with more than one template whose individual verdicts differ, the verdict it answers shall be the greatest of them, `TemplateVerdict::Match` outranking `TemplateVerdict::Unmatchable` outranking `TemplateVerdict::NoMatch`." |
| `AJoinedSignatureThatMatchesIsNoS1Finding` (re-cited, R-S1-1) | `s1_lines_for_verdict` | "When `s1_lines_for_verdict` is given `TemplateVerdict::Match`, the lines it answers shall carry neither a finding nor an unmatchable line." |
| `AJoinedSignatureThatDoesNotMatchIsAnS1Finding` (re-cited, R-S1-1) | `s1_lines_for_verdict` | "When `s1_lines_for_verdict` is given `TemplateVerdict::NoMatch`, the lines it answers shall carry `s1_finding_text`'s own line for that claim and edge, and nothing else." |
| `AnUnmatchableJoinedSignatureIsReportedNeverAFinding` (re-cited, R-S1-1) | `s1_lines_for_verdict` | "When `s1_lines_for_verdict` is given `TemplateVerdict::Unmatchable`, the lines it answers shall carry `s1_unmatchable_text`'s own line for that claim and edge, never a finding." |
| `AnS1FindingNamesTheClaimAndImplementerVerbatim` | `s1_finding_text` | "When `s1_finding_text` is given a claim and the edge whose signature failed to match, the line it answers shall be `<name>: S1: <item>'s return type matches none of the verb's templates`, each named field as written." |
| `AnS1UnmatchableLineNamesTheClaimAndImplementerVerbatim` | `s1_unmatchable_text` | "When `s1_unmatchable_text` is given a claim and the edge whose signature could not be compared, the line it answers shall be `<name>: S1: <item>'s return type could not be compared to the verb's templates`, each named field as written." |
| `AnUnjoinableEdgeGivesS1NothingToCheck` (renamed in place from `AnUnjoinableActorEdgeGivesS1NothingToCheck`, R-S1-1 — ungated, no alias needed) | `s1_lines_for_edge` | "When `s1_lines_for_edge` is given an edge whose join outcome is unjoinable, the lines it answers shall carry that outcome's own line and no finding." |
| `CombiningKeepsEachDistinctUnjoinableLineOnce` (finding 1; reworded, R-S1-2) | `combine_unjoinable` | "When `combine_unjoinable` is given S1's own unjoinable lines and S2-noun's own for one claim, the lines it answers shall be S2-noun's own lines, in S2-noun's own order, followed by each of S1's own lines that S2-noun's own do not already contain, in S1's own order, keeping any duplicate within either list as many times as it appears." |
| `PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines` (R-S1-4) | `claim_lines` | "When `claim_lines` is given a claim, its own citing edges and the crate's signatures, the `PerClaimLines` it answers shall carry `s2_lines_for`'s own finding as `s2`, `s1_lines_for`'s own findings as `s1`, `s1_lines_for`'s own unmatchable lines as `unmatchable` unchanged, and `combine_unjoinable`'s own answer over the two unjoinable lists as `unjoinable`." |
| `EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding` (R-S1-13, closing README `:876` unclaimed) | `s1_applies_lines`, also `s1_lines_for` | "When `s1_applies_lines` is given several citing edges each of whose joined signature's verdict is `TemplateVerdict::NoMatch`, the findings it answers shall carry one finding per such edge." |
| `ANonCitingEdgeContributesNoS1Line` (R-S1-13) | `s1_applies_lines`, also `s1_lines_for` | "When `s1_applies_lines` is given an edge that does not cite the claim, the lines it answers shall carry nothing for that edge." |
| `EveryCitingEdgeIsCheckedNotOnlyTheFirst` (R-S1-13; reworded to the lexicon's own `carry`, verified in the scratch crate — `include` is not a defined verb, `lid-rs-macros/lexicon.toml`) | `s1_applies_lines`, also `s1_lines_for` | "When `s1_applies_lines` is given more than one citing edge, the findings it answers shall carry a finding for every one whose own joined signature's verdict is `TemplateVerdict::NoMatch`, not stopping at the first citing edge." |

R-S1-1 deletes ten claims that existed only for the actor/fallback split
this design no longer has (`S1FallsBackWhenNoActor`,
`S1ReadsTheMatchedEdgesSignatureWhenTheActorMatched`,
`S1IsSilentWhereS2OpMatchedNoEdge`, `AnySatisfyingFallbackSignatureIsNoS1Finding`,
`NoSatisfyingFallbackSignatureIsOneS1FindingForTheClaim`,
`AnUnmatchableFallbackVerdictIsReportedNeverAFinding`,
`AnS1FallbackFindingNamesTheClaimVerbatim`,
`AnS1FallbackUnmatchableLineNamesTheClaimVerbatim`,
`TheFallbacksVerdictIsTheGreatestOfItsJoinedSignatures`,
`TheFallbacksUnjoinableLinesComeFromItsOwnJoinedEdges`) — none of them ever
reached Phase 2, so none needs a `#[deprecated]` alias; they are simply gone.
Twenty-eight of the fourth review's own thirty-eight survive (three
re-cited on `s1_lines_for_verdict` above with no wording change, one renamed
in place, one reworded) — **twenty-six of the twenty-eight genuinely
unchanged in wording** (A-5, second predictive review corrects this
sentence's own prior self-contradiction: "unchanged in wording" cannot also
describe the one renamed and the one reworded claim it lists in the same
breath) — and twenty-three are new, for **fifty-one** total.

Every claim sentence above, and the three renamed above it, compiled as
`#[derive(Spec)]` in a scratch crate depending on `lid-rs` by path
(`scratchpad/s1specs`) before this document reached a human — the same
pre-flight the change-B amendment ran (Decisions, "Every claim sentence is
compiled before this document is read," below).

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
| `a_claim_line_parses_its_name_and_trigger` | **repoint + rename, step 6b** → `a_claim_line_parses_its_name_roles_object_owner_and_negation`, Phase 5 (deleted at Phase 3 with the old `ClaimRow` shape it asserts on, rewritten at Phase 5 against 8+-field lines; the change-B intermediate name `a_claim_line_parses_its_name_actor_and_subject` this row previously named is itself repointed the same way, never chained) **(change C → `a_claim_line_parses_its_name_roles_object_owner_and_negation_past_the_verb`)** | `AClaimLineParsesItsNameRolesObjectOwnerAndNegation` |
| `a_claim_line_too_short_to_carry_actor_and_subject_is_ignored` | **repoint + rename, step 6b** → `a_claim_line_too_short_to_carry_its_roles_object_owner_and_negation_is_ignored`, Phase 5; fixture widens from a 3-or-4-field line to a 5-, 6- or 7-field one **(change C → `a_claim_line_too_short_to_carry_its_roles_object_owner_and_negation_past_the_verb_is_ignored`)** | `AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationIsIgnored` |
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
| `findings_at_warn_never_fail_the_run` | **kept, name and body untouched, no rename (R-S1-12, correcting a step-6b over-application)** — its own fixture (`conform_status(Level::Warn, total)` for some `total`) and assertion are exactly what they already are; only `conform_status`'s own **body** goes to `todo!()` at Phase 3 (Shape, above) and this test collaterally reddens between Phase 3 and Phase 7 for that reason alone, the identical "Collateral reddening" pattern below, never because its own claim changed | `FindingsAtWarnNeverFailTheRun` (unchanged) |
| `findings_at_deny_with_zero_total_answer_ok` | **kept, name and body untouched, no rename (R-S1-12)** — `conform_status(Level::Deny, 0)`, unchanged; collaterally reddens the same way, same reason | `FindingsAtDenyWithZeroTotalAnswerOk` (unchanged) |
| `findings_at_deny_fail_naming_the_total` | **repoint + rename, step 6b (R-S1-6), the only one of the three (R-S1-12)** → `findings_at_deny_fail_naming_the_combined_total`, Phase 5; fixture unchanged, `conform_status(Level::Deny, total)` for some `total` above zero, answering `Err(format!("{total} S1+S2 findings at conformance level deny"))` — `conform_status` is never given `s1_total`/`s2_total` separately, so it cannot itself prove the sum is right; that proof is `combined_total`'s own new validator, below | `FindingsAtDenyFailNamingTheCombinedTotal` |
| `a_line_of_neither_kind_is_ignored` | **edit, twice over this document's own history, one row (A-6, second predictive review merges what were two rows)** — its own embedded `LID-DUMP\tCLAIM\t...` fixture line widened once already, to 5+ fields, under change B's own `>= 5` guard (R2's own example: at 3 fields it was silently *not* a claim line's fixture any more); **this document's own step 6b (R-S1-7)** widens it again, to 8+ fields after `CLAIM`, so it still parses as a good line under `claim_row_in`'s new `rest.len() >= 8` guard — this second edit is **outside phase-check 5's own red set**: `ALineOfNeitherKindIsIgnored`'s own claim and behaviour are unchanged, so nothing about this test is red *at Phase 5* for this reason (it is nonetheless collaterally red between Phase 3 and Phase 7 for the unrelated reason the "Collateral reddening" paragraph, Phases below, already names) — but the test itself must be **green again by Phase 7**, once `claim_row_in`'s widened body is implemented, or its embedded fixture line silently stops demonstrating "a good `CLAIM` line survives among ignored malformed ones" the moment the guard is widened out from under it | `ALineOfNeitherKindIsIgnored` (unchanged) |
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

**New validators (S1, step 6b), with no predecessor test**, written at Phase 5
against the S1 claims tables above and none other — the full fifty-one
(R-S1-1 through R-S1-14, round-3 PO correction, correct the fourth review's own thirty-eight, above),
listed in the same order as the "Claims: new" table: `TheDenyThresholdCountsS1AndS2FindingsTogether`,
`ANegatedClaimHasNoS1Line`, `AFreeVerbHasNoS1Line`, `ABindingGapAnswersNothingToBind`,
`ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies`,
`ASkippedClaimProducesNoS1Lines`, `TheNothingToBindLineNamesTheClaimVerbatim`,
`ANothingToBindGateProducesExactlyOneUnmatchableLine`,
`ATemplatedVerbsOwnTemplatesMakeS1Applicable`,
`ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind`, `ATemplateWithBothFieldsPresentHasNoBindingGap`,
`AMarkIsStrippedBeforeTakingTheLastSegment`,
`AFieldWithNoMarkIsUnchangedBeforeTakingItsLastSegment`,
`AMarkedFieldAnswersTheTextAfterTheMark`,
`AnObjectPlaceholderBecomesTheBoundObjectsLastSegment`,
`AnOwnerPlaceholderBecomesTheBoundOwnersLastSegment`, `ANoWrittenReturnIsReadAsUnit`,
`ASelfReturnSubstitutesTheSignaturesOwner`, `AnOwnerlessSignaturesReturnIsUnchanged`,
`OnlyTheWholeIdentifierSelfIsReplaced`,
`AParseFailureOnEitherSideIsUnmatchable`, `AParsedPairIsMatchedStructurally`,
`AParsedPairThatDoesNotStructurallyMatchIsNoMatch`, `AnInferredTemplateMatchesAnyActualType`,
`MatchingPathsCompareTheirLastSegmentAndArguments`, `DifferingLastSegmentIdentifiersNeverMatch`,
`TheGenericArgumentPositionDispatchesOnPathArguments`,
`AngleBracketedArgumentsExtractOnlyTypeArguments`, `UnequalGenericArgumentCountsNeverMatch`,
`EqualCountGenericArgumentsMatchPairwise`, `MatchingTuplesCompareTheirElementsPairwiseIncludingUnit`,
`MismatchedTupleArityNeverMatches`,
`AReferenceMatchesOnlyWithTheSameMutability`, `MatchingReferencesPeelToTheirInnerTypes`,
`UnhandledTypeShapesCompareByDerivedEquality`, `AMatchOutranksAnUnmatchableTemplateWhichOutranksNoMatch`,
`AJoinedSignatureThatMatchesIsNoS1Finding`, `AJoinedSignatureThatDoesNotMatchIsAnS1Finding`,
`AnUnmatchableJoinedSignatureIsReportedNeverAFinding`, `AnS1FindingNamesTheClaimAndImplementerVerbatim`,
`AnS1UnmatchableLineNamesTheClaimAndImplementerVerbatim`, `AnUnjoinableEdgeGivesS1NothingToCheck`,
`EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding`, `ANonCitingEdgeContributesNoS1Line`,
`EveryCitingEdgeIsCheckedNotOnlyTheFirst`,
`CombiningKeepsEachDistinctUnjoinableLineOnce`,
`PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines`,
`AFreeVerbsOwnTemplatesMakeS1Inapplicable`,
`ATemplateWithItsNeededFieldPresentIsNotABindingGap`,
`AWholeIdentifierSelfIsReplacedByTheOwner`, `DifferingTypeShapesNeverMatch`.
**R-S1-13 (second predictive review) closes README `:876`'s own previously
unclaimed guarantee** — the three new validators above are fixtured exactly:
two citing `NoMatch` edges give two findings (`EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding`,
also disproving a "first edge only" wrong body); a `NoMatch` edge that does
not cite the claim gives none (`ANonCitingEdgeContributesNoS1Line`, also
disproving a "no `cites_claim` filter" wrong body); a citing `Match` edge
beside a citing `NoMatch` edge gives exactly one finding
(`EveryCitingEdgeIsCheckedNotOnlyTheFirst`, also disproving a "dedupe
findings" wrong body that would conflate or drop distinct findings). This
fixture composition is what `claim_lines`'s own Per-validator entry (below)
specifies as reaching `s1_lines_for_signature`, `merge_s1_lines` and
`s1_applies_lines` together.
**R-S1-14 (second predictive review) adds the four missing-direction
validators, each direct on the function whose own mutant it must kill** —
`a_free_verbs_own_templates_make_s1_inapplicable` (`s1_applies` given empty
or `["*"]` templates, answering `false`, beside the existing `true`-direction
fixture — together, `s1_applies`'s own `!(..)` boolean cannot be inverted
or hard-coded either way without one of the two failing);
`a_template_with_its_needed_field_present_is_not_a_binding_gap`
(`template_needs_absent_field` given a template naming `{object}`/`{owner}`
while that field is present, answering `false`, beside
`ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind`'s own `true`);
`a_whole_identifier_self_is_replaced_by_the_owner` (`self_substituted` given
a written return where `Self` appears as a whole token, answering the
owner-substituted text, beside `OnlyTheWholeIdentifierSelfIsReplaced`'s own
negative, `SelfDestruct`-shaped fixture); `differing_type_shapes_never_match`
(`type_matches` given a template and an actual of two different `syn::Type`
variants, neither `_`, answering `false`, beside
`AnInferredTemplateMatchesAnyActualType`'s own `true`-direction `Infer`
fixture). Each pairs with an existing validator already in this table to
give the function it is cited on both a `true`-producing and a
`false`-producing fixture, closing the "one direction only" gap check 12's
own mutation testing would otherwise leave open on that function.
**Mutant-kill table (R-S1-14's own final demand): every new or changed S1
function, its cited claim(s), and which validator kills which mutant.** Built
by walking the Shape table above function by function, against the mutants
cargo-mutants 27.1.0 generates. "D" = the function's return replaced by a value
of its type: `Default::default()` for a type it does not recognise (unviable
for `S1Gate`, `TemplateVerdict` and `PerClaimLines`, none deriving `Default`),
and otherwise per type — "T"/"F" = `true`/`false` for a `bool`, `0`/`1` for a
`usize`, `String::new()`/`"xyzzy".into()` for a `String`, `""`/`"xyzzy"` for a
`&str`, `None`/`Some(..)` for an `Option`, `vec![]`/`vec![..]` for a `Vec`, and
for a tuple every combination of its elements' replacements (27 for three
`Vec<String>`s); a replacement identical to the body is never generated. "OF" =
an operator flip (`==`↔`!=`, `&&`↔`||`, `>=`→`<`, `+`→`-`/`*`) or a deleted
`!`. "guard" = a match guard replaced by `true` and by `false`. "arm" = one arm
deleted from a match that has a `_` arm; a guarded arm and the `_` arm are
never deleted. No constant-variant, `.min()`, field-swap or dropped-statement
mutant is generated; where a row names such a wrong body, it records a fixture
that refuses it, not a mutant check 12 runs. A function with **no claim of its
own** has no traced plan: check 12 runs its mutants against every validator of
every claim implemented in `conformance/mod.rs` (the module fallback,
`mapping.rs:44-53`), named here as "via module fallback."

| Function | Cited claim(s) | Mutants covered |
|---|---|---|
| `combined_total` | `TheDenyThresholdCountsS1AndS2FindingsTogether` | D (`(3,0)` → `3`, not `0`); OF on `+` (`(2,3)` → `5`, not `-1`/wrap or `6`) |
| `conform_status` | `FindingsAtWarnNeverFailTheRun`, `FindingsAtDenyWithZeroTotalAnswerOk`, `FindingsAtDenyFailNamingTheCombinedTotal` | always-`Err` (Warn/zero-Deny fixtures need `Ok`); always-`Ok` (nonzero-Deny fixture needs `Err`); wrong-wording (nonzero-Deny's own exact-string assertion) |
| `s1_applicability` | `ANegatedClaimHasNoS1Line`, `AFreeVerbHasNoS1Line`, `ABindingGapAnswersNothingToBind`, `ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies` | D unviable (`S1Gate` has no `Default`); OF: the deleted `!` before `s1_applies`, killed by the `Applies` and `NothingToBind` fixtures. Beyond that `!`, check 12 gives no evidence: the four fixtures (`Skip`×2 reasons/`NothingToBind`/`Applies`) are the only guard on the gate's order |
| `s1_applies` | `ATemplatedVerbsOwnTemplatesMakeS1Applicable` (T), `AFreeVerbsOwnTemplatesMakeS1Inapplicable` (F) | T, F |
| `template_needs_absent_field` | `ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind` (T), `ATemplateWithItsNeededFieldPresentIsNotABindingGap` (F) | T, F |
| `s1_binding_gap` | `ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind` (T, via `.any()`), `ATemplateWithBothFieldsPresentHasNoBindingGap` (F) | T, F |
| `s1_nothing_to_bind_text` | `TheNothingToBindLineNamesTheClaimVerbatim` | wrong-wording (exact-string assertion) |
| `unmarked` | `AFieldWithNoMarkIsUnchangedBeforeTakingItsLastSegment` (S5, no-mark), `AMarkedFieldAnswersTheTextAfterTheMark` (round-3 PO correction, direct, marked) | "always strip" caught by the no-mark fixture; "never strip" caught by the marked fixture (`"variant@crate::a::B"` → `"crate::a::B"`) — both directions now directly cited on `unmarked` itself |
| `bound_field` | `AMarkIsStrippedBeforeTakingTheLastSegment`, two fixtures (round-3 PO correction) | "stop at `unmarked`, skip `last_segment`" caught by `"variant@crate::a::B"` → `"B"`; "skip `unmarked` entirely" caught by `"variant@B"` → `"B"` (`last_segment("variant@B")` is `"variant@B"` unchanged, no `::` to split on) — the two fixtures together close both directions, neither alone sufficient (Behaviour, above) |
| `bound_template` | `AnObjectPlaceholderBecomesTheBoundObjectsLastSegment`, `AnOwnerPlaceholderBecomesTheBoundOwnersLastSegment` | swapped-placeholder and dropped-`.replace` mutants, both killed by the shared `object ≠ owner` fixture (R-S1-3) |
| `normalized_owner` | `AnOwnersWhitespaceAndGenericsAreStrippedBeforeComparing` (R7, pre-existing, re-verified as a new caller's dependency) | already-landed coverage, unaffected by this document |
| `self_substituted` | `AWholeIdentifierSelfIsReplacedByTheOwner` (T-shaped), `OnlyTheWholeIdentifierSelfIsReplaced` (F-shaped, `SelfDestruct`) | D (`String::new()`, `"xyzzy".into()`); OF in the boundary closure (deleted `!`, `\|\|`→`&&`, `==`→`!=`) and on `word == "Self"`; each killed by the whole-token fixtures (`Box<Self>` → `Box<Session>`) or the longer-identifier ones (`Self_`, `SelfRef`) |
| `owner_matched_returns` | `ASelfReturnSubstitutesTheSignaturesOwner`, `AnOwnerlessSignaturesReturnIsUnchanged` | the `Some`/`Some` arm vs. the fallback arm, one fixture each |
| `template_matches` | `ANoWrittenReturnIsReadAsUnit`, `AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace` (Amendment 2026-09-25, arrow-whitespace, adds the second) | D only, unviable (`TemplateVerdict` has no `Default`); no other mutant is generated, so the four-fixture validator is the only guard on the `None` → `"()"` default, and `an_arrow_with_no_following_space_answers_the_same_verdict_as_one_with_a_space` is the only guard on the arrow strip |
| `parsed_verdict` | `AParseFailureOnEitherSideIsUnmatchable`, `AParsedPairIsMatchedStructurally`, `AParsedPairThatDoesNotStructurallyMatchIsNoMatch` (round-3 PO correction: each validator calls `parsed_verdict` directly, not only through `template_matches`) | D unviable; guard → `true` (killed by the `NoMatch` fixture) and → `false` (killed by the `Match` fixture); arm: deleting `(Some(_), Some(_))` (killed by the `NoMatch` fixture), the guarded first arm never being deleted. One direct fixture per arm: an unparseable template and an unparseable actual (both giving `Unmatchable`); a parsed, `type_matches`-accepted pair (`Match`); a parsed, `type_matches`-refused pair (`NoMatch`) |
| `matching_verdict`/`nomatch_verdict`/`unmatchable_verdict` | via module fallback (`parsed_verdict`) | D only, unviable (`TemplateVerdict` has no `Default`) |
| `always_matches` | via module fallback (`type_matches`'s `Infer` arm) | T is never generated, being the body already; F killed by `AnInferredTemplateMatchesAnyActualType`'s validator under the module fallback |
| `last_path_segment` | via module fallback (`path_matches`) | `.last().unwrap()`, no claim; relies on `path_matches`'s own fixture reaching a real multi-segment path |
| `angle_bracketed_types` | `AngleBracketedArgumentsExtractOnlyTypeArguments` (finding 2) | a mutant returning empty/all-args instead of type-args-only |
| `generic_arguments` | `TheGenericArgumentPositionDispatchesOnPathArguments` (finding 2) | dispatch-arm coverage (`AngleBracketed`/`Parenthesized`/`None`) |
| `type_matches` | `AnInferredTemplateMatchesAnyActualType` (T, `Infer`), `DifferingTypeShapesNeverMatch` (F, mismatched variants); **also actor for** `MatchingPathsCompareTheirLastSegmentAndArguments`, `UnhandledTypeShapesCompareByDerivedEquality` (R-S1-14a) | T (`Infer`), F (mismatched variants); arm: deleting `Infer` (killed by the `Infer` validator), `Path` (killed by `MatchingPathsCompareTheirLastSegmentAndArguments`'s validator), `Tuple` and `Reference` (each killed by that same validator's fixtures whose generic arguments match only structurally: `Result<(Session, _), _>` against `Result<(Session, Error), Error>`, and `Option<&_>` against `Option<&Session>`); the `Path`/fallback arms' own T-direction is re-killed via `path_matches`/`token_equal` below (R-S1-14b) |
| `path_matches` | `MatchingPathsCompareTheirLastSegmentAndArguments` (re-cited, R-S1-14b), `DifferingLastSegmentIdentifiersNeverMatch` (R-S1-5a) | T, F |
| `arguments_match` | `UnequalGenericArgumentCountsNeverMatch`, `EqualCountGenericArgumentsMatchPairwise` | F (count mismatch), T (pairwise match); OF on the count `==` and on the `&&` before the pairwise fold, each killed because every fixture pair agrees wherever both hold an argument |
| `tuple_matches` | `MatchingTuplesCompareTheirElementsPairwiseIncludingUnit` (T), `MismatchedTupleArityNeverMatches` (F, R-S1-5a) | T, F |
| `reference_matches` | `AReferenceMatchesOnlyWithTheSameMutability` (F), `MatchingReferencesPeelToTheirInnerTypes` (T) | T, F; OF on the mutability comparison (finding 7's own guard) |
| `token_equal` | `UnhandledTypeShapesCompareByDerivedEquality` (re-cited, R-S1-14b) | OF on `==`→`!=` (the one fixture asserts genuine equality on a non-trivial `syn::Type` pair) |
| `s1_verdict` | `AMatchOutranksAnUnmatchableTemplateWhichOutranksNoMatch` (finding 4) | D only, unviable (`TemplateVerdict` has no `Default`): check 12 gives no evidence here. The `.max()` order is guarded by the validator alone, which tries each template pair in both orders, so a `.min()`, first-template or last-template body fails one fixture each |
| `s1_finding_text`/`s1_unmatchable_text` | `AnS1FindingNamesTheClaimAndImplementerVerbatim`, `AnS1UnmatchableLineNamesTheClaimAndImplementerVerbatim` | wrong-wording, each its own exact-string assertion |
| `empty_s1_lines` | none (equivalent-mutant, R-S1-5c) | 26 tuple replacements run under the module fallback, and `ASkippedClaimProducesNoS1Lines`'s validator alone kills each (0 survivors at the gate); the 27th, `(vec![], vec![], vec![])`, is textually the body, so cargo-mutants 27.1.0 never generates it — measured both with and without the `.cargo/mutants.toml` entry naming it (26 listed either way), so the entry excluded nothing. **Overruled 2026-09-24 (R-S1-18):** the owner removed the entry from `.cargo/mutants.toml` on that evidence; a guard against a mutant cargo-mutants never generates has nothing to guard |
| `nothing_to_bind_lines`/`s1_finding_lines`/`s1_unmatchable_lines`/`unjoinable_s1_lines` | via module fallback (`s1_lines_for_verdict`/`s1_lines_for_edge`'s own claims) | 27 tuple replacements each, killed by the exact-tuple assertions of the validators of `s1_lines_for_verdict`, `s1_lines_for` and `s1_lines_for_edge`; no claim of their own by design (one claim, one deciding leaf) |
| `s1_lines_for_verdict` | `AJoinedSignatureThatMatchesIsNoS1Finding`, `AJoinedSignatureThatDoesNotMatchIsAnS1Finding`, `AnUnmatchableJoinedSignatureIsReportedNeverAFinding` (all re-cited, R-S1-1) | 27 tuple replacements, each killed because the three fixtures need three different tuples; the match is exhaustive (no `_` arm), so no arm is deleted |
| `s1_lines_for_signature` | via module fallback (composes `s1_verdict`/`s1_lines_for_verdict`, no claim of its own) | 27 tuple replacements, killed under the module fallback by the per-edge fixtures of `s1_applies_lines` and `claim_lines`, which reach it |
| `s1_lines_for_edge` | `AnUnjoinableEdgeGivesS1NothingToCheck` | the unjoinable branch only; the joinable branch relies on `s1_lines_for_signature`'s own (indirect) coverage |
| `merge_s1_lines` | none ("states no fact beyond what `Vec::extend` already means") | 27 tuple replacements, killed under the module fallback by the multi-edge fixtures (R-S1-13); a dropped `.extend()` is not a generated mutant, only a wrong body those fixtures refuse |
| `s1_applies_lines` | `EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding`, `ANonCitingEdgeContributesNoS1Line`, `EveryCitingEdgeIsCheckedNotOnlyTheFirst` (R-S1-13) | "first edge only" (multi-edge fixture); "no `cites_claim` filter" (non-citing-edge fixture); "dedupe findings" (mixed `Match`+`NoMatch` fixture) |
| `s1_lines_for` | `ASkippedClaimProducesNoS1Lines`, `ANothingToBindGateProducesExactlyOneUnmatchableLine`, plus `s1_applies_lines`'s own three (re-cited, R-S1-14b) | 27 tuple replacements, killed because the `Skip`, `NothingToBind` and `Applies` fixtures need different tuples; the match over `S1Gate` is exhaustive, so no arm is deleted |
| `claim_lines` | `PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines` (R-S1-4) | D only, unviable (`PerClaimLines` has no `Default`): check 12 gives no evidence here; the two composition fixtures are the only guard against a list landing in the wrong field or the unjoinable lists combined the wrong way round |

**Both gaps this table's own first draft surfaced are now closed (round-3 PO
correction).** `unmarked` and `parsed_verdict` are not pre-existing,
already-landed functions this review declined to re-audit — both are new
code this same amendment (step 6b) introduces; neither exists in `mod.rs` on
main today, and neither is on any phase-check's own path today, so check
12's mutant plan runs against them for the first time only once Phase 7
lands this slice's own leaves. `unmarked` now carries its own direct,
marked-input claim (`AMarkedFieldAnswersTheTextAfterTheMark`) beside its
existing no-mark one, closing its own "never strip" direction on the
function itself, not through a caller. `bound_field`'s own validator now
carries both fixtures (`"variant@crate::a::B"` and `"variant@B"`), each
catching the wrong body the other cannot. `parsed_verdict`'s own three
already-existing claims are now fixtured to call it directly, one arm each,
rather than relying on whatever `template_matches`'s own single fixture
happened to reach. None of the three functions has an open mutant-kill gap
left in this table.

**R-S1-1 deletes ten of the fourth review's own claims outright** (Claims:
new, above, lists them by name) — no validator is ever written for
`S1FallsBackWhenNoActor` or its nine siblings; they never reached this
table. Every fixture for the applicability gates (`ANegatedClaimHasNoS1Line`,
`AFreeVerbHasNoS1Line`, `ABindingGapAnswersNothingToBind`) and for every
`false`/no-line direction added at R-S1-5(a) (`ATemplateWithBothFieldsPresentHasNoBindingGap`,
`DifferingLastSegmentIdentifiersNeverMatch`, `MismatchedTupleArityNeverMatches`) is a
negative fixture by construction — each proves a "no"/"false" rule, the same
discipline "negative fixtures are planned for every 'no line' rule" already
governs `AnEmptyActorHasNoS2OpLine`/`AnEmptySubjectHasNoS2NounLine`.
**A new validator for `combined_total`'s own claim** (R-S1-6) —
`the_deny_threshold_counts_s1_and_s2_findings_together`, named for
`TheDenyThresholdCountsS1AndS2FindingsTogether` as check 14 requires — calls
`combined_total` directly with
three fixtures: `(3, 0) == 3` (S1 alone drives it, proving the sum is not
secretly `s2_total` alone), `(0, 5) == 5`, and `(2, 3) == 5`; `conform_status`'s
own three validators (above) never vary `s1_total`/`s2_total` separately,
since `conform_status` is never given them separately.
**A new validator for `PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines`'s
own claim** (R-S1-4) — `per_claim_lines_composes_s1_and_s2_findings_with_their_deduped_unjoinable_lines`
— is the same fixture R-S1-13 specifies: a claim with three citing edges,
two joining a `NoMatch` signature and one joining a `Match` signature,
reaches `claim_lines` → `s1_lines_for` → `s1_applies_lines` →
(`s1_lines_for_edge` → `s1_lines_for_signature` → `s1_verdict`) once per
edge → `merge_s1_lines` folding the three results together, asserting
`PerClaimLines.s1` carries exactly the two `NoMatch` findings (by
implementer name, in edge order) and no third or duplicate — the one
fixture in this document that exercises `s1_lines_for_signature`,
`merge_s1_lines` and `s1_applies_lines` together, end to end, rather than
each in isolation.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| SPLIT: S1 is a second change | This slice ships `run`, config, dump/parse, the crate-scope filter, the join, S2, `conform_status` — no `syn` dependency **at the time this row was written**; S1 (the `syn::Type` matcher) is `lld/conformance--s1`, its design kept compacted in Deferred item 1 | One slice for both checks, as originally drafted | A third review counted ~42 claims across the original draft — roughly twice a typical slice's size — and found the risk concentrated in one place: Phase 5's red run and check 12's mutant plan both scale with the claim count, and the recursive `syn` structural matcher is the riskiest part of the whole document to get right the first time. Splitting it out leaves this slice at ~30 claims, close to a typical slice's size, with S1's own change free to be reviewed and gated on its own. **Discharged, step 6b, above:** this same document later absorbs S1 as an amendment rather than a separate slice (the SPLIT was about sequencing risk during the three-role migration, not a permanent crate boundary), and `syn` gains its `extra-traits` feature in `cargo-lid-rs/Cargo.toml` there (Decision, "`syn`'s `extra-traits` feature," below) — `quote` is **not** added (R-S1-10; stale "`syn`/`quote` are added" corrected here, A-9, second predictive review) — so "no `syn` dependency" is a fact about this row's own moment, not about the conformance slice as this document leaves it. |
| Every 3+-way decision is a flow dispatcher, not a copied `shape_report` leaf | Each such function's arms pass only a value the match already bound, or that binding's own `.into()` (`Foreign<'a, T>`'s own `From<&'a T>`, Behaviour, above, for `type_matches`/`generic_arguments`, the two dispatchers over a foreign type's own variants) — never a fresh `Foreign(x)` construction — making it flow and rule-A-exempt | Mirror `shape_report::level_of`/`table_of` verbatim; two private narrowing traits (`TypeShape`/`PathArgumentsShape`) that match the same variant a second time and `.unwrap()` the answer — a second narrowing hides the branch from F2/F3 rather than satisfying it | `cargo-lid-rs/docs/intent/shape.md:98-104` already lists both as Rule A findings today — copying their shape imports a pre-existing defect into a slice whose baseline is 0. `.into()` on a bound path is a zero-argument method call; a fresh `Foreign(x)` constructor call is not. |
| How a dispatching arm hands a bound foreign value on, 2026-09-29 | The arm binds the inner node in its own pattern and passes `inner.into()`, through `Foreign`'s `From<&'a T>`. | A match guard that re-narrows with `.as_object().unwrap()`; per-type narrowing methods that re-match the variant the arm already matched, with the arm `.unwrap()`ing their answer. | A zero-argument method call on a path is an admitted F3 argument, and a constructor call such as `Foreign(inner)` is not. A guard hides a branch from F2 and F3. A narrowing method duplicates the arm's own decision and adds a panic path the arm has already ruled out. |
| `run`'s body binds the intermediate `project` first | `no_arguments(args)?; let project = Project::load()?; report(&project)` | `shape_report::run`'s own `no_arguments(args)?; report(&Project::load()?)` | The latter's argument is a reference to a call, not a path — `is_admitted_argument` rejects it, F3 fails, and it is *already* an unmarked Rule B finding in HEAD's `shape.md:304`. This is the crux this document resolves with evidence, not assumption. |
| Config readers take domain types (`Foreign<'_, Value>`), not `&str` | `level_spelled(spelled: Foreign<'_, Value>)`, `table_of(node: Option<Foreign<'_, Value>>)` | Extract `&str`/pattern-matched primitives before calling | Making these flow (to escape rule A's arity check) makes rule V apply to them; `&str` is denied, `Foreign<'_, Value>` is not — the fix is the parameter type, not the control flow. |
| The join key | `(file, function)`, rebased against the **workspace** root | Fold in `Signature.owner`; parse `Edge.item`'s module path; rebase against a manifest directory | `Edge.item` carries no `impl` qualifier at all (`expand.rs:475-478`); `Edge.file` (`file!()`) is workspace-root-relative, confirmed by `shape_report::report`'s own rebasing and its `"app/src/lib.rs"` fixtures. |
| Zero/multiple join matches | Reported in a separate `unjoinable` list, no finding, no guess | Skip silently; pick the first match | Silence hides an unverifiable citation; guessing among several signatures is the "parse Rust source to resolve a name" constraint 2 forbids. |
| S2 scope and meaning | Per claim; satisfied by an implementer's own function name equalling the trigger, or the noun in a parameter | Per implementer, matching S1's own scope (README's literal text); noun-only | **Superseded 2026-09-24 (step 5, change B)** — see "S2-op and S2-noun scope and meaning," below; kept for the record. The worked example checks the trigger once per claim (`:1541-1544`) — README's own scope. The function-name disjunct is added because this workspace's own claims name function triggers (`lid-rs-shape/src/spec.rs:144`), a divergence for tenet 1 (Deferred). |
| `ClaimRow` carries only `name`/`trigger` | `verb` and the template fields are read from the line's own tokens but not stored | Parse and store all four fields now, fixing the full `CLAIM` line format as this slice's own claim | **Superseded 2026-09-24 (step 5, change B)** — see "`ClaimRow` drops `trigger` for `actor`/`subject`," below; kept for the record. Nothing here reads `verb` or a template — an unread struct field fails `-D warnings`' dead-code lint the moment it exists. Fixing the full line format is S1's own claim to make, made against the fields S1 actually consumes, not guessed at here. |
| A second `level_of`/`table_of`/`rebased`, not shared ones | `conformance` owns small private copies | Extract shared `Project` helpers | `shape_report` "carries its own `Config`" (PO ruling 1) precisely so no phase touches another slice's module; three-to-five-line duplicates are cheaper than the coupling — Deferred once a third caller wants the shape. |
| One capture, parsed twice | `IMPL` and `CLAIM` lines both parsed from one run this slice makes itself | Call `mutants::dump_registry` for edges, a second run for claims | `dump_registry`'s `Registry` never carries `CLAIM` data; reusing it needs a second run anyway, so parsing both kinds from the one run already needed duplicates only the trivial five-field split, not a subprocess. |
| The crate-prefix filter is its own pure leaf (`owned_by_crate`), tested on synthetic names | A named function with its own claim, called from both `ClaimRow.name` and `ImplEdge.spec` filtering | Leave the `.starts_with(&format!(...))` check inline at each call site | An inline check has no name a claim can cite and no unit a validator can call without a real dump; a synthetic-name test is cheap and exact, and the boundary bug it guards (a differently-named crate sharing a prefix) is exactly the kind a real dump may never happen to exercise. |
| The crate-prefix heuristic, not the metadata field | `crate_module_prefix` replaces `-` with `_` | Expose the lib target's real `cargo metadata` name (confirmed present: `"cargo_lid_rs"`) through a new `Project`/`Crate` door | The field exists in `cargo metadata`'s JSON but no door this slice can reach without widening `project.rs`, outside this slice's path policy. Correct today; wrong under an explicit `[lib] name` — Deferred. |
| `aliases` is deferred, not read | `Config` carries `level` alone | Read and apply `aliases` now | Applying an alias means re-running the structural match against the alias's own written text — a second matching pass this document has not designed. README calls the false positive "loud, not silent" and acceptable at `warn`. |
| Per-slice levels are deferred | One workspace-wide `level` | Build `.conformance.slices` now | `shape.slices` needed a committed per-crate document with real counts first. **Amended 2026-09-25 (counts-doc):** this slice now ships that committed document (Amendment 2026-09-25, below) — what remains deferred is narrowing the *level column itself* to vary per slice; every row still carries the one workspace-wide level (Design, "The count table," counts-doc, below), so there is still no ramp to narrow, only a document now committed for the later `phase`-slice change (Deferred item 9) to ratchet against. |
| The committed ratchet document is out of scope | `conform` prints and exits; no `conformance.md` is written | Ship it now, mirroring `shape.md` | A real, known cost: README says a `warn` level is only a ramp if a count is committed. `shape_report` staged the identical choice across two changes; combining a rendering/writing subsystem with the S1/S2 matching logic risks "is this one slice?" **Superseded 2026-09-25 (counts-doc):** the staging this row chose is exactly `shape_report`'s own two-change split, followed to its second half now — `conform` writes `conformance.md` (Amendment 2026-09-25, below), the ratchet gate step that reads it back stays a separate, later `phase`-slice change (Owner decision 2026-09-24, Q4 = A), so the "is this one slice?" risk this row named is answered the same way `shape_report`'s own was: no. |
| No stable sort order, yet | Crate-walk, then per-claim order | Reuse `shape_report::key_of`'s total order | **Superseded 2026-09-25 (counts-doc):** a document now exists, and its finding lines must be byte-stable across builds — this row's own reason for deferring a sort no longer holds. `finding_lines_section`/`uncounted_lines_section` each sort the `Vec<String>` of already-formatted lines directly (Design, "Determinism," counts-doc, above), not a decomposed `key_of`-style key: a conform line is fully formatted text by the time either function sees it, so sorting the text is a total order in one line, and reuses no field set `Outcome`'s own flat `Vec<String>` does not already carry. |
| The conformance count table has one Findings column, not separate S1/S2 columns | Findings is S1's findings plus S2's, together, per slice — exactly `combined_total`'s own sum, folded per slice rather than only crate-wide | A four-column table, Slice, Level, S1 and S2 counted separately, as Deferred item 15 (pre-counts-doc) sketched | A combined column lets the later `phase`-slice change reuse `shape_counts_by_slice`/`shape_slice_rows`/`shape_finding_count` and the comparator `free_mark_rises` (`cargo-lid-rs/src/phase/mod.rs` ~1886-2007) unchanged — those functions read a three-cell row (slice, level, count) and know nothing of S1/S2 as separate counts. A second column would need a second parser and a comparator that refuses a rise in either column independently, for a distinction this ratchet does not need: a slice's own S1 finding and its own S2 finding are both regressions the same way (PO ruling 1). |
| `claim_slice` reads a claim's own module segment from its **name** directly, with no `prefix` parameter and no separate helper beside it, then resolves that segment through `layout::slice_owning`, never through a second, `SPEC`-line-based join | `claim_slice(project: &Project, crate_root: &Path, claim: &ClaimRow) -> Option<String>` reads `claim.name.split("::").nth(1)` for the segment right after the crate name, then asks `layout::slice_owning(project, crate_root, &crate_root.join("src").join(segment))` what slice owns that candidate directory — `lid_rs::lid_rs_macros::spec::…` resolves, through the companion key `candidate_directory`/`owner_of_candidate` already read, to `lid-rs-macros`; `lid_rs::claim::spec::…` to `claim`; `lid_rs_shape::spec::…` (segment `spec`, no slice of that name) falls back to the crate-root slice `lid-rs-shape`. **No `prefix` re-check (R-A5, review round 4):** every claim reaching attribution has already passed `owned_by_crate(&claim.name, &prefix)` (`mod.rs:1157`) before `outcome_of` ever builds its own `per_claim`; a crate's own module prefix (`crate_module_prefix`) holds no `::`, so the module segment is reliably the name's own *second* `::`-separated component regardless — re-deriving or re-checking the prefix inside `claim_slice` would be a second copy of `owned_by_crate`'s own rule, a second place it can go stale. That redundancy, not anything about classification, is why the parameter is dropped. | (1) Read the claim's own `SPEC`-line file, widening `parse_dump_lines`/`ClaimRow` (this document's own second draft, B2, review round 2); (2) use the module segment's own literal spelling directly as the slice name, with no `layout` resolution at all (this document's own first draft); (3) a two-function split, `claim_module_segment(name: &str, prefix: &str) -> Option<&str>` beside `claim_slice`, each taking a `prefix: &str` parameter (this document's own round-3 text, superseded by R-A5); within that split, a raw `?`-chain, `name.strip_prefix(prefix)?.strip_prefix("::")?.split("::").next()`, and that chain's own `.map_or` form (round-3's text; a `let rest = name.strip_prefix(prefix)?.strip_prefix("::")?;` binding, then `Some` of `rest.split_once("::")` mapped, on the present case, to its own first element, and on the absent case, to `rest` itself) | **Superseded 2026-09-25 (B2′, review round 3, replacing B2; folded and re-superseded by R-A5, review round 4, dropping the `prefix` parameter and the two-function split).** The `SPEC`-line join (round-3's rejected (1)) widens `parse_dump_lines`, which is precisely what makes the gated claim `ALineOfNeitherKindIsIgnored` false and breaks its validator `a_line_of_neither_kind_is_ignored` (review N1a — its own fixture already carries a `SPEC` line as one of the "ignored" kinds); dropping that citation to fix it would leave an unmatched S2-op finding inside `conformance` itself instead (N1c). The literal-spelling form (round-3's rejected (2)) is rejected for the reason B2 itself gave: it named the companion case `lid_rs_macros` (underscored), not `lid-rs-macros`. Neither touches `parse_dump_lines`/`claim_row_of`/`ClaimRow` — `ALineOfNeitherKindIsIgnored` and its validator stay untouched and true throughout. **R-A5's own two rejected forms (round-3's split, above) are withdrawn — round 5, advisory 4: redundancy is the reason, not the rule-V measurement below, which is recorded as an observation beside it, not as the cause.** The two-function split, taking its own `prefix` parameter, is withdrawn because every claim reaching attribution has already passed `owned_by_crate(&claim.name, &prefix)`; re-deriving or re-checking that same prefix inside attribution is a second copy of `owned_by_crate`'s own rule, a second place it can go stale (R-A5, "The design," above). **Observed, not the reason:** the raw `?`-chain form of that split also classified as **flow**, with a denied `&str` parameter (rule V) — `lid-rs-shape/src/rule.rs:120-127`'s own `fails_f3`, via `statement_calls`/`arguments_of`, reads only a call's own `.args`, documented never to descend into a method call's own receiver expression (`arguments_of`'s own doc comment, `rule.rs:183-187`: "The receiver a method call is written on is no argument of it"); the two `"::"` literals inside `.strip_prefix("::")`'s own receiver chain are invisible to F3's admission check on the outermost call, so the chain **satisfies F1-F6 by accident**, classified flow by a classifier gap rather than by anything the chain genuinely does (Deferred item 20, below, routes this observation to the shape slice: a classifier reading this slice does not work around it and does not fix it). The `.map_or` form was this document's own round-3 answer to that measurement, but it was adopted *after*, and *because of*, it — exactly the reasoning the standing "No classifier-steering" ruling forbids, regardless of the idiom's own precedent elsewhere in this document (`last_segment`'s identical `.map_or` shape). Both are withdrawn along with their own `prefix` parameter and the two-function split itself, for redundancy first. **The plain, prefix-free, single-function form was measured first, on its own, and needed no construct-picking at all:** `dispatch_arity: 0`, `first_failed: Some(3)` — a reference to `layout::slice_owning`'s own nested `.join().join()` call chain, its third argument, is no admitted F3 form, the same `resolved_actor`/`crate_rooted_actor` shape this document already established — leaf, zero shape findings, skeleton and real body alike (Shape, "Phases (counts-doc)," below). The one remaining exit this function can never reach for an owned claim — a name with no second `::`-segment at all — is not left unclaimed: claim 9 (`AClaimAttributedToNoSliceFoldsIntoTheNoSliceCount`, Phase 2, below) is widened to cover it, folding into `(no slice)` the same as a segment `layout::slice_owning` cannot resolve. |
| The document lists unjoinable and unmatchable lines too, under their own `## Not counted` heading | `conform`'s own stdout already prints all four kinds of line; a document a reader trusts to explain a slice's own count should not be a strictly smaller source of truth than the run that generated it | List only the counted S1/S2 lines, leaving unjoinable/unmatchable to stdout alone | Owner ruling 5 leaves this open. A reader auditing a low or zero count for a slice needs to see whether an unjoinable or unmatchable claim explains it without re-running `conform` by hand; the heading keeps the two kinds visibly apart from what the ratchet actually counts, so a future reader is never tempted to add an uncounted line into the count. |
| `outcome_of` keeps its own name, its own signature and its own `.cargo/mutants.toml` exemption, unchanged; only its pure flatten is extracted, as `outcome_from` | `outcome_of`'s own local `per_claim` **widens in body only**, from today's `Vec<PerClaimLines>` (`cargo-lid-rs/src/conformance/mod.rs:1155`, the lines alone, no claim beside them) to `Vec<(ClaimRow, PerClaimLines)>` (each claim paired with its own lines, so attribution can read its name) — a change to `outcome_of`'s own **body**, not its signature — `ShapeAgrees` audits a row's first cell against the function's *current declared source*, never its body (round 5, advisory 6: this citation corrected to the row that actually states that rule — Decision, "`conform_status`'s own signature is never widened," below). Its own trailing struct literal is replaced by one call, `outcome_from(project, &crate_.root, &per_claim)` (R-A5: no `prefix` argument), which builds the widened `Outcome` (Amendment 2026-09-25, "N2," below — round 6, item 7: was "above") and, inside itself, calls the new `slice_counts_from` to fill `Outcome`'s own fifth field — `outcome_of` itself never calls `slice_counts_from` directly, and it hands `per_claim` to exactly one callee, `outcome_from`, never to a second one alongside it | Rename `outcome_of` to `per_claim_of`, adding a new `outcome_of` beside it (this document's own first draft); add a second, parallel `dump`/`parse_dump_lines`/`claim_lines` pass just for attribution, leaving the old `outcome_of` untouched; widen `outcome_of`'s own return type to a pair (this document's own round-3 text, superseded by N2) | **Superseded 2026-09-25 (B5, then N2, review round 3).** `outcome_of` already carries a `.cargo/mutants.toml` exemption keyed on its own literal name (`'conformance/mod\.rs.*\boutcome_of\b'`, matching any mutant inside a function still named `outcome_of`, regardless of its body); renaming it to `per_claim_of` would move every mutant inside it out from under that exemption, unclaimed and unexempted, a check 12 regression B5 forbids trading for a cleaner name. A second, parallel dump pass would shell out to `dump` twice per crate for one `cargo lid-rs conform` run, doubling its own subprocess cost, to avoid touching a function that carries no claim of its own (Decision, "One claim, one deciding leaf") and so cannot be made "wrong" by the refactor in any sense check 12 or a `#[validates]` test could observe. Widening `outcome_of`'s own return type (this row's own round-3 text) is rejected by N2 (below): `ShapeAgrees` matches a `## Shape` row's first cell against the function's *current* declared source, and a Phase-1 row stating a widened `outcome_of` was measured to fail `lld-check` outright. `outcome_from` (and `slice_counts_from`, its own callee) were measured shape-clean (Shape, "Phases (counts-doc)," below) before being adopted; `outcome_of`'s own signature is unchanged, and nothing calls it `per_claim_of` anywhere in this document. |
| `document_path`/`write_document`/`spelled` are this slice's own copies, not `shape_report`'s reused | Each is two to six lines, `shape_report::document_path`/`write_document`/`spelled` already exist and do the identical thing for a different filename | Make `shape_report`'s three `pub(crate)` and call them from `conformance` with the conformance path/level passed in | `Level`/`Config`/`table_of`/`level_of` are already independently duplicated between `shape_report` and `conformance` (this slice's own `Level` row, Shape, above, already reads "Not `shape_report::Level`") — the two slices are gated independently, and importing a cross-slice dependency for two lines of `std::fs` each couples their own Phase 7s together for no behaviour either would otherwise share differently. |
| Crate scope (walk and filter fields) | Every library member via `shape_report::crates_of`, reused unchanged; `ClaimRow.name` and `ImplEdge.spec` filtered by `owned_by_crate` | Reimplement the walk; filter `.item` instead of `.spec` | `crates_of` already carries `ThePopulationIsEveryLibraryMemberAtItsManifestDirectory` — reused, no new claim. `.item` is the *citing* function's own path, not the cited claim's `NAME`; filtering it would scope by the wrong crate on every cross-crate implementation. |
| Visibility: everything private except `run`, and, **added 2026-09-25 (counts-doc, N4)**, `document_path`; and, **added 2026-09-25 (phase-slice, conform-ratchet)**, `report` as `pub(crate)` | `run` is `pub` and flow (see the crux); `document_path` is `pub` and `#[leaf]` (Design, "Where," counts-doc, below); `report` is `pub(crate)`, not `pub` — the least visibility that reaches `phase::mod.rs`, no `#[leaf]` needed since it stays out of this crate's own public surface; every other item is private | Mark every public leaf `#[leaf]`, mirroring `shape_report`'s wide `pub` surface; keep `document_path` private too, since nothing in this crate calls it outside `write_document`. For `report`: `run(&[])`, unwidened — rejected because `run` calls `Project::load()` (`conformance/mod.rs:1394-1398`), which resolves a project from the process's own current directory, so no validator in `phase`'s own fixture-based tests can point it at a fixture without mutating the test process's own cwd; under `cargo test` it would dump this workspace's own real members and rewrite their tracked `conformance.md` files. `pub`, unwidened — rejected as wider than any caller needs: `phase::mod.rs` is the only caller outside this module, and `phase` and `conformance` are both modules of the one `cargo-lid-rs` crate, not separate crates linked by any dependency, so `pub(crate)` already reaches it | `shape_report`'s `pub` surface exists because other modules call into it (`phase::mod.rs` calls `shape_report::document_path`); nothing outside this module calls anything but `run` today. `document_path` is the one exception: the later `phase`-slice change passes it to `policy::library_member_documents` (A8) the identical way `shape_report::document_path` is already passed there — a real cross-slice caller this document can name in advance, not a speculative widening. `report` is the second: the same `phase`-slice change's `Step::Conform` arm calls `report(project)` directly, passing the project `run_step` already holds, rather than `run(&[])`, so that arm's own claim can be validated against a fixture (`cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-25 (conform-ratchet)," Decisions: "Why `report` is `pub(crate)`, not `run(&[])`"). Private costs nothing a claim needs otherwise — `cargo doc --document-private-items` (already in the gate) resolves a claim's doc-link to a private item, and `#[cfg(test)]` validators live inside the module regardless. |
| No classifier-steering | A construct is chosen for what the code naturally does; a genuinely-flow function whose signature carries a denied primitive is fixed by a domain type, by taking the value it was extracted from, or by naming the decision out as its own flow dispatcher — never by an atypical construct (manual slicing over `strip_prefix`, an unneeded guard, a bare-path arm in place of a real call) picked because of how the shape pass would read it | An earlier draft's `stripped_arrow` (hand-sliced instead of `strip_prefix`, to force a non-call arm) and its framing of a since-removed `template_matches`/`verdict_of` as "deliberately" left as leaves | Choosing a construct because of its effect on classification is evading rule V, not satisfying it — the same class as suppressing a lint (PO ruling). `join_outcome`, `outcome_satisfies`, `s2_noun_finding_line` (**amended 2026-09-24, step 5, change B** — was `s2_finding_line`), above, are this slice's own corrected shapes; S1's own change (Deferred item 1) inherits the same rule for `type_matches`/`parsed_verdict`. |
| One claim, one deciding leaf; a pure composition cites none | `config_of`, `dump`, `outcome_of`, `report` carry no claim of their own — the leaf→claims list simply has no entry for them | Let a composing function restate or summarize the claims of the leaves it calls | A restated claim is a second place the same fact can go stale, and `UnvalidatedSpecsFailTheGraphCheck` (Phase 7) refuses a claim with no possible validator outright — a subprocess call or a pure composition over already-claimed leaves has neither a unit to validate it nor a fact of its own to state. |
| Measuring the subprocess composition | `dump`, `outcome_of` and `report` are exempted from check 12 in `.cargo/mutants.toml`'s `exclude_re` | Cite them anyway, accepting they have no possible validator; mock the subprocess to unit-test `dump`; rely on check 12's module/full-suite fallback for a mutant inside them, same as any untraced code (`mapping.rs::plan_for_mutant`'s own fallback) | A claim `UnvalidatedSpecsFailTheGraphCheck` (Phase 7) refuses outright is worse than no claim, and a real `cargo test` subprocess in a unit test is slow and fragile — the same tradeoff `mutants::dump_registry` already makes uncontested in this codebase. The fallback was expected to cover a mutant inside them the way it covers other untraced code, but the gate disproved it: job `6029f0a` left four survivors across the three functions — `dump` runs a real subprocess no in-process test reaches, and `outcome_of`/`report` compose only over `dump` and over leaves already claimed and validated elsewhere, so neither holds a branch a module or full-suite run exercises differently. **Added 2026-09-25 (phase-slice, conform-ratchet):** `report` cites no claim of its own, so check 12's module fallback (`mapping.rs::plan_for_mutant`, `mapping.rs:48-53`) runs only `conformance`'s own module tests against a mutant inside it, selecting by which specs are cited inside `conformance/mod.rs` — and none of those tests calls `report`: inside `conformance`, its only caller is `run` (`conformance/mod.rs:1397`). The exemption is written as an `exclude_re`, not `#[mutants::skip]`, for the same reason `coach::read_line`'s is (`cargo-lid-rs/src/coach/lld.md` § Decisions & Alternatives, "Measuring the terminal read"): the attribute needs the `mutants` crate in `[dependencies]`, which tenet 3 refuses while a constrained option works. |
| `empty_table`'s equivalent mutant | Exempted from check 12 in `.cargo/mutants.toml`'s `exclude_re` | Inline `Ok(Map::new())` into `table_of`'s `None` arm, deleting `empty_table` | Its only mutant, `Ok(Default::default())`, is equivalent — `Map::default()` is `Map::new()` — so no test can ever distinguish the two; the survivor names nothing a claim could state. Inlining removes the function but not the problem: `Ok(Map::new())`'s own argument to `Ok` is the call `Map::new()`, not a bound value, and a call is not an admitted argument (`is_admitted_argument`, `lid-rs-shape/src/rule.rs:201-212`) — `table_of`'s `None` arm would stop being admitted, `table_of` would lose flow status, and its existing three arms would trip rule A as a leaf. |
| **(R-S1-5c) `empty_s1_lines`'s equivalent mutant, same precedent as `empty_table`; R-S1-18 overruled 2026-09-24** | The mutant is genuinely equivalent, the same fact `empty_table`'s own row establishes — but no `.cargo/mutants.toml` exemption is needed to say so. A `.cargo/mutants.toml` `exclude_re` entry naming it — the exact pattern `'conformance/mod\.rs.*\bempty_s1_lines\b.* with \(vec!\[\], vec!\[\], vec!\[\]\)$'`, narrower than `empty_table`'s own `'conformance/mod\.rs.*\bempty_table\b'` — was landed as a **PO hand commit before Phase 7** (`af4f752`, `.cargo/mutants.toml` being outside this document's own edit path); measured at Phase 7 and again on 2026-09-24, `cargo mutants --list` names 26 `empty_s1_lines` mutants whether the entry is present or removed, so the entry excluded nothing — cargo-mutants 27.1.0 never generates a mutant textually identical to the body it replaces, with or without a pattern naming it. The owner overruled R-S1-18 on that evidence and the entry was removed | Inline `(Vec::new(), Vec::new(), Vec::new())` into `s1_lines_for_verdict`'s `Match` arm and `s1_lines_for`'s `Skip` arm (and the `.fold` seed in `s1_applies_lines`), deleting `empty_s1_lines` entirely; or keep the now-removed `exclude_re` entry in place as a defensive guard against some future respelling of the body | **Measured, not assumed:** a scratch copy of the verified S1 fixture (`s1verify`) with `empty_s1_lines()` inlined at all three call sites was run through the real `lid_rs_shape::classify`/`check` — `s1_lines_for_verdict` and `s1_lines_for` both flip from `flow: true` to `flow: false` (a tuple literal of three calls is not itself "a single call," failing F2's own admission test, the identical shape `empty_table`'s own inlining would have broken), and both then trip `RuleA { .. "routing among 3 kinds as a leaf under F2" }` — a leaf whose `dispatch_arity` (3) meets `dispatch_arms` (3), so inlining stays rejected. `empty_s1_lines`'s mutants are the 27 combinations of `vec![]`/`vec![String::new()]`/`vec!["xyzzy".into()]` across its three `Vec`s; exactly one, `(vec![], vec![], vec![])`, equals its body — genuinely equivalent, unkillable by any fixture — and the other 26 run under the module fallback, where `ASkippedClaimProducesNoS1Lines`'s validator kills each; the survivor names nothing a claim could state, the same finding `empty_table`'s own row already established for the identical shape. The fixture was restored to its own verified zero-finding baseline (`classify()`: 0, `check()`: 0) immediately after this test. Keeping the entry as a defensive guard is rejected too: it never once caused cargo-mutants to skip a mutant it would otherwise have generated — the 26/26 listing is identical with the entry in place and gone — so it excluded nothing today and would have needed rewriting the day the body's own text changed anyway. |
| Edges are filtered to a claim's own citing edges before joining or matching | `cites_claim(edge: &ImplEdge, claim: &ClaimRow) -> bool` (`edge.spec == claim.name`); `s2_noun_fallback` (**amended 2026-09-24, step 5, change B** — was `s2_finding_for`) filters `edges` through it before calling `join_for`/`join_outcome` for that claim; **`s2_op_join` (amended again, PO-1 fix)** filters `edges` through it into `citing` before searching for a match or deciding `in_crate`, in place of an earlier draft that searched `edges` unfiltered | Filter or group edges by claim inside `outcome_of` | `outcome_of` carries no claim of its own (Decision, "One claim, one deciding leaf") — deciding which edges belong to which claim there would be a decision with nowhere to record it. `s2_noun_fallback` and `s2_op_join` are each already the per-claim decision's own home, so `cites_claim` is that decision's own leaf, citable and validatable, exactly where the join or match it gates lives — a Phase 2 review found `s2_finding_for`'s join running unfiltered, joining any implementer to any claim, and a later review of this document found `s2_op_join`'s own match running unfiltered the same way (Behaviour, "Fatal defect found and fixed," above) before either reached a human's own read. |
| `signature_of` has no caller in this slice | Deleted; `lld/conformance--s1`'s own change (Deferred item 1) adds it back beside `s1_findings`, its first real consumer | Route `outcome_satisfies` through it instead of matching `JoinOutcome` directly | Nothing here calls it — an unread signature extractor is exactly the dead-code shape `-D warnings` refuses. Rerouting `outcome_satisfies` through it would reshape a leaf that is already correct and settled, purely to manufacture the extractor a caller — solving the wrong problem. |
| **(step 5, change B)** S2-op and S2-noun scope and meaning | Two independent checks sharing one total: S2-op matches the actor, by exact path, against the claim's own citing edges (whichever crate each lies in); S2-noun reads the subject against the actor's own joined signature, falling back to every citing edge's joined signature only where the claim names no actor | Keep one combined check reading `trigger`; score S2-noun against every citing edge even when an actor is named; match against every edge in the crate rather than the claim's own citing edges (the fatal defect found and fixed, above) | README `:872` states the split by name (S2-op/S2-noun) and states S2-noun's own scope as "the actor's parameter or receiver types... not reached through `self`" — reading every implementer once an actor exists would silently widen the check past what the claim's own actor commits to. A claim's own citing edges, not the crate's whole population, is what "the actor... cite the claim" (S2-op's own finding text) can honestly mean. |
| `ClaimRow` drops `trigger` for `actor`/`subject` | `ClaimRow { name, actor, subject }`; `claim_row_in`'s guard widens to `rest.len() >= 5` | Keep `trigger` alongside the new fields; leave the guard at `rest.len() >= 3` | Nothing left in this slice reads `trigger` once S2-op/S2-noun replace the old search — an unread field fails `-D warnings`. The widened guard rejects a line shorter than five fields outright (a pre-change-A `CLAIM` line with **no** template at all is four fields, `name`/`verb`/`trigger` plus nothing, and is genuinely too short); **it does not, and cannot, distinguish a pre-change-A line carrying exactly two templates** — also five fields (`name`, `verb`, `trigger`, and two templates) — from a change-A-shaped line at the field-count level alone (Decision, "A cross-version dump is out of scope," below, is why this is not fixed here). **Amended 2026-09-24 (change C, below):** `trigger` is gone from the line entirely and the guard reads `rest.len() >= 7` — the ruling stands: `ClaimRow` still stores no `trigger` field, only the guard and the field indices move. |
| A cross-version dump is out of scope | `claim_row_in` reads `rest[3]`/`rest[4]` as `actor`/`subject` on any line of five or more fields, trusting that a five-field line is change-A-shaped | Disambiguate a pre-change-A five-field line from a change-A one by some further rule (e.g. requiring a `fn@`/`derive@`/`macro@`/`method@` prefix on `rest[3]`, absent from a raw template) | `conform` ships inside `cargo-lid-rs`, built from the same workspace commit as every crate whose dump it reads (`lid-rs`, `cargo-lid-rs`, `lid-rs-shape`, `lid-rs-pipeline` are workspace members, not independently versioned or installed) — a dump line pre-dating change A can only be produced by a binary older than this workspace's own `Cargo.lock`, which `conform` never runs against. The two-template-and-five-field case is real and is not caught, but it is unreachable on any dump this tool will ever actually read; disambiguating it anyway would be solving a problem this workspace's own single-version architecture already forecloses, at the cost of a rule this document would then owe a claim and a fixture for. **Amended 2026-09-24 (change C, below):** `rest[2]`/`rest[3]` read `actor`/`subject` now, not `rest[3]`/`rest[4]`, once the guard narrows to seven — the ruling stands: a line of seven or more fields is still trusted to be change-C-shaped without further disambiguation. A pre-change-C line (eight or more fields, still carrying a `trigger`) now passes `rest.len() >= 7` too and is misread one position late — out of scope for the identical reason: `conform` never runs against a dump older than its own `Cargo.lock`. That reason holds only for `cargo run -q -p cargo-lid-rs -- conform`, built fresh from the same tree it reads; the installed `cargo lid-rs conform` can lag behind a workspace that has already landed this change (root `CLAUDE.md`'s own gate section: "The hooks run the installed `cargo-lid-rs`, not the working tree"), so `cargo install --path cargo-lid-rs --locked` must precede any post-landing use of the installed form — the "same workspace commit" premise above is a fact about the source tree the fresh `cargo run` form reads, not about whichever binary a prior `cargo install` last produced. |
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
| **(step 6b, REVERSED by R-S1-10/A2, predictive review) `syn`'s `extra-traits` feature is enabled** | `cargo-lid-rs/Cargo.toml` gains `syn = { workspace = true, features = ["extra-traits"] }` alone — a PO hand commit before Phase 2 (Phases, below); `token_equal` compares `template == actual` directly via `syn::Type`'s own derived `PartialEq` (Behaviour, above); every `syn` AST type this document touches (`Type`, `TypePath`, `TypeTuple`, `GenericArgument`, `PathArguments`) gains `Debug` and `PartialEq` workspace-wide, usable in every S1 skeleton's own `todo!("fn: {p:?}")` panic message (Layer-0 skeleton constraint — a named parameter needs `{:?}`) and in every fixture's `assert_eq!` against a `syn` value; `quote` is **not** added to `cargo-lid-rs/Cargo.toml` — nothing left renders tokens | This document's own prior decision (below this row's own history): `token_equal`'s fallback comparison renders both sides via `quote::ToTokens`/`to_token_stream().to_string()` and compares the two strings, `extra-traits` left off | **Measured, not assumed, in both directions (parked finding 6, then reopened at the fifth predictive review).** The tree measurement is unchanged: a scratch `cargo tree` with `syn = { version = "2", features = ["full"] }` and one with `features = ["full", "extra-traits"]` lock the identical four packages (`syn`, `proc-macro2`, `quote`, `unicode-ident`) — no new crate either way, since `quote` is already `syn`'s own unconditional dependency. A clean `cargo build --release` of each scratch crate measured `extra-traits`'s own cost: 3.02s wall / 14.08s user without it, 3.29s / 15.35s with — roughly 9% more compile time for `syn` itself, paid once but by every crate that depends on it (`lid-rs-shape`, `lid-rs-macros`, `cargo-lid-rs`, feature-unified workspace-wide). The PO's own ruling (R-S1-10/A2) reverses tenet 3's prior reading of that same number: tenet 3 ranks the constrained option first only *until evidence shows it insufficient*, and the quote-rendered workaround turned out to buy only `token_equal`'s own one residual fallback arm, at the cost of a second, hand-rolled notion of equality (a rendered token string) that answers a subtly different question from `syn`'s own field-by-field structural `PartialEq` — while leaving every other `syn`-typed skeleton and fixture in this document without `Debug`/`PartialEq` at all, a cost the original measurement never weighed because it looked only at `token_equal`'s own one call site. Weighed against the whole document's own use of `syn`, not one function's, 9% once is cheaper than a second equality notion plus every skeleton's own missing `{:?}`. |
| **(step 6b) S1 reuses `join_for`/`join_outcome`, not a shared value — SETTLED, reading A accepted** | `s1_lines_for_edge` (R-S1-1 rename of `s1_via_actor`) calls `join_for(edge, signatures, root)`/`join_outcome(..)` again, over an edge S2-noun may already have joined (its actor's own, where one exists) — `claim_lines` no longer calls `s2_op_join` at all (R-S1-1: S1 reads nothing S2-op computed, so this half of the original finding no longer applies) | Widen `s2_noun_via_actor`/`s2_noun_fallback`/`s2_lines_for`'s own, already-gated signatures to accept a precomputed `JoinOutcome`/`ActorJoin`, so the join is computed exactly once per claim | The PO's own brief reads "the same join S2-noun reads (do not join twice)." Read as *the same landed function, not a second matching mechanism* (**reading A** — accepted by the PO, closing what this row previously flagged as open), this is satisfied by construction: `join_for`/`join_outcome` are pure, so calling each again on the identical input reproduces the identical output — no divergent second implementation, constraint 2's own concern. The rejected alternative (**reading B** — the same in-memory value, computed once) would mean rewording already-main-landed claims (`AnUnjoinableActorEdgeReportsOnlyTheUnjoinableLine`, the two `s2_noun_fallback` claims) whose own sentences describe what each function is *given* — a parameter-shape change substantial enough to need the rename-and-alias treatment this document holds every other landed-claim change to, for a benefit (skipping one cheap, pure re-scan of one edge's own join) with no correctness difference. The accepted cost — Behaviour, above, "Combining S1's own unjoinable lines" — is a byte-identical unjoinable line computed twice for a claim whose actor's own edge both S1 and S2-noun happen to join, which `combine_unjoinable` (finding 1, resolved) folds into one. |
| **(step 6b) S1's "nothing to bind" is claim-level, computed once, never per implementer** | `s1_applicability` answers `S1Gate::NothingToBind` before any edge is read; the claim contributes exactly one such line, never one per citing implementer | Fold the binding gap into `s1_lines_for_signature`'s own per-implementer dispatch, alongside `Match`/`NoMatch`/`Unmatchable` | The gap is a fact about the claim's own `object`/`owner` fields and its verb's own templates — it does not vary across implementers, so checking it once, before the per-edge walk even starts, is both cheaper and honest about what varies and what does not; checking it per implementer would print the identical line once per citing edge for no claim that needs the repetition. |
| **(step 6b) The test helper `claim(name, actor, subject)` is not widened** | A second helper is added for S1's own fixtures (name settled at Phase 3, A-9 second predictive review corrects this row's own stale "Phase 2" — a test helper lives in `mod.rs`, which Phase 2 never touches, only `spec.rs` does; Phases, below, is the authoritative statement), needing `object`/`owner`/`negated`/`templates`; every existing `claim(..)` call site is untouched | Widen `claim` itself to seven arguments, touching every one of its existing callers in the same Phase 3 commit, mirroring change B's own treatment of the identical helper (parked finding 3) | Change B's own widening (`name`/`trigger` → `name`/`actor`/`subject`) touched every caller because *every* existing test needed to supply the third field meaningfully or not at all — there was no reading under which most callers could ignore it. Here, S1's own four new fields are meaningless to every existing S2-only fixture; forcing eleven-plus call sites to spell four defaulted arguments they do not test buys nothing and risks a silent copy-paste of the wrong default into a test that does care. A second, S1-scoped helper keeps every existing caller's own diff to zero. |
| **(step 6b) S1's own guard is not classifier-steering (finding 7)** | `parsed_verdict`'s guarded arm (`(Some(t), Some(a)) if type_matches(&t, &a) => matching_verdict()`) is the plain, idiomatic way to write "two arms differing only by a runtime predicate over already-bound values" | An `if`/`else` written inside the arm's own body instead, so no guard is used at all | A guard costs nothing under F2 (`syn::Arm::guard` is never inspected), but that is a fact about the checker, not the reason this document picks a guard here — the alternative (a block-bodied arm) would itself fail F2 outright for an unrelated reason (a block is not a single call), so avoiding a guard here would not even reach a different, "more honest" leaf classification, only a less idiomatic one. The "No classifier-steering" decision (above) is unaffected: nothing here was chosen *for* its effect on classification. |
| **(step 6b) The parked draft's six review findings, resolved** | See the table in the final report accompanying this document's own Phase 1 commit, and inline above at each finding's own citation (1: `combine_unjoinable`; 2: `generic_arguments`/`angle_bracketed_types`/`arguments_match`; 3: uniform `todo!()` + a second test helper; 4: `.max()` claimed on `s1_verdict` alone (R-S1-1 removed the second, fallback-folding level this finding originally spoke of), the sum claimed on `combined_total` (R-S1-6, not `conform_status` itself); 6: this table's own `extra-traits` row (R-S1-10: since reversed to *enabled*); 7: `reference_matches`'s mutability check, this table's own guard row) | Re-deriving the parked draft's own shape and patching each finding onto it | The PARKED draft (`1ef0231`) predates the three-role model; its own `{object}`/`{owner}` → `_` reading is the design flaw its own review caught, not a bug to patch — every other finding is inherited by this document's *own*, independently-derived design only where the same shape recurs (found true of 1, 2, 4, 6, 7; findings 3 and 9 are process/consistency housekeeping, addressed by this document's own Phase plan and its own internal consistency rather than carried as design decisions). |
| **(step 6b) A cross-version dump is out of scope, extended to S1's own fields** | `claim_row_in`'s widened guard (`rest.len() >= 8`) rejects any pre-step-6a line outright — a change-B-shaped 5-field line (`name`/`verb`/`trigger`/`actor`/`subject`) is now "too short," the same rejection the field-count guard already gives a pre-change-A line | Disambiguate a genuinely 8-field pre-6a line (impossible under change A's own line shape, which trails only templates after `subject` at width 5) from a post-6a one | The reasoning is identical to the existing row of the same name: this workspace's `conform` never runs against a dump older than its own `Cargo.lock`, and no pre-6a `CLAIM` line is ever eight-or-more fields wide in the first place (change A's own trailing templates start at index 5, not a fixed `object`/`owner`/`negated` triple) — the ambiguity the original row raises for S2 does not even arise here. **Amended 2026-09-24 (change C, below):** the guard this row describes (`rest.len() >= 8`) narrows to `rest.len() >= 7`, `trigger` no longer occupying a field at all — the ruling stands: no post-change-C line is ever eight-or-more fields wide for a claim carrying zero templates. A pre-change-C line with zero templates is exactly eight fields wide (`name`/`verb`/`trigger`/`actor`/`subject`/`object`/`owner`/`negated`) and now passes `rest.len() >= 7` too, misread one position late for the same reason "A cross-version dump is out of scope," above, already accepts for the five-or-more-field case — including its own installed-binary caveat. |
| **(step 6b, REVERSED by R-S1-6, predictive review) `conform_status`'s own signature is never widened; `combined_total` carries the sum instead** | `conform_status(level: Level, total: usize) -> Result<(), ConformanceError>` — today's real, already-landed signature, completely untouched by this document; a new leaf, `combined_total(s1_total: usize, s2_total: usize) -> usize`, computes `s1_total + s2_total`, and `report`'s own call site passes `combined_total(..)`'s answer as `conform_status`'s single `total` argument. `TheDenyThresholdCountsS1AndS2FindingsTogether` is cited on `combined_total`, not `conform_status`; of `conform_status`'s own three claims, only `FindingsAtDenyFailNamingTheTotal` renames (R-S1-12, Decision above — the other two stay genuinely unchanged, since `conform_status` cannot observe "combined" and their own sentences never claimed it could) | Widen `conform_status` itself to `(level: Level, s1_total: usize, s2_total: usize)`, summing internally, as an earlier round of this document planned | The earlier plan's own Shape row could not state `conform_status`'s future 3-argument form without `ShapeAgrees` (`lld_review/mod.rs:994`, which matches a row's first cell against the function's *current* declared source) failing outright at Phase 1, since nothing has changed source yet — the row that patched around this (recorded, now superseded, in this row's own prior text) treated the symptom, not the design. Adding a new leaf instead removes the problem at its root: `conform_status` never changes arity at all, so no Shape row ever disagrees with today's real source, no existing `conform_status` call site or validator changes shape, and the sum itself becomes a small, independently-citable, independently-testable fact (`combined_total`'s own validator, R-S1-6, Per-validator table, above) rather than an untestable detail buried inside a function whose own claims are about the *threshold*, not the *arithmetic*. |
| **(R-S1-1, C1, REVERSES this document's own prior S1-R2 reading) S1 checks every citing edge of a claim, independently of S2-op; no actor/fallback split, no any-satisfies** | `s1_applies_lines` folds `s1_lines_for_edge` over **every** edge `cites_claim` selects for the claim (the identical population `s2_noun_fallback` already gathers, joined again via `join_for`/`join_outcome` for each) — each joined signature gets its own verdict and, for `NoMatch`, its own finding naming that implementer; `Unmatchable` gives an S1 line, never a finding; an unjoinable edge gives its own join line, never a finding; zero joinable implementers give no finding, by construction (no edge ever reaches `s1_verdict`) | This document's own prior design (S1-R2): read the actor's own matched edge (S2-op's `ActorJoin::Matched`) where an actor is named, falling back to "any citing edge satisfies" only where the claim names no actor, silent wherever S2-op matched no edge | README `:876`, "On S1's scope," is explicit: "Every implementer of a claim is checked, not just the entry point" — one finding per implementer, and a leaf returning `Option<_>` on a reject path must fire regardless of which implementer among several is the claim's own resolved actor. The prior design silently narrowed S1 to the actor's own single implementer (or, with none, to "does any implementer satisfy," which is the wrong shape for a check whose README text is "each implementer... must fire," not "at least one must"), and made S1 depend on `ActorJoin` — an S2-op-owned fact S1's own scope, read literally, never needed. This reading contradicted the spec outright (tenet 1); the correction deletes ten claims that existed only for the split (`S1FallsBackWhenNoActor` and nine siblings, Claims: new, above) with none having reached Phase 2. |
| **(R-S1-2, B2, wording corrected A-3) `combine_unjoinable`'s claim states its own body's exact composition** | "S2-noun's own lines, in S2-noun's own order, followed by each of S1's own lines that S2-noun's own do not already contain, in S1's own order, keeping any duplicate within either list as many times as it appears" (`CombiningKeepsEachDistinctUnjoinableLineOnce`, reworded) — **this document's own new behaviour** (A-3: `combine_unjoinable` is new code this document introduces; nothing on main does this dedupe today), kept unchanged from this document's own earliest draft of it; under R-S1-1 the order is now also observable through `claim_lines`, fixtured with an actor's own edge (from S2-noun) plus at least one other citing edge (from S1 alone) | Reword the claim more loosely (e.g. "the union of both lists, S2-noun's own lines first"), or change the dedup/order behaviour itself | Parked finding 1 forbade changing the *design* this document's own `combine_unjoinable` had already settled on — it does not forbid changing already-landed behaviour, since none exists to change (A-3): the finding it resolves was found in the PARKED, never-merged draft's own different, inline `outcome_of` dedupe, not in anything that reached main. Only this claim's own wording was ever in question, not its body. Stating the exact composition, rather than "the union," is what actually distinguishes a correct merge from one that drops a legitimate duplicate or reorders the two halves; R-S1-1's per-edge redesign gives this claim a fixture it did not have before (an actor's own edge cited by both S2-noun and S1, plus a second, S1-only citing edge), so the order is provable rather than merely asserted. |
| **(R-S1-3) `bound_template`'s own two placeholders are separately claimed, fixtured with `object ≠ owner`** | `AnObjectPlaceholderBecomesTheBoundObjectsLastSegment`/`AnOwnerPlaceholderBecomesTheBoundOwnersLastSegment`, each on `bound_template`, each fixtured against a claim whose `object` and `owner` differ and neither is `_` | One claim on `bound_template` as a whole ("binds both placeholders"), or a fixture sharing one value for both fields | A shared-value fixture cannot tell a swapped `.replace("{object}", ..)`/`.replace("{owner}", ..)` pair apart from a correct one — both produce the identical output when `object == owner`. Splitting into two claims, one per placeholder, each with its own `.replace` call as its own deciding leaf (Shape, above), and fixturing with distinct, non-`_` values for both fields is what actually forces a swap or a dropped `.replace` to fail — the exact gap the parked draft's own `{object}`/`{owner}` → `_` reading hid (this document's own opening finding, Behaviour, above). |
| **(R-S1-8) `TemplateVerdict`/`S1Gate` derive `Traceable`; external `syn` types are plain code spans, never links** | Both enums gain `#[derive(Traceable)]`, joining `ActorJoin`/`Join`, because a claim below links one of their own variants as its subject (`s1_lines_for_verdict`'s `verdict: TemplateVerdict` parameter, `s1_applicability`'s own `S1Gate` return); `syn::PathArguments`/`GenericArgument`/`Type` are named in claim sentences only as plain backticked code, never as a linked noun, matching `Signature`'s own R11 rule ("never linked... it is `lid_rs_shape`'s own type") | Leave `TemplateVerdict`/`S1Gate` un-derived, since neither carries any data a claim states directly; link `syn`'s own types as nouns since they are, structurally, plain enums/structs a `#[derive(Traceable)]` could mechanically accept | A claim whose subject is `TemplateVerdict::NoMatch` needs the *type* to be a workspace noun for the derive macro's own subject-resolution to have anything to point at — the same reason `ActorJoin`/`Join` already derive it (V1's own rule, restated and fixed at R-S1-8: "each linked type" means only this workspace's own `Traceable`-deriving nouns). `syn`'s own types are foreign — deriving a workspace-only trait on them is not even possible without a wrapper newtype this document has no other reason to introduce, and README's own controlled-claim language links only nouns this workspace declares; a `syn::Type` is vocabulary a claim's sentence uses, in backticks, the identical treatment `Signature` itself already gets (R11). |
| **(R-S1-12, second predictive review) `conform_status` keeps two of its three claims genuinely unchanged; only the third renames; its body still resets to `todo!()`** | `FindingsAtWarnNeverFailTheRun`/`FindingsAtDenyWithZeroTotalAnswerOk` get no rename and no alias, restored to "Claims: unchanged"; only `FindingsAtDenyFailNamingTheTotal` renames, to `FindingsAtDenyFailNamingTheCombinedTotal`; `conform_status`'s own **body**, not just changed functions' bodies, resets to `todo!()` at Phase 3 (uniform, S1 supersedes R5/V3) and is restored at Phase 7 with the new refusal wording, so the one renamed claim's validator is red for the right reason | This document's own prior text (step 6b, before this review): rename all three, since the run's own total is now "combined" | `conform_status` is given only an opaque `total: usize` — it cannot observe, and its own claims never claimed, *how* that number was produced. "Whatever ... total it is given" (`Warn`) and "an ... total of zero" (`Deny`, zero case) are true of any `total`, combined or not — renaming either is renaming a claim whose own truth value never changed, exactly the vacuous-rename R11 already forbids elsewhere in this document. Only the refusal's own *wording* — what the message calls the number — genuinely changes, and only `FindingsAtDenyFailNamingTheTotal` says anything about wording. Resetting the body to `todo!()` regardless of the rename question is a separate, uniform-convention fact (S1, supersedes R5/V3): a kept body would leave the renamed claim's own validator (`findings_at_deny_fail_naming_the_combined_total`) unable to prove red for the *right* reason (the new message), even though the two unchanged claims' own validators have no need to redden except by the same uniform convention's own collateral effect. |
| **(R-S1-9) A written `Self` return is substituted before matching, by whole-token string replacement, not a `syn::visit_mut` AST rewrite** | `owner_matched_returns`/`self_substituted` replace the identifier `Self` in the signature's own *written return string* with `normalized_owner`'s own answer, splitting on non-alphanumeric/`_` boundaries so only the whole token is replaced (`SelfDestruct` untouched) | Parse the written return into a `syn::Type`, walk it with `syn::visit_mut::VisitMut` replacing every `Type::Path` segment literally named `Self`, then re-render it | A `syn::visit_mut` rewrite needs the `visit-mut` `syn` feature (a second feature flag beyond `full`/`extra-traits`, not yet taken — a second escalation this finding does not need to make), a full parse-mutate-rerender round trip, and a `quote`-based re-rendering step this document's own R-S1-10 ruling just removed `token_equal`'s only other reason to need. `Signature.returns` is already a `String` (`lid-rs-shape/src/lib.rs`), not a `syn::Type` — `owner_matched_returns` operates on that string directly, string-in/string-out, exactly the shape `template_matches`/`s1_verdict` already expect downstream (they parse the *result* via `syn::parse_str`, not before). A whole-token boundary split is the same discipline `contains_noun`'s own word-splitting already uses elsewhere in this codebase for an identical "not a substring" requirement, so no new technique is introduced. |
| **(R-S1-4, missing row added second predictive review) `s1_applicability`'s own dispatch, `s1_lines_for`'s `Skip`/`NothingToBind` arms, `s1_nothing_to_bind_text`'s wording, and `claim_lines`'s composition each get their own claim** | Four own claims on `s1_applicability` (`ANegatedClaimHasNoS1Line`, `AFreeVerbHasNoS1Line`, `ABindingGapAnswersNothingToBind`, `ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies` — every arm of its own 4-way dispatch); `ASkippedClaimProducesNoS1Lines`/`ANothingToBindGateProducesExactlyOneUnmatchableLine` on `s1_lines_for` (which output list each gate lands in); `TheNothingToBindLineNamesTheClaimVerbatim` on `s1_nothing_to_bind_text` (its exact wording); `PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines` on `claim_lines` (its own composition) | Leave `s1_lines_for`'s `Skip`/`NothingToBind` arms uncited, relying on the `Applies` arm's own claims (below `s1_applies_lines`) to imply the other two arms do nothing; leave `s1_applicability`'s own dispatch unclaimed as "obviously" following from its inputs | A 4-way `match`/`if`-chain is four flow decisions, and "every branch is a decision; every decision must exist as a claim" (the dispatch/work rule) — an implied arm is exactly "a leaf with a branch in it... a requirement nobody wrote down." Without these four claims, check 12 has no validator to run against a mutant that, say, swaps `S1Gate::Skip` and `S1Gate::NothingToBind`, or drops the binding-gap check entirely; `s1_nothing_to_bind_text`'s own `format!` wording and `claim_lines`'s own field-by-field composition are each their own leaf-level fact for the identical reason. |
| **(R-S1-5a, missing row added second predictive review) The false direction is claimed directly, wherever only the true direction previously was** | `ATemplatedVerbsOwnTemplatesMakeS1Applicable` (`true`) gains `AFreeVerbsOwnTemplatesMakeS1Inapplicable`'s own sibling at the `s1_applies` level (R-S1-14, below, adds this one *directly* on the function; R-S1-5a's own four are the ones already present before this review); `ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind` (`true`) gains `ATemplateWithBothFieldsPresentHasNoBindingGap` (`false`) on `s1_binding_gap`; `AMatchingLastSegmentAndArgumentsSatisfiesAPath`-shaped `true` claim gains `DifferingLastSegmentIdentifiersNeverMatch` (`false`) on `path_matches`; a tuple `true` claim gains `MismatchedTupleArityNeverMatches` (`false`) on `tuple_matches` | Claim only the `true` direction of each boolean-returning leaf, relying on check 12's module-level fallback to catch an inverted or always-`true` body | A boolean leaf with only its `true` direction claimed lets an always-`true` closure body survive undetected — the fallback only catches a mutant untraced code entirely (Decision, "Measuring the subprocess composition," above), not a cited leaf whose own validator simply never exercises the `false` branch. Each of these four leaves already had a `true`-direction claim from the fourth review; R-S1-5a is the systematic sweep adding each one's missing `false`-direction sibling, one claim, one fixture, per leaf. |
| **(R-S1-7, missing row added second predictive review) `a_line_of_neither_kind_is_ignored`'s embedded fixture line widens with `claim_row_in`'s guard, outside phase-check 5's own red set** | The test's own embedded `CLAIM` fixture line widens from 5+ to 8+ fields after `CLAIM` so it still parses as a *good* line once `claim_row_in`'s guard widens to `rest.len() >= 8` (Per-validator table, above); `ALineOfNeitherKindIsIgnored`'s own claim and behaviour are unchanged by this edit, so **nothing about this test is red at Phase 5** — but it must be **green again by Phase 7**, once `claim_row_in`'s widened body is implemented, or the fixture line silently stops demonstrating "a good `CLAIM` line survives among ignored malformed ones" | Leave the fixture's embedded `CLAIM` line at its old, narrower width, letting it become a malformed (too-short) line once the guard widens — silently changing what the test demonstrates without any red/green signal marking the change | A field-count-only widening is not a behavioural change `ALineOfNeitherKindIsIgnored`'s own claim states anything about, so Phase 5 correctly does not redden it — but an untouched fixture literal would stop being the *good* line the test's own name promises, failing silently rather than loudly the moment `claim_row_in` reads real field positions again at Phase 7. Widening the fixture text alongside the guard is the only way the test keeps testing what its own name says it tests. |
| **(R-S1-11, missing row added second predictive review) Stale cross-references, counts and wording fixed in place, no design change** | Corrected in this document: pre-6a text describing S1 as "not yet landed"/"not run"/"pending" once S1's own design section already exists; `object`/`owner` "not on the \[dump\] line" once change A's own dump already carries them; a stale "no `syn` dependency" note in the SPLIT-slice row, superseded once `syn`'s `extra-traits` feature is taken (R-S1-10); the unchanged/renamed/new claim counts, recomputed exactly at each review round rather than left at a prior round's figures; the dump guard's own field-count wording, "10 or more fields" (8 after `CLAIM`, with the two S1 templates optional) — never "11 or more"; a stale test name surviving a prior rename | Re-derive each of these facts from scratch at every later review, rather than fixing the specific stale sentences a review actually found | These are accuracy defects in already-written prose, not new design — the same class of fix `An asserted lemma is a deleted check`/`Never quote truncated source into a brief` (workspace memory) warn against compounding by leaving uncorrected. Bundled under one review item because none of them changes what any function does, only what the document says it does; the corrected field-count wording ("10 … 8 after `CLAIM`") is restated again as its own row's own subject at A-9 below, since a second stale copy of "11-or-more" surfaced after this row's own first pass. |
| **(A-4, second predictive review) A trait's own default-bodied method reads `Self` as the trait's own name, not an implementing type's — accepted as harmless** | `owner_matched_returns` substitutes whatever `Signature.owner` holds for `Self`, unconditionally; for a trait's own default-bodied method (`lid-rs-shape/src/lib.rs:701`, "a trait's bodied method \[carries\] the trait's name"), that is the *trait's* own name, not any type that later implements it — `-> Self` on such a method reads as, e.g., `Session` where `Session` is the trait, not a concrete implementer | Exclude a trait-owned signature from S1 entirely with a new claim (`ATraitOwnedSelfReturnIsNeverSubstituted` or similar), treating the ambiguity as a defect to close | **Harmless, accepted as-is.** `owner_matched_returns` never distinguishes a trait's own name from an implementing type's — both are just `Signature.owner`, a `String` — so this is not a special case the code branches on; it is one more instance of the general rule already governing every other reading. The comparison this substitution feeds (`type_matches`/`path_matches`) can only ever answer `Match`/`NoMatch`/`Unmatchable` against whatever text was substituted — a trait name substituted in place of a type name simply compares against the wrong name and most often answers `NoMatch`, the safe failure direction (a missed match, never a false one); README's own worked example (`impl Session { fn open(..) -> Self }`) is an inherent `impl`, where `owner` genuinely is the type, so the worked example itself is unaffected. Excluding the trait case with a new claim would need `Signature` itself to record *which kind* of block it was read from beyond the owner string alone — a widening `lid-rs-shape` does not offer today (the same class of gap Decision "A `Self`-typed first parameter cannot be told apart from a genuine receiver," above, already declines to invent here) — for a benefit (suppressing a same-direction `NoMatch` that a real per-implementer trait default body would rarely even have a citing claim on) not worth that cost. |
| **(R-S1-13, second predictive review) Three claims close README `:876`'s own previously-unclaimed "every citing edge" guarantee** | `EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding`, `ANonCitingEdgeContributesNoS1Line`, `EveryCitingEdgeIsCheckedNotOnlyTheFirst`, all on `s1_applies_lines` (also re-cited on `s1_lines_for`, R-S1-14b) | Continue treating "every citing edge is checked" as fully covered by `AnUnjoinableEdgeGivesS1NothingToCheck` (the unjoinable-edge case alone) plus README's own prose, with no claim of its own on the general per-edge iteration | `AnUnjoinableEdgeGivesS1NothingToCheck` states only what happens to one *unjoinable* edge — it says nothing about a `NoMatch` edge producing its own finding, a non-citing edge producing none, or the fold not stopping at the first citing edge. Leaving these three facts unclaimed means check 12 has no validator to run against a "first edge only," "no `cites_claim` filter," or "dedupe findings" wrong body for `s1_applies_lines` — three genuinely different, separately-mutable defects with nothing to catch any of them. |
| **(R-S1-14, second predictive review) A claim is cited on its actor AND on every leaf whose mutants it must kill; every function gets both directions cited somewhere** | `MatchingPathsCompareTheirLastSegmentAndArguments`/`UnhandledTypeShapesCompareByDerivedEquality` are cited on `type_matches` (their own grammatical actor, the first `fn@` link their sentence names) *and* re-cited on `path_matches`/`token_equal` respectively (the leaf whose own mutants the claim must kill); `AFreeVerbsOwnTemplatesMakeS1Inapplicable` (on `s1_applies`), `ATemplateWithItsNeededFieldPresentIsNotABindingGap` (on `template_needs_absent_field`), `AWholeIdentifierSelfIsReplacedByTheOwner` (on `self_substituted`), and `DifferingTypeShapesNeverMatch` (on `type_matches`) each add the previously-uncited direction, direct on the function itself | Cite each claim on whichever single function reads most natural in isolation, accepting that a dispatcher's own callee leaf (e.g. `path_matches`) then has no cited claim of its own reachable through the dispatcher alone; leave a function's second (false, or default-returning) direction uncited wherever the fourth review had already claimed its first | A claim cited only on its grammatical actor, when that actor is a flow dispatcher, leaves the actual comparison leaf (`path_matches`/`token_equal`) with nothing check 12 runs against its own mutants — S2-op's own consistency check also independently requires a claim's citation to include its actor, so a claim whose sentence is about `type_matches` but is cited only on `path_matches` would itself fail S2-op on this slice's own dump. Citing on both closes both requirements without inventing a second claim that restates the same fact under a different name. The four single-direction additions close the mirror gap R-S1-5a already closed for four *other* leaves: a function with only one direction claimed lets check 12's mutation testing pass a body that always returns that direction's own answer. |
| **(R-S1-15, second predictive review) A claim's subject must name a type among its actor's own parameter types — never a return-only type** | `ASkippedClaimProducesNoS1Lines`/`ANothingToBindGateProducesExactlyOneUnmatchableLine` reword their own subject from `S1Gate::Skip`/`S1Gate::NothingToBind` (an enum `s1_applicability` only ever *returns*, never a bound parameter of `s1_lines_for`, the claims' own actor) to `ClaimRow` (a genuine parameter of `s1_lines_for`), phrased "a claim that `s1_applicability` answers `S1Gate::Skip`/`S1Gate::NothingToBind` for" — the `S1Gate` variant demoted to a plain code span in the response clause, where this rule does not apply | Leave `S1Gate::Skip`/`S1Gate::NothingToBind` linked in the When/subject clause, since `S1Gate` is a genuine workspace noun (`#[derive(Traceable)]`, R-S1-8) and the sentence reads naturally that way | A claim's subject is read against its actor's own bound parameter or receiver types (README `:872`'s own S2-noun scope, the identical rule this document already applies to every other claim); `S1Gate` is never a parameter of any function that could cite these two claims — only `s1_applicability`'s own *return* type — so linking it in subject position states a fact this slice's own S2-noun check could never itself verify, on any citing edge, ever. The rule does not bar `S1Gate` from appearing later in the same sentence as a plain code span (the response/object clause is unconstrained by this rule), which is exactly where both reworded sentences now put it. |
| **(R-S1-16, second predictive review) Advisory documentation fixes, and the `wildcard_enum_match_arm` clippy fact** | A-2 (PO ruling 2 marked superseded, lld:165-170), A-3 (`combine_unjoinable` is new code, not landed, this table's own row above and Behaviour, above), A-5 through A-11 (aggregate counts, one row for `a_line_of_neither_kind_is_ignored`, `claim_lines`'s own uniform `todo!()`, the `exclude_re` landing sequence, the "10 … 8 after `CLAIM`" wording sweep, `lld-check` named among the Phase 3 exit checks, the `AMarkIsStripped…` fixture's own `@`-before-`::` shape) fixed at each one's own location below, not repeated here; root `Cargo.toml:39` sets `clippy::wildcard_enum_match_arm = "deny"` workspace-wide | Leave each advisory item as a marginal note without a governing rule, or re-litigate the wildcard-match rule at every `syn`-enum `match` in this document | `wildcard_enum_match_arm = "deny"` is why every `match` over a `syn` enum in this document (`TemplateVerdict`, `S1Gate`, `syn::Type`'s own variants) must spell every variant, never a trailing `_ =>` catch-all — a lint already firing workspace-wide, not a convention this document invents; naming it once, here, is the single governing fact every such `match` above relies on rather than re-arguing per call site. The advisory items are individually small enough that a dedicated row each would restate its own fix rather than add a rejected alternative or new evidence — they are documentation-accuracy corrections, the same class R-S1-11 already bundles under one row, above. |
| **(change C) Both claims are renamed a further time, not reworded in place** | `AClaimLineParsesItsNameRolesObjectOwnerAndNegation` becomes `AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb`; `AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationIsIgnored` becomes `AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored` | Reword each claim's own sentence in place, dropping `trigger` and changing "eight" to "seven" without a new identifier | Both are gated at `0773d5a`; each validator's own `assert_eq!` compares parsed `ClaimRow`s field-for-field, or (the too-short validator) counts fields directly, never a byte-exact line, and the guard's own boundary case (a seven-field line) flips from `None` to `Some` — the identical "old sentence false of the new behaviour" test steps 5, 6a and the graph document's own change C already apply to `ClaimDumpLineCarriesTheClaims...`. A reword here would leave a gated claim's own validator green while its sentence went false, the same risk steps 5 and 6a already avoided by renaming these same two claims rather than rewording them in place. |
| **(change C) All five retiring names repoint directly at the new struct, never chained** | `AClaimLineParsesItsNameRolesObjectOwnerAndNegation`, `AClaimLineParsesItsNameAndTrigger` and `AClaimLineParsesItsNameActorAndSubject` each become a `#[deprecated]` `pub type` naming `AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb` directly; `AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationIsIgnored` and `AClaimLineTooShortToCarryActorAndSubjectIsIgnored` each become a `#[deprecated]` `pub type` naming `AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored` directly | Leave the two already-live aliases (`AClaimLineParsesItsNameAndTrigger`/`AClaimLineParsesItsNameActorAndSubject`, `AClaimLineTooShortToCarryActorAndSubjectIsIgnored`) pointing at the names this branch itself deprecates | A chain of two `#[deprecated]` type aliases fails `-D warnings` with no later phase able to clear it (this document's own "Claims: renamed" precedent, and `lid-rs/src/graph/lld.md`'s change C, both already establish this for the identical shape). Repointing every retiring name straight at the one live struct is the same direct-alias recipe this document has used for every rename so far, extended by one more name each. |
| **(change C) `claim_row_in` and `claim_row_of` reset to `todo!()` at Phase 3, uniformly, no kept body** | Both leaves are reset, each naming its own parameter, following "(S1, supersedes R5/V3)," above | Keep `claim_row_of`'s body through Phase 3, mirroring the graph branch's own kept `claim_dump_line`, since both read/write the same line | `claim_dump_line`'s body stays kept only because `phase-check 5`'s red run calls it indirectly through `registry_dump_for_tooling` (`lid-rs/src/graph/lld.md`, "Phase 3 keeps the held-empty `.chain()` link"). `grep -rn conform cargo-lid-rs/src/phase` is empty, so no phase check reaches `claim_row_in`/`claim_row_of` either kept or reset; the graph branch's own exception does not apply, and the uniform convention this document already adopted for `conform_status`/`claim_lines` (Decisions, above) applies with nothing to weigh against it. |
| **(change C) The landing check is a sorted-line diff of `cargo run -q -p cargo-lid-rs -- conform`, before against after** | `diff <(sort before) <(sort after)`; `before` is captured by running `cargo run -q -p cargo-lid-rs -- conform` in a worktree checked out at `0773d5a`, the stack's own base (214 lines); `after` is the same command at the stack's own tip. The whole three-branch stack's sorted diff is exactly two removed lines and zero added (214 → 212): `lid_rs::claim::spec::TheTriggerIsTheFirstLinkInTheClause: S2-op: the actor crate::Spec cannot be joined against any in-crate implementer` and `lid_rs::claim::spec::AUbiquitousTriggerIsTheFirstLinkInTheSubject: S2-op: the actor crate::Spec cannot be joined against any in-crate implementer` (both quoted in `lid-rs-macros/src/claim/lld.md`, "Landing: three branches, one commit on `main`"); their successors, `TheActorIsTheFirstOperationLinkInTheHead` and `TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation`, already print in the baseline under their own names; an alias registers no claim, so neither retired name in this stack adds a line of its own; no `ClaimDumpLine...`/`AClaimLine...` line is in the baseline at all, before or after. Any other difference fails the landing | A byte-identical diff; a per-branch squash checked independently | `cargo lid-rs conform`'s own line order is build-dependent (the same 214 lines came back in a different order across two worktrees over an unchanged tree), so only a sorted-set comparison is meaningful. This branch's own two renames (`AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb`, `AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored`) keep the same intra-doc links, the same actor (`parse_dump_lines`/`claim_row_in`), the same verb, and the same set of citing `#[implements]`s as the names they replace — only the identifier and the field count in the sentence change — so their own S1/S2 verdicts are unchanged, and neither appears in the `0.3.54` baseline at all (`grep` over it for both names returns nothing) either before or after: unlike the claim branch's own two retiring claims, which each print a live S2-op line the baseline already carries, this branch's own rename is inert for the sorted diff, and the landing check's real work is confirming that fact stays true at the stack's own tip. |
| **(Q10) `template_matches`'s arrow strip is whitespace-sensitive; `well_formed` admits any spacing** | **A:** strip only the arrow itself; `syn::parse_str` already skips whatever whitespace follows it, so an arrow followed by a space, or by none, is compared by its shape either way (Amendment 2026-09-25, arrow-whitespace, below) | **B:** tighten `well_formed` to require the arrow followed by exactly one space; **C:** make the arrow itself optional across both slices; **D:** documentation only, no code change | **B** breaks, in `lid-rs-macros` (a published crate), any lexicon written with an arrow and no following space. **C** is cost M and loosens a format the derive checks today, for a mismatch narrower than that — the arrow itself is never in question, only the whitespace after it. **D** leaves the two slices' formats disagreeing, an implementer still reported Unmatchable for a template the derive already admitted. **A** closes the mismatch at the one place it is read, with no format change on either side (owner decision 2026-09-25, Q10 = A). |

## Open Questions & Future Decisions

### Deferred

1. **`lld/conformance--s1`'s own plan** (check 19, the return-shape matcher —
   SPLIT out of this slice, Decision above). **Discharged and superseded
   2026-09-24 (step 6b):** this item's own compacted design — in particular
   its `{object}`/`{owner}` → `_` wildcard substitution — is superseded
   outright by the new Behaviour section, above ("Amendment 2026-09-24 (step
   6b): S1 — return shape contradicts the verb"), which binds those
   placeholders to the claim's own data instead (README `:871`, "never read
   as a wildcard") — the wildcard reading is exactly what made S1
   unfireable for the `return` verb, the parked draft's own lld-review
   finding. Kept below for the historical record only; it reuses this
   slice's `run`, config, dump/parse, `owned_by_crate`, `cites_claim`,
   `join_for`/`join_outcome` unchanged, and adds the following, compacted
   here so the design is not lost, not so this document owns any of it.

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
   **Discharged 2026-09-25 (counts-doc):** `cargo lid-rs conform` now writes
   the document ("Amendment 2026-09-25 (counts-doc)," below); the ramp
   language itself — the gate step that reads the document back and refuses
   a rise — is the later `phase`-slice change Deferred item 9 now names.
3. **Per-slice `[workspace.metadata.lid_rs.conformance.slices]`** — item 2's
   own document exists now (counts-doc), but a per-slice level still has
   nowhere to be read into `Config`; `slice_counts_table`'s own `level`
   parameter is the workspace's single level on every row until this lands
   (Owner ruling 2).
4. **A `Step::Conform` in `phase-check 3`** (Part D) — the `phase` slice's
   own later change. **Declined, 2026-09-25: owner decision Q11 = A keeps
   `Step::Conform`/`Step::ConformCounts` in the Phase 7 floor only — see
   `cargo-lid-rs/src/phase/lld.md`, Decisions: "Whether
   `Step::Conform`/`Step::ConformCounts` also join Phase 3/4's plan."**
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
9. **Adding `conform` to the gate floor** — item 2's counts now exist
   (counts-doc); the ratchet step that reads them back at `HEAD` and refuses
   a rise, mirroring `Step::Shape`/`Step::ShapeCounts` plus a `Step::Conform`
   in `phase-check 3` (item 4), is a later `phase`-slice change, not this
   one (Owner decision 2026-09-24, Q4 = A). **That later change owns adding
   `docs/intent/conformance.md` to `policy::tolerated_document_paths` and
   `policy::library_member_documents` too** (round 5, advisory 6:
   `policy::`, not `integrity::` — `library_member_documents` lives at
   `cargo-lid-rs/src/phase/policy.rs:832`) — this document's own hand
   `conform` run (Amendment 2026-09-25, "Phases," Phase 7) writes a path
   neither admits yet, and the ratchet step cannot exist before the path
   itself is tolerated (N11, Amendment 2026-09-25, "Landing obligations,"
   below, names the operational hazard this leaves open in the meantime).
   **Discharged in part, 2026-09-25 (conform-ratchet): the gate-floor
   ratchet lands; the `phase-check 3` half is declined, owner decision
   2026-09-25, Q11 = A.**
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
    (`1ef0231`). **Discharged 2026-09-24 (step 6b):** S1 lands in this
    document; `ClaimRow.templates` reads `rest[8..]`, not `rest[3..]` or
    `rest[5..]` — the field index this item predicted, both superseded by
    step 6a's own wider line (`object`/`owner`/`negated` inserted between
    `subject` and the templates).
15. **(step 6b) The committed `<crate>/docs/intent/conformance.md` ratchet
    document** (item 2, above) would need a fourth column once S1 lands —
    not designed here, waiting on item 2 itself. **Discharged 2026-09-25
    (counts-doc), and its own premise corrected:** the document needs no
    fourth column — Findings is S1's findings plus S2's, together, already
    (Owner ruling 1; Decision, "The conformance count table has one Findings
    column, not separate S1/S2 columns," above) — S1 lands inside the same
    combined count this document already writes, not a column beside it.
16. **(step 6b) A `gates.md` row and a `catalog` route for check 19** —
    folded into item 8, above, which already covers check 20; undecided on
    the same terms.
17. **(step 6b) `conformance.aliases` is still not read by S1** — a type
    alias (`AuthResult = "Result<_, AuthError>"`) is exactly the false
    positive S1's own structural, unresolving match cannot avoid (a template
    naming `Result<{object}, _>` never matches an alias's own written name);
    README's own "loud, not silent" stands, and applying the alias is the
    same second matching pass Decision "`aliases` is deferred" (above)
    already declined to design for S2.
18. **(step 6b) The residual `Self`-as-first-parameter-with-no-receiver
    ambiguity (Decisions, "A `Self`-typed first parameter cannot be told
    apart from a receiver," above) is S1's own concern too, once a template
    ever names `Self`** — no verb's own template does today (`lexicon.toml`
    's four templated verbs name `{object}`/`{owner}`/`()` only), so the
    case does not arise in practice; recorded for the day one does.
19. **(step 6b, R-S1-19, PO ruling at Phase 7) `template_matches`' arrow strip
    has an unclaimed fallback.** The body (the LLD's own sketch, Behaviour,
    "Bound templates") reads `bound.strip_prefix("-> ").unwrap_or(&bound)`. A
    template with a leading `-> ` is compared less it, and every
    `template_matches` validator exercises that path: without the strip, every
    template is Unmatchable. A template WITHOUT the arrow is compared as
    written, and no claim states that. It is unreachable today, since all seven
    templated signatures in `lid-rs-macros/lexicon.toml` begin `-> `. So it was
    deferred, not claimed at Phase 7: reopening Phases 1–5 for an unreachable
    path (claim, citation, `todo!()`, a red validator) was rejected. The Phase
    8 edit claims it, either as "compared as written" or as Unmatchable,
    whichever the owner wants for a consumer lexicon. **Closed 2026-09-25
    (arrow-whitespace, owner decision Q10 = A):** the fallback itself stays
    unclaimed, and this item's own reasoning for that stays right —
    `well_formed`'s own `entry.starts_with("->")`
    (`lid-rs-macros/src/claim/lexicon.rs:217-218`) refuses any template not
    beginning with the arrow, so no template `well_formed` admits is itself
    written arrow-less; the `unwrap_or(&bound)` fallback this item names is
    dead on every such input, precisely as argued above. What this item did
    not foresee is a *reachable* gap one step earlier: a template whose arrow
    was followed by a space, or by none (`->{object}`), took the same
    fallback, for want of the exact literal `"-> "`, and so answered
    Unmatchable too, uncited. Amendment 2026-09-25 (arrow-whitespace, below)
    closes that gap — the strip now takes the arrow alone, and `syn::parse_str`
    itself skips whatever whitespace follows it, claimed by
    `AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace`. This
    leaves the arrow-less fallback unreachable for every template the
    lexicon admits, with one exception: Deferred item 21 (below) names a
    template containing a tab, which the dump's own line framing — not
    `well_formed` — splits into an arrow-less fragment before `template_matches`
    ever sees it.
20. **(counts-doc, R-A5, round 5 advisory 4: lead sentence reworded)
    `arguments_of`'s own receiver-chain blindness is a shape-classifier gap
    this slice neither works around nor fixes.** `lid-rs-shape/src/rule.rs:183-187`'s
    own `arguments_of` reads only a call's own `.args`, by its own doc
    comment never descending into a method call's own receiver expression; a
    `?`-chain such as `name.strip_prefix(prefix)?.strip_prefix("::")?.split("::").next()`
    hides its two `"::"` literals inside `.strip_prefix("::")`'s own
    receiver, invisible to F3's admission check on the outermost call — the
    chain satisfies F1-F6 by accident, regardless of what it does
    (Decisions, "`claim_slice` reads a claim's own module segment," above,
    the rejected alternative this observation is about). Fixing it is
    `lid-rs-shape`'s own slice.
21. **(arrow-whitespace, PO ruling) A tab inside a template corrupts through
    the dump; the new claim's own scope stops at proc-macro2's own notion of
    whitespace.** The lexicon's own `quoted` admits a tab between the quotes
    of a template string, refusing only `"` and `\` (`lid-rs-macros/src/claim/lexicon.rs:454-455`);
    `claim_dump_line` joins a claim's templates with `\t`, alongside every
    other trailing field, into one dump line (`lid-rs/src/graph/mod.rs:234-244`);
    `claim_row_in` reads that line back by splitting on `\t`
    (`cargo-lid-rs/src/conformance/mod.rs:283-284`). So a template written
    `->\t{object}` reaches S1 as two templates, `->` and `{object}`, and the
    second takes the arrow-less fallback `AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace`
    does not cover. Any tab inside a template is split by the dump's own
    framing; `well_formed` does not refuse a tab, and the dump does not
    escape one. Fixing it belongs to the claim slice (refuse a tab in
    `well_formed`) or to the dump's own line framing, not to this slice's S1
    matcher. Separately: the new claim holds for every character
    proc-macro2 skips as whitespace, and a U+FEFF right after the arrow is
    outside it — proc-macro2 strips a byte-order mark only at offset 0 of
    the string it is handed (`proc-macro2-1.0.107/src/fallback.rs:87-91`).

## Change C of the three-role decision: the CLAIM line is read without a trigger

**Amendment 2026-09-24.** `lld/conformance--retire-trigger`, the third and
last branch of the three-branch stack `lid-rs-macros/src/claim/lld.md`'s
"Retiring the trigger (change C)" names, stacked on
`lld/graph--retire-trigger`. That document lands the field, the derive's
parse and emit of it, and the two claims whose sentence still named
`trigger`; `lid-rs/src/graph/lld.md`'s own "Change C of the three-role
decision: the CLAIM line loses its trigger column" then drops the held-empty
column `claim_dump_line` writes in the interim, so the line this crate reads
narrows from eight fixed fields before its templates to seven: `name`,
`verb`, `actor`, `subject`, `object`, `owner`, `negated`. This document is
that narrowing's read side, the last of the three (PO ruling R-C1,
`lid-rs-macros/src/claim/lld.md`: the stack lands as one squash to `main`
after this branch's own Phase 7, never a squash per branch). Its own Phase 2
is where `AClaimLineParsesItsNameRolesObjectOwnerAndNegation` and
`AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationIsIgnored`'s meaning
changes, not a neighbouring slice's cascade — the same ownership rule PO
ruling R-C3 (`lid-rs-macros/src/claim/lld.md`) already gives the graph slice
for its own claim.

### The field mapping

`claim_row_in`'s guard drops from `rest.len() >= 8` to `rest.len() >= 7`.
`claim_row_of` reads `actor` at `fields[2]`, `subject` at `fields[3]`,
`object` at `fields[4]`, `owner` at `fields[5]`, `negated` at `fields[6]`,
and `templates` from `fields[7..]` — every fixed field one position earlier
than today, `name` at `fields[0]` unmoved. `claim_row_in`'s own doc comment
("The claim row one line carries, where it is a `CLAIM` line of eight or
more fields after `CLAIM`," `cargo-lid-rs/src/conformance/mod.rs:268-269`)
drops "eight" for "seven"; `claim_row_of`'s own doc comment ("the `verb` and
the `trigger` read past," `mod.rs:289-291`) drops "and the `trigger`," since
only `verb` is read and discarded now.

### The two claims are renamed, not reworded, again

Both claims are gated at `0773d5a`
("phase 7: 0.3.54: conformance — S1 (check 19)..."), the commit that
repointed `claim_row_in`'s and `claim_row_of`'s `#[implements]` and the two
validators' `#[validates]` to them (`mod.rs:270-274`, `:292`, `:1507`,
`:1537`). `AClaimLineParsesItsNameRolesObjectOwnerAndNegation`'s sentence
(`spec.rs:148-158`) spells the pattern
`LID-DUMP\tCLAIM\t<name>\t<verb>\t<trigger>\t<actor>\t<subject>\t<object>\t<owner>\t<negated>`
verbatim and states "six of those eight fixed-position fields... (`verb` and
`trigger` are read but not stored)."
`AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationIsIgnored`'s
sentence (`spec.rs:177-181`) reads "fields after `CLAIM` number fewer than
eight." Once `claim_row_in`'s guard reads seven, both sentences are false of
the new line — and for the second claim the falsity is not only textual: a
line of exactly seven fields, `None` under the old claim, is `Some` under
the guard this branch installs, the same "old sentence false of the new
behaviour" test steps 5, 6a and change C's own graph document already
applied to `ClaimDumpLineCarriesTheClaims...`. Both are therefore renamed,
never reworded in place, following that same precedent.

Neither identifier ever spelled `Trigger` (unlike the oldest, already-retired
alias `AClaimLineParsesItsNameAndTrigger`), so there is no word to drop the
way the graph document dropped "Parts." What changes is the count the
sentence states and what is read past: previously two fields (`verb`,
`trigger`); now one (`verb` alone). The new names say exactly that — "past
the verb," naming what a reader must still mentally skip after `CLAIM` and
the claim's own name, now that skipping the trigger is no longer part of the
story:

- `AClaimLineParsesItsNameRolesObjectOwnerAndNegation` becomes
  `AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb`.
- `AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationIsIgnored` becomes
  `AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored`.

A tree-wide search of each retiring name finds, for the first claim: its own
`struct` (`spec.rs:158`), two already-live aliases pointing at it
(`AClaimLineParsesItsNameAndTrigger`, `spec.rs:166`;
`AClaimLineParsesItsNameActorAndSubject`, `spec.rs:174`), three
`#[implements]` citations (`mod.rs:249`, `:271`, `:292`) and one
`#[validates]` (`mod.rs:1507`); for the second: its own `struct`
(`spec.rs:181`), one already-live alias
(`AClaimLineTooShortToCarryActorAndSubjectIsIgnored`, `spec.rs:189`), one
`#[implements]` citation (`mod.rs:272`) and one `#[validates]`
(`mod.rs:1537`). Both retiring names are already targets of three older
aliases (`spec.rs:166`, `:174`, `:189`), so all five — two former live
structs, three former aliases — are repointed as a direct `#[deprecated]`
`pub type` naming the new struct — never chained through each other, the
same recipe this document's own
"Claims: renamed" table already uses for every earlier rename in this file
and R6a's/change C's own graph document uses for
`ClaimDumpLineCarriesTheClaims...`.

### Phase 2: exact text

Every item below is `pub`, so `missing_docs` (denied, `Cargo.toml:30`) needs
a doc comment on each.

```rust,ignore
// cargo-lid-rs/src/conformance/spec.rs:148-190, replaced by Phase 2 (exact
// wrapping is rustfmt's call, not stated here):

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
```

### Phases (change C)

`conform` still carries no `#[implements]`/`#[validates]` on any
phase-check's own path — `grep -rn conform cargo-lid-rs/src/phase` is
empty. `registry_dump_for_tooling` is `intent_graph!()`'s own emitted test,
expanded inside every crate that invokes the macro — including
`cargo-lid-rs`'s own (`cargo-lid-rs/src/lib.rs:66`), reading `cargo-lid-rs`'s
own registry, not only `lid-rs/src/graph/mod.rs`'s — and in every crate it
only prints that crate's own dump lines; it never calls into
`cargo-lid-rs::conformance`'s parsing functions, which run only inside
`conform`'s own subprocess-capture step. So nothing on any phase-check's own
path can redden a check the gate already runs, and the uniform-`todo!()`
convention (S1, supersedes R5/V3, Decisions, above) applies with no
exception to weigh: unlike `claim_dump_line` on the graph branch, which
stayed a kept body because `phase-check 5`'s red run calls it indirectly,
`claim_row_in` and `claim_row_of` are reachable only through `conform`,
which no check calls.

**1 (this amendment) → 2 (the fence above) → 3 → 5 → 7. No Phase 4**: each
of `claim_row_in` and `claim_row_of` is one leaf, nothing to descend into,
the same as every earlier amendment to this pair.

- **Phase 3.** Repoint every `#[implements]` naming either old struct to its
  new one: `parse_dump_lines`'s list (`mod.rs:247-251`), `claim_row_in`'s
  list (`mod.rs:270-274`, both claims), and `claim_row_of`'s
  (`mod.rs:292`). No `claim_edge!` hand registration names either claim (a
  tree-wide search finds none) — only `#[implements]`/`#[validates]`
  citations move. `claim_row_in` and `claim_row_of` are reset to `todo!()`,
  each naming its own parameter (`line`, `fields`) in the panic message
  (Layer-0 skeleton constraint); their signatures are unchanged
  (`claim_row_in(line: &str) -> Option<ClaimRow>`,
  `claim_row_of(fields: &[&str]) -> ClaimRow`) — `ClaimRow` itself gains no
  field and loses none, since what is stored (`name`, `actor`, `subject`,
  `object`, `owner`, `negated`, `templates`) does not change, only where
  each is read from. `cargo check --all-targets` passes.
- **Phase 5.** Rename the two validators to the new claims' snake_case —
  `a_claim_line_parses_its_name_roles_object_owner_and_negation_past_the_verb`
  (`mod.rs:1507-1508`) and
  `a_claim_line_too_short_to_carry_its_roles_object_owner_and_negation_past_the_verb_is_ignored`
  (`mod.rs:1537-1538`) — and retarget their `#[validates]`. Both are
  genuinely red at Phase 5, not only collaterally: the first, because the
  implementer it exercises (`claim_row_in`, via `parse_dump_lines`) is
  reset to `todo!()` and because its fixture must shrink from eight fixed
  fields to seven before it can pass; the second, because a seven-field
  line is a new `Some` where the old claim's own validator proved `None`.
  Both tests' own comments are rewritten to match, exactly:

  ```text
  mod.rs:1509-1513, current:
      // Every stored field differs from every other and from the verb and the
      // trigger, so a field read from the wrong position is a different row.
      // The first line carries two templates, the second is negated and
      // carries `*` alone, and the third is a free claim's: eight fields
      // after `CLAIM`, its name, six empty and `false`, and no template.
  new:
      // Every stored field differs from every other and from the verb, so a
      // field read from the wrong position is a different row. The first
      // line carries two templates, the second is negated and carries `*`
      // alone, and the third is a free claim's: seven fields after `CLAIM`,
      // its name, five empty and `false`, and no template.

  mod.rs:1539-1540, current:
      // Five, six and seven fields after `CLAIM` are too short; the eighth,
      // the negation, completes the line.
  new:
      // Four, five and six fields after `CLAIM` are too short; the seventh,
      // the negation, completes the line.
  ```

  Every hand-built `CLAIM` fixture in the test module is
  updated to the seven-field layout:
  - `mod.rs:1514` — drop the trigger field (`crate::auth::Password`)
    between `return` and `crate::auth::login`.
  - `mod.rs:1515` — drop the trigger field (`crate::store::Full`) between
    `fail` and `crate::store::save`.
  - `mod.rs:1516` — the free claim's line narrows from eight fields
    (name, six empty, `false`) to seven (name, five empty, `false`): one
    fewer empty field before `false`.
  - `mod.rs:1541` — `through_subject` drops its trigger field
    (`crate::auth::Password`) between `return` and `crate::auth::login`,
    so it now reads name/verb/actor/subject at four fields, and the three
    appended cases become `+object` (five fields), `+owner` (six fields —
    the exactly-six-fields-after-`CLAIM` case this claim's own sentence
    now names), and `+negated` (seven fields, `Some`). All four cases are
    red against `todo!()`, which panics on any input, including these.
  - `mod.rs:1565` (inside `a_line_of_neither_kind_is_ignored`) — drop the
    trigger field (`crate::auth::Credentials`) between `return` and
    `crate::auth::login`; the expected `claim(REJECTS, LOGIN, CREDENTIALS)`
    is unchanged.
  - `mod.rs:1568` — unchanged: two fields after `CLAIM` (`Keeps`, `fail`)
    are too short under either guard.

  `an_impl_line_parses_its_three_fields` and `a_line_of_neither_kind_is_ignored`
  go collaterally red between Phase 3 and Phase 7 — both call
  `parse_dump_lines`, which calls the now-`todo!()` `claim_row_in`
  unconditionally over every line — but neither is part of phase-check 5's
  own red set: `ALineOfNeitherKindIsIgnored`'s and
  `AnImplLineParsesItsThreeFields`'s own claims and behaviour are unchanged
  by a field-count edit, the same distinction "(p5 review, R-p5-5)" and
  "(R-S1-7...)" (Decisions, above) already draw for this identical
  situation, so the collateral failure is expected, not a defect, and
  `mod.rs:1565`'s fixture edit is needed only so the line stays a *good*
  one under the narrower guard, not because Phase 5 requires it red.
- **Phase 7.** Implement: `claim_row_in` returns `Some(claim_row_of(rest))`
  behind `rest.len() >= 7`; `claim_row_of` reads `fields[2..7]` for
  `actor`/`subject`/`object`/`owner`/`negated` and `fields[7..]` for
  `templates`, one position earlier across the board. This same phase edits
  both functions' own doc comments per "The field mapping," above, exactly:

  ```text
  mod.rs:268-269, current:
      /// The claim row one line carries, where it is a `CLAIM` line of eight or more
      /// fields after `CLAIM`.
  new:
      /// The claim row one line carries, where it is a `CLAIM` line of seven or more
      /// fields after `CLAIM`.

  mod.rs:289-291, current:
      /// The claim row a `CLAIM` line's fields spell: `name`, `actor`, `subject`,
      /// `object`, `owner` and `negated` at their fixed positions and the trailing
      /// `templates`, with the `verb` and the `trigger` read past.
  new:
      /// The claim row a `CLAIM` line's fields spell: `name`, `actor`, `subject`,
      /// `object`, `owner` and `negated` at their fixed positions and the trailing
      /// `templates`, with the `verb` read past.
  ```

  The seat ends this turn with a `READY:` line, not the commit line:
  `trace.md`'s own rows for both claims
  (`cargo-lid-rs/docs/intent/trace.md:183-184`) cite lines this phase moves,
  and a regen taken before Phase 7 runs would freeze against the
  pre-Phase-7 tree and immediately go stale again once Phase 7 edits land —
  the same reasoning `lid-rs/src/graph/lld.md`'s "The regen runs after
  Phase 7's own edits, not before" already gives for `claim_dump_line`. The
  PO runs `cargo test --lib --locked -- --ignored regen` over the worktree
  once Phase 7's own edits stand uncommitted, then resumes the seat to end
  a second turn with the commit line, gating and committing.

### The three trigger-spelling passages are already historical

`cargo-lid-rs/src/conformance/lld.md:56` and `:69` (this document's own
"What Part A transports" and its "Superseded 2026-09-24 (step 5, change B)"
paragraph) each quote the line's format as it stood at an earlier,
already-superseded moment, and each is already headed "historical" or
"Superseded" — neither states a fact about the line as this branch leaves
it, so neither needs an edit; change C is one more entry in a chain of
supersession both passages already belong to. `:2644`'s row, in "Claims:
renamed, `#[deprecated]` alias (never chained)..." (above), records
`AClaimLineParsesItsNameActorAndSubject`'s own sentence exactly as step 5's
own Phase 2 wrote it, before step 6b's later rename to
`AClaimLineParsesItsNameRolesObjectOwnerAndNegation` — a history table row
about a prior rename, correct about what it once described. All three keep
their own `{trigger}`/`<trigger>` text unedited.

### Decisions and Shape

Four new rows are added to "Decisions & Alternatives," above: the rename
(not reword) of both claims a third and second time respectively; the
direct, never-chained repoint of all five retiring names; the uniform
`todo!()` reset of both leaves; and the sorted-line-diff landing check
against the `0.3.54` baseline. Three existing rows there
("`ClaimRow` drops `trigger` for `actor`/`subject`," "A cross-version dump
is out of scope," and its step-6b extension) describe the guard and field
positions this branch changes and are annotated in place, dated, rather
than rewritten. The Shape table's own `claim_row_in`/`claim_row_of` rows,
below, are updated to the seven-field guard and the new indices.

## Amendment 2026-09-25 (counts-doc): the committed conformance ratchet document

**Rulings, cited by number below.** The owner's own decision, 2026-09-24,
Q4 = A ("ratchet, then gate"): the first step is a committed conformance
count per slice that may never rise, this change; a later `phase`-slice
change adds the gate steps that read the document back and refuse a rise.
The product owner then ruled, at this document's first draft:

1. Document location and table format mirror `shape.md` exactly — every
   library member gets `<crate>/docs/intent/conformance.md`; the count table
   uses `| Slice | Level | Findings |` / `|---|---|---|`; Findings is a
   slice's S1 findings plus its S2 findings, excluding unjoinable and
   unmatchable lines.
2. The Level column carries the workspace's single `conformance.level`;
   per-slice levels are deferred.
3. Attribution names every `conform` line by the claim's own crate/slice, so
   the later change can ratchet per slice.
4. The finding lines are sorted for byte-stable determinism.
5. The document's body is the count table, then the counted finding lines;
   unjoinable/unmatchable lines are listed under their own heading, uncounted;
   `conform_status` is unchanged.
6. Seeding: the product owner runs the branch build's `conform` and commits
   the generated documents at landing, so `HEAD` holds real counts before the
   later change ratchets against them.

**Round 6, item 5: five reviews so far, renumbered to agree with the
inline "review round N" tags below** (the summary previously grouped N2
under "a second review," though it is tagged review round 3 throughout,
and miscounted N3-N12 as eleven items where they are ten). A first review
(review round 1) found six blocking issues, ruled on as B1-B6. A second
review (review round 2) confirmed B1, B3 and B4 resolved and rejected the
second draft's own B2 fix, finding one new blocking issue, **N1** (parts
a-c: the SPEC-line join widens `parse_dump_lines`, breaking
`ALineOfNeitherKindIsIgnored`'s own validator); B2 was withdrawn and
replaced by **B2′**. A third review (review round 3) confirmed N1 closed,
B5 resolved and the B2′ walk correct for all three cases the design names
below, and found one new blocking issue, **N2** (widening `outcome_of`'s
own return type, rejected by `ShapeAgrees`'s row-vs-body distinction),
plus ten advisory items (N3-N12). A fourth review (review round 4)
confirmed every validator name passing check 14 and nothing on the dump
path reset, and found two new blocking issues, **B-1** and **B-2**, one
standing-ruling violation in `claim_module_segment`'s own adopted form
(**R-A5**, which replaces B2′'s own two-function design with one), and
eight advisories (A-1 through A-8). A fifth review confirmed B-1, B-2 and
R-A5 closed and the counts correct (12 functions, 21 claims), and found
three blocking issues and ten advisories — tagged directly by round from
here on (**round 5, blocking 1-3** / **round 5, advisory 1-10**), not by a
further letter. Every design paragraph that changed cites the ruling that
changed it:

- **B1.** `report` gains no claim. `EveryLibraryMemberGetsItsConformanceDocument`
  and `ConformanceDocumentsAreWrittenBeforeADenyRefusal`, the first draft's
  own two claims on `report`, are dropped outright: `report` calls `dump`
  (a subprocess), so no `#[validates]` test can drive it, and Phase 5's own
  `red_verdict` (`cargo-lid-rs/src/phase/mod.rs:2189-2199`) refuses a claim
  with none, exactly as check 11 would refuse it at Phase 7. The population
  fact is already `crates_of`'s own `ThePopulationIsEveryLibraryMemberAtItsManifestDirectory`;
  the ordering fact becomes design prose, not a claim; the file-writing fact
  moves to a leaf a fixture can drive directly. `report` stays exactly the
  claimless composition the Decisions row "One claim, one deciding leaf"
  (above — round 6, item 7: was "below") already lists it as.
- **B2′ (replaces B2, review round 3; its own mechanism narrowed by R-A5,
  review round 4).** Attribution reads the claim's own module segment,
  already present in `claim.name`, and resolves it through
  `layout::slice_owning` — never a `SPEC`-line join. Design, "Attribution,"
  below, states the mechanism as R-A5 leaves it: one function, `claim_slice`,
  no separate `claim_module_segment` and no `prefix` parameter. Decisions,
  "`claim_slice` reads a claim's own module segment," records the two
  rejected alternatives R-A5 names.
- **B3.** The exact test is re-measured, not hand-typed. (a) There are six
  library members, not five — `xtask` has a `src/lib.rs` and so a library
  target (`Project::library_members`, `cargo-lid-rs/src/project.rs:116`),
  and gets its own `xtask/docs/intent/conformance.md`. (b) Findings counts
  only S1 and S2 *finding* lines; the first draft's own seed table counted
  every printed line, including unjoinable ones — `claim`'s own 61 lines,
  measured again, are all S2-op unjoinable (`lid-rs/src/lib.rs:163`'s own
  companion-edge gap, Deferred item 12), zero of them findings. (c) is
  dropped with B1's own two claims. The landing check is a recomputation
  rule, not a fixed table (below).
- **B4.** The seed documents are not part of the Phase 7 commit.
  `integrity::outside_policy_clean` (`cargo-lid-rs/src/phase/integrity.rs:40-49`)
  admits only each phase's own `staged_paths` plus `policy::tolerated_document_paths`
  — every library member's `trace.md` and `shape.md`, and nothing else; a
  freshly-written `conformance.md` is neither, and the stop would refuse
  naming it. The five (now six) documents land as a separate product-owner
  hand commit, `docs: seed conformance.md …`, after the Phase 7 commit and
  before landing, generated and gated by hand with the branch build. This
  change does not touch phase policy: admitting `conformance.md` into
  `tolerated_document_paths`/`library_member_documents` is routed to the
  later `phase`-slice change, in Deferred item 9 itself (above), not only
  in this ruling's own restatement of it. N11 (Amendment 2026-09-25,
  "Landing obligations," below) names the operational hazard this leaves
  open in the meantime.
- **B5.** `outcome_of` keeps its name and its own shape, so its existing
  `.cargo/mutants.toml` exemption (`'conformance/mod\.rs.*\boutcome_of\b'`,
  matching any mutant inside a function still named `outcome_of` regardless
  of its body) still applies, and `report`'s own (`'conformance/mod\.rs.*\breport\b'`)
  likewise. Only the pure flatten `outcome_of` already did inline —
  `Outcome`'s four fields, built from a crate's own per-claim lines — is
  extracted as a new, claimed, unit-testable `outcome_from`, which alone
  calls the new `slice_counts_from` — `outcome_of` itself never calls
  `slice_counts_from`. **N2 further constrains this: `outcome_of`'s own
  signature does not change at all** (below).
- **B6.** Two README sentences become false and are landing obligations
  (below), not edited by this document itself. N10/A-1 make the replacement
  text line-neutral, fully verbatim, column-aligned with its own table, and
  free of a second false claim (that a gate step writes the document).

**N2 (blocking, review round 3).** `outcome_of` already exists; widening its
own return type is exactly the shape Decision "`conform_status`'s own
signature is never widened; `combined_total` carries the sum instead"
(above — round 6, item 7: cited by its real title, not "the earlier plan's
own Shape row," and "above," not "below, history") already names as
unsafe: `ShapeAgrees` matches a `## Shape` row's
first cell against the function's **current** declared source, which
nothing has touched before Phase 3, and a Phase-1 row stating a widened
`outcome_of` signature was measured to fail `lld-check` outright. **Ruling:
no existing function's signature changes.** `Outcome` itself gains a fifth
field, `slice_counts: BTreeMap<String, usize>`, and the new `outcome_from`
(never existed before, so no row conflicts with it) builds the whole
widened struct, including the fold, by calling `slice_counts_from` itself.
`outcome_of`'s own row and signature are **completely unchanged** by this
amendment — `-> Result<Outcome, String>`, exactly as declared today; its
own **body** does change (Behaviour, "`cargo lid-rs conform`," above, and
Design, "Writing," below — round 6, item 7: the first was also marked
"below," but it is at line 347, well above this point — state exactly how
— a struct signature is not a function
signature `ShapeAgrees` audits, and a changed function *body* is not a
changed function *signature* either). `report` reads the count through
`outcome.slice_counts`, no second return value.

**B-1 (blocking, review round 4).** `Outcome` cannot gain
`#[derive(Traceable)]` at Phase 2. Phase 2's own phase-check runs
`[Check, ForcedEdits]` (`cargo-lid-rs/src/phase/mod.rs:1451`); `ForcedEdits`
(`cargo-lid-rs/src/phase/policy.rs:1437-1484,1664`) admits only a fn rename
and the one `pub mod spec;` insertion into `mod.rs` — a changed derive list
on an existing struct is refused as "not a rename." Nothing needs the
derive before Phase 3 either: `derive(Spec)` emits no compile-time subject
reference for a `*`-signature verb (`lid-rs-macros/src/expand.rs:44-75`)
— a claim naming `Outcome` as its subject compiles and registers whether or
not `Outcome` is `Traceable` yet; only the derive macro's own subject
*resolution*, which check 14/S2-noun read from the registry later, needs
it, and that resolution happens at `cargo test`/`conform` time, well after
Phase 3. **Ruling: `#[derive(Traceable)]` lands in the Phase 3 skeleton**,
the same moment `TemplateVerdict`/`S1Gate`/`ActorJoin`/`Join` each gained it
in the step-5/S1 amendments (Decisions, "`TemplateVerdict`/`S1Gate` derive
`Traceable`," above) — Phase 2 writes the claim naming `Outcome` as its
subject; Phase 3 makes `Outcome` a `Traceable` type for that claim to link.
Fixed at Design, "Attribution" (an unrelated citation is corrected there
too), and the Shape row for `Outcome` (below).

**B-2 (blocking, review round 4).** The Decisions row "`outcome_of` keeps
its own name…" (above — round 6, item 7: was "below") is rewritten to the N2 design — it previously said
`outcome_of`'s signature changes and that `per_claim` is handed to both
`outcome_from` and `slice_counts_from`, contradicting N2's own ruling
(above), the Writing paragraph (below) and the Shape row for `report`
(below). Every other Decisions/Shape row was re-grepped for "signature
changes," "both," "widen" and `per_claim`; none but the ones this document
itself corrects below said anything stale.

**R-A5 (standing-ruling violation, review round 4; resolves what this
document's own round-3 text called A-5).** `claim_module_segment`'s own
`.map_or` form was adopted *because* the plainer `?`-chain measured flow —
the standing ruling ("No classifier-steering," Decisions, above) forbids
exactly that, "choosing a construct because of its effect on
classification," whatever precedent the idiom otherwise has. **Ruling: drop
the `prefix` parameter and the prefix re-check entirely, and fold the
segment extraction into `claim_slice` itself — one function, not two.**
Every claim `claim_slice` is ever called for has already passed
`owned_by_crate(&claim.name, &prefix)` (`cargo-lid-rs/src/conformance/mod.rs:1157`)
inside `outcome_of`; a crate's own module prefix holds no `::` of its own
(`crate_module_prefix` replaces `-` with `_` and appends nothing), so the
module segment is simply the name's own second `::`-separated component —
`claim.name.split("::").nth(1)`. Re-checking the prefix inside attribution
too would be a second copy of `owned_by_crate`'s own rule, a second place it
can go stale — that redundancy, not a classification concern, is why the
parameter is dropped. Design, "Attribution," below, states the folded
function; Decisions, "`claim_slice` reads a claim's own module segment,"
above (round 6, item 7: was "below"), records both rejected alternatives, with the real mechanical reason
each is wrong, not merely "it measured flow" — **round 5, advisory 4:
redundancy is the reason the `?`-chain-with-prefix form is withdrawn; the
rule-V measurement below is an observation beside that reason, not the
reason itself.** The form is redundant on the grounds above, and,
independently, its own `&str` parameters also measured a rule-V finding,
because `fails_f3` (`lid-rs-shape/src/rule.rs:120-127`) walks only
`statement_calls`/`arguments_of` — the literal arguments passed to
`.strip_prefix("::")` *inside* a chained method call's own receiver are
never visited, only a call's own `.args` are (`arguments_of`'s own doc
comment, `rule.rs:183-187`: "The receiver a method call is written on is no
argument of it"), so nothing in that receiver chain ever disqualifies the
call under F3, and the whole function satisfies F1-F6 by accident, not
because it genuinely does no work. Deferred item 20 (above — round 6, item
7: was "below") routes this as
an observation to the shape slice: correctly classifying a chain whose
receiver hides a string literal is `lid-rs-shape`'s own gap to close or
accept, not this slice's to work around. The `.map_or` closure form is
rejected on the ruling's own terms:
it was adopted *after*, and *because of*, that measurement — exactly the
reasoning the standing ruling forbids, however well the idiom otherwise
matches `last_segment`'s own precedent. Every "not a construct picked for
its classification" sentence that had defended the `.map_or` form is
removed (Design, "Attribution;" the Shape row for `claim_slice`; the
measurement history in "Phases (counts-doc)"; all below).

The one remaining exit from `claim.name.split("::").nth(1)` — a name with
no second `::`-separated segment at all — is unreachable for any claim this
workspace's own registry emits today (every `CLAIM` line's own `name` is a
fully-qualified path of at least three segments), but it is not left
unclaimed: claim 9 (Phase 2, below) widens to cover it, folding such a
claim into `(no slice)` the same way an unresolved segment already does,
with its own validator constructing a `ClaimRow` named with no `::` at all
directly (in-memory, the identical fixture style every other in-memory
validator already uses).

**The need.** Without a committed count there is nothing for the later
`phase`-slice change (Deferred item 9) to compare against; this change
exists to produce one (ruling Q4=A).

**The design.**

*Where.* Every library member gets `<crate>/docs/intent/conformance.md`
(ruling 1). `document_path` mirrors `shape_report::document_path` exactly —
`crate_root.join("docs").join("intent").join("conformance.md")` — and is
`pub`, like `shape_report`'s own (A8): the later `phase`-slice change passes
it to `policy::library_member_documents` (`cargo-lid-rs/src/phase/policy.rs:832`)
the same way it already passes `shape_report::document_path`
(`policy.rs:867`). Being `pub` and a leaf, it is marked `#[leaf]` — the one
exception to "everything private except `run`" (Decision, "Visibility,"
above, amended N4). `write_document` mirrors `shape_report::write_document`
exactly, private, `Result<(), ConformanceError>`, refusing by path. Neither is shared
with `shape_report`'s own code (Decision, "`document_path`/`write_document`/
`spelled` are this slice's own copies," above).

*The count table.* `slice_counts_table` renders the header ruling 1 names,
one row per slice. Findings is S1's findings plus S2's, folded per slice —
the same sum `combined_total` already takes crate-wide (ruling 1). The Level
column carries the workspace's single `conformance.level` on every row,
never a level per slice (ruling 2; Deferred item 3): `spelled` mirrors
`shape_report::spelled`'s own private match — `warn`/`deny`, never `Level`'s
`Debug` output.

*Attribution (B2′, its mechanism narrowed to one function by R-A5).* Every
`CLAIM` line's own `name` field already carries the claim's full module
path (`lid_rs::lid_rs_macros::spec::…`, `lid_rs_shape::spec::…`) — no
widening of the dump or `ClaimRow` at all. `claim_slice(project, crate_root, claim)` reads `claim.name.split("::").nth(1)` — the name's own second
`::`-separated component, the module segment a claim's registered path
always carries right after its crate name, whether or not that segment
names an intermediate module (`lid_rs_shape::spec::…`'s own segment is
`spec` itself, a crate-root claim naming none) — then asks
`layout::slice_owning(project, crate_root, &crate_root.join("src").join(segment))`
what slice owns that candidate directory — the identical door
`shape_report::slice_of_file` already opens for a finding's file, here fed
a directory built from the segment rather than a file read from disk.
`candidate_directory` (`cargo-lid-rs/src/layout/mod.rs:686-691`) takes the
first path component under `src` (extension stripped), and
`owner_of_candidate` resolves a companion directory to the slice it is the
presence of, falling back to the crate's own crate-root slice where no
slice claims the segment's name: `lid_rs::lid_rs_macros::spec::…` resolves
to `lid-rs-macros` through the companion key; `lid_rs::claim::spec::…` to
`claim`; `lid_rs_shape::spec::…` (segment `spec`, claimed by no slice)
falls back to the crate-root slice `lid-rs-shape` — all three confirmed by
the third review's own re-walk. There is no `prefix` parameter and no
separate `claim_module_segment` function (R-A5, above): the crate-scope
filter `owned_by_crate(&claim.name, &prefix)` (`outcome_of`'s own existing
call, Behaviour, "The crate-scope filter," above) already guarantees every
claim `claim_slice` sees carries that crate's own prefix as its name's
first segment, so `claim_slice` itself never re-derives or re-checks it —
it reads only the segment that follows. This reads a field the registry
already emits in every `CLAIM` line and resolves it through `layout`'s own,
single door — never a second implementation of name resolution, and no
widening of `parse_dump_lines`/`ClaimRow` at all (N1: the `SPEC`-line join
B2 proposed widened `parse_dump_lines`, which is exactly what made the
gated claim `ALineOfNeitherKindIsIgnored` false and broke its validator
`a_line_of_neither_kind_is_ignored` — its own fixture,
`cargo-lid-rs/src/conformance/mod.rs:1558-1574`, already carries a `SPEC`
line among the lines it asserts are ignored; B2′ leaves
`parse_dump_lines`/`claim_row_of`/`ClaimRow` untouched, so that claim and
its validator need no change at all).

*Zero-seeding and `(no slice)` (N7, widened by R-A5).* `slice_counts_from`
starts every slice `layout::slices_of(project, crate_root)` names for the
crate at `0` (mirrors `shape_report::slice_table_of`'s own `own` map), then
folds each claim's own `s1.len() + s2.len()` into `claim_slice`'s answer. A
claim naming a slice the crate holds no document for — a companion,
`claim`/`noun_assertion` in `lid-rs`'s own tree — still gets a row
(`BTreeMap::entry` inserts it, the way `shape_report`'s own fold already
does for a companion-owned finding). **A claim `claim_slice` answers `None`
for is not dropped** (N7; R-A5 widens the case to two: a segment
`layout::slice_owning` cannot place, or a name with no second segment at
all): its own count folds into a reserved key, `"(no slice)"`, in the same
map every ordinary slice's own count lives in — **not an exact mirror of
`shape_report` (round 5, blocking 2):** `shape_report::slice_table_text`
takes its own unattributed count as a plain, separate `usize` parameter,
alongside the slice-rows list, never mixed into that list at all
(`shape_report/spec.rs:530-535`, `UnattributedFindingsEndTheTableWithANoSliceRow`,
and `:537-540`, `NoUnattributedFindingMeansNoNoSliceRow` — round 6, item 7:
the second claim's own range corrected, it is not also 530-535); here, `(no slice)` is a key of
the same `BTreeMap` every other slice's own count occupies, so
`slice_counts_table` must filter it back out before rendering the ordinary
rows — a filtering step `shape_report` never needs, since its own
unattributed count was never in the collection to begin with. `no_slice_row`
(A-8: its own extracted function, beside `row_line`) reads that one key out
of the given counts by reference and renders it as a closing row, at the
workspace level, only when it is above zero, never mutating the map
`slice_counts_table` itself iterates for the ordinary rows — only the
*closing-row* asymmetry (rendered last, only above zero) mirrors
`shape_report::slice_table_text`'s own `(no slice)` row; the map-key
representation and the filter it requires do not.

*Determinism.* `conform`'s own print order is build-dependent — the same
212 lines came out in a different order across two runs measured for this
document (Decision, "No stable sort order, yet," amended above — round 6,
item 7: was "below"; ruling 4).
`finding_lines_section` and `uncounted_lines_section` each sort the
already-formatted `Vec<String>` they are given before rendering, so two
builds of the same tree write byte-identical documents.

*Body (ruling 5; A-7 adds a routing claim beside the ordering one).*
`document_text` renders, in order: the crate's header and generated notice;
the count table; the counted finding lines — S1's and S2's, sorted, `- `-
prefixed, the section empty where there are none; and, only where either
exists, a blank line, a `## Not counted` heading, and the sorted, `- `-
prefixed unjoinable and unmatchable lines. Two claims state this, not one
(A-7): `S1AndS2LinesAreCountedUnjoinableAndUnmatchableAreNot` (routing —
which of `Outcome`'s own four fields feed which of the document's two
sections) and `TheFullDocumentOrderIsHeaderTableCountedThenUncounted`
(the whole order, header through `## Not counted`, superseding this
document's own narrower round-3 claim, "the uncounted section follows the
counted findings after the count table," which named only two of the four
sections). Both are cited on `document_text` (check 14 permits a
validator naming either).

*Writing (B1/B5/N2, and B-1 for `Outcome`'s own derive).* `outcome_of`
keeps its name and its signature (N2): `-> Result<Outcome, String>`,
unchanged. Its own **body** does change — the local `per_claim` it builds
widens from today's real `Vec<PerClaimLines>` (`conformance/mod.rs:1155`,
A-8: not `Vec<(ClaimRow, PerClaimLines)>`, which this document's own
round-3 text wrongly called "exactly as before") to
`Vec<(ClaimRow, PerClaimLines)>` — attribution needs the claim beside its
own lines, so `outcome_of`'s own `.map()` closure now keeps the `ClaimRow`
it already has in hand rather than discarding it — and its own trailing
struct literal is replaced by one call, `outcome_from(project, &crate_.root, &per_claim)`. `outcome_from` alone builds the widened
five-field `Outcome` — the same four `Vec<String>` fields `outcome_of`
used to build inline, plus `slice_counts`, by calling `slice_counts_from`
itself; `outcome_of` never calls `slice_counts_from` directly (B-2). As an
existing function whose body text changes, `outcome_of` resets to
`todo!()` at Phase 3 exactly like `report` (Phases, below; A-8: not
"`report` alone"). `report`'s own per-crate loop prints exactly the four
kinds of line it always has, passes its own `outcome` straight to
`document_text` (round 5, advisory 10: `document_text` reads
`outcome.slice_counts` itself now, so `report` never needs to extract it
first — no second return value, and no second parameter naming the
identical data), writes that answer for every crate through
`write_document` before `conform_status` can refuse, then answers
`conform_status` on `combined_total` as today. Neither `outcome_of`
nor `report` gains a claim (B1/B5); both stay the claimless compositions
"One claim, one deciding leaf" already lists.

### The exact test

The landing check (ruling 6) is a recomputation rule, not a fixed table
(B3): a document's own Findings total, for a slice, equals `conform`'s own
count of S1 and S2 *finding* lines for that slice — excluding every
unjoinable and unmatchable line — and every row name is **a name
`layout::slice_owning` can answer for a file under this crate's own `src`**,
or the literal string `(no slice)` (N7, widened by R-A5 to cover a name
with no second module segment too). Running `cargo run -p cargo-lid-rs -- conform` twice over the same tree must write byte-identical documents
(determinism, above).

**Measured by hand on `a2b053b`, with `claim_slice`/`slice_counts_from`/
`outcome_from` built exactly as R-A5 designs them and reverted after
measuring** (this section's own numbers, not asserted): 212 lines total,
six library members (B3a), split counted (S1+S2 findings) and uncounted
(S2-op unjoinable, and the shared S1/S2-noun `JoinOutcome::Unjoinable`
wording) per slice — **numerically identical to every earlier round's own
seed table**, since the name's own second segment and the slice
`layout::slice_owning` resolves for it agree for every claim in this
workspace today; no row differs, and no `(no slice)` row appears anywhere
(every claim resolves) —

`lid-rs/docs/intent/conformance.md` (nine slices; `claim`, `lid-rs-macros`
and `noun_assertion` are companion rows, canonically named — B2′ — every one
of their lines uncounted, the companion-edge gap, Deferred item 12):

| Slice | Level | Findings |
|---|---|---|
| claim | warn | 0 |
| graph | warn | 4 |
| lid-rs-macros | warn | 0 |
| noun_assertion | warn | 0 |
| outcome | warn | 1 |
| registry | warn | 2 |
| trace | warn | 5 |
| validate | warn | 9 |
| vocab | warn | 3 |

(89 further lines, all uncounted — 61 `claim`, 10 `lid-rs-macros`, 3
`noun_assertion`, 8 `outcome`, 1 `registry`, 3 `validate`, 3 `vocab` — listed
under `## Not counted`, not in this table.)

`cargo-lid-rs/docs/intent/conformance.md` (eleven slices; five zero-seeded,
including `conformance` itself — this change's own claims measured clean,
below):

| Slice | Level | Findings |
|---|---|---|
| cargo-lid-rs | warn | 0 |
| catalog | warn | 12 |
| coach | warn | 0 |
| conformance | warn | 0 |
| headless_canopy_agent | warn | 0 |
| init | warn | 1 |
| layout | warn | 1 |
| lld_review | warn | 7 |
| phase | warn | 32 |
| shape_report | warn | 3 |
| sync | warn | 0 |

(6 further lines, all `layout`, uncounted — a `2 signatures, ambiguous` join
— under `## Not counted`.)

`lid-rs-shape/docs/intent/conformance.md` (crate-root only, nothing
uncounted):

| Slice | Level | Findings |
|---|---|---|
| lid-rs-shape | warn | 26 |

`lid-rs-pipeline/docs/intent/conformance.md` (crate-root only):

| Slice | Level | Findings |
|---|---|---|
| lid-rs-pipeline | warn | 10 |

(1 further line, uncounted, under `## Not counted`.)

`lid-rs-macros/docs/intent/conformance.md` (its dump is empty, so every
slice it holds — including its own crate-root slice — is zero; demonstrates
a wholly zero document is the ordinary case, not a fault):

| Slice | Level | Findings |
|---|---|---|
| claim | warn | 0 |
| lid-rs-macros | warn | 0 |
| noun_assertion | warn | 0 |

`xtask/docs/intent/conformance.md` (**B3a: `xtask` is the sixth library
member**; its one claim, `EveryGateFixtureFailsItsGate`, is free — no actor,
no subject, no template — so neither S1 nor S2 produces a line for it at
all):

| Slice | Level | Findings |
|---|---|---|
| xtask | warn | 0 |

Findings totals, summed across all six crates above: 116 counted (24 lid-rs,
56 cargo-lid-rs, 26 lid-rs-shape, 10 lid-rs-pipeline, 0 lid-rs-macros, 0
xtask) and 96 uncounted (89 lid-rs, 6 cargo-lid-rs, 0 lid-rs-shape, 1
lid-rs-pipeline, 0 lid-rs-macros, 0 xtask); 212 total, `conform`'s own
current stdout total, over the same six crates `shape_report::crates_of`
already names.

**Every new claim measured conform-clean.** Twenty of the twenty-two
claims below (Phase 2 — A-7 adds one to round 3's own twenty, and round 5's
BLOCKING 2 adds a twenty-second, `TheNoSliceRowComesLastInTheCountTable`)
link no `Traceable` subject at all (plain prose in the When-clause), so
S2-noun's own empty-subject guard makes it a no-op for all twenty. **Two do
have a real, linked subject:** `TheConformanceLevelColumnIsSpelledAsConfigured`
links `Level` (`spelled`'s own parameter — already `Traceable`), and
`S1AndS2LinesAreCountedUnjoinableAndUnmatchableAreNot` (A-7, rewritten
round 5, BLOCKING 1, to a single `shall carry`) links `Outcome`
(`document_text`'s own parameter — gains `#[derive(Traceable)]` at Phase 3,
B-1, not Phase 2). Both subjects are among their own actor's parameter
types, so S2-noun is **satisfied, not skipped** — a finding requires the
subject to be **absent** from the actor's own parameters, which is not the
case for either. Every claim below uses a verb whose lexicon signature is
`*` — `be`, `carry`, `refuse` or `end` — never `return`/`reject`/`emit`/`log`,
so S1 does not apply to any of them regardless of what its own implementer
returns. Each names its own implementer as its `fn@` actor, and that
implementer's own `#[implements]` cites it (Phase 3, below), so S2-op is
satisfied for all twenty-two, once Phase 3 lands each citation.

This is reasoning about the lexicon, not a measurement against a landed
tree — Phase 3 has not run, so no `#[implements]` exists yet. Round 5's
process check (round 6, item 5: this document records only its outcome,
not a transcript — there is no "below the claim list" section for it; the
check itself is a `cargo check`/`cargo run -- conform` pass, run each
round against a throwaway `spec.rs` and reported to the product owner)
makes it a real measurement instead of an inference: with all twenty-two
claims written into a throwaway
`spec.rs` and nothing else changed, `cargo check` compiles them cleanly
(the double-`shall` in the old `S1AndS2LinesAreCountedUnjoinableAndUnmatchableAreNot`,
BLOCKING 1's compile bug, is gone), and `cargo run -- conform` names every
one of them individually, each with exactly one S2-op line reading that its
actor cannot be joined against any in-crate implementer — expected, since
`#[implements]` only lands at Phase 3. No per-claim line names an
unrecognized claim, so the lexicon and lid-rs-macros accept every claim's
wording as written below. What is *not* yet measured, and cannot be until
Phase 3 actually lands each `#[implements]`, is `conformance`'s own row in
the table above staying `0`; the S1/S2/S2-noun analysis above is the
argument for why it will, not a report that it already does.

### Claim disposition

`report`/`outcome_of` carry no claim before this change and none after
(B1/B5/N2) — both stay the claimless compositions Decision "One claim, one
deciding leaf" already lists. Every existing claim about `run`'s argument
rejection, `conform_status`'s three outcomes and `combined_total`'s sum
stays true unchanged: `AnyArgumentIsRejectedByName`,
`TheDenyThresholdCountsS1AndS2FindingsTogether`, `FindingsAtWarnNeverFailTheRun`,
`FindingsAtDenyWithZeroTotalAnswerOk` and `FindingsAtDenyFailNamingTheCombinedTotal`
all describe those three functions exactly as they stand. `parse_dump_lines`,
`claim_row_in`, `claim_row_of`, `ClaimRow` and every claim already cited on
them (`AClaimLineParsesItsNameRolesObjectOwnerAndNegationPastTheVerb`,
`AClaimLineTooShortToCarryItsRolesObjectOwnerAndNegationPastTheVerbIsIgnored`,
`ALineOfNeitherKindIsIgnored`) are **completely untouched by this amendment**
(B2′/N1) — no widened guard, no new field, nothing reworded. `claim_lines`/
`s2_lines_for`/`s1_lines_for` and every claim already cited on them are
likewise unchanged; `PerClaimLines`' own four fields are read by
`outcome_from`/`slice_counts_from` exactly as `outcome_of` already read them
inline.

### Fixtures

Every new function below is pure — parsing, resolving, and rendering
already-parsed or already-read data, none of them calling `dump` (B5) — so
each is driven by a fixture, never a mock. Two kinds:

- **In-memory fixtures** (`spelled`, `slice_counts_table`, `row_line`,
  `no_slice_row`, `finding_lines_section`, `uncounted_lines_section`,
  `document_text`): literal strings, `ClaimRow`/`PerClaimLines` values built
  by the test module's own `claim`/`s1_claim` helpers
  (`cargo-lid-rs/src/conformance/mod.rs:1337`, unchanged by this amendment —
  B2′/R-A5 add no field to `ClaimRow`), and `BTreeMap` literals — the
  existing test module's own style, no filesystem, no process.
- **Scratch-directory fixtures** (`write_document` — round 6, item 9: added
  here, its own two tests write and refuse to write real files —
  `claim_slice`, `slice_counts_from` and `outcome_from` — **A-3:
  `outcome_from` moves here**, since it now calls `slice_counts_from`,
  which calls `claim_slice`, which calls
  `layout::slice_owning`/`layout::slices_of`, real directory reads through
  a real `Project`): `layout::slice_owning`/`layout::slices_of` read a
  companion crate's own key through the `Project`'s own metadata
  (`project.metadata_of(name)`, reading `[package.metadata.lid_rs] companion`) — a `Project` built by hand with no metadata behind it cannot
  answer a companion question at all; there is no `Project::load_graph_at`
  in these fixtures at all, and no real `cargo metadata` subprocess either.
  The model is `shape_report`'s own test module's `metadata`/`package_node`/
  `project`/`project_of` helpers (`cargo-lid-rs/src/shape_report/mod.rs:830-870`)
  together with `companion_workspace` (`:1158-1180`): `Project::from_json`
  parses a **hand-written `cargo metadata`-shaped JSON string** — no
  subprocess — naming each member's manifest directory, target kind and
  `[package.metadata.lid_rs] companion`, while `write_at`
  (`shape_report/mod.rs:916-919`) writes the **real files**
  `layout::slice_owning` reads from disk (`lld.md`, `mod.rs`, a companion's
  own presence file) under `scratch(name)`. **Round 5, advisory 9: every
  one of these helpers is private to `shape_report`'s own `#[cfg(test)]`
  test module (`cargo-lid-rs/src/shape_report/mod.rs:836-920, 1158-1180`) —
  none is `pub`, so none is visible from `conformance`'s own test module,
  and all are copied, not called in place.** This document adds six small
  local helpers beside the test module's existing `claim`/`s1_claim`, each
  copied verbatim from its own `shape_report` original, renamed only where
  `conformance` already owns the name (no shared code between the two
  slices' test modules, the same Decision as the production code above):
  `scratch(name) -> PathBuf` (`shape_report/mod.rs:911-913`, itself a thin
  wrapper on `crate::phase::fixture::scratch`, canonicalized),
  `write_at(root, relative, content)` (`:916-920`),
  `package_node(name, dir, kind, companion) -> String` (`:845-852`),
  `metadata_of(root, packages, shape) -> String` (`:856-865`, always called
  here with `shape: None` — this slice reads no
  `[workspace.metadata.lid_rs] shape` node),
  `project_of(root, packages) -> Project` (`:873-875`), and
  `companion_fixture(name) -> (PathBuf, Project)` mirroring
  `companion_workspace` (`:1158-1180`) exactly — a two-member scratch
  workspace, one library crate (`host`) holding two module slices (`zeta`,
  `mid`) and a companion presence directory, one proc-macro crate
  (`host-macros`) naming `host` as its companion. `metadata`/`project`
  (`shape_report/mod.rs:836-840, 868-870`), `shape_report`'s own two
  shape-node-carrying wrappers, are not copied — this slice never needs a
  `shape` node. There is no `tempfile` dependency anywhere in this design.
  **Round 6, item 9: `write_document`'s own two tests (Phase 5, below) also
  touch the filesystem and belong in this bullet, not the in-memory one
  above — they need no seventh helper:** both drive `write_document`
  through `scratch(name)` alone, one writing an ordinary root and reading
  the file back through `write_at`'s own sibling read, the other pointing
  `crate_root` at a path `write_at` has already written a *file* onto, so
  `fs::create_dir_all("docs/intent")` underneath it fails for a real,
  reproducible reason, not a fabricated one.

The test module's own doc comment
(`cargo-lid-rs/src/conformance/mod.rs:1230-1233`, "Nothing here spawns a
process or touches the filesystem") becomes false the moment `claim_slice`/
`slice_counts_from`/`outcome_from`'s own validators land (A-3: three
functions, not two); Phase 5 rewords it to name all three scratch-directory
fixtures as the exception, the same edit that lands their own tests.

### Phase 2: exact text

Every item below is `pub`, so `missing_docs` (denied, `Cargo.toml:30`) needs
a doc comment on each. `Outcome` does **not** gain `#[derive(Traceable)]`
here (B-1): Phase 2 may only add `#[derive(Spec)]` structs to `spec.rs` and
the one forced `pub mod spec;` edit to `mod.rs` — a changed derive list on
an existing struct is refused by `ForcedEdits` as "not a rename." The
derive lands in the Phase 3 skeleton instead (Phases, below).

```rust,ignore
// cargo-lid-rs/src/conformance/spec.rs, appended by Phase 2:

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
```

### Phases

`conform` carries no `#[implements]`/`#[validates]` on any phase-check's own
path — `grep -rn conform cargo-lid-rs/src/phase/` matches only this LLD's
own three references to it and no `.rs` file (confirmed, review round 3
and 4) — so nothing here can redden a check the gate already runs.

**1 (this amendment) → 2 (derive claims) → 3 (layer-0 skeleton) → 5
(failing-first tests) → 7 (gate, commit). No Phase 4:** every function this
amendment touches is either brand new (nothing existed to descend into a
second time) or, for `outcome_of` and `report` (A2, below — **A-8: both,
never "`report` alone"**), reset uniformly with everything else.

1. **Phase 1.** This section.
2. **Phase 2.** The twenty-two claims above, in
   `cargo-lid-rs/src/conformance/spec.rs`. The module's own `//!` doc
   comment (lines 1-27) gains one sentence: "and the committed per-slice
   count document." `ClaimRow` is untouched (B2′/N1/R-A5): no new field, no
   new parameter threaded through it.
3. **Phase 3. Layer-0 skeleton, one commit.**
   - `Outcome` gains its fifth field,
     `slice_counts: BTreeMap<String, usize>` (round 5, advisory 5:
     scheduled explicitly, beside the derive below, not left implicit),
     and `#[derive(Traceable)]` here (B-1) — not at Phase 2 — since one
     claim above links it as a subject and Phase 3, unlike Phase 2, is not
     restricted to `ForcedEdits`.
   - New: `document_path` (`#[leaf]`, `pub`), `write_document`,
     `claim_slice` (R-A5: one function, no `claim_module_segment`, no
     `prefix` parameter), `spelled`, `slice_counts_from`,
     `slice_counts_table`, `row_line`, `no_slice_row` (A-8: both extracted,
     mirroring `shape_report::row_line`/`no_slice_row` exactly),
     `finding_lines_section`, `uncounted_lines_section`, `document_text`,
     `outcome_from` — twelve new functions (A-8, recounted: round 3's own
     eleven, less one for folding `claim_module_segment` into `claim_slice`,
     plus two for extracting both `row_line` and `no_slice_row` out of
     `slice_counts_table`). Each gets a `todo!()` body
     naming its own parameters in the panic message, in the step-6b form
     (`let _ = (params, …); todo!("…")`), measured shape-clean in both that
     form and its real body (Shape, below) — including `document_path`
     itself, whose `#[leaf]` mark and step-6b body were measured together,
     not assumed; and `claim_slice`, whose real body was written in its
     single, plainest form — `let segment = claim.name.split("::").nth(1)?; layout::slice_owning(project, crate_root, &crate_root.join("src").join(segment))`
     — never reshaped for its own classification (R-A5, above; Decisions,
     "`claim_slice` reads a claim's own module segment," above — round 6,
     item 7: was "below").
   - **N5/R-A5: `parse_dump_lines`, `claim_row_in`, `claim_row_of` and
     `ClaimRow` are untouched by this amendment and are not reset to
     `todo!()` at all** — A2's own "no exception" rule (below) covers every
     **changed** body, and none of these four is changed by this amendment.
   - **A2: no exception for `outcome_of`/`report`; both reset (A-8).**
     `outcome_of`'s own body changes (Design, "Writing," above: its local
     `per_claim` widens from `Vec<PerClaimLines>` to
     `Vec<(ClaimRow, PerClaimLines)>`, and its trailing struct literal
     becomes one call to `outcome_from`) and resets to `todo!()` at Phase 3
     like `report`, the uniform convention this document's own S1 amendment
     already established (Decisions, "S1, supersedes R5/V3," above).
     `outcome_of`'s own signature is **unchanged** (N2): `-> Result<Outcome, String>`, exactly as declared today; `report`'s is unchanged too.
   - `cargo check --all-targets` and `cargo lid-rs shape` both pass at this
     phase's own exit (the Phase 3 exit check "Phase plan," above).
4. **No Phase 4.**
5. **Phase 5. Failing-first tests.** Every one of the twenty-two claims is
   red through its own `todo!()`, on its own path. **Round 5, advisory 3:**
   the count of new `#[cfg(test)] mod tests` fns is not the claim count —
   one fn below validates two claims (the order claim and the routing
   claim; check 14 lets a test cite several, named for either) — so
   twenty-two claims are validated by exactly **twenty-one** new fns,
   listed below in full:
   - `the_document_is_docs_intent_conformance_md_under_the_crate_root` —
     `document_path(Path::new("/ws/lid-rs-shape"))` equals
     `/ws/lid-rs-shape/docs/intent/conformance.md`.
   - `writing_the_conformance_document_creates_its_directory_on_demand` /
     `a_failed_conformance_write_is_refused_naming_the_path` — a
     `scratch(name)`-based fixture (round 6, item 9: named the real helper,
     not the nonexistent `scratch_crate`): the first writes into a crate
     root whose `docs/intent` does not yet exist and reads the file back;
     the second points `crate_root` at a path that cannot hold a directory
     and asserts the refusal names it.
   - `the_claims_module_segment_determines_its_slice` — **A-6: states each
     case's own `crate_root`, matching the `companion_fixture` (Fixtures,
     above) it runs against:** a claim named `"host::host_macros::spec::Foo"`,
     called with `crate_root = <root>/host`, resolves to `"host-macros"`
     through the companion key; one named `"host::zeta::spec::Bar"`, same
     `crate_root`, resolves to `"zeta"`; one named `"host_macros::spec::Baz"`
     (a crate-root claim — its own second segment, `spec`, names no
     intermediate module, A-6's own correction), called with
     `crate_root = <root>/host-macros`, resolves to `"host-macros"` through
     the fallback (`owner_of_candidate`'s own crate-root answer for a
     segment no slice of `host-macros` itself claims). Kills a mutant that
     reads the wrong segment or skips the `layout` resolution.
   - `the_conformance_level_column_is_spelled_as_configured` —
     `[spelled(Level::Warn), spelled(Level::Deny)]` equals `["warn", "deny"]`.
   - `every_layout_slice_has_a_conformance_count_starting_at_zero` /
     `a_claim_naming_a_slice_the_crate_holds_no_document_for_still_gets_a_count`
     — the `companion_fixture`: `slice_counts_from` with an empty
     `per_claim` answers `zeta`/`mid` (its two module slices) at `0`; one
     claim naming `host_macros`'s own companion module gains a third row
     at its own count, `zeta`/`mid` still `0`.
   - `a_slices_conformance_count_is_its_claims_s1_and_s2_findings_together`
     — **A-2: the same slice also carries one unjoinable and one unmatchable
     line, and the assertion stays `3`** — a fold that counted all four
     `PerClaimLines` fields, not only `s1`/`s2`, would answer `5` and fail
     this fixture, where the round-3 fixture (two fields only) could not
     have caught it.
   - `a_claim_attributed_to_no_slice_folds_into_the_no_slice_count` —
     **R-A5 widens this to two cases:** a claim named outside any module
     `layout::slice_owning` can resolve (e.g. `"host::spec::Foo"` in a
     fixture with no crate-root slice of that name) folds its own count
     under `"(no slice)"`; and a `ClaimRow` named with no `::` at all
     (`"onlyoneword"`, directly constructed) does too — **round 5, advisory
     9: this test still runs inside the `companion_fixture` scratch
     `Project`**, since `slice_counts_from` itself unconditionally calls
     `layout::slices_of` to zero-seed the map before folding any claim in;
     only this one row's own `claim_slice` call never reaches
     `layout::slice_owning`, not the fixture as a whole. Neither case is
     dropped.
   - `the_conformance_count_table_has_one_row_per_slice_at_the_given_level`
     — `slice_counts_table` over `{"catalog": 2, "phase": 0}` at
     `Level::Deny` equals the literal **four**-line table (header, separator,
     one row each — round 5, blocking 2: this fixture's own table is four
     lines, not three) with both data rows at `deny`. (Round 6, item 2:
     this fixture holds no `(no slice)` key, so it can assert nothing
     about a `(no slice)` row — dropped the vacuous "neither named
     `(no slice)`" clause. That fact is `the_no_slice_row_comes_last_in_the_count_table`'s
     own fixture (b), below: `{"(no slice)": 0, "catalog": 2}` answers no
     row naming `(no slice)` at all.)
   - `the_no_slice_row_comes_last_in_the_count_table` (round 5, blocking 2:
     new, cited on `slice_counts_table`) — two fixtures: over
     `{"(no slice)": 3, "catalog": 2, "phase": 0}` at any level,
     `slice_counts_table`'s own answer names `(no slice)` exactly once, as
     its last row, with `3`; over `{"(no slice)": 0, "catalog": 2}`, no row
     names `(no slice)` at all.
   - `the_no_slice_row_carries_its_count_above_zero` (round 5, blocking 2:
     renamed from `the_no_slice_row_ends_the_table_above_zero` — the claim
     it validates no longer states a table position, only the row's own
     content; round 6, item 8: renamed again, from
     `the_no_slice_row_carries_its_count_only_above_zero` — its sentence
     states only the above-zero case, and "only" is
     `no_unattributed_claim_means_no_no_slice_row`'s own fact, not this
     one's) — **its own fixture holds an ordinary entry beside `(no
     slice)`, at `Level::Deny`:** `no_slice_row` over `{"catalog": 2,
     "(no slice)": 3}` at `Level::Deny` answers one row naming `(no
     slice)` with `3`, spelling `deny` in it (round 6, item 1: run at
     `Deny`, not `Warn`, so a body that hard-codes `warn` or otherwise
     ignores its own `level` parameter fails). A body that summed the map
     (`2 + 3 = 5`) fails this fixture too, but **a body that read the
     map's first entry would not** (round 6, item 1: the stated reason
     above was false) — `BTreeMap` sorts `"(no slice)"` (`0x28`) before
     every ordinary slice name, so `.iter().next()` already answers
     `("(no slice)", 3)` here, passing by coincidence, not because it read
     the reserved key. That bug is instead caught by
     `no_unattributed_claim_means_no_no_slice_row`'s own `{"catalog": 2}`
     fixture below, where `"(no slice)"` is absent and the correct answer
     is `""`: a first-entry body answers a `catalog` row instead, and
     fails there.
   - `no_unattributed_claim_means_no_no_slice_row` — **its own fixture holds
     an ordinary entry too:** `no_slice_row` over `{"catalog": 2}` answers
     `""`; over `{"(no slice)": 0}` (no ordinary entry) also answers `""`.
   - `the_finding_lines_section_is_a_blank_line_then_each_sorted_line_dash_prefixed` /
     `a_document_with_no_counted_finding_has_no_finding_section` —
     `finding_lines_section(vec!["b: S2-op: …".into(), "a: S1: …".into()])`
     equals `"\n- a: S1: …\n- b: S2-op: …\n"` (sorted, not input order); the
     empty vector answers `""`.
   - `uncounted_lines_follow_under_their_own_heading_sorted` /
     `no_uncounted_line_means_no_uncounted_heading` — the same two fixtures
     through `uncounted_lines_section`.
   - `the_conformance_document_opens_with_the_crates_header_and_the_generated_notice`
     / `the_conformance_document_ends_in_exactly_one_newline` —
     `document_text("demo", Level::Warn, &Outcome::default())`'s first four lines equal the header/blank/
     notice/blank sequence; the whole answer's last two characters are
     `"|\n"`, never `"|\n\n"`.
   - `the_full_document_order_is_header_table_counted_then_uncounted` —
     **A-7, round 5 advisory 3: one fn, carrying this one name, validates
     both `TheFullDocumentOrderIsHeaderTableCountedThenUncounted` (the order
     claim) and `S1AndS2LinesAreCountedUnjoinableAndUnmatchableAreNot` (the
     routing claim)** (check 14: a test may cite several, named for
     either — this one is named for the order claim, not a second,
     `s1_and_s2_lines_are_counted_unjoinable_and_unmatchable_are_not` fn),
     an `Outcome` with one line in each of its four `Vec<String>` fields
     and, for its fifth field (round 6, item 6: stated explicitly —
     `Outcome` has five fields, and the other four alone leave
     `slice_counts` unstated), `slice_counts` holding one entry,
     `{"catalog": 1}`, so `slice_counts_table`'s own row in the answer is
     real, not an empty table: `document_text`'s answer has the header and
     count table first; both the `s1` and the `s2` line's own `- ` text next, strictly
     before `## Not counted`; both the `unjoinable` and the `unmatchable`
     line's own text strictly after it, and nothing of either kind on the
     wrong side. `TheFindingLinesSectionIsABlankLineThenEachSortedLineDashPrefixed`
     (round 5, advisory 2: renamed) stays about `finding_lines_section`'s own
     sort alone (A-7): `finding_lines_section` never itself sees the count
     table, so it cannot state anything about ordering relative to it.
   - `the_outcome_is_the_per_claim_lines_flattened_across_every_claim` —
     **the fold fixture carries all four fields per claim**, not only
     `s1`/`s2`: two claims, each with one line in each of `s1`, `s2`,
     `unjoinable` and `unmatchable`, in the `companion_fixture` (**A-3: a
     real, named `Project`, not an in-memory value** — `outcome_from` now
     calls `slice_counts_from`): `outcome_from`'s answer carries both
     claims' own lines in each of `Outcome`'s four `Vec<String>` fields, in
     claim order, none dropped or duplicated, **and its own `slice_counts`
     equal to `slice_counts_from`'s own answer over the identical input**
     (A-3: the validator asserts `slice_counts` too, not only the four
     `Vec<String>` fields).
6. **Phase 6.** The phase-7 agent's own seat (no separate hand commit — "No
   Phase 6 under the agents," workspace memory).
7. **Phase 7.** Implement every leaf and dispatcher above the two-fixture
   way its own Phase 5 validator already specifies. The seat ends its
   implement turn with a `READY:` line, not the commit line: **B4** — the
   Phase 7 stop hook's own `integrity::outside_policy_clean` admits only
   each phase's own staged paths plus every library member's `trace.md` and
   `shape.md`; a freshly-written `conformance.md` is neither, and would be
   refused as changed outside the staged set. The PO does **not** run
   `conform` before this commit. **N3: the PO also runs `cargo run -p cargo-lid-rs -- shape` once at this phase's own exit (already required,
   Phase 3 exit check) and again immediately before resuming the seat for
   its commit turn** — `document_path`'s own `#[leaf]`/`pub` mark moves
   `cargo-lid-rs`'s own Pinned-table row (**A-8: `| conformance | 0 |`
   already exists at `cargo-lid-rs/docs/intent/shape.md:427`, so this is
   `0`→`1`, not absent→`1`**); nothing ratchets the Pinned table
   (`shape_slice_rows`/`free_mark_rises` read only the Findings table,
   `phase/mod.rs` ~1886-2007), but a stale `shape.md` left over from before
   Phase 3's own skeleton would still make the gate's own `Step::Shape`
   regenerate it mid-gate and **rekey the job** ("Gate rewriting shape.md
   rekeys the job," workspace memory) — running `shape` by hand first keeps
   the committed `shape.md` current going into the gate, so `Step::Shape`
   finds nothing to rewrite. The seat's own gate runs and commits Phases
   2-7's code alone. Only *after* that commit does the PO run `cargo run -p cargo-lid-rs -- conform` over the worktree — **A-8/Behaviour, below: this
   writes six tracked files** — `git add`s the six new
   `docs/intent/conformance.md` files, diffs the written tables against
   this section's own exact-test tables above (Owner ruling 6: this is the
   seeding, not merely a smoke check), then makes a **separate** hand
   commit, `docs: seed conformance.md with the branch build's own counts (Owner ruling 6)` — gated by hand (`cargo lid-rs phase-check 7` a second
   time confirms nothing else moved). This change does not touch
   `phase::policy`/`phase::integrity` to admit `conformance.md` into the
   staged or tolerated set — that is the later `phase`-slice change's own
   concern (Deferred item 9, above; N11, Landing obligations, below, adds
   the operational hazard this leaves in the meantime).

### Landing obligations (counts-doc)

**B6/N10/A-1.** Three README hunks describe a state this change ends; each
is a PO `docs:` commit at landing, line-neutral per hunk — the same
physical line count before and after, so nothing else in the file shifts.
Every hunk below keeps the identical `([§11.x](url))` bracketed links the
original text already carries — plain inline markdown links with an
explicit URL, never a bare `[Name]` rustdoc would try to resolve as an
intra-doc link; confirmed by running `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -q --no-deps --document-private-items -p cargo-lid-rs` after drafting them here (N12,
exit code reported with this document's own finish checks). Every code span
below stays on one line, save one: README's own `cargo`/`test` span (the
**second** hunk's own last line, not the third — round 5, blocking 3
corrects this document's own earlier mislabel) is left split exactly where
the real, untouched `README.md:1905` already splits it — an attempt to
rejoin it inside the hunk (this document's own round-4 text) left a
duplicated, stray `` test`'s `` where the untouched line 1905 begins, since
that hunk's own declared range stops at 1904 and never touches 1905 at all;
a markdown code span may legitimately carry a line break within it, so
nothing here needed rejoining in the first place.

`README.md:1270-1276` (7 lines), replace with:

```text
**`[workspace.metadata.lid_rs]`** — LID-rs's own knobs, read by the tool. The
`level` knobs are ramps: a brownfield crate starts at `warn` and flips to
`deny` when a slice's count has been zero for a while
([§3.7](https://bradvoth.github.io/lid-rs/spec/mapping.html)). The shape
ramp's counts are committed in each crate's own `docs/intent/shape.md`, a
sibling of `trace.md` ([§11.2](https://bradvoth.github.io/lid-rs/spec/layout.html)).
Conformance's own counts are committed the same way, at `docs/intent/conformance.md`; runtime has no committed ledger yet.
```

`README.md:1897-1904` (8 lines; round 5, blocking 3: read against the real
`README.md:1895-1906` — real line 1904 ends mid-span, `` `cargo ``, and the
untouched real line 1905 begins `` test`'s output is… ``, closing it; this
hunk leaves 1905 untouched, so its own last line must end at the identical
point, or the closing `` test`'s `` on 1905 duplicates what this hunk
already closed — the round-4 text closed the span early, on this hunk's own
last line, and so left a stray, duplicated `` test`'s `` where 1905 begins;
fixed by ending this hunk's own last line exactly where 1904 does), replace
with:

```text
row as its validators. There is no shape section and no conformance section
inside `trace.md` itself. Shape's counts are committed instead, one document
per crate at `docs/intent/shape.md` ([§11.1](https://bradvoth.github.io/lid-rs/spec/layout.html)),
written by `cargo lid-rs shape` because `lid-rs` cannot depend on
`lid-rs-shape` without a cyclic package edge through `intent_graph!()`'s own
emission. Conformance's own counts are committed the same way, one document
per crate at `docs/intent/conformance.md`, written by `cargo lid-rs conform`;
it still has no ratchet step reading that document back. And `cargo
```

`README.md:1802` (1 line — N10's "extend an existing entry": the layout
tree already has one row for `shape.md`; widen its own first column rather
than add a second row; **round 5, advisory 7: aligned to column 32, counted
directly off the real, untouched rows at `README.md:1799-1801` (`hld.md`/
`lexicon.toml`/`trace.md`, each with its own description starting at that
column) — round 4's own "column 31" was uncounted. Kept true for `shape.md`
and not claimed for `conformance.md`: `shape.md` really is regenerated by
the Phase 7 gate's own `Step::Shape`; no gate step runs `conform` (Deferred
item 9), so `conformance.md` is only ever written by hand, by
`cargo lid-rs conform`**), replace with:

```text
    shape.md, conformance.md   generated per crate, committed; shape.md regenerated by the Phase 7 gate, conformance.md written by `cargo lid-rs conform` (§11.2)
```

All three hunks are PO `docs:` commits, not part of this change's own
Phase 7 (B4) — the phase agent's own path policy has no reason to touch
`README.md`.

**N11 (operational hazard).** Until the later `phase`-slice change adds
`docs/intent/conformance.md` to `policy::tolerated_document_paths`, a hand
`cargo lid-rs conform` run — the one this section's own Phase 7 item
prescribes — leaves six tracked files changed in the working tree. If that
run is left in place, **another branch's own next Phase 7 stop is refused**
the identical way a freshly-written `conformance.md` would be refused
inside this change's own Phase 7 (`integrity::outside_policy_clean`,
above) — the hazard is not unique to this branch, it is live in any
worktree the moment one hand `conform` run's own output is left
uncommitted and un-reverted. The PO reverts them with `git checkout -- '*/docs/intent/conformance.md'` immediately after every hand run that is
not itself the seeding commit — a diagnostic `conform` run (checking the
exact test's own numbers, say) must never be left in the tree. Deferred
item 9 (above) already routes the `tolerated_document_paths`/
`library_member_documents` addition itself to the later `phase`-slice
change, alongside the ratchet step it names (A-4).

## Amendment 2026-09-25 (arrow-whitespace)

**Owner decision, 2026-09-25, Q10 = A.** `template_matches`'s arrow strip (`cargo-lid-rs/src/conformance/mod.rs:862-869`) reads `bound.strip_prefix("-> ").unwrap_or(&bound)` — the arrow followed by exactly one space. `well_formed` (`lid-rs-macros/src/claim/lexicon.rs:217-218`) admits any template beginning `->`, spaced or not: its own `entry.starts_with("->")` never checks for a following space. A template written `->{object}` is therefore admitted at the derive and unmatchable at S1 — the strip fails on it, the unstripped text does not parse as a `syn::Type`, and every implementer of that verb is reported Unmatchable, provided none of the verb's other templates match it instead — never a finding. No claim covers this (Deferred item 19, closed below).

**The design.** Measured: `syn::parse_str::<syn::Type>(" Session")` and `syn::parse_str::<syn::Type>("  u32")` are both `Ok` — `syn::parse_str` tokenizes through `proc-macro2`, which skips leading whitespace on its own. Trimming whitespace after the arrow therefore changes no verdict, and the fix is the minimal `bound.strip_prefix("->").unwrap_or(&bound)`: strip the arrow, nothing else; whatever whitespace, if any, follows it reaches `syn::parse_str` unchanged and is skipped there. Measured, not argued, per the standing "No classifier-steering" decision above: this exact line, written into `template_matches` in place of the old one, adds no row to `cargo-lid-rs/docs/intent/shape.md` when checked with `cargo run -p cargo-lid-rs -- shape` — the identical zero-finding leaf the old body already was; the Phase 3 skeleton form (below) measures the same way. The Shape table row for `template_matches` (below) keeps its Flow/Leaf and signature cells unchanged — the construct that trips its own F3 classification (`syn::parse_str::<syn::Type>(..).ok()`, further down the same body) is untouched — but its Role cell now lists both cited claims.

**The claim (Phase 2).** One new claim, beside `ANoWrittenReturnIsReadAsUnit` in `cargo-lid-rs/src/conformance/spec.rs`:

```rust,ignore
/// When [`template_matches`](fn@crate::conformance::template_matches) is
/// given a template whose arrow has no following space, the verdict it
/// answers shall equal the verdict it answers for that same claim and
/// return when the arrow does have one.
#[derive(Spec)]
pub struct AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace;
```

Verified: appended to `spec.rs`, `cargo check -q -p cargo-lid-rs` exits 0 with no derive refusal — the sentence compiles as written.

**Phase 3.** `template_matches` gains the citation, `#[implements(spec::ANoWrittenReturnIsReadAsUnit, spec::AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace)]`, and its body resets to the skeleton form:

```rust,ignore
fn template_matches(template: &str, claim: &ClaimRow, returns: Option<&str>) -> TemplateVerdict {
    let _ = (template, claim, returns);
    todo!("template_matches")
}
```

Measured (`cargo test -p cargo-lid-rs --lib conformance::`, this body in place): 7 existing validators go collaterally red. `a_no_written_return_is_read_as_unit` calls `template_matches` directly (`cargo-lid-rs/src/conformance/mod.rs:2823-2826`); the other six reach it through `s1_verdict` — `a_match_outranks_an_unmatchable_template_which_outranks_no_match`, `a_non_citing_edge_contributes_no_s1_line`, `each_citing_edges_no_match_verdict_becomes_its_own_s1_finding`, `every_citing_edge_is_checked_not_only_the_first`, and both `per_claim_lines_composes_s1_and_s2_findings_with_their_deduped_unjoinable_lines` tests (the plain one and its `_with_no_actor` sibling). Expected; `phase-check 5` checks only its own red set. Five functions become `dead_code`, and `TemplateVerdict`'s `Match`/`Unmatchable` variants go unconstructed: `matching_verdict`, `nomatch_verdict`, `unmatchable_verdict`, `always_matches` and `last_path_segment` — each an uncited helper reached only through `parsed_verdict`'s own body, itself untouched by this change. Expected, listed here, never suppressed. `bound_template` and `parsed_verdict`, `template_matches`'s own two callees, do **not** go dead. `#[implements]` registers its cited item by string name from a `const _` block inserted as the first statement inside the decorated function's own body (`lid-rs-macros/src/expand.rs:271`, the registration itself at `:483-498`) — it references the function from no static, so why this keeps the two callees warning-free is not established here. What was measured: with `template_matches` at `todo!()`, `bound_template` and `parsed_verdict` raise no `dead_code` warning, while the five helpers above do. Nothing on the `registry_dump_for_tooling` path (`lid-rs/src/graph/mod.rs:327-341`) calls `template_matches`: the dump only iterates `SPECS`/`IMPLEMENTATIONS`/`VALIDATIONS` and prints their own fields.

**Phase 5.** One validator, `an_arrow_with_no_following_space_answers_the_same_verdict_as_one_with_a_space`, reusing the existing `s1_claim` fixture helper (`cargo-lid-rs/src/conformance/mod.rs`, tests module):

```rust,ignore
#[test]
#[validates(spec::AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace)]
fn an_arrow_with_no_following_space_answers_the_same_verdict_as_one_with_a_space() {
    let claim = s1_claim(REJECTS, SESSION, AUTH, RETURN);
    assert_eq!(
        [template_matches("->{object}", &claim, Some("Session")), template_matches("-> {object}", &claim, Some("Session"))],
        [TemplateVerdict::Match, TemplateVerdict::Match],
    );
}
```

`SESSION` (`crate::auth::Session`) binds `{object}` to its own last segment, `Session`, so both bound templates, `->Session` and `-> Session`, parse to the same type and match the written actual `Session`. Measured red against the OLD body: `[Unmatchable, Match]` where `[Match, Match]` is expected — the literal strip `"-> "` fails on `"->Session"`, which then fails `syn::parse_str::<syn::Type>`. Measured green against the new body: both spellings answer `Match`.

**Phase 7.** Implements the body, line 864 the only change from what stands at `cargo-lid-rs/src/conformance/mod.rs:862-869` today:

```rust,ignore
fn template_matches(template: &str, claim: &ClaimRow, returns: Option<&str>) -> TemplateVerdict {
    let bound = bound_template(template, claim);
    let normalized = bound.strip_prefix("->").unwrap_or(&bound);
    let actual = returns.unwrap_or("()");
    let parsed_template = syn::parse_str::<syn::Type>(normalized).ok();
    let parsed_actual = syn::parse_str::<syn::Type>(actual).ok();
    parsed_verdict(parsed_template, parsed_actual)
}
```

## Shape

**Visibility and classification.** Every item is private except `run`
(`pub`, flow) and, **added 2026-09-25 (counts-doc, N4)**, `document_path`
(`pub`, leaf, `#[leaf]` — Decision, "Visibility," above). A private item may
still carry `#[implements]` and be a claim's intra-doc-link target —
`cargo doc --document-private-items` (already in the gate) resolves it.
Each row below names **flow** or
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
| `table_of(node: Option<Foreign<'_, Value>>) -> Result<Map<String, Value>, ConformanceError>` | **flow**, 3-arm dispatcher | Every arm a single call: the positive arm on `table`, bound directly in the `Value::Object(table)` pattern; the refused arm on `other.into()`, `Foreign<'a, T>`'s own `From<&'a T>` (Behaviour, "Configuration"). Params/Ok-type audited: `Option<Foreign<'_, Value>>` and `Map<String,Value>`, neither denied. |
| `empty_table() -> Result<Map<String, Value>, ConformanceError>` | leaf | `Ok(Map::new())` — nested call, forced leaf; arity 0. |
| `malformed_conformance_node(other: Foreign<'_, Value>) -> Result<Map<String, Value>, ConformanceError>` | leaf | Needs `format!`; arity 0. |
| `level_of(value: Option<Foreign<'_, Value>>) -> Result<Level, ConformanceError>` | **flow**, 2-arm | Audited: `Option<Foreign<'_, Value>>` unwraps to `Foreign<'_, Value>`, not denied; Ok-type `Level`, not denied. |
| `level_spelled(spelled: Foreign<'_, Value>) -> Result<Level, ConformanceError>` | **flow**, 3-arm dispatcher over string-literal *patterns* (invisible to F5) | Audited: `Foreign<'_, Value>` param, `Level` Ok-type, neither denied. |
| `malformed_level(spelled: Foreign<'_, Value>) -> Result<Level, ConformanceError>` | leaf | Needs `format!`; arity 0. |
| `ClaimRow` | — | `name`, `actor`, `subject`, `object`, `owner`: `String`; `negated`: `bool`; `templates`: `Vec<String>` (**amended 2026-09-24, step 6b** — was `name`, `actor`, `subject` alone; PO ruling 1). **Untouched by counts-doc (B2′, replacing B2 and its round-2 `file` field — review round 3, N1):** attribution reads the module segment already present in `name`, never a new field. `verb` is still not stored — nothing in either check reads it (S1 dispatches on the verb's own *templates*, already resolved by the derive, never re-reading the verb string itself). |
| `ImplEdge` | — | `spec`, `item`, `file`: `String` — owned here, not `mapping::EdgeRecord`. |
| `dump(project: &Project, package: &str) -> Result<String, String>` | leaf (literal argument array) | The one subprocess call; carries no claim, exempted from check 12 (Decision, "Measuring the subprocess composition"). |
| `parse_dump_lines(output: &str) -> (Vec<ImplEdge>, Vec<ClaimRow>)` | leaf (tuple tail) | Two independent `filter_map`s, each closure invisible to F3 (not the chain's final call); arity 0. |
| `impl_edge_in(line: &str) -> Option<ImplEdge>` | leaf | ≤2 arms. |
| `claim_row_in(line: &str) -> Option<ClaimRow>` | leaf | ≤2 arms. **Amended 2026-09-24 (step 6b):** guard widens from `rest.len() >= 5` to `rest.len() >= 8` (Decision, "A cross-version dump is out of scope, extended to S1's own fields"). **Amended again 2026-09-24 (change C):** guard narrows from `rest.len() >= 8` to `rest.len() >= 7`, `trigger` no longer a field to carry past ("Change C of the three-role decision: the CLAIM line is read without a trigger," "The field mapping," above). |
| `impl_edge_of(fields: &[&str]) -> ImplEdge` | leaf (struct literal) | Arity 0. |
| `claim_row_of(fields: &[&str]) -> ClaimRow` | leaf (struct literal) | **Amended 2026-09-24 (step 6b).** Reads `fields[0]`, `fields[3]`, `fields[4]`, `fields[5]`, `fields[6]`, `fields[7]` (`name`/`actor`/`subject`/`object`/`owner`/`negated`, the last compared `== "true"`) and `fields[8..]` (`templates`, collected owned); `fields[1]`/`fields[2]` (`verb`/`trigger`) are read past, not stored. **Amended again 2026-09-24 (change C):** reads `fields[0]`, `fields[2]`, `fields[3]`, `fields[4]`, `fields[5]`, `fields[6]` (`name`/`actor`/`subject`/`object`/`owner`/`negated`) and `fields[7..]` (`templates`); `fields[1]` (`verb` alone) is read past, not stored. Arity 0. |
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
| `Outcome` | — | `s1`, `s2`, `unjoinable`, `unmatchable`: `Vec<String>` — **amended 2026-09-24 (step 6b):** `s1` and `unmatchable` are new, their first real writer (Behaviour, "Output and exit status"); `s2`/`unjoinable` unchanged in shape from change B. `s2`'s own doc comment (reworded at change B's own Phase 3, above) is unaffected — S1 contributes to `s1`/`unmatchable`, never to `s2`. **Amended again 2026-09-25 (counts-doc, N2):** gains a fifth field, `slice_counts: BTreeMap<String, usize>`. Gains `#[derive(Traceable)]` too, but **at Phase 3, not Phase 2 (B-1, review round 4)** — Phase 2's own `ForcedEdits` policy (`phase/mod.rs:1451`; `phase/policy.rs:1437-1484,1664`) admits only function/type renames and the one forced `pub mod spec;` insertion, and a changed derive list on an existing struct is refused as "not a rename"; `derive(Spec)`'s own expansion (`lid-rs-macros/src/expand.rs:44-75`) emits no compile-time reference to a claim's subject type for a `*`-signature verb, so nothing needs the derive to exist before Phase 3 either. `S1AndS2LinesAreCountedUnjoinableAndUnmatchableAreNot` (below) links it as a subject once the derive lands — nothing links it today. A struct's own field list is not a function signature `ShapeAgrees` audits, so this widening needs no Phase-1-through-Phase-3 straddle the way a function's own return type would (N2's own point, generalised). |
| `PerClaimLines` | — | `s1`, `s2`, `unjoinable`, `unmatchable`: `Vec<String>` — **new, step 6b.** One claim's own contribution to all four `Outcome` fields, plain data like `ClaimRow`/`ImplEdge`/`Config`; no claim of its own. |
| `claim_lines(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], prefix: &str, root: &Path) -> PerClaimLines` | leaf (struct-literal tail) | **New, step 6b; simplified R-S1-1** (no longer calls `s2_op_join` — `s1_lines_for` reads only `claim`/`edges`/`signatures`/`root`). **Own claim (R-S1-4):** `PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines` — composes `s2_lines_for` and `s1_lines_for`, dedupes the two unjoinable lists via `combine_unjoinable`. Arity 0. |
| `outcome_of(project: &Project, crate_: &shape_report::Crate) -> Result<Outcome, String>` | leaf (composition) | **Signature completely unchanged by this amendment (N2, review round 3, reversing the round-2 text's own widening).** `ShapeAgrees` matches this row's first cell against the function's *current* declared source (the `conform_status` constraint, Decision "`conform_status`'s own signature is never widened," above — round 6, item 7: was the stale self-reference "Decision-3144"); `outcome_of` keeps `-> Result<Outcome, String>` exactly. Body **does** change (Decision, "`outcome_of` keeps its own name," above, B-2/A-8): `dump` + `parse_dump_lines`, `owned_by_crate`-scoped, `claim_lines` per claim, paired locally with its own `ClaimRow` into a widened `per_claim: Vec<(ClaimRow, PerClaimLines)>` — today's real local variable (`mod.rs:1155`) is `Vec<PerClaimLines>` alone, the lines with no claim beside them; this amendment pairs each claim's own row in, so attribution can read its name. Its own trailing struct literal is replaced by one call, `outcome_from(project, &crate_.root, &per_claim)` (R-A5: no `prefix` argument) — `Outcome` itself, not `outcome_of`'s signature, is what widens (below). Keeps its own name and its own `.cargo/mutants.toml` exemption (Decision, "`outcome_of` keeps its own name," above). As an existing function whose body text changes, it resets to `todo!()` at Phase 3 like `report` (Phases, counts-doc, below). Carries no claim (Decision, "One claim, one deciding leaf"), same as before this amendment. Arity 0. |
| `outcome_from(project: &Project, crate_root: &Path, per_claim: &[(ClaimRow, PerClaimLines)]) -> Outcome` | leaf (struct-literal tail, four `flat_map`s plus one call to `slice_counts_from`) | **New (counts-doc, N2: never existed before this amendment, so no row conflicts with a widened signature; R-A5: no `prefix` parameter — the same redundancy `claim_slice` drops, above).** Own claim, `TheOutcomeIsThePerClaimLinesFlattenedAcrossEveryClaim` — `outcome_of`'s own former inline flatten, extracted verbatim, over its own local `per_claim`, plus `slice_counts_from`'s own answer folded into the fifth field. Arity 0. |
| `report(project: &Project) -> Result<(), String>` | leaf (composition) | `config_of`, `shape_report::crates_of` (reused), `outcome_of` per crate (**unchanged in name and signature, B5/N2**), prints all four `Outcome` fields, `document_text(&member.name, config.level, &outcome)` written through `write_document` per crate before any refusal (**new, counts-doc; B1: no claim of its own** — the writing-before-refusal order is design prose, Design "Writing," counts-doc, above, not a claim; `crates_of`'s own `ThePopulationIsEveryLibraryMemberAtItsManifestDirectory` already claims the population; round 5, advisory 10: `report` passes `outcome` whole, never extracting `slice_counts` itself, since `document_text` no longer takes it as a separate parameter), `combined_total(outcome.s1.len(), outcome.s2.len())` into `conform_status` (**amended 2026-09-24, step 6b** — was `conform_status(level, s2_total)` directly). Carries no claim (Decision, "One claim, one deciding leaf"), unchanged. Resets to `todo!()` at Phase 3 (A2, "no exception"). Arity 0. |
| `combined_total(s1_total: usize, s2_total: usize) -> usize` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — a bare `+` expression, not a call | **Own claim (R-S1-6), `TheDenyThresholdCountsS1AndS2FindingsTogether`** — re-cited here from `conform_status`, whose own signature this amendment does *not* touch (below). Arity 0. |
| `conform_status(level: Level, total: usize) -> Result<(), ConformanceError>` | leaf (`format!` in the refusal arm) | **Signature unchanged by this amendment (R-S1-6 reverses the fourth review's own widening; R-S1-12 corrects a second over-application).** Today's real, already-landed signature, untouched — but the **body is reset to `todo!()` at Phase 3 like every other new-or-changed body** (S1, supersedes R5/V3, above), not left kept, because `FindingsAtDenyFailNamingTheTotal`'s own observable output genuinely changes (below) and its validator must be provably red for that reason, the same discipline every other renamed claim in this document gets. Restored at Phase 7 with `Err(format!("{total} S1+S2 findings at conformance level deny"))` — the refusal's own new exact wording (R-S1-6/R-S1-12). `FindingsAtWarnNeverFailTheRun` and `FindingsAtDenyWithZeroTotalAnswerOk` are **not renamed** (R-S1-12): `conform_status` sees only an opaque `total` and never observes whether it is "combined," so both sentences stay word-for-word true once `total` is `combined_total`'s own answer — only `FindingsAtDenyFailNamingTheTotal` names what changes (the refusal's own wording). Takes no `unjoinable`/`unmatchable` count at all — a signature fact, not a claim (Decision). Arity 0 (a single `if`). |
| `no_arguments(args: &[String]) -> Result<(), ConformanceError>` | leaf (`Err(format!(...))`) | Two arms, safely under `dispatch_arms`. |
| `run(args: &[String]) -> Result<(), ConformanceError>` | **flow** (the crux) | `pub`. `no_arguments(args)?; let project = Project::load()?; report(&project).map_err(ConformanceError::from)`. Audited: `&[String]`/`()` neither denied (Behaviour, "The crux"). |

**Shape, step 6b (S1) — every row verified against the real classifier**, the
same discipline the step 5 revision established (Decision, "Shape rows
verified against the real classifier"): every function below was written in
its natural form into a scratch crate depending on `lid-rs-shape` by path
(`scratchpad/s1verify`), then run through the real `lid_rs_shape::classify`/
`check`, `dispatch_arms = 3`. Result: **zero** `classify()` findings, **zero**
`check()` findings — the slice's own zero baseline holds. (One table, continued
from above — `lld-check`'s `table_at` drops only the first header and
separator pair; a second one would itself read as two headerless rows.)

| `S1Gate` | — | `Skip`, `NothingToBind`, `Applies` — the claim-level applicability gate (Behaviour, "Applicability"). Derives `Traceable` (R-S1-15), the same convention `TemplateVerdict`/`ActorJoin`/`Join` already follow for a dispatched-on enum. **Never a claim's own subject**, though: `S1Gate` is `s1_applicability`'s own *return* type, never a bound *parameter* of any function that cites it, so no claim may link `S1Gate::*` in its own When clause (R11's parameter-type rule) — the two `s1_lines_for` claims that named it there are reworded (Claims: new, above) to link `ClaimRow` (a genuine parameter) instead, `S1Gate::Skip`/`S1Gate::NothingToBind` demoted to a plain code span in the response clause, where the rule does not apply. |
| `s1_applicability(claim: &ClaimRow) -> S1Gate` | leaf, F1 (verified: `dispatch_arity: 1`, `first_failed: Some(1)`) — an `if` with no `else` fails first | **Own claims, all four (R-S1-4):** `ANegatedClaimHasNoS1Line`/`AFreeVerbHasNoS1Line`/`ABindingGapAnswersNothingToBind`/`ANonNegatedTemplatedClaimWithNoBindingGapAnswersApplies`, the same shared-outcome-different-fixture pattern `s2_op_join`'s empty-actor guard already is. Arity ≤1 of its own. |
| `s1_applies(templates: &[String]) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `!(...)` no F1 tail | Deferred item 1's own leaf, unchanged; `&[String]` the same shape `run`'s own `args` already is, invisible to `DENIED`. **Own claims, both directions (R-S1-14):** `ATemplatedVerbsOwnTemplatesMakeS1Applicable` (`true`) and `AFreeVerbsOwnTemplatesMakeS1Inapplicable` (`false`), both direct on this function — distinct from `AFreeVerbHasNoS1Line`, `s1_applicability`'s own downstream fact. Arity 0. |
| `template_needs_absent_field(template: &str, claim: &ClaimRow) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `\|\|`/`&&` no F1 tail | **Own claims, both directions (R-S1-14):** `ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind` (`true`) and `ATemplateWithItsNeededFieldPresentIsNotABindingGap` (`false`), both direct on this function — distinct from `s1_binding_gap`'s own `.any()`-level fact. Arity 0. |
| `s1_binding_gap(claim: &ClaimRow) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `.any()`'s own closure argument | Folds `template_needs_absent_field` over the claim's own templates. **Own claim, `ATemplateWithBothFieldsPresentHasNoBindingGap` (R-S1-5a)** — the `false` direction, beside `ATemplateNeedingAnAbsentObjectOrOwnerHasNothingToBind`'s own `true` one. Arity 0. |
| `s1_nothing_to_bind_text(claim: &ClaimRow) -> String` | leaf, F6 (verified: `dispatch_arity: 0`, `first_failed: Some(6)`) — `format!` | **Own claim (R-S1-4), `TheNothingToBindLineNamesTheClaimVerbatim`** — fixes the exact wording. Arity 0. |
| `unmarked(field: &str) -> &str` | leaf, F2 (verified: `dispatch_arity: 2`, `first_failed: Some(2)`) — each arm a bare bound `&str`, not a call, the `Join::Zero`-shaped trap again | **Own claims, both directions (round-3 PO correction closes the "never strip" gap):** `AFieldWithNoMarkIsUnchangedBeforeTakingItsLastSegment` (S5, the no-mark arm) and `AMarkedFieldAnswersTheTextAfterTheMark` (the marked arm, direct, fixtured `"variant@crate::a::B"` → `"crate::a::B"`), cited beside `bound_field`'s own. Arity ≤2. |
| `bound_field(field: &str) -> &str` | leaf, F3 (verified: `dispatch_arity: 0`, `first_failed: Some(3)`) — `last_segment(unmarked(field))`, a reference-free but still nested-call argument, the `resolved_actor` shape again | Own claim, `AMarkIsStrippedBeforeTakingTheLastSegment`, **two fixtures (round-3 PO correction)** — `"variant@crate::a::B"` → `"B"` (catches a skipped `last_segment`) and `"variant@B"` → `"B"` (catches a skipped `unmarked`), Behaviour above. Arity 0. |
| `bound_template(template: &str, claim: &ClaimRow) -> String` | leaf, F3 (verified: `dispatch_arity: 0`, `first_failed: Some(3)`) — chained `.replace` calls, each a nested-call second argument | **Own claims (R-S1-3):** `AnObjectPlaceholderBecomesTheBoundObjectsLastSegment`/`AnOwnerPlaceholderBecomesTheBoundOwnersLastSegment` — each `.replace` call is its own claim's own fact, not a composition of `bound_field`'s alone (a swapped or dropped `.replace` is exactly what a shared fixture with `object ≠ owner`, both `≠ _`, tells apart). Arity 0. |
| `TemplateVerdict` | — | `NoMatch`, `Unmatchable`, `Match`, in that declared `Ord`. Derives `Traceable` (R-S1-8): `s1_lines_for_verdict`'s own `verdict: TemplateVerdict` parameter (below) is the claim-subject position. |
| `normalized_owner(owner: &str) -> String` | leaf, F3 (verified: `dispatch_arity: 0`, `first_failed: Some(3)`) — already landed, reused unchanged (`AnOwnersWhitespaceAndGenericsAreStrippedBeforeComparing`, Claims: new (R3/…), above); re-verified here only because `owner_matched_returns` (below) is a new caller. |
| `self_substituted(returns: &str, owner: &str) -> String` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `.split_inclusive(..).map(..).collect()`, no admitted F1 tail | **Own claims, both directions (R-S1-9 the negative; R-S1-14 adds the positive, direct):** `AWholeIdentifierSelfIsReplacedByTheOwner` (a whole-token `Self` IS replaced) and `OnlyTheWholeIdentifierSelfIsReplaced` (a `Self`-containing-but-longer identifier is not) — whole-identifier boundary splitting, the same discipline `contains_noun`'s own word-splitting already is, never a bare `.replace("Self", ..)`. Arity 0. |
| `owner_matched_returns(signature: &Signature) -> Option<String>` | leaf, F3 (verified: `dispatch_arity: 2`, `first_failed: Some(3)`) — both arms are single calls (`Some(self_substituted(..))`/`returns.clone()`), so F2 passes; F3 catches `Some(..)`'s own nested-call argument, the same shape `bound_field`/`s1_lines_for_edge` already are | **Own claims (R-S1-9):** `ASelfReturnSubstitutesTheSignaturesOwner` (the `Some`/`Some` arm)/`AnOwnerlessSignaturesReturnIsUnchanged` (the fallback arm). Arity ≤2. |
| `template_matches(template: &str, claim: &ClaimRow, returns: Option<&str>) -> TemplateVerdict` | leaf, F3 (verified: `dispatch_arity: 0`, `first_failed: Some(3)`) — `syn::parse_str::<syn::Type>(..).ok()`'s own generic-call argument shape | **Own claims (Amendment 2026-09-25, arrow-whitespace, adds the second):** `ANoWrittenReturnIsReadAsUnit` (the inline `returns.unwrap_or("()")`) and `AnArrowWithNoFollowingSpaceAnswersTheSameVerdictAsOneWithASpace` (the arrow strip). Its own `returns` argument is `owner_matched_returns(signature).as_deref()` at the one call site, `s1_verdict` (below) — unaffected in its own shape. Arity 0. |
| `parsed_verdict(parsed_template: Option<Foreign<'_, syn::Type>>, parsed_actual: Option<Foreign<'_, syn::Type>>) -> TemplateVerdict` | **flow**, 3-arm dispatcher with a guard (verified: `flow: true`, `first_failed: None`, `dispatch_arity: 3`) | Every arm one zero-argument call; the guard costs nothing (Behaviour, "Bound templates," above — not classifier-steering, Decisions). Audited: `Option<Foreign<'_, syn::Type>>` unwraps to `Foreign<'_, syn::Type>`, not denied; bare `TemplateVerdict` return unchecked. Own claims: `AParseFailureOnEitherSideIsUnmatchable`, `AParsedPairIsMatchedStructurally`, `AParsedPairThatDoesNotStructurallyMatchIsNoMatch`. |
| `matching_verdict() -> TemplateVerdict` | leaf (unit-variant tail) | Arity 0. |
| `nomatch_verdict() -> TemplateVerdict` | leaf (unit-variant tail) | Arity 0. |
| `unmatchable_verdict() -> TemplateVerdict` | leaf (unit-variant tail) | Arity 0. |
| `always_matches() -> bool` | leaf (bare `true`, no admitted F1 tail; verified: `flow: false`, `first_failed: Some(1)`) | The domain-typed-wrapper fix applied to a zero-parameter function — exists only so `type_matches`'s own `Infer` arm is a call. Arity 0. |
| `last_path_segment(path: &syn::Path) -> &syn::PathSegment` | **flow** (verified: `flow: true`, `first_failed: None`) — `.last().unwrap()`, a zero-argument tail chain | `&syn::Path` param, `&syn::PathSegment` return, neither denied. Arity 0. |
| `angle_bracketed_types(angle: Foreign<'_, syn::AngleBracketedGenericArguments>) -> Vec<&syn::Type>` | **flow** (verified: `flow: true`, `first_failed: None`) — `angle.0.args.iter().filter_map(..).collect()`, the closure invisible (not the chain's final call); `.0` reads the wrapper's own field, not `Deref`, so the returned borrow carries `Foreign`'s own lifetime (Behaviour, "The `PathArguments` dispatch," above) | Own claim, `AngleBracketedArgumentsExtractOnlyTypeArguments` (finding 2). `Foreign<'_, syn::AngleBracketedGenericArguments>` param, `Vec<&syn::Type>` return, neither denied. Arity 0. |
| `generic_arguments(arguments: Foreign<'_, syn::PathArguments>) -> Vec<&syn::Type>` | **flow**, 3-arm dispatcher (verified: `flow: true`, `first_failed: None`, `dispatch_arity: 3`) | Own claim, `TheGenericArgumentPositionDispatchesOnPathArguments` (finding 2). Two arms are zero-argument `Vec::new()` calls, admitted regardless; the third binds `AngleBracketed`'s own payload directly in the pattern (matching on `arguments.0`, the field, so the binding carries `'a`) and delegates on `angle.into()`. `Foreign<'_, syn::PathArguments>` param, neither denied. |
| `type_matches(template: Foreign<'_, syn::Type>, actual: Foreign<'_, syn::Type>) -> bool` | **flow**, 5-arm dispatcher (verified: `flow: true`, `first_failed: None`, `dispatch_arity: 5`) | Own claims, `AnInferredTemplateMatchesAnyActualType` (the `Infer` arm, `true`) and `DifferingTypeShapesNeverMatch` (R-S1-14, a `false`-direction claim direct on this function, the fallback arm for a differing-variant pair). **Also actor for two more (R-S1-14a):** `MatchingPathsCompareTheirLastSegmentAndArguments` (the `Path` arm) and `UnhandledTypeShapesCompareByDerivedEquality` (the fallback arm) — each names `type_matches` as its own first `fn@` link, since that is the function whose match arm the sentence actually describes, and each is *also* cited on its own callee (`path_matches`/`token_equal`, R-S1-14b) so a mutant inside either callee's own body has a killing validator too. The tuple/reference arms' own claims (`MatchingTuplesCompareTheirElementsPairwiseIncludingUnit`, `AReferenceMatchesOnlyWithTheSameMutability`/`MatchingReferencesPeelToTheirInnerTypes`) sit on their own callees alone — their sentences are truthfully about `tuple_matches`/`reference_matches`'s own comparison, not about `type_matches`'s own dispatch. `Foreign<'_, syn::Type>` params ×2, neither denied; each `Path`/`Tuple`/`Reference` arm binds its own payload directly in the pattern and passes `.into()` (`Foreign<'a, T>`'s own `From<&'a T>`), in place of a fresh `Foreign` at the call. |
| `path_matches(templated: Foreign<'_, syn::TypePath>, written: Foreign<'_, syn::TypePath>) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `&&` no F1 tail | **Re-cited (R-S1-14b) from `type_matches`, above: `MatchingPathsCompareTheirLastSegmentAndArguments`.** Own claim (R-S1-5a adds the false direction): `DifferingLastSegmentIdentifiersNeverMatch`. Arity 0. |
| `arguments_match(template: Foreign<'_, syn::PathArguments>, written: Foreign<'_, syn::PathArguments>) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `&&` no F1 tail | Own claims (finding 2's count rule): `UnequalGenericArgumentCountsNeverMatch`, `EqualCountGenericArgumentsMatchPairwise`. Arity 0. |
| `tuple_matches(template: Foreign<'_, syn::TypeTuple>, written: Foreign<'_, syn::TypeTuple>) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `&&` no F1 tail | **Own claims (R-S1-5a add the false direction):** `MatchingTuplesCompareTheirElementsPairwiseIncludingUnit`/`MismatchedTupleArityNeverMatches`. Arity 0. |
| `reference_matches(template: Foreign<'_, syn::TypeReference>, written: Foreign<'_, syn::TypeReference>) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `&&` no F1 tail | Own claims (finding 7): `AReferenceMatchesOnlyWithTheSameMutability`, `MatchingReferencesPeelToTheirInnerTypes`. Arity 0. |
| `token_equal(template: Foreign<'_, syn::Type>, actual: Foreign<'_, syn::Type>) -> bool` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — `==` no F1 tail | **Re-cited (R-S1-14b) from `type_matches`, above: `UnhandledTypeShapesCompareByDerivedEquality`;** route is `syn::Type`'s own derived `PartialEq` (Decision, "`syn`'s `extra-traits` feature is enabled," R-S1-10 — the same derive taken for Debug/`assert_eq!` benefit workspace-wide is reused here, so no `quote` dependency is added at all). Arity 0. |
| `s1_verdict(claim: &ClaimRow, signature: &Signature) -> TemplateVerdict` | **flow** (verified: `flow: true`, `first_failed: None`) — `.max().unwrap_or(...)` tail | Own claim, `AMatchOutranksAnUnmatchableTemplateWhichOutranksNoMatch` (finding 4). `&ClaimRow`/`&Signature` domain, neither denied. Calls `owner_matched_returns(signature).as_deref()` in place of `signature.returns.as_deref()` (R-S1-9) — no shape change. Arity 0. |
| `s1_finding_text(claim: &ClaimRow, edge: &ImplEdge) -> String` | leaf, F6 (verified: `dispatch_arity: 0`, `first_failed: Some(6)`) — `format!` | Own claim, `AnS1FindingNamesTheClaimAndImplementerVerbatim`. Arity 0. |
| `s1_unmatchable_text(claim: &ClaimRow, edge: &ImplEdge) -> String` | leaf, F6 (verified: `dispatch_arity: 0`, `first_failed: Some(6)`) — `format!` | Own claim, `AnS1UnmatchableLineNamesTheClaimAndImplementerVerbatim`. Arity 0. |
| `empty_s1_lines() -> (Vec<String>, Vec<String>, Vec<String>)` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — tuple tail | No claim (a shared "nothing to report" shape). Kept as its own leaf, never inlined — inlining trips rule A on both callers (R-S1-5c, Decision below, measured); its own equivalent mutant needs no `.cargo/mutants.toml` exemption — cargo-mutants never generates it regardless (R-S1-18 overruled 2026-09-24, Decision below). Arity 0. |
| `nothing_to_bind_lines(claim: &ClaimRow) -> (Vec<String>, Vec<String>, Vec<String>)` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — tuple tail | No claim of its own — `s1_nothing_to_bind_text`'s own claim already fixes the wording; this is the composition that places it. Arity 0. |
| `s1_finding_lines(claim: &ClaimRow, edge: &ImplEdge) -> (Vec<String>, Vec<String>, Vec<String>)` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — tuple tail | No claim of its own; `AJoinedSignatureThatDoesNotMatchIsAnS1Finding` is stated on its caller, `s1_lines_for_verdict`. Arity 0. |
| `s1_unmatchable_lines(claim: &ClaimRow, edge: &ImplEdge) -> (Vec<String>, Vec<String>, Vec<String>)` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — tuple tail | No claim of its own, same reason. Arity 0. |
| `s1_lines_for_verdict(verdict: TemplateVerdict, claim: &ClaimRow, edge: &ImplEdge) -> (Vec<String>, Vec<String>, Vec<String>)` | **flow**, 3-arm dispatcher (verified: `flow: true`, `first_failed: None`, `dispatch_arity: 3`) | **New (R-S1-8: split out of the old `s1_lines_for_signature` so `TemplateVerdict` is a bound parameter here, the claim-subject position).** Own claims, `AJoinedSignatureThatMatchesIsNoS1Finding`/`AJoinedSignatureThatDoesNotMatchIsAnS1Finding`/`AnUnmatchableJoinedSignatureIsReportedNeverAFinding`. `TemplateVerdict`/`&ClaimRow`/`&ImplEdge`, none denied. |
| `s1_lines_for_signature(claim: &ClaimRow, edge: &ImplEdge, signature: &Signature) -> (Vec<String>, Vec<String>, Vec<String>)` | leaf, F3 (verified: `dispatch_arity: 0`, `first_failed: Some(3)`) — `s1_lines_for_verdict(s1_verdict(claim, signature), ..)`, a call whose own first argument is a nested call | No claim of its own (one claim, one deciding leaf: the verdict-to-lines mapping is `s1_lines_for_verdict`'s own fact). Arity 0. |
| `unjoinable_s1_lines(line: String) -> (Vec<String>, Vec<String>, Vec<String>)` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — tuple tail | No claim of its own; `AnUnjoinableEdgeGivesS1NothingToCheck` is stated on its caller. `String` param costs nothing once leaf. Arity 0. |
| `s1_lines_for_edge(claim: &ClaimRow, edge: &ImplEdge, signatures: &[Signature], root: &Path) -> (Vec<String>, Vec<String>, Vec<String>)` | leaf, F3 (verified: `dispatch_arity: 2`, `first_failed: Some(3)`) — the match *subject* itself, `join_outcome(join_for(edge, signatures, root), claim, edge)`, nests a call inside a call's own argument, the identical shape the prior draft's own `s1_via_actor` already was, unchanged body | Own claim, `AnUnjoinableEdgeGivesS1NothingToCheck` (renamed in place, R-S1-1 — no longer "actor", every citing edge). Arity ≤2. |
| `merge_s1_lines(into: (Vec<String>, Vec<String>, Vec<String>), one: (Vec<String>, Vec<String>, Vec<String>)) -> (Vec<String>, Vec<String>, Vec<String>)` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — three sequential `.extend()` statements, no admitted F1 form | **New (R-S1-1).** No claim of its own — states no fact beyond what `Vec::extend` already means (Decision, "One claim, one deciding leaf"). Arity 0. |
| `s1_applies_lines(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], root: &Path) -> (Vec<String>, Vec<String>, Vec<String>)` | leaf, F3 (verified: `dispatch_arity: 0`, `first_failed: Some(3)`) — `.filter(..).map(..).fold(empty_s1_lines(), merge_s1_lines)`, `.fold`'s own two arguments neither admitted (a nested call, and a bare function item) | **New (R-S1-1), replacing `s1_via_actor`/`s1_fallback`/`s1_fallback_verdict`/`s1_matched_lines` outright — none of the ten fallback-only claims survive (Per-claim disposition, above).** **Own claims, all three (R-S1-13, closing README `:876`'s own previously unclaimed guarantee — check 12's own mutant plan needs a validator to kill "first edge only," "no `cites_claim` filter" and "dedupe findings" wrong bodies, none of which any existing claim's own validator happened to disprove):** `EachCitingEdgesNoMatchVerdictBecomesItsOwnS1Finding`, `ANonCitingEdgeContributesNoS1Line`, `EveryCitingEdgeIsCheckedNotOnlyTheFirst` — each also re-cited on `s1_lines_for` (R-S1-14b) so check 12 finds a validator against a mutant in *either* function. Arity 0. |
| `s1_lines_for(claim: &ClaimRow, edges: &[ImplEdge], signatures: &[Signature], root: &Path) -> (Vec<String>, Vec<String>, Vec<String>)` | **flow**, 3-arm dispatcher (verified: `flow: true`, `first_failed: None`, `dispatch_arity: 3`) | **No longer takes `Option<ActorJoin>` (R-S1-1)** — the top-level per-claim entry. **Own claims on all three of its arms:** `ASkippedClaimProducesNoS1Lines` (`Skip`) and `ANothingToBindGateProducesExactlyOneUnmatchableLine` (`NothingToBind`), the same pattern `s1_lines_for_verdict` already uses for its own three arms — its callees (`empty_s1_lines`, `nothing_to_bind_lines`) stay claimless; the third arm, `Applies`, is now also covered (R-S1-13/14b) by `s1_applies_lines`'s own three claims, re-cited here rather than restated a third time. |
| `combine_unjoinable(s1: &[String], s2_noun: &[String]) -> Vec<String>` | leaf, F1 (verified: `dispatch_arity: 0`, `first_failed: Some(1)`) — a bare `combined` tail, not a call | Own claim, `CombiningKeepsEachDistinctUnjoinableLineOnce` (finding 1). `&[String]` params, the `run`-precedented slice shape — never owned `Vec<String>`, which would unwrap to the denied `String`. Arity 0. |
| `document_path(crate_root: &Path) -> PathBuf` | leaf, `#[leaf]`, `pub` (A8) | **New (counts-doc).** Own claim, `TheDocumentIsDocsIntentConformanceMdUnderTheCrateRoot`; mirrors `shape_report::document_path` exactly, a different crate's copy (Decision, "`document_path`/`write_document`/`spelled` are this slice's own copies," above). **Measured, not argued, and re-measured N3, review round 3:** `pub` with no `#[leaf]` mark is a genuine new Rule B finding AND a genuine rise in `cargo-lid-rs`'s own Findings table (`conformance`'s own row, 0→1) — `#[leaf]` clears both, confirmed by a real `cargo lid-rs shape` run, before-and-after. **`#[leaf]`+`pub` still moves the *Pinned* table's own `conformance` row from `0` to `1`** — the conformance row of the Pinned table already reads `0` at `cargo-lid-rs/docs/intent/shape.md:427`, so this is a rise on an existing row, not a row appearing from absent (A-8, review round 4, correcting this row's own earlier wording; round 5, advisory 1: reworded again to hold no literal pipe character inside this cell at all, since a naive cell-splitting reader — `lld_review::cells`, this document's own gate — counts every one of them, escaped or not) — `shape_report::is_pinned` counts any `pub`, non-flow, `#[leaf]`-marked item in a slice module (`shape_report/mod.rs:345-349`); this row is **not** the Findings table `Step::ShapeCounts` ratchets, and nothing ratchets it (Phases, counts-doc, below); the Findings row itself, re-measured, stays `0`. Skeleton and real-body forms are shape-clean on the Findings table; the Pinned-table row is the one genuine, harmless difference from `HEAD`'s `shape.md` (correcting this document's own round-2 "byte-identical" overclaim, N3). `pub` because the next `phase`-slice change passes it to `policy::library_member_documents` (A8), the identical reason `shape_report::document_path` is `pub` already. Arity 0. |
| `write_document(crate_root: &Path, text: &str) -> Result<(), ConformanceError>` | leaf (`?`-chained, no branch of its own) | **New (counts-doc).** Own claims, `WritingTheConformanceDocumentCreatesItsDirectoryOnDemand`/`AFailedConformanceWriteIsRefusedNamingThePath`; mirrors `shape_report::write_document` exactly, including its own "no input reaches the fallback" `path.parent().unwrap_or(crate_root)`. `&str` costs nothing once leaf (the `?`/`.map_err` idiom this whole file already uses without a branch). Verified no shape finding. Arity 0. |
| `claim_slice(project: &Project, crate_root: &Path, claim: &ClaimRow) -> Option<String>` | leaf, F3 (verified against the real classifier, scratch-crate probe: `flow: false`, `dispatch_arity: 0`, `first_failed: Some(3)`) — `layout::slice_owning`'s own third argument, `&crate_root.join("src").join(segment)`, is a reference to a nested method-call chain's own result, no admitted F3 form, the same `resolved_actor`/`crate_rooted_actor` shape this document already established | **New (counts-doc, B2′, replacing `spec_file_in`/`with_spec_file`, B2, review round 3; folded into one function and its `prefix` parameter dropped, R-A5, review round 4, replacing the round-3 `claim_module_segment`/`claim_slice` split).** Own claim, `TheClaimsModuleSegmentDeterminesItsSlice`. `&Project`/`&Path`/`&ClaimRow` domain-typed params, none denied regardless of classification. Measured leaf, zero shape findings, on the plain form's very first attempt — no construct-picking needed (Decisions, "`claim_slice` reads a claim's own module segment," above), skeleton and real-body, scratch-directory fixture (Fixtures, counts-doc, below). Arity 0. |
| `spelled(level: Level) -> &'static str` | — bare string-literal arms, safe under rule A regardless of classification, the `s2_noun_finding_line`/shape_report's own `spelled` precedent | **New (counts-doc).** Own claim, `TheConformanceLevelColumnIsSpelledAsConfigured` — **links `Level` as its own subject (N9): satisfied, not skipped, since `Level` is `spelled`'s own parameter type** (`Level` already derives `Traceable`). Mirrors `shape_report::spelled` exactly, a different, private, per-slice copy of the same two-arm match (never `Level`'s `Debug` output, the same reason shape's own row gives). `Level` param, not denied regardless. Verified no shape finding. Arity 0. |
| `slice_counts_from(project: &Project, crate_root: &Path, per_claim: &[(ClaimRow, PerClaimLines)]) -> BTreeMap<String, usize>` | leaf (`layout::slices_of` seeds a `BTreeMap`, then a `.fold()` over `per_claim` — a leaf by construction, the `Deferred item 1`/`s1_verdict` precedent for loops) | **New (counts-doc, B2′: no `root: &Path` parameter — `claim_slice` no longer needs a workspace-root rebasing, only the crate root; R-A5: no `prefix` parameter either, the same redundancy `claim_slice` itself drops, above).** Own claims, `EveryLayoutSliceHasAConformanceCountStartingAtZero`/`ASlicesConformanceCountIsItsClaimsS1AndS2FindingsTogether`/`AClaimNamingASliceTheCrateHoldsNoDocumentForStillGetsACount`/`AClaimAttributedToNoSliceFoldsIntoTheNoSliceCount` (N7, widened by R-A5 to cover a name with no second segment too). `&Project`/`&Path`/`&[(ClaimRow, PerClaimLines)]` domain-typed params, none denied regardless of classification. Verified no shape finding, scratch-directory fixture (Fixtures, counts-doc, below). Arity 0. |
| `slice_counts_table(counts: &BTreeMap<String, usize>, level: Level) -> String` | leaf (`.iter().filter().map().collect()` over every entry but `(no slice)`, then `no_slice_row`'s own answer appended last) | **New (counts-doc).** Own claims, `TheConformanceCountTableHasOneRowPerSliceAtTheGivenLevel` (the ordinary rows, before anything `no_slice_row` may add) and `TheNoSliceRowComesLastInTheCountTable` (round 5, blocking 2: `slice_counts_table` itself is what decides to place `no_slice_row`'s own answer last — a placement fact `no_slice_row` cannot state of itself, since it never sees the table it is appended to). Verified no shape finding. Arity 0. |
| `row_line(slice: &str, level: Level, count: usize) -> String` | leaf (`format!`, mirroring `shape_report::row_line` exactly, a different, private, per-slice copy) | **New (counts-doc, A-8: its own row, shared by `slice_counts_table` and `no_slice_row`).** No claim of its own — one row's own text is not itself a decision (Decision, "One claim, one deciding leaf"). Verified no shape finding. Arity 0. |
| `no_slice_row(counts: &BTreeMap<String, usize>, level: Level) -> String` | leaf, 2-arm (`if unattributed > 0 { row_line(...) } else { String::new() }`, the `shape_report::no_slice_row` precedent), safe under rule A regardless of classification | **New (counts-doc, A-8: its own row, and its own place in Phase 3's function list, below).** Own claims, `TheNoSliceRowCarriesItsCountAboveZero`/`NoUnattributedClaimMeansNoNoSliceRow` (N7, round 5: renamed from `TheNoSliceRowEndsTheTableAboveZero` — `no_slice_row` never sees the table it is appended to, so "ends the table" is not a fact it can state of itself; it states only its own row's own content and the condition under which it is empty) — the `(no slice) > 0` branch itself lives here, not in `slice_counts_table`. Verified no shape finding. Arity 0. |
| `finding_lines_section(lines: Vec<String>) -> String` | leaf (a `.sort()` statement, then an if/else — two statements, never a bare flow expression, the `shape_report::findings_section` precedent for a `String`/`Vec<String>` parameter) | **New (counts-doc).** Own claims, `TheFindingLinesSectionIsABlankLineThenEachSortedLineDashPrefixed` (round 5, advisory 2: renamed from `CountedFindingLinesFollowTheTableInSortedOrder`, which claimed a position relative to the count table this function never sees)/`ADocumentWithNoCountedFindingHasNoFindingSection`. `Vec<String>` costs nothing once leaf. Verified no shape finding. Arity 0. |
| `uncounted_lines_section(lines: Vec<String>) -> String` | leaf, same shape as `finding_lines_section` | **New (counts-doc).** Own claims, `UncountedLinesFollowUnderTheirOwnHeadingSorted`/`NoUncountedLineMeansNoUncountedHeading`. Verified no shape finding. Arity 0. |
| `document_text(name: &str, level: Level, outcome: &Outcome) -> String` | leaf (composition, the `shape_report::document_text`/`document_for` precedent) | **New (counts-doc; round 5, advisory 10: no separate `counts` parameter — `outcome` already carries `slice_counts`, and a second parameter naming the identical data is one source of truth stated twice; `slice_counts_table(&outcome.slice_counts, level)` reads it from `outcome` directly).** Own claims, `TheConformanceDocumentOpensWithTheCratesHeaderAndTheGeneratedNotice`/`TheFullDocumentOrderIsHeaderTableCountedThenUncounted` (A-7: widened from the round-3 `TheUncountedSectionFollowsTheCountedFindingsAfterTheCountTable` to state the whole order, header through `## Not counted`)/`TheConformanceDocumentEndsInExactlyOneNewline`, plus a second, new claim, `S1AndS2LinesAreCountedUnjoinableAndUnmatchableAreNot` (A-7: the routing fact no claim stated before — S1/S2 lines feed the counted section, unjoinable/unmatchable feed `## Not counted`) — **this second claim links `Outcome` as its own subject (N9): satisfied, not skipped, since `Outcome` is `document_text`'s own parameter type** (`Outcome` gains `#[derive(Traceable)]` at Phase 3, above, B-1/N2). Composes `slice_counts_table`/`finding_lines_section`/`uncounted_lines_section`, citing none of their own claims again (Decision, "One claim, one deciding leaf"). Verified no shape finding. Arity 0. |

**Which claim each leaf carries** is stated once, in the Per-claim
disposition tables above (Claims: unchanged/renamed/new) and their own
"Cited on" columns — not repeated here as a second list, to avoid the two
falling out of step (as an earlier draft's own "Leaf → claims" list did: a
`(new)` label on an already-renamed claim, and a claim cited nowhere,
`AnS2NounFallbackFindingNamesTheClaimAndSubjectVerbatim`, that this document
never in fact defined). `s2_noun_finding_text` carries one claim covering
both its wordings, `AnS2NounFindingNamesTheClaimAndSubjectVerbatim` (Claims:
renamed, above) — not two.

**No leaf-level claim for `config_of`, `dump`, `outcome_of`, `report`,
`empty_s1_lines`/`nothing_to_bind_lines`/`s1_finding_lines`/
`s1_unmatchable_lines`/`unjoinable_s1_lines`, `merge_s1_lines`,
`s1_applies_lines`, and the new, thin `s1_lines_for_signature`**: each is a
pure composition (or, for `dump`, a subprocess call) that cites no claim of
its own — Decision "One claim, one deciding leaf" and "Measuring the
subprocess composition." `resolved_actor`, `s2_op_matched`, `s2_lines_for`,
`bound_template` (R-S1-3), `claim_lines` (R-S1-4), and — new, step 6b —
`s1_lines_for_verdict`, `s1_lines_for_edge`, `s1_lines_for`, and
`combine_unjoinable`, are compositions that do carry their own claims (Claims:
new, above): a composition over already-claimed leaves can still state its
own fact — a fixed order (`resolved_actor`'s own two steps), which single
case among several an `Option` answers `Some` for (`s2_op_matched`), that
each half's own line is carried through when present (`s2_lines_for`), which
placeholder gets which field (`bound_template`), which outcome each
`TemplateVerdict`/gate value produces (S1's own dispatchers), that a merge
keeps every distinct line once (`combine_unjoinable`), or that the two
checks' own separate outputs land in the right fields of one struct
(`claim_lines`) — when that fact is itself something a caller could observe
going wrong that no single leaf's own claim already pins down. R-S1-1
deletes `s1_via_actor`/`s1_fallback_verdict`/`s1_fallback`/`s1_matched_lines`
outright (Per-claim disposition, above) — none survive under any name.

**What lands by hand, and in what order.**

1. **`pub mod conformance;` in `cargo-lid-rs/src/lib.rs`, and a
   `Some("conform") => conformance::run(&args[1..])` arm in `dispatch` with
   a matching `conform` clause in `USAGE`, both at Phase 3, the same commit
   as the crate's own skeleton.** `own_table` admits `src/lib.rs` at Phases
   3 and 4 (`phase/policy.rs:580` onward); `shape_report`'s own Decisions
   row confirms this is what actually happened for its arm. The arm
   type-checks against a `todo!()`-bodied `conformance::run`, so there is no
   ordering problem: both land together, not as a later cascade. **Superseded
   2026-09-24 (step 6b):** `syn` (Deferred item 1's own hand step, discharged)
   is needed now, with `extra-traits` on — see item 4, below (R-S1-10:
   `quote` is not added at all).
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
4. **(step 6b, REVISED R-S1-10) `syn = { workspace = true, features =
   ["extra-traits"] }` in `cargo-lid-rs/Cargo.toml`, landed by hand before
   this document's own Phase 2** (deriving S1's own claims needs
   `syn::Type` nameable in the skeleton Phase 1 predicts, and `Debug`/
   `PartialEq` on it and its siblings for every skeleton's own `todo!()`
   message and every fixture's `assert_eq!`) — `syn` is already a workspace
   dependency (`Cargo.toml:22`), a zero-new-download addition under tenet 3
   even with `extra-traits` turned on (Decision, "`syn`'s `extra-traits`
   feature is enabled," R-S1-10). `quote` is **not** added — `token_equal`
   compares via `syn::Type`'s own derived `PartialEq` directly, so nothing
   in this document renders tokens.
5. **(step 6b) A second main-session docs commit, after this change's own
   gate: README `:1989-2010`'s own limits paragraph (§12), and the HLD's row
   19.** README's own text today lists "S1 (19)" in the paragraph's own
   "Not built" sentence; this edit moves it into the "Exists but does not yet
   gate" sentence beside S2-op/S2-noun — `cargo lid-rs conform` at
   `conformance.level` now reads each claim's own object, owner, negation and
   templates too, matched structurally against `lid_rs_shape::signatures()`'
   own return types — **line-neutral per hunk**, keeping to the paragraph's
   own existing maximum width (94 characters), the same convention item 3
   already uses. The HLD's own row for check 19 moves from "not built" to
   "exists, not yet gating" the same way, in the same commit. Neither edit is
   made by this document itself — Phase 1 drafts the LLD only; a main-session
   docs commit after the gate is where both land, exactly as item 3 already
   is for S2-op/S2-noun.
6. **(R-S1-5c) `empty_s1_lines`'s own `exclude_re` in `.cargo/mutants.toml`, a
   PO hand commit ahead of Phase 7 (landed as `af4f752`), confirmed with `cargo
   mutants --list` once Phase 7 implements the leaf and before the gate's own
   check-12 run** — `'conformance/mod\.rs.*\bempty_s1_lines\b.* with \(vec!\[\],
   vec!\[\], vec!\[\]\)$'`, excluding the one equivalent mutant and no other,
   mirroring `empty_table`'s own entry already there (Decision,
   "`empty_s1_lines`'s equivalent mutant," above) — the `--list` confirmation
   waits for Phase 7, since `empty_s1_lines` does not exist as real code until
   then. **Once
   it does, `cargo mutants --list` (seconds, not a full mutants run) confirms
   the one predicted mutant by name before the exemption is added** — the
   same proactive check the equivalent-mutant Decision row's own "Measured,
   not assumed" already models — rather than running the full gate first,
   letting check 12 fail, and reading the survivor's name out of a failed
   gate's own output (`hook-refusal-carries-whole-gate-output`, workspace
   memory: a large refusal log is the wrong place to first learn this).
   **Overruled 2026-09-24 (R-S1-18):** the entry was removed from
   `.cargo/mutants.toml`. The count `cargo mutants --list --file
   cargo-lid-rs/src/conformance/mod.rs` gives for `empty_s1_lines` is 26 with
   the entry present and 26 with it gone, because cargo-mutants never
   generates the excluded mutant in the first place — it is textually
   identical to `empty_s1_lines`'s own body — so the entry excluded nothing
   and keeping it bought no coverage the removal loses.

**Phase plan.** `cargo lid-rs shape` over the whole tree was a **Phase 3 and
Phase 4 exit check** for this slice's own original build, beside `cargo
check`: this document's own shape-cleanliness reasoning is exactly the kind
of thing a hand trace can get wrong in a way only the real classifier
catches, and the check already exists, is idempotent, and writes nothing
this slice does not already write to by hand (`shape.md` is regenerated, not
part of this slice's own commit). **`cargo lid-rs lld-check` runs at every
Phase 3 exit too (A-10, second predictive review), not `shape` alone** —
`ShapeAgrees` (one of `lld-check`'s ten document checks, `lld_review/
mod.rs:994`) matches a Shape row's own first cell against the function's
*current* declared source, so a signature landed at this same Phase 3 must
be re-verified against `lld-check`'s own reading of it, the identical reason
`shape-rows-need-a-second-edit-after-phase-3` (workspace memory) already
gives: a signature change breaks its own row's agreement twice, once when
the row is first written against a not-yet-real signature and again once
the real one lands. **For step 5, change B: a Phase 3 exit check alone** —
this change's own sequence is 1 → 2 → 3 → 5 → 7, with no Phase 4 (Phases,
below), so there is no second exit to run either check at. A finding at
that exit fails the phase exactly as a failing `cargo check` does, over
this change's own new code. **For step 6b (S1): the identical
treatment** — its own sequence, below, is also 1 → 2 → 3 → 5 → 7 with no
Phase 4, so `cargo lid-rs shape` and `cargo lid-rs lld-check` both run once
more, at that Phase 3's own exit, over the whole tree now widened by S1's
own ~40 new functions; this document's own scratch-crate measurement
(`scratchpad/s1verify`, Shape, above) is `shape`'s own check run early, by
hand, before Phase 1 is read — `lld-check` itself needs a resolvable slice
branch and so is run for real only once this branch exists, at each actual
Phase 3 exit.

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
  for the unrelated reason (R-S1-7, Per-validator table, above) that its own
  fixture's `CLAIM` line must widen *again*, to eight-plus fields this time
  (it already widened once, to five-plus, under change B's own `>= 5` guard),
  regardless of `todo!()`, to keep demonstrating that a good `CLAIM` line
  survives among ignored malformed ones — that widening is itself outside
  phase-check 5's own red set (R-S1-7) and need only be green again by
  Phase 7.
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

### Phases (step 6b)

`conform` still carries no `#[implements]`/`#[validates]` on any
phase-check's own path — reconfirmed by the identical `grep -rn conform
cargo-lid-rs/src/phase/`, empty — so nothing here can redden a check the
gate already runs.

**1 (this amendment) → 2 (derive claims) → 3 (layer-0 skeleton, uniform
`todo!()`) → 5 (failing-first tests) → 7 (gate, commit) → 8 (this LLD's own
next edit). No Phase 4**, the identical reasoning change B's own sequence
already gives: every one of S1's own ~40 functions is written for the first
time, or (`ClaimRow`, `claim_row_of`, `claim_row_in`, `conform_status`,
`Outcome`, `outcome_of`, `report`) changed outright, at Phase 3 — there is no
existing layer to descend into a second time.

- **Phase 0 (hand, before Phase 2).** `syn = { workspace = true, features =
  ["extra-traits"] }` lands in `cargo-lid-rs/Cargo.toml` — **no `quote`**
  (Shape, "What lands by hand," item 4, above; Decision, "`syn`'s
  `extra-traits` feature is enabled," R-S1-10) — needed so Phase 2's own
  claim sentences can name `syn::Type`/`PathArguments`/`GenericArgument` in
  backticks against a dependency the crate actually has, so the Phase 3
  skeleton this document predicts type-checks against real items, and so
  every skeleton's own `Debug`-formatted `todo!()` message and every
  fixture's `assert_eq!` against a `syn` value has the derive it needs from
  the first commit.
- **Phase 2. Derive claims** (`cargo-lid-rs/src/conformance/spec.rs`),
  following **Claims: renamed (S1) and Claims: new (S1), above, exactly**
  (the authoritative lists) — the 3 renamed claims, each a direct
  `#[deprecated]` alias pointing at its own final name (and
  `AClaimLineParsesItsNameAndTrigger`, change A's own still-live alias,
  repointed the same way, never chained), and the **51** new claims (R-S1-1
  through R-S1-14 and the round-3 PO correction take the fourth review's own 38
  to 51, above).
  `spec.rs`'s own module doc gains a paragraph describing S1's own scope and
  its applicability gates, the same phase that edits every claim sentence
  below it.
- **Phase 3. Layer-0 skeleton, uniform `todo!()`, no kept bodies.** One
  commit:
  - `ClaimRow` gains `object: String`, `owner: String`, `negated: bool`,
    `templates: Vec<String>`, directly. `claim_row_of` and `claim_row_in`
    move to the widened shape and the `rest.len() >= 8` guard; both are
    reset to `todo!()`, naming their own parameters.
  - The `claim(name, actor, subject) -> ClaimRow` test helper is
    **unwidened** (Decisions, "The test helper `claim(..)` is not
    widened"); a second helper for S1's own fixtures is added, its own name
    settled at this phase, defaulting `object`/`owner` empty, `negated`
    false, `templates` empty unless a fixture overrides them.
  - **`conform_status`'s own signature is unchanged (R-S1-6)** — it keeps
    `(level: Level, total: usize) -> Result<(), ConformanceError>`, today's real
    signature, untouched by this phase. **Its own body is reset to
    `todo!()` at this same phase, naming both parameters (R-S1-12)** —
    uniform, like every other changed function, not an exception, even
    though two of its own three claims (`FindingsAtWarnNeverFailTheRun`,
    `FindingsAtDenyWithZeroTotalAnswerOk`) are genuinely unchanged; only
    `FindingsAtDenyFailNamingTheTotal` renames (Claims: renamed, above), to
    name the refusal's own new exact wording. A new leaf,
    `combined_total(s1_total: usize, s2_total: usize) -> usize`,
    is added instead, its own body reset to `todo!()` naming both
    parameters (`TheDenyThresholdCountsS1AndS2FindingsTogether`, above);
    `report`'s own call site changes from `conform_status(level, s2_total)`
    to `conform_status(level, combined_total(s1_total, s2_total))` in this
    same commit — `conform_status` itself never sees `s1_total`/`s2_total`
    separately, so no existing `conform_status` validator's own call
    changes shape at all.
  - `Outcome` gains `s1: Vec<String>`, `unmatchable: Vec<String>`.
    `PerClaimLines` is added. The widened `outcome_of`/`report` are ordinary
    flow compositions over already-`todo!()`-bodied functions — not
    `todo!()` themselves, the same convention change B's own `outcome_of`
    rewiring already uses, because neither carries a claim of its own
    ("One claim, one deciding leaf," Decisions, above). **`claim_lines` is
    reset to `todo!()` at this same phase, uniformly, no exception (A-7,
    second predictive review corrects the prior text's grouping of it with
    `outcome_of`/`report`):** unlike those two, `claim_lines` carries its
    own claim, `PerClaimLinesComposesS1AndS2FindingsWithTheirDedupedUnjoinableLines`
    (R-S1-4) — a genuine composition claim about which field gets which
    composed value, exactly the kind of fact a correct-from-the-start body
    would leave Phase 5 unable to prove red against (`a-cascade-into-
    working-code-still-needs-todo`, workspace memory: a working body makes
    phase-check 5 unsatisfiable). `claim_lines`'s skeleton names all five of
    its own parameters in its `todo!()` panic message.
  - **Every new S1 function's skeleton follows change B's own pattern
    (R-S1-10/A3), not a bare `todo!()`:** `let _ = (param, other_param, …);
    todo!("fn: {param:?} {other_param:?}")` (Layer-0 skeleton constraint —
    every named parameter appears in the panic message). This is not a
    stylistic choice: a bare `todo!()` alone classifies as **flow** (its
    body is a single, ordinary-looking tail expression with no admitted F1
    shape once a signature has more than a trivial parameter list), which
    would make rule V's own `DENIED`-primitive audit apply to the skeleton's
    parameter types exactly as if the function were a real flow dispatcher
    — a false rule-V finding on a function this document's own Shape table
    already measured as a *leaf* once implemented. The `let _ = (…); todo!()`
    two-statement body fails F1's own admitted-tail-form test outright (a
    `let` with a tuple initializer is not a call, a bare path, or any other
    admitted shape), forcing **leaf** classification from the skeleton's
    first commit onward — measured at change B's own Phase 3 exit as 0
    shape findings, the same measurement this document reuses rather than
    re-arguing. (An earlier draft of this section asserted the bare-`todo!()`
    form was safe here because "none of S1's own new signatures is wide
    enough for this to matter in practice" — false economy, corrected at
    the fifth predictive review: the two-statement form costs nothing extra
    and removes the question entirely, rather than resting on a per-function
    audit that the very next Phase 1 edit could silently invalidate.) Each
    skeleton also gets its `#[implements]`.
  - Every citation is repointed to its own final name in this same commit —
    the two `ClaimRow`-shape renames and the three `conform_status` renames
    alike.

  `cargo check --all-targets` and `cargo lid-rs shape` (Phase plan, above)
  both pass at this phase's own exit.

  **Collateral reddening: accepted, not specially guarded against** — the
  identical convention change B's own Phase 3 already states
  (`gate-is-red-between-phases-3-and-5`). Every S2 validator that reaches
  `claim_row_of`/`claim_row_in`/`conform_status` through `parse_dump_lines`/
  `report` goes red between this phase and Phase 7 exactly as it already did
  under change B's own reset of the same two parse functions; nothing new
  widens the collaterally-reddened set beyond what change B's own Phase 3
  already produced, since this phase resets the identical functions again,
  `a_line_of_neither_kind_is_ignored`'s own second
  fixture-line widening (R-S1-7, Per-validator table, above) is a separate,
  Phase-5 text edit, not itself what makes this test go red at Phase 3 —
  **it does go red at Phase 3 (A-6, second predictive review corrects the
  prior text's "never red" claim), the same collateral reddening the
  paragraph above already names it for**, since it calls `parse_dump_lines`
  → `claim_row_in`, `todo!()` at this same phase, regardless of whether its
  own fixture text has been widened yet. The widening's own claim and
  behaviour never changed, so the widening itself contributes nothing to
  that reddening — it is a same-phase-5 re-edit to keep the fixture
  demonstrating what it always demonstrated, layered on top of a test
  already red for the unrelated, collateral reason.
- **Phase 5. Failing-first `#[validates]` tests, confirmed red.** Each
  validator calls its own cited function, whose body is `todo!()` — the whole
  red path, uniform, no per-claim table needed (the same sentence change B's
  own Phase 5 states). Fixtures vary every dimension the PO rulings name: a
  negated claim, a free-verb claim, a claim needing `{object}`/`{owner}`
  while that field is empty (three "no line"/`NothingToBind` fixtures,
  R-S1-4); the `Applies` direction of the same gate, and `s1_applies`'s own
  `true` direction directly (R-S1-5a); `bound_template`'s own two
  placeholders, fixtured with `object ≠ owner`, both `≠ _` (R-S1-3), so a
  swapped or dropped `.replace` fails; a `Self`-typed return substituted
  against a signature that carries an owner, and left unchanged against one
  that does not, with a `SelfDestruct`-shaped identifier proving only the
  whole token `Self` is replaced (R-S1-9); a matching return type for a
  citing edge that joins a signature, and a non-matching one, for **every**
  citing edge in turn, not only a resolved actor's (R-S1-1 — the applicable
  claim per edge, no fallback); an unparseable template or actual type; a
  tuple template including `()`, and its mismatched-arity `false` direction
  (R-S1-5a); a reference template differing only in mutability (proving the
  finding-7 fix, not just naming it); a path template with the wrong
  generic-argument count (`io::Result<()>` against `Result<(), _>`, README's
  own named case), and its differing-last-segment `false` direction
  (R-S1-5a); a path whose generic arguments are a tuple and a reference that
  match only structurally (`Result<(Session, _), _>` against
  `Result<(Session, Error), Error>`, `Option<&_>` against `Option<&Session>`),
  under `MatchingPathsCompareTheirLastSegmentAndArguments`, so deleting
  `type_matches`'s `Tuple` or `Reference` arm fails a validator of a claim
  cited on `type_matches` (landed in the Phase 5 redo `04b0b98`, after the
  validator-vacuity review); an unjoinable edge among a claim's several
  citing edges,
  fixtured so it also exercises `combine_unjoinable` against an identical
  line S2-noun's own fixture already produces (proving no duplicate
  survives, not just that a merge function exists); and `combined_total`'s
  own three-fixture validator (R-S1-6, Per-validator table, above) —
  `conform_status`'s own three validators are unchanged in shape, since
  `conform_status` is never given `s1_total`/`s2_total` separately.
- **Phase 7. Implement the leaves, gate, commit.** Every `todo!()` from
  Phase 3, not re-listed here a second time.
- **Phase 8.** Change = this LLD's own next edit; the two docs commits (Shape,
  "What lands by hand," items 3 and 5, above) follow the gate, by the main
  session, not by a phase agent.

### Phases (counts-doc)

**For counts-doc: a Phase 3 exit check alone**, the identical reasoning
"Phases (step 5, change B)" already gives — this change's own sequence is
1 → 2 → 3 → 5 → 7, no Phase 4, so there is one exit to run
`cargo lid-rs shape` and `cargo lid-rs lld-check` at, over the whole tree
widened by the
twelve new functions above (A-8, recounted review round 4: twelve, not
eleven — round 3's own eleven, less one for folding `claim_module_segment`
into `claim_slice` (R-A5), plus two for extracting `row_line` and
`no_slice_row` out of `slice_counts_table` (A-8)).

**Measured ahead of Phase 1, three times** (this document's own precondition,
the same kind of check "Phase plan," above, describes for S1's own
scratch-crate pass, done here directly against this branch's own tree
rather than a scratch crate, since the twelve new functions need no
dependency this crate does not already have): every function above was
written into `cargo-lid-rs/src/conformance/mod.rs`, as a throwaway edit
reverted exactly before this document was finished, and
`cargo run -p cargo-lid-rs -- shape` run after each —

1. **Skeleton form**, each new function's real signature with a step-6b
   `let _ = (params, …); todo!("…")` body (the Layer-0 skeleton constraint,
   Measure section above): `docs/intent/shape.md`'s own **Findings table**
   came back byte-identical to `HEAD` for all six library members —
   `conformance`'s own row stayed `0`.
2. **Real bodies, round 4/5 forms** (superseded below): `claim_slice`
   written in its single, plainest, prefix-free form
   (`let segment = claim.name.split("::").nth(1)?; layout::slice_owning(project, crate_root, &crate_root.join("src").join(segment))`,
   R-A5, above), first tried partially (`document_path`+`claim_slice`
   alone) and then complete: both runs produced `docs/intent/shape.md`'s
   Findings table byte-identical to `HEAD` — no new finding, on the first
   natural attempt, in either run — a genuinely different outcome from
   round 3's own `claim_module_segment`, which needed a second, reshaped
   attempt after its raw `?`-chain measured flow with a rule-V finding
   (Decisions, "`claim_slice` reads a claim's own module segment," above,
   records that history as a rejected alternative now that the redundant
   `prefix` parameter, the thing that made the chain reach for a receiver
   an F3 read could not see into, is gone).
3. **Round 6, item 3 (2026-09-25): re-measured with the round-5 forms**,
   since this run's own build predates `document_text(name, level,
   outcome)`'s signature (advisory 10 dropped the separate `counts`
   parameter) and `report`'s new per-crate `document_text`/`write_document`
   call — a stale build cannot stand as this document's own measurement of
   the design it now states. Built as one throwaway, all twelve functions
   with real bodies together, `Outcome`'s fifth field
   (`slice_counts: BTreeMap<String, usize>`, deriving `Traceable`), and
   `outcome_of`/`report`'s own updated bodies exactly as the Writing
   design and this document's own Shape rows state them today (`report`
   passing `outcome` whole to `document_text(&member.name, config.level,
   &outcome)`, never a separate `counts` argument): `cargo check -q -p
   cargo-lid-rs` compiled it clean, then `cargo run -p cargo-lid-rs --
   shape` was run twice. The **first** run found two real Rule B findings
   inside this throwaway build itself — `document_path`/`write_document`
   each "a leaf under F3" — because the throwaway's own first draft marked
   both `pub` with neither `#[leaf]`ed; this is a bug in the draft, not in
   the design, which the Shape rows below already state correctly
   (`document_path` alone `#[leaf]`+`pub`; `write_document` private,
   Decision "Visibility," above). Marking `document_path` `#[leaf]` and
   dropping `write_document`'s own `pub` and re-running produced
   `docs/intent/shape.md`'s **Findings table byte-identical to `HEAD`** —
   `conformance`'s own row stays `0` — and **no finding anywhere inside
   `cargo-lid-rs/src/conformance/mod.rs`** at all, confirmed by grepping
   the run's own output for the file's own path and finding nothing.
   `finding_lines_section`/`uncounted_lines_section`'s own
   `.sort()`-then-`if`/`else` bodies, `String`/`Vec<String>`-typed
   throughout, and `row_line`/`no_slice_row`'s own extraction out of
   `slice_counts_table`, produced no finding either, the
   `shape_report::findings_section`/`row_line`/`no_slice_row` precedents
   confirmed again under the round-5 forms. **`document_path`'s own
   `#[leaf]`+`pub` mark changes nothing in the Findings table but does move
   the *Pinned* table's own `conformance` row from `0` to `1`** (already
   present at `cargo-lid-rs/docs/intent/shape.md:427`, A-8) —
   `shape_report::is_pinned` counts it — the one genuine, byte-level
   difference from `HEAD`'s `shape.md` this amendment leaves, confirmed by
   `git diff -- cargo-lid-rs/docs/intent/shape.md` against the real,
   regenerated file, not assumed. No Findings row rose in either run;
   nothing here needed reporting ahead of a fix, per the standing
   "classifier-steering is still forbidden" rule. Reverted exactly
   (`git checkout -- cargo-lid-rs/src/conformance/mod.rs
   cargo-lid-rs/src/conformance/spec.rs cargo-lid-rs/docs/intent/shape.md`),
   confirmed by `git status --short` showing only this document modified.

Every "no shape finding measured"/"Verified no shape finding" statement
among the twelve rows above was checked against the round-6 run (item 3,
immediately above), not the stale round-4/5 one it superseded. None of
these runs reached `lid_rs_shape::classify`/
`check` directly against the *real* crate — `claim_slice`'s own exact
`dispatch_arity`/`first_failed` numbers cited in its Shape row (above) come
from a separate scratch-crate probe calling `lid_rs_shape::classify` on a
throwaway crate holding the identical candidate body (the `s1verify`-style
introspection "Shape rows verified against the real classifier" describes),
kept only in a scratch directory outside this worktree, never landed; every
other row without a measured `first_failed`/`dispatch_arity` states only the
measured **absence** of a Findings-table finding against the real crate,
never an unmeasured "fails F3." **Nothing ratchets the Pinned table** —
`shape_slice_rows`/`free_mark_rises` (`cargo-lid-rs/src/phase/mod.rs`
~1886-2007) read only the `| Slice | Level | Findings |` table, stopping at
the first blank line, before the separate `| Slice | Pinned |` table begins
— so the Pinned-table row's own rise is real, on the record here, and
carries no gate consequence. Separately,
`cargo run -p cargo-lid-rs -- conform` was run for real (not skeletoned),
with `claim_slice`/
`slice_counts_from`/`outcome_from` built exactly as designed, to produce
"The exact test," above — its own six generated `docs/intent/conformance.md`
files and the regenerated `cargo-lid-rs/docs/intent/shape.md` were reverted
(`git checkout --`/`git clean -f`) immediately after transcribing their
tables, leaving `git status --short` showing only this document modified.

## References

- `README.md:862-902`, `:904-907`, `:1244-1246`, `:1349-1354`, `:1536-1544`,
  `:1938-1939` — checks 19-22, the false-positive paragraph and the
  `[workspace.metadata.lid_rs.conformance]` example, the worked example, the
  honest-limits statement.
- `README.md:871` — check 19 (S1)'s own text, step 6b's own primary target:
  "an implementer's return type matches none of the verb's templates, with
  `{object}` bound to the claim's object type, never read as a wildcard."
- `README.md:862` — §4.7's own heading, scoping one `conformance.level` to
  every check the section states (S1's own share of it, Decisions above).
- `README.md:1989-2010` — §12's limits paragraph, the landing item (Shape,
  "What lands by hand," item 5, above) moves S1 (19) within.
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
  `cite_fn`/`item_path_expr`/`edge_registration`.
- `lid-rs-macros/lexicon.toml` — the four templated verbs S1 reads
  (`return`/`reject`/`emit`/`log`) and every other verb's own `"*"`; step 6b's
  own primary reference, superseding the prior text here that deferred it.
- `lid-rs/src/claim/mod.rs:57-90` — `ClaimMeta`'s own `object`, `owner`,
  `negated`, `templates` fields (step 6a's own widening; `owner`'s own doc
  comment states the "last segment removed" rule S1's own `{owner}` binding
  mirrors).
- `1ef0231` (`git show 1ef0231:cargo-lid-rs/src/conformance/lld.md`) — the
  PARKED `lld/conformance--s1` draft this document supersedes; its own commit
  message lists the six review findings resolved above.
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
  dependencies; step 6b adds `syn = { workspace = true, features =
  ["extra-traits"] }` (R-S1-10), `syn` already pinned at the workspace root,
  to the crate's own list. No `quote` is added.
- `syn::Type`, `syn::TypePath`, `syn::TypeTuple`, `syn::TypeReference`,
  `syn::PathArguments`, `syn::GenericArgument`, `syn::parse_str` (docs.rs,
  `syn` 2.x) — the structural matcher's own vocabulary (Behaviour, "The
  structural matcher," above); `extra-traits`'s own `Debug`/`PartialEq`
  derives on each (docs.rs, `syn` 2.x, "Optional features") are `token_equal`'s
  own comparison route (R-S1-10) and every skeleton's/fixture's own
  formatting and equality need.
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