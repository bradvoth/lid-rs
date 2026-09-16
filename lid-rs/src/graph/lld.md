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
  linked item).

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

## Shape

| Item | Role |
|---|---|
| `EdgeKind` (`Implementations` / `Validations`) | Selects the edge set a check runs against — an enum, not a `bool`, because check 8 is right about flag arguments in our code too. |
| `orphaned_specs(crate_name, specs, edges) -> Vec<String>` | Work leaf: own-crate specs with no edge, formatted `name (file:line)`. |
| `graph_orphans(crate_name, specs, impls, validations, kind) -> Result<Vec<String>, CanaryStripped>` | Dispatch node: canary-first guard over all three slices, then one `match` on `EdgeKind` delegating to the leaf. |
| `outcome_orphans(crate_name, specs, owners, outcomes) -> Result<Vec<String>, OutcomeCanaryStripped>` | Dispatch node, E2's counterpart to `graph_orphans`: refuses when `outcome::canary::present(outcomes)` is false, otherwise answers with `outcome::unclaimed_variants(crate_name, specs, owners, outcomes)`'s report unchanged. The home for the vacuity guard a `macro_rules!` body cannot cite. New — no existing signature altered. |
| `intent_graph!()` | `macro_rules!` emitting five `#[test]` fns: `registry_is_populated`, `every_spec_has_an_implementer`, `every_spec_has_a_validation` — each calling `graph_orphans` against the real registries via `$crate` — `every_variant_has_a_claim`, calling `outcome_orphans` against `env!("CARGO_CRATE_NAME")`, `$crate::SPECS`, `$crate::CLAIMED_OWNERS` and `$crate::OUTCOMES`, `.expect()`-ing the outcome canary and asserting the report empty, mirroring `every_spec_has_an_implementer`'s own `graph_orphans(...).expect(...)` shape — plus the inert `registry_dump_for_tooling` test the mutation xtask reads (`xtask/docs/intent/xtask/lld.md`). |
| `CanaryStripped` | Error carried when the canary triple is absent: the registry cannot be trusted, so no orphan claim is made at all. |
| `OutcomeCanaryStripped` | Error carried when the outcome canary (`outcome::canary::present`) is absent: `OUTCOMES` cannot be trusted, so `outcome_orphans` makes no unclaimed-variant report at all. Distinct from `CanaryStripped`, which names the original triple specifically. New — no existing signature altered. |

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

## References

- README [§4.2](https://bradvoth.github.io/lid-rs/spec/gates.html) (registry intersection checks), [§4.7](https://bradvoth.github.io/lid-rs/spec/gates.html) (E1/E2), [§5.3](https://bradvoth.github.io/lid-rs/spec/registry.html) (canary).
- `lid-rs/src/registry/lld.md` — slice parameterization and the canary.
- `lid-rs/src/outcome/lld.md` — E2's design, the fourth and fifth distributed
  slices, the outcome canary, and the severity and scoping decisions this
  amendment inherits rather than reopens.
