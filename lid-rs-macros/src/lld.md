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
acquires work, rule P, is a later change (Deferred 2), so today the mark is a
declaration nothing compares; `#[leaf]` is rule B's escape, marking a public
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
  non-unit struct; citing an `async fn` (`async_implements.rs`); giving an
  argument to a pin (`pin_with_args.rs`).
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

## Shape

The citation path is described by the behaviour above rather than by row; these
are the items the async refusal and the pins are made of.

| Item | Role |
|---|---|
| `refuse_async(sig: &syn::Signature) -> syn::Result<()>` | Leaf, in `expand.rs`. Answers the refusal error spanned on `sig.asyncness`, or `Ok(())`. |
| `cite_fn(f: ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<TokenStream>` | The cited-fn expansion, answering a `Result` so that `refuse_async`'s error reaches `citation`'s `?` instead of being swallowed at a wrapping that has already happened. |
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
over the two globs is the whole proof; a second harness would compile every
fixture twice and prove nothing the first did not.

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
not open.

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
| Citing an `async fn` | Refused at expansion by `refuse_async`, identically for both verbs: a `syn::Error` on the `async` keyword naming README §6.8. Claim Phase 2 adds to `lid-rs/src/lid_rs_macros/spec.rs`: `AsyncCitationsFailToCompile`. | Delegate to `#[tracing::instrument]`, which already handles `async`; keep the citation and enter the span through `tracing::Instrument` on the returned future; leave the expansion silent and the guard held across every `.await`; refuse `#[implements]` only and leave `#[validates]` as it is | The guard is held inline around the body, so on a future it spans every `.await` and attributes every unrelated future polled in the interval to the cited claim — a wrong trace, which checks 23–24 then report as fact, and which no gate can see. A refusal costs the author one keystroke; a wrong trace costs the reader's confidence in every trace. `instrument` restores the `tracing-attributes` feature and moves the field set out of this slice's control, and neither it nor `Instrument` can be reached without the async runtime `lid-rs/src/validate/lld.md` Deferred 1 is waiting on. Refusing one verb only buys a better message for a case the compiler already rejects, at the price of a decision inside `refuse_async` — a branch, therefore a claim, therefore not free. |
| How `refuse_async` is skeletoned | Wired into `cite_fn` at Phase 3 with a body answering `Ok(())`, so the fail fixture is red on a refusal that refuses nothing | Declared unwired with a `todo!()` body and wired at Phase 7; wired with a `todo!()` body; `#[allow(dead_code)]` until it is wired | An unwired function in the private `expand` module is dead code, which the post-edit lint denies, so Phase 3 could not land it. A wired `todo!()` panics every citation in the workspace, so Phase 3's own check could not pass. An `#[allow]` is the suppression this workspace never writes. A wrong answer that compiles is what a skeleton is for: Phase 5's `fail/async_implements.rs` fails to fail against it, and Phase 7 writes the one body. The cost is one layer-0 item whose skeleton is a value rather than a panic, recorded here so the exception is the document's and not the phase's. |
| Where `#[flow]` and `#[leaf]` live | Attribute macros exported by `lid-rs-macros` and re-exported from `lid-rs`'s crate root, each a pass-through over `passthrough_pin` that accepts no arguments and emits its item unchanged. Claims Phase 2 adds to `lid-rs/src/lid_rs_macros/spec.rs`: `PinsExpandToTheirItemUnchanged`, `PinsRefuseArguments`. | Define the pins in `lid-rs` as `macro_rules!`; make `#[leaf]` a `#[cfg_attr(any(), …)]` no-op or a bare `#[doc]` convention; wait for rule P and land the pins with the check that reads them | A `macro_rules!` macro cannot be written in attribute position, so that alternative does not exist in the language. A `cfg_attr` no-op is not a name the compiler resolves, so `#[laef]` is silent — and a pin whose misspelling is silent inverts its own purpose, which is that check 17 fails on what the mark names. Waiting for rule P inverts the dependency instead: `lid-rs-shape` reads `leaf` today (`verdict.rs`, `marked_leaf`) against an attribute nothing exports, so the mark is unwritable until the pins exist, and rule B's escape has no escape. A pass-through is the least that makes the mark legal Rust, keeps it in the source the shape pass parses, and leaves no expansion for a later check to reason around. |
| Item-kind dispatch | Sequential parse-attempts (`ItemFn`, `ItemStruct`, `ItemEnum`) | `match` over `syn::Item` | `syn::Item` is foreign and `#[non_exhaustive]`, so it cannot be matched without the wildcard arm check 6 denies; caught by our own gate. Reject-by-default for unknown item kinds is the wanted behaviour, and parse-attempts express it without a wildcard. |
| Doc-attribute span (the appended doc line's span decides whether rustdoc's broken-link check runs on the whole item) | Respan the injected `#[doc = "..."]` attributes onto the decorated item's own identifier, via `quote_spanned!(ident.span()=> ...)` in `doc_attrs` | Stop emitting the doc lines at all, which also restores the check by removing what triggers it | Measured against a purpose-built no-op attribute: an item under a macro that injects a doc attribute spanned at `Span::call_site()` (what `parse_quote!` produces) loses broken-link reporting entirely, prepended or appended alike; respanning the identical injection onto the item's own span restores it. Applying the respan here surfaces exactly 4 pre-existing broken links and nothing else — three in `lid-rs/src/validate/mod.rs`, one in `cargo-lid-rs/src/lld_review/mod.rs` — none a respan artefact (checked with an undecorated probe carrying the same link text). 707 lib tests stay green, clippy stays clean, and the registry-content pin tests are unaffected. Not emitting the doc lines is simpler and would also restore the check, but it deletes the documented feature at line 28 (the appended `Implements`/`Validates` doc line) that `lid-rs`'s registry-content tests pin as part of the expansion contract — a change to what the macros are for, not to how they emit it. |
| Validating the span fix | A scratch fixture crate — its own `[workspace]`, a path dependency on this checkout's `lid-rs`, a local `mod spec` claim shaped like the trybuild `pass/` fixtures, one cited fn whose doc comment carries an unresolvable link — whose `cargo doc` (run with the same `RUSTDOCFLAGS` as the gate's `Doc` step) is asserted to fail, built like `cargo-lid-rs/src/init/mod.rs`'s `new_creates_a_library_package_then_initialises_it_and_passes_its_own_gate` | A direct unit test on `doc_attrs`'s or `cite_fn`'s output; a `trybuild` fixture; a `cargo test --doc` assertion | `lid-rs-macros`'s own tests call `expand.rs` as ordinary Rust, never through a real proc-macro invocation, so `proc_macro2` runs its fallback `Span`; this workspace requests the `span-locations` feature nowhere (`cargo tree -e features -p proc-macro2` shows no such feature anywhere in the graph), so that fallback `Span` is zero-sized and its `Debug` prints the literal string `"Span"` for every value, `call_site()` included — a unit test cannot tell the two spans apart because, in that mode, they are not different values. `trybuild` compiles fixtures and reads `rustc`'s diagnostics; broken-link resolution is a separate `rustdoc` pass it never invokes. The gate pairs `RUSTDOCFLAGS=-D rustdoc::broken_intra_doc_links` with the `Doc` step alone (`cargo-lid-rs/src/phase/mod.rs`, `Step::Doc`), never a test step, so `cargo test --doc` would prove nothing about the invocation that actually gates. A real compilation is the only place the two spans differ, because only a real `#[proc_macro_attribute]` call gets `proc_macro2`'s bridge to the compiler's own spans. |
| The six free claims are reworded in place (burn-down 3.5c) | Restate each of the six doc comments in the controlled language, keeping its struct name, `#[implements]`/`#[validates]` targets and behaviour unchanged, and drop `#[lid(free)]` | Split `MalformedCitationsFailToCompile`'s closed list into one claim per malformation or per macro; rename with `#[deprecated]` aliases to differently-named claims | PO ruling: same struct names, same meaning, no behaviour change — so no rename, no alias, no new validator, and no red set. Splitting the closed list would manufacture a branch the derive's own sequential parse-attempts do not draw as five separately-claimed decisions — the "leaf with a branch nobody wrote down" this workspace's dispatch/work rule forbids inventing backward from prose — and the module doc above already treats the five as one claim on purpose ("a sixth and seventh case of that one" is explicitly what the async and pin claims were built *not* to be). Renaming assumes a semantic change and pulls in the README [§3](https://bradvoth.github.io/lid-rs/spec/mapping.html) spec-retirement path this amendment does not need. Rewording in place needs only a doc-comment edit and dropping one attribute per struct, verified by temporarily lifting `#[lid(free)]` and running `cargo check`/`cargo doc`/`cargo clippy`/`lld-check`/the module's own tests before restoring — see "Burn-down 3.5c" above. These are also the last `#[lid(free)]` structs in `lid-rs`; `lid-rs-macros/src/claim/lld.md`'s own "Burn-down 3.5: `free_in`..." landed first and moved `free()`'s live-registry witness off of them for exactly this reason, so this amendment leaves no test depending on a free claim surviving here. |

