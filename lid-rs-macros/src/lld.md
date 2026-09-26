# Citation macros — the attribute surface of the intent graph

## Context and Design Philosophy

Slice 1 proved the registration form by hand; this slice makes it the output
of macros so a citation is one attribute, not eleven lines of ceremony. The
macros are syntax sugar over an already-proven expansion — they must reproduce
the hand-expanded form from `lid-rs/src/registry/lld.md` exactly, and they
add no semantics of their own. Everything they emit is checked by machinery
that already exists: path resolution by the compiler, registration by the
linker, graph coverage by the (slice 3) intent-graph tests — and doc links
by rustdoc, but only once the doc line rustdoc reads carries a span of its
own. A doc attribute spanned at the macro's own call site, which is what
`parse_quote!` produces unless told otherwise, turns rustdoc's broken-link
check off for the whole item it decorates, hand-written prose above it
included; emitting the doc line is what disabled the check it was meant to
ride for free ("Doc-line spans", below). The reuse still holds — the fix is
in how the line is spanned, not in adding a check of our own.

`lid-rs-macros` is a proc-macro crate: it executes at compile time on the host,
links into no target binary, and therefore can neither carry citations nor
register anything itself. Its behaviour is specified by claims in
`lid_rs::lid_rs_macros::spec`, cited by hand-authored edges at the re-export site in
`lid-rs` — the one sanctioned exception to macro-written citations, granted here
because a proc-macro crate has no binary for a citation to register into —
and validated by `lid-rs`'s tests, which are downstream of the macros and can
expand them.

## The eight macros

| Macro | Kind | On | Emits |
|---|---|---|---|
| `Spec` | derive | unit struct | `impl lid_rs::Spec` with `NAME = concat!(module_path!(), "::", ident)`; a `SPECS` registration in a `const _` block |
| `implements(path, …)` | attribute | fn (incl. methods), struct, enum, impl-free items generally | per cited spec: a doc line `Implements [\`path\`].` appended to the item's docs, and an `IMPLEMENTATIONS` edge |
| `validates(path, …)` | attribute | `#[cfg(test)]` unit test fns | same shape, doc line `Validates [\`path\`].`, edge into `VALIDATIONS` |
| `implements_module!(path, …)` | function-like | invoked inside a module | `IMPLEMENTATIONS` edges whose `item` is the enclosing `module_path!()` — module-level tracing by containment |
| `spec("FOREIGN-ID")` | attribute | spec struct | re-emits the struct with `#[doc(alias = "FOREIGN-ID")]` |
| `Outcome` | derive | enum | `impl lid_rs::Outcome`, and an `OUTCOMES` registration per variant (`lid-rs/src/outcome/lld.md`) |
| `flow` | attribute | fn (free, inherent, trait declaration, trait impl) | the item's tokens unchanged — a pin `lid-rs-shape` reads from source |
| `leaf` | attribute | the same fn positions | the item's tokens unchanged — the same |

### Why module-level tracing is a function-like macro

The natural spelling would be an inner attribute, `#![implements(…)]`, but
custom inner attributes are not stable Rust, and attribute proc-macros on
non-inline `mod foo;` items are not stable either — both forms fail
constraint 1. An ordinary macro invocation inside the module body is stable
and expands to the identical edge, with `module_path!()` supplying
containment.

### Placement of emitted registrations

For fn items the registrations are **injected into the body** as leading
`const _` statements — one per cited spec, since two statics named `EDGE`
cannot share one scope. Body injection is what makes methods work: `impl`
blocks admit no free `const _` siblings, but every fn body admits items. For
non-fn items (structs, enums) the registrations are emitted as siblings, which
is legal at module scope where those items live. The doc lines are appended to
the item's attribute list in both cases, preceded by one empty doc line for a
paragraph break.

### Argument validation

