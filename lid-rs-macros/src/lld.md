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

The crate exports one further attribute that no user writes:
`unregistered`, hidden, which `lid-rs` puts in `linkme::distributed_slice`'s
place on a target `linkme` gathers no section on ("Amendment 2026-12-09 (the
unregistered stand-in)", below).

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

A third, dedicated harness
(`a_stale_mark_on_a_traceable_parameter_fails_to_compile`, "Validation" in
"Amendment 2026-09-26 (mark vocabulary)", below) runs fourteen further
fixtures under their own directory, `lid-rs/tests/ui/mark/{pass,fail}/`,
none reached by either harness above: a marked parameter and a marked fn
each compiling, running, and registering into `lid_rs::MARKS`
(`pass/marked_param.rs`, `pass/marked_fn.rs`), a `mut`-bound marked
parameter recording its bare identifier (`pass/mut_param.rs`), an unbounded
generic parameter's mark passing unnoticed (`pass/unbounded_generic.rs`),
an argument-position `impl Trait` parameter's mark skipping the stale
probe but still registering (`pass/impl_trait_param.rs`); a stale mark on
an already-`Traceable` parameter, an unrecognized mark word at each
position, a known word at the wrong position, a non-identifier parameter
pattern, a mark left under `#[validates]` (on the fn and on a parameter),
and a mark on a receiver, each failing to compile (`fail/`). A second
harness proves the "no warnings" half of the two compiling claims with a
real, standalone fixture built under the workspace's own lint table
(`a_marked_parameter_compiles_under_no_warnings`, "Validation" in the same
amendment).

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
below). The 2026-09-26 mark-vocabulary amendment repeats this pattern for
ten further claims (`AMarkedParameterCompilesUnderNoWarnings`,
`AMarkedFnCompilesUnderNoWarnings`, `AnUntracedMarkRegistersItsItemAndParameter`,
`AnUntypedErrorMarkRegistersItsItemAlone`, `AStaleMarkOnATraceableParameterFailsToCompile`,
`AMarkWordItsPositionDoesNotAcceptFailsToCompile`, `AMarkOnANonIdentifierParameterFailsToCompile`,
`AnArgumentPositionImplTraitParameterSkipsTheStaleProbe`,
`AMarkOnAValidatesCitationFailsToCompile`, `AMarkOnAReceiverFailsToCompile`), each naming
`"lid_rs_macros::expand"` too, added by that amendment's own Phase 3
("Amendment 2026-09-26 (mark vocabulary)", "Per-phase sequence", below).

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
   Narrowed by `lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the
   outcome value)": an `async fn` whose written return type names neither
   `impl` nor `!` takes a recorded mechanism with no `Returned` guard, and a
   future of it dropped while suspended records `lid.outcome` absent,
   measured. The limit remains for an `async fn` whose written return type
   names `impl` or `!`.
   Closed, 2026-09-29 (cancellation): `lid-rs/src/validate/lld.md`,
   "Amendment 2026-09-29 (cancellation)" — the remaining case is closed:
   `async_span_around_unrecorded` no longer holds a `Returned` guard over
   the body at all, recording `lid.outcome` from a statement placed after
   its inner `async move` block's `.await`, unreachable on an unwind or a
   drop while suspended alike.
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

## Amendment 2026-09-26 (mark vocabulary)

### Context

Owner decision Q17 A lands the bound's counted, never-rising marks —
`#[lid(untraced)]` on a parameter and `#[lid(untyped_error)]` on a fn — with
no bound and no burn-down yet. Owner decision Q13 A, the bound itself
(every parameter and every error type at a traced boundary must be
`Traceable`), is a later, separate change and is not built here. The mark
vocabulary is three LID changes, landed in order: the registry's
`MARKS`/`Mark`/`MarkKind` and its permanent canary mark (landed, `a8bcc7e`,
docs `4d88afe`); this one, which teaches `#[implements]` to consume,
register and stale-check the two marks; then `trace`, which reads
`crate::MARKS` for per-slice counts. This document is the second of the
three.

This seat is `lid-rs-macros`'s crate root (own table) plus its companion,
`lid-rs/src/lid_rs_macros/` (`spec.rs` holds the claims, `mod.rs` the tests),
plus `lid-rs/src/lib.rs` (the hand edges — the re-export of `Mark`, `MarkKind`
and `MARKS` at the crate root already landed with the registry change). Both
marks are consumed inside `cite_fn`, which today already wraps every
`#[implements]`/`#[validates]`-cited fn's body in the runtime span or capture
"Amendment 2026-09-25 (async)" describes. `#[validates]` strips nothing: a
mark names a traced boundary, and a test is not one, so `#[validates]`
actively refuses any `#[lid(...)]` it finds — on the fn itself, on a typed
parameter, or on a receiver — with its own diagnostic, the same *shape* of
refusal `refuse_async` already gives an `async fn` under the wrong verb (a
`syn::Error` this crate wrote, not rustc's own unrelated resolution failure).
The one case that stays genuinely unconsumed is a *second* `#[lid(...)]` on
one item: `lid_mark` locates only the first, so a second survives into the
emitted item and reaches rustc's own "cannot find attribute" resolution,
because nothing in either verb's own code ever looks for it.

Routing marks through `cite_fn` before
`observed` wraps the body, and completing the dispatch/composition functions
at Phase 3 while stubbing only the genuinely new content leaves, is not a new
shape invented for this change — it is the same shape this very document
already uses twice for the 2026-09-25 async amendment, in "Decisions &
Alternatives", above: the row "How `refuse_async` is skeletoned" wires that
function complete into `cite_fn` at Phase 3 (never `todo!()`) precisely
because an unwired fn in the private `expand` module is dead code under
`-D warnings`, and a wired-but-`todo!()` one would panic every one of the
existing citations Phase 3's own `cargo check` walks; the row "Where
`fake_return_edge` and `unascribable` are written" defers *their* leaves
whole to Phase 7 for the mirrored reason — nothing calls them until
`async_span_around` exists, so a `todo!()` stub earlier would be dead code
too. This change's own split (below, "Decisions", "Phase 3 completeness
split") sits between those two precedents: `mark_statements` through the
other dispatch/composition functions — including the two small lookups that
decide *whether* a mark is present under either verb — are wired complete at
Phase 3, like `refuse_async`, because they run unconditionally on every
existing site and must answer correctly for all of them today (measured:
zero real marks exist, "Facts", below); the six genuinely new leaves — the
content each lookup calls only once it has already found a mark — are
stubbed `todo!()` from Phase 3 rather than deferred whole, because — unlike
`fake_return_edge`/`unascribable`, which stay entirely unreached until a
sibling function exists to call them — the mark leaves are already wired
and reachable, just never actually reached by any existing citation, so a
`todo!()` there is live code, not dead code, and denies no build.

Two traps are solved the same way, both by keeping every real proof outside
the lib's own `#[cfg(test)]` binary:

- **Blast radius.** `cite_fn` runs at every `#[implements]`/`#[validates]`
  site, and a `todo!()` reachable from an unmarked one would break every one
  of them. Measured: 979 real attribute sites today (982 textual hits for
  `` #\[(lid_rs::)?implements\( `` across every `*.rs` file under this
  workspace's own crates — `tests/ui` included, worktrees and `target`
  excluded — less 3 that are doc-comment prose or a string literal inside a
  fixture-generating fn, none a compiled citation; exact command in "Facts",
  below); separately, 382 hits for `#\[lid(` over the same scope, every one
  a `#[lid(free)]` derive-helper mark (the unrelated, already-shipped
  claim-vocabulary attribute), doc prose naming the word, or a string
  literal inside a derive-macro test fixture — none a compiled
  `#[implements]`/`#[validates]`-cited fn or parameter attribute. "Per-phase
  sequence", below, uses this fact to land the dispatch functions complete
  at Phase 3 (their own logic does not depend on anything not yet built, and
  they answer "no mark" correctly for every existing site regardless of what
  a marked fn's own leaf does) while the six leaves that only run once a
  mark is actually found stay `todo!()` until Phase 7 — reached, in source,
  only through the new fixtures, never through any existing citation.
- **The runtime-registration test.** A `#[cfg(test)]` unit test with a real
  `#[implements]`-cited fn carrying a real mark cannot compile until
  `cite_fn` strips the attribute, so it cannot live in the lib at all before
  Phase 7 without breaking the whole lib test binary. Every real proof —
  compiling under no warnings, registering into `MARKS`, and the stale
  refusal — instead lives in `lid-rs/tests/ui/mark/{pass,fail}`, its own
  directory and its own harness (PO ruling 2026-09-26 (marks survey) Q5,
  rejecting the top-level `tests/ui/{pass,fail}` globs those two directories
  join: those harnesses already cite other, gated claims, and a red mark
  claim would otherwise redden their validators too). Each `pass/` fixture's
  own `main` asserts against the real `lid_rs::MARKS`, from inside its own
  compiled crate — never inside `lid-rs`'s own lib test binary.

The stale-mark check (a parameter's declared type is already `Traceable`) is
read by autoref specialisation, not by a trait bound written over the citing
fn's own generics: `cite_fn` expands *inside* the citing fn's own body and
cannot add a bound to that fn's own signature without changing its public
API — precisely the parameter bound owner decision Q13 A reserves for a
later change. Autoref probes the type instead, entirely inside a nested
scope the expansion inserts, touching no signature.

Measured directly (a standalone crate outside this workspace, "Facts",
below), the probe's actual scope: a **concrete** type resolves exactly as expected,
`Traceable` or not; a **generic parameter bounded `T: Traceable` in the
citing fn's own local signature** *also* resolves correctly as stale — the
compiler proves the bounded impl applies using that local where-clause as a
premise, without this crate ever reading or writing it, so the probe's local
nested scope inherits whatever bound already sits on the enclosing generics;
only an **unbounded** generic parameter — no `Traceable` bound anywhere in
scope — falls through to the fallback impl, and correctly so: an unbounded
`T` is not provably `Traceable`, and reporting it as "not stale" is the
right answer, not a missed one, for exactly the same reason the compiler
itself would refuse a `T: Traceable` call without the bound. PO ruling
2026-09-26 (marks survey) Q3 accepts a probe scoped to what a local bound
can prove; see "Decisions" and "Deferred", below.

### Facts

Measured in a spike worktree (`.claude/worktrees/r3c2-spike`, branch
`spike/r3c2d`, branched from main at `3182c8d`, removed afterward; nothing
committed to the vocab-recording branch), with a private `TMPDIR`
(`tmp-r3c2d`) on every `cargo test`/`cargo mutants`/`cargo lid-rs`
invocation, created before the spike and deleted with it. A green
`cargo test -q --lib --workspace --no-fail-fast` baseline (855 passed/0
failed/2 ignored, 158/0/1, 0/0/0, 23/0/1, 41/0/1, 10/0/1 — the same six
crates the final row below reports) was confirmed on the untouched spike
before any code changed, and again immediately before `cargo mutants` ran.

| Fact | Measured | Method |
|---|---|---|
| `#[implements(`/`#[lid_rs::implements(` attribute sites | 979 real sites (982 textual hits, less 3 that are doc-comment prose or a string literal inside a fixture-generating fn — one each in `lid-rs-macros/src/expand.rs`, `lid-rs/src/lid_rs_macros/mod.rs` and `cargo-lid-rs/src/phase/mod.rs`) | `grep -rnE '#\[(lid_rs::)?implements\(' --include='*.rs' cargo-lid-rs lid-rs-pipeline docs lid-rs-macros xtask book lid-rs lid-rs-shape` from the main checkout root (worktrees and `target` excluded by construction — the crate directories are named explicitly): 982 lines; then `grep -vE ':\s*(///\|//!\|// )'` to drop the doc-comment-prefixed lines: 979 lines, re-run against the unchanged main tree and unchanged from every earlier measurement of this count |
| `#[lid(` hits across every `*.rs` file, `tests/ui` included | 382 on the unmodified tree, 455 in the spike's final tree (73 new: the fourteen fixtures, the clippy validator's own generated fixture source string, and this change's own doc comments) — every hit outside this change's own additions is a `#[lid(free)]` derive-helper mark, doc prose, or a string literal in a derive-macro test fixture; none a compiled `#[implements]`/`#[validates]`-cited fn or parameter attribute other than this change's own fixtures | `grep -rn '#\[lid(' --include='*.rs' cargo-lid-rs lid-rs-pipeline docs lid-rs-macros xtask book lid-rs lid-rs-shape`, run against main and against the spike's final tree: 382 and 455 lines |
| `lid_rs_macros` claims in `lid-rs/src/lid_rs_macros/spec.rs`, before → after | 15 → 25 | `grep -c "derive(Spec)"` on `spec.rs`: 15 then 25; `trace.md`'s own `## lid_rs_macros` section: `Claims: 15 controlled, 0 free, 15 total.` on main, `Claims: 25 controlled, 0 free, 25 total.` in the spike's regenerated file |
| Crate-wide claim total, `trace.md`, before → after | 253 controlled, 0 free → 263 controlled, 0 free | `cargo test -q --lib -p lid-rs -- --ignored regen`, diffed against main's own `trace.md`: `-Claims: 253 controlled, 0 free, 253 total.` / `+Claims: 263 controlled, 0 free, 263 total.` |
| An attribute on a receiver | `#[allow(unused)] &self` compiles cleanly today, no warning or error; `syn::Receiver` exposes it through its own `attrs` field the same way `syn::PatType` does for a typed parameter — confirmed in this design's own working code, which reads `receiver.attrs` in `take_receiver_mark` and successfully locates and refuses a real `#[lid(untraced)] &self` in `fail/receiver_mark.rs` (`AMarkOnAReceiverFailsToCompile`) | a standalone scratch crate, `cargo build --offline` on `impl Widget { pub fn traced(#[allow(unused)] &self) {} }`: exits 0, no output; separately, the spike's own `fail/receiver_mark.rs` fixture, whose refusal (`lid-rs: \`#[lid(...)]\` cannot mark \`self\``, pinned in "Validation", below) is reached only because `take_receiver_mark` actually finds the attribute on `receiver.attrs` |
| Autoref specialisation, one autoref | fallback wins regardless of the bound: `RemoveTheUntracedMarkThisParameterIsTraceable` is never constructed (`never constructed` dead-code warning), and `let _: __LidUntraced = resolved;` type-checks for all four cases | a standalone scratch crate outside this workspace, the same two traits/impls as `stale_check_block` but called through a single `&`, `cargo run -q`: `concrete Traceable (u32): resolved to the fallback (__LidUntraced), type_name=u32` / `concrete non-Traceable: resolved to the fallback (__LidUntraced), type_name=autoref_one_ref::NotTraceable` / `bounded generic (T: Traceable, instantiated u32): resolved to the fallback (__LidUntraced) even with T: Traceable in local scope` / `unbounded generic (no bound, instantiated NotTraceable): resolved to the fallback (__LidUntraced), as expected with no bound` |
| Autoref specialisation, two autorefs (`(&&PhantomData::<T>).method()`) | the `Traceable`-bounded impl wins for a concrete `Traceable` type and for a generic parameter bounded `T: Traceable` in the probing fn's own local signature; the fallback wins for a concrete non-`Traceable` type and for an unbounded generic, regardless of instantiation | the same standalone crate; the bounded-generic case is evidence for PO ruling 2026-09-26 (mark vocabulary review) A2 |
| `#[lid(untraced)]` on an `#[implements]`-cited fn's parameter, or on a receiver, at main `3182c8d` (no mark-vocabulary code exists there) | fails to compile with rustc's own generic resolution error, not any diagnostic this vocabulary writes: `error: cannot find attribute \`lid\` in this scope` / `= note: \`lid\` is an attribute that can be used by the derive macro \`Spec\`, you might be missing a \`derive\` attribute`, spanned on the word `lid` itself in both cases | a standalone scratch crate outside this workspace, a path dependency on the **vocab-recording checkout's own, unmodified** `lid-rs`, `cargo build --offline`, once for a marked parameter and once for a marked receiver — evidence that each of the five reworded failure claims below is false at main, since `#[implements]` there never inspects, strips, or reports on a `#[lid(...)]` attribute at all (PO ruling 2026-09-27 (mark vocabulary review 3) Advisory 1) |
| `cargo lid-rs shape` report, `lid-rs-macros/docs/intent/shape.md` and `lid-rs/docs/intent/shape.md` | byte-identical before and after (`git status --short` on both files in the spike: no output); the twenty-six mark-vocabulary functions carry 0 findings by name | `cargo run -q -p cargo-lid-rs -- shape` on the spike's final tree, output grepped for every one of the twenty-six function names: no match |
| `cargo lid-rs conform` | 226 → 236; 10 new `S2-op` findings, one per new claim, each reading `S2-op: the actor crate::implements cannot be joined against any in-crate implementer` (`crate::validates` for `AMarkOnAValidatesCitationFailsToCompile`, quoted below), nothing else changed | `cargo run -q -p cargo-lid-rs -- conform`, counted with `grep -c "^"`: `226` on the vocab-recording checkout (main, unmodified), `236` on the spike's final tree; one new finding quoted directly: `` lid_rs::lid_rs_macros::spec::AMarkOnAValidatesCitationFailsToCompile: S2-op: the actor crate::validates cannot be joined against any in-crate implementer `` |
| Claim-compile check | exits 0: `` Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.39s `` | `cargo check -p lid-rs-macros -p lid-rs --lib`, over the real `spec.rs` carrying all ten claim structs as plain unit structs with `#[derive(Spec)]` — no isolated paste-in needed, since a claim struct's own compilation depends on nothing this change adds |
| `cargo check --all-targets`, final tree | exits 0 across every workspace crate | run against the spike's final state |
| `cargo clippy -q --all-targets -- -D warnings`, final tree | exits 0, no output | run against the spike's final state |
| `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -q --no-deps --document-private-items` | exits 0 on both trees; 354 `warning:` lines on each (one representative line: `` warning: public documentation for `package_invocation` links to private item `package_every_member_invocation` ``), and `diff` of the two full outputs is empty — byte-identical, including every pre-existing, unrelated warning in `lid-rs-pipeline`, not denied and not touched by this change | run against the spike's final tree and against main, each redirected to a file, `grep -c "^warning:"` on each (354, 354), then `diff` of the two files: exit 0, 0 lines |
| `cargo test -q --lib --workspace --no-fail-fast` | 1087 passed, 0 failed, 6 ignored, across every crate with lib tests: `lid-rs` 158/0/1, `lid-rs-macros` 0/0/0, `cargo-lid-rs` 855/0/2, `lid-rs-shape` 41/0/1, `xtask` 10/0/1, `lid-rs-pipeline` 23/0/1 — `cargo-lid-rs`'s own 855 is unchanged from the pre-change baseline above (its phase tests compile scratch projects through `lid-rs-macros`) | run per-crate and as one `--workspace` invocation, both green, after regenerating `trace.md`; each count read directly from `test result: ok. N passed; 0 failed; M ignored…` |
| Trybuild harness, `tests/ui/mark/{pass,fail}` | 5 `pass/` and 9 `fail/` fixtures, all green, quoted per-fixture diagnostic in "Validation", below | `TRYBUILD=overwrite cargo test -q -p lid-rs --lib -- lid_rs_macros::tests::a_stale_mark_on_a_traceable_parameter_fails_to_compile --nocapture`: `test result: ok. 1 passed; 0 failed; 0 ignored…`, then re-run without `overwrite` (unchanged) |
| `workspace_lints_table`'s own extraction, printed and diffed | empty diff against the root table with the prefix rewritten by an independent `sed` extraction (not the function's own logic) | temporary `eprintln!` print of `workspace_lints_table()`, `cargo test -q -p lid-rs --lib -- lid_rs_macros::tests::measurement_print_workspace_lints_table --nocapture --exact`: `` [lints.rust]\nmissing_docs = "deny"\n\n[lints.rustdoc]\nbroken_intra_doc_links = "deny"\n\n[lints.clippy]\ncognitive_complexity = "warn"\nfn_params_excessive_bools = "warn"\ntoo_many_lines = "warn"\nwildcard_enum_match_arm = "deny"\nmissing_docs_in_private_items = "warn" ``, `test result: ok. 1 passed; 0 failed; 0 ignored…`; separately, `sed -n '31,43p' Cargo.toml \| sed 's/^\[workspace\.lints\./[lints./'` over the real root manifest, `diff` against the function's own printed output: exit 0, empty |
| Clippy scratch-crate validator, green at final state | red at the Phase 3 state (`stale_check_block` still `todo!()`), confirmed by "Phase 3-to-5 red state", below, which this same validator independently reaches | `cargo test -q -p lid-rs --lib -- lid_rs_macros::tests::a_marked_parameter_compiles_under_no_warnings --nocapture`: `test result: ok. 1 passed; 0 failed; 0 ignored…` at the final state; panicked with `not yet implemented: stale_check_block` at the Phase 3 state ("Phase 3-to-5 red state", below, quotes the panic in full) |
| Clippy scratch-crate validator | green, with **no `#[allow]` beyond the registration static's** in the mark vocabulary's own generated code | `cargo test -q -p lid-rs --lib -- lid_rs_macros::tests::a_marked_parameter_compiles_under_no_warnings --nocapture`: `test result: ok. 1 passed; 0 failed; 0 ignored…`; `grep -n "#\[allow" lid-rs-macros/src/expand.rs`: the only hit inside the mark vocabulary's own code is `mark_registration`'s `#[allow(missing_docs, clippy::missing_docs_in_private_items)]`, the same exemption `edge_registration`/`outcome_registration` already carry; `warnings = "deny"`, spliced into the fixture's own `[lints.rust]` after the extracted root table, is accepted by cargo (measured: the fixture builds and its `cargo clippy` run exits 0 under it, no separate `-- -D warnings` needed or reachable — `cargo_in_fixture` appends `--offline` after its own `args`, so a trailing `-- -D warnings` would land after a `--` separator and break cargo's own flag parsing; the Facts claim of that exact command line is dropped for this reason) |
| Clippy scratch-crate validator, widened to four parameter shapes (PO ruling 2026-09-27 (mark vocabulary Phase 5 vacuity review) W1) | RED at the Phase 3/5 state (all six leaves `todo!()`), GREEN once the six leaves carry their "Design" bodies, and RED again with one warning deliberately injected into one of the three widened shapes, confirming the validator actually exercises all four, not only the pre-existing concrete one | measured in a throwaway worktree (`git worktree add --detach .claude/worktrees/mark-vocab-measure caf71ba`, removed afterward; nothing committed to the vocab-recording branch), a private `TMPDIR` on every invocation. RED: `TMPDIR=<private> cargo test -q -p lid-rs --lib -- lid_rs_macros::tests::a_marked_parameter_compiles_under_no_warnings --nocapture` panics: `` thread 'lid_rs_macros::tests::a_marked_parameter_compiles_under_no_warnings' (101588496) panicked at lid-rs/src/lid_rs_macros/mod.rs:216:9:\nmark fixture failed to build:\n…\n= help: message: not yet implemented: stale_check_block `` (the concrete and the unbounded-generic shapes reach `stale_check_block`, the `impl Trait` and the fn shapes reach `mark_registration`, the `mut`-bound shape reaches `stale_check_block` — five distinct panics, one per `#[implements]` item, none a missing pin). GREEN, same command, once the six leaves in `expand.rs` carry the "Design" section's bodies verbatim: `` test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 158 filtered out; finished in 1.74s ``. Injected-warning check: an unused local (`let injected_unused = 0;`) added inside the widened `unbounded_generic` fn's own body (the fixture source `write_mark_fixture` generates, not this repo's own code), same command, RED again: `` thread '…a_marked_parameter_compiles_under_no_warnings' (101593999) panicked at lid-rs/src/lid_rs_macros/mod.rs:216:9:\nmark fixture failed to build:\n…\nerror: unused variable: `injected_unused`\n  --> src/lib.rs:27:9\n…\n= note: `-D unused-variables` implied by `-D warnings` ``; injection removed, same command green again (`test result: ok. 1 passed…`, unchanged) |
| Phase 3-to-5 red state, WITHOUT pins, quoted per fixture | confirmed: with exactly `refuse_non_identifier_pattern`, `unknown_mark`, `mark_registration`, `stale_check_block`, `refuse_mark_under_validates` and `refuse_receiver_mark` stubbed `todo!("<own name>")` (every dispatch/composition function, `param_identifier` included, left complete), `cargo clippy --all-targets -- -D warnings` still exits 0 (no dead code); running the harness (`TMPDIR=<private> cargo test -q -p lid-rs --lib -- lid_rs_macros::tests::a_stale_mark_on_a_traceable_parameter_fails_to_compile --nocapture`, no `TRYBUILD` variable) shows: `pass/impl_trait_param.rs` and `pass/marked_fn.rs` on `= help: message: not yet implemented: mark_registration`; `pass/marked_param.rs`, `pass/mut_param.rs` and `pass/unbounded_generic.rs` on `= help: message: not yet implemented: stale_check_block`; `fail/misplaced_fn_mark.rs`, `fail/misplaced_param_mark.rs`, `fail/unknown_fn_mark.rs` and `fail/unknown_param_mark.rs` on `= help: message: not yet implemented: unknown_mark`; `fail/non_identifier_param.rs` on `= help: message: not yet implemented: refuse_non_identifier_pattern`; `fail/receiver_mark.rs` on `= help: message: not yet implemented: refuse_receiver_mark`; `fail/stale_mark.rs` on `= help: message: not yet implemented: stale_check_block`; `fail/validates_mark.rs` and `fail/validates_param_mark.rs` on `= help: message: not yet implemented: refuse_mark_under_validates`; the run's own summary line reads `5 of 14 tests failed` (the five `pass/` fixtures; trybuild counts a `compile_fail` fixture with no pin as `wip`, not failed, regardless of cause) — every fixture is red for its own behaviour, not only for a missing pin, with one named exception: `pass/impl_trait_param.rs` is red on `mark_registration`, the same neighbour leaf `pass/marked_fn.rs` also reaches, never on anything specific to its own decision (that the stale probe must not run at all) — `unascribable`'s own filter is already complete before Phase 3 begins, so that decision has no red/green witness of its own here at all; its only guard is Check 12's `!`-deletion mutant on `stale_check_blocks` ("Check 12", below). Reverted, all 14 pass green again (measured, row above) | temporarily stubbing the six leaves in the spike, with every existing `.stderr` under `lid-rs/tests/ui/mark` deleted first (so no pin from a prior green run could paper over a fixture's own red), `cargo test -q -p lid-rs --lib -- lid_rs_macros::tests::a_stale_mark_on_a_traceable_parameter_fails_to_compile --nocapture` — **without** `TRYBUILD=overwrite`, which would itself write the missing pins and silently turn every `fail/` fixture's own red into a `wip` pass (trybuild 1.0.120's `run.rs:88-104`: a `compile_fail` fixture with no pin returns `Outcome::CreatedWip`, which is not counted in `failures`, so it is not "failed" either way); output read directly, `wip/*.stderr` files this run wrote under `target/` deleted before restoring the leaves; the clippy validator independently confirmed red at the same state (`thread '…a_marked_parameter_compiles_under_no_warnings' panicked … mark fixture failed to build: … = help: message: not yet implemented: stale_check_block` then `… mark_registration`, both from the two `#[implements]` items in its own generated fixture) |
| Check 12 (`` cargo mutants --baseline skip -f lid-rs-macros/src/expand.rs -F <the 26 function names, `cite_fn` included> -- -p lid-rs --lib ``, a private `TMPDIR`) | caught/unviable/missed counts and per-function breakdown in "Check 12", below | "Check 12", below |
| No cascade | confirmed: one hit, zero for the other four fragments | `` git ls-tree -r --name-only HEAD -- lid-rs/tests/ui \| grep '\.stderr$' \| xargs grep -nE 'takes only\|RemoveTheUntracedMarkThisParameterIsTraceable\|plain parameter identifier\|cannot mark\|traced boundary' `` on main (scoped to pinned diagnostics, not fixture source doc-comments; run directly against `main`, not the torn-down spike, since these files are unaffected by anything this change adds): `` lid-rs/tests/ui/claim/fail/mark.stderr:1:error: lid-rs: the mark takes only the word `free`: loose `` — a pre-existing, unrelated derive-level `#[lid(free)]`-vs-anything-else refusal in `claim::mod::mark_content`, a different function, a different attribute position (a struct's own derive attribute, never a fn or a parameter), and different wording from any diagnostic this change adds; the other four fragments: zero hits |
| `cargo-lid-rs`'s own test suite | 855 passed, 2 ignored, 0 failed, unchanged from the pre-change baseline (row above); `git status --short -- cargo-lid-rs/` in the spike shows no changes to that crate at any point in this work | this change touches no file under `cargo-lid-rs/`; measured as part of the workspace test run above, not separately re-derived |
| Three Check 12 mutants, applied individually against the real pins (not a stub state) | `refuse_validates_marks` forced to `Ok(Vec::new())` unconditionally: `2 of 14 tests failed`, `validates_mark.rs` and `validates_param_mark.rs` both `mismatch` (`EXPECTED`: this crate's own message; `ACTUAL`: rustc's `` cannot find attribute `lid` in this scope ``) — the unstripped mark still fails rustc, just with the wrong message, which the pin (not the compiler) catches; `take_receiver_mark` forced to `Ok(None)` unconditionally: `1 of 14 tests failed`, `receiver_mark.rs` `mismatch`, the identical shape; `stale_check_blocks` forced to `Vec::new()` unconditionally (genuinely different, since `take_marks` already stripped the attribute before this function runs): `1 of 14 tests failed`, `stale_mark.rs` reports `error` with `Expected test case to fail to compile, but it succeeded.` — no diagnostic to mismatch against, because the fixture actually compiles; trybuild's own `compile_fail` expectation is what catches it, not the pin | each mutation applied by hand to one function at a time in the spike, with the nine real `.stderr` pins already regenerated and present, then `cargo test -q -p lid-rs --lib -- lid_rs_macros::tests::a_stale_mark_on_a_traceable_parameter_fails_to_compile --nocapture`, output read directly, reverted before the next; `find_validates_mark`'s own "always `None`" mutation reaches `refuse_validates_marks`'s identical `None` arm, so it is not separately re-run |

### Design

```rust,ignore
// ---- Mark vocabulary (owner decision Q17 A) ------------------------------
//
// `#[lid(untraced)]` on a parameter and `#[lid(untyped_error)]` on a fn are
// consumed by `#[implements]` alone: a mark names a traced boundary, and
// `#[validates]` cites a test, not one, so `#[validates]` refuses any mark
// it finds — on the fn, on a parameter, or on a receiver — with its own
// diagnostic, never stripping it. Each mark `#[implements]` consumes
// registers one `::lid_rs::Mark` into `::lid_rs::MARKS`, and a parameter's
// mark is refused at compile time when its declared type is already
// `::lid_rs::Traceable` — the exemption would no longer be doing anything
// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark vocabulary)").

/// The marks a cited fn carries, consumed and ready to register: whether its
/// own `#[lid(untyped_error)]` was present, and each parameter's identifier
/// and declared type for a `#[lid(untraced)]` found on it, in signature
/// order.
struct Marks {
    /// Whether the fn itself carried `#[lid(untyped_error)]`.
    fn_mark: bool,
    /// One `(identifier, type)` per parameter that carried
    /// `#[lid(untraced)]`.
    params: Vec<(String, syn::Type)>,
}

/// Strips every `#[lid(...)]` mark `f` carries and answers the registrations
/// and stale-mark checks they ask for, for `#[implements]`; refuses any mark
/// found under `#[validates]` instead of stripping it.
fn mark_statements(f: &mut ItemFn, verb: &Verb, item_expr: &TokenStream) -> syn::Result<Vec<TokenStream>> {
    match verb {
        Verb::Validates => refuse_validates_marks(f),
        Verb::Implements => marks_for_implements(f, item_expr),
    }
}

/// [`mark_statements`]'s `#[validates]` case: answers `Ok(Vec::new())` when
/// neither the fn nor any of its parameters carries a `#[lid(...)]` mark —
/// true of every `#[validates]` site today ("Facts", above) — and refuses
/// the first one found otherwise.
fn refuse_validates_marks(f: &ItemFn) -> syn::Result<Vec<TokenStream>> {
    match find_validates_mark(f) {
        None => Ok(Vec::new()),
        Some(attr) => Err(refuse_mark_under_validates(attr)),
    }
}

/// The first `#[lid(...)]` attribute `f` itself or any of its parameters —
/// receiver included — carries, if any.
fn find_validates_mark(f: &ItemFn) -> Option<&Attribute> {
    lid_mark(&f.attrs).map(|i| &f.attrs[i]).or_else(|| f.sig.inputs.iter().find_map(param_lid_mark))
}

/// The first `#[lid(...)]` attribute one signature parameter carries,
/// receiver or typed — both `syn::FnArg` variants expose `attrs`.
fn param_lid_mark(arg: &syn::FnArg) -> Option<&Attribute> {
    let attrs = match arg {
        syn::FnArg::Receiver(receiver) => &receiver.attrs,
        syn::FnArg::Typed(pat_type) => &pat_type.attrs,
    };
    lid_mark(attrs).map(|i| &attrs[i])
}

/// The error a `#[lid(...)]` mark reports under `#[validates]`: the genuine
/// new content behind `AMarkOnAValidatesCitationFailsToCompile`.
fn refuse_mark_under_validates(attr: &Attribute) -> syn::Error {
    syn::Error::new_spanned(
        attr,
        "lid-rs: `#[lid(...)]` marks a traced boundary; `#[validates]` cites a test, not one — remove the mark",
    )
}

/// [`mark_statements`]'s `#[implements]` case: consumes both mark kinds, then
/// answers one stale-mark check per marked parameter whose type the probe
/// can reach, followed by one registration per consumed mark — the stale
/// check computed first, so a marked parameter with an ascribable type
/// reaches its own stale-check leaf before registration ever runs for it.
fn marks_for_implements(f: &mut ItemFn, item_expr: &TokenStream) -> syn::Result<Vec<TokenStream>> {
    let marks = take_marks(f)?;
    let mut statements = stale_check_blocks(&marks.params);
    statements.extend(mark_registrations(item_expr, &marks));
    Ok(statements)
}

/// Strips `f`'s own mark attributes: `#[lid(untyped_error)]` from the fn
/// itself, then `#[lid(untraced)]` from each of its parameters.
fn take_marks(f: &mut ItemFn) -> syn::Result<Marks> {
    let fn_mark = take_fn_mark(&mut f.attrs)?;
    let params = take_param_marks(&mut f.sig)?;
    Ok(Marks { fn_mark, params })
}

/// The index of the first `#[lid(...)]` attribute in `attrs`, if any. A
/// second `#[lid(...)]` on the same item is never inspected: only the
/// first is ever found, whichever verb is expanding, so a second one
/// survives into the emitted item and reaches rustc's own "cannot find
/// attribute" resolution unstripped — this is the one case in the whole
/// design that is genuinely passive, not `#[validates]`'s own normal
/// handling, which actively refuses the first mark it finds with its own
/// diagnostic rather than leaving anything unconsumed
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark vocabulary)").
fn lid_mark(attrs: &[Attribute]) -> Option<usize> {
    attrs.iter().position(|attr| attr.path().is_ident("lid"))
}

/// A `#[lid(...)]` attribute's one word — the tokens between its
/// parentheses — or the empty string when it carries none.
fn mark_word(attr: &Attribute) -> String {
    attr.meta.require_list().map(|list| list.tokens.to_string()).unwrap_or_default()
}

/// The error a `#[lid(...)]` mark reports when its one word is not the one
/// word its position accepts: the author's own text, spanned at the
/// attribute.
fn unknown_mark(attr: &Attribute, allowed: &str) -> syn::Error {
    syn::Error::new_spanned(attr, format!("lid-rs: `#[lid(...)]` here takes only `{allowed}`, found `{}`", mark_word(attr)))
}

/// Strips `#[lid(untyped_error)]` from a fn's own attributes, answering
/// whether it was present.
fn take_fn_mark(attrs: &mut Vec<Attribute>) -> syn::Result<bool> {
    match lid_mark(attrs) {
        None => Ok(false),
        Some(index) => finish_fn_mark(attrs.remove(index)),
    }
}

/// Validates a fn-level `#[lid(...)]`'s one word and answers `true` for it.
fn finish_fn_mark(attr: Attribute) -> syn::Result<bool> {
    match mark_word(&attr).as_str() {
        "untyped_error" => Ok(true),
        _ => Err(unknown_mark(&attr, "untyped_error")),
    }
}

/// Strips `#[lid(untraced)]` from each of a signature's parameters, answering
/// one `(identifier, type)` pair per marked parameter, in signature order.
fn take_param_marks(sig: &mut syn::Signature) -> syn::Result<Vec<(String, syn::Type)>> {
    sig.inputs
        .iter_mut()
        .map(take_one_param_mark)
        .collect::<syn::Result<Vec<_>>>()
        .map(|marks| marks.into_iter().flatten().collect())
}

/// Strips `#[lid(untraced)]` from one parameter, answering its identifier
/// and declared type when it carried the mark.
fn take_one_param_mark(arg: &mut syn::FnArg) -> syn::Result<Option<(String, syn::Type)>> {
    match arg {
        syn::FnArg::Receiver(receiver) => take_receiver_mark(receiver),
        syn::FnArg::Typed(pat_type) => take_one_typed_param_mark(pat_type),
    }
}

/// A receiver never registers a mark: `#[lid(untraced)]` on `self` is
/// refused outright rather than stripped and recorded, since `self` names no
/// caller-visible parameter identity worth burning down separately from the
/// method itself. Refused, not silently unconsumed, because `syn::Receiver`
/// admits outer attributes exactly like a typed parameter does (measured:
/// `#[allow(unused)] &self` compiles today, "Facts", above), so leaving it
/// unstripped would reach rustc's own unrelated resolution failure in place
/// of a diagnostic this vocabulary wrote — the genuine new content behind
/// `AMarkOnAReceiverFailsToCompile`.
fn take_receiver_mark(receiver: &mut syn::Receiver) -> syn::Result<Option<(String, syn::Type)>> {
    match lid_mark(&receiver.attrs) {
        None => Ok(None),
        Some(index) => Err(refuse_receiver_mark(receiver.attrs.remove(index))),
    }
}

/// The error a `#[lid(...)]` mark reports on a receiver.
fn refuse_receiver_mark(attr: Attribute) -> syn::Error {
    syn::Error::new_spanned(attr, "lid-rs: `#[lid(...)]` cannot mark `self`")
}

/// Strips `#[lid(untraced)]` from one typed parameter, answering its
/// identifier and declared type when it carried the mark.
fn take_one_typed_param_mark(pat_type: &mut syn::PatType) -> syn::Result<Option<(String, syn::Type)>> {
    match lid_mark(&pat_type.attrs) {
        None => Ok(None),
        Some(index) => finish_param_mark(pat_type.attrs.remove(index), &pat_type.pat, &pat_type.ty),
    }
}

/// Validates a parameter-level `#[lid(...)]`'s one word and answers the
/// parameter's own identifier and its declared type.
fn finish_param_mark(attr: Attribute, pat: &syn::Pat, ty: &syn::Type) -> syn::Result<Option<(String, syn::Type)>> {
    match mark_word(&attr).as_str() {
        "untraced" => Ok(Some((param_identifier(pat)?, ty.clone()))),
        _ => Err(unknown_mark(&attr, "untraced")),
    }
}

/// A marked parameter's own identifier: an identifier pattern with no
/// sub-pattern, `mut`/`ref` dropped, refusing every other pattern shape —
/// `Mark::param` names an identifier (`lid-rs/src/registry/mod.rs:74`), and
/// a tuple, a struct, or a wildcard pattern has none. Pinned for `mut`
/// (`pass/mut_param.rs`, "Validation", below); `ref` takes the identical
/// `syn::Pat::Ident` branch and is not fixtured separately, since it would
/// exercise the same code path, not a different one. Complete at Phase 3:
/// the decision — is `pat` a plain identifier pattern with no sub-pattern —
/// needs nothing this change has not already built; only its refusal,
/// [`refuse_non_identifier_pattern`], is genuinely new content.
fn param_identifier(pat: &syn::Pat) -> syn::Result<String> {
    if let syn::Pat::Ident(ident) = pat
        && ident.subpat.is_none()
    {
        return Ok(ident.ident.to_string());
    }
    Err(refuse_non_identifier_pattern(pat))
}

/// The error a `#[lid(untraced)]` mark reports when its parameter's own
/// pattern is not an identifier pattern without a subpattern: the genuine
/// new content behind `AMarkOnANonIdentifierParameterFailsToCompile`.
fn refuse_non_identifier_pattern(pat: &syn::Pat) -> syn::Error {
    syn::Error::new_spanned(pat, "lid-rs: `#[lid(untraced)]` names a plain parameter identifier, not a pattern")
}

/// One mark's registration: a `const _` block registering `kind` into
/// `::lid_rs::MARKS`, naming `item_expr` and `param` — the same wrapped-scope
/// form [`edge_registration`] already uses for `Edge`
/// (`lid-rs/src/registry/lld.md`).
fn mark_registration(kind: TokenStream, item_expr: &TokenStream, param: &str) -> TokenStream {
    quote! {
        const _: () = {
            #[allow(missing_docs, clippy::missing_docs_in_private_items)]
            #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::MARKS)]
            #[linkme(crate = ::lid_rs::__private::linkme)]
            static MARK: ::lid_rs::Mark = ::lid_rs::Mark {
                kind: #kind,
                item: #item_expr,
                param: #param,
                file: file!(),
                line: line!(),
            };
        };
    }
}

/// Every mark registration a cited fn's own marks ask for: one for the fn
/// mark when [`Marks::fn_mark`], and one per entry of [`Marks::params`].
fn mark_registrations(item_expr: &TokenStream, marks: &Marks) -> Vec<TokenStream> {
    let mut registrations = param_mark_registrations(item_expr, &marks.params);
    if marks.fn_mark {
        registrations.push(mark_registration(quote!(::lid_rs::MarkKind::UntypedError), item_expr, ""));
    }
    registrations
}

/// One registration per marked parameter.
fn param_mark_registrations(item_expr: &TokenStream, params: &[(String, syn::Type)]) -> Vec<TokenStream> {
    params
        .iter()
        .map(|(name, _)| mark_registration(quote!(::lid_rs::MarkKind::Untraced), item_expr, name))
        .collect()
}

/// One stale-mark check per marked parameter whose type the probe can
/// reach. `unascribable` — the same reader `fake_return_edge` already uses
/// — filters out a type whose tokens hold `impl` anywhere (argument-position
/// `impl Trait`, illegal inside `PhantomData<..>`, `E0562`) or `!` anywhere
/// (the never type, also illegal there, `E0658`, and any type macro, since
/// its own invocation syntax always carries a `!` and its expansion cannot
/// be seen without expanding it — README constraint 2 forbids that): a
/// stale mark on such a type still registers, only the stale probe does not
/// run (owner decision Q17 A; "Decisions", `lid-rs-macros/src/lld.md`,
/// "Amendment 2026-09-26 (mark vocabulary)").
fn stale_check_blocks(params: &[(String, syn::Type)]) -> Vec<TokenStream> {
    params.iter().filter(|(_, ty)| !unascribable(ty)).map(|(_, ty)| stale_check_block(ty)).collect()
}

/// The compile-time check a stale `#[lid(untraced)]` mark fails: whether `ty`
/// implements `` `::lid_rs::Traceable` `` (a link here would name nothing —
/// this crate does not depend on `lid-rs`), read by autoref specialisation rather
/// than by a trait bound this crate cannot write over the citing fn's own
/// generics. Scoped in its own block so two marked parameters in one fn
/// share no local item name.
///
/// `PhantomData<ty>` stands in for a value of the parameter's own type, so the
/// check needs no runtime value and no identifier — only the type `ty` names.
/// Two traits share one method name, `__lid_stale_check`, each implemented
/// once: on `&PhantomData<T>` for `T: Traceable`, and on `PhantomData<T>` for
/// every `T`. Calling it through two autorefs,
/// `(&&PhantomData::<ty>).__lid_stale_check()`, reaches the one-reference
/// impl — the `Traceable`-bounded one — before the bare one, so the
/// assignment below type-checks only when `ty` does not implement
/// `Traceable`. Measured directly (a standalone crate outside this
/// workspace, `lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark
/// vocabulary)", Facts): one autoref picks the bare impl every time,
/// regardless of the bound, and two picks the bounded one exactly when the
/// compiler can prove it applies — which holds for a concrete `Traceable`
/// type *and* for a generic parameter this probe's own enclosing fn already
/// bounds `T: Traceable`, since the compiler proves the bounded impl using
/// that local where-clause as its premise; only a `ty` naming an unbounded
/// generic parameter resolves through the fallback, correctly, since it is
/// not provably `Traceable` (`lid-rs-macros/src/lld.md`, "Amendment
/// 2026-09-26 (mark vocabulary)", Decisions).
fn stale_check_block(ty: &syn::Type) -> TokenStream {
    quote! {
        {
            struct __LidUntraced;
            struct RemoveTheUntracedMarkThisParameterIsTraceable;

            trait __LidViaTraceable {
                fn __lid_stale_check(&self) -> RemoveTheUntracedMarkThisParameterIsTraceable;
            }
            impl<__LidT: ::lid_rs::Traceable> __LidViaTraceable for &::core::marker::PhantomData<__LidT> {
                fn __lid_stale_check(&self) -> RemoveTheUntracedMarkThisParameterIsTraceable {
                    RemoveTheUntracedMarkThisParameterIsTraceable
                }
            }

            trait __LidViaFallback {
                fn __lid_stale_check(&self) -> __LidUntraced;
            }
            impl<__LidT> __LidViaFallback for ::core::marker::PhantomData<__LidT> {
                fn __lid_stale_check(&self) -> __LidUntraced {
                    __LidUntraced
                }
            }

            let _: __LidUntraced = (&&::core::marker::PhantomData::<#ty>).__lid_stale_check();
        }
    }
}
```

`cite_fn` calls `mark_statements` once, ahead of the existing per-spec edge
registrations, and inserts every statement it returns at the top of the
body, in the same `f.block.stmts.insert(0, ..)` form the edge registrations
already use:

```rust,ignore
fn cite_fn(mut f: ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<TokenStream> {
    refuse_async(&f.sig, verb)?;
    let item_expr = item_path_expr(&f.sig.ident);
    let marks = mark_statements(&mut f, verb, &item_expr)?;
    f.block = Box::new(observed(&f, paths, verb));
    for path in paths {
        let registration = edge_registration(verb, path, &item_expr);
        f.block.stmts.insert(0, parse_quote!(#registration));
    }
    for statement in marks {
        f.block.stmts.insert(0, parse_quote!(#statement));
    }
    f.attrs.extend(doc_attrs(&f.sig.ident, verb, paths));
    Ok(f.into_token_stream())
}
```

`mark_statements` runs before `f.block` is replaced by `observed`'s wrapping,
so it strips the attributes and reads the original signature; the marks
themselves never reach the emitted fn, which is what lets it compile under
`-D warnings` with no unknown-attribute error.

**A second `#[lid(...)]` on one item** (PO ruling 2026-09-26 (mark
vocabulary review) A4(d)): `lid_mark` finds only the *first* `#[lid(...)]`
on an item's attribute list, so a second one is never located, never
stripped, and survives into the emitted item, reaching rustc's own "cannot
find attribute" resolution once expansion is done — the one case in this
design that is genuinely passive rather than a diagnostic this crate wrote.
It gets no claim of its own: no existing fixture's mark position is doubled,
and a dedicated fixture would prove only that the same, single-attribute
lookup `lid_mark` already is does not somehow also find a second one — not a
different decision.

**Self, stated explicitly** (PO ruling 2026-09-27 (mark vocabulary review 2)
Advisory 5): `syn::Receiver` admits outer attributes exactly like a typed
parameter does (measured, "Facts", above), so `#[lid(untraced)]` on `self`
is not syntactically inert. Left
unstripped, it would reach the same passive rustc resolution failure a
second mark does — but `self` names no caller-visible parameter identity
worth burning down separately from the method itself, so `take_receiver_mark`
refuses it outright with its own diagnostic instead of leaving it unconsumed:
`AMarkOnAReceiverFailsToCompile`, its own claim and its own fixture
(`fail/receiver_mark.rs`, "Validation", below), the genuinely new leaf
`refuse_receiver_mark`.

**Placement, below `#[implements]`** (PO ruling 2026-09-26 (mark vocabulary
review) A4(c)): every fixture in this change writes the fn-level mark below
`#[implements]` —

```rust,ignore
#[lid_rs::implements(spec::FixtureClaim)]
#[lid(untyped_error)]
fn traced() -> Result<(), String> { .. }
```

— because attribute macros expand outside-in: written *above* `#[implements]`,
`#[lid(...)]` is the outer attribute, and rustc tries to resolve it as a
macro before `#[implements]` ever runs, failing with the same "cannot find
attribute" error an unconsumed second mark reaches, for an unrelated reason
(resolution order, not consumption). Below `#[implements]`, `#[lid(...)]` is
an inert derive-helper-shaped attribute the *expansion* consumes as a token
in `f.attrs`, never a macro rustc itself tries to resolve first.
`AMarkedFnCompilesUnderNoWarnings` names this placement explicitly.

### Shape

Measured shape-clean: `cargo lid-rs shape`'s report is byte-identical before
and after this design, so every row below carries 0 findings.

| Item | Role |
|---|---|
| `Marks` | Data: a cited fn's consumed marks, ready to register. |
| `mark_statements` | Flow: one decision, over `verb` — delegated to `refuse_validates_marks` for `#[validates]`, to `marks_for_implements` for `#[implements]`. |
| `refuse_validates_marks` | Flow: one decision, over whether `find_validates_mark` answers `Some`. |
| `find_validates_mark` | Leaf: one lookup over the fn's own attributes and its parameters, no decision of its own. |
| `param_lid_mark` | Leaf: one lookup, dispatching structurally (not a decision: both `syn::FnArg` arms answer the same shape) to read either variant's `attrs`. |
| `refuse_mark_under_validates` | Leaf: pure construction, the genuine new content behind `AMarkOnAValidatesCitationFailsToCompile`. |
| `marks_for_implements` | Leaf: composes `take_marks`, `mark_registrations` and `stale_check_blocks`; no decision of its own. |
| `take_marks` | Leaf: composes `take_fn_mark` and `take_param_marks`. |
| `lid_mark` | Leaf: one lookup, no decision. |
| `mark_word` | Leaf: one extraction, no decision. |
| `unknown_mark` | Leaf: pure construction, the genuine new content behind `AMarkWordItsPositionDoesNotAcceptFailsToCompile`. |
| `take_fn_mark` | Flow: one decision, over `Option<usize>` — absent or found. |
| `finish_fn_mark` | Flow: one decision, over the mark's one word. |
| `take_param_marks` | Leaf: iterator composition over `take_one_param_mark`, no decision of its own. |
| `take_one_param_mark` | Flow: one decision, over `syn::FnArg` — a receiver or a typed parameter. |
| `take_receiver_mark` | Flow: one decision, over `Option<usize>` — absent or found. |
| `refuse_receiver_mark` | Leaf: pure construction, the genuine new content behind `AMarkOnAReceiverFailsToCompile`. |
| `take_one_typed_param_mark` | Flow: one decision, over `Option<usize>`. |
| `finish_param_mark` | Flow: one decision, over the mark's one word. |
| `param_identifier` | Flow: one decision (a let-chain, not a `match`, so no wildcard arm over `syn::Pat`'s own non-exhaustive variants), over whether `pat` is a plain identifier with no sub-pattern, delegating the false arm to `refuse_non_identifier_pattern`. |
| `refuse_non_identifier_pattern` | Leaf: pure construction, the genuine new content behind `AMarkOnANonIdentifierParameterFailsToCompile`. |
| `mark_registration` | Leaf: pure construction, the genuine new content behind `AnUntracedMarkRegistersItsItemAndParameter` and `AnUntypedErrorMarkRegistersItsItemAlone`. |
| `mark_registrations` | Flow: one decision, over `Marks::fn_mark`, composing `param_mark_registrations`. |
| `param_mark_registrations` | Leaf: iterator composition over `mark_registration`, no decision of its own. |
| `stale_check_blocks` | Leaf: iterator composition, filtered by `unascribable`, over `stale_check_block`; the filter is the genuine new content behind `AnArgumentPositionImplTraitParameterSkipsTheStaleProbe`. |
| `stale_check_block` | Leaf: pure construction, the genuine new content behind `AStaleMarkOnATraceableParameterFailsToCompile`. |

### Phase 2: exact text

Append to `lid-rs/src/lid_rs_macros/spec.rs`, after
`AppendedDocLinesStayCheckedForBrokenLinks` — this is new vocabulary, not a
reworded claim, so nothing already registered by an existing struct is
touched. Ten claims; eight name only `implements`/`validates` (`macro@`, an
operation link) in their head, the same shape `AsyncCitationsFailToCompile`
already takes, with no subject noun of their own. The two registration
claims are the exception, not an omission (PO ruling 2026-09-27 (mark
vocabulary review 3) Advisory 9): each also names `MARKS` as its subject —
"`MARKS` shall carry one `Untraced`/`UntypedError` `Mark` …" — since what
each asserts is a change to that structure's own content, not only whether
compilation succeeds; the three-role claim model's own actor/subject/object
split applies to these two exactly as it does to any other subject-bearing
claim in this tree. The registration claim
splits in two, one per mark kind, since a fn-level and a parameter-level
registration assert a different `Mark` shape (`param` present vs. the empty
string) and a validator proving one says nothing about the other; the
mark-word claim widens to cover a *misplaced* known word too, since both
reach the same `unknown_mark` construction, and is named for what it
covers rather than for "unrecognized" alone; a claim states what a mark
under `#[validates]` does; and `AMarkOnAReceiverFailsToCompile` states what
a mark on a receiver does, each separately validated (PO ruling 2026-09-26 (mark vocabulary
review) B3, A4(a), A4(b); PO ruling 2026-09-27 (mark vocabulary review 2)
Advisory 5). Five of these are failure claims, each naming its own
diagnostic rather than "compilation shall fail" alone: at main `3182c8d`,
where none of this vocabulary's code exists, every one of the five
fixtures below already fails to compile, but only because rustc's own
"cannot find attribute `lid`" resolution rejects the mark outright
(measured, "Facts", above) — a generic failure that would make the
unqualified sentence trivially true today, since that rustc message is
*also* spanned on the mark itself, the same span each claim below names —
the span alone cannot be what makes the claim non-vacuous. One of the five,
`AStaleMarkOnATraceableParameterFailsToCompile`, names a Rust identifier
that only exists once its own leaf is written
(`RemoveTheUntracedMarkThisParameterIsTraceable`, a struct name chosen so
rustc's own type-mismatch diagnostic quotes it verbatim, "Design", above);
the other four instead each name one literal fragment of the hand-authored
message their own leaf writes — a substring rustc's generic resolution
failure never contains, since that failure's own text is fixed to
"cannot find attribute `lid` in this scope" and nothing else, regardless of
which of these four fixtures is being compiled. "Fragments named", below, quotes
main's real message against each of the four fragments, confirming none is
a substring of it — the same evidence "false at main" rests on for
`AStaleMarkOnATraceableParameterFailsToCompile` (PO ruling 2026-09-27
(mark vocabulary review 3) Advisory 1). Naming the
diagnostic each claim's own leaf writes is what keeps the sentence false
until this change's own code exists to make it true (PO ruling 2026-09-27
(mark vocabulary review 3) Advisory 1). The two "compiles under no warnings"
claims each gain a precondition, on `AsyncImplementsCitationsCompile`'s own
model: "whose only mark is …", so a fixture carrying some other,
unconsidered combination of marks is not implicitly promised anything by
either claim (PO ruling 2026-09-27 (mark vocabulary review 3) Blocking 5).

**Fragments named** (PO ruling 2026-09-27 (mark vocabulary review 3) Advisory 1): each
fragment below is a literal substring of the exact message its own leaf
writes ("Design", above — `unknown_mark`, `refuse_non_identifier_pattern`,
`refuse_mark_under_validates`, `refuse_receiver_mark`); main's own message,
quoted in full, is the same one measured row in "Facts", above, for both
the parameter and the receiver case:

| Claim | Leaf | Fragment named | Main's real message | Fragment present at main? |
|---|---|---|---|---|
| `AMarkWordItsPositionDoesNotAcceptFailsToCompile` | `unknown_mark` | `takes only` | `` error: cannot find attribute `lid` in this scope `` (measured, "Facts", above) | No |
| `AMarkOnANonIdentifierParameterFailsToCompile` | `refuse_non_identifier_pattern` | `plain parameter identifier` | `` error: cannot find attribute `lid` in this scope `` (measured, "Facts", above) | No |
| `AMarkOnAValidatesCitationFailsToCompile` | `refuse_mark_under_validates` | `traced boundary` | `` error: cannot find attribute `lid` in this scope `` (reasoned, not separately measured — below) | No |
| `AMarkOnAReceiverFailsToCompile` | `refuse_receiver_mark` | `cannot mark` | `` error: cannot find attribute `lid` in this scope `` (measured, "Facts", above) | No |

Main's message is identical across all four rows because it is rustc's own
generic attribute-resolution failure, not any diagnostic this vocabulary
writes. Two of the four configurations are directly measured, "Facts",
above: a marked parameter (covering the first two rows: a wrong word on a
parameter, and a non-identifier pattern, are both still just "a parameter
carries `#[lid(...)]`" as far as name resolution is concerned) and a marked
receiver (the fourth row). The third row, a mark under `#[validates]`, is
not separately measured — reasoned instead from the same structural fact
the measured two both confirm: at main, `#[validates]`'s own attribute
macro still runs first (it is the citation macro written on the fn), but
it has no `mark_statements` step to strip `#[lid(...)]`, so it re-emits
the fn with the mark unstripped; rustc's resolution error follows only
after that re-emission, once it goes looking for an attribute named `lid`
and finds no macro that defines one — the identical failure the two
measured cases already show, independent of what word the mark carries or
which of `#[implements]`/`#[validates]` is written on the same item. None
of the four fragments is a substring of rustc's message under
either the measured or the reasoned configuration: each claim stays false
at main until its own leaf exists to make it true.

> When `implements` is written under warnings denied on a fn whose only
> mark is `#[lid(untraced)]` on a non-receiver parameter bound to one
> identifier of a type that is not `Traceable`, compilation shall not fail.
>
> When `implements` is written under warnings denied on a fn whose only
> mark is `#[lid(untyped_error)]` below it, compilation shall not fail.
>
> When `implements` consumes a parameter's `#[lid(untraced)]`, `MARKS`
> shall carry one `Untraced` `Mark` naming the citing item and the
> parameter.
>
> When `implements` consumes a fn's `#[lid(untyped_error)]`, `MARKS` shall
> carry one `UntypedError` `Mark` naming the citing item alone.
>
> When `implements` is written on a fn whose parameter carries
> `#[lid(untraced)]` on a type whose tokens hold neither `impl` nor `!` and
> that is `Traceable`, compilation shall fail naming
> `RemoveTheUntracedMarkThisParameterIsTraceable`.
>
> When `implements` is given a `#[lid(...)]` mark on a fn or a non-receiver
> parameter whose one word is not the word its position accepts,
> compilation shall fail with one diagnostic spanned on that mark, naming
> `takes only`.
>
> When `implements` is given `#[lid(untraced)]` on a parameter whose
> pattern is not an identifier pattern without a subpattern, compilation
> shall fail with one diagnostic spanned on that pattern, naming
> `plain parameter identifier`.
>
> When `implements` consumes `#[lid(untraced)]` on a parameter whose type
> is argument-position `impl Trait`, the stale-mark probe shall not run.
>
> When `validates` is given `#[lid(...)]` on a fn or a parameter,
> compilation shall fail with one diagnostic spanned on that mark, naming
> `traced boundary`.
>
> When `implements` is given `#[lid(...)]` on a receiver, compilation
> shall fail with one diagnostic spanned on that mark, naming
> `cannot mark`.

with

```rust,ignore
/// When [`implements`](macro@crate::implements) is written under warnings
/// denied on a fn whose only mark is `#[lid(untraced)]` on a non-receiver
/// parameter bound to one identifier of a type that is not `Traceable`,
/// compilation shall not fail.
#[derive(Spec)]
pub struct AMarkedParameterCompilesUnderNoWarnings;

/// When [`implements`](macro@crate::implements) is written under warnings
/// denied on a fn whose only mark is `#[lid(untyped_error)]` below it,
/// compilation shall not fail.
#[derive(Spec)]
pub struct AMarkedFnCompilesUnderNoWarnings;

/// When [`implements`](macro@crate::implements) consumes a parameter's
/// `#[lid(untraced)]`, [`MARKS`](crate::MARKS) shall carry one `Untraced`
/// `Mark` naming the citing item and the parameter.
#[derive(Spec)]
pub struct AnUntracedMarkRegistersItsItemAndParameter;

/// When [`implements`](macro@crate::implements) consumes a fn's
/// `#[lid(untyped_error)]`, [`MARKS`](crate::MARKS) shall carry one
/// `UntypedError` `Mark` naming the citing item alone.
#[derive(Spec)]
pub struct AnUntypedErrorMarkRegistersItsItemAlone;

/// When [`implements`](macro@crate::implements) is written on a fn whose
/// parameter carries `#[lid(untraced)]` on a type whose tokens hold
/// neither `impl` nor `!` and that is `Traceable`, compilation shall fail
/// naming `RemoveTheUntracedMarkThisParameterIsTraceable`.
#[derive(Spec)]
pub struct AStaleMarkOnATraceableParameterFailsToCompile;

/// When [`implements`](macro@crate::implements) is given a `#[lid(...)]`
/// mark on a fn or a non-receiver parameter whose one word is not the word
/// its position accepts, compilation shall fail with one diagnostic
/// spanned on that mark, naming `takes only`.
#[derive(Spec)]
pub struct AMarkWordItsPositionDoesNotAcceptFailsToCompile;

/// When [`implements`](macro@crate::implements) is given `#[lid(untraced)]`
/// on a parameter whose pattern is not an identifier pattern without a
/// subpattern, compilation shall fail with one diagnostic spanned on that
/// pattern, naming `plain parameter identifier`.
#[derive(Spec)]
pub struct AMarkOnANonIdentifierParameterFailsToCompile;

/// When [`implements`](macro@crate::implements) consumes `#[lid(untraced)]`
/// on a parameter whose type is argument-position `impl Trait`, the
/// stale-mark probe shall not run.
#[derive(Spec)]
pub struct AnArgumentPositionImplTraitParameterSkipsTheStaleProbe;

/// When [`validates`](macro@crate::validates) is given `#[lid(...)]` on a
/// fn or a parameter, compilation shall fail with one diagnostic spanned on
/// that mark, naming `traced boundary`.
#[derive(Spec)]
pub struct AMarkOnAValidatesCitationFailsToCompile;

/// When [`implements`](macro@crate::implements) is given `#[lid(...)]` on a
/// receiver, compilation shall fail with one diagnostic spanned on that
/// mark, naming `cannot mark`.
#[derive(Spec)]
pub struct AMarkOnAReceiverFailsToCompile;
```

**The module doc** (`lid-rs/src/lid_rs_macros/spec.rs:51-58`, the "keepers"
paragraph; current text, verified by reading the real file):

```text
//! Each trigger links the attribute as `lid-rs` re-exports it —
//! [`implements`](crate::implements), [`validates`](crate::validates),
//! [`flow`](crate::flow), [`leaf`](crate::leaf) — because the items that
//! keep the claims, `refuse_async`, `async_span_around`, `fake_return_edge`,
//! `unascribable` and `passthrough_pin` in `lid_rs_macros::expand`, are
//! private to a crate this one cannot link into by intra-doc link. The hand
//! edges in `lid-rs/src/lib.rs` name that module as the implementer, as the
//! document's "What Phase 3 writes in the companion" spells them. All
```

replace with:

```text
//! Each trigger links the attribute as `lid-rs` re-exports it —
//! [`implements`](crate::implements), [`validates`](crate::validates),
//! [`flow`](crate::flow), [`leaf`](crate::leaf) — because the items that
//! keep the claims, `refuse_async`, `async_span_around`, `fake_return_edge`,
//! `unascribable`, `passthrough_pin`, `refuse_mark_under_validates`,
//! `refuse_receiver_mark`, `refuse_non_identifier_pattern`, `unknown_mark`,
//! `mark_registration` and `stale_check_block` in `lid_rs_macros::expand`,
//! are private to a crate this one cannot link into by intra-doc link. The
//! hand edges in `lid-rs/src/lib.rs` name that module as the implementer, as
//! the document's "What Phase 3 writes in the companion" spells them. All
```

— naming every genuine new leaf this vocabulary adds (the six `todo!()`
stubs below), the same granularity the async list already keeps (its own
five names are dispatch/composition functions too, not only leaves, so
this list is consistent in kind, not merely in count).

Continuing the same paragraph (unchanged wording, quoted for context):
replace "All fifteen claims above are now written in the controlled
language and carry no `#[lid(free)]` mark: the nine claims above
(`AsyncCitationsFailToCompile` through
`AppendedDocLinesStayCheckedForBrokenLinks`) were written that way from the
start" with "All twenty-five claims above are now written in the controlled
language and carry no `#[lid(free)]` mark: the nineteen claims above
(`AsyncCitationsFailToCompile` through `AMarkOnAReceiverFailsToCompile`)
were written that way from the start", unchanged after that sentence, and
append a further paragraph:

```text
The ten claims after the fifteen above are the mark vocabulary
(`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark vocabulary)").
`AMarkedParameterCompilesUnderNoWarnings` and `AMarkedFnCompilesUnderNoWarnings`
are two claims, not one, since a validator proving one carries no mark of
the other kind. The registration claim splits the same way, into
`AnUntracedMarkRegistersItsItemAndParameter` and
`AnUntypedErrorMarkRegistersItsItemAlone`: a fn-level and a parameter-level
registration assert a different `Mark` shape (`param` present or the empty
string), and a validator proving one says nothing about the other.
`AStaleMarkOnATraceableParameterFailsToCompile`,
`AMarkWordItsPositionDoesNotAcceptFailsToCompile`,
`AMarkOnANonIdentifierParameterFailsToCompile`,
`AnArgumentPositionImplTraitParameterSkipsTheStaleProbe`,
`AMarkOnAValidatesCitationFailsToCompile` and `AMarkOnAReceiverFailsToCompile`
are six further, separately validated decisions this vocabulary makes: none
folds into another's own sentence without either narrowing that claim's
trigger past what it already covers or widening it past one decision.
```

### Validation

Two harnesses prove the ten claims: a trybuild `TestCases` over
`lid-rs/tests/ui/mark/{pass,fail}`, in its own directory (PO ruling
2026-09-26 (marks survey) Q5) — not the top-level `tests/ui/{pass,fail}`
globs, which already cite other, gated claims a red mark claim would
otherwise redden too — proving compile-fails, registrations and the
`impl Trait`/receiver decisions; and a clippy scratch-crate validator
proving the "no warnings" half of the two compiling claims, since the
trybuild harness only proves a citation compiles at all (`rustc`'s own exit
code), never that it compiles clean under the workspace's own `-D warnings`
lint table (PO ruling 2026-09-26 (mark vocabulary review) B4). The trybuild
harness names its two calls exactly:

```rust,ignore
let t = trybuild::TestCases::new();
t.pass("tests/ui/mark/pass/*.rs");
t.compile_fail("tests/ui/mark/fail/*.rs");
```

Every fixture below is given verbatim (PO ruling 2026-09-26 (mark vocabulary
review) B3): each `pass/` fixture's own `main` filters `lid_rs::MARKS` by
`item == concat!(module_path!(), "::traced")` — excluding the permanent
canary mark, which registers under its own, different item — asserts the
filtered count is exactly 1, then asserts that one mark's `kind` and
`param`. Every `fail/` fixture's own `main` is empty: an expansion error
removes `traced` itself, so a call to it would add a second, unrelated
error to the very diagnostic the fixture pins. Every negative differs from
its positive counterpart in exactly the one field it tests:
`validates_mark.rs` differs from `marked_fn.rs` in the verb alone (both keep
`-> Result<(), String>`, since `capture_around` returns the body's value);
`validates_param_mark.rs` differs from `marked_param.rs` the same way;
`stale_mark.rs` differs from `marked_param.rs` in the parameter's type
alone.

`pass/marked_param.rs` (`AMarkedParameterCompilesUnderNoWarnings`,
`AnUntracedMarkRegistersItsItemAndParameter`):

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`: no impl exists for it anywhere in this fixture or in
/// `lid-rs` itself.
struct NotTraceable;

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(untraced)] _value: &NotTraceable) {}

fn main() {
    traced(&NotTraceable);

    let marks: Vec<_> = lid_rs::MARKS.iter().filter(|m| m.item == concat!(module_path!(), "::traced")).collect();
    assert_eq!(marks.len(), 1, "expected exactly one mark for `traced`, found {marks:?}");
    assert_eq!(marks[0].kind, lid_rs::MarkKind::Untraced);
    assert_eq!(marks[0].param, "_value");
}
```

`pass/marked_fn.rs` (`AMarkedFnCompilesUnderNoWarnings`,
`AnUntypedErrorMarkRegistersItsItemAlone`) — `param` the empty string, per
`Mark::param`'s own documented "empty means absent" idiom
(`lid-rs/src/registry/mod.rs:74-77`):

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
#[lid(untyped_error)]
fn traced() -> Result<(), String> {
    Ok(())
}

fn main() {
    traced().unwrap();

    let marks: Vec<_> = lid_rs::MARKS.iter().filter(|m| m.item == concat!(module_path!(), "::traced")).collect();
    assert_eq!(marks.len(), 1, "expected exactly one mark for `traced`, found {marks:?}");
    assert_eq!(marks[0].kind, lid_rs::MarkKind::UntypedError);
    assert_eq!(marks[0].param, "");
}
```

`pass/unbounded_generic.rs` (further evidence for
`AMarkedParameterCompilesUnderNoWarnings`, and for the corrected Decisions
row on the stale-check's scope, below):

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced<T>(#[lid(untraced)] _value: T) {}

fn main() {
    traced(42_u32);

    let marks: Vec<_> = lid_rs::MARKS.iter().filter(|m| m.item == concat!(module_path!(), "::traced")).collect();
    assert_eq!(marks.len(), 1, "expected exactly one mark for `traced`, found {marks:?}");
    assert_eq!(marks[0].kind, lid_rs::MarkKind::Untraced);
    assert_eq!(marks[0].param, "_value");
}
```

`pass/impl_trait_param.rs` (`AnArgumentPositionImplTraitParameterSkipsTheStaleProbe`,
and further evidence for `AnUntracedMarkRegistersItsItemAndParameter` — the
mark still registers):

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(untraced)] value: impl std::fmt::Display) {
    let _ = value.to_string();
}

fn main() {
    traced(42_u32);

    let marks: Vec<_> = lid_rs::MARKS.iter().filter(|m| m.item == concat!(module_path!(), "::traced")).collect();
    assert_eq!(marks.len(), 1, "expected exactly one mark for `traced`, found {marks:?}");
    assert_eq!(marks[0].kind, lid_rs::MarkKind::Untraced);
    assert_eq!(marks[0].param, "value");
}
```

`pass/mut_param.rs` (further evidence for `AMarkedParameterCompilesUnderNoWarnings`
and `AnUntracedMarkRegistersItsItemAndParameter` — a `mut`-bound parameter
records its bare identifier):

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`.
struct NotTraceable(u32);

/// `mut` is dropped from the recorded identifier: `param_identifier` reads
/// only `syn::PatIdent::ident`, the same code path a `ref` binding also
/// takes.
#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(untraced)] mut value: NotTraceable) -> u32 {
    value.0 += 1;
    value.0
}

fn main() {
    assert_eq!(traced(NotTraceable(0)), 1);

    let marks: Vec<_> = lid_rs::MARKS.iter().filter(|m| m.item == concat!(module_path!(), "::traced")).collect();
    assert_eq!(marks.len(), 1, "expected exactly one mark for `traced`, found {marks:?}");
    assert_eq!(marks[0].kind, lid_rs::MarkKind::Untraced);
    assert_eq!(marks[0].param, "value");
}
```

`fail/stale_mark.rs` (`AStaleMarkOnATraceableParameterFailsToCompile`) —
differs from `marked_param.rs` only in the parameter's own type, `&u32`
(`Traceable`) in place of the private `NotTraceable`:

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(untraced)] _value: &u32) {}

fn main() {}
```

`fail/unknown_fn_mark.rs` (`AMarkWordItsPositionDoesNotAcceptFailsToCompile`) — differs
from `marked_fn.rs` only in the mark's own word, `bogus` in place of
`untyped_error`:

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
#[lid(bogus)]
fn traced() -> Result<(), String> {
    Ok(())
}

fn main() {}
```

`fail/unknown_param_mark.rs` (the same claim) — differs from
`marked_param.rs` only in the mark's own word, `bogus` in place of
`untraced`; added beside the fn-level fixture for symmetry, not because
measurement required it ("Check 12", below, found the gap only on the
fn-level arm):

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`.
struct NotTraceable;

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(bogus)] _value: &NotTraceable) {}

fn main() {}
```

`fail/misplaced_fn_mark.rs` (the same claim, widened trigger: a *known*
word at the wrong position reaches the identical `unknown_mark` construction
as an unrecognized one) — differs from `marked_fn.rs` only in the mark's own
word, `untraced` (the parameter-only word) in place of `untyped_error`:

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
#[lid(untraced)]
fn traced() -> Result<(), String> {
    Ok(())
}

fn main() {}
```

`fail/misplaced_param_mark.rs` (the same claim) — differs from
`marked_param.rs` only in the mark's own word, `untyped_error` (the fn-only
word) in place of `untraced`:

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`: no impl exists for it anywhere in this fixture or in
/// `lid-rs` itself.
struct NotTraceable;

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(untyped_error)] _value: &NotTraceable) {}

fn main() {}
```

`fail/non_identifier_param.rs` (`AMarkOnANonIdentifierParameterFailsToCompile`) —
differs from `marked_param.rs` in the pattern alone: a wildcard, `_`, in
place of the plain identifier (PO ruling 2026-09-27 (mark vocabulary
review 3) Advisory 2). `_` is `syn::Pat::Wild`, not `syn::Pat::Ident`, so
`param_identifier`'s own `if let` does not match it, the same way it would
not match a tuple, a struct, or any other non-identifier pattern — `_` is
simply the smallest one to write:

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`: no impl exists for it anywhere in this fixture or in
/// `lid-rs` itself.
struct NotTraceable;

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(#[lid(untraced)] _: &NotTraceable) {}

fn main() {}
```

`fail/validates_mark.rs` (`AMarkOnAValidatesCitationFailsToCompile`) — the
mark is found and actively refused, with this crate's own diagnostic:

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::validates(spec::FixtureClaim)]
#[lid(untyped_error)]
fn traced() -> Result<(), String> {
    Ok(())
}

fn main() {}
```

`fail/validates_param_mark.rs` (the same claim) — differs from
`marked_param.rs` in the verb alone:

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`.
struct NotTraceable;

#[lid_rs::validates(spec::FixtureClaim)]
fn traced(#[lid(untraced)] _value: &NotTraceable) {}

fn main() {}
```

`fail/receiver_mark.rs` (`AMarkOnAReceiverFailsToCompile`):

```rust,ignore
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

struct Widget;

impl Widget {
    #[lid_rs::implements(spec::FixtureClaim)]
    fn traced(#[lid(untraced)] &self) {}
}

fn main() {}
```

Confirmed red and green in the spike ("Facts", above, quotes each fixture's
own line): with `refuse_non_identifier_pattern`, `unknown_mark`,
`mark_registration`, `stale_check_block`, `refuse_mark_under_validates` and
`refuse_receiver_mark` stubbed `todo!("<own name>")` and every
dispatch/composition function — `param_identifier` included — left
complete, all 14 harness fixtures fail, with no `.stderr` pins present;
restored, all 14 pass. Every fixture's own red is its own behaviour, not
only a missing pin — with one named exception: `impl_trait_param.rs` is red
on `mark_registration`, the same neighbour leaf `marked_fn.rs` also reaches,
never on anything specific to its own decision (that the stale probe must
not run at all), because `unascribable`'s own filter is already complete
and wired before Phase 3 begins ("Decisions", below); that decision has no
fixture-level red/green witness of its own anywhere in this toggle — its
only guard is Check 12's `!`-deletion mutant on `stale_check_blocks`
("Decisions", below). Every other fixture: each `pass/` fixture panics on
the `todo!()` its own marked parameter or fn reaches (`mark_registration`
for `impl_trait_param.rs` and `marked_fn.rs`; `stale_check_block` for
`marked_param.rs`, `mut_param.rs`
and `unbounded_generic.rs` — `param_identifier` itself is complete, so a
`mut`-bound parameter no longer dies there, and reaches the stale-check
leaf like any other ascribable-typed mark instead); each `fail/` fixture
either panics on the `todo!()` its own path reaches (`stale_check_block`
for `stale_mark.rs`; `unknown_mark` for `unknown_fn_mark.rs`/
`unknown_param_mark.rs`/`misplaced_fn_mark.rs`/`misplaced_param_mark.rs`;
`refuse_non_identifier_pattern` for `non_identifier_param.rs`;
`refuse_mark_under_validates` for `validates_mark.rs`/
`validates_param_mark.rs`; `refuse_receiver_mark` for `receiver_mark.rs`) —
trybuild reports a macro panic during expansion as a compile failure, so
the panic itself satisfies "compilation shall fail" — or, for every
`fail/` fixture, fails independently on its own missing `.stderr` pin once
its reached leaf is restored, since none exists before Phase 7.

**The clippy scratch-crate validator** (`lid-rs/src/lid_rs_macros/mod.rs`,
beside `appended_doc_lines_stay_checked_for_broken_links`, reusing
`cargo_in_fixture` and `Ran`), red at Phase 5 against the `todo!()` leaves
(quoted, "Facts", above), green at the final state:

```rust,ignore
#[test]
#[validates(
    crate::lid_rs_macros::spec::AMarkedParameterCompilesUnderNoWarnings,
    crate::lid_rs_macros::spec::AMarkedFnCompilesUnderNoWarnings,
)]
fn a_marked_parameter_compiles_under_no_warnings() {
    let dir = mark_fixture_dir();
    write_mark_fixture(&dir);

    let build = cargo_in_fixture(&dir, &["build"], &[]);
    assert!(build.ok, "mark fixture failed to build:\n{}", build.output);

    let clippy = cargo_in_fixture(&dir, &["clippy"], &[]);
    assert!(
        clippy.ok,
        "mark fixture's own generated code is not clean under the workspace's own \
         lint table plus `warnings = \"deny\"` (no `-- -D warnings` needed, and none can be \
         passed: `cargo_in_fixture` appends `--offline` after its own args, which would land \
         after a `--` separator and break cargo's own flag parsing):\n{}",
        clippy.output
    );
}

/// A scratch directory only this test uses — never `doclink_fixture_dir()`,
/// which the doc-link test removes concurrently.
fn mark_fixture_dir() -> PathBuf {
    let dir = std::env::temp_dir().join("lid-rs-macros-mark-fixture");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("scratch dir");
    dir
}

/// The real workspace root's `[workspace.lints]` table, read from
/// `Cargo.toml` at test time and re-emitted as the fixture package's own
/// `[lints]` table (a bare `[lints] workspace = true` would resolve against
/// the fixture's own, absent, workspace) — delimited by its own header and
/// the first following top-level `[` header that is not itself another
/// `[workspace.lints...]` header (`rust`, `rustdoc` and `clippy` each open
/// one), so the table this function returns carries all three, not only the
/// first, and the validator cannot drift from the real table without a new
/// dependency.
fn workspace_lints_table() -> String {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../Cargo.toml");
    let text = std::fs::read_to_string(root).expect("root manifest reads");
    let start = text.find("[workspace.lints").expect("root manifest carries [workspace.lints...]");
    let after = &text[start..];
    let mut end = after.len();
    let mut searched_from = 0;
    while let Some(relative) = after[searched_from..].find("\n[") {
        let header_at = searched_from + relative + 1;
        if after[header_at..].starts_with("[workspace.lints") {
            searched_from = header_at + 1;
            continue;
        }
        end = header_at;
        break;
    }
    after[..end]
        .replacen("[workspace.lints.", "[lints.", usize::MAX)
        .replacen("[workspace.lints]", "[lints]", 1)
}

/// Writes the mark fixture package: its own `[workspace]` table (so this
/// checkout does not adopt it, and so the workspace root's own
/// `[workspace.lints]` table does not shadow the copy below), a path
/// dependency on this checkout's `lid-rs`, the real root manifest's own
/// `[workspace.lints]` table copied in as `[lints]` with one added line,
/// `warnings = "deny"`, spliced immediately after `[lints.rust]` — cargo
/// accepts the built-in `warnings` lint group in a `[lints.*]` table
/// (measured, "Facts", above) — and a `src/lib.rs` carrying one marked
/// parameter per pass-fixture shape (concrete, unbounded generic,
/// argument-position `impl Trait`, `mut`-bound) and a marked fn, each
/// parameter's own type not `Traceable`, each item `pub` with its own doc
/// comment so `missing_docs` (`[lints.rust]`, denied) has nothing to find
/// (PO ruling 2026-09-27 (mark vocabulary Phase 5 vacuity review) W1).
fn write_mark_fixture(dir: &Path) {
    let lid_rs = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lints = workspace_lints_table().replacen("[lints.rust]\n", "[lints.rust]\nwarnings = \"deny\"\n", 1);
    let manifest = format!(
        "[workspace]\n\n[package]\nname = \"lid-rs-mark-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
         [dependencies]\nlid-rs = {{ path = \"{}\" }}\n\n{}\n",
        lid_rs.display(),
        lints
    );
    std::fs::write(dir.join("Cargo.toml"), manifest).expect("fixture manifest writes");

    let lib_rs = "//! Mark-vocabulary clippy fixture: four parameter shapes and a\n\
         //! marked fn, each on a type that is not `Traceable`, built under the\n\
         //! workspace's own `[lints]` table.\n\
         \n\
         /// This fixture's own claim.\n\
         mod spec {\n    \
             use lid_rs::Spec;\n\n    \
             /// When probed, the fixture shall compile.\n    \
             #[derive(Spec)]\n    \
             #[lid(free)]\n    \
             pub struct FixtureClaim;\n\
         }\n\n\
         /// Not `Traceable`, with a field the `mut`-bound shape mutates.\n\
         pub struct NotTraceable(u32);\n\n\
         /// A parameter marked `#[lid(untraced)]` on a concrete type that is\n\
         /// not `Traceable`.\n\
         #[lid_rs::implements(spec::FixtureClaim)]\n\
         pub fn marked_param(#[lid(untraced)] _value: &NotTraceable) {}\n\n\
         /// A parameter marked `#[lid(untraced)]` on an unbounded generic\n\
         /// parameter.\n\
         #[lid_rs::implements(spec::FixtureClaim)]\n\
         pub fn unbounded_generic<T>(#[lid(untraced)] _value: T) {}\n\n\
         /// A parameter marked `#[lid(untraced)]` on an argument-position\n\
         /// `impl Trait`, which skips the stale probe.\n\
         #[lid_rs::implements(spec::FixtureClaim)]\n\
         pub fn impl_trait_param(#[lid(untraced)] value: impl std::fmt::Display) {\n    \
             let _ = value.to_string();\n\
         }\n\n\
         /// A parameter marked `#[lid(untraced)]` on a `mut`-bound identifier,\n\
         /// genuinely mutated so `unused_mut` cannot fire from the fixture's\n\
         /// own code.\n\
         #[lid_rs::implements(spec::FixtureClaim)]\n\
         pub fn mut_param(#[lid(untraced)] mut value: NotTraceable) -> u32 {\n    \
             value.0 += 1;\n    \
             value.0\n\
         }\n\n\
         /// A fn marked `#[lid(untyped_error)]`.\n\
         #[lid_rs::implements(spec::FixtureClaim)]\n\
         #[lid(untyped_error)]\n\
         pub fn marked_fn() -> Result<(), String> {\n    \
             Ok(())\n\
         }\n";
    std::fs::write(dir.join("src/lib.rs"), lib_rs).expect("fixture lib.rs writes");
}
```

Measured: green, with **no `#[allow]` beyond the registration static's** in
this fixture's own generated code. `mark_registration`'s own generated
`const _` block carries the same
`#[allow(missing_docs, clippy::missing_docs_in_private_items)]` the
existing `edge_registration`/`outcome_registration` statics already
carry — the one exemption CLAUDE.md's "Never" section names — but nothing
else this change adds needed a new one: `missing_docs` never fired on
`stale_check_block`'s local structs/traits/impls, because a block-scoped
item inside a fn body is not exported and so is not a "missing docs" site
under `-D warnings`; and `dead_code` never fired on either local trait's
`__lid_stale_check` method, because a trait-impl method is exempt from
`dead_code` whether or not the trait is ever named again. The trybuild
harness above plus this validator are the whole proof for the ten claims —
no further test is needed.

Nothing here touches `registry_dump_for_tooling` (`lid-rs/src/graph/mod.rs`):
it emits four line kinds (`SPEC`, `CLAIM`, `IMPL`, `VALID`), and this change
adds no new registry, only entries into one the registry amendment already
declared. Checked, not assumed.

### Check 12 (predicted per function AND measured)

Predicted, then measured with `cargo mutants --baseline skip -f lid-rs-macros/src/expand.rs -F <the 26 function names below> -- -p lid-rs --lib` (a private `TMPDIR`): 54 mutants, matching the sum below, 36 caught, 18 unviable, 0 missed (`missed.txt` empty; `caught.txt` 36 lines, `unviable.txt` 18 lines, both counted directly).

| Function | Predicted | Measured (caught/unviable) | Note |
|---|---|---|---|
| `cite_fn` | 1, viable (`TokenStream` has a `Default`), caught | 1/0 | The whole-composition mutant, forcing the entire cited fn's generated output to empty; caught by any marked fixture at all, since `mark_statements`'s own output — registrations and stale checks alike — never reaches the item. |
| `mark_statements` | 2, both viable (`TokenStream` has a `Default`), caught | 2/0 | Forcing the empty vec on the `Implements` arm drops every registration and stale check a marked fixture depends on. |
| `refuse_validates_marks` | 2, both viable, caught | 2/0 | The same shape as `mark_statements`; forcing the empty vec is caught by the pin: the unstripped mark still fails rustc, with a different message, on both `validates_mark.rs` and `validates_param_mark.rs` (measured directly: `2 of 14 tests failed`, both reported `mismatch`, `EXPECTED`/`ACTUAL` quoted, "Facts", above). |
| `find_validates_mark` | 2: `None` viable and caught, `Some(..)` unviable | 1/1 | `Attribute` derives no `Default`, so only the leaked-box `Some` variant is unviable; `None` is caught — forcing "no mark found" reaches `refuse_validates_marks`'s own `None` arm, the same mutation just measured, so it is caught by the pin the same way, on both `validates` fail fixtures. |
| `param_lid_mark` | 2, same pattern as `find_validates_mark` | 1/1 | Same reasoning, one layer in. |
| `refuse_mark_under_validates` | 1, unviable | 0/1 | `syn::Error` derives no `Default`. |
| `marks_for_implements` | 2, both viable, caught | 2/0 | Same as `mark_statements`. |
| `take_marks` | 1, unviable | 0/1 | `Marks` derives no `Default`. |
| `lid_mark` | 3, all viable (`Option<usize>`), caught | 3/0 | The fixtures' own marks depend on the real index found. |
| `mark_word` | 2, both viable (`String`), caught | 2/0 | Every `finish_*_mark` match reads this value. |
| `unknown_mark` | 1, unviable | 0/1 | `syn::Error` derives no `Default`. |
| `take_fn_mark` | 2, both viable (`bool`), caught | 2/0 | `marked_fn.rs` depends on both directions. |
| `finish_fn_mark` | 3, all viable, caught | 3/0 | `Ok(false)` and the deleted arm caught via `marked_fn.rs`'s own registration; `Ok(true)` caught via `misplaced_fn_mark.rs` and `unknown_fn_mark.rs`, both of which must still refuse. |
| `take_param_marks` | 3: `Ok(vec![])` viable and caught, the two `Default::default()` variants unviable (`syn::Type`) | 1/2 | Drops `marked_param.rs`'s registration. |
| `take_one_param_mark` | 3, same pattern | 1/2 | Same reasoning. |
| `take_receiver_mark` | 3, same pattern | 1/2 | `Ok(None)` caught — forcing "never marked" is caught by the pin: the unstripped mark still fails rustc, with a different message, on `receiver_mark.rs` (measured directly: `1 of 14 tests failed`, `mismatch`, `EXPECTED`/`ACTUAL` quoted, "Facts", above); the two tuple-`Default` variants unviable (`syn::Type`). |
| `refuse_receiver_mark` | 1, unviable | 0/1 | `syn::Error` derives no `Default`. |
| `take_one_typed_param_mark` | 3, same pattern as `take_param_marks` | 1/2 | Same reasoning. |
| `finish_param_mark` | 4: `Ok(None)` and the deleted arm viable and caught, the two `Default::default()` tuple variants unviable | 2/2 | No viable "always succeed" mutant exists here at all, since a fixed `Some((String, syn::Type))` value is not `Default`-constructible. |
| `param_identifier` | 3: both `Ok(..)` string variants viable and caught; the `&&`-to-logical-or swap **predicted caught**, **measured unviable** | 2/1 | The let-chain's right-hand `ident.subpat` names a binding the left-hand pattern-match may not have made; under the logical-or swap that binding is not always live, and the mutant fails to *build*, not merely to survive a test — a build-time refusal cargo-mutants classifies as unviable, not caught. |
| `refuse_non_identifier_pattern` | 1, unviable | 0/1 | `syn::Error` derives no `Default`, the same reasoning as `refuse_mark_under_validates`/`unknown_mark`/`refuse_receiver_mark` below — an error path with no synthesizable default value, so `cargo-mutants`' own generic mutation cannot build a candidate here at all. |
| `mark_registration` | 1, viable (`TokenStream`), caught | 1/0 | Every registering fixture depends on its output. |
| `mark_registrations` | 2, both viable, caught | 2/0 | |
| `param_mark_registrations` | 2, both viable, caught | 2/0 | |
| `stale_check_blocks` | 3, all viable, caught | 3/0 | The empty-vec mutant is genuinely different from the three rows above: `take_marks` already stripped `#[lid(untraced)]` before this function ever runs, so an emptied stale check leaves no attribute to fail rustc's resolution on — `stale_mark.rs` (`&u32`, `Traceable`) actually compiles, and it is trybuild's own `compile_fail` expectation that catches it, not a pin mismatch (measured directly: `1 of 14 tests failed`, `Expected test case to fail to compile, but it succeeded.`, "Facts", above); the "drop the `!`" mutant caught by `impl_trait_param.rs`, since a stale-check block over `PhantomData<impl Trait>` is invalid Rust (`E0562`) and would itself fail to compile — the wrong way, for the wrong claim. |
| `stale_check_block` | 1, viable (`TokenStream`), caught | 1/0 | Same reasoning as `stale_mark.rs` above. |

Totals: predicted 54 (36 viable-and-caught, 18 unviable — matching the
measured split exactly in count), one prediction corrected by measurement
(`param_identifier`'s operator swap: predicted caught, measured unviable,
reasoned above), 0 missed either way. Eight functions are unviable in every
one of their own mutants, never caught at all —
`refuse_mark_under_validates`, `take_marks`, `unknown_mark`,
`refuse_receiver_mark` and `refuse_non_identifier_pattern` (one mutant
each, `syn::Error`/`Marks` return types with no `Default` impl to
synthesize a value from), plus the two-tuple-`Default::default()` variants
alone (not the whole function) inside `take_param_marks`,
`take_one_param_mark`, `take_receiver_mark`, `take_one_typed_param_mark`
and `finish_param_mark`, all for the same reason — `(String, syn::Type)`
is not `Default`-constructible, so cargo-mutants' only remaining generic
mutation for that arm cannot build. None of the eight is a coverage gap:
each is a function whose only possible generic mutation is one
`cargo-mutants` itself cannot compile, so the claim it implements is proved
by the trybuild fixtures' own pass/fail split (`syn::Error`'s content is
exercised by the pinned `.stderr` text, not by a value mutants can vary) —
not left unmeasured. Measured wall time for this filtered run: 12 minutes
(`54 mutants tested in 12m`, `mutants.out/debug.log`) — the gate's own
`cargo lid-rs mutants` step, at this scope, running once per slice at
Phase 7, not on every edit.

Per PO ruling 2026-09-26 (mark vocabulary review) A1: this table's own
`TestPlan::FullSuite` reasoning does not require re-measuring an untouched
neighbour to hold — but the spike measured the real run
anyway (`mutants.out/outcomes.json`, `caught.txt`, `unviable.txt`, all read
directly), together with everything else in "Facts", above, so the two new
rows (`cite_fn`, `refuse_non_identifier_pattern`) sit on measured ground
like the rest of the table, not on the reasoning alone. Cite
`plan_for_mutant` (`cargo-lid-rs/src/mapping.rs`): it looks up a mutant's own
tests by `specs_for_fn`/`specs_in_file`, both filtering implementation edges
by `e.file == file` where `file` is the mutant's own source path,
`lid-rs-macros/src/expand.rs`; every edge naming this module is a *hand*
edge (`lid-rs/src/lib.rs`'s `macro_edge!` block), whose own `file!()` is
captured at the `macro_edge!` call site — `lid-rs/src/lib.rs` — never at
`expand.rs`. No edge's `file` therefore ever equals a mutant's own path, both
lookups return empty, and `plan_for_mutant` falls through to
`TestPlan::FullSuite` for every mutant in this file, unconditionally — a
property of `file!()`/`macro_edge!` granularity, knowable from source, not
of the mutated function's own signature (the same reasoning "Amendment
2026-09-25 (async)"'s own Check 12 section gives without re-running).

Gate-time estimate, stated with its method, not measured (re-measuring under
`--test-workspace true` is what the ruling above declines to do): each
viable mutant under `TestPlan::FullSuite` costs two scratch-crate builds —
a `cargo test --no-run` build step, then a `cargo test` run step, both
observed directly in `cargo-mutants`' own debug log during this section's
measured (package-scoped) run — plus, once per `cargo-mutants` invocation
rather than once per mutant, the same rebuild the trybuild harness and the
clippy scratch-crate validator each already pay under an ordinary `cargo
test`: trybuild's own scratch package under `target/tests/trybuild/lid-rs`,
and the clippy validator's own fixture under
`target/doclink-fixture-target` (`lid-rs/src/lid_rs_macros/mod.rs`,
`cargo_in_fixture`'s own `CARGO_TARGET_DIR`) — but with no
`--cargo-test-arg` filter (`filter_args` returns none for `FullSuite`) and
`--test-workspace true`, the run step is the *whole* workspace's test
suite: 1087 tests across six crates ("Facts", above), measured at ~33 s
combined on a warm `target/` (`cargo test -q --lib --workspace
--no-fail-fast`). Scaling this section's own package-scoped run (12
minutes for 54 mutants, 36 viable, at roughly 20 s/viable mutant against
`lid-rs`'s own 158-test suite alone — the same measured figure "Check 12"'s
own opening paragraph gives, not a separate estimate) by the workspace
suite's own size suggests each of this table's viable mutants would cost on
the order of a minute or more under the real gate, purely from the extra
1087-test run step; this is why the gate's own mutants step runs detached
rather than inline.

Reasoned, not measured, and stated plainly as reasoning rather than as a
figure: unlike the 2026-09-25 async amendment's own Check 12 section, where
real `async fn` citations already existed at production call sites the
async amendment had to instrument, no real citation anywhere in this
workspace carries a mark ("Facts", above) — every one of the ten claims
here is witnessed entirely through this change's own fourteen fixtures and
the clippy validator's own generated fixture, both of which the narrow,
package-scoped run (`-p lid-rs --lib`) already compiles and runs in full,
since the trybuild harness and the clippy validator are themselves tests
inside that one package. Widening to `--test-workspace true` adds five more
crates' worth of test binaries and 929 more real citation sites, but none
of those sites carries a mark either, so none of them newly exercises any
function this table mutates. A mutation broad enough to break some *other*
crate's existing, unmarked citation — for instance, `lid_mark` forced to
always answer `Some(0)`, which would misidentify an arbitrary first
attribute as a mark everywhere — would, by the same reasoning, already
break `lid-rs`'s own existing, unmarked citations too (`lid-rs` carries
plenty of its own), so it would already show as **unviable** in this
section's own package-scoped run, not newly so under a wider one. No
mutant in this table is reasoned to change category under
`--test-workspace true`: the **missed** count stays 0 either way, and no
specific mutant is named as a predicted new **unviable**, because none is
reasoned to be one. One caution carries
forward unchanged: a mutant that swaps one *concrete* value for another of
the same shape *inside* a `quote!` block (for instance, `MarkKind::Untraced`
for `MarkKind::UntypedError`, or one string literal field for another, were
either ever written as a literal rather than computed) is invisible to
`cargo-mutants` itself, which mutates the function's own Rust return value,
never a token tree's contents once already inside a `quote!` — this is why
this document's own fixtures assert `kind` and `param` by exact value, not
merely "a `Mark` was registered": the assertion is the only guard such a
swap has, in this design or in the gate's.

### What lands by hand

Two hand commits, neither inside a phase (following the established
"fixture sources before Phase 5, `.stderr` after Phase 7" pattern
(`lid-rs-macros/src/claim/lld.md`, "Hand commit D")):

- **Before Phase 5** — the fourteen fixture sources ("Validation", above),
  without `.stderr` pins. An empty glob passes vacuously, so the fixtures
  must exist before Phase 5's harness globs them; none can be generated
  correctly yet, since the leaves that would produce their real compiler
  output are still `todo!()`. Content condition:
  `git status --short -- lid-rs/tests/ui/mark` before and after must show
  exactly fourteen new untracked `.rs` files (five under `pass/`, nine under
  `fail/`, "Validation", above, names each), and no `.stderr` file anywhere
  under the directory —
  a stray pin here is exactly the vacuous-red failure mode "Facts", above,
  measures against. The PO's own check before landing this commit: each
  fixture, read against the Phase 3/4 tree (every dispatch/composition
  function complete, the six leaves `todo!()`), either compiles or fails as
  its own directory intends — a `pass/` fixture would panic on its own
  reached leaf, a `fail/` fixture would panic on its instead of failing on a
  pin, since none exists yet — and the harness itself is red when run,
  never vacuously green from an empty glob.
- **After Phase 7's bodies, before its gate (PO ruling 2026-09-26 (mark
  vocabulary review) B2, narrowed by PO ruling 2026-09-27 (mark vocabulary
  review 2) Blocking 1, the regeneration folded in per PO ruling 2026-09-27
  (mark vocabulary review 3) Blocking 4)** — the `.stderr` pins for every `fail/` fixture
  whose diagnostic depends on a leaf Phase 7 wrote, **and, in the same
  commit, `lid-rs/docs/intent/trace.md` and
  `lid-rs/docs/intent/conformance.md` regenerated with the branch build**
  (measured, "Facts", above: no other crate's `trace.md` or `conformance.md`
  changes — `lid-rs-macros` itself carries no `trace.md` at all, since its
  claims are implemented through its companion in `lid-rs`; checked with
  `ls */docs/intent/`). The two regenerated files do not move to the
  earlier, pre-Phase-5 commit: every line either file cites — `lib.rs`'s
  hand edges, `mod.rs`'s harness and validator — is final only once Phase 5
  has added the harness and validator at their own lines in `mod.rs` and
  Phase 7 has restored each leaf's real body in `expand.rs`; regenerating
  any earlier would commit a file whose own cited line numbers go stale the
  moment either phase next touches `mod.rs` or `expand.rs`, paying the
  rekey twice: the gate writes a file that lies under its own job
  fingerprint, so regenerating it a second time changes the fingerprint and
  the job runs again (`cargo-lid-rs/src/conformance/lld.md:4788` names the
  same cost for `shape.md`, a sibling file). Folding both regenerations
  into the one post-Phase-7 commit pays it once. The Phase 7 seat ends its own turn with a fenced
  `stop` block, the same pattern the async amendment's own Phase 7 uses
  (this document, "Amendment 2026-09-25 (async)", "Per-phase sequence",
  item 7):

  ```stop
  READY: lid-rs-macros/src/expand.rs and its companion carry every mark
  vocabulary leaf. Before this seat's gate: run, in a private TMPDIR,

      TMPDIR=<private> TRYBUILD=overwrite cargo test -p lid-rs --lib -- \
        lid_rs_macros::tests::a_stale_mark_on_a_traceable_parameter_fails_to_compile

  then regenerate `lid-rs/docs/intent/trace.md`
  (`TMPDIR=<private> cargo test --lib -p lid-rs -- --ignored regen`) and
  `lid-rs/docs/intent/conformance.md`
  (`cargo run -q -p cargo-lid-rs -- conform`) with this branch's own build.
  No `cargo-lid-rs` subcommand regenerates it; the `#[ignore]`d lib test
  above is the only regeneration path.

  The diff condition is exactly what these commands themselves change: run
  `git status --short -- lid-rs/tests/ui/mark lid-rs/docs/intent/trace.md lid-rs/docs/intent/conformance.md`
  before and after. Under `lid-rs/tests/ui/mark`, the new entries must be
  exactly these nine untracked files, nothing else, and each must contain
  the fragment its own claim names ("Fragments named", above; the stale
  claim's own identifier stands in as its fragment):
  `lid-rs/tests/ui/mark/fail/stale_mark.stderr`
  (`RemoveTheUntracedMarkThisParameterIsTraceable`),
  `unknown_fn_mark.stderr` and `unknown_param_mark.stderr` and
  `misplaced_fn_mark.stderr` and `misplaced_param_mark.stderr`
  (`takes only`, all four — every one reaches `unknown_mark`, whether the
  word is wrong for its position or the position is wrong for the word),
  `non_identifier_param.stderr` (`plain parameter identifier`),
  `validates_mark.stderr` and `validates_param_mark.stderr`
  (`traced boundary`), and `receiver_mark.stderr` (`cannot mark`) — every
  `fail/` fixture. None is stable at Phase 3: `non_identifier_param.rs`
  depends on `refuse_non_identifier_pattern`, and `validates_mark.rs` and
  `validates_param_mark.rs` depend on `refuse_mark_under_validates` (PO
  ruling 2026-09-27 (mark vocabulary review 2) Blocking 6), so every `fail/`
  fixture's own diagnostic depends on one of the six stubbed leaves and
  none can be pinned before Phase 7. The pin condition: no `.stderr` file contains `panicked` or
  `not yet implemented` — either string means the run pinned a macro panic
  rather than the real diagnostic, and the pin must be regenerated, not
  accepted. Beyond that grep, read each pin by hand against its own
  fixture's stated span and fragment (the file-by-file list above): the
  underlined token must be the one the fixture's own comment names, and the
  fragment must appear in the message, not merely somewhere in the file.
  `lid-rs/docs/intent/trace.md` and `lid-rs/docs/intent/conformance.md`
  must show only added lines — ten new claims' worth in `trace.md` (the
  `lid_rs_macros` section's own count rising from 15 to 25 claims, the
  crate total from 253 to 263, "Facts", above; any other changed line is a
  shifted `lib.rs:`/`mod.rs:` line number, never a removed or reordered
  claim row) and exactly ten new "Not counted" lines in `conformance.md`
  ("Facts", above, "Conform" row) — never a removed or reordered line
  elsewhere in either file; a removed or reordered line outside this
  change's own claims means the branch build is stale or wrong, not that
  the regeneration is done. Rekey note: the gate's own first run rewrites
  the git-ignored `lid-rs/tests/ui/Cargo.lock`, which changes the trybuild
  fixture crate's own fingerprint, so expect the gate to run a second time
  after the first; this is the same rekeying — a gate-written file lying
  under its own job fingerprint, so writing it changes the fingerprint —
  `cargo-lid-rs/src/conformance/lld.md:4788` describes for `shape.md`, a
  sibling file, not a sign anything here is wrong.

  One more condition, over the seat's own diff rather than the regenerated
  files (PO ruling 2026-09-27 (mark vocabulary Phase 5 vacuity review) W2):
  `git diff 7788e32..HEAD -- lid-rs-macros/src/expand.rs` may add no
  `allow(` beyond `mark_registration`'s own two, already-documented
  exemptions (`#[allow(missing_docs, clippy::missing_docs_in_private_items)]`,
  the same shape `edge_registration`/`outcome_registration` already carry —
  "Facts", above). No validator can catch an over-broad `#[allow]` here:
  every function this change adds is private to `lid-rs-macros`, a
  proc-macro crate, so nothing — including a test in `lid-rs`'s own lib
  test binary — can call one of its leaves directly or otherwise inspect
  its emitted tokens ("Decisions", above, "Why no `#[validates]` test calls
  these functions directly"). This diff read is the only guard.

  Commit the pins and the
  two regenerated files together, nothing else. Resume this seat with the
  commit line.
  ```

  The PO runs the scoped commands, reads each pin by hand against its own
  fixture, checks both diffs against their own content conditions, checks
  the `expand.rs` diff carries no unexpected `allow(`, commits
  the pins and the regenerated files together, and resumes the seat with
  its commit line — the seat itself never regenerates its own pins or
  files, or judges either diff.

No existing `.stderr` anywhere in the tree pins text this change alters
("Facts", above, "No cascade"): no `cascade:` commit is needed.

### Decisions

| Decision | Chosen | Rejected alternatives | Rationale |
|---|---|---|---|
| Where every real proof lives | `lid-rs/tests/ui/mark/{pass,fail}`, its own directory and harness, fixtures asserting against the real `lid_rs::MARKS` from their own compiled crate | A synthetic `syn::parse2::<ItemFn>(quote!{..})` Phase 5 unit test calling the new functions directly, in the lib | The lib cannot compile a real `#[lid(...)]`-marked, `#[implements]`-cited fn before `cite_fn` strips the attribute, so a runtime-registration proof placed in the lib breaks the whole lib test binary before Phase 7. The trybuild harness's own red/green (fails to compile before wiring, compiles and runs after) is sufficient and needs no synthetic-input workaround; the async amendment's own async fixtures already establish this pattern for this file. |
| Fixture directory | `lid-rs/tests/ui/mark/{pass,fail}`, own harness | The top-level `tests/ui/{pass,fail}` globs | PO ruling 2026-09-26 (marks survey) Q5: those harnesses already cite other, gated claims; a red mark claim before Phase 7 would redden their validators too. |
| Why no `#[validates]` test calls these functions directly | The trybuild fixtures above stand as the only proof | A `#[validates]`-cited `#[cfg(test)]` unit test in the lib, calling `mark_statements`, `take_marks`, or any other function this change adds to `expand.rs` | Every one of those functions is private to `lid-rs-macros`, a proc-macro crate; nothing but that crate's own declared macros crosses its boundary, so no external crate — including `lid-rs`'s own test binary — can name or call an `expand.rs` function at all, whether or not `cite_fn` has already stripped the attribute. |
| Stale-mark mechanism | Autoref specialisation over `PhantomData<T>`, called through two autorefs | A trait bound (`T: Traceable`) written directly on the citing fn's own parameter | `cite_fn` expands inside the citing fn's body and cannot add a bound to that fn's own public signature without changing its API — exactly the parameter bound owner decision Q13 A reserves for the later change that brings the real, always-enforced version of this check. |
| Stale-check scope | What a local bound can prove: a concrete type resolves exactly as `Traceable` or not; a generic parameter *bounded* `T: Traceable` in the citing fn's own signature is also correctly caught as stale, since the compiler proves the bounded autoref impl applies using that local where-clause, without this crate reading or writing it; only an *unbounded* generic parameter passes unnoticed, correctly, since it is not provably `Traceable` | Treating generics as a category as invisible to the probe | Measured directly (a standalone crate, "Facts", above; PO ruling 2026-09-26 (mark vocabulary review) A2): `fn f<T: Traceable>(#[lid(untraced)] x: T)`'s own stale-check block fails to compile with `E0308`, exactly as a concrete `Traceable` type does — the probe is not blind to a generic's own bound, it inherits it, because the bound already sits in scope at the point `stale_check_block`'s tokens are spliced in. Only `fn f<T>(..)`, with no `Traceable` bound anywhere in `f`'s own signature, resolves through the fallback — the correct answer, not a gap, since nothing in the citing fn's own contract promises `T: Traceable` there. PO ruling 2026-09-26 (marks survey) Q3 accepts this corrected, narrower scope; see "Deferred", below. |
| `#[lid(untyped_error)]`'s own stale form | Deferred to the bound's own change (PO ruling 2026-09-26 (mark vocabulary review) A3), not built here | A stale check for a fn whose error type is already `Traceable`, built now against a guessed structural definition of "the fn's error type" | "The error type at a traced boundary" is a concept owner decision Q13 A's own bound defines, not one this change builds; a syntactic guess now (reading a bare `Result<_, E>`'s `E`, say) would be a heuristic that could refuse a legitimate mark behind a type alias, a nested `Result`, or an `async fn`'s `Future::Output` — structurally unresolved cases. Deferring changes nothing about owner decision Q17 A's own reach: zero marks of either kind exist anywhere in the tree until a fn is actually marked, so no existing mark is narrowed by this deferral — there is nothing yet to narrow. |
| Every failure claim's own status at main | Each of the five is false at `3182c8d`: none of this vocabulary's code exists there to make any of their five diagnostics real (PO ruling 2026-09-27 (mark vocabulary review 3) Advisory 1) | Treating rustc's own generic "cannot find attribute `lid`" resolution failure as satisfying any of the five sentences, since compilation genuinely does fail today, at every one of the five configurations | "Fragments named", above, quotes main's real message against each of the four literal fragments and confirms none is a substring of it; the fifth (`AStaleMarkOnATraceableParameterFailsToCompile`) is false the same way, for the Rust identifier its own leaf writes rather than a literal fragment, since that identifier does not exist at main either. None of the five is vacuously true. |
| The claims beyond `AMarkWordItsPositionDoesNotAcceptFailsToCompile`, `AMarkOnANonIdentifierParameterFailsToCompile`, `AMarkOnAValidatesCitationFailsToCompile` and `AMarkOnAReceiverFailsToCompile` | Added as each measured or reasoned gap surfaced | Treating a wider claim's own text as adequate coverage for a narrower, distinct decision | Each of `AStaleMarkOnATraceableParameterFailsToCompile` (Check 12's own gap), `AMarkWordItsPositionDoesNotAcceptFailsToCompile` (widened to cover a misplaced known word, not only an unrecognized one — the same `unknown_mark` construction serves both), `AMarkOnANonIdentifierParameterFailsToCompile` (a decision `param_identifier` makes — see the next row), `AnArgumentPositionImplTraitParameterSkipsTheStaleProbe` (below), `AMarkOnAValidatesCitationFailsToCompile` (what a mark under the wrong verb does, stated rather than left to Facts prose), and `AMarkOnAReceiverFailsToCompile` (what a mark on a receiver does, PO ruling 2026-09-27 (mark vocabulary review 2) Advisory 5) is a small, legible, separately-validated addition; none folds into an existing claim's own sentence without either narrowing that claim's trigger past what it already covers or widening it past one decision. |
| `param`'s own rendering | The parameter's plain identifier alone (`ident.ident.to_string()`, `mut`/`ref` and any sub-pattern excluded by construction), refusing every other pattern shape with its own claim and fixture | Rendering the pattern as written (`pat.to_token_stream().to_string()`) | `Mark::param`'s own doc comment (`lid-rs/src/registry/mod.rs:74-77`) already commits to "the marked parameter's identifier," and a tuple, struct, or wildcard pattern has none to report — rendering one as written (`(a, b)`, `Point { x, .. }`, `_`) would satisfy no reader who takes that doc comment at its word. Refusing those shapes at compile time, with its own message and its own claim (`AMarkOnANonIdentifierParameterFailsToCompile`), keeps the promise the registry already makes rather than quietly breaking it the first time a marked parameter is not a bare name. |
| Argument-position `impl Trait` | Skip the stale-mark probe for a type `unascribable` rejects (checked with the same reader `fake_return_edge` already uses), while the mark still registers; its own claim, its own pass fixture | Narrowing `AMarkedParameterCompilesUnderNoWarnings`'s own trigger so an `impl Trait` parameter is excluded from what may be marked at all | `PhantomData<impl Trait>` is not legal Rust in argument position (`E0562`), so generating the probe for such a type would itself fail to compile — the wrong failure, for the wrong claim, on every such fixture. Narrowing the trigger instead would quietly forbid a legitimate use (an `impl Trait` parameter is exactly as capable of being marked `#[lid(untraced)]` as any other type), for no reason but this one mechanism's own limits. Skipping the probe for this one type shape, while the registration proceeds unchanged, keeps the mark meaningful (still counted, still burned down later) without asking the probe to do something the language forbids; `AStaleMarkOnATraceableParameterFailsToCompile`'s own trigger is narrowed the same way, to the types the probe can ascribe, so the two claims do not contradict each other. |
| A second `#[lid(...)]` on one item | No claim of its own; reaches rustc's own "cannot find attribute" resolution, genuinely unconsumed | A dedicated claim and fixture | `lid_mark` finds only the first `#[lid(...)]` in an attribute list, by construction — a second is never located, never stripped. This is the one case in the design that stays passive; a dedicated fixture would prove only that the same lookup does not somehow also find a second occurrence, not a different decision. |
| A mark on a receiver | Its own claim and fixture, `AMarkOnAReceiverFailsToCompile` / `fail/receiver_mark.rs`, actively refused by `refuse_receiver_mark` | Folding it into the "unconsumed mark" family alongside a second `#[lid(...)]` | `syn::Receiver` admits outer attributes exactly like a typed parameter does (measured, "Facts", above), so a mark on `self` is not inert the way "no attribute reaches a receiver" would suggest; `take_receiver_mark` finds it and refuses it with its own diagnostic (PO ruling 2026-09-27 (mark vocabulary review 2) Advisory 5), the same shape of refusal every other position gets, rather than leaving it to rustc's own unrelated resolution failure. |
| Mark placement relative to `#[implements]` | Below it, always; stated as a fact about attribute-macro expansion order, not a new restriction this vocabulary imposes | Documenting no placement rule, leaving it to be discovered by a compile error | Written above `#[implements]`, `#[lid(...)]` is the *outer* attribute and rustc tries to resolve it as a macro before `#[implements]` ever expands, failing for an unrelated reason (resolution order) with the same message an unconsumed second mark reaches for a different one (this crate's own expansion never touching it). Stating the rule explicitly, and building every fixture in this change with the mark below, keeps the two failure causes from being read as one. |
| Where `cite_fn` calls `mark_statements` | Once, before the existing per-spec edge registrations, its returned statements inserted the same way | Interleaving mark statements with edge registrations, or emitting them from inside `observed` | Mirrors the existing `f.block.stmts.insert(0, ..)` idiom `edge_registration` already uses; keeps the marks read from the *original* signature, before `observed` replaces `f.block` and before the signature could be otherwise touched. |
| Phase 3 completeness split | Every dispatch/composition function — `cite_fn`, `mark_statements`, `refuse_validates_marks`, `find_validates_mark`, `param_lid_mark`, `marks_for_implements`, `take_marks`, `lid_mark`, `mark_word`, `take_fn_mark`, `finish_fn_mark`, `take_param_marks`, `take_one_param_mark`, `take_receiver_mark`, `take_one_typed_param_mark`, `finish_param_mark`, `param_identifier`, `mark_registrations`, `param_mark_registrations`, `stale_check_blocks` — lands complete at Phase 3; exactly six leaves — `refuse_non_identifier_pattern`, `unknown_mark`, `mark_registration`, `stale_check_block`, `refuse_mark_under_validates`, `refuse_receiver_mark` — stay `todo!()` until Phase 7 | A narrower split stubbing only `unknown_mark`, `mark_registration` and `stale_check_block`, leaving `refuse_non_identifier_pattern`, `refuse_mark_under_validates` and `refuse_receiver_mark` complete; or reusing `param_identifier` itself as the stubbed leaf rather than splitting out `refuse_non_identifier_pattern` | Reviewed and ruled (PO ruling 2026-09-26 (mark vocabulary review) B1, narrowed by PO ruling 2026-09-27 (mark vocabulary review 2) Blocking 6, the identifier-refusal leaf split out per PO ruling 2026-09-27 (mark vocabulary review 3) Blocking 2): every dispatch/composition function's own logic depends on nothing not yet built, and answers correctly today for every existing, unmarked site (there is no mark to match, so none of the six stubbed leaves is even reached); the narrower split left the three refusal leaves complete, which made `AMarkOnANonIdentifierParameterFailsToCompile` and `AMarkOnAValidatesCitationFailsToCompile` red only for a missing pin at Phase 5, not for their own behaviour — the vacuous-red pattern. `param_identifier` itself stays complete throughout: it never decides whether to refuse, only how to render an already-accepted pattern, so stubbing it would strand `stale_check_block`'s own fixtures behind an unrelated `todo!()` rather than their own. Stubbing the six leaves that each own one refusal or one registration decision instead makes every one of the fourteen fixtures fail at Phase 3, each `todo!()` distinctly named, confirmed by the red/green toggle and the per-fixture quoted diagnostics in "Facts", above — thirteen of the fourteen for their own reason; `impl_trait_param.rs` is the one named exception, red on the neighbour leaf `mark_registration` rather than on anything specific to its own probe-skip decision (below). |
| `unascribable`'s own completeness (PO ruling 2026-09-27 (mark vocabulary review 3) B-2) | Complete before Phase 3 begins: reused unchanged from the 2026-09-25 async amendment, not one of this change's own six `todo!()` stubs | Treating `impl_trait_param.rs`'s own Phase 3-to-5 redness as a witness of the probe-skip decision | Because `unascribable` is already complete, `impl_trait_param.rs` reaches only `mark_registration` — the same neighbour leaf `marked_fn.rs` also reaches — at every point in the red/green toggle above; the probe-skip decision itself never turns any fixture from red to green or back, so it has no fixture-level witness at all. `AnArgumentPositionImplTraitParameterSkipsTheStaleProbe`'s only guard is Check 12's `!`-deletion mutant on `stale_check_blocks`'s `!unascribable(ty)` filter ("Check 12", below): that mutant must be caught, or the skip is unguarded. |
| What shapes the clippy scratch-crate fixture's own `lib.rs` carries (PO ruling 2026-09-27 (mark vocabulary Phase 5 vacuity review) W1) | Widened to one documented, `pub` `#[implements]`-cited fn per pass-fixture shape — a concrete type (`marked_param`, modelled on `pass/marked_param.rs`), an unbounded generic (`unbounded_generic`, modelled on `pass/unbounded_generic.rs`), argument-position `impl Trait` (`impl_trait_param`, modelled on `pass/impl_trait_param.rs`, which skips the stale probe), and a genuinely-mutated `mut`-bound identifier (`mut_param`, modelled on `pass/mut_param.rs`) — plus the existing `marked_fn` (`#[lid(untyped_error)]`); measured red, green, and warning-caught for all four ("Facts", above) | Narrowing `AMarkedParameterCompilesUnderNoWarnings`'s own trigger to the concrete shape alone, so the clippy validator's single fixture would again be adequate coverage for what the claim actually promises | The claim's own trigger, unnarrowed, already covers every non-receiver parameter bound to one identifier of a non-`Traceable` type — four distinct shapes, each reaching different generated code (the unbounded generic and the `mut`-bound identifier both reach `stale_check_block`, but over a different `ty`/`pat` than the concrete shape; `impl Trait` reaches `mark_registration` alone, never `stale_check_block`, since `unascribable` filters it out first). The trybuild harness compiles all four `pass/` fixtures, but `t.pass(..)` only proves each one compiles — it asserts nothing about warnings, so a macro that emitted (say) an unused-import on the generic shape alone, or failed to use a `mut` binding it should have, would pass trybuild silently. Narrowing the claim's own text to the concrete shape would have left exactly that gap: three shapes the pass fixtures already exercise for compile-success, with no warning-freedom proof at all, since only the clippy validator's own fixture — not trybuild — runs `cargo clippy` under the workspace's lint table. Widening the fixture instead of narrowing the claim keeps one claim, already true of all four shapes, honestly proven for all four. |
| Guarding against an over-broad `#[allow]` in the mark vocabulary's own generated code (PO ruling 2026-09-27 (mark vocabulary Phase 5 vacuity review) W2) | A human diff read at the Phase 7 seat's own READY stop: `git diff 7788e32..HEAD -- lid-rs-macros/src/expand.rs` may add no `allow(` beyond `mark_registration`'s own two, already-documented exemptions ("Facts", above, the "no `#[allow]` beyond the registration static's" row) | A `#[validates]`-cited test asserting the generated code carries no extra `#[allow]` | Every function this change adds lives in `lid-rs-macros/src/expand.rs`, private to a proc-macro crate; nothing but that crate's own declared macros crosses its boundary, so no test anywhere — including one in `lid-rs`'s own lib test binary — can call `mark_registration` or any sibling leaf directly, or otherwise inspect what tokens they emit, without a second implementation of macro expansion (the same reason the existing row "Why no `#[validates]` test calls these functions directly" gives for why no such test exists at all). The clippy validator proves the *fixture's* generated code carries no unexpected `#[allow]`, but a leaf could still emit one that the fixture's own four shapes never happen to need clean — an `#[allow(dead_code)]` wrapped around the whole registration block, say, silencing whatever the real check would have caught. Nothing this crate can compile checks for that; only a person reading the diff can. |

### Deferred

1. Owner decision Q13 A's own bound (every parameter and error type at a
   traced boundary must be `Traceable`) — a later, separate change, per
   owner decision Q17 A's own text. The parameter half is built:
   `lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
   bound)". The error-type half is not yet built.
2. A stale mark on a parameter whose type `unascribable` rejects (an
   argument-position `impl Trait`, a type macro, or a type containing `!`)
   compiles unrefused — the probe cannot ascribe the type at all
   ("Decisions", above, "Argument-position `impl Trait`"). An explicit
   obligation on the bound's change: it must either accept this as a
   permanent exemption for a type shape the probe structurally cannot
   reach, or give the stale check a different mechanism for that shape.
3. A stale-mark check for `#[lid(untyped_error)]` (PO ruling 2026-09-26
   (mark vocabulary review) A3) — no uniform structural definition of "the
   fn's error type" exists yet ("Decisions", above); left as an explicit
   obligation on whichever change first gives owner decision Q13 A's bound
   that definition.
   That change must land this stale rule *before* it generates any
   `#[lid(untyped_error)]` mark — the same before-condition item 5 states for
   the never-rising ratchet, and for the same reason: a rule introduced after
   marks already exist could find one already stale with nothing to burn it
   down.
   Reordered by PO ruling 2026-09-28 (the untyped-error seed), in the cascade
   `cb17d10`. The 377 marks were generated before this rule, from the
   compiler's E0277 under a resolved-type census of the bound. The marked set
   equals the census's set, measured: every census site is marked, the 377
   production marks sit on 377 distinct fns, and the two counts are equal. So
   no mark is stale when the rule lands. The bound's change still owns the
   rule and gates on it.
   Built, 2026-09-28: "Amendment 2026-09-28 (the error bound)", this same
   document.
4. Per-slice mark counts in `trace.md` (rendering only; a later change,
   reading `crate::MARKS`, deferred before this one — `lid-rs/src/registry/lld.md`,
   "Amendment 2026-09-26 (untraced marks)", Deferred item 3), and deleting a
   mark once its burn-down count reaches 0 (owner decision Q17 A's own
   condition).
5. The never-rising ratchet owner decision Q17 A's own condition requires on
   per-slice mark counts is built: `Step::MarkCounts`
   (`cargo-lid-rs/src/phase/mod.rs`/`spec.rs`), immediately after
   `Step::FreeMarks` in the Phase 7 floor, reads the `Marks: ` line item 4's
   rendering adds and refuses any per-slice rise in either the untraced or
   the untyped-error count, exactly the shape `Step::FreeMarks` already
   reads the `Claims: ` line by (`cargo-lid-rs/src/phase/lld.md`, "Amendment
   2026-09-27 (mark counts)"). Owner decision Q13 A's own bound (item 1,
   above) may now land.
6. README §6.5 ("`Traceable`: the logging policy lives with the noun")
   describes owner decision Q13 A's own bound but says nothing yet of the
   counted, never-rising marks that exempt a parameter from it — because
   nothing this change adds is real until the bound's change lands
   ("Landing obligations", below). That later change must describe the
   exemption in §6.5 where it describes the bound itself, since the
   exemption is part of the bound's own design, not a separate fact bolted
   on afterward. Built: README §6.5's own text, added by
   `lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter bound)".

### Per-phase sequence

1. Phase 1 — this amendment.
2. Phase 2 — the ten claims above, appended to
   `lid-rs/src/lid_rs_macros/spec.rs`, with the module-doc replacement
   given in "Phase 2: exact text", above; nothing already registered by an
   existing struct is touched.
3. Phase 3 (own crate, `lid-rs-macros/src/expand.rs`; companion,
   `lid-rs/src/lib.rs`): add `Marks`, and every dispatch/composition
   function with its real, final body — `mark_statements`,
   `refuse_validates_marks`, `find_validates_mark`, `param_lid_mark`,
   `marks_for_implements`, `take_marks`, `lid_mark`, `mark_word`,
   `take_fn_mark`, `finish_fn_mark`, `take_param_marks`,
   `take_one_param_mark`, `take_receiver_mark`, `take_one_typed_param_mark`,
   `finish_param_mark`, `param_identifier`, `mark_registrations`,
   `param_mark_registrations`, `stale_check_blocks` — none of them
   `todo!()`, all safe on every existing site (measured: zero real marks
   exist, "Facts", above). Add `refuse_non_identifier_pattern`,
   `unknown_mark`, `mark_registration`, `stale_check_block`,
   `refuse_mark_under_validates` and `refuse_receiver_mark` as signatures
   with `todo!("<own name>")` bodies — a distinct message per leaf, not the
   bare `todo!()` that leaves every leaf indistinguishable in trybuild's own
   output (PO ruling 2026-09-27 (mark vocabulary review 3) Blocking 2) — each with the exact
   body `let _ = (<params>,); todo!("<leaf name>")`: the tuple silences
   `unused_variables` under `-D warnings` without formatting a `syn` value
   into the message, which this workspace's `syn` build carries no `Debug`
   impl for. Wire
   `cite_fn` to call `mark_statements` and insert its returned statements,
   as shown in "Design", above.

   In the companion, `lid-rs/src/lib.rs:69-83`'s doc attribute reads today
   (current text, read in full):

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

   Append the ten new claim links, keeping `AppendedDocLinesStayCheckedForBrokenLinks` mid-list rather than last:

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
   > [`crate::lid_rs_macros::spec::AppendedDocLinesStayCheckedForBrokenLinks`], \
   > [`crate::lid_rs_macros::spec::AMarkedParameterCompilesUnderNoWarnings`], \
   > [`crate::lid_rs_macros::spec::AMarkedFnCompilesUnderNoWarnings`], \
   > [`crate::lid_rs_macros::spec::AnUntracedMarkRegistersItsItemAndParameter`], \
   > [`crate::lid_rs_macros::spec::AnUntypedErrorMarkRegistersItsItemAlone`], \
   > [`crate::lid_rs_macros::spec::AStaleMarkOnATraceableParameterFailsToCompile`], \
   > [`crate::lid_rs_macros::spec::AMarkWordItsPositionDoesNotAcceptFailsToCompile`], \
   > [`crate::lid_rs_macros::spec::AMarkOnANonIdentifierParameterFailsToCompile`], \
   > [`crate::lid_rs_macros::spec::AnArgumentPositionImplTraitParameterSkipsTheStaleProbe`], \
   > [`crate::lid_rs_macros::spec::AMarkOnAValidatesCitationFailsToCompile`], \
   > [`crate::lid_rs_macros::spec::AMarkOnAReceiverFailsToCompile`]."]
   > ```

   `lid-rs/src/lib.rs:107-113`'s comment, immediately above the async
   `macro_edge!` block, reads today (current text, read in full, unaffected
   — this amendment's own edges get their own new comment, not a rewording
   of this one):

   > ```rust,ignore
   > // The async refusal, its async-`#[implements]` counterpart, the
   > // return-type ascription, the runtime instrumentation claim, its
   > // outcome pair, and the shape pins: kept by `refuse_async`,
   > // `async_span_around`, `fake_return_edge`, `unascribable` and
   > // `passthrough_pin` in `lid_rs_macros::expand`, the module these edges
   > // name — the granularity the LLD settles for this crate's hand edges
   > // (`lid-rs-macros/src/lld.md`, "What Phase 3 writes in the companion").
   > ```

   Add, after the existing `macro_edge!(...AppendedDocLinesStayCheckedForBrokenLinks...)` line and before the `const _` block's closing `};`, a parallel comment and the ten new `macro_edge!` lines:

   > ```rust,ignore
   > // The mark vocabulary: kept by `mark_statements`, `refuse_validates_marks`,
   > // `find_validates_mark`, `param_lid_mark`, `refuse_mark_under_validates`,
   > // `marks_for_implements`, `take_marks`, `lid_mark`, `mark_word`,
   > // `take_fn_mark`, `finish_fn_mark`, `take_param_marks`, `take_one_param_mark`,
   > // `take_receiver_mark`, `refuse_receiver_mark`, `take_one_typed_param_mark`,
   > // `finish_param_mark`, `param_identifier`, `refuse_non_identifier_pattern`,
   > // `mark_registration`, `mark_registrations`, `param_mark_registrations`,
   > // `stale_check_blocks` and `stale_check_block` in `lid_rs_macros::expand`,
   > // the module these edges name — the same hand-edge granularity as the
   > // rows above (`lid-rs-macros/src/lld.md`, "What Phase 3 writes in the
   > // companion").
   > macro_edge!(crate::lid_rs_macros::spec::AMarkedParameterCompilesUnderNoWarnings, "lid_rs_macros::expand");
   > macro_edge!(crate::lid_rs_macros::spec::AMarkedFnCompilesUnderNoWarnings, "lid_rs_macros::expand");
   > macro_edge!(crate::lid_rs_macros::spec::AnUntracedMarkRegistersItsItemAndParameter, "lid_rs_macros::expand");
   > macro_edge!(crate::lid_rs_macros::spec::AnUntypedErrorMarkRegistersItsItemAlone, "lid_rs_macros::expand");
   > macro_edge!(crate::lid_rs_macros::spec::AStaleMarkOnATraceableParameterFailsToCompile, "lid_rs_macros::expand");
   > macro_edge!(crate::lid_rs_macros::spec::AMarkWordItsPositionDoesNotAcceptFailsToCompile, "lid_rs_macros::expand");
   > macro_edge!(crate::lid_rs_macros::spec::AMarkOnANonIdentifierParameterFailsToCompile, "lid_rs_macros::expand");
   > macro_edge!(crate::lid_rs_macros::spec::AnArgumentPositionImplTraitParameterSkipsTheStaleProbe, "lid_rs_macros::expand");
   > macro_edge!(crate::lid_rs_macros::spec::AMarkOnAValidatesCitationFailsToCompile, "lid_rs_macros::expand");
   > macro_edge!(crate::lid_rs_macros::spec::AMarkOnAReceiverFailsToCompile, "lid_rs_macros::expand");
   > ```

   Measured directly in the spike: this is exactly what lands, and
   `cargo check --all-targets` passes, and
   `cargo clippy --all-targets -- -D warnings` exits 0 with no dead code
   (measured, "Facts", above): every existing `#[implements]`/`#[validates]`
   citation carries no `#[lid(...)]` mark (measured), so none reaches the
   six `todo!()` leaves, and every function that does reach them is itself
   called from complete, wired code.

   **Hand commit** (before Phase 5, "What lands by hand", above): the
   fourteen fixture sources alone, without `.stderr` pins — no regenerated
   file lands here; both regenerations wait for the single post-Phase-7
   commit ("What lands by hand", above).

4. Phase 4 — skipped; no seat. Every function that makes a decision already
   landed complete at Phase 3, and the six remaining `todo!()` items are
   already leaves — nothing to descend into, the same outcome
   `async_span_around`'s own Phase 4 reached.
5. Phase 5 (companion, `lid-rs/src/lid_rs_macros/mod.rs`): add the harness
   (`a_stale_mark_on_a_traceable_parameter_fails_to_compile`, "Validation",
   above), citing all ten claims, globbing `tests/ui/mark/{pass,fail}/*.rs`.

   This third harness makes `malformed_citations_fail_to_compile`'s own doc
   comment (`lid-rs/src/lid_rs_macros/mod.rs:109-119`; current text, read in
   full):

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

   Its own claim "is the whole proof for every compile-time claim of this slice" is false now that a third harness exists. Replace with:

   > ```rust,ignore
   > /// One `TestCases` over the two fixture directories is the whole proof
   > /// for every compile-time claim these two directories cover: the five
   > /// malformations, the `#[validates]`-only async refusal
   > /// (`fail/async_validates.rs`), the pins' argument refusal
   > /// (`fail/pin_with_args.rs`), and the pins' unchanged expansion
   > /// (`pass/pins.rs`, run as well as compiled). The `#[implements]` async
   > /// citation and its runtime behaviour have their own directory and
   > /// their own harness, beside this one (`lid-rs-macros/src/lld.md`,
   > /// "Amendment 2026-09-25 (async)"); so does the mark vocabulary's own
   > /// compile-time and registration claims, over
   > /// `tests/ui/mark/{pass,fail}/` (`lid-rs-macros/src/lld.md`,
   > /// "Amendment 2026-09-26 (mark vocabulary)"). A second harness over
   > /// this module's own two directories would compile every fixture
   > /// twice and prove nothing this one does not
   > /// (`lid-rs-macros/src/lld.md`, "What lands by hand").
   > ```

   Add the clippy scratch-crate validator
   (`a_marked_parameter_compiles_under_no_warnings`, "Validation", above),
   citing `AMarkedParameterCompilesUnderNoWarnings` and
   `AMarkedFnCompilesUnderNoWarnings`. Confirmed red: with all six leaves
   `todo!()`, all fourteen trybuild fixtures fail, each for its own
   behaviour — measured in the spike by temporarily stubbing them and
   confirming the cause per fixture ("Facts", above); the clippy validator
   is likewise red (it calls the same generated code, still `todo!()`).
6. Phase 6/7 — implement `refuse_non_identifier_pattern`, `unknown_mark`,
   `mark_registration`, `stale_check_block`, `refuse_mark_under_validates`
   and `refuse_receiver_mark` ("Design", above).

   **Seat ends READY** (PO ruling 2026-09-26 (mark vocabulary review) B2,
   narrowed by PO ruling 2026-09-27 (mark vocabulary review 2) Blocking 1,
   the regeneration folded in per PO ruling 2026-09-27 (mark vocabulary review 3) Blocking 4,
   "What lands by hand", above), not with its own gate commit: the PO runs
   the scoped, private-`TMPDIR` `TRYBUILD=overwrite` command naming this
   harness alone, then regenerates `trace.md` and `conformance.md` with the
   branch build; checks
   `git status --short -- lid-rs/tests/ui/mark trace.md conformance.md`
   before and after is exactly the nine new `.stderr` files under
   `lid-rs/tests/ui/mark/fail/`, each containing the fragment its own claim
   names ("What lands by hand", above, names each file's own fragment),
   plus only-added lines
   in the two regenerated files; also checks (PO ruling 2026-09-27 (mark
   vocabulary Phase 5 vacuity review) W2) that
   `git diff 7788e32..HEAD -- lid-rs-macros/src/expand.rs` adds no `allow(`
   beyond `mark_registration`'s own two, already-documented exemptions —
   the one guard against an over-broad `#[allow]` in generated code no
   validator can reach, since `expand.rs`'s functions are private to a
   proc-macro crate ("Decisions", above); commits the pins and the regenerated files
   together, and resumes the seat with that commit's line.

   Gate: the full list, including `shape`, `conform` and `mutants`; commit.

No Phase 8: nothing is renamed, deprecated, or aliased.

### Landing obligations

A main-session `docs:` commit, after this amendment's own Phase 7 gate,
makes both edits below.

**`lid-rs/docs/intent/hld.md:181`**: replace the line with (line-neutral):

```text
| 2 | "A citation is written as an attribute and resolved by the compiler" | `lid-rs-macros`; canary converts to macro form; expansion-equivalence test; the mark vocabulary — `#[lid(untraced)]`/`#[lid(untyped_error)]` consumed by `#[implements]` and registered into `MARKS`, `#[lid(untraced)]` alone stale-checked by autoref specialisation (owner decision Q17 A; `lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark vocabulary)") |
```

**README §12, lines 2023–2027** (current text, at main `3182c8d`; lines
2019–2022 are unaffected and keep their present wording):

```text
calls `record` until the parameter bound on `#[implements]` lands; the registry's `MARKS` holds only
its canary mark. Not built: `fail` and `refuse` as failure verbs (79 claims wait on them), check 25,
`conformance.aliases` and `runtime.level` in
[§7](https://bradvoth.github.io/lid-rs/spec/configuration.html), the site, and the pipeline beyond
`status`.
```

This change makes two attributes writable — `#[implements]` now consumes
and registers both marks — and README must not diverge from what a user
can actually write. Only `#[lid(untraced)]` is stale-checked: the
`#[lid(untyped_error)]` stale form is Deferred 3, below, so the sentence
must not claim both are. Replace lines 2023–2027 with (line-neutral: 5
lines in, 5 lines out; every line below is ≤104 columns,
`awk 'length > 104'` over them prints nothing):

```text
calls `record` until the parameter bound on `#[implements]` lands; `#[implements]` consumes and
registers both marks, stale-checks only `#[lid(untraced)]`; `MARKS` holds only its canary mark. Not
built: `fail` and `refuse` as failure verbs (79 claims wait on them), check 25, `conformance.aliases`
and `runtime.level` in [§7](https://bradvoth.github.io/lid-rs/spec/configuration.html), the site, and
the pipeline beyond `status`.
```

The clause this keeps, "`MARKS` holds only its canary mark," stays true at
the point this change lands: this document's own Phase 3 completes at zero
real marks anywhere in the tree, and a mark only exists once some later
slice's own `#[implements]` citation actually writes one. Reporting that
`MARKS` "now carries real marks" would be false here; the correct edit for
that clause belongs to whichever future slice first marks a real citation.

**README §6.5, lines 1166–1175** ("`Traceable`: the logging policy lives
with the noun"; current text, at main `3182c8d`):

```text
### 6.5 `Traceable`: the logging policy lives with the noun

A traced boundary records its parameters, and the noun's definition, not the call site, fixes what
is recorded: `#[derive(Traceable)]` reads one type-level `trace` attribute. On a struct with named
fields, `#[trace(fields(a, b))]` records `{ a: <a>, b: <b> }` in declaration order, leaving out a
field whose type's `RECORDED` is `false`, key included; a selected field that is not `Traceable`
fails to compile. `#[trace(redact)]` records `[redacted]`, `#[trace(skip)]` sets `RECORDED` to
`false`, and with no `trace` attribute a type records its name. A redacted noun's constructor takes
its input already wrapped, or is not a traced boundary. The trait bound on traced parameters
enforces the policy at compile time: an untraceable noun at a traced boundary does not compile.
```

No edit: the last sentence, "the trait bound on traced parameters enforces
the policy at compile time: an untraceable noun at a traced boundary does
not compile," describes owner decision Q13 A's own bound, which this change
does not build — `#[lid(untraced)]` is the vocabulary that will *exempt* a
parameter from that future bound once it exists, so this sentence describes
nothing this change touches. See "Deferred", above (item 6): the bound's own
future change is where a mention of the mark's exemption belongs, not here.

The remaining hunks are line-neutral: 1 line in, 1 line out for the HLD row;
5 lines in, 5 lines out for README §12; README §6.5 carries no hunk.

## Amendment 2026-09-27 (the parameter bound)

### Context

This is the bound itself: for each parameter of an `#[implements]`-cited fn
that is not a receiver, not marked `#[lid(untraced)]`, and not a closure or
fn-value type, the span records `lid.param.<name>`, written by
`Traceable::record`. The mark vocabulary's own Deferred list named this as
"a later, separate change" and reserved the never-rising, counted mark as its
exemption; this document is that later change, over parameters only — an
error type at a traced boundary is not addressed here (see "Deferred",
below).

This seat is `lid-rs-macros`'s crate root (own table) plus its companion,
`lid-rs/src/lid_rs_macros/` (`spec.rs` the claims, `mod.rs` the harness), plus
`lid-rs/src/lib.rs` (the hand edges). Unlike the mark vocabulary, most of this
design's own observable behaviour lives in a real, linkable fn at the
companion crate's own root — `record_param`, in `lid-rs/src/lib.rs`'s
`__private` module — not purely inside `lid-rs-macros`'s private `expand.rs`.
That fn cannot itself carry a live `#[implements]` citation without
recursing into itself (see "Decisions", below), so it is still hand-edged,
but for a different reason than the proc-macro boundary the existing hand
edges cite.

Two changes are already on main, ahead of this document's own phases:

- a workspace-wide cascade giving every workspace type that appears as an
  unbound `#[implements]` parameter type a bare `#[derive(Traceable)]`, with
  `#[lid(untraced)]` where a derive cannot go (a foreign type, a type or
  const generic parameter, and the one non-closure `impl Iterator` parameter
  this design's own closure exemption does not cover) — 86 marks ("Facts",
  below; "A precondition, met", below);
  the phase-2 clippy fixture's own unused-variable fixture gains an unrelated
  unused local in the same commit, so its warning source survives this bound
  landing later (this is that fixture's own concern, not this document's);
- the `validate` change that rewires `distinct_inputs` and `render` to read
  `lid.param.<name>` in place of `lid.noun.<n>`
  (`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (recorded
  parameters)"). It is green alone: no span carries the field yet, so
  `distinct_inputs` stays exactly as unsatisfiable by a real trace as it is
  today.

That document's own landing-obligations paragraph names three sentences only
this document's own Phase 1 can honestly close — README §12's "nothing calls
`record`" clause, HLD row 20's first "Not delivered" item, and its own
Deferred item 7. A separate, already-landed change (the runtime-step
landing) has already rewritten README §12's own check-25 clause into its own
sentence, wired into `phase-check 7`'s own floor as `Step::Runtime`; that
split is not this document's own concern and is left exactly as that change
put it. "Landing obligations", below, drafts all three closing sentences
against this document's own base, re-quoted against the tree these phases
run on.

**A precondition, met.** The mark vocabulary's own Deferred item 5 required
a never-rising ratchet over per-slice mark counts to land before owner
decision Q13 A's own bound could. That ratchet is built —
`Step::MarkCounts`, immediately after `Step::FreeMarks` in the Phase 7 floor
(`cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-27 (mark counts)") —
and sits on main ahead of this document's own phases, the same tree the
cascade above already seeds with the first 86 real marks (measured directly
against this tree, "Facts", below): the count `Step::MarkCounts` now guards
against a rise, not a rise it lets through unenforced.

### Facts

| Fact | Measured | Method |
|---|---|---|
| The unsatisfied-bound diagnostic's location | A plain `quote!`-built call (the reference spike's own form) reports `E0277` on the `#[implements]` attribute line, for both a named non-Traceable type and a non-Traceable `impl Trait` parameter. A call built with `quote_spanned!`, spanned on the parameter's own declared type where it can be named, reports on the parameter's own declaration line instead — for a named type, split across the identifier (`unsatisfied trait bound`) and the type (`required by a bound introduced by this call`), both still on that one line; for an `impl Trait` parameter (whose type cannot be named), spanned on the identifier alone instead gives one tight span under the identifier alone; spanning `impl Trait`'s own type tokens instead (measured as a third variant) gives the same wider, split-underline shape the named-type case has, no clearer than the identifier alone | a standalone two-crate scratch workspace (`proc-macro2`/`quote`/`syn`, pinned to this workspace's own versions), one attribute macro per variant, over a `NotTraceable` named-type fixture and an `impl std::fmt::Debug` fixture; `cargo build --offline`, output read directly; built and torn down for this measurement, nothing committed |
| The cascade's own seeded marks | 86: `cargo-lid-rs` 61 (its own `trace.md`'s roll-up line, matching the sum of its own thirteen per-slice lines), `lid-rs-shape` 25 | read directly off both crates' own committed `trace.md` on current main, the generator's own authoritative count, not a source-level `grep` |
| Check 12's scope | The reference spike's own emission commit diffs to 32 mutants across 19 functions. Four of those (`render`, `recorded`, two each) sit in `lid-rs/src/vocab/mod.rs`, a file this document's own design never writes (it calls `Traceable::record` directly, "Design", below); two more (`recorded_params_for`) belong to a dispatch fn this document's own design deletes, its one decision folded into `observed`'s own two `Implements` arms. This document's own scope is the remaining 26, across 16 functions the spike and this document share, plus this document's own split of the spike's combined `require_identifier_pattern` into `recordable_param_identifier` and `refuse_non_identifier_covered_param` (predicted, not spike-measured, for that split alone) — 28 mutants across 18 functions ("Check 12", below) | `cargo mutants -d <the reference spike's own worktree> -p lid-rs-macros -p lid-rs --list --json --in-diff <a fresh diff of that commit against its own base, covering expand.rs, lib.rs and vocab/mod.rs>`, counted by function name from the JSON, re-run directly against the current tree rather than carried forward |
| Real existing sites exercising the closure/fn-value exemption's `impl`/`dyn Fn` branch | `cargo-lid-rs/src/mutants.rs::run_groups_with` (`run: impl FnMut(usize, &TestPlan, &[String]) -> Result<GroupOutcome, String>`), `cargo-lid-rs/src/phase/mod.rs::execute_with` (`run: impl FnMut(&Step) -> Result<(), String>`), and `lid-rs/src/validate/mod.rs::captured` (`body: impl FnOnce() -> T`) — all three `#[implements]`-cited today; a fourth, private `recorded` in the same file, takes `body: impl FnOnce()` but carries no citation | a workspace-wide search for `impl Fn` and for `dyn Fn` parameter types, each hit read against its own fn's attributes |
| Real existing sites exercising the reference-wrapped `dyn Fn` branch | Six `#[implements]`-cited fns in `cargo-lid-rs/src/headless_canopy_agent/turn.rs` take `executor: &mut dyn FnMut(&Project, &Session, &str, &Value) -> ToolResult` and/or `narrator: &mut dyn FnMut(&str)` directly, the `Executor`/`Narrator` aliases the earlier draft named already written out by the cascade: `drive` (line 358), `acted` (457), `answered` (500), `completed` (519), `responded` (567), `asked_for_tools` (581) | a search for `executor: &mut dyn FnMut` and for `narrator: &mut dyn FnMut` over `turn.rs`, each hit read against its own fn's attributes |
| No real site exercises the bare-generic-parameter branch (`fn foo<F: Fn(..)>(x: F)`, no `impl`/`dyn` keyword at the parameter itself) or the recursive container-of-closure branch (`Vec<Box<dyn Fn()>>`-shaped) | Zero hits, both patterns (one blanket-impl generic bound, `impl<F: FnMut(&Invocation) -> Result<ToolOutput, String>> Runner for F`, is a trait impl's own type parameter, not an `#[implements]`-cited fn's parameter, and does not count) | three searches: a bare generic parameter bounded by `Fn`, `FnMut` or `FnOnce` written as a type-parameter bound, the same written as a `where`-clause bound, and a `Vec<Box<dyn Fn(..)>>`-shaped parameter; workspace-wide, excluding `target/` |
| A covered argument-position `impl Trait` parameter meets the bound only when its own written bound names `Traceable` | `value: impl core::fmt::Debug` alone fails: "error\[E0277\]: the trait bound `impl core::fmt::Debug: Traceable` is not satisfied", reported at the definition, the call site never appearing in it; `value: impl core::fmt::Debug + lid_rs::Traceable` compiles, and called with `42_u32` the recorded field equals `"42"` | a scratch trybuild fixture against the reference spike, called with `42_u32`; built and torn down for this measurement, nothing committed |
| Ratchets, on the reference spike's own final tree | `cargo lid-rs shape`: 441 lines, no diff to any committed `shape.md`. `cargo lid-rs conform`: 236 lines, no diff to any committed `conformance.md`. Neither rises (both tools' own output is byte-identical to what is already committed) | `cargo run -q -p cargo-lid-rs -- shape`, piped to a line count, and the same for `-- conform`; `git status --short` immediately after each, both empty, in a private `TMPDIR` |
| The nine claims below compile as plain `#[derive(Spec)]` structs, and `conform` does not rise | Exit 0 on `cargo check`; the `lid-rs-macros` slice's own conformance count is 0 findings both before and after, and none of the nine claims, including the two whose actor is a real fn (`record_param`) rather than the macro, produces a finding line of its own | the nine claims and their hand edges (exact text below) added to the companion's own `spec.rs`/`lib.rs` on the reference spike's own worktree, `cargo run -q -p cargo-lid-rs -- conform` before and after, each run's output searched for every claim's own name; reverted before this document was committed, leaving no trace in the tree |
| The two mutants this document's own predicted check-12 table left open (`is_closure_or_fn_value_path`'s bare-generic-bound arm) | Caught, alongside the other two the same scoped run examines: 4 mutants total (2 whole-function replace-with-`true`/`false`, a short-circuit-`and` swapped for logical-or, and `==` swapped for `!=`, on the bare-generic-bound arm), all 4 caught | nine temporary `#[cfg(test)]` unit tests added to the reference spike's own `expand.rs`, each parsing a fixture type or signature with `syn::parse_str` and asserting `is_closure_or_fn_value_path`'s own answer directly — one pair per branch (a `Fn`-bound and a non-`Fn`-bound bare generic, a second generic added to one case to catch the short-circuit swap, `Box<dyn Fn()>`/`Box<i32>`, `Option<&dyn Fn(u8)>`, `Vec<Box<dyn Fn()>>`/`Vec<Box<i32>>`); `cargo mutants -F is_closure_or_fn_value_path --baseline run` in a private `TMPDIR`; reverted before this document was committed |
| The dead-code set a Phase 3 landing of every new fn but `cite_fn`/`observed`/`span_around`/`async_span_around` raises | 13 private functions, each its own `clippy::dead_code` error under `-D warnings`; `record_param` (`pub`) raises none | every fn in "Design", below, minus the four left untouched, applied over the tree immediately before the cascade above (a disposable detached worktree at that commit), `cargo clippy -p lid-rs-macros -p lid-rs --all-targets -- -D warnings`, the error list read directly; the worktree removed after |
| A second finding from that same run | `param_record_span`'s own match, `syn::Type::ImplTrait(_) => .., other => ..`, fails to compile under this workspace's own `wildcard_enum_match_arm = "deny"` (`Cargo.toml`, `[workspace.lints.clippy]`): a `match` with a wildcard arm over an explicitly-named variant of a non-exhaustive enum is denied regardless of whether every new fn is wired. Fixed here (below) by testing `matches!(ty, syn::Type::ImplTrait(_))` and branching on the boolean instead, the same idiom `is_closure_or_fn_value`'s own body already uses and this lint already tolerates | same run, the one non-`dead_code`, non-`missing_docs` error in it |
| No cascade | Zero hits | `git grep -n "records this parameter by name"` over the tree — this document's own new diagnostic text appears nowhere yet |
| `tracing`'s per-span field limit, and this workspace's largest cited-fn parameter count | Carried forward from the reference spike, not re-measured here: no fixed arity, bounded only by rustc's own `#![recursion_limit]` (default 128); largest real parameter count on any `#[implements]`-cited fn, 6 | `lid-rs-macros/src/lld.md`, this same reference spike's own report, quoted rather than re-run (no new fact to add) |
| Trace-size growth | Carried forward, not re-measured: `target/lid/traces` grew roughly 11.8% under the reference spike's own emission, `runtime.md` unchanged (same five unreached flow nodes, all in `lid_rs::validate`) | same reference spike |
| `observed`'s own shape, computing the covered set inline in each `Implements` arm (this document's own first draft, and what Phase 7 wired) | Wrong: `lid-rs-macros`'s own shape-findings count rises from 0 at `HEAD` to 1, `observed` itself read as a leaf routing among 3 kinds under F2 — a `let` plus the wrapped call makes one arm two statements, which the shape pass reads correctly as a second decision, not a false positive. Moving the covered-set read into `span_around` and `async_span_around` themselves (each now taking the whole signature and answering `syn::Result<Block>`), with `capture_around` also answering `syn::Result<Block>` so no arm needs an `Ok(..)` wrapper either, measures 0 findings again, matching `HEAD` | a disposable detached worktree on `lld/lid-rs-macros--parameter-bound`, the Phase 7 seat's own uncommitted edits to `expand.rs` applied, each shape tried in turn; `cargo lid-rs shape`, read from `lid-rs-macros/docs/intent/shape.md`'s own slice table, in a private `TMPDIR`; the worktree removed after |
| Wrapping `capture_around`'s own unchanged call instead (`Ok(capture_around(paths, &f.block))`, `capture_around` left answering plain `Block`) | Also wrong, one rule later: `lid-rs-macros`'s own count still rises to 1, this time under F3 — the arm's own call (`Ok(..)`) is admitted, but its one argument is itself a call, a form F3 denies | same worktree, the same two fns edited back and forth, each shape re-measured with `cargo lid-rs shape` |
| The corrected shape's own gate subset | Clean: `cargo clippy -p lid-rs-macros -p lid-rs --all-targets -- -D warnings` exits 0; `cargo test -p lid-rs --lib -- lid_rs_macros::` passes every trybuild and scratch-crate case, the `param_bound` fixtures included | same worktree, same private `TMPDIR`, both commands run directly against the corrected shape |
| This document's own Check 12 scope, on the corrected shape | The wiring diff's own mutants: 6, not 5 — `cite_fn`, `observed`, `span_around`, `async_span_around` and `refuse_non_identifier_covered_param` unchanged from the row already predicted; `capture_around` newly in scope, its own signature and body both changing under this correction; `param_record_tokens` never in scope at all — its own body is untouched by the wiring diff at either shape, so it carries no mutant of its own here, and the row that named it was one function too many | same worktree, `cargo mutants -p lid-rs-macros -p lid-rs --list --json --in-diff` against a diff of the wiring change over the branch's own last Phase 1 commit, run once per shape, mutants counted by function name from the JSON; the worktree removed after |

### Design

The bound is the recording call itself (owner decision Q13 A, over
parameters): there is no separate assertion. Five ideas, each a decision
with its own claim below:

1. A covered parameter's field is reserved `Empty` on the span the moment it
   opens, the same way `lid.outcome` already is.
2. A receiver, a marked parameter, or a closure/fn-value-typed parameter is
   never covered — no field, no call.
3. A covered parameter whose pattern is not a plain identifier is refused at
   compile time, checked after mark-stripping and after the closure
   exemption, so a marked or exempt parameter's own pattern stays whatever
   grammar already governs it, not this bound's.
4. The recording call itself is bounded on `Traceable`; a covered
   parameter's type that does not carry it fails to compile there, spanned
   on the parameter's own declared type where it can be named, or on the
   parameter's own identifier for an argument-position `impl Trait`
   parameter whose type cannot be named at all (measured, "Facts", above).
5. The call honours `RECORDED`: `false` leaves the field exactly as
   reserved, `Empty`.

```rust,ignore
// ---- The parameter bound (owner decision Q13 A, over parameters) --------

/// Every parameter of `sig` the parameter bound covers: not a receiver, not
/// marked `#[lid(untraced)]` (read here, before `mark_statements` strips
/// it — a marked parameter's own pattern stays that grammar's concern, not
/// this one's), and not a closure or fn-value type (`is_closure_or_fn_value`,
/// unchanged from the reference spike). A covered parameter whose pattern is
/// not a plain identifier is refused (`recordable_param_identifier`): the
/// field name this bound records it under needs one. Called only from
/// `observed`'s own `Implements` arms — `#[validates]` records no parameter,
/// and that is `capture_around`'s own arm never calling this at all, not a
/// dispatch decision this fn or any other makes.
fn recordable_params(sig: &syn::Signature) -> syn::Result<Vec<(Ident, syn::Type)>> {
    sig.inputs
        .iter()
        .filter_map(|arg| match arg {
            syn::FnArg::Receiver(_) => None,
            syn::FnArg::Typed(pat_type) => recordable_param(pat_type, &sig.generics),
        })
        .collect::<syn::Result<Vec<_>>>()
}

/// One typed parameter, when the bound covers it: `None` for an
/// already-marked parameter or a closure/fn-value type, `Some(Err(_))` for a
/// covered parameter whose pattern is not a plain identifier.
fn recordable_param(pat_type: &syn::PatType, generics: &syn::Generics) -> Option<syn::Result<(Ident, syn::Type)>> {
    if lid_mark(&pat_type.attrs).is_some() {
        return None;
    }
    if is_closure_or_fn_value(&pat_type.ty, generics) {
        return None;
    }
    Some(recordable_param_identifier(&pat_type.pat).map(|ident| (ident, (*pat_type.ty).clone())))
}

/// The identifier a covered parameter's pattern names, or the refusal when
/// it is not a plain identifier pattern with no sub-pattern — `mut`/`ref`
/// allowed, the same shape the mark grammar already allows of a marked
/// parameter (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark
/// vocabulary)"). Complete at Phase 3: the decision needs nothing this
/// document has not already built; only its refusal is genuinely new.
fn recordable_param_identifier(pat: &syn::Pat) -> syn::Result<Ident> {
    if let syn::Pat::Ident(ident) = pat
        && ident.subpat.is_none()
    {
        return Ok(ident.ident.clone());
    }
    Err(refuse_non_identifier_covered_param(pat))
}

/// The error a covered parameter's own pattern reports when it is not a
/// plain identifier: the genuine new content behind
/// `ANonIdentifierPatternCoveredParameterFailsToCompile`. A separate fn from
/// the mark grammar's own `refuse_non_identifier_pattern`, not a shared one:
/// the two grammars' own wording differs (this one names the rewrite the
/// bound wants; the mark's names the mark it strips), and sharing one
/// constructor would let an edit to either message silently change the
/// other's.
fn refuse_non_identifier_covered_param(pat: &syn::Pat) -> syn::Error {
    syn::Error::new_spanned(
        pat,
        "lid-rs: `#[implements]` records this parameter by name; bind a name here and destructure in the body",
    )
}

/// Whether `ty` is a closure or fn-value type, exempt from the parameter
/// bound: an argument-position `impl Fn*`, a `dyn Fn*` trait object (bare or
/// behind `Box`/`Rc`/`Arc`/a reference), a fn-pointer type, or a bare generic
/// type parameter of the enclosing fn whose own declared bound names a `Fn`
/// family trait. Non-`Fn` argument-position `impl Trait` is not exempt: the
/// parameter's value is in hand even though its type cannot be named, so the
/// recording call still reports a comprehensible `E0277` naming it.
/// Syntactic and shallow, like every other pass in this workspace (README
/// §12) — it cannot see through a type alias.
fn is_closure_or_fn_value(ty: &syn::Type, generics: &syn::Generics) -> bool {
    if let Some(inner) = transparent_wrapper(ty) {
        return is_closure_or_fn_value(inner, generics);
    }
    if matches!(ty, syn::Type::BareFn(_)) {
        return true;
    }
    if let Some(bounds) = fn_family_bounds(ty) {
        return bounds.iter().any(bound_is_fn_family);
    }
    is_closure_or_fn_value_path(ty, generics)
}

/// The inner type a reference, a parenthesized type, or a token group
/// transparently wraps.
fn transparent_wrapper(ty: &syn::Type) -> Option<&syn::Type> {
    if let syn::Type::Reference(r) = ty {
        return Some(&r.elem);
    }
    if let syn::Type::Paren(p) = ty {
        return Some(&p.elem);
    }
    if let syn::Type::Group(g) = ty {
        return Some(&g.elem);
    }
    None
}

/// The bounds an argument-position `impl Trait` or a `dyn`-trait-object type
/// carries.
fn fn_family_bounds(ty: &syn::Type) -> Option<&syn::punctuated::Punctuated<syn::TypeParamBound, syn::Token![+]>> {
    if let syn::Type::ImplTrait(it) = ty {
        return Some(&it.bounds);
    }
    if let syn::Type::TraitObject(to) = ty {
        return Some(&to.bounds);
    }
    None
}

/// `is_closure_or_fn_value`'s `syn::Type::Path` case: an angle-bracketed
/// generic argument that is itself a closure or fn-value (recursively) makes
/// the whole path exempt; a bare path with none names a bare generic type
/// parameter of the enclosing fn, exempt when its own bound names a `Fn`
/// family trait.
fn is_closure_or_fn_value_path(ty: &syn::Type, generics: &syn::Generics) -> bool {
    let syn::Type::Path(p) = ty else { return false };
    let Some(seg) = p.path.segments.last() else { return false };
    if let syn::PathArguments::AngleBracketed(args) = &seg.arguments {
        return args
            .args
            .iter()
            .any(|arg| matches!(arg, syn::GenericArgument::Type(inner) if is_closure_or_fn_value(inner, generics)));
    }
    generics.params.iter().any(|param| {
        let syn::GenericParam::Type(tp) = param else { return false };
        tp.ident == seg.ident && tp.bounds.iter().any(bound_is_fn_family)
    })
}

/// Whether `bound` names `Fn`, `FnMut`, or `FnOnce`.
fn bound_is_fn_family(bound: &syn::TypeParamBound) -> bool {
    let syn::TypeParamBound::Trait(t) = bound else { return false };
    t.path.segments.last().is_some_and(|seg| matches!(seg.ident.to_string().as_str(), "Fn" | "FnMut" | "FnOnce"))
}

/// One recordable parameter's span field declaration: `lid.param.<name> =
/// field::Empty,`, reserved at span creation the same way `lid.outcome` is.
fn param_field_decl((ident, _ty): &(Ident, syn::Type)) -> TokenStream {
    quote! { lid.param.#ident = ::lid_rs::__private::tracing::field::Empty, }
}

/// The span `param_record_call`'s own call is attributed to: the parameter's
/// own declared type, where it can be named, or its identifier, for an
/// argument-position `impl Trait` parameter whose type cannot be named at
/// all (measured, "Facts", above). Tested with `matches!`, not a `match`
/// naming one variant and a wildcard for the rest: `syn::Type` is
/// non-exhaustive, and this workspace denies `wildcard_enum_match_arm`
/// (`Cargo.toml`, `[workspace.lints.clippy]`) — measured, "Facts", above,
/// the same idiom `is_closure_or_fn_value`'s own `matches!(ty,
/// syn::Type::BareFn(_))` already uses. `ty.span()` needs
/// `syn::spanned::Spanned` in scope, imported locally in this fn's own body
/// rather than at the file's top: no other fn in this file spans a
/// `syn::Type` directly.
fn param_record_span(ident: &Ident, ty: &syn::Type) -> proc_macro2::Span {
    use syn::spanned::Spanned;
    if matches!(ty, syn::Type::ImplTrait(_)) {
        ident.span()
    } else {
        ty.span()
    }
}

/// One recordable parameter's recording call, run once right after the span
/// opens: `::lid_rs::__private::record_param(&__lid_span, "lid.param.<name>",
/// &<name>)`, spanned by `param_record_span` so an unsatisfied `Traceable`
/// bound is reported at the parameter, not at `#[implements]`'s own
/// attribute line — the reference spike's own, plainer form did the latter
/// (measured, "Facts", above).
fn param_record_call((ident, ty): &(Ident, syn::Type)) -> TokenStream {
    let field = format!("lid.param.{ident}");
    let span = param_record_span(ident, ty);
    quote_spanned! {span=>
        ::lid_rs::__private::record_param(&__lid_span, #field, &#ident);
    }
}

/// The two token groups a slice of recordable parameters contributes to a
/// span's construction, each already joined into one stream: their
/// `field::Empty` declarations for `span!`'s own argument list (`span_around`
/// and `async_span_around` splice this once, with no repetition operator of
/// their own), and their `record_param` calls to run once the span exists.
fn param_record_tokens(recorded_params: &[(Ident, syn::Type)]) -> (TokenStream, TokenStream) {
    let fields = recorded_params.iter().map(param_field_decl).collect();
    let records = recorded_params.iter().map(param_record_call).collect();
    (fields, records)
}
```

This is Phase 7's own wiring, the last edit that slice lands ("Per-phase
sequence", below) — every fn above lands complete at Phase 3, uncalled, and
these four stay exactly as they are today until Phase 7 reaches them.

`span_around` and `async_span_around` each compute the covered set
themselves, from the whole signature `observed` already hands them, rather
than `observed` computing it once, inline in its own arms, and passing it
down. The inline form was tried and measured wrong: it turns one arm into a
two-statement block — a `let` for the covered set, then the wrapped call —
which the shape pass reads correctly as a second decision, not a false
positive (`ABodyWithMoreThanOneDecisionStructureIsALeafUnderF2`; "Facts",
above). Read before stripping, on the same signature, is already this
crate's own established idiom (the mark vocabulary's own text, same
reasoning); each of `span_around` and `async_span_around` performs that read
itself now, and `capture_around` performs none — a `#[validates]` fn records
no parameter, so its own arm calls `capture_around` and nothing else.
`recorded_params_for` is not a fn this document keeps: its own
`Verb::Validates` arm answered a value `observed`'s own `Validates` arm never
read, a decision no claim owned and no validator could observe (the
dispatch/work rule). `cite_fn` still calls `observed` — and assigns its own
wrapped block — before `mark_statements` runs:

```rust,ignore
fn cite_fn(mut f: ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<TokenStream> {
    refuse_async(&f.sig, verb)?;
    let item_expr = item_path_expr(&f.sig.ident);
    f.block = Box::new(observed(&f, paths, verb)?);
    let marks = mark_statements(&mut f, verb, &item_expr)?;
    for path in paths {
        let registration = edge_registration(verb, path, &item_expr);
        f.block.stmts.insert(0, parse_quote!(#registration));
    }
    for statement in marks {
        f.block.stmts.insert(0, parse_quote!(#statement));
    }
    f.attrs.extend(doc_attrs(&f.sig.ident, verb, paths));
    Ok(f.into_token_stream())
}

fn observed(f: &ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<Block> {
    match (verb, f.sig.asyncness.is_some()) {
        (Verb::Implements, true) => async_span_around(&f.sig, paths, &f.block),
        (Verb::Implements, false) => span_around(&f.sig, paths, &f.block),
        (Verb::Validates, _) => capture_around(paths, &f.block),
    }
}

fn span_around(sig: &syn::Signature, paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    Ok(parse_quote!({
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::__private::tracing::Level::INFO,
            #name,
            lid.claims = paths_joined(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_entered = __lid_span.enter();
        let __lid_returned = ::lid_rs::validate::Returned::of(&__lid_span);
        #body
    }))
}

fn async_span_around(sig: &syn::Signature, paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let fake_return_edge = fake_return_edge(&sig.output);
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    Ok(parse_quote! {{
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::__private::tracing::Level::INFO,
            #name,
            lid.claims = paths_joined(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_inner = __lid_span.clone();
        ::lid_rs::__private::tracing::Instrument::instrument(
            async move { #fake_return_edge #body },
            __lid_inner,
        )
        .await
    }})
}

fn capture_around(paths: &[Path], body: &Block) -> syn::Result<Block> {
    Ok(parse_quote!({ /* unchanged from today: captures, reports, resumes */ }))
}
```

`capture_around` is unchanged from today except its own return type: always
`Ok`, so `observed`'s `Validates` arm is the call alone, no wrapping needed —
the same reason neither `Implements` arm needs one either. Wrapping its
unchanged call instead (`Ok(capture_around(paths, &f.block))`, leaving
`capture_around` answering plain `Block`) was tried and measured wrong too:
the arm is still one call (`Ok(..)`), which the shape pass's own F2 admits,
but that call's one argument is itself a call — a form F3 denies — so the
same finding returns, one rule later ("Facts", above; "Decisions", below).

`param_records` runs once, before the body is wrapped in `async move { .. }`
and handed to `Instrument::instrument` — but this whole block is the
`async fn`'s own body, and nothing in an `async fn`'s body runs before its
returned future is first polled: rustc's own desugaring turns the block into
a state machine whose first poll executes every statement up to its own
first `.await` point, span creation and `param_records` included, then
suspends there. So an async fn's covered parameters are read and recorded
once, during that first poll, never once per poll: the same statement
placement `span_around`'s own sync case already uses, one line earlier than
the `async move` block that would otherwise move the value away from it.

**The companion's own `record_param`** (`lid-rs/src/lib.rs`'s `__private`
module) is the leaf every covered parameter's call reaches:

```rust,ignore
pub fn record_param<T: crate::vocab::Traceable + ?Sized>(span: &tracing::Span, field: &str, value: &T) {
    if T::RECORDED {
        struct AsRecorded<'a, T: ?Sized>(&'a T);
        impl<T: crate::vocab::Traceable + ?Sized> core::fmt::Display for AsRecorded<'_, T> {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                self.0.record(f)
            }
        }
        span.record(field, tracing::field::display(AsRecorded(value)));
    }
}
```

It calls `Traceable::record` directly, never `vocab::recorded`/
`vocab::render`: the reference spike routed its own equivalent call through
`vocab::recorded`, which is itself `#[implements]`-cited, so its own sole
parameter fell inside this same bound's scope and the two functions
recursed without bound (`record_param::<T>` rendering via `recorded::<T>`,
whose own instrumentation called `record_param::<&T>`, one reference deeper
every round trip, forever — measured there: `cargo build`/`cargo test --doc`
overflow the trait solver or, past a raised `#[recursion_limit]`,
monomorphization itself; `cargo check`/`clippy` stay green either way, since
neither performs codegen). The spike's own fix extracted a second, uncited
`vocab::render` fn — but that fn lives in `vocab/mod.rs`, another slice's
file this document's own phases may not write. Calling `Traceable::record`
directly instead needs no such fn at all: `record` is `Traceable`'s own
provided method (`lid-rs/src/vocab/mod.rs`, landed in the vocab slice's own
"Amendment 2026-09-26 (recording)"), already public, and none of its own
family impls calls back into `recorded` or `record_param`: the forwarding
family (`&T`, `&mut T`, `Box<T>`, `Arc<T>`) has its own `record` call
`(**self).record(f)` directly, one level of indirection at a time, never
through `recorded`, so this path cannot recurse the way the spike's own did.
**The gate step that would catch a regression back to the recursive form:**
`cargo test --doc` (or a plain `cargo build`) — `cargo check` and `clippy`
perform no codegen and stay green under either form, exactly as the
reference spike measured.

**`record_param` itself carries no `#[implements]` citation — a rejected
alternative, not an oversight.** `recorded`/`captured` are real,
`#[implements]`-cited fns and this document initially modelled
`record_param` the same way. But `record_param<T: Traceable + ?Sized>`'s own
third parameter, `value: &T`, is itself a covered parameter under this same
bound once `record_param` is cited: `T: Traceable` is already true by
`record_param`'s own signature, so `recordable_param` would include it, and
`cite_fn` would splice a call
`record_param(&__lid_span, "lid.param.value", &value)` into `record_param`'s
own generated body. That call's own third argument has type `&(&T)`, i.e. it
resolves to `record_param::<&T>` — the
exact recursion class the paragraph above already measures, here through
self-citation rather than through `vocab::recorded`, and unbounded for the
same reason (`&T: Traceable` holds for any `T: Traceable`, so the next
round's own bound is satisfied too, forever). `record_param` is instead
hand-edged, the same mechanism `lid-rs-macros`'s own private functions
already use, for a different reason than theirs (self-recursion here, the
proc-macro boundary there — "Decisions", below).

### Shape

Measured shape-clean on the shape below, not the first attempt at it: computing
the covered set inline in `observed`'s own arms measured one finding
(`lid-rs-macros`'s own slice rising from 0 to 1, under F2); moving that
computation into `span_around` and `async_span_around` themselves, with
`capture_around` also answering `syn::Result<Block>` so neither arm needs a
wrapping call, measures 0 findings again, matching HEAD ("Facts", above).
Every row below is the corrected shape.

| Item | Role |
|---|---|
| `recordable_params` | Leaf: iterator composition over `recordable_param`, no decision of its own. |
| `recordable_param` | Flow: two decisions in sequence — marked, then closure/fn-value — each answering `None`; delegates the covered case to `recordable_param_identifier`. |
| `recordable_param_identifier` | Flow: one decision (a let-chain, not a `match`), over whether `pat` is a plain identifier with no sub-pattern, delegating the false arm to `refuse_non_identifier_covered_param`. |
| `refuse_non_identifier_covered_param` | Leaf: pure construction, the genuine new content behind `ANonIdentifierPatternCoveredParameterFailsToCompile`. |
| `is_closure_or_fn_value` | Flow: routing among four kinds — transparent wrapper, bare fn, `impl`/`dyn` bounds, path. |
| `transparent_wrapper` | Flow: routing among three kinds, no decision beyond which variant `ty` is. |
| `fn_family_bounds` | Flow: routing between two kinds. |
| `is_closure_or_fn_value_path` | Flow: routing among generic-argument recursion and bare-generic-bound, over `syn::Type::Path`'s own shape. |
| `bound_is_fn_family` | Leaf: one lookup over a fixed word set, no decision of its own beyond `syn`'s own non-exhaustive match, guarded structurally. |
| `param_field_decl` | Leaf: pure construction. |
| `param_record_span` | Flow: one decision, over whether `ty` is `impl Trait`. |
| `param_record_call` | Leaf: pure construction, the genuine new content behind `ACoveredParameterThatIsNotTraceableFailsToCompile`'s own spanning. |
| `param_record_tokens` | Leaf: iterator composition over `param_field_decl` and `param_record_call`, no decision of its own. |
| `cite_fn` | Flow: unchanged shape; calls `observed` before `mark_statements` now, not after, and propagates its own `?`. |
| `observed` | Flow: one decision, unchanged shape (`verb` × asyncness); every arm is the one call to `async_span_around`, `span_around` or `capture_around` and nothing else — the covered-parameter read moved into the two `Implements` leaves themselves, so no arm carries a second statement. |
| `span_around` | Leaf: pure construction, now also the genuine new content behind `ARecordableParametersFieldIsCarriedOnTheSpan`'s sync half; its own first statement, `recordable_params(sig)?`, is the read `observed`'s arm no longer performs. |
| `async_span_around` | Leaf: pure construction, now also the genuine new content behind `ARecordableParametersFieldIsCarriedOnTheSpan`'s async half and `AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll`; reads its own covered-parameter set the same way `span_around` now does. |
| `capture_around` | Leaf: pure construction, answering `syn::Result<Block>`, always `Ok` — so `observed`'s `Validates` arm needs no wrapping call, the same reason neither `Implements` arm does. |
| `record_param` (companion) | Flow: one decision, over `T::RECORDED`; the genuine new content behind `ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded` and `ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded`. |

### Phase 2: exact text

Nine claims, appended to `lid-rs/src/lid_rs_macros/spec.rs` after
`AMarkOnAReceiverFailsToCompile`; nothing already registered is touched.

```rust,ignore
// ---- Amendment 2026-09-27 (the parameter bound) --------------------------

/// When [`implements`](macro@crate::implements) is written on a fn, sync or
/// async, the `tracing::Span` it opens shall carry a `lid.param.<name>`
/// field, left `Empty`, for every parameter that is neither a receiver, nor
/// marked `#[lid(untraced)]`, nor a closure or fn-value type.
#[derive(Spec)]
pub struct ARecordableParametersFieldIsCarriedOnTheSpan;

/// When [`implements`](macro@crate::implements) is written on a method, its
/// receiver shall carry no `lid.param` field.
#[derive(Spec)]
pub struct AReceiverIsNeverRecorded;

/// When a parameter carries `#[lid(untraced)]`, the `tracing::Span`
/// [`implements`](macro@crate::implements) opens shall carry no `lid.param`
/// field for it: the parameter bound treats it the same way it treats a
/// receiver.
#[derive(Spec)]
pub struct AMarkedParameterCarriesNoParamField;

/// When a parameter's declared type is a closure or fn-value type, the
/// `tracing::Span` [`implements`](macro@crate::implements) opens shall carry
/// no `lid.param` field for it, the same way a marked parameter's does not.
#[derive(Spec)]
pub struct AClosureOrFnValueParameterCarriesNoParamField;

/// When [`implements`](macro@crate::implements) is given a parameter the
/// parameter bound covers whose pattern is not a plain identifier pattern
/// with no sub-pattern, compilation shall fail with one diagnostic naming the
/// rewrite: bind a name here and destructure in the body.
#[derive(Spec)]
pub struct ANonIdentifierPatternCoveredParameterFailsToCompile;

/// When [`record_param`](fn@crate::__private::record_param) is called with a
/// value whose type's `RECORDED` is `true`, the span field it was given
/// shall carry what `Traceable::record` wrote for the value.
#[derive(Spec)]
pub struct ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded;

/// When [`record_param`](fn@crate::__private::record_param) is called with a
/// value whose type's `RECORDED` is `false`, the span field it was given
/// shall be `Empty`.
#[derive(Spec)]
pub struct ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded;

/// When [`implements`](macro@crate::implements) covers a parameter whose
/// declared type is not `Traceable`, compilation shall fail with one
/// diagnostic spanned on the parameter's own type where it can be named, or
/// on the parameter's own identifier for an argument-position `impl Trait`
/// parameter.
#[derive(Spec)]
pub struct ACoveredParameterThatIsNotTraceableFailsToCompile;

/// When [`implements`](macro@crate::implements) is written on an `async fn`
/// with a parameter the parameter bound covers, the recording call shall run
/// once, during that fn's future's first poll, not once per poll.
#[derive(Spec)]
pub struct AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll;
```

`AReceiverIsNeverRecorded` and `AMarkedParameterCarriesNoParamField` and
`AClosureOrFnValueParameterCarriesNoParamField` are each implemented by
`recordable_params`/`recordable_param`'s own filtering data alone (an
excluded parameter's absence from the recorded set, not a fallible
computation), so each is true from Phase 3 onward and cannot go red at Phase
5 the ordinary way; each is held to its own trybuild `pass/` fixture (a
receiver-plus-covered-parameter method, a marked non-Traceable parameter, and
a closure parameter, respectively — "Validation", below) rather than to a
red/green toggle, the same standing this document's own precedent gives a
claim implemented only by data (README §6.4).

The companion's doc-attribute list (`lid-rs/src/lib.rs`, current text ending
`... [`crate::lid_rs_macros::spec::AMarkOnAReceiverFailsToCompile`]."]`)
gains nine more links, appended in the same order as the claims above, before
the closing `."]`. The `const _` block gains one new comment and nine
`macro_edge!` lines, after the existing mark-vocabulary block and before its
closing `};`:

```rust,ignore
// The parameter bound: kept by `recordable_params`,
// `recordable_param`, `recordable_param_identifier`,
// `refuse_non_identifier_covered_param`, `is_closure_or_fn_value`,
// `transparent_wrapper`, `fn_family_bounds`, `is_closure_or_fn_value_path`,
// `bound_is_fn_family`, `param_field_decl`, `param_record_span`,
// `param_record_call` and `param_record_tokens` in `lid_rs_macros::expand`,
// and by `record_param` in this crate's own `__private` module — hand-edged
// despite being a real, linkable fn, since a live citation on it would
// recurse into itself through its own `Traceable`-bounded parameter
// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
// bound)").
macro_edge!(crate::lid_rs_macros::spec::ARecordableParametersFieldIsCarriedOnTheSpan, "lid_rs_macros::expand");
macro_edge!(crate::lid_rs_macros::spec::AReceiverIsNeverRecorded, "lid_rs_macros::expand");
macro_edge!(crate::lid_rs_macros::spec::AMarkedParameterCarriesNoParamField, "lid_rs_macros::expand");
macro_edge!(crate::lid_rs_macros::spec::AClosureOrFnValueParameterCarriesNoParamField, "lid_rs_macros::expand");
macro_edge!(crate::lid_rs_macros::spec::ANonIdentifierPatternCoveredParameterFailsToCompile, "lid_rs_macros::expand");
macro_edge!(crate::lid_rs_macros::spec::ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded, "lid_rs::__private::record_param");
macro_edge!(crate::lid_rs_macros::spec::ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded, "lid_rs::__private::record_param");
macro_edge!(crate::lid_rs_macros::spec::ACoveredParameterThatIsNotTraceableFailsToCompile, "lid_rs_macros::expand");
macro_edge!(crate::lid_rs_macros::spec::AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll, "lid_rs_macros::expand");
```

### Validation

Two new directories, each its own harness, following the mark vocabulary's
own precedent (PO ruling 2026-09-26 (marks survey) Q5, the top-level
`tests/ui/{pass,fail}` globs already citing other, gated claims):
`lid-rs/tests/ui/param_bound/pass/` and `.../fail/`.

**Compile-fail (`fail/`), each with a pinned `.stderr`:**

- `non_traceable_named.rs` — a covered parameter of a plain named,
  non-Traceable type. Validates `ACoveredParameterThatIsNotTraceableFailsToCompile`'s
  named-type half.
- `non_traceable_impl_trait.rs` — a covered, non-Traceable
  argument-position `impl Trait` parameter (not `Fn`-family). Validates the
  same claim's `impl Trait` half.
- `tuple_pattern.rs` — `(a, b): (i32, i32)`. Validates
  `ANonIdentifierPatternCoveredParameterFailsToCompile`'s tuple-pattern half.
- `wildcard_param.rs` — `_: NotTraceable`. Validates the same claim's
  wildcard half.

**Compile-pass (`pass/`):**

- `receiver.rs` — a method whose receiver's own type is explicitly
  `NotTraceable` (the same fixture type `marked_param.rs` uses, so a
  regression that started recording the receiver would fail to compile
  there, not pass by accident because the receiver happened to be
  `Traceable` too), plus one concrete Traceable parameter. Validates
  `AReceiverIsNeverRecorded` (via the assertion below, not a red/green
  toggle) and `ARecordableParametersFieldIsCarriedOnTheSpan`.
- `marked_param.rs` — `#[lid(untraced)] value: NotTraceable`. Validates
  `AMarkedParameterCarriesNoParamField`.
- `closure_param.rs` — `handler: impl FnMut(&str)`. Validates
  `AClosureOrFnValueParameterCarriesNoParamField`'s `impl Fn` half.
- `reference_to_closure_param.rs` — `handler: &mut dyn FnMut(&str)`, the
  same shape six real `turn.rs` sites already carry directly (`drive`,
  `acted`, `answered`, `completed`, `responded`, `asked_for_tools`, "Facts",
  above) — guards `transparent_wrapper`'s reference-unwrap step in this
  fixture set too, not only through those real citations.
- `bare_generic_fn_param.rs` — `fn traced<F: FnMut(&str)>(handler: F)`. No
  real site anywhere in the workspace exercises `is_closure_or_fn_value_path`'s
  own bare-generic-bound branch (measured, "Facts", above); this fixture is
  the only guard on it.
- `container_of_closure_param.rs` — three covered parameters on one fn:
  `boxed: Box<dyn Fn()>`, `optional: Option<&dyn Fn(u8)>`, and
  `nested: Vec<Box<dyn Fn()>>`, each called so the closures inside actually
  run. No real site anywhere in the workspace exercises
  `is_closure_or_fn_value_path`'s own recursive angle-bracketed-argument
  branch (measured, "Facts", above); this fixture is the only guard on it,
  and on all three of its shapes at once rather than only the first one
  found.
- `non_fn_impl_trait_param.rs` — `value: impl core::fmt::Debug + Traceable`,
  called with `42_u32`, asserting `lid.param.value` is present and equal to
  `"42"`. The written bound must itself name `Traceable`: an
  argument-position `impl Trait` parameter is an anonymous type parameter
  checked at its own definition, so `Debug` alone can never satisfy
  `record_param`'s own `T: Traceable` bound, whatever a caller passes
  (measured, "Facts", above). Validates that a non-`Fn`-family `impl Trait`
  parameter is covered and recorded (guards `bound_is_fn_family`'s own "not
  every `impl`/`dyn` bound is exempt" reading).
- `recorded_skip_param.rs` — a parameter typed `#[trace(skip)]`
  (`RECORDED = false`). Validates `ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded`
  via the assertion below.

A widened clippy scratch-crate validator (the same shape PO ruling
2026-09-27 (mark vocabulary Phase 5 vacuity review) W1 gave the mark
vocabulary's own fixture) compiles one `pub`, documented,
`#[implements]`-cited fn per `pass/` shape above under
`cargo clippy --all-targets -- -D warnings` with the root lint table copied in, proving
each shape compiles under no warnings — the receiver, the marked, the two
closure shapes, the bare generic, the container-of-closure shapes, the
non-`Fn` `impl Trait`, and the `RECORDED = false` shapes together, plus one
`async fn` shape with a covered parameter, for
`AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll`'s own timing:
the fixture's own `#[cfg(test)]` test polls that future by hand and reads
its `Traceable` impl's own `static` call counter three times — `0` once
the future is created and before any poll, `1` once the first poll returns
(`Pending`, since the future yields before it completes), and `1` again
after it completes — pinning the call to the first poll itself, not merely
to some point before completion.

**The end-to-end validator (real values, real trace).** Home: a second
`#[test]` inside that same scratch fixture crate's own
`#[cfg(test)] mod tests`, beside the async counter test above — not
`lid-rs`'s own test module, and not `validate`'s test module the reference
spike used. A real, `#[implements]`-cited fixture fn,
`traced(value: u32, hidden: Hidden)` (`Hidden` a `#[trace(skip)]`-typed
parameter, the same shape `pass/recorded_skip_param.rs` uses), cited on the
scratch crate's own
`spec::FixtureClaim` — the same claim every `pass/` shape above already
carries, so no second scratch claim is needed. Called from inside that same
test, under `lid_rs::validate::captured`:

- with two differing values, `distinct_inputs` accepts the trace;
- with two equal values, it rejects the trace;
- the first span's own fields equal exactly `[("lid.param.value", "1")]`,
  so the `#[trace(skip)]`-typed parameter never appears there.

`distinct_inputs`'s own `&SpecMeta` argument is the scratch claim's own
registration, found in that build's own `lid_rs::SPECS` by
`<spec::FixtureClaim as lid_rs::Spec>::NAME` — the scratch crate's own
nested build, never `lid-rs`'s own, so nothing this slice registers rises
in `lid-rs`'s own `trace.md`.

One `#[validates]` test in `lid-rs`'s own `lid_rs_macros::mod.rs` — the same
test that already builds, lints and runs the widened clippy scratch-crate
validator above — cites the union of the claims the two in-crate validators
once cited separately:
`ARecordableParametersFieldIsCarriedOnTheSpan`,
`ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded`,
`ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded`,
`AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll`, and
`validate`'s own
`TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters` and
`TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters`. Check 14
lets one test cite several claims by any one of their names; it keeps its
own already-established name,
`AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll`'s.

Rejected alternatives: an in-process fixture claim inside `lid-rs`'s own
test module, `lid_rs::lid_rs_macros::tests`, the shape this document once
used — measured on the Phase 5 tree:
`cargo test -p lid-rs --lib --locked -- --ignored regen` (the gate's own
`Step::Regen` command) rewrote `lid-rs/docs/intent/trace.md` with a new
section, `## lid_rs_macros::tests`,
reading `Claims: 0 controlled, 1 free, 1 total.`; `free_mark_rises`
(`cargo-lid-rs/src/phase/mod.rs`) compares a slice HEAD's copy lacks against
zero, so `Step::FreeMarks` would refuse the Phase 7 gate on that 0-to-1
free-mark rise. No workspace test module registers an in-process claim
today; the one precedent, the runtime end-to-end test, keeps its own
fixture claim inside a scratch crate too (`cargo-lid-rs/src/runtime/mod.rs`'s
own `probed_fixture`). Also rejected: moving the baseline instead of the
fixture, which games the ratchet rather than answering it; a second,
separate scratch crate, costing one more scratch build for every mutant
whose cited claims reach it, for no gain; and `validate`'s own test module,
the reference spike's own placement — `validate`'s own file is another
slice's, and this document's phases may edit only the companion and
`lid-rs-macros` itself.

### Check 12 (predicted, not measured — the gate's own run at Phase 7 is the real one)

This document's own scope excludes the reference spike's own `render`/
`recorded` mutants (`vocab/mod.rs`, a file this document never writes) and
`recorded_params_for`'s own two mutants (a dispatch fn this document
deletes); it adds a row for `refuse_non_identifier_covered_param`, a fn the
spike's own combined `require_identifier_pattern` did not separate out
("Facts", above).

`cargo mutants --list --in-diff`, run against the wiring diff itself (a
disposable detached worktree, "Facts", above), corrects the first row below:
`capture_around` is now part of the wiring diff, its own signature and body
both changing under this document's shape correction, and `param_record_tokens`
never was — its own body is untouched by the wiring diff at either shape, so
it carries no mutant here at all.

| Function(s) | Mutants | Predicted verdict |
|---|---|---|
| `cite_fn`, `observed`, `span_around`, `async_span_around`, `capture_around` | 6 | Caught: each is called unconditionally by every `#[implements]`/`#[validates]` citation in the workspace; forcing any of them to a default/empty value breaks compilation of virtually every dependent crate, or — for `capture_around` — silently empties every `#[validates]`-cited test's own body, which the workspace's own existing test suite, run broadly across every citing crate, is expected to notice. |
| `recordable_params` | 2 | Caught: an always-empty answer silences every real recording (caught by the end-to-end validator's differing-values half); an always-one-bogus-parameter answer names an identifier not in scope at almost every citation, breaking compilation. |
| `recordable_param` | 2 | Caught: an always-`None` answer silences recording everywhere (end-to-end validator); an always-`Some` answer reaches the ~86 marked parameters the cascade already added, most of them marked because their type is foreign, and calls `record_param` on a non-`Traceable` type there — a real compile break. |
| `recordable_param_identifier` | 2 | The "always `Ok`" mutant caught: `fail/tuple_pattern.rs` and `fail/wildcard_param.rs` would then compile, and trybuild's own `compile_fail` expectation reports the fixture succeeded when it should not have — the same shape the mark vocabulary's own `stale_check_blocks` empty-vec mutant is caught by. The let-chain's own operator-swap mutant is predicted unviable, the same reasoning already measured for the mark grammar's own `param_identifier` (the right-hand binding is not always live under a logical-or join). |
| `refuse_non_identifier_covered_param` | 1 | Predicted caught: a changed or emptied message mismatches `fail/tuple_pattern.rs` and `fail/wildcard_param.rs`'s own pinned `.stderr`, the same way a misspanned call is caught below. |
| `is_closure_or_fn_value`, `fn_family_bounds`, `bound_is_fn_family` | 6 | Caught: "always exempt" silences recording everywhere (end-to-end validator); "never exempt" reaches the real `impl`/`dyn Fn` sites named in "Facts", above, and the six real reference-to-closure sites in `turn.rs`, each a real compile break. |
| `transparent_wrapper` | 2 | Caught: "never unwraps" reaches `turn.rs`'s real reference-wrapped `dyn FnMut` sites (a compile break); "always unwraps to a leaked default" is unviable — `syn::Type` derives no `Default`. |
| `is_closure_or_fn_value_path` | 4 | Measured, not merely predicted ("Facts", above): 2 whole-function replace-with-`true`/`false` mutants and 2 operator-swap mutants on the bare-generic-bound arm, all 4 caught, against a fixture set covering both the bare-generic-bound arm (`pass/bare_generic_fn_param.rs`, plus a second, differently-bound generic parameter in the scratch test set to catch a short-circuit swap) and the recursive container arm (`pass/container_of_closure_param.rs`) — both gaps found here rather than left for Phase 7 to discover. |
| `param_field_decl`, `param_record_span`, `param_record_call` | 3 | Caught: each is reached by every covered parameter workspace-wide once wired; a malformed or misspanned token breaks compilation broadly, and the span choice itself is additionally guarded by the two compile-fail fixtures' own pinned `.stderr` (a wrong span pins the wrong line). |
| `record_param` | 1 | Caught by the end-to-end validator: forcing it to `()` silences every recording, so the differing-values half no longer differs. |

Totals: 29 mutants, 27 predicted caught by the reasoning above and 2 (both
on `is_closure_or_fn_value_path`'s bare-generic-bound arm) measured caught
directly, method in "Facts", above. None missed; none unviable except
`transparent_wrapper`'s own leaked-default mutant and
`recordable_param_identifier`'s own operator swap.

### What lands by hand

- **Before Phase 5** — the twelve fixture sources above (four `fail/`,
  eight `pass/`), without `.stderr` pins, the same "an empty glob passes
  vacuously" reasoning the mark vocabulary's own hand commit already gives.
- **After Phase 7's first gate** — the four `.stderr` pins, in a hand
  commit, generated with `TRYBUILD=overwrite` over the Phase 7 edits, which
  is the only way to produce them. The first gate is expected to refuse at
  LibTests on their absence.
- The gate-written documents are **not** in that hand commit. These are
  each library member's `trace.md` and `conformance.md`, `runtime.md`, and
  `lid-rs-macros/docs/intent/shape.md`. The gate writes them, and they land
  with the Phase 7 commit.
- Why (PO ruling 2026-09-27): `Step::FreeMarks`, `Step::MarkCounts`,
  `Step::ShapeCounts` and `Step::ConformCounts` each compare a working
  document against HEAD's copy. A hand-committed post-change copy makes the
  two equal, so a rise is hidden from the ratchet that must judge this
  change.

### Decisions

| Decision | Chosen | Rejected alternatives | Rationale |
|---|---|---|---|
| Where the unsatisfied-bound diagnostic points | `quote_spanned!`, spanned on the parameter's own declared type, or its identifier for `impl Trait` | The reference spike's own plain `quote!` (attribute-line span) | Measured, "Facts", above: the plain form points at `#[implements]`, telling a reader nothing about which of a fn's several parameters failed; the spanned form points at the parameter's own declaration. |
| `record_param`'s own citation | A hand edge, naming `lid_rs::__private::record_param`, despite being a real, linkable fn | A live `#[implements]` citation on it, the same treatment `recorded`/`captured` get | A live citation recurses into itself through its own `Traceable`-bounded `value: &T` parameter — the same recursion class the vocab-routing fix already measures, here through self-citation rather than through `vocab::recorded` ("Design", above). |
| `vocab::render`'s own routing | `record_param` calls `Traceable::record` directly | Extracting a second, uncited `vocab::render` fn, as the reference spike did | That fn lives in `vocab/mod.rs`, another slice's file this document's phases may not write (README constraint on slice ownership, this workspace's own convention); calling `record` directly needs no such fn and cannot recurse, since none of `Traceable`'s own family impls calls back into `recorded`/`record_param`. |
| The refusal fn for a non-identifier covered parameter | A new `refuse_non_identifier_covered_param`, parallel to the mark grammar's own `refuse_non_identifier_pattern` | Reusing the mark grammar's own fn | The two grammars' own wording differs; sharing one constructor would let an edit to either message silently change the other's. |
| `AReceiverIsNeverRecorded`/`AMarkedParameterCarriesNoParamField`/`AClosureOrFnValueParameterCarriesNoParamField`'s own proof | Each held to its own `pass/` fixture plus the widened clippy validator, not a red/green toggle | A synthetic Phase 5 red run | Each claim is implemented by `recordable_param`'s own filtering data alone — an excluded parameter's absence, not a fallible computation — so each is true from Phase 3 onward and cannot go red the ordinary way (README §6.4's own standing for a data-implemented claim). |
| Phase sequencing under the emission constraint | Every fn in "Design", above, lands complete at Phase 3 — including `record_param` and every closure/fn-value detection and field-construction fn — except `refuse_non_identifier_covered_param`, `todo!()` until Phase 7; `cite_fn`, `observed`, `span_around` and `async_span_around` are not touched at all until Phase 7, which wires them last | Wiring the emission at Phase 3 too, alongside the rest (makes Phase 5's own red check unsatisfiable — the paragraph below); or the reference spike's own shape, every new fn left undeclared until one Phase 7 commit | With `record_param` already complete, wiring `cite_fn`/`observed`/`span_around`/`async_span_around` at Phase 3 too would break nothing `cargo check` itself walks — the recording would already work, which is exactly the problem: `phase-check 5` requires every claim this change adds to be red for its own reason, and a working recording call answers that wrong. `ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded` would already be green from Phase 3 (the end-to-end validator would already pass), and every `fail/` fixture would already fail to compile — `E0277` for the two non-`Traceable` cases, a proc-macro panic from `refuse_non_identifier_covered_param`'s own `todo!()` for the two pattern cases — each red only through its own missing `.stderr` pin, which is not a red at all. Leaving every new fn undeclared trades that for phases with nothing to review and no compile-time skeleton for Phase 4 to descend into. Declaring but not wiring keeps Phase 3/4 real review material and a real red at Phase 5 (below) — the recording claims red by absence, the `fail/` fixtures red because they still compile — at the cost of a bounded, named dead-code window (below). |
| `record_param`'s body lands complete at Phase 3 | Its own leaf, and its `Display` wrapper, implemented in `lib.rs` at Phase 3, with the hand edges, rather than deferred to Phase 7 | Deferring it to Phase 7 alongside `refuse_non_identifier_covered_param`; moving it into the companion module and re-exporting it from `__private` | `record_param` lives in `lib.rs`, the companion's own crate root: the phase path policy's companion table (`cargo-lid-rs/src/phase/policy.rs`'s own `companion_table`) admits `src/lib.rs` at Phases 3 and 4, and only `tests/ui` at Phases 5 and 7 — a Phase 7 seat would be refused the one file its leaf is in. `record_param` is `pub` and unreached until Phase 7 wires the emission, so a complete body is inert until then, the same as every other Phase 3-complete fn. Re-exporting it from a companion module instead would change the path the hand edges and the `fn@` actor name both cite, already measured conformance-clean under the path this document uses ("Facts", above), and would put a non-test function in a module whose own build conditions this document does not own. |
| The end-to-end validator's home | A second `#[test]` inside the widened clippy scratch-crate validator's own fixture crate ("Validation", above), not `lid-rs`'s own test module, and not `validate`'s test module | The reference spike's own placement, in `validate`; this document's own earlier placement, a live fixture claim inside `lid-rs`'s own `lid_rs_macros::tests` | Check 14 lets one test cite several claims by any one of their names, so the merged `lid-rs` test cites this slice's own claims alongside `validate`'s two without editing `validate`'s own file; a fixture claim registered inside `lid-rs`'s own test module instead rises `trace.md`'s own free-claim count, which `Step::FreeMarks` refuses ("Validation", above) — the scratch crate's own claim registers only in its own nested build. |
| Where each `Implements` arm's covered-parameter set is computed | Inside `span_around` and `async_span_around` themselves, from the whole signature each already takes | Inline in `observed`'s own arms, one `let` plus the wrapped call (this document's own first draft, and what Phase 7 wired); once, in `cite_fn`, for every verb | The inline form makes one arm two statements, which the shape pass reads correctly as a second decision under F2 — `observed` stops being flow (measured, "Facts", above). Computing it once in `cite_fn` for every verb instead would run `recordable_params`, and its own refusal `refuse_non_identifier_covered_param`, against a `#[validates]` fn's parameters too; `capture_around` records no parameter, so a `#[validates]` fn refused over a tuple- or wildcard-patterned parameter it never needed to name is a refusal no claim of this document owns (the dispatch/work rule). |
| `capture_around`'s own return type | `syn::Result<Block>`, always `Ok`, so `observed`'s `Validates` arm is the call alone | `Ok(capture_around(paths, &f.block))`, `capture_around` left answering plain `Block` | Measured, "Facts", above: the arm's own call (`Ok(..)`) is admitted under F2, but its one argument is itself a call — a form F3 denies — reintroducing the same finding one rule later. Answering `syn::Result<Block>` directly needs no wrapping call in the arm at all. |

**Phase sequencing, settled.** The mark vocabulary's own dispatch functions
could land complete at Phase 3 because the mark grammar is opt-in and zero
real sites carried a mark then — every dispatch fn answered "nothing to do"
correctly for every existing citation. This bound is not opt-in:
`recordable_params` answers non-empty for virtually every existing citation
with a typed parameter, and `record_param` itself lands complete at Phase 3
regardless ("Decisions", above). Wiring `cite_fn`/`observed`/`span_around`/
`async_span_around` at Phase 3 too, alongside the rest, would break nothing
`cargo check` itself walks — with `record_param` already real, the
recording would already work, before Phase 5 writes a single validator.
That is exactly what `phase-check 5`'s own red check forbids: it requires
every claim this change adds to be red for its own reason, and a recording
call that already works answers that wrong. The end-to-end validator would
already pass, so `ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded`
would be green from Phase 3 onward, never toggling red-to-green the way
"Red at Phase 5" (below) requires. Every `fail/` fixture would already fail
to compile too — `E0277` for the two non-`Traceable` cases
(`fail/non_traceable_named.rs`, `fail/non_traceable_impl_trait.rs`), a
proc-macro panic from `refuse_non_identifier_covered_param`'s own `todo!()`
for the two pattern cases (`fail/tuple_pattern.rs`,
`fail/wildcard_param.rs`) — but each only through its own missing `.stderr`
pin, which trybuild has nothing yet to compare against; that is not a red
for the claim's own reason, the same "an empty glob passes vacuously" trap
this document's own hand commit already names ("What lands by hand",
above).

Leaving every new fn undeclared until one Phase 7 commit — the reference
spike's own shape — avoids that, but at a different cost: Phases 3
and 4 then carry nothing to review, and Phase 4 has no compile-time
skeleton to descend into. It is not adopted for that reason, not because
Phase 5 could not confirm a real red run — red by absence is genuine
(below), and this document's own earlier reading of that point was wrong.

Declaring every fn but the four above at Phase 3 gives Phase 3/4 real
review material and a real, panic-free red at Phase 5, at the cost of a
bounded, named dead-code window between Phase 3 and Phase 7: nothing calls
the twelve new closure-detection and field-construction fns, or
`refuse_non_identifier_covered_param`, until `observed` is wired at Phase 7,
so each is individually unreachable and each raises its own
`clippy::dead_code` error under `-D warnings` (measured on a scratch copy of
this exact split, "Facts", above; the precedent is `a86f3e7`, whose commit
body names its own predicted dead set the same way):

`recordable_params`, `recordable_param`, `recordable_param_identifier`,
`refuse_non_identifier_covered_param`, `is_closure_or_fn_value`,
`transparent_wrapper`, `fn_family_bounds`, `is_closure_or_fn_value_path`,
`bound_is_fn_family`, `param_field_decl`, `param_record_span`,
`param_record_call`, `param_record_tokens` — thirteen fns, each its own
Phase 3 commit-body line, no `#[allow]`, no underscore rename, no dummy
caller. `record_param` (`pub`, in `lid-rs/src/lib.rs`) raises none.

**Red at Phase 5, per claim.** The shared trybuild harness test (below) runs
both globs from one `#[test]` fn, the same shape the mark vocabulary's own
`mark` test already uses (`t.pass(..); t.compile_fail(..);` on one
`TestCases`): its own single pass/fail verdict is one test, not one per
fixture.

| Claim | Validator | Why red at Phase 5 |
|---|---|---|
| `ARecordableParametersFieldIsCarriedOnTheSpan` | the end-to-end validator | Genuinely red: `observed` is still today's, so no span anywhere carries `lid.param.*`. |
| `AReceiverIsNeverRecorded` | the shared trybuild harness test's own `pass/receiver.rs` | Red only through a neighbour: every `fail/` fixture in the same test unexpectedly compiles (below), so the one shared test is red; `receiver.rs` itself never toggles on its own (data-implemented, README §6.4). |
| `AMarkedParameterCarriesNoParamField` | the same shared test's own `pass/marked_param.rs` | Red only through the same neighbour. |
| `AClosureOrFnValueParameterCarriesNoParamField` | the same shared test's own `pass/closure_param.rs`, `pass/reference_to_closure_param.rs`, `pass/bare_generic_fn_param.rs`, `pass/container_of_closure_param.rs` | Red only through the same neighbour. |
| `ANonIdentifierPatternCoveredParameterFailsToCompile` | the same shared test's own `fail/tuple_pattern.rs`, `fail/wildcard_param.rs` | Genuinely red: `observed` never calls `recordable_params`, so nothing refuses either pattern and both fixtures compile when trybuild expects them not to. |
| `ACoveredParameterThatIsNotTraceableFailsToCompile` | the same shared test's own `fail/non_traceable_named.rs`, `fail/non_traceable_impl_trait.rs` | Genuinely red, the same way: the `Traceable` bound is applied nowhere yet, so both fixtures compile. |
| `ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded` | the end-to-end validator's differing-values half | Genuinely red: no span carries the field, so `distinct_inputs` never sees two differing recorded values. |
| `ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded` | the same shared trybuild test's own `pass/recorded_skip_param.rs`, and the end-to-end validator | The trybuild half is red only through the same neighbour; the end-to-end validator's own half is genuinely red — there is no field to be empty or otherwise, so its own assertion fails outright rather than confirming emptiness. |
| `AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll` | the widened clippy scratch-crate validator's own `async fn` fixture (a `static` call counter) | Genuinely red: the counter is never incremented, since nothing calls `record_param` yet, so both of the readings that should equal `1` — after the first poll, and after completion — read `0` instead. |

`AReceiverIsNeverRecorded`, `AMarkedParameterCarriesNoParamField` and
`AClosureOrFnValueParameterCarriesNoParamField` never toggle red-to-green on
their own even once the shared test turns green at Phase 7 — each is
implemented by `recordable_param`'s own filtering data alone, true from
Phase 3 onward (README §6.4). Once Phase 7 wires the emission, check 12's
own per-function mutants are their only guard against a wrong filter.

### Deferred

1. Owner decision Q13 A's own bound over an error type at a traced
   boundary — not addressed here; this document covers parameters only, per
   the mark vocabulary's own Deferred item 1, narrowed.
2. **The landing-order precondition Deferred item 5 named.** Met: "A
   precondition, met", above.
3. **The never-rising ratchet itself.** Built:
   `cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-27 (mark counts)".

### Per-phase sequence

1. Phase 1 — this amendment.
2. Phase 2 — the nine claims above, appended to
   `lid-rs/src/lid_rs_macros/spec.rs`, "Phase 2: exact text", above.
3. Phase 3 (own crate, `lid-rs-macros/src/expand.rs`; companion,
   `lid-rs/src/lib.rs`): every fn in "Design", above, lands complete —
   including `record_param` and its `Display` wrapper — except
   `refuse_non_identifier_covered_param`, `todo!()`, the same
   `let _ = (<params>,); todo!("<leaf name>")` form the mark vocabulary's
   own leaves use so `-D warnings` stays quiet without a `Debug` impl `syn`
   does not carry. `lib.rs` gains all nine doc-attribute links and all nine
   `macro_edge!` lines in its `const _` block — seven naming
   `lid_rs_macros::expand`, two naming `lid_rs::__private::record_param` —
   the exact text "Phase 2: exact text", above, gives. `cite_fn`,
   `observed`, `span_around` and `async_span_around` are **not** touched —
   they stay exactly as they are today; nothing calls the new fns, so
   nothing reaches a `todo!()`, and the thirteen new private ones are dead
   code until Phase 7 (named above). `record_param` lands complete here
   rather than at Phase 7 because it must: `lib.rs`'s own phase path policy
   admits `src/lib.rs` only at Phases 3 and 4
   (`cargo-lid-rs/src/phase/policy.rs`'s own `companion_table`), so a Phase
   7 seat could not write the one file its leaf is in.
   `intent_graph::every_spec_has_an_implementer` fails until all nine
   `macro_edge!` lines are in, and no phase check between Phase 3 and the
   Phase 7 gate runs it, so this step's own exit is checked by hand:
   `cargo test -p lid-rs --lib -- intent_graph::`.

   **Hand commit** (before Phase 5, "What lands by hand", above): the
   twelve fixture sources, without `.stderr`.
4. Phase 4 — skipped; no seat, the same outcome the mark vocabulary's own
   Phase 4 reached: every decision-making fn already landed complete, and
   the one remaining `todo!()` item is already a leaf.
5. Phase 5 (companion, `lid-rs/src/lid_rs_macros/mod.rs`): add the trybuild
   harness over `tests/ui/param_bound/{pass,fail}/*.rs`, and the widened
   clippy scratch-crate validator — now also the end-to-end validator's own
   home, a second `#[test]` inside that same scratch crate's own
   `#[cfg(test)] mod tests` — each citing the claims named in "Validation",
   above. Confirm the red table above: the shared trybuild test red on the
   `fail/` half's own unexpected compiles, the end-to-end validator's own
   assertions unsatisfied inside the scratch crate's own nested test run,
   and the async counter reading `0` before any poll (as expected), then
   still `0`, not `1`, after the first poll and after completion — no panic
   anywhere, since nothing calls the Phase-3 leaf.
6. Phase 6/7 (own crate only, `lid-rs-macros/src/expand.rs`; the own
   crate's own Phase 7 row admits it, the same row the mark vocabulary's
   own Phase 7 wrote) — implement `refuse_non_identifier_covered_param`
   ("Design", above); this alone leaves every new fn reachable but still
   uncited. Wire `cite_fn`/`observed`/`span_around`/`async_span_around` as
   shown, the slice's own last edit — this is what turns Phase 5's red
   table green and clears the dead-code list at once. The first gate is
   expected to refuse at LibTests: the four `fail/` fixtures have no
   `.stderr` pins yet. The pins are then hand-committed ("What lands by
   hand", above), and the seat is resumed with no edits, which starts the
   second gate: the full list, including `shape`, `conform` and `mutants`.
   When it passes, the Phase 7 commit carries the seat's edits and the
   gate-written documents (each library member's `trace.md` and
   `conformance.md`, `runtime.md`, and `lid-rs-macros/docs/intent/shape.md`).

No Phase 8: nothing is renamed, deprecated, or aliased.

### Landing obligations

A main-session `docs:` commit, after this amendment's own Phase 7 gate,
makes the edits below, each re-based against the tree it actually lands on
(the line numbers quoted are this document's own drafting-time reading of
current main).

**`lid-rs/src/validate/lld.md`'s Deferred item 7** (its own text ends: "That
change's own landing closes this item in full; its closing text is given as
a landing obligation below, for that change's own Phase 1 to use" — no text
is in fact given there; see that document's own "Landing obligations", which
says why). Append one sentence:

```text
Closed, 2026-09-27 (the parameter bound): `record_param`
(`lid-rs/src/lib.rs`) wires `Traceable::record` into a span from every
`#[implements]`-covered parameter (`lid-rs-macros/src/lld.md`, "Amendment
2026-09-27 (the parameter bound)").
```

**HLD row 20**, first "Not delivered" item (current text: "**Not
delivered:** `Traceable` recording on spans (check 24's ubiquitous rule,
whose distinct recorded inputs wait on it), `lid_rs::spawn`, and
`runtime.level` — check 25's rule, union and join are `cargo lid-rs runtime`
(row 24)."). Replace with (line-neutral):

```text
| 20 | "A claim's satisfaction is observable at runtime" | **Delivered** through Phase 8, gated by hand (the record is on `lld/validate` at 8464f36): the `tracing` span opened by `#[implements]`, the capturing subscriber in `#[validates]`, checks 23–24 printed at warn; check 24's rule for an event-driven or unwanted claim with no object, satisfied by one citing span that returned (0.3.64); every `#[validates]` run's trace persisted as one JSON file per validator under the directory `LID_RS_CAPTURE` names, with each span's callsite file and line (0.3.67); `Traceable` recording on every covered parameter (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter bound)"). **Not delivered:** `lid_rs::spawn`, and `runtime.level` — check 25's rule, union and join are `cargo lid-rs runtime` (row 24). |
```

**README §12.** A separate, already-landed change (the runtime-step landing)
has already split the checks-23–25 clause into its own sentence, naming
`Step::Runtime` and the wiring it gives check 25. That split is not this
document's own concern, and is carried through below unedited. This
document's own two clauses — "parameter recording not built" and "nothing
calls `record` until the parameter bound on `#[implements]` lands" — are the
only edit. Current text, re-quoted against main:

```text
Exists but does not yet gate, each waiting on the step named: checks 23–24 (printed at warn; parameter recording not
built); check 25 is wired into `phase-check 7`'s own floor as `Step::Runtime`, which keeps `runtime.md`
fresh but does not fail on a finding, only on the command's own refusals; the vocab LLD's recording
surface (`record`, `RECORDED`, and its standard-library, collection and `tracing` impls) and the
`#[trace(...)]` policies `derive(Traceable)` reads exist, but nothing calls `record` until the parameter
bound on `#[implements]` lands; `#[implements]` consumes and registers both marks, stale-checks only
`#[lid(untraced)]`; `MARKS` holds only its canary mark; `trace.md` counts each slice's marks, the canary
excluded. Not built: `fail` and `refuse` as failure verbs (79 claims wait on them),
`conformance.aliases` and `runtime.level` in
[§7](https://bradvoth.github.io/lid-rs/spec/configuration.html), the site, and the pipeline beyond
`status`.
```

Replace with (every other clause, including check 25's own, carried through
unedited):

```text
Exists but does not yet gate, each waiting on the step named: checks 23–24 (printed at warn); check 25
is wired into `phase-check 7`'s own floor as `Step::Runtime`, which keeps `runtime.md` fresh but does
not fail on a finding, only on the command's own refusals; the vocab LLD's recording surface
(`record`, `RECORDED`, and its standard-library, collection and `tracing` impls), the
`#[trace(...)]` policies `derive(Traceable)` reads, and the parameter bound on `#[implements]` all
exist: every covered parameter's `record` is called from its span (`lid-rs-macros/src/lld.md`,
"Amendment 2026-09-27 (the parameter bound)"); `#[implements]` consumes and registers both marks,
stale-checks only `#[lid(untraced)]`; `MARKS` holds only its canary mark; `trace.md` counts each
slice's marks, the canary excluded. Not built: `fail` and `refuse` as failure verbs (79 claims wait on
them), `conformance.aliases` and `runtime.level` in
[§7](https://bradvoth.github.io/lid-rs/spec/configuration.html), the site, and
the pipeline beyond `status`.
```

**README §6.5** (current text, "`Traceable`: the logging policy lives with
the noun"; the mark vocabulary's own Deferred item 6 names this exact
paragraph as the place its own exemption belongs "where it describes the
bound itself," once this document's change lands). Its own last sentence
already reads "The trait bound on traced parameters enforces the policy at
compile time: an untraceable noun at a traced boundary does not compile." —
true as this document leaves it, and no longer describing a future change
alone. Append two sentences: one naming the exemption the mark vocabulary
already built, one on the argument-position `impl Trait` case this
document's own bound adds:

```text
### 6.5 `Traceable`: the logging policy lives with the noun

A traced boundary records its parameters, and the noun's definition, not the call site, fixes what
is recorded: `#[derive(Traceable)]` reads one type-level `trace` attribute. On a struct with named
fields, `#[trace(fields(a, b))]` records `{ a: <a>, b: <b> }` in declaration order, leaving out a
field whose type's `RECORDED` is `false`, key included; a selected field that is not `Traceable`
fails to compile. `#[trace(redact)]` records `[redacted]`, `#[trace(skip)]` sets `RECORDED` to
`false`, and with no `trace` attribute a type records its name. A redacted noun's constructor takes
its input already wrapped, or is not a traced boundary. The trait bound on traced parameters
enforces the policy at compile time: an untraceable noun at a traced boundary does not compile. A
parameter marked `#[lid(untraced)]`, or one whose type is a closure or fn-value, is exempt from
the bound: a counted, never-rising mark for the first, a structural exemption for the second. Any
other argument-position `impl Trait` parameter meets the bound only when its own written bound names
`Traceable` directly; otherwise, like any other non-`Traceable` type, it takes a mark
(`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark vocabulary)" and "Amendment 2026-09-27 (the
parameter bound)").
```

**The skeleton convention "name the parameters in `todo!()`."** Searched
README, both copies of the skill's own `phase-3.md` reference
(`.claude/skills/lid-rs/references/phase-3.md`,
`lid-rs/skill/references/phase-3.md`), and both copies of the Phase 3 agent
prompt (`.claude/agents/lid-rs-phase-3.md`, `lid-rs/agent/lid-rs-phase-3.md`)
for any explicit statement of it: none exists. It is demonstrated only
implicitly, through README's own worked skeleton examples (e.g.
`fn load_account(store: &CredentialStore, username: &Username) -> ... { todo!() }`,
every parameter named) — which stay accurate after this change lands,
since naming a parameter was never wrong, only no longer the only way to
keep `-D warnings` quiet on a covered one. No edit is owed here: there is no
written rule this change makes false, only an unwritten habit this change
makes optional for a covered parameter (a marked or closure-typed one still
needs it, or its own `todo!()` skeleton keeps the unused-variable warning
`AMarkedParameterCompilesUnderNoWarnings`'s own fixture already accounts
for).

## Amendment 2026-09-28 (the error bound)

### Context

Owner decision Q13 A binds every parameter and error type at a traced
boundary to `Traceable`/`Outcome`. The parameter half is built ("Amendment
2026-09-27 (the parameter bound)", above). This document builds the error
half: for every `#[implements]`-cited fn, sync or async, whose resolved
return type is `Result<_, E>`, `E` must implement `Outcome` unless the fn
carries `#[lid(untyped_error)]`. Owner decision Q17 A's condition on
that mark — "a stale mark is a compile error" — is built alongside it, in
three forms.

The 377 marks this bound needs already exist. `cb17d10` cascaded
`#[lid(untyped_error)]` onto every `#[implements]`-cited fn whose resolved
return type is `Result<_, E>` with `E` not `Outcome`, generated from a
throwaway census instrument that reproduced this bound's dispatch ahead
of the bound itself, and onto the one test fixture whose error type cannot
derive `Outcome`
(`lid-rs/tests/ui/async/pass/question_mark.rs`'s `coerces_via_question_mark`).
That commit's message records the census's method and measurements,
quoted in "Facts", below where this document depends on them directly. The
mark vocabulary amendment's Deferred item 3 asked for the stale rule to
land before any mark it would check; `cb17d10`'s commit message records why
generating the marks first is safe instead — every census site is marked,
the marked set equals the census set in size, and no `Outcome`
implementation changed in between. This document's change is what
Deferred item 3 asked for: the rule itself, gated on that safety.

This seat is `lid-rs-macros`'s crate root (`expand.rs`) plus its companion's
crate root (`lid-rs/src/lib.rs`'s `__private` module and hand edges) plus
its module directory (`lid-rs/src/lid_rs_macros/spec.rs`, `mod.rs`) plus
`lid-rs/tests/ui`. `lid-rs/tests/ui/async/pass/outcome_value.rs` is also
edited: four of its rows (`untyped_err`, `crate_root_ok`, `fn_pointer_ok`,
`generic_unbounded`) return `Result<_, E>` with `E` not `Outcome` and carry
no mark; without one each would newly fail to compile once the bound lands.
Marking them keeps them exercising `Err(?)`, the sentinel
`validate`'s `AnUnprovenErrCarriesTheSentinel` already promises.

### Facts

| Fact | Measured | Method |
|---|---|---|
| The bound's mechanism | The two-tier autoref pair `cb17d10`'s census used — `IsResultError<E>` for a `Result<T, E>`-shaped probe, `NotResultError` otherwise, each reached through `ErrorBoundProbe`'s autoref depths — reproduces the bound directly: `IsResultError::require`'s `E: Outcome` where-clause is unsatisfied for an unbound `E`, reported at the call site as E0277 naming `Outcome`; the same bound written on the surrounding `impl` block instead reports E0599 (a method-resolution failure, not an unsatisfied-obligation one) | `cb17d10`'s commit message, quoted rather than re-measured: "The same bound on the impl gave E0599 ..., not E0277. That is a fact for the bound's design." |
| Where a resolved census differs from a syntactic one | 357 sites in `cargo-lid-rs` under a resolved-type census versus 337 matching `Result` in the written signature; the 20 missed all return `ToolResult`, an alias of `Result<String, String>` | `cb17d10`'s commit message, quoted |
| The unsatisfied-bound diagnostic's span | Spanning the check's call chain on the fn's identifier reports the trait-bound failure at the fn's declaration line, for a concrete non-`Outcome` type, an unbound generic (with a "consider restricting type parameter" suggestion), a type reached only through an alias, and an `async fn`, uniformly. Spanning it on the written return type instead is inconsistent across the same four cases: it underlines the alias's name without showing what it resolves to, underlines only the leading segment of a multi-segment written type (`Result`, not the whole `Result<u8, String>`), and has no return-type token to point to at all for a fn declaring none (`syn::ReturnType::Default`), needing the identifier as a fallback there regardless | a `lid-rs-macros/src/expand.rs::error_bound_span_test` helper built to answer either span, tried against `tests/ui/error_bound/fail/unmarked_untyped_error.rs`, `unmarked_alias.rs`, `unmarked_async.rs`, `unmarked_unbounded_generic.rs`; each rendering read from `cargo test -p lid-rs --lib -- lid_rs_macros::tests::an_error_type_that_is_not_outcome_fails_to_compile --nocapture`; the helper removed before the final commit |
| Spanning a `use ... as _;` import at a real source location, not the macro's call site | Breaks the unused-import lint's recognition of the `as _` idiom: `quote_spanned!` at the fn's identifier span, wrapped around a block that also carried `use ::lid_rs::__private::ErrorBoundOtherKind as _;` and `use ::lid_rs::__private::ErrorBoundResultKind as _;`, produced 602 spurious `unused_imports` warnings workspace-wide, each pointing at an unrelated `#[implements]`-cited fn's name (`unused import: \`document_path\`` at `lid-rs/src/trace/mod.rs:86`, for one), because every token in the spliced block — including the `use` items — inherited that one narrow span; keeping the two `use` items at the macro's call-site span (a plain `quote!`, unspanned) and spanning only the inner diagnostic-producing call with `quote_spanned!` produces zero such warnings | `cargo check --workspace --all-targets` and `cargo check -p cargo-lid-rs --lib`, each piped to a count of `warning: unused import`, before and after moving the `use` items out of the spanned block; a raw JSON diagnostic (`--message-format=json`) confirmed the lint code (`unused_imports`) and that the reported span was the narrow identifier span the block had been given |
| A match arm's guard, versus two sequential `if`-return statements, for the same two-outcome dispatch | The guarded form (`"untyped_error" if unrecorded_return(output) => Err(...), "untyped_error" => Ok(true), _ => Err(...)`) rises `lid-rs-macros`'s shape findings from 0 to 1: `finish_fn_mark` read as "routing among 3 kinds as a leaf under F3". Two sequential `if cond { return Err(...); }` statements, the same idiom `recordable_param`'s two decisions in sequence already use, read as 0 findings again | `cargo run -q -p cargo-lid-rs -- shape`, `lid-rs-macros/docs/intent/shape.md`'s diff against HEAD, read before and after the rewrite, in a private `TMPDIR` |
| A `bool` function parameter, in this workspace | Denied outright: `Cargo.toml`'s `fn_params_excessive_bools = "warn"` promoted to an error under `-D warnings`, and `clippy.toml`'s `max-fn-params-bools = 0` sets the threshold at zero, not the lint's default of three — `fn error_bound_check_tokens(span: Span, carries_untyped_error: bool)` fails `cargo clippy --all-targets -- -D warnings` with "more than 0 bools in function parameters." Taking `attrs: &[Attribute]` instead, and calling `fn_carries_untyped_error(attrs)` internally, compiles clean | `cargo clippy --all-targets -- -D warnings`, read directly, before and after the signature change |
| A diverging body does not bypass the bound | `fn traced() -> Result<u8, String> { panic!("...") }`, unmarked, still fails to compile with the same `error[E0277]: the trait bound \`String: Outcome\` is not satisfied`, spanned identically to a fn that returns normally — the check is type-checked once, unconditionally, over the whole generated body; it has no runtime effect to bypass | a scratch `fail/` fixture built from the trybuild harness above, compiled and read, then removed; nothing committed |
| The bare-generic-return exemption, over the resolved return type | `fn traced<T>(#[lid(untraced)] value: T) -> T { value }`, unmarked, compiles: the return value's type is generic and unbound, so the autoref pair picks `NotResultError` — the bound is never imposed, with no exemption coded for it specifically | a scratch `pass/` fixture built from the same harness, compiled and run, then removed; nothing committed |
| The unrecorded-return exemption, over the written return type | Already exercised: `outcome_value.rs`'s `unascribable_return() -> impl core::fmt::Display` and `async_unascribable() -> impl core::fmt::Display`, both unmarked, still compile and still record `lid.outcome` as `()` — `unrecorded_return` routes both to the arm that never binds `__lid_value` at all, so the bound's check, spliced only into the recorded arms, is never generated for them | `cargo test -p lid-rs --lib -- validate::tests::an_ok_return_carries_the_returned_types_last_segment_end_to_end`, unchanged, passing |
| The three stale forms, each fixtured | `fail/stale_outcome_error.rs` (form (a), a marked fn returning `Result<u8, Typed>` with `Typed: Outcome`): `error[E0308]: mismatched types ... expected \`__LidUntypedErrorOk\`, found \`RemoveTheUntypedErrorMarkThisErrorIsAnOutcome\``, spanned on the `#[implements]` attribute line, the same span shape the untraced stale check already has. `fail/stale_non_result.rs` (form (b), a marked fn returning `u8`): the same diagnostic naming `RemoveTheUntypedErrorMarkThisFnReturnsNoResult`. `fail/stale_unreachable.rs` (form (c), a marked fn returning `impl core::fmt::Display`): a plain `syn::Error`, "`#[lid(untyped_error)]` excuses nothing here — this fn's return type is never bound or stale-checked; remove the mark," spanned on the mark itself, at its line | `TRYBUILD=overwrite cargo test -p lid-rs --lib -- lid_rs_macros::tests::an_error_type_that_is_not_outcome_fails_to_compile`, each `.stderr` read directly after generation |
| The unbounded-generic-is-not-stale rule, fixtured | `pass/marked_unbounded_generic.rs`, `fn traced<E>(#[lid(untraced)] e: E) -> Result<u8, E>` marked `#[lid(untyped_error)]`: compiles. The bound tier of the three-tier check cannot prove `E: Outcome` for an unbound `E`, so the middle tier (`__LidUntypedErrorOk`, any `Result`) answers instead — the same specialisation the untraced stale check's Decisions row already establishes for a bounded-versus-unbound generic parameter | same trybuild run |
| `fn_carries_untyped_error` reading an unvalidated word is unobservable | `lid-rs/tests/ui/mark/fail/unknown_fn_mark.rs` (`#[lid(bogus)]` on a fn returning `Result<(), String>`, an error type the bound would otherwise refuse) still fails to compile at the final commit, with its pin unchanged: "`#[lid(...)]` here takes only `untyped_error`, found `bogus`." `finish_fn_mark` refuses the word before `cite_fn` returns any tokens, so the bound's silent skip for an unrecognized mark is reached in no compiled output | `cargo test -p lid-rs --lib -- lid_rs_macros::tests::a_stale_mark_on_a_traceable_parameter_fails_to_compile --nocapture`, `TRYBUILD` unset (checks the pin, does not regenerate it): `tests/ui/mark/fail/unknown_fn_mark.rs [should fail to compile] ... ok` |
| Check 12's scope, on the final tree | 23 mutants across two groups: a fallback group of 5, `0 caught, 5 unviable, 0 survived — no mutant was viable against its citation`; a full-suite group of 18, `4 caught, 14 unviable, 0 survived`. Zero survivors in both | `cargo run -q -p cargo-lid-rs -- mutants --diff-base main`, in a private `TMPDIR`, the two group lines read directly from its output |
| Why so many mutants are unviable rather than caught | Every "unviable" outcome is a build failure, not a missed mutant: a whole-function replacement of `marks_for_implements`, `take_marks`, `take_fn_mark`, `finish_fn_mark`, `stale_check_block_for_fn_mark` or `error_bound_check_tokens` with a default value skips the attribute-stripping step those functions perform, so every `#[lid(...)]`-marked fn anywhere in the workspace re-emits its mark attribute unconsumed and rustc refuses it with "cannot find attribute \`lid\` in this scope" — a compile break across the whole workspace, the same standing this document's Check 12 table gives every dispatch function the parameter bound already measured this way | one mutant's build log read directly (`lid-rs-macros/src/expand.rs:385:5`, `marks_for_implements` replaced with `Ok(vec![])`): six "cannot find attribute \`lid\`" errors in `lid-rs/src/trace/mod.rs` and `lid-rs/src/graph/mod.rs` alone, `error: could not compile \`lid-rs\` (lib) due to 6 previous errors` |
| Ratchets, on the final tree | `cargo lid-rs shape`: 441 lines, identical to main's 441 — no diff to any committed `shape.md`. `cargo lid-rs conform`: 253 lines against main's 249, the difference exactly the four new claims' `S2-op: the actor crate::implements cannot be joined against any in-crate implementer` lines — the standing every existing macro-actor compile-fail claim in this slice already has; `conformance.md`'s per-slice `lid-rs-macros` row stays `0` throughout | `cargo run -q -p cargo-lid-rs -- shape`/`-- conform`, run at main and at the final commit, each in a temporary detached worktree removed after, each piped to a line count; `git status --short` immediately after each, empty both times, in a private `TMPDIR` |
| The whole gate subset | `cargo check --workspace --all-targets`: exit 0, zero warnings. `cargo clippy --all-targets -- -D warnings`: exit 0, zero warnings. `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --no-deps --document-private-items`: exit 0; the only warnings are pre-existing "redundant explicit link target" ones in `lid-rs-pipeline`, present on main, not this document's concern. `cargo test --doc`: exit 0. `cargo test --workspace --lib`: 918/0/2 (`cargo-lid-rs`, one "1 failed" a nested `app` fixture's captured output, benign), 177/0/1 (`lid-rs`), 0/0/0 (`lid-rs-macros`), 23/0/1 (`lid-rs-pipeline`), 41/0/1 (`lid-rs-shape`), 10/0/1 (`xtask`). `cargo package -p lid-rs -p lid-rs-macros -p cargo-lid-rs -p lid-rs-shape --allow-dirty`: exit 0, all four verify standalone. `cargo run -q -p cargo-lid-rs -- sync --check`: exit 0 | every command run directly against the final commit, in a private `TMPDIR`, exit codes and output read directly |

### Design

The bound is a compile-time obligation with no runtime component: the
check's body is inert (zero-sized marker types, an empty
`where`-bounded method), so its presence has no cost and its absence would
have no cost either — only whether it compiles differs. Four ideas, each a
decision, together making the four claims below:

1. Right after `__lid_value` is bound, in both recorded span arms, an
   autoref pair picks `IsResultError<E>` for a `Result<T, E>`-shaped value
   by type alone, and `NotResultError` otherwise, then calls a method whose
   `E: Outcome` sits on the method's where-clause — an unsatisfied
   bound is E0277 naming `Outcome`, not E0599, because the bound is on the
   method, not the impl ("Facts", above).
2. The check answers no tokens at all when the fn carries
   `#[lid(untyped_error)]`, read before `mark_statements` strips it, the
   same idiom the parameter bound already established for the
   covered-parameter set. `fn_carries_untyped_error` reads any
   `#[lid(...)]` on the fn, not only a correctly-spelled
   `untyped_error` — it does not itself validate the word. This is safe
   because `finish_fn_mark`, in the same expansion, refuses any other
   word before `cite_fn` ever returns a token stream, so a fn carrying a
   misspelled or unrelated fn-level mark never compiles at all, and the
   bound's silent skip for it is never observed (measured, "Facts",
   above).
3. A fn's `#[lid(untyped_error)]` mark is refused at the point it is
   consumed when the fn's written return type names `impl` or `!`
   anywhere (`unrecorded_return`, reused unchanged): neither the bound nor
   the stale rule can reach such a fn, so the mark excuses nothing there.
4. Otherwise, a marked fn's resolved return type is checked by a
   three-tier autoref specialisation over `PhantomData<output>` — the same
   idiom `stale_check_block` already uses for `#[lid(untraced)]`, widened
   by one tier: a `Result<T, E>` with `E` provably `Outcome` is stale
   (form (a)); any other `Result<T, E>` is not; every other type,
   including `()` for a fn declaring no return type, is stale (form (b)).

```rust,ignore
// ---- The error bound (owner decision Q13 A, over the error type) --------

/// Whether `attrs` carries a `#[lid(untyped_error)]` mark — read here,
/// before `mark_statements` strips it, the same idiom the parameter bound
/// already established for the covered-parameter set. Reuses `lid_mark`'s
/// lookup: the recorded arms need only whether the fn opted out, not
/// the mark's validity, which `marks_for_implements` still checks
/// independently when it strips the mark.
fn fn_carries_untyped_error(attrs: &[Attribute]) -> bool {
    lid_mark(attrs).is_some()
}

/// The error bound's emission, spliced in right after `__lid_value` is
/// bound in both recorded span arms. Takes `attrs` rather than the bare
/// `bool` `fn_carries_untyped_error` already answers: this workspace's
/// `max-fn-params-bools = 0` (`clippy.toml`) denies a bool parameter
/// outright ("Facts", above), and reading the mark here needs no separate
/// caller-side binding. The two `use ... as _;` imports stay at the plain
/// `quote!` call-site span; only the diagnostic-producing call is spanned
/// on `span` — spanning the whole block instead breaks the unused-import
/// lint's recognition of the `as _` idiom ("Facts", above).
fn error_bound_check_tokens(span: proc_macro2::Span, attrs: &[Attribute]) -> TokenStream {
    if fn_carries_untyped_error(attrs) {
        return TokenStream::new();
    }
    let call = quote_spanned! {span=>
        (&&::lid_rs::__private::ErrorBoundProbe(&__lid_value)).error_bound_kind().require()
    };
    quote! {
        {
            use ::lid_rs::__private::ErrorBoundOtherKind as _;
            use ::lid_rs::__private::ErrorBoundResultKind as _;
            #call;
        }
    }
}

/// The error a `#[lid(untyped_error)]` mark reports when the bound and its
/// stale rule can neither reach the fn it marks: a written return type
/// naming `impl` or `!` anywhere (`unrecorded_return`, reused unchanged) —
/// the genuine new content behind
/// `AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile`.
fn refuse_unreachable_untyped_error(attr: &Attribute) -> syn::Error {
    syn::Error::new_spanned(
        attr,
        "lid-rs: `#[lid(untyped_error)]` excuses nothing here — this fn's return type is never bound or stale-checked; remove the mark",
    )
}

/// The compile-time check a stale `#[lid(untyped_error)]` mark fails: a
/// three-tier autoref specialisation over `PhantomData<output>`, the same
/// idiom `stale_check_block` uses for `#[lid(untraced)]`, widened by one
/// tier — the same tiering `OutcomeDescribe` already uses in `lib.rs` to
/// pick a `Result<T, E>` whose `E` is provably `Outcome` over one where it
/// is not.
fn stale_check_block_for_fn_mark(output: &syn::ReturnType) -> TokenStream {
    let ty = return_type_tokens(output);
    quote! {
        {
            struct __LidUntypedErrorOk;
            struct RemoveTheUntypedErrorMarkThisErrorIsAnOutcome;
            struct RemoveTheUntypedErrorMarkThisFnReturnsNoResult;

            trait __LidViaOutcomeError {
                fn __lid_stale_check(&self) -> RemoveTheUntypedErrorMarkThisErrorIsAnOutcome;
            }
            impl<__LidT, __LidE: ::lid_rs::outcome::Outcome> __LidViaOutcomeError
                for &&::core::marker::PhantomData<::core::result::Result<__LidT, __LidE>>
            {
                fn __lid_stale_check(&self) -> RemoveTheUntypedErrorMarkThisErrorIsAnOutcome {
                    RemoveTheUntypedErrorMarkThisErrorIsAnOutcome
                }
            }

            trait __LidViaAnyResult {
                fn __lid_stale_check(&self) -> __LidUntypedErrorOk;
            }
            impl<__LidT, __LidE> __LidViaAnyResult
                for &::core::marker::PhantomData<::core::result::Result<__LidT, __LidE>>
            {
                fn __lid_stale_check(&self) -> __LidUntypedErrorOk {
                    __LidUntypedErrorOk
                }
            }

            trait __LidViaFallback {
                fn __lid_stale_check(&self) -> RemoveTheUntypedErrorMarkThisFnReturnsNoResult;
            }
            impl<__LidR> __LidViaFallback for ::core::marker::PhantomData<__LidR> {
                fn __lid_stale_check(&self) -> RemoveTheUntypedErrorMarkThisFnReturnsNoResult {
                    RemoveTheUntypedErrorMarkThisFnReturnsNoResult
                }
            }

            let _: __LidUntypedErrorOk =
                (&&&::core::marker::PhantomData::<#ty>).__lid_stale_check();
        }
    }
}
```

`marks_for_implements` gains one more statement, pushed after the
parameter stale checks and before registration, exactly like them
computed first:

```rust,ignore
fn marks_for_implements(f: &mut ItemFn, item_expr: &TokenStream) -> syn::Result<Vec<TokenStream>> {
    let marks = take_marks(f)?;
    let mut statements = stale_check_blocks(&marks.params);
    if marks.fn_mark {
        statements.push(stale_check_block_for_fn_mark(&f.sig.output));
    }
    statements.extend(mark_registrations(item_expr, &marks));
    Ok(statements)
}
```

`take_marks`, `take_fn_mark` and `finish_fn_mark` each gain the written
return type as a second parameter, so form (c)'s refusal can be raised at
the point the mark itself is consumed, before the fn's resolved type is
ever probed:

```rust,ignore
fn take_marks(f: &mut ItemFn) -> syn::Result<Marks> {
    let fn_mark = take_fn_mark(&mut f.attrs, &f.sig.output)?;
    let params = take_param_marks(&mut f.sig)?;
    Ok(Marks { fn_mark, params })
}

fn take_fn_mark(attrs: &mut Vec<Attribute>, output: &syn::ReturnType) -> syn::Result<bool> {
    match lid_mark(attrs) {
        None => Ok(false),
        Some(index) => finish_fn_mark(attrs.remove(index), output),
    }
}

/// Validates a fn-level `#[lid(...)]`'s one word and answers `true` for it —
/// unless `output` is a written return type the error bound can never reach
/// (`unrecorded_return`, reused unchanged), which `refuse_unreachable_untyped_error`
/// refuses instead. Two sequential `if`-return statements, not a match arm
/// guard: a guard on the "untyped_error" arm reads as a second decision,
/// which the shape pass correctly denies a leaf ("Facts", above).
fn finish_fn_mark(attr: Attribute, output: &syn::ReturnType) -> syn::Result<bool> {
    if mark_word(&attr) != "untyped_error" {
        return Err(unknown_mark(&attr, "untyped_error"));
    }
    if unrecorded_return(output) {
        return Err(refuse_unreachable_untyped_error(&attr));
    }
    Ok(true)
}
```

The bound's splice reaches both recorded arms. `observed` passes
`&f.attrs` down to `span_around`/`async_span_around` alongside `&f.sig` and
`&f.block`, one more argument on the same one call each of its arms
already makes — not a second statement, so `observed`'s shape is
unchanged. `span_around`/`async_span_around` pass `attrs` on to their
recorded arm alone; the unrecorded arm never binds `__lid_value`, so it has
nothing for the bound to check:

```rust,ignore
fn observed(f: &ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<Block> {
    match (verb, f.sig.asyncness.is_some()) {
        (Verb::Implements, true) => async_span_around(&f.sig, &f.attrs, paths, &f.block),
        (Verb::Implements, false) => span_around(&f.sig, &f.attrs, paths, &f.block),
        (Verb::Validates, _) => capture_around(paths, &f.block),
    }
}

fn span_around(sig: &syn::Signature, attrs: &[Attribute], paths: &[Path], body: &Block) -> syn::Result<Block> {
    if unrecorded_return(&sig.output) {
        span_around_unrecorded(sig, paths, body)
    } else {
        span_around_recorded(sig, attrs, paths, body)
    }
}
```

`span_around_recorded` and `async_span_around_recorded` each compute the
check's tokens from `attrs` and the fn's identifier span, and
splice them in right after `__lid_value` is bound — before `lid.outcome`
is described, so a stale value never reaches the description step, though
the check itself asserts nothing about the runtime value, only the type:

```rust,ignore
fn span_around_recorded(sig: &syn::Signature, attrs: &[Attribute], paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    let ty = return_type_tokens(&sig.output);
    let error_bound_check = error_bound_check_tokens(sig.ident.span(), attrs);
    Ok(parse_quote!({
        let __lid_span = /* unchanged */;
        #param_records
        let __lid_entered = __lid_span.enter();
        let __lid_value: #ty = ::lid_rs::__private::call_once(move || -> #ty #body);
        #error_bound_check
        let __lid_description = /* unchanged */;
        drop(__lid_entered);
        ::lid_rs::__private::record_outcome(&__lid_span, __lid_description, __lid_value)
    }))
}
```

`async_span_around_recorded` splices the same check after its
`.await`, once `__lid_value` is bound there — one line before
`__lid_description` is computed, unchanged otherwise.

**The companion's three types and two traits** (`lid-rs/src/lib.rs`'s
`__private` module):

```rust,ignore
pub struct ErrorBoundProbe<'a, R>(pub &'a R);
pub struct IsResultError<E>(core::marker::PhantomData<E>);
pub struct NotResultError;

pub trait ErrorBoundResultKind<E> {
    fn error_bound_kind(&self) -> IsResultError<E>;
}
impl<T, E> ErrorBoundResultKind<E> for &ErrorBoundProbe<'_, Result<T, E>> {
    fn error_bound_kind(&self) -> IsResultError<E> {
        IsResultError(core::marker::PhantomData)
    }
}

pub trait ErrorBoundOtherKind {
    fn error_bound_kind(&self) -> NotResultError;
}
impl<R> ErrorBoundOtherKind for ErrorBoundProbe<'_, R> {
    fn error_bound_kind(&self) -> NotResultError {
        NotResultError
    }
}

impl<E> IsResultError<E> {
    pub fn require(self)
    where
        E: crate::outcome::Outcome,
    {
    }
}
impl NotResultError {
    pub fn require(self) {}
}
```

None of the five carries a live `#[implements]` citation: all five are
types and trait impls, not fns, and neither `Spec` nor `Outcome` derives
from a `derive(Traceable)`-style macro that could cite them structurally.
Each is hand-edged onto `lid_rs_macros::expand`, the module whose functions
splice the tokens that name them — the same granularity every hand edge in
this file already uses.

**Old-arm guards.** The bound and the stale rule are both compile-time
obligations, not runtime assertions: rustc type-checks the whole generated
fn body once, unconditionally, before any of it runs, so every exit a
recorded arm's body can take reaches the identical, already-checked
code:

- **`return`, and `?`.** Either becomes the inner closure's (or, on the
  async arm, the inner `async move` block's) early exit; whatever value
  it produces still coerces to the closure's declared return type, still
  binds to `__lid_value: #ty`, and the check runs over that binding exactly
  as it would for a body that returns normally.
- **A panic.** Unwinds through `call_once`/`Instrument::instrument` before
  `__lid_value` is ever bound, so the check's statement never executes
  at runtime for that call — but this changes nothing about whether the fn
  compiles: a fn whose error type violates the bound still fails to
  compile even when its body does nothing but panic, measured directly
  ("Facts", above).
- **A future dropped while suspended (async only).** The same reasoning:
  `__lid_value` is never bound, the check's statement never executes,
  and compilation still depends on the same static obligation.

No exit needs its guard, because the check is not a guard: it is inert
code the compiler proves once, over the fn's declared and resolved
types, independent of which of these four paths a given call happens to
take.

**Recording is unchanged.** The three-tier outcome probe
(`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome value)")
still selects `Err`'s rendering by trying, in order, whether `E` is
provably `Outcome` at the call site. Once this bound is live, every
unmarked, `#[implements]`-cited fn whose error type does not implement
`Outcome` fails to compile — so the probe's middle tier (the sentinel
`?`) is reachable only through a marked fn, never through an unmarked one.
No sentence in the validate slice's claims or LLD text is made false
by this: `AnUnprovenErrCarriesTheSentinel` and its LLD prose both read
"when an error type is not known at the fn to implement `Outcome`," a
conditional, not an existence claim — the condition still holds, for a
narrower set of fns than before this bound landed. README §6.4's prose,
quoted below under "Landing obligations", is edited to say so.

### Shape

| Item | Role |
|---|---|
| `fn_carries_untyped_error` | Leaf: a single lookup, delegated to `lid_mark`. |
| `error_bound_check_tokens` | Flow: one decision, over whether `attrs` carries the mark. |
| `refuse_unreachable_untyped_error` | Leaf: pure construction, the genuine new content behind `AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile`. |
| `stale_check_block_for_fn_mark` | Leaf: pure construction, the genuine new content behind `AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile` and `AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile`. |
| `marks_for_implements` | Flow: unchanged shape, one more conditional push in sequence with the existing one. |
| `take_marks` | Flow: unchanged shape; threads `&f.sig.output` through to `take_fn_mark`. |
| `take_fn_mark` | Flow: unchanged shape, over whether a mark is present; threads `output` through to `finish_fn_mark`. |
| `finish_fn_mark` | Flow: two decisions in sequence — word validity, then reachability — the same shape `recordable_param`'s two decisions in sequence already have; a match arm guard was tried and measured wrong ("Facts", above). |
| `observed`, `span_around`, `async_span_around` | Flow: unchanged shape; one more argument threaded through each arm's one call. |
| `span_around_recorded`, `async_span_around_recorded` | Leaf: pure construction, also the genuine new content behind `AnErrorTypeThatIsNotOutcomeFailsToCompile`, both halves. |

Measured shape-clean on the shape above: `cargo lid-rs shape` reads 441
lines against the final commit, identical to main's 441 ("Facts",
above).

### Phase 2: exact text

Four claims, appended to `lid-rs/src/lid_rs_macros/spec.rs` after
`AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll`; nothing
already registered is touched. The first claim states both halves of the
one decision `error_bound_check_tokens` makes — the bound, and the fn's
mark exempting it — as one "unless" clause: a fn marked
`#[lid(untyped_error)]` compiles at main, unbound, so a separate
claim for the exempted half would already be true at main, which a claim
may never be (every claim below is false at main, "Decisions",
below).

```rust,ignore
// ---- Amendment 2026-09-28 (the error bound) -------------------------------

/// When [`implements`](macro@crate::implements) is written on a fn, sync or
/// async, whose resolved return type is `Result<_, E>` with `E` not
/// implementing `Outcome`, compilation shall fail naming `Outcome` unless
/// the fn carries `#[lid(untyped_error)]`.
#[derive(Spec)]
pub struct AnErrorTypeThatIsNotOutcomeFailsToCompile;

/// When [`implements`](macro@crate::implements) is given
/// `#[lid(untyped_error)]` on a fn whose resolved return type is
/// `Result<_, E>` with `E` provably `Outcome`, compilation shall fail
/// naming `RemoveTheUntypedErrorMarkThisErrorIsAnOutcome`.
#[derive(Spec)]
pub struct AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile;

/// When [`implements`](macro@crate::implements) is given
/// `#[lid(untyped_error)]` on a fn whose resolved return type is not a
/// `Result`, compilation shall fail naming
/// `RemoveTheUntypedErrorMarkThisFnReturnsNoResult`.
#[derive(Spec)]
pub struct AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile;

/// When [`implements`](macro@crate::implements) is given
/// `#[lid(untyped_error)]` on a fn whose written return type names `impl`
/// or `!`, compilation shall fail with one diagnostic spanned on the mark.
#[derive(Spec)]
pub struct AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile;
```

The companion's doc-attribute list (`lid-rs/src/lib.rs`) runs its
`lid_rs_macros::spec` links up to
`AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll` and then
turns to `validate::spec` links; the four new links are appended there, in
the same order as the claims above, before the first `validate::spec`
line. The `const _` block gains one new comment and four `macro_edge!`
lines, after the parameter bound's block and before the outcome-value
block:

```rust,ignore
// The error bound: kept by `error_bound_check_tokens`, `finish_fn_mark`,
// `stale_check_block_for_fn_mark` and `refuse_unreachable_untyped_error`
// in `lid_rs_macros::expand`, the module these edges name
// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error bound)").
macro_edge!(crate::lid_rs_macros::spec::AnErrorTypeThatIsNotOutcomeFailsToCompile, "lid_rs_macros::expand");
macro_edge!(crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile, "lid_rs_macros::expand");
macro_edge!(crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile, "lid_rs_macros::expand");
macro_edge!(crate::lid_rs_macros::spec::AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile, "lid_rs_macros::expand");
```

### Validation

One new directory, `lid-rs/tests/ui/error_bound/{pass,fail}/`, following
the parameter bound's precedent of a directory per amendment rather
than reusing `tests/ui/mark/`: that harness already cites other, gated
claims (`AStaleMarkOnATraceableParameterFailsToCompile`, and the rest of
the mark-vocabulary set), and a claim this document adds, red before
Phase 7, would redden its validator too (PO ruling 2026-09-26 (marks
survey) Q5, the same reasoning the parameter bound's Validation
section already gives).

**Compile-fail (`fail/`), each with a pinned `.stderr`:**

- `unmarked_untyped_error.rs` — an unmarked `fn traced() -> Result<u8, String>`.
  Validates `AnErrorTypeThatIsNotOutcomeFailsToCompile`'s concrete-type
  half.
- `unmarked_unbounded_generic.rs` — an unmarked
  `fn traced<E>(#[lid(untraced)] e: E) -> Result<u8, E>`. Validates the
  same claim's unbound-generic half.
- `unmarked_alias.rs` — `type R = Result<u8, String>;`, an unmarked
  `fn traced() -> R`. Proves the bound reaches through a resolved alias,
  not a syntactic match on `Result` (Rejected, "Design", above, and
  `cb17d10`'s measurement, "Facts", above).
- `unmarked_async.rs` — an unmarked `async fn traced() -> Result<u8, String>`.
  Validates the same claim on the async arm.
- `stale_outcome_error.rs` — a fn marked `#[lid(untyped_error)]` returning
  `Result<u8, Typed>` with `Typed: Outcome`. Validates
  `AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile`.
- `stale_non_result.rs` — a fn marked `#[lid(untyped_error)]` returning
  `u8`. Validates `AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile`.
- `stale_unreachable.rs` — a fn marked `#[lid(untyped_error)]` returning
  `impl core::fmt::Display`. Validates
  `AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile`.

**Compile-pass (`pass/`):**

- `marked_untyped_error.rs` — a fn marked `#[lid(untyped_error)]` returning
  `Result<u8, String>`, called and asserted `Err`. Validates
  `AnErrorTypeThatIsNotOutcomeFailsToCompile`'s "unless" clause.
- `marked_unbounded_generic.rs` — a fn marked `#[lid(untyped_error)]`,
  `fn traced<E>(#[lid(untraced)] e: E) -> Result<u8, E>`, called and
  asserted `Err`. Validates the same clause together with the
  unbounded-generic-is-not-stale rule (owner decision Q17 A; "Facts",
  above).

A single `#[test]` in `lid-rs/src/lid_rs_macros/mod.rs`, following the
mark harness's shape (one `TestCases` over both globs, from one test
fn, rather than the parameter bound's widened clippy scratch crate —
this document adds no new warnings-under-no-warnings claim, so the
simpler harness is sufficient) cites all four claims:

```rust,ignore
#[test]
#[validates(
    crate::lid_rs_macros::spec::AnErrorTypeThatIsNotOutcomeFailsToCompile,
    crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile,
    crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile,
    crate::lid_rs_macros::spec::AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile,
)]
fn an_error_type_that_is_not_outcome_fails_to_compile() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/error_bound/pass/*.rs");
    t.compile_fail("tests/ui/error_bound/fail/*.rs");
}
```

`lid-rs/tests/ui/async/pass/outcome_value.rs` gains `#[lid(untyped_error)]`
on `untyped_err`, `crate_root_ok`, `fn_pointer_ok` and `generic_unbounded`
("Context", above); `lid-rs/tests/ui/async/pass/question_mark.rs`'s mark,
on `coerces_via_question_mark`, already landed in `cb17d10`.

### Check 12 (measured on the final commit)

Every function this document touches is reached, directly or through the
mark-consumption path every `#[implements]` citation already runs:

| Function(s) | Mutants | Verdict |
|---|---|---|
| `marks_for_implements`, `take_marks`, `take_fn_mark`, `finish_fn_mark`, `stale_check_block_for_fn_mark`, `error_bound_check_tokens` | 18, in the full-suite group | 4 caught, 14 unviable, 0 survived: a whole-function replacement of any of these skips a mark-stripping or bound-check step for every citation in the workspace, breaking compilation broadly (measured, "Facts", above) rather than surviving to be individually caught by a test. |
| Every other function this document adds or touches (`fn_carries_untyped_error`, `refuse_unreachable_untyped_error`, `observed`, `span_around`, `async_span_around`, `span_around_recorded`, `async_span_around_recorded`) | 5, in the fallback group | 0 caught, 5 unviable, 0 survived — no mutant was viable against its citation (measured, "Facts", above): each reaches the same "cannot find attribute \`lid\`" build break through the functions it calls or is called from. |

Totals: 23 mutants, 0 survivors, 19 unviable (build breaks), 4 caught by
the full test suite. None missed.

### What lands by hand

- **Before Phase 5** — the nine fixture sources above (seven `fail/`, two
  `pass/`), without `.stderr` pins, the same "an empty glob passes
  vacuously" reasoning the mark vocabulary's hand commit already
  gives; and the four `#[lid(untyped_error)]` marks added to
  `outcome_value.rs`, a pre-existing fixture this document edits rather
  than creates.
- **After Phase 7's first gate** — the seven `.stderr` pins, in a hand
  commit, generated with `TRYBUILD=overwrite` over the Phase 7 edits. The
  first gate is expected to refuse at LibTests on their absence.
- The gate-written documents are **not** in either hand commit, the same
  standing every prior amendment in this file gives them: each library
  member's `trace.md` and `conformance.md`, and
  `lid-rs-macros/docs/intent/shape.md`. The gate writes them, and they
  land with the Phase 7 commit.

### Decisions

| Decision | Chosen | Rejected alternatives | Rationale |
|---|---|---|---|
| The bound's mechanism | The two-tier autoref pair `cb17d10`'s census already used, reproduced permanently in `lid-rs`'s `__private` module | Bounding the whole return type on `Outcome`; bounding the citing fn's `impl` block instead of the recording method | `Outcome` names error variants, not every return value — bounding the whole return type would refuse every non-`Result` return. An impl-level bound gives E0599, not E0277, the wrong diagnostic and the wrong error code for a cascade already built on E0277 (measured, `cb17d10`, "Facts", above). |
| What the bound reads | The resolved return type, through the compiler's type inference at the citation site, not the written signature | Matching `Result` syntactically in the written return type | Misses every alias: `cb17d10`'s census found 357 sites in `cargo-lid-rs` a resolved read reaches that a syntactic one misses by 20, all `ToolResult`; `fail/unmarked_alias.rs` proves the same reach directly here. |
| The unsatisfied-bound diagnostic's span | The fn's identifier, uniformly | The written return type | Measured, "Facts", above: the return-type span is inconsistent across a concrete type, an alias, a generic, an async fn, and a fn declaring no return type at all, needing the identifier as a fallback in the last case regardless; the identifier span is uniform across all five. |
| The two `use ... as _;` imports' span | The macro's call site (unspanned `quote!`), separate from the diagnostic-producing call | Spanning the whole check block, `use` items included, on the fn's identifier — the shape the census's throwaway instrument used | Measured wrong, "Facts", above: a real source span shared by an anonymous trait import breaks the unused-import lint's recognition of the `as _` idiom, producing 602 spurious warnings workspace-wide. The census was never checked under `cargo clippy -D warnings` (it was reverse-applied before any such gate ran), so this defect was never exposed there. |
| `error_bound_check_tokens`'s second parameter | `attrs: &[Attribute]`, with `fn_carries_untyped_error` called inside it | A `carries_untyped_error: bool` parameter, computed by the caller | Measured, "Facts", above: this workspace denies any `bool` function parameter outright (`clippy.toml`'s `max-fn-params-bools = 0`), not only an excessive count of them. |
| `finish_fn_mark`'s dispatch shape | Two sequential `if`-return statements | A `match` on the mark's word, with a guard on the `"untyped_error"` arm for reachability | Measured, "Facts", above: the guarded form reads as a second decision, which the shape pass denies a leaf under F3, rising `lid-rs-macros`'s findings from 0 to 1. Two sequential ifs, the same shape `recordable_param`'s two decisions in sequence already have, read as 0 findings. |
| Form (c)'s refusal, and where it is checked | At the point the mark is consumed (`finish_fn_mark`), reusing `unrecorded_return` unchanged | Extending the three-tier autoref check to a fourth tier for `impl`/`!` | `PhantomData<impl Trait>` and `PhantomData<!>` are themselves illegal (`E0562`/`E0658`) — the same reason `stale_check_blocks` already filters an unascribable parameter type out of the untraced probe with `unascribable` before ever generating one. `unrecorded_return` is the same reader, already built, over the return type instead of a parameter type. |
| Where the fn-mark stale check is computed | Inside `marks_for_implements`, pushed after the parameter stale checks, mirroring `stale_check_blocks` | A separate top-level dispatch fn, called directly from `mark_statements` | `marks_for_implements` already composes the marked-parameter stale checks and the registrations in one place; the fn mark's check is one more conditional push in the same sequence, not a second call site needing its wiring into `cite_fn`. |
| Wiring, sequenced | Only the four new functions (`fn_carries_untyped_error`, `error_bound_check_tokens`, `refuse_unreachable_untyped_error`, `stale_check_block_for_fn_mark`) and the five `__private` items land at Phase 3, complete but uncalled — nothing on the expansion path (`take_marks`, `take_fn_mark`, `finish_fn_mark`, `marks_for_implements`, `observed`, `span_around`, `async_span_around`, `span_around_recorded`, `async_span_around_recorded`) is touched there; it stays byte-for-byte main's text (diffed directly). One Phase 7 commit then reworks all nine, together, wiring the bound's splice, the stale check's push, and `finish_fn_mark`'s reachability guard at once | Reworking `take_marks`/`take_fn_mark`/`finish_fn_mark` at Phase 3 alongside the four new functions, since the stale check is provably safe against the 378 existing marks (none reach a stale form, `cb17d10`'s completeness measurement) | `take_marks` runs on every `#[implements]` expansion; reworking `finish_fn_mark` at Phase 3 to refuse form (c) would make `AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile` true before Phase 5 ever writes its validator — never observed red, the same vacuous-proof trap the parameter bound's Decisions table already names. Leaving the whole expansion path untouched until one Phase 7 commit gives all four claims a genuine Phase 5 red instead (measured, "Validation"/"Facts", above: seven of nine shared-harness fixtures compile when they should not; `cargo check --all-targets` at that commit reads four `dead_code` warnings, one per new function, and `cargo clippy --all-targets -- -D warnings` fails on the same four, expected — the mid-slice state is not gated until Phase 7). |
| Fixture directory | `lid-rs/tests/ui/error_bound/{pass,fail}`, its directory and harness | The existing `tests/ui/mark/{pass,fail}` | That harness already cites other, gated claims; a claim this document adds, red before Phase 7, would redden its validator too (PO ruling 2026-09-26 (marks survey) Q5). |
| The harness's shape | One plain `TestCases` test, following the mark harness's precedent | The parameter bound's widened clippy scratch-crate validator | This document adds no claim about warnings under `-D warnings`; the simpler harness already proves every claim it makes. |

### Deferred

1. Owner decision Q13 A's bound is built in full, over both
   parameters and error types. Owner decision Q17 A's stale-mark
   condition is built in full, over both marks.
2. The mark vocabulary amendment's Deferred item 3 — the stale check
   for `#[lid(untyped_error)]` — is closed by this document's "Design",
   above, gated on `cb17d10`'s reordering and completeness measurement.
3. `lid-rs/src/validate/lld.md`'s "Amendment 2026-09-27 (the outcome
   value)", Deferred item 1 (the bound itself) is closed by this document.
   Deferred item 2 (`question_mark.rs`'s mark) was closed by `cb17d10`.
4. That same document's Deferred items 3 (the per-slice error enums
   the bound will eventually cover) and 4 (cancellation, claimed) are not
   addressed here: item 3 is the owner's later design over which enums
   exist, not this bound's mechanism; item 4 is unaffected by this
   document, since the bound and the stale rule are both compile-time
   obligations with no reading of a runtime value ("Design", above,
   "Recording is unchanged").

### Per-phase sequence

1. Phase 1 — this amendment.
2. Phase 2 — the four claims above, appended to
   `lid-rs/src/lid_rs_macros/spec.rs`, "Phase 2: exact text", above.
3. Phase 3 (this slice's crate, `lid-rs-macros/src/expand.rs`; companion,
   `lid-rs/src/lib.rs`): the four new functions land complete but
   uncalled — `fn_carries_untyped_error`, `error_bound_check_tokens` (in
   its final signature, `span` and `attrs`), `stale_check_block_for_fn_mark`,
   `refuse_unreachable_untyped_error` — alongside the five `__private`
   items with their two trait impls. `lib.rs` gains all four
   doc-attribute links and all four `macro_edge!` lines. Nothing on the
   expansion path is touched: `take_marks`, `take_fn_mark`,
   `finish_fn_mark`, `marks_for_implements`, `cite_fn`, `observed`,
   `span_around`, `async_span_around`, `span_around_recorded` and
   `async_span_around_recorded` stay exactly as they are at main —
   confirmed by diffing each against main directly, byte-for-byte —
   since nothing calls the four new functions yet, and no stale-check or
   bound-check is wired. `cargo check --all-targets` at this commit reads
   four `dead_code` warnings, one per new function, naming exactly this
   set; `cargo clippy --all-targets -- -D warnings` turns the same four
   into errors and fails — expected, since only the Phase 7 commit is
   gated under `-D warnings`.

   **Hand commit** (before Phase 5, "What lands by hand", above): the
   nine fixture sources, without `.stderr`, and the four
   `outcome_value.rs` marks.
4. Phase 4 — skipped; every decision-making function already landed
   complete, and every remaining leaf is already a leaf, the same outcome
   the parameter bound's Phase 4 reached.
5. Phase 5 (companion, `lid-rs/src/lid_rs_macros/mod.rs`): add the one
   trybuild test over `tests/ui/error_bound/{pass,fail}/*.rs`, citing the
   four claims named in "Validation", above. Confirm red, run directly
   against this commit: seven of nine fixtures compile when they should
   not — every `fail/` fixture, each reporting "Expected test case to
   fail to compile, but it succeeded"; the two `pass/` fixtures already
   compile, since neither the bound nor a stale check is wired yet to
   refuse anything. Each of the four claims is red for its fixture's
   reason: `AnErrorTypeThatIsNotOutcomeFailsToCompile` through
   `unmarked_untyped_error.rs`, `unmarked_unbounded_generic.rs`,
   `unmarked_alias.rs` and `unmarked_async.rs`;
   `AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile` through
   `stale_outcome_error.rs`; `AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile`
   through `stale_non_result.rs`;
   `AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile` through
   `stale_unreachable.rs`. The shared test panics ("7 of 9 tests
   failed"), the same shape the parameter bound's Phase 5 red table
   already has.
6. Phase 6/7 (this slice's crate only, `lid-rs-macros/src/expand.rs`) —
   rework all nine expansion-path functions together: `take_marks` and
   `take_fn_mark` thread the fn's written return type through to
   `finish_fn_mark`, which gains its reachability guard;
   `marks_for_implements` pushes the fn-mark stale check;
   `observed`/`span_around`/`async_span_around` thread `attrs` through to
   `span_around_recorded`/`async_span_around_recorded`, which splice the
   bound's check in — together, the slice's last edit, and what turns
   Phase 5's red table green. The first gate is expected to refuse at
   LibTests: the seven `fail/` fixtures have no `.stderr` pins yet. The
   pins are then hand-committed ("What lands by hand", above), and the
   seat is resumed with no edits, which starts the second gate: the full
   list, including `shape`, `conform` and `mutants`. When it passes, the
   Phase 7 commit carries the seat's edits and the gate-written
   documents.

No Phase 8: nothing is renamed, deprecated, or aliased.

### Landing obligations

A main-session `docs:` commit, after this amendment's Phase 7 gate,
makes the edits below, each re-based against the tree it actually lands
on.

**`lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
value)", Deferred item 1** (current text: "**The bound itself** (`E:
Outcome` at every cited fn's boundary, unless marked
`#[lid(untyped_error)]`) is a later, separate change. Its read mechanism
needs nothing this change has not already built: tier one already applies
the moment `E` is concretely bound."). Append one sentence:

```text
Closed, 2026-09-28 (the error bound): `lid-rs-macros/src/lld.md`,
"Amendment 2026-09-28 (the error bound)" — every `#[implements]`-cited
fn's resolved `Result<_, E>` binds `E: Outcome` unless the fn carries
`#[lid(untyped_error)]`.
```

**That same document's Deferred item 2** (current text: "**`lid-rs/tests/ui/async/pass/question_mark.rs`'s mark.** Its error type
cannot derive `Outcome`; once the bound lands it will need
`#[lid(untyped_error)]` on the fn that coerces through it. That mark lands
with the bound's cascade, not this change."). Append one sentence:

```text
Closed, 2026-09-28 (the untyped-error seed): the mark landed in `cb17d10`,
ahead of the bound itself, part of the 377-mark cascade
(`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error bound)").
```

**`lid-rs/src/vocab/lld.md`'s "The typed-error bound." bullet**, in its
Deferred list (current text names `lid-rs/src/validate/lld.md`, "Amendment
2026-09-27 (the outcome value)" as the change that landed `lid.outcome`'s
value). Append one sentence:

```text
Built, 2026-09-28: `lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the
error bound)".
```

**The mark vocabulary amendment's Deferred item 3** (in this same
file, above; current text ends "The bound's change still owns the rule and
gates on it."). Append one sentence:

```text
Built, 2026-09-28: "Amendment 2026-09-28 (the error bound)", this same
document.
```

**HLD row 2** (current text: "`lid-rs-macros`; canary converts to macro
form; expansion-equivalence test; the mark vocabulary —
`#[lid(untraced)]`/`#[lid(untyped_error)]` consumed by `#[implements]` and
registered into `MARKS`, `#[lid(untraced)]` alone stale-checked by autoref
specialisation (owner decision Q17 A; `lid-rs-macros/src/lld.md`,
"Amendment 2026-09-26 (mark vocabulary)")"). Replace the closing clause:

```text
| 2 | "A citation is written as an attribute and resolved by the compiler" | `lid-rs-macros`; canary converts to macro form; expansion-equivalence test; the mark vocabulary — `#[lid(untraced)]`/`#[lid(untyped_error)]` consumed by `#[implements]` and registered into `MARKS`, both stale-checked by autoref specialisation (owner decision Q17 A; `lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark vocabulary)" and "Amendment 2026-09-28 (the error bound)") |
```

**README §6.4.** Current text: "carrying `lid.claims`, each parameter
through its `Traceable` policy — a subject among them — and `lid.outcome`
on exit: for a `Result<T, E>` return, `Ok` names `T`'s last segment when
`T`'s type name is a path, or `T`'s whole, qualified type name otherwise,
and `Err` names the variant the value is once its type is known at the fn
to implement `Outcome`; `Err(?)` for an error type not known at the fn to
implement `Outcome`; `()` for every other return type, and for one whose
written return type names `impl` or `!`." Replace the clause on `Err(?)`:

```text
`Err(?)` for an error type not known at the fn to implement `Outcome` — reachable only through a fn marked `#[lid(untyped_error)]`, since every other error type is bound on `Outcome` at compile time (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error bound)");
```

**README §6.5.** Current text ends: "Any other argument-position `impl
Trait` parameter meets the bound only when its own written bound names
`Traceable` directly; otherwise, like any other non-`Traceable` type, it
takes a mark (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark
vocabulary)" and "Amendment 2026-09-27 (the parameter bound)")." Append
one sentence:

```text
The same compile-time bound reaches a traced boundary's error type: an `#[implements]`-cited fn whose resolved return type is `Result<_, E>` binds `E: Outcome`, exempt only through a counted, never-rising `#[lid(untyped_error)]` mark, stale-checked the same way. The bound does not reach a fn whose written return type names `impl` or `!`, nor one whose resolved return type is a bare generic parameter, which is not provably a `Result` (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error bound)").
```

**README §12.** Current text: "the vocab LLD's recording surface
(`record`, `RECORDED`, and its standard-library, collection and `tracing`
impls), the `#[trace(...)]` policies `derive(Traceable)` reads, and the
parameter bound on `#[implements]` all exist: every covered parameter's
`record` is called from its span (`lid-rs-macros/src/lld.md`, "Amendment
2026-09-27 (the parameter bound)"); `#[implements]` consumes and registers
both marks, stale-checks only `#[lid(untraced)]`; `MARKS` holds the canary
mark and every mark the workspace writes; `trace.md` counts each slice's
marks, the canary excluded;". Replace the stale-checks clause:

```text
`#[implements]` consumes and registers both marks and stale-checks both, and bounds a cited fn's resolved `Result` error type on `Outcome` unless the fn carries `#[lid(untyped_error)]` (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the error bound)");
```

## Amendment 2026-09-29 (marks deleted)

### Context

`cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-29 (mark counts retired)"
retired the reader that ratcheted a `Marks:` line; `lid-rs/src/trace/lld.md`,
"Amendment 2026-09-29 (marks line retired)" retired the line itself. Both
land ahead of this document because the installed `cargo-lid-rs` runs the
gate, and a still-installed reader would refuse a gate over a `trace.md`
that no longer carries the line it reads. With both gone, nothing left in
the toolchain reads a mark count, and this document can stop `#[implements]`
accepting either mark without leaving any reader stranded.

This document is the third of five that delete `#[lid(untraced)]` and
`#[lid(untyped_error)]` from the language: the marks are deleted from the
language because every crate's count of each is 0. It covers `lid-rs-macros`'s crate root
(`expand.rs`), its companion (`lid-rs/src/lib.rs`'s hand edges), its module
directory (`lid-rs/src/lid_rs_macros/spec.rs`, `mod.rs`), and every trybuild
fixture under `lid-rs/tests/ui` that writes either mark. The design the two
marks were built by is "Amendment 2026-09-26 (mark vocabulary)", "Amendment
2026-09-27 (the parameter bound)" and "Amendment 2026-09-28 (the error
bound)", all above, left as written; this document does not restate them.

### What goes

Defined as everything in `lid-rs-macros/src/expand.rs` whose only reason to
exist is to parse, strip, refuse, register, or stale-check `#[lid(untraced)]`
or `#[lid(untyped_error)]`:

**Deleted whole** — one struct and twenty-eight fns, none reachable once the
mark grammar itself is gone:

`Marks` (the struct); `mark_statements`, `refuse_validates_marks`,
`find_validates_mark`, `param_lid_mark`, `refuse_mark_under_validates`,
`marks_for_implements`, `take_marks`, `lid_mark`, `mark_word`,
`unknown_mark`, `take_fn_mark`, `finish_fn_mark`, `take_param_marks`,
`take_one_param_mark`, `take_receiver_mark`, `refuse_receiver_mark`,
`take_one_typed_param_mark`, `finish_param_mark`, `param_identifier`,
`refuse_non_identifier_pattern`, `mark_registration`, `mark_registrations`,
`param_mark_registrations`, `stale_check_blocks`, `stale_check_block`,
`refuse_unreachable_untyped_error`, `stale_check_block_for_fn_mark`,
`fn_carries_untyped_error`.

This is every emitted registration static (`mark_registration`'s own `const
_` block, registering into `::lid_rs::MARKS`, both `MarkKind` variants) and
the `#[validates]`-side refusal of a mark (`refuse_validates_marks`,
`find_validates_mark`, `param_lid_mark`, `refuse_mark_under_validates`): a
mark is refused there today because `#[validates]` cites a test, not a
traced boundary, and a written mark survives its expansion unconsumed
(README, "Never"); once `#[implements]` no longer consumes a mark either,
refusing it under `#[validates]` specifically adds nothing rustc's own
resolution failure does not already say, for the identical reason stated
below (Decisions, "What a written mark does once nothing consumes it").

**Edited, not deleted** — three fns:

- `recordable_param` loses its one early-return line, `if
  lid_mark(&pat_type.attrs).is_some() { return None; }`. Its closure/fn-value
  exemption (`is_closure_or_fn_value`, called next) is untouched:

  ```rust,ignore
  fn recordable_param(pat_type: &syn::PatType, generics: &syn::Generics) -> Option<syn::Result<(Ident, syn::Type)>> {
      if is_closure_or_fn_value(&pat_type.ty, generics) {
          return None;
      }
      Some(recordable_param_identifier(&pat_type.pat).map(|ident| (ident, (*pat_type.ty).clone())))
  }
  ```

- `error_bound_check_tokens` loses its early return and, with it, the one
  parameter that fed it (`attrs`): the check it builds is now unconditional,
  every time it is called.

  ```rust,ignore
  fn error_bound_check_tokens(span: proc_macro2::Span) -> TokenStream {
      let call = quote_spanned! {span=>
          (&&::lid_rs::__private::ErrorBoundProbe(&__lid_value)).error_bound_kind().require()
      };
      quote! {
          {
              use ::lid_rs::__private::ErrorBoundOtherKind as _;
              use ::lid_rs::__private::ErrorBoundResultKind as _;
              #call;
          }
      }
  }
  ```

  Dropping `error_bound_check_tokens`'s `attrs` parameter empties every
  caller's only reason to carry `attrs` down to it, so the parameter is
  dropped along the whole chain that exists solely to reach this one call —
  each of these five fns keeps every other parameter unchanged:

  | Fn | Before | After |
  |---|---|---|
  | `span_around_recorded` | `(sig, attrs, paths, body)` | `(sig, paths, body)`; drops `let error_bound_check = error_bound_check_tokens(sig.ident.span(), attrs);` for `error_bound_check_tokens(sig.ident.span())` |
  | `async_span_around_recorded` | `(sig, attrs, paths, body)` | `(sig, paths, body)`; same call-site edit, after the `.await` |
  | `span_around` | `(sig, attrs, paths, body)` | `(sig, paths, body)`; its recorded arm calls `span_around_recorded(sig, paths, body)` |
  | `async_span_around` | `(sig, attrs, paths, body)` | `(sig, paths, body)`; its recorded arm calls `async_span_around_recorded(sig, paths, body)` |
  | `observed` | calls `async_span_around(&f.sig, &f.attrs, paths, &f.block)` / `span_around(&f.sig, &f.attrs, paths, &f.block)` | calls `async_span_around(&f.sig, paths, &f.block)` / `span_around(&f.sig, paths, &f.block)`; `observed`'s own signature is unchanged (it still reads `f.sig` and `f.block`) |

  `cite_fn`'s own call to `observed` is untouched by this: it never passed `attrs` to `observed` directly (`observed` reads `f.attrs` itself).

- `cite_fn` loses its own two mark-consuming statements: `let marks =
  mark_statements(&mut f, verb, &item_expr)?;`, and the loop that splices
  `marks` into the block. `mut f` stays (`f.block` is reassigned above the
  removed line); `item_expr` stays (`edge_registration` reads it in the
  surviving loop); everything else is unchanged:

  ```rust,ignore
  fn cite_fn(mut f: ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<TokenStream> {
      refuse_async(&f.sig, verb)?;
      let item_expr = item_path_expr(&f.sig.ident);
      f.block = Box::new(observed(&f, paths, verb)?);
      let marks = mark_statements(&mut f, verb, &item_expr)?;
      for path in paths {
          let registration = edge_registration(verb, path, &item_expr);
          f.block.stmts.insert(0, parse_quote!(#registration));
      }
      for statement in marks {
          f.block.stmts.insert(0, parse_quote!(#statement));
      }
      f.attrs.extend(doc_attrs(&f.sig.ident, verb, paths));
      Ok(f.into_token_stream())
  }
  ```

  becomes

  ```rust,ignore
  fn cite_fn(mut f: ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<TokenStream> {
      refuse_async(&f.sig, verb)?;
      let item_expr = item_path_expr(&f.sig.ident);
      f.block = Box::new(observed(&f, paths, verb)?);
      for path in paths {
          let registration = edge_registration(verb, path, &item_expr);
          f.block.stmts.insert(0, parse_quote!(#registration));
      }
      f.attrs.extend(doc_attrs(&f.sig.ident, verb, paths));
      Ok(f.into_token_stream())
  }
  ```

  (Decisions, "How `cite_fn` stops consuming marks").

**What stays, and why.** The parameter bound's closure/fn-value exemption
(`is_closure_or_fn_value` and everything it calls) is a structural reader of
a parameter's declared type, not a mark — it stays exactly as it is. The
error bound's own enforcement (`error_bound_check_tokens`'s surviving call,
above) stays and becomes the only rule: every `#[implements]`-cited fn's
resolved `Result` error type must implement `Outcome`, with no exemption
written anywhere.

### What a written mark does afterwards

`#[implements]` and `#[validates]` stop consuming `#[lid(...)]` on a
fn, a parameter, or a receiver. A written mark is then an attribute nothing
in this crate consumes, and rustc reports it as unresolved — the same
generic failure a mark already reached at every site before the mark
vocabulary existed ("Amendment 2026-09-26 (mark vocabulary)", Facts, above),
and the same failure a second `#[lid(...)]` on one item already reaches
today (`lid_mark` locates only the first).

A plain fn that writes `#[lid(untraced)]` on a parameter, and a second
plain fn that writes `#[lid(untyped_error)]` on itself, with `lid_rs` in
scope, fail to compile:

```rust,ignore
fn plain(#[lid(untraced)] x: u32) -> u32 { x }

#[lid(untyped_error)]
fn plain_fn_mark() -> Result<u32, String> { Ok(1) }
```

`cargo build`, exit 101, two errors:

```text
error: cannot find attribute `lid` in this scope
  --> src/main.rs:16:12
   |
16 | fn plain(#[lid(untraced)] x: u32) -> u32 {
   |            ^^^
   |
   = note: `lid` is an attribute that can be used by the derive macro `Spec`, you might be missing a `derive` attribute

error: cannot find attribute `lid` in this scope
  --> src/main.rs:21:3
   |
21 | #[lid(untyped_error)]
   |   ^^^
   |
help: `lid` is an attribute that can be used by the derive macro `Spec`, you might be missing a `derive` attribute
```

`Spec`'s own helper-attribute registration does not leak past the item it
derives: a parameter of an unrelated, unmarked fn sees `#[lid(...)]` as
unresolved exactly as an ordinary crate with no such derive would
(Decisions, "What a written mark does once nothing consumes it").

### Claims

Every claim in `lid-rs/src/lid_rs_macros/spec.rs` whose sentence names either
mark, `MARKS`, or a stale check of one:

**Deleted — fourteen, each false the moment its own leaf goes and false
forever after (no code can make any of them true again):**

> When `implements` is written under warnings denied on a fn whose only mark
> is `#[lid(untraced)]` on a non-receiver parameter bound to one identifier
> of a type that is not `Traceable`, compilation shall not fail.

(`AMarkedParameterCompilesUnderNoWarnings`)

> When `implements` is written under warnings denied on a fn whose only mark
> is `#[lid(untyped_error)]` below it, compilation shall not fail.

(`AMarkedFnCompilesUnderNoWarnings`)

> When `implements` consumes a parameter's `#[lid(untraced)]`, `MARKS` shall
> carry one `Untraced` `Mark` naming the citing item and the parameter.

(`AnUntracedMarkRegistersItsItemAndParameter`)

> When `implements` consumes a fn's `#[lid(untyped_error)]`, `MARKS` shall
> carry one `UntypedError` `Mark` naming the citing item alone.

(`AnUntypedErrorMarkRegistersItsItemAlone`)

> When `implements` is written on a fn whose parameter carries
> `#[lid(untraced)]` on a type whose tokens hold neither `impl` nor `!` and
> that is `Traceable`, compilation shall fail naming
> `RemoveTheUntracedMarkThisParameterIsTraceable`.

(`AStaleMarkOnATraceableParameterFailsToCompile`)

> When `implements` is given a `#[lid(...)]` mark on a fn or a non-receiver
> parameter whose one word is not the word its position accepts, compilation
> shall fail with one diagnostic spanned on that mark, naming `takes only`.

(`AMarkWordItsPositionDoesNotAcceptFailsToCompile`)

> When `implements` is given `#[lid(untraced)]` on a parameter whose pattern
> is not an identifier pattern without a subpattern, compilation shall fail
> with one diagnostic spanned on that pattern, naming `plain parameter
> identifier`.

(`AMarkOnANonIdentifierParameterFailsToCompile`)

> When `implements` consumes `#[lid(untraced)]` on a parameter whose type is
> argument-position `impl Trait`, the stale-mark probe shall not run.

(`AnArgumentPositionImplTraitParameterSkipsTheStaleProbe`)

> When `validates` is given `#[lid(...)]` on a fn or a parameter, compilation
> shall fail with one diagnostic spanned on that mark, naming `traced
> boundary`.

(`AMarkOnAValidatesCitationFailsToCompile`)

> When `implements` is given `#[lid(...)]` on a receiver, compilation shall
> fail with one diagnostic spanned on that mark, naming `cannot mark`.

(`AMarkOnAReceiverFailsToCompile`)

> When a parameter carries `#[lid(untraced)]`, the `tracing::Span`
> `implements` opens shall carry no `lid.param` field for it: the parameter
> bound treats it the same way it treats a receiver.

(`AMarkedParameterCarriesNoParamField`)

> When `implements` is given `#[lid(untyped_error)]` on a fn whose resolved
> return type is `Result<_, E>` with `E` provably `Outcome`, compilation
> shall fail naming `RemoveTheUntypedErrorMarkThisErrorIsAnOutcome`.

(`AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile`)

> When `implements` is given `#[lid(untyped_error)]` on a fn whose resolved
> return type is not a `Result`, compilation shall fail naming
> `RemoveTheUntypedErrorMarkThisFnReturnsNoResult`.

(`AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile`)

> When `implements` is given `#[lid(untyped_error)]` on a fn whose written
> return type names `impl` or `!`, compilation shall fail with one
> diagnostic spanned on the mark.

(`AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile`)

The first ten are the whole mark-vocabulary amendment's own claim set
("Amendment 2026-09-26 (mark vocabulary)", "Phase 2: exact text", above);
none of the rule above (Decisions, "What a written mark does once nothing
consumes it") survives to make any of them true, since the very
grammar each one is stated over — a mark `#[implements]`/`#[validates]`
consumes, strips, registers, or stale-checks — no longer exists. The
eleventh is the parameter bound's own mark-exemption claim
("Amendment 2026-09-27 (the parameter bound)"), false the same way. The
last three are the error bound's own stale-mark claims ("Amendment
2026-09-28 (the error bound)"): a stale `#[lid(untyped_error)]` can no
longer be written at all, so none of the three forms it names can ever be
reached again.

**Reworded — three, each losing only the clause that named a mark; every
other word unchanged:**

`ARecordableParametersFieldIsCarriedOnTheSpan` —

> When `implements` is written on a fn, sync or async, the `tracing::Span`
> it opens shall carry a `lid.param.<name>` field, left `Empty`, for every
> parameter that is neither a receiver nor a closure or fn-value type.

(dropped: ", nor marked `#[lid(untraced)]`"). Not observable: the removed
clause's own antecedent — a parameter marked `#[lid(untraced)]` — can no
longer be written at all; every fn that could have exercised the dropped
half of the disjunction now fails to compile for an unrelated reason
(Decisions, "What a written mark does once nothing consumes it") before
`#[implements]` ever decides which parameters are recordable. No
fixture proved this clause on its own even before this change: it was
implemented by `recordable_param`'s own filtering data, held only to its
`pass/` fixtures rather than a red/green toggle ("Amendment 2026-09-27 (the
parameter bound)", Decisions, above) — and the fixture that carried the mark
half of that proof, `param_bound/pass/marked_param.rs`, is deleted below, not
kept. No red run: nothing was red for this clause alone to begin with, and
nothing is now.

`AClosureOrFnValueParameterCarriesNoParamField` —

> When a parameter's declared type is a closure or fn-value type, the
> `tracing::Span` `implements` opens shall carry no `lid.param` field for
> it.

(dropped: ", the same way a marked parameter's does not"). Not observable:
the dropped clause was a comparison to `AMarkedParameterCarriesNoParamField`,
never a second assertion of its own — the claim's own subject (a
closure/fn-value parameter) and its own promise (no field) are unchanged.
No red run.

`AnErrorTypeThatIsNotOutcomeFailsToCompile` —

> When `implements` is written on a fn, sync or async, whose resolved
> return type is `Result<_, E>` with `E` not implementing `Outcome`,
> compilation shall fail naming `Outcome`.

(dropped: " unless the fn carries `#[lid(untyped_error)]`"). Observable: the
bound was conditional and is now unconditional. Before this change, a fn
marked `#[lid(untyped_error)]` whose error type did not implement `Outcome`
compiled; after, the identical fn fails to compile, `E0277` naming
`Outcome`, the same diagnostic every unmarked case already gets
(`fail/unmarked_untyped_error.rs`'s own pin, "Amendment 2026-09-28 (the
error bound)", Facts, above). The cascade takes this red by hand, in the
same commit, before rewriting the fixtures that depended on the exemption
(Decisions, "Fixture coverage that used a mark to compile, but whose
assertion still validates a surviving claim", below): with
`fn_carries_untyped_error` and `error_bound_check_tokens`'s
early return gone but `pass/marked_untyped_error.rs` and
`pass/marked_unbounded_generic.rs` not yet edited, both newly fail to
compile — confirming the bound is genuinely enforced, not merely
unreachable — before those two fixtures are deleted and
`outcome_value.rs`'s `crate_root_ok`/`fn_pointer_ok`/`generic_bounded` and
`question_mark.rs`'s `coerces_via_question_mark` are rewritten to satisfy
the now-unconditional bound without a mark.

No claim in any other `spec.rs` in this workspace names either mark, `MARKS`,
or a stale check of one, apart from `lid-rs/src/validate/spec.rs`'s
`AnUnprovenErrCarriesTheSentinel` (Decisions, "`AnUnprovenErrCarriesTheSentinel`,
left cited but unexercised", below; it names the sentinel `?`, not
either mark's own vocabulary, and is deferred to change 4) and
`lid-rs/src/registry/spec.rs`'s canary-mark claim (deferred to change 5).
Every other occurrence of the word "mark" in those files names a different
mark this workspace's language also uses — the free/controlled-language
mark, the shape pass's `#[flow]`/`#[leaf]` mark, a claim subject's `trait@`/
`static@` mark, or a `kind@` prefix on an actor — none of them
`#[lid(untraced)]` or `#[lid(untyped_error)]`.

### Shape

Two items whose shape changes without being deleted (`error_bound_check_tokens`,
`recordable_param`); four whose signature narrows to stop carrying `attrs`
they no longer read (`span_around`, `async_span_around`,
`span_around_recorded`, `async_span_around_recorded`); and two whose own
signature is unchanged but whose body loses content — `observed` (each
arm's one call now passes one fewer argument) and `cite_fn` (loses two whole
statements) — every other item this change touches is deleted outright, and
carries no row:

| Item | Role |
|---|---|
| `recordable_param` | Flow: one decision — closure/fn-value, answering `None` — where "Amendment 2026-09-27 (the parameter bound)" read two in sequence; delegates the covered case to `recordable_param_identifier` unchanged. |
| `error_bound_check_tokens` | Leaf: pure construction — the unconditional check's own tokens — where "Amendment 2026-09-28 (the error bound)" read one decision (the early return). |
| `observed` | Flow: unchanged shape (`verb` × asyncness); each arm's one call now passes one fewer argument. |
| `span_around`, `async_span_around` | Flow: unchanged shape (one decision over `unrecorded_return`, routing to an unrecorded or a recorded leaf arm); the recorded arm now takes one fewer argument. |
| `span_around_recorded`, `async_span_around_recorded` | Leaf: pure construction, unchanged; each calls `error_bound_check_tokens` with one fewer argument. |
| `cite_fn` | Flow: unchanged shape; loses the `mark_statements` call and the loop that splices its output, otherwise the same sequence. |

The struct and twenty-eight fns retired above carry no entry in
`lid-rs-macros/docs/intent/shape.md` at all: neither the deleted registration
statics nor the deleted refusal/stale-check machinery was ever a claim actor
or a rule-A/B/V/P finding. The fourteen retired claims each carry exactly one
entry, in `lid-rs/docs/intent/conformance.md` alone (verified claim by claim
with `grep -c`, against `lid-rs/docs/intent/conformance.md` and both
`shape.md` files: one hit apiece, in `conformance.md`, zero in either
`shape.md`), and it is the same compile-fail finding in every case —
`AMarkedParameterCarriesNoParamField` included, despite its own claim text
naming a span field rather than a compile failure: "S2-op: the actor
`crate::implements`/`crate::validates` cannot be joined against any in-crate
implementer" — the standing every other macro-actor compile-fail claim in
this slice already has. None of the eight items in this section's own table
appears in `lid-rs-macros/docs/intent/shape.md` by name: all eight are, and
remain, shape-clean. The cascade regenerates `lid-rs-macros/docs/intent/shape.md`,
`lid-rs/docs/intent/shape.md` and `lid-rs/docs/intent/conformance.md` as part
of its own gate; no row in any of them needs a hand edit, only fewer rows
once the gate re-measures.

### Validators and fixtures

Every doc comment or comment in the files this change edits that links to or
names a deleted item or claim is reworded so it no longer names it, stating
the same surviving fact instead; a count of claims given inside such a
comment follows the deletion.

**`lid-rs/src/lid_rs_macros/mod.rs`**:

- Deleted whole: the `#[test]` `a_stale_mark_on_a_traceable_parameter_fails_to_compile`
  and its own doc comment (the ten mark-vocabulary claims' whole proof); the
  `#[test]` `a_marked_parameter_compiles_under_no_warnings` and its own doc
  comment (the two "compiles under no warnings" claims' own "no warnings"
  half); `mark_fixture_dir`; `write_mark_fixture`.
- `a_receiver_is_never_recorded`'s own `#[validates(...)]` list drops
  `crate::lid_rs_macros::spec::AMarkedParameterCarriesNoParamField`; its own
  doc comment's parenthetical, "(`AReceiverIsNeverRecorded`,
  `AMarkedParameterCarriesNoParamField`, `AClosureOrFnValueParameterCarriesNoParamField`)",
  drops the middle name.
- `an_error_type_that_is_not_outcome_fails_to_compile`'s own `#[validates(...)]`
  list narrows to `crate::lid_rs_macros::spec::AnErrorTypeThatIsNotOutcomeFailsToCompile`
  alone; its body drops `t.pass("tests/ui/error_bound/pass/*.rs");` (the
  directory carries no fixture once the two below are deleted); its own doc
  comment drops every clause naming a marked or stale case, keeping only the
  unmarked-fails-to-compile one.
- `PARAM_BOUND_FIXTURE_LIB`'s own `marked_param_shape` fn and its doc comment
  are deleted (unreachable from any surviving test in that fixture's own
  `#[cfg(test)] mod tests`, and a mark it could no longer compile with).
  `NotTraceable` becomes a unit struct, `pub struct NotTraceable;`:
  `marked_param_shape`'s `value.0` was the only read of its field, so the
  field would fail the fixture's own `-D warnings` build as never read once
  that fn is gone. Its doc comment becomes "Not `Traceable`: the receiver
  shape's own type." A unit struct serves `receiver_shape`'s receiver
  identically (Decisions, "How `NotTraceable` loses its only reader").
- `workspace_lints_table`, `cargo_in_fixture`, `Ran`, `fixture_cargo`,
  `doclink_fixture_dir`, `write_doclink_fixture`, and everything else the
  doc-link and parameter-bound validators use are untouched — shared with
  surviving tests.
- `malformed_citations_fail_to_compile`'s own doc comment drops the clause
  "so does the mark vocabulary's own compile-time and registration claims,
  over `tests/ui/mark/{pass,fail}/` (...)" — that directory is gone.
- `param_bound_fixture_dir`'s own doc comment drops the intra-doc link to
  `mark_fixture_dir` (deleted; an unresolved link there would fail the doc
  gate).

**`lid-rs/tests/ui/mark/`** — the whole directory, 23 files (5 `pass/`, 9
`fail/` plus their 9 `.stderr`), deleted: every fixture in it exists only to
prove one of the ten deleted claims.

**`lid-rs/tests/ui/param_bound/pass/marked_param.rs`** — deleted: its own
module doc names its sole purpose, "Guards `AMarkedParameterCarriesNoParamField`."

**`lid-rs/tests/ui/error_bound/`**:

- Deleted: `fail/stale_non_result.rs`, `fail/stale_outcome_error.rs`,
  `fail/stale_unreachable.rs` (each with its own `.stderr`) — the three
  stale-mark claims' own fixtures; `pass/marked_unbounded_generic.rs`,
  `pass/marked_untyped_error.rs` — the exemption's own fixtures, leaving
  `error_bound/pass/` empty (no replacement pass fixture is needed: a
  `Result<_, Outcome-type>` fn compiling unmarked is already exercised
  pervasively elsewhere, `tests/ui/async/pass/outcome_value.rs` among them,
  and this directory's own claim is stated as a failure alone).
- Renamed, losing the `unmarked_` prefix, content otherwise byte-identical
  (none of these three ever wrote a mark; "unmarked" only ever named a
  contrast to the `marked_*` fixtures just deleted): `fail/unmarked_alias.rs`
  → `fail/alias.rs`; `fail/unmarked_async.rs` → `fail/async.rs`;
  `fail/unmarked_untyped_error.rs` → `fail/untyped_error.rs` — each with its
  own `.stderr` renamed alongside it, its embedded `-->` path line updated to
  match (trybuild's own pin embeds the fixture's path, so a rename alone
  changes the pin's own text even where the source does not). `trybuild`
  1.0.120 (the version `Cargo.lock` pins), `src/expand.rs`'s own
  `ExpandedTestSet::insert`, names each compiled test's `[[bin]]` entry
  `format!("trybuild{:03}", index)` — an index-generated name, never the
  fixture's file stem; `src/run.rs`'s manifest builder pairs that generated
  `name` with a `path` of the fixture's real location (`Bin { name:
  expanded.name.clone(), path: source_dir.join(&expanded.test.path) }`), so
  the rename changes the path a diagnostic quotes, never the name `rustc`
  compiles under. The file stem `async` therefore never reaches `rustc
  --crate-name`, and no keyword restriction on crate names is in play for
  this rename.
- Renamed and rewritten: `fail/unmarked_unbounded_generic.rs` →
  `fail/unbounded_generic.rs` (Decisions, "`fail/unbounded_generic.rs`'s own
  parameter", below, drops its own parameter along with the prefix):

  ```rust,ignore
  mod spec {
      use lid_rs::Spec;

      /// When probed, the fixture shall compile.
      #[derive(Spec)]
      #[lid(free)]
      pub struct FixtureClaim;
  }

  #[lid_rs::implements(spec::FixtureClaim)]
  fn traced<E>() -> Result<u8, E> {
      unreachable!()
  }

  fn main() {}
  ```

  Its own `.stderr` is regenerated by the cascade (`TRYBUILD=overwrite`), not
  authored here: the claim under proof, its span (the fn's own identifier,
  unmoved by dropping the parameter list's contents), and the diagnostic's
  shape are all unchanged from today's pin — only the quoted source line and,
  possibly, the suggestion span trybuild renders alongside it.

**`lid-rs/tests/ui/async/pass/outcome_value.rs`** (Decisions, below:
"Fixture coverage that used a mark to compile, but whose assertion still
validates a surviving claim", "`AnUnprovenErrCarriesTheSentinel`, left cited
but unexercised", and "`outcome_value.rs`'s `generic_bounded`"):

- Deleted, fn and claim and assertion and call: `untyped_err`
  (`spec::UntypedErrClaim`, the assertion `assert_eq!(outcome_of("untyped_err")
  ..., Some("Err(?)"))`, the call `let _ = untyped_err();`) and
  `generic_unbounded` (`spec::GenericUnboundedClaim`, its own `Err(?)`
  assertion, its own call) — each fn's only purpose is the sentinel
  `AnUnprovenErrCarriesTheSentinel` promises, and neither can compile without
  the mark it carries (Decisions, "Fixture coverage that used a mark to
  compile, but whose assertion still validates a surviving claim"). Deleted
  alongside them: the `Untyped` struct, once nothing marked references it
  (below) — unused and `pub`, it would otherwise raise `dead_code` under
  `-D warnings`.
- Rewritten, mark dropped, `Untyped` replaced by the already-`Outcome`
  `Typed` — this fixture's own convention is `Typed`, already derived and
  already the `Ok` payload one row below (Decisions, "Fixture coverage that
  used a mark to compile, but whose assertion still validates a surviving
  claim"):

  ```rust,ignore
  #[lid_rs::implements(spec::CrateRootOkClaim)]
  fn crate_root_ok() -> Result<Typed, Typed> {
      Ok(Typed::Refused)
  }
  ```

  ```rust,ignore
  #[lid_rs::implements(spec::FnPointerOkClaim)]
  fn fn_pointer_ok() -> Result<fn() -> Typed, Typed> {
      Ok(returns_typed)
  }
  ```

  Neither assertion changes: both read only the `Ok` side (`outcome_of(..)
  == Some("Ok(Typed)")` / the `fn() -> …::Typed` prefix/suffix check), and
  the `Err` variant these rows never construct is free to name any `Outcome`
  type.
- Rewritten (Decisions, "`outcome_value.rs`'s `generic_bounded`", below):
  `generic_bounded`'s parameter loses its
  `#[lid(untraced)]` mark, and `E`'s own bound widens to also require
  `Traceable`:

  ```rust,ignore
  #[lid_rs::implements(spec::GenericBoundedClaim)]
  fn generic_bounded<E: Outcome + Traceable>(e: E) -> Result<u32, E> {
      Err(e)
  }
  ```

  `Typed` gains `#[derive(Traceable)]` alongside its existing `Debug,
  Outcome` (an established combination elsewhere in this workspace —
  `cargo-lid-rs/src/coach/mod.rs`'s `CoachError`, `#[derive(Debug, Traceable,
  Outcome)]`), so `E: Traceable` is provable from `generic_bounded`'s own
  local bound at the call site `generic_bounded(Typed::Refused)`, the same
  autoref-specialisation reasoning the parameter bound's own Decisions row
  already establishes for a bounded-versus-unbound generic ("Amendment
  2026-09-26 (mark vocabulary)", Decisions, above, over `Traceable`, applying
  identically here since `Outcome`'s own compile-time bound is proved the
  same way over a local where-clause). The call's own assertion
  (`outcome_of("generic_bounded") == Some("Err(Refused)")`) is unchanged.

**`lid-rs/tests/ui/async/pass/question_mark.rs`** (Decisions, "Fixture
coverage that used a mark to compile, but whose assertion still validates a
surviving claim"): `coerces_via_question_mark`
loses its `#[lid(untyped_error)]` mark; `MyError` gains a hand `Outcome`
impl, the same convention `derive(Outcome)` itself would emit for a
one-variant enum, kept a struct here since every other trait on it
(`Display`, `Error`, `From<std::io::Error>`) already is one and
`derive(Outcome)` itself applies to enums only ("Amendment 2026-09-26 (mark
vocabulary)", `derive_outcome`/`plain_enum`, unchanged):

```rust,ignore
impl lid_rs::Outcome for MyError {
    const NAME: &'static str = concat!(module_path!(), "::", stringify!(MyError));

    fn variant(&self) -> &'static str {
        "MyError"
    }
}
```

```rust,ignore
#[lid_rs::implements(spec::FixtureClaim)]
async fn coerces_via_question_mark(fail: bool) -> Result<u8, MyError> {
    let value = io_step(fail)?;
    Ok(value)
}
```

Both `main`'s own assertions are unchanged.

**`lid-rs/src/lib.rs`** (the companion's hand edges):

- The doc attribute's own link list (currently ending
  `... [\`crate::validate::spec::AnUnrecordableReturnTypeKeepsTodaysUnitOutcome\`]."]`)
  drops the ten mark-vocabulary links (`AMarkedParameterCompilesUnderNoWarnings`
  through `AMarkOnAReceiverFailsToCompile`), `AMarkedParameterCarriesNoParamField`,
  and the three stale-untyped-error links
  (`AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile` through
  `AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile`) — fourteen
  lines, none of the nine surviving links around them reordered.
- The `const _` block drops: the comment naming the mark vocabulary's own
  twenty-four keepers (`mark_statements` through `stale_check_block`) and the
  ten `macro_edge!` lines beneath it; the single `macro_edge!` line for
  `AMarkedParameterCarriesNoParamField` (the parameter-bound comment above it
  names no single claim, so it is untouched, and its six surviving
  `macro_edge!` lines keep it); the three `macro_edge!` lines for the
  stale-untyped-error claims. The error bound's own comment, "kept by
  `error_bound_check_tokens`, `finish_fn_mark`, `stale_check_block_for_fn_mark`
  and `refuse_unreachable_untyped_error`", narrows to name `error_bound_check_tokens`
  alone — the sole surviving keeper of the sole surviving claim in that
  block, `AnErrorTypeThatIsNotOutcomeFailsToCompile`.

**`lid-rs/src/lid_rs_macros/spec.rs`**'s own module doc: the "keepers"
paragraph's list — currently "`refuse_async`, `async_span_around`,
`fake_return_edge`, `unascribable`, `passthrough_pin`,
`refuse_mark_under_validates`, `refuse_receiver_mark`,
`refuse_non_identifier_pattern`, `unknown_mark`, `mark_registration` and
`stale_check_block`" — drops the six deleted names, leaving "`refuse_async`,
`async_span_around`, `fake_return_edge`, `unascribable` and
`passthrough_pin`" (the async amendment's own five, unchanged in kind and
count). The whole following paragraph, "The ten claims after the fifteen
above are the mark vocabulary … none folds into another's own sentence
without either narrowing that claim's trigger past what it already covers
or widening it past one decision," is deleted: every claim it describes is
deleted above. The sentence naming "twenty-five claims … the nineteen
claims above (`AsyncCitationsFailToCompile` through
`AMarkOnAReceiverFailsToCompile`)" renames its own end boundary to
`AppendedDocLinesStayCheckedForBrokenLinks` (the last surviving claim before
the deleted block) and its own two counts from twenty-five/nineteen to
fifteen/nine — the fifteen claims this sentence and its neighbour describe
are exactly the fifteen `AppendedDocLinesStayCheckedForBrokenLinks` and
everything above it already names, unaffected by anything this change
deletes.

### Landing

One hand `cascade:` commit follows this amendment, gated by `phase-check
7`'s floor: `cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-29 (mark
counts retired)", Deferred item 1 — Phase 2 has no forced edit that deletes
a cited claim together with its citations, and no later phase may edit the
claims file, so a claim retired by deletion lands as a hand cascade until a
forced edit for deletion exists. It carries:

- `lid-rs-macros/src/expand.rs`: the whole deleted set and the three edited
  fns, above, plus the five-fn `attrs`-narrowing cascade, and every comment
  of its own that names a deleted item ("Validators and fixtures", above).
- `lid-rs/src/lid_rs_macros/spec.rs`: the fourteen claims deleted, the three
  reworded, and the module-doc edits above.
- `lid-rs/src/lid_rs_macros/mod.rs`: every test, helper, and doc-comment edit
  above, including every comment of its own that names a deleted item
  ("Validators and fixtures", above).
- `lid-rs/src/lib.rs`: the doc-attribute list and `macro_edge!` edits above.
- Every fixture listed above: deleted, renamed, or rewritten, `.stderr` pins
  included — a rename alone still rewrites its own `.stderr`'s embedded path
  line, and `fail/unbounded_generic.rs`'s pin is regenerated fresh
  (`TRYBUILD=overwrite`) against its rewritten source.
- The red run `AnErrorTypeThatIsNotOutcomeFailsToCompile`'s reword names,
  above: taken by hand, inside the same commit, before the exemption's own
  fixtures are edited.
- `docs/intent/shape.md`, `conformance.md` and `trace.md`, each library
  member's own copy: gate-written, not hand-edited; the gate that lands this
  commit regenerates all three, narrower than before ("Shape", above).

No Shape row narrows by hand in this commit: `lld-check`'s `ShapeAgrees`
compares only an argument list written in a row's first cell against the
source it names, and no row in this document's own Shape table, above,
writes one for any item this change narrows.

### Decisions

| Decision | Chosen | Rejected alternatives | Rationale |
|---|---|---|---|
| What a written mark does once nothing consumes it | No tombstone: `#[implements]`/`#[validates]` simply stop reading `#[lid(...)]`, and rustc's own unresolved-attribute failure is the whole diagnostic | A parser kept only to refuse a removed word with a custom message; a new claim pinning rustc's own unknown-attribute diagnostic | The first is code for a feature that no longer exists. The second would assert rustc's own behaviour, not this crate's — and rustc's message is stated in full ("What a written mark does afterwards", above): `error: cannot find attribute \`lid\` in this scope`, spanned on the word `lid`, with a note (a parameter) or a `#[derive(Spec)]` suggestion (a fn) naming `Spec` as the only macro that could have made it resolve. |
| The error bound's own exemption | Unconditional: `error_bound_check_tokens` loses its early return and `fn_carries_untyped_error` goes with it; the closure/fn-value exemption in `recordable_param` stays, only its mark-based line goes | Keeping either exemption reachable by some other route | The error bound and the parameter bound are two different rules over two different things (a fn's resolved return type; a parameter's declared type); only the error bound's own exemption was ever mark-based, so only its own mark-checking line goes — the parameter bound's structural exemption for a closure/fn-value parameter has nothing to do with either mark and is untouched. |
| How `cite_fn` stops consuming marks | Its two mark statements are deleted, and the rest of `cite_fn` is unchanged | A stub `mark_statements` returning `Vec::new()`, kept so `cite_fn` needs no edit | The stub is code for a removed feature, and it would leave an `#[implements]` expansion calling a fn that does nothing. |
| How `NotTraceable` loses its only reader | The unit struct | An artificial reader of the field; `#[allow(dead_code)]` | A reader added only to satisfy a lint bends the fixture, and suppression is forbidden. |
| Fixture coverage that used a mark to compile, but whose assertion still validates a surviving claim | Rewritten, not deleted: `outcome_value.rs`'s `crate_root_ok`/`fn_pointer_ok` (error type changed from `Untyped` to the already-`Outcome` `Typed`) and `question_mark.rs`'s `coerces_via_question_mark` (a hand `Outcome` impl added to `MyError`) | Deleting all four alongside `untyped_err`/`generic_unbounded` | The two deleted fns' only purpose was the `Err(?)` sentinel, unreachable without the mark and covered nowhere else; the three rewritten fns' own assertions (an `Ok` value's recorded type; a coercion through `?`) validate claims this change does not touch, and deleting them would lose that coverage for no reason connected to what changed. |
| `AnUnprovenErrCarriesTheSentinel`, left cited but unexercised | Between this change and change 4, its only fixtures (`untyped_err`, `generic_unbounded`) are deleted because neither can compile without the mark; the claim itself, its tier in `OutcomeDescribe`, and `err_sentinel` in `lid-rs/src/lib.rs` are all named in "Deferred", below, as change 4's own work | Landing change 4 first; landing both changes as one | Landing change 4 first would let a marked fn's `Err` fall through the removed sentinel tier and record `()`, a silently wrong value, while the mark was still writable. One landing across two slices would violate each slice's own ownership of its claims, and the rule that main gets one commit per slice. |
| Renaming the `unmarked_` fixtures | `fail/unmarked_*.rs` loses its own prefix (`alias.rs`, `async.rs`, `untyped_error.rs`, `unbounded_generic.rs`); the docstring in `mod.rs` that documents the `fail/unmarked_*`/`pass/marked_*` convention is reworded to match | Keeping the old names | A name that describes a contrast the language no longer has (marked vs. unmarked) is a name for an option that no longer exists. |
| `fail/unbounded_generic.rs`'s own parameter | Dropped outright, not re-exempted some other way | Giving `e` a local `Traceable` bound instead of dropping it | The parameter existed only to carry a value of the unbound generic `E` past the parameter bound while the fixture's own point — an unbound `E` fails the *error* bound — stayed isolated from it; no mark can do that anymore, and the fixture's own `main` never calls `traced`, so no value, and no parameter, is needed at all. Adding a `Traceable` bound instead would still compile, but would leave the fixture proving two bounds' interaction where it once proved, and still means to prove, one. |
| `outcome_value.rs`'s `generic_bounded` | `E`'s own bound widens to `Outcome + Traceable`, and the mark on its parameter goes, rather than the parameter being dropped as `fail/unbounded_generic.rs`'s is | Dropping the parameter, the same fix as the row above, "`fail/unbounded_generic.rs`'s own parameter" | This fixture's own `main` does call `generic_bounded`, with a real `Typed::Refused` value, and asserts its recorded `Err(Refused)` outcome — the parameter is load-bearing here, unlike `fail/unbounded_generic.rs`'s. A local `Traceable` bound is provable the same way an `Outcome` bound already is (Decisions, "Amendment 2026-09-26 (mark vocabulary)", above), and `Typed` already derives `Traceable` alongside `Outcome` elsewhere in this workspace, so no new machinery is needed to satisfy it. |

### Deferred

1. **Change 4** (`lid-rs/src/validate/lld.md`): the outcome probe's `?`
   sentinel tier and `AnUnprovenErrCarriesTheSentinel` — cited but
   unexercised from this change onward (Decisions, "`AnUnprovenErrCarriesTheSentinel`,
   left cited but unexercised", above) — are retired.
2. **Change 5** (`lid-rs/src/registry/lld.md`): `MARKS`, `Mark`, `MarkKind`,
   and the hand-registered canary mark are retired. After this change,
   nothing emits into `MARKS` except that canary — every emitting site this
   document names goes here, in change 3.
3. **A further hand cascade, landed right after this change**, drops the
   clause "unless the fn carries `#[lid(untyped_error)]`" from every doc
   comment, across the other slices, that justifies a one-variant error or
   outcome enum with it (and, in `cargo-lid-rs/src/headless_canopy_agent/mod.rs`,
   its `Stopped` run-outcome enum as well) — the paragraph that reads "the
   error bound (README §6.5) requires the `Result` error type of every
   `#[implements]`-cited fn to implement `Outcome` unless the fn carries
   `#[lid(untyped_error)]`", or its `Stopped`-specific variant ending
   "... to implement the trait unless the fn carries
   `#[lid(untyped_error)]`". Sixteen occurrences, in fifteen files (measured
   by joining each doc comment's own line-wrapped words before matching,
   over the working tree).

## Amendment 2026-12-09 (the unregistered stand-in)

### Context

Every registration this crate emits is a static under
`#[::lid_rs::__private::linkme::distributed_slice(..)]`, and `linkme` has no
arm for a WebAssembly target, so a crate that cites a claim does not compile
there. `lid-rs/src/registry/lld.md`, "Amendment 2026-12-09 (WebAssembly
targets)" decides what such a target gets — nothing registered, everything
still type-checked — and decides it by what that one path names. This
document builds the item the path names there: `unregistered`, a hidden
attribute that stands where `distributed_slice` stands and turns the
registration static into an unnamed `const`.

No expansion changes. `derive(Spec)`, `derive(Outcome)`, `#[implements]`,
`#[validates]` and `implements_module!` emit what they emit today, on every
target; a proc macro runs on the host and could not tell the targets apart if
it tried.

This seat is `lid-rs-macros`'s crate root (`lib.rs`, `expand.rs`) plus its
companion's crate root (`lid-rs/src/lib.rs`'s `__private` module and hand
edges) plus its module directory (`lid-rs/src/lid_rs_macros/spec.rs`,
`mod.rs`) plus `lid-rs/tests/ui`.

### Facts

Measured at `4e245fc` with the pinned toolchain, in a throwaway clone that
was discarded.

| Fact | Measured | Method |
|---|---|---|
| The expansion under `linkme`'s own slices, on the host | compiles: inside a closure whose type is given as `fn() -> &'static [T]`, `&SLICE` coerces from `&DistributedSlice<[T]>` | `pass/reaches_no_registry.rs`, run through a throwaway harness |
| The same expansion on a WebAssembly target | compiles for `wasm32-wasip2` and `wasm32-unknown-unknown` over the `[T; 0]` declarations, at every registration in `lid-rs` (its two canaries, its hand edges and every macro-emitted one), and is clean under clippy with warnings denied | `cargo build -p lid-rs --target ..`, `cargo clippy -p lid-rs --target wasm32-wasip2 -- -D warnings` |
| A static naming a slice of another element type | E0308, spanned on the attribute: "expected `&[SpecMeta]`, found `&DistributedSlice<[Edge]>`" | `fail/another_slices_type.rs` |
| A static whose value is of another type | E0308, spanned on the offending expression in the user's own tokens | `fail/value_of_another_type.rs` |
| A static whose value names a path that does not resolve | E0433, spanned on the path | `fail/unresolved_citation.rs` |
| A static under the stand-in, at run time on the host | absent from the slice it names, while a second static registered through `linkme` in the same file is present | `pass/reaches_no_registry.rs`'s `main` |
| `const _: &'static [SpecMeta] = &lid_rs::SPECS;` on the host | E0015: "cannot perform non-const deref coercion on `DistributedSlice<[SpecMeta]>` in constants" | a throwaway example in `lid-rs` |
| `#[linkme(crate = ..)]` left on an item `linkme`'s macro does not expand | "cannot find attribute `linkme` in this scope" | the same example |
| A citation of a type that is not a `Spec`, under the stand-in | E0277, with rustc's capped alphabetical list of `Spec` implementers in the diagnostic — the list `tests/ui/fail/not_a_spec.stderr` already pins and every new claim near the front of the alphabet moves | a fourth fixture, tried and not kept |

### Design

`unregistered(slice)` on `static NAME: T = EXPR;` expands to two unnamed
constants:

```rust,ignore
#(#attrs)*
const _: #ty = #expr;
const _: fn() -> &'static [#ty] = || &#slice;
```

- **The first is the registration, unplaced.** Its type and its value are
  the static's own tokens, so everything the compiler checked of the static
  it checks of the constant: the `<Path as ::lid_rs::Spec>::NAME` projection
  that makes a bad citation a compile error, the field types of `SpecMeta`,
  `Edge`, `OutcomeMeta` and `ClaimedOwner`, and `derive(Spec)`'s E1 bound
  where the registration carries it. An unnamed constant that nothing reads
  leaves nothing in the binary.
- **The second is the check `linkme` makes of an element against its
  slice.** The slice the registration names must hold elements of the
  static's type. It is a closure coerced to a function pointer and never
  called, so it reads no static at compile time, and it compiles over a
  `DistributedSlice<[T]>` and over a `[T; 0]` alike.
- **The static's attributes are kept, less `#[linkme(..)]`.** A registration
  carries `#[allow(missing_docs, clippy::missing_docs_in_private_items)]`,
  which the constant needs as the static did, and `#[linkme(crate = ..)]`,
  an attribute only `linkme`'s own macro consumes.

The attribute is exported from this crate as `#[doc(hidden)] pub fn
unregistered`, and from `lid-rs` at two paths: `__private::unregistered` on
every target, and `__private::linkme::distributed_slice` on a WebAssembly
target, where it is the only item of a module that takes the re-exported
crate's name. The first path is how a host fixture applies it; the second is
how every registration reaches it.

It validates nothing of its own. Its input is a registration static another
macro or this workspace's own hand has already written, and a malformed one
is `syn`'s parse error at the item.

### Shape

| Item | Role |
|---|---|
| `expand::unregistered` | Leaf, in `expand.rs`. The whole expansion: the slice path and the static parsed, the `linkme` attribute dropped, the two constants built. No decision of its own. |
| `unregistered` | The exported `#[proc_macro_attribute]` entry point in `lib.rs`, the four-line wrapper over `expand::unregistered` that every macro in this crate is over its expansion. |
| `lid_rs::__private::unregistered`, `lid_rs::__private::linkme::distributed_slice` | The two re-exports in `lid-rs/src/lib.rs`, the second under `#[cfg(target_family = "wasm")]`. |

### Phase 2: exact text

Three claims, appended to `lid-rs/src/lid_rs_macros/spec.rs`. Each is false
at `4e245fc`, where the attribute does not exist.

```rust,ignore
// ---- Amendment 2026-12-09 (the unregistered stand-in) ----------------------

/// When [`unregistered`](macro@crate::__private::unregistered) is written on
/// a static, the slice it names shall not carry that static.
#[derive(Spec)]
pub struct AnUnregisteredStaticReachesNoRegistry;

/// When [`unregistered`](macro@crate::__private::unregistered) is written on
/// a static whose value does not compile as a value of the static's own
/// type, compilation shall fail.
#[derive(Spec)]
pub struct AnUnregisteredStaticWhoseValueDoesNotCompileFailsToCompile;

/// When [`unregistered`](macro@crate::__private::unregistered) is written on
/// a static whose type is not the element type of the slice it names,
/// compilation shall fail.
#[derive(Spec)]
pub struct AnUnregisteredStaticNamingASliceOfAnotherTypeFailsToCompile;
```

Three of the six earliest claims are narrowed in place, each under its own
name: the registration it promises is made where `linkme` gathers a section,
and the sentence now says so. Nothing else in them changes.

```rust,ignore
/// When a unit struct derives [`Spec`](derive@crate::Spec) in a crate built
/// for a target `linkme` gathers a section on, [`SPECS`](crate::SPECS) shall
/// carry a `SpecMeta` registration for it.
#[derive(Spec)]
pub struct DerivedSpecsRegisterIntoSpecs;

/// When an item carries [`implements`](macro@crate::implements) in a crate
/// built for a target `linkme` gathers a section on,
/// [`IMPLEMENTATIONS`](crate::IMPLEMENTATIONS) shall carry one edge per
/// cited spec, keyed by the cited spec's `NAME` and naming the citing item.
#[derive(Spec)]
pub struct ImplementsCitationsRegisterEdges;

/// When a test fn carries [`validates`](macro@crate::validates) in a crate
/// built for a target `linkme` gathers a section on,
/// [`VALIDATIONS`](crate::VALIDATIONS) shall carry one edge per cited
/// spec, keyed by the cited spec's `NAME` and naming the citing test.
#[derive(Spec)]
pub struct ValidatesCitationsRegisterEdges;
```

`ModuleCitationsTraceByContainment` is left as written. It speaks of "the
registered edge's item", and where no edge is registered it promises nothing;
the edge the invocation builds carries the enclosing module path on every
target.

### Validation

One dedicated harness, `an_unregistered_static_reaches_no_registry` in
`lid-rs/src/lid_rs_macros/mod.rs`, cites all three claims and runs four
fixtures under their own directory, `lid-rs/tests/ui/unregistered/`, which
no other harness's glob reaches:

- `pass/reaches_no_registry.rs` — a `SpecMeta` static under the stand-in, in
  the form every registration is written in, `#[linkme(crate = ..)]` line
  included, and a second one registered through `linkme` itself. Its `main`
  asserts that `lid_rs::SPECS` carries the second and not the first. The
  control is what makes the absence mean something: the registry it is
  absent from is not empty.
- `fail/value_of_another_type.rs` and `fail/unresolved_citation.rs` — an
  `Edge` whose `line` is given a string, and an `Edge` whose `spec` is
  projected from a path that names nothing.
- `fail/another_slices_type.rs` — a `SpecMeta` static naming
  `IMPLEMENTATIONS`.

All four run on the host, under `linkme`'s own slices. That is the
attribute's whole behaviour — it is the same tokens on every target — and it
is not the WebAssembly wiring: that the path resolves to it there, and that
the slices are empty, is held by the gate's cross-compile step and by no
claim (`lid-rs/src/registry/lld.md`, "Amendment 2026-12-09 (WebAssembly
targets)", Decisions, "What carries 'empty on WebAssembly'").

A citation of a type that is not a `Spec` has no fixture here. It fails
under the stand-in as it does under `linkme` (Facts), and its diagnostic
carries a list this repository already pins once and regenerates whenever a
claim is added; the unresolved path shows the same thing, that the value is
still compiled, without a second copy of that list.

### Check 12 (predicted, not measured — the gate's own run at Phase 7 is the real one)

Two functions, both in `lid-rs-macros`. `expand::unregistered` has a
whole-body replacement answering an empty expansion, under which the three
`fail/` fixtures compile and the harness reports each as a compile-fail
fixture that did not fail. The entry point's replacement is the same empty
stream and is caught the same way. Neither function holds an operator or a
branch of its own to mutate.

### What lands by hand

- **Before Phase 5** — the four fixture sources and the three `.stderr`
  pins, in a hand commit. The pins are the diagnostics recorded in Facts,
  taken with `TRYBUILD=overwrite` in the spike against the expansion written
  in Design. The harness globs its two directories, so a citation whose
  fixtures are not yet on disk is a vacuous green and Phase 5 could not show
  red.
- `lid-rs/tests/ui/fail/not_a_spec.stderr`, if the three new claims move
  rustc's first eight `Spec` implementers: regenerated by the scoped
  `TRYBUILD=overwrite` run of `malformed_citations_fail_to_compile`, in a
  hand commit after Phase 2.
- The gate-written documents are in no hand commit: each library member's
  `trace.md`, `conformance.md` and `runtime.md`, and `shape.md`. The gate
  writes them, and they land with the Phase 7 commit.

### Decisions

| Decision | Chosen | Rejected alternatives | Rationale |
|---|---|---|---|
| What the registration becomes | An unnamed `const` of the static's type and value | Nothing at all; the static itself, unplaced; a `const` inside a function nobody calls | An empty expansion drops the citation's type assertion, which is the half of a citation that needs no registry. A bare `static` is still an item with storage, where the point is that nothing is placed. A constant is checked, unnamed, and leaves nothing behind. |
| The element check | A second constant, a never-called closure typed `fn() -> &'static [T]` over `&SLICE` | No check; a constant `&'static [T]` initialised from `&SLICE` | Without it a registration naming the wrong slice compiles on WebAssembly and fails on the host, so the two builds of one source disagree about whether it is well-formed. A constant initialised from the slice does not compile on the host (Facts: E0015); the closure body is type-checked and never evaluated. |
| Where the attribute is nameable | `lid_rs::__private::unregistered` on every target, as well as the WebAssembly-only path | Only under the WebAssembly `#[cfg]`; fixtures naming `lid_rs_macros::unregistered` | Under the `#[cfg]` alone no host test can apply it, and its three claims would have no validator. A fixture naming this crate directly would be the one place a user-shaped file reaches around `lid-rs`, which the re-export exists to prevent. |
| The harness | Its own, over its own directory | Extending `malformed_citations_fail_to_compile`'s citation list | That harness's claims are about citations a user writes. These are about an attribute no user writes, and a failure should name which. The cost is one more `TestCases`, as the async and error-bound harnesses already pay. |
| One harness for three claims | `an_unregistered_static_reaches_no_registry`, citing all three | One harness per claim | Check 14 admits a validator named for any one claim it cites. All four fixtures reach the same function, and at Phase 5 each fails on its own: the pass fixture does not compile, and each fail fixture's diagnostic is a panic's instead of its pin. |
| Malformed input | No validation and no claim: `syn`'s error for an item that is not a `static`, or an argument that is not a path | A refusal with this crate's own message, and a claim for it | Nothing a user writes reaches the attribute. Its callers are this crate's expansions and three hand-written registrations in `lid-rs`, all of which are statics naming a slice path. |
| The three registration claims | Reworded under their own names | Renames with `#[deprecated]` aliases | Each name stays true of its narrowed sentence, and each implementer and validator is the same item showing the same thing on the host. A rename would put all three in Phase 5's red set with nothing to be red about. |

### Deferred

None.

### Per-phase sequence

1. Phase 1 — this amendment, with `lid-rs/src/registry/lld.md`'s and
   `lid-rs/src/outcome/lld.md`'s of the same date.
2. Phase 2 — the three claims above appended, and the three sentences
   narrowed, "Phase 2: exact text", above.
3. Phase 3 (this slice's crate, `lid-rs-macros/src/lib.rs` and `expand.rs`;
   companion, `lid-rs/src/lib.rs`): the entry point, wired to
   `expand::unregistered` with the ordinary `todo!()`, because nothing in a
   host build carries the attribute until the fixtures do ("Sequence: pin,
   then red, then wire", above, on `flow` and `leaf`). `lid-rs/src/lib.rs`
   gains the two re-exports, the three doc-attribute links and the three
   `macro_edge!` lines, each naming `"lid_rs_macros::expand"`. The registry
   and outcome slices' WebAssembly declarations land in the same commit. At
   this commit a host build is whole and a WebAssembly build reaches the
   `todo!()`.
4. The fixtures, by hand ("What lands by hand", above).
5. Phase 5 — the harness. Red on the `todo!()`: `pass/reaches_no_registry.rs`
   fails to compile, and each `fail/` fixture fails on the panic rather than
   on its pinned `.stderr`.
6. Phase 7 — `expand::unregistered`'s body, and the gate, which from this
   commit includes the workspace's own WebAssembly step.
