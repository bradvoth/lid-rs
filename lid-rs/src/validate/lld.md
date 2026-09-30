# A validator's trace says which claims it reached, and how they closed

## Context and Design Philosophy

HLD row 20 is "A claim's satisfaction is observable at runtime", and it names
six products in one row (`lid-rs/docs/intent/hld.md:199`):

> `tracing` spans in `#[implements]`, the capturing layer in `#[validates]`,
> `Traceable` recording, checks 23–25, `lid_rs::spawn`, `runtime.level`; the
> test output that reads as the claims exercised

**This is the last of slices 16–23, and it is the one that closes the loop.**
Everything the earlier slices built is static: the graph is real at compile
time, the shape pass reads a function's tokens, the conformance pass reads a
signature's types, the trace document renders the registry. None of them can
say that a claim was *reached*, or that the path it promised was the path
taken. README §6.4 is the answer, and it has been the unbuilt half of the
README since r1 (`README.md:1941-1942`).

**The slice is a module slice in `lid-rs` at `lid-rs/src/validate/`, and the
macro emission lands beside it as a hand cascade.** The split is not the one
slice 17 needed. `expand.rs`, where `#[implements]` and `#[validates]` are
built, sits at `lid-rs-macros/src/` under no module directory at all: it
belongs to the crate-root slice `lid-rs-macros` and to nothing else. Slice 19
landed exactly this file for `derive(Outcome)` as `da047cd`, *"cascade:
derive(Outcome) and E1's bound, which no phase may write"*. That route needs no
`compile-time-accepted` file, because the acceptance gate lives only in the
phase agents' pre-tool hook (`cargo-lid-rs/src/phase/mod.rs:287-296`,
`:326-340`). The alternative — a crate-root slice named `lid-rs-macros` — would
need a human's acceptance file and would point Phase 2 at `lid-rs/src/spec.rs`,
a pre-colocation path that does not exist and that no slice has ever exercised.

**The name is the operation, not the component.** `cargo-lid-rs`'s catalog
already reserves the command `validate` for this slice
(`cargo-lid-rs/src/catalog/mod.rs:215`, `:987`), and the operation a user
performs is running a validator and reading what it reached. `runtime` names a
layer of the system; `validate` names the act. The directory is
`lid-rs/src/validate/` and the branch is `lld/validate`.

**The emission arrives at `warn`, and that is the whole of how this slice
avoids detonating.** Once `#[implements]` opens a span, every cited item in the
workspace opens one — 549 `#[implements]` sites across five members. Once
`#[validates]` captures, every validator runs under the capture and checks 23
and 24 have an opinion about it. If those opinions were errors on arrival, the
slice's own Phase 7 would have to make 549 sites pass checks that were written
three commits earlier. README's answer to exactly this is the ramp: "a
brownfield crate starts at `warn`, commits the counts in `trace.md`, and flips
to `deny` when a slice's count has been zero for a while" (`README.md:1236-1240`).
This slice ships the ramp at `warn` — the finding and the tree are printed, the
test does not fail — and the flip to `deny` is a named later change. That is
also what makes the checks *fed* rather than merely built, which is the gap
slices 18, 19 and 21 each left behind them (`shape`, `conform` and `regen` are
all still `Unbuilt` in the catalog after their slices completed).

**Four things HLD row 20 names are not in this slice, each for a reason
recorded below and none of them for convenience.** `lid_rs::spawn` needs an
async runtime this workspace does not have. `runtime.level` cannot be read from
where this code runs, which is the same wall slices 18, 19 and 21 each hit.
Check 25 needs the union of every validator's trace *and* the flow/leaf
classification, which lives in a crate that depends on `lid-rs`. And a span
records a parameter's *noun*, not its value, because the trait method that
would record a value does not exist and adding it is a breaking change to a
published crate.

## Facts, verified 2026-09-12

Every row was read from the tree on this branch (`lld/validate`, stacked on
`lld/vocab` at `bb73fef`) or produced by running the command named. Spikes were
run with `rustc 1.98.0` against `--edition 2024` and `tracing 0.1.44`.

**Amended 2026-09-23**, burn-down 3.1 rescoped: the rows below this paragraph
were read from `lld/validate--min-inputs-from-env` at main `28b387c`.

| Fact | Where |
|---|---|
| Check 23: "The validator's trace has no span citing its claim" | `README.md:886` |
| Check 24: "The citing spans don't exhibit the pattern's required trace" | `README.md:887` |
| Check 25: "Some flow node appears in no validator's trace. The one check that needs the union of all traces, so only the full `--lib` run can evaluate it" | `README.md:888` |
| Check 24's five per-pattern rows, in full | `README.md:890-899` |
| `min_inputs` "defaults to 16 under `[workspace.metadata.lid_rs.runtime]`" | `README.md:906-907` |
| `lid-rs` cannot depend on `cargo-lid-rs` — the only crate whose `Project::workspace_setting`/`setting_in` can read the table at all, and only its flat keys | `cargo-lid-rs/src/project.rs:231-233`, `:237-242`, `:261-265` |
| The workspace edition is 2024, under which `std::env::set_var` and `std::env::remove_var` are `unsafe fn` | `Cargo.toml:7`; `lid-rs/Cargo.toml:5` reads `edition.workspace = true` |
| `enough_spans` is `MIN_INPUTS`'s one production call site; every other occurrence in the module is inside `#[cfg(test)]` fixtures, none of which sets an environment variable | `lid-rs/src/validate/mod.rs:473`; `:759`, `:1289`, `:1427-1457` |
| `enough_spans(` is called from exactly three places: `ubiquitous`'s body (its only production caller) and two test assertions in the one case named for the count rule | `lid-rs/src/validate/mod.rs:464` (`ubiquitous`); `:472` (the definition); `:1456-1457` (`the_enough_spans_rule_is_satisfied_by_min_inputs_citing_spans`) |
| `LEVEL` (`Ramp::Warn`) is read by nothing in the tree today: no expansion in `lid-rs-macros` reads it and `report`'s own body never names it | `grep -rn 'LEVEL' lid-rs/src lid-rs-macros/src`; `lid-rs/src/validate/mod.rs:685-696` |
| `spec.rs`'s module doc states "the ramp level is read by `#[validates]`", which is not yet true of anything in the tree | `lid-rs/src/validate/spec.rs:62-68` |
| The workspace already has one bare-name runtime environment variable read from inside `lid-rs`, `LID_DUMP`, read with `var_os` and no claim over it | `lid-rs/src/graph/mod.rs:298` |
| The ramp: "a brownfield crate starts at `warn` … and flips to `deny` when a slice's count has been zero for a while" | `README.md:1236-1240` |
| Check 24 is the answer for a claim implemented only by data, which "is green the moment the skeleton lands" | `README.md:914-918`, restated `:1329-1331` |
| What `#[implements]` must emit: a span at `target = "lid"` carrying `lid.claims`, the parameters through `Traceable`, and `lid.outcome` on exit | `README.md:1111-1116` |
| What `#[validates]` must emit: a capturing subscriber for the test's duration, the tree captured and printed on failure | `README.md:1117-1119` |
| The worked tree output, which carries a `[flow]` marker and a `[redacted]` field | `README.md:1121-1126` |
| §6.8: a "root-keyed global capturing layer rather than a thread-local subscriber", and `lid_rs::spawn` | `README.md:1164-1169` |
| `[workspace.metadata.lid_rs.runtime]` as README §7 spells it: `level`, `capture`, `min_inputs` | `README.md:1213-1216` |
| The HLD's tenet-3 escalation for `tracing`, already argued and accepted | `lid-rs/docs/intent/hld.md:238` |
| The HLD's only stated home for check 25 is beside slice 18, which has shipped without it | `lid-rs/docs/intent/hld.md:219` |
| `expand.rs` emits **no** span today: `cite_fn` inserts one `Edge` registration as the body's first statement and touches nothing else | `lid-rs-macros/src/expand.rs:241-249`, `:357-372` |
| `citation` dispatches over `ItemFn`, `ItemStruct`, `ItemEnum` and refuses everything else | `lid-rs-macros/src/expand.rs:205-222` |
| The existing expansion reaches a dependency through `::lid_rs::__private::linkme`, never by naming the crate | `lid-rs-macros/src/expand.rs:362-363` |
| `__private` today holds exactly `Declared` and `linkme` | `lid-rs/src/lib.rs:254-258` |
| **549** `#[implements]` sites: `cargo-lid-rs` 443, `lid-rs` 41, `lid-rs-shape` 35, `lid-rs-pipeline` 26, `xtask` 4 — and **four of those five crates have no `tracing` dependency and no path to one** | `grep -rn '#\[implements' --include='*.rs'` |
| `acceptance_gate` runs inside `crate_verdict` **before** `path_verdict`, and reads the slice's **own** crate's target kinds | `cargo-lid-rs/src/phase/mod.rs:326-329`, `:335-340`; `policy.rs:753-760` |
| Slice 19's precedent: the macro half of a slice landed as a main-session cascade, with no acceptance file | `da047cd` |
| **`Phase` has no `Six` variant**, there is no `lid-rs-phase-6` agent, and the agents' stop hook rejects `phase 6:` as a commit subject | `cargo-lid-rs/src/phase/policy.rs:741-750`; `ls .claude/agents/`; `cargo-lid-rs/src/phase/ending.rs:254` |
| **There is no `commit-msg` git hook installed**, so `ending.rs` governs the phase agents alone and a main-session `phase 6:` commit is possible — `3775771 phase 6: leaves for claim` is one | `ls .git/hooks/`; `git log -1 3775771` |
| The `lid-rs-phase-7` agent implements the leaves **and** gates in one run, which is why slice 19 recorded "Phase 6 has no commit of its own" as an ordering correction | `lid-rs/src/outcome/lld.md:472-489`; `cargo-lid-rs/src/phase/lld.md:60` |
| No `tracing` dependency exists anywhere: zero hits across all 27 `Cargo.toml` files | `grep -rn tracing --include=Cargo.toml .` |
| Nothing of the runtime story exists in `lid-rs/src`: no `Subscriber`, no `Layer`, no capture, no `spawn` | `grep` over `lid-rs/src` |
| Zero occurrences of `async fn`, `tokio` or `futures` anywhere in the tree | `grep -rn 'async fn\|tokio\|futures' --include='*.rs' --include='*.toml'` |
| `ClaimMeta` carries `pattern`, and also `actor`, `subject`, `verb`, `negated`, `object`, `owner`, `templates` — and **no name** | `lid-rs/src/claim/mod.rs:57-78`, `:21-33` |
| A claim's name lives on `SpecMeta`, which is `{ name, file, line, claim: ClaimMeta }` — so `SpecMeta` is the only registered type that carries both an identity and a pattern | `lid-rs/src/registry/mod.rs:6-22` |
| A free claim's `ClaimMeta` is `Language::Free` with `Pattern::Ubiquitous` and every part empty, so **294 of the workspace's 471 claims share one `ClaimMeta` value** | `lid-rs/src/registry/mod.rs:15-22`; `lid-rs/src/claim/mod.rs:61-62` |
| A free claim's `pattern` is `Pattern::Ubiquitous`, so 294 of the workspace's 471 claims are ubiquitous by default | `lid-rs/src/claim/mod.rs:61-62`; the census in `lid-rs/src/vocab/lld.md` |
| `intent_graph!()` emits four tests today and nothing for shape, conformance, runtime or check 26 | `lid-rs/src/graph/mod.rs:76-132` |
| An `intent_graph!()` expansion may address only `$crate`, and `lid-rs-shape` depends on `lid-rs`, so the reverse edge is `error: cyclic package dependency` | `lid-rs/src/trace/lld.md:126`, `:323` |
| Slice 21 recorded that `lid-rs-site` "needs slice 20's captured traces for a claim card's worked example" | `lid-rs/src/trace/lld.md:322` |
| `Project::workspace_setting` and `setting_in` are private to `cargo-lid-rs` and read only flat `/metadata/lid_rs/<key>` keys — a nested `runtime.level` is not expressible | `cargo-lid-rs/src/project.rs:231-233`, `:237-242`, `:261-265` |
| Slice 19's verdict on the same wall: "Severity is fixed, not read from `conformance.level`" | `lid-rs/src/outcome/lld.md:260` |
| `Traceable` was one associated const and no methods when this slice began; the vocab slice's own 2026-09-26 (recording) amendment has since given it a provided `record` method and a provided `RECORDED` const — additive, and nothing calls either from a span yet | `lid-rs/src/vocab/mod.rs:17-25`, `:82-104`; `lid-rs/src/vocab/lld.md`, "Amendment 2026-09-26 (recording)" |
| vocab's Open 1 hands this slice the trait-method decision by name: "adding a required method to a published trait is a breaking change … named so that slice 20 meets it as a known cost" | `lid-rs/src/vocab/lld.md:302-310` |
| vocab's Open 2 hands this slice the identifier-vs-path convention: "the evidence is slice 20's" | `lid-rs/src/vocab/lld.md:312-323` |
| vocab's Deferred 1: the policy attributes "describe what a **span** records, and there are no spans until slice 20" | `lid-rs/src/vocab/lld.md:327-329` |
| `derive(Traceable)` does not exist and `noun_assertion` has not started, so no user type is a `Noun` | `ls lid-rs-macros/src/noun_assertion/` |
| The catalog reserves `validate` for this slice, unbuilt; `shape` and `conform` are still `Unbuilt` after slices 18 and 19 completed | `cargo-lid-rs/src/catalog/mod.rs:213-215`, `:987` |
| clippy's `cognitive_complexity` threshold is 4, and a six-arm `match` with one call per arm passes it today | `clippy.toml:1`; `cargo-lid-rs/src/phase/policy.rs:741-750` |

**The spikes, run today, that decide the design.** They are what the tenet-3
escalation at `hld.md:238` promised would be measured rather than assumed.

| Spiked | Result |
|---|---|
| A hand-written `impl tracing::Subscriber`, with **no** `tracing-subscriber` | **Captures everything the tree needs.** Span name and target from `Attributes::metadata`; fields at creation through a `Visit` impl; parentage from the subscriber's own enter-stack; a value recorded at exit through `field::Empty` plus `Span::record`; and close from `exit`. The whole capture is 90 lines |
| `tracing = { default-features = false, features = ["std"] }` | Compiles and passes the same spike. Drops `tracing-attributes` and with it `syn`, `quote`, `proc-macro2` from `tracing`'s own tree |
| `cargo tree -e normal` for that dependency | **Four crates total**: `tracing`, `pin-project-lite`, `tracing-core`, `once_cell` |
| `tracing::dispatcher::with_default` to scope a capture to one closure | Works, and is thread-local — which is what a `#[test]` wants and is **not** what README §6.8's async story wants |
| Recording `lid.outcome` after the child call, before the guard drops | The field lands on the parent span and is present in the captured tree. `field::Empty` at creation is what reserves the slot |
| **Whether a default `register_callsite` caching `Interest::never()` can suppress a callsite for a later dispatcher.** A filtering `Capture` rejects an `app`-target callsite; a second, unfiltered subscriber then runs the same code under its own `with_default` | **The hazard did not reproduce.** The second subscriber saw both callsites. Under `with_default` the interest is not cached as `never` across scoped dispatchers. Recorded because it is an undocumented interaction and the mitigation is one method — see the decision below |

## Behaviour

### The tree is data, and everything else reads it

The whole slice is arranged around one type. `Capture` implements
`tracing::Subscriber` and does nothing but build a `Vec<Span>`; `Trace` is that
vector; the checks and the renderer are functions from a `Trace` and some
claims to an answer. Nothing in the slice reaches for a subscriber, a
thread-local, or the clock once the tree exists.

That is deliberate and it is what makes Phase 5 possible. A check written
against a live subscriber can only be tested by running a traced function under
it, which makes every validator an integration test of an emission that does
not exist during Phase 5. A check written against a `Trace` value takes its
input as plain data, which is `references/phase-4.md`'s stated rule and what
slices 19 and 21 both did.

### The wire contract, spelled once because two crates must agree on it

This section is the join between `lid-rs-macros`'s emission and `lid-rs`'s
checks. It is written here, before either exists, because the two are written
by different agents three commits apart and a grammar nobody wrote down is a
grammar each of them invents.

`TARGET` is `"lid"`. `Capture::enabled` answers `false` for every other target,
so an application's own spans never enter a validator's tree.

A span opened by `#[implements]` carries these fields and no others:

| Field | Grammar | Read by |
|---|---|---|
| `lid.claims` | the cited claims' `Spec::NAME`s, `'\x1f'`-separated — the same `<Path as Spec>::NAME` form `Edge.spec` already uses (`expand.rs:365`), so the two sides of the join can never disagree about naming. A unit separator rather than a comma because a `NAME` is a path and may not contain one | check 23, and every rule of check 24 to find its citing spans |
| `lid.outcome` | reserved with `field::Empty` at creation. For a fn whose written return type names neither `impl` nor `!`: a `Result<T, E>` return records `Ok` naming `T`'s last segment when `T`'s type name is a path, or `T`'s whole, qualified type name otherwise, or `Err` naming the variant the value is — `E` bound on `Outcome` unconditionally (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error bound)", "Amendment 2026-09-29 (marks deleted)") — and every other return type records `()`; all written by `record_outcome` once the body's closure or `async move` block completes (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome value)", "Amendment 2026-09-29 (sentinel retired)"). For a fn whose written return type names `impl` or `!`: `()` unconditionally — for a synchronous fn, written by a `Returned` guard whose `Drop` checks `std::thread::panicking()`; for an `async fn`, written by a statement placed after its inner `async move` block's `.await` completes, the position the recorded mechanism already writes from, needing no guard (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-29 (cancellation)"). **Absent means the body did not return: it unwound, or, for an `async fn`, its future was dropped while suspended** — every mechanism shares this: the recorded mechanism's and the async unrecorded mechanism's own writes sit after an `.await` neither an unwind nor a drop ever reaches, and the sync unrecorded mechanism's `Returned` guard's `Drop` skips recording while the thread is unwinding | `no_panics` today; `any_returned`, for presence alone, since the 2026-09-25 no-object amendment below; `closed_ok`/`closed_err`, comparing its value against the claim's object |
| `lid.param.<name>` | **Amendment 2026-09-27 (recorded parameters).** For each parameter that is not a receiver and whose type's `Traceable::RECORDED` is `true` — `<name>` is the parameter's own identifier and the value is what `Traceable::record` wrote for it. Absent for a receiver, or one whose type's `RECORDED` is `false`. The capture layer preserves the order fields arrive in — measured against `tracing-core` 0.1.36's own source, `ValueSet::record` (`src/field.rs:1068-1089`) visits its held slice in the order given, neither sorting nor filtering by anything but callsite identity — so `Span::fields` and every reader of it, `render` included, see a span's recorded parameters in the order the `span!` invocation that opened it named them; this document does not choose that order, since the invocation is the emission's own | `distinct_inputs`; `render` |
| `lid.feature` | the `feature` gate the item stands behind, absent when there is none | `optional` |
| `lid.state` | the state the span observed, absent when the claim is not state-driven | `state_driven` |

`lid.feature` and `lid.state` are named here because check 24's optional and
state-driven rows require them and nothing else in the system produces them.
Which item supplies them is Open question 1: they are properties of the *claim*,
which `ClaimMeta` already carries as `object` and `subject`, and of the *call*,
which only the emission sees.

`render` takes `&[&SpecMeta]` for the same reason the rules do: the `✓ promised`
mark means "`wrong_outcome` carries no finding for this claim", which a `Trace`
alone cannot answer. README shows the mark and never says when it is earned;
this document says it here so that Phase 5 can assert the rendered block
exactly.

**Every rule takes `&SpecMeta`, and that is the whole of how it finds its
spans.** A rule's first act is to select the spans whose `lid.claims` holds the
claim's name, and a name is what `SpecMeta` has and `ClaimMeta` does not
(`registry/mod.rs:6-22` against `claim/mod.rs:57-78`). The first draft of this
document said `&ClaimMeta`, and Phase 3 stopped on it: not only is there no name
to join on, but a free claim's `ClaimMeta` is `Ubiquitous` with every part
empty, so 294 of the workspace's 471 claims share one value and could not be
told apart at all. `SpecMeta` is also the type the `#[validates]` expansion
holds after looking the claim up in `SPECS`, so nothing unpacks it on the way
in.

The expected value each rule compares against comes from `SpecMeta::claim`:
`event_driven` and `unwanted` compare `lid.outcome` against
`ClaimMeta::object` (the response object as written) when the claim carries
one, `optional` compares `lid.feature` against `ClaimMeta::object`, and
`state_driven` needs no expected value because its rule is "at least two
distinct". **Amendment 2026-09-25**: when a claim's object is empty,
`event_driven` and `unwanted` compare nothing and ask only whether a citing
span returned — README's own words for that case, "with no object there is
nothing to compare, and one closing without a panic suffices"
(`README.md:923-926`), which the code did not implement until that amendment.
Every rule still has the signature `fn(&Trace, &SpecMeta) -> bool` — one shape
for all seven, and one fixture shape for Phase 5. **Amendment 2026-09-25**:
the count is no longer seven once `any_returned`, `closed_ok` and `closed_err`
join them below, all three the same shape, and `event_driven`/`unwanted`
answer through a dispatch onto that shape rather than a single comparison.

**A span that did not return is a span with no `lid.outcome`.** The emission
cannot always record it with a statement after the body: a body wrapped in
`let value = { .. };` is no longer its fn's tail expression and loses the
coercion to the return type, which broke three consumer crates the first time
this was written. A `Returned` guard records it on `Drop` instead, for a
synchronous fn's unrecorded arm, which runs after the body's value is produced
and before the span's own guard, and which skips the record when
`std::thread::panicking()`. An `async fn`'s unrecorded arm needs no guard: it
records with a statement placed after its inner `async move` block's `.await`,
a position an unwind skips the same way it skips any statement after a panic,
and a dropped-while-suspended future never reaches at all, since dropping the
`.await` is dropping that statement's only path to running (`lid-rs/src/
validate/lld.md`, "Amendment 2026-09-29 (cancellation)"). A unit return records
`()` rather than nothing, so absence means the body did not return — it
unwound, or, for an `async fn`, its future was dropped while suspended — and
never "there was nothing to say". That is how `no_panics` answers without
`std::thread::panicking()` alone, and it is the one inference in the contract,
so Phase 3 confirms it against the real emission before the cascade.

### What `#[validates]` does with the answer, and why it warns

`#[validates]` installs a `Capture` for the test's duration, runs the body
through `captured`, hands the `Trace` and the cited claims to `report`, prints
what `report` answers when it is not empty, and then resumes any unwind so the
test still fails on its own assertion. `report` evaluates checks 23 and 24 for
each claim, renders the tree beneath a line naming the claim and the check, and
— at `LEVEL == Ramp::Warn` — that is all it does: the test does not fail for a
finding.

The ramp is the point. 294 of the workspace's 471 claims are free, and a free
claim's pattern is `Pattern::Ubiquitous` (`claim/mod.rs:61-62`), whose rule is
`MIN_INPUTS` spans with distinct recorded inputs. Nothing records inputs yet
(see the `Traceable` decision), so every one of those 294 would fail check 24
on the day the emission lands. A slice that made them errors would be a slice
whose own Phase 7 could not pass, and the honest reading of that is not "write
the checks differently" but "this is a brownfield crate arriving at a new
gate", which is the situation README §7's ramp exists for.

### Check 23 is a join, and check 24 is a dispatch over the pattern

Check 23 asks whether any span in the validator's trace cites the claim. It is
the same shape as checks 10 and 11 — a registry join — with one side a runtime
value rather than a distributed slice.

Check 24 reads `ClaimMeta::pattern` and dispatches to one rule per pattern.
Five arms, one call each: cognitive complexity 2 against a threshold of 4, and
`Pattern` has exactly five variants so no wildcard arm is needed and
`wildcard_enum_match_arm` is not at risk. Each rule below it is a leaf that
branches on nothing — **until the 2026-09-25 amendment**, whose
`event_driven`/`unwanted` become one-decision dispatchers of their own, over
whether the claim carries an object.

**The ubiquitous row is three promises, and it gets three leaves.** README
writes "at least `min_inputs` spans with distinct recorded inputs, none
panicking" as one italicised sentence (`README.md:898`), but a count, a
distinctness and an absence of panics are independently falsifiable, and a
single leaf holding all three hands check 12 two surviving mutants for free.
`ubiquitous` is a fourth item that calls `enough_spans`, `distinct_inputs` and
`no_panics` — and it is the one place in the slice where a leaf calls other
leaves rather than a dispatch calling them, because it makes no decision: it
answers the conjunction.

### `min_inputs` becomes a runtime read, not a compile-time constant

**Amendment 2026-09-23, burn-down 3.1 rescoped.** README §7 documents
`min_inputs` as workspace configuration (`README.md:906-907`), but `enough_spans`
reads the constant `MIN_INPUTS` and nothing in `lid-rs` can reach the TOML
table: `Project::workspace_setting` and `setting_in` are private to
`cargo-lid-rs`, which `lid-rs` cannot depend on without breaking tenet 3. The
route is a transport: `cargo-lid-rs` reads
`[workspace.metadata.lid_rs.runtime] min_inputs` and passes it to the test
child as the environment variable `LID_RS_MIN_INPUTS`; `lid-rs` reads that
variable with `MIN_INPUTS` as its default. This document's own earlier
decision rejected exactly this shape — "An environment variable is a second
configuration surface nobody documented" — and that objection is answered, not
overridden: the surface a user writes to is unchanged. README §7 gains no
env-var section and stays the one documented configuration surface.
`LID_RS_MIN_INPUTS` is written by `cargo-lid-rs` alone and read by `lid-rs`
alone; nobody is asked to set it by hand, the same way nobody sets
`CARGO_MANIFEST_DIR`. The rejected sentence was about a second place *users*
configure something; a transport internal to the toolchain is a different
question, and stating that difference here is tenet 1's answer to a spec that
failed to anticipate it, rather than a silent reversal.

**Reading `Cargo.toml` from `lid-rs` itself, and baking the value in with a
build script, are both refused for the reasons the Decisions table below
gives.** In short: a second metadata reader duplicates `cargo-lid-rs`'s own,
and `cargo metadata` is not available cheaply inside a test binary; a build
script would read the *consumer's* manifest from inside a dependency and
rebuild on every configuration edit.

**The read is split for testability, the way `citing` is split from its
callers.** `min_inputs_from(value: Option<&str>) -> usize` is the whole of the
decision and carries every claim: given `None` it answers `MIN_INPUTS`; given
`Some` of a string that parses as a non-negative decimal integer, it answers
that number; given `Some` of anything else, it panics naming
`LID_RS_MIN_INPUTS` and the value as written. A malformed setting failing loudly
is deliberate — a silent fallback to 16 would weaken check 24 without anyone
seeing it in `trace.md`'s counts. `min_inputs() -> usize` is the one line of
wiring that reads the process environment and calls `min_inputs_from` —
`min_inputs_from(std::env::var("LID_RS_MIN_INPUTS").ok().as_deref())` — and it
carries no claim of its own, the same reading `citing`, `depth` and
`Returned::of` already have in this document's Shape table: everything it
could be asked belongs to what it calls, and a claim here would be one
`min_inputs_from`'s own claims already answer.

**No test may set `LID_RS_MIN_INPUTS`.** This workspace's edition is 2024
(`Cargo.toml:7`), under which `std::env::set_var` and `std::env::remove_var`
are `unsafe fn`, and a process-global mutation races every other test in the
same binary regardless. Every case is written against `min_inputs_from`'s
`Option<&str>` directly — `None`, `Some("16")`, `Some("not a number")` — and
`min_inputs` is exercised only incidentally, by whichever case runs with the
variable absent, which is `cargo test --lib`'s only state.

**`enough_spans` takes the minimum as a parameter, correcting this document's
own first draft.** The first draft reworded its two claims to "the configured
minimum, `MIN_INPUTS` by default" while leaving the function's signature alone
and its every test fixture reading `MIN_INPUTS` with the environment unset —
which is this workspace's own known trap: a reworded claim whose fixture never
varies the changed dimension can go green under a Phase 6 that never wires
anything, and check 12 has no mutant that would catch it either, since nothing
in the body would change. So `enough_spans(trace: &Trace, spec: &SpecMeta,
minimum: usize) -> bool` gains a third parameter, appended last and keeping the
existing two's spelling and order, and its two claims are restated over *the
minimum it is given* rather than over a configured value: `enough_spans` itself
knows nothing about where `minimum` came from. Phase 5's validators exercise a
minimum other than the default — 3, say: three citing spans satisfies it, two
does not — as well as `MIN_INPUTS` itself, so a Phase 6 that forgets to wire
the parameter through and returns a body that only ever compares against
`MIN_INPUTS` fails the non-default case outright, and the trap this paragraph
replaces cannot recur.

**Its caller, `ubiquitous` (`mod.rs:464`), passes `min_inputs()`, and gains no
claim of its own for it** — `ubiquitous` already answers only the conjunction of
its three rules, and which value it hands `enough_spans` is not a decision
`ubiquitous` makes. The two existing test call sites of `enough_spans`,
`mod.rs:1456` and `:1457` (inside
`the_enough_spans_rule_is_satisfied_by_min_inputs_citing_spans`), gain the
argument in the same Phase 3 edit that adds the parameter, so the test module
keeps compiling; every other `MIN_INPUTS`-reading fixture (`mod.rs:1289`'s
`ubiquitous_traces` and `:1427-1457`'s repeated-noun and unwound-span
constructions) is unaffected, since they build spans and never call
`enough_spans` with an explicit minimum other than through those two lines.

**The one line this document cannot get a real red test for is `ubiquitous`
passing `min_inputs()` to `enough_spans`, and that is stated here rather than
hidden.** A validator inside `lid-rs` that observed this wiring would have to
set `LID_RS_MIN_INPUTS`, which Phase 5's own notes forbid for being `unsafe`
under this workspace's edition and racy against parallel tests regardless of
that. This one line is therefore validated nowhere inside `lid-rs`, and the
obligation is not dropped, only moved: Deferred 12's `phase` half owes an
end-to-end check that this wiring actually reaches the running validator,
recorded there rather than invented as a mechanism this document does not
own.

**`enough_spans`'s Shape row keeps today's signature in its checked cell and
carries the intended one in prose, under a "Narrowing, once Phase 3 lands"
label.** `ShapeAgrees` (`lld-check`) reads a row's first cell against what the
source declares right now, at Phase 1 nothing but the constant-reading two-
argument form exists, and a row asserting the three-argument form as though it
were already true would make the check agree with a signature nobody has
written. The row was re-edited by hand once Phase 3 landed the parameter —
the label dropped and the narrowed signature promoted to the row's plain
description — the same second edit this document's Shape table has needed
before, since `ShapeAgrees` runs at Phase 1 against current source and a
signature change breaks its row twice.

**`LID_RS_MIN_INPUTS=0` is carried as written; whether zero is an acceptable
*configured* value is not this reader's question.** `min_inputs_from` validates
syntax — is the string a non-negative decimal integer — and not policy; a
crate that reads `min_inputs() == 0` and decides that is a misconfiguration is
the `phase` change's reader, deferred below with the rest of that half.

**What this amendment does not touch.** `SPAN_LEVEL` and `LEVEL` remain
constants for the reason they always were — nothing in `lid-rs` reads
`[workspace.metadata.lid_rs.runtime]`'s other two keys, and this change gives
`lid-rs` no new way to reach them. That `LEVEL` is read by nothing at all
today, and that `spec.rs`'s module doc already asserts otherwise, is a defect
this amendment found and did not cause; it is recorded as a Deferred
correction below rather than fixed here, because fixing it means touching
`spec.rs`, which is Phase 2's file and not this LLD's.

### The renderer prints what this slice can know

README §6.4's worked output is the specification for the format, and two things
in it are not this slice's to produce. The `[flow]` marker needs the flow/leaf
classification, which is `lid-rs-shape`'s and behind a package cycle. The
`[redacted]` field needs the policy attributes, which are vocab's Deferred 1 and
need `derive(Traceable)`. The renderer produces the box-drawing tree, the claim
beside the span that cites it, the outcome, and the `✓ promised` mark — and
leaves a column where the marker will go. That is a reduction against the
README and it is Deferred 6, not a silent difference.

### The clippy window this slice opened, now closed

`Capture`'s recording state is written and read only inside `Subscriber`
methods, and those are `todo!()` from Phase 3 until the leaves land. `dead_code`
fired on the field and on the two inside it, and rustc explicitly does not count
the derived `Debug` as a use. Phase 3's and Phase 4's check is `cargo check
--all-targets` (`phase/mod.rs:581-582`), which passed throughout; `cargo clippy
-- -D warnings` did not, from Phase 3 until Phase 6. **It closed by the leaves
being written, which is how such a window is meant to close.**

**Nothing is suppressed for it.** The alternatives are making the recording
public API of a published crate, or writing `captured`'s leaf three phases
early — both worse than a window that closes on its own. It is the same family
as `cargo test --lib` being necessarily red between Phases 3 and 5, and it is
recorded here because a main session running the full gate in that window will
otherwise read it as a regression.

### What the emission cost, measured rather than predicted

Three things the cascade found that no phase could have, recorded because the
next person to change what `#[implements]` expands to will meet all three.

**The body cannot be bound to a local.** `let value = { .. };` takes the body
out of its fn's tail position and with it the coercion to the return type; three
consumer crates stopped compiling, with errors — `Result<&&str, _>` where a
`Result<&str, _>` was expected, and an `FnMut` that "is not general enough" —
that name nothing about spans. The `Returned` guard exists so the body stays
where it was.

**The observer cannot observe itself, twice over and for two different
reasons.** `Capture::new_span` calls `Fields::take` and `cited_claims`, whose
own spans re-enter the subscriber: an unbounded recursion, and a stack overflow.
`Capture::enabled` declining its own module stops that. It does *not* stop the
second: `tracing` calls `register_callsite` while holding the global callsite
registry's lock, and a span opened there needs that lock to register itself —
`enabled` is never reached, because registration precedes it. That method
carries no citation at all.

**A field value must be written inside the `span!` invocation.** Bound to a
local above it, the join runs on every call of every cited fn whether or not a
subscriber exists. Measured on this workspace: `cargo-lid-rs`'s suite went from
41s to not finishing; written inside the macro, where `tracing` skips a disabled
callsite's field expressions, it is 39.9s — indistinguishable from before the
emission.

### What check 12 found in the cascade, and how its red is shown

The cascade landed two items by hand, and the mutation gate reported three
survivors over them: `<impl Drop for Returned<'_>>::drop` replaced with `()`,
the `!` deleted from that `drop`, and `<impl Visit for Fields<'_>>::record_debug`
replaced with `()`. Both are the same defect and it is the one this workspace
keeps finding: **an item written outside a phase carries no claim, so nothing
was ever obliged to test it.**

`Returned::drop` holds an `if`, and a branch is a decision the dispatch/work
rule says must exist as a claim. It had none: the guard was written to solve a
compile error and its two directions — records on return, records nothing while
unwinding — were prose in this document and nowhere in `spec.rs`. They are two
claims now, cited on the `drop`. `record_debug` needed no new claim; a span
opened with a non-string field is a span opened with fields, which
`ARecordedSpanCarriesTheFieldsItWasOpenedWith` already says, and every case
written for it happened to pass a `&str`, which `record_str` takes instead. The
case now passes one of each.

**The guard's `drop` can carry no `#[implements]`, and this is a third reason
distinct from the other two.** `#[implements]` expands to a span *and a
`Returned` over it*, so a citation on `Returned::drop` builds a second guard
inside every drop of the first and recurses without bound. Measured:
`cargo test --lib -p lid-rs` aborts on a stack overflow before the third case,
with no subscriber installed at all — the guard is constructed whether or not
the callsite is enabled, so this would break every program that links the
crate, not only a validator. The two claims are cited by containment with
`implements_module!`, as `register_callsite`'s one is. Two of the slice's
twenty-odd items cannot be cited per-item, and both are items the emission
itself is built out of: **what the expansion is made of cannot be expanded.**

**The red for the guard's two claims is the mutation gate's, not a `todo!()`
skeleton's.** Phase 3's ordinary red — cite the claim, reduce the body to
`todo!()`, watch the case fail — cannot be run here: a panic in a `Drop` that is
already running because of a panic aborts the process, so the unwinding case
would take the test binary down rather than fail. What Phase 5 wants from red is
proof the case discriminates, and cargo-mutants offers exactly that proof over
this body — `()` for the whole `drop`, and the `!` deleted — with no window in
which the workspace cannot run its own tests. A case that kills both mutants has
shown what a `todo!()` would have shown, and check 12 re-runs it on every later
change.

### Where this slice's work can be written, and what it cannot reach

`validate` is a module slice whose own crate is `lid-rs`, an ordinary library:
`execution_class` is `Ordinary` (`policy.rs:753-760`), the acceptance gate
returns no reason, and Phases 3 and 4 may write `lid-rs/src/validate/` and
`lid-rs/src/lib.rs`, Phases 5 and 7 the module directory alone
(`policy.rs:417-424`).

### What this slice is not

It is not `derive(Traceable)`, which is `noun_assertion`'s and blocked on a
human's acceptance file. It is not the policy attributes. It is not the
`validate` command, which is `cargo-lid-rs`'s. It is not check 25, not `spawn`,
and not the flip from `warn` to `deny` — all in Deferred below.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| HLD row 20 is cut, and this slice is the runtime half in `lid-rs` | `lid-rs/src/validate/`: the tree, the capture, checks 23 and 24, the renderer | One slice spanning both crates as the crate-root slice `lid-rs-macros`; the runtime half alone with the emission left unscheduled; defer the whole row until `noun_assertion` lands | A crate-root slice named `lid-rs-macros` needs `lid-rs-macros/src/compile-time-accepted`, a human commit, and `Form::CrateRoot::spec_file` points its Phase 2 at `lid-rs/src/spec.rs` — a path that does not exist and that no slice has exercised. Leaving the emission unscheduled is what slices 18, 19 and 21 each did, and the result is three checks still `Unbuilt` in the catalog after their slices completed. Deferring the row stops on `noun_assertion`'s acceptance file, which is not this slice's to get. |
| The emission lands after the leaves and before the gate, in a main-session sequence | Phase 5 (agent) → `phase 6:` leaves (main session) → `cascade:` emission + `0.3.0` (main session) → `phase 7:` gate (main session, by hand) | The cascade between Phases 5 and 7, as the first draft of this document said; the cascade before Phase 5; the cascade after the Phase 7 gate | **There is no Phase 6 commit under the phase agents**: `Phase` has no `Six` variant, no `lid-rs-phase-6` agent exists, and `ending.rs:254` rejects the subject — the `lid-rs-phase-7` agent implements the leaves *and* gates in one run, which slice 19 recorded as an ordering correction (`outcome/lld.md:472-489`). So "between 5 and 7" means *before the leaves exist*, and the emission calls `Capture` and `captured`, which are `todo!()` until then: every `#[validates]` test in five crates would panic inside the subscriber, for a reason no check can name. A main-session `phase 6:` commit is available — there is no `commit-msg` hook and `3775771` is one — and this slice's Phase 7 is hand-run anyway, as slices 19, 21, 22 and 17 all were. Before Phase 5 is refused because a red must come from an unimplemented check and not from an absent emission, and `red_verdict` cannot tell those apart. |
| Checks 23 and 24 are asserted by `#[validates]` at a ramp, arriving at `warn` | `LEVEL: Level = Level::Warn`: the finding and the rendered tree are printed, the test does not fail | Assert as errors from the first commit; do not assert at all and ship the checks unwired; assert only for claims in the crate under test | 294 of 471 claims are free, a free claim's pattern is ubiquitous, and the ubiquitous rule needs recorded inputs that this slice deliberately does not record — so errors on arrival means 294 failures the slice cannot fix. Not asserting at all is the gap this slice exists to close, and it is what left `shape`, `conform` and `regen` unbuilt. Scoping by crate hides the same failures behind a narrower window and gives no count. The ramp is README §7's own design for exactly this case (`:1236-1240`). |
| `tracing` only, with a hand-written `Subscriber` | `tracing = { version = "0.1", default-features = false, features = ["std"] }`, and `Capture` implementing `Subscriber` | `tracing-subscriber`'s `Registry` and a `Layer`; a `lid-rs`-owned recorder with no `tracing` at all; `tracing` with default features | Spiked today: the hand-written subscriber captures names, targets, fields, parentage, an exit-recorded value and close, with a four-crate dependency tree. `tracing-subscriber` adds a large tree to do span storage this slice does not need, since the capture is per-test and the tree is kept whole. An own recorder was refused at `hld.md:238` because it proves the checks and gives no production story. Default features pull `tracing-attributes` and with it `syn`, needed only by `#[tracing::instrument]`, which is the async path this slice defers. |
| `Capture` implements `register_callsite` explicitly, returning `Interest::sometimes()` | One extra method, one line | Rely on the default, which derives interest from `enabled` | Spiked today and the hazard **did not** reproduce: a later dispatcher still saw a callsite an earlier filtering `Capture` had rejected. It is recorded as a decision anyway because the default caches `Interest::never()` per callsite, the interaction with scoped dispatchers is undocumented, and the mitigation is one method — where the failure it prevents is a silently empty tree in a test that runs after another test, which is the hardest possible thing to diagnose. |
| The emission reaches `tracing` through `lid_rs::__private::tracing` | A re-export beside `Declared` and `linkme` | Add `tracing` to all five members' manifests; name `::tracing::` in the expansion | Four of the five crates carrying `#[implements]` have no `tracing` dependency and no reason to gain one — `cargo-lid-rs` alone has 443 sites. Naming `::tracing::` in an expansion requires every consumer to depend on it, which is the mistake `__private::linkme` already exists to avoid (`expand.rs:362-363`). Five manifests are five things to keep in step and none of them is in a phase's row. |
| A span records a parameter's **noun**, not its value | `lid.noun.<n> = noun_of::<T>()`, and no `Traceable` method is added | Add a required recording method to `Traceable`; add a provided method with a default; record a `Debug` rendering | vocab's Open 1 handed this slice the decision and named its cost: "adding a required method to a published trait is a breaking change that only `cargo package` reports". There is nothing to enforce a policy *over* until `derive(Traceable)` exists, so a *required* method would ship with no user of it and one breaking release. **Corrected, 2026-09-26 (recording):** a provided method with a default does not carry that same cost after all — the vocab slice's own 2026-09-26 (recording) amendment landed exactly that (a provided `record` defaulting to `NOUN`, a provided `RECORDED` const), confirmed additive by `cargo check -q --workspace --all-targets` exiting 0. That landing does not revisit this slice's own decision, though: the surface still records nothing for `distinct_inputs` to read, since no span calls `record` with a value, and no `#[implements]` carries the parameter bound such a call would need. A `Debug` rendering requires `T: Debug` at every traced boundary, which is a bound on user code this slice has no claim to impose — and it would record exactly the unredacted values README §6.5 exists to prevent. The consequence is stated rather than hidden: `distinct_inputs` still cannot be satisfied by a real trace — not for want of the method now, but because nothing records a parameter's *value* from a span yet, which waits on the parameter bound `#[implements]` would need — which is why the ramp still arrives at `warn`. **Superseded, 2026-09-27 (recorded parameters):** the wire field itself is renamed to `lid.param.<name>` by that amendment (the wire contract, above); this row's own decision — that no value is recorded, only a name — is unchanged by the rename and still stands until the parameter bound on `#[implements]` lands. **Superseded again, 2026-09-27 (the parameter bound):** a covered parameter's real value is now recorded (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter bound)"); this row's own decision no longer holds. |
| The checks take a `Trace` and a `SpecMeta` as plain arguments | `fn(&Trace, &SpecMeta) -> bool` for every rule and for `unreached`; `render(&Trace, &[&SpecMeta]) -> String` | `&ClaimMeta`, as the first draft said; `(&Trace, &str, &ClaimMeta)`, the name passed beside the meta; adding `name` to `ClaimMeta`; checks that run a closure under a live capture | `&ClaimMeta` cannot work: it carries no name, so a rule cannot select its citing spans, and a free claim's value is `Ubiquitous` with every part empty so 294 claims share one. Passing the name beside the meta needs no Phase 2 rework, but it is two values that always come from the same `SpecMeta` and may be made to disagree — which is exactly what `Edge.spec` being produced from `<Path as Spec>::NAME` exists to prevent (`registry/mod.rs:10`). Adding `name` to `ClaimMeta` edits slice 15's published type and spells the same string in two places one level apart. A live capture cannot be tested at Phase 5, when the emission does not exist. |
| `captured` catches an unwinding body and resumes the unwind | `std::panic::catch_unwind(AssertUnwindSafe(body))`, then the checks and the rendered tree, then `resume_unwind` | Let the body unwind and lose the trace, as the first draft did; catch and swallow | README §6.4's deliverable is that `#[validates]` "captures the span tree, and **prints it on failure**" — and a validator's failure is a panic, so a `captured` that unwinds with the body drops precisely the trace that was worth printing. Phase 3 found this: it also means `no_panics`, whose whole subject is a span that recorded no `lid.outcome` because something unwound, could be reddened by a hand-built fixture and never fed by the real emission. Swallowing the panic would make a failing test pass, which is the one thing a test harness may never do. `AssertUnwindSafe` is the standard harness pattern; the closure is `FnOnce` and nothing observable is left half-written. |
| The rendered tree draws one branch for every span, and the `✓ promised` mark stands beside the claim | `├─` for every span regardless of position; the mark immediately after the claim it is about | README §6.4's `├─` for a span with a later sibling and `└─` for the last; the mark at the end of the line, as README draws it | No claim of this slice tells a last sibling from any other, and a renderer that decided it would be deciding something nobody wrote down — the dispatch/work rule's "a leaf with a branch in it is a requirement nobody wrote down", met in the renderer. The mark moves because a span cites as many claims as its `#[implements]` names — up to eight in this slice's own code — and one mark at the end of a line naming two claims cannot say which of them was kept. Both are deviations from README §6.4's worked block and both are Phase 5's to pin exactly; they join the `[flow]` marker and `[redacted]` fields in Deferred 6's reconciliation. |
| The span level and the ramp level are constants | `SPAN_LEVEL: tracing::Level = DEBUG` (README §7's own default), and `LEVEL: Ramp = Ramp::Warn` | Read them from workspace metadata; read them from an environment variable the gate sets; widen `project.rs` to expose nested settings | `Project::workspace_setting` is private to `cargo-lid-rs`, which `lid-rs` cannot depend on, and `setting_in` reads only flat keys — a nested `runtime.level` is not expressible through it at all. Slices 18, 19 and 21 each met this wall and declined; slice 19's wording is "Severity is fixed, not read from `conformance.level`". Widening `project.rs` is a second slice's work and would unblock three other slices' levels, which is an argument for doing it deliberately and not inside this one. **`min_inputs` no longer shares this row**, having become the one setting of the three with a route that does not need `project.rs` widened at all — see the row below, and burn-down 3.1's amendment above. |
| `min_inputs` is read at call time from `LID_RS_MIN_INPUTS`, defaulting to the constant, and `enough_spans` takes it as a parameter rather than reading the constant itself | `pub fn min_inputs_from(value: Option<&str>) -> usize` carries the claims; `fn min_inputs() -> usize` (private as of the shape ramp burn-down below) wires it to `std::env::var("LID_RS_MIN_INPUTS")` and carries none; `MIN_INPUTS: usize = 16` stays as the default `min_inputs_from(None)` answers; `enough_spans(trace: &Trace, spec: &SpecMeta, minimum: usize) -> bool` gains a third parameter, its caller `ubiquitous` passing `min_inputs()` | `lid-rs` reading `Cargo.toml` itself; a build script baking the value in; leaving `min_inputs` unreachable, as it was before this amendment; rewording `enough_spans`'s claims without changing its signature | A second metadata reader inside `lid-rs` duplicates `cargo-lid-rs`'s own, and `cargo metadata` is not cheaply available inside a test binary. A build script would read the *consumer's* manifest from inside a published dependency and would need to rerun on every configuration edit. `cargo-lid-rs` (the `phase` change, Deferred below) writes `LID_RS_MIN_INPUTS` from the TOML table on the child process it spawns; `lid-rs` only ever reads it. This is not the environment variable this document's own earlier row rejected: that rejection was of a second place *users* write configuration, and README §7 still names none — the variable is a transport between two halves of the toolchain, one process's argument to another, not a documented surface of its own. A reworded claim over an unchanged signature is this workspace's own known trap — every fixture would still read `MIN_INPUTS` with the variable unset, so a Phase 6 that never wires `min_inputs()` in passes both validators and check 12 — so the parameter is the fix, not the wording alone. The residual — that `ubiquitous` passing `min_inputs()` to `enough_spans` cannot itself be validated inside `lid-rs` without setting a process-global variable Phase 5's notes forbid setting — is carried forward as an obligation on Deferred 12's `phase` half, not silently dropped. |
| The capture is thread-local, scoped by `dispatcher::with_default` | One capture per validator, for the closure's duration | README §6.8's root-keyed global layer | The global layer exists to key an *async* validator's tree by the test that opened it. Nothing here is `async`, `spawn` is deferred with it, and a global layer shared across `cargo test`'s parallel threads is a synchronisation problem bought for a case that cannot arise. Deferred 2 records it so the async slice does not rediscover it as a bug. |
| **2026-09-25.** The no-object half of checks 24's event-driven and unwanted rows is built by splitting, not by branching in place | `any_returned`, `closed_ok` and `closed_err` as new leaves; `event_driven` and `unwanted` become two-arm dispatches over `spec.claim.object.is_empty()` | Add the `if` inline in `event_driven`/`unwanted`'s existing bodies, leaving each a leaf with a branch in it; pass the side (`"Ok"`/`"Err"`) as a string-literal argument to one shared `closed` leaf | The dispatch/work rule: a function makes one flow decision or does one unit of work, never both — the two functions already did work (the comparison), so adding a branch without extracting it makes each a leaf with a branch nobody wrote a claim for. A literal `"Ok"`/`"Err"` argument fails F3 and F5 (`lid-rs-shape/src/rule.rs:201-212`, `:246-249`), which would keep the dispatcher classified leaf and reopen the same objection one layer down; two named leaves keep every call's arguments to paths (`trace`, `spec`), which is what lets the split satisfy F1 through F6 and become genuine flow. |
| **2026-09-25.** Visibility of the three new leaves | `any_returned` `pub`, marked `#[leaf]`; `closed_ok` and `closed_err` private, unpinned | All three `pub` and `#[leaf]`, for uniformity; all three private | Two claims doc-link `any_returned` directly (`fn@crate::validate::any_returned`), so a private `any_returned` would fail `lib.rs:3`'s `#![deny(rustdoc::private_intra_doc_links)]` — which fires on a `pub` claim's `fn@` link to a private item even under `--document-private-items`, the lint's own message noting the link "resolves only because you passed" that flag — the moment either claim linked it, and `#[leaf]` is what a `pub` leaf needs to answer rule B. No claim links `closed_ok` or `closed_err` by name: each is cited only by `#[implements]` on the has-object pair, whose actor (the claim's own `fn@` link) is `event_driven`/`unwanted`, not the leaf, so neither needs to resolve a doc link and neither is `shape.public` — rule B's own first test (`lid-rs-shape/src/violations.rs:68-75`) is false before its other two terms are asked, regardless of a pin. `event_driven`'s and `unwanted`'s own doc comments name `closed_ok`/`closed_err` in plain code spans rather than intra-doc links, for the same reason a `pub` item may not doc-link a private one. Pinning all three for uniformity was rejected: `validate/mod.rs` already carries nine private fns behind `#[implements]` this way (`line`, `mark`, `decimal`, among others), so a private leaf with no pin is this module's own established pattern, and pinning two leaves no rule reaches would publish a surface nothing needs. |
| **2026-09-25.** When the three new leaves are wired into `event_driven`/`unwanted` | Phase 7, together with implementing the leaves and rewriting the two dispatchers, in one run before its own gate | Wire at Phase 3 over `todo!()` leaves, the panic window named rather than closed; a hand `swap:` commit outside any phase, as the 4(c) change used | `report` → `finding` → `wrong_outcome` → `event_driven` runs for every cited claim of every `#[validates]` test in the workspace (`expand.rs:338`; `mod.rs:722-727`, `:749-760`), and nearly every claim is event-driven with no object — a dispatch wired at Phase 3 over `todo!()` leaves would panic every such validator, in every crate, from Phase 3 to Phase 7, reopening the objection in the row titled "The emission lands after the leaves and before the gate, in a main-session sequence" ("every `#[validates]` test in five crates would panic … for a reason no check can name") one amendment later, and "a red must come from an unimplemented check" would not hold either: the red would come from an absent wiring, not from a check. A hand `swap:` commit answered the 4(c) change's wiring lying outside any phase's path row; here every edit lands in `lid-rs/src/validate/mod.rs`, which Phase 7 may write, so no hand commit is needed. |
| **2026-09-25.** Whether the two negative has-object claims are renamed or narrowed in place | Narrowed in place, same struct names | Rename plus a `#[deprecated]` alias | Today's implementation already satisfies the narrowed sentence — the existing validators' unsatisfied traces return with the wrong value rather than never returning (`mod.rs:1291`, `:1302`) — so a rename's red run would have nothing to prove: `phase-check 5`'s red set is claims whose `struct` line was added since the last `phase 7:` commit, and a renamed struct's existing validator would pass against today's unchanged body, forcing a refusal or a manufactured red. Phase 2 also cannot repoint `mod.rs`'s citations of the old names (`Step::ForcedEdits`, `cargo-lid-rs/src/phase/policy.rs:1489-1493`, `:1673-1675`), which is in no phase's row for a claims-only Phase 2. A narrowing reword that today's implementation already satisfies adds no requirement, so it is not a new claim and the rename discipline has nothing to prove for it. |
| **2026-09-25.** Whether the no-object branch at the dispatcher gets its own claim, or is covered by `any_returned`'s alone | Two new claims, positive only, actor `event_driven`/`unwanted` | No dispatcher-level claim, relying on `any_returned`'s pair alone; a negative dispatcher claim alongside the positive | Every branch is a decision that needs a claim, and `any_returned`'s pair is about `any_returned`, not about which branch `event_driven`/`unwanted` take to reach it — without a claim naming the dispatcher's own no-object arm, a mutant that made `event_driven` always call `closed_ok` would have no claim naming the branch itself to catch it. A negative dispatcher claim would be satisfied by today's *unrewritten* body, which already answers `false` for every empty-object trace, so it could not go red — exactly the kind of claim this workspace already rejects elsewhere; the negative belongs to `any_returned`, whose `todo!()` gives it a real one. |
| **2026-09-25.** Whether promoting `event_driven`/`unwanted` to flow trips rule V (check 18) over their `-> bool` return | No — verified by reading `lid-rs-shape/src/violations.rs:104-153` rather than assumed: `denied_ok_type` tests only the first type argument of a written `Result<...>` return, answering `None` for a bare `bool`, so the deny list is never consulted | Assume it does, and either keep both functions leaf or wrap the return in a project-local alias solely to dodge rule V | Wrapping a return type to escape a check that was never going to fire would be exactly the kind of workaround `CLAUDE.md` forbids, over a problem that does not exist. |
| **2026-09-25.** Whether the no-object rule is one shared leaf or one per pattern | One, `any_returned`, called by both `event_driven` and `unwanted` | Two copies of the same body, `event_driven_returned` and `unwanted_returned` | README states the requirement once — "with no object there is nothing to compare, and one closing without a panic suffices" — for both rows of the same table; it is one fact about outcome presence, not two facts that happen to coincide. Duplicating the body under two names is what "define the set, do not enumerate it" warns against, and it would double check 12's surface for one behaviour. |
| **2026-09-25.** Where each claim is cited once the branch is split three ways | The has-object pair on both `event_driven`/`unwanted` and `closed_ok`/`closed_err`; the two new dispatcher claims on both `event_driven`/`unwanted` and `any_returned`; `any_returned`'s own pair only on `any_returned` | By-containment citation of `any_returned`'s pair on the dispatchers too; citing the dispatcher claims only on `event_driven`/`unwanted`, not on `any_returned` | Check 12 runs only the validators of a *mutated function's own* cited claims. A validator that calls `event_driven`/`unwanted` with a no-object fixture is tagged with the dispatcher claims, not `any_returned`'s — so `any_returned` must carry the dispatcher claims itself, or a mutant in its body (the function that actually answers both dispatchers' no-object arm) would have no validator to re-run and survive uncaught, "a narrow citation narrows the mutant plan." The reverse — `any_returned`'s own pair cited on the dispatchers by containment — is no longer needed once the dispatchers carry a claim of their own for that arm; keeping it would only add citations no validator's tag needs. |
| **2026-09-25.** Whether the `#[leaf]` pin on `event_driven`/`unwanted` is kept or dropped once Phase 7 makes them flow | Dropped | Kept, on the premise that no rule currently reads it as wrong | Verified against `lid-rs-shape/src/violations.rs:93-99`: rule P's predicate is `shape.marked_flow && !shape.flow`, which never reads `#[leaf]` at all, so a stale `#[leaf]` on a function that turns out to be flow trips no rule today. Keeping it anyway would leave a pin asserting the opposite of what the shape pass finds, true only because no check happens to read that mismatch yet. |
| **2026-09-26 (K1).** Whether the emission (`lid-rs-macros/src/expand.rs`) must pass the validator's identity into `capture_around` | No macro edit at all: `report` reads `CARGO_PKG_NAME` and `std::thread::current().name()` from inside `lid-rs` itself, in its own call to `persist` | Widen `capture_around` to pass the citing crate and validator path as arguments | Measured, not assumed, in a scratch crate and a two-member scratch workspace (`rustc 1.97.1`, edition 2021): every `#[test]` fn — nested modules included — runs on a `thread::Builder`-spawned thread named for its own module path and fn name, under both default concurrency and `--test-threads=1`, because `RunStrategy::InProcess`'s `run_test` (`library/test/src/lib.rs:695` in the toolchain's own `rust-src`) spawns one named thread per test regardless of the concurrency setting; and `CARGO_PKG_NAME` is set to the crate actually under test even in a virtual workspace with hyphenated member names, confirmed against a `crate-a`/`crate-b-thing` scratch workspace. Both are read inside `lid_rs::validate::report`'s own call, which runs on that same thread and in that same process after `captured` returns its `Trace` — no new argument, no new expansion, and `capture_around` stays untouched. |
| **2026-09-26 (K1).** Whether `persist` reads its own configuration, is given it through a wiring function, or is given it as plain argument expressions | Plain argument expressions, inline in `report`'s own call: `persist(std::env::var("LID_RS_CAPTURE").ok().as_deref(), std::env::var("CARGO_PKG_NAME").ok().as_deref(), std::thread::current().name(), ..)` | `persist` calling the reads itself; a pair of uncited wiring functions standing between the reads and `persist`, one taking the directory and one the crate/validator identity | The same trap burn-down 3.1 named for `enough_spans` rules out `persist` reading its own environment: a function that reads its own environment cannot be exercised at a hand-built value Phase 5 controls. A wiring-function pair is wrong for a further reason: such functions would hold a branch (an `Option`-combinator chain in one, three sequential fallible reads in the other) that carries no claim and that no case exercises, so three of check 12's own mutants over them would go unassigned to any validator — a finding this workspace's own gate refuses regardless of any ratchet. Folding the three reads into `report`'s own call removes the branch by removing the functions, rather than writing claims and cases for wiring that exists only to be read once. |
| **2026-09-26 (K1).** The trace file's own format | Hand-written JSON, one file per validator, flat under the capture directory, conforming to `lid-rs-pipeline/docs/intent/pipeline.md:223`'s own `target/lid/traces/<validator>.json` row | A new `LID-TRACE` tag, tab-separated, one file per validator under a `<crate>/` subdirectory; a `serde`-derived struct | A tab-separated, per-crate-subdirectory shape diverges from `pipeline.md`'s own line — by tenet 1 that divergence needs a spec revision, not a silent implementation choice, and `pipeline.md` carries the owner's own uncommitted edits, so no landing commit here may revise it to match a different design instead. Conforming to the existing spec removes the divergence outright. A `serde` dependency is refused by tenet 3 without evidence the constrained option fails: hand-written escaping of `"`, `\` and control characters below `U+0020` is three rules plus the default, the same size as the reversed TSV escaper, and `cargo-lid-rs` (K2) already depends on `serde_json` (`Cargo.toml:19`), so K2 writes no unescaper of its own either way. |
| **2026-09-26 (K1).** Which new items are `pub` | `persist` alone, `#[leaf]`-pinned; `escape`, `trace_file_name`, `trace_span_json`, `trace_contents` and `write_trace` stay private | Every new item `pub`, for uniformity with `min_inputs_from`; every new item private, wiring its facts under `report`'s own claims | Measured against `cargo lid-rs shape`: a public, unpinned leaf is a rule-B finding regardless of which item it is, so every public item needs a pin, and each pin adds to the Pinned count without adding to Findings. Minimising the public set is what keeps that Pinned rise to one rather than six. `persist`, not `report`, carries the format claims for the same reason `render` — not `line`, `depth` or `mark` — carries the rendered tree's claims: it is the one item whose written output the claim is about, and the private helpers are cited by containment the same way `closed_ok`/`closed_err` are cited by `event_driven`/`unwanted`'s own claims. |
| **2026-09-26 (K1).** The path layout: one flat file per validator, named for the crate and the validator, rather than a `<crate>/<validator>` tree | Flat, per `pipeline.md:223`: `<capture>/<crate_with_underscores>::<validator>.json`, `::` written literally in the file name | A `<crate>/` subdirectory per crate under test, one file per validator inside it | `pipeline.md:223` names a flat path, not a per-crate tree; removing the subdirectory removes a directory `write_trace` would otherwise have to create beside the capture directory itself. The literal `::` in a file name is a named limit (Deferred 15, 16 and 17, below), not a defect: it is valid on the platforms this workspace's own gate runs on, and the crate-qualified string is exactly what the registry already records for a validation edge, which is what makes it useful to K2's reader without a second name to invent. |
| **2026-09-26 (K1).** The swallowed I/O error | `write_trace` discards the `Result` of both `std::fs::create_dir_all` and `std::fs::write` with `let _ =` | Panic on either error; return a `Result` `persist` propagates; log to stderr | A validator's own assertions are the reason its run should fail, not a capture directory or a disk this module could not write to — the same reading `min_inputs`'s own environment read and `Capture`'s own filter already give an absent or malformed input: fail the thing being tested, not the machinery reading around it. `persist` is `#[leaf]` and returns `()`; propagating a `Result` would make every call site handle an error condition K1's own claims never speak of, and README §6.4 names no failure mode for a validator that could not persist. Silent loss is accepted because the file's own existence — asserted directly by `persist_emits_a_file_named_for_the_crate_and_validator` — is the only promise this amendment makes about it. |
| **2026-09-26 (K1).** `Span` gains two `pub` fields (`file`, `line`) on a struct every one of whose fields is already `pub`, with no `#[non_exhaustive]` | Ship it as a breaking release | Mark `Span` `#[non_exhaustive]`; add a builder or a constructor function in place of the public fields | Grepped: exactly two `Span { .. }` literals exist in the crate today (`mod.rs:306`, `Capture::new_span`; `mod.rs:967`, the test module's own `span()` helper), both updated by this amendment; every other constructor (`closed`, `under`, the new `at`) uses `..span` struct-update syntax and inherits the new fields with no edit. A struct with every field already `pub` and no `#[non_exhaustive]` is exhaustively constructible outside the crate, so adding a field breaks any such external literal — the same breaking-release cost this document's own Decisions table already accepted for a required `Traceable` method, and it is accepted the same way here: the owner is this crate's sole external user, so a version bump is the whole cost, not a design constraint to build around. `#[non_exhaustive]` or a builder would spend a permanent API surface guarding against a cost that is one-time and already paid. |
| **2026-09-26.** What Phase 5's validators assert, after landing once already | Two full span entries in the Format block; the file-content case asserting the document's own comma-separation and no-trailing-comma close, not only substring presence; every one of the seven text values (the validator, both claims arrays, the span name, the file, the outcome, the fields and the findings) exercised, including a Windows-style file and a closed outcome carrying a quote; `escape`'s case also asserting DEL and a C1 control pass through unchanged; the no-capture-directory case asserting absence at both README §7's own default path and directly in the working directory, with any stale file removed first; three spans, `[root, root, child-of-0]`, in the index/parent case; and the positive `persist` case reading its written file back to assert the `"validator"` field | Leave the thirteen validators as Phase 5 first wrote them | A substring-only check on `"spans"` admitted a document with a stray comma or a missing entry separator between spans, since it never read the whole string. Escaping was exercised on only two of the seven text values a real trace file carries (a span's name and one recorded field), leaving the validator, both claims arrays, the file, the outcome and the findings unexercised — a body escaping no backslash, or one that split on a value's own `/` instead of `\`, would still pass. A fallback write straight into the working directory, skipping README §7's own subdirectory, went unobserved: the one existing assertion checked only the default path's absence. |
| **2026-09-27.** The wire contract's parameter field is renamed from `lid.noun.<n>` to `lid.param.<name>`, ahead of anything emitting it | `distinct_inputs` and `render` are rewired to read `lid.param.<name>` now; no span carries the field until a later change (`lid-rs-macros`) adds the bound that calls `Traceable::record` from a span | Wait for the emission to land first, then update the reading side in the same commit; keep reading `lid.noun.*` until the emission changes too | The reading side and the emission are two different crates' Phase 7 seats three commits apart (the same reasoning "The wire contract, spelled once" already gives): writing the grammar and reading it are independent of whether anything produces it yet, the same way this document's own wire contract was written and read against hand-built fixtures for six phases before any span existed at all. Splitting lets `lid-rs` alone gate cleanly, which the emission's own much larger blast radius across every `#[implements]` site in the workspace does not need to hold up. |
| **2026-09-27.** `distinct_inputs`'s two claims are renamed and reworded from nouns to recorded parameter values, as a Phase 8 rename | `TheDistinctInputsRuleIsSatisfiedByDifferingNouns` → `TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters`; `TheDistinctInputsRuleIsNotSatisfiedByRepeatedNouns` → `TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters`; each old name kept as a `#[deprecated]` type alias pointing directly at the new struct, the same shape `lid-rs/src/graph/spec.rs:154-156` already uses | Narrow the existing claims in place, keeping their names, as the 2026-09-25 amendment did for its own has-object pair; drop the old names outright | The 2026-09-25 precedent narrowed rather than renamed because its own body was already correct and a rename would have had no red run to prove. Here the body's own filter string changes too (`"lid.noun."` to `"lid.param."`), so a rename has a real claim to make and a real fixture to redden it against — measured directly (below): a fixture built from `lid.param.*` fields answers unsatisfied against today's unmodified, `lid.noun.`-filtering body, which is a genuine red. Dropping the old names outright is what the rename discipline (README §8) exists to avoid: a citation nobody repointed yet would fail to compile rather than warn. |
| **2026-09-27.** `render` gains one new claim for the recorded-parameters column, cited on both `render` (its actor, for check 20's S2-op) and `line` (where the column is printed, for check 12), rather than folded into an existing claim | `TheRenderedTreeNamesEachSpansRecordedParameters`, a fourth claim on `line` and a third on `render`, following `TheRenderedTreeNamesEachSpansRecordedOutcome`'s own shape exactly | Extend `TheRenderedTreeNamesEachSpansRecordedOutcome`'s own sentence to cover parameters too; no new claim, reasoning that printing a field is not a decision | The outcome and the parameters are two different things a span may or may not carry, each independently falsifiable — a mutant that deleted only the parameter-printing statement would leave the outcome claim's own fixture unaffected and go uncaught if the two shared one claim. Printing a field a span carries is exactly what the existing outcome claim already treats as claim-worthy (a rendering decision worth a sentence, not merely worth prose), so the parameters column gets the same treatment for the same reason. |
| **2026-09-27.** Where the recorded-parameters segment stands in the printed line | Immediately after the span's name, before its claims and its outcome — `line`'s existing `parts` vector gains one more conditional entry, inserted first | At the end of the line, after the outcome and the mark; interleaved with the claims, one parameter beside each claim | README §6.4's own worked block (`README.md:1153`) places the parameter list immediately after the name, in the position `[flow]` will eventually stand beside — a span's parameters describe what it was called with, which precedes both what it decided (its claims) and what it returned (its outcome) in reading order. Interleaving with claims has no join to make one against the other: a span's parameters are properties of the call, not of any one claim it cites. |
| **2026-09-27.** A span with no recorded parameter prints no extra segment at all, rather than an empty one | `parts.extend` over zero-or-one strings, the same shape `span.outcome.iter().map(..)` already uses for the outcome column | Always push a segment, empty when there is nothing to name | Every real span today carries no `lid.param.*` field (nothing emits one until a later change), so `line`'s output for every existing fixture and every real trace must stay byte-identical to what it prints today — an unconditional empty segment would insert a stray `"  "` join between the name and the claims on every line that has none, which is every line that exists right now. |
| **2026-09-27.** Persisted traces (K1) need no change to carry a recorded parameter | Unchanged: `trace_span_json`'s `"fields"` string already walks `Span::fields` generically and `escape` already escapes every character below `U+0020`, the quote and the backslash | Add a parameter-specific branch to `trace_contents`/`trace_span_json`; widen `escape`'s rule table for a new character class | `trace_span_json` (`mod.rs:900-923`) does not read field names against `"lid.noun."`, `"lid.param."`, or any other prefix at all — it walks `span.fields` in full and joins every pair it holds, whatever their names. Measured directly, not assumed: a throwaway program reproducing `escape` and the `SEPARATOR`-join round-tripped a value containing a tab, a newline, a backslash and a quote through `escape`, embedded it in a JSON string literal, decoded it back with a hand-written `\"`/`\\`/`\uXXXX` reader, and split it at the separator, recovering the original bytes exactly. A parameter's recorded value needs no new escape rule the outcome and claims fields do not already share. |

## Open Questions & Future Decisions

### Open

**1. Which item supplies `lid.feature` and `lid.state`.** Check 24's optional
row needs the feature the item stands behind and its state-driven row needs the
state a span observed. Neither is derivable from `ClaimMeta` alone: the claim
says *which* feature is promised, the call says whether it was active. The
emission could read a `#[cfg(feature = …)]` on the cited item — a syntactic pass
over one item's tokens, which the parsing carve-out permits — and a state has no
syntactic source at all. **This does not block Phase 2**, because the two rules
are claims about what the *rule* answers given a trace, not about how the trace
was produced, and Phase 5 validates them against fixtures. It blocks the
cascade, which is four commits later.

**2. Whether the emission carries claims of its own.** Slice 19 gave its macro
half nine of eighteen claims. Here the emission's claims would have no
implementer in `lid-rs/src/validate/` and could only be reddened by a validator
that runs a traced function — which the Phase-5 notes forbid, because the
emission does not exist then. The honest options are: no claims, and the
emission is held by the checks' claims alone; or claims derived at Phase 2 and
reddened only after the cascade, which no phase's red set can express. Stated
here rather than left to Phase 2, which would otherwise guess.

**Settled by what was built: the first, with a correction to the second's
premise.** The emission carries no claims; `observed`, `span_around` and
`capture_around` are held by the checks' claims and by `lid-rs-macros`'s own
Phase 5 red set for the attributes. But "reddened only after the cascade" turned
out to be expressible after all — just not by a phase agent. The two claims over
`Returned` were derived and reddened from the main session after the cascade,
with check 12 standing in for the `todo!()`, and the sequence is written down as
the sixth hand-landing item. What no phase's red set can express is not the
same as what cannot be done.

**3. Whether `#[implements]` on a struct or an enum should say anything at
runtime.** `citation` admits fns, structs and enums, and a span can only wrap a
body. Those citations produce no span, so check 23 warns for every claim whose
only implementer is a type. That is arguably correct — README's answer for
data-implemented claims is check 24's many-inputs rule reached through the
function that reads the data — and arguably a hole. Under the ramp it is a
counted warning rather than a failure, which is the right place for a question
this size.

**4. Whether check 24's ubiquitous rule can be honest before values are
recorded.** It cannot, and the ramp is the answer for now. Stated as an open
question rather than a deferral because the flip to `deny` cannot happen until
it is closed, and the flip is what makes the slice's checks gate anything.

### Deferred

1. **`lid_rs::spawn`.** Cause: it needs an async runtime — crossing onto a
   worker thread a multi-threaded executor may move a task to. Span
   propagation across a single-threaded `.await` chain is delivered
   (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"): a
   citing `async fn`'s own future is instrumented directly, with no
   thread crossing to carry a capture across. `lid_rs::spawn` itself
   stays open, its own slice, once something in the workspace spawns.

2. **The root-keyed global capturing layer (README §6.8).** Cause: same as 1.
   Recorded separately because it is a different piece of machinery, and a
   future reader finding `with_default` here should find the reason rather than
   a divergence from the README.

3. **Narrowed by the `runtime` slice** (`cargo-lid-rs/src/runtime/lld.md`, HLD
   row 24), not closed. Cause, originally: it needs the union of every
   validator's trace and the flow/leaf classification, which is
   `lid-rs-shape`'s — a crate that depends on `lid-rs`, so the edge is
   `error: cyclic package dependency`, spiked at `trace/lld.md:323`. Narrowed
   once already by the trace-persistence amendment: the persisted files item 4
   named are what the union now reads from. Narrowed again, here: the rule, the
   union and the join are now claimed and delivered in
   `cargo-lid-rs/src/runtime/spec.rs` — HLD row 24 is check 25's own row,
   discharging 'check 25 has no owner slice at all.' `lid-rs-site` was told it
   'needs slice 20's captured traces' (`trace/lld.md:322`), which it has had
   since the trace-persistence amendment (item 4, closed) — this slice changes
   nothing about that consequence. What remains deferred: wiring
   `cargo lid-rs runtime` into the phase-7 floor, so an unreached cited flow
   node can eventually fail a gate — the floor's own list and its 600 s
   watchdog budget are `phase`'s to change, not `runtime`'s own.

4. **Persisting traces to `capture = "target/lid/traces"`.** Cause: separated
   from 3 because it is a behaviour and 3 is a check. It is the precondition
   for both check 25 and `lid-rs-site`'s worked examples, and it is a
   filesystem write on every test in the workspace — which is a decision, not a
   detail. **Closed**: `persist`, gated on `LID_RS_CAPTURE`, is what a
   validator's own `report` call does. The `runtime` slice
   (`cargo-lid-rs/src/runtime/lld.md`, HLD row 24) is what sets
   `LID_RS_CAPTURE`, on the child process it spawns, never on a plain
   `cargo test` — an uninstrumented `cargo test` still writes nothing.
   `runtime`'s own end-to-end validator exercises the whole path for real, over
   a fixture crate's own nested `cargo test`, closing what item 14 below asked
   for.

5. **`[workspace.metadata.lid_rs.runtime]` as README §7 writes it.** Cause: the
   settings reader is private to `cargo-lid-rs` and handles only flat keys. This
   is the fourth slice to record it, which is the argument for fixing the reader
   as its own work rather than a fifth deviation.

6. **The `[flow]` marker in the rendered tree.** Cause: it needs
   `lid-rs-shape`'s classification, behind the cycle of item 3. **Narrowed by
   the 2026-09-27 (recorded parameters) amendment**: the `[redacted]` half of
   this item is closed at the code level — the renderer now prints each
   span's recorded parameters exactly as `Traceable::record` wrote them, with
   no special case for a redacted one — though it prints nothing yet on any
   real trace, since no span carries a `lid.param.*` field until a later
   change (below) lands. What remains deferred is the `[flow]` marker alone.

7. **The policy attributes `#[trace(redact)]`, `#[trace(skip)]` and the field
   selection (README §6.5), and wiring `Traceable`'s own `record` method into a
   span.** Cause: vocab's Deferred 1 and Open 1 handed forward. `Traceable` now
   has a provided `record` method and a provided `RECORDED` const — additive,
   landed in the vocab slice's own 2026-09-26 (recording) amendment. The policy
   attributes themselves are `noun_assertion`'s own, delivered by its "Amendment
   2026-09-26 (trace policies)" — no longer blocked on a human's acceptance file.
   **Narrowed by the 2026-09-27 (recorded parameters) amendment**: this slice's
   own reading side is ready — the wire contract, `distinct_inputs` and
   `render` all read `lid.param.<name>` the moment a span carries one. What
   remains open, unnarrowed by that amendment, is exactly what this item
   already named: wiring `Traceable`'s own `record` method into a span, which
   nothing calls yet, since no span-side caller exists for it to be wired
   into — the parameter bound on `#[implements]`, a `lid-rs-macros` change.
   That change's own landing closes this item in full; its closing text is
   given as a landing obligation below, for that change's own Phase 1 to use.
   Closed, 2026-09-27 (the parameter bound): `record_param`
   (`lid-rs/src/lib.rs`) wires `Traceable::record` into a span from every
   `#[implements]`-covered parameter (`lid-rs-macros/src/lld.md`, "Amendment
   2026-09-27 (the parameter bound)").

8. **The flip from `warn` to `deny`.** Cause: it cannot happen until Open
   question 4 is closed — the ubiquitous rule needs recorded inputs, which need
   item 7. It is the change that makes checks 23 and 24 gate, and it is named
   here so that "the checks are shipped" is not read as "the checks are
   enforced".

9. **The `cargo lid-rs validate` command.** Cause: it is `cargo-lid-rs`'s, is
   reserved as `Unbuilt::Slice("slice 20")`, and `cargo-lid-rs` is in no path
   row of this slice. The precedent is that `shape` and `conform` are still
   `Unbuilt` after slices 18 and 19 completed.

10. **The typed outcome and the recorded parameters (README §6.4).** Cause: the
    emission records that a body returned and not what it returned, and records
    no parameters at all. Both need bounds on cited items — `Outcome` on every
    return type, `Traceable` on every parameter — which the workspace's 549
    citation sites do not carry and cannot be given until `derive(Traceable)`
    and `derive(Outcome)` are usable on a consumer's own types. Until then
    `optional`, `state_driven` and `distinct_inputs`, and `event_driven`/
    `unwanted`'s has-object arm, are validated against hand-built traces and
    warn against real ones, which is what the ramp is for. **Amendment
    2026-09-25**: `event_driven`/`unwanted`'s no-object arm is the exception —
    `any_returned` reads only whether `lid.outcome` is present, needs no typed
    bound, and can pass honestly against a real trace today.

11. **The README and HLD reconciliation.** README §6.4's parameter recording,
    §6.5's policy, §6.8's global layer and §7's runtime table all now differ
    from what is built, and HLD row 20 owes the cut, the ramp, and check 25's
    lost home. Cause: no gate step reads README against the code. **One
    documentation commit from the main session after this slice's Phase 7**,
    written against what was built, as slice 17's was.

12. **The `phase` half of burn-down 3.1: `cargo-lid-rs` reading
    `[workspace.metadata.lid_rs.runtime] min_inputs` and passing it as
    `LID_RS_MIN_INPUTS` on `Step::LibTests` and `Step::Regen` — and whether a
    plain, by-hand `cargo test` should also get it (it gets the default, having
    no `cargo-lid-rs` step to set anything).** Cause: the same wall Deferred 5
    names — the nested-key reader is `cargo-lid-rs`'s alone, and this crate
    cannot write to it. Also carries forward the question this reader declines
    to answer: `min_inputs_from` accepts `LID_RS_MIN_INPUTS=0` as written,
    because it validates syntax and not policy, so whether zero is an
    *acceptable configured* minimum is this deferred reader's question, not
    this document's. **It also owes the end-to-end validation this document
    cannot write**: `ubiquitous` passing `min_inputs()` to `enough_spans` is a
    line no test inside `lid-rs` may exercise, since doing so means setting
    `LID_RS_MIN_INPUTS` from a test, which Phase 5's notes forbid. The `phase`
    change validates it from outside instead — a gate run over a fixture crate
    whose one ubiquitous claim is cited by exactly *N* spans, `min_inputs = N`
    set in that fixture's own `Cargo.toml`, observing check 24's printed
    verdict change against what the same fixture reads under the workspace
    default. Without this, the wiring this amendment adds is asserted by
    reasoning alone, which is exactly the gap Phase 5's notes exist to close
    everywhere else in this slice.

13. **The false statement in `spec.rs`'s module doc, "the ramp level is read by
    `#[validates]`."** Cause: nothing reads `LEVEL` anywhere in the tree today
    — confirmed by grep, listed in this amendment's Facts — and no phase since
    Phase 2 wrote that sentence had revisited it. **Closed by the 2026-09-25
    no-object amendment's own Phase 2**, which touches `spec.rs`'s module doc
    for its own reasons (see "Phase 2: claims" below) and corrects this
    sentence in the same pass, rather than waiting for a further change.

14. **`report`'s own reads of `LID_RS_CAPTURE`, `CARGO_PKG_NAME` and the
    running thread's name, and their wiring into `persist`, could not be
    validated end-to-end inside `lid-rs`.** Cause: all three are process-global
    state Phase 5's notes forbid a case from setting — the same reasoning
    burn-down 3.1 already gave for `LID_RS_MIN_INPUTS` (Deferred 12), extended
    here to the two further reads this amendment added. Every one of
    `persist`'s own claims was validated against hand-built plain values passed
    directly, never against what `report`'s own three inline reads actually
    answer under a real `cargo test`. **Closed by `cargo-lid-rs`'s `runtime`
    slice** (HLD row 24): its own end-to-end validator,
    `AMembersDocumentReflectsItsRealCollectingRunsFindings`, is exactly the
    gate run this item asked for — `LID_RS_CAPTURE` set over a fixture crate's
    own nested `cargo test`, reading back a real, persisted trace file at the
    path this amendment's own claims predicted.

15. **A `[lib] name` that differs from its package name breaks the
    `-`-to-`_` join.** Cause: `trace_file_name` maps `crate_name` — which is
    `CARGO_PKG_NAME`, what `report` reads — with `-` mapped to `_`, on the
    assumption that the result matches the registry's own crate-qualified
    path. A crate whose `[lib] name` differs from its package name breaks
    that assumption: the file would be named for the package, not the
    library the registry keys edges by. No crate in this workspace has one
    today.

16. **A literal `::` in a file name is invalid on Windows.**
    Cause: `trace_file_name`'s own separator is a literal `::`, valid on
    the filesystems this workspace's own gate runs — macOS and Linux — but
    not on Windows's, where a contributor's own `cargo test` would fail to
    create the file. This workspace's gate does not run on Windows, so the
    limit is named rather than worked around.

17. **libtest's inline fallback and a `panic = "abort"` build both run a
    test off its own named thread, colliding every trace file in that
    binary.** Cause, measured against the toolchain's own `rust-src`: when
    `thread::Builder::spawn` answers `io::ErrorKind::WouldBlock` — hitting a
    platform's thread limit — `run_test` (`library/test/src/lib.rs:700-704`)
    runs the test closure synchronously on whatever thread called it instead
    of a thread named for the test, and a `panic = "abort"` binary's
    `RunStrategy::SpawnPrimary` (`:395-398`) re-executes the whole test
    binary as a child process per test, whose `run_test_in_spawned_subprocess`
    (`:828-854`, called at `:234`) never names a thread either — both leave
    `std::thread::current().name()` answering the same value for every test
    in that binary, so every validator there would write the same file and
    silently overwrite each other's trace. Named here because the identity
    measurement above spiked the ordinary thread-spawning path only.

## What lands by hand, and in what order

Six things no phase of `lld/validate` may write. Each was checked against
`policy.rs` and against what the phase after it needs.

**1. The `tracing` dependency, in `Cargo.toml` and `lid-rs/Cargo.toml` — before
Phase 3.** The workspace manifest is at the repository root, outside every
crate, so `seat_of` refuses it before any table is consulted
(`policy.rs:109-118`); a member's `Cargo.toml` is in no phase's row either. It
must precede Phase 3 because the skeleton names `tracing::Subscriber` in an item
signature. The line is
`tracing = { version = "0.1", default-features = false, features = ["std"] }`
in `[workspace.dependencies]` and `tracing = { workspace = true }` in
`lid-rs/Cargo.toml`.

**2. `pub mod validate;` in `lid-rs/src/lib.rs`, and `lid-rs/src/validate/mod.rs`
holding `#![doc = include_str!("lld.md")]` and `pub mod spec;` — between Phases
2 and 3.** Phase 2's row is the claims file and `src/spec/mod.rs`
(`policy.rs:455-461`), so it can write the claims and cannot declare them, and
`cargo check --all-targets` passes happily over a file no module compiles — so
**check 13 never reads the claims** and the failure surfaces at Phase 5 as
"nothing registers". Slices 18 (`4b036c7`), 19 (`705ab1b`), 21 (`04f1388`) and
17 (`a2b44b0`) all landed it by hand between Phases 2 and 3, and all four then
had every claim accepted first time.

**3. `pub use tracing;` in `lid-rs/src/lib.rs`'s `__private` — at Phase 3 or 4,
which is in that row.** Not a hand commit, and listed here because it is easy to
miss and its absence is discovered at the worst moment. Four of the five crates
carrying `#[implements]` have no `tracing` dependency, so the expansion must
reach it the way it already reaches `linkme` (`expand.rs:362-363`). If it is
missing, the cascade fails to compile four crates and the fix is in a file
Phases 5 and 7 may not write.

**4. `phase 6:` — the leaves, from the main session, after Phase 5.** There is
no phase-6 agent and the phase-7 agent implements *and* gates in one run, so the
leaves must exist before the cascade or every validator in the workspace panics
inside a `todo!()` subscriber. `3775771 phase 6: leaves for claim` is the
precedent and there is no `commit-msg` hook to refuse the subject.

**5. The emission in `lid-rs-macros/src/expand.rs`, with the version bump to
`0.3.0` — after the leaves, before the gate.** In no phase's path row; slice
19's `da047cd` is the precedent and the wording. The version goes in the same
commit because changing what `#[implements]` expands to is a breaking change to
a published crate that only `cargo package` reports — the trap that cost
`ce0d86f` and `563e7ab` a bump each.

**6. The claims and cases over what the cascade wrote — after the cascade,
before the gate.** The phase agents cannot run them: Phase 5's check reddens
every claim added since the last gate, and by this point every claim of the
slice is implemented, so the agent's own hook would refuse a run that is
correct. They land from the main session as `phase 1:`, `phase 2:`, `phase 3:`
and `phase 5:` in that order — the `phase 3:` commit is the citation alone,
with no `todo!()` under it for the reason above, and it is a containment
citation for the reason below — and their evidence is check 12: the three
survivors
it reported over `Returned::drop` and `Fields::record_debug` are the red, and
the gate re-runs them. This item exists because the cascade is the one place in
the slice where code is written outside a phase, and a hand-written item with a
branch in it is the defect this workspace keeps finding.

## Notes for Phase 5's red set

Thirteen things a red test of this slice gets wrong by default.

1. **Do not write a test that runs a traced function.** The emission does not
   exist during Phase 5, deliberately. Every case builds a `Trace` value by hand
   and hands it to the check. A test that installs a capture and calls something
   is testing the emission, which is not written.

2. **`Capture` is the exception, and its red is real.** It is the one item that
   must be exercised through `tracing`'s API, and it can be: open a span by hand
   inside `dispatcher::with_default`, then assert the captured tree. Real
   subscriber, real spans, not a mock — and red while `Capture`'s methods are
   `todo!()`.

   **Three of its claims need more than a `span!`.** `register_callsite` takes
   a `&'static Metadata<'static>`, which the `span!` macros never hand to a
   test, so the interest claim needs a `static impl tracing::Callsite` and a
   `Metadata::new` beside the `Trace` helper of note 6 — still real `tracing`
   API and still not a mock, but a second fixture shape. The claim that a
   field recorded after creation reaches its span needs `field::Empty` reserved
   at creation and a later `Span::record`, which is the mechanism the spike
   confirmed and the one the emission depends on. And the 2026-09-26 (K1)
   amendment's own claim that a span opened from metadata with no file or line
   records an empty file and line `0` needs a span built directly from that
   same static `Metadata` (`LID_META`, below) rather than through `span!`,
   since `span!`'s own expansion always supplies `file!()`/`line!()` and could
   never reach the arm the claim is about.

3. **Do not cite a claim on `TARGET`, `MIN_INPUTS`, `LEVEL` or `SPAN_LEVEL`.** A
   const cannot be skeletonised — `const TARGET: &str = todo!();` does not
   compile — so any test of one is green from Phase 3 and `red_verdict` refuses
   it (`phase/mod.rs:912-919`). This is the rule vocab stated for
   `Traceable::NOUN` and slice 21 for `DOCUMENT`: a claim whose only implementer
   is data is cited on the function that reads it. Here that function is
   `wrong_outcome` or the rule that uses the constant.

4. **The red set is about eighteen validators, not eight.** Phase 2 derived
   forty-three claims, and most rules carry two — one per direction, so that a
   rule inverted is falsifiable and check 12 has no free survivor. Roughly:
   sixteen for check 24's seven rules, six for its dispatch, two for check 23,
   thirteen for `Capture` and `captured`, six for `render`. One validator may
   carry both of a rule's claims, because check 14 admits a name matching any
   one cited claim — so plan around eighteen tests rather than one per claim,
   and never around one per leaf. A single test over one pattern leaves the
   other six rules with a `todo!()` nothing reaches.

5. **Assert the rendered tree exactly**, against the format this slice
   produces — which differs from README §6.4's worked block in four ways, all
   deliberate and all recorded: no `[flow]` marker (Deferred 6), a
   recorded-parameters column that prints exactly what a span's `lid.param.*`
   fields hold and nothing where there are none — which is every span in every
   fixture and every real trace today, since nothing emits the field yet (the
   2026-09-27 amendment) — one `├─` branch for every span rather than `└─` for
   a last sibling, and the `✓ promised` mark beside the claim it is about
   rather than at the end of the line. Do not paste README's block. `render`
   returns a `String`, so check 12 substitutes `""` for its body and a
   non-empty assertion is a free survivor.

6. **A `Trace` built by hand must come from a helper the tests share.** Eight
   leaves' worth of cases each constructing spans inline is eight chances for
   the fixture to disagree with itself. Slice 19's `entry(...)` and slice 21's
   section builders are the precedent.

7. **The rules take `&SpecMeta`, so a fixture needs one.** `SpecMeta` is a
   `&'static str` name, a file, a line and a `ClaimMeta` whose own fields are
   all `&'static str` and `&'static [&'static str]` (`registry/mod.rs:6-22`,
   `claim/mod.rs:57-78`), so a `const` fixture is possible and is preferable to
   reaching into `SPECS` for a real claim — a real claim's `pattern` is whatever
   its sentence said, and a fixture that depends on another slice's prose breaks
   when that prose is edited. Give the fixtures distinct `name`s: the whole
   point of `SpecMeta` over `ClaimMeta` is that a rule selects its spans by
   name, and two fixtures sharing one name test nothing.

8. **`captured` catches an unwind, so its own reds are two-sided.** One case for
   a body that returns and one for a body that panics — the second is what
   proves the trace survives, and it is the only case that can produce a span
   with no `lid.outcome` without hand-building one.

9. **Claim names beginning with `A` may re-bless a fixture that has nothing to
   do with this slice.** `lid-rs/tests/ui/fail/not_a_spec.stderr` pins rustc's
   alphabetically-truncated eight-name list of `Spec` implementors, whose eighth
   entry today is `ACrateRootClaimsSliceIsEmpty`. A new `lid-rs` claim sorting
   before it displaces a name and fails that fixture at Phase 7. It is
   re-blessed with `TRYBUILD=overwrite`, never hand-edited; slice 21 did exactly
   this at `2c9c59d`, and slice 17 escaped it only because its `A`-initial
   claims sorted after.

10. **A field case that only ever passes a `&str` leaves half of `Fields`
    untested.** `tracing` routes a string field to `Visit::record_str` and
    everything else to `Visit::record_debug`, and the two are separate bodies
    here because a `Debug` rendering of a string quotes it — which would split
    `lid.claims` into a first claim carrying a quote and a last one carrying
    another. A case asserting a span carries the fields it was opened with must
    pass one of each; passing two strings asserts one body twice.

11. **`min_inputs_from`'s cases never touch `LID_RS_MIN_INPUTS`, and no case
    may call `std::env::set_var` or `remove_var` to arrange one.** Both are
    `unsafe fn` under this workspace's edition 2024 and race every other test in
    the binary regardless of that. Every case is written against
    `min_inputs_from`'s `Option<&str>` parameter directly — `None`,
    `Some("16")`, `Some("not a number")` — which is what makes the malformed
    case's panic assertable with `#[should_panic]` or `catch_unwind` rather than
    fragile to test order. `min_inputs` itself carries no claim (amendment
    2026-09-23) and gets no case of its own for the same reason `citing` and
    `depth` do not.

12. **`enough_spans`'s two claims must be exercised at a minimum other than
    `MIN_INPUTS`, not only at it** (amendment 2026-09-23). A case built only
    from `ubiquitous_spans(MIN_INPUTS)` and `ubiquitous_spans(MIN_INPUTS - 1)`
    against the parameter's default value proves nothing about the parameter —
    a `todo!()`'d body that read a captured constant instead of `minimum` would
    pass the same two assertions. At least one case calls `enough_spans` with a
    small literal minimum (3, in this document's own working example): a trace
    with exactly three citing spans satisfies it, one with two does not. This is
    the fixture this document's earlier draft was missing, and the reason the
    claims were restated over "the minimum it is given" rather than left naming
    a configured value no test varied. `ubiquitous` passing `min_inputs()`
    through is not this slice's to redden — see the Behaviour section's note
    and Deferred 12.

13. **`persist`'s cases never touch `LID_RS_CAPTURE`, `CARGO_PKG_NAME`, or the
    running thread's name, and no case may call `std::env::set_var`,
    `remove_var`, or name a thread to arrange one** (2026-09-26 amendment).
    The same reasoning note 11 already gives for `LID_RS_MIN_INPUTS`, extended
    to the two further reads `report`'s own call to `persist` adds: every
    case is written against `persist`'s `Option<&str>` parameters directly, a
    hand-built value in both their `Some` and `None` forms, never against
    what `std::env::var`, `std::env::var("CARGO_PKG_NAME")` or
    `std::thread::current().name()` actually answer under a real
    `cargo test`. There is no wiring function standing between the reads and
    `persist` to give a case of its own to or to leave uncovered — the reads
    are argument expressions inside `report`'s one call, covered by
    Deferred 14 rather than by a case here.

## Burn-down: the shape ramp's fourteen rule-B findings

**Amendment 2026-09-23, shape ramp burn-down.** `lid-rs/docs/intent/shape.md`
reports twenty-one findings for this slice. Fourteen are rule B (check 16,
"Opaque public surface"): `captured`, `distinct_inputs`, `enough_spans`,
`event_driven`, `min_inputs`, `no_panics`, `Returned::of`, `optional`,
`render`, `report`, `state_driven`, `ubiquitous`, `unwanted` and
`wrong_outcome`, all in `lid-rs/src/validate/mod.rs`. The other seven are
**out of scope for this amendment**: three are rule A (`finding`, `take` and
`wrong_outcome` again, each "routing among N kinds as a leaf under F2") and
need the dispatcher restructured under the dispatch/work rule, not a pin;
four are rule V (`cited_claims`, `min_inputs_from`, `record_str`,
`ubiquitous_spans`, each a denied `&str` spacing) and need Stage 4's noun
types before they can be reworded at all. (`validate::render` is this
slice's own renderer, distinct from `crate::trace::render` — the two share a
name across crates and nothing else.)

**PO ruling, per function.** Thirteen of the fourteen stay `pub` and get a
bare `#[leaf]`, each because a claim in `lid-rs/src/validate/spec.rs`
doc-links it, because something outside this module calls it, or both. The
fourteenth, `min_inputs`, has neither: no claim's doc comment names it and no
code outside `lid-rs/src/validate/mod.rs` calls it, so it becomes private
instead — the first function this workspace's shape ramp has answered by
narrowing, rather than pinning.

| Function | Ruling | Evidence |
|---|---|---|
| `captured` | stays `pub`, `#[leaf]` | Doc-linked `spec.rs:8,227,233,239`. Also called directly from `lid-rs-macros/src/expand.rs:334` (`::lid_rs::validate::captured(\|\| #body)`, `#[validates]`'s expansion) and from a generated fixture, `cargo-lid-rs/src/phase/mod.rs:3624`. |
| `distinct_inputs` | stays `pub`, `#[leaf]` | Doc-linked `spec.rs:381,390,408,414`. |
| `enough_spans` | stays `pub`, `#[leaf]` | Doc-linked `spec.rs:60,380,389,396,402`. |
| `event_driven` | stays `pub`; **superseded 2026-09-25** — `#[leaf]` is dropped, not kept, because the no-object amendment below turns it into a two-arm dispatch that satisfies F1 through F6 on its own, so it is flow and rule B no longer reaches it at all | Doc-linked `spec.rs:28,265,316,323`; the amendment adds more. |
| `min_inputs` | **becomes private** (`pub` dropped) | No doc link in `spec.rs` (only `min_inputs_from` is linked, e.g. `spec.rs:58,434-446`). `grep -rn 'validate::min_inputs\b\|min_inputs()' --include='*.rs'` outside `mod.rs` finds only comments in `cargo-lid-rs/src/phase/mod.rs:3637,3642`, never a call; `cargo-lid-rs` sets `LID_RS_MIN_INPUTS` and lets `min_inputs_from` read it, it never calls `min_inputs` itself. The function's own doc already says so: "Wiring only, and carries no claim" (`mod.rs:93-94`). Its one caller is `ubiquitous` (`mod.rs:510`), inside the same module. README's own uses of the word `min_inputs` (`README.md:928,936,1251,1944`) name the *configuration key*, never `lid_rs::validate::min_inputs` the function. |
| `no_panics` | stays `pub`, `#[leaf]` | Doc-linked `spec.rs:382,391,420,426`. |
| `Returned::of` | stays `pub`, `#[leaf]` | Not doc-linked from `spec.rs`, but called directly from the emission: `lid-rs-macros/src/expand.rs:319`, `::lid_rs::validate::Returned::of(&__lid_span)`. |
| `optional` | stays `pub`, `#[leaf]` | Doc-linked `spec.rs:283,348,355`. |
| `render` | stays `pub`, `#[leaf]` | Doc-linked `spec.rs:12,454,460,467,473,479,487,521`. |
| `report` | stays `pub`, `#[leaf]` | Doc-linked `spec.rs:495,497,504,511,519,525`. Also called directly from `lid-rs-macros/src/expand.rs:335` (`#[validates]`'s expansion) and from the same generated fixture, `cargo-lid-rs/src/phase/mod.rs:3626`. |
| `state_driven` | stays `pub`, `#[leaf]` | Doc-linked `spec.rs:292,364,370`. |
| `ubiquitous` | stays `pub`, `#[leaf]` | Doc-linked `spec.rs:80,301,378,387`. |
| `unwanted` | stays `pub`; **superseded 2026-09-25** — `#[leaf]` is dropped, not kept, for the same reason `event_driven`'s row gives | Doc-linked `spec.rs:274,332,339`; the amendment adds more. |
| `wrong_outcome` | stays `pub`, `#[leaf]` | Doc-linked heavily, `spec.rs:10,31,35,73,89,261-306,481-514`. Its separate rule-A finding (the dispatch itself) is the out-of-scope restructuring named above; the leaf mark answers rule B only, which fires on the same function independently. |

Every `README.md` and `book/src/` search for `lid_rs::validate::<name>` came
back empty for all fourteen names: nothing in this workspace's own README or
book documents any of these as a copy-paste public-API example, so no
function's ruling rests on that kind of evidence.

**Making `min_inputs` private forced one prose fix, not a design change.**
Two doc comments elsewhere in the same module linked it with intra-doc
syntax — `` /// [`min_inputs`] is the one line that reads it. `` on
`min_inputs_from` (`mod.rs:60`) and `` /// came from; [`ubiquitous`] hands it
[`min_inputs`]. `` on `enough_spans` (`mod.rs:525`) — and a public item's doc
linking a private one is `rustdoc::private_intra_doc_links`, confirmed by
building with the change applied (below). Neither link is a claim's citation
in `spec.rs`; both are ordinary prose inside `mod.rs` naming a sibling
function, so both were rewritten from `` [`min_inputs`] `` to plain
`` `min_inputs` `` — inert code text, not a link, and not a suppression of
the lint. No claim, citation or Shape row is touched by this rewrite.

**Rejected: a rule-B carve-out for a cited item.** Rule B's own document
states the rule with no such carve-out, and the mark this fix needs already
exists (`pub use ::lid_rs_macros::{flow, leaf};`, `lid-rs/src/lib.rs:57`), so
there is nothing left to build to avoid it — the same rejection the graph,
trace and vocab burn-downs already recorded.

**Rejected: pinning everything, including `min_inputs`.** Unlike the graph
and trace burn-downs, this one has a live case to reject: `min_inputs` could
have been left `pub` and marked `#[leaf]` like the other thirteen, avoiding
any signature change at all. It is rejected because nothing needs it —
pinning a function nothing outside the module calls and no claim cites would
publish a surface nothing needs, which is exactly what the PO ruling above
asks the pin to answer honestly rather than paper over. The other thirteen
each survive the same check on their own evidence, so nothing among them is
pinned merely to make the count reach zero either.

**Rejected: making a linked or externally-used function private.** Not
available for any of the other thirteen: each is cited by a doc link from
`spec.rs`, called from `lid-rs-macros`'s expansion, called from a generated
fixture in `cargo-lid-rs`, or more than one of those at once, and a private
item behind any of those either fails `lid-rs`'s own
`#![deny(rustdoc::private_intra_doc_links)]` (`lib.rs:3`) or is a straight
`E0603` compile error in a downstream crate. There is no function among the
thirteen for which this alternative was live.

**The validate LLD's own Shape table states no visibility, so no row
breaks.** Every row below writes the fully-qualified path form,
`` `lid_rs::validate::min_inputs` `` and the like, for public and private
items alike — `min_inputs`, `citing`, `finding`, `line`, `depth` and `mark`
are already written that way today, before this amendment touches any
signature. `ShapeAgrees` (`cargo-lid-rs/src/lld_review/mod.rs:994`) confirms
this is moot regardless: it compares a row's `Fragment` against a `Signature`
read by `lid_rs_shape::signatures` (`lid-rs-shape/src/lib.rs:267`), and
`Signature` (`lid-rs-shape/src/lib.rs:82-97`) carries `file`, `function`,
`parameters`, `returns` and `owner` — no visibility field at all. Dropping
`pub` from `min_inputs` changes no row's agreement, and adding `#[leaf]` to
the other thirteen changes none either, since `#[leaf]` is an attribute, not
a signature token. No row in this document's own Shape table is affected by
this amendment.

**Verified before writing this document.** `use lid_rs::implements;` became
`use lid_rs::{implements, leaf};` in `lid-rs/src/validate/mod.rs`, `#[leaf]`
was added directly below each of the thirteen functions' `#[implements(...)]`
attribute (directly above `pub const fn of` for `Returned::of`, which carries
none) and above each `pub fn`, `pub fn min_inputs() -> usize` lost its `pub`,
and the two intra-doc links above were rewritten to plain code text.
`cargo check -q --all-targets` exited 0. `cargo clippy -q --all-targets -- -D
warnings` exited 0. `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo
doc -q --no-deps --document-private-items -p lid-rs` exited 0 throughout;
before the two links were rewritten its stderr carried exactly two
`private_intra_doc_links` warnings, both naming `min_inputs`
(`mod.rs:60`, `mod.rs:525`); after the rewrite stderr was empty. `cargo test
-q -p lid-rs --lib` reported `117 passed; 1 failed`,
`intent_graph::trace_document_is_fresh`, panicking that `docs/intent/trace.md`
differs at line 189 — expected and not a defect in the ruling: the thirteen
inserted `#[leaf]` lines shift every `#[implements]` citation recorded after
them, which is exactly what `cargo test --lib -- --ignored regen` exists to
repair; running it regenerated `trace.md` and a second `cargo test -q -p
lid-rs --lib` then reported `118 passed; 0 failed; 1 ignored` — the same
window "Gate is red between Phases 3 and 5" already names, closed by Phase
7's regen step, not by this document. `cargo run -q -p cargo-lid-rs --
shape` exited 0 and rewrote `lid-rs/docs/intent/shape.md` to read `| validate
| warn | 7 |` (was `| validate | warn | 21 |`) with `| validate | 13 |` in
the Pinned table, and a fresh `cargo run -q -p cargo-lid-rs -- shape 2>&1 |
grep 'src/validate/'` printed only the three out-of-scope rule-A lines and
the four out-of-scope rule-V lines — no rule-B finding left under this
slice's path. All three files (`mod.rs`, `trace.md`, `shape.md`) were then
restored with `git checkout --`.

**No claim changes, no behaviour change.** Every function's body, citations
and claims are unchanged; the mark changes no verdict
(`lid-rs-shape/src/lib.rs:210`). `min_inputs`'s only change is its
visibility keyword — its body, its one call site and the claim-free status
its own doc already stated are all unchanged. The Shape table below is
unchanged by this amendment, for the reason given above.

**A reference in this document's own Decisions table is corrected, not left
stale.** The Decisions & Alternatives row for burn-down 3.1
(`` `min_inputs` is read at call time from `LID_RS_MIN_INPUTS`... ``) spells
`` `pub fn min_inputs() -> usize` `` in its "Chosen" cell. That cell is
corrected below, in the table itself and not only here, to read `` `fn
min_inputs() -> usize` `` — the governing table, not only surrounding prose,
is what a later reader checks first.

**Phases.** 1 (this amendment) → 7 (add the thirteen `#[leaf]` marks and the
import, drop `pub` from `min_inputs`, rewrite the two intra-doc links, run
the gate including the regen step, commit; no Phase 2 claim edits, no Phase 3
skeleton, no Phase 5 red set).

**This slice cannot flip to `deny` while it does.** `validate`'s three rule-A
and four rule-V findings survive this amendment untouched — they need the
dispatcher restructuring and Stage 4's noun types named above, both later
work. `validate` stays under the workspace's `warn` default in
`[workspace.metadata.lid_rs.shape.slices]` (it is not listed there today)
until those findings clear too.

## Amendment 2026-09-25 (no-object)

README's check-24 table has always read, for the event-driven and unwanted
rows, "with no object there is nothing to compare, and one closing without a
panic suffices" (`README.md:923-926`). The code never implemented that half:
`event_driven` and `unwanted` (`mod.rs:453-456`, `:465-468`) unconditionally
build `format!("Ok({})", spec.claim.object)` / `format!("Err({})", ...)` and
test a citing span's outcome against it, so a reached event-driven or
unwanted claim with an empty `ClaimMeta::object` is reported as a check-24
finding it should not be. This amendment closes that gap alone. The
fail/refuse half of the same table row ("`Err(<object variant>)` for a
failure verb"), recording real outcome values, and the `warn`-to-`deny` flip
are untouched — see "Not in this change" below.

### The design

Two things change, and they land on different phases: three new leaves at
Phase 3, wired into `event_driven`/`unwanted` only at Phase 7 (the Decisions
row for this choice gives the panic this avoids).

**Three new leaves**, beside `event_driven` and `unwanted` in the check-24
section of `mod.rs`. Only `any_returned` is `pub` and marked `#[leaf]`:
`spec.rs` doc-links it directly from two claims (`fn@crate::validate::any_returned`)
— one of fifteen distinct `fn@crate::validate::…` targets in `spec.rs` once
this amendment lands, up from fourteen today (grepped for
`fn@crate::validate::` across `spec.rs`) — and `lib.rs:3`'s
`#![deny(rustdoc::private_intra_doc_links)]` fires on a `pub` claim's `fn@`
link to a private item even under `--document-private-items` — the lint's own
message says the link "resolves only because you passed" that flag — so a
private `any_returned` would fail the gate's doc step the moment either claim
linked it, and `#[leaf]` is what a `pub` leaf needs to answer rule B (below).
`closed_ok` and `closed_err` are private, with no pin: no claim links either
of them by name — each is cited only by `#[implements]` on the has-object
pair, whose actor (the claim's own `fn@` link) is `event_driven`/`unwanted`,
not the leaf — so neither needs to resolve a doc link and neither is
`shape.public`, rule B's own first test. `event_driven`'s and `unwanted`'s own
doc comments below name `closed_ok`/`closed_err` in plain code spans rather
than intra-doc links, for the same reason a `pub` item may not doc-link a
private one. `validate/mod.rs` already carries nine private fns behind
`#[implements]` this way (`line`, `mark`, `decimal`, among others), so a
private leaf with no pin is this module's existing pattern, not a new one:

```rust,ignore
/// Whether a span citing the claim recorded an outcome — closed without a
/// panic, whatever it closed as. The rule for a claim with no object, shared
/// by the event-driven and unwanted patterns because README states the same
/// requirement for both.
#[leaf]
pub fn any_returned(trace: &Trace, spec: &SpecMeta) -> bool {
    citing(trace, spec).iter().any(|span| span.outcome.is_some())
}

/// Whether a citing span closed `Ok` of the claim's object — `event_driven`'s
/// whole body before Phase 7 moves it here so `event_driven` can become a
/// two-arm dispatch. Private: no claim links `closed_ok` by name.
fn closed_ok(trace: &Trace, spec: &SpecMeta) -> bool {
    let closes = format!("Ok({})", spec.claim.object);
    citing(trace, spec).iter().any(|span| span.outcome.as_deref() == Some(closes.as_str()))
}

/// Whether a citing span closed `Err` of the claim's object — `unwanted`'s
/// whole body before Phase 7, for the same reason. Private for the same
/// reason too.
fn closed_err(trace: &Trace, spec: &SpecMeta) -> bool {
    let closes = format!("Err({})", spec.claim.object);
    citing(trace, spec).iter().any(|span| span.outcome.as_deref() == Some(closes.as_str()))
}
```

**`event_driven` and `unwanted` keep today's bodies through Phase 3, Phase 4
and Phase 5.** Nothing calls the three leaves above until Phase 7: the two
functions still build `format!("Ok({})"/"Err({})", spec.claim.object)` and
compare it against a citing span's outcome, exactly as they do today,
whatever the object. Phase 7 rewrites both into one decision each, in the
same run that implements the three leaves and before its own gate:

```rust,ignore
pub fn event_driven(trace: &Trace, spec: &SpecMeta) -> bool {
    if spec.claim.object.is_empty() { any_returned(trace, spec) } else { closed_ok(trace, spec) }
}

pub fn unwanted(trace: &Trace, spec: &SpecMeta) -> bool {
    if spec.claim.object.is_empty() { any_returned(trace, spec) } else { closed_err(trace, spec) }
}
```

The block above shows the body only. Both functions keep their `pub fn` and
their existing three-claim `#[implements]` lists (the has-object pair plus the
new dispatcher claim, added at Phase 3), and keep their doc comments —
`missing_docs` is deny — rewritten to describe the dispatch rather than the
single comparison, naming `any_returned`, `closed_ok` and `closed_err` in
plain code spans, not intra-doc links, since a `pub` item's doc may not link a
private one. Both drop `#[leaf]` once this lands, and are then
flow, checked against `lid-rs-shape/src/rule.rs`'s F1 through F6 by reading
the source: the body is one statement, a two-way `if` (`is_decision_structure`,
`rule.rs:33-39`, admits it as F2's one decision structure); each arm is a
block holding exactly one call (`arms_are_single_calls`, `rule.rs:96-106`);
the condition `spec.claim.object.is_empty()` is a zero-argument method call on
a field-access chain, which contributes no call of its own needing an
argument F3 would deny (`is_admitted_argument`, `rule.rs:201-212`, is never
reached because `is_empty` passes no arguments); each arm's argument list is
`trace, spec`, two paths (`is_admitted_argument` again); neither arm holds a
closure or a bare block (F4, `rule.rs:220-230`); no literal appears anywhere
in the body (F5, `rule.rs:246-249`); and no macro is invoked (F6).

The three new leaves fail F3 first, not F4: the closure passed to
`.iter().any(...)` is the argument `is_admitted_argument` (`rule.rs:201-212`)
denies — it admits a path, a field access, a reference, or a no-argument
accessor chain, and a closure is none of those — so all three are leaves for
that reason before any other rule is asked.

### Rule V does not fire on the new flow functions

The design must not raise `validate`'s ratcheted shape-findings count, nor its
separate conformance count (below). `event_driven` and `unwanted` becoming
flow at Phase 7 puts their signatures in front of rule V (check 18) for the
first time. Before that they were leaf under F1 through F6 on their own
bodies' shape alone — an admitted `let` plus a tail method call, no decision
structure — which is what kept them out of rule V's reach; the `#[leaf]` pin
they carried was rule B's escape and changes no verdict
(`lid-rs-shape/src/lib.rs:210`), not the reason rule V could not see them.
Read against the rule's own implementation rather than assumed: `rule_v`
calls `denied_parameters` (`violations.rs:127-134`) and `denied_ok_type`
(`:142-146`). `denied_parameters` tests each parameter's written name against
the deny list `String`, `&str`, `bool`, the integer and float types, and
`char` (`is_denied_name` and `DENIED`, `:211-225`); `&Trace` and `&SpecMeta`
are neither, so neither parameter is denied. `denied_ok_type` calls `ok_type`
(`:151-154`), which answers `None` unless the written return, trimmed, is of
the form `Result<...>`; `event_driven` and `unwanted` are written `-> bool`,
so `ok_type` never runs the deny-list test at all — a bare `bool` return is
not examined by rule V, only the `Ok` type of a `Result` return is. So
neither function's promotion to flow adds a finding: `-> bool` does not by
itself trip rule V, because rule V never looks at a return that is not
written as `Result<...>`.

Rule A does not fire either, since it is conditioned on `!shape.flow`
(`violations.rs:44-54`) and both functions are now flow. Rule B does not fire
on `event_driven`/`unwanted` for the same reason (`violations.rs:68-75`). Rule
P is unaffected by dropping their `#[leaf]`: it reads `#[flow]` pins, never
`#[leaf]` ones (`violations.rs:93-99`), so a stale `#[leaf]` on a function
that turns out to be flow would trip no rule either way. The pin is dropped
anyway, because leaving it would misdescribe a function that now genuinely
routes, and because a public flow function needs no rule-B escape in the
first place.

The three new leaves are not pinned alike, once their visibility settles:
`any_returned` is `pub` (the doc-link constraint above), which puts it in
front of rule B — "an unmarked public leaf in a slice `mod.rs` is a finding"
— and it carries `#[leaf]`, rule B's escape
(`APublicLeafMarkedLeafIsNoFindingUnderRuleB`, `violations.rs:59-70`), so it
is no finding. `closed_ok` and `closed_err` are private, so rule B's own first
term, `shape.public`, is false for both before its other two terms are asked
(`rule_b`, `violations.rs:68-75`) — they need no pin at all. None of the three
holds a decision structure, so rule A does not reach any of them either — rule
A tests no visibility (`rule_a`, `violations.rs:44-51`), only
`!shape.flow && shape.dispatch_arity >= dispatch_arms`, and F3 already made
every one of the three a leaf with no dispatch arity to speak of. Net effect
on `lid-rs/docs/intent/shape.md`'s `validate` row, read after Phase 7: the
Findings count (7, all three rule-A and four rule-V, both already out of
scope) is unchanged; the Pinned count for the slice falls from 13 to 12 — −2
for `event_driven`/`unwanted` losing their pin, +1 for `any_returned`, the
only one of the three that needs one. `Step::ShapeCounts` reads only the
findings table (`cargo-lid-rs/src/shape_report/lld.md:666`), so the Pinned
table's fall is reported, not ratcheted, and does not block the gate.

**The conformance ratchet is a separate gate step and a separate count.**
`Step::ConformCounts` (landed `c39b5b5`) refuses any per-slice rise in
`docs/intent/conformance.md`; `validate`'s count stays at 9
(`conformance.md:14`). The two new dispatcher claims (Citations, below) add
none: their actor, `event_driven`/`unwanted`, cites each (S2-op), and
`SpecMeta`, the subject (`subject()` takes the clause's first unmarked link,
`lid-rs-macros/src/claim/mod.rs:611`), is among that actor's parameters
alongside `Trace` (S2-noun) — the same reading every other rule in this slice
already satisfies.

### Claims

Two of the four existing claims survive unchanged, because they stay true
regardless of whether the claim carries an object: a span that closed `Ok` of
the claim's object always satisfies `event_driven`, and one that closed `Err`
of it always satisfies `unwanted`.

```rust,ignore
/// When [`event_driven`](fn@crate::validate::event_driven) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim closed
/// `Ok` of the claim's [`object`](crate::claim::ClaimMeta::object), it shall
/// be satisfied.
#[derive(Spec)]
pub struct TheEventDrivenRuleIsSatisfiedByAnOkOutcome;   // unchanged

/// When [`unwanted`](fn@crate::validate::unwanted) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim closed
/// `Err` of the claim's [`object`](crate::claim::ClaimMeta::object), it shall
/// be satisfied.
#[derive(Spec)]
pub struct TheUnwantedRuleIsSatisfiedByAnErrOutcome;   // unchanged
```

The two negative claims are false the moment an object can be empty — a
trace where no span closed `Ok`/`Err` of the object no longer means
`event_driven`/`unwanted` is unsatisfied, when the object is empty and some
span returned. Neither is renamed: each keeps its struct name and only its
doc text narrows to a claim that carries an object. The narrowed sentence is
already what today's implementation satisfies — its own validator's
unsatisfied trace returns the wrong value rather than never returning
(`mod.rs:1291`, `:1302`) — so the struct line is not new and `phase-check 5`
does not expect either to go red:

```rust,ignore
/// When [`event_driven`](fn@crate::validate::event_driven) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) whose claim carries an object, and
/// a [`Trace`](crate::validate::Trace) in which no span citing the claim
/// closed `Ok` of that object, it shall not be satisfied.
#[derive(Spec)]
pub struct TheEventDrivenRuleIsNotSatisfiedWithoutAnOkOutcome;   // doc text narrowed, name unchanged

/// When [`unwanted`](fn@crate::validate::unwanted) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) whose claim carries an object, and
/// a [`Trace`](crate::validate::Trace) in which no span citing the claim
/// closed `Err` of that object, it shall not be satisfied.
#[derive(Spec)]
pub struct TheUnwantedRuleIsNotSatisfiedWithoutAnErrOutcome;   // doc text narrowed, name unchanged
```

Two new claims name the branch the old four never named — the decision that a
claim with no object compares nothing and asks only whether a citing span
returned. One pair, not two, because the rule is the same sentence for both
patterns (README states it once and applies it to both rows), and "define
the set, do not enumerate it" is this workspace's own standing lesson against
writing the same fact twice under two names:

```rust,ignore
/// When [`any_returned`](fn@crate::validate::any_returned) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim
/// recorded an outcome, it shall be satisfied.
#[derive(Spec)]
pub struct AnyReturnedIsSatisfiedByACitingSpanThatReturned;

/// When [`any_returned`](fn@crate::validate::any_returned) is given a
/// [`Trace`](crate::validate::Trace) in which no span citing the claim
/// recorded an outcome, it shall not be satisfied.
#[derive(Spec)]
pub struct AnyReturnedIsNotSatisfiedWithoutACitingSpanThatReturned;
```

Two more new claims name the dispatchers' own no-object arm — the decision
that `event_driven`/`unwanted` take to reach `any_returned` at all, distinct
from what `any_returned` answers once reached. Positive only: a negative
dispatcher claim would be satisfied by today's *unrewritten* body, which
already answers `false` for every empty-object trace, so it could never go
red — the negative belongs to `any_returned`, whose `todo!()` gives it a real
one:

```rust,ignore
/// When [`event_driven`](fn@crate::validate::event_driven) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) whose claim carries no object, and
/// a [`Trace`](crate::validate::Trace) in which a span citing the claim
/// recorded an outcome, it shall be satisfied.
#[derive(Spec)]
pub struct TheEventDrivenRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan;

/// When [`unwanted`](fn@crate::validate::unwanted) is given a
/// [`SpecMeta`](crate::registry::SpecMeta) whose claim carries no object, and
/// a [`Trace`](crate::validate::Trace) in which a span citing the claim
/// recorded an outcome, it shall be satisfied.
#[derive(Spec)]
pub struct TheUnwantedRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan;
```

### Citations

Check 12 runs only the validators of a *mutated function's own* cited claims,
so a leaf and every dispatcher that can reach it through a mutation both need
the claim on their own `#[implements]` list — a narrow citation narrows the
mutant plan, this workspace's own lesson:

- `closed_ok` carries `TheEventDrivenRuleIsSatisfiedByAnOkOutcome` and
  `TheEventDrivenRuleIsNotSatisfiedWithoutAnOkOutcome`.
- `closed_err` carries `TheUnwantedRuleIsSatisfiedByAnErrOutcome` and
  `TheUnwantedRuleIsNotSatisfiedWithoutAnErrOutcome`.
- `any_returned` carries its own two claims
  (`AnyReturnedIsSatisfiedByACitingSpanThatReturned`,
  `AnyReturnedIsNotSatisfiedWithoutACitingSpanThatReturned`) **and** both new
  dispatcher claims
  (`TheEventDrivenRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan`,
  `TheUnwantedRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan`) — four in
  all. A validator that calls `event_driven`/`unwanted` with a no-object
  fixture is tagged with the dispatcher claim, not `any_returned`'s own pair,
  so `any_returned` must carry the dispatcher claims itself or a mutant inside
  its body — the function that actually answers both dispatchers' no-object
  arm — would have no validator re-run against it and survive uncaught.
- `event_driven` carries its own has-object pair plus its own new dispatcher
  claim, `TheEventDrivenRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan` —
  three, not four: `any_returned`'s pair is not cited here by containment, now
  that the dispatcher carries a claim of its own for that arm. Citing it
  anyway would add a citation no validator's tag needs.
- `unwanted` carries its own has-object pair plus
  `TheUnwantedRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan`, by the same
  reasoning — three.

### Phase 2: claims

No rename. `TheEventDrivenRuleIsNotSatisfiedWithoutAnOkOutcome` and
`TheUnwantedRuleIsNotSatisfiedWithoutAnErrOutcome` keep their struct names;
Phase 2 edits only their doc comments, narrowing each to a claim that carries
an object. `AnyReturnedIsSatisfiedByACitingSpanThatReturned`,
`AnyReturnedIsNotSatisfiedWithoutACitingSpanThatReturned`,
`TheEventDrivenRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan` and
`TheUnwantedRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan` are added as
new structs.

Phase 2 is the only phase of this change that may edit `validate/spec.rs`, so
this is the complete list of its module doc's own sentences the amendment
makes false, each checked against the source line it lives on:
- line 28's "`event_driven` and its six siblings answer that question and
  nothing else" — the sibling count goes false once `any_returned`,
  `closed_ok` and `closed_err` join the rule set and `event_driven`/
  `unwanted` stop being simple rules themselves; the corrected count is
  Phase 2's own to derive against the source, not asserted here;
- lines 35-36's "seven rules named for the property they hold" — the same
  count, for the same reason;
- line 78's "The seven rules get two claims apiece, one per direction" —
  false in a different way: `event_driven` and `unwanted` now carry three
  claims each, not two;
- lines 73-74's naming `wrong_outcome` "the slice's one flow node" — becomes
  one of three dispatches once Phase 7 lands; the shape pass classifies
  `wrong_outcome` itself leaf (rule A, out of scope) and `event_driven`/
  `unwanted` flow, so the replacement must not say "three flow nodes".

A fifth sentence is false already, for a reason this amendment found rather
than caused: lines 64-66's "the ramp level is read by `#[validates]`" —
nothing reads `LEVEL` anywhere in the tree today, confirmed by grep and
listed in this amendment's Facts. Deferred 13 named it corrected the next
time `spec.rs`'s module doc is touched; this Phase 2 is that time, so
Deferred 13 closes here.

All five are Phase 2's own file and Phase 2's own path row; none is edited
by this document.

### Phase 3: skeleton

`any_returned` lands as a `pub fn`, `#[leaf]`, `todo!()` leaf; `closed_ok` and
`closed_err` land as private `fn`, `todo!()` leaves — each of the three with
the `#[implements]` list Citations gives it, wired into nothing. `event_driven`
and `unwanted` keep today's bodies unchanged: still one `format!` and one
comparison each, whatever the claim's object. The only edit to either function
at this phase is adding its own new dispatcher claim to its existing
`#[implements]` list. This is deliberate, not an oversight: wiring the
dispatch at Phase 3 over `todo!()` leaves would make `event_driven`/`unwanted`
panic for every claim with no object, on every `#[validates]` test in every
crate that cites an event-driven or unwanted pattern with no object —
`report` → `finding` → `wrong_outcome` → `event_driven` runs for every cited
claim of every such test (`expand.rs:338`; `mod.rs:722-727`, `:749-760`) —
from Phase 3 until Phase 7 closed that window, reopening the objection in the
row titled "The emission lands after the leaves and before the gate, in a
main-session sequence" to exactly this shape of red. `cargo check` passes
because both functions compile unchanged and the three new leaves type-check
with a `todo!()` body; nothing about this phase's skeleton is itself a
decision requiring a claim, since the decision (the dispatch) has not been
written yet.

### Phase 4

None. Phase 3's skeleton leaves nothing to descend — three leaves and the
dispatchers untouched until Phase 7 — so no phase-4 agent runs: the Phase 4
stop hook refuses an empty commit (`cargo-lid-rs/src/phase/mod.rs:769-771`).

### Phase 5: validators, and the fixtures that must vary both dimensions

Two existing tests are untouched: `the_event_driven_rule_is_satisfied_by_an_ok_outcome`
and `the_unwanted_rule_is_satisfied_by_an_err_outcome` keep their bodies,
their `event_driven_traces()` / `unwanted_traces()` fixtures, and their
`#[validates]` lists exactly as they stand today — neither claim they cite was
renamed, so nothing here needs repointing. Their `unsatisfied` trace already
carries a span that *returned* with the wrong outcome — `mod.rs:1291`,
`closed(..., "Ok(Session)")` over a span citing `EVENT_DRIVEN`, and the
`unwanted` fixture's analogue at `:1302` — rather than one that never closed
at all, checked against vacuity before relying on it: a mutant that made
`event_driven` always defer to `any_returned` would see that span as
"returned" and wrongly report satisfied, so this existing fixture already
distinguishes the real dispatch from that mutant without any change.

The no-object arm needs its own fixtures, because nothing existing carries an
empty object. Two new `SpecMeta` constants, each its own name per this
document's own Phase 5 note 7:

```rust,ignore
const EVENT_DRIVEN_NO_OBJECT: SpecMeta =
    fixture("fixture::ANotificationIsSent", Pattern::EventDriven, "");
const UNWANTED_NO_OBJECT: SpecMeta =
    fixture("fixture::ARetryIsAttempted", Pattern::Unwanted, "");
```

Both traces are built inline from `span`, `closed` and `trace` — no new
helper is added for them, because a helper's own parameter must avoid rule
V's denied types (`&str`, `bool`, the integer and float types, `char`;
`ubiquitous_spans`'s `usize` is already one of the slice's four out-of-scope
rule-V findings, `shape.md:26`, and a new helper must not add a fifth).

And exactly three validators, covering the four claims above (`any_returned`'s
pair, both cited by its one direct case below; the two new dispatcher
claims, each cited by its own through-the-dispatcher case), each named as its
own claim's snake case with a distinguishing suffix — `admits`
(`lid-rs-macros/src/claim/mod.rs:355-359`) accepts an identifier equal to a
cited claim's expected name, or one that has it as a prefix before an
underscore, never the reverse, which is what already lets
`the_captured_trace_carries_the_spans_opened_in_the_closure_that_panicked`
share a claim with a shorter-named sibling test. All three go red at Phase 5:
`any_returned_...` reds through `any_returned`'s own `todo!()`; the two
through-the-dispatcher cases red because today's unrewritten `event_driven`/
`unwanted` still compare against `format!("Ok()"/"Err()", "")` rather than
calling `any_returned`, so a trace whose only citing span returned `"()"`
without closing `Ok()`/`Err()` of the empty object reports unsatisfied — the
old behaviour failing the new requirement, a genuine failing-first red:

- `any_returned_is_satisfied_by_a_citing_span_that_returned` — calls
  `any_returned` directly with `EVENT_DRIVEN_NO_OBJECT` as the spec. Two
  traces distinguish both dimensions: one citing span closed with some
  outcome (`closed`, over `span`, pinned to the literal value `"()"` — what
  `Returned`'s guard records for a unit return, per the wire contract's
  `lid.outcome` row above, rather than an arbitrary string) is satisfied; one
  citing span built with `span` alone, recording no outcome (an unwound
  span), is not. The unwound trace also
  carries a second, closed span citing `OTHER`, so a mutant that read every
  span in the trace instead of only the ones `citing` selects would wrongly
  see a returned span and answer satisfied — this case would catch it.
- `the_event_driven_rule_of_a_claim_with_no_object_is_satisfied_by_a_returned_span`
  — the same two traces, `EVENT_DRIVEN_NO_OBJECT` as the spec, calling
  `event_driven`. Named for its own cited claim's exact snake case, so
  `admits` accepts it on the `written == name` branch, with no shared-prefix
  reasoning needed. Proves the dispatch's own `if`, not only the leaf: a
  mutant that made `event_driven` always call `closed_ok` would answer `false`
  for the "returned" trace, since no span in it closes `Ok()`, and this case
  would catch it. Cited claim:
  `TheEventDrivenRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan`.
- `the_unwanted_rule_of_a_claim_with_no_object_is_satisfied_by_a_returned_span`
  — the same shape, `UNWANTED_NO_OBJECT` and `unwanted`; its returned span is
  pinned to `"()"` and must not also read as `"Err()"`, which a literal unit
  value cannot. Cited claim:
  `TheUnwantedRuleOfAClaimWithNoObjectIsSatisfiedByAReturnedSpan`.

### Phase 7: leaves

One seat, one run, before its own gate: `any_returned`, `closed_ok` and
`closed_err` are implemented to the bodies "The design" shows, and
`event_driven`/`unwanted` are rewritten from today's single comparison into
the two-arm dispatch shown there, together — the dispatch cannot be proven
without the leaves it calls, and the leaves have no caller until the dispatch
exists, so the same run does both.

**The phase-6/7 discipline's "a new decision is about to appear → Stop" does
not apply to this rewrite.** The dispatch decision was written into this LLD
at Phase 1, claimed at Phase 2 and cited at Phase 3 — nothing about it is new
at Phase 7, only its implementation. `event_driven` and `unwanted` keep the
three-claim `#[implements]` lists Phase 3 gave them (the has-object pair
unchanged plus the new dispatcher claim) and keep their doc comments —
`missing_docs` is deny — rewritten rather than removed, and both drop
`#[leaf]`.

This is also where every doc comment the rewrite itself makes false is fixed,
each named by the item it sits on rather than by a line this rewrite moves:
- `event_driven`'s and `unwanted`'s own doc comments, which describe the
  pre-amendment single comparison and must describe the dispatch instead,
  naming `any_returned`, `closed_ok` and `closed_err` in plain code spans, not
  intra-doc links;
- `citing`'s doc, "spelled once for all eight of them" — becomes nine, once
  `closed_ok`, `closed_err` and `any_returned` replace `event_driven` and
  `unwanted` as `citing`'s callers (nine call sites once the dispatch lands,
  against eight today);
- `state_driven`'s doc, "The one rule with no expected value to read" — false
  once `any_returned` reads none either;
- `wrong_outcome`'s own doc, naming it "the slice's one flow node" — false
  once `event_driven`/`unwanted` become dispatches of their own beside it,
  and become flow themselves; the shape pass keeps classifying `wrong_outcome`
  itself leaf (rule A, out of scope), so the replacement must not call it a
  flow node too;
- the new leaves' own Phase 3 docs on `closed_ok` and `closed_err`, whose
  "until Phase 7 moves it here" wording is no longer future tense once Phase 7
  has moved it there.

`cargo lid-rs shape` is re-read after landing, expecting the `validate` row's
Findings count unchanged at 7 and its Pinned count at 12 (down from 13), per
the measurement above; `cargo lid-rs conform` is expected to leave `validate`'s
conformance count at 9 (`conformance.md:14`), per the ratchet paragraph above.

### Not in this change

- **The failure-verb half of the same table row** ("`Err(<object variant>)`
  for a failure verb"). That is the fail/refuse flip the owner excluded from
  this burn-down, decision Q5 = B.
- **Recording real outcome values.** Burn-down 4.1, pending owner decisions
  Q13 through Q15; `any_returned`, `closed_ok` and `closed_err` all still read
  only presence and the string `lid.outcome` already carries.
- **The `warn`-to-`deny` flip.** Deferred 8, unaffected: this amendment adds
  claims and narrows two others but changes nothing about when a finding
  fails a test.
- **`validate`'s existing three rule-A and four rule-V findings.** Untouched,
  as the burn-down above already recorded; they need the `wrong_outcome`/
  `finding`/`take` dispatcher restructuring and Stage 4's noun types.

### Landing obligations

README's own check-24 table (`README.md:923-926`) already states the
no-object rule this amendment implements — grepped for "no object" and for
`event_driven`/`unwanted` across README and the HLD, and neither describes
the code as always comparing, so no README sentence is made false by the gap
closing. HLD row 20 (`hld.md:200`) goes false in one clause: its parenthetical
"(so check 24 cannot yet pass honestly)" is no longer true of the no-object
arm, which passes without `Traceable` recording, because `any_returned` reads
only whether `lid.outcome` is present. A main-session `docs:` commit after
Phase 7 narrows that clause to name its remaining scope — the ubiquitous
rule's `distinct_inputs`, still blocked on `Traceable`.

Every sentence inside this document that described an unconditional
comparison is listed here: the wire-contract table's `lid.outcome` row, the
"expected value" paragraph under "The wire contract, spelled once because two
crates must agree on it", the two 2026-09-23 burn-down table rows for
`event_driven` and `unwanted` (each carrying its own "superseded 2026-09-25"
note), Deferred 10, the Behaviour section's paragraph on the rule signatures,
and the Shape table's `wrong_outcome` row and closing paragraph (below).

Two obligations belong to later phases of this same change, not to this
document: `validate/spec.rs`'s own sentences are Phase 2's to fix, enumerated
under "Phase 2: claims" above; `mod.rs`'s own doc comments the rewrite makes
false are the Phase 7 seat's to fix, enumerated under "Phase 7: leaves" above.

## Amendment 2026-09-26 (K1: trace persistence)

Check 25 (README's unreached-flow-node check) needs the union of every
validator's own trace, and the union needs the traces to exist somewhere
outside the process that ran them — Deferred 3 and 4 named this gap and left
it closed by a later amendment. **Q20 splits closing it in two**: K1, here, is
the writing half, gated on `LID_RS_CAPTURE` exactly as `LID_RS_MIN_INPUTS`
already gates `min_inputs_from` — a file is written only when
`cargo-lid-rs` sets `LID_RS_CAPTURE` on the child process it spawns, never
on a plain `cargo test`, the same uninstrumented-run guarantee
`LID_RS_MIN_INPUTS` already carries; K2, `cargo-lid-rs`'s own slice, is the reading half, a join
over the files K1 writes, placed directly after `Step::LibTests` in the
phase-7 floor. **Q16 answers this slice's own scope**: check 25's rule
itself goes to K2, consistent with `spec.rs`'s own text that nothing here
claims check 25 at all — the cyclic dependency Deferred 3 names means the
rule cannot live in `lid-rs` any more than the union or the join can; this
document claims writing the persisted files alone.

This amendment adds one new leaf-shaped decision (`persist`'s dispatch on
whether it was given every piece of its own identity), five leaves beneath
it, and two claims on an existing leaf (`Capture::new_span`'s two new
fields, one per direction). It touches only `lid-rs/src/validate/mod.rs` and
`lid-rs/src/validate/spec.rs`: no macro edit, no version bump, no
hand-landed item, no new struct, and no crate outside `lid-rs` gains a
dependency. The identity measurement below is why there is no struct and no
`derive(Traceable)`; the Decisions table below is why there is no TSV.

### The identity measurement

Emitting a validator's identity into the trace file does not require
widening `lid-rs-macros/src/expand.rs`'s `capture_around` — the wrapper
`#[validates]` expands to, which calls `report` — to pass the citing crate
and the validator's own path as arguments. Measured, not assumed, in two
scratch crates, both under `rustc 1.97.1` (`aarch64-apple-darwin`), edition
2021:

**The running thread already carries the validator's own path.** A single
scratch crate with a nested
`#[cfg(test)] mod outer { mod inner { #[test] fn answer() {} } }` printed
`std::thread::current().name()` from inside the test body, under both default concurrency and `--test-threads=1`: both runs
named the thread `outer::inner::answer` — the full module path and the test
fn's own name, exactly what a validator's own `#[validates]` fn is. This is
not an accident of this workspace's own harness: the toolchain's own
`rust-src` component's `library/test/src/lib.rs:695` shows
`RunStrategy::InProcess`'s `run_test` unconditionally calling
`thread::Builder::new().name(desc.name.as_slice().to_owned())` before running
the test closure, whatever the concurrency setting — a named thread is how
libtest attributes a captured panic to the right test, not a feature this
workspace turned on.

**The running binary already carries the crate under test's own name.** A
two-member scratch workspace (`crate-a`, a package named `crate-b-thing`
hyphenated on purpose) printed `std::env::var("CARGO_PKG_NAME")` from a test
in each member: `crate-a`'s test printed `crate-a`, `crate-b-thing`'s printed
`crate-b-thing` — the variable names the crate actually under test even
inside a virtual workspace with a hyphenated member, not the workspace root.

Both reads happen inside `lid_rs::validate::report`'s own body, on the same
thread and in the same process `captured`'s closure already runs in — no new
argument crosses the macro boundary, and `capture_around` (`expand.rs`,
unchanged by this amendment) is untouched: the only line that changes is
inside `report` itself, in `lid-rs/src/validate/mod.rs`, a file this slice
already owns. **The design below is one change, not two**, and it is
drafted whole here rather than split with a validate half and a
`lid-rs-macros` half, because there is no split to make.

### The design

```rust,ignore
/// One field value with a `"`, a `\` or a character below `U+0020` escaped —
/// the quote and the backslash as their own two-character escape, any other
/// such character as `\u00XX`. JSON's own escaping rules, hand-written
/// (tenet 3): three rules plus the default, no `serde`.
fn escape(value: &str) -> String {
    let mut out = String::new();
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < '\u{20}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// The file one validator's trace is written to, flat under the capture
/// directory: the crate name with `-` mapped to `_`, then `::`, then the
/// validator name — the same crate-qualified path the registry records for
/// a validation edge, e.g. `lid_rs::validate::tests::some_case` — suffixed
/// `.json`.
fn trace_file_name(crate_name: &str, validator: &str) -> String {
    format!("{}::{validator}.json", crate_name.replace('-', "_"))
}

/// One span's own JSON object: its index, its parent's (`null` for a root
/// span), its name, file and line, the claims it cites, its outcome
/// (`null` for a span that unwound) and its recorded fields joined at
/// `SEPARATOR`, every text value escaped.
fn trace_span_json(index: usize, span: &Span) -> String { /* Format, below */ }

/// The whole content of one validator's trace file: its own crate-qualified
/// name, the claims it cites, the findings it produced, and one entry per
/// span, in the trace's own creation order.
fn trace_contents(crate_name: &str, validator: &str, claims: &[&str], findings: &str, trace: &Trace) -> String { /* .. */ }

/// Writes `trace_contents`'s answer to `trace_file_name`'s path under
/// `dir`, creating `dir` first and swallowing an I/O error either step
/// raises — a validator's own assertions are the reason its run fails, not
/// a capture directory this module could not create.
///
/// `trace_file_name(..)` is nested directly inside the `.join(..)` it
/// feeds, never bound to a local first: that is load-bearing, not
/// stylistic (Shape, below).
fn write_trace(dir: &str, crate_name: &str, validator: &str, claims: &[&str], findings: &str, trace: &Trace) {
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(
        std::path::Path::new(dir).join(trace_file_name(crate_name, validator)),
        trace_contents(crate_name, validator, claims, findings, trace),
    );
}

/// What `report` hands its own answer to: a file under `dir`, named for
/// `crate_name` and `validator`, once all three are given; nothing when any
/// one is absent.
#[leaf]
pub fn persist(
    dir: Option<&str>,
    crate_name: Option<&str>,
    validator: Option<&str>,
    claims: &[&str],
    findings: &str,
    trace: &Trace,
) {
    if let (Some(dir), Some(crate_name), Some(validator)) = (dir, crate_name, validator) {
        write_trace(dir, crate_name, validator, claims, findings, trace);
    }
}
```

`Span` gains two fields, read from `tracing::Metadata` at the one place a
span's metadata is already read, `Capture::new_span`:

```rust,ignore
pub struct Span {
    // .. name, parent, claims, outcome, fields, unchanged ..
    /// The file the callsite's own metadata named — the cited function's
    /// own file for a span `#[implements]` opens (measured below), or a
    /// hand-written `tracing::span!`'s own call site. Empty where the
    /// callsite's own metadata carries no file:
    /// [`spec::ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero`].
    pub file: String,
    /// The line the callsite's own metadata named, alongside `file`. Zero
    /// for the same case.
    pub line: u32,
}
```

`report`'s own body gains one statement, at Phase 7 alone — no wiring
function of its own: the three reads are argument expressions in this one
call:

```rust,ignore
pub fn report(trace: &Trace, claims: &[&str]) -> String {
    // .. unchanged: found, lines ..
    let text = lines.join("\n");
    persist(
        std::env::var("LID_RS_CAPTURE").ok().as_deref(),
        std::env::var("CARGO_PKG_NAME").ok().as_deref(),
        std::thread::current().name(),
        claims,
        &text,
        trace,
    );
    text
}
```

`persist` is given its configuration rather than reading it — the same
reason burn-down 3.1 split `min_inputs` from `min_inputs_from`: a function
that reads its own environment cannot be exercised at a hand-built value
Phase 5 controls. No wiring function stands between the three reads and
`persist`: a pair of functions in that shape would be uncited by design and
would hold a branch — an `Option`-combinator chain in one, three sequential
fallible reads in the other — that no case could exercise, since no case
*can* be written for a function that reads the live process environment
without setting it from inside `lid-rs`, the same constraint Notes item 13
(below) already states for `persist` itself. Three of check 12's own
mutants over such a pair would go unassigned to any validator, which the
gate refuses outright, ratchet or no ratchet — the reason folding the reads
directly into `report`'s own call removes the functions rather than writing
cases for them.

### Format

One JSON file per validator, flat under the capture directory —
`target/lid/traces` by README §7's own default and `pipeline.md`'s own
`§5.1` row (`lid-rs-pipeline/docs/intent/pipeline.md:223`):
`target/lid/traces/<validator>.json`, not a `<crate>/` subdirectory
(Decisions, above). `<validator>` is `trace_file_name`'s own answer: the
crate under test's own name with `-` mapped to `_`, then `::`, then the
libtest thread name — the same crate-qualified path the registry already
records for a validation edge, so `lid-rs`'s own trace lands at
`<capture>/lid_rs::validate::tests::<case>.json`, and `cargo-lid-rs`'s (K2's)
own reader needs no unescaper of its own: it is the one crate in this
workspace already depending on `serde_json`
(`cargo-lid-rs/Cargo.toml:19`), so the file `write_trace` writes is read
back by a parser that already exists, and none is written by this slice.

**The JSON `validator` field carries the same crate-qualified path as the
file stem, `-` mapped to `_` the same way, because K2 joins it against the
registry's own underscored item path.** `trace_contents` maps the hyphen
itself, independently of `trace_file_name`'s own copy of the same mapping,
since it is never given the already-mapped string — a crate named
`my-crate` asserts `my_crate::…` in this field the same way `lid-rs`
asserts `lid_rs::…` in the file name.

**The path is what `report`'s caller passes it, absolute or not.** K2 is the
setter: it passes an absolute path (its own resolved capture directory), so
every validator's file lands in one place regardless of which package's
`cargo test` opened it. A relative `LID_RS_CAPTURE` would resolve against
each test binary's own package directory instead — `std::fs::create_dir_all`
and `std::fs::write` both take `dir` exactly as given, with no
normalisation — which this document notes rather than guards against: the
setter's contract, not a case this slice's own validators can exercise
without setting the variable Notes item 13 forbids.

**The only directory the writer creates is the capture directory itself.**
`write_trace` calls `std::fs::create_dir_all(dir)` before writing the file —
one call, no `<crate>/` subdirectory beneath it —
and swallows the `Result` either call answers, the same as the file write
beside it: a validator's own assertions are the reason its run fails, not a
capture directory or a disk this module could not write to.
`persist_emits_a_file_named_for_the_crate_and_validator` (Phase 5) covers
this directly, its `scratch_dir` helper removing the directory before the
call and the assertion after requiring `write_trace` to have created it
back — there is no separate claim for directory creation, the same reading
that gives no claim of its own to `min_inputs`'s environment read.

**The file's own JSON, in the shape `trace_contents` and `trace_span_json`
build it:**

```json
{
  "validator": "<crate>::<validator>",
  "claims": ["<claim>", "..."],
  "findings": "<findings>",
  "spans": [
    {
      "index": 0,
      "parent": null,
      "name": "<name>",
      "file": "<file>",
      "line": 0,
      "claims": ["<claim>", "..."],
      "outcome": null,
      "fields": "<name>=<value>\u001f<name>=<value>"
    },
    {
      "index": 1,
      "parent": 0,
      "name": "<name>",
      "file": "<file>",
      "line": 0,
      "claims": ["<claim>", "..."],
      "outcome": "<outcome>",
      "fields": "<name>=<value>\u001f<name>=<value>"
    }
  ]
}
```

Two entries, so the document's own punctuation is derivable from this block
alone: entries are joined `,\n` between one's closing `}` and the next's
opening `{`, and both the `"spans"` array and the document itself close with
no trailing comma after the last entry — `    }\n  ]\n}`. A span entry's
`"parent"` is `null` for a root span, else the parent's own index;
`"outcome"` is `null` for a span that unwound; `"fields"` is `name=value`
pairs joined at `SEPARATOR` (`'\x1f'`, the same constant and the same join
the emission already uses for `lid.claims`, not a second spelling) and
carried as one JSON string, not a nested array — `fields` is metadata for a
human or a future reader, not a value check 25 or check 23 reads back
structurally, so the wire contract's own three destinations gain no fourth
here. Every text value — the validator, both claims arrays (the document's
own and each span's), the span name, the file, the outcome, the fields and
the findings — is `escape`'s own answer: a `"` or a `\` as its own
two-character escape, any character below `U+0020` as `\u00XX`, everything
else unchanged. `"index"` and `"line"` are plain decimal integers, needing
no escape; `"parent"` is an integer or the JSON literal `null`.

### Claims

Sixteen claims, in the groups `validate/spec.rs`'s own section comments
give them. Four read `persist`'s own dispatch — whether a file is written
at all, one claim per absent piece of identity plus the naming, since a
file that is not written has no name to check and the three negatives are
independently falsifiable:

```rust,ignore
/// When [`persist`](fn@crate::validate::persist) is given no capture
/// directory, it shall not emit a file.
#[derive(Spec)]
pub struct PersistEmitsNothingWithoutACaptureDirectory;

/// When [`persist`](fn@crate::validate::persist) is given no crate name, it
/// shall not emit a file.
#[derive(Spec)]
pub struct PersistEmitsNothingWithoutACrateName;

/// When [`persist`](fn@crate::validate::persist) is given no validator name,
/// it shall not emit a file.
#[derive(Spec)]
pub struct PersistEmitsNothingWithoutAValidatorName;

/// When [`persist`](fn@crate::validate::persist) is given a capture
/// directory and a crate name and a validator name, it shall emit a file
/// under that directory, named for the crate name with `-` mapped to `_`,
/// then `::`, then the validator name, suffixed `.json`.
#[derive(Spec)]
pub struct PersistEmitsAFileNamedForTheCrateAndValidator;
```

Four read the emitted file as a whole — its own name, its claims, its
findings, its one entry per span:

```rust,ignore
/// When [`persist`](fn@crate::validate::persist) emits a file, it shall
/// name the crate with `-` mapped to `_`, then `::`, then the validator, in
/// its own `validator` field.
#[derive(Spec)]
pub struct TheEmittedFileNamesTheValidator;

/// When [`persist`](fn@crate::validate::persist) is given claims to write,
/// the file it emits shall carry each in its own `claims` array.
#[derive(Spec)]
pub struct TheEmittedFileCarriesEveryCitedClaim;

/// When [`persist`](fn@crate::validate::persist) is given findings to
/// write, the file it emits shall carry them in its own `findings` field.
#[derive(Spec)]
pub struct TheEmittedFileCarriesTheFindings;

/// When [`persist`](fn@crate::validate::persist) is given a
/// [`Trace`](crate::validate::Trace), the file it emits shall carry one
/// entry in its own `spans` array per span, in the trace's own creation
/// order.
#[derive(Spec)]
pub struct TheEmittedFileCarriesOneEntryPerSpan;
```

Two read one span's own entry — its index and its parent's, split from its
payload for the same reason the wire contract's own three destinations are
three claims rather than one:

```rust,ignore
/// When [`persist`](fn@crate::validate::persist) emits a span with a
/// parent, that span's entry shall name its own index and its parent's
/// index.
#[derive(Spec)]
pub struct AnEmittedSpanNamesItsOwnIndexAndItsParent;

/// When [`persist`](fn@crate::validate::persist) emits a span with no
/// parent, the parent its entry carries shall be `null`.
#[derive(Spec)]
pub struct ARootSpansEmittedEntryLeavesTheParentNull;
```

Two read a span's own recorded payload — its identity and outcome
together, and its fields' own join, split apart because the join is a
second decision (where the field text comes apart again) that the first
claim says nothing about:

```rust,ignore
/// When [`persist`](fn@crate::validate::persist) emits a span, that span's
/// entry shall carry its name, its file, its line, the claims it cites and
/// its outcome, `null` for a span that unwound.
#[derive(Spec)]
pub struct AnEmittedSpanCarriesItsNameFileLineClaimsAndOutcome;

/// When [`persist`](fn@crate::validate::persist) emits a span recorded
/// with two or more fields, that span's entry shall carry them joined at
/// [`SEPARATOR`](crate::validate::SEPARATOR).
#[derive(Spec)]
pub struct AnEmittedSpanCarriesItsFieldsJoinedAtTheSeparator;
```

Two read the escape itself, both sides — the same "two claims, one per
direction" shape this document already uses throughout:

```rust,ignore
/// When [`persist`](fn@crate::validate::persist) is given a field value
/// with no character needing an escape, the file it emits shall carry that
/// value unchanged.
#[derive(Spec)]
pub struct AnEmittedFieldWithNoSpecialCharacterIsUnchanged;

/// When [`persist`](fn@crate::validate::persist) is given a field value
/// with a character needing an escape, the file it emits shall carry it
/// escaped: a quote or a backslash as its own two-character escape, any
/// other such character as `\u00XX`.
#[derive(Spec)]
pub struct AnEmittedFieldEscapesASpecialCharacter;
```

Two read `Capture::new_span`'s own two new fields, one per direction, the
same reading `ARecordedSpanCarriesTheNameItWasOpenedWith` already gives the
name — the positive, for a span whose callsite metadata names a file and
line, and the negative, for one whose metadata names neither, which
`Capture::enabled` admits (`LID_META`, below, carries neither and its
target and `module_path` pass the filter unchanged):

```rust,ignore
/// When [`Capture`](crate::validate::Capture) records a span, the
/// [`Span`](crate::validate::Span) it records shall carry the file and line
/// its metadata named.
#[derive(Spec)]
pub struct ARecordedSpanCarriesTheFileAndLineItWasOpenedWith;

/// When [`Capture`](crate::validate::Capture) records a span opened from
/// metadata carrying no file or line, the [`Span`](crate::validate::Span)
/// it records shall carry an empty file and line `0`.
#[derive(Spec)]
pub struct ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero;
```

Fourteen of the sixteen name `persist` as their own actor — every claim
about whether a file is written and what it holds, since the private
leaves that build it cannot be a claim's own doc-linked actor (the
reasoning `closed_ok`/`closed_err` already established); the other two name
`Capture`. Verified in the spike below: all sixteen compile, `cargo check -q -p lid-rs`
exits 0, and every claim's verb is the literal first word after
`shall`/`shall not` — `be`, `carry`, `emit`, `name`, each in
`lid-rs-macros/lexicon.toml` (`emit` newly named by Phase 2, below) — and no
claim's own trigger clause holds a comma of its own:
`AnEmittedFieldWithNoSpecialCharacterIsUnchanged` and
`AnEmittedFieldEscapesASpecialCharacter` read "a field value with no
character needing an escape" / "with a character needing an escape".

### Citations

Check 12 runs only the validators of a *mutated function's own* cited
claims, and check 20 (S2-op) separately requires the actor a claim's own
doc names to cite that claim itself — measured, not assumed: citing the
four "emitted file" claims only on `trace_contents` (the function that
actually builds them) left `conform`'s validate-specific findings at
nineteen distinct claims, ten over this slice's own baseline of nine, each
new one an S2-op finding reading "the actor `crate::validate::persist` does
not cite the claim". So every claim naming `persist` as its actor is cited
on `persist` itself, redundantly with whichever private leaf's mutation it
also needs to catch — the same redundancy `event_driven` already carries
for `closed_ok`'s pair:

- `escape` carries `AnEmittedFieldWithNoSpecialCharacterIsUnchanged` and
  `AnEmittedFieldEscapesASpecialCharacter` — a mutation to its own body is
  what those two validators, called directly, catch.
- `trace_span_json` carries `AnEmittedSpanNamesItsOwnIndexAndItsParent`,
  `ARootSpansEmittedEntryLeavesTheParentNull`,
  `AnEmittedSpanCarriesItsNameFileLineClaimsAndOutcome` and
  `AnEmittedSpanCarriesItsFieldsJoinedAtTheSeparator`.
- `trace_contents` carries `TheEmittedFileNamesTheValidator`,
  `TheEmittedFileCarriesEveryCitedClaim`, `TheEmittedFileCarriesTheFindings`
  and `TheEmittedFileCarriesOneEntryPerSpan`.
- `write_trace` carries `PersistEmitsAFileNamedForTheCrateAndValidator` — the
  one claim a mutation inside it can falsify, since a no-op `write_trace`
  still answers `persist`'s own "was every piece of identity given" question
  correctly and only the file's own existence tells the two apart.
- `persist` carries all fourteen claims that name it as actor: its own four
  (the three absent-identity negatives and the naming) and the ten above,
  redundantly with the leaf each one also carries.
- `trace_file_name` carries none — check 19's own S1 reading (below) refuses
  it.
- `Capture::new_span` gains `ARecordedSpanCarriesTheFileAndLineItWasOpenedWith`
  and `ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero` on its own
  existing `#[implements]` list, an eighth and a ninth claim beside its
  current seven.

**`trace_file_name` cannot carry `PersistEmitsAFileNamedForTheCrateAndValidator`.**
Measured directly: citing it there makes `cargo lid-rs conform` fail check
19's S1 reading, naming
`` lid_rs::validate::trace_file_name's return type matches none of the verb's templates ``
— a `String`-returning fn cited on an `emit`-verb claim, where `emit`'s own
templates expect the effecting function's return, not a value it merely
computes on the way. `persist` and `write_trace`, both citing the same
claim, carry it instead; naming the file correctly is asserted directly, by
`persist_emits_a_file_named_for_the_crate_and_validator` reading back a
literal expected filename it builds by hand —
`lid_rs::validate::tests::fixture.json` — never one built by calling
`trace_file_name` a second time, so the assertion cannot pass by
construction.

### Phase 2: claims

Sixteen new structs land in `validate/spec.rs`, in the groups "Claims"
above shows. Two existing sentences in the module doc go false the moment
these land, both corrected in this same phase:

- The "What else has no claim here" paragraph named "trace persistence" among
  what nothing here claims (spec.rs:117-119, before this amendment). It now
  reads: "Nothing claims `lid_rs::spawn`, the root-keyed global layer, check
  25 — its rule, union and join all `cargo-lid-rs`'s own reader, K2 — or the
  `cargo lid-rs validate` command — Deferred 1, 2, 3 and 9, each in a crate
  or a runtime no phase of this branch may reach. **Trace persistence itself
  is claimed below** — `PersistEmitsNothingWithoutACaptureDirectory` through
  `ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero` — closing
  Deferred 4; only the reader that joins these files into check 25 stays
  outside this branch." Both names land as intra-doc links in `spec.rs`'s
  own text, the same as every other name that paragraph's module doc already
  links — this document quotes them here as plain code spans only, per its
  own no-intra-doc-link-outside-fence rule, above. The Phase 2 agent pastes
  exactly the quoted text.
- The verb list at spec.rs:131 (before this amendment) read "the base
  lexicon's (`be`, `carry`, `name`)"; it gains `emit`, the verb every
  `persist` claim above uses and the first this slice has needed since it
  was written: "(`be`, `carry`, `emit`, `name`)".

One existing sentence elsewhere in the module doc goes false at the same
line the no-object amendment already corrected once — line 21's "so 294 of
the workspace's 471 claims share one value and no rule could tell them
apart." The 294 counts claims marked `#[lid(free)]`: such a claim's
`ClaimMeta` is `Language::Free`, `Pattern::Ubiquitous`, and every other part
empty, which is the "one value" the sentence means (`claim/mod.rs:39-83`).
Measured against the registry, not by grep:
`LID_DUMP=1 cargo test -q -p <crate> --lib -- --exact intent_graph::registry_dump_for_tooling --nocapture`,
run for each of the five crates carrying claims (`lid-rs`, `cargo-lid-rs`,
`lid-rs-shape`, `lid-rs-pipeline`, `xtask`), the `SPEC` and `CLAIM` lines of
all five dumps deduplicated by name — the same claim, linked into more than
one test binary, dumps more than once. **1019 claims are registered
workspace-wide today, of which 304 are free** — already well past the
471/294 this sentence names, from slices landed since that count was taken,
independent of this amendment. None of this amendment's sixteen new claims
carries `#[lid(free)]`, so the free count does not move: **Phase 2 writes
line 21 as "so 304 of the workspace's 1035 claims share one value and no
rule could tell them apart"** — 1019 plus this amendment's own sixteen. No
other sentence counted by grep (`forty-three`, `eighteen validators`,
`thirteen for`) names a total this amendment's claims are part of; those
counts are this slice's own and already correct.

### Phase 3: skeleton

All six new leaves land as `todo!()` with the `#[implements]` lists
Citations gives them, wired into nothing: `escape`, `trace_file_name`,
`trace_span_json`, `trace_contents`, `write_trace` and `persist` panic if
called, and nothing calls them yet — `report` keeps today's body unchanged
through Phase 3, Phase 4 and Phase 5, the same reason `event_driven`/
`unwanted` kept theirs in the no-object amendment: wiring `persist` into
`report` over `todo!()` leaves would panic every `#[validates]` test in
every crate that cites anything, from Phase 3 until Phase 7 closes the
window. `trace_file_name` is uncited (Citations, above) and lands `todo!()`
all the same, since `write_trace` calls it and a working body this early
would let a mutation inside it hide behind `write_trace`'s own claim with
no case of its own naming it — the dead-code window this leaves is named
here rather than discovered at Phase 7: `escape`, `trace_file_name`,
`trace_span_json`, `trace_contents` and `write_trace` are unreachable from
any compiled path outside their own `#[validates]` cases from this commit
until Phase 7 wires `persist` into `report`, the same window `a86f3e7`
already named for a reset entry composition.

`Span` gains its two fields in the struct declaration alone — no claim of
its own, so no red to protect. Two hand-built `Span { .. }` literals exist
in `mod.rs` today — measured by grep over every `Span {` occurrence: the
type's own declaration is one hit and not a literal; `Capture::new_span`'s
own construction and the test module's `span()` helper are the two real
literals; every other constructor in the file — `closed`, `under`, `at` —
uses `..span` struct-update syntax and inherits the new fields unchanged
without edit. `span()`'s literal is given harmless placeholders,
`file: String::new(), line: 0` — a test helper, not a claim, so its own
field values are never asserted directly except by the new `at` modifier
that overrides them for the one case that needs a fixed file/line.

`Capture::new_span`'s own literal is given a placeholder that is wrong for
*both* of its two claims, `file: String::from("unset"), line: u32::MAX`,
**not** `todo!()`: a `todo!()` panics the moment the struct literal is
evaluated, regardless of which field holds it, which would break every one
of the seven existing claims `new_span` already carries, from Phase 3 until
Phase 7 — the same reasoning that keeps `report`'s body unrewritten above,
applied to a field rather than a whole function. It is not `span()`'s own
empty-and-zero placeholder: an empty string and a zero line are exactly
what `ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero` expects, so
that placeholder would make the new claim green from Phase 3 — which
`red_verdict` refuses — while `ARecordedSpanCarriesTheFileAndLineItWasOpenedWith`
stays red against it regardless, since it expects the real call site's file
and line. `"unset"`/`u32::MAX` is wrong for both claims, which is what a
Phase 3 placeholder for a value — rather than a function — must be here.

**The `None` arm is reachable, not a branch with no case among admitted
spans.** `LID_META` (the test fixture already declared for the interest
case, below) carries neither a file nor a line, and `Capture::enabled`
admits it: its target is `TARGET` and its `module_path` is `None`, which is
never equal to `Some(module_path!())`, so the filter's second condition
passes. A span opened directly from `LID_META` — bypassing the `span!`
macro, which always supplies `file!()`/`line!()` — reaches
`.unwrap_or_default()`'s fallback arm. Because `.unwrap_or_default()` is a
method call and not a `match`/`if`, it is not a decision structure under
`lid-rs-shape`'s own rules (measured, Phase 7 below: `new_span` stays
classified exactly as it was, F1, unaffected) and needs no claim of its own
*for being a branch* — the same reasoning `min_inputs_from`'s parse failure
already gives. But the two values that branch can produce are each a claim:
`ARecordedSpanCarriesTheFileAndLineItWasOpenedWith` for the arm with a file
and line, `ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero` for the
arm without.

### Phase 4

None. Phase 4 descends one layer into a flow function's own decision, and
this amendment adds none: `persist`'s own `if let` triple-`Some` dispatch
fails F1 rather than satisfying it — a bare `if let` with no `else` is
neither `is_decision_structure`'s two-way form nor a call — so `persist` is
leaf, not flow, and there is no flow function here for Phase 4 to descend
into. The Phase 4 stop hook refuses an empty commit, the same as the no-object
amendment's.

### Phase 5: validators, and the fixtures that must vary both dimensions

Sixteen claims, **thirteen validator functions** — check 14 lets one test
carry more than one claim, used here for the span-entry group (index/parent
and name/file/line/claims/outcome/fields, two claims each) and again for
the callsite file/line pair: the positive case (an existing claim) and the
new negative case (`ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero`)
are two cases inside **one** function,
`a_recorded_span_carries_the_file_and_line_it_was_opened_with`, below — not
a fourteenth validator. The count: three `persist_emits_nothing_without_*`
functions, `persist_emits_a_file_named_for_the_crate_and_validator`, four
`the_emitted_file_names_the_validator`/`_carries_every_cited_claim`/
`_carries_the_findings`/`_carries_one_entry_per_span` functions,
`an_emitted_span_names_its_own_index_and_its_parent`,
`an_emitted_span_carries_its_name_file_line_claims_and_outcome`,
`an_emitted_field_with_no_special_character_is_unchanged`,
`an_emitted_field_escapes_a_special_character`, and the one
`a_recorded_span_carries_the_file_and_line_it_was_opened_with` function
holding both of its own cases — thirteen functions in all. Every case
passes `persist` or the
private leaf beneath it a hand-built plain value directly —
`Option<&str>`, `&str`, `&[&str]` — never `std::env::var`,
`std::thread::current().name()`, or a value read back through
`trace_file_name` a second time, per Notes for Phase 5's red set, item 13.
Each case that touches a filesystem is given its own scratch directory
(`scratch_dir(tag)`, one distinct `tag` per case), so a case asserting a
file's absence is never sharing a path with one asserting its presence:

- `persist_emits_nothing_without_a_capture_directory` — a validator name
  distinct from its two siblings below, so no other case's file can ever
  satisfy this one's absence assertion — `persist` called with `dir: None`
  and `crate_name`/`validator` both `Some` (`validator: "no_capture_directory"`),
  making **two** filesystem assertions rather than one, any stale file from
  an earlier run removed before the call: no file exists at README §7's own
  default,
  `target/lid/traces/lid_rs::validate::tests::no_capture_directory.json`
  relative to the test's own `cwd`; and no file named
  `lid_rs::validate::tests::no_capture_directory.json` exists directly in
  that same `cwd`, with no `target/lid/traces/` prefix. The first assertion
  alone would pass a body that wrote straight into the working directory
  instead of doing nothing — a fallback the second assertion is the only
  thing here that would catch. This is the one case with two filesystem
  assertions rather than one, since it is the only one of the three given no
  directory of its own to check.
  `_without_a_crate_name` / `_without_a_validator_name` — the other two,
  `crate_name`/`validator` each `None` in turn and `dir` a real scratch
  path, asserting that path never comes to exist: neither is given a
  directory to fall back from, so the default-path check does not apply to
  them. Three cases, one per absent piece of identity, each independently
  falsifiable.
- `persist_emits_a_file_named_for_the_crate_and_validator` — `persist`
  called with all three `Some` (`"lid-rs"` as the crate name, so the case
  proves the `-`-to-`_` mapping on its own hyphen), against a real tempdir,
  asserting a **literal** expected path
  (`dir.join("lid_rs::validate::tests::fixture.json")`) exists on disk
  afterward — not one built by calling `trace_file_name` again, so the
  assertion cannot pass by mirroring a bug in the function under test —
  **and reads that file's own content back**, asserting its `"validator"`
  field is `"lid_rs::validate::tests::fixture"`: the file-name assertion
  alone would still pass a `write_trace` that swapped `crate_name` and
  `validator` when it called `trace_contents`, since that swap changes
  nothing `trace_file_name` reads; this second assertion is the one that
  would catch it. This and the three `persist_emits_nothing_without_*`
  cases above are the
  filesystem-touching cases (asserting presence here, absence there),
  beside `Capture`'s own, which Notes item 2 already names as its own
  exception.
- `the_emitted_file_names_the_validator` / `_carries_every_cited_claim` /
  `_carries_the_findings` / `_carries_one_entry_per_span` — four cases
  against `trace_contents` called directly, a hyphenated crate name
  (`"my-crate"`) standing in for the identity `persist` would otherwise
  have supplied (`trace_contents` builds a `String`, no I/O) — so the first
  case also proves the `-`-to-`_` mapping in the `"validator"` field's own
  text (`my_crate::…`), independent of `trace_file_name`'s copy of the same
  mapping. The second asserts the `"claims"` array's own order; the third
  carries a findings string with a newline, a tab, a quote and a backslash
  together and asserts the exact escaped JSON substring; the fourth, over a
  two-span trace, asserts the count and order of `"spans"` entries **and**
  the document's own shape: the two entries joined by a literal `,\n`
  between the first's closing `}` and the second's opening `{` (Format,
  above), and both the `"spans"` array and the document itself closing with
  no trailing comma after the last entry — a substring check alone would
  have passed a document with a stray comma or a missing separator, since
  it never reads the whole string.
- `an_emitted_span_names_its_own_index_and_its_parent` — `trace_span_json`
  over three spans, `[root, root, child-of-0]`: two root spans created
  first, then a third `under` the *first* of them, so creation order and
  tree order diverge (span 0's own child is span 2, not span 1). Catches an
  index assigned by tree position rather than by creation order. Asserts
  all three spans' own index and parent by substring, in creation order:
  the two roots' indices with a `null` parent, the child's index with the
  first root's own index as its parent. Covers both
  `AnEmittedSpanNamesItsOwnIndexAndItsParent` and
  `ARootSpansEmittedEntryLeavesTheParentNull`.
- `an_emitted_span_carries_its_name_file_line_claims_and_outcome` —
  `trace_span_json` over a span given a fixed file/line through a new `at`
  test-support modifier, its file written Windows-style, `src\auth.rs`,
  expecting the JSON substring `src\\auth.rs` — the one case where `escape`
  reaches a value carrying its own literal backslash rather than one
  `escape` itself introduces — citing two claims (the `"claims"` array's own
  two-entry case) and carrying two recorded fields through the existing
  `carrying` modifier — one of them a value with an embedded quote, so
  `escape`'s own reach into a span's recorded value is asserted here too,
  not only on a bare string passed to `escape` directly — asserted as one
  exact JSON object, `` closed(span, "Ok(\"alice\")") `` rather than left to
  unwind, expecting the JSON substring `"Ok(\"alice\")"` for `"outcome"` —
  the same hand-written `Ok(<value>)` convention `closed_ok`'s own fixture
  already uses (`"Ok(Account)"`, mod.rs:1377), given an embedded quote here
  so a closed outcome carrying one is asserted too, not only a `null` one;
  the two fields prove
  `AnEmittedSpanCarriesItsFieldsJoinedAtTheSeparator`'s own join in the same
  assertion, rather than a case of its own that could pass with one field
  and no join at all.
- `an_emitted_field_with_no_special_character_is_unchanged` — `escape`
  called on a plain string and, separately, on a single space (`U+0020`
  exactly): the boundary case, since a body written with `<=` instead of
  `<` would escape a space too and this is the one assertion that would
  catch it. A third assertion, `escape("\u{7f}\u{85}") == "\u{7f}\u{85}"`:
  DEL (`U+007F`) and a C1 control (`U+0085`) both pass through unchanged,
  since only a character below `U+0020` is escaped — the assertion an
  `is_control()`-based body would fail, `char::is_control()` answering
  `true` for both.
- `an_emitted_field_escapes_a_special_character` — `escape` called on a
  string carrying a quote, a backslash and a character below `U+0020`
  together, asserted as one exact string.
- `a_recorded_span_carries_the_file_and_line_it_was_opened_with` — **one**
  validator function holding two cases through real `tracing`, alongside
  `Capture`'s other cases (not a pair of functions — see the count above).
  The positive: a `span!` macro invocation whose own `file!()`/`line!()` are
  known at the call site (`line!() + 2`, the invocation two lines below
  where `expected_line` is bound), asserted against the recorded span's
  `file`/`line`. The negative, for
  `ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero`: `Capture`'s
  own `new_span` called directly with an `Attributes` built from
  `LID_META` — the interest case's own fixture, whose file and line are
  both `None` — rather than through a `span!` macro, which always
  supplies both; asserting the recorded span's `file` is empty and its
  `line` is `0`. Both cases are red against Phase 3's placeholder
  (`"unset"`/`u32::MAX`, which matches neither the real call-site values
  nor the empty-and-zero ones), not by a panic.

Measured directly, in a throwaway worktree carrying this whole design: all
thirteen cases compile and pass against the implementation below. Run
against Phase 3's skeleton — all six new leaves reverted to a literal
`todo!()` body, including `persist` itself, and `Capture::new_span`'s two
placeholder fields set to `file: String::from("unset"), line: u32::MAX` —
every case that calls one of the six `todo!()`'d leaves, directly or
through `persist`'s own call, panics; `report`'s own five existing cases
are unaffected, since `report`'s body stays unrewritten through Phase 5;
and the two `a_recorded_span_carries_the_file_and_line_it_was_opened_with`
cases fail their assertions against the placeholder value rather than
panicking, for both the file/line-present claim and the empty-and-zero
one. All thirteen are red, for the reason "no red set can express" is
answered above.

### Phase 7: leaves

One seat, one run: the six `todo!()` leaves are implemented to the bodies
"The design" and "Format" show; `Capture::new_span`'s two placeholders are
replaced with `metadata.file().unwrap_or_default().to_string()` and
`metadata.line().unwrap_or_default()`; and `report` gains its one new
statement, calling `persist` with the three inline reads shown above before
answering `text` unchanged. All three land together, the same reasoning the
no-object amendment's own Phase 7 gives: the dispatch cannot be proven
without the leaves it calls, and `new_span`'s two new claims cannot go
green while `report`'s own claims would panic against a half-wired capture.
**This phase also updates `report`'s own doc comment** to describe the
persist call, since no phase after this document's own Phase 1 edits
`lld.md` again and the doc comment is code, not this file.

Every measurement below was run in a throwaway `git worktree add` off this
branch, mirroring this design exactly, then discarded; each command and its
answer are given so a reader can rerun either.

**Tests.** `cargo test -q -p lid-rs --lib`: 151 passed, 0 failed, 1 ignored
(the `#[ignore]`d `trace_document_is_fresh` regen helper), after one regen
pass (`cargo test -q -p lid-rs --lib -- --ignored regen`) to settle the
citation-line shift this amendment's own additions cause — the well-known
"gate is red between Phases 3 and 5" / regen-window pattern, not a defect.

**Clippy.** `cargo clippy -q --all-targets -- -D warnings`: exit 0, no
output.

**Doc.** `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -q --no-deps --document-private-items`:
exit 0; every doc link this amendment
adds resolves, including the two added to `spec.rs`'s own module doc above
— `Span`'s own two field doc comments link
`spec::ASpanOpenedWithNoFileOrLineRecordsAnEmptyFileAndLineZero` module-
qualified, since an unqualified `[`Name`]` from inside `validate::` does
not resolve into its own `spec` submodule.

**Conform.** `cargo run -q -p cargo-lid-rs -- conform`, filtered to lines
beginning `lid_rs::validate::`: twelve finding lines over nine distinct
claim names both before and after this amendment lands — diffed against
the same command run on the unmodified branch tip, the two twelve-line
sets agree line-for-line once both are sorted (conform's own line order is
build-dependent, not a stable ordering to diff raw). `validate` stays at
nine, per the Citations measurement above; this amendment adds no new
finding and removes none.

**Shape.** `cargo run -q -p cargo-lid-rs -- shape`, reading
`lid-rs/docs/intent/shape.md`'s two summary tables: `validate`'s Findings
row stays `| validate | warn | 7 |`, its own seven A/V lines (three Rule-A,
four Rule-V) the same seven, sorted, as the unmodified branch tip's — none
of this amendment's six new items appears in either list, so none is a
Rule-A "routing as leaf" case, none trips Rule B (a public unpinned leaf),
and none trips Rule V (a flow function with a denied parameter
type, `write_trace`'s three `&str` parameters included, closed by
measurement: `write_trace` is leaf, so Rule V never reaches it, and no
signature change was needed). `validate`'s Pinned row rises from 12 to 13
— `persist` alone, the one new `pub` item, `#[leaf]`-pinned.

`report`'s own verdict was read directly through `lid_rs_shape::classify`,
called from a temporary `#[test]` given a throwaway `[dev-dependencies]`
edge onto `lid-rs-shape` (a dev-dependency cycle Cargo permits since it is
never needed to build the library `lid-rs-shape` itself depends on; both
edits reverted immediately after), since a normal dependency would be the
cyclic one Deferred 3 already names: unchanged, `flow: false` and
`first_failed: Some(1)` (F1), `marked_leaf: true` — the new `persist(...)`
call is itself an admitted call form and does not flip `report` to flow.
Every other item's own first-failed rule, measured the same way: `escape`
F1 (a `for` loop is neither an admitted call nor F2's decision structure);
`trace_file_name` F6 (its one statement is a bare `format!()`, outside this
workspace's own `allow_macros = ["todo", "unimplemented"]`); `trace_contents`
F6 (its own tail statement is a `format!()`, the same reason as
`trace_file_name`); `write_trace` F3 (`std::fs::write`'s first argument is
`Path::new(dir).join(trace_file_name(..))`, a method call taking a
non-empty argument, which is outside F3's admitted accessor-chain form);
`persist` F1 (the `if let` triple-`Some` dispatch is neither an admitted
call nor, having no `else`, F2's two-way structure); `new_span` unchanged,
F1. **`trace_span_json` measures F3, not F1**: its own body reads
`span.parent`'s and `span.outcome`'s `Option`s through `.map_or(..)`, each
a method call taking a non-empty argument (a closure), which is outside
F3's admitted accessor-chain form the same way `write_trace`'s `.join(..)`
call is — a different shape than a `match` bound by `let` would have given,
and stated here as measured rather than assumed from the shape the
function could as easily have taken.

The span `#[implements]` opens for `Capture` and the site both need was
measured the same way, calling `crate::graph::graph_orphans` — a function
outside `validate`, since `Capture::enabled` excludes spans opened from
inside this module itself — under `recorded(..)`: the recorded span's
`file` and `line` are `"lid-rs/src/graph/mod.rs"` and `41`, the
`#[implements]` attribute's own line on `graph_orphans`, not
`lid-rs-macros/src/expand.rs`'s internal location inside `span_around`'s
expansion. This is why `Span` gains `file`/`line` at all: K2's own reader
and `lid-rs-site` (Deferred 3's own note above, and `trace/lld.md:322`)
both need the call site a claim's implementer sits at, not the macro's.

**Mutants — the real gate, not a hand-scoped `-F`.** `cargo run -q -p cargo-lid-rs -- mutants`
(the project's own configured scope, `--in-diff`
against `main` by default, which includes this amendment's own uncommitted
changes): exit 0. Eighteen mutants across seven groups — six `Traced`
groups (the validators of a cited function's own citations) and one
`ModuleFallback` group (the validators of any claim implemented anywhere in
`validate/mod.rs`, which is where an uncited function's own mutants are
tried): seventeen caught, one unviable, **zero missed, in every group**.

| Group | Plan | Mutants | Result |
|---|---|---|---|
| 0 | `Traced` — the two escape cases | 7 | 7 caught |
| 1 | `Traced` — the twelve cases citing `persist` | 1 | 1 caught |
| 2 | `Traced` — the two span-entry cases | 2 | 2 caught |
| 3 | `Traced` — the one file-naming case | 1 | 1 caught |
| 4 | `Traced` — the four file-content cases | 2 | 2 caught |
| 5 | `Traced` — `report`'s own five existing cases | 2 | 2 caught |
| 6 | `ModuleFallback` — every case in the module (uncited functions' own mutants try here) | 3 | 2 caught, 1 unviable |

This amendment's own six new functions between them account for fifteen of
the eighteen mutants (`report`'s own five existing cases in group 5 and
`new_span`'s own whole-function replacement in group 6 are the other
three, both pre-existing). `escape` alone gets seven (group 0): its own
match arms and comparison-guard variants, not a single whole-function
replacement. Each of its three siblings that returns a `String` —
`trace_file_name`, `trace_span_json`, `trace_contents` — gets exactly two,
the whole-function value replacement `cargo-mutants` tries on a
`String`-returning leaf (`String::new()` and `"xyzzy".into()`). Each of its
two siblings that returns `()` — `write_trace`, `persist` — gets exactly
one, the same replacement tried on a unit-returning leaf:
`7 + 2 + 2 + 2 + 1 + 1 = 15`. Every one of the fifteen is caught. The one unviable mutant is
`` lid-rs/src/validate/mod.rs:316:9: replace <impl tracing::Subscriber for Capture>::new_span -> Id with Default::default() ``,
in group 6 — `new_span`'s own whole-function replacement, unviable because
`tracing::span::Id` carries no usable `Default`, the same family check 12
already predicts elsewhere in this document for a non-`Default` return. It
predates this amendment (`new_span` is not one of its new items) and
surfaces here only because the `ModuleFallback` group covers the whole
file. No mutant of `new_span`'s own two new claims is tried at all: the
only mutant `cargo-mutants` generates for it is the whole-function
replacement above, which is unviable regardless of which fields the
function sets — the two claims are proven only by the failing-first tests
above, the same limit check 12 already has elsewhere for a struct-literal
field (`Tally`'s `as_array` ordering, unobserved for the same reason).

### Not in this change

- **`cargo-lid-rs`'s reader and join (K2).** Reading the files this
  amendment writes and answering check 25 from their union is a separate
  slice, reserved by Deferred 3's own narrowing above.
- **The TOML-to-`LID_RS_CAPTURE` wiring.** README §7's `capture = "target/lid/traces"`
  key is read by nothing yet — **not** a nested-key
  reader gap: `cargo-lid-rs/src/phase/policy.rs:340`'s `min_inputs_env`
  already reads `[workspace.metadata.lid_rs.runtime]`'s own flat
  `min_inputs` key this same way and pairs it with `LID_RS_MIN_INPUTS`, so a
  `capture_env` reading `capture` the same way and pairing it with
  `LID_RS_CAPTURE` is a small, precedented addition, not a reader that
  remains to be built. It is K2's to write, not this document's, because
  `cargo-lid-rs` is in no path row of this slice.
- **Clearing a stale trace between runs.** A rerun overwrites the same path
  (`write_trace` calls `std::fs::write`, not append), but a validator that
  stops being cited leaves its old file behind — clearing it is K2's.
- **Recording real parameter and outcome values.** `Span`'s new `file`/`line`
  fields are metadata, not the typed recording Deferred 10 still owes;
  nothing here narrows that deferral.
- **The `warn`-to-`deny` flip.** Deferred 8, unaffected.

### Landing obligations

HLD row 20's own "Not delivered" list (`hld.md:200`) names "trace
persistence" — grepped, the only place either document uses that exact
phrase. A main-session `docs:` commit after Phase 7 narrows it rather than
removing it outright: **the writer lands here; the reader — the union and
the join over these files into check 25 — is K2's**, so the row's own text
becomes "check 25's reader (K2)" in place of "trace persistence", not
silence implying both halves shipped. Check 25 itself stays listed, per
Deferred 3's own narrowing above. README's §12 "Not built" paragraph
(`README.md:1933-2030`) is unaffected — grepped for "persist" across README,
the word appears nowhere in that paragraph, so no sentence there is made
false by this gap closing. README §7's own `capture` key
(`README.md:1250`) needed no edit before this amendment and needs none
after: `LID_RS_CAPTURE` is a transport between two halves of the toolchain,
the same reading burn-down 3.1 already gave `LID_RS_MIN_INPUTS` — a
documented surface would be a key README does not yet read from anywhere,
which is a different gap (Not in this change, above).

## Amendment 2026-09-27 (recorded parameters)

This is the reading half of a split announced by this document's own
Decisions table (below the wire contract): `distinct_inputs` and `render` are
rewired to a wire field named `lid.param.<name>` — the parameter's own
identifier, and the value `Traceable::record` writes for it — in place of
`lid.noun.<n>`, the parameter's noun name alone. **Nothing here calls
`Traceable::record` from a span.** That is a `lid-rs-macros` change, touching
every `#[implements]` site in the workspace, and it lands after this one. This
amendment is green alone: no span carries `lid.param.<name>` yet, so
`distinct_inputs` stays exactly as unsatisfiable by a real trace as it is
today, for the same reason (Deferred 7).

Three things change, all in `lid-rs/src/validate/`: the wire contract's own
row (above), `distinct_inputs`'s two claims, renamed and reworded, and
`render`'s one new claim, printing what `distinct_inputs` now reads.
Persisted traces (K1) need no change at all — see the Decisions table row
above and "Not in this change" below.

### The design

**`distinct_inputs`** keeps its signature and its shape; only the field
prefix and the claims it carries change:

```rust,ignore
#[implements(
    spec::TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters,
    spec::TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters,
)]
#[leaf]
pub fn distinct_inputs(trace: &Trace, spec: &SpecMeta) -> bool {
    let read: Vec<Vec<&str>> = citing(trace, spec)
        .iter()
        .map(|span| {
            span.fields
                .iter()
                .filter(|(name, _)| name.starts_with("lid.param."))
                .map(|(_, value)| value.as_str())
                .collect()
        })
        .collect();
    read.iter().collect::<BTreeSet<_>>().len() == read.len()
}
```

The comparison drops each field's own name and compares only the ordered list
of values, exactly as today — spans citing one claim share one signature, so
the wire contract's own ordering guarantee (above) makes two calls' recorded
values comparable position-by-position without needing the parameter names
alongside them.

**`line`** gains one segment, built the same way its outcome segment already
is — a zero-or-one-item iterator extended onto `parts`, not a branch:

```rust,ignore
#[implements(
    spec::TheRenderedTreeSetsAChildSpanBelowItsParent,
    spec::TheRenderedTreeNamesTheClaimBesideTheSpanThatCitesIt,
    spec::TheRenderedTreeNamesEachSpansRecordedOutcome,
    spec::TheRenderedTreeNamesEachSpansRecordedParameters,
)]
fn line(trace: &Trace, index: usize, specs: &[&SpecMeta]) -> String {
    let span = &trace.spans[index];
    let params: Vec<String> = span
        .fields
        .iter()
        .filter_map(|(name, value)| name.strip_prefix("lid.param.").map(|name| format!("{name} = {value}")))
        .collect();
    let mut parts = vec![span.name.clone()];
    parts.extend((!params.is_empty()).then(|| params.join(", ")));
    parts.extend(span.claims.iter().map(|claim| format!("{claim}{}", mark(trace, specs, claim))));
    parts.extend(span.outcome.iter().map(|outcome| format!("→ {outcome}")));
    format!("{}├─ {}", "   ".repeat(depth(trace, index)), parts.join("  "))
}
```

`params` is built inline rather than through a shared helper, the same
reading `optional` and `state_driven` already give their own `lid.feature`/
`lid.state` filters: each rule and each rendering step owns its own field
selection rather than sharing one, since the three prefixes name three
different things a caller might ask about. A value containing a `,` or a `=`
of its own — `Traceable::record`'s own output, never escaped by this
function — is printed exactly as written, the same "no special case" rule
`escape` follows one layer down at persistence.

### Facts, measurements taken for this amendment

| Fact | Where |
|---|---|
| `tracing_core::field::ValueSet::record` visits its held slice — `Values::Explicit`'s `&[(&Field, Option<&dyn Value>)]` or `Values::All`'s zip with the field set — in the order given, filtering only by callsite identity and presence, never reordering | `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tracing-core-0.1.36/src/field.rs:1068-1089` (the workspace's own pinned version, `Cargo.lock:797`) |
| `Span::fields` is populated by `Fields::take` inside `Capture::new_span`'s call to `attrs.record(&mut Fields { .. })`, which is exactly `ValueSet::record` above — so the order a real span's fields arrive in this slice is the order the `span!` invocation that opened it named them, whatever that invocation's own author (the emission) chooses | `lid-rs/src/validate/mod.rs:317-331` (`new_span`), `:219-225` (`Fields::take`) |
| `trace_span_json`'s `"fields"` string is built from `span.fields` directly, with no read of any field's own name against `"lid.noun."`, `"lid.param."`, or any other prefix — every pair is joined and escaped whatever it is named | `lid-rs/src/validate/mod.rs:900-923` |
| `escape` escapes a quote, a backslash, and every character below `U+0020` (which includes a tab, `0x09`, and a newline, `0x0a`) — measured directly: a scratch program reproducing `escape` and the `SEPARATOR`-join round-tripped a value containing all three plus a quote through a hand-written JSON-string decoder, recovering the original bytes exactly | `lid-rs/src/validate/mod.rs:860-879`; the scratch program was written, run and discarded for this amendment, not committed |
| `optional` and `state_driven` each filter `span.fields` inline for their own field name (`"lid.feature"`, `"lid.state"`), with no shared helper between them or with `distinct_inputs` | `lid-rs/src/validate/mod.rs:547-563` |
| README §6.4's worked block places the parameter list immediately after the span's name, in the position `[flow]` will eventually stand beside, before any claim name | `README.md:1153` |

### Claims

Three claims: two renamed and reworded, one new.

```rust,ignore
/// When [`distinct_inputs`](fn@crate::validate::distinct_inputs) is given a
/// [`Trace`](crate::validate::Trace) in which the spans citing the claim carry
/// differing `lid.param` fields, it shall be satisfied.
#[derive(Spec)]
pub struct TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters;

/// The name [`TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters`]
/// carried while the wire contract's field was `lid.noun.<n>`, a parameter's
/// noun name rather than its recorded value. The alias registers no claim, so
/// the graph sees only the claim it points at; every citation of this name
/// warns with its replacement.
#[deprecated = "replaced by TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters"]
pub type TheDistinctInputsRuleIsSatisfiedByDifferingNouns =
    TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters;

/// When [`distinct_inputs`](fn@crate::validate::distinct_inputs) is given a
/// [`Trace`](crate::validate::Trace) in which two spans citing the claim carry
/// the same `lid.param` fields, it shall not be satisfied.
#[derive(Spec)]
pub struct TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters;

/// The name [`TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters`]
/// carried while the wire contract's field was `lid.noun.<n>`. Same reason as
/// its sibling alias above.
#[deprecated = "replaced by TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters"]
pub type TheDistinctInputsRuleIsNotSatisfiedByRepeatedNouns =
    TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters;

/// When [`render`](fn@crate::validate::render) is given a
/// [`Trace`](crate::validate::Trace) holding a span that recorded a
/// parameter, the line it carries for that span shall name that parameter
/// and the value [`Traceable::record`](crate::vocab::Traceable::record)
/// wrote for it.
#[derive(Spec)]
pub struct TheRenderedTreeNamesEachSpansRecordedParameters;
```

All three sentences were compiled, standalone, against this branch during
this amendment's own drafting — appended to `validate/spec.rs`, checked with
`cargo check -q -p lid-rs --all-targets`, exit 0, then reverted before this
document was committed, leaving no trace of the spike in the tree.

Both aliases point directly at the live struct, never at each other or at a
further alias — the shape `lid-rs/src/graph/spec.rs:154-156` already
establishes and the reason a `#[deprecated]` type alias does not suppress its
own warning through a second one (it is a warning on the *use* of the old
name, not on the alias declaration itself, so a chain would still warn at
every real citation, just under a name one hop further from the one that
compiles).

### Citations

- `distinct_inputs` carries its own renamed pair — unchanged in shape, just
  the two struct names.
- `line` carries its existing three claims plus
  `TheRenderedTreeNamesEachSpansRecordedParameters`, and `render` carries the
  same new claim too, beside its own two existing ones — measured, not
  assumed, below.

Check 20 (S2-op) requires the actor a claim's own doc names to cite that
claim itself, the same reading the "### Citations" section under "Amendment
2026-09-26 (K1: trace persistence)" above already establishes for `persist`.
The same reading applies here, measured the same way: citing
`TheRenderedTreeNamesEachSpansRecordedParameters` only on `line` left the
validate-specific findings a `cargo lid-rs conform` run reports at ten, one
over this slice's own baseline of nine, the new one an S2-op finding reading
"the actor `crate::validate::render` does not cite the claim" — the claim's
own doc (above, under "Claims") names `render`, not `line`, as its actor. So
the claim is cited on both:

- `render` carries `TheRenderedTreeNamesEachSpansRecordedParameters` beside
  its own two existing claims — a mutation to `render`'s own body, which
  only joins `line`'s output across every span ("The design" above), is what
  check 20's actor reading needs caught, redundantly with the leaf whose
  mutation check 12 actually needs to catch.
- `line` carries it too, alongside its existing three claims — the same
  redundancy `persist` and its private leaves already carry above. `line` is
  where the claim's own behaviour actually lives, and check 12 runs only the
  validators of a *mutated function's own* cited claims, so the claim has to
  be on `line` as well for a mutation to `line`'s body to be caught at all.

### Phase 2: claims

Renames `TheDistinctInputsRuleIsSatisfiedByDifferingNouns` and
`TheDistinctInputsRuleIsNotSatisfiedByRepeatedNouns` in `validate/spec.rs`,
adds the two `#[deprecated]` aliases beside them, and adds
`TheRenderedTreeNamesEachSpansRecordedParameters` as a new struct. No other
sentence in `spec.rs`'s module doc is touched by this amendment: grepped for
`lid.noun` and `Nouns` across the file, the only occurrences are the two
struct doc comments this Phase renames.

### Phase 3: skeleton

**The no-body-change rule, stated explicitly because no other rule of this
document says it:** every function this phase touches keeps its current
body, unedited, byte for byte. Only a citation list, a struct name inside
one, or a doc comment named below may change. Setting `distinct_inputs`'s
body to `todo!()` would panic every `#[validates]` test in the workspace —
`report`'s own check-24 evaluation runs inside every validator's capture, so
every red-green boundary in every crate would move to this phase's own
commit — and leaving the body as *working, unmigrated* code is what keeps
that boundary where README §8 puts it: at the phase that actually changes
the behaviour.

Repoints `distinct_inputs`'s own `#[implements]` list to the two renamed
structs. The function's body is **not** touched here — it still filters
`"lid.noun."`, unchanged — because Phase 5 needs a body that has not yet
learned the new field name to redden against (below). Adds
`TheRenderedTreeNamesEachSpansRecordedParameters` to `line`'s `#[implements]`
list, `line`'s own body also left unchanged. `cargo check` passes: both
functions still compile, citing struct names that now exist. Nothing at this
phase is itself a new decision needing a claim — the citations are wiring,
not behaviour.

**This phase does not also add the claim to `render`'s own `#[implements]`
list.** `render` needs it too, for check 20's S2-op reading ("Citations"
above), but Phase 3's own check is `cargo check` alone, which does not run
`cargo lid-rs conform` and so cannot see an S2-op gap; the omission compiles
clean and passes this phase's own check regardless of which function carries
the citation. Phase 7 (below) is where `render` actually gains it, at the
point the full gate first runs `conform` over this amendment's own citations.

**Beside the production citation, this phase also renames the existing test
that exercises it:** `the_distinct_inputs_rule_is_satisfied_by_differing_nouns`
becomes `the_distinct_inputs_rule_is_satisfied_by_differing_recorded_parameters`,
and its `#[validates]` list is repointed from the two deprecated names to the
two live structs. This has to happen at Phase 3, not Phase 5: the moment
Phase 2 renames the structs, the old names are `#[deprecated]` aliases, so
the test's own citation of them warns, and `cargo clippy -- -D warnings`
fails from Phase 3 onward until every citation is repointed — the test module
lives in the same file `mod.rs` that carries the production repoint, so
leaving it for Phase 5 would mean a phase in between where clippy cannot
pass. Renaming the test also keeps check 14 satisfied: a validator's own name
must match one of its cited claims, and a test still named for "nouns" citing
two structs named for "recorded parameters" would not. **The test's body is
left alone at this phase, the same rule as `distinct_inputs`'s own** — its
fixtures still build `"lid.noun.0"`-tagged spans, unchanged, so the test
still passes `cargo check` and still exercises the same (unmigrated) claim it
always did, under its new name.

**Two doc comments this phase corrects, because they merely name a field
format as an example and describe no function's own changing behaviour** —
the same reasoning `Fields::take`'s neighbours in this file already apply
(a mechanical fact, safe to state as soon as the wire contract's row above
says it, not tied to when any one function's body catches up):

- `Span::fields`'s own doc comment (the struct field, `mod.rs:135-136`).
  Current: "Every other field the span carried — `lid.noun.<n>`,
  `lid.feature`, `lid.state` — as name and value, in the order
  they were recorded." New: "Every other field the span carried —
  `lid.param.<name>`, `lid.feature`, `lid.state` — as name
  and value, in the order they were recorded."
- `Fields::take`'s own doc comment (`mod.rs:207-211`). Current: "`lid.claims`
  is the cited claims, split at the unit separator by [`cited_claims`];
  `lid.outcome` is what the body closed with; and every other field the
  contract names — `lid.noun.<n>`, `lid.feature`,
  `lid.state` — is kept under the name it was recorded with, for the
  rules that read it." New: the same sentence with `lid.param.<name>`
  in place of `lid.noun.<n>`.

### Phase 4

None. Neither function gains a new layer to descend into: `distinct_inputs`
and `line` are both already whole leaves, and this amendment changes what one
filters on and what the other prints, not their shape.

### Phase 5: validators, and the fixture that must vary both dimensions

**`the_distinct_inputs_rule_is_satisfied_by_differing_recorded_parameters`
(Phase 3's new name for the test) is rewritten here to carry the fixture the
rename needs — its citations already point at the two live structs, but its
body still builds `"lid.noun.0"`-tagged spans until this phase.** Its
`differing` fixture becomes `ubiquitous_spans(2)` (see below — moved to
`lid.param.0` by this same phase), and its `repeated` fixture keeps its own
shape, `"lid.param.0"` in place of `"lid.noun.0"`, both spans still carrying
the same value. **This is genuinely red against Phase 3's unmodified body,
measured directly** (the scratch program above, reused): the `differing`
fixture, now carrying `lid.param.*` fields with differing values, answers
*unsatisfied* against the still-`"lid.noun."`-filtering body — every span's
extracted set is empty, so all spans compare equal — where the renamed claim
demands *satisfied*. This is a real failing-first case, not a manufactured
one: the 2026-09-25 amendment's own Decision row rejected a rename with
nothing left to redden; this rename is not that case, because the underlying
filter genuinely still needs to change.

**Confirm the red is on this assertion and no other, by reading the failure,
not merely by seeing the test fail.** `phase-check 5` passes on any red at
all — a validator that fails for an unrelated reason, or one that still
asserts the old behaviour and happens not to compile, would satisfy it just
as well. Run the renamed test alone, filtered by its own name, and read the
panic: it must name the `differing` assertion
(`assert!(distinct_inputs(&differing, &UBIQUITOUS))`), not the `repeated` one
beside it and not a compile error.

**The same test also carries the trap the wire contract's rename must
survive, built by struct update from `differing` rather than as an
independent literal — the same two span values, `"Noun0"`/`"Noun1"`, with
only the field name changed from `lid.param.0` back to `lid.noun.0`.** That
is what makes it a *trap* rather than an ordinary negative: the values still
differ, so a body still reading `"lid.noun."` would wrongly answer
*satisfied* on it, exactly as it does on `differing` itself, and this is what
`TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters`'s own
sentence already covers — "carry the same `lid.param` fields", which two
spans with no `lid.param` field at all satisfy vacuously, both being empty.
Measured, both ways: against the corrected `"lid.param."`-filtering body
neither span has a matching field, so both extracted sets are empty and the
trace is correctly unsatisfied; against a body that never migrated off
`"lid.noun."`, the same fixture wrongly answers *satisfied*. A case that only
ever supplies `lid.param.*` fixtures cannot catch a body that silently kept
reading the old prefix, since such a body would just see nothing on every
span and always answer *unsatisfied* — indistinguishable, on that fixture
alone, from a correct implementation reading no legacy trace at all. Varying
*which* prefix a fixture's fields carry, not only what values they hold, is
what closes that gap; varying only that one field, and building the trap
from the positive fixture rather than from scratch, is what stops a body
keyed on some other difference between the two fixtures from passing by
accident. This case is not a new claim: it is additional coverage of the
existing negative claim, which a new claim would only restate.

**`line`'s validator for the new claim is genuinely red against Phase 3's
unmodified body**: a fixture with one span carrying two `lid.param.*` fields
asserts the exact line `{name}  store = CredentialStore, creds = {value}`
(the format the Decisions table above fixes); today's unmodified `line`
prints no such segment, since nothing in its body reads `lid.param.` yet. A
second case, a span with no `lid.param.*` field at all — every span in every
other fixture in this file, and every real span today — asserts the line is
**byte-identical** to what `line` prints without this amendment, proving the
empty case adds nothing rather than an empty segment or a stray join.

**`ubiquitous_spans`'s own tag moves to the new wire contract at this same
phase, and it is shared by tests beyond this one.** It tags every span
`"lid.noun.0"` today (`mod.rs:1664`); this phase changes that literal to
`"lid.param.0"`, keeping the differing `"Noun{n}"` values unchanged, and
makes the same substitution at the two inline `"lid.noun.0"` literals inside
`the_ubiquitous_rule_is_satisfied_by_its_three_rules_together`'s own
`repeated`/`unwound` fixtures (`mod.rs:1862`, `:1864`) so that test's own
citations of the *other* claim it validates keep meaning what they did.

**This move makes two tests genuinely, expectedly red from this phase until
Phase 7, and neither is this change's own claim to fix:**
`the_ubiquitous_rule_is_satisfied_by_its_three_rules_together`'s own
`assert!(ubiquitous(&satisfied, &UBIQUITOUS), ..)` (its `satisfied` fixture
is `ubiquitous_traces().0`, built from `ubiquitous_spans`) and
`a_satisfied_rule_is_no_finding`'s assertion that no arm, `UBIQUITOUS`
included, carries a finding — both rely on `distinct_inputs` reading the
tag `ubiquitous_spans` now carries, and until Phase 7 flips the filter,
`distinct_inputs` still reads `"lid.noun."` and finds nothing on a
`"lid.param.0"`-tagged span, so `ubiquitous` answers unsatisfied where both
tests expect satisfied. `phase-check 5` reports only the change's own red
set — the claims whose `struct` line was added since the last gate — so this
collateral red, on claims this change does not touch
(`TheUbiquitousRuleIsSatisfiedByItsThreeRulesTogether`,
`ASatisfiedRuleIsNoFinding`), does not block Phase 5's own check. It is named
here so a reader of a red `cargo test` between Phase 5 and Phase 7 finds the
reason rather than mistaking it for a regression, and Phase 7's own run
(below) is where both go green again.

### Phase 7: leaves

One seat: `distinct_inputs`'s filter string changes from `"lid.noun."` to
`"lid.param."`; `line` gains the `params` segment "The design" shows. Both
land together because they are independent leaves with independent red
cases, and nothing about wiring one constrains the other.
`cargo lid-rs shape` is expected unchanged for both — neither gains a decision structure,
`distinct_inputs` keeps its existing `#[leaf]` pin, and `line` stays private
and unpinned exactly as it is today, so rule B does not reach it either way.

`cargo test --lib` is expected to return to fully green here: the two
collateral tests Phase 5 named
(`the_ubiquitous_rule_is_satisfied_by_its_three_rules_together`,
`a_satisfied_rule_is_no_finding`) read `distinct_inputs` through `ubiquitous`,
and the filter flip is exactly what makes them satisfied again.

This phase also adds `TheRenderedTreeNamesEachSpansRecordedParameters` to
`render`'s own `#[implements]` list, beside its two existing claims —
"Citations" above measures why: `cargo lid-rs conform`, run as part of this
phase's own gate, is what first exposes the S2-op gap Phase 3 could not see,
so this is where it is fixed, not before.

**Two doc comments this phase corrects, because each describes what its own
function currently does or cannot do, and neither sentence is true until the
body changes here** — the same reasoning the 2026-09-25 amendment already
gives for rewriting `event_driven`/`unwanted`'s doc comments at the phase
that rewrites their bodies, not before:

- `distinct_inputs`'s own doc comment (`mod.rs:614-618`). Current: "Whether
  the spans citing the claim carry differing `lid.noun.*` fields. It
  cannot be satisfied by a real trace until a `Traceable` recording
  method exists — a span records a parameter's noun, not its value, and
  every call of one signature records the same nouns. That is the LLD's
  Deferred 7 and the reason [`LEVEL`] arrives at [`Ramp::Warn`]." New:
  "Whether the spans citing the claim carry differing `lid.param.*`
  fields. It cannot be satisfied by a real trace until a span actually calls
  `Traceable::record` — the wire contract names the field, but nothing
  in the workspace emits it yet, so every call of one signature carries the
  same empty set. That is the LLD's Deferred 7 and the reason [`LEVEL`]
  arrives at [`Ramp::Warn`]."
- `render`'s own doc comment (`mod.rs:662-665`). Current: "The `[flow]`
  marker and the `[redacted]` field of README §6.4's worked output are
  the LLD's Deferred 6 — the first needs `lid-rs-shape`'s
  classification, which is behind a package cycle, and the second needs the
  policy attributes. The column the marker will stand in is left." New: "It
  also prints each span's recorded parameters, `name = value` pairs
  comma-separated, immediately after the span's name — a column that is
  empty on every trace today, since nothing yet emits a `lid.param.*`
  field. The `[flow]` marker of README §6.4's worked output is the
  LLD's Deferred 6: it needs `lid-rs-shape`'s classification, which is
  behind a package cycle. The column it will stand in is left."

### Not in this change

- **The emission.** No `#[implements]` site anywhere in the workspace calls
  `Traceable::record` from a span, and no bound exists yet to make one do so.
  That is the change this document's own Decisions table and Deferred 7
  point at, landing after this one.
- **Persisted traces (K1).** Verified, not changed — see the Decisions table
  and the Facts above: `trace_span_json` already carries whatever
  `Span::fields` holds, under whatever name, escaped the same way regardless.
- **The `[flow]` marker.** Deferred 6's other half, unaffected — it needs
  `lid-rs-shape`'s classification, behind the package cycle Deferred 3 names.
- **The `warn`-to-`deny` flip.** Deferred 8, unaffected: this amendment adds
  and renames claims but changes nothing about when a finding fails a test.
- **Receivers, marks, and `RECORDED = false`.** All three are properties of
  what the emission chooses to record, stated in the wire contract's own row
  above as a contract this slice reads by, not a behaviour this slice
  produces.

### Landing obligations

**The search, redone over the whole workspace, not only `validate/`.** Run
from the worktree root:

```text
git grep -n "lid\.noun" -- . ':!target'
git grep -n -E "DifferingNouns|RepeatedNouns" -- . ':!target'
```

Every hit and its disposition:

- `lid-rs/src/validate/lld.md` — this document's own text: the wire-contract
  row, the Decisions table's new rows, Deferred 6 and 7 (all narrowed above),
  the Facts table, the Claims block (the two aliases' own doc comments
  correctly describe the retired name), the Phase 2/3/5/7 sections above, and
  the Shape table's `distinct_inputs` row. All either state the change
  directly or refer to the retired name by name on purpose (an alias's own
  doc, a "renamed from" sentence). One exception, corrected by this same
  revision: the Decisions table's earlier "A span records a parameter's
  noun, not its value" row (below the wire contract) quoted the retired field
  name in its own "Chosen" cell with no note that this amendment supersedes
  it — annotated below.
- `lid-rs/src/validate/mod.rs:135`, `:210` (`Span::fields`, `Fields::take`
  doc comments), `:614-618` (`distinct_inputs`'s own doc comment), and the
  `render` doc comment at `:662-665` — named and rewritten above, at Phase 3
  or Phase 7 as stated there.
- `lid-rs/src/validate/mod.rs:631` — `distinct_inputs`'s own filter string,
  Phase 7's edit, already in "The design" above.
- `lid-rs/src/validate/mod.rs:1664` (`ubiquitous_spans`), `:1862`, `:1864`
  (`the_ubiquitous_rule_is_satisfied_by_its_three_rules_together`'s own
  fixtures), `:1973`, `:1974` (the renamed test's own `repeated` fixture) —
  all named above, at Phase 5.
- `lid-rs/src/validate/mod.rs:2416`, `:2427` — the K1 trace-persistence
  test's own JSON-escaping fixture, which tags a span `"lid.noun.0"` as an
  arbitrary example field beside `"lid.state"`. Unaffected: this case tests
  `trace_span_json`'s escaping of *any* field generically, reads no field
  name against a prefix, and needs no change for this amendment to be
  correct — renaming the literal would cost a test edit for no coverage
  gained, so it is left as this amendment's own "not in this change".
- `lid-rs/src/validate/spec.rs:477`, `:483` — the two struct doc comments
  Phase 2 rewrites in place (already in "Claims" above); not additional
  findings.
- `lid-rs/docs/intent/trace.md:293-294` — generated, not hand-edited: this
  file is `cargo lid-rs`'s own regenerated trace document, and it already
  carries a citation-line shift whenever a claim's own `struct` line moves,
  settled by a regen pass the same way the K1 amendment's own landing was
  (`cargo test -p lid-rs --lib -- --ignored regen`). It updates itself once
  Phase 2's rename lands; no phase of this change edits it by hand.
- `cargo-lid-rs/src/phase/lld.md:5358`, `:7877` — a different slice's own
  LLD, quoting the retired field name while reasoning about a fixture design
  of its own (why a single-span fixture makes `distinct_inputs` trivially
  true). Out of scope: this change may only edit `validate/lld.md`, and nothing
  in that document asserts the wire contract's own current name as a living
  fact — it reasons from the field being empty, which stays true regardless
  of which prefix is empty. Left for that slice's own maintainers.

**One correction inside this document, found by the search above.** The
Decisions table's row "A span records a parameter's **noun**, not its
value" (below the wire contract) reads, in its "Chosen" cell,
`lid.noun.<n> = noun_of::<T>()`. That literal is retired by this amendment's
own wire contract row. The row gains one sentence at the end of its
Rationale cell:
"**Superseded, 2026-09-27 (recorded parameters):** the wire field itself is
renamed to `lid.param.<name>` by that amendment (the wire contract, above);
this row's own decision — that no value is recorded, only a name — is
unchanged by the rename and still stands until the parameter bound on
`#[implements]` lands."

**Owed to the `lid-rs-macros` change that adds the parameter bound — not
drafted here.** Three sentences only that change's own Phase 1 can honestly
close: README §12's "nothing calls `record`" clause, the first item of HLD
row 20's own "Not delivered" list, and this document's Deferred item 7. Exact
replacement text is not given: README §12's own paragraph also carries a
checks-23–25 clause naming check 25 "not yet wired into `phase-check 7`'s
floor" — exactly this document's own Deferred item 3's own remaining wiring
— so whichever change closes that wiring edits the same paragraph, and
drafting this change's own hunk first risks the two colliding on one
paragraph; the HLD's own version-number cell has no maintainer until that
change's own Phase 7 assigns one. That change's own Phase 1 drafts each
replacement against the tree it actually lands on. **Check, for this
amendment's own landing:** this revision's own search above found nothing
outside `validate/lld.md` and the two `mod.rs`/`spec.rs` locations already
named and disposed of — so this amendment's own landing changes nothing outside
`lid-rs/src/validate/`.

## Shape

| Item | Role |
|---|---|
| `lid_rs::validate::SEPARATOR` | `'\u{1f}'` — the unit separator `lid.claims` joins on and `cited_claims` splits at. One spelling, reachable from the emission in the other crate, because two spellings are a silent empty join and the emission cannot see a `const` it does not name. |
| `lid_rs::validate::report` | Work leaf: `report(&Trace, &[&str]) -> String` — the text `#[validates]` prints, empty when there is nothing to say. For each named claim it runs `unreached` and `wrong_outcome` and, at `LEVEL == Ramp::Warn`, renders the finding and the tree beneath it. **It is what makes the checks fed rather than merely built**, and it returns the text rather than printing it so that it is a leaf a test can read — the printing is one `eprintln!` in the expansion, where the I/O belongs. Missing from the first six phases: the Behaviour section required it from the first draft and no Shape row had it, which is the defect the emission cascade found. **Since the 2026-09-26 (K1) amendment**, it also calls `persist` with the three identity reads inline, unconditionally, before answering its own text unchanged — a leaf calling a leaf, which does not change its own verdict (measured, K1's own Phase 7 below: `flow: false`, `first_failed: Some(1)`, unchanged from before the call was added). |
| `lid_rs::validate::TARGET` | `"lid"` — the span target the emission writes and `Capture::enabled` filters on. Spelled once, because a crate that cannot see this constant must agree with it and a second spelling is a silently empty tree. |
| `lid_rs::validate::SPAN_LEVEL` | `tracing::Level::DEBUG`, the level the emission opens spans at — README §7's own default (`level = "debug"`). A constant because the metadata table it belongs in cannot be read from this crate; Deferred 5. |
| `lid_rs::validate::Ramp` | `Warn` or `Deny` — README §7's ramp as a type of this slice's own. **Not `tracing::Level`**, which has neither variant and whose values name a span's verbosity rather than a check's severity; the two stand one line apart in this module and a shared name would be read as a shared meaning. |
| `lid_rs::validate::LEVEL` | `Ramp::Warn` today, so a finding prints and does not fail. The flip to `Ramp::Deny` is Deferred 8 and is what makes checks 23 and 24 gate. |
| `lid_rs::validate::MIN_INPUTS` | 16, README's own default (`README.md:906-907`) and what `min_inputs_from` answers when `LID_RS_MIN_INPUTS` is unset. No longer fixed for the same reason as `SPAN_LEVEL` — burn-down 3.1's amendment gives it a runtime route the other two constants still lack. |
| `lid_rs::validate::min_inputs_from` | Work leaf and the amendment's whole decision: `min_inputs_from(Option<&str>) -> usize` — `None` answers `MIN_INPUTS`; `Some` of a non-negative decimal integer answers that number; `Some` of anything else panics naming `LID_RS_MIN_INPUTS` and the value. Pure and total over its input type, which is what lets Phase 5 test it without touching the process environment. |
| `lid_rs::validate::min_inputs` | One line of wiring: `min_inputs_from(std::env::var("LID_RS_MIN_INPUTS").ok().as_deref())`. Carries no claim of its own, the reading `citing`, `depth` and `Returned::of` already have below — everything it could be asked belongs to `min_inputs_from`. |
| `lid_rs::validate::Span` | One captured span as data: `name`, `parent` as an index into the `Trace`, `claims` split from `lid.claims`, `outcome` as `Option<String>` (absent means the body unwound), the remaining `fields` as recorded, and, since the 2026-09-26 (K1) amendment below, `file` and `line` from the span's own `tracing::Metadata` — the cited function's own file and the line of its `#[implements]` attribute for a span that attribute opens (measured, K1's own Phase 7), or a hand-written `tracing::span!`'s own call site; empty and zero for a span whose own metadata carries neither, which `Capture`'s filter admits (`LID_META`, Phase 3 below). Parentage as an index rather than nesting, because a subscriber builds incrementally and a nested type cannot be. |
| `lid_rs::validate::Trace` | A validator's whole tree, in creation order. The argument every check takes and the value the renderer prints. |
| `lid_rs::validate::Capture` | The `tracing::Subscriber` implementation, and the only item in the slice that touches `tracing`'s API. Interior mutability behind a `Mutex`, because `Subscriber`'s methods take `&self` and `captured` must read the tree back out after the dispatcher is dropped. |
| `lid_rs::validate::Recording` | The capture's state while it is installed: the spans so far and the stack of entered ones. Private, and the only part of the capture that is not a published promise — `captured` reads the spans back out as a `Trace` and nothing outside the module names the stack. |
| `Capture::enabled` | The filter, and it refuses two things. Every target that is not `TARGET`, so an application's own spans never enter a validator's tree; and **every callsite inside this module**, so the capture does not observe itself. The second is not a workaround: `Capture::new_span` calls `Fields::take` and `cited_claims`, whose own `#[implements]` spans re-enter the subscriber and recurse without bound — measured, as `new_span → take → cited_claims → enabled → new_span`. `tracing`'s own guard covers a span opened *directly* inside a callback and not one opened by a function that callback calls. The observer is not part of what it observes. |
| `Capture::register_callsite` | Returns `Interest::sometimes()` explicitly rather than letting the default derive it from `enabled`. **It carries no `#[implements]`, and it is the only item of the slice that cannot.** `tracing` calls this method while it holds the global callsite registry's lock, so the span a citation would open needs that same lock to register its own callsite and the run stops — measured twice: the workspace suite finishes in seconds single-threaded and never finishes in parallel. Its one claim is cited by containment with `implements_module!`, as the registry slice's enumeration claim is. Check 12 still reaches the body through the validator, so only the per-item citation is traded. |
| `Capture::new_span` | Records the span: its metadata's name, the parent from the capture's own enter-stack, the fields at creation through a `Visit` implementation, and, since the 2026-09-26 (K1) amendment below, its metadata's `file` and `line` directly. |
| `lid_rs::validate::Fields` | The `tracing::field::Visit` implementation `new_span` and `record` both feed. It is the only place a `tracing` field value becomes a `String`, so it is where the `Debug`-versus-`str` distinction is decided once instead of at two call sites. `record_str` takes a string as it stands and `record_debug` renders everything else, both through `take`; a case over the fields a span carries has to pass one of each or it exercises only one of the two. Named in the document's prose from the first draft and given no row until Phase 3 warned that Phase 4 would invent it. |
| `Fields::take` | Where one recorded field lands, and the only place the wire contract's three destinations are spelled: `lid.claims` to the split, `lid.outcome` to `Span::outcome`, every other field to `Span::fields` under the name it was recorded with. **Three destinations are three decisions and each is a claim** — Phase 4 reported that only two of them had one, and that the routing of `lid.outcome` was a branch nobody had written down. |
| `Fields::record_debug`, `Fields::record_str` | The two arms `tracing` routes a field value between, both feeding `take`. Separate because a `Debug` rendering of a string quotes it, and `lid.claims` through that arm would split into a first claim carrying a quote and a last one carrying another. Neither is cited: the destination is `take`'s claim and the rendering is `tracing`'s dispatch, not a decision of this slice. Check 12 found that every field case passed a `&str`, so one of the two was never run. |
| `lid_rs::validate::cited_claims` | The split of `lid.claims` at the unit separator into a span's `claims`. One leaf, because the separator is the wire contract's and a second spelling of `'\x1f'` is a silent empty join. |
| `Capture::record` | Takes the fields recorded after creation, which is how `lid.outcome` reaches the span at all: `field::Empty` reserves the slot and this fills it. |
| `Capture::enter`, `Capture::exit` | The enter-stack that gives every span its parent, and the close. Nothing else; `event` and `record_follows_from` are empty because this slice reads neither. |
| `lid_rs::validate::Returned` | The guard that records a span's outcome when its body returns and does not when it unwinds. It exists because the outcome cannot be recorded by a statement after the body without costing the body its tail-expression position, and with it the coercion to the fn's return type — which broke three consumer crates before it was written. `Drop` in reverse declaration order puts it after the value is produced and before the span's guard, which is exactly when the outcome is known. **Its `Drop` holds the slice's other branch, and it arrived in the cascade with no claim over either direction** — check 12 found that, and both directions are claims now, cited by containment because `#[implements]` on this `drop` would construct a `Returned` inside every drop of a `Returned`. |
| `Returned::of` | The guard for one span, `const` and held for the length of the body it watches. |
| `lid_rs::validate::captured` | Work leaf: runs a closure under a fresh `Capture` scoped by `dispatcher::with_default`, **catching an unwinding body with `catch_unwind(AssertUnwindSafe(..))`** so the trace survives the failure that made it worth reading, and answering the `Trace` alongside what the body did. Its caller resumes the unwind after the checks have printed. What `#[validates]` expands to, and the seam between the emission and everything this slice can test without it. |
| `lid_rs::validate::citing` | The spans of a trace that cite one claim: the selection every check makes before it reads anything, spelled once — nine call sites once the 2026-09-25 amendment lands (`closed_ok`, `closed_err` and `any_returned` replacing `event_driven`/`unwanted` as callers), up from eight today. Uncited, because every question it answers belongs to its caller — check 23 is its empty case and each rule reads what it selected. |
| `lid_rs::validate::unreached` | Check 23: `unreached(&Trace, &SpecMeta) -> bool` — whether no span in the trace cites the claim's `SpecMeta::name`. A registry join with one runtime side, and the same signature as every rule below it. |
| `lid_rs::validate::wrong_outcome` | Check 24's dispatch over `SpecMeta::claim`'s `pattern` — five arms, one call each, cognitive complexity 2 against a threshold of 4. Through Phase 5 of the 2026-09-25 amendment it is still the slice's one dispatch; Phase 7 makes `event_driven` and `unwanted` dispatches of their own beside it, and flow ones — the shape pass classifies `wrong_outcome` itself leaf (rule A, out of scope: `shape.md:18`, `#[leaf]` at `mod.rs:431`), unlike the two Phase 7 promotes. |
| `lid_rs::validate::event_driven` | Check 24's event-driven rule. Through Phase 5 of the 2026-09-25 amendment its body is unchanged from today's single comparison; Phase 7 rewrites it into a two-arm dispatch on whether `SpecMeta::claim`'s `object` is empty, deferring to `any_returned` when it is and to `closed_ok` when it is not, making it flow. `#[leaf]` is dropped at that phase; rule B no longer reaches a flow function regardless. |
| `lid_rs::validate::unwanted` | Check 24's unwanted rule, unchanged through Phase 5 and rewritten at Phase 7 for the same reason: dispatches to `any_returned` or to `closed_err`. |
| `lid_rs::validate::closed_ok` | Work leaf, private, no pin; lands as an unwired `todo!()` at Phase 3 and is implemented at Phase 7 by the 2026-09-25 amendment: whether a citing span closed `Ok(<response type>)`, the type read from `SpecMeta::claim`'s `object` — `event_driven`'s whole body before that amendment. Private because no claim links it by name: it is cited only by `#[implements]` on the has-object pair, whose actor is `event_driven`, so it is never `shape.public` and rule B never reaches it. |
| `lid_rs::validate::closed_err` | Work leaf, private, no pin; lands as an unwired `todo!()` at Phase 3 and is implemented at Phase 7 for the same reason: whether a citing span closed `Err(<response variant>)` — `unwanted`'s whole body before it. Private for the same reason `closed_ok` is. |
| `lid_rs::validate::any_returned` | Work leaf, `pub`, `#[leaf]`; lands as an unwired `todo!()` at Phase 3 and is implemented at Phase 7: whether a citing span recorded an outcome at all, regardless of what it closed as — the rule for a claim with no object, README's "one closing without a panic suffices", shared by both patterns. |
| `lid_rs::validate::optional` | Check 24's optional rule: at least one citing span carries `lid.feature` matching `SpecMeta::claim`'s `object`. |
| `lid_rs::validate::state_driven` | Check 24's state-driven rule: at least two distinct `lid.state` values across the citing spans — a transition actually occurred. Needs no expected value, which is why every rule takes `&SpecMeta` rather than a pre-extracted string. |
| `lid_rs::validate::ubiquitous` | Check 24's ubiquitous rule, the conjunction of the three below. A leaf that calls leaves and makes no decision: README writes the row as one sentence, but a count, a distinctness and an absence of panics are independently falsifiable and one leaf holding all three is two free mutants. It is `enough_spans`'s one caller, passing `min_inputs()` rather than letting `enough_spans` read a constant itself; `ubiquitous` gains no claim over the value it hands along, since which minimum applies is not a decision it makes. |
| `lid_rs::validate::enough_spans` | At least `minimum` citing spans: `enough_spans(trace: &Trace, spec: &SpecMeta, minimum: usize) -> bool` — a third parameter appended last, the existing two kept in their spelling and order. Its caller `ubiquitous` (`mod.rs:510`) passes `min_inputs()`; the test module's five call sites (`mod.rs:1511-1515`) carry the argument too, some `MIN_INPUTS` and some a non-default minimum. Its two claims are restated over *the minimum it is given* rather than "the configured minimum" — naming a configured value while the signature stayed a constant-reading `enough_spans()` is this workspace's own known trap, a reworded claim whose fixture never varies the changed dimension, satisfiable by a Phase 6 that wires nothing. Phase 5's validators exercise a non-default minimum (3, say: three citing spans satisfies, two does not) as well as `MIN_INPUTS`, which is what makes the parameter — not just the wording — the fix. |
| `lid_rs::validate::distinct_inputs` | The citing spans' `lid.param.*` fields are distinct — renamed from `lid.noun.*` and reworded to `TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters`/`...NotSatisfiedByRepeatedRecordedParameters` **by the 2026-09-27 (recorded parameters) amendment**, the old names kept as `#[deprecated]` aliases. Satisfiable by a real trace now that a span records a parameter's value (the parameter bound on `#[implements]`, `lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter bound)"; Deferred 7, closed). The ramp still arrives at `warn` (Deferred 8). |
| `lid_rs::validate::no_panics` | No citing span unwound — which is to say, every one of them recorded a `lid.outcome`. The one inference in the wire contract, and the one thing Phase 3 confirms against the real emission. |
| `lid_rs::validate::render` | Work leaf: `render(&Trace, &[&SpecMeta]) -> String`. The tree as this slice can print it: box-drawing, the span's own recorded parameters (since the 2026-09-27 amendment, below), the claim beside the span that cites it, the outcome, and the `✓ promised` mark. **It takes the claims as well as the trace**, because the mark means "`wrong_outcome` carries no finding for this claim" and nothing in a `Trace` alone says that — the first draft of this row named no inputs at all, and Phase 2 reported that two of its claims had no implementer under the reading that omitted them. The test's output *is* the requirements it exercised, so this is a deliverable and not a debugging aid. The `[flow]` marker is Deferred 6; the `[redacted]` half of that item is closed at the code level by the 2026-09-27 amendment, unexercised until a span carries the field. |
| `lid_rs::validate::line` | One span's line: its name, then its recorded parameters if it carries any (since the 2026-09-27 amendment), then each claim it cites with `mark`'s verdict beside it, then its outcome, indented by `depth`. Four of the renderer's claims are here, up from three, because a line is where they are visible. |
| `lid_rs::validate::depth` | How many spans stand above one span — the length of its parent chain, and the indentation `line` draws. Bounded by the trace's length, so a `parent` pointing at itself prints a wrong depth rather than hanging the renderer: a wrong answer a test can see instead of a run that never ends. Uncited for `citing`'s reason. |
| `lid_rs::validate::mark` | The `✓ promised` mark for one claim on one line, or nothing. Beside the claim rather than at the end of the line, because a span cites as many claims as its `#[implements]` names and an end-of-line mark could not say which was kept. |
| `lid_rs::validate::finding` | The dispatch under `report`: `unreached`, `wrong outcome`, or the empty string where neither check has anything. Uncited for `citing`'s reason, and the same reading `claim::is_free` takes under `claim::free`. |
| `lid_rs::__private::tracing` | The re-export the emission reaches `tracing` through, beside `Declared` and `linkme`. Four of the five crates carrying `#[implements]` have no `tracing` dependency; this is what `expand.rs:362-363` already does for `linkme`. Lands in `src/lib.rs` at Phase 3 or 4, which is in that row. |
| `lid_rs_macros::expand::observed` | The cascade's one flow decision: `Verb::Implements` takes `span_around` and `Verb::Validates` takes `capture_around`. It is what makes the two attributes different at runtime rather than only in the registry. |
| `lid_rs_macros::expand::span_around` | What `#[implements]` wraps a body in: a span at `TARGET` and `SPAN_LEVEL` named for the fn, carrying `lid.claims` joined at `SEPARATOR` and an empty `lid.outcome`; then the entered guard and a `Returned` over the span, with the body left in its tail position. The join is written *inside* the `span!` invocation, where `tracing` skips a disabled callsite's field expressions — bound to a local above it, `cargo-lid-rs`'s suite went from 41s to not finishing. |
| `lid_rs_macros::expand::capture_around` | What `#[validates]` wraps a body in: `captured`, then `report` over the trace and the cited claims, then an `eprintln!` if the report is not empty, then the answer — or `resume_unwind` of the panic, so a failing validator still fails after its tree has printed. |
| `fixture` and `EVENT_DRIVEN`, `UNWANTED`, `OPTIONAL`, `STATE_DRIVEN`, `UBIQUITOUS`, `OTHER` | Test support: one `const fn` and the five `SpecMeta` values the rules are asked about, each naming a different claim so that a body reading every span rather than the citing ones answers differently. `OTHER` is the claim no rule here is asked about, which is what makes that visible. |
| `span`, `closed`, `carrying`, `under`, `trace` | Test support: the builder and its three modifiers, and the wrapper that makes a `Trace` of them. Taking the tree as plain data was for this — every check outside `Capture`'s own is handed a tree assembled here rather than recorded. |
| `names`, `parents` | Test support: the two projections a case asserts a recorded tree through, so an assertion names what it is about instead of indexing twice. |
| `recorded` | Test support: installs a `Capture` under `dispatcher::with_default`, runs a body that opens real spans, and hands back what the capture recorded. The one helper that exercises `tracing`'s protocol rather than this module's data. |
| `FixtureCallsite`, `LID_CALLSITE`, `LID_META`, `APP_CALLSITE`, `APP_META` | Test support: a `Callsite` and two `&'static Metadata<'static>` values, one at `TARGET` and one not. `register_callsite` takes a `'static` metadata that no `span!` macro hands a caller and no borrow of a local can be, so its two cases need callsites declared beside them — still `tracing`'s own types, and still not a mock. |
| `event_driven_traces`, `unwanted_traces`, `optional_traces`, `state_driven_traces`, `ubiquitous_spans`, `ubiquitous_traces` | Test support: one satisfied and one unsatisfied trace per rule, built once and read by both the rule's own case and the dispatch's. The dispatch's five negative cases and its one all-satisfied case share these, which is what stops a rule and the arm that calls it from being tested against different trees. Reused unchanged by the 2026-09-25 no-object amendment's has-object cases. |
| `EVENT_DRIVEN_NO_OBJECT`, `UNWANTED_NO_OBJECT` | Test support, added by the 2026-09-25 amendment: one fixture per pattern with an empty object, each its own claim name, for the cases that exercise `event_driven` and `unwanted`'s no-object arm through `any_returned`. |
| `lid_rs::validate::escape` | Added by the 2026-09-26 (K1) amendment below. Work leaf, private: one field value with a `"`, a `\` or a character below `U+0020` replaced by its own JSON escape, everything else unchanged. Cited by containment on the two claims about it, whose actor is `persist` — the same reading `closed_ok`/`closed_err` already established, since a private item cannot be a claim's own doc-linked actor. Measured first-failed rule: F1 — its `for` loop is neither an admitted call nor F2's decision structure; leaf regardless. |
| `lid_rs::validate::trace_file_name` | Added by the 2026-09-26 (K1) amendment below. The file one validator's trace is written to, private and **uncited**: citing it on `PersistEmitsAFileNamedForTheCrateAndValidator` (measured directly) fails `cargo lid-rs conform`, naming `` lid_rs::validate::trace_file_name's return type matches none of the verb's templates `` — a `String`-returning fn in front of check 19's S1 reading of the `emit` verb's templates, which denies it — the claim is `persist`'s and `write_trace`'s to carry instead. Measured first-failed rule: F6 — its one statement is a bare `format!()`, outside this workspace's own `allow_macros = ["todo", "unimplemented"]`; leaf regardless. |
| `lid_rs::validate::trace_span_json` | Added by the 2026-09-26 (K1) amendment below. Work leaf, private: one span's own JSON object — its index, its parent's, its name, file, line, claims and outcome, and its fields joined at `SEPARATOR`, escaped. Cited by containment on the four claims about a span's own entry. Measured first-failed rule: F3 — its own body reads `span.parent` and `span.outcome`, each an `Option`, through `.map_or(..)`, a method call taking a non-empty argument (a closure), which is outside F3's admitted accessor-chain form; leaf regardless. |
| `lid_rs::validate::trace_contents` | Added by the 2026-09-26 (K1) amendment below. Work leaf, private: the whole content of one validator's trace file — its own name, its claims, its findings, then one `trace_span_json` entry per span. Cited by containment on the four claims about the emitted file as a whole. Measured first-failed rule: F6 — its own tail statement is a bare `format!()`, the same reason as `trace_file_name`; leaf regardless. |
| `lid_rs::validate::write_trace` | Added by the 2026-09-26 (K1) amendment below. Work leaf, private: writes `trace_contents`'s answer to `trace_file_name`'s path under `dir`, creating `dir` first and swallowing an I/O error either step raises — a validator's own assertions are the reason its run fails, not a capture directory this module could not create. Carries `PersistEmitsAFileNamedForTheCrateAndValidator`, the one claim a mutation inside it can falsify. Measured first-failed rule: F3 — `std::fs::write`'s first argument, `Path::new(dir).join(trace_file_name(..))`, is a method call taking a non-empty argument, outside F3's admitted accessor-chain form; leaf regardless. **Measured directly against two rewritten fixtures**: hoisting only `trace_file_name(..)`'s result to its own `let` first, ahead of `.join(..)`, still measures leaf under F3 (`.join`'s own argument is never empty, whatever it names); hoisting *both* nested calls to their own `let` bindings first — `trace_file_name(..)`'s result bound before `.join(..)` is written, and `trace_contents(..)`'s result bound before `std::fs::write`'s second argument is written, so no statement's own top-level call takes a nested call as an argument — flips the verdict to flow (`flow: true, first_failed: None`). A flow `write_trace` would trip Rule V immediately on its three `&str` parameters (`dir`, `crate_name`, `validator`), each a name the rule's own deny clause names (`violations.rs:222-225`). The nesting is load-bearing, not stylistic. |
| `lid_rs::validate::persist` | Added by the 2026-09-26 (K1) amendment below. Work leaf, `pub`, `#[leaf]`: what `report` hands its own answer to — a file named for the crate and the validator under `dir`, once all three plain-value parameters are given; nothing when any one is absent. Carries all fourteen claims naming it as their own actor (measured against check 20's S2-op reading: the actor a claim names must itself cite that claim, the same requirement `event_driven` already satisfies for `closed_ok`'s pair), redundantly with the private leaves that carry them too. Measured first-failed rule: F1 — the `if let` triple-`Some` dispatch is neither an admitted call nor, having no `else`, F2's two-way structure; leaf, and `pub` puts it in front of rule B, answered by the pin. No wiring function sits above it: the three reads are argument expressions inside `report`'s own call (Decisions, above). |
| `at` | Test support, added by the 2026-09-26 (K1) amendment: the same span, its `file`/`line` overridden rather than left at `span()`'s own placeholders — the modifier the one case through `trace_span_json` needs to assert an exact file/line pair without opening a real `tracing::span!`. |
| `scratch_dir` | Test support, added by the 2026-09-26 (K1) amendment: a directory under the OS temp dir, unique to this process and a `tag` string, removed if it already exists and not created — every filesystem-touching case takes its own `tag`, so no two cases share a path. |

Every item above is a type, a const, a dispatch, one conjunction, or one leaf.
Through Phase 5 of the 2026-09-25 amendment, `wrong_outcome` is still the one
dispatch, making its one decision; from Phase 7 onward `event_driven` and
`unwanted` are dispatches too, each making the one decision "The design"
describes. The conjunction is `ubiquitous` and it makes none. `Capture`'s
**eight** trait methods
are listed individually because each is a place a claim would be cited and a
one-line summary of an eight-method impl is how a Phase 3 agent comes to invent
its own shape. Seven are `tracing::Subscriber`'s required set and the eighth is
`register_callsite`, which the decisions table adds; the first draft of this
paragraph said seven, having counted the trait and forgotten its own decision.

**A note on doc links in this document.** It contains no intra-doc link, and
that is deliberate rather than an omission. Nothing includes this file until
`lid-rs/src/validate/mod.rs` lands (item 2 of "What lands by hand"); from that
commit onward every link in it must resolve under `-D
rustdoc::broken_intra_doc_links`, so a link written now against a type Phase 3
has not created yet would break `cargo doc` for two commits. Locations are plain
`file:line` text, which is the form the trace and vocab documents settled on.

## References

- README [§4.8](https://bradvoth.github.io/lid-rs/spec/gates.html) — checks 23,
  24 and 25, and check 24's per-pattern table, which is this slice's
  specification.
- README [§6.4](https://bradvoth.github.io/lid-rs/spec/traced.html) — what each
  attribute emits, and the worked tree output.
- README [§6.5](https://bradvoth.github.io/lid-rs/spec/traced.html) — the
  `Traceable` policy, deferred here and vocab's Deferred 1.
- README [§6.8](https://bradvoth.github.io/lid-rs/spec/traced.html) — async, the
  global layer and `spawn`; Deferred 1 and 2.
- README [§7](https://bradvoth.github.io/lid-rs/spec/configuration.html) —
  `[workspace.metadata.lid_rs.runtime]`, which this slice cannot read, and the
  `warn`-to-`deny` ramp, which it uses.
- `lid-rs/src/outcome/lld.md` — slice 19, for the fixed-severity precedent, for
  `da047cd`'s cascade shape, and for the Phase 6 ordering correction this
  document's first draft repeated.
- `lid-rs/src/vocab/lld.md` — slice 17, for `Traceable`, its Open 1 and its
  Deferred 1.
- `lid-rs/src/trace/lld.md` — slice 21, for the `$crate`-only constraint, the
  spiked package cycle, and `lid-rs-site`'s dependency on captured traces.
- `lid-rs/src/claim/lld.md` — slice 15, for `Pattern` and `ClaimMeta`.

## Amendment 2026-09-27 (the outcome value)

A `Result`-returning cited fn's `lid.outcome` field records a real value —
`Ok`'s type name, and `Err`'s variant when the error type is known at the fn
to implement `Outcome` — in place of the fixed `()` every span closes with
today. This is the reading half of a split whose writing half already
landed: `Outcome::variant` (`lid-rs/src/outcome/lld.md`, "Amendment
2026-09-27 (the variant method)") gave a value a name to report; this
change reports it. Today every span records `()` regardless of what its
cited fn returns. The bound that makes every cited fn's error type
implement `Outcome` is a later, separate change; until it lands, an error
type not known at the fn to implement `Outcome` records the sentinel `?` in
`Err`'s place.

### Facts

- Measured against an unmodified checkout of main (`974748d`):
  `cargo test -p lid-rs --lib --locked` — 174 passed, 0 failed, 1 ignored;
  `cargo run -q -p cargo-lid-rs -- shape` — 441 lines;
  `cargo run -q -p cargo-lid-rs -- conform` — 244 lines, validate's
  Findings row at 9.
- A three-tier autoref probe, measured end to end in a throwaway worktree
  off that commit: one trait, `OutcomeDescribe`, with one method,
  `describe(&self) -> String`, given three impls at three reference depths
  on a wrapper struct around a reference to the returned value —
  `&&OutcomeProbe<'_, Result<T, E>>` where `E: Outcome` (`Ok`/`Err` with a
  real variant), `&OutcomeProbe<'_, Result<T, E>>` with no bound on `E`
  (`Ok`/`Err(?)`), and `OutcomeProbe<'_, R>` for every other `R` (`()`) —
  called as `(&&&OutcomeProbe(&value)).describe()`, written directly at the
  macro's expansion site, never from inside a further shared, already-
  generic function. One trait with three impls selects identically to
  three separately named traits, each with one impl: Rust's method
  resolution keys on the impl's `Self` type at each autoderef step, not the
  trait's name — confirmed by the end-to-end fixture below, which compiles
  and runs correctly under the single-trait form.
- A sync recorded arm calling its closure bare fails to compile for a
  return type an elided lifetime ties to a mutable capture. Measured
  directly with the closure form `(move || -> #ty #body)()` on a method
  declared `fn mut_elided(&mut self) -> Result<Guard, Refused>`, with
  `struct Guard<'a>(&'a mut Vec<u8>)`: "captured variable cannot escape
  `FnMut` closure body", though its return type's tokens hold no `&` at
  all. Passed through a generic `FnOnce` call instead,
  `lid_rs::__private::call_once(move || -> #ty #body)`, the closure's
  kind is pinned to `FnOnce`, and this shape compiles and runs, along
  with `Result<&mut u8, Refused>` from `&mut self`, the same with an
  early `return`, and `&'a mut u8` from a `&'a mut Vec<u8>` parameter:
  measured directly against the real macro, all four compiling and
  recording correctly (`mut_elided` to `Ok(Guard)`, `mut_ref` to
  `Ok(&mut u8)`, measured, not assumed). An `async fn`'s recorded arm
  needs no such call: an `async move` block is not a closure — it owns
  its captures and has no closure kind to infer — measured directly for
  the same elided-lifetime shape on `&mut self` (`Ok(Guard)`).
- No syntactic scan for a reference in the written return type is
  needed: with `call_once`, every return type that is not
  `unascribable` is captured correctly. `turn.rs`'s `bearer`, declared
  `fn bearer(&mut self) -> Result<&Started, Halt>`, the one cited
  workspace fn whose written return type names a reference, records
  `Ok` of its whole, qualified reference type on success (a reference
  is not a path) and, on failure, the `Halt` variant it is (`Halt`
  derives `Outcome`). Measured with a whole-workspace
  `cargo check --all-targets --workspace`, clean.
- Value capture needs two things, confirmed against the real crate with a
  whole-workspace `cargo check --all-targets`: a return type that is
  `unascribable` (an `impl Trait` or one mentioning `!`, the same test the
  async return-edge already uses) keeps the unrecorded mechanism, since
  neither the sync closure's return-type position nor the async `let`
  binding's ascription can name a type that is `impl`-anonymous or that
  names `!`; and an `async fn`'s diverging or otherwise
  under-constrained body needs its captured value's type pinned twice —
  once on the inner `async move` block, through the existing
  `fake_return_edge` turbofish trick (an async block accepts no `-> Type`
  ascription), and once more on the outer `let` binding that
  receives the awaited value, one layer further out.
- `Ok`'s type name is `core::any::type_name::<T>()`, dispatched on whether
  its text is a path. A path is one identifier, or several joined by `::`,
  holding nothing else before its first `<`, every character alphanumeric
  (Unicode), `_` or `:`; a path's last such segment is what is recorded.
  Every other shape — a tuple, a reference, an array, a slice, a pointer,
  `dyn`, a function pointer — is recorded whole, its qualified text
  unreduced. Measured directly, each against the real toolchain:
  - A plain path (`u32` to `u32`), a crate-root type (a locally declared
    enum, to its bare name, no crate qualification surviving the
    reduction), a generic path (`Vec<u8>` to `Vec`), and a real
    already-cited standard-library path (`std::path::PathBuf` to
    `PathBuf`) all reduce to their last segment.
  - A tuple (`(u8, String)`) is not a path — its text opens with `(`, a
    character no identifier can start with — and is recorded whole:
    `(u8, alloc::string::String)`, fully qualified. Two already-cited
    production fns return exactly this shape today, both declared
    `-> Result<(Settings, String), HeadlessCanopyAgentError>`
    (`cargo-lid-rs/src/headless_canopy_agent/ending.rs`'s `worker_session`
    and `.../review.rs`'s `review_session`), and record their whole,
    qualified tuple text once this change lands.
  - A function pointer (`fn() -> Typed`) opens with a letter, the same
    character a path opens with, but is not a path — the parenthesized
    parameter list and arrow hold characters neither alphanumeric, `_` nor
    `:` — and is recorded whole too: measured end to end through a real
    cited fn, `Ok(fn() -> <crate>::Typed)`, the qualified return type
    kept, not reduced to `Typed` alone.
  - A real standard-library path whose definition module carries an
    interior `_` — `std::collections::VecDeque`, whose `type_name` text
    names the module it is defined in, `alloc::collections::vec_deque`,
    not the public re-export path — still reduces correctly to
    `VecDeque`, confirmed end to end through a real cited fn.
  - A type whose name is not ASCII — `Größe`, a struct declared at a
    fixture's crate root — reduces to `Größe`: `type_name::<Größe>()`
    renders as `<crate>::Größe`, a path under a test reading every head
    character as Unicode-alphanumeric, `_` or `:`. No lint fires on a
    struct with this name, measured directly with `rustc`.
- `trybuild` numbers its generated crate per process, not per fixture
  file, and the number is not stable across runs or across how many other
  trybuild fixtures ran first in the same test binary: measured directly,
  the same fixture read `trybuild000` in isolation and a different number
  inside the full suite. The end-to-end fixture's assertion of the
  function-pointer case therefore checks the recorded text's shape (opens
  on `Ok(fn() -> `, closes on `::Typed)`), not the literal string,
  Validation below.
- A claim naming the macro as its actor, not a private helper's delegate
  fn, is what an end-to-end fixture can validate and what a plain code
  span cannot be: an actor must be a link an operation mark marks
  (`fn@`, `derive@`, `macro@`, `method@` — `fn roles`,
  `lid-rs-macros/src/claim/mod.rs` about :600-636), and a bare
  backticked term is not a link at all. The five claims below take
  `` [`implements`](macro@crate::implements) `` as their actor, the
  same markup every other macro-actor claim in this document already
  compiles under (`lid-rs/src/lid_rs_macros/spec.rs`), measured in a
  throwaway worktree off main `974748d`.
- `record_outcome`, `ok_type_name`, `is_path_type_name`,
  `path_last_segment`, `err_variant`, `err_sentinel`, `unit_outcome`
  and `call_once` cannot be `#[implements]`-cited. Each runs on every
  recordable citation's span close — `record_outcome` *is* that
  recording, `call_once` is what every sync recorded citation calls
  through — so citing any one of them would open a further span on
  every citation in the workspace, for the recording machinery's sake,
  not for any cited fn's behaviour.
  `err_variant`'s parameter would additionally need every workspace
  `E: Outcome` type to also satisfy `Traceable`, a bound this change does
  not ask for. None of the eight carries a claim: the tier they each
  answer for is what the five claims below state, and a wrong answer in
  any one of them is what an end-to-end fixture citing the real emission
  catches (Validation, below).
- A hand edge naming a `lid_rs::__private::*` item directly — the
  `record_param` precedent's granularity — is not available to these five
  claims, measured: `conform`'s S2-op join
  (`cargo-lid-rs/src/conformance/mod.rs:315-317, 480-530`) treats an edge
  as "in crate" by its `item` text alone (`owned_by_crate`, a
  `starts_with` on the crate's module prefix), never by where the edge
  itself is written. `record_param`'s two claims name it as their actor
  (`fn@crate::__private::record_param`), so their hand edge's item matches
  that actor exactly and the join is `Matched` — no S2-op line at all.
  These five claims' actor is the macro, which no item can equal, so a
  hand edge naming `lid_rs::__private::ok_type_name` (and so on) directly
  would itself be the in-crate citing edge S2-op finds and reports
  unmatched — a counted finding, not the uncounted "cannot be joined"
  note every other macro-actor claim in this document carries. Edging all
  five to `lid_rs_macros::expand` instead — the same module-level
  granularity the async and mark-vocabulary claims already use — keeps
  every one of them `NoInCrateEdge`, confirmed by a real `conform` run
  (below).
- `closed_ok`/`closed_err` (`lid-rs/src/validate/mod.rs`) compare a
  claim's object against a span's recorded value by the object's last
  `::`-segment (`last_segment`, the same idiom
  `cargo_lid_rs::conformance::last_segment` already uses): neither
  `ok_type_name` nor `err_variant` ever records a qualified path, so a
  claim whose object link spells a qualified path — as a doc link may —
  is satisfied by the bare value a real span records. Confirmed
  non-vacuous by check 12: both of `last_segment`'s mutants are caught by
  the qualified-object test (Check 12, below).
- A reworded claim — no rename, only its doc comment edited — carries no
  diff on its `pub struct` declaration line, and phase-check 5's red set
  is exactly the claims a diff's *added* lines declare as a `struct`
  (`added_structs`, `cargo-lid-rs/src/phase/mod.rs:2313-2321`). Measured: a
  real `git diff main -- lid-rs/src/validate/spec.rs` over this whole
  change carries no `+`/`-` on either
  `pub struct TheEventDrivenRuleIsSatisfiedByAnOkOutcome;` or
  `pub struct TheUnwantedRuleIsSatisfiedByAnErrOutcome;` — both lines are
  unchanged context. Neither claim enters this branch's red set; both are
  validated anyway, and both turn red, collaterally, through
  `last_segment`'s `todo!()` (Validation, below).
- Measured, before and after the whole change (an unmodified worktree
  versus a throwaway worktree off main `974748d` with the whole change
  applied): `cargo run -q -p cargo-lid-rs -- shape` — 441 lines
  both times, no new finding of any kind — `ok_type_name`'s dispatch (one
  decision, over `is_path_type_name`'s answer, delegating to
  `path_last_segment`'s call or a literal `full.to_string()`) and the new
  `describe` impls' two-arm matches are none of them flagged, each being
  the whole of its fn's body.
  `cargo run -q -p cargo-lid-rs -- conform` — 244 lines before, 249 after;
  the five new lines are each an S2-op note on one of the five claims
  below ("the actor `crate::implements` cannot be joined against any
  in-crate implementer") — the same note every other macro-actor claim in
  this document already carries. The Findings table is unchanged:
  validate's row stays at 9, before and after.
- `cargo test --lib --workspace --locked`, with the whole change and its
  final validating tests in place: every crate's `test result` line reads
  `ok` — `lid-rs` 176 passed (174 to 176, the two new tests, none newly
  failing), `lid-rs-macros` 0, `cargo-lid-rs` 918, `lid-rs-pipeline` 23,
  `lid-rs-shape` 41, `xtask` 10. A `FAILED` block naming
  `app::intent_graph::trace_document_is_fresh` prints inside
  `cargo-lid-rs`'s run, ahead of its `ok. 918 passed` line: it is `app`, a
  nested fixture package `cargo-lid-rs`'s test harness builds and runs a
  copy of this checkout as, printing its own `test result` line — not a
  failure of `cargo-lid-rs`'s suite, whose line says `ok`.
- `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --no-deps --document-private-items --locked -p lid-rs -p lid-rs-macros`:
  clean, no warnings. `ok_type_name`'s doc comment names
  `path_last_segment` in plain text, not a doc link: `path_last_segment`
  is private, and
  `lid-rs`'s `#![deny(rustdoc::private_intra_doc_links)]` refuses a public
  item's doc linking to one.
- `cargo clippy --all-targets --locked -- -D warnings`: clean,
  workspace-wide — no `#[allow]` anywhere in the emission or in the
  fixture; the `use ::lid_rs::__private::OutcomeDescribe as _;` import is
  scoped inside a nested block expression around the one call it enables
  (Design, below), and clippy raises nothing about it either scoped or
  not.
- `cargo run -q -p cargo-lid-rs -- mutants --diff-base main`, the final
  run over the whole diff: 37 mutants across five groups, 29 caught, 8
  unviable, 0 survived (Check 12, below).
- A cited `async fn` whose future is dropped while suspended (polled to
  `Pending`, never resumed) records no `lid.outcome` under the recorded
  mechanism, which writes the field only after its `.await` completes, and
  `()` under the unrecorded one, whose `Returned` guard records on any drop
  that is not a panic. Measured on main `ef12775` with a throwaway fixture
  that polls each fn once over a future returning `Pending` on its first
  poll, then drops it, and runs a fresh one to completion:
  `-> Result<u32, Typed>` recorded nothing when cancelled and `Ok(u32)`
  when completed; `-> impl core::fmt::Display` recorded `()` both times.
  `no_panics` reads the absent field as an unwind. This is the direction
  `lid-rs-macros/src/lld.md`'s Deferred item 3 asks for, reached for the
  recorded mechanism only, and no claim states it (Deferred, below).

### Design

One decision, over two leaf arms, routes a cited fn's span to the
recorded or the unrecorded mechanism — for a sync fn and for an
`async fn` alike:

```rust,ignore
/// One decision — `unrecorded_return`'s answer for the fn's written
/// return type — over two leaf arms: `span_around_unrecorded`, today's
/// unchanged mechanism, for a return type that names `impl` or `!`
/// anywhere; `span_around_recorded`, the new value-capturing mechanism,
/// for every other return type.
fn span_around(sig: &syn::Signature, paths: &[Path], body: &Block) -> syn::Result<Block> {
    if unrecorded_return(&sig.output) {
        span_around_unrecorded(sig, paths, body)
    } else {
        span_around_recorded(sig, paths, body)
    }
}

/// A dispatcher: one decision — whether a fn's written return type routes
/// its span to the unrecorded arm — `unascribable` alone (reused
/// unchanged from the async return-edge). A fn declaring no return type
/// at all (`syn::ReturnType::Default`) names neither `impl` nor `!` and
/// always routes to the recorded arm.
fn unrecorded_return(output: &syn::ReturnType) -> bool {
    match output {
        syn::ReturnType::Type(_, ty) => unascribable(ty),
        syn::ReturnType::Default => false,
    }
}

/// A cited fn's written return type, as tokens a closure's return-type
/// position or an outer `let` binding's ascription can name — `()` for a
/// fn declaring none.
fn return_type_tokens(output: &syn::ReturnType) -> proc_macro2::TokenStream {
    match output {
        syn::ReturnType::Type(_, ty) => ty.to_token_stream(),
        syn::ReturnType::Default => quote! { () },
    }
}
```

The recorded arm, for a sync fn — the body runs inside a closure whose
return type is explicitly ascribed to the cited fn's declared return
type, the pinning a diverging body otherwise loses, passed through a
generic `FnOnce` call so a body returning a value borrowed from
`&mut self` or a `&mut` parameter still compiles (Facts, above); the
three-tier probe reads `lid.outcome` from the closure's returned value,
written directly at this citation site, and `record_outcome` writes it,
handing the value back so it can stand in this block's tail position.
The `use` that brings `OutcomeDescribe` into scope for the one call it
enables is nested in a block expression, not a top-level statement
needing `#[allow(unused_imports)]` — measured clean under clippy
`-D warnings` (Facts, above):

```rust,ignore
fn span_around_recorded(sig: &syn::Signature, paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    let ty = return_type_tokens(&sig.output);
    Ok(parse_quote!({
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_entered = __lid_span.enter();
        let __lid_value: #ty = ::lid_rs::__private::call_once(move || -> #ty #body);
        let __lid_description = {
            use ::lid_rs::__private::OutcomeDescribe as _;
            (&&&::lid_rs::__private::OutcomeProbe(&__lid_value)).describe()
        };
        drop(__lid_entered);
        ::lid_rs::__private::record_outcome(&__lid_span, __lid_description, __lid_value)
    }))
}
```

The same one decision, for an `async fn`'s span, over
`async_span_around_unrecorded` (today's mechanism, unchanged) and
`async_span_around_recorded`. The recorded arm's span is cloned before
the `.await`, since the original is needed again afterward for
`record_outcome`'s call; `fake_return_edge` still pins the inner
`async move` block's inferred type, and the outer `let` binding that
receives the awaited value is ascribed a second time; the same
nested-block `use` carries the recorded arm here too. This arm needs no
`call_once`: an `async move` block is not a closure and has no closure
kind to infer (Facts, above):

```rust,ignore
fn async_span_around_recorded(sig: &syn::Signature, paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let fake_return_edge = fake_return_edge(&sig.output);
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    let ty = return_type_tokens(&sig.output);
    Ok(parse_quote! {{
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_inner = __lid_span.clone();
        let __lid_value: #ty = ::lid_rs::__private::tracing::Instrument::instrument(
            async move {
                #fake_return_edge
                #body
            },
            __lid_inner,
        )
        .await;
        let __lid_description = {
            use ::lid_rs::__private::OutcomeDescribe as _;
            (&&&::lid_rs::__private::OutcomeProbe(&__lid_value)).describe()
        };
        ::lid_rs::__private::record_outcome(&__lid_span, __lid_description, __lid_value)
    }})
}
```

The three-tier probe itself, and its delegate fns, land in `lid-rs`'s
`__private` module, beside `record_param`. `Ok`'s type name is a
dispatch, not a plain leaf: one decision, over whether the type's
`type_name` text is a path, delegating to `path_last_segment`'s call or
standing as a literal `full.to_string()` where there is no other work to
do:

```rust,ignore
/// Wraps a reference to a returned value so `OutcomeDescribe` can be
/// implemented for it at three different reference depths — the
/// mechanism the three tiers are selected through.
pub struct OutcomeProbe<'a, R>(pub &'a R);

/// What a returned value's span field, `lid.outcome`, is described as.
/// Three impls, at three reference depths, are the whole of the tiers:
/// the compiler tries the fewest-deref candidate first, so a
/// `Result<T, E>` whose `E` implements `Outcome` selects the
/// double-reference impl over the single-reference one, and a
/// non-`Result` value falls through to the value-typed blanket impl. The
/// macro's emission writes the call `(&&&OutcomeProbe(&value)).describe()`
/// directly at the citation site, never from inside a further shared,
/// already-generic function: a probe from inside a generic body sees only
/// the unconstrained type parameter, never the concrete type a real call
/// substitutes.
pub trait OutcomeDescribe {
    fn describe(&self) -> String;
}

impl<T, E: crate::outcome::Outcome> OutcomeDescribe for &&OutcomeProbe<'_, Result<T, E>> {
    fn describe(&self) -> String {
        match self.0 {
            Ok(_) => format!("Ok({})", ok_type_name::<T>()),
            Err(e) => format!("Err({})", err_variant(e)),
        }
    }
}

impl<T, E> OutcomeDescribe for &OutcomeProbe<'_, Result<T, E>> {
    fn describe(&self) -> String {
        match self.0 {
            Ok(_) => format!("Ok({})", ok_type_name::<T>()),
            Err(_) => format!("Err({})", err_sentinel()),
        }
    }
}

impl<R> OutcomeDescribe for OutcomeProbe<'_, R> {
    fn describe(&self) -> String {
        unit_outcome()
    }
}

/// `Ok`'s type name for `lid.outcome`: `core::any::type_name::<T>()`,
/// dispatched on whether its text is a path — one identifier, or several
/// joined by `::`, before any `<` — or any other shape (a tuple, a
/// reference, an array, a slice, a pointer, `dyn`, a function pointer). A
/// path's last segment is `path_last_segment`'s call; every other
/// shape's whole text is the fn's answer, unreduced, the same standing a
/// literal has in a decision with no other work to do.
pub fn ok_type_name<T: ?Sized>() -> String {
    let full = core::any::type_name::<T>();
    if is_path_type_name(full) { path_last_segment(full) } else { full.to_string() }
}

/// Whether a `type_name` text's head — everything before its first `<`,
/// or the whole text if it names none — is a path: every character
/// alphanumeric (Unicode), `_` or `:`, and nothing else. A tuple, a
/// reference, an array, a slice, and a pointer each hold a character none
/// of those admits; `dyn` and a function pointer's `fn` are each made
/// only of such characters but are not paths — the trait object's bound
/// or the parenthesized parameter list beside them holds one that is
/// not, so this test alone excludes both (Decisions, below).
fn is_path_type_name(full: &str) -> bool {
    let head = full.split_once('<').map_or(full, |(before, _)| before);
    head.chars().all(|c| c.is_alphanumeric() || c == '_' || c == ':')
}

/// A path's last `::`-segment, before its first `<` — the reduction a
/// path type's name keeps.
fn path_last_segment(full: &str) -> String {
    let head = full.split_once('<').map_or(full, |(before, _)| before);
    head.rsplit_once("::").map_or(head, |(_, last)| last).to_string()
}

/// The real variant a value whose type implements `Outcome` is.
/// Reachable only from `OutcomeDescribe`'s double-reference impl, itself
/// selected only once `E`'s concrete type is known to implement
/// `Outcome` at the citation site.
pub fn err_variant<E: crate::outcome::Outcome>(e: &E) -> String {
    e.variant().to_string()
}

/// The sentinel an `Err` records for an error type not known at the fn
/// to implement `Outcome` — a type with no implementation, or a type
/// parameter the fn does not bound on it — until a bound proves the
/// implementation to the compiler. `?` can never equal a real variant
/// identifier, so it can never falsely satisfy `closed_err`.
pub fn err_sentinel() -> String {
    "?".to_string()
}

/// What every return type but `Result<T, E>` records.
pub fn unit_outcome() -> String {
    "()".to_string()
}

/// Every recordable citation's recording call reaches this: writes
/// `description` into `span`'s `lid.outcome` field and hands `value`
/// back unchanged, so the call can stand in the body's tail position
/// without costing it the coercion to the fn's declared return type.
/// Carries no `#[implements]` citation, despite being a real, linkable
/// fn (Facts, above).
pub fn record_outcome<R>(span: &tracing::Span, description: String, value: R) -> R {
    span.record("lid.outcome", description.as_str());
    value
}

/// Passes a value-returning closure through a generic `FnOnce` call so a
/// body returning a value borrowed from `&mut self` or a `&mut`
/// parameter can still be captured for the probe: called bare, such a
/// closure fails to compile for a return type an elided lifetime ties to
/// a mutable capture, because nothing pins its inferred kind to
/// `FnOnce`; passed through this call instead, the same closure
/// compiles, because `FnOnce::call_once` consumes the closure outright
/// (Facts, above).
pub fn call_once<R>(f: impl FnOnce() -> R) -> R {
    f()
}
```

The claim object's qualification is reconciled against what a real span
actually records:

```rust,ignore
fn closed_ok(trace: &Trace, spec: &SpecMeta) -> bool {
    let closes = format!("Ok({})", last_segment(spec.claim.object));
    citing(trace, spec).iter().any(|span| span.outcome.as_deref() == Some(closes.as_str()))
}

fn closed_err(trace: &Trace, spec: &SpecMeta) -> bool {
    let closes = format!("Err({})", last_segment(spec.claim.object));
    citing(trace, spec).iter().any(|span| span.outcome.as_deref() == Some(closes.as_str()))
}

/// The part of a claim's object after its final `::` — what a real
/// span's recorded `lid.outcome` compares against, since
/// `ok_type_name`/`err_variant` never record a qualified path, whatever
/// a claim's object link spells out. Same idiom as
/// `cargo_lid_rs::conformance::last_segment`.
fn last_segment(path: &str) -> &str {
    path.rsplit_once("::").map_or(path, |(_, last)| last)
}
```

### Shape

| Item | Role |
|---|---|
| `lid_rs_macros::expand::span_around`, `async_span_around` | Dispatchers: one decision each (`unrecorded_return`'s answer), over the unrecorded and recorded leaf arms. |
| `span_around_unrecorded`, `async_span_around_unrecorded` | Today's mechanism, renamed, byte for byte — unchanged shape. |
| `span_around_recorded`, `async_span_around_recorded` | New leaves: build the span, capture the value, probe it, record it. |
| `unrecorded_return` | A dispatcher: its one match is the whole of its body — one flow decision, no other work, the same standing `ok_type_name`'s dispatch has. |
| `return_type_tokens` | A new leaf, no findings. |
| `lid_rs::__private::OutcomeDescribe::describe` (three impls) | Flow: each impl's body is a single `match` (two of the three) or a single call (the third) and nothing else — one flow decision, no other work, the same pattern `variant_arm`'s dispatcher already uses. |
| `ok_type_name` | A dispatcher: one decision (`is_path_type_name`'s answer), over `path_last_segment`'s call and a literal `full.to_string()` — the same standing a literal has in `unrecorded_return`'s second arm. |
| `is_path_type_name` | A leaf: one boolean expression, no findings. |
| `path_last_segment`, `err_variant`, `err_sentinel`, `unit_outcome`, `record_outcome`, `call_once` | New leaves, no findings. |
| `closed_ok`, `closed_err` | Unchanged shape (pre-existing leaves); their one call is `last_segment`, not a field read. |
| `last_segment` | A new leaf, one `rsplit_once` plus `map_or`. |

Measured (Facts, above): `cargo run -q -p cargo-lid-rs -- shape` — 441
lines before and after, no new finding.

### Phase 2 (exact text)

Five claims, `#[derive(Spec)]` unit structs appended to
`lid-rs/src/validate/spec.rs`, plus two pre-existing claims reworded in
place. Compiled and documented in a throwaway worktree off main
`974748d`: `cargo check --all-targets` clean, and
`RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --no-deps --document-private-items -p lid-rs`
clean — every intra-doc link below resolves.

```rust,ignore
/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names neither `impl` nor `!`, whose return type is
/// `Result<T, E>`, and whose body returns `Ok`, the `tracing::Span` it
/// opens shall carry `lid.outcome` naming `T`'s last segment when `T`'s
/// type name is a path, or `T`'s whole type name otherwise.
#[derive(Spec)]
pub struct AnOkReturnCarriesTheReturnedTypesLastSegment;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names neither `impl` nor `!`, whose return type is
/// `Result<T, E>`, and whose body returns `Err` of a value whose type is
/// known at the fn to implement `Outcome`, the `tracing::Span` it opens
/// shall carry `lid.outcome` naming the variant the value is.
#[derive(Spec)]
pub struct AnErrWithAnOutcomeImplementationCarriesItsVariant;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names neither `impl` nor `!`, whose return type is
/// `Result<T, E>`, and whose body returns `Err` of a value whose type is
/// not known at the fn to implement `Outcome`, the `tracing::Span` it
/// opens shall carry `lid.outcome` naming the sentinel `?`.
#[derive(Spec)]
pub struct AnUnprovenErrCarriesTheSentinel;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names neither `impl` nor `!`, and whose return type
/// is not `Result<T, E>`, the `tracing::Span` it opens shall carry
/// `lid.outcome` naming `()`.
#[derive(Spec)]
pub struct AReturnTypeThatIsNotAResultCarriesUnit;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// written return type names `impl` or `!`, the `tracing::Span` it opens
/// shall carry `lid.outcome` naming `()`, unchanged from before this
/// change.
#[derive(Spec)]
pub struct AnUnrecordableReturnTypeKeepsTodaysUnitOutcome;
```

The reworded pair, in place, no rename:

```rust,ignore
/// When [`event_driven`](fn@crate::validate::event_driven) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim closed
/// `Ok` naming the last segment of the claim's
/// [`object`](crate::claim::ClaimMeta::object), it shall be satisfied.
#[derive(Spec)]
pub struct TheEventDrivenRuleIsSatisfiedByAnOkOutcome;
```

```rust,ignore
/// When [`unwanted`](fn@crate::validate::unwanted) is given a
/// [`Trace`](crate::validate::Trace) in which a span citing the claim closed
/// `Err` naming the last segment of the claim's
/// [`object`](crate::claim::ClaimMeta::object), it shall be satisfied.
#[derive(Spec)]
pub struct TheUnwantedRuleIsSatisfiedByAnErrOutcome;
```

Four forms, not five, would leave two of them identical in what they
state ("records `()`") while true for different reasons; five, not four,
keeps each validated through its own code path rather than folding two
into one imprecise sentence. Each of the four probe-answering claims
carries the same capture condition — the written return type names
neither `impl` nor `!` — the test the code itself runs (`unascribable`,
`lid-rs-macros/src/expand.rs` about :1019-1024), not a broader semantic
description of it. "Return type," not "written return type," names
`Result<T, E>` in claims 1 through 4: tier selection is type-level, so a
fn written `-> ToolResult` — an alias whose written tokens are not
`Result<T, E>` — still records `Ok`/`Err` once `ToolResult` resolves to
one. "Written" is kept only where the test really is syntactic: the
capture condition itself, and claim 5's exclusion.

- **`AnOkReturnCarriesTheReturnedTypesLastSegment`,
  `AnErrWithAnOutcomeImplementationCarriesItsVariant`,
  `AnUnprovenErrCarriesTheSentinel`, `AReturnTypeThatIsNotAResultCarriesUnit`.**
  Actor: `` [`implements`](macro@crate::implements) `` — the four forms the
  recorded arm's tiered probe answers, reached whenever a cited fn's
  return type is not excluded from capture. Subject: none — the clause
  holds no other link. Cited by a hand edge naming `lid_rs_macros::expand`
  (Facts, above); its S2-op is the uncounted "cannot be joined" note.
- **`AnUnrecordableReturnTypeKeepsTodaysUnitOutcome`.** Actor:
  `` [`implements`](macro@crate::implements) ``, subject: none. The one
  form the value-capturing mechanism itself excludes — kept apart from
  `AReturnTypeThatIsNotAResultCarriesUnit` because a real span never
  reaches it through the same code path: this claim's fn never builds
  the tiered probe at all, `unrecorded_return` having already routed it to
  the wholly unrecorded arm (`span_around_unrecorded`); the other's fn
  builds the probe and is answered by its third tier (`unit_outcome`).
  Cited by a hand edge naming `lid_rs_macros::expand`, the same form the
  variant method's macro-actor claim already uses. Its S2-op is the
  uncounted "cannot be joined" note.
- **`TheEventDrivenRuleIsSatisfiedByAnOkOutcome`.** Actor:
  `` [`event_driven`](fn@crate::validate::event_driven) ``. Subject:
  `` [`Trace`](crate::validate::Trace) `` — the first unmarked link in the
  clause. Unchanged from before this amendment; only the doc comment's
  wording changed, to say "last segment."
- **`TheUnwantedRuleIsSatisfiedByAnErrOutcome`.** Actor:
  `` [`unwanted`](fn@crate::validate::unwanted) ``. Subject:
  `` [`Trace`](crate::validate::Trace) ``. Unchanged from before this
  amendment for the same reason.

### Validation

- **The end-to-end harness.** One `#[validates]` test,
  `an_ok_return_carries_the_returned_types_last_segment_end_to_end`, in
  `validate/mod.rs`'s test module, cites all five claims above and runs
  `tests/ui/async/pass/outcome_value.rs` through
  `trybuild::TestCases::new().pass(..)`. The fixture installs a capture
  (`lid_rs::validate::captured`, the same seam `#[validates]`'s capture
  already uses) around real `#[implements]`-cited fns — each cited on a
  fixture claim of its own, marked `#[lid(free)]`, so the fixture adds no
  implementer row to any real claim and no trace section — and
  reads each one's `lid.outcome` back out of the trace. The rows, driven
  the way the existing `lid-rs/tests/ui/async/pass/*.rs` fixtures drive
  their futures (the same hand-written, dependency-free `block_on`
  reused, not a second one invented):
  - a plain path (`Ok(u32)`), a typed `Err` (`Err(Refused)`), an untyped
    `Err` (`Err(?)`), a non-`Result` return (`()`), a generic path
    (`Ok(Vec)`), a tuple (`Ok((u8, alloc::string::String))`, its whole,
    qualified text, not a path), the fixture's crate-root type
    (`Ok(Typed)`), a function pointer (asserted on its shape rather than
    its literal text, since `trybuild` numbers its generated crate per
    process — Facts, above — `starts_with("Ok(fn() -> ")` and
    `ends_with("::Typed)")`), a real standard-library type whose
    definition module carries an interior `_` (`Ok(VecDeque)`), and a
    type whose name is not ASCII (`Ok(Größe)`);
  - a sync `&mut self` fn returning an elided-lifetime path that
    borrows (`Result<Guard<'_>, Typed>`, asserting `Ok(Guard)`), and a
    sync `&mut self` fn returning `Result<&mut u8, Typed>` (asserting
    `Ok(&mut u8)`, measured, not assumed) — the shapes `call_once`
    exists for (Facts, above);
  - `unascribable_return`, a fn returning `impl core::fmt::Display`,
    asserting `()` through the excluded arm — claim 5's row;
  - a fn generic over `E: Outcome`, called with `Refused`
    (`Err(Refused)`), and a fn generic over an unbounded `E`, called with
    the same value (`Err(?)`) — showing that the fn's own bound, not the
    argument's concrete type, decides the tier;
  - an `async fn` returning `Ok(u32)`, an `async fn` returning a typed
    `Err(Refused)`, an `async fn` whose return type names `impl`
    (asserting `()`), and an `async fn` on `&mut self` returning the
    elided-lifetime borrowing path (asserting `Ok(Guard)`) — the rows
    that give `async_span_around_recorded` a real assertion.

  **No `#[implements]` citation appears anywhere inside the lib** — every
  citation the real emission is exercised through lives in the fixture, a
  separate binary (README §5.2).
- **The claim object's qualification.** A second validating test,
  `the_event_driven_rule_is_satisfied_by_an_ok_outcome_qualified`, builds
  two claims from the fixture helper already in `validate`'s test module,
  with only the recorded value's qualification varied — the bare recorded
  spelling satisfies a qualified object, the qualified spelling never
  does, since no real emission ever produces one. Cited on both
  `TheEventDrivenRuleIsSatisfiedByAnOkOutcome` and
  `TheUnwantedRuleIsSatisfiedByAnErrOutcome`, strengthening rather than
  duplicating their existing tests (check 14 admits a validator named for
  any one of the claims it cites).
- **Which validator makes each claim red at Phase 5, and why — measured
  directly**, at the Phase 5 checkpoint (emission unwired, today's
  `span_around`; `last_segment` `todo!()`), not inferred:
  - `an_ok_return_carries_the_returned_types_last_segment_end_to_end`
    is red because the trybuild subprocess's `fn main` fails at run
    time: its first assertion,
    `assert_eq!(outcome_of("typed_ok").as_deref(), Some("Ok(u32)"))`,
    reads `left: Some("()"), right: Some("Ok(u32)")` — today's
    `Returned` guard still records the fixed `()` for every span.
    Nothing here panics on a `todo!()`; the eight `__private` items and
    the dispatch all land complete at Phase 3/4 (`lib.rs`'s phase-path
    policy admits nothing else there), so there is no leaf left to panic
    on.
  - **`AReturnTypeThatIsNotAResultCarriesUnit` and
    `AnUnrecordableReturnTypeKeepsTodaysUnitOutcome` are both already true
    before this change lands** — today, every span closes recording `()`,
    whatever its cited fn returns, so both claims' stated behaviour
    already holds. Neither is red because its assertion fails: the one
    shared harness citing all five claims fails first on `typed_ok`'s
    assertion, ahead of `not_a_result`'s and `unascribable_return`'s in
    the same `fn main`, so the test as a whole is red and satisfies
    `red_verdict` for all five claims it cites at once, not because these
    two claims' specific behaviour is disproven. Their assertions do pass
    once reached, both before and after this change; what changes is only
    that the fixture around them exists and runs.
  - `the_event_driven_rule_is_satisfied_by_an_ok_outcome` and its
    qualified-object neighbour both panic on `last_segment`'s `todo!()`
    (`lid-rs/src/validate/mod.rs:540`, "not yet implemented: path:
    Account" and "not yet implemented: path: app::Account"),
    collaterally: `closed_ok`'s body calls `last_segment` before
    comparing, so a claim complete since an earlier slice turns red
    through a change to a fn it did not itself gain.
  - `the_unwanted_rule_is_satisfied_by_an_err_outcome` panics the same
    way, naming `InvalidCredentials`.
  - Neither `TheEventDrivenRuleIsSatisfiedByAnOkOutcome` nor
    `TheUnwantedRuleIsSatisfiedByAnErrOutcome` is in this branch's red set
    (Facts, above) — a reworded, unrenamed claim's `struct` line never
    appears as an added line of the diff `added_structs` reads. Both are
    validated and both are red regardless; phase-check 5 does not ask
    about either, the same standing exception `cargo test --lib` failing
    mid-slice already carries.

### Check 12

Measured, the final run over the whole diff:
`cargo run -q -p cargo-lid-rs -- mutants --diff-base main` found 37
mutants across five groups. 29 caught, 8 unviable, 0 survived.

- **Two `Traced` pairs, 2 mutants each, both fully caught.** `closed_ok`'s
  mutants (`true`, `false`) trace to `TheEventDrivenRuleIsSatisfiedByAnOkOutcome`'s
  two validators — the pre-existing test and the qualified-object test,
  since the latter cites that claim too. `closed_err`'s mutants trace the
  same way, to the qualified-object test and
  `TheUnwantedRuleIsSatisfiedByAnErrOutcome`'s pre-existing test.
- **One `ModuleFallback` group of 24 mutants, over `lib.rs`'s module —
  22 caught, 2 unviable.** Every mutant in the three `OutcomeDescribe`
  impls, `ok_type_name`'s dispatch, `is_path_type_name`,
  `path_last_segment`, `err_variant` and `err_sentinel`, `unit_outcome`,
  is caught: `is_path_type_name`'s two `||`-to-`&&` and two `==`-to-`!=`
  mutants are killed between `crate_root_ok`, `vec_deque_ok`,
  `generic_path`, `tuple_ok` and `fn_pointer_ok`, each real cited fn the
  end-to-end fixture carries — a path whose head contains `:` or `_`, and
  a non-path head containing neither, are each needed to reach one of the
  four. **Unviable: `record_outcome`'s and `call_once`'s one mutant
  each**, both a `Default::default()` substitution on a generic return —
  neither compiles, since neither fn's `R` carries a `Default` bound.
  None of these items carries a claim (Decisions, above), so
  `specs_for_fn` never finds them by name; `specs_in_file` finds every
  claim any hand edge in `lib.rs` cites instead — the five claims above
  among them — and the test set is every validator of any of those, 21
  tests including the end-to-end harness.
  `plan_for_mutant` keys a hand edge's `file` on where `macro_edge!` was
  written, not on where the mutated item lives, so this is the
  granularity a helper behind a hand-edged macro-actor claim gets:
  coarser than a `Traced` group, still measured to 0 survivors.
- **One `ModuleFallback` group of 2 mutants, over `validate/mod.rs`'s
  module (60 tests: 59 of `validate::tests`, plus one
  `lid_rs_macros::tests` validator that cites the same module's claims) —
  both caught.** `last_segment`'s two mutants (`""`, `"xyzzy"`), reached by
  the whole module's validators, the qualified-object test's two
  assertions foremost among them. `last_segment` carries no
  `#[implements]`, like its neighbour `citing`, so check 12 plans it by
  the module fallback.
- **One `FullSuite` group, 7 mutants — 1 caught, 6 unviable.** This is
  the dispatcher wiring `span_around`/`async_span_around` and
  `unrecorded_return` in `expand.rs`: no per-claim validator runs this
  code alone, since a hand edge's `file` is always where `macro_edge!`
  was written (`lib.rs`), never `lid_rs_macros/src/expand.rs`, so
  neither `specs_for_fn` nor `specs_in_file`
  (`cargo-lid-rs/src/mapping.rs`) ever matches a mutant found there.
  Named individually:
  - `unrecorded_return -> bool` with `true`: caught. Routing every
    citation to the unrecorded arm makes `typed_ok`'s span close `()`
    instead of `Ok(u32)`, the same assertion the Phase 5 red state fails
    on (Validation, above).
  - `unrecorded_return -> bool` with `false`: unviable. Routing
    `unascribable_return`'s `impl core::fmt::Display` return through the
    recorded arm splices that written type into a `let` binding's
    ascription, which `rustc` refuses (`impl Trait` is not legal outside
    a fn or method's return position) — a compile failure, not a
    wrong answer.
  - `span_around`, `span_around_recorded`, `async_span_around` and
    `async_span_around_recorded`, each `-> syn::Result<Block>` with
    `Ok(Default::default())`: all four unviable. `syn::Block` carries no
    `Default` impl, so `lid-rs-macros` itself fails to compile.
  - `return_type_tokens -> proc_macro2::TokenStream` with
    `Default::default()`: unviable. `TokenStream` does carry `Default`,
    so `lid-rs-macros` compiles, but the empty stream it returns
    splices into every `#ty` position as no type at all
    (`let __lid_value: = ...`), so every citation's emission fails to
    compile instead.

### What lands by hand

Two hand edits, in order, neither a phase commit — the same order the
variant method's emission used, for the same reason: a macro-actor claim
needs genuine red at Phase 5, and its real implementation is not
reachable by any phase of this branch to defer further.

1. **The pin, before Phase 5.**
   `lid-rs/tests/ui/async/pass/outcome_value.rs` — the fixture file
   alone, its claims marked `#[lid(free)]` so it adds no trace section or
   implementer row to any real claim (Decisions, below). It compiles
   under either mechanism — nothing in its fns' signatures depends on
   which arm handles them — but a trybuild `pass` fixture is run, not
   merely compiled: with the recorded arm unwired, its `main`'s
   assertions (`Ok(u32)`, and so on) fail at run time, giving these
   claims' genuine red without a `todo!()`.
2. **The swap, after Phase 5, before the Phase 6/7 agent is spawned.**
   `lid-rs-macros/src/expand.rs`'s whole new content — the dispatcher
   wiring in `span_around`/`async_span_around`, `span_around_recorded`,
   `async_span_around_recorded`, `unrecorded_return` and
   `return_type_tokens`, landing complete, not as a `todo!()` skeleton
   Phase 6/7 fills in, since it is what turns the pinned fixture's red
   green. `span_around_unrecorded`/`async_span_around_unrecorded` are the
   renamed, otherwise byte-for-byte original bodies; nothing else in
   `expand.rs` is touched. No `#[allow]` anywhere in this content (Design,
   above; Facts, above).

Phase 6 has no commit of its own in this toolchain — the same agent that
implements `last_segment` also gates, so the swap must land before that
agent is spawned, not merely before its commit.

### Decisions

| Decision | Chosen | Rejected alternative | Rationale |
|---|---|---|---|
| The claims are behavioural, with the macro as actor — PO ruling 2026-09-27 | One claim per recorded form (five total), each actor `` [`implements`](macro@crate::implements) ``, validated end to end by the trybuild fixture; no `#[implements]` citation on any fixture fn inside the lib | Six helper-level claims, each naming its delegate fn as a plain, unmarked term with no actor at all | None of the six compiled: a claim's actor or subject must be a link an operation mark marks, and a bare backticked term is not a link (`fn roles`). The tier dispatch is the change's whole user-visible decision and needed a claim about the macro's real behaviour, not six claims about private helpers' isolated correctness. |
| The `__private` helpers stay complete and uncited — PO ruling 2026-09-27 | Hand edges from `lib.rs` cite all five claims against `lid_rs_macros::expand` — the same module-level granularity every other macro-actor claim in this document already uses — reached by check 12 through the shared file-level fallback, measured to 0 survivors | A hand edge naming each delegate fn directly (`lid_rs::__private::ok_type_name`, and so on), the `record_param` precedent's granularity | `record_param`'s edge matches its actor exactly (`fn@crate::__private::record_param`) and so is `Matched` — no S2-op line at all. These five claims' actor is the macro, not a delegate fn, so a hand edge naming a `lid_rs::__private::*` item directly is itself an in-crate implementer S2-op's join finds and reports unmatched (`owned_by_crate`) — a counted finding, not the uncounted note every other macro-actor claim carries. Measured: edging to `lid_rs_macros::expand` instead keeps conform's Findings table unchanged (Facts, above). |
| Red at Phase 5 through one shared harness — PO ruling 2026-09-27 | One `#[validates]` test in `validate/mod.rs`'s test module runs the pinned trybuild fixture and cites all five claims; it is red because the emission is unwired, not because a leaf is `todo!()` | Five or six separate direct unit tests of the private helpers, red on `todo!()` | The helpers land complete at Phase 3/4 (`lib.rs`'s phase-path policy admits nothing else there); a direct test of a complete fn passes immediately, and `red_verdict` refuses Phase 5 the moment any validator of a red-set claim passes before the real behaviour exists. The one shared harness is red for the true reason instead: the recorded arm is not wired into `expand.rs` until the hand swap. |
| The two rule claims are reworded, not renamed — PO ruling 2026-09-27 | `TheEventDrivenRuleIsSatisfiedByAnOkOutcome` and `TheUnwantedRuleIsSatisfiedByAnErrOutcome` keep their names; only their doc comments change, to say "last segment" | A rename, or a new claim alongside the old one, deprecating it | A doc-comment-only edit declares no new `struct` line, so it is invisible to `added_structs`, which scans a diff's added lines for one that declares `struct <Name>` — confirmed by a real diff against `main`: neither `pub struct` line carries a `+` or a `-`. Neither claim enters phase-check 5's red set on this branch; the qualified-object test and the two pre-existing tests it strengthens turn red anyway, collaterally, through `last_segment`'s `todo!()` — read directly from a real Phase 5 run (Validation, above). |
| No `#[allow]` in the emission — PO ruling 2026-09-27 | The `use ::lid_rs::__private::OutcomeDescribe as _;` import is scoped inside a nested block expression, immediately around the one call it enables | `#[allow(unused_imports)]` on the `use` statement | Measured: `cargo clippy --all-targets --locked -- -D warnings` is clean with the import nested and no `#[allow]` anywhere in the emission; the CLAUDE.md exception is only for macro-generated registration statics (README §5.1), which this is not. |
| `Err` records its real variant, through the three-tier probe — PO ruling 2026-09-27: accepted | The three-tier autoref probe, called at the expansion site | The sentinel `?` unconditionally, until the bound lands | Measured directly against the real toolchain: the bound needs no read mechanism once it lands, since tier one always applies to an unmarked `E` the moment it is bound. The sentinel unconditionally would record `Err(?)` for an `E` that already implements `Outcome`, the exact case this change exists for, and would push a whole redesign onto the later bound change. |
| Claims 2 and 3 split on whether `E` is known at the fn to implement `Outcome`, not on genericity — PO ruling 2026-09-28 | "Known at the fn to implement `Outcome`" (claim 2) and its negation (claim 3), covering a concrete implementing type and a bounded generic alike on one side, an unimplemented type and an unbounded generic alike on the other | "Whose type implements `Outcome`" and "whose type the fn is generic over" | Measured directly, called inside the fn as the expansion is: a fn generic over `E: Outcome`, called with a type that implements it, records `Err` of the real variant — tier one, because the fn's own bound proves `E: Outcome` at the expansion site. So "whose type the fn is generic over" is false of a bounded generic, and describes the same fn as claim 2 with a different outcome. |
| The sync recorded arm passes its closure through a generic `FnOnce` call — PO ruling 2026-09-28 | Wrap the recorded arm's empty-parameter closure in a call to `lid_rs::__private::call_once` | A syntactic scan for any `&` in the written return type (`borrows`), keeping such a return type on the unrecorded mechanism | Measured: the syntactic scan is blind to an elided-lifetime return type that borrows (`Result<Guard, Refused>` from `&mut self`, whose tokens hold no `&` at all) and would have let such a fn reach the bare-closure form, which fails to compile. `call_once` fixes the true cause — the closure's inferred kind — and compiles all four measured shapes, including ones the scan would have excluded needlessly (`Result<&mut u8, Refused>`). The one cited workspace fn the scan would exclude, `bearer`, records a real value (Facts, above). |
| The path test reads the head's characters alone — PO ruling 2026-09-28 | Every character of the head before the first `<` is `char::is_alphanumeric`, `_` or `:` | An additional test on the opening character, ASCII-only | Redundant: any text the opening-character test would additionally reject has a head made only of identifier characters and `::` that opens with `_` or a digit, and no `type_name` text this crate can produce ever does — it is always qualified from its compilation unit's name first. Rejecting on ASCII alone is also wrong by that logic: `type_name::<Größe>()` is a path whose head contains a non-ASCII letter, measured directly, so an ASCII-only test would record it whole instead of reducing it. |
| `Ok`'s name from `core::any::type_name`, dispatched on whether it is a path — PO ruling 2026-09-28 | A path's last `::`-segment before its first `<`; every other shape's whole, qualified text unreduced — a tuple, a reference, an array, a slice, a pointer, `dyn`, a function pointer all fall to the second branch | Reducing every shape to a last `::`-segment unconditionally, mangling a tuple containing a path (`(u8, String)` to `String)`, a dangling close-paren left on the end) | Measured directly against the real toolchain and against two already-cited production fns returning exactly this shape (`worker_session`, `review_session`, Facts above): the unconditional reduction was never correct for a non-path shape, only silent about it. The path/non-path dispatch costs one more decision and renders every shape it was measured against exactly. |
| `validate` owns this amendment — PO ruling 2026-09-27: accepted | One LLD, `lid-rs/src/validate/lld.md`, on branch `lld/validate--outcome-value`, spanning both `lid-rs` and `lid-rs-macros` | A separate LLD in `lid-rs-macros/src/lld.md`, mirroring where most of the new leaf code lands | The claims are validate's (event-driven and unwanted rule satisfaction), and the precedent — `derive(Outcome)`'s first landing across the same crate boundary, and the parameter bound before it — already establishes that the claim-owning slice's LLD, not the leaf-owning crate's, records a cross-crate change. |
| Check 12 over the whole diff is measured to 0 survivors before this document is committed — PO ruling 2026-09-27: required, and met | Every tier's logic reached by check 12 through the shared file-level fallback, measured to 0 survivors across eight helpers | Deferring the mutation measurement to Phase 2, or citing a Phase-3-complete helper directly from a validating test to close a survivor | A design whose citations are decorative is not a finished Phase 1; the measurement belongs to Phase 1, not to a later phase's discovery. A validator that calls a Phase-3-complete helper directly is green at Phase 5 before the real emission exists, so every kill had to run through the one shared, emission-driven harness. |
| The seat order: Phase 3/4 complete, hand pin, Phase 5, hand swap, Phase 6/7 — PO ruling 2026-09-27: accepted | This order, following the variant method's precedent | A hand commit after the Phase 7 gate | A hand commit after the gate would land on main ungated, the one thing the gate exists to prevent (README §4.5, and this workspace's second tenet). |
| Where the end-to-end fixture lives — PO ruling 2026-09-27: accepted by measurement | A trybuild `pass/` fixture under `tests/ui/async/pass/`, its claims `#[lid(free)]` | A cited fixture fn inside `validate`'s lib test module | A fixture fn cited from inside the lib adds a new implementer row to whatever claim it cites, in the crate's registry (measured: citing a fixture fn directly on a real claim from inside the lib test module raised validate's Findings row from 9 to 10). A separate binary (README §5.2) adds neither. |
| The claim object's qualification is reconciled by comparing last segments, not by requiring every claim's object to be written unqualified | `last_segment` on both sides of the comparison | Requiring every claim author to write an object with no `::` in it | The object is a doc-link target, and a doc link to a type outside the current module is routinely qualified; forbidding that would fight rustdoc's linking convention for no benefit, since the reduction is free and total. |

### Deferred

1. **The bound itself** (`E: Outcome` at every cited fn's boundary,
   unless marked `#[lid(untyped_error)]`) is a later, separate change. Its
   read mechanism needs nothing this change has not already built: tier
   one already applies the moment `E` is concretely bound.
   Closed, 2026-09-28 (the error bound): `lid-rs-macros/src/lld.md`,
   "Amendment 2026-09-28 (the error bound)" — every `#[implements]`-cited
   fn's resolved `Result<_, E>` binds `E: Outcome` unless the fn carries
   `#[lid(untyped_error)]`.
2. **`lid-rs/tests/ui/async/pass/question_mark.rs`'s mark.** Its error
   type cannot derive `Outcome`; once the bound lands it will need
   `#[lid(untyped_error)]` on the fn that coerces through it. That mark
   lands with the bound's cascade, not this change.
   Closed, 2026-09-28 (the untyped-error seed): the mark landed in `cb17d10`,
   ahead of the bound itself, part of the 377-mark cascade
   (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error bound)").
3. **The per-slice error enums** the bound will eventually cover are the
   owner's later design, reserved for that later batch.
4. **Cancellation, claimed.** A recorded-mechanism future dropped while
   suspended records `lid.outcome` absent (Facts, above), but no claim
   states it and no validator drops a future mid-`Pending`. The unrecorded
   mechanism still records `()` on cancellation. One later change owns both:
   a claim with a cancelling fixture, and the unrecorded mechanism brought
   in line.
   Closed, 2026-09-29 (cancellation): `lid-rs/src/validate/lld.md`,
   "Amendment 2026-09-29 (cancellation)" — both mechanisms claimed and
   measured; `async_span_around_unrecorded` records after its inner
   `async move` block's `.await` instead of on a `Returned` guard's `Drop`.

### Per-phase sequence

1. Phase 1 — this amendment.
2. Phase 2 — the five claims above, appended to `lid-rs/src/validate/spec.rs`,
   and the two pre-existing rule claims reworded in place, "Phase 2 (exact
   text)," above.
3. Phase 3/4 (companion, `lid-rs/src/lib.rs`; own slice, `lid-rs/src/validate/mod.rs`):
   `lib.rs`'s `OutcomeProbe`, `OutcomeDescribe` and its three impls, and its
   delegate fns (`ok_type_name`, `is_path_type_name`, `path_last_segment`,
   `err_variant`, `err_sentinel`, `unit_outcome`, `record_outcome`,
   `call_once`) all land complete, not `todo!()` — `lib.rs`'s phase path
   policy admits it only at Phases 3 and 4, the same reason `record_param`
   landed complete there rather than at Phase 7. Its five hand-authored
   edges land in the same `const _` block as `record_param`'s.
   `validate/mod.rs` gains `last_segment` as a `todo!()` leaf, and
   `closed_ok`/`closed_err` are edited to call it — collaterally reddening
   the two pre-existing tests that already exercise them, the same
   standing exception `cargo test --lib` already accepts mid-slice, though
   neither claim those tests validate enters phase-check 5's red set
   (Decisions, above). `lid-rs-macros/src/expand.rs` is **not** touched —
   `span_around`, `async_span_around` and every fn beside them stay
   exactly as they are today.

   **Hand pin** (before Phase 5, "What lands by hand," above):
   `tests/ui/async/pass/outcome_value.rs`.
4. Phase 5 (own slice, `lid-rs/src/validate/mod.rs`): the two new
   validating tests, "Validation," above — the end-to-end harness citing
   all five new claims, and the qualified-object test strengthening the
   two reworded ones. Confirm the red table there: the harness is red on
   the fixture's run-time assertion, not a `todo!()` — true even for the
   two claims already true before this change lands, since the harness's
   first failing assertion is a different claim's; the qualified-object
   test and the two pre-existing tests beside it are red on
   `last_segment`'s `todo!()`, collaterally.

   **Hand swap** (after Phase 5, before the Phase 6/7 agent is spawned,
   "What lands by hand," above): `lid-rs-macros/src/expand.rs`'s whole new
   content.
5. Phase 6/7 (one agent, own slice only): implement `last_segment`
   ("Design," above) — the one remaining `todo!()` leaf in the slice's
   claim set; this alone turns the qualified-object test and its two
   collateral neighbours green, and the pinned fixture's run already
   turned green at the hand swap. Gate.

No Phase 8: nothing is renamed, deprecated, or aliased.

### Landing obligations

Grepped `lid.outcome`, `Outcome` impl, and the variant method's
Landing-obligations note across README and the HLD on main `974748d`.

- **README §6.4.** Currently reads (`README.md:1143-1147`, in part):
  "`#[implements]` wraps the body in a `tracing` span (`target = "lid"`,
  level configurable) named for the function — a claim's actor — carrying
  `lid.claims`, each parameter through its `Traceable` policy — a subject
  among them — and `lid.outcome` on exit through the return type's
  `Outcome` impl. On an `async fn` it instruments that fn's own future with
  `tracing::Instrument`, entering the span once per poll." Replace the
  sentence about `lid.outcome` with: "and `lid.outcome` on exit: for a
  `Result<T, E>` return, `Ok` names `T`'s last segment when `T`'s type
  name is a path, or `T`'s whole, qualified type name otherwise, and
  `Err` names the variant the value is once its type is known at the fn
  to implement `Outcome`; `Err(?)` for an error type not known at the fn
  to implement `Outcome`; `()` for every other return type, and for one
  whose written return type names `impl` or `!`." The rest of the
  paragraph, including the `async fn` sentence, is unaffected.
- **README §12, "What is built."** Currently reads (in part, before "Not
  built:"): "...`Traceable` recording on every covered parameter
  (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
  bound)"); `#[implements]` consumes and registers both marks,
  stale-checks only `#[lid(untraced)]`; `MARKS` holds only its canary
  mark; `trace.md` counts each slice's marks, the canary excluded. Not
  built: ...". Insert, before "Not built:": "; `lid.outcome` recording a
  real `Ok`/`Err` value through a three-tier autoref probe — `Ok`'s type
  name, reduced to its last segment when it is a path, its whole
  qualified text otherwise; `Err`'s variant once its type is known at the
  fn to implement `Outcome`, the sentinel `?` otherwise; `()` unchanged
  for every other return type (`lid-rs/src/validate/lld.md`, "Amendment
  2026-09-27 (the outcome value)")."
- **HLD row 20.** Currently reads (in part): "...`Traceable` recording on
  every covered parameter (`lid-rs-macros/src/lld.md`, "Amendment
  2026-09-27 (the parameter bound)"). **Not delivered:** `lid_rs::spawn`,
  ...". Insert, before "**Not delivered:**": "; the three-tier autoref
  probe recording a real `Ok`/`Err` value as `lid.outcome` — `Ok`'s type
  name, reduced when it is a path, whole otherwise — the sentinel `?` for
  an error type not known at the fn to implement `Outcome`, `()`
  unchanged for every other return type (`lid-rs/src/validate/lld.md`,
  "Amendment 2026-09-27 (the outcome value)")".
- **The outcome slice's Deferred item 3** (`lid-rs/src/outcome/lld.md`,
  "Amendment 2026-09-27 (the variant method)": "`closed_ok`/`closed_err`'s
  comparison, and the value-capture emission that would let a span record
  a real variant. Both belong to the next change; this one only makes the
  variant readable.") is fulfilled by this change; it remains true as
  written and needs no edit.
- **No other LLD's sentence is made false.** The `.stderr` fixtures
  grepped for `Outcome`/`Result`/`lid.outcome` under
  `lid-rs/tests/ui/{outcome,claim,noun_assertion/subject,vocab}/fail/`
  print only an `impl Outcome for CanaryOutcome` opening line, an
  `E0277`/`E0599` message about the `Outcome` trait's bound, or a claim
  name — none of which this change alters; confirmed unchanged by a full
  `cargo test --lib --workspace` run against the final state (Facts,
  above).

### References

- `lid-rs/src/outcome/lld.md` — the variant method, the amendment this one
  reads its value through, and the precedent for the seat order and the
  hand-pin/hand-swap split.
- `lid-rs-macros/src/lld.md` — the parameter bound, the precedent for a
  companion crate's `__private` items landing complete at Phase 3/4.
- `lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (recorded
  parameters)" — the same document, immediately above this amendment: the
  wire contract this change's claims sit beside.

## Amendment 2026-09-29 (sentinel retired)

### Context

`lid-rs-macros/src/lld.md`, "Amendment 2026-09-29 (marks deleted)" made the
error bound (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error
bound)") unconditional: `error_bound_check_tokens` lost its early return,
and with it the only way a `#[implements]`-cited fn's `Result` error type
could compile without provably implementing `Outcome`. That document's own
Decisions row, "`AnUnprovenErrCarriesTheSentinel`, left cited but
unexercised," and its Deferred item 1 both name this change: with the
exemption gone, `OutcomeDescribe`'s single-reference impl — the tier
`AnUnprovenErrCarriesTheSentinel` (`lid-rs/src/validate/spec.rs`) describes
— can no longer be selected by any citation that compiles. This is change 4
of the five that delete `#[lid(untraced)]` and `#[lid(untyped_error)]` from
the language; change 5 (`lid-rs/src/registry/lld.md`) retires `MARKS`.

The design the tiered probe was built by is "Amendment 2026-09-27 (the
outcome value)", above, left as written; this document does not restate it.

### What goes

Defined as everything whose only reason to exist is to produce or describe
the `Err(?)` sentinel:

- `OutcomeDescribe`'s single-reference impl, `impl<T, E> OutcomeDescribe
  for &OutcomeProbe<'_, Result<T, E>>` (`lid-rs/src/lib.rs`).
- `err_sentinel` (`lid-rs/src/lib.rs`).
- The claim, `AnUnprovenErrCarriesTheSentinel`
  (`lid-rs/src/validate/spec.rs`).
- Its hand edge in `lid-rs/src/lib.rs`: the claim's own line in the
  `#[doc = "Implements [...]"]` link list (one of twenty-nine, narrowing to
  twenty-eight), and its own `macro_edge!` line (one of twenty-nine,
  narrowing to twenty-eight).
- The validator's citation of it:
  `an_ok_return_carries_the_returned_types_last_segment_end_to_end`'s own
  `#[validates(...)]` list (`lid-rs/src/validate/mod.rs`).

What stays, and why. `OutcomeDescribe`'s double-reference impl (`E:
Outcome`) and its bare, blanket impl; the call site itself,
`(&&&OutcomeProbe(&value)).describe()`, in both `span_around_recorded` and
`async_span_around_recorded` (`lid-rs-macros/src/expand.rs`) — untouched:
autoref from that call site reaches the bare impl directly, with no impl at
the depth between, once the middle one is gone (The spike, below). Every
delegate fn beside the probe — `ok_type_name`, `is_path_type_name`,
`path_last_segment`, `err_variant`, `unit_outcome`, `record_outcome`,
`call_once` — stays: each is read by a surviving tier or by another fn's
own dispatch, none by the deleted one alone. The other four claims from
"Amendment 2026-09-27 (the outcome value)" stay:
`AnOkReturnCarriesTheReturnedTypesLastSegment`,
`AnErrWithAnOutcomeImplementationCarriesItsVariant`,
`AReturnTypeThatIsNotAResultCarriesUnit`,
`AnUnrecordableReturnTypeKeepsTodaysUnitOutcome`.

**No use of any deleted item exists outside this set.** `err_sentinel`,
`AnUnprovenErrCarriesTheSentinel`, and the single-reference impl's own
trait and type names name no site, across every `.rs`, `.md` and `.stderr`
file in the workspace at `HEAD`, beyond those already named above — the
hand edge's two lines, the validator's citation, and the deleted items' own
definitions and bodies. No `#[validates]` list, no `#[doc]` link list, no
`macro_edge!` line and no fixture string names either deleted item anywhere
else in the workspace.

**Every item whose only reader is one of these**: none. Neither
`err_sentinel` nor the single-reference impl is named by any `use` import
— both are reached by a fully qualified path or by method resolution,
never imported by name — or by any intra-doc link (a `[`name`]`-bracketed
reference) anywhere in the workspace; only the plain-text, backtick-quoted
mentions inside the frozen "Amendment 2026-09-27 (the outcome value)"
prose, above, name them outside `lib.rs` itself, and that prose is left as
written. The nested `use ::lid_rs::__private::OutcomeDescribe as _;` in
both recorded arms is not an only-reader of the deleted impl: it brings the
trait into scope for method resolution generally, and stays, now resolving
to one of the two surviving impls.

### The premise

The amendment rests on one premise: no compiling `#[implements]` citation
can reach the deleted tier. Verified from the emission, not asserted:

- Both recorded-arm emission fns in `lid-rs-macros/src/expand.rs` —
  `span_around_recorded` (sync) and `async_span_around_recorded` (async) —
  emit the error-bound check, `error_bound_check_tokens`'s call,
  immediately after `__lid_value` is bound (after the `.await` in the async
  arm) and before the `OutcomeDescribe` `describe()` call, in the same
  block and the same generic scope. `expand.rs` calls `OutcomeProbe` at
  exactly these two sites, and only these two;
  `span_around_unrecorded` and `async_span_around_unrecorded` never call it
  at all — an unrecordable return type is routed there by
  `unrecorded_return`, a wholly separate, syntactic exclusion, before any
  probe is built.
- The check's own dispatch (`ErrorBoundResultKind`/`ErrorBoundOtherKind`,
  `lid-rs/src/lib.rs`) selects `IsResultError<E>` under the identical
  structural condition the deleted tier answered to: the probed value
  structurally unifies with `Result<T, E>`, matched irrespective of whether
  `E: Outcome` — the same condition `OutcomeDescribe`'s own
  single-reference impl matched before it was deleted.
  `IsResultError::require`'s own `where E: crate::outcome::Outcome` then
  imposes that bound on that same `E`, in that same generic scope, as a
  hard compile-time obligation (`lid-rs-macros/src/lld.md`, "Amendment
  2026-09-28 (the error bound)"), unconditional since "Amendment 2026-09-29
  (marks deleted)" deleted `error_bound_check_tokens`'s early return.
- So any citation whose `Result`-shaped return would have selected the
  deleted tier — `E` not provably `Outcome` in the citing fn's own generic
  scope — fails to compile at the error-bound check, textually before the
  probe's `describe()` call, in the same fn body. Pinned directly:
  `lid-rs/tests/ui/error_bound/fail/unbounded_generic.rs`'s `fn traced<E>()
  -> Result<u8, E>` — structurally the exact shape the deleted tier
  answered to — fails to compile today, `E0277` naming `Outcome`,
  `unbounded_generic.stderr`'s own pin.

No emission site calls `OutcomeProbe` without the check beside it; the
premise holds.

### The spike

A crate that copies `OutcomeProbe`, `OutcomeDescribe` and its two surviving
impls verbatim from `lid-rs/src/lib.rs`, alongside a minimal `Outcome`
trait (`const NAME`, `fn variant`) and one implementing enum, `Typed`, and
calls `(&&&OutcomeProbe(&value)).describe()` — the same call, at the same
autoref depth, `lid-rs-macros/src/expand.rs` writes — records:

| Value | Recorded |
|---|---|
| `Ok::<u8, Typed>(1)` | `Ok(u8)` |
| `Err::<u8, Typed>(Typed::Refused)` | `Err(Refused)` |
| `5u8` | `()` |
| `()` | `()` |

matching the double-reference and bare impls exactly as "Amendment
2026-09-27 (the outcome value)" describes them, with no impl at all
standing where the deleted tier stood. A fifth call, a generic `fn
g<E>(r: Result<u8, E>) -> String` calling the probe alone with an unbounded
`E` (`g(Ok::<u8, String>(9))`), records `()` — the bare impl, autoderef
reaching past the missing middle tier rather than any `Err(?)` —
confirming "no impl at the depth between." The real macro emission never
reaches this state: the same `g`, written as an `#[implements]`-cited fn,
is exactly `unbounded_generic.rs`'s own shape, refused at compile time by
the unconditional error bound before the probe is ever built (The premise,
above).

### Claims

One claim in `lid-rs/src/validate/spec.rs` names the sentinel, deleted
whole:

> When [`implements`](macro@crate::implements) is written on a fn whose
> written return type names neither `impl` nor `!`, whose return type is
> `Result<T, E>`, and whose body returns `Err` of a value whose type is
> not known at the fn to implement `Outcome`, the `tracing::Span` it
> opens shall carry `lid.outcome` naming the sentinel `?`.

(`AnUnprovenErrCarriesTheSentinel`)

No claim is reworded by this change. Exactly two `spec.rs` occurrences of
"sentinel" exist in the workspace at `HEAD`: this one, and
`cargo-lid-rs/src/runtime/spec.rs`'s
`TheCanarySentinelIsNeverCountedMissing`, an unrelated claim about the
registry canary's own sentinel edge, naming neither this tier nor either
mark. No other `spec.rs` in the workspace names `Err(?)`, "three tiers," or
"unproven."

`lid-rs/src/validate/spec.rs` carries 81 claims before this change, 80
after.

### Validators and fixtures

- `an_ok_return_carries_the_returned_types_last_segment_end_to_end`
  (`lid-rs/src/validate/mod.rs`) drops
  `spec::AnUnprovenErrCarriesTheSentinel,` from its `#[validates(...)]`
  list. Its own doc comment's opening sentence, "The tiered probe's four
  recordable forms and the one form the capture excludes, driven end to
  end through `#[implements]`'s real emission: ...", changes one word:
  "four" becomes "three." The rest of the comment, naming the fixture and
  what its `main` does, is unchanged.
- `lid-rs/tests/ui/async/pass/outcome_value.rs` carries no fn, assertion,
  or comment naming `Err(?)` or the sentinel: "Amendment 2026-09-29 (marks
  deleted)" already deleted its only two such fns, `untyped_err` and
  `generic_unbounded`, since neither could compile once the exemption they
  needed was gone (`lid-rs-macros/src/lld.md`, Decisions,
  "`AnUnprovenErrCarriesTheSentinel`, left cited but unexercised"). Nothing
  in this fixture needs further edit.
- `lid-rs/tests/ui/async/pass/question_mark.rs` carries no such mention
  either, for the same reason: `coerces_via_question_mark` was already
  rewritten there to a hand `Outcome` impl on `MyError`, in the same
  change.
- No other test anywhere in the workspace asserts `Err(?)`: the literal
  string appears in no other `.rs` file at `HEAD`, outside the two
  fixtures above, both already clean.

### Doc comments outside `validate`

`lid-rs/src/lib.rs`'s own doc comments on `OutcomeProbe` and
`OutcomeDescribe` — the two items whose own reference-depth count
changes. Neither surviving impl carries a doc comment of its own; the
trait-level doc below is the whole of it.

Before:

```rust,ignore
/// Wraps a reference to a returned value so [`OutcomeDescribe`] can be
/// implemented for it at three reference depths — the mechanism the
/// three tiers are selected through.
pub struct OutcomeProbe<'a, R>(pub &'a R);

/// What a returned value's span field, `lid.outcome`, is described as.
/// Three impls, at three reference depths, are the whole of the tiers:
/// the compiler tries the fewest-deref candidate first, so a
/// `Result<T, E>` whose `E` implements `Outcome` selects the
/// double-reference impl over the single-reference one, and a
/// non-`Result` value falls through to the value-typed blanket impl.
/// The macro's emission writes the call
/// `(&&&OutcomeProbe(&value)).describe()` directly at the citation
/// site, never from inside a further shared, already-generic function:
/// a probe from inside a generic body sees only the unconstrained type
/// parameter, never the concrete type a real call substitutes
/// (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
/// value)").
pub trait OutcomeDescribe {
    fn describe(&self) -> String;
}
```

After:

```rust,ignore
/// Wraps a reference to a returned value so [`OutcomeDescribe`] can be
/// implemented for it at two reference depths — the mechanism the two
/// tiers are selected through.
pub struct OutcomeProbe<'a, R>(pub &'a R);

/// What a returned value's span field, `lid.outcome`, is described as.
/// Two impls, at two reference depths, are the whole of the tiers: the
/// compiler tries the fewest-deref candidate first, so a `Result<T, E>`
/// whose `E` implements `Outcome` selects the double-reference impl, and
/// every other value falls through to the value-typed blanket impl — a
/// `Result` whose `E` does not implement `Outcome` cannot reach this
/// probe at all, refused to compile first by the unconditional error
/// bound (`lid_rs::__private::IsResultError::require`'s own `E: Outcome`
/// where-clause). The macro's emission writes the call
/// `(&&&OutcomeProbe(&value)).describe()` directly at the citation
/// site, never from inside a further shared, already-generic function:
/// a probe from inside a generic body sees only the unconstrained type
/// parameter, never the concrete type a real call substitutes
/// (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
/// value)", "Amendment 2026-09-29 (sentinel retired)").
pub trait OutcomeDescribe {
    fn describe(&self) -> String;
}
```

The comment above the five `macro_edge!` lines this claim's hand edge sits
among (`lid-rs/src/lib.rs`) is otherwise unchanged, with two edits: "four
recordable forms" becomes "three recordable forms," and its own closing
citation, "(`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the
outcome value)")," gains a second name, "Amendment 2026-09-29 (sentinel
retired)."

`lid-rs-macros/src/expand.rs`'s doc comment on `span_around_recorded` — the
one place in that file naming "the three-tier probe" — is otherwise
unchanged, with one edit: "The three-tier probe reads" becomes "The probe
reads."

These are doc-only edits, carried by this change's cascade (Landing,
below).

### Landing

One hand `cascade:` commit follows this amendment, gated by `phase-check
7`'s floor, citing `cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-29
(mark counts retired)", Deferred item 1 — Phase 2 has no forced edit that
deletes a cited claim together with its citations, and no later phase may
edit the claims file, so a claim retired by deletion lands as a hand
cascade until a forced edit for deletion exists, the same standing the
three earlier 2026-09-29 amendments already establish. It carries:

- `lid-rs/src/validate/spec.rs`: the one claim deleted (Claims, above).
- `lid-rs/src/lib.rs`: the single-reference impl and `err_sentinel`
  deleted; the doc-attribute list's one line and the one `macro_edge!`
  line deleted; the `OutcomeProbe`/`OutcomeDescribe` doc comments and the
  comment above the `macro_edge!` block reworded (Doc comments, above).
- `lid-rs/src/validate/mod.rs`: the one citation dropped and the one doc
  comment reworded (Validators and fixtures, above).
- `lid-rs-macros/src/expand.rs`: the one doc-comment wording edit (Doc
  comments, above) — no signature, body, or emission change anywhere in
  this file.
- `docs/intent/shape.md`, `conformance.md` and `runtime.md`, `lid-rs`'s own
  copies: gate-written, not hand-edited (Shape and conformance, below).

No red run: this change deletes a claim and its own citation together,
carrying no validator forward to redden — unlike a reworded claim with an
observable delta, nothing here needs a red state established by hand.

No Shape row in this LLD writes an argument list for any item this change
touches: `lld-check`'s `ShapeAgrees` compares only those, and both this
document's master "## Shape" catalog and "Amendment 2026-09-27 (the
outcome value)"'s own "### Shape" table name the touched items, where they
name them at all, by role alone (Shape and conformance, below).

### Documents revised in place

These five edits land in this same Phase 1 commit, alongside this
amendment.

- **README §6.4.** Before, in the sentence beginning "and `lid.outcome` on
  exit": "...and `Err` names the variant the value is once its type is
  known at the fn to implement `Outcome`; `Err(?)` for an error type not
  known at the fn to implement `Outcome` — reachable only through a fn
  marked `#[lid(untyped_error)]`, since every other error type is bound on
  `Outcome` at compile time (`lid-rs-macros/src/lld.md`, "Amendment
  2026-09-28 (the error bound)"); `()` for every other return type, and
  for one whose written return type names `impl` or `!`." After: "...and
  `Err` names the variant the value is — every `#[implements]`-cited fn's
  resolved `Result` error type is bound on `Outcome` unconditionally
  (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-29 (marks deleted)");
  `()` for every other return type, and for one whose written return type
  names `impl` or `!`." The rest of the paragraph is unaffected.
- **README §12, "What is built."** Before (in part): "`lid.outcome`
  recording a real `Ok`/`Err` value through a three-tier autoref probe —
  `Ok`'s type name, reduced to its last segment when it is a path, its
  whole qualified text otherwise; `Err`'s variant once its type is known
  at the fn to implement `Outcome`, the sentinel `?` otherwise; `()`
  unchanged for every other return type (`lid-rs/src/validate/lld.md`,
  "Amendment 2026-09-27 (the outcome value)")." After: "`lid.outcome`
  recording a real `Ok`/`Err` value through an autoref probe — `Ok`'s type
  name, reduced to its last segment when it is a path, its whole qualified
  text otherwise; `Err`'s variant, its error type bound on `Outcome`
  unconditionally; `()` unchanged for every other return type
  (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
  value)", "Amendment 2026-09-29 (sentinel retired)")."
- **HLD row 20.** Before (in part): "...the three-tier autoref probe
  recording a real `Ok`/`Err` value as `lid.outcome` — `Ok`'s type name,
  reduced when it is a path, whole otherwise — the sentinel `?` for an
  error type not known at the fn to implement `Outcome`, reachable only
  through a fn marked `#[lid(untyped_error)]` since every other error type
  is bound on `Outcome` at compile time (`lid-rs-macros/src/lld.md`,
  "Amendment 2026-09-28 (the error bound)"), `()` unchanged for every
  other return type (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27
  (the outcome value)"); ..." After, over the same clause, from "the
  three-tier" through the first citation: "the autoref probe recording a
  real `Ok`/`Err` value as `lid.outcome` — `Ok`'s type name, reduced when
  it is a path, whole otherwise — `Err`'s variant, its error type bound on
  `Outcome` unconditionally at compile time (`lid-rs-macros/src/lld.md`,
  "Amendment 2026-09-29 (marks deleted)"), `()` unchanged for every other
  return type (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the
  outcome value)", "Amendment 2026-09-29 (sentinel retired)"); ..." The
  rest of the row is unaffected.
- **`validate/lld.md`'s Behaviour table**, `lid.param.<name>` row, above
  the first dated amendment. Before (in part): "For each parameter that is
  not a receiver, not marked `#[lid(untraced)]`, and whose type's
  `Traceable::RECORDED` is `true` — `<name>` is the parameter's own
  identifier and the value is what `Traceable::record` wrote for it.
  Absent for a receiver, a marked parameter, or one whose type's
  `RECORDED` is `false`." After: "For each parameter that is not a
  receiver and whose type's `Traceable::RECORDED` is `true` — `<name>` is
  the parameter's own identifier and the value is what `Traceable::record`
  wrote for it. Absent for a receiver, or one whose type's `RECORDED` is
  `false`." The rest of the row, naming the capture layer's field order,
  is unaffected.
- **This document's own Behaviour table**, `lid.outcome` row, above the
  first dated amendment. Before: "reserved with `field::Empty` at creation
  and recorded as `()` when the body returns, by a `Returned` guard whose
  `Drop` checks `std::thread::panicking()`. **Present means returned,
  absent means unwound**, and today that is all it means: the
  `Outcome`-derived rendering README §6.4 asks for needs a bound on every
  cited fn's return type, which the workspace's 549 citation sites do not
  carry. Deferred 11" in its Grammar cell, and "`no_panics` today;
  `any_returned`, for presence alone, since the 2026-09-25 no-object
  amendment below; `closed_ok`/`closed_err`, comparing its value against
  the claim's object — the typed rendering still waits on the bound" in
  its Read-by cell. After: "reserved with `field::Empty` at creation. For
  a fn whose written return type names neither `impl` nor `!`: a
  `Result<T, E>` return records `Ok` naming `T`'s last segment when `T`'s
  type name is a path, or `T`'s whole, qualified type name otherwise, or
  `Err` naming the variant the value is — `E` bound on `Outcome`
  unconditionally (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the
  error bound)", "Amendment 2026-09-29 (marks deleted)") — and every other
  return type records `()`; all written by `record_outcome` once the
  body's closure or `async move` block completes (`lid-rs/src/validate/
  lld.md`, "Amendment 2026-09-27 (the outcome value)", "Amendment
  2026-09-29 (sentinel retired)"). For a fn whose written return type
  names `impl` or `!`: `()` unconditionally, written by a `Returned` guard
  whose `Drop` checks `std::thread::panicking()` — unchanged from before
  either amendment. **Present means returned, absent means unwound** under
  both mechanisms: the recorded mechanism's own write never runs if the
  body's closure or block panics, and the `Returned` guard's `Drop` skips
  recording while the thread is unwinding" in its Grammar cell, and
  "`no_panics` today; `any_returned`, for presence alone, since the
  2026-09-25 no-object amendment below; `closed_ok`/`closed_err`,
  comparing its value against the claim's object" in its Read-by cell —
  the trailing clause dropped, since the rendering it named as waiting on
  a bound is delivered (Decisions, "The stale `lid.outcome` Behaviour
  row," below).

  **The row's own "Deferred 11" pointer.** The base Deferred list's item
  11 is "The README and HLD reconciliation" — a general documentation-sync
  item naming no bound and no citation count. Item 10, "The typed outcome
  and the recorded parameters (README §6.4)," is the item whose own cause
  ("both need bounds on cited items... which the workspace's 549 citation
  sites do not carry") the row's dropped clause paraphrased; it is not
  numbered 11 either. Since the row's own fact is now true rather than
  deferred, its pointer is dropped rather than corrected to point at item
  10 instead; the base Deferred list itself is left as written (that list
  belongs to the base document, not this amendment, and remains a record
  of what is left open elsewhere in the slice).
- **Left to change 5** (`lid-rs/src/registry/lld.md`): README §5.1's
  `MARKS` declaration and its preceding comment, §12's "`MARKS` holds the
  canary mark and every mark the workspace writes" clause, and HLD row 1's
  `MARKS`/canary-mark clause — none names the sentinel, and each is a mark
  vocabulary sentence, not an outcome-recording one.
- **No other passage outside a dated amendment**, in `validate/lld.md` or
  the README, describes three tiers, the sentinel, or either mark: outside
  the locations above, "sentinel," "three-tier," "three tier,"
  `#[lid(untraced)]` and `#[lid(untyped_error)]` each occur only in the
  unrelated registry-canary sense of "sentinel," and the unrelated
  traced/untraced-code sense of "untraced" (README §6).

### Shape and conformance

No row in this document's master "## Shape" catalog, above, names
`err_sentinel`, the single-reference impl, or `OutcomeDescribe::describe`:
all three were only ever entered in "Amendment 2026-09-27 (the outcome
value)"'s own "### Shape" table, itself a dated amendment left as written.
No row in `lid-rs/docs/intent/shape.md` names any of them either — the
generated document carries none by name, since neither the deleted impl
nor `err_sentinel` was ever flagged under any rule there. `lid-rs/docs/
intent/conformance.md` carries exactly one row naming the claim, the same
S2-op note every other macro-actor claim in this document carries ("the
actor `crate::implements` cannot be joined against any in-crate
implementer"); it disappears once the claim and its hand edge are gone.
`lid-rs/docs/intent/runtime.md`'s own five unreached-flow-node lines for
`validate` — `cited_claims`, `event_driven`, `min_inputs_from`,
`unreached`, `unwanted` — name none of the deleted items either; check 25
finds nothing here to lose. All three documents are gate-written, not
hand-edited (each says so at its own head); the cascade's own gate
regenerates them narrower, with no hand edit to any of the three.

### Decisions

| Decision | Chosen | Rejected alternative | Rationale |
|---|---|---|---|
| Delete the middle tier; keep the other two impls and the call site exactly as they are | Only `OutcomeDescribe`'s single-reference impl and `err_sentinel` go. The double-reference impl, the bare impl, and the emitted call `(&&&OutcomeProbe(..)).describe()` in `lid-rs-macros/src/expand.rs` are untouched: autoderef from the call site reaches the bare impl with no impl at the depth between (The spike, above) | Renumbering the depths to one and zero | Renumbering edits another slice's emission (`expand.rs`'s two call sites) for no observable change: the compiler's own candidate search reaches the same two impls at the same two depths whether or not this document renames them. |
| No new claim for the refusal that makes the tier unreachable | The refusal is already a claim: `lid-rs/src/lid_rs_macros/spec.rs`'s `AnErrorTypeThatIsNotOutcomeFailsToCompile`, pinned by `lid-rs/tests/ui/error_bound/fail/unbounded_generic.rs` | A `validate` claim restating the refusal | It would duplicate a claim another slice owns: the refusal is the error bound's own behaviour, stated and pinned there, not a second fact about `validate`'s own probe. |
| The stale `lid.outcome` Behaviour row | Rewritten now, in this Phase 1, to describe today's behaviour (Documents revised in place, above) | Deferring it | A known-false sentence in the document being amended, on this amendment's own subject: the row's own claim that the typed rendering "needs a bound... which the workspace's 549 citation sites do not carry" is false, and has been since "Amendment 2026-09-27 (the outcome value)" landed a bound-carrying rendering; deferring a stale sentence about the very mechanism this amendment revises would leave the document contradicting itself for no reason connected to any other open item. |

### Deferred

1. **Change 5** (`lid-rs/src/registry/lld.md`): `MARKS`, `Mark`,
   `MarkKind`, and the hand-registered canary mark are retired.

### References

- `lid-rs-macros/src/lld.md`, "Amendment 2026-09-29 (marks deleted)" — the
  forcing change: the error bound's exemption goes, making this tier
  unreachable.
- `lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error bound)" —
  where the bound itself, and its own probe pair
  (`ErrorBoundProbe`/`IsResultError`/`NotResultError`), were designed.
- `lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
  value)", immediately above — the tiered probe's own design, left as
  written.
- `cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-29 (mark counts
  retired)" — Deferred item 1, the standing reason a claim retired by
  deletion lands as a hand cascade.

## Amendment 2026-09-29 (cancellation)

"Amendment 2026-09-27 (the outcome value)"'s Deferred item 4, "Cancellation,
claimed," left two things open: no claim states what a cited `async fn`'s
future does to `lid.outcome` when it is polled at least once, left `Pending`,
and dropped before it resumes; and the unrecorded mechanism (a written return
type naming `impl` or `!`) records `()` on that drop, the same value it
records for a fn that actually returned. This change states the claim and
brings the unrecorded mechanism in line.

### Facts

A fixture polls each candidate fn once over an inner future that returns
`Pending` on its first poll and drops it there without resuming it, then runs
a fresh instance of the same fn to completion — a hand-written,
dependency-free, single-threaded poll driven with `std::task::Waker::noop()`,
the same shape the existing `tests/ui/async/pass/*.rs` fixtures' `block_on`
already drives to completion — captured with `lid_rs::validate::captured`.

Before this change:

| Fn | Cancelled | Completed |
|---|---|---|
| `-> Result<u32, Typed>` (recorded) | absent | `Ok(u32)` |
| `-> u8` (recorded) | absent | `()` |
| `-> impl core::fmt::Display` (unrecorded) | `()` | `()` |
| `-> impl core::fmt::Display`, an early `return` in the body (unrecorded) | `()` | `()` |
| `async fn () -> !` (unrecorded; compiles under `#[implements]`) | absent | absent (reachable only by panicking) |

Both recorded rows and the diverging row already answer absent when
cancelled. The two `impl Trait` rows answer `()` when cancelled —
indistinguishable from completion, the violation this change corrects.

With the design's change applied (below), same fixture, same fn bodies: both
`impl Trait` rows answer absent when cancelled and `()` when completed; every
other row is unchanged.

A body that panics — driven past its one `Pending` poll to the panic, under
either mechanism, before and after this change — carries no `lid.outcome`.

`cargo test --workspace --lib --no-fail-fast`, with the design's change
applied: every crate's `test result` line reads `ok`, with the one standing
exception `app::intent_graph::trace_document_is_fresh`, printed inside
`cargo-lid-rs`'s own run ahead of its own `ok.` line — the nested `app`
fixture `cargo-lid-rs`'s test harness builds and runs a copy of this checkout
as, not a failure of `cargo-lid-rs`'s own suite. No `.stderr` pin changed with
the design's change applied. Adding the claim's own struct changes one:
`lid-rs/tests/ui/fail/not_a_spec.stderr` pins rustc's capped, alphabetical
list of `Spec` implementers, and `ACancelledFutureCarriesNoOutcome` sorts
into it, displacing the list's last entry.

`cargo clippy --all-targets -- -D warnings`, with the design's change applied:
clean, workspace-wide, with the changed emission built into every existing
async citation site.

### Design

One statement moves: `async_span_around_unrecorded`
(`lid-rs-macros/src/expand.rs`) drops the `Returned` guard it built inside its
inner `async move` block, and instead records `lid.outcome` in the outer
block, after that block's `.await` completes — the position
`async_span_around_recorded` already writes `record_outcome`'s call from.
`span_around_unrecorded`, the synchronous arm, is unchanged: a synchronous
call has no notion of being polled and dropped mid-suspension, so it has no
cancellation case to bring in line.

Before:

```rust,ignore
fn async_span_around_unrecorded(sig: &syn::Signature, paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let fake_return_edge = fake_return_edge(&sig.output);
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    Ok(parse_quote! {{
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_inner = __lid_span.clone();
        ::lid_rs::__private::tracing::Instrument::instrument(
            async move {
                #fake_return_edge
                let __lid_returned = ::lid_rs::validate::Returned::of(&__lid_inner);
                #body
            },
            __lid_span,
        )
        .await
    }})
}
```

After:

```rust,ignore
fn async_span_around_unrecorded(sig: &syn::Signature, paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let fake_return_edge = fake_return_edge(&sig.output);
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    Ok(parse_quote! {{
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_inner = __lid_span.clone();
        let __lid_value = ::lid_rs::__private::tracing::Instrument::instrument(
            async move {
                #fake_return_edge
                #body
            },
            __lid_inner,
        )
        .await;
        __lid_span.record("lid.outcome", "()");
        __lid_value
    }})
}
```

`async_span_around_unrecorded`'s own doc comment changes beside its body, two
sentences of it being false once the swap lands. Before:

```rust,ignore
/// `#[implements]`'s span for an `async fn` whose return type
/// [`unrecorded_return`] excludes: the span [`span_around_unrecorded`] opens
/// for a synchronous one — the same target, level, name, `lid.claims` and
/// `lid.outcome` — entered only while the fn's future is polled or dropped.
/// Today's mechanism, unchanged.
///
/// The body is wrapped in `async move { .. }` and instrumented through
/// `tracing::Instrument`, never by an entered guard held across its `.await`s,
/// which would attribute every future polled in the interval to the cited
/// claim; the `Returned` guard sits inside that inner future, so it drops with
/// it. It takes the whole signature rather than the name alone because the
/// wrapped block needs the declared return type back as well
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").
///
/// Reads the parameter bound's covered-parameter set itself, with
/// [`recordable_params`], the same way [`span_around_unrecorded`] does — from
/// the whole signature, as this fn's first, only-fallible statement, which is
/// why it answers a `syn::Result<Block>` rather than a bare `Block`
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
/// bound)"). Its `lid.param.<name>` fields are spliced into `span!`'s
/// argument list, and its recording calls run once, right after the span
/// opens and one line before the `async move` block that would otherwise move
/// a covered parameter's value away from them. Nothing in an `async fn`'s
/// body runs before its returned future is first polled, so those calls run
/// once, during that first poll, never once per poll.
```

After, the first two paragraphs (the third, about the parameter bound, is
unaffected and stays exactly as written):

```rust,ignore
/// `#[implements]`'s span for an `async fn` whose return type
/// [`unrecorded_return`] excludes: the span [`span_around_unrecorded`] opens
/// for a synchronous one — the same target, level, name, `lid.claims` and
/// `lid.outcome` — entered only while the fn's future is polled or dropped.
/// Records `lid.outcome` from a statement placed after the instrumented
/// `.await` completes, the same position [`async_span_around_recorded`]
/// writes from, so neither an unwind nor a drop while suspended ever reaches
/// it (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-29 (cancellation)").
///
/// The body is wrapped in `async move { .. }` and instrumented through
/// `tracing::Instrument`, never by an entered guard held across its `.await`s,
/// which would attribute every future polled in the interval to the cited
/// claim. It takes the whole signature rather than the name alone because the
/// wrapped block needs the declared return type back as well
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").
```

"Today's mechanism, unchanged" is gone: the mechanism is exactly what this
amendment changes. "The `Returned` guard sits inside that inner future, so it
drops with it" is gone: no `Returned` guard exists inside that future
anymore (Design, above). Every other sentence — the span's identity, the
`async move`/`Instrument` wrapping, the whole-signature reasoning, the
parameter-bound paragraph — stays true and stays written.

Three changes to the body, in order: the span passed to `Instrument::instrument`
is the clone, `__lid_inner`, not the original — the original, `__lid_span`, is
kept so the statement after `.await` still has a handle to record on, the same
reason the recorded arm keeps it. The `Returned::of` construction is gone
from inside the inner `async move` block. The `.await`'s value is bound,
unascribed, to `__lid_value`, which stands in the block's tail position after
the record call — the value the fn returns is unchanged, only reordered
around the new statement.

No type ascription is needed on `__lid_value`, unlike the recorded arm's
`let __lid_value: #ty = ...`: the unrecorded arm records a literal `()`
regardless of what the value is, so nothing needs to name the fn's own
`impl Trait`/`!` return type at this position, and the ascription the
recorded arm needs to coerce a diverging body or preserve a borrow does not
apply here.

An early `return` (or `?`) inside `#body` returns from the inner
`async move` block alone — the same reasoning `async_span_around_recorded`'s
own design already relies on — so every normal exit, early or not, still
reaches the `.await` and then the record statement. A future dropped while
the `.await` is suspended, or one that unwinds through it, never reaches the
record statement, the same way neither ever reaches `record_outcome`'s call in
the recorded arm.

`Returned` itself, and `span_around_unrecorded`'s use of it, are unchanged: a
synchronous unrecorded citation still opens its guard inline and lets `Drop`
record on any non-panicking exit, since a synchronous call is never polled
and dropped mid-suspension.

No Shape update: `async_span_around_unrecorded`'s role is unchanged — a leaf
building a span and awaiting a future, no new decision. Moving one statement
inside an unchanged leaf adds no branch this document's Shape table needs a
new row for. "Amendment 2026-09-27 (the outcome value)"'s Shape row for
`span_around_unrecorded`, `async_span_around_unrecorded` together — "Today's
mechanism, renamed, byte for byte — unchanged shape" — now holds for
`span_around_unrecorded` alone: `async_span_around_unrecorded`'s signature is
unchanged, but its body is no longer byte for byte (Design, above). That row
is left as written; it is not this amendment's to edit.

### Claims

One claim, appended to `lid-rs/src/validate/spec.rs`:

```rust,ignore
/// When [`implements`](macro@crate::implements) is written on an `async fn`,
/// and its future is polled at least once, left `Pending`, and dropped
/// before it resumes, the `tracing::Span` it opened shall carry no
/// `lid.outcome`, whatever its written return type.
#[derive(Spec)]
pub struct ACancelledFutureCarriesNoOutcome;
```

One claim, not two, covering both mechanisms: the recorded mechanism's half
is already true at main (Facts, above), so a claim scoped to it alone could
turn red at Phase 5 only through a neighbour's assertion, proving nothing
about its own behaviour. This claim is false at main as a whole — the
`impl Trait` rows above (Facts) show `()` recorded on cancellation, the same
value a completed call records — and its own validator is red for its own
reason: the cancelled-unrecorded row reads `()` (Validators and fixtures,
below).

Actor: `` [`implements`](macro@crate::implements) `` — the same actor every
claim in "Amendment 2026-09-27 (the outcome value)" uses, for the same
reason: the behaviour is the macro's own dispatch over a return-type
category, not one delegate fn's isolated correctness, and only a link an
operation mark marks may stand as a claim's actor or subject. Subject: none —
the clause holds no other link. Cited by a hand edge naming
`lid_rs_macros::expand`, the same module-level granularity every macro-actor
claim in this document already uses; its S2-op is the uncounted "cannot be
joined" note the same claims already carry.

### Validators and fixtures

One `#[validates]` test, in `validate/mod.rs`'s test module, citing the claim
and running one pinned trybuild fixture,
`tests/ui/async/pass/cancellation.rs` — the same shape "Amendment 2026-09-27
(the outcome value)" chose for the same reason: a fixture fn cited from
inside the lib test module adds an implementer row to a real claim in this
crate's own registry, and a separate binary (README §5.2) adds neither.

The fixture, built by struct update from the outcome-value fixture's own
conventions (a local `mod spec` of `#[lid(free)]` claims, `Typed` reused as
the recorded rows' error type, the same hand-written `block_on`):

- Two rows to completion — the fixture's positive control, so an absent
  outcome cannot pass vacuously: a recorded `async fn` (`-> Result<u32,
  Typed>`) and an unrecorded `async fn` (`-> impl core::fmt::Display`), each
  run once with `block_on` to a real `Ok(u32)`/`()` outcome.
- Two rows cancelled, varying exactly one thing from the two rows above —
  polled once over an inner future that answers `Pending` on its first poll,
  then dropped there, never resumed: the same recorded `async fn`, asserted
  absent, and the same unrecorded `async fn`, asserted absent.
- A third row to completion, varying exactly one thing from the completed
  unrecorded row above — an early `return` inside the body, taken before the
  body's end — asserted `()`: an early exit reaches the record after the
  inner block's `.await` exactly as falling off the end does, so a record
  placed anywhere an early `return` skips would fail this row, while every
  cancelled row would still pass.

Every row's claim is `#[lid(free)]`; no citation of the new claim appears
anywhere inside `lid-rs`'s own lib (README §5.2).

**Why the claim is red at Phase 5.** At the Phase 5 checkpoint
(`async_span_around_unrecorded` unchanged from main), the harness's assertion
on the cancelled-unrecorded row fails: that row reads `()`, not the absence
the assertion expects. The three completed rows and the cancelled-recorded
row pass at this checkpoint — they are the positive control — so the test is
red for the claim's own reason, over its own row, not through a neighbour's
assertion.

### The `no_panics` consequence

After this change, an absent `lid.outcome` no longer distinguishes an unwind
from a cancelled `async fn`'s dropped future, under either mechanism —
`no_panics`, and check 24's ubiquitous rule generally, read only that
absence, for every return-type shape. Every passage that glossed absence as
"unwound" or "panicking" alone is reconciled to "did not return," or
equivalent, rather than kept apart with a new distinguishing field (Decisions,
below) — `no_panics`'s and `any_returned`'s own doc comments, the
`Span::outcome` field's doc comment, `Returned`'s own doc comment, README
§4.8's ubiquitous, event-driven and unwanted rows, and README §12 (Documents
revised in place and What lands by hand, below).

### Decisions

| Decision | Chosen | Rejected alternative | Why |
|---|---|---|---|
| One claim, not two | `ACancelledFutureCarriesNoOutcome`, covering both mechanisms in one sentence ("whatever its written return type") | Two claims, one per mechanism | The recorded half is true at main, so as a claim of its own it could turn red at Phase 5 only through a neighbour's assertion, and that red would prove nothing about it. The single claim is false at main, and its own validator is red for its own reason: the cancelled-unrecorded row reads `()`. |
| Record after `.await`, not a completion flag on `Returned` | Drop the guard from the unrecorded arm's inner `async move` block entirely; record `lid.outcome` from a plain statement in the outer block, after the `.await` completes | A completion flag on `Returned`, set at the guarded body's own tail, read by `Drop` | The statement-after-`.await` position already exists in the recorded arm and needs no new state: an early return or `?` resolves the inner block the same way a fall-through tail does, so every normal exit reaches it, and neither an unwind nor a drop while suspended ever does. A completion flag needs `Returned` to gain a field, its `Drop` to read it, and the guarded body to set it at its own tail — the same complexity "Amendment 2026-09-25 (async)"'s Deferred item 3 already declined to build. |
| The synchronous unrecorded arm is unchanged | `span_around_unrecorded` keeps its inline `Returned::of` guard | Moving the synchronous arm to the same statement-after-body shape, for symmetry | A synchronous call is never polled and dropped mid-suspension — it either returns or unwinds, both of which the guard's `Drop` already answers correctly — so there is no cancellation case to bring in line, and no fact motivates touching a working mechanism. |
| The fixture is a new trybuild `pass/` file, not an addition to the existing one | `tests/ui/async/pass/cancellation.rs`, built by struct update from the outcome-value fixture's own conventions | Adding cancelled rows to `tests/ui/async/pass/outcome_value.rs` | That fixture's own claims are already cited by "Amendment 2026-09-27 (the outcome value)"'s hand edges; adding rows to it would mix two amendments' fixtures in one file rather than keeping one fixture per amendment. |
| Absence stays undifferentiated between an unwind and a cancelled future | Accept it, and reconcile every doc comment and README passage that glossed absence as "unwound" or "panicking" alone, within this change | A distinguishing field, written by a guard reinstated inside the unrecorded arm's `async move` block, with a completion flag set at the body's own tail | Nothing in the workspace reads "cancelled" apart from "unwound" today, and the distinguishing field re-adds the guard this change removes, for a reading no claim asks for. |

### Documents revised in place

- **This document's own `lid.outcome` Behaviour row**, above the first dated
  amendment. Rewritten in this Phase 1 commit (Design, above, folded into the
  row directly): the row's own "Present means returned, absent means
  unwound" becomes "Absent means the body did not return: it unwound, or,
  for an `async fn`, its future was dropped while suspended," and its
  account of the unrecorded mechanism now splits synchronous (guard-based)
  from `async` (statement-based).
- **This document's own "A span that unwound is a span with no
  `lid.outcome`" paragraph**, immediately below the Behaviour table, in the
  same section. It states the same fact the Behaviour row states, in prose,
  and would contradict that row if left unrewritten. Rewritten alongside the
  row (Design, above, folded into the paragraph directly): retitled "A span
  that did not return is a span with no `lid.outcome`," and its guard-only
  account of the unrecorded mechanism now names the synchronous guard and
  the `async` statement separately.
- **`lid-rs-macros/src/lld.md`'s Deferred item 3** (under "Amendment
  2026-09-25 (async)"), narrowed once already by "Amendment 2026-09-27 (the
  outcome value)." Closed by this change: appended with a dated closure, in
  place beside its own narrowing sentence, naming this amendment and stating
  that `async_span_around_unrecorded` no longer holds a guard over the body
  at all.
- **This document's own "Amendment 2026-09-27 (the outcome value)," Deferred
  item 4** ("Cancellation, claimed"). Closed by this change: appended with a
  dated closure, the same form Deferred items 1 and 2 above it already
  carry.
- **README §12, "Honest limits."** Before: "**A future dropped while
  suspended records `lid.outcome` absent, or `()` if its written return type
  names `impl` or `!`.** The recorded mechanism writes `lid.outcome` only
  after the future completes, so a cancelled one records nothing, which
  `no_panics` reads as an unwind. The unrecorded mechanism's
  `Returned::drop` reads only `std::thread::panicking()`, so there
  cancellation without a panic is indistinguishable from a normal return
  (`lid-rs-macros/src/lld.md`, 'Amendment 2026-09-25 (async)';
  `lid-rs/src/validate/lld.md`, 'Amendment 2026-09-27 (the outcome
  value)')." After: "**A future dropped while suspended and one that
  panicked are both absent under `lid.outcome`, indistinguishable from each
  other.** Both mechanisms write it only once the future has produced a
  value, at a position neither an unwind nor a drop while suspended ever
  reaches, so a cancelled call and a panicking one read the same way.
  `no_panics` and check 24's ubiquitous rule see only that absence, with no
  way to tell which happened (`lid-rs/src/validate/lld.md`, 'Amendment
  2026-09-27 (the outcome value)', 'Amendment 2026-09-29
  (cancellation)')."
- **README §4.8's check 24 table, Ubiquitous row.** Before: "at least
  `min_inputs` spans with distinct recorded inputs, none panicking." After:
  "at least `min_inputs` spans with distinct recorded inputs, none that
  failed to return."
- **README §4.8's check 24 table, Event-driven row.** Before: "at least one
  closes `Ok(<object type>)` — `Err(<object variant>)` for a failure verb;
  with no object there is nothing to compare, and one closing without a
  panic suffices." After: "at least one closes `Ok(<object type>)` —
  `Err(<object variant>)` for a failure verb; with no object there is
  nothing to compare, and one that returned suffices."
- **README §4.8's check 24 table, Unwanted row.** Before: "at least one
  closes `Err(<object variant>)`; with no object, one closing without a
  panic suffices." After: "at least one closes `Err(<object variant>)`; with
  no object, one that returned suffices."

No HLD passage names "present means returned," "absent means unwound," or
`no_panics`; none needs an edit — a line-joined search of the whole document
found only row 20, which names the autoref probe and neither phrase.

### What lands by hand

One hand edge for the new claim, naming `lid_rs_macros::expand`, lands in
`lid-rs/src/lib.rs`'s existing `const _` block beside `record_param`'s and
"Amendment 2026-09-27 (the outcome value)"'s five — the same block, the same
reason: the actor is the macro, and this block is where every such edge
already sits. No new `__private` item is needed; this change's whole
leaf-level content is the one edit inside `async_span_around_unrecorded`
(Design, above), which is not part of `validate`'s own phase-editable paths
(it lives in `lid-rs-macros`, a different crate), so it lands by hand,
following the same two-step precedent as before:

1. **The pin, before Phase 5.** `lid-rs/tests/ui/async/pass/cancellation.rs`
   — the fixture file alone, its claims `#[lid(free)]`. Its
   cancelled-unrecorded row's assertion fails at run time against today's
   `async_span_around_unrecorded`, giving the claim its genuine red without
   a `todo!()` (Claims, above).
2. **The swap, after Phase 5, before the Phase 6/7 agent is spawned.**
   `lid-rs-macros/src/expand.rs`'s `async_span_around_unrecorded`, replaced
   whole, doc comment included (Design, above) — what turns the pinned
   fixture's red green.
3. **The `not_a_spec` pin, after Phase 2.** `lid-rs/tests/ui/fail/not_a_spec.stderr`
   is regenerated with the scoped command
   `TRYBUILD=overwrite cargo test -p lid-rs --lib -- lid_rs_macros::tests::malformed_citations_fail_to_compile`,
   and its diff is exactly that file: the new claim enters rustc's
   implementer list, and the last listed name leaves it.

One hand `cascade:` commit, doc-only, no claim or code change, the same
standing a wording-only cascade already has in this workspace's history for
a correction that follows from a change but carries no claim of its own. Its
set: every doc comment in `lid-rs/src/validate/mod.rs`, `lid-rs/src/lib.rs`
and `lid-rs-macros/src/expand.rs` that reads an absent `lid.outcome` as an
unwind alone (the `no_panics` consequence, above) — `async_span_around_unrecorded`'s
own doc comment is not a member: it is part of the swap, above, not this
cascade. Its members, all in `lid-rs/src/validate/mod.rs`:

- **`no_panics`**. Before: "Whether no span citing the claim unwound — which
  is to say, whether every one of them recorded a [`Span::outcome`]." After:
  "Whether every span citing the claim returned — which is to say, whether
  every one of them recorded a [`Span::outcome`]; an unwind and a cancelled
  `async fn`'s dropped future both leave it absent."
- **`any_returned`**. Before: "Whether a span citing the claim recorded an
  outcome — closed without a panic, whatever it closed as." and, in the
  paragraph beneath it, "The arm of both [`event_driven`] and [`unwanted`]
  for a claim with no object, where there is nothing to compare and one
  closing without a panic suffices. One rule for both patterns, because
  README states the same requirement for both. Where [`no_panics`] asks
  that every citing span recorded an outcome, this asks that one did."
  After, the first sentence: "Whether a span citing the claim recorded an
  outcome — returned, whatever it closed as." After, the second paragraph's
  opening clause: "The arm of both [`event_driven`] and [`unwanted`] for a
  claim with no object, where there is nothing to compare and one that
  returned suffices." — the rest of that paragraph unaffected.
- **`Span::outcome`'s field doc comment**, its second paragraph — "What the
  `lid.outcome` field recorded once the body finished," the first
  paragraph, is unaffected. Before: "`None` means the body never finished:
  it unwound, since a panic skips the record while the span still closes,
  or, for an `async fn` whose value is recorded, its future was dropped
  while suspended. A unit return records `()`, never nothing: the one
  inference [`no_panics`] reads." After: "`None` means the body never
  finished: it unwound, since a panic skips the record while the span
  still closes, or its future was dropped while suspended, under either
  mechanism. A unit return records `()`, never nothing: the one inference
  [`no_panics`] reads."
- **`Returned`**, its opening paragraph alone. Before: "The guard that
  records a span's outcome when its body returns, and does not when the
  body unwinds." After: "The guard a synchronous unrecorded citation opens
  over its body, recording `()` when the body returns and nothing when it
  unwinds — an `async fn`'s unrecorded citation records the same way, from
  a statement placed after its inner `async move` block's `.await`, needing
  no guard at all." The two paragraphs beneath it are unaffected.
- **`line`**, its closing paragraph alone. Before: "A span that recorded no
  outcome — one whose body unwound — carries no outcome rather than an
  empty one, which is the same absence [`no_panics`] reads." After: "A span
  that recorded no outcome — one whose body unwound, or whose `async fn`'s
  future was dropped while suspended — carries no outcome rather than an
  empty one, which is the same absence [`no_panics`] reads." The paragraphs
  above it are unaffected.
- **`trace_span_json`**. Before: "One span's own JSON object: its index,
  its parent's (`null` for a root span), its name, file and line, the
  claims it cites, its outcome (`null` for a span that unwound) and its
  recorded fields joined at `SEPARATOR`, every text value escaped." After:
  "One span's own JSON object: its index, its parent's (`null` for a root
  span), its name, file and line, the claims it cites, its outcome (`null`
  for a span that did not return: it unwound, or, for an `async fn`, its
  future was dropped while suspended) and its recorded fields joined at
  `SEPARATOR`, every text value escaped."

`span_around_unrecorded`'s doc comment reads an absent `lid.outcome` as an
unwind the same way, and is not a member: it documents the synchronous arm,
where absence still does mean an unwind (Design, above; Decisions, above) —
nothing there is stale. Every test doc comment and assertion that builds an
unwound span (`lid-rs/src/validate/mod.rs`'s test module) is not a member
either: each describes a fixture that really is unwound, not cancelled, and
stays true exactly as written.

**`distinct_inputs`** is a separate one-line item in the same commit, outside
the set above (its doc comment glosses `lid.param.*`, not `lid.outcome`):
its claim that nothing in the workspace emits `lid.param.*` has been false
since `lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
bound)"; corrected here.

No Phase 8: nothing is renamed, deprecated, or aliased.

### Per-phase sequence

1. Phase 1 — this amendment.
2. Phase 2 — the claim above, appended to `lid-rs/src/validate/spec.rs`.

   **Hand pin** (after Phase 2, "What lands by hand," above):
   `lid-rs/tests/ui/fail/not_a_spec.stderr`.
3. Phase 3/4 (companion, `lid-rs/src/lib.rs`; own slice,
   `lid-rs/src/validate/mod.rs`): `lib.rs` gains the one hand-authored edge
   above — its only change, since no new `__private` item exists for this
   claim. `validate/mod.rs` gains no new fn: `no_panics`, `any_returned`,
   `closed_ok`, `closed_err`, `Returned` and `distinct_inputs` are all
   unchanged in behaviour, only in doc comment (What lands by hand, above,
   the hand cascade, not this phase).

   **Hand pin** (before Phase 5, "What lands by hand," above):
   `tests/ui/async/pass/cancellation.rs`.
4. Phase 5 (own slice, `lid-rs/src/validate/mod.rs`): the one new validating
   test, "Validators and fixtures," above, citing the claim. The harness is
   red on the cancelled-unrecorded row's run-time assertion, not a
   `todo!()`, the same standing "Amendment 2026-09-27 (the outcome value)"
   already established for a macro-actor claim pinned by a trybuild
   fixture.

   **Hand swap** (after Phase 5, before the Phase 6/7 agent is spawned,
   "What lands by hand," above): `lid-rs-macros/src/expand.rs`'s
   `async_span_around_unrecorded`.
5. Phase 7 (own slice only): no leaf remains to implement — the hand swap
   already turned the pinned fixture green, and Phase 3/4 added only the
   one hand edge, not a `todo!()`. The seat's whole job is the gate (README
   §4.5) and the commit, the same standing a wording-only Phase 7 seat
   already has in this workspace.

No Phase 6 commit, for the reason "Amendment 2026-09-27 (the outcome value)"
already gave: the same agent that would implement a leaf also gates, and
here there is no leaf for it to implement either.

### Deferred

None.

### References

- `lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome value),"
  immediately above — Deferred item 4, closed by this change; the recorded
  mechanism's own design, left as written.
- `lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)" — Deferred item
  3, closed by this change; the guard-based mechanism this change narrows to
  the synchronous arm alone.