Errors are reported by `syn::Error` at the offending span, before linkme sees
anything malformed (README [§5.4](https://bradvoth.github.io/lid-rs/spec/registry.html)): an empty citation list ("cite at least one
spec, or remove the attribute"), non-path arguments, paths with generic
arguments. Path rendering for doc lines joins segments with `::` from the
parsed `syn::Path`, never from token-stream stringification (which inserts
spaces).

### Doc-line spans

`doc_attrs` (`expand.rs`) builds the appended doc lines with `parse_quote!`,
which spans every token it produces at the macro's own call site. Measured
against a purpose-built no-op attribute that injects a synthesized
`#[doc = "..."]` at that same span — prepended or appended, both silent the
same way — rustdoc stops reporting *any* unresolved intra-doc link on the
item it decorates, not only the injected line: the item's own hand-written
doc comment goes unchecked too. The identical injection, respanned onto the
item's own span, reports normally again, at item granularity (the item's
line, not the exact column of the link inside the comment).

Applying that respan to this workspace surfaces exactly 4 pre-existing
broken links and nothing else: three `Capture::record`/`Capture::enter`/
`Capture::exit` links in `lid-rs/src/validate/mod.rs`, written as
`Type::method` for methods that exist only through a foreign trait impl,
which rustdoc will not resolve that way; and one `` [`matches`] `` in
`cargo-lid-rs/src/lld_review/mod.rs`, genuinely ambiguous between the
function and the `matches!` macro. None is a respan artefact — for the three
in `validate/mod.rs` this was checked by planting an undecorated probe
carrying the identical link text in the same file and seeing the same
failures; the fourth's ambiguity does not depend on any span at all. 707 lib
tests stay green (the trybuild harness among them), clippy stays clean, and
the registry-content pin tests (README §5.2) are unaffected, since they key
off `file!()`/`line!()` at the registration call site, never a doc
attribute's span.

So `doc_attrs` takes the decorated item's own identifier as an added
argument and builds each attribute with `quote_spanned!(ident.span()=> ...)`
in place of `parse_quote!`, at all three call sites — `cite_fn`,
`cite_struct`, `cite_enum` — each of which already holds that identifier
(`f.sig.ident`, `s.ident`, `e.ident`) for `item_path_expr`. This is prose,
not a new Shape row: the Shape section's own preamble already holds the
general citation path out of that table in favour of description by
behaviour, reserving rows for the named sub-behaviours — the async refusal,
the pins — that carry their own claim and validator. `doc_attrs` runs on
every citation, not a sub-behaviour of one; it stays here, beside the
rendering rule ("Argument validation") it is built next to.

### Validating the fix

The property is real but its only honest witness is rustdoc's own
resolution pass over a real compilation, not a unit test. Under `cargo
test`, `lid-rs-macros`'s own tests call `expand.rs`'s functions directly, as
ordinary Rust, never through a real proc-macro invocation; `proc_macro2`
then runs its fallback `Span`, and this workspace requests the
`span-locations` feature nowhere in its graph (`cargo tree -e features -p
proc-macro2` names no crate that turns it on). Without that feature,
fallback `Span` is a zero-sized type whose `Debug` prints the literal string
`"Span"` for every value, `call_site()` included. There is no way, from
inside such a test, to tell a call-site span from an identifier's span; in
that mode they are not different values, only the same value twice. No unit
test — however it inspects the emitted attributes — can see this fix.

A real invocation is the only place the two spans differ, because only a
real `#[proc_macro_attribute]` call, made by rustc compiling something else,
gets `proc_macro2`'s bridge to the compiler's own spans. Reaching one means
compiling a fixture crate for real and running rustdoc over it — the same
instrument `cargo-lid-rs/src/init/mod.rs` already uses for its own
whole-gate assertion
(`new_creates_a_library_package_then_initialises_it_and_passes_its_own_gate`),
ported to a scratch crate here. `trybuild`, already a dev-dependency here,
cannot stand in: it compiles fixtures and reads `rustc`'s diagnostics, and
broken-link resolution is a separate `rustdoc` pass it never invokes. Nor
can `cargo test --doc`: the gate pairs `RUSTDOCFLAGS=-D
rustdoc::broken_intra_doc_links` with the `Doc` step alone
(`cargo-lid-rs/src/phase/mod.rs`, `Step::Doc`), never with a test step, so a
doctest run would prove nothing about the invocation that actually gates.

The new claim, `AppendedDocLinesStayCheckedForBrokenLinks`, is validated by
a test built like the fixture crates in `cargo-lid-rs/src/init/mod.rs`: a
scratch package outside this workspace (its own `[workspace]` table, a path
dependency on this checkout's `lid-rs`), whose `src/lib.rs` is shaped like
the trybuild `pass/` fixtures — a local `mod spec` holding one
`#[derive(Spec)]` claim — except one cited fn's doc comment carries a link
the fixture's own module cannot resolve. The test shells `cargo doc
--no-deps --document-private-items` in that package with the same
`RUSTDOCFLAGS` the gate uses, and asserts the command fails naming the
unresolved link. Today, before the fix, it does not: `doc_attrs`'s
call-site-spanned line silences the whole item, the broken link goes
unreported, and the assertion is false — red, with no `todo!()` to arrange
first, because `doc_attrs` is a working leaf being corrected, not a new one
being skeletoned. Phase 7's one-line change, respanning the attribute, is
what turns the fixture's `cargo doc` red for the right reason and the
assertion green.

### Citing an `async fn` is refused

**Narrowed 2026-09-25 for `#[implements]` alone — see "Amendment 2026-09-25
(async)", below, and the reversal row in the Decisions table.** Everything in
this section was true through that date for both verbs; `#[implements]` now
takes the instrumented path the amendment adds instead of refusing.
`#[validates]` still refuses — the behaviour below is unchanged for it — but
its diagnostic's wording is not: the amendment gives it a message naming the
real reason (a validator is a `#[test]`, and a test cannot itself be
`async`), since "spans across `.await` are not supported yet" stops being
true of either verb once `#[implements]` no longer refuses.

Both citation attributes wrap a fn's body, and both wrappings assume a body
that runs to completion where it is written. `#[implements]` opens a span and
holds its guard, `__lid_entered`, inline around the body; `#[validates]` runs
the body inside a closure under a fresh subscriber. On an `async fn` the body
is not run — it becomes a future. The guard would then be held across every
`.await` in it, and every unrelated future polled while the executor has the
thread would be attributed to the cited claim. The trace is not incomplete, it
is wrong, and checks 23–24 read it as fact.

So `cite_fn` refuses before it wraps anything. Its first act is `refuse_async`,
which reads the signature's `asyncness` and, when it is present, answers a
`syn::Error` spanned on the `async` keyword itself, so the diagnostic
underlines the token that has to go. The message is:

```text
lid-rs: spans across `.await` are not supported yet (README §6.8) — cite a synchronous fn
```

`cite_fn` therefore answers `syn::Result<TokenStream>` and `citation`
propagates with `?`, which is where the error becomes
`syn::Error::into_compile_error` at the macro boundary like every other
citation error.

The refusal does not depend on the verb. A `#[validates]` async test whose body
awaits already fails to compile — `.await` inside the capture's non-async
closure — but it fails with a diagnostic about the closure, pointing at the
user's `await` rather than at the citation that caused it, and an async test
body with no `.await` in it wraps correctly and would slip through. One
unconditional refusal gives both verbs the same sentence; a verb-dependent one
would put a decision inside `refuse_async`, and a decision is a claim nobody has
written.

Async tracing itself is not this slice's to build. It stays deferred where
`lid-rs/src/validate/lld.md` keeps it — Deferred 1 (`lid_rs::spawn` and
propagation across `await`) and Deferred 2 (the root-keyed global capturing
layer) — and this refusal is what keeps that absence visible until a slice
closes it, per README [§6.8](https://bradvoth.github.io/lid-rs/spec/traced.html).

### The shape pins

`#[flow]` and `#[leaf]` are the marker attributes README
[§3.7](https://bradvoth.github.io/lid-rs/spec/mapping.html) names. `#[flow]`
declares that a function must stay routing — the check that fails when it
acquires work, rule P, now reads the mark against the classification the body
derives, closed by `lid-rs-shape`'s own amendment rather than by a Phase 8 of
this crate (Resolved 2, below); `#[leaf]` is rule B's escape, marking a public
function whose work is intended, so that it is allowed and counted. Neither mark changes a
classification: the classification is derived from the body, and a mark that
could change it would be an opt-out of the derivation.

They are proc-macro attributes because a mark has to be legal Rust wherever a
function is written and has to survive into the source file `lid-rs-shape`
parses. `passthrough_pin` is their whole expansion: it emits the item's tokens
unchanged, never parsing the item, so what the compiler sees is what the author
wrote. The mark's *meaning* is read syntactically by `lid-rs-shape`, which
matches the attribute path (`lid-rs-shape/src/verdict.rs`, `marked_leaf`) and
never sees an expansion at all.

Neither pin takes arguments. A non-empty argument list is a `syn::Error` at the
arguments' span — "lid-rs: `#[flow]` and `#[leaf]` take no arguments" — because
nothing reads them, and an argument accepted and ignored is a mark whose
meaning the next reader has to guess.

Three answers the pins owe, established by spike and recorded here: they are
re-exported from `lid-rs`'s crate root alongside the citation macros, so
consumer code writes `use lid_rs::{flow, leaf};` and never names
`lid-rs-macros`; they are accepted on free functions, inherent methods, trait
method declarations and trait-impl methods, all four of which compile on stable
with a pass-through attribute macro; and they are not accepted on closures,
where `custom attributes cannot be applied to expressions` (E0658) puts them
outside constraint 1. A closure is classified by the function containing it.

## Equivalence: pin, then swap

The macros' conformance to the hand-expanded form is asserted behaviorally,
in two steps that live in git history:

1. **Pin** (tests-first phase): registry-content tests assert the exact
   observable state produced by the hand expansions — every `Spec::NAME`
   string, every edge's `spec` and `item` field. Green against the
   hand-expanded canary.
2. **Swap** (implementation phase): the hand expansions in `lid-rs` are replaced
   by the macros — canary triple, spec structs, module edge. The pin tests
   must stay green unchanged. Any divergence in what the macros emit is a
   test failure naming the field that moved.

`file`/`line` fields are left outside the pin: they change with the
swap and carry no contract.

## Compile-failure demonstrations (check 1, Goal 3)

The trybuild harness is itself a `#[validates]` unit test inside the
library (`lid-rs/src/lid_rs_macros/mod.rs`), so its edge links into the registry
per README [§5.2](https://bradvoth.github.io/lid-rs/spec/registry.html); only the
fixture files live under `lid-rs/tests/ui/`:

- **fail** (7): citing a path that doesn't resolve; citing a type that isn't
  a `Spec`; empty citation list; generic-argument path; deriving `Spec` on a
  non-unit struct; citing a `#[validates]`-cited `async fn`
  (`async_validates.rs`); giving an argument to a pin (`pin_with_args.rs`).
- **pass** (8): a fn citing a real spec through a `use` rename (the case grep
  cannot handle and the compiler must); `#[validates]` coexisting with
  `#[test]`; a struct and an enum carrying `#[implements]`; a method carrying
  it inside an impl block; `implements_module!` tracing; `#[spec("…")]` alias
  emission; a `#[deprecated]` spec whose definition site stays warning-free; a
  `#[flow]` fn and a `#[leaf]` fn compiling unchanged (`pins.rs`) — the
  fixture's `main` calls both and asserts their answers, since a pass fixture
  is run as well as compiled, and "unchanged" is observable only as behaviour.

A fail fixture's `.stderr` is where the refusal messages above are pinned: the
claim is that compilation stops, and the recorded diagnostic is what makes the
sentence and the span it underlines observable.

A second, dedicated harness (`an_async_implements_span_is_entered_only_while_polled_or_dropped`,
"Validation" below) runs eight further fixtures under their own directory,
`lid-rs/tests/ui/async/pass/`, none reached by the harness above: an
`#[implements]`-cited `async fn` compiling and running once through a local
`block_on` (`async_implements.rs`, moved out of **fail** by this change); two
async fns polled so one is suspended while the other's own citation opens a
further span, asserting parentage (`interleaved.rs`); an async citation
driven to a normal return and to a panic, asserting `lid.outcome` present and
absent (`outcome.rs`); an async citation whose body coerces an early return
and a tail expression to a declared `Box<dyn Error>` (`coercion.rs`); an
async citation returning `impl Display` (`impl_display.rs`); an `async fn ...
-> !`, defined and never called (`never_return.rs`); an `async fn` whose
return type is a local `macro_rules!` type macro expanding to
`impl std::fmt::Display` (`macro_impl_return.rs`); an async citation
converting through `?` and `From` (`question_mark.rs`).

## Shape

The citation path is described by the behaviour above rather than by row; these
are the items the async refusal, the async dispatch, and the pins are made of.

| Item | Role |
|---|---|
| `refuse_async` | Leaf, in `expand.rs`. Refuses `#[validates]` on an `async fn`; answers `Ok(())` otherwise, including every `#[implements]` citation, async or not (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"). |
| `cite_fn(f: ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<TokenStream>` | The cited-fn expansion, answering a `Result` so that `refuse_async`'s error reaches `citation`'s `?` instead of being swallowed at a wrapping that has already happened. |
| `observed` | Dispatcher, in `expand.rs`. Routes a cited fn's body to `async_span_around`, `span_around` or `capture_around`, over the verb and whether the signature is `async` (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"). |
| `async_span_around` | Leaf, in `expand.rs`. Wraps an async citing fn's body in `async move { .. }`, instrumented with the same span `span_around` opens for a sync one (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"). |
| `fake_return_edge` | Leaf, in `expand.rs`. Answers the typed return-type ascription edge when the citing fn's written return type names no `impl` and contains no `!`, and nothing otherwise (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"). |
| `unascribable` | Leaf, in `expand.rs`. Whether a return type names `impl` or contains `!` anywhere in its own tokens (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"). |
| `never` | Leaf, in `lid-rs/src/lib.rs`'s `__private` module. Panics unconditionally; never reached, since every call to it sits behind `if false` (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"). |
| `passthrough_pin(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream>` | Leaf, in `expand.rs`. The whole expansion of both pins: the arguments' error when `args` is non-empty, the item's tokens unchanged otherwise. |
| `flow`, `leaf` | The two exported `#[proc_macro_attribute]` entry points in `lib.rs`, each the four-line wrapper over `passthrough_pin` that every macro in this crate is over its expansion. |

## What lands by hand

`lid-rs-macros` is a proc-macro crate, so a phase of this slice executes this
slice's own code at every `cargo check`, with the session's privileges. The
phase policy refuses a compile-time slice until the human has committed an
acceptance file beside its LLD — here `lid-rs-macros/src/compile-time-accepted`,
the crate-root form of the `lid-rs-macros/src/claim/compile-time-accepted` the
claim slice carries (README
[§12](https://bradvoth.github.io/lid-rs/spec/limits.html)). It is a human
commit, never an agent's write; that is the whole of its value.

The trybuild fixtures are the second hand commit, and it precedes Phase 5:
`fail/async_implements.rs` and `fail/pin_with_args.rs` with their `.stderr`
files, and `pass/pins.rs`. The harness globs its two directories, so a citation
whose fixtures are not yet on disk is a vacuous green and Phase 5 could not show
red.

The three new claims are validated by the harness test that already exists,
`malformed_citations_fail_to_compile` in `lid-rs/src/lid_rs_macros/mod.rs`,
whose citation list Phase 5 extends with `AsyncCitationsFailToCompile`,
`PinsRefuseArguments` and `PinsExpandToTheirItemUnchanged`. One `TestCases`
over the two globs is the whole proof for these three; a second harness over
the same two globs would compile every fixture twice and prove nothing the
first did not. The 2026-09-25 async amendment adds a second, dedicated
harness for its own five new claims, over a separate `tests/ui/async/`
directory this glob does not reach ("Amendment 2026-09-25 (async)",
"Validation", below) — the two harnesses are complementary, not competing
proofs of the same fixtures.

A third hand commit belongs to this change and precedes its Phase 7: the two
doc-link bugs the respan measurement surfaces are in
`lid-rs/src/validate/mod.rs` (the three `Capture::record`/`Capture::enter`/
`Capture::exit` links) and `cargo-lid-rs/src/lld_review/mod.rs` (the
ambiguous `` [`matches`] ``) — both outside this slice and outside its
companion's write scope, since companion writes here stop at
`lid-rs/src/lib.rs` (below) and these two files belong to the `validate` and
`lld_review` slices. The respan is what makes the gate's doc step see them
for the first time; every commit on main must build and pass on its own, so
both fixes land as their own hand commits, in their owning slices, before
this change's Phase 7 respans `doc_attrs` — not bundled into it, and not
left for after.

## What Phase 3 writes in the companion

The companion's Phase 3 and 4 rows admit `lid-rs/src/lib.rs`
(`cargo-lid-rs/src/phase/policy.rs`, the companion table); Phases 5 and 7 do
not. So two things are Phase 3's writes there, not hand commits: the re-export
`pub use ::lid_rs_macros::{flow, leaf};` beside the citation macros' re-export,
and three `macro_edge!` lines in the block that carries this slice's
implementation edges — `AsyncCitationsFailToCompile` naming
`"lid_rs_macros::expand"`, and `PinsExpandToTheirItemUnchanged` and
`PinsRefuseArguments` each naming `"lid_rs_macros::expand"`, the module whose
`passthrough_pin` and `refuse_async` are the implementers. A claim whose edge is
written later than Phase 4 fails check 10 at Phase 7 on a file that phase may
not open. The 2026-09-25 async amendment repeats this pattern for five
further claims (`AsyncImplementsCitationsCompile`,
`AsyncReturnValuesCoerceToTheDeclaredType`,
`AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped`,
`AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns`,
`AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics`), each naming
`"lid_rs_macros::expand"` too, added by that amendment's own Phase 3, not
this bootstrap's ("Amendment 2026-09-25 (async)", "Per-phase sequence",
below).

## Sequence: pin, then red, then wire

A `todo!()` reachable from a citation's expansion panics every citation in the
workspace, and Phase 3's own `cargo check` stops on the first. And an
unreached function cannot wait either: `expand` is a private module, so a
`refuse_async` nothing calls is dead code, and the lint that denies warnings
refuses the skeleton before the check runs. So `refuse_async` is the one
layer-0 item whose skeleton is not `todo!()`: Phase 3 wires it into `cite_fn`
as that function's first act — `cite_fn` answering `syn::Result` and
`citation` propagating with `?` — with a body that answers `Ok(())` and
refuses nothing, a wrong answer the fail fixture observes. `flow` and `leaf`
are wired to `passthrough_pin` from the start with the ordinary `todo!()`,
because nothing in the workspace carries a pin until the fixtures do.

Phase 5 is then red without a hand swap: `fail/async_implements.rs` compiles
under a refusal that refuses nothing, which the harness reports as a
compile-fail fixture that did not fail; `pass/pins.rs` and
`fail/pin_with_args.rs` reach the `todo!()` in `passthrough_pin` and fail on
the panic rather than on the pinned `.stderr`.

Phase 7 implements the three leaves; `refuse_async`'s body is the refusal
spanned on `sig.asyncness`, and nothing else changes shape. `expand.rs` is
this slice's own row at every phase.

This change adds a fourth sequence, independent of the three above:
`doc_attrs`'s span source is a leaf correction, not a new skeleton, so
Phase 3 changes nothing about it. Phase 5's new fixture test
(`AppendedDocLinesStayCheckedForBrokenLinks`, "Validating the fix" above) is
already red against today's `parse_quote!`-spanned implementation, with no
`todo!()` to arrange first. Phase 7 turns it green with the one change
described in "Doc-line spans" — threading the decorated item's identifier
into `doc_attrs` and building its attributes with `quote_spanned!` in place
of `parse_quote!`. Nothing else in this file changes shape.

## Burn-down 3.5c: the six free claims join the controlled language

**Amendment 2026-09-23, burn-down step 3.5c.** This slice's first six
claims — `DerivedSpecsCarryTheirDefinitionPath`, `DerivedSpecsRegisterIntoSpecs`,
`ImplementsCitationsRegisterEdges`, `ValidatesCitationsRegisterEdges`,
`ModuleCitationsTraceByContainment` and `MalformedCitationsFailToCompile`
(`lid-rs/src/lid_rs_macros/spec.rs:45,51,58,65,71,78`) — predate check 13's
controlled-claim-language derive (README
[§3.5](https://bradvoth.github.io/lid-rs/spec/mapping.html)) and carry
`#[lid(free)]` for the same reason burn-down 3.5 already gave the graph
slice's first six and the registry slice's three: their trigger clauses are
plain prose, no intra-doc link. This amendment restates all six in that
language and drops `#[lid(free)]` from each, the same wording-only move
`lid-rs/src/graph/lld.md` ("Burn-down 3.5: the six free claims join the
controlled language") and `lid-rs/src/registry/lld.md` ("Burn-down 3.5: the
three free claims join the controlled language") already made for their own
slices. **Wording only**: no struct is renamed, no alias, no new validator,
and no red set — the six `#[implements]` edges (hand-authored, since
`lid-rs-macros` is a proc-macro crate that links into no binary and cannot
carry a citation itself), `lid-rs/src/lib.rs:91-96`, and their `#[validates]`
counterparts in `lid-rs/src/lid_rs_macros/mod.rs` (`:30`, `:43`, `:65`,
`:80`, `:100`, `:117-122`), are unchanged, so nothing already proven red or
green moves.

**These are the last `#[lid(free)]` structs in `lid-rs`.** Verified by
`grep -rn '#\[lid(free)\]' lid-rs/src`: every remaining hit outside this
file is prose (a doc comment, an LLD, a table cell) or the string literal
`lid_rs_macros/mod.rs` builds for the doc-link fixture package it compiles
out-of-tree — never another `#[derive(Spec)] #[lid(free)]` struct under
`lid-rs/src`. `lid-rs-macros/src/claim/lld.md` ("Burn-down 3.5: `free_in`
gives the enumeration claim a witness that outlives the ramp") already
depended on this fact and paid for it ahead of time: `free()`'s own
free-claim witness test, `free_enumerates_the_marked_claims`
(`lid-rs/src/claim/mod.rs`), pointed at
`DerivedSpecsCarryTheirDefinitionPath` as its live-registry example until
that slice's own gated commit (`fcc0572`) replaced the assertion with
`free_in` exercised over a hand-built fixture slice instead — precisely so
this amendment would not need a live free claim left in `lid-rs` to keep
that test non-vacuous. Confirmed again here, after gating: no test anywhere
in the workspace names any of these six structs as a free witness (`grep`
over `lid-rs/src/claim/mod.rs` and the workspace finds none); the only
remaining references are the hand-authored edges and validators above and
this file's own claims.

**The six replacement sentences**, each keeping the struct name and doc
position it has today, ready for Phase 2 to paste over the current doc
comment (and nothing else) on each struct:

- `DerivedSpecsCarryTheirDefinitionPath`:
  > When a unit struct derives [`Spec`](derive@crate::Spec), its `NAME`
  > shall be the definition-site module path joined with the struct
  > identifier.
- `DerivedSpecsRegisterIntoSpecs`:
  > When a unit struct derives [`Spec`](derive@crate::Spec),
  > `` [`SPECS`](crate::SPECS) `` shall carry a `SpecMeta` registration for it.
- `ImplementsCitationsRegisterEdges`:
  > When an item carries [`implements`](crate::implements),
  > `` [`IMPLEMENTATIONS`](crate::IMPLEMENTATIONS) `` shall carry one edge per
  > cited spec, keyed by the cited spec's `NAME` and naming the citing item.
- `ValidatesCitationsRegisterEdges`:
  > When a test fn carries [`validates`](crate::validates),
  > `` [`VALIDATIONS`](crate::VALIDATIONS) `` shall carry one edge per cited
  > spec, keyed by the cited spec's `NAME` and naming the citing test.
- `ModuleCitationsTraceByContainment`:
  > When [`implements_module`](crate::implements_module) is invoked inside a
  > module, the registered edge's item shall be the enclosing module path.
- `MalformedCitationsFailToCompile`:
  > When one of [`Spec`](derive@crate::Spec), [`implements`](crate::implements),
  > or [`validates`](crate::validates) receives malformed input — an
  > unresolvable path, a type that does not implement `Spec`, an empty
  > citation list, a generic path, or a derive target that is not a unit
  > struct — compilation shall fail.

**The double-backtick wrapping around three of the links above is this
document's own, not the pasted claim's.** This LLD is included at
`lid_rs_macros`'s own crate-root module doc (`lid-rs-macros/src/lib.rs:1`),
where `crate::SPECS`, `crate::IMPLEMENTATIONS` and `crate::VALIDATIONS` name
nothing — those statics live in the companion, `lid-rs`, not in this
crate — so the blockquote wraps each in a code span to keep it inert here
(`RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -p
lid-rs-macros --no-deps --document-private-items` confirmed: without the
wrapping, all three fail to resolve, `error: unresolved link to
crate::SPECS` and its two siblings, naming `lid_rs_macros` as the module
that lacks the item). `Spec`, `implements`, `validates` and
`implements_module` need no such wrapping: each is a macro `lid-rs-macros`
itself exports (`lid-rs-macros/src/lib.rs`'s `derive_spec`, `implements`,
`validates`, `implements_module`), only re-exported by `lid-rs`, so
`crate::Spec` and its siblings resolve correctly in *both* crates' docs
without change — confirmed by the same `cargo doc` run reporting no error
against them. Phase 2 pastes each sentence, as the doc comment of its
existing struct, with the wrapping double backticks removed from around the
three registry-static links, at which point they are real links and resolve
inside `lid-rs/src/lid_rs_macros/spec.rs`, exactly as every other claim in
that file already does.

**Why these links and not others.** Check 13 requires the trigger clause to
carry an intra-doc link to a vocabulary type; the response clause needs one
only for a shape verb (`return`/`reject`/`emit`/`log`), and every verb these
six use — `be`, `carry`, `fail` — is behaviour-only (`lid-rs-macros/lexicon.toml`'s
`signature = "*"`), so none forces an object link. Each trigger links
whichever macro the sentence is actually about, as `lid-rs` re-exports it —
the same idiom the module doc above already uses for the async and pin
claims' triggers: the first two link the `Spec` derive, disambiguated
`derive@crate::Spec` because `crate::Spec` also names the trait of the same
name (`lid-rs/src/claim/spec.rs`'s own claims about the derive use the
identical disambiguator); the third and fourth link `implements` and
`validates` respectively, the attributes each claim is actually about; the
fifth links `implements_module`, the function-like macro that is its whole
subject. The sixth keeps the closed list of five malformations in one
claim, unsplit, and links all three macros the list's five items belong to
— `Spec` first, so it is the trigger, then `implements` and `validates` in
the subject that follows the clause's first comma (the subject is
unconstrained text, per `lid-rs-macros/src/claim/lld.md`, "The pattern, from
the opener": everything between the clause and the modal, including the
list's own remaining commas). This is not a new accounting of the five
malformations: the module doc above already treats "a citation is
malformed" as spanning both the attribute macros and the derive (`Spec` is
one of "the eight macros" this document's own opening table calls citation
macros), so linking all three where the free version named none keeps the
same scope, not a narrower or wider one.

`appear`, `register`, `be registered`, `pass` and `yield` are not verbs in
the base lexicon (`lid-rs-macros/lexicon.toml` — `return`, `reject`, `emit`,
`log`, `retain`, `equal`, `be`, `fail`, `stop`, `refuse`, `end`, `run`,
`carry`, `name`, `report`, `print`), so the three registration claims
(`DerivedSpecsRegisterIntoSpecs`, `ImplementsCitationsRegisterEdges`,
`ValidatesCitationsRegisterEdges`) are restated with `carry`, the lexicon's
"hold the named part or value, so a reader of the result finds it there" —
each claim's grammatical subject moves to the registry static itself
(`SPECS`/`IMPLEMENTATIONS`/`VALIDATIONS`), the same subject-is-the-holder
idiom `lid-rs/src/graph/lld.md`'s own restated claims already settled on for
`CoveredGraphsPassTheGraphCheck`'s "shall not fail" and
`lid-rs/src/registry/lld.md`'s `LinkedRegistrationsAreEnumerable`'s "shall
carry". `MalformedCitationsFailToCompile` and `ModuleCitationsTraceByContainment`
already used lexicon verbs (`fail`, `be`) unamended, so only their triggers
gain links.

**Verified before writing this document**: each sentence was pasted over
its struct's doc comment with `#[lid(free)]` deleted, and, in order:
`cargo check -q -p lid-rs --all-targets` exited 0 with no output;
`RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -q -p lid-rs
--no-deps --document-private-items` exited 0 with no output; the same `cargo
doc` invocation for `-p lid-rs-macros` exited 0 with no output;
`cargo clippy -q --all-targets -- -D warnings` exited 0; `cargo run -q -p
cargo-lid-rs -- lld-check --slice lid-rs-macros` exited 0 with no output;
`cargo test -q --doc -p lid-rs-macros` passed. `cargo test --lib -p lid-rs
lid_rs_macros` passed all 7 tests in that module, including
`malformed_citations_fail_to_compile` (the trybuild harness) and the four
edge-registration validators, confirming each restated sentence is still
true of what its existing validator asserts: `derived_specs_carry_their_definition_path`
checks `Spec::NAME` equals the definition-site module path joined with the
identifier; `derived_specs_register_into_specs` checks `SPECS` contains a
registration for each of nine named specs; `implements_citations_register_edges`
and `validates_citations_register_edges` each check `has_edge` on
`IMPLEMENTATIONS`/`VALIDATIONS` for specific spec/item pairs;
`module_citations_trace_by_containment` checks an edge whose item is the
enclosing module's own path; `malformed_citations_fail_to_compile` runs the
`tests/ui/fail` and `tests/ui/pass` trybuild fixtures, which already cover
an unresolvable path, a non-`Spec` type, an empty list, a generic path, and
a non-unit-struct derive target. `lid-rs/src/lid_rs_macros/spec.rs` was then
restored with `git checkout --`. Phase 2 is expected to reproduce this, not
merely copy it — a link target renamed between this writing and Phase 2
would otherwise ship broken.

**The module doc's own closing sentence is now wrong and Phase 2 must fix it
too.** `lid-rs/src/lid_rs_macros/spec.rs`'s module doc ends: "The three new
claims are written in the controlled language and carry no `#[lid(free)]`
mark; the six earlier claims keep theirs, since rewording them is the
slice's own burn-down and not this change's." — true only before this
amendment. Once it lands, all nine are held and none is free, so Phase 2
replaces that sentence with:

> All nine claims above are now written in the controlled language and
> carry no `#[lid(free)]` mark: the three claims above were written that way
> from the start, and the six earlier ones were reworded by burn-down 3.5c
> (`lid-rs-macros/src/lld.md`, "Burn-down 3.5c: the six free claims join the
> controlled language") — the last free marks `lid-rs` carried.

This is a doc-comment-only edit, landed the same way the six sentences
are — by the phase that derives claims (Phase 2) — since no code or test
changes in this burn-down step.

**Phases.** 1 (this amendment) → 2 (paste the six sentences and the module
doc's closing sentence above, drop `#[lid(free)]` from the six structs, run
`cargo lid-rs phase-check 2`) → 7 (gate and commit; no skeleton, no red set,
no leaves — nothing here changes a signature or a test).

## Amendment 2026-09-25 (async)

Burn-down 4.4 (span propagation across `.await`). The product-owner ruling
recorded as R-4.4: `#[implements]` on an `async fn` stops being refused; its expansion wraps the
async body's future with `tracing::Instrument` (`.instrument(span)`), written
by hand in this crate, never delegating to `#[tracing::instrument]` and never
adding a tracing feature or a new dependency. `#[validates]` on an `async fn`
stays refused: a validator is a `#[test]`, and a test cannot itself be
`async` without a runtime attribute this workspace does not add — the
diagnostic's wording changes to say exactly that (the Decisions row below,
"When the `#[validates]` message changes"), since "spans across `.await` are
not supported yet" stops being true of either verb once this change lands.
`lid_rs::spawn` and the root-keyed global capturing layer stay deferred where
`lid-rs/src/validate/lld.md` keeps them (Deferred 1's spawn half, Deferred
2); a validator drives async code with a hand-written, dependency-free,
single-threaded `block_on`, defined inside the fixture that needs one, never
exported.

### The design

Five items in `expand.rs` (two changed — `refuse_async`, `observed` — and
three new — `async_span_around`, `fake_return_edge`, `unascribable`), plus
one new `__private` item, `never`, in the companion. None of the five gains a
second decision alongside the one it already made, and none of them is ever
reached by a lib-resident `async fn`: the only place an `async fn` carrying
`#[implements]` exists anywhere in this workspace, before or after this
change, is a trybuild fixture ("Validation", below) — the skeleton
`async_span_around` gets at Phase 3 is a plain `todo!()`, exactly like every
other new leaf this slice has ever landed at that phase, and nothing about
this change asks a phase to call it directly or to add an async fn to a
`#[cfg(test)]` module inside the library (see the Decisions row "Where the
runtime proof lives"). `fake_return_edge` and `unascribable` are not
skeletoned at Phase 3 at all: unlike `async_span_around`, neither is written
in any form until Phase 7, where both land whole, together with
`async_span_around`'s own body (the Decisions row "Where `fake_return_edge`
and `unascribable` are written" states why, and "Per-phase sequence" below
carries the mechanics).

```rust,ignore
fn refuse_async(sig: &syn::Signature, verb: &Verb) -> syn::Result<()> {
    match (verb, sig.asyncness) {
        (Verb::Validates, Some(token)) => Err(syn::Error::new(
            token.span,
            "lid-rs: a validator is a `#[test]`, and a test cannot itself be \
             `async` — drive the body with a synchronous `block_on` instead",
        )),
        _ => Ok(()),
    }
}
```

`refuse_async` keeps its name and its one-decision shape (a match answering
`Err` or `Ok(())`, nothing else) — the condition widens from the `async`
keyword alone to the keyword *and* the verb, and the message changes with
it, in the same edit (the Decisions row states why both move together, at
Phase 3, rather than the message waiting for Phase 7). Its call site,
`cite_fn`, gains one argument at the one line that calls it
(`refuse_async(&f.sig, verb)?;`) and is otherwise unchanged.

```rust,ignore
fn observed(f: &ItemFn, paths: &[Path], verb: &Verb) -> Block {
    match (verb, f.sig.asyncness.is_some()) {
        (Verb::Implements, true) => async_span_around(&f.sig, paths, &f.block),
        (Verb::Implements, false) => span_around(&f.sig.ident, paths, &f.block),
        (Verb::Validates, _) => capture_around(paths, &f.block),
    }
}
```

`observed` keeps its signature and its one-match shape; the second arm of
today's two-arm match splits into two, both still a single call whose
arguments are paths and no-argument accessor chains (`f.sig.asyncness.is_some()`)
or the signature itself — the same shape F1 through F6 already read as
flow, now over three arms instead of two. `async_span_around` takes the
whole `&syn::Signature`, not just its `Ident`, because it needs the
declared return type as well as the name (below).

```rust,ignore
fn async_span_around(sig: &syn::Signature, paths: &[Path], body: &Block) -> Block {
    let name = sig.ident.to_string();
    let fake_return_edge = fake_return_edge(&sig.output);
    parse_quote! {{
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
        );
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
    }}
}
```

`async_span_around` is a new leaf beside `span_around` and `capture_around`,
built the same way: one `parse_quote!` block, no decision structure of its
own (its one call to `fake_return_edge` supplies a token stream, the same
role `paths`/`body` already play as arguments, not a branch), the same
`target`/`SPAN_LEVEL`/`lid.claims`/`lid.outcome` wire contract `span_around`
already opens (README §6.4; `validate/lld.md`'s wire-contract table,
unchanged by this amendment). The differences from `span_around` are exactly
what async needs and nothing else: the citing fn's own `async fn` signature
is untouched (`refuse_async` no longer objects, and nothing here rewrites the
signature or its `asyncness`), so the fn's own body is still a future — this
block is that future's tail expression, `await`ing an inner future built
from `#body` wrapped in `async move` and `.instrument()`ed with a clone of
the same span. `Returned::of` moves *inside* the `async move` block rather
than staying a local of the outer (synchronous) block `span_around` uses,
because the outer block here is not the future — the inner one is, and the
guard has to live and drop with it. Calling `Instrument::instrument` as
`Trait::method(value, arg)` rather than `value.instrument(arg)` needs no
`use tracing::Instrument;` at the expansion site, matching every other call
in this file's own macro-hygiene convention (fully qualified, nothing
relying on an import the citing crate did not write).

**The fake return edge** is one decision with two outcomes (the Decisions row
"The return-type ascription is one decision with two outcomes" states why a
two-outcome match and not a three-arm one). Wrapping `#body` in
`async move { .. }` lets Rust infer the block's output from its own tail
expression and early `return`s, discarding the citing fn's declared return
type. A citing fn that coerces an early return (`return Box::new(concrete)`
where the
signature promises `Box<dyn Trait>`) or converts through `?`/`From` needs
that declared type back before either type-checks. `fake_return_edge`
emits a typed edge for a written return type whose tokens name no `impl`
anywhere and contain no `!` token — one `never`'s own turbofish can name —
and nothing otherwise: no `->`, or a type unascribable in that turbofish,
needs no edge and gets none.

```rust,ignore
fn fake_return_edge(output: &syn::ReturnType) -> proc_macro2::TokenStream {
    match output {
        syn::ReturnType::Type(_, ty) if !unascribable(ty) => quote! {
            if false {
                return ::lid_rs::__private::never::<#ty>();
            }
        },
        syn::ReturnType::Type(..) | syn::ReturnType::Default => proc_macro2::TokenStream::new(),
    }
}

fn unascribable(ty: &syn::Type) -> bool {
    let text = ty.to_token_stream().to_string();
    text.split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| word == "impl") || text.contains('!')
}
```

`fake_return_edge` invokes `quote!` to build its typed-edge answer, which
fails F6 (a macro outside `allow_macros = ["todo", "unimplemented"]`)
regardless of its match's own shape: it is a leaf, not a dispatcher — the
same reason `span_around`, `capture_around` and `async_span_around` are each
a leaf in the table below despite each also being one `parse_quote!` block
built over a match or plain arguments, and unlike `observed`, nothing here
routes to a further leaf that does the constructing. Its one `match` is two
arms — the typed edge, or nothing — and neither is a wildcard: the second arm
names `syn::ReturnType::Type(..) | syn::ReturnType::Default` explicitly, the
same exhaustive-without-a-catch-all shape `plain_enum` already uses
(`expand.rs:158-166`) for the two-variant `Data` match it accepts. Two arms
sit under the workspace's `dispatch_arms = 3` threshold, raising no rule-A
finding. Read against
`lid-rs-shape/src/rule.rs`: each arm's body is a single call (`quote!{..}`, a
macro invocation, or
`TokenStream::new()`), which is what F2 admits of a decision structure's
arms; the match's scrutinee is the plain path `output` (F3); neither arm
holds a closure or a non-arm block (F4); no bare literal appears outside the
macro's own opaque token stream, which no F-rule parses into (F5); F6 alone,
on the `quote!` invocation, is what disqualifies the body from flow.
`unascribable` is a branch-free leaf: no `match`/`if` of its own, so
`dispatch_arity` reads 0 from it regardless of rule A's threshold. Its body
is two statements, not one call expression: a `let text = ..` binding whose
init is an admitted method-call chain, and a tail `||` expression. `is_call`
(`lid-rs-shape/src/rule.rs:47-52`) admits only a call, a method call, or a
macro invocation, and the tail is none of those, so `fails_f1` reads it as a
statement that is neither an admitted call nor a decision structure, making
`unascribable` a leaf under F1. F3 is never reached for it: `arguments_of`
(`rule.rs:188-196`) answers no arguments at all for a binary expression, so
the closures `.split` and `.any` each take are never read as an argument
`is_admitted_argument` is asked about. F4 reads the body's own top-level
statements for a closure or a non-arm block, a narrower question this body
never reaches either, because neither statement is a closure held locally.
The verdict (leaf) and every shape count stay the same. It renders the type's tokens to
a string once and asks two questions of that one string: whether any
identifier-like word equals `impl`, splitting on any character that is
neither alphanumeric nor `_`, and whether the string contains a `!` at all.
It holds no `syn::Type` match, so no wildcard arm is refused by
`wildcard_enum_match_arm`, and no `visit-mut` feature is needed (tenet 3 is
not engaged). `impl` is a keyword, so no ordinary identifier collides with
it; a raw identifier `r#impl` would split to the word `impl` too, which only
omits the edge where one could have been added — harmless, since a type
actually named `impl` never needs the edge either (below). `never`, in
`lid-rs/src/lib.rs`'s `__private` module,
beside `linkme` and `tracing`, panics unconditionally; it is never called,
because every call sits behind `if false`:

```rust,ignore
pub fn never<T>() -> T {
    panic!("lid-rs: unreachable fake return edge")
}
```

**Why the edge is omitted for `()`, for a return type naming `impl`, and for
one containing `!`.** A citing fn with no `->` returns `()` unconditionally
on every exit, `return;` included — there is no concrete value to coerce and
no declared type a `return` could disagree with, so the edge protects
nothing there; omitting it for `ReturnType::Default` costs nothing, since a
body already destined for `()` never needed it. A return type naming `impl`
anywhere is omitted for an unrelated reason, answering the same second arm:
`never::<impl Trait>()` would name an opaque type outside the fn that
returns it, `E0562` — nested `impl` in a turbofish is not a position rustc
allows, so no edge could be written for that case at all. A return type
containing a `!` token is omitted for a third, still unrelated reason: the
never type itself, named `never::<!>()`, is `E0658` ("the `!` type is
experimental") in that position; a type-macro invocation, `t!()`, carries a
literal `!` in its own syntax whether or not its unexpanded tokens spell
`impl` anywhere, and its expansion is invisible to a syntactic scan either
way, so `never::<t!()>()` risks the identical `E0562` `unascribable` exists
to avoid, unmeasurably, without ever seeing what the macro expands to.
`unascribable` and `ReturnType::Default` both reach the second arm's
pattern for three different reasons, not one shared cause.

**Measured outside the repo** (rustc 1.97.1, `rustc --edition {2021,2024}
--crate-type {lib,bin}`, files outside the workspace), the two falsifying
shapes and the coverage the design already had, side by side:

| Written return type, with the edge | Compiles |
|---|---|
| `Box<dyn std::error::Error>`, mixed early-return/tail coercion | fails, `E0308`, without the edge; clean with it |
| `Result<u8, MyError>`, `?` through a hand-written `From` | clean, with or without the edge |
| `impl std::fmt::Display` | clean with no edge; `E0562` if the edge were forced |
| `()`, empty body and an early bare `return;` | clean, with or without the edge |
| `!` (`async fn f() -> ! { loop {} }`, no edge) | clean; `E0658` if the edge were forced |
| `t!()` expanding to `impl std::fmt::Display` (no edge) | clean, both editions; `E0562` if the edge were forced |
| `&str` (elided), `&'a str`, `Self`, `Option<&String>`, with the edge | clean |

So a written return type naming `impl` or containing `!`, together with a
body that needs coercion, is the one shape `AsyncImplementsCitationsCompile`
and `AsyncReturnValuesCoerceToTheDeclaredType` do not cover (`### Claims`,
below; `### Deferred` item 4).

**Measured again**, this time as a genuine `#[proc_macro_attribute]` rather
than a hand simulation: a small proc-macro crate, outside the workspace,
carries the real `fake_return_edge` and `unascribable` bodies verbatim,
compiled with the root `Cargo.toml`'s whole `[workspace.lints]` table copied
in as this crate's own `[lints]`. `cargo clippy --all-targets -- -D warnings`
exited clean on that crate — compiled outside the workspace with the
workspace's `[workspace.lints]` table copied in — with no `#[allow]`
anywhere; four unit tests parse a `Box<dyn std::error::Error>`, an
`impl std::fmt::Display`, a `!`, and a `t!()` return type directly and assert
`fake_return_edge` answers a non-empty edge for the first and an empty one
for the other three, all passing. A second, downstream crate applies the
real attribute to four fixture fns and compiles clean under the same
`-D warnings`, in both edition 2021 and edition 2024 (its `Cargo.toml`'s
`edition` field toggled and the same command re-run): a mixed
early-return/tail-coercion fn declared `-> Box<dyn std::error::Error>`, with
the edge present; a `-> impl std::fmt::Display` fn, with no edge at all; an
`async fn ... -> !`, defined but never called, with no edge; and an
`async fn ... -> t!()` whose macro expands to `impl std::fmt::Display`, with
no edge — the four shapes this residue-free design is built to cover, each
now measured through the macro itself rather than a stand-in for it. Removing
the `unascribable` predicate's `|| text.contains('!')` clause and re-running
the fixture crate fails both new fixtures: the never-typed one with `E0658`,
the type-macro one with `E0562`, each because the edge is wrongly forced —
the measured killer of the two mutants that delete or invert that clause
("Shape", below). This is the design; no limit is recorded for any of the
measurements above.

Registration (`edge_registration`) is unconditional in `cite_fn` today and
stays that way: an async citation registers its `IMPLEMENTATIONS` edge
exactly as a sync one does, so `ImplementsCitationsRegisterEdges` already
covers it without change — this amendment extends that claim's reach, it
does not add a sibling for it.

### Claims

`AsyncCitationsFailToCompile` narrows to the one verb it still describes.
Same struct, same name: Phase 2 changes only its doc comment, and the
`struct` line below stays byte-identical (the Decisions row "Whether
`AsyncCitationsFailToCompile` is renamed or narrowed in place" states why) —
a changed `struct` line would put `declares_struct` in the red set against a
validator that is already green, which is a rename's own failure mode and
not this claim's:

```rust,ignore
/// When [`validates`](macro@crate::validates) is written on an `async fn`,
/// compilation shall fail with one diagnostic spanned on the `async`
/// keyword.
#[derive(Spec)]
pub struct AsyncCitationsFailToCompile;
```

Five new claims, one per new fact the change makes true — none is the
dispatch's mirror image of another, so none substitutes for another:

```rust,ignore
/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// that compiles without it and returns no coerced value under a written
/// return type naming `impl` or containing `!`, compilation shall not fail.
#[derive(Spec)]
pub struct AsyncImplementsCitationsCompile;

/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// whose written return type names no `impl` and contains no `!` anywhere,
/// each value its body returns shall be coerced to that type as it would be
/// without the attribute.
#[derive(Spec)]
pub struct AsyncReturnValuesCoerceToTheDeclaredType;

/// When [`implements`](macro@crate::implements) is written on an `async fn`,
/// the `tracing::Span` it opens shall be entered only while that fn's
/// future is polled or dropped.
#[derive(Spec)]
pub struct AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped;

/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// whose future returns, the `tracing::Span` it opened shall carry an
/// outcome.
#[derive(Spec)]
pub struct AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns;

/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// whose future panics during a poll, the `tracing::Span` it opened shall
/// not carry an outcome.
#[derive(Spec)]
pub struct AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics;
```

`AsyncImplementsCitationsCompile` is the trybuild half, narrowed so the one
residue this change does not protect sits outside its own trigger rather
than merely outside what its text happens to speak to: a written return type
naming `impl` at any depth or containing a `!`, combined with a body whose
returns need coercion, loses the coercion the fake return edge would
otherwise have supplied — never valid for an opaque `impl` return or the
never type themselves, since every return of a bare `impl Trait` fn must
already share one concrete type and a `-> !` fn never returns at all, but
reachable through, e.g., `-> Result<impl Display, Box<dyn Error>>` with a
coerced `Err`, and failing the same way, `E0308`, a compile error rather than
a silent runtime difference (`### Deferred` item 4). The trigger's own
disjunction — a body returning no coerced value, or a return type naming no
`impl` and containing no `!` — is false exactly there and true for every
fixture this change ships, so the residue falls outside the claim by construction,
not by omission ("Not in this change" and `### Deferred` record it).
`AsyncReturnValuesCoerceToTheDeclaredType` is the ascription half: it is what
`fake_return_edge`'s typed-edge arm exists to make true, over the fn bodies
its own trigger admits (a written return type naming no `impl` and
containing no `!`), and it is exactly the shape measured failing without the
edge (below) — falsified by a coercion the wrapped block's own
tail-and-early-return inference would get wrong absent the edge.
`AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped` is the runtime half,
and it is the claim the dispatch itself stands or falls on: were `observed`'s
new arm to route an async fn through `span_around` instead — a naive port of
`span_around`'s guard-held-inline pattern onto a future, which the superseded
Decisions row below describes and this amendment does not build — the guard
would enter once and stay entered across every `.await`, so a span opened by
a second, independently-polled future while the first is suspended would
nest under the first's span instead of its own, falsifying this claim
directly; that is exactly what the interleaved-futures fixture (below) is
built to observe. "Or dropped" is in the response, and not just "polled",
because `Instrumented`'s `PinnedDrop` re-enters the span to drop the inner
future even when the outer future is dropped mid-poll, never reaching
`Ready` ("Validation" below, "Cancellation without a panic") — a claim
naming only "polled" would be false of that case, since the span is entered
there too, just not through a call to `poll`. `crate::validate::Span` is
deliberately not named here: it is the captured *record* of a span
(`lid-rs/src/validate/mod.rs`), not the `tracing::Span` a real invocation
enters, and it is not a `Noun` — naming it would be both the wrong type and
a subject this claim does not have.

`AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns` and
`AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics` are this slice's
own claims on `outcome.rs`'s two runtime facts, cited on the async harness
(below) in place of `crate::validate::spec`'s own two claims about
`Returned::drop` in general
(`TheReturnedGuardRecordsAnOutcomeWhenItsBodyReturns`,
`TheReturnedGuardRecordsNoOutcomeWhileItsBodyUnwinds`). Those two describe
`Returned` alone, dropped anywhere, sync or async; they say nothing about
where `async_span_around` places the guard relative to the polled future,
which is a decision this change makes and could get wrong — omitting
`Returned::of` from inside `async move { .. }` entirely, or dropping it
before the future is polled rather than while it runs, would falsify neither
of `Returned`'s own two claims (both stay true of the guard wherever it
lives) while breaking `outcome.rs` outright. A claim of this slice, not
`validate`'s, is what a hand regression in that placement answers to: moving
`Returned::of` is a structural edit to where a statement sits, not an
operator or literal `cargo-mutants` can flip, so no mutant reaches it —
`outcome.rs` is what actually guards against the placement regressing, not
check 12. Split into two, one per outcome, rather than one covering both: a
single sentence would need two trigger clauses under one comma-bounded
subject, which check 13's own boundary rule does not admit, and the
sync-path pair this mirrors is already two claims for the identical reason.

All five new claims are actor-only: the subject is read from the clause
before the sentence's first comma (`lid-rs-macros/src/claim/mod.rs:407, :489-495, :604-613`),
which in every one of the five is the trigger ("When
`implements` is written on an `async fn`...") and carries no non-operation
link, so none of the five binds a subject — the same shape
`AsyncCitationsFailToCompile` already has. `tracing::Span` stands in the
head of the third, fourth and fifth claims, after the clause's comma and
before the modal verb, and it is a plain code span, not a link; "that type"
in the second claim's response
names no path at all, so all four are inert to actor/subject/object
extraction. Verbs are `fail`
(negated, "shall not fail" — the same idiom `lid-rs-macros/src/lld.md`'s own
burn-down 3.5c note attributes to `lid-rs/src/graph/lld.md`'s
`CoveredGraphsPassTheGraphCheck`), `be` (passive, "shall be coerced" / "shall
be entered"), and `carry` ("shall carry an outcome" / "shall not carry an
outcome", the same verb `TheReturnedGuardRecordsAnOutcomeWhenItsBodyReturns`
already uses, negated the same way check 13 reads any negation — the word
"not" immediately before the verb), all three behaviour-only in
`lid-rs-macros/lexicon.toml` (`signature = "*"`), so no response clause needs
an object link.

### Citations

`refuse_async`, `async_span_around`, `fake_return_edge` and `unascribable`
are cited the way every item in this private module already is — one hand
edge per claim in `lid-rs/src/lib.rs`, naming `"lid_rs_macros::expand"` as
the implementer, module granularity, not per-function
(`AsyncCitationsFailToCompile`'s existing edge is unchanged;
`AsyncImplementsCitationsCompile`, `AsyncReturnValuesCoerceToTheDeclaredType`,
`AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped`,
`AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns` and
`AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics` each get a new
`macro_edge!` line beside it, all five landed at Phase 3 regardless of which
phase writes the fn body each names as implementer).

Check 12's plan for any mutant in `expand.rs`, this change included, is
`TestPlan::FullSuite`, not a set narrowed to this module's own validators:
`plan_for_mutant` (`cargo-lid-rs/src/mapping.rs:38-54`) matches a mutant to
tests by exact file-string equality between the mutant's file
(`lid-rs-macros/src/expand.rs`, where `cargo-mutants` actually mutates) and
an edge's recorded `file` (the `macro_edge!` call site's `file!()`, which is
`lid-rs/src/lib.rs`) — the two strings never match, so `specs_for_fn` and
`specs_in_file` both return empty and the function falls through to
`TestPlan::FullSuite` regardless of which claim a mutated item is cited for.
This was already true before this change of `refuse_async` and `observed`'s
existing mutants and stays true of every new item this change adds; nothing
about the async claims changes the mapping, only how many functions in this
file it applies to.

### Validation

**The runtime assertions live in a trybuild `pass` fixture's `main`, never
in the library.** `async_span_around` runs inside the proc macro, so its
`todo!()` fires at macro expansion; a lib-resident `#[cfg(test)]` async fn
citing it would stop `lid-rs`'s own lib test *target* from compiling the
moment Phase 3 lands the skeleton, which breaks the red check's own dump
(`cargo-lid-rs/src/phase/mod.rs:1679-1687, :2071-2077`, which runs with
`LID_DUMP=1` over that same target) and every per-edit clippy a phase agent's
hook runs afterward — for every phase of this change, not only this one. A
trybuild fixture is compiled as its own crate; its `todo!()` panic reddens
only the harness that runs it, for the right reason (the arm is
unimplemented), and `tests/ui` is outside the shape pass (`src/` only), so a
fixture's own driver code raises no shape count either. `lid_rs::validate::captured`
(`lid-rs/src/validate/mod.rs:119-150, :377`) and the public `Trace`/`Span`
fields are what a fixture's `main` asserts against — the same public seam
"Validating the fix" elsewhere in this document already uses for a
different reason (a real macro invocation, not a call to `expand.rs`'s
functions directly).

Eight fixtures, a new directory, a new dedicated harness. The first three
prove the dispatch and the span; the next four are the ascription's own
evidence, measured outside the repo before they were written (below);
`question_mark.rs` is a plain pass case:

- `lid-rs/tests/ui/async/pass/async_implements.rs` (moved from
  `lid-rs/tests/ui/fail/async_implements.rs`, `.stderr` deleted): the
  smoke fixture — `#[implements]` on an `async fn` compiles, and `main`
  drives it once through a local `block_on` and asserts nothing beyond "it
  returned". This alone is what `AsyncImplementsCitationsCompile` needs.
- `lid-rs/tests/ui/async/pass/interleaved.rs` (new): two `#[implements]`-cited
  async fns, A and B, and a `Yield` future that returns `Pending` exactly
  once — calling `cx.waker().wake_by_ref()` first — then `Ready(())`. `main`
  polls A once (suspending it at its yield), then polls B to completion
  before resuming A, all under one `lid_rs::validate::captured(|| { .. })`;
  B's own body opens a further instrumented call while A is still suspended.
  Asserted as `Trace` facts: A's and B's own spans exist and each carries its
  claim in `lid.claims`; the span B's own body opened has B's span as its
  `parent`, never A's — `ARecordedSpansParentIsTheSpanThatWasEntered` names
  the recording property this fixture relies on to read that fact from
  `Trace` at all, not a claim it validates, and is unchanged by extending it
  to the async path; A's own span's `parent` is
  not B's, and B's own span's `parent` is not A's (each `None` under
  `captured`, since nothing is entered before either citation runs) — the
  distinguishing fact a guard held across `.await` would falsify: under such
  a guard A's span would stay entered while A is suspended, so B's own span
  would nest under A's instead of standing on its own, exactly the failure
  `AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped` names. This is a parentage
  assertion, not an ordering one — `captured` records which span a new one
  nested under, not poll order, so nothing here asserts alternation. Its
  `block_on` bounds its own poll loop (a fixed limit), so a future that never
  wakes fails the fixture instead of hanging it.
- `lid-rs/tests/ui/async/pass/outcome.rs` (new), kept separate from the pair
  above so its own assertions are not read as depending on interleaving: one
  `#[implements]`-cited async fn driven to a normal return, a second driven
  to a panic from inside its `async move` block (caught with `captured`'s own
  `std::thread::Result`), asserting `lid.outcome` present on the first and
  absent on the second. `Returned`'s own documented behaviour
  (`TheReturnedGuardRecordsAnOutcomeWhenItsBodyReturns`,
  `TheReturnedGuardRecordsNoOutcomeWhileItsBodyUnwinds`,
  `lid-rs/src/validate/mod.rs:1328-1329`) already covers `Returned::drop`
  itself, sync or async; it says nothing about where `async_span_around`
  places `Returned::of` relative to the polled future, which is this
  fixture's own question, guarded by this slice's own pair instead
  (`AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns`,
  `AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics`, "Claims" above;
  the harness below cites both, not `crate::validate::spec`'s).
- `lid-rs/tests/ui/async/pass/coercion.rs` (new): an early
  `return Box::new(std::fmt::Error)` and a tail
  `Box::new(std::io::Error::other("x"))`, both in a fn declared
  `-> Box<dyn std::error::Error>`. Measured by
  compiling the wrapped block directly, without the fake return edge,
  outside this workspace: `E0308`, "expected `std::fmt::Error`, found
  `std::io::Error`", because the wrapped block infers its output from the
  first `return` it sees; with the edge present, the same fixture compiles
  clean under `cargo clippy --all-targets -- -D warnings`. This is what falsifies
  `AsyncReturnValuesCoerceToTheDeclaredType` were `fake_return_edge`'s typed
  arm ever skipped, and among the measured mutants ("Shape", below) it kills
  every one that wrongly withholds the edge here: `fake_return_edge`'s own
  whole-body replacement, its guard mutated to `false`, its guard's `!`
  deleted, and `unascribable`'s whole-body mutated to `true` and its
  `word == "impl"` inverted to `!=` — each answers "no edge" or "always
  unascribable" for a case that needs the edge.
- `lid-rs/tests/ui/async/pass/impl_display.rs` (new):
  `async fn ... -> impl std::fmt::Display`, whose body needs no coercion —
  an opaque return admits
  only one concrete type across every path, with or without the edge. Kills
  every measured mutant that wrongly forces the edge here: `fake_return_edge`'s
  guard mutated to `true`, and `unascribable`'s whole-body mutated to
  `false`, its top-level `||` mutated to `&&`, its split predicate's `&&`
  mutated to `||`, its split predicate's `!` deleted, and its split
  predicate's `c != '_'` inverted to `==` — each answers
  "ascribable" for a return type that names `impl`, forcing
  `never::<impl std::fmt::Display>()`, `E0562`, since a bare `impl Trait` is
  not a nameable type outside the fn that returns it.
- `lid-rs/tests/ui/async/pass/never_return.rs` (new): `async fn ... -> !`,
  defined but never called — the never type promises the fn does not
  return, so nothing can drive it to completion; naming it in the edge's own
  turbofish, `never::<!>()`, is `E0658` ("the `!` type is experimental" in
  that position), measured directly (`### The design`, above), so the macro
  must emit no edge here at all.
- `lid-rs/tests/ui/async/pass/macro_impl_return.rs` (new): `async fn ... ->
  t!()`, where a local `macro_rules! t { () => { impl std::fmt::Display }; }`
  expands the written return type to `impl Display` — invisible to
  `unascribable`'s word scan except as the literal `!` in `t!()`'s own
  invocation, which is what the bang scan reads instead. Naming it,
  `never::<t!()>()`, is the same `E0562` `impl_display.rs` measures, reached
  through a route the impl-word scan alone cannot see. Neither this fixture
  nor `never_return.rs` is the unique killer of a mutant `cargo mutants
  --list` names ("Shape", below): every operator mutant of `unascribable`'s
  two joined scans is killed by `impl_display.rs` or `coercion.rs`. Both are what
  removing `unascribable`'s own `|| text.contains('!')` clause fails against
  instead — measured directly, by deleting that clause in the spike's macro
  crate and re-running its fixture crate: `never_return`'s equivalent then
  fails `E0658` and `macro_impl_return`'s equivalent then fails `E0562`,
  each because the edge is wrongly forced once the bang scan is gone.
- `lid-rs/tests/ui/async/pass/question_mark.rs` (new): `?` through a
  hand-written `From<std::io::Error>` impl, in a fn declared
  `-> Result<u8, MyError>`. Measured the same way as `coercion.rs`: this
  shape compiles
  with no edge at all, because the wrapped block's own output type is
  inferred from the enclosing `async fn`'s declared return type either way,
  so no coercion is lost. Kept as a plain pass case, not a mutant-killing
  fixture: it demonstrates the change does not regress ordinary
  `?`-based error conversion, and its own outcome does not depend on which
  arm `fake_return_edge` takes.

The dedicated harness, `lid-rs/src/lid_rs_macros/mod.rs`'s own
`#[cfg(test)] mod tests`, beside the existing `malformed_citations_fail_to_compile`
and not folded into it (that harness's own glob, `tests/ui/pass/*.rs`, does
not reach the new directory, and nothing about it needs to):

```rust,ignore
#[test]
#[validates(
    crate::lid_rs_macros::spec::AsyncImplementsCitationsCompile,
    crate::lid_rs_macros::spec::AsyncReturnValuesCoerceToTheDeclaredType,
    crate::lid_rs_macros::spec::AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped,
    crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns,
    crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics,
)]
fn an_async_implements_span_is_entered_only_while_polled_or_dropped() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/async/pass/*.rs");
}
```

Named for `AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped` (check
14's "named for any one of them", `lid-rs-macros/src/claim/mod.rs:355-359`);
all five citations are this crate's own claims — no `crate::validate::spec`
citation appears here, since the hand regression `outcome.rs` guards against
is in `async_span_around`'s own placement of `Returned::of`, never in
`Returned` itself, and no mutant reaches it either way (above), and a
citation that were added anyway would put this eight-fixture trybuild
harness in the fallback plan of every future `validate` mutant too
(`specs_for_fn` and
`tests_validating`, `cargo-lid-rs/src/mapping.rs:68-91`), for no claim it is
needed to answer to. `malformed_citations_fail_to_compile`'s
own citation list and glob are untouched by this change:
`AsyncCitationsFailToCompile`'s existing citation there is discharged by the
new `fail/async_validates.rs` (below) exactly as it was by
`fail/async_implements.rs` before the move — same struct, same fixture role,
different file.

`lid-rs/tests/ui/fail/async_validates.rs` (new, with its `.stderr`) takes
over the refusal demonstration for `#[validates]` alone: the same
`mod spec { .. FixtureClaim .. }` shape,
`#[lid_rs::validates(spec::FixtureClaim)] async fn traced() {}`, **without**
`#[test]`: rustc's own builtin `test` attribute, not `validates`, is what is
gated on `--test`, which trybuild's `[[bin]]` compilation never passes — and
it expands before the attributes under it, removing the item it decorates
outside a test build. A `#[test]`-wrapped fixture would have its item
stripped before `validates` ever got to expand over it, showing nothing
about `validates`'s own refusal either way (the in-tree precedent:
`lid-rs/tests/ui/pass/validates_with_test.rs:1-11,25-34`,
`lid-rs/tests/ui/claim/fail/validator.rs:12-16`).

**Cancellation without a panic.** An executor that
drops a suspended (not-yet-`Ready`) future abandons it without ever setting
`std::thread::panicking()`. `Instrumented`'s `PinnedDrop` still enters the
span and drops the inner future either way (`tracing` 0.1.44's own vendored
`src/instrument.rs`), so `__lid_returned`'s `Drop` runs in both the
normal-completion case and this one, and `Returned::drop` cannot tell them
apart, because it reads only `panicking()`. A future dropped while `Pending`
therefore records `lid.outcome` as present, exactly as one that ran to
completion does. Fixing it needs a completion flag set at the guarded body's
own tail — which an early `return` or `?` skips, unless `#body` moves inside
a further inner `async` block whose own output type then needs the same
ascription `fake_return_edge` gives the outer one; the fake return edge does
make that ascription available, but adding a second wrapping layer and a
flag on `Returned` also touches the synchronous path and its own claims,
which is bigger than this amendment and not evidenced here. No validator in
this change is affected either way: every fixture above drives its futures
through `block_on` to completion (return or panic), never dropping one
mid-`Pending`. This is a recorded limit of the presence-only `lid.outcome`
scheme (`### Deferred`, item 3; README §12), not an open question for a
future change to resolve as it likes.

### Shape

`refuse_async`'s dispatch stays a 2-arm match (one specific pattern, one
wildcard), so `dispatch_arity` is unchanged at 2 — under the workspace's
`dispatch_arms = 3` (root `Cargo.toml`) either way, and it was already a
leaf under F3 before this change, not F5: its one non-wildcard arm answers
`Err(syn::Error::new(token.span, "…"))`, and
`syn::Error::new(token.span, "…")` is itself a call passed as `Err`'s own
argument — a call is none of
the forms F3 admits an argument to take (a path, a field access, a
reference, an accessor chain), so F3 disqualifies the body before F5 is ever
asked; the string literal nested one level inside that call is never
inspected by any rule, since no rule descends into a call found as another
call's own argument. So nothing about its rule-A exposure moves; only its
message text changes; the earlier "## Shape" table (`refuse_async` row) is
the one this document keeps in sync (above), not this prose. `observed`
gains a third arm but keeps every arm a single call over admitted arguments
(paths, and `f.sig.asyncness.is_some()`, a zero-argument method call on a
field-access chain — the same shape `spec.claim.object.is_empty()` was
already accepted under in `lid-rs/src/validate/lld.md`'s own no-object
amendment), so it stays flow under F1 through F6 and rule V never reaches it
either way (its return is `Block`, not a written `Result<..>`).
`async_span_around`, `fake_return_edge` and `unascribable` are all private
(module-private `fn`, no `pub`), so rule B's own first term, `shape.public`,
is false before its other two terms are asked for any of the three — the
same reason `closed_ok`/`closed_err` need no pin in
`lid-rs/src/validate/lld.md`'s own amendment. `never` is `pub`, but rule B's
scope is narrower than public alone: it fires only inside a slice's own
`mod.rs` (`lid-rs-shape/src/violations.rs`'s `rule_b`,
`slice_mods.contains(&shape.file)`), and `never` lives in
`lid-rs/src/lib.rs`, the crate root, which is not any one slice's module —
so rule B does not reach it either, on that ground rather than on
`shape.public`. Net effect on `lid-rs-macros/docs/intent/shape.md`'s
`lid-rs-macros` row (0 findings today) and `lid-rs/docs/intent/shape.md`'s
`lid-rs-macros` row (2 today, both pre-existing rule-A findings in
`lid-rs/src/lid_rs_macros/mod.rs`'s doc-link harness, unrelated to this
change): both stay at their current counts, on the classification above.
`Step::ShapeCounts` is re-read after Phase 7 to confirm this by measurement.

Check 12, corrected against the actual mapping ("Citations", above): every
mutant `cargo-mutants` finds in `expand.rs` gets `TestPlan::FullSuite`, run
as `cargo mutants … --test-workspace true`, not narrowed to
`cargo test --lib -p lid-rs` alone — a `FullSuite` plan runs the workspace's
whole test suite, `tests/ui` included. `observed`'s and
`async_span_around`'s whole-body `replace .. -> Block with Default::default()`
mutants are **unviable** — `syn::Block` has no `Default` impl (syn 2.0.119:
no such impl anywhere in `syn::gen` or `syn::stmt`), so the mutant does not
compile, and is not "killed" by any test. `never` itself is expected
unviable, not measured: no test can kill a mutant in a body no citation ever
calls, and its own type parameter needs no `T: Default` bound for
`cargo-mutants` to attempt one against.

Named per item, every other mutant predicted viable, with its killer, among
this change's items in `expand.rs` (`refuse_async`, `fake_return_edge` and
`unascribable`; `expand.rs` holds other functions too, `plain_enum` and
`doc_attrs` among them, each with mutants of its own this paragraph does not
name):
`refuse_async`'s whole-body `replace .. -> syn::Result<()> with Ok(Default::default())`,
and its non-wildcard arm's deletion (leaving only `_ => Ok(())`, still
exhaustive), both answer "refused nothing" for a case that must refuse —
both killed by `fail/async_validates.rs`, which stops compiling only if the
refusal fires. `fake_return_edge`'s and `unascribable`'s own eleven mutants
are listed by `cargo mutants --list` over the same function bodies compiled
outside the workspace, in the spike crate "The design" above measures them
in — a measurement, not a derivation, of what the tool itself finds: `cargo
mutants --list` inside that crate names 12 mutants total, 11 of them over
`fake_return_edge` and `unascribable` (the twelfth is the spike's own
stand-in dispatcher, not part of this change); a full `cargo mutants` run
against the spike's own four unit tests then caught all 11, none reported
unviable — a mutant `cargo-mutants` cannot even build is reported as such,
distinctly from a caught or a missed one, and none of these eleven was.
Mapped onto the two production fixtures that exercise the identical
predicate ("Validation", above): `fake_return_edge`'s guard
`!unascribable(ty)` mutated to `true` is killed by `impl_display.rs`:
forcing the typed-edge arm for a return type that names `impl` would try to
name the opaque type in `never`'s own turbofish, `E0562`. The same guard
mutated to `false`, and the `!` in it deleted outright, are both killed by
`coercion.rs`: either answers "no edge" for a case that needs one, `E0308`.
`fake_return_edge`'s own whole-body
`replace .. -> proc_macro2::TokenStream with Default::default()` mutant is
viable too — `proc_macro2::TokenStream: Default` exists — and is killed by
`coercion.rs` for the same reason. Under the two-named-variant match "The
design" above settles on, no arm-deletion mutant is possible in
`fake_return_edge` at all: deleting either arm leaves the other alone to
answer a non-exhaustive match, which fails to compile before `cargo-mutants`
can call it a mutant at all — where a wildcard second arm would instead have
made that same deletion viable, and would have needed a killer of its own
(the Decisions row "The return-type ascription is one decision with two
outcomes" states why the match is written this way). `unascribable`'s own
seven: its whole body mutated to `true` is killed by `coercion.rs` (every
return type now reads as unascribable, so `Box<dyn std::error::Error>`
wrongly loses the edge, `E0308`); mutated to `false` is killed by
`impl_display.rs` (nothing reads as unascribable, so `impl Display` wrongly
gets one, `E0562`); the top-level `||` mutated to `&&`, and the split
predicate's own `&&` mutated to `||`, are both killed by `impl_display.rs`,
each for the same `E0562` by a different route — the first requires both
scans to agree before answering unascribable, which `impl Display` (naming
`impl`, containing no `!`) fails; the second shatters every identifier into
single characters, so no word can ever equal `impl` again, which
`impl_display.rs` also falsifies. Deleting the `!` on `!c.is_alphanumeric()`
in the split predicate is killed by `impl_display.rs` too, for the identical
shattering reason. `c != '_'` inverted to `==` is killed by
`impl_display.rs` too: under the mutant the split breaks only on `_`, so
`impl std :: fmt :: Display` stays one word and no word equals `impl`. There
is no `!`, so the edge is emitted and the build fails with `E0562`, killed by
`impl_display.rs`. `word == "impl"` inverted to `!=` is killed by
`coercion.rs`: almost every type now reads as naming `impl` (any word other
than the literal string `"impl"` satisfies the mutated predicate), so
`Box<dyn std::error::Error>` wrongly loses the edge. `cite_fn`'s existing
whole-body `replace .. -> syn::Result<TokenStream> with Ok(Default::default())`
mutant — predating this change, not new to it — is **unviable**, not killed:
`cite_fn`'s own return is the citing fn's entire expanded item, body
included, not only its registration, so an empty expansion deletes the
citing fn itself from the compiled program; every such fn is called from
elsewhere in its own crate (that is what citing a function is for), so the
workspace fails to build before any harness runs, the same failure mode as
`observed`'s and `async_span_around`'s own unviable mutants above, not a
"killed by every citation" mechanism — no harness ever runs to do the
killing.

Thirteen viable mutants total (`refuse_async`'s two, `fake_return_edge`'s
four and `unascribable`'s seven), each with a killer named above; `never`'s
and `cite_fn`'s stay unviable, `observed`'s and `async_span_around`'s stay
unviable. `fake_return_edge` and `unascribable` do not exist in source until
Phase 7 ("The design", above; "Per-phase sequence", below), so `cargo
mutants --list --file lid-rs-macros/src/expand.rs` cannot see their mutants
at the Phase 3 exit check the way it already sees `refuse_async`'s,
`observed`'s, `async_span_around`'s and `cite_fn`'s; the full thirteen-mutant listing is first
obtainable at the Phase 7 seat's own READY stop, which is what corrects this
paragraph if the tool's own catalogue differs from what is predicted here.

A time estimate, stated with its method: not the most recent gate's own log
at the time this was first written, whose groups all ran under `TestPlan::Traced`
(a few lib unit tests each) — the wrong plan, since this change's mutants
carry `file!()` = `lid-rs/src/lib.rs` and always fall through to
`TestPlan::FullSuite` ("Citations", above). Two in-repo `FullSuite` rates,
instead: the 0.3.63 gate (a `lid-rs-macros` change) tested 6 mutants — 2
caught, 4 unviable — in 80 seconds; the three-role claim model's 4(b) gates
caught 7 mutants in 4–5 minutes, about 35–43 seconds per caught mutant.
Thirteen viable mutants at 35–45 seconds each is roughly 8–10 minutes, plus
a few seconds per unviable one (`never`'s, `cite_fn`'s, `observed`'s and
`async_span_around`'s) `cargo-mutants` still has to attempt and reject.

### Per-phase sequence

**1** (this amendment).

**2** (companion only, `lid-rs/src/lid_rs_macros/spec.rs`): narrow
`AsyncCitationsFailToCompile`'s doc comment to the one verb above; add
`AsyncImplementsCitationsCompile`, `AsyncReturnValuesCoerceToTheDeclaredType`,
`AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped`,
`AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns` and
`AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics`; replace the
module doc's count and its private-item list, and its closing sentence —
exact text under "Landing obligations", below, since Phase 2 derives claims,
not design reasoning. No forced edit is needed for `AsyncCitationsFailToCompile`'s
own citation in `mod.rs`: the struct name does not change, so the existing
`#[validates(.., AsyncCitationsFailToCompile, ..)]` line stays
byte-identical (the Decisions row "Whether `AsyncCitationsFailToCompile` is
renamed or narrowed in place" states why that is also the reason it is
narrowed and not renamed).

**Hand `cascade:` commit** (precedes Phase 3, per the Decisions row "Where
the hand commit lands"; not a phase, no check of its own — the in-tree
precedent is `lid-rs-macros/src/noun_assertion/lld.md`, "Hand `cascade:`
commit — fixture repair"): move `lid-rs/tests/ui/fail/async_implements.rs` to
`lid-rs/tests/ui/async/pass/async_implements.rs`, delete its `.stderr`,
rewrite its doc comment to say it now compiles, and give it a `main` (the
smoke assertion above); add `lid-rs/tests/ui/async/pass/interleaved.rs`,
`lid-rs/tests/ui/async/pass/outcome.rs`, `lid-rs/tests/ui/async/pass/coercion.rs`,
`lid-rs/tests/ui/async/pass/impl_display.rs`,
`lid-rs/tests/ui/async/pass/never_return.rs`,
`lid-rs/tests/ui/async/pass/macro_impl_return.rs` and
`lid-rs/tests/ui/async/pass/question_mark.rs` (all new, "Validation" above);
add `lid-rs/tests/ui/fail/async_validates.rs` (no `#[test]`) and pin its
`.stderr` against today's code — before Phase 3 runs, `refuse_async` still
answers the pre-amendment message for any async fn regardless of verb, so
that is what this first pin records. Nothing globs `tests/ui/async/` yet, so
none of the eight `async/pass/` fixtures is exercised until the new harness lands
at Phase 5; `fail/async_validates.rs` is exercised immediately by the
existing `malformed_citations_fail_to_compile` harness, still under the old
message. The check the orchestrator runs before this commit: the trybuild
harness over the pinned fixtures (`malformed_citations_fail_to_compile`,
confirming `fail/async_validates.rs`'s freshly pinned `.stderr` matches
today's code) and `cargo clippy --all-targets -- -D warnings`; no other
harness reaches the new `async/pass/` directory yet, so there is nothing
else to run red or green against.

**3** (own crate, `lid-rs-macros/src/expand.rs`, plus the companion's
`src/lib.rs`, both rows this phase already carries): widen `refuse_async`'s
condition to `(verb, sig.asyncness)` and change its message in the same edit
(the Decisions row states why together, here, rather than the message
waiting for Phase 7); thread `verb` through its one call site in `cite_fn`;
add `never` to the companion's `__private` module, in `lib.rs`, with its
FINAL body — a `panic!` naming it unreachable, not a `todo!()` — and a `///`
doc comment, because
`lib.rs` is outside every later phase's row for this change (the companion's
Phase 5 and 7 rows admit `tests/ui`, never `src/lib.rs` again), so nothing
after this phase can write it; it is behaviourally a skeleton anyway, since
every call to it sits behind `if false` and none is ever reached. Add
`async_span_around` as a Layer-0 skeleton, `let _ = (sig, paths, body);
todo!("async_span_around")`, carrying a `///` doc comment — the same form
as every other new leaf this
workspace has landed at Phase 3 (`cargo-lid-rs/src/conformance/lld.md:5526-5529,
:5638-5639`), a plain literal message with no `{:?}` formatting: this
workspace's `syn` has no `extra-traits` feature, so `syn::Signature`,
`Path` and `Block` implement neither `Debug` nor `PartialEq`, and a
bare `todo!()` alone would leave `sig`, `paths` and `body` unused, which
`unused_variables` under `-D warnings` turns into a compile error before
`cargo check` even finishes — breaking the orchestrator's own clippy before
the second hand commit, and blinding every per-edit clippy the Phase 5
seat's hook runs afterward, the same failure the Decisions row "Where
`fake_return_edge` and `unascribable` are written" already avoids for a
different function. Wire `observed`'s third arm to
it — safe as an ordinary `todo!()`, unlike `refuse_async`'s own bootstrap,
because it is reached only from an `async fn` carrying `#[implements]`, and
the only such citation anywhere in the tree is the one fixture the hand
commit just moved under `async/pass/`, not yet globbed by anything.
`fake_return_edge` and `unascribable` are not written here at all, in any
form — the Decisions row "Where `fake_return_edge` and `unascribable` are
written" states why they wait whole for Phase 7 rather than landing as
`todo!()` leaves beside `async_span_around`. Add the five `macro_edge!`
lines in `lid-rs/src/lib.rs` naming `"lid_rs_macros::expand"` for the five
new claims — module granularity means none needs a complete function behind
it yet; check 10 asks only that the edge itself is written by Phase 4.
`cargo check --all-targets` passes: no `async fn` exists anywhere in the
workspace's `*.rs` files outside `tests/ui` (measured by
`grep -rn 'async fn' --include='*.rs' . | grep -v /target/ | grep -v tests/ui`,
whose only hits anywhere in the workspace are doc comments
(`lid-rs-macros/src/expand.rs:241,244,248`,
`lid-rs/src/lid_rs_macros/spec.rs:10,24,27,82,85`) and one string literal in
a test fixture (`cargo-lid-rs/src/phase/policy.rs:2990`), none a compiled
item), so every existing `#[implements]`/`#[validates]` citation is sync and
never reaches the new arm; the one exception is the fixture the hand commit
just moved, not yet compiled by any harness. Exit check, run by the
orchestrator, not this phase's own agent (the Phase 3 seat has no shell, and
any correction here is a Phase 1 amendment, not a Phase 3 one; the Decisions
row "Check 12's plan is FullSuite, stated in advance" does not excuse
re-measuring): `cargo mutants --list --file lid-rs-macros/src/expand.rs`,
which at this point can only show `refuse_async`'s, `observed`'s,
`async_span_around`'s and `cite_fn`'s own mutants among this change's items — `fake_return_edge` and
`unascribable` do not exist in source yet, so their mutants are not listable
here, and the full thirteen-mutant listing waits for the Phase 7 seat's own
READY stop (below); correct "Shape" above if the tool's own catalogue for
the functions that do exist differs from what is predicted there.

**Hand `cascade:` commit** (precedes Phase 5, following Option 1 of the
Decisions row "When the `#[validates]` message changes"; not a phase, no
check of its own): re-pin `fail/async_validates.rs`'s `.stderr` against the
message Phase 3 just wrote. Between Phase 3's own commit and this one,
`malformed_citations_fail_to_compile` is red: the fixture's pinned
`.stderr` still names the pre-amendment message, which `refuse_async` no
longer answers, and `phase-check 5` would not itself catch this:
`check_red` (`cargo-lid-rs/src/phase/mod.rs:1678-1687`) reads the registry
for which validators cite the red-set claims and runs only those, each
alone (`run_validations`, `run_test`, same file), so a harness this change
leaves collaterally broken but that cites none of the red-set claims is
never run by this check at all. Re-pinning here is what closes that window;
afterward, its harness is green again, against the new message. The check the orchestrator runs
before this commit: the same trybuild harness over the pinned fixtures
(`malformed_citations_fail_to_compile`, confirming it is green again) and
`cargo clippy --all-targets -- -D warnings`.

**4**: none — new leaves, nothing to descend into, the same as
`refuse_async`'s and `passthrough_pin`'s own original landing; the Phase 4
stop refuses an empty commit, so no Phase 4 agent runs.

**5** (companion, `lid-rs/src/lid_rs_macros/mod.rs`; this phase's row also
admits `tests/ui`, but nothing there needs a further edit — the hand commits
already wrote every fixture): add the dedicated harness
(`an_async_implements_span_is_entered_only_while_polled_or_dropped`, above),
citing all five of this slice's own new claims ("Claims", "Validation",
above) and globbing `tests/ui/async/pass/*.rs`. Confirm red: every one of
the eight `async/pass/` fixtures — `async_implements.rs`, `interleaved.rs`,
`outcome.rs`, `coercion.rs`, `impl_display.rs`, `never_return.rs` and
`macro_impl_return.rs` — fails to compile, not to run: `async_span_around`'s
`todo!()` sits inside the proc macro's own expansion, so it panics while
`#[implements]` expands over each fixture's citing fn, at `rustc`'s macro-
evaluation step, reported as "custom attribute panicked" — before the
fixture's own `block_on` exists as compiled code to poll anything with. This
is this change's own red, the same mechanism `phase-check 5` already accepts
for a `todo!()`-reached leaf elsewhere in this workspace, just reached at
macro expansion rather than at runtime. `question_mark.rs` reds the same
way too, even though its own coercion needs no edge: the `todo!()` panics
before anything reaches `fake_return_edge` at all — true regardless of
whether `fake_return_edge` exists in source yet, since nothing calls it
before `async_span_around`'s own body does, and that body is still
`todo!()`.
`malformed_citations_fail_to_compile`, `fail/async_validates.rs` included,
stays green throughout (untouched, "Validation" above): its own red window
closed with the hand commit that precedes this phase.

**7** (own crate and companion, one run before its own gate): implement
`async_span_around`'s body, together with `fake_return_edge` and
`unascribable` — the two private fns its own body now calls — all in the
same edit, as shown in "The design"; `never` is already complete from
Phase 3, and this phase's own seat never opens `lib.rs`. The seat ends its
turn with a single fenced `stop` block whose body begins with the literal
text `READY:`, not its own commit (`ending_of`,
`cargo-lid-rs/src/phase/ending.rs:43-55`, wants exactly one fenced block,
tagged `commit` or `stop`, not a bare line) — the same mechanism this
workspace's `noun_assertion` slice already uses for its own Phase 7 seat
(`lid-rs-macros/src/noun_assertion/lld.md`, list item 6, "The
`lid-rs-phase-7` seat implements the leaves, while unreachable"): a seat ends
READY, the orchestrator acts on the tree the seat left, then resumes the
seat with the exact commit line that starts the gate. Here, the
orchestrator's own act is: run `cargo mutants --list --file
lid-rs-macros/src/expand.rs` — the first point at which all thirteen viable
mutants predicted in "Shape" above are listable, since `fake_return_edge`
and `unascribable` exist in source for the first time — and `cargo clippy
--all-targets -- -D warnings` over the seat's own edits, before resuming it
with that commit line. A viable mutant this document names no killer for
stops the orchestrator before the gate, for a Phase 1 amendment, not a Phase
7 retry; any other difference from what "Shape" predicts is recorded in the
landing commit's own body. Phase 7 also writes doc comments on
`fake_return_edge` and `unascribable`:
`missing_docs_in_private_items` (root `Cargo.toml`'s `[workspace.lints.clippy]`)
fires on an un-commented private fn the same as a public one, so the seat's own
per-edit clippy would already refuse an undocumented leaf before its stop.

### Not in this change

- `lid_rs::spawn` and the root-keyed global capturing layer
  (`lid-rs/src/validate/lld.md` Deferred 1's spawn half, Deferred 2) — both
  stay deferred. Deferred 1's own cause narrows by this change, from "once
  something in the workspace is async" to "once something in the workspace
  spawns" (below, the replacement text): this amendment adds async without
  ever crossing a thread, so it satisfies the old precondition without
  satisfying the new, narrower one, and neither `lid_rs::spawn` nor the
  global capturing layer is unblocked by it.
- `#[validates]` on an `async fn` — stays refused, same claim, new message
  (Decisions, above).
- A completion flag on `Returned` so a future dropped while `Pending` reads
  `lid.outcome` absent instead of present — a recorded limit, not an open
  question ("Validation", above; `### Deferred` item 3; README §12).
- Coercion in a return type that names `impl` or contains `!` anywhere but is
  not itself a bare `impl Trait` or the never type (e.g.
  `-> Result<impl Display, Box<dyn Error>>` with a coerced `Err`) —
  `unascribable` omits the edge whenever the written type names `impl` or
  contains `!` at all, so this shape's coercion goes unprotected, failing
  `E0308` at compile time rather than differing silently at runtime; never
  valid for a bare `impl Trait` or `!` return itself, but reachable through a
  type that only contains one of them (`### Claims`,
  `AsyncImplementsCitationsCompile`'s residue, above; `### Deferred` item 4;
  README §12).
- Burn-down 4.1's Q13 through Q15 (recording real outcome values) — this
  change reuses `lid.outcome`'s existing presence-only recording
  (`any_returned`'s 2026-09-25 amendment already established that
  presence-only recording is gate-honest) and does not depend on their
  resolution either way.
- README §12's bootstrap-checklist line naming `runtime.level` and trace
  persistence — neither changes here.

### Landing obligations

- `expand.rs`'s own doc comments on `refuse_async` and `observed` — updated
  at Phase 3, in the same edit that changes the code they describe.
- `lid-rs/src/lib.rs:69-78`'s `#[doc = "Implements [...]."]` attribute gains
  five entries, and `:102-105`'s comment gains `async_span_around`,
  `fake_return_edge` and `unascribable` to its list of kept items, plus
  five new `macro_edge!` lines beside the ones it already introduces — all
  at Phase 3, inserted after the existing `PinsRefuseArguments` line and
  before the "Doc-line spans" block, keeping `AppendedDocLinesStayCheckedForBrokenLinks`
  the last claim named anywhere in this file. Exact text:

  > ```rust,ignore
  > #[doc = "Implements [`crate::lid_rs_macros::spec::DerivedSpecsCarryTheirDefinitionPath`], \
  > [`crate::lid_rs_macros::spec::DerivedSpecsRegisterIntoSpecs`], \
  > [`crate::lid_rs_macros::spec::ImplementsCitationsRegisterEdges`], \
  > [`crate::lid_rs_macros::spec::ValidatesCitationsRegisterEdges`], \
  > [`crate::lid_rs_macros::spec::ModuleCitationsTraceByContainment`], \
  > [`crate::lid_rs_macros::spec::MalformedCitationsFailToCompile`], \
  > [`crate::lid_rs_macros::spec::AsyncCitationsFailToCompile`], \
  > [`crate::lid_rs_macros::spec::PinsExpandToTheirItemUnchanged`], \
  > [`crate::lid_rs_macros::spec::PinsRefuseArguments`], \
  > [`crate::lid_rs_macros::spec::AsyncImplementsCitationsCompile`], \
  > [`crate::lid_rs_macros::spec::AsyncReturnValuesCoerceToTheDeclaredType`], \
  > [`crate::lid_rs_macros::spec::AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped`], \
  > [`crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns`], \
  > [`crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics`], \
  > [`crate::lid_rs_macros::spec::AppendedDocLinesStayCheckedForBrokenLinks`]."]
  > ```

  And, in the `const _` block below it, the comment at what is today
  `:102-105` becomes:

  > ```rust,ignore
  > // The async refusal, its async-`#[implements]` counterpart, the
  > // return-type ascription, the runtime instrumentation claim, its
  > // outcome pair, and the shape pins: kept by `refuse_async`,
  > // `async_span_around`, `fake_return_edge`, `unascribable` and
  > // `passthrough_pin` in `lid_rs_macros::expand`, the module these edges
  > // name — the granularity the LLD settles for this crate's hand edges
  > // (`lid-rs-macros/src/lld.md`, "What Phase 3 writes in the companion").
  > ```

  followed by five new lines beside the existing `macro_edge!` calls for
  `AsyncCitationsFailToCompile`, `PinsExpandToTheirItemUnchanged` and
  `PinsRefuseArguments`:

  > ```rust,ignore
  > macro_edge!(crate::lid_rs_macros::spec::AsyncImplementsCitationsCompile, "lid_rs_macros::expand");
  > macro_edge!(crate::lid_rs_macros::spec::AsyncReturnValuesCoerceToTheDeclaredType, "lid_rs_macros::expand");
  > macro_edge!(crate::lid_rs_macros::spec::AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped, "lid_rs_macros::expand");
  > macro_edge!(crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns, "lid_rs_macros::expand");
  > macro_edge!(crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics, "lid_rs_macros::expand");
  > ```

- `lid-rs/src/lid_rs_macros/mod.rs:109-115`'s doc comment on
  `malformed_citations_fail_to_compile` — at Phase 5, beside the new harness
  it now sits next to. Exact text:

  > ```rust,ignore
  > /// One `TestCases` over the two fixture directories is the whole proof
  > /// for every compile-time claim of this slice: the five malformations,
  > /// the `#[validates]`-only async refusal (`fail/async_validates.rs`),
  > /// the pins' argument refusal (`fail/pin_with_args.rs`), and the pins'
  > /// unchanged expansion (`pass/pins.rs`, run as well as compiled). The
  > /// `#[implements]` async citation and its runtime behaviour have their
  > /// own directory and their own harness, beside this one
  > /// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"). A second
  > /// harness over this module's own two directories would compile every
  > /// fixture twice and prove nothing this one does not
  > /// (`lid-rs-macros/src/lld.md`, "What lands by hand").
  > ```

- `lid-rs/src/lid_rs_macros/spec.rs`'s module doc, lines 9-27 (the "They are
  three and not four…" and "None of the six claims…" paragraphs) and lines
  29-40 (the trigger-linking and controlled-language-count paragraph) — at
  Phase 2, replaced with the text below, not derived by the phase itself.
  The five new structs paste in after the existing `PinsRefuseArguments`
  and before `AppendedDocLinesStayCheckedForBrokenLinks`, which stays the
  last claim in the file.

  Lines 9-27 become:

  > The eight claims after the six earlier ones are the async refusal, its
  > async-`#[implements]` counterpart, the return-type ascription, the
  > runtime instrumentation claim, its outcome pair, and the shape pins
  > (`lid-rs-macros/src/lld.md`,
  > "Citing an `async fn` is refused", "Amendment 2026-09-25 (async)" and
  > "The shape pins"). `AsyncCitationsFailToCompile` and
  > `AsyncImplementsCitationsCompile`
  > are two claims and not one because the refusal is no longer one
  > unconditional act shared by both verbs: a validator that showed
  > `#[implements]` compiling would satisfy the second and say nothing about
  > the first, and one that showed `#[validates]` refused would satisfy the
  > first and say nothing about the second. `AsyncReturnValuesCoerceToTheDeclaredType`
  > is a third claim beside those two, not a restatement of either: a
  > citation that merely compiled could still lose a coercion the fake
  > return edge exists to protect. `AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped`
  > is a fourth claim, not a restatement of any of the three, because a
  > citation that compiled and coerced correctly could still mis-instrument
  > its span — entered too early, held too long.
  > `AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns` and
  > `AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics` are a fifth
  > and sixth claim, split one response per claim rather than one claim
  > covering both: a citation that compiled, coerced and instrumented
  > correctly could still place the outcome guard wrong relative to the
  > polled future, which neither of `validate`'s own two claims about
  > `Returned::drop` in general would catch. The pins are two claims because
  > their two behaviours fail
  > separately: an expansion that dropped an attribute of the pinned item
  > would falsify `` [`PinsExpandToTheirItemUnchanged`] `` while every
  > argument was still refused, and one that accepted and ignored an
  > argument would falsify `` [`PinsRefuseArguments`] `` while every item
  > still came through unchanged.
  >
  > None of the six earlier claims is falsified by either change, so none is
  > renamed. `` [`MalformedCitationsFailToCompile`] `` enumerates a closed list of
  > five malformations, each of which still fails; the async fn, its
  > coercion, and the pin argument are refusals and guarantees with their own
  > claims, not further cases of that one. The edge-registration claims
  > describe what a compiled program's registry holds: a
  > `#[validates]`-cited `async fn` still compiles into no program, and an
  > `#[implements]`-cited one now compiles into one whose registry holds its
  > edge exactly as a sync citation's does.

  The double-backtick wrapping around the bare-bracket references above
  (rendered `` [`Name`] `` in this document, a single-backtick reference
  inside a double-backtick code span) is this document's own, the same
  reason burn-down 3.5c's identical fix gives: unwrapped, they are real
  intra-doc links once pasted into `spec.rs`, where the structs they name
  are defined in the same crate; quoted here inside `lid-rs-macros`'s own
  `lld.md`, an unwrapped link would be read as unresolved, into a crate this
  document is not. Phase 2 removes the wrapping when it pastes this text
  into `spec.rs`: the double backticks are this document's own
  accommodation, not part of the replacement itself.

  Lines 29-40 become:

  > ```text
  > Each trigger links the attribute as `lid-rs` re-exports it —
  > [`implements`](crate::implements), [`validates`](crate::validates),
  > [`flow`](crate::flow), [`leaf`](crate::leaf) — because the items that
  > keep the claims, `refuse_async`, `async_span_around`, `fake_return_edge`,
  > `unascribable` and `passthrough_pin` in `lid_rs_macros::expand`, are
  > private to a crate this one cannot link into by intra-doc link. The hand
  > edges in `lid-rs/src/lib.rs` name that module as the implementer, as the
  > document's "What Phase 3 writes in the companion" spells them. All
  > fifteen claims above are now written in the controlled language and
  > carry no `#[lid(free)]` mark: the nine claims above
  > (`AsyncCitationsFailToCompile` through
  > `AppendedDocLinesStayCheckedForBrokenLinks`)
  > were written that way from the start, and the six earlier ones were
  > reworded by burn-down 3.5c (`lid-rs-macros/src/lld.md`, "Burn-down 3.5c:
  > the six free claims join the controlled language") — the last free
  > marks `lid-rs` carried.
  > ```

- Root `Cargo.toml:23-25`'s comment on the `tracing` dependency — landed
  alongside the README edits below, since it makes the same point they do.
  Replacement text:

  > ```toml
  > # Slice 20: `default-features = false` drops `tracing-attributes` and with it a
  > # second `syn` build. `tracing-attributes` gates `#[tracing::instrument]` alone;
  > # `lid-rs-macros/src/lld.md`'s async amendment instruments an async
  > # `#[implements]` body directly through the `tracing::Instrument` trait, which
  > # carries no feature gate, so this stays off.
  > ```

- README §6.4 (`:1141-1145`), exact replacement, line-neutral (5 lines in, 5
  lines out):

  > `#[implements]` wraps the body in a `tracing` span (`target = "lid"`, level
  > configurable) named for the function — a claim's actor — carrying `lid.claims`, each
  > parameter through its `Traceable` policy — a subject among them — and `lid.outcome`
  > on exit through the return type's `Outcome` impl. On an `async fn` it instruments
  > that fn's own future with `tracing::Instrument`, entering the span once per poll.

  Counted against `README.md:1141-1145` as it stands today (its last
  sentence, "`async fn` delegates to `#[tracing::instrument]`, so span
  propagation across awaits is the ecosystem's.", is what the tail of the
  fourth line and the whole fifth line above replace); every line after
  `:1145` is unaffected, since the replacement holds the same line count.
- README §6.8 (`:1194-1199`): "The macros handle span propagation across
  `await`" is now true for `#[implements]` alone; "and use a root-keyed
  global capturing layer rather than a thread-local subscriber" stays as
  target; §12 records the gap — `#[validates]`'s capture is still
  `dispatcher::with_default`, thread-local, and stays that way until
  `lid_rs::spawn` needs otherwise (`validate/lld.md:519`). "An uninstrumented
  `spawn` orphans its spans" and the `lid_rs::spawn` sentence are unaffected.
  No edit needed: the section's existing wording is generic enough to
  already be true under the narrower, single-threaded case this amendment
  delivers.
- README §12 ("Honest limits", `:1933-2011`): three new bullets join the
  existing list, after "Uninstrumented `spawn` orphans spans":
  "**Async span propagation is single-threaded only.** `#[implements]`
  instruments its own future directly; `lid_rs::spawn` and the root-keyed
  global capturing layer are not built, and `#[validates]` still refuses an
  `async fn`."; "**A future dropped while suspended still records
  `lid.outcome` as present.** `Returned::drop` reads only
  `std::thread::panicking()`, so cancellation without a panic is
  indistinguishable from a normal return (`lid-rs-macros/src/lld.md`,
  'Amendment 2026-09-25 (async)')."; and "**A coerced return inside a
  return type that merely names `impl` or contains `!` loses its coercion.**
  The fake return edge is omitted whenever the written type names `impl` or
  contains `!` anywhere, not only when it is a bare `impl Trait` or the never
  type itself; a type such as `Result<impl Display, Box<dyn Error>>` with a
  coerced `Err` is unprotected, failing to compile (`E0308`) rather than
  differing silently at runtime (`lid-rs-macros/src/lld.md`, 'Amendment
  2026-09-25 (async)')." The "Built and gating today" paragraph's "the
  `tracing` span opened by `#[implements]`" already covers the change
  without edit — it never itemised by sync/async.
- `lid-rs/docs/intent/hld.md` row 20 (`:200`): unaffected directly (async
  propagation was a Deferred item of that slice, not an unmet claim of it).
  Its Key Design Decisions table (`:239`), the tenet-3 escalation entry for
  `tracing`, names "span propagation across `await` (README §6.8), which
  needs a global layer" as half its own justification; that clause is false
  for the single-threaded case this amendment builds. Replacement clause:
  "and span propagation across a single-threaded `.await` chain (README
  §6.8), delivered directly through `tracing::Instrument`
  (`lid-rs-macros/src/lld.md`, 'Amendment 2026-09-25 (async)') — a global
  layer is still needed only for `lid_rs::spawn` crossing onto another
  thread (`validate/lld.md` Deferred 2)." No other HLD row names "async" or
  "await" (`grep -n async lid-rs/docs/intent/hld.md`, confirmed empty before
  this change).
- `lid-rs/src/validate/lld.md` Deferred 1 splits. Replacement text:

  > 1. **`lid_rs::spawn`.** Cause: it needs an async runtime — crossing onto a
  >    worker thread a multi-threaded executor may move a task to. Span
  >    propagation across a single-threaded `.await` chain is delivered
  >    (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"): a
  >    citing `async fn`'s own future is instrumented directly, with no
  >    thread crossing to carry a capture across. `lid_rs::spawn` itself
  >    stays open, its own slice, once something in the workspace spawns.

  Deferred 2 (the global capturing layer) is unaffected: its own cause,
  "same as 1", still holds for the part of 1 that stays open.
- `lid-rs/docs/intent/conformance.md`'s "Not counted" section gains five
  new lines (`AsyncImplementsCitationsCompile`,
  `AsyncReturnValuesCoerceToTheDeclaredType`,
  `AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped`,
  `AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns`,
  `AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics`, all `S2-op:`
  the same finding — the actor `crate::implements` cannot be joined against
  any in-crate implementer — every other macro-triggered claim in this crate
  is listed there for today) and its existing
  `AsyncCitationsFailToCompile` line's actor changes from
  `crate::implements` to `crate::validates`, since the narrowed claim's
  trigger now links `validates` alone. `cargo lid-rs conform` writes this
  file, the same way it writes `lid-rs/docs/intent/trace.md`; the gate
  rewrites both at Phase 7 and either rewrite rekeys the gate job (this
  workspace's own known behaviour), so expect a second gate on this change,
  not a failure.
- The README, HLD, `validate/lld.md` and root `Cargo.toml` edits above land
  in a `docs:` commit, after this slice's own Phase 7 commit has landed on
  main — the same sequencing every other slice's cross-cutting documentation
  follows, since none of these four files is inside any phase's own write
  scope for this change.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Equivalence assertion | Behavioral pin-then-swap over registry contents | `macrotest`/`cargo-expand` textual expansion comparison | Textual expansion needs nightly `-Zunpretty`, violating constraint 1. The registry is the macros' observable output, so pinning it asserts exactly what matters and nothing incidental. |
| fn registration placement | Body injection | Sibling `const _` after the fn; associated `const _` in impl blocks | Sibling emission breaks for methods (`impl` blocks reject free consts); body injection is uniform everywhere a fn can appear. Slice 1 proved linkme accepts scoped statics. |
| `#[spec]` foreign-key alias | Standalone attribute macro | Derive helper attribute read by `derive(Spec)` | A derive cannot attach `#[doc(alias)]` to its item — derives only append new items. An attribute macro rewrites the item, which is the whole job. |
| Module-level tracing | `implements_module!(…)` function-like macro | `#![implements(…)]` inner attribute; attribute on `mod` declarations | Both alternatives are unstable Rust (custom inner attributes; attributes on non-inline modules). |
| Doc-line emission is design prose, not a spec claim | Un-claimed, documented here | A `CitationsRenderAsDocLinks` claim | No stable mechanism observes an item's rendered docs from a gating test; a claim that cannot gate gets deleted (constraint 3). rustdoc's link check still gates *resolvability* of whatever doc lines exist. Revisit if rustdoc JSON output stabilizes. |
| `#[spec]` searchability un-claimed | UI pass-test for compilation only | A greppability/search claim | Same constraint-3 honesty: `doc(alias)` affects rustdoc search, which no gate can observe on stable. |
| Macro dependencies | `syn` (features `full`), `quote`, `proc-macro2` | Hand-rolled token matching | `full` is needed to parse fn items for body injection; the trio is the floor for attribute macros that rewrite items, not an escalation (tenet 3). `trybuild` added as dev-dependency of `lid-rs` — compile-failure assertion is impossible without it. |
| Citing an `async fn` (**superseded 2026-09-25 for `#[implements]`** — kept verbatim as the historical record of its own Phase 2; see the reversal row below and "Amendment 2026-09-25 (async)") | Refused at expansion by `refuse_async`, identically for both verbs: a `syn::Error` on the `async` keyword naming README §6.8. Claim Phase 2 adds to `lid-rs/src/lid_rs_macros/spec.rs`: `AsyncCitationsFailToCompile`. | Delegate to `#[tracing::instrument]`, which already handles `async`; keep the citation and enter the span through `tracing::Instrument` on the returned future; leave the expansion silent and the guard held across every `.await`; refuse `#[implements]` only and leave `#[validates]` as it is | The guard is held inline around the body, so on a future it spans every `.await` and attributes every unrelated future polled in the interval to the cited claim — a wrong trace, which checks 23–24 then report as fact, and which no gate can see. A refusal costs the author one keystroke; a wrong trace costs the reader's confidence in every trace. `instrument` restores the `tracing-attributes` feature and moves the field set out of this slice's control, and neither it nor `Instrument` can be reached without the async runtime `lid-rs/src/validate/lld.md` Deferred 1 is waiting on. Refusing one verb only buys a better message for a case the compiler already rejects, at the price of a decision inside `refuse_async` — a branch, therefore a claim, therefore not free. |
| How `refuse_async` is skeletoned | Wired into `cite_fn` at Phase 3 with a body answering `Ok(())`, so the fail fixture is red on a refusal that refuses nothing | Declared unwired with a `todo!()` body and wired at Phase 7; wired with a `todo!()` body; `#[allow(dead_code)]` until it is wired | An unwired function in the private `expand` module is dead code, which the post-edit lint denies, so Phase 3 could not land it. A wired `todo!()` panics every citation in the workspace, so Phase 3's own check could not pass. An `#[allow]` is the suppression this workspace never writes. A wrong answer that compiles is what a skeleton is for: Phase 5's `fail/async_implements.rs` fails to fail against it, and Phase 7 writes the one body. The cost is one layer-0 item whose skeleton is a value rather than a panic, recorded here so the exception is the document's and not the phase's. |
| Where `#[flow]` and `#[leaf]` live | Attribute macros exported by `lid-rs-macros` and re-exported from `lid-rs`'s crate root, each a pass-through over `passthrough_pin` that accepts no arguments and emits its item unchanged. Claims Phase 2 adds to `lid-rs/src/lid_rs_macros/spec.rs`: `PinsExpandToTheirItemUnchanged`, `PinsRefuseArguments`. | Define the pins in `lid-rs` as `macro_rules!`; make `#[leaf]` a `#[cfg_attr(any(), …)]` no-op or a bare `#[doc]` convention; wait for rule P and land the pins with the check that reads them | A `macro_rules!` macro cannot be written in attribute position, so that alternative does not exist in the language. A `cfg_attr` no-op is not a name the compiler resolves, so `#[laef]` is silent — and a pin whose misspelling is silent inverts its own purpose, which is that check 17 fails on what the mark names. Waiting for rule P inverts the dependency instead: `lid-rs-shape` reads `leaf` today (`verdict.rs`, `marked_leaf`) against an attribute nothing exports, so the mark is unwritable until the pins exist, and rule B's escape has no escape. A pass-through is the least that makes the mark legal Rust, keeps it in the source the shape pass parses, and leaves no expansion for a later check to reason around. |
| Item-kind dispatch | Sequential parse-attempts (`ItemFn`, `ItemStruct`, `ItemEnum`) | `match` over `syn::Item` | `syn::Item` is foreign and `#[non_exhaustive]`, so it cannot be matched without the wildcard arm check 6 denies; caught by our own gate. Reject-by-default for unknown item kinds is the wanted behaviour, and parse-attempts express it without a wildcard. |
| Doc-attribute span (the appended doc line's span decides whether rustdoc's broken-link check runs on the whole item) | Respan the injected `#[doc = "..."]` attributes onto the decorated item's own identifier, via `quote_spanned!(ident.span()=> ...)` in `doc_attrs` | Stop emitting the doc lines at all, which also restores the check by removing what triggers it | Measured against a purpose-built no-op attribute: an item under a macro that injects a doc attribute spanned at `Span::call_site()` (what `parse_quote!` produces) loses broken-link reporting entirely, prepended or appended alike; respanning the identical injection onto the item's own span restores it. Applying the respan here surfaces exactly 4 pre-existing broken links and nothing else — three in `lid-rs/src/validate/mod.rs`, one in `cargo-lid-rs/src/lld_review/mod.rs` — none a respan artefact (checked with an undecorated probe carrying the same link text). 707 lib tests stay green, clippy stays clean, and the registry-content pin tests are unaffected. Not emitting the doc lines is simpler and would also restore the check, but it deletes the documented feature at line 28 (the appended `Implements`/`Validates` doc line) that `lid-rs`'s registry-content tests pin as part of the expansion contract — a change to what the macros are for, not to how they emit it. |
| Validating the span fix | A scratch fixture crate — its own `[workspace]`, a path dependency on this checkout's `lid-rs`, a local `mod spec` claim shaped like the trybuild `pass/` fixtures, one cited fn whose doc comment carries an unresolvable link — whose `cargo doc` (run with the same `RUSTDOCFLAGS` as the gate's `Doc` step) is asserted to fail, built like `cargo-lid-rs/src/init/mod.rs`'s `new_creates_a_library_package_then_initialises_it_and_passes_its_own_gate` | A direct unit test on `doc_attrs`'s or `cite_fn`'s output; a `trybuild` fixture; a `cargo test --doc` assertion | `lid-rs-macros`'s own tests call `expand.rs` as ordinary Rust, never through a real proc-macro invocation, so `proc_macro2` runs its fallback `Span`; this workspace requests the `span-locations` feature nowhere (`cargo tree -e features -p proc-macro2` shows no such feature anywhere in the graph), so that fallback `Span` is zero-sized and its `Debug` prints the literal string `"Span"` for every value, `call_site()` included — a unit test cannot tell the two spans apart because, in that mode, they are not different values. `trybuild` compiles fixtures and reads `rustc`'s diagnostics; broken-link resolution is a separate `rustdoc` pass it never invokes. The gate pairs `RUSTDOCFLAGS=-D rustdoc::broken_intra_doc_links` with the `Doc` step alone (`cargo-lid-rs/src/phase/mod.rs`, `Step::Doc`), never a test step, so `cargo test --doc` would prove nothing about the invocation that actually gates. A real compilation is the only place the two spans differ, because only a real `#[proc_macro_attribute]` call gets `proc_macro2`'s bridge to the compiler's own spans. |
| The six free claims are reworded in place (burn-down 3.5c) | Restate each of the six doc comments in the controlled language, keeping its struct name, `#[implements]`/`#[validates]` targets and behaviour unchanged, and drop `#[lid(free)]` | Split `MalformedCitationsFailToCompile`'s closed list into one claim per malformation or per macro; rename with `#[deprecated]` aliases to differently-named claims | PO ruling: same struct names, same meaning, no behaviour change — so no rename, no alias, no new validator, and no red set. Splitting the closed list would manufacture a branch the derive's own sequential parse-attempts do not draw as five separately-claimed decisions — the "leaf with a branch nobody wrote down" this workspace's dispatch/work rule forbids inventing backward from prose — and the module doc above already treats the five as one claim on purpose ("a sixth and seventh case of that one" is explicitly what the async and pin claims were built *not* to be). Renaming assumes a semantic change and pulls in the README [§3](https://bradvoth.github.io/lid-rs/spec/mapping.html) spec-retirement path this amendment does not need. Rewording in place needs only a doc-comment edit and dropping one attribute per struct, verified by temporarily lifting `#[lid(free)]` and running `cargo check`/`cargo doc`/`cargo clippy`/`lld-check`/the module's own tests before restoring — see "Burn-down 3.5c" above. These are also the last `#[lid(free)]` structs in `lid-rs`; `lid-rs-macros/src/claim/lld.md`'s own "Burn-down 3.5: `free_in`..." landed first and moved `free()`'s live-registry witness off of them for exactly this reason, so this amendment leaves no test depending on a free claim surviving here. |
| **2026-09-25 (async).** Citing an `async fn` with `#[implements]` | Reversed: no longer refused. `cite_fn` still calls `refuse_async` first, now conditioned on the verb as well as the `async` keyword; for `#[implements]` on an async fn it answers `Ok(())` and `observed` dispatches to a new leaf, `async_span_around`, which wraps the body in `async move { .. }` and calls `tracing::Instrument::instrument` on it by its fully-qualified associated-function form, entering the span once per poll rather than holding a guard across a suspension. `#[validates]` keeps today's unconditional refusal, same claim (`AsyncCitationsFailToCompile`, narrowed), new message (the row below) | Leave the refusal standing for both verbs, as the superseded row above chose; delegate to `#[tracing::instrument]`; port `span_around`'s guard-held-inline pattern unchanged onto an async body | The superseded row's four points addressed in order, each against evidence gathered by measurement, not preference: (1) "the guard is held inline… spans every `.await`" is true of a naive port of `span_around`'s own pattern, and is not what this amendment builds; a scratch crate matching `lid-rs/Cargo.toml`'s exact `tracing` feature line (`default-features = false, features = ["std"]`), compiled and run outside this workspace, shows two independently-`.instrument()`-ed futures, round-robin polled by a hand-rolled single-threaded executor, entering and exiting strictly per poll with zero cross-attribution — `Instrumented::poll`'s own body, read from the vendored source, is `enter the span; poll the inner future`, never holding the guard across a return of `Poll::Pending`, and its `PinnedDrop` re-enters the span before dropping the inner future even when cancelled mid-poll. (2) The row conflates two mechanisms under one clause: `#[tracing::instrument]` (the attribute macro) is gated behind `tracing`'s `attributes` feature, which `lid-rs/Cargo.toml` turns off; `tracing::Instrument` (the trait, `.instrument()`) carries no feature gate at all in `tracing` 0.1.44's own `lib.rs`/`Cargo.toml` — confirmed by reading both and by compiling a scratch crate against `lid-rs`'s exact feature line. This amendment uses only the trait, so no dependency changes and the field set stays `span_around`'s own (`lid.claims`, `lid.outcome`), never `#[instrument]`'s. (3) `lid_rs::spawn` and the root-keyed global capturing layer are exactly what stay deferred (`lid-rs/src/validate/lld.md` Deferred 1's spawn half, Deferred 2) — neither is needed here: Deferred 2's own stated purpose is routing a capture across worker threads a multi-threaded runtime may move a task onto (`validate/lld.md:519`), which a single, un-spawned `.await` chain on one thread never crosses; a hand-rolled, dependency-free, single-threaded `block_on` is sufficient to drive a `#[validates]` fixture, per tenet 3. (4) The branch this row worried about buying "a better message… at the price of a decision inside `refuse_async` — a branch, therefore a claim, therefore not free" is now exactly that: a written decision with five written claims (`AsyncImplementsCitationsCompile`, `AsyncReturnValuesCoerceToTheDeclaredType`, `AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped`, `AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns`, `AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics`), so the branch is no longer a requirement nobody wrote down. |
| Where the runtime proof lives | A trybuild `pass` fixture's `main`, driven by a `block_on` defined in the fixture itself; `async_span_around` stays a plain `todo!()` until Phase 7, exactly like every other new leaf this slice has landed | A lib-resident `#[cfg(test)] async fn` citing `async_span_around` directly, skeletoned with a value rather than `todo!()` | A lib-resident async fixture citing a `todo!()` leaf would panic every time `lid-rs`'s own lib test target is built, including the red check's own dump (`cargo-lid-rs/src/phase/mod.rs:1679-1687, :2071-2077`, which loads that target with `LID_DUMP=1`) and every per-edit clippy a phase agent's hook runs from Phase 3 onward — not merely a red test, a target that will not build at all until Phase 7. A trybuild fixture is its own crate; its panic reddens only the harness that compiles and runs it, the same reasoning "Validation" above already applies to `AppendedDocLinesStayCheckedForBrokenLinks`'s fixture. |
| Whether `AsyncCitationsFailToCompile` is renamed or narrowed in place | Narrowed in place: same struct, same name, its doc comment restated to name `#[validates]` alone | A `#[deprecated]` alias to a differently-named claim; a split into two structs, one per verb | Follows `lid-rs/src/validate/lld.md`'s own precedent row, "Whether the two negative has-object claims are renamed or narrowed in place": today's code already satisfies the narrowed sentence for the verb it still describes, Phase 2's forced-edit policy cannot repoint a `#[validates(...)]` citation's arguments (only insert `pub mod spec;` or rename a `fn`), and a renamed struct would enter the red set and stay green — proving nothing a rename could not also fail to prove. The message change (the row below) is a diagnostic's wording, not the claim's text: the claim binds "one diagnostic spanned on the `async` keyword," not its words, so the narrowed sentence stays satisfied whichever wording `refuse_async` answers with. |
| When the `#[validates]` message changes | Option 1: the message changes at Phase 3, in the same edit that widens `refuse_async`'s condition; the fixture (`fail/async_validates.rs`) is pinned once by the hand commit that precedes Phase 3 (against the old message) and re-pinned by a second hand commit between Phase 3 and Phase 5 (against the new one) | Option 2: the message changes at Phase 7, re-pinned by a hand commit between the seat's READY stop and its gate — the seat ends READY, the orchestrator re-pins the fixture, then resumes the seat with the commit line, the same mechanism "Per-phase sequence" above uses for Phase 7's own mutant re-list (`lid-rs-macros/src/noun_assertion/lld.md`, list item 6) | Phase 3 already owns `refuse_async`'s body for the condition widen, and the message lives in the same match arm — doing both in one edit is one review, not two, and keeps the Phase 7 seat's READY stop free of commits: there the orchestrator only re-lists mutants and runs clippy before resuming the seat. The cost is a second hand commit between Phase 3 and 5, which is cheap: hand commits already precede this slice's phases routinely ("What lands by hand"). |
| Preserving return-type inference inside `async move { #body }` | A fake return edge, `if false { return ::lid_rs::__private::never::<#ret>(); }`, measured outside the repo against the seven fixture shapes "The design" above's table lists (`Box<dyn Error>` mixed early-return/tail coercion, `?` through `From`, `-> impl Display`, `()` both empty and with an early bare `return;`, `-> !`, and `-> t!()` expanding to `impl Display`), omitted entirely when the written return type names no `->` at all, or names `impl`, or contains `!`, anywhere | No edge at all, accepting E0308/inference failure on coercing bodies; delegate to `tracing-attributes`'s own `erase_impl_trait` plus its `#[allow(...)]` list; ascribe the block's type with a `let __lid_typed: #ret = async move { .. };` binding instead of a fake `return` | No edge fails the mixed-coercion fixture (`Box<dyn Error>`) with `E0308`, "expected `std::fmt::Error`, found `std::io::Error`" — measured by compiling the wrapped block directly, without the edge, under `rustc --edition 2024 --crate-type lib` outside this workspace — which is a regression this amendment cannot ship; the `?`-through-`From` fixture was measured to compile clean with no edge at all (the wrapped block's own output type is inferred from the enclosing `async fn`'s declared return type either way), so it needs no protection and is kept only as a plain pass case, not evidence for the edge. A small proc-macro crate, also outside the workspace, carries the real `fake_return_edge`/`unascribable` bodies and compiles clean under `cargo clippy --all-targets -- -D warnings` with the root `Cargo.toml`'s `[workspace.lints]` table copied in as its own `[lints]`, applying the real attribute to the same mixed-coercion shape (with the edge), to `-> impl Display`, to `-> !`, and to `-> t!()` expanding to `impl Display` (the last three with none) — a second, independent measurement of the same facts, this time through a genuine macro expansion, in both edition 2021 and edition 2024. `tracing-attributes`'s precedent carries a broad `#[allow(unreachable_code, unused, ...)]` list this workspace's "Never" section forbids outside macro-generated registration statics — the fake edge is *not* one of those, so borrowing the precedent whole was rejected once the list was read (`tracing-attributes-0.1.31/src/expand.rs:65-92`). A `let`-ascription binding changes the block's own shape (a named local holding the whole future) for no measured benefit over a statement that runs never, so it was not built. The edge is omitted on `()` because it protects nothing there: a body already destined for `()` has no concrete value to coerce and no declared type a `return` could disagree with. |
| The return-type ascription is one decision with two outcomes | `fake_return_edge` answers a typed edge when the written return type names no `impl` and contains no `!` anywhere, and nothing otherwise — one two-way `match` naming both `syn::ReturnType` variants explicitly, with `unascribable` as a separate branch-free leaf it calls in a guard | A three-arm match with a dedicated impl-erasure arm, `return ::lid_rs::__private::never::<_>()`, one arm per case (no `->`, `impl` present, `impl` absent); a two-arm match with a wildcard second arm, `_ => proc_macro2::TokenStream::new()` | `never::<_>()` constrains nothing on its own, so a separate impl-erasure arm is unobservable: no fixture can tell an erased-to-`_` edge apart from omitting the edge entirely, since both leave the block's inference exactly where it was without an edge. Three arms would also sit at the workspace's `dispatch_arms = 3` threshold exactly rather than under it, for a distinction check 12 could never exercise (a whole-arm mutant of the unobservable third arm would be unviable or untestable either way). A wildcard second arm compiles too, but admits a further mutant a wholly-named second arm does not: `cargo-mutants` can delete the first (guarded) arm and leave the wildcard alone, still exhaustive, still viable — a mutant this document would then have to name a killer for. Naming both variants explicitly, the same shape `plain_enum` (`expand.rs:158-166`) already uses, makes that same deletion non-exhaustive and so unviable before `cargo-mutants` can call it a mutant at all — one fewer mutant to answer to, for the identical two-outcome behaviour. Two arms is what the dispatch/work rule asks for once a proposed third outcome is unobservable: it is not a third outcome, it is the same outcome as the second, reached by a different arm. |
| Where the hand commit lands | Before Phase 3: the hand commit moves `fail/async_implements.rs` into the new `async/pass/` directory, adds `interleaved.rs`, `outcome.rs`, `coercion.rs`, `impl_display.rs`, `never_return.rs`, `macro_impl_return.rs` and `question_mark.rs`, and adds and pins `fail/async_validates.rs`, all before any phase agent runs | Fold the fixture writes into Phase 3 itself (which changes `refuse_async`'s condition); fold them into Phase 5 (which adds the harness); land them after Phase 3 once the new condition exists | Fixture bodies are hand-authored content no phase's own row exists to justify writing as part of its own step — Phase 3's row is `expand.rs` and the companion's `src/lib.rs`, Phase 5's is the companion's `tests/ui` and its harness, and neither phase is "write seven trybuild fixtures" as its own unit of work. Landing them first means nothing globs the new directory until Phase 5 wires it, so their presence cannot turn anything red prematurely, and the hand commit's own diff is reviewed on its own rather than folded into a phase agent's commit body ("What lands by hand" states the same reasoning for this slice's original bootstrap). |
| Check 12's plan is FullSuite, stated in advance | Name the runner and the plan in this document (`TestPlan::FullSuite`, run as `cargo mutants … --test-workspace true`) from the existing mapping rule, rather than waiting to discover it after Phase 3 | Leave the check-12 paragraph silent until a re-list computes it from the real signatures | The mapping is a property of `file!()`/`macro_edge!` granularity (`plan_for_mutant`'s exact file-string match, "Citations" above), not of the mutated function's own signature, so it is knowable from source before any code in this change is written; stating it here lets a reviewer judge the mutation coverage's shape at Phase 1 rather than after Phase 6. Two re-lists still correct the specific mutant catalogue this paragraph predicts, not the plan itself: the Phase 3 exit check (`refuse_async`'s, `observed`'s and `cite_fn`'s own mutants, all that exist in source by then) and the Phase 7 seat's own READY stop (the full thirteen, once `fake_return_edge` and `unascribable` exist too — the Decisions row "Where `fake_return_edge` and `unascribable` are written" states why the second re-list cannot happen any earlier). |
| Where `fake_return_edge` and `unascribable` are written | Phase 7, whole, together with `async_span_around`'s own body — never as `todo!()` leaves at Phase 3 | `todo!()` leaves at Phase 3, implemented at Phase 7 like `async_span_around` itself; a `cargo check`-only exit check at Phase 3 instead of the usual clippy one; naming the two resulting `dead_code` diagnostics as expected findings | Written at Phase 3, both fns are unreached until Phase 7, because `async_span_around` is still `todo!()` — that is `dead_code`, and under `-D warnings` the error stops `lid-rs-macros` from compiling under clippy, which blinds two things: the orchestrator's own check before the second hand commit, and every per-edit clippy the Phase 5 seat sees while it edits `lid-rs/src/lid_rs_macros/mod.rs`, for the rest of this change. Weakening the exit check to `cargo check` still leaves the Phase 5 seat blind. Naming the diagnostics as expected does not help either — clippy still never reaches `lid-rs` at all once `lid-rs-macros` fails to build under it. This slice's own bootstrap wired `refuse_async` and `passthrough_pin` at Phase 3 for exactly the same reason, to avoid dead code (`### Sequence`, above; row "How `refuse_async` is skeletoned"). The precedent for landing a decision together with its leaves at Phase 7 instead is `lid-rs/src/validate/lld.md`'s own row, "When the three new leaves are wired into `event_driven`/`unwanted`": that amendment wires two new dispatches and implements their leaves in one Phase 7 run, for the same reason — a dispatch wired early over `todo!()` leaves would panic every citation the change touches, from the wiring phase to Phase 7. Neither `fake_return_edge` nor `unascribable` is cited by any `#[implements]` (the crate cannot carry one on its own private fns; the edges are the `macro_edge!` lines in `lid-rs/src/lib.rs`, module granularity), and their "## Shape" rows are bare names lld-check already accepts before the items exist — so nothing earlier in this change needs either to be present in source at all. |
| Where `never` gets its body | Phase 3, as its final body (a `panic!` naming it unreachable), not a `todo!()` implemented later | A `todo!()` at Phase 3, implemented at Phase 7 like every other new leaf this change adds | `never` lives in the companion's `lib.rs`, and the companion's Phase 5 and 7 rows admit only `tests/ui`, never `src/lib.rs` again (`cargo-lid-rs/src/phase/policy.rs`) — so no later phase in this change could open the file to give it a body once Phase 3 passes. Phase 3 is the only phase with both the file open and a reason to (the re-export and `macro_edge!` edits already land there). Nothing is lost by writing its final body early: it is behaviourally a skeleton regardless of when it lands, since every call to it sits behind `if false` and none is ever reached. |

## Open Questions & Future Decisions

### Resolved
1. ✅ linkme's *element* expansion does **not** resolve in downstream crates
   that lack a direct linkme dependency — proven when `xtask` failed to
   compile. Every generated registration carries
   `#[linkme(crate = ::lid_rs::__private::linkme)]`; the contract lives in
   `lid-rs/src/registry/lld.md`.
2. ✅ **Rule P (check 17), the pin read against the classification** — closed
   by `lid-rs-shape`'s own amendment (c7259e1) rather than by the two-slice
   sequence this item used to predict (a `lid-rs-shape` Phase 8 for `flow`,
   then a `lid-rs-macros` claim): `lid-rs-shape` added `Finding::RuleP` and
   `Shape::marked_flow` directly, reading both pin spellings (`x` and
   `lid_rs::x`) through one reader, with no Phase 8 of `lid-rs-shape` and no
   claim added to this slice. `cargo lid-rs shape` counts, ranks and renders
   rule P between B and V; see `lid-rs-shape/src/lld.md`, item 9.

### Deferred
1. Observing emitted doc lines mechanically (rustdoc JSON is unstable today).
2. `rustdoc::private_intra_doc_links` warnings for `cargo-lid-rs` were
   measured to rise from 37 to 73 once the respan restored resolution on
   private items too. That lint is not denied by the gate — `RUSTDOCFLAGS`
   above names only `broken_intra_doc_links` — so this is counted, not
   fixed, by this change.
3. A completion flag on `Returned` so a future dropped while suspended
   (`Poll::Pending`, never resumed) records `lid.outcome` absent instead of
   present. Cause: `Returned::drop` reads only `std::thread::panicking()`,
   which a cancelled-but-not-panicking future never sets, and a flag set at
   the guarded body's own tail cannot cover an early `return` or `?` without
   moving `#body` inside a further inner `async` block whose own output type
   needs ascription — a change that also touches the synchronous path and
   its own claims. Recorded as a limit of the presence-only `lid.outcome`
   scheme by "Amendment 2026-09-25 (async)" above; no validator in that
   amendment depends on the distinction, since every fixture there drives
   its futures to completion (return or panic) through `block_on`.
4. Coercion in a return type that names `impl` or contains `!` anywhere but
   is not itself a bare `impl Trait` or the never type (e.g.
   `-> Result<impl Display, Box<dyn Error>>` with a coerced `Err`). Cause:
   `unascribable` omits the fake return edge whenever the written type names
   `impl` or contains `!` at all, so a coercion nested beside either
   elsewhere in the same type goes unprotected — never valid for a bare
   `impl Trait` or `!` return itself, but reachable through a type that only
   contains one of them. The consequence is a compile error, `E0308`, not a
   silent runtime difference: the wrapped block's own inference gets the
   coercion wrong exactly as it would without this change at all.
   `AsyncImplementsCitationsCompile`'s own trigger excludes this shape by
   construction (`### Claims`, above), so it is outside that claim rather
   than a falsification of it; `AsyncReturnValuesCoerceToTheDeclaredType`
   does not bind it either, since its own trigger admits only a return type
   naming no `impl` and containing no `!`. Recorded by "Amendment 2026-09-25
   (async)" above, and by a README §12 bullet; no fixture in that amendment
   exercises this shape.

## References

- `lid-rs/src/registry/lld.md` — the expansion contract this slice must
  reproduce; its doctest keeps the hand form compiling. Also "Burn-down 3.5:
  the three free claims join the controlled language" — the wording-only
  precedent Burn-down 3.5c follows.
- `lid-rs/src/graph/lld.md`, "Burn-down 3.5: the six free claims join the
  controlled language" — the first wording-only precedent for this move, and
  the source of the "subject is the holder" idiom Burn-down 3.5c's `carry`
  restatements reuse.
- `lid-rs-macros/src/claim/lld.md`, "Burn-down 3.5: `free_in` gives the
  enumeration claim a witness that outlives the ramp" — the change that
  moved `free()`'s live-registry witness off these six structs ahead of
  time, gated at `fcc0572`, so that Burn-down 3.5c could remove their last
  `#[lid(free)]` marks without leaving that test vacuous.
- `lid-rs-macros/lexicon.toml` — the base lexicon the six restated sentences
  draw their verbs from.
- README [§3.3](https://bradvoth.github.io/lid-rs/spec/mapping.html) (citation anatomy), [§3.5](https://bradvoth.github.io/lid-rs/spec/mapping.html) (the controlled claim language and the base lexicon; "Burn-down 3.5c" above), [§5.4](https://bradvoth.github.io/lid-rs/spec/registry.html) (macro error surfacing), [§6.3](https://bradvoth.github.io/lid-rs/spec/traced.html)
  (module-level tracing).
