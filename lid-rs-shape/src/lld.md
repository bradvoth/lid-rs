# A function is flow or leaf by its shape

## Context and Design Philosophy

§0's rule is that dispatch and work are separate functions: a function either
makes one flow decision or does one unit of work, never both, and *a leaf with
a branch in it is a requirement nobody wrote down*. The rule is this project's
premise. Nothing enforces it.

What enforces something adjacent is check 7, `clippy::cognitive_complexity` at
a threshold of 4. README is explicit about what that misses: "What check 7
cannot see — a flat dispatcher whose arms do work — is rule A's job (check
15)." A twelve-arm `match` whose arms each do work has complexity 1 and passes.

The gap is a definition. §0's rule needs a notion of *dispatch* a tool can
apply and nobody can opt out of — and README §3.7 says why a marker cannot be
it: "a marker attribute that declares 'this function is routing' is evaded by
omitting it. So the classification is derived from the body, and the markers
only pin it."

### Constraint 2 permits this, in its own words

This slice parses Rust source, which reads like the thing constraint 2
forbids. It is not, and the constraint says so itself:

> Syntactic passes over one item's tokens are permitted — classifying a body's
> shape, reading a signature's type tokens — because they resolve nothing;
> **the line is resolution, not parsing.**

Those two permitted operations are this slice's two operations. README §3.7
names it again: "The shape pass is a `syn` pass over the source of one crate —
permitted by constraint 2 because it resolves nothing." Two boundaries follow
and bind every decision below: the pass reads **one crate's** source — the
module tree rustc compiles for it, not merely the files beneath its directory
— not a workspace graph; and rule V compares **written type tokens**, never
resolved paths. A V that chased `String` through a `use` alias would cross the
line.

`CLAUDE.md` states the carve-out and names this slice as what it is for
(`CLAUDE.md:93-98`), so this workspace's agents are not misdirected. The file
that states the prohibition without the carve-out is
`cargo-lid-rs/templates/AGENTS.md:63` — "Parse Rust source to reconstruct the
intent graph" — which `cargo lid-rs init` writes into **every scaffolded
downstream project**, where it reads as forbidding a check the tool ships.
Deferred 5.

### Rule V needs no vocabulary, which is why this slice does not wait

README §3.6 states rule V as an **allow-list**: "Parameter types and the `Ok`
type may be vocab types, `Outcome` enums, or those wrapped in `&`, `&mut`,
`Option`, `Result`, `Vec`, `Box`, `Arc`. Not `String`, `&str`, `bool`,
integers, floats, `char`." The distinction is not cosmetic: a deny-list
accepts `PathBuf`, `Duration`, `HashMap` and `serde_json::Value` at a flow
boundary, all of which README's reason for rule V rejects as surely as it
rejects `String`.

The allow-list needs the set of vocabulary type *names* — which a token pass
can compare against without resolving anything, so constraint 2 is not the
obstacle. The obstacle is that nothing holds that set: slice 17 chose not to
build a `TRACEABLES` registry, because its own check needed none.

So check 18 as README states it cannot be built until something enumerates the
nouns, and **this slice narrows rule V to the deny clause** — catching the
primitives README names and missing every other non-vocabulary type. That is a
narrowing of the specification, and under tenet 1 it is recorded as one: the
narrowing is named in the claim itself, so no reader of the claim mistakes it
for README's rule, and README owes either an amendment or a note that the deny
clause is rule V's ramp. Deferred 6.

## Behaviour

### The classification, and what the pins are for

A function is **flow** iff its body satisfies all six of README §3.7's rules,
quoted here because a reader must be able to derive this slice from this
document:

- **F1** every statement is `let pat = call(...)?;`, `call(...)?;`, or the tail call;
- **F2** at most one decision structure — one `match`, or one two-way `if` — and every arm is a single call;
- **F3** arguments are paths, field accesses, references, or accessor chains;
- **F4** no closures or blocks;
- **F5** no literals but `()`;
- **F6** no macros but those in `shape.allow_macros` (`todo!` and `unimplemented!` by default, so a skeleton is flow).

Otherwise it is a leaf. The pass answers, for every function of a crate, flow
or leaf and why — which F-number it failed first, so a report names the rule
rather than the verdict.

`#[flow]` and `#[leaf]` are **pins, not classifications**. `#[flow]` says this
function must stay routing and check 17 fails when it acquires work. `#[leaf]`
on a public function is rule B's escape: a public leaf is allowed and counted,
which is what "counted and reported" means — the mark exists to be visible, the
shape `#[lid(free)]` copied from it. **Defining the pins is not this slice's**
— see "The pins are a slice of another crate" below — **but reading `#[flow]`
for rule P is, as of this amendment (2026-09-23)**: the mark is read from
already-parsed tokens exactly as `#[leaf]` already is, and reading it needs
nothing the defining crate alone could supply (Decisions, "Check 17 (rule
P)...").

### The rules this slice carries

- **A (check 15)** — routing among `shape.dispatch_arms` or more kinds must be flow.
- **B (check 16)** — every `pub fn` in a slice's `mod.rs` is flow or carries `#[leaf]`.
- **P (check 17)** — a function marked `#[flow]` whose F1–F6 verdict is leaf is
  a finding. **Reversed into this slice, 2026-09-23** — see "Rule P,
  mechanically" below and the Decisions row it corrects.
- **V (check 18)** — a flow signature uses no primitive, wrappers unwrapped.
  **Narrowed to README's deny clause by this slice**, per the section above.

README states a fifth rule, **C**: the complexity threshold is uniform,
because flow nodes hold one decision structure by F2. It has no check number
and is not in the HLD's row for this slice. It is not a check but the *reason*
the re-measurement below is meaningful, and it is recorded here so a reader
does not go looking for check 19 in the wrong place.

### Rule P, mechanically

`Shape` gains a second mark, `marked_flow: bool`. The field itself lands by a
hand `cascade:` commit before Phase 3 (initialized `false` in `verdict.rs`'s
`shape_of`), because a sibling crate's exhaustive matches need the type to
exist before this slice may touch it — "What lands by hand", item 8, below.
This slice's own Phase 3 then writes what reads it: a `marked_flow` function
beside `marked_leaf` (`verdict.rs:69-70`) that reads the mark through a shared
private leaf, `attribute_named` — "Two spellings, one reader," below, which
also corrects `marked_leaf` itself to read through the same leaf. Nothing
about *reading* either mark differs between the two — both are read from
source, change no verdict, and the classification stays derived from the body
alone (README §3.7).

**The predicate.** Rule P fires when `shape.marked_flow && !shape.flow` — a
function pinned `#[flow]` whose F1–F6 verdict is leaf, exactly README's "has
acquired work". `rule_p(shape: &Shape) -> Option<Finding>` takes no other
argument: unlike A (`dispatch_arms`), B (`slice_mods`) or V (`signatures`,
`wrappers`), P needs no workspace knob and no second answer — everything it
tests is already on the one `Shape` it is given.

**`saw` names the first failed rule**, the choice rule B already makes:
`format!("a leaf under F{}", shape.first_failed.unwrap_or_default())`. A
report that only said "acquired work" would repeat what the rule already
means; naming the F-number is the one thing `Shape` carries that a reader of
the finding could not otherwise reconstruct.

**No visibility or location restriction.** README's check 17 reads "a
`#[flow]` function", not "a public one" or "one in a slice's `mod.rs`" —
unlike rule B, rule P is not scoped to `slice_mods` and does not test
`shape.public`. A private function pinned `#[flow]` that regresses to a leaf
is exactly as much a broken pin as a public one; the mark is the author's own
promise about that function, not a promise about the slice's surface.

**Ordering.** `findings_for` chains `rule_p` between `rule_b` and `rule_v`,
matching README's check numbering (15, 16, 17, 18) rather than the order the
rules happen to be declared in, so a function violating more than one rule
reports in check-number order — the same convention `first_failed` already
uses for F1–F6.

**Caution checked: this crate reads itself.** No function in `lid-rs-shape`'s
own `src/` carries either spelling of `#[flow]` today (see the ratchet
measurement below), so self-application raises no rule-P finding the way the
rule-B burn-down found one for `classify`. `attribute_named` is a generic
name-matching test with no function-name-based special case, and no fixture in
`verdict.rs` or `violations.rs` names a real function, so adding it — and
rewriting `marked_leaf` onto it — changes no existing test's verdict.

**The conjunction, pinned by two boundary claims.** `marked_flow &&
!shape.flow` has two wrong neighbours a claim must rule out on its own —
`marked_flow || !shape.flow` (the connective flipped to `||`) and an
always-`Some` `rule_p` that reads neither field. A pinned function that
**stays** flow (`marked_flow: true, flow: true`) must give no finding: this is
the boundary `lid-rs-macros/src/lld.md:595-597` already asked for — "a fixture
function pinned `#[flow]`... beside a pinned flow body that it must not
\[report\]" — and it is a finding the `||` reading would wrongly raise, so the
same fixture also falsifies that mistake. An **unmarked** leaf
(`marked_flow: false, flow: false`) must give no finding too: this is a
second, independently-nameable boundary — "not every leaf is a broken pin,
only one actually pinned" — and it independently falsifies both the `||`
mistake and an always-`Some` `rule_p`, the same way the marked-and-flow case
does from the opposite corner of the truth table. Two claims, not one,
matching this document's own precedent for splitting independently
falsifiable statements (Decisions, "F1–F6 are six claims, not one").

**Two spellings, one reader.** The real pins are used in exactly one place in
this tree, `lid-rs/tests/ui/pass/pins.rs`, and every use there — `:7`, `:12`,
`:20`, `:27`, `:30`, `:37` — writes the **qualified** path,
`#[lid_rs::flow]`/`#[lid_rs::leaf]`, never the bare form. `marked_flow`'s
planned body, `attrs.iter().any(|a| a.path().is_ident("flow"))`, recognises
only the bare spelling and misses every one of those six real uses — the same
gap `marked_leaf` already has today, landed at `12ec913` before this
qualified spelling was on anyone's radar. Both marks are corrected together,
by one shared private leaf rather than two copies:
`fn attribute_named(attrs: Foreign<'_, [syn::Attribute]>, name: &str) -> bool`,
matching a path against `name` either bare (`path.is_ident(name)`) or as the
two-segment form `lid_rs::<name>` (`path.segments.len() == 2 &&
path.segments[0].ident == "lid_rs" && path.segments[1].ident == name`) — one boolean expression inside
one `.any()` closure, no `match`/`if`, so it stays a leaf with dispatch arity
0 exactly as `marked_leaf` is today; shape-clean by the same argument.
`marked_leaf` becomes `attribute_named(attrs, "leaf")` and `marked_flow`
becomes `attribute_named(attrs, "flow")`. **Measured, so the fix is not a
silent behaviour change to rule B's existing counts:** every `#[leaf]`/
`#[lid_rs::leaf]` use in a crate `src/` —

