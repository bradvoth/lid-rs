# Intent-graph checks — uncited and unvalidated specs fail the build

## Context and Design Philosophy

Checks 10 and 11 close the loop the registry opened: a claim nothing
implements, or a claim no test would notice breaking, becomes a named test
failure. The checks are ordinary unit tests over the registries — no source
parsing, no tooling beyond `cargo test --lib` — and every one of them asserts
the canary before asserting anything else, because a check over an enumeration
must first prove the enumeration exists.

`lid-rs` ships the checks themselves, not a recipe for writing them: pure
functions over registry slices, plus an `intent_graph!()` macro that expands
to the test fns a consuming crate needs. Consumers invoke one macro in a
`#[cfg(test)]` module; `lid-rs` invokes the same macro on itself.

## The registry is binary-global; the checks are crate-scoped

A consumer's test binary links `lid-rs`, so its registries contain `lid-rs`'s specs
alongside its own. `lid-rs`'s implementation edges ride along in the library, but
its `#[validates]` edges are `#[cfg(test)]` and exist only in `lid-rs`'s own test
binary — in a consumer's binary, upstream specs would look unvalidated, and
an unscoped check 11 would report a false failure (the mirror image of the
vacuous pass the canary guards against).

The checks therefore scope to the invoking crate: `Spec::NAME` begins with the
defining crate's name, and the macro passes `env!("CARGO_CRATE_NAME")` at
expansion. Specs defined by other crates in the same binary are ignored;
edges are not filtered, since any crate may legitimately cite any spec.

`outcome::unclaimed_variants` inherits this unchanged rather than repeating
it: it takes the same `crate_name` argument and filters `SpecMeta.name` by the
same prefix, and the macro passes it the same `env!("CARGO_CRATE_NAME")` it
already passes `graph_orphans`. Its own claim,
`UnclaimedVariantsScopeToTheInvokingCrate` (`lid-rs/src/outcome/lld.md`), is
worded as that slice's own and not as a restatement of
`GraphChecksScopeToTheCurrentCrate` — the reasoning transfers, the claim does
not, "because the mutants of this function are killed by tests written
against this function."

## E2 joins `intent_graph!()`

Burn-down item 3.4. Check 22 (E2, `lid-rs/src/outcome/lld.md`) is a registry
intersection exactly like checks 10 and 11 — no syntax, two slices
(`OUTCOMES` and `CLAIMED_OWNERS` in place of `SPECS` and the edge triple) and
a canary — so it takes the same entry point rather than a second macro.
`intent_graph!()` gains a fifth emitted test, `every_variant_has_a_claim`,
which `lid-rs/src/outcome/lld.md`'s own Shape table already names and already
assigns to this branch: "Lands on `lld/graph--outcome-checks`."

### The guard needs a home a `macro_rules!` body cannot give it

The vacuity guard is not incidental here, and it is not pure wiring: without
it, `every_variant_has_a_claim` can pass having judged nothing — pass a
stripped `&$crate::OUTCOMES` (or the wrong static entirely) for `outcomes`
and `unclaimed_variants` answers `vec![]` truthfully over an empty slice, and
the test is green. That is exactly the vacuous pass this repo has rejected
before, and it is new behaviour introduced by emitting this check at all, not
a restatement of anything `unclaimed_variants` already claims.

A `macro_rules!` body cannot carry `#[implements]`, so a guard written inline
in the emitted test's own tokens is unclaimable and — because Phase 5 reddens
a claim by calling the item that carries it — unreddenable. This repo already
has the answer for behaviour with nowhere to be cited: give it an item. The
guard is therefore extracted into one function in this slice,
`outcome_orphans`, and the emitted test becomes a call plus an assertion, the
same shape `every_spec_has_an_implementer` already has over `graph_orphans`.

```rust,ignore
pub fn outcome_orphans(
    crate_name: &str,
    specs: &[SpecMeta],
    owners: &[ClaimedOwner],
    outcomes: &[OutcomeMeta],
) -> Result<Vec<String>, OutcomeCanaryStripped> {
    if !outcome::canary::present(outcomes) {
        return Err(OutcomeCanaryStripped);
    }
    Ok(outcome::unclaimed_variants(crate_name, specs, owners, outcomes))
}
```

(`ignore`, unlike the registry and outcome LLDs' own live blocks: this sketches
a function Phase 3 has not written yet, so nothing exists for `cargo test
--doc` to compile against. It becomes eligible to go live only once
`outcome_orphans` is real.)

Two things Phase 2 should read out of this, matching how
`GraphChecksRequireThePresentCanary` already covers `graph_orphans`'s own
guard:

- **What it answers.** When the outcome canary is present, `outcome_orphans`
  answers with exactly `unclaimed_variants`'s report for `crate_name` — it
  adds no filtering of its own, so a mutant that dropped or reordered an
  argument on this line is the thing a test of this function must catch,
  since nothing that already tests `unclaimed_variants` directly calls
  through here to catch it.
- **The refusal.** When the outcome canary is absent, `outcome_orphans`
  returns `Err`, making no unclaimed-variant report at all — a refusal, not
  an empty report, which is the distinction case 2 below turns on. Worded to
  match its sibling: "When the outcome canary is absent from `OUTCOMES`, the
  outcome check shall fail before asserting anything over the outcome
  registries" (candidate name: `TheOutcomeCheckRequiresThePresentCanary`, free
  like its four siblings — its trigger is "the outcome check" as a whole,
  the same generic subject `GraphChecksRequireThePresentCanary` uses, not one
  linked item). **Superseded 2026-09-23** — burn-down 3.5 restates this claim
  with a linked trigger and drops the free mark; see "Burn-down 3.5" below.

`OutcomeCanaryStripped` is a new, distinct unit struct rather than a reuse of
`CanaryStripped`: `CanaryStripped`'s own doc comment names it for "the canary
triple" specifically, and `outcome::canary::present` guards a different,
fourth slice with a different canary shape (one enum's two variants, not a
three-slice join). Reusing the name would make one type stand for two
distinguishable failures.

### The call, and why every argument reaches it

`outcome_orphans`'s four parameters are already reachable from `$crate` at a
consumer's expansion site, by the same route the existing three tests use to
reach `graph_orphans`:

- `crate_name`: `env!("CARGO_CRATE_NAME")`, exactly as `every_spec_has_an_implementer`
  and `every_spec_has_a_validation` already pass it to `graph_orphans`.
- `specs`: `&$crate::SPECS` — already used by every existing emitted test.
- `owners`: `&$crate::CLAIMED_OWNERS` — re-exported at the crate root
  (`lid-rs/src/lib.rs`) beside `OUTCOMES`, for exactly this reason, stated
  there: "the expansions that fill them address them as `$crate::OUTCOMES`
  and `$crate::CLAIMED_OWNERS` in every downstream crate."
- `outcomes`: `&$crate::OUTCOMES` — the same re-export.

`outcome_orphans` itself lives in `lid-rs/src/graph/`, so
`$crate::graph::outcome_orphans` resolves from any crate that links `lid-rs`,
the same way `$crate::graph::graph_orphans` already does. It forwards
`crate_name`, `specs` and `owners` to `outcome::unclaimed_variants`
unchanged, and reads `outcomes` itself first through
`outcome::canary::present`. No argument is blocked, and none needs working
around: `unclaimed_variants` was designed against exactly this call shape,
and nothing about a `macro_rules!` expansion prevents supplying any of the
four to the wrapper that now sits in front of it.

### Severity is inherited, not reopened

`lid-rs/src/outcome/lld.md` already decided this, in its Decisions table:
"Severity is fixed, not read from `conformance.level`" — "E1 a compile error,
E2 a failing test" — because the settings accessors that would read a level
are private and live in `cargo-lid-rs`, `lid-rs` cannot depend on that crate,
and no `[workspace.metadata.lid_rs.conformance]` table exists anywhere in
this workspace. This document does not reopen that question: `every_variant_has_a_claim`
is a plain `#[test]` that fails outright when `outcome_orphans` reports
anything (or refuses outright), the same way `every_spec_has_an_implementer`
and `every_spec_has_a_validation` already do for checks 10 and 11. There is
no level to plumb through here and no ramp to add.

### The canary answers the empty case

Three shapes of "empty" are possible where `every_variant_has_a_claim` runs,
and they are not one case:

1. **A crate with no outcomes of its own.** `OUTCOMES` still carries
   `outcome::canary::CanaryOutcome`'s two entries — registered
   unconditionally, not `#[cfg(test)]`, so every consumer's test binary has
   them — so `outcome::canary::present` is `true`, `outcome_orphans` proceeds
   to `unclaimed_variants`, which scopes to `crate_name`'s own claims, finds
   none, and answers `Ok(vec![])`. The test passes. This is not the vacuous
   pass this repo has rejected before: the canary proves the registry
   mechanism itself survived linking, so the pass states "this crate asked
   for no outcome-owning claims," a true fact about the crate, rather than
   "the harness had no fixtures to run."
2. **The `OUTCOMES` section stripped by the linker.** `outcome::canary::present`
   returns `false`, `outcome_orphans` returns `Err(OutcomeCanaryStripped)`
   before `unclaimed_variants` is ever called, and the emitted test fails on
   that — exactly as `every_spec_has_an_implementer` fails first when the
   original triple's canary is stripped, via `graph_orphans`'s own
   `Err(CanaryStripped)`.
3. **A crate with outcomes but no unwanted claims (this workspace, today).**
   `lid-rs/src/outcome/lld.md`'s own count found zero unwanted claims
   workspace-wide, so `every_variant_has_a_claim` passes here too, for the
   same reason as case 1: the canary is present, the scope is correctly
   computed, and nothing is in scope to report.

The guard therefore lives inside `outcome_orphans`, not as a separate
assertion inside the emitted test — the shape checks 10 and 11 already use:
`every_variant_has_a_claim` becomes `outcome_orphans(...).expect("outcome
canary missing - OUTCOMES section was stripped or never populated")` followed
by `assert!(orphans.is_empty(), ...)`, matching
`every_spec_has_an_implementer`'s own `graph_orphans(...).expect(...)` shape
exactly. Keeping the guard as a bare `assert!` inside the macro body, ahead of
a plain call to `unclaimed_variants`, was considered and rejected — see
Decisions.

An empty registry is therefore neither a silent pass nor an unconditional
failure: it is a pass exactly when the canary says the registry is
trustworthy and a failure exactly when it does not — the same rule checks 10
and 11 already apply to `SPECS`.

### Notes for Phase 5's red set