## Open Questions & Future Decisions

### Resolved
1. ✅ linkme's *element* expansion does **not** resolve in downstream crates
   that lack a direct linkme dependency — proven when `xtask` failed to
   compile. Every generated registration carries
   `#[linkme(crate = ::lid_rs::__private::linkme)]`; the contract lives in
   `lid-rs/src/registry/lld.md`.

### Deferred
1. Observing emitted doc lines mechanically (rustdoc JSON is unstable today).
2. **Rule P (check 17), the pin read against the classification.** The pins
   land inert: nothing compares a `#[flow]` mark to the shape the body derives,
   so a marked function that acquires work is caught by no check. Rule P is a
   later change of *this* slice and not of `lid-rs-shape`, whose phases may
   write no path under `lid-rs-macros` (`lid-rs-shape/src/lld.md`, "The pins
   are a slice of another crate"). It needs two things this document does not
   add, and they are two changes in two slices, in this order: first a
   Phase 8 change of `lid-rs-shape` so its verdict carries `flow` as it
   carries `leaf` (`lid-rs-shape/src/verdict.rs` is that slice's row and no
   phase of this one may write it); then a change of this slice adding rule P's
   claim with an emitted validator — a fixture function pinned `#[flow]` whose
   body fails an F-rule, which the check must report, beside a pinned flow body
   that it must not.
3. `rustdoc::private_intra_doc_links` warnings for `cargo-lid-rs` were
   measured to rise from 37 to 73 once the respan restored resolution on
   private items too. That lint is not denied by the gate — `RUSTDOCFLAGS`
   above names only `broken_intra_doc_links` — so this is counted, not
   fixed, by this change.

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