```console
grep -rn '#\[leaf\]\|#\[lid_rs::leaf\]' --include='*.rs' */src
```

— is 28, every one of them the bare spelling; zero use the qualified form.
`marked_leaf` recognising `#[lid_rs::leaf]` too therefore changes no existing
finding or count, only closes a latent gap for a consumer who has not written
one yet.

**Shape-clean.** `marked_flow`, `rule_p` and the shared `attribute_named` are
all private, non-routing leaves — a boolean expression and, for `rule_p`, one
`.then()` call, dispatch arity 0 — classified exactly as `marked_leaf` and
`rule_a` already are. None is `pub`, so rule B does not reach them; none
routes among kinds, so rule A does not; none is flow, so rule V does not.
Adding them raises this crate's own `ShapeCounts` by zero.

### The ratchet: rule P adds zero findings today

`ShapeCounts` refuses any rise in a slice's own findings count, so a new rule
must be measured before it is built, not after. `#[flow]` reaches source only
through the pins `lid-rs-macros` exports (`lid-rs-macros/src/lib.rs:75-81`),
and the crates the shape pass classifies are `project.library_members()`'s —
every workspace member with a library target, `xtask` excluded for having
none (`Project::library_members`, `cargo-lid-rs/src/project.rs:116-122`).
Verified 2026-09-23:

```console
grep -rn '#\[flow\]\|#\[lid_rs::flow\]' --include='*.rs' \
  lid-rs/src lid-rs-macros/src lid-rs-shape/src cargo-lid-rs/src \
  lid-rs-pipeline/src xtask/src
```