`outcome_orphans`'s refusal branch reddens the same way
`graph_checks_require_the_present_canary` does: call it with an `outcomes`
slice that carries no `CanaryOutcome`-shaped entry and assert `Err`. Its
answering branch needs its own test too, and nothing supplies one for free —
`unclaimed_variants`'s existing tests in `lid-rs/src/outcome/mod.rs` call
that function directly and were written, gated, and validated before
`outcome_orphans` existed, so none of them reaches this new wrapper. A test
here must build an `outcomes` slice that *both* satisfies
`outcome::canary::present` (an entry for each of `CanaryOutcome`'s two
variants) *and* carries a genuine unclaimed variant, then call
`outcome_orphans` end to end and assert the report — citing whichever of
`unclaimed_variants`'s existing claims that scenario demonstrates
(`lid-rs/src/outcome/spec.rs`), since check 14 admits a validator named for
any one claim it cites and this test's assertion is that claim's, reached
through one more layer.

## Check 26 joins `intent_graph!()`

Burn-down 3.2, change B of two. Check 26's verdict — `trace::render`,
`trace::document_path`, `trace::committed`, `trace::stale` — has existed as
library code in `lid-rs/src/trace/` since the trace slice gated at `432acb4`,
its emission withheld for a recorded reason (`lid-rs/src/trace/lld.md`,
"What lands by hand", item 2): once `intent_graph!()` emits the freshness
test, every slice's Phase 7 runs it, every slice's claims make its own
crate's document stale, and no phase's own path row may write
`docs/intent/trace.md` — so no later slice could reach a Phase 7 commit.

**That blocker is gone.** `cargo-lid-rs` 0.3.23 (`f7d6118`, change A of this
burn-down item) adds `Step::Regen` to the Phase 7 floor, immediately before
`Step::LibTests`: it runs `cargo test --lib --locked -- --ignored regen`
through the same `cargo_step` path every other floor step takes, and
`policy::staged_paths` chains `policy::regenerated_document_paths`'s answer —
every workspace library member's `docs/intent/trace.md` at Phase 7, none at
any other phase — as a third term beside the phase's own allowed paths.
Inert until a `regen` test exists to match `-- --ignored regen`: with
nothing to run, the step exits 0 and writes nothing, which is why change A
could land first, inert, ahead of this one. This change is the first time it
does anything.

### Two new leaves, not two compositions inside the macro

The 3.4 pattern (`every_variant_has_a_claim` delegating to `outcome_orphans`,
above) is followed rather than reopened. Check 26 needs two behaviours a
`macro_rules!` body cannot hold: reading whether the crate's committed
document agrees with what its registry renders, and writing the document.
Composing either inline in `intent_graph!()`'s own tokens would put them
where nothing can carry `#[implements]` — unclaimable, and, because Phase 5
reddens a claim by calling the item that carries it, unreddenable. That is
precisely the property check 26 exists to hold, so the composition gets an
item, matching `outcome_orphans`'s own reasoning exactly rather than
restating it as new: this repo's standing answer for behaviour with nowhere
to be cited is to give it an item, not to accept that it has none.