Two hits, both inside `lid-rs-macros/src/expand.rs` (`:387`, `:399`) — a `///`
doc comment naming the attribute in prose, not an attribute written on a real
function. There are **two** actual invocations anywhere in the tree, both in
`lid-rs/tests/ui/pass/pins.rs`, a trybuild fixture under `tests/`, which the
shape pass never reads (`classify` walks a crate's `src/`, not `tests/`) and
which the population above excludes for the same reason: `:7` and `:30`, and
both write the **qualified** form, `#[lid_rs::flow]`, never the bare
`#[flow]` this grep also asks after — matching "Two spellings, one reader",
below. **Zero functions in any member's `src/` carry either spelling, so
rule P adds zero findings on landing** — this slice's own `ShapeCounts` row
is unaffected and stays at `warn`, for the reasons the two other open rules
(A and V) already give.

### What a signature carries, and whose function it is

The pass's second answer is one `Signature` per function: the file and the name
the two answers join on, the type tokens of every parameter in declaration
order, and the whole written return. Every function of the crate has one,
whether the classification called it flow or leaf, because rule V reads these
tokens for the flow nodes and a conformance check reads them for every
implementer of a claim.

A signature also carries **whose function it is**. For a function read from an
`impl` block, the owner is the tokens of the block's self type as the source
wrote them — the bare name for `impl Shape`, and the name with its generic
arguments where the block wrote them. For a function read from a `trait`
block, the owner is the trait's name. For a free function there is none. The
rendering is the one both type positions already use — the tokens through
`quote::ToTokens`, `to_token_stream().to_string()` — so an owner is spelled the
way `parameters` and `returns` are spelled, and a consumer comparing them
compares like with like.

Written tokens, not a resolved type. A block written `impl Report` names the
owner `Report` whether this crate declares that name or reached it through a
`use`, and a `Self` written in a parameter or in the return stays `Self`: what
the owner supplies is the thing `Self` stood for at that declaration, and what
to do with the pair is the consumer's. Nothing is looked up, which is what keeps the addition
inside the carve-out this document's Context section quotes — one item's
tokens, read and not resolved.

The owner is decided where the item kinds are already told apart, in
`functions_of`: the one function that knows whether the tokens it is walking
came from a free function, from an `impl` block or from a `trait` block. Those
three kinds are one decision and it stays in that one body; the helper that
assembles a function's pieces takes the owner as another piece, and
`signature_of` copies it across as it copies the file and the name. Nothing
else about the reading changes — the same functions are found, in the same
order, and a verdict is answered for each of them as before.

### The crate knows nothing about the workspace

Every fact about *this workspace* that a rule needs is **passed in by the
caller**, not read by the crate. That is not tidiness; it is forced. The
accessors that read `[workspace.metadata.lid_rs]` — `Project::setting_in`,
`Project::workspace_setting`, `Project::root_package_setting` — are all
**private** and live in `cargo-lid-rs` (`cargo-lid-rs/src/project.rs:232`,
`:238`, `:261`), and the HLD's graph runs `SHAPE --> CARGO`
(`lid-rs/docs/intent/hld.md:159`): `lid-rs-shape` cannot depend on
`cargo-lid-rs`, so there is no path by which it reads any metadata at all.

So `check` takes its configuration and its workspace knowledge as arguments:

- **`level`**, `shape.dispatch_arms`, `shape.allow_macros` and `shape.wrappers`
  — read from the metadata table by `cargo-lid-rs` and handed over.
- **Which files are slice `mod.rs` files** — rule B's input. "A slice's
  `mod.rs`" is a layout question, and `cargo_lid_rs::layout` is the one place
  that answers it. The pass can see that a file is *named* `mod.rs`; it cannot
  know whether it is a slice's. The caller passes the set.

This also settles a question the crate could not otherwise answer: with the
knobs injected, `lid-rs-shape` has no default to disagree with README about.

### What it runs as, and the dependency direction that decides it

**Stated as a manifest fact, because the obvious design is a cycle.**
`#[implements]` expands to `::lid_rs::IMPLEMENTATIONS`
(`lid-rs-macros/src/expand.rs:35`) and `derive(Spec)` to
`::lid_rs::claim::ClaimMeta`, so **any crate carrying citations depends on
`lid-rs`** — and this slice's phases put citations in `lid-rs-shape`. Meanwhile
`intent_graph!` is `macro_rules!` using `$crate::` throughout
(`lid-rs/src/graph/mod.rs:76-124`), so for its emitted test to call the pass,
`lid-rs` must reach `lid-rs-shape`. `lid-rs` → `lid-rs-shape` → `lid-rs` is a
package cycle: it fails at manifest resolution, before any phase's code exists.

**This slice therefore has one entry point, not two: `cargo lid-rs shape`.**
`cargo-lid-rs` already depends on `lid-rs`, and the HLD already draws
`SHAPE --> CARGO`, so `cargo-lid-rs` → `lid-rs-shape` → `lid-rs` is acyclic and
needs no new edge anywhere else. **What the dropped entry point costs, stated
exactly:** the pipeline's gate tables run `shape` as a command at phases 3, 4,
5 and 6 (`lid-rs-pipeline/docs/intent/pipeline.md:287-297`) — but **not at
phase 7**, whose row is line 298 and reads `["suite", "mutants", "regen",
"graph", "sync --check", "site"]`. `suite` is `cargo test --lib`, covering
checks "15-26" (`:224`), which is exactly the `intent_graph!()`-emitted test
form this slice declines to build (Deferred 7). So the one phase where the
citation would have to carry the argument is the phase where the dropped
mechanism *is* the mechanism. Neither composite is built, and neither README
§4.5's list nor `CLAUDE.md`'s gate runs `shape` today; adding it to both is
item 6 below.

The cost is honest and recorded: README §3.7 says the pass "runs as a test
(`intent_graph!()` emits it) **and** standalone as `cargo lid-rs shape`". This
slice builds the second and not the first. Under tenet 1 that is a narrowing
the README owes an amendment — Deferred 7 — and it is the reason
`intent_graph!()` is **not** in "What lands by hand".

`lid-rs-shape` is a new **publishable** member — forced, not chosen:
`cargo-lid-rs` depends on it and is published, and a published crate cannot
depend on an unpublished one. It therefore joins the gate's `cargo package`
invocation and the publish slice's set; that is item 6 below. Note the
catalog needs nothing: it derives `-p` from `publishing_members`
(`cargo-lid-rs/src/catalog/mod.rs:241-255`).

### The ramp, and what records it

`level` makes the first landing honest: this slice's four checks denying
against a tree of unclassified functions would block the slice's own gate.
The default when `shape.level` is absent — which is this workspace's state today, since the root
`Cargo.toml` holds only `mutation_scope` and no
`[workspace.metadata.lid_rs.shape]` table at all — is **`warn`**, and the
lookup falls back workspace → root package, as `Project::configured_scope` does
(`cargo-lid-rs/src/project.rs:102-111`).

**Settled: the gap is closed, from the other side.** README made a `warn`
ramp legitimate on a condition — "`warn` counts are committed in `trace.md`
so the ramp is visible in the PR diff" — and this section's own words above
recorded that nothing committed the interval's counts. The counts are now
committed, but not by this slice and not in `trace.md`: `cargo-lid-rs`
0.3.26 (`bec5178`, the `shape_report` slice) walks every library member and
writes each crate's own `docs/intent/shape.md`, a sibling of `trace.md`
under the same `docs/intent/` directory, because `lid-rs` cannot depend on
`lid-rs-shape` without depending back on itself through `intent_graph!()`'s
own emission (Decisions, "One entry point"). `cargo-lid-rs` carries no such
cycle, so it is the caller and the writer. What is still open is exactly
what was open before: **freshness gating** — nothing compares `shape.md`
against a fresh run the way check 26 compares `trace.md` against the
registry — which is `shape_report`'s own Deferred 3, carried forward to
burn-down step 3.3d. See Open Question 1, below, for the corrected record.

### The threshold is a measurement this slice makes and does not act on

README §7: "`cognitive-complexity-threshold = 4` is a starting point, not
scripture… the threshold the design implies is 1 — but this workspace's own
code raised six hundred warnings at 1 before the shape pass existed to say
which were flow nodes, so the number is a measurement to make, not a value to
assert."

The HLD's row for this slice ends "the complexity threshold **re-measured with
the classification in hand**" (`lid-rs/docs/intent/hld.md:197`). That
measurement is the **join of `cargo clippy` at threshold 1 against
`shape-classify.json`** — how many warnings at 1 fall on flow nodes versus
leaves. It is a report, not shipped code, so it produces no Shape row; it is
taken **after Phase 6**, because it needs the real classifier rather than the
throwaway one, and it is **recorded in this slice's Phase 7 commit message**.
Changing `clippy.toml` on that evidence is a separate act — Deferred 1 — because
a threshold change touches every crate and its own template, and because a
measurement that arrives with its conclusion already applied is not evidence.

### The measurement, and why its classification half is withdrawn

The circularity a reviewer named — the instrument is the thing the slice builds
— is broken by a throwaway `syn` pass written outside the repository, where no
phase policy reaches and nothing is committed but its numbers.

**The population must be stated, and the earlier one was wrong.** The
classification figures previously recorded here were taken over 91 parsed
files. The five members' `src/` trees hold **51** `.rs` files; the remainder
came from `lid-rs/tests/ui/**` and `xtask/fixtures/**` (56 `.rs` files between
them) — compile-failure fixtures and deliberately-bad gate self-test crates,
written to violate these very rules and never run over by any check. Those
figures are therefore **withdrawn**, not adjusted: the earlier selection cannot
be reconstructed from the number alone, so the classification must be re-taken
rather than scaled.

What is verified, over the five members' `src/` trees, 2026-09-11:

| | |
|---|---|
| `.rs` files under the members' `src/` | 51 |
| `pub fn` | 408 |
| **`pub fn` in a `mod.rs`** | **200** |

**What this says about rule B, which is the rule the ramp turns on.** Rule B
governs only `pub fn` in a slice's `mod.rs`, so **200 is the hard ceiling** on
rule-B violations, and not all 200 — only the leaves among them, and only those
in a *slice's* `mod.rs` rather than any. The earlier conclusion — "130 rule-B
violations… in the hundreds" — counted public leaves across the whole parsed
population against a rule that reaches a fifth of it, and is arithmetically
impossible. The honest statement is **tens, under a ceiling of 200**.

**Which way that points.** It does not reverse the ramp: any count above zero
blocks a deny-on-landing, because the pass gates at Phase 7 and this slice's
own tree is unclassified. But the ramp decision was previously asserted as
*settled by the measurement*, and the measurement that settled it was wrong.
The Decisions table kept the question open while the prose closed it; the table
was right. It stays open, and the classification is re-taken before Phase 2 —
now over a stated population.

### What the pass does when it cannot answer

One sentence each, because the absence of these cost two earlier slices a phase
stop:

- **A file `syn` cannot parse** — a `Finding` against the file, not a panic and
  not a skip; a source file this pass cannot read is a gap in the check's
  coverage and must be visible.
- **A crate with no `src/`** — no findings and no error; a member with nothing
  to classify is not a violation.
- **A `#[cfg]`-gated module** — classified as written, because the pass reads
  tokens and resolves nothing, including cfg; the gate is not evaluated.
- **A macro-generated function** — invisible, because it does not exist as
  tokens in the source; F6 governs the macro *invocation* in the enclosing
  body, which is the only thing the pass can see.
- **A `mod.rs` reached by `#[path]`** — followed as a file path when the
  attribute is a literal, with no bound on where that path leads, and
  otherwise reported as unreachable; the pass walks files, and a `#[path]` it
  cannot read is coverage it must not claim.
- **A `#[path]` cycle** — never reached: the gate runs `cargo check` before it
  runs the walk, and rustc refuses a module cycle before the walk could see
  one.

**The literal's bound, and the cycle precondition.** A literal `#[path]` is
followed wherever it points, inside the crate's directory or outside it:
`declared_file` joins it to the searched directory with no bound
(`source.rs:147`), and rustc compiles that file into the crate regardless of
where on disk it sits. "One crate's source," through this document, names the
module tree rustc builds for the crate, not the directory tree beneath its
`src/`. A module cycle is the one shape the walk does not defend against, and
it does not need to: rustc refuses it first. Two files reproduce it: a
`src/main.rs` holding `#[path = "main.rs"] mod a; #[path = "b.rs"] mod b;`,
and a `b.rs` naming `main.rs` back the same way. Building that crate fails:

```console
error: circular modules: src/main.rs -> src/b.rs -> src/main.rs
```

The gate runs `Step::Check` before `Step::Shape`
(`cargo-lid-rs/src/phase/mod.rs:1486`, `:1490`) and stops at the first failing
step (`execute_with`, `:1512-1513`, a `try_for_each`), so a walk running under
the gate never reaches a crate rustc has refused. Only `cargo lid-rs shape`
run directly against a crate that does not compile could reach one, and that
is outside this pass's contract. The walk keeps no record of the files it has
already read (`read` → `read_parsed` → `read_all` → `read`, `source.rs:41-57`)
on that precondition.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| The pass is a new plain library, `lid-rs-shape` | A workspace member depending on `syn`, reading one crate's source (the module tree rustc compiles for it, not its directory) | Put it in `cargo-lid-rs`; make it a proc-macro crate | README's layout and the pipeline both name the crate. It is the workspace's first non-proc-macro `syn` dependency, which tenet 3 admits — `syn` is named core. |
| One entry point: `cargo lid-rs shape`, not `intent_graph!()` | `cargo-lid-rs` → `lid-rs-shape` → `lid-rs`, acyclic | (a) `lid-rs` takes `lid-rs-shape` as a **dev**-dependency — cargo permits dev cycles, but `$crate::` cannot reach it, so `intent_graph!` must emit an absolute `::lid_rs_shape::` path, making it **every consumer's** dev-dependency and requiring a line in `cargo-lid-rs/templates/manifest_tables.toml`. (b) `lid-rs-shape` carries no citations, so `lid-rs` may depend on it normally — rejected: a slice with no citations fails checks 10 and 11 and is outside the methodology. | Any crate with citations depends on `lid-rs` (`expand.rs:35`), and `intent_graph!`'s emitted test would make `lid-rs` depend back: a package cycle that fails at manifest resolution. The chosen direction adds no edge to any consumer and needs no absolute-path emission. The checks still gate at every phase through the pipeline's command tables. The cost is a README §3.7 narrowing, Deferred 7. |
| Rule V is narrowed to README's **deny clause** | Primitive names and README's wrappers, as injected constants | Implement README's allow-list now; wait for slice 17 | README §3.6 states V as an **allow-list** (README.md:513-516), and an allow-list needs the set of vocabulary names, which nothing in the tree holds — slice 17 chose not to build a `TRACEABLES` registry. Constraint 2 forbids resolving a type token, so the deny clause is what a token pass can decide today. The narrowing is named in the claim and owed a README amendment (Deferred 6). |
| The crate reads no workspace metadata; the caller injects it | `check` takes the three knobs and the set of slice `mod.rs` paths as arguments | Read the metadata in `lid-rs-shape`; hard-code README's defaults | `setting_in`, `workspace_setting` and `root_package_setting` are private and live in `cargo-lid-rs` (`project.rs:232`, `:238`, `:261`), which `lid-rs-shape` cannot depend on (HLD `SHAPE --> CARGO`). Injection is the only direction available, and it also gives rule B the layout knowledge the pass cannot derive. |
| Whether check 17 (rule P) is this slice's | **Reversed 2026-09-23 (this amendment): P is in this slice.** `Shape` gains `marked_flow` (mirrors `marked_leaf`); `rule_p` (mirrors `rule_a`) fires when `shape.marked_flow && !shape.flow` | *Originally chosen*: rules A, B and V here, P landing with the pins on a `lid-rs-macros` change branch, on the argument that `#[flow]` "lives in `lid-rs-macros`" and no phase of this slice can write it. Also considered and rejected then: build all four here, deferring B as well. **Rejected today**: a separate `lid-rs-macros` slice to hold rule P | The original reasoning conflated *defining* the pin (genuinely `lid-rs-macros`'s, unaffected by this amendment: `seat_of` still refuses every phase-written path under it, `policy.rs:60-73`) with *reading* it, which needs no dependency on the defining crate at all. `marked_leaf` (`verdict.rs:69-70`, landed for rule B at `12ec913`) reads `#[leaf]` over already-parsed tokens; the pins already exist and are re-exported (`lid-rs-macros/src/expand.rs:387-400`, `lid-rs-macros/src/lib.rs:75-81`, `pub use ::lid_rs_macros::{flow, leaf};` at `lid-rs/src/lib.rs:57`), so nothing about *reading* `#[flow]` was ever blocked by phase policy — only *writing* the macro was, and rule P writes no macro. A separate `lid-rs-macros` slice for rule P would put one shape-pass rule in a different crate from its three siblings (A, B, V) for a reason — "no phase here can write the pin" — that was never actually about the rule, only about the pin's own definition. |
| How the `shape_report` cascade lands | Two stacked branches — `lld/lid-rs-shape--rule-p` (this one), then `lld/shape_report--rule-p` on top — squashed into **one** commit on `main`, after the latter's own Phase 7 gate passes | (a) Land this slice alone once its own Phase 7 gate passes, then `shape_report`'s separately, keeping "one commit per slice" literal; (b) fold `shape_report`'s whole rework into this slice's own phases | Pipeline.md gives the reason for "one commit per slice" as legibility, not indivisibility: "`main` reads as one commit per slice and the `lld/*` branch keeps the refinement narrative forever" (`pipeline.md:30-32`) — itself in service of the workspace's harder constraint, tenet 2, "no development window where the repo would fail its own methodology." (a) violates that harder constraint directly: this slice's own main commit would ship the hand cascade's `Finding::RuleP { .. } => todo!()` arms in `cargo-lid-rs`, reachable and panicking the instant any consumer's own `#[flow]` pin regresses to a leaf — a non-deployable `main` for however long `shape_report`'s own slice takes. (b) is unavailable: `policy::allowed_paths` scopes a phase to its own slice, and `shape_report` is a different crate's module. The proc-macro companion mechanism already accepts the same trade at smaller scale — a slice's phases write both its own crate and its companion (`lid-rs-macros/src/lld.md`, "What Phase 3 writes in the companion"), landing as one slice's commits rather than two, because the two crates are not independently deployable mid-slice. This pair is two slices' worth of phases rather than one crate's companion, but the constraint has the same shape: the cascade's `todo!()` arms make this slice alone non-deployable until `shape_report`'s own Phase 7 replaces them, so the grouping rule treats the pair as one landing unit, exactly as `main gets one commit per slice` already yields to its own purpose — that every `main` commit builds, passes and is deployable — for a companion. |
| The classification is derived, the marks only pin | F1–F6 from the body; `#[flow]`/`#[leaf]` as pins | Classify by attribute | README §3.7: a marker is "evaded by omitting it". A derived classification cannot be opted out of, which is the whole point of rule A. |
| F1–F6 are six claims, not one | One claim per rule, plus one for the verdict they compose | One claim "a function is flow iff F1–F6", table-driven | Each F-rule is a decision, and §0's rule makes every decision a claim. Check 14 binds one validator per claim, so one claim over six rules forces a single table-driven test whose failure names the table row rather than the rule; six claims give six validators that each name their rule, which is what a report needs. |
| The threshold is measured, not changed | This slice reports the warnings-at-1 join in its Phase 7 commit | Lower it to 1 here; leave it unmeasured | Six hundred warnings at 1 is what made the number a measurement. Applying a conclusion in the commit that produces the evidence leaves no step at which the evidence could have said otherwise. |
| The owner travels on the signature, rather than being worked out by the consumer | `signatures` records the block's written self type beside the parameter and return tokens, as one more written thing | (a) the consumer works out `Self` for itself — it is handed `Signature` values and no tokens, so it would have to read the crate's source a second time; (b) the consumer treats a written `Self` as a wildcard matching whatever a document claims — measured and dropped | The reading holds the tokens at the moment it knows the item kind, and carrying them on costs one field; a consumer may not resolve a name at all (constraint 2), so a `Self` it cannot expand is a comparison it cannot make, and a second reading of the same source would be a second implementation of the same pass. The wildcard was dropped because it goes silent exactly where a written return is most likely wrong: `-> Self` on `impl Report` and on `impl Finding` would both accept a document naming either, so a return that drifted from the block it was written in is the one case a wildcard cannot see. |
| **This crate has no `level`.** Every rule reports; nothing here gates | `check` returns `Finding`s and takes no level | Inject `level` into `check`; a third state for unregistered rules | This is the row that makes Phase 2 possible, and an earlier draft had it the other way. If a rule's claim reads "shall fail" under one measurement and "shall report" under another, Phase 2 cannot write the claim, Phase 5 cannot write its validator, and check 14's one-validator-per-claim binding makes the choice unrecoverable without a rename cascade — so **every claim of this slice is written level-agnostically, as `Finding` production**. That is what the row above already required: a crate that reads no workspace metadata and writes no files has no business knowing whether a finding is fatal. `shape.level` is applied by `cargo lid-rs shape`, in `cargo-lid-rs`, which owns the exit status. The measurement then decides only that caller's default, which is a metadata value and not a claim, and so can wait for the pass that measures it. |
| Whether the walk defends against a `#[path]` cycle | It does not: the precondition is that rustc has already accepted the crate, and rustc refuses a module cycle before the walk could see one | (a) a set of visited files, threading a fourth argument through `read`, `read_all`, `read_parsed` and `submodule_files` — rejected: a file two `#[path]` attributes each name once would then be classified once, where rustc compiles it twice, trading correctness for a case the gate never delivers. (b) an ancestor chain with a new `Finding::CircularPath` kind, changing the same three signatures to carry it — rejected for the same signature cost, and for a finding kind whose input the gate never delivers | The gate runs `Step::Check` before `Step::Shape` (`cargo-lid-rs/src/phase/mod.rs:1486`, `:1490`) and stops at the first failing step (`execute_with`, `:1512-1513`), so a walk under the gate never reaches a crate rustc has refused; measured directly, rustc's own refusal reads `error: circular modules: src/main.rs -> src/b.rs -> src/main.rs`. Only running `cargo lid-rs shape` against a crate that does not compile could reach one, and that is outside this pass's contract. |
| Whether a literal `#[path]` naming a file outside the crate's directory is followed | Followed, with no bound: `declared_file` already joins the literal to the searched directory unconditionally (`source.rs:147`) | Report it `Unreachable`, the finding a non-literal `#[path]` already raises | rustc compiles that file into the crate wherever on disk it sits, so a bound here would cover less than rustc does. "One crate's source" names the module tree rustc builds for the crate, not the directory tree beneath its `src/`. |
| How the 25 `#[lid(untraced)]` parameters meet the `Traceable` bound | Ruled 2026-09-28: one crate-private borrowed wrapper, `Foreign<'a, T: ?Sized>(&'a T)`, hand-implementing `Traceable` with `NOUN = "Foreign"`, `Clone`/`Copy` by hand and `Deref<Target = T>`; the 25 parameters change from `&syn::X` (and `&[syn::Attribute]`) to `Foreign<'_, syn::X>` (and `Foreign<'_, [syn::Attribute]>`), and all 25 marks go | Per-type lifetime newtypes, `#[derive(Traceable)] struct Block<'a>(&'a syn::Block)`, one per wrapped type; a `record` override writing `core::any::type_name::<T>()`; a shared `lid_rs::Foreign` in the vocab slice | `derive(Traceable)` refuses a type parameter (`lid-rs-macros/src/noun_assertion/mod.rs:46-63`), so the impl is hand-written; `Traceable` is not sealed, only `Noun` is, through `Declared`. The vocab recording convention's own row for a wrapper's `NOUN` holds here too: `const NOUN` cannot format `T::NOUN` without a dependency tenet 3 refuses, so a generic impl's `NOUN` is one literal regardless of `T`, and `"Foreign"` follows it — the parameter's own name, not the wrapper's, is what distinguishes one recording from another. Rule V denies only the 18 primitive spellings, so the wrapper moves no V count either way. All 25 parameters sit on private or `pub(crate)` free fns, none a trait-impl method, and no fn outside `lid-rs-shape` calls one, so the change is crate-internal. The per-type newtypes were rejected: the derive admits them, but the crate would need eleven types, each with its own `Deref`, recording only the `syn` type's short name — which the fn's own signature already states. The `type_name` override was rejected: std documents that string as best-effort and changeable between compiler versions, and unwrapping it for `[syn::Attribute]` would need parsing, a branch in an uncited impl. The shared `lid_rs::Foreign` was rejected: it is a public API addition to `lid-rs` and a phase change with a claim, for a helper about twelve lines long that only two in-workspace crates need; lifting it into `lid-rs` is recorded as a candidate, not done. |

## Open Questions & Future Decisions

1. **Settled: this slice has no `level`, so nothing about the ramp blocks
   it.** The question asked what records the `warn` counts until `trace.md`
   exists, and offered a counts file, a committed `shape.json`, or an
   uncounted interval. All three assume this crate knows about levels. It
   does not: `check` answers `Finding`s, and `cargo lid-rs shape` — in
   `cargo-lid-rs`, which owns exit status and reads the metadata — decides
   what a finding costs. See the Decisions row.

   A previous draft of this row proposed instead that a zero-count rule land
   at `deny` and a nonzero one be "not registered yet". That was wrong twice
   and is withdrawn. README has two levels, `warn` and `deny`
   (`README.md:1204`), so "not registered yet" was invented vocabulary; and
   the proposal contradicted the Decisions row it did not edit, which is this
   repository's most-recorded defect and was its sixth instance.

   **Settled, and the 21→18 direction never materialised: the caller wrote
   its own document instead.** This paragraph originally predicted that
   slice 21's `trace.md` would gain a shape count section, since README once
   fixed `trace.md`'s content as one row per claim "plus the shape and
   conformance `warn` counts". That prediction was wrong: `cargo-lid-rs`
   0.3.26's `shape_report` slice (`bec5178`) writes each crate's counts to
   its own `docs/intent/shape.md`, a sibling of `trace.md`, not a section
   inside it — `lid-rs` cannot depend on `lid-rs-shape` (see the Decisions
   row above), so nothing in `lid-rs`'s own `trace`/`graph` modules could
   ever read this pass's counts to fold them in. The 21→18 edge — check 26
   needing the pass — is discharged by this slice's Phase 7 as originally
   said. The ramp's committed counts live in `cargo-lid-rs` and `shape.md`,
   which is neither this slice's nor slice 21's; both were right that it was
   not theirs, and wrong about where it would land. README §3.7 and §11.2
   carry the correction, in the documentation commit that follows `bec5178`.

2. **Settled: the slice is `lid-rs-shape`, on branch `lld/lid-rs-shape`.**
   Not a preference — the layout slice's rule determines it, and this
   document already stated the derivation while still filing it as open. A
   crate-root slice's name **is its package name**
   (`cargo-lid-rs/src/layout/lld.md:316-323`), which makes this slice
   `lid-rs-shape` on branch `lld/lid-rs-shape`. The catalog's
   `Unbuilt::Slice("slice 18")` is a message and unaffected; the pipeline's
   `shape` is the **command** name and also unaffected. Slice 23 took the
   same rule for `lid-rs-pipeline` and its phases ran on it, so this is
   applied precedent rather than a first reading. The phase agents must be
   invoked with this name; **Open Question 1 is the only one left blocking
   Phase 2.**