Two leaves, not one, because the two behaviours have different callers under
the gate: `Step::LibTests` must reach the read half (a freshness test that
only compares), and `Step::Regen` must reach the write half (an `#[ignore]`d
test that writes) — `lid-rs/src/trace/lld.md`'s own Decisions table already
drew this line ("`regen` is `#[ignore]`d; the freshness test is not... a
self-repairing check is a check that never fails twice, so it is not a
check") and it is not this slice's to redraw. Both leaves live in
`lid-rs/src/graph/`, the macro's own module, the same home `outcome_orphans`
took — not in `lid-rs/src/trace/`, which is not this branch's slice and
whose LLD (this document's own sibling) draws its boundary at the generator,
the committed document, and check 26's registry-only comparison, nothing
about `intent_graph!()`'s own emission.

`trace_is_stale(crate_name, specs, impls, validations, manifest_dir) ->
Result<Option<String>, CanaryStripped>` composes `trace::render`,
`trace::document_path` and `trace::committed` into `trace::stale`'s verdict,
refusing wherever `render` does — the only way it can fail, since
`trace::committed` reads an absent file as the empty string and does no
failing I/O. `write_trace_document(crate_name, specs, impls, validations,
manifest_dir) -> Result<(), String>` composes the same `render` and
`document_path`, then creates the document's parent directory and writes
it — real I/O that `create_dir_all` and the write itself can each fail on a
read-only filesystem, a permissions problem, or a path that is not a
directory, so this leaf's error carries a message rather than
`CanaryStripped`: the canary refusal formatted with the same words the
other emitted tests use, or the write failure naming the path it could not
reach. The two leaves' error types are not the same, and deliberately —
see Decisions, below. Both take `manifest_dir` beside the four registry
slices, because both need `trace::document_path`, which `trace::render`
alone does not.

### The regen test's name, and the near miss it must not become

`Step::Regen`'s own invocation is `cargo test --lib --locked -- --ignored
regen` — a substring filter over `#[ignore]`d tests, fixed in shipped code
(`cargo-lid-rs/src/phase/mod.rs:1505`). The write leaf's emitted test is
therefore named `regenerate_trace_document`, which contains that substring;
the read leaf's is named `trace_document_is_fresh`, which does not, so it is
never selected by the filter regardless of whether it is `#[ignore]`d (it is
not).

The workspace's only other `#[ignore]`d test is
`end_to_end_one_turn_on_a_real_door`
(`cargo-lid-rs/src/headless_canopy_agent/turn.rs:1201`), gated on
`CANOPY_KEY` and dialling a real network door. Its name carries no substring
"regen", so `-- --ignored regen` does not select it; that is a fact about
`regenerate_trace_document`'s own chosen name, not a coincidence to leave
unstated, since a filter substring that did match it would put a live
network call inside every Phase 7's `Step::Regen`.

### Directory creation is unconditional, inside the write leaf

`cargo-lid-rs`, `lid-rs-shape` and `xtask` hold no `docs/intent/` directory
today. `write_trace_document` creates it every time, whether or not one
exists, rather than checking first: `cargo-lid-rs/src/phase/lld.md`'s own
Decisions table already settled that the regen "always writes something"
and relies on the staging pipeline's two filters (`changed_within`,
`stage_and_commit`) rather than a guard here to decide what changed — a
guard inside this leaf would duplicate a check its only two callers already
make. The same unconditional write applies to `render`'s empty-document
case: a crate with no claims of its own still gets a file written
(containing the empty string), matching `trace::render`'s own decision not
to special-case that crate, rather than a written-or-not branch this leaf
would have to justify separately.

### Both leaves' failures are `.expect()`ed, not swallowed

`trace_document_is_fresh` treats `Err(CanaryStripped)` exactly as
`every_spec_has_an_implementer` and `every_variant_has_a_claim` already
treat their own canary refusals: `.expect("canary triple missing - registry
cannot be trusted (README §5.3)")`, so a stripped canary fails the test
outright rather than being read as "nothing to check".

`regenerate_trace_document` cannot use that same literal, because
`write_trace_document`'s `Err(String)` is not always the canary — it may
instead be a path `create_dir_all` or the write itself could not reach. It
is `.expect()`ed too, with a message naming that the regen failed rather
than naming which of the two happened; the `String` itself, surfaced by
`.expect()`'s own `Debug` formatting of the `Err`, says which — the canary
refusal formatted with the same words the read leaf's literal uses, or the
write failure naming the path. Panicking in a test is correct for both, and
swallowing either — silently declining to write over a stripped registry,
or silently declining to write over an I/O failure — would be
indistinguishable, at the next freshness check, from a regen that ran and
wrote nothing because the crate genuinely has no claims. That is exactly the
ambiguity `render`'s own refusal exists to prevent
(`lid-rs/src/trace/lld.md`, "The generator is a pure function...").

### Zero hand commits

State this plainly because it reverses `lid-rs/src/trace/lld.md:454-471`'s
own plan. That plan — run this branch's Phases 2 through 7 with no emission
at all, then land the emission, the phase-policy answer, and the first five
generated documents together in one hand commit followed by a hand gate run
— was written before `Step::Regen` existed and had no other route to the
tree open to it. It is superseded, not merely updated: with `Step::Regen` in
the Phase 7 floor, this branch's own Phase 7 stop is the first time the step
ever does anything. The floor runs `Step::Check` through
`Step::Doc`/`Step::DocTests`, then `Step::Regen` — which now matches
`regenerate_trace_document` and writes all five documents — then
`Step::LibTests`, which now matches `trace_document_is_fresh` and compares
each just-written document against a just-rendered one and passes, then the
stop stages every one of the five through `staged_paths`'s
`regenerated_document_paths` term and commits them alongside this slice's
own code, in the ordinary Phase 7 commit. No phase of this branch writes
`docs/intent/trace.md` by hand; no commit follows Phase 7 to do it either.
`cargo-lid-rs/src/phase/lld.md`'s own Deferred item 27 records the same
reversal from the other side.

### The scaffolded-project consequence

`cargo-lid-rs/templates/lib_footer.rs:7` wires `intent_graph!()` into every
project `cargo lid-rs new` scaffolds, so `trace_document_is_fresh` and
`regenerate_trace_document` land there too, unconditionally, the moment this
change ships. A scaffolded project whose own claims are not empty is stale
on its very first `cargo test --lib`, since nothing has written
`docs/intent/trace.md` yet; `repair_message` names the exact invocation, and
that project's own first Phase 7 self-heals it through its own
`Step::Regen` — the same machinery, not a special case for a fresh scaffold.
Already recorded, from the other side, as Deferred item 28 of
`cargo-lid-rs/src/phase/lld.md`; recorded here too because this is the
change that makes it true, and it belongs to the `init`/`new` slice that
owns the scaffold, not to this one.

### Notes for Phase 5's red set

Two things a red test of this change gets wrong by default, beyond what the
trace slice's own notes already cover for the leaves it wraps.

1. **The write leaf is this slice's only filesystem writer**, the way
   `trace::committed` is the trace slice's only filesystem reader. Redden
   `write_trace_document` against a scratch directory outside the
   repository, the way `trace`'s own tests do, and assert both that the
   directory was created and that the file's bytes equal `render`'s own
   answer — not merely that the call returned `Ok`, which a leaf that
   created the directory and wrote nothing would also satisfy.
2. **Neither leaf's answering branch is reached by any of `trace`'s existing
   tests.** `trace::render`, `document_path`, `committed` and `stale` are
   each tested directly and none of those tests calls through
   `trace_is_stale` or `write_trace_document`. A dropped or reordered
   argument on either leaf's one delegating line needs a test built here,
   end to end, the same way
   `a_variant_of_a_claimed_owner_that_no_unwanted_claim_names_is_reported`
   is check 22's own only path through `outcome_orphans`.

## Burn-down 3.5: the six free claims join the controlled language

**Amendment 2026-09-23, burn-down step 3.5.** This slice's first six claims —
`UncitedSpecsFailTheGraphCheck`, `UnvalidatedSpecsFailTheGraphCheck`,
`GraphChecksRequireThePresentCanary`, `GraphChecksScopeToTheCurrentCrate`,
`CoveredGraphsPassTheGraphCheck` and `TheOutcomeCheckRequiresThePresentCanary`
— predate check 13's controlled-claim-language derive (README
[§3.5](https://bradvoth.github.io/lid-rs/spec/mapping.html)) and carry
`#[lid(free)]` for exactly the reason the module doc at the top of
`lid-rs/src/graph/spec.rs` gives: their trigger clauses are plain prose, no
intra-doc link, unlike the five claims that follow them (the check-26 pair
and the trace comparison). This amendment restates all six in the language
`TheFreshnessVerdictRefusesAStrippedRegistry` and its siblings already use
and drops `#[lid(free)]` from each. **Wording only**: no struct is renamed, no
alias, no new validator, and no red set — the six `#[implements]`/`#[validates]`
edges in `lid-rs/src/graph/mod.rs` (`:41`, `:61-66`, `:101`, and their
`#[validates]` counterparts at `:409-486`) are unchanged, so nothing already
proven red or green moves.

**The six replacement sentences**, each keeping the struct name and doc
position it has today, ready for Phase 2 to paste over the current doc
comment (and nothing else) on each struct:

- `UncitedSpecsFailTheGraphCheck`:
  > When [`graph_orphans`](crate::graph::graph_orphans) is given
  > [`EdgeKind::Implementations`](crate::graph::EdgeKind::Implementations) and
  > a current-crate spec cited by no edge, the implementer check shall fail,
  > naming that spec and its source location.
- `UnvalidatedSpecsFailTheGraphCheck`:
  > When [`graph_orphans`](crate::graph::graph_orphans) is given
  > [`EdgeKind::Validations`](crate::graph::EdgeKind::Validations) and a
  > current-crate spec cited by no edge, the validation check shall fail,
  > naming that spec and its source location.
- `GraphChecksRequireThePresentCanary`:
  > When the canary triple is absent from the registries
  > [`graph_orphans`](crate::graph::graph_orphans) is given, it shall refuse
  > with [`CanaryStripped`](crate::graph::CanaryStripped) before asserting
  > anything over them.
- `GraphChecksScopeToTheCurrentCrate`:
  > When [`graph_orphans`](crate::graph::graph_orphans) is given a spec
  > registered by a different crate in the same binary, the current crate's
  > graph checks shall not fail on it.
- `CoveredGraphsPassTheGraphCheck`:
  > When every current-crate spec
  > [`graph_orphans`](crate::graph::graph_orphans) is given has at least one
  > edge in the checked set, the graph check shall not fail.
- `TheOutcomeCheckRequiresThePresentCanary`:
  > When the outcome canary is absent from the [`OUTCOMES`](crate::OUTCOMES)
  > [`outcome_orphans`](crate::graph::outcome_orphans) is given, it shall
  > refuse with
  > [`OutcomeCanaryStripped`](crate::graph::OutcomeCanaryStripped) before
  > asserting anything over the outcome registries.

**Why these links and not others.** Check 13 requires the trigger clause to
carry an intra-doc link to a vocabulary type; the response clause needs one
only for a shape verb (`return`/`reject`/`emit`/`log`), and none of these six
uses one. Each trigger links whichever item the sentence is actually about:
the first four are implemented on `orphaned_specs`
(`lid-rs/src/graph/mod.rs:61-66`) but `orphaned_specs` itself does not know
whether its `edges` argument is the implementation or the validation set —
that distinction is made one call up, by which `EdgeKind` `graph_orphans`
was given — so the first two link `graph_orphans` together with the
`EdgeKind` variant that fixes the meaning, rather than linking `orphaned_specs`
and losing the distinction, or inventing a distinction `orphaned_specs`
does not draw. The third and sixth link the dispatch function whose
`Result<_, CanaryStripped>` / `Result<_, OutcomeCanaryStripped>` the claim is
about and reuse `TheFreshnessVerdictRefusesAStrippedRegistry`'s own
"refuse with `Error`" idiom, since `graph_orphans` and `outcome_orphans` fail
the same way `trace_is_stale` does. `OUTCOMES` becomes a real link
(`crate::OUTCOMES`) rather than the backticked plain text the free version
carried. `pass` is not a lexicon verb (`lid-rs-macros/lexicon.toml` — the base
lexicon is `return`, `reject`, `emit`, `log`, `retain`, `equal`, `be`, `fail`,
`stop`, `refuse`, `end`, `run`, `carry`, `name`, `report`, `print`), so
`CoveredGraphsPassTheGraphCheck` is restated with the lexicon's supported
negation, "shall not fail", which `GraphChecksScopeToTheCurrentCrate`
already used unamended.

**Verified before writing this document**: each sentence was pasted over its
struct's doc comment with `#[lid(free)]` deleted, and both `cargo check -q -p
lid-rs --all-targets` and `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links"
cargo doc -q -p lid-rs --no-deps --document-private-items` exited 0 before
`lid-rs/src/graph/spec.rs` was restored with `git checkout --`. Phase 2 is
expected to reproduce this, not merely copy it — a link target renamed
between this writing and Phase 2 would otherwise ship broken.

**The module doc's own contrast is now wrong and Phase 2 must fix it too.**
`lid-rs/src/graph/spec.rs`'s module doc (above `use lid_rs::Spec;`) says: "The
five claims below are held to the controlled language, unlike this slice's
first six" — true only while the first six carry `#[lid(free)]`. Once this
amendment lands, all eleven are held, so Phase 2 replaces that paragraph with:

> **All eleven claims below are held to the controlled language**:
> `lid-rs/src/lib.rs` declares `pub mod graph;` and `mod.rs` declares `pub mod
> spec;`, so the derive compiles this file and check 13 reads every sentence
> here. Their verbs are the base lexicon's (`fail`, `refuse`, `be`, `equal`),
> which is what a published crate answers to. The first six carried no
> `#[lid(free)]` mark until burn-down 3.5 restated them (`lid-rs/src/graph/lld.md`,
> "Burn-down 3.5: the six free claims join the controlled language").

This is a doc-comment-only edit, landed the same way the six sentences are —
by the phase that derives claims (Phase 2) — since no code or test changes
in this burn-down step.

**Phases.** 1 (this amendment) → 2 (paste the six sentences and the module
doc paragraph above, drop `#[lid(free)]` from the six structs, run `cargo
lid-rs phase-check 2`) → 7 (gate and commit; no skeleton, no red set, no
leaves — nothing here changes a signature or a test).

## Burn-down: the shape ramp's four findings are pinned

**Amendment 2026-09-23, shape ramp burn-down.** `lid-rs/docs/intent/shape.md`
reports four rule-B findings for this slice:

- `graph_orphans` (`lid-rs/src/graph/mod.rs`) — a leaf under F1
- `outcome_orphans` (`lid-rs/src/graph/mod.rs`) — a leaf under F1
- `trace_is_stale` (`lid-rs/src/graph/mod.rs`) — a leaf under F3
- `write_trace_document` (`lid-rs/src/graph/mod.rs`) — a leaf under F3

— rule B, check 16, "Opaque public surface": "A slice exposes a non-prose
function without `#[leaf]`" (`README.md:858`).

**Why F1, and why F3 — not a miscategorization.** `graph_orphans` and
`outcome_orphans` each open with the canary guard `if !<canary present> {
return Err(...); }`, an `if` with no `else`. `lid-rs-shape/src/rule.rs`'s
`is_decision_structure` (`:33-39`) counts only a `match` or a two-way `if` as
F2's admitted structure, so a one-armed `if` is neither that structure nor one
of F1's three call forms, and `fails_f1` (`:72-74`) reports the body a leaf
before its `match`/composition is ever reached — which is why these two are
"under F1" rather than the higher-numbered rule their real dispatch shape
might suggest. `trace_is_stale` and `write_trace_document` carry no such
guard and pass F1, but neither's tail statement is a bare call:
`Ok(trace::stale(&generated, &committed))` wraps one, and
`std::fs::write(&path, document).map_err(|e| ...)` and the two `map_err`
closures earlier in `write_trace_document`'s body chain one onto a closure.
`is_admitted_argument` (`rule.rs:201-212`) admits a path, a field access, a
reference to one of those, or an empty-argument method chain — never a nested
call or a closure — so the outer call's own argument fails F3
(`AnArgumentOutsideTheAdmittedFormsMakesTheBodyALeafUnderF3`, `rule.rs:126`)
before F4's closure rule is reached. `graph_orphans` and `outcome_orphans`
fail F3 for the same reason on their own `Ok(...)` tails, but a leaf's
[`Shape`](https://docs.rs/lid-rs-shape) names the *lowest*-numbered rule
failed (`lid-rs-shape/src/lib.rs:205`), and F1 already failed first for them.
None of the four is a mechanical misfire: each genuinely fails the flow
grammar, on the statement or the argument form the rule names.

**README's own definition is what the pin answers, not only `rule.rs`'s
mechanics.** README states flow as "iff its body satisfies F1–F6" and
everything else as leaf — "Otherwise it's a **leaf**"
(`README.md:531-540`) — and rule B requires "Every `pub fn` in a slice's
`mod.rs` is flow, or carries `#[leaf]`, which is counted and reported"
(`README.md:551-553`). So `#[leaf]` asserts exactly "this body does not
satisfy F1–F6", never "this function has no branch" — the two readings
happen to coincide for `noun_of` in the vocab burn-down but not here.
`graph_orphans` genuinely holds two decisions in one function — the canary
guard and the `match kind` that follows it — which the dispatch/work rule
would ordinarily split into a flow function and a leaf beneath it. It is
pinned as the leaf README's own definition already makes it, and splitting it
into two functions is left as a follow-up for a later amendment, not settled
by this one. Rule A does not fire on it regardless: its dispatch arity is 2,
below `dispatch_arms = 3` (`README.md:1236`, `Cargo.toml:51`), so routing
among two kinds is not yet the impure dispatcher rule A polices.

**PO ruling: pin all four with `#[leaf]`, don't hide them, don't restate rule
B.** All four stay `pub`, each carrying a claim's citation:
`graph_orphans` carries `GraphChecksRequireThePresentCanary`; `outcome_orphans`
carries `TheOutcomeCheckRequiresThePresentCanary`; `trace_is_stale` carries
`TheFreshnessVerdictRefusesAStrippedRegistry` and
`TheVerdictComparesTheCratesRegistryWithItsCommittedDocument`; and
`write_trace_document` carries `TheRegenerationRefusesAStrippedRegistry`,
`TheRegenerationWritesTheRenderedDocument` and
`TheRegenerationNamesThePathItCouldNotWrite` (all six struct names as
`lid-rs/src/graph/spec.rs` and `#[implements(...)]` above each function
already have them). Making any of the four private would break every one of
those doc links into a `rustdoc::private_intra_doc_links` warning this
workspace does not suppress — the same reason the vocab burn-down rejected
making `noun_of` private. It would also break every consumer crate's own
tests: `intent_graph!()` (`lid-rs/src/graph/mod.rs:231-329`) expands to calls
on all four, and is invoked from `lid-rs/src/lib.rs:25`,
`cargo-lid-rs/src/lib.rs:64`, `lid-rs-pipeline/src/lib.rs:638`,
`xtask/src/lib.rs:30`, `lid-rs-shape/src/lib.rs:343`, and
`cargo-lid-rs/templates/lib_footer.rs:7` (the scaffold every `cargo lid-rs
init`/`new` crate gets) — five real crates and one template.
`lid-rs/src/lib.rs:25` is `lid-rs` itself, but the other four invoking crates
are not `lid-rs`, so a private function would be unreachable from their own
`intent_graph!()` expansions regardless of the doc links.
Restating rule B with a carve-out for a cited item is also rejected: rule B's
own document states the rule with no such carve-out, and the mark this fix
needs already exists, so there is nothing left to build to avoid it.

**The mark exists and is reachable from inside `lid-rs`.** As the vocab
burn-down found: `pub use ::lid_rs_macros::{flow, leaf};` stands at the crate
root (`lid-rs/src/lib.rs:57`), and `extern crate self as lid_rs;`
(`lib.rs:6`) is what already lets `lid-rs/src/graph/mod.rs` write `use
lid_rs::implements;` (`mod.rs:5`) rather than `use crate::implements;`; `use
lid_rs::leaf;` resolves the same way, added to the same `use` line.

**Verified before writing this document.** `use lid_rs::{implements, leaf};`
replaced the existing import in `lid-rs/src/graph/mod.rs`, and `#[leaf]` was
added directly below each of the four functions' `#[implements(...)]`
attribute and directly above each `pub fn`, matching where the vocab
burn-down placed it on `noun_of`. `cargo check -q -p lid-rs --all-targets`
exited 0; `cargo clippy -q --all-targets -- -D warnings` exited 0; `cargo run
-q -p cargo-lid-rs -- shape` exited 0 and rewrote
`lid-rs/docs/intent/shape.md` to read `| graph | warn | 0 |` (was `| graph |
warn | 4 |`), with `grep '| graph' lid-rs/docs/intent/shape.md` confirming the
new row and a fresh `cargo run -q -p cargo-lid-rs -- shape 2>&1 | grep
src/graph/` printing nothing — no finding left under this slice's path. Both
files were then restored with `git checkout --`.

**No claim changes, no behaviour change.** Each function's signature, body
and citations are unchanged; the mark changes no verdict
(`lid-rs-shape/src/lib.rs:210`: "`#[leaf]` is carried on the `Shape` as a mark
and changes no verdict"). Nothing here needs a skeleton or a red set, so the
Shape table above is unchanged: its four rows for these functions already
describe their behaviour and state no attribute list for any item to update.

**A gap the pin exposes, not fixed here.** README says a marked leaf "is
counted and reported" (`README.md:551-553`), but `lid-rs-shape/src/lib.rs`'s
own rule-B doc says the opposite of half that promise: "a marked leaf is a
finding for no rule" (`:287-289`) — the count `lid-rs-shape` carries is
`Shape::marked_leaf`, a field on the classification, not a `Finding` `check`
reports. Nothing under `cargo-lid-rs/src` reads `marked_leaf`
(`grep -rn marked_leaf cargo-lid-rs/src` finds nothing), so `cargo lid-rs
shape`'s own `shape.md` — the document a human or the gate reads — drops a
pinned function out of its count entirely rather than reporting it as a
marked leaf. README's "counted and reported" is therefore unimplemented for
the one caller that writes a document, and this amendment's four pins sit in
exactly that gap, as vocab's one pin (`noun_of`) already does. Named here as
a README↔implementation divergence under tenet 1, to be resolved by a later
change — `shape.md` gaining a pinned-leaf count, or README's "counted" clause
revised to match what ships — and not fixed by this amendment.

**Resolved 2026-09-23 by 797490f: `shape.md` now counts and reports a pinned
leaf.** `cargo-lid-rs`'s `shape_report` slice (0.3.40) added a second,
separate `| Slice | Pinned |` table to every crate's `docs/intent/shape.md`,
read from `Classification.shapes`' own `marked_leaf` field the same way
`check` already reads `public` and `flow` for rule B — see
`cargo-lid-rs/src/shape_report/lld.md`, "Burn-down: shape.md counts and
reports a pinned leaf." README's "counted and reported" is implemented for
this caller as of that change; `lid-rs/docs/intent/shape.md`'s own Pinned
table now reads `| graph | 4 |`, one entry for each of this amendment's four
pins. The gap named above is history, kept for the record, not current
state.

**Phases.** 1 (this amendment) → 7 (add the four `#[leaf]` marks and the
import, run the gate, commit; no Phase 2 claim edits, no Phase 3 skeleton, no
Phase 5 red set).

**After this lands.** This slice's shape count is 0, and — as `vocab`,
`noun_assertion` and `registry` did once their own counts reached 0 — it is
expected to flip to `deny` in `[workspace.metadata.lid_rs.shape.slices]`, in a
separate hand config commit, not this one.

## Stage 4.2 A: the dump carries each claim's conformance inputs

Burn-down 4.2, part A of four. Checks 19–20 (S1, S2 — README
[§4.7](https://bradvoth.github.io/lid-rs/spec/gates.html), `README.md:862-872`)
join each claim's `verb`, `trigger` and `templates` — the fields
`derive(Spec)` reads into [`ClaimMeta`](crate::claim::ClaimMeta)
(`lid-rs/src/claim/mod.rs:57-77`) and embeds as `SpecMeta.claim`
(`lid-rs/src/registry/mod.rs:6-23`) — against
`lid_rs_shape::signatures()`. That join runs in `cargo-lid-rs` alone: `lid-rs`
cannot depend on `lid-rs-shape` without a cyclic package (`README.md:566-578`,
already why `shape.md` and not a `trace.md` section carries the shape
counts). This part answers only how a claim's own fields leave `lid-rs`'s
test binary to reach that join; the join itself, and what it does with what
it reads, are parts B–D, out of scope below.

### Transport: a fourth loop in `registry_dump_for_tooling`, not `trace.md`

`registry_dump_for_tooling` (`lid-rs/src/graph/mod.rs:301-314`) is already the
one channel carrying registry data out of a crate's test binary — it is why
`cargo-lid-rs/src/mutants.rs`'s `dump_registry` exists at all (:180-192) — and
it is readable at every phase once the tree compiles, run with `LID_DUMP=1`.
`docs/intent/trace.md` was considered and rejected: it regenerates only at
Phase 7 (`Step::Regen`, this document's own "Check 26 joins `intent_graph!()`"
above), so a Phase 3 conformance check reading it would see nothing for the
claims Phase 2 just derived, until the slice's own Phase 7 ran once — the same
staleness this document already solved for `trace.md` itself, now avoided by
not routing through it a second time.

### A new line kind, not a wider `SPEC` line

`parse_dump` destructures exactly five tab fields:
`let ["LID-DUMP", kind, spec_name, item, file] = fields.as_slice() else {
continue; };` (`cargo-lid-rs/src/mutants.rs:196-201`). Widening the `SPEC`
line with extra columns would fail that pattern on every `SPEC` line ever
emitted and `continue` past it silently — check 12 would then plan against
no specs at all, a silent failure exactly of the shape this workspace
rejects. A **new line kind**, `LID-DUMP\tCLAIM\t…`, is harmless to the parser
as it stands today, for either width it can take.

**Amendment 2026-09-24, step 5 of the three-role decision (change A):**
widening the line below to also carry `actor` and `subject` moves both
widths further from the fixed five-element array `parse_dump` matches, not
closer: a free claim's line is now seven fields (`name`, `verb`, `trigger`,
`actor`, `subject`, all but `name` empty, no trailing templates) and a
controlled claim's line is seven or more, so *neither* destructures into
`["LID-DUMP", kind, spec_name, item, file]` any longer — both fail the
pattern outright and are `continue`d (`cargo-lid-rs/src/mutants.rs:197-213`).
Before this amendment, a free claim's five-field line matched the pattern
and fell to `_ => {}` on `*kind` instead; the outcome — the line contributes
nothing to `Registry` either way — does not change. `mutants.rs` needs no
change for this part, or its widening, to land inert, the same sequencing
"Check 26 joins `intent_graph!()`" used for `Step::Regen` landing ahead of
its own emission.

### The line: name, verb, trigger, actor, subject, then the templates trailing

`LID-DUMP\tCLAIM\t{name}\t{verb}\t{trigger}\t{template}...` — `name` is
`SpecMeta::name`, the existing join key every edge already keys on
(`lid-rs/src/registry/mod.rs:7-9`), needed here to join a `CLAIM` line back
to its `IMPL` lines. `verb` and `trigger` are fixed fields, present and
empty-stringed when the claim carries none (a free claim; see below) rather
than the line growing or shrinking a column for them — a reader always finds
`trigger` at the same tab position. `verb` is carried in preference to
`pattern`: S1 keys off the verb's own templates, already the trailing fields
of this same line, and S2's trigger check does not vary by pattern — a
`Ubiquitous` claim's trigger (read from its subject, not a `When` clause) is
exactly as usable to S2 as an `EventDriven` claim's. `templates` is
`ClaimMeta::templates`, `&'static [&'static str]` — a variable-length list —
and is laid out as trailing fields, one per entry, because it is the one part
of `ClaimMeta` with no fixed width: `["*"]` for a behaviour verb, the
lexicon's own multi-entry `signature` list for a shape verb (e.g. `return`'s
two, `lid-rs-macros/lexicon.toml:14-15`), and no trailing fields at all —
not one empty one — for a claim with no templates, since an empty slice
truthfully has zero entries to enumerate; a padded empty field would claim a
template that is not there.

A `#[lid(free)]` claim's `ClaimMeta` already carries `trigger: ""`,
`verb: ""` and `templates: &[]` — "empty rather than absent"
(`lid-rs/src/registry/mod.rs:15-21`'s own words for exactly this). Nothing
here special-cases it: `claim_dump_line` (below) reads those fields the same
way for every claim, so a free claim's line is simply
`LID-DUMP\tCLAIM\t{name}\t\t` — five fields, `verb` and `trigger` empty, no
trailing templates — the plain consequence of "empty rather than absent"
carried one layer further, not a branch this leaf adds.

**Amendment 2026-09-24, step 5 of the three-role decision (change A):** the
line above is superseded by
`LID-DUMP\tCLAIM\t{name}\t{verb}\t{trigger}\t{actor}\t{subject}\t{template}...`
— `actor` and `subject` join as two more fixed fields, inserted after
`trigger` and before the variable-length `templates`, empty-stringed when the
claim carries neither, exactly as `verb` and `trigger` already are. Every
"fixed field" statement above now reads across four fields, not two: `verb`,
`trigger`, `actor` and `subject` each sit at their own fixed tab position,
present and empty-stringed when absent, never growing or shrinking a column.

**Why insert after `trigger`, not replace it or trail it.** Replacing
`trigger` outright was considered and rejected: the landed conformance
slice's `claim_row_of` still reads `rest[2]` (the third field after `CLAIM`)
as the trigger (`cargo-lid-rs/src/conformance/mod.rs:202-206`), reached
through `claim_row_in`'s `rest.len() >= 3` guard
(`cargo-lid-rs/src/conformance/mod.rs:187-194`) — replacing the field
`trigger` occupies now would break that slice mid-change, before its own
`lld/conformance--s2-roles` (change B, below) has taught it to read `actor`
and `subject` instead. Retiring `trigger` outright is a later change, C (see
"What follows", below). Both parser functions stay correct under the wider
line without edit: `rest` is now `[name, verb, trigger, actor, subject,
template...]`, so `rest.len() >= 3` is satisfied even more trivially (a free
claim's `rest` is five elements, not three), and `rest[0]`/`rest[2]` are
still `name`/`trigger` — `actor` and `subject` are inserted at index 3 and 4,
after the position `claim_row_of` reads, never before it.
`AClaimLineParsesItsNameAndTrigger` (`cargo-lid-rs/src/conformance/spec.rs
:104-110`) is therefore still true of the line this leaf emits, unchanged by
this amendment; change B is what teaches conformance to also read `actor`
and `subject`.

Appending `actor` and `subject` after the templates instead was also
considered and rejected: `templates` is the one part of this line with no
fixed width (above), so a field placed after it would land at a different
tab position on every claim with a different verb, unlike every other field
this line carries — the opposite of the fixed-position property `verb` and
`trigger` already establish and this amendment extends.

A `#[lid(free)]` claim's `ClaimMeta` now carries `trigger: ""`, `actor: ""`,
`subject: ""`, `verb: ""` and `templates: &[]` — "empty rather than absent"
still. Nothing here special-cases it: `claim_dump_line` reads those fields
the same way for every claim, so a free claim's line is now
`LID-DUMP\tCLAIM\t{name}\t\t\t\t` — seven fields, `verb`, `trigger`, `actor`
and `subject` all empty, no trailing templates — the same "empty rather than
absent" consequence carried one layer further, not a new branch.

**What `actor` and `subject` carry.** The paths as `ClaimMeta` records them:
every mark stripped — the `fn@`/`method@`/`macro@`/`derive@` prefix an actor
link carries, and a trailing `()` or `!` either link's target may carry —
never re-added or re-stripped a second time by this leaf. `ClaimMeta`'s own
fields already document this (`lid-rs/src/claim/mod.rs:67-72`); the
derive-side extraction is `actor`/`subject` (`lid-rs-macros/src/claim/mod.rs
:586-602`), reading `Parts::actor`/`Parts::subject` (`lid-rs-macros/src/claim/mod.rs
:64-69`), and the fixture `lid-rs/tests/ui/claim/pass/roles.rs` asserts the
stripped form directly — e.g. `fn_actor.actor == "crate::f"` for a
`[`f`](fn@crate::f)` link, marks gone. `claim_dump_line` copies
`meta.claim.actor` and `meta.claim.subject` verbatim, the same way it already
copies `verb` and `trigger`; it neither re-strips nor re-marks anything.

### `claim_dump_line`: the leaf a `macro_rules!` body cannot carry

Joining a variable number of trailing fields is a unit of work, not one of
F1's admitted call forms (`lid-rs-shape/src/rule.rs:72-74`, the same rule
that already puts `graph_orphans` and its three siblings under rule B below)
— and, as this document's two prior amendments both found for the same
reason, a `macro_rules!` body cannot carry `#[implements]`, so work left in
one is unclaimable and, since Phase 5 reddens a claim by calling the item
that carries it, unreddenable. The formatting therefore gets an item, the
same move `outcome_orphans` and `trace_is_stale` already are: `pub fn
claim_dump_line(meta: &SpecMeta) -> String` in `lid-rs/src/graph/mod.rs`,
returning the whole line above (the `LID-DUMP\tCLAIM\t` prefix included, so
`registry_dump_for_tooling`'s new loop is one `println!("{}",
$crate::graph::claim_dump_line(s))` over `$crate::SPECS`, matching the
existing three loops' shape). One claim, not several — the file's own prior
choice for `outcome_orphans` ("gets one new claim, not zero," Decisions,
below) — covering both branches at once because "empty rather than absent"
already means the free case is the general case with empty inputs, not a
second thing to assert: **candidate name `ClaimDumpLineCarriesTheClaimsParts`**,
"When `claim_dump_line` is given a `SpecMeta`, the line it returns shall
carry that registration's name and its claim's verb, trigger and templates,
unchanged and in that order." Falsifiable at Phase 5 without `LID_DUMP` set
at all: the validator calls `claim_dump_line` directly against a hand-built
`SpecMeta`/`ClaimMeta` (the way `built_entry` already does in
`lid-rs/src/claim/mod.rs:450-466`) and asserts the returned `String` against
one assembled by the test itself — the emitted test's own `println!` is
wiring around this leaf, not the thing under test, exactly as
`registry_dump_for_tooling` already is for `SPEC`/`IMPL`/`VALID`.

**Superseded 2026-09-24** — step 5 of the three-role decision (change A)
widens this line to also carry `actor` and `subject`, which makes the
sentence above false of the line `claim_dump_line` now returns: it no longer
names every part the line carries, in order. The claim is renamed, by a
Phase 8 rename (not reworded in place — see "Step 5 of the three-role
decision, change A" below for why), to
`ClaimDumpLineCarriesTheClaimsPartsAndRoles`. The proposal above is kept
verbatim as the historical record of Stage 4.2 A's own Phase 2.

### Field safety: no escaping, on the evidence read here

**Newline is categorically excluded.** A claim's sentence is `#[doc]` lines
each `.trim()`med and then `.join(" ")`ed (`lid-rs-macros/src/claim/mod.rs
:412-422`) — a single space, never a raw newline — so no character reaching
`verb`, `trigger`, `actor`, `subject`, or an `object`/`owner` derived from
that joined text can be `\n`; no rule anywhere downstream reintroduces one,
and `templates` comes from `lid-rs-macros/lexicon.toml`'s own `signature`
entries, one-line TOML string literals. **Amendment 2026-09-24 (step 5,
change A):** `actor` and `subject` are two more targets read from that same
joined, newline-free text (`Parts::actor`/`Parts::subject`,
`lid-rs-macros/src/claim/mod.rs:64-69`), so this exclusion already covers
them — nothing about stripping a mark reintroduces a newline.

**Tab: no escaping added, the gap left open rather than assumed closed.**
Every trigger in every claim read while drafting this document
(`lid-rs/src/graph/spec.rs:57-127`, `lid-rs/src/trace/spec.rs:95-225`) is an
intra-doc link carrying a path — `[`graph_orphans`](crate::graph::graph_orphans)`,
never a bare backticked target with no `(…)` — so `link`'s `paren` branch is
the one every existing trigger takes (`lid-rs-macros/src/claim/mod.rs
:607-621`), and a Rust item path's identifiers and `::` carry no tab; every
`templates` entry, likewise, is a one-line `signature` string from
`lid-rs-macros/lexicon.toml`. That is evidence about what this workspace
writes today, not a proof about what the grammar admits: `link`'s
`unbackticked` branch (`ABareLinkTargetsItsBacktickedText`) targets a bare
backticked span — arbitrary doc-comment prose no rule here constrains to be
tab-free — and no claim in this workspace exercises it, so the branch is
untested, not excluded. A trigger written through it with a literal tab would
corrupt `claim_dump_line`'s own tab-delimited line silently: `parse_dump`
(part C, out of scope) would read the tab as a field boundary and split one
value into two, with nothing in this workspace to notice. Left unescaped by
this amendment on the evidence in hand, and recorded as Deferred item 6, not
assumed closed by it. **Amendment 2026-09-24 (step 5, change A):** `actor`
and `subject` are read from the same links this survey already walked —
every actor and subject link in every claim read while drafting this
amendment takes the same bracketed-path, `paren`-branch form the survey
above already found for every trigger — so the same evidence, and the same
open gap for a future bare-backtick link, applies to them without a second
survey.

### Existing claims: none change

`SPEC`, `IMPL` and `VALID` lines, `ClaimMeta`, `SpecMeta`, and every claim
already carried by this slice are unchanged. This is a fourth, additive loop
in `registry_dump_for_tooling` and one new leaf; no signature already gated
is touched.

**Amended 2026-09-24**: this held until step 5 (change A) of the three-role
decision, which renames `ClaimDumpLineCarriesTheClaimsParts` itself — the one
claim of this slice's own set this later amendment does touch (see "Step 5
of the three-role decision, change A", below). `SPEC`, `IMPL` and `VALID`
lines, `ClaimMeta`, `SpecMeta`, and every other claim remain exactly as this
section originally said, and `claim_dump_line`'s own signature is still
untouched — only its citation and its body change.

### Rule B: `claim_dump_line` is pinned, not hidden

`claim_dump_line` must be `pub`: `intent_graph!()`'s expansion calls it as
`$crate::graph::claim_dump_line` from every consumer crate, the same route
`outcome_orphans`, `trace_is_stale` and `write_trace_document` already take,
so a private function would be unreachable from their expansions. Being
`pub fn` in a slice's `mod.rs`, and doing a unit of work rather than one of
F1's call forms (joining trailing fields is exactly the shape "Burn-down: the
shape ramp's four findings are pinned" above already found for this slice's
other three leaves), it is rule-B eligible the moment it exists and is
pinned the same way: `#[leaf]` directly below its `#[implements(spec::
ClaimDumpLineCarriesTheClaimsParts)]`, using the same `use lid_rs::{implements,
leaf};` import this file already added. This is expected at Phase 3, when the
skeleton lands — not a follow-up amendment, unlike the other four, which
were pinned after the fact because the shape ramp measured them later.

**Amended 2026-09-24**: step 5 of the three-role decision (change A) repoints
the `#[implements]` argument above to `ClaimDumpLineCarriesTheClaimsPartsAndRoles`
at its own Phase 3 (below); the `#[leaf]` mark, its placement directly below
`#[implements]`, and its reasoning are all unchanged — the pin is about the
body's shape, not about which claim is cited.

### Phases

1 (this amendment) → 2 (derive `ClaimDumpLineCarriesTheClaimsParts` in
`lid-rs/src/graph/spec.rs`) → 3 (skeleton: `claim_dump_line`'s signature,
`#[implements]`, `#[leaf]`, `todo!()`; extend `registry_dump_for_tooling`'s
body with the fourth loop; `cargo check` passes) → 5 (failing-first
`#[validates]` test against `todo!()`, red) → 7 (implement the leaf, gate,
commit). No Phase 4: `claim_dump_line` is one leaf, nothing to descend
into.

### Parts B, C and D — out of scope here

- **Part B**: a `conformance.level` reader in `cargo-lid-rs` for
  `[workspace.metadata.lid_rs.conformance]`, mirroring `shape_report`'s
  `Config` (`cargo-lid-rs/src/shape_report/mod.rs:27-38`).
- **Part C**: parsing the new `CLAIM` lines (alongside `SPEC`/`IMPL`/`VALID`)
  and the S1/S2 join itself — matching each claim's verb/trigger/templates
  against `lid_rs_shape::signatures()` — both in `cargo-lid-rs`.
- **Part D**: a `Step::Conform` in the **Phase 3** check, not Phase 7 —
  README's own "the skeleton fails conformance before it fails anything
  else" (`README.md:1349`), the cheapest point a signature can be judged
  against its claims.

## Step 5 of the three-role decision, change A: the CLAIM line gains actor and subject

**Amendment 2026-09-24.** The owner's three-role decision
(`lid-rs-macros/src/claim/lld.md`, "Three roles: actor, subject, object")
splits what this workspace once read as one *trigger* into three roles —
actor, subject, object — across six steps. Steps 2 through 4(b) are landed:
the derive now records a claim's `actor` and `subject` in `ClaimMeta`
(`e0dceac`, 0.3.49), the operation links are marked (`a97de84`), the noun
assertion re-scopes to subjects (`4099d12`, 0.3.50), and every claim's
subject is a `Noun` but six, owed to the PO (`1404509`). **Step 5** splits
conformance's S2 into **S2-op**, which reads a claim's actor, and
**S2-noun**, which reads its subject. `ClaimMeta` already carries both
(`lid-rs/src/claim/mod.rs:67-72`), but the `CLAIM` dump line this slice
emits does not — S2-op and S2-noun have nothing to join against until it
does. This document is **change A** of step 5: it widens the line to carry
`actor` and `subject`. **Change B**, on branch `lld/conformance--s2-roles`,
is `cargo-lid-rs` switching S2 itself to read them; out of scope here, the
same way parts B–D of Stage 4.2 A are.

The widened line, the revised harmlessness argument for `parse_dump`, the
field-insertion rationale, and what `actor`/`subject` carry are all written
in place, above ("A new line kind, not a wider `SPEC` line"; "The line: name,
verb, trigger, actor, subject, then the templates trailing"; "Field safety");
this section covers what those in-place edits do not: why the existing claim
cannot simply be reworded, the rename mechanics, and the phase breakdown.

### The claim is renamed, not reworded

`ClaimDumpLineCarriesTheClaimsParts` (`lid-rs/src/graph/spec.rs:140-146`)
reads: "the line it returns shall carry that registration's name and its
claim's verb, trigger and templates, unchanged and in that order." Its three
validators — `claim_dump_line_carries_the_claims_parts`,
`..._with_no_templates`, and `..._for_a_free_claim`
(`lid-rs/src/graph/mod.rs:765-814`) — assert the returned `String`
byte-exactly against a hand-assembled line. Once `claim_dump_line` inserts
`actor` and `subject`, every one of those three assertions fails: the line
the claim describes is no longer the line the function returns. This is not
"Burn-down 3.5"'s situation, where six claims were restated in the
controlled language with their meaning, their citations and their validated
behaviour all held fixed — no red set was needed there because nothing
became false. Here the old sentence becomes false of the new function, which
is a meaning change to a gated claim: README §3's spec-retirement path,
not a reword.

The new claim, in the same sentence shape as the old:

> **`ClaimDumpLineCarriesTheClaimsPartsAndRoles`**: When `claim_dump_line`
> is given a `SpecMeta`, the line it returns shall carry the `LID-DUMP\tCLAIM`
> prefix, then that registration's name and its claim's verb, trigger,
> actor, subject and templates, unchanged and in that order.

`ClaimDumpLineCarriesTheClaimsParts` becomes a `#[deprecated]` type alias
pointing directly at the new claim — `#[deprecated = "replaced by
ClaimDumpLineCarriesTheClaimsPartsAndRoles"] pub type
ClaimDumpLineCarriesTheClaimsParts = ClaimDumpLineCarriesTheClaimsPartsAndRoles;`
in `lid-rs/src/graph/spec.rs`, where the old name resolved today
(`lid-rs/skill/references/phase-8.md:6-13`, the rename recipe: never
`#[deprecated]` on the struct itself, since once its citations move it is a
registered claim with no implementer). The alias points at the new claim
directly, never through another alias — a chain of `#[deprecated]` aliases
fails `-D warnings`, and there is no intermediate name here for it to chain
through.

### Phases

1 (this amendment) → 2 (derive `ClaimDumpLineCarriesTheClaimsPartsAndRoles`
in `lid-rs/src/graph/spec.rs`, with the sentence above; add the `#[deprecated]`
alias at `ClaimDumpLineCarriesTheClaimsParts`'s old path) → 3 (repoint
`claim_dump_line`'s `#[implements]` at `lid-rs/src/graph/mod.rs:230` to the
new claim and KEEP its body — the five-field line it emits today; `cargo
check --all-targets` passes. The body is not returned to `todo!()`. phase-check
5's red run computes its red set by running each crate's dump, `cargo test -p
<crate> --lib -- --exact intent_graph::registry_dump_for_tooling` with
`LID_DUMP=1`. That test calls `claim_dump_line` for every registered claim, so
a `todo!()` here panics the red check itself; this was observed at this
change's first Phase 3, c631a09. Keeping the body does not make the red run
unsatisfiable, unlike a cascade whose validators the old body already passes.
The validators Phase 5 writes assert the widened line, which the old body
cannot emit, so they are red for the right reason: the missing actor and
subject.) → 5 (repoint
the three validators at `lid-rs/src/graph/mod.rs:769`, `:788` and `:806` to
the new claim, and vary their fixtures so the new dimension is actually
exercised, not left an unvaried pass-through: extend the `controlled_claim`
synthetic builder — or add a sibling — to take `actor` and `subject`, and
cover, at minimum, (a) a controlled claim with both an actor and a subject,
(b) a controlled claim with an actor and no subject, and (c) the existing
free-claim case, whose expected line grows from
`"LID-DUMP\tCLAIM\t{name}\t\t"` to `"LID-DUMP\tCLAIM\t{name}\t\t\t\t"` — all
three confirmed red against the kept five-field body) → 7 (implement: extend
the `.chain()` in `claim_dump_line`'s body with
`std::iter::once(meta.claim.actor)` and
`std::iter::once(meta.claim.subject)` between the existing `trigger` and
`templates` links; gate; commit). No Phase 4: `claim_dump_line` is one leaf,
nothing to descend into, the same as its original landing.

### What follows

- **Change B** (`lld/conformance--s2-roles`) switches `cargo-lid-rs`'s S2 to
  S2-op (actor) and S2-noun (subject), now that the line carries both.
- **Change C** retires `trigger` from `ClaimMeta`, this line, and
  conformance, once nothing downstream still reads it.
- The parked S1 draft on branch `lld/conformance--s1` (`1ef0231`) reads
  `templates` from field index 3 onward (`rest[3..]`, immediately after
  `name`/`verb`/`trigger`). After this change, `templates` starts at index 5
  (`rest[5..]`, past `actor` and `subject` too) — recorded here, and as
  Deferred item 9 below, so the unpark moves that bound rather than
  re-verifying the old one.

## Shape

| Item | Role |
|---|---|
| `EdgeKind` (`Implementations` / `Validations`) | Selects the edge set a check runs against — an enum, not a `bool`, because check 8 is right about flag arguments in our code too. |
| `orphaned_specs(crate_name, specs, edges) -> Vec<String>` | Work leaf: own-crate specs with no edge, formatted `name (file:line)`. |
| `graph_orphans(crate_name, specs, impls, validations, kind) -> Result<Vec<String>, CanaryStripped>` | Dispatch node: canary-first guard over all three slices, then one `match` on `EdgeKind` delegating to the leaf. |
| `outcome_orphans(crate_name, specs, owners, outcomes) -> Result<Vec<String>, OutcomeCanaryStripped>` | Dispatch node, E2's counterpart to `graph_orphans`: refuses when `outcome::canary::present(outcomes)` is false, otherwise answers with `outcome::unclaimed_variants(crate_name, specs, owners, outcomes)`'s report unchanged. The home for the vacuity guard a `macro_rules!` body cannot cite. New — no existing signature altered. |
| `trace_is_stale(crate_name, specs, impls, validations, manifest_dir) -> Result<Option<String>, CanaryStripped>` | Dispatch node, check 26's read half: refuses over a stripped registry via `trace::render`, otherwise composes `trace::document_path`, `trace::committed` and `trace::stale` into the freshness verdict for one crate. The home for a composition a `macro_rules!` body cannot cite, the same reason `outcome_orphans` exists. New — no existing signature altered. |
| `write_trace_document(crate_name, specs, impls, validations, manifest_dir) -> Result<(), String>` | Dispatch node, check 26's write half: refuses with a superset of what the read half can — `render`'s canary refusal, formatted with the same words the other emitted tests use, or a message naming the path `create_dir_all` or the write itself could not reach — otherwise renders, creates the document's parent directory unconditionally, and writes it at `trace::document_path`. `String`, not `CanaryStripped`, because this leaf does real I/O and `CanaryStripped` has no room for an I/O failure. Never special-cases the empty document — the crate with no claims of its own still gets a file, matching `render`'s own refusal to special-case it. New — no existing signature altered. |
| `intent_graph!()` | `macro_rules!` emitting seven `#[test]` fns: `registry_is_populated`, `every_spec_has_an_implementer`, `every_spec_has_a_validation` — each calling `graph_orphans` against the real registries via `$crate` — `every_variant_has_a_claim`, calling `outcome_orphans` against `env!("CARGO_CRATE_NAME")`, `$crate::SPECS`, `$crate::CLAIMED_OWNERS` and `$crate::OUTCOMES`, `.expect()`-ing the outcome canary and asserting the report empty, mirroring `every_spec_has_an_implementer`'s own `graph_orphans(...).expect(...)` shape — `trace_document_is_fresh`, calling `trace_is_stale` against the same four registry slices plus `env!("CARGO_MANIFEST_DIR")`, `.expect()`-ing the canary and asserting the verdict `None` — the inert `registry_dump_for_tooling` test the mutation xtask reads (`xtask/docs/intent/xtask/lld.md`) — and `regenerate_trace_document`, `#[ignore]`d so `cargo test --lib` never writes into a source tree on its own, calling `write_trace_document` against the same arguments and `.expect()`-ing its `Result<(), String>` — the message names whichever of the canary or an I/O failure occurred — run by `Step::Regen` as `cargo test --lib -- --ignored regen`. |
| `CanaryStripped` | Error carried when the canary triple is absent: the registry cannot be trusted, so no orphan claim is made at all. Reused unchanged by `trace_is_stale`, the same way `render` already reuses it — `write_trace_document` reaches the same refusal through `render` but reports it as a `String`, since its own return type must also carry an I/O failure `CanaryStripped` has no room for. |
| `OutcomeCanaryStripped` | Error carried when the outcome canary (`outcome::canary::present`) is absent: `OUTCOMES` cannot be trusted, so `outcome_orphans` makes no unclaimed-variant report at all. Distinct from `CanaryStripped`, which names the original triple specifically. New — no existing signature altered. |
| `claim_dump_line(meta: &SpecMeta) -> String` | Work leaf: formats one registration's `LID-DUMP\tCLAIM\t…` line — its name, then its claim's verb, trigger, actor, subject and templates (trailing, variable-length), unchanged from `ClaimMeta`. **Amended 2026-09-24** (step 5 of the three-role decision, change A): gains two more `once(...)` links in the same `.chain()`, for `actor` and `subject`, between `trigger` and `templates`; the signature is unchanged. Consumed by `cargo-lid-rs`'s S1/S2 join (parts B–D and change B, out of scope here) the same way `dump_registry` already consumes the `SPEC`/`IMPL`/`VALID` lines. |

Everything is parameterized over slices (the `triple_is_present` trick from
the registry slice), so every failure branch — orphaned spec, foreign-crate
spec, stripped canary — is an ordinary unit test with synthetic inputs, while
the emitted tests apply the same functions to the real registries.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Crate scoping | Filter specs by `crate_name::` prefix of `Spec::NAME` | A `crate` field in `SpecMeta` from `env!("CARGO_CRATE_NAME")` at registration; no scoping at all | `NAME` already begins with the defining crate (it is `module_path!()`-rooted), so a second field would duplicate the datum. No scoping is wrong once two traced crates link together — found by reasoning through the consumer binary, recorded in the README's [§4.2](https://bradvoth.github.io/lid-rs/spec/gates.html) scoping note. |
| Checks shipped as | Pure fns + `macro_rules!` test emitter | Hand-written per-crate tests (the README [§4.2](https://bradvoth.github.io/lid-rs/spec/gates.html) sketch); a proc-macro emitter in lid-rs-macros | Hand-copying three tests into every consumer invites drift in the one place drift-detection lives. `macro_rules!` suffices — the expansion is three plain fns calling `$crate` paths; no parsing, no proc-macro build cost. |
| Canary-first enforcement | `graph_orphans` returns `Err(CanaryStripped)` before any orphan logic | A `canary_ok: bool` parameter; asserting the canary only in `registry_is_populated` | The bool is check 8's flag argument verbatim. Canary-only-in-one-test leaves checks 10/11 trusting an enumeration they didn't verify — each emitted test must be independently safe against a stripped registry. |
| Emitted tests | Plain `#[test]`s, uncited | Emitted tests carrying `#[validates]` of the graph claims | The claims about check *behaviour* are validated by synthetic-input tests in `lid-rs`; emitted tests are each consumer's enforcement instance, and citing lid's specs from every consumer would scatter cross-crate edges that mean nothing to the consumer's own graph. |
| E2 shares `intent_graph!()` rather than a second macro | `every_variant_has_a_claim` is the macro's fifth emitted test | A second `outcome_graph!()` macro, invoked separately | `unclaimed_variants` is a registry intersection exactly like `graph_orphans`, and `lid-rs/src/outcome/lld.md`'s own Shape table already names `every_variant_has_a_claim` as landing "in `lid-rs/src/graph/`". A second macro would ask every consumer to remember two invocations for one design. |
| The vacuity guard is extracted into `outcome_orphans`, a citable function in this slice | `outcome_orphans(crate_name, specs, owners, outcomes) -> Result<Vec<String>, OutcomeCanaryStripped>`, called by the emitted test | Keep the canary assertion and the call to `unclaimed_variants` inline in `intent_graph!()`'s `macro_rules!` body, as checks 10/11's tests keep their own bodies plain | Inline reads more directly and matches checks 10/11's plain, uncited emitted tests — but those carry no vacuity guard of their own to protect (their guard is `graph_orphans`'s, already a citable function), and this check's whole reason for existing is that guard. A `macro_rules!` body cannot carry `#[implements]`, so a guard left inside it is unclaimable and — since Phase 5 reddens a claim by calling the item that carries it — unreddenable: it can regress to a vacuous pass (wrong static, dropped argument, reordered call) with nothing built to catch it. That is precisely the defect check 22 exists to close, so it cannot be the one part of this change left unguarded. This repo's standing answer for behaviour with nowhere to be cited is to give it an item, not to accept that it has none — the same move `registry::canary::present` and `outcome::canary::present` already are for their own registries. |
| `outcome_orphans` gets one new claim, not zero | `TheOutcomeCheckRequiresThePresentCanary` (candidate name), covering the refusal branch, worded like `GraphChecksRequireThePresentCanary` | No new claim, reasoning that `unclaimed_variants` and `outcome::canary::present` are already fully claimed elsewhere | That reasoning held while the guard was unclaimable data-shaped wiring; it stopped holding the moment the guard got an item of its own. `unclaimed_variants` and `outcome::canary::present` are each claimed and validated already, but neither claims *the composition* — that absence refuses rather than answers empty, and that a mutant severing the guard from the call is caught. The answering branch is stated in prose (this document, above) and in `outcome_orphans`'s Shape row rather than as a second claim, matching how `GraphChecksRequireThePresentCanary` covers only the refusal side of `graph_orphans` and leaves the "answers normally" half to the tests of the claims `unclaimed_variants` already carries, reached one layer further in by the note above. |
| Check 26's composition is two graph-slice leaves, not two compositions inside `intent_graph!()`'s tokens | `trace_is_stale` and `write_trace_document`, each `pub` in `lid-rs/src/graph/` | Compose `trace::render`/`document_path`/`committed`/`stale` (and the write) directly inside the macro's emitted tokens | Matches `outcome_orphans`'s own reasoning exactly: a `macro_rules!` body cannot carry `#[implements]`, so behaviour left in it is unclaimable and, since Phase 5 reddens a claim by calling the item that carries it, unreddenable — precisely the defect check 26 exists to close. Two leaves rather than one because `Step::LibTests` and `Step::Regen` are two different gate callers reaching two different halves (`lid-rs/src/trace/lld.md`, "`regen` is `#[ignore]`d; the freshness test is not"), a line this slice does not redraw. |
| The write leaf always writes, and always creates its directory first | `write_trace_document` calls `create_dir_all` unconditionally before every write, including for the empty document | Guard the write on the document being non-empty; check whether the directory exists before creating it | `cargo-lid-rs`, `lid-rs-shape` and `xtask` hold no `docs/intent/` today. `cargo-lid-rs/src/phase/lld.md`'s own Decisions table ("Staging a document that does not yet exist") already rules that the regen always writes something and leaves what counts as changed to the staging pipeline's two filters, not to a guard in the leaf that writes — a second guard here would duplicate a check its only two callers already make. |
| `write_trace_document` returns `Result<(), String>`, not `Result<(), CanaryStripped>` | `String`, naming whichever of the canary refusal or an I/O failure occurred, `.expect()`-ed by the emitted test | `Result<(), CanaryStripped>` with `create_dir_all`/the write `.unwrap()`- or `.expect()`-ed inside the leaf; a new two-variant error enum in the graph slice | `CanaryStripped` has room for only one of this leaf's two failure modes. `trace_is_stale` can only fail on the canary — `trace::committed` reads an absent file as the empty string and does no failing I/O — so `CanaryStripped` is right there. `write_trace_document` does real I/O: `create_dir_all` and the write itself can each fail on a read-only filesystem, a permissions problem, or a path that is not a directory. Unwrapping those inside a library item in `lid-rs/src/graph/` makes a recoverable I/O error a panic for every consumer of the crate, not only this workspace's gate. A two-variant enum was considered and rejected: the only caller is the emitted test's own `.expect()`, which surfaces whichever variant occurred either way — an enum is machinery for a distinction the single call site never reads apart. The two leaves' error types are therefore asymmetric, and deliberately: each names exactly what it can fail on; forcing symmetry would mean either giving the read leaf a failure it cannot produce or giving the write leaf one that cannot carry what it can. |
| Both new emitted tests `.expect()` their leaf's failure rather than swallowing it | `trace_document_is_fresh` calls `.expect("canary triple missing - registry cannot be trusted (README §5.3)")` on `trace_is_stale`'s `Result`, exactly as `every_spec_has_an_implementer` and `every_variant_has_a_claim` already do; `regenerate_trace_document` calls `.expect(...)` on `write_trace_document`'s `Result<(), String>`, whose own message — not the test's literal — says whether the canary refused or an I/O failure occurred | Skip the test silently when the canary is absent; have the write leaf leave a stale document untouched rather than panicking | A silently skipped write is indistinguishable, at the next freshness check, from a crate that genuinely has no claims — the very ambiguity `render`'s own refusal exists to prevent (`lid-rs/src/trace/lld.md`, "The generator is a pure function..."). Matching the existing checks' own `.expect()` shape needs no new judgment call, and panicking in a test on either failure is correct. |
| The write leaf's emitted test is named `regenerate_trace_document`; the read leaf's is named `trace_document_is_fresh` | Chosen so that `Step::Regen`'s filter, `-- --ignored regen`, selects the write test and nothing else | Any name for the write test containing "regen"; a name for the read test that also happens to contain it | `-- --ignored regen` is a substring filter over `#[ignore]`d tests, fixed in shipped code (`phase/mod.rs:1505`). The workspace's one other `#[ignore]`d test, `end_to_end_one_turn_on_a_real_door` (`cargo-lid-rs/src/headless_canopy_agent/turn.rs:1201`, dials a real door with `CANOPY_KEY`), carries no "regen" substring, so it is a near miss this slice must not create rather than one it must avoid by luck. |
| The emission lands entirely inside this branch's ordinary Phase 3–7 flow; no hand commit follows Phase 7 | Two new emitted tests, landed by whichever phase writes `intent_graph!()`'s body, staged and committed by that phase's own stop | The hand commit `lid-rs/src/trace/lld.md:454-471` planned: run Phases 2–7 with no emission, then hand-land the emission, the phase-policy fix and the first five documents together | That plan predates `Step::Regen` and had no other route to the tree; `cargo-lid-rs` 0.3.23 (`f7d6118`) closes the precondition it was written against. With `Step::Regen` in the Phase 7 floor, this branch's own Phase 7 stop runs the newly emitted regen test, which writes all five documents, immediately before `Step::LibTests`, which now finds them and passes; `staged_paths` stages all five through `regenerated_document_paths` alongside this slice's own code. Zero hand commits. `cargo-lid-rs/src/phase/lld.md`'s Deferred item 27 records the same reversal from the machinery side. |
| The six free claims are reworded in place (burn-down 3.5) | Restate each of the six doc comments in the controlled language, keeping its struct name, `#[implements]`/`#[validates]` targets and behaviour unchanged, and drop `#[lid(free)]` | Split each into narrower claims with an explicit trigger per `EdgeKind` or per canary; rename with `#[deprecated]` aliases to differently-named claims | PO ruling: same struct names, same meaning, no behaviour change — so no rename, no alias, no new validator, and no red set. Splitting would manufacture a branch (`EdgeKind::Implementations` vs `Validations`) that `orphaned_specs` itself does not make, which is exactly the "leaf with a branch nobody wrote down" this workspace's dispatch/work rule forbids inventing backward from prose; renaming assumes a semantic change and pulls in the README [§3](https://bradvoth.github.io/lid-rs/spec/mapping.html) spec-retirement path this amendment does not need. Rewording in place needs only a doc-comment edit and dropping one attribute, verified by temporarily lifting `#[lid(free)]` and running `cargo check`/`cargo doc` before restoring — see "Burn-down 3.5" above. |
| The shape ramp's four findings (`graph_orphans`, `outcome_orphans`, `trace_is_stale`, `write_trace_document` under rule B) are pinned rather than routed around | `#[leaf]` on all four, `leaf` imported alongside `implements` from `lid_rs` | Make one or more of the four private; exempt cited items from rule B's document; make `graph_orphans`/`outcome_orphans` genuinely flow by replacing their canary guard with a two-way `if` | Privacy breaks the claim links each function carries and is also moot for the four consumer crates that call them only through `intent_graph!()`'s expansion, never by name. Exempting cited items would edit rule B's own document for one slice's convenience, and the mark already exists (`lib.rs:57`) with nothing left to build. Reshaping the guard into a two-way `if` (an empty `else`) would satisfy F2's letter while adding a branch nobody's claim describes, for no reader's benefit — the guard is a refusal, not a choice between two things to do. |
| Transport for a claim's conformance inputs (Stage 4.2 A) | A fourth loop in `registry_dump_for_tooling`, reachable at every phase once the tree compiles | Add columns to `docs/intent/trace.md` and read them from there | `trace.md` regenerates only at Phase 7 (`Step::Regen`); a Phase 3 conformance check reading it would see nothing for the claims Phase 2 just derived, until that slice's own Phase 7 had already run once — the same staleness this document already solved for `trace.md` itself, not to be reintroduced by routing a second datum through it. |
| A new `CLAIM` line kind, not a wider `SPEC` line (Stage 4.2 A) | `LID-DUMP\tCLAIM\t{name}\t{verb}\t{trigger}\t{actor}\t{subject}\t{templates...}` (widened 2026-09-24, step 5 change A, to add `actor` and `subject`), variable-width, a line kind of its own | Add columns to the existing `SPEC` line | `parse_dump` destructures exactly five tab fields (`let ["LID-DUMP", kind, spec_name, item, file] = fields.as_slice() else { continue; }`, `cargo-lid-rs/src/mutants.rs:197-213`); a wider `SPEC` line fails that pattern and is silently `continue`d past, so check 12 would plan against no specs at all — a silent failure. A `CLAIM` line of either width is ignored by the same parser exactly as harmlessly today: before the widening, a free claim's five fields matched the pattern and fell to `_ => {}` on `kind`, and a controlled claim's six or more fields failed the destructuring and were `continue`d; after it, a free claim's seven fields and a controlled claim's seven or more both fail the destructuring outright and are `continue`d — either way, `mutants.rs` needs no change for this part, or its later widening, to land inert. |
| `actor` and `subject` are inserted after `trigger`, before the templates (step 5, change A) | Two more fixed fields, empty-stringed when absent, in the same tab-position discipline `verb` and `trigger` already establish | Replace `trigger` with `actor`/`subject` now; append `actor` and `subject` after the templates | Replacing `trigger` would break the landed conformance slice's `claim_row_of`, which still reads `rest[2]` (the field after `name`/`verb`) as the trigger (`cargo-lid-rs/src/conformance/mod.rs:202-206`), before change B has taught it to read `actor`/`subject` instead — retiring `trigger` is change C, not this one. Appending after the templates would put `actor`/`subject` at a different tab position on every claim with a different verb, since `templates` is the one part of this line with no fixed width. |
| The claim is reworded by a Phase 8 rename, not edited in place (step 5, change A) | `ClaimDumpLineCarriesTheClaimsParts` becomes a `#[deprecated]` type alias pointing directly at a new claim, `ClaimDumpLineCarriesTheClaimsPartsAndRoles`; `claim_dump_line`'s `#[implements]` is repointed to the new claim at Phase 3 | Reword `ClaimDumpLineCarriesTheClaimsParts`'s own sentence in place, the way "Burn-down 3.5" reworded its six free claims | Burn-down 3.5's six claims kept the same meaning and the same validated behaviour, so no red set was needed. This claim's three validators assert the returned line byte-exactly (`lid-rs/src/graph/mod.rs:765-814`), and adding two fields to what the line carries makes the *old* sentence false of the *new* line — the claim's meaning changes, which is the spec-retirement path (README §3), not a reword. The alias points directly at the new claim, never through another, because a chain of `#[deprecated]` aliases fails `-D warnings`. |

## Open Questions & Future Decisions

### Deferred
1. Lint-based gate-failure demonstrations (checks 3, 6–9) need a fixture crate
   driven by `cargo clippy` — slice 4's `xtask gate-selftest`, alongside the
   mutation machinery.
2. A `#[deprecated]` spec-retirement demonstration (spec retirement path,
   README [§3](https://bradvoth.github.io/lid-rs/spec/mapping.html) table) — candidate for the same fixture set.
3. The `OUTCOME` dump line in `registry_dump_for_tooling`. `lid-rs/src/outcome/lld.md`
   names this as unresolved and assigns it to "the `graph` change" without
   splitting it from the join question. This amendment answers only the join
   half — whether the two E2 leaves join `intent_graph!()` — and leaves the
   dump line open: `registry_dump_for_tooling` emits `SPEC`, `IMPL` and
   `VALID` lines today, and whether `cargo-lid-rs`'s mutation machinery needs
   a fourth kind is unanswered here and out of scope for burn-down item 3.4.
4. **A scaffolded project's own `docs/intent/trace.md` is stale on its first
   `cargo test --lib`.** Once this change ships, `intent_graph!()`'s
   freshness test runs inside every project `cargo lid-rs new` scaffolds
   (`cargo-lid-rs/templates/lib_footer.rs:7`), and a project whose own
   claims are not empty has no document yet to compare against.
   `repair_message` names the invocation, and that project's own first
   Phase 7 self-heals it through its own `Step::Regen` — no special case.
   Already recorded, from the machinery side, as Deferred item 28 of
   `cargo-lid-rs/src/phase/lld.md`; recorded here too because this is the
   change that makes it true. Belongs to the `init`/`new` slice that owns
   the scaffold, not to this one.
5. **`shape.md` does not count a marked leaf, though README says it is
   "counted and reported" (`README.md:551-553`).** `lid-rs-shape`'s own
   rule-B doc says a marked leaf "is a finding for no rule"
   (`lid-rs-shape/src/lib.rs:287-289`) and carries the mark only on
   `Shape::marked_leaf`, which nothing under `cargo-lid-rs/src` reads. This
   slice's four pins and vocab's one (`noun_of`) are all invisible to
   `shape.md`'s own count today. A tenet-1 divergence between README and
   what ships, resolved by a later change to `cargo-lid-rs` or to README, not
   by this amendment ("Burn-down: the shape ramp's four findings are
   pinned," above).

   **Resolved 2026-09-23 by 797490f.** `cargo-lid-rs`'s `shape_report` slice
   (0.3.40) reads `Classification.shapes`' `marked_leaf` field and reports it
   in a new `| Slice | Pinned |` table appended to every crate's
   `docs/intent/shape.md` — see `cargo-lid-rs/src/shape_report/lld.md`,
   "Burn-down: shape.md counts and reports a pinned leaf." This slice's four
   pins now show as `lid-rs/docs/intent/shape.md`'s `| graph | 4 |` row.
6. **A bare-backtick trigger's tab is untested, not excluded, in
   `claim_dump_line`'s line.** Every trigger and template this workspace
   writes today is a path-form intra-doc link or a `lexicon.toml` `signature`
   string, neither of which carries a tab ("Field safety: no escaping,"
   above). `link`'s `unbackticked` branch, which a bare backticked trigger
   with no `(…)` would take, targets arbitrary doc-comment prose no rule
   constrains to be tab-free, and no claim here exercises it. A future
   claim written through that branch with a literal tab would corrupt
   `claim_dump_line`'s own tab-delimited `CLAIM` line silently: `parse_dump`
   (part C) would read the tab as a field boundary and split one value into
   two, with nothing in this workspace to notice. Left open by this
   amendment, not assumed impossible; escaping, if it is ever needed, is
   added at the claim that first needs it.
7. **Change B**: `cargo-lid-rs`'s S2 splits into S2-op (reads a claim's
   `actor`) and S2-noun (reads its `subject`), on branch
   `lld/conformance--s2-roles`, now that "Step 5 of the three-role decision,
   change A" (above) gives the `CLAIM` line both fields to join against.
8. **Change C**: `trigger` is retired from `ClaimMeta`, the `CLAIM` line, and
   conformance, once nothing downstream still reads it — the transitional
   field `ClaimMeta`'s own doc comment already names as such
   (`lid-rs/src/claim/mod.rs:63-65`).
9. **The parked S1 draft's field index moves.** Branch
   `lld/conformance--s1` (`1ef0231`) reads `templates` from `rest[3..]` —
   immediately after `name`/`verb`/`trigger`, the field layout before this
   amendment. "Step 5 of the three-role decision, change A" (above) inserts
   `actor` and `subject` at indices 3 and 4, so `templates` now starts at
   `rest[5..]`. The unpark must move that slice bound; re-verifying the old
   one would silently keep reading `actor` and `subject` as if they were the
   first two templates.

## References

- README [§4.2](https://bradvoth.github.io/lid-rs/spec/gates.html) (registry intersection checks), [§4.7](https://bradvoth.github.io/lid-rs/spec/gates.html) (E1/E2), [§5.3](https://bradvoth.github.io/lid-rs/spec/registry.html) (canary), [§3.5](https://bradvoth.github.io/lid-rs/spec/mapping.html) (the controlled claim language and the base lexicon; "Burn-down 3.5" above).
- `lid-rs-macros/lexicon.toml` — the base lexicon the six restated sentences draw their verbs from.
- `lid-rs/src/registry/lld.md` — slice parameterization and the canary.
- `lid-rs/src/outcome/lld.md` — E2's design, the fourth and fifth distributed
  slices, the outcome canary, and the severity and scoping decisions this
  amendment inherits rather than reopens.
- `lid-rs/src/trace/lld.md` — the generator and committed document this
  amendment's two new leaves wrap; its Open Question 1 (how a phase keeps
  `trace.md` fresh) and "What lands by hand" item 2, both resolved and
  superseded by this amendment.
- `cargo-lid-rs/src/phase/lld.md` — `Step::Regen`, `policy::regenerated_document_paths`
  and `policy::staged_paths`, the Phase 7 machinery this amendment's
  emission exercises for the first time; its Decisions rows "Where the
  trace regen runs" and "Which crates' documents join the staged set", and
  Deferred items 27 and 28.