3. **Open: the join between the two answers is on file and function name,
   and the owner is the key it lacks.** `check` pairs a `Shape` with a
   `Signature` by the file and the function's name, so two functions of one
   name in one file — a trait's bodied `render` and `impl Render for
   Report`'s `render`, the pair the owner validation reads — are joined to
   whichever came first, and rule V reads one's tokens for the other's
   shape. `Signature` now carries the owner that tells them apart;
   `Shape` does not, and the join does not read it. Adding the owner to
   `Shape` and to the join is a change to the classification's answer and
   a Phase 8 of its own; nothing in this workspace declares such a pair
   outside that one test fixture, so it is recorded here rather than
   taken.

### Deferred

1. Changing `cognitive-complexity-threshold`, and
   `cargo-lid-rs/templates/clippy.toml` with it, on this slice's
   warnings-at-1 measurement.

   **Measured 2026-09-23**, burn-down step 3.3, with the real classifier
   (`lid_rs_shape::classify`) in hand rather than the throwaway pass above.
   The threshold today is 4 (root `clippy.toml` and
   `cargo-lid-rs/templates/clippy.toml`); at 4, zero functions fire.
   Unique functions firing `clippy::cognitive_complexity`
   (`cargo clippy --all-targets -- -W clippy::cognitive_complexity`):

   | threshold | total | by crate |
   |---|---|---|
   | 3 | 9 | lid-rs-macros 5, lid-rs-shape 1, cargo-lid-rs 3 |
   | 2 | 49 | lid-rs 4, lid-rs-macros 13, lid-rs-shape 4, cargo-lid-rs 28 |
   | 1 | 240 | lid-rs 24, lid-rs-macros 53, lid-rs-shape 20, cargo-lid-rs 137, lid-rs-pipeline 2, xtask 4 |

   Joined with `lid_rs_shape::classify` for the three core crates
   (`lid-rs`, `lid-rs-macros`, `lid-rs-shape`): at 1, 97 fire, 5 flow and 92
   leaf. At 2, 21 fire, 0 flow.

   **The deciding example.** A flow function (F1–F6 satisfied) with a
   two-arm `match` of single-call arms scores 2 under clippy's metric —
   `name_guard`, `lid-rs-macros/src/expand.rs:231`, "cognitive complexity of
   (2/1)". A threshold of 1 would therefore reject flow nodes themselves,
   contradicting rule C's premise that flow has exactly one decision
   structure by F2. Under clippy's scoring, the threshold the design implies
   is **2**, not 1.

   **PO ruling:** the target is 2, not 1. The threshold stays at 4 for now.
   Lowering it (4 → 3 → 2) is a ramp: each firing function must be
   restructured under the dispatch/work rule at that rung before the
   threshold moves past it — never done by suppressing the lint, and never
   by raising a threshold. Still deferred: the ramp's actual descent.
2. **Closed.** Nothing about `[workspace.metadata.lid_rs.shape]` was ever
   deferred by this slice: all four keys are injected by the caller, and
   reading them was always `cargo-lid-rs`'s work under "What lands by hand".
   What remained deferred — adding the table to this workspace's own root
   `Cargo.toml` — is done: the table now sits beside `mutation_scope` and
   `gate_extra`, added in the same documentation pass as `shape.md` and the
   README correction (following `bec5178`).
3. **Closed.** This item asked after `docs/intent/trace.md`, which README §3.7
   once said carried the `warn` counts, and which did not exist anywhere in
   the tree at the time. `trace.md` has since landed (slice 21, `432acb4`)
   and check 26 gates it, but it carries no shape counts: those are
   `cargo-lid-rs`'s `docs/intent/shape.md`, a sibling document, written by
   the `shape_report` slice (`bec5178`) — see "Settled: the gap is closed,
   from the other side," above, and Open Question 1. `shape.md` itself is
   not yet freshness-gated; that remains open, at burn-down step 3.3d.
4. Classifying test bodies. The pipeline's `shape-classify.json` says "every fn
   → flow/leaf" and §4.6 exempts nothing, but a large share of this
   workspace's functions are in `#[cfg(test)]` modules and no rule of §3.7 was
   written with a test body in mind. The exact share is part of the
   re-measurement, and is deliberately not quoted here until it is re-taken.
5. `cargo-lid-rs/templates/AGENTS.md:63` states constraint 2's prohibition
   without its carve-out, and `cargo lid-rs init` writes that file into every
   scaffolded downstream project. A documentation commit after Phase 7.
   (`CLAUDE.md:93-98` already carries the carve-out and names this slice.)
6. README §3.6 owes either an amendment or a note that the deny clause is rule
   V's ramp, once something enumerates the vocabulary names.
7. **Closed.** README §3.7 said the pass also runs as a test emitted by
   `intent_graph!()`; this slice built only `cargo lid-rs shape`, for the
   cycle reason above. README now carries the note this item asked for —
   "`intent_graph!()` still emits no shape test — that form waits on the
   same dev-dependency decision" — added in the documentation pass following
   `bec5178`.

### To measure at Phase 7, with the pass this slice builds

The classification over this workspace, and the count of violations per rule.
It decides the **caller's** default `shape.level` — a value in
`[workspace.metadata.lid_rs.shape]`, not a claim — so it does not gate Phase
2, and it is taken with the pass rather than guessed ahead of it. Draft 1's
figure was withdrawn because its population could not be reconstructed, and a
grep cannot replace a `syn` pass: that is what produced a number wrong by
about twice.

**State the population as a command, not as a count.** The replacement figure
in this document says "the five members' `src/`"; globbing `*/src/**/*.rs`
today gives 52 files, not the 51 stated, because this slice's own crate now
has one. A bare number is what made the first measurement unreconstructable,
so Phase 7 records the command it ran beside the result.

Nothing else in this document depends on a fact not already established here
or verified against the source.

## Shape

| Item | Role |
|---|---|
| `lid_rs_shape` | The crate: a `syn` pass over one crate's source (the module tree rustc compiles for it, not its directory), resolving nothing, reading no workspace metadata. |
| `lid_rs_shape::classify` | Every function of a crate to flow or leaf, with the F-number a leaf failed first, and the arm count and kind that rule A reads. |
| `lid_rs_shape::Shape` | One function's verdict: its name, whether it is flow, why not, and its dispatch arity. |
| `lid_rs_shape::check` | Rules A, B, P and V over a classification, with the knobs and the slice `mod.rs` set as arguments, answering every violation as a `Finding`. **No `level`:** whether a finding is fatal is the caller's, and this crate returns data. Rule P needs no knob of its own — its predicate reads only the `Shape` it is given (see "Rule P, mechanically", above). |
| `lid_rs_shape::Finding` | One rule violation: the rule, the function, and what it saw. |
| `lid_rs_shape::signatures` | **Every** function's parameter and **return** type tokens — not only flow nodes and not only the `Ok` type — and the owner of each. Rule V reads the type tokens and slice 19 consumes them; the owner is what lets a consumer read a written `Self`. |
| `lid_rs_shape::Signature` | One function's written signature: the `file` and `function` the two answers join on, `parameters` in declaration order, `returns` whole, and `owner` — the `impl` block's self type as written, the `trait`'s name, or none for a free function. Every field is tokens the source wrote, so a `Self` in either type position stays `Self` and the owner is what explains it. |
| `lid_rs_shape::function::functions_of` | The reading's one dispatch over item kinds — a free function, the methods of an `impl` block, the bodied methods of a `trait`, the functions of an inline module — and so the one body that decides a function's owner, because it is the only place that knows which kind the tokens came from. Three kinds are one decision and it is made here, once. |
| `lid_rs_shape::Classification` | The serialisable whole: every `Shape`, which `cargo-lid-rs` writes as `shape-classify.json`. |
| `lid_rs_shape::Foreign` | A crate-private, `Copy` borrowed view of a type this crate does not own, so that a cited fn's parameter can meet the `Traceable` bound `syn`'s own types cannot carry. Records under the fixed name `"Foreign"` regardless of what it wraps; the twenty-five parameters it wraps across `function.rs`, `rule.rs`, `signature.rs`, `source.rs` and `verdict.rs` are `&syn::Block`, `&syn::Stmt`, `&syn::File`, `&syn::Signature`, `&syn::Item`, `&syn::Type`, `&syn::Ident`, `&syn::ExprIf`, `&syn::ItemMod`, `&syn::Visibility` and `&[syn::Attribute]`. |

`signatures`' breadth is README's, not a choice: §4.7 says it "returns **each
function's** parameter and **return** type tokens" (README.md:870-872), and
"**Every implementer** of a claim is checked, not just the entry point"
(README.md:846-852). Narrowing it to flow nodes and `Ok` types would break
slice 19, its only named consumer (`hld.md:214`).

### The two artifacts, and who writes them

Pipeline §5.1 (`pipeline.md:220`) has the `shape` command writing `shape.json`
and `shape-classify.json`, the latter consumed by `mutants` (`:225`), `regen`
(`:226`) and the site. **`lid-rs-shape` returns the data and writes no files**
— it knows no workspace paths. `cargo-lid-rs` serialises them, as it already
does for every other command's report:

- **`shape-classify.json`** — `Classification`: every function to flow/leaf
  with its first failed F-rule and its dispatch arity.
- **`shape.json`** — the catalog's ordinary findings report over `Finding`,
  plus the per-rule `warn` counts Open Question 1 is about.

### The cascade a field added to `Signature` makes

`Signature` has public fields and is not `#[non_exhaustive]`, so a field added
to it breaks every struct literal that constructs one. Inside this crate that
is two — `signature_of`, which is the item that fills the field, and the
fixture helper that spells a signature for a test.

**Outside it there is now one, and the earlier count is withdrawn.** As of
`1f7d71e` (the `lld_review` slice), `cargo-lid-rs` names `lid-rs-shape` as a
dependency (`cargo-lid-rs/Cargo.toml:17`), and its own test fixture builds a
`Signature` by struct literal with no `..` spread —
`cargo-lid-rs/src/lld_review/mod.rs:2264`, feeding `declared_from` a value to
convert. The root manifest's `[workspace.dependencies]` entry no longer stands
ahead of the first consumer; it has one.

So the earlier claim — that nothing in this workspace fails on the addition —
does not hold: a field added to `Signature` now also breaks
`cargo-lid-rs`'s fixture, and `cargo check --all-targets` would catch it
there, not only inside this crate. What still holds is the reason to record
the cascade rather than not: `lid-rs-shape` is a published crate, and a
consumer outside this repository that built a `Signature` by struct literal is
broken by the new field without any gate step here being able to see it. The
version the Phase 7 gate writes is one patch level above the workspace
version, for this change as for every other: this workspace has a single
consumer of its own crates, and takes a breaking change at a patch bump rather
than holding it back for a release that would serve nobody.

## The pins are a slice of another crate

`#[flow]` and `#[leaf]` are **defined** in `lid-rs-macros`. They are **not**
items of this slice and carry no row in the Shape table above, because no
phase of this slice can write them: `seat_of` refuses every path under
`lid-rs-macros` before any table is consulted, a companion existing only when
the own crate is a proc-macro crate (`cargo-lid-rs/src/phase/policy.rs:60-73`),
and `lid-rs-shape` is a plain lib.

They are therefore a slice of `lid-rs-macros` with `lid-rs` as companion,
exactly as `claim` is — with its own `lld.md` at
`lid-rs-macros/src/<slice>/lld.md`, its own Phase 1, its own claims, and its
own human-committed `compile-time-accepted`. That slice answers three
questions this one does not, and — unlike rule P — all three have already
landed, "established by spike" (`lid-rs-macros/src/lld.md`, "The shape
pins"): the pins are re-exported from `lid-rs`'s crate root, so consumer code
writes `use lid_rs::{flow, leaf};` and never names `lid-rs-macros`; they are
accepted on free functions, inherent methods, trait method declarations and
trait-impl methods (`lid-rs-macros/src/lib.rs:64-81`); and they expand to
their input unchanged (`passthrough_pin`, `lid-rs-macros/src/expand.rs:395`).

**Reading the mark is a different question from defining it, and check 17
does not land with the pins.** `marked_flow` reads `#[flow]` off already-parsed
tokens exactly as `marked_leaf` reads `#[leaf]`, so rule P needed nothing from
the defining crate — only *writing* `#[flow]`/`#[leaf]` themselves ever did,
and this slice writes neither (Decisions, "Check 17 (rule P)...", above).

## What lands by hand

Nine things no phase of this slice may write, stated as a plan:

1. **The crate's membership.** `lid-rs-shape` added to the root `Cargo.toml`'s
   `members`, and to `[workspace.dependencies]`; plus
   `lid-rs-shape/Cargo.toml` itself. `policy::allowed_paths` admits no
   `Cargo.toml` in any phase. A hand commit before Phase 3.
2. **The metadata table, in two parts, at two moments.**
   `[workspace.metadata.lid_rs.shape]` in the root `Cargo.toml`, which holds
   only `mutation_scope` today. Its keys do not all land together, and an
   earlier draft asked for them in item 1's commit while Deferred 2 called the
   whole table deferred — they now agree here. `allow_macros`,
   `dispatch_arms` and `wrappers` are the knobs `check` is handed and must
   exist **before Phase 6** can run the command against this workspace.
   `level` is the caller's and is written **after Phase 7**, from the
   measurement, because it is the one key this slice's own pass supplies the
   evidence for.

2b. **`pub mod spec;` in `lid-rs-shape/src/lib.rs`, immediately after Phase
   2 commits and before Phase 3 starts.** Not cosmetic: a claims file that no
   module declares is compiled by nothing, so **check 13 does not run on
   Phase 2's claims at all** and its gate passes over them vacuously. Slice 23
   paid this — Phase 3's declaration rejected six of seventeen claims at once,
   four for an undefined verb and five for triggers naming no Rust item — and
   recovering cost a re-run of Phase 2 with Phase 3's skeleton stashed around
   it, because Phase 2 may not touch `lib.rs` and its hook refuses to commit
   while a file outside its paths is dirty. Landing the one line by hand
   between the two phases makes the rejections surface while Phase 2 can still
   be re-run cleanly. It cannot land earlier: `pub mod spec;` before
   `spec.rs` exists fails `cargo check`.
3. **Discharged — the crate-root write policy is fixed.** An earlier draft
   asked for a change branch `lld/phase--crate-root-directory` because
   `policy::module_dir` hard-coded `src/<slice_snake>` and would forbid this
   slice's Phases 5 and 7. That defect was fixed at `cd76407` and the
   installed binary carries it: `SliceCode::of_own_crate` routes through
   `layout::slice_dir` (`cargo-lid-rs/src/phase/policy.rs:265`), `module_file`
   answers `None` when the directory is the crate's `src` (`:312-314`), and
   `module_dir` — now at `:497-499` — is the companion seat only, its own doc
   saying it is "the only place the policy still spells one from the slice's
   name, because a companion's is a module's". Crate-root coverage for Phases
   5 and 7 exists at `:1134-1156`. Kept as a numbered item rather than
   deleted, so that the branch it asks for is not opened by someone reading an
   older copy.

4. **The `shape` command.** Not "one arm of `cargo-lid-rs`'s dispatch":
   commands live in the **catalog** slice's table
   (`cargo-lid-rs/src/catalog/mod.rs:213` holds
   `("shape", Unbuilt::Slice("slice 18"))`). A change branch on that slice,
   `lld/catalog--shape`, owing: a **new `Invocation` variant** for an
   in-process pass that spawns nothing — the enum has `JsonDiagnostics`,
   `StderrDiagnostics`, `SyncComparison` and `Unbuilt`
   (`catalog/mod.rs:100-124`) — removal of the `UNBUILT` row and the test
   asserting it (`catalog/mod.rs:985`), a mapping from `lid_rs_shape::Finding`
   to the catalog's `Finding` schema, the two artifact writes above, and the
   reading of `[workspace.metadata.lid_rs.shape]` this slice's crate cannot do.
5. **Rows for checks 15–18 in `lid-rs/skill/references/gates.md`**, which stops
   at check 12. The catalog reads that table for every finding's `fix`, and the
   catalog slice already recorded what a missing row costs: "every finding's
   `fix` would have been empty, and a validation asserting that emptiness would
   have been green over nothing" (`catalog/lld.md:179-186`). It is the `skill`
   slice's file, so a change branch there, before the command lands.

Publication is not a hand commit but is an obligation of the same set:
`lid-rs-shape` is a new publishable member and joins both the gate's single
`cargo package` invocation and the publish slice's crate set.


6. **The three places `shape` must be named as a gate step, and the two that
   already name the package.** README §4.5's check list and `CLAUDE.md`'s gate
   block must gain `cargo lid-rs shape`, since the dropped `intent_graph!()`
   entry point means nothing else runs it at gate phase 7. The packaging half
   is already done — `CLAUDE.md`'s and `.github/workflows/gate.yml`'s
   `cargo package` lines both name `-p lid-rs-shape` as of the membership
   commit — and is recorded here because CI and the local gate silently
   disagreed for the length of one commit, which is the drift this item
   exists to prevent.

7. **Moot.** `pipeline.md:220` already gives the `shape` command checks **15,
   16, 17 and 18** — the row was written for the corrected reality before this
   document caught up to it. This item once asked for that document to be
   amended to *add* 17; there is nothing left to add, and no Deferred entry
   ever carried it.

8. **The `cargo-lid-rs::shape_report` cascade — a hand commit for the type,
   a stacked branch for the rule.** `Finding::RuleP` is a new,
   non-`#[non_exhaustive]` enum variant, and `cargo-lid-rs/src/shape_report/
   mod.rs` matches `lid_rs_shape::Finding` exhaustively in three production
   functions (`relative_to`, `counted`, `parts_of`) and one test helper
   (`named`), none carrying a wildcard arm — `cargo check --all-targets`
   builds the whole workspace, so the moment `Finding::RuleP` exists,
   `cargo-lid-rs` fails to compile until each of the four is touched. The same
   file's test fixture `pinnable` (`shape_report/mod.rs:969-970`) builds a
   `Shape` by struct literal with no `..` spread, so `Shape::marked_flow`
   breaks it the same way. **This slice's own two fixtures break identically**
   and are not exempt for being this slice's own: `lib.rs:384-394`'s `leaf`
   and `violations.rs:215-225`'s `leaf` are both bare `Shape { .. }` literals
   with no `..` spread. Neither `shape_report`'s files are this slice's to
   edit outright: `shape_report` is `cargo-lid-rs`'s own module, a different
   crate and a different slice, and `policy::allowed_paths` scopes a phase to
   its own slice. **No ordering of one change branch satisfies both
   constraints at once** — `shape_report` cannot gain a `Finding::RuleP` arm
   before the variant exists, and this slice's own Phase 3 seat may not edit
   `shape_report` — so the cascade splits into two landings:

   - **A hand `cascade:` commit, on this branch, after Phase 2 and immediately
     before Phase 3.** It adds the shared type-level interface —
     `Finding::RuleP { file, function, saw }` and `Shape::marked_flow: bool`
     (initialized `false` in `verdict.rs`'s `shape_of` until Phase 3 writes the
     real `marked_flow` fn that reads the attribute) — and everything that
     type addition forces to keep the whole workspace compiling, in three
     groups: (a) this crate's own two `leaf` fixtures (`lib.rs:384-394`,
     `violations.rs:215-225`) each gain `marked_flow: false`; (b) this crate's
     own `under` (`lib.rs:420-428`), an exhaustive `Finding` match used by
     `reported()` throughout this crate's own tests, gains a **real** arm,
     `Finding::RuleP { function, .. } => ("P", function.clone())` — not
     `todo!()`, because Phase 5's own validators for `rule_p` construct
     `Finding::RuleP` values and read them back through `reported()`, and a
     `todo!()` there would panic every one of them instead of letting them
     fail normally, which is what "confirm red against `todo!()`" requires;
     (c) in `cargo-lid-rs/src/shape_report/mod.rs` only, exactly the compile
     fixes nothing in *this* slice's own test suite ever reaches: a
     `Finding::RuleP { .. } => todo!()` arm in `relative_to`, `counted`,
     `parts_of` and the test helper `named`, and `marked_flow: false` in the
     `pinnable` fixture — `todo!()` is safe here specifically because no test
     in `lid-rs-shape` calls a `cargo-lid-rs` function, cross-crate, at all.
     Nothing else in `shape_report` moves — no `Counts.p` field, no
     `"| P | {} |"` table row, no reworded claim. This slice's own Phase 3
     then skeletons signatures for `marked_flow` and `rule_p` with `todo!()`
     bodies over the types the cascade already declared, exactly as every
     other Phase 3 skeletons over an existing type; Phase 7 is what writes
     their real bodies, matching the Phases paragraph below — Phase 3 does
     not write real logic for these any more than for any other leaf. The
     Shape table's own rows for `marked_flow`/`rule_p`, and for
     `Finding::RuleP`, are a **hand edit** to this document, not a phase's:
     `policy::allowed_paths` gives no phase this file to write, so a row
     reflecting what Phase 3 skeletoned is landed by hand once Phase 3 exits,
     the same way item 2b's `pub mod spec;` line is.
   - **`lld/shape_report--rule-p`, a second slice's change branch, stacked on
     top of this one.** It runs its own Phases 1–8, replacing the three
     `todo!()` production arms (`relative_to`, `counted`, `parts_of`) with
     real bodies, adding a `p: usize` field to `Counts`, a `"| P | {} |"` row
     in `document_for`'s table ordered between B and V per check numbering
     (which also shifts `parts_of`'s rank for V, `unparsable` and
     `unreachable` up by one), and — at its own Phase 8, with
     `#[deprecated]` aliases — a rename of the two claims whose doc text names
     the fixed order by letter, `FindingsSortFirstByRule`
     (`shape_report/spec.rs:295-299`) and
     `TheCountTableHasOneRowPerRuleInAFixedOrder` (`shape_report/spec.rs:
     363-369`), from "A, B, V, unparsable, unreachable" to "A, B, P, V,
     unparsable, unreachable". At least ten of that file's own tests assert
     either the table's literal text or a bare `Counts` struct literal and
     need the same insertion.

   **The cascade's arms grow existing rule-A findings, they do not create new
   ones.** `relative_to`, `counted`, `parts_of` (in `shape_report`) and
   `under` (in this crate) are each already leaves — every arm is a struct or
   tuple literal, not "a single call," so F2 already fails them — routing
   among 5 kinds, which is already `>= dispatch_arms` (3), so each is already
   a rule-A finding today. The cascade's sixth arm makes each function route
   among 6 kinds instead of 5: `ShapeCounts` does not rise, because the
   finding already existed, but the finding's own `saw` text embeds the arm
   count, so both `lid-rs-shape/docs/intent/shape.md` and
   `cargo-lid-rs/docs/intent/shape.md` go stale the moment the cascade lands
   and must be regenerated (`cargo lid-rs shape`) against the branch build —
   the same caution the `classify`/`#[leaf]` burn-down (above) already gives
   for a line-shifting edit, generalised to an arm-count-shifting one.

   **Landing.** The two branches squash into **one** commit on `main`, after
   `lld/shape_report--rule-p`'s own Phase 7 gate passes — Decisions, "How the
   shape_report cascade lands," below. Not optional either way: without the
   hand commit, this slice's own Phase 3 exit check (`cargo check
   --all-targets`) is unsatisfiable, the same coupling the pins themselves
   already forced onto this list; without the stacked branch landing before
   `main`, `main` would carry `todo!()` arms a consumer's own `#[flow]` pin
   could reach.

9. **A landing-time documentation commit, correcting text this amendment makes
   stale outside this slice.** None of the following is this slice's to edit
   directly — three are `lid-rs-macros`'s and one is the HLD's/README's own —
   so each is recorded here as an obligation timed to the squash landing
   above, the same way item 7 above once recorded a pipeline amendment that
   turned out already done:
   - `lid-rs-macros/src/lld.md:201-203` — "the check that fails when it
     acquires work, rule P, is a later change (Deferred 2), so today the mark
     is a declaration nothing compares" is false the moment this slice's
     Phase 7 lands; and its own Deferred 2 (`:585-597`), "Rule P (check 17),
     the pin read against the classification," is closed by this amendment
     rather than by the two-slice sequence it predicted (a `lid-rs-shape`
     Phase 8 for `flow`, then a `lid-rs-macros` claim) — this slice added
     `marked_flow` directly instead, without a Phase 8 of its own.
   - `lid-rs-macros/src/lib.rs:65-69` — the `flow` proc-macro's own doc
     comment, "no check reads `flow` yet; `lid-rs-shape` reads only `leaf`,"
     is the same staleness in the macro's own rustdoc.
   - `lid-rs/docs/intent/hld.md:198` — slice 18's row lists "rule P and the
     `#[flow]`/`#[leaf]` pins (a `lid-rs-macros` slice)" under "Not
     delivered"; only the pins themselves belong there once this lands, not
     rule P.
   - `README.md:2006` — "Not built: rule P (17) — `#[flow]`/`#[leaf]` exist but
     only `#[leaf]` gates rule B" needs the same correction, line-neutral per
     hunk so the surrounding limits list does not reflow.

## Burn-down: the shape ramp's one rule-B finding is pinned

**Amendment 2026-09-23, shape ramp burn-down.** `cargo run -p cargo-lid-rs --
shape 2>&1 | grep 'lid-rs-shape/src/'` reported seven findings for this crate:
two rule A and four rule V, both **out of scope** (A needs restructuring; V
needs Stage 4's noun types), and one rule B (check 16), "Opaque public
surface": `lid_rs_shape::classify` (`lid-rs-shape/src/lib.rs:235`), "a leaf
under F1".

**PO ruling: pin `classify` with `#[leaf]`.** It is this crate's entry point,
called cross-crate at `cargo-lid-rs/src/shape_report/mod.rs:296`
(`lid_rs_shape::classify(&member.root, &config.allow_macros)`), and it is
doc-linked from a claim in this slice's own `lid-rs-shape/src/spec.rs` at
thirteen sites, including `:40, 144, 157, 164, 171, 177, 183, 190, 196, 224,
268, 289, 295, 302, 308`. A `grep -rn 'lid_rs_shape::classify\|classify('`
over the whole workspace turned up no other caller and no other doc link — the
`cargo-lid-rs` call and the `spec.rs` links are the only uses. `classify`
stays `pub` and gets a bare `#[leaf]`: the doc link already forces `pub`
regardless of the cross-crate call, so nothing clears by narrowing visibility.

**The pin is honest.** `classify`'s own finding reads "a leaf under F1" —
the shape pass's own classification of its own entry point, unchanged by the
mark. `#[leaf]` states what the pass found; it does not contest it or hide
it, exactly as the trace burn-down's marks do not.

**Rejected: making it private.** Not available: `classify` is the crate's
public API, called from `cargo-lid-rs` across the crate boundary, and a
private item behind the `spec.rs` doc link would fail `lid-rs-shape`'s own
`#![deny(rustdoc::private_intra_doc_links)]` (`lib.rs:3`).

**Rejected: a rule-B carve-out for a cited item.** Rule B's own document
states the rule with no such carve-out, and the mark this fix needs already
exists (`pub use ::lid_rs_macros::{flow, leaf};`, `lid-rs/src/lib.rs:57`), so
there is nothing left to build to avoid it — the same rejection the graph,
vocab and trace burn-downs already recorded.

**Caution checked: this crate is the shape pass on itself.** `marked_leaf`
(`lid-rs-shape/src/verdict.rs:69-70`) reads `attribute.path().is_ident("leaf")`
off the parsed tokens generically, with no name-based special case, and rule
B (`lid-rs-shape/src/violations.rs:62`) reads that field the same way for
every function including this crate's own. No fixture in `verdict.rs` or
`violations.rs` names `classify`, so marking the real function changes no
test's verdict; the two files' own fixtures use synthetic function names
(`"allowed"`, `"counted"`, `"elsewhere"`) and are unaffected.

**The Shape table above states no attribute list, so no row breaks.** Its
`classify` row describes what the function does, not its marks — no visibility
or attribute field appears in either column — so this amendment changes no
row.

**Verified before writing this document.** `use lid_rs::{implements, leaf};`
replaced the existing import at `lid-rs-shape/src/lib.rs:14`, and `#[leaf]`
was added directly below `classify`'s `#[implements(...)]` attribute and
directly above `pub fn`. `cargo check -q --all-targets` exited 0; `cargo
clippy -q --all-targets -- -D warnings` exited 0; `RUSTDOCFLAGS="-D
rustdoc::broken_intra_doc_links" cargo doc -q --no-deps --document-private-items
-p lid-rs-shape` exited 0 with empty stderr — no `private_intra_doc_links`
warning, confirming `classify` needed to stay `pub`. `cargo test -q -p
lid-rs-shape --lib` reported 30 passed, 1 failed: `intent_graph::
trace_document_is_fresh`, because inserting the `#[leaf]` line shifts
`classify`'s line number and stales the committed `docs/intent/trace.md`
citation — expected of any line-shifting edit and repaired at Phase 7 by
`cargo test --lib -- --ignored regen`, not a defect of the pin. `cargo run -q
-p cargo-lid-rs -- shape` exited 0 and rewrote `lid-rs-shape/docs/intent/
shape.md` to read `| lid-rs-shape | warn | 6 |` (was `| lid-rs-shape | warn |
7 |`) with `| lid-rs-shape | 1 |` in the Pinned table — the rule-B finding for
`classify` gone, the two rule-A and four rule-V findings untouched. Both files
were then restored with `git checkout --`.

**No claim changes, no behaviour change.** `classify`'s signature, body and
citations are unchanged; the mark changes no verdict
(`lid-rs-shape/src/violations.rs:62`).

**Phases.** 1 (this amendment) → 7 (add the `#[leaf]` mark and merge the
import, regen `docs/intent/trace.md`, run the gate, commit; no Phase 2 claim
edits, no Phase 3 skeleton, no Phase 5 red set).

**This slice cannot flip to `deny` while it does.** Its two rule-A and four
rule-V findings survive this amendment untouched — A needs restructuring and V
needs Stage 4's noun types, both later work. `lid-rs-shape` stays under `warn`
in `[workspace.metadata.lid_rs.shape.slices]` until those amendments land.

## Amendment: rule P (check 17, "Broken pin") moves into this slice

**Amendment 2026-09-23.** This document previously excluded check 17 on the
argument that `#[flow]` "lives in `lid-rs-macros`, and... the phase policy
will not let this slice's phases write \[it\]" (the retired text of Behaviour's
"P (check 17) is not in this slice" and Decisions' "Check 17 (rule P) is not
in this slice" rows, both corrected above). That argument is true of
*defining* the pin and false of *reading* it: the leaf-pins change (`12ec913`)
already reads `#[leaf]` syntactically inside this crate, from tokens `syn`
parsed, with no dependency on `lid-rs-macros` at all. `#[flow]` is read the
same way. Reversed: check 17 lands here, in this slice, alongside A, B and V.

**What changes, mechanically** (full detail in Behaviour's "Rule P,
mechanically" and "The ratchet", above):

- `Shape` gains `marked_flow: bool`, populated by a new private `marked_flow`
  fn in `verdict.rs`, `attribute_named(attrs, "flow")`.
- `verdict.rs` gains a new private, shared
  `attribute_named(attrs: Foreign<'_, [syn::Attribute]>, name: &str) -> bool`,
  recognising a bare mark (`path.is_ident(name)`) or the qualified form
  `lid_rs::<name>`; `marked_leaf`
  is rewritten onto it too, `attribute_named(attrs, "leaf")` — "Two spellings,
  one reader," above.
- `violations.rs` gains a new private `rule_p(shape: &Shape) -> Option<Finding>`,
  mirroring `rule_a`'s shape: `(shape.marked_flow && !shape.flow).then(|| ...)`,
  with `saw` naming the first failed F-rule as rule B's `saw` already does.
  It takes no workspace knob.
- `Finding` gains a `RuleP { file, function, saw }` variant, the same three
  fields `RuleA` and `RuleB` carry.
- `findings_for` chains `rule_p` between `rule_b` and `rule_v`, so a function
  violating more than one rule reports in check-number order (15, 16, 17, 18).
- Rule P applies to every function regardless of visibility or location —
  README's check 17 says "a `#[flow]` function", with none of rule B's
  `slice_mods`/`public` restriction.
- This crate's own `under` test helper (`lib.rs:420-428`) gains a real
  `Finding::RuleP` arm in the hand cascade, not at Phase 3 — item 8, "What
  lands by hand," above.

**Ten new claims, proposed for Phase 2** (agent proposes, human approves;
nothing here binds Phase 2's wording), each independently falsifiable — this
document's own convention for splitting a rule's requirements (Decisions,
"F1–F6 are six claims, not one"; rule B's own three):

1. `ABareFlowMarkReadsAsMarkedFlow` — `#[flow]` on a declaration is read as
   `Shape::marked_flow`.
2. `AQualifiedLidRsFlowMarkReadsAsMarkedFlow` — `#[lid_rs::flow]` is read the
   same way; the two are one claim each because "Two spellings, one reader,"
   above, is itself two independently falsifiable readings of one attribute,
   the same split F1–F6 already uses.
3. `AFlowMarkedFunctionThatIsALeafIsAFindingUnderRuleP` — the positive case:
   `marked_flow && !flow` is a finding.
4. `AFlowMarkedFunctionThatStaysFlowIsNoFindingUnderRuleP` — the first
   boundary: `marked_flow && flow` gives none — the fixture
   `lid-rs-macros/src/lld.md:595-597` asked for, "a pinned flow body that
   \[the check\] must not \[report\]."
5. `AnUnmarkedLeafIsNoFindingUnderRuleP` — the second boundary: `!marked_flow
   && !flow` gives none, so "not every leaf is a broken pin" is asserted, not
   assumed.
6. `RulePAppliesToAPrivateFunctionRegardlessOfVisibility` — a private
   `#[flow]`-marked leaf is a finding exactly as a public one is; the fixture
   is rule B's own `an_unmarked_public_leaf...` test's shape with `public:
   false`.
7. `TheRulePFindingNamesTheLowestFailedFRule` — `saw` is
   `format!("a leaf under F{}", first_failed...)`, not a constant string;
   falsified by two fixtures differing only in `first_failed`.
8. `RulePFindingsFollowRuleBByCheckNumber` — a shape triggering A, B and P at
   once (public, in a slice `mod.rs`, unmarked `#[leaf]`, marked `#[flow]`,
   routing among `dispatch_arms` or more kinds as a leaf) reports `[A, B, P]`,
   not `[P, A, B]` or any other order — observable directly against `rule_a`'s
   and `rule_b`'s own existing fixtures. **Narrowed**: the claim states P
   follows A and B, not P before V. P needs a leaf and V needs flow
   (`violations.rs:76-78`), and `check` puts every shape through
   `findings_for` one shape at a time, so no function's findings ever hold
   both a rule P and a rule V entry for an ordering between them to be
   observed.
9. `AQualifiedLidRsLeafMarkReadsAsMarkedLeaf` — beside, not replacing,
   `TheShapeOfAMarkedFunctionCarriesTheMarkSoItIsCounted`: `#[lid_rs::leaf]` is
   read as `Shape::marked_leaf` too. This is `marked_leaf`'s own half of "Two
   spellings, one reader," and gets one claim rather than two the way flow's
   does, because the bare-spelling half is already the existing claim's
   assertion — unchanged meaning, no rename, no `#[deprecated]` alias, the
   same as any other addition to an established behaviour. Checked: the gated
   claim's own validator (`verdict.rs:149-158`,
   `the_shape_of_a_marked_function_carries_the_mark_so_it_is_counted`) writes
   only the bare `#[leaf]` spelling in its fixtures, never `#[lid_rs::leaf]` —
   which is exactly why the qualified spelling needed a claim of its own, and
   the gated claim's own assertion stands unchanged.
10. `AFlowMarkIsAPinNotAClassification` — when `classify` reads a function
    marked `#[flow]` (either spelling) whose body fails one of F1–F6, the
    `Shape` it answers with shall be a leaf and shall still carry the mark:
    the pin does not force `flow: true`. Guards rule P's reachability — a
    `classify` that let the mark override the verdict would satisfy the other
    nine claims while making rule P's own positive case (claim 3) unreachable,
    against "pins, not classifications" (Behaviour, "The classification, and
    what the pins are for," above). Stated of `classify`, to be validated
    through `shape_of` (`verdict.rs:14-26`), the one function that sets `flow`
    from `first_failed` and `marked_flow` from the attribute in the same
    struct literal. Checked first, per the PO ruling: no existing claim states
    the `#[leaf]` counterpart — that a `#[leaf]`-marked function whose body
    satisfies F1–F6 is still classified flow — so this claim has no sibling to
    keep parallel; it stands for the flow mark alone.

**Existing gated claims: none of this slice's change meaning.** Claim 9 adds
to what `TheShapeOfAMarkedFunctionCarriesTheMarkSoItIsCounted` covers without
changing what it already asserts, so it is new, not a rename. Claim 10 is new
for the same reason: nothing in this slice bounded `classify`'s own verdict
for a `#[flow]`-marked function before this amendment. Nothing else in
`lid-rs-shape` cited rule P before this amendment, so claims 1–8 are additions
too. Two claims of a *different* slice do change meaning, and neither is this
slice's to correct (item 8, "What lands by hand", above):
`cargo-lid-rs::shape_report`'s `FindingsSortFirstByRule` and
`TheCountTableHasOneRowPerRuleInAFixedOrder` each state the fixed order as
"A, B, V, unparsable, unreachable" and become false the moment a P row is
expected between B and V. That slice's own Phase 8 reword, on its own change
branch, is what corrects them.

**The ratchet.** Verified by grep (Behaviour, "The ratchet: rule P adds zero
findings today", above): no function in any workspace member's `src/` carries
either spelling of `#[flow]` today, so rule P adds zero findings on landing
and this slice's own `ShapeCounts` row is unaffected.

**Rejected.** A separate `lid-rs-macros` change branch to hold rule P — see
the Decisions row this amendment rewrites, above, for the full argument: the
check needs only the mark on parsed tokens, which this crate already reads for
`#[leaf]`, so nothing about rule P was ever blocked by the pins living
elsewhere.

**Mutation scope while the cascade's `todo!()` arms are unreplaced.**
`mutation_scope = "diff"` (root `Cargo.toml:43`), so `cargo lid-rs mutants`
scopes to `git diff main` (`write_diff_file`, `cargo-lid-rs/src/mutants.rs`,
`args(["diff", base])`) — a **two-dot** diff, the plain difference between
this branch's tip and whatever `main` currently is, not the three-dot,
merge-base form. If `main` moves after this branch is cut, that two-dot diff
takes in everything `main` changed too, over-scoping the run; the standing
practice this document assumes, unstated until now, is that the branch is
rebased onto `main` immediately before Phase 7, so the diff `cargo lid-rs
mutants` reads is this branch's own. The hand cascade's edits to
`cargo-lid-rs/src/shape_report/mod.rs` are part of that diff, and this
slice's own Phase 7 runs before `lld/shape_report--rule-p` exists to replace
their `todo!()` arms. They are unreachable in practice — no crate source
carries either spelling of the mark (the ratchet, above) — but "unreachable in
practice" is not the same question as "does check 12 see this," so it is
measured rather than assumed, and no `--file` narrowing is available as a
fallback if it does: `cargo lid-rs mutants` parses only `--full` and
`--diff-base <ref>` (`apply_flag`, `cargo-lid-rs/src/mutants.rs:93-103`) — no
third flag exists to exclude a path — and narrowing scope to avoid a finding
would loosen the check to fit the content anyway, which this document does not
do.

**What actually happens to a mutant on an already-`todo!()` arm.** A whole-
function mutant is not skipped for having a `todo!()` arm somewhere inside it;
cargo-mutants still generates the candidate — replace the function's return
value — and *runs* it. `relative_to` returns `Finding` and `parts_of` returns
`Parts<'_>`; neither implements `Default`, so the generated candidate fails to
compile and comes back `Unviable`, not "never attempted." A group whose
mutants are every one `Unviable` is *vacuous* — `caught == 0 && survivors.is_
empty()` (`GroupOutcome::is_vacuous`, `cargo-lid-rs/src/mutants.rs:286-288`)
— and `gate_result` does not fail a vacuous group
(`AVacuousGroupDoesNotFailTheGate`, `:514-521`): it passes having proved
nothing, the same as a group with no mutants at all. `counted` returns
`Counts`, which does derive `Default`, so its whole-function mutant *is*
viable and is run for real — but `counted` already carries a validator over
its existing rule counts (`EachCountIsTheNumberOfFindingsUnderItsRule`), which
a whole-body-replaced mutant fails regardless of the still-`todo!()` `RuleP`
arm. `under` (this crate's own, now with a real `RuleP` arm per item 8, above)
returns `(&'static str, String)`, not `Default` either, so it is also
`Unviable`/vacuous by the same argument. `named` (`shape_report`'s test
helper) lives inside `#[cfg(test)]` and is not a mutation target at all.

**The plan is to measure, not to assume the above generalises.** Before this
slice's own Phase 7 gate runs `cargo lid-rs mutants` for real, run the
upstream tool directly in list mode against the rebased branch's own diff —
`git diff main > <path>` then `cargo mutants --list --json --in-diff <path>`,
the same invocation `cargo lid-rs mutants` itself makes internally
(`cargo-lid-rs/src/mutants.rs:129-131`) — which enumerates candidate mutants
without running any test. That list is read against the reasoning above before
the gate's own run: if every mutant it names for the cascade's touched
functions is one of the `Unviable`-by-construction cases reasoned through
here, the gate is expected to pass vacuously on them, and if the list shows
something this reasoning missed — a viable mutant on a function this argument
called unviable — that is a finding to fix before Phase 7, not after.

**Phases.** 1 (this amendment) → 2 (derive the two claims above, in
`lid-rs-shape/src/spec.rs`) → **hand `cascade:` commit** (the shared
type-level interface: `Finding::RuleP`, `Shape::marked_flow` initialized
`false`, and `shape_report`'s four compile-fix `todo!()` arms plus
`pinnable`'s `marked_flow: false` — item 8, above) → 3 (skeleton: this slice's
own `marked_flow` and `rule_p` fn signatures with `todo!()` bodies, over the
types the cascade already declared) → 5 (failing-first validations) → 7
(implement the two leaves, run the gate — mutation scope per the note above —
commit). Separately and afterward: `lld/shape_report--rule-p` runs its own
Phases 1–8 on top of this branch, replacing the cascade's `todo!()` arms and
renaming the two affected claims at its own Phase 8. `main` receives one
squash of both branches once that slice's own Phase 7 gate passes (Decisions,
"How the `shape_report` cascade lands," above).

## References

- README [§3.7](https://bradvoth.github.io/lid-rs/spec/mapping.html) — F1–F6,
  rules A/B/P/V/C, the `warn` ramp's `trace.md` condition, and why the
  classification is derived rather than marked.
- README [§3.6](https://bradvoth.github.io/lid-rs/spec/mapping.html) — rule V
  as an allow-list, and the two reasons for it.
- README [§2](https://bradvoth.github.io/lid-rs/spec/constraints.html)
  constraint 2 — the carve-out this slice lives in.
- README [§4.7](https://bradvoth.github.io/lid-rs/spec/conformance.html) —
  what `signatures()` returns, and S1's scope over every implementer.
- README [§7](https://bradvoth.github.io/lid-rs/spec/configuration.html) — the
  shape table's four keys, the ramp, and the threshold as a measurement.
- `lid-rs-pipeline/docs/intent/pipeline.md` §5.1 — the `shape` command's row,
  its two artifacts, and the phase gate tables that run it.
