# A noun is a type the vocabulary declared; a primitive only records

## Context and Design Philosophy

HLD row 17 is "A slice's nouns are types the LLD links to", and it names four
products in one row (`lid-rs/docs/intent/hld.md:196`):

> `derive(Traceable)` with its policy attributes; `vocab` modules; LLDs
> rewritten with vocabulary links (check 2 enforces them)

**The row is split, and this slice is the half that is ordinary Rust.** `vocab`
is a module slice in `lid-rs` at `lid-rs/src/vocab/`, delivering the two
traits, the seal between them, README §6.5's primitive impls and the crate-root
re-exports — and nothing that runs at compile time. `derive(Traceable)` and the
assertion `derive(Spec)` emits are the other half, `noun-assertion`, at
`lid-rs-macros/src/noun_assertion/`.

**The split is not presentational, and the rename in it is load-bearing.**
`layout::crate_holding` finds a slice's crate with `.find()` over
`Project::member_manifest_dirs()` and returns the *first* member holding a
module of that name (`cargo-lid-rs/src/layout/mod.rs:443-449`,
`cargo-lid-rs/src/project.rs:141-147`). The members list opens `lid-rs`,
`lid-rs-macros` (`Cargo.toml:3`), and a directory counts as a slice's the
moment it holds an `lld.md` (`layout/mod.rs:605-612`). So if both
`lid-rs/src/vocab/` and `lid-rs-macros/src/vocab/` held a document, every
door — the phase policy's crates, the acceptance gate, the claims file, the
red run's diff — would resolve `vocab` to `lid-rs` **silently**, with no
ambiguity error anywhere, and no phase of the macros half could ever write a
line. The macros half is therefore `noun_assertion`, and
`lid-rs-macros/src/vocab/lld.md` is removed in the same commit that adds this
file. Until it is, `crate_holding("vocab")` already answers `lid-rs` and the
old directory is unreachable by name.

**What that leaves is a slice with no proc-macro in it, and that is the whole
of why it is worth splitting.** `lid-rs` is an ordinary library: its execution
class is `Ordinary` (`cargo-lid-rs/src/phase/policy.rs:753-760`), so
`acceptance_gate` returns no reason and no `compile-time-accepted` file is
needed (`cargo-lid-rs/src/phase/mod.rs:334-340`). Its items are types and
functions that a `#[cfg(test)]` unit test in the same crate can name. Every
structural objection recorded against the undivided draft — that its Phase 5
could not exist, that nothing could unit-test a proc-macro crate's function,
that its claims had no reachable red — was an objection to the macros half.
This half is buildable today.

## Facts, verified 2026-09-12

Every row was read from the tree on this branch (`lld/vocab`, stacked on
`lld/claim` at `9699d21`) or produced by running the command named. Spikes were
run with `rustc 1.98.0` against `--edition 2024`.

| Fact | Where |
|---|---|
| Before this document, `lid-rs/src/vocab/` did not exist; `lid-rs-macros/src/vocab/` holds an `lld.md` and nothing else, and no `noun_assertion` directory exists yet | `ls`, workspace-wide |
| No identifier `Traceable` appears in any `.rs` file in the workspace | `grep -rn Traceable lid-rs lid-rs-macros cargo-lid-rs lid-rs-shape` |
| Rule V's primitive list, in full: "Not `String`, `&str`, `bool`, integers, floats, `char`" | `README.md:513-516` |
| §6.5: primitives have `Traceable` impls "with none" — no policy — and that is why rule V exists | `README.md:1136-1145` |
| §3.5's refusal list includes "a trigger or response slot that is not an intra-doc link to a vocabulary type" | `README.md:417-423` |
| Check 13's row names "unlinked noun" among what `derive(Spec)` refuses | `README.md:599` |
| §11.1's tree puts `vocab.rs` — *a slice's own nouns* — beside `lld.md` and `spec.rs` in the slice directory | `README.md:1766` |
| HLD row 17, undelivered, naming the derive, the `vocab` modules and the LLD rewrite in one row | `lid-rs/docs/intent/hld.md:196` |
| `lid-rs` depends on `lid-rs-macros` and `linkme`, with `trybuild` as its only dev-dependency | `lid-rs/Cargo.toml:14-19` |
| `#[doc(hidden)] pub mod __private` already exists in the crate root and holds the `linkme` re-export | `lid-rs/src/lib.rs:245-248` |
| `missing_docs` is `deny` and `missing_docs_in_private_items` is `warn`, workspace-wide | `Cargo.toml:26-36` |
| Phase 2 may write the slice's claims file and `src/spec/mod.rs`, and nothing else | `cargo-lid-rs/src/phase/policy.rs:417-421`, `:455-461` |
| Phases 3 and 4 may write the slice's module directory **and `src/lib.rs`**; Phases 5 and 7 may write the module directory alone | `cargo-lid-rs/src/phase/policy.rs:417-424` |
| `tests/ui` is in the **companion** table's Phase 5/7 row only — a module slice in its own crate cannot write a fixture | `cargo-lid-rs/src/phase/policy.rs:434-441` |
| Phase 7's gate: check, clippy, doc, doc-tests, **lib tests**, package, `sync --check`, mutants — in that order, stopping at the first failure | `cargo-lid-rs/src/phase/mod.rs:578-601`, `:611-616` |
| `red_verdict` fails on any claim with no `#[validates]` test **and on any validator that passes** | `cargo-lid-rs/src/phase/mod.rs:912-919` |
| The red set is every claim on a fresh slice, and after a `phase 7:` commit only the claims added since it | `cargo-lid-rs/src/phase/mod.rs:796-803`, `:808-812` |
| A validator is run as `cargo test -p <package> --lib -- --exact <test>`; a package that fails to build is therefore "not passing", i.e. red | `cargo-lid-rs/src/phase/mod.rs:892-899` |
| `lid-rs/tests/ui/fail/not_a_spec.stderr` pins rustc's alphabetically-truncated eight-name list of `Spec` implementors; its eighth is `ACrateRootClaimsSliceIsEmpty` | `lid-rs/tests/ui/fail/not_a_spec.stderr:12-20` |
| `lld-check` requires a `## Decisions & Alternatives` table with four filled cells per row, `## Shape` rows naming a backticked identifier and a role, and numbered `### Deferred` items | `cargo-lid-rs/src/lld_review/mod.rs:17-23`, `:288-360` |
| Claims registered in `lid-rs` today: 117, of which 19 carry `#[lid(free)]` | the census below |
| Claims registered workspace-wide: 471, of which 294 are free — 177 held | the census below |

**The census.** Counting `#[derive(Spec)] pub struct X;` items per `spec.rs`
across the workspace and reading `#[lid(free)]` off each: `cargo-lid-rs` 312/274
free, `lid-rs` 117/19, `lid-rs-shape` 24/0, `lid-rs-pipeline` 17/0, `xtask` 1/1.
This differs from the `grep -c "derive(Spec)"` figures the trace document
records (`lid-rs/src/trace/lld.md`, Facts) because that grep also counts the
word where it appears outside a claim item; the item count is the one the
burn-down is about, and the `noun-assertion` document uses it.

**The spikes, run today, that decide the design.** They are recorded here
because the undivided draft asserted most of these results without a date, and
slices 19 and 21 have landed since.

| Spiked | Result |
|---|---|
| `const NOUN: &'static str = todo!();` in a trait impl | `cargo check` **passes** (`--emit=metadata` is clean); the *use* site is clean too under `--emit=metadata`; a real build fails with `error[E0080]: evaluation panicked: not yet implemented … evaluation of <u8 as Tr>::N failed here` |
| `assert_noun::<T>()` for `T` failing `T: Noun`, with `#[diagnostic::on_unimplemented]` on `Noun` | `error[E0277]: \`String\` is not a vocabulary noun: …` — the shaped message, one error, for both a `Traceable` non-noun (`String`) and a type implementing neither (`Plain`, `u32`) |
| A hand-written `impl Noun for Forged` with no seal impl | `error[E0277]: the trait bound \`Forged: lid_rs::vocab::Declared\` is not satisfied` — the seal holds, and **its own name appears in the diagnostic**, spelled by its full path rather than as the fixture writes it |
| A hand-written `impl Declared for Deliberate` followed by `impl Noun for Deliberate` | **compiles.** The seal is public, so it is a second thing to write, not an impossible one |
| A noun named through a `pub use` re-export, and through its declaration path | both compile — the same type, so the bound holds and there is nothing to compare |
| `assert_noun::<a::E::V>` / `::<a::f>` / `::<a>` — a variant, a function, a module | `error[E0573]: expected type, found variant` / `found function` / `found module`. **Not** the shaped message |
| `assert_noun::<>` — the empty target | `error[E0283]: type annotations needed` |
| `assert_noun::<a::Gen>` — a generic named without arguments | `error[E0107]: missing generics for struct \`Gen\`` |

The last three rows belong to the `noun-assertion` half's document and are
recorded here because the spike that produced them also produced the first
four, which are this half's.

## Behaviour

### `Traceable` is not the predicate, and that is the whole design problem

The obvious mechanism — bound a claim's target on `Traceable` — is wrong, and
README says why at §6.5 and §3.6 (`README.md:519-522`):

> `Traceable` has impls for primitives, so a `String` parameter *compiles and
> gets recorded* — as text with no policy. Rule V is what guarantees every
> field on a flow span is a noun whose policy the glossary chose.

`Traceable` is the **recording** trait. A bound on it accepts `String`, `u32`,
`bool`. An earlier draft of this design proposed exactly that bound, and would
have shipped a check that passes for every primitive — the rule stated, the
rule not enforced, which is this workspace's most repeated defect.

So the identity of a noun needs a second trait that primitives do not get. That
is `Noun`, a trait README does not name; under tenet 1 that is a doc bug and
README owes an amendment (Deferred 4).

### The three items, and what the seal is worth — stated once

Three types, in a fixed relation:

- **`lid_rs::vocab::Traceable`** — the recording trait, carrying `const NOUN:
  &'static str`, the type's own name, plus (Amendment 2026-09-26) two provided
  members, `record` and `const RECORDED: bool`, which every existing
  implementer inherits with no edit. README §6.5's recording surface is what a
  *span* reads. A **required** method or const would be a breaking change only
  `cargo package` reports; a **provided** one is not, which is why the
  amendment below adds `record` and `RECORDED` now rather than waiting on
  slice 20 to force the question.
- **`lid_rs::vocab::Declared`** — the seal. `#[doc(hidden)]`, and re-exported
  through the existing `#[doc(hidden)] pub mod __private`
  (`lid-rs/src/lib.rs:245-248`) so that a derive expanding in a consumer's
  crate can emit `impl ::lid_rs::__private::Declared for TheirType`. It must be
  *public*: a `pub(crate)` seal would make `derive(Traceable)` work only inside
  `lid-rs`.
- **`lid_rs::vocab::Noun: Traceable + Declared`** — what a claim may name.

**What the seal guarantees, in one sentence that this document does not then
contradict: the seal makes a noun a *deliberate* declaration, not an
unforgeable one.** The spike above shows both halves of that. `impl Noun for
Forged` without the seal is `E0277: Forged: Declared is not satisfied`, so
nobody arrives at `Noun` by accident; `impl Declared for Deliberate` followed
by `impl Noun for Deliberate` **compiles**, so a determined consumer can
declare a noun without the derive. The seal is `#[doc(hidden)]` — unlisted,
unsearchable, outside the documented surface — which is what makes the second
of those a decision rather than a slip.

The undivided draft said this three times in two different strengths, once
claiming that "nothing outside the derive can be a noun" and once disproving
it. There is one statement now and the Decisions table carries the same one.

**What a consumer cannot do**, and this is the real cost: make a *foreign* type
a noun. `uuid::Uuid` and `chrono::DateTime` cannot carry this crate's derive
(orphan rule), so every claim naming one must link a newtype. That is
consistent with README §3.6 — a `Username`, not a `String` — and it is stated
once here rather than discovered.

**`Traceable`'s primitive impls** are rule V's list exactly (`README.md:515`):
`String`, `&str`, `bool`, `u8 u16 u32 u64 u128 usize`, `i8 i16 i32 i64 i128
isize`, `f32 f64`, `char`. None of them gets `Declared`, and therefore none
gets `Noun`. That is the assertion the whole design turns on and it is one
`grep` away from being checkable by eye.

### Why there is a function in a slice made of traits

Every item above is a type or a `const`. **A claim implemented by data or by a
`const` has no reachable red**: it is correct from the Phase 3 skeleton onward,
its test is green before any leaf exists, and `red_verdict` refuses a passing
validator (`cargo-lid-rs/src/phase/mod.rs:912-919`). The trace slice met this
and answered it by giving `DOCUMENT` a function to be read through
(`lid-rs/src/trace/mod.rs`, `document_path`); the same answer holds here and is
needed harder, because *everything* in this slice is data-shaped.

The obvious escape — skeleton the impls with `const NOUN: &'static str =
todo!();` so the leaves are real work at Phase 6 — is **refused, and the spike
above is why**. `cargo check --all-targets` passes over it, so Phase 3's check
is green; the failure arrives at the first real build as `error[E0080]:
evaluation panicked`, which is a *compile* error, not a runtime panic. That
would take out the whole `lid-rs` test binary — every other slice's tests
included — from Phase 3 until Phase 6, and `red_verdict` would read the
resulting build failure as this slice's tests being red for the right reason
when they are red for no reason at all. So the impls carry their real values
from Phase 3, uncited, exactly as `DOCUMENT` does, and the claims about them
are cited on a function.

That function is **`noun_of<T: Traceable + ?Sized>() -> &'static str`**: the
recorded name of a type, with no value in hand. It is thin, and it is not
invented for the phase machinery alone — it is the surface slice 20's spans
read a noun's name through, and it is where the bound `T: Traceable` is stated
once instead of at each span. It is `todo!()` at Phase 3, which makes every
test of every primitive impl red for a reason a reader can point at.

### Where the red is, and where it is not

Three kinds of claim, and each has an honest red:

- **What a primitive records.** `noun_of::<String>()` is `"String"`. Red
  because `noun_of` is `todo!()`; green when its leaf lands. The impls are the
  implementers; the function is what the test reaches them through.
- **What a primitive is not.** No primitive is a `Noun`. This is a *negative*
  type-level fact and no runtime test can state it: there is no way to ask "is
  `u32: Noun` false" from a passing program. It is pinned by a `trybuild`
  `compile_fail` fixture that writes the bound by hand and asserts the shaped
  `E0277` message. Red at Phase 5 because a `fail` fixture with no `.stderr`
  makes trybuild write a `.wip` and report failure.
- **That the seal is a second thing to write.** A test-local type in this
  slice's `#[cfg(test)]` module implements `Traceable` and `Declared` by hand
  and is then a `Noun`; a sibling that implements only `Traceable` is refused
  by a second `compile_fail` fixture. The positive half needs no derive, which
  is what makes this slice's Phase 5 independent of the other half.

Writing the bound by hand in a fixture pins **the language and this slice's
trait**, which is exactly what this slice owns. It would be the wrong test for
the *emission*, which is the other half's and is validated by fixtures that go
through `derive(Spec)`.

### The one thing this slice's phases cannot write

`lid-rs/tests/ui/` is in the **companion** table's Phase 5/7 row and not in the
own table's (`policy.rs:417-424` against `:434-441`). `vocab` is a module slice
in its own crate, so it takes the own table, and **no phase of this branch may
create a fixture file.** The trybuild *harness* is a `#[cfg(test)]` unit test
in `lid-rs/src/vocab/mod.rs` and is Phase 5's; the fixtures under
`lid-rs/tests/ui/vocab/` are a hand commit.

They must land **before** Phase 5, not after. A harness whose glob matches
nothing does not fail — trybuild calls `message::no_tests_enabled()` and
records zero failures — so a harness written at Phase 5 against absent fixtures
is a *vacuous green*, and `red_verdict` refuses it. Slice 19 paid an amendment
for discovering this at Phase 5 (`lid-rs/src/outcome/lld.md:498-508`); it is
item 2 of "What lands by hand" below.

### What this slice is not

- **Not `derive(Traceable)`, and not the assertion.** Both are
  `noun-assertion`, at `lid-rs-macros/src/noun_assertion/lld.md`. Nothing here
  parses a target, normalises a path, or emits a token.
- **Not the burn-down.** The 177 held claims whose triggers and objects are
  functions, modules and disambiguated paths are broken by the *assertion*, not
  by these traits, and the plan for them is in the other document.
- **Not the policy attributes.** `#[trace(redact)]`,
  `#[trace(skip)]` and `#[trace(fields(...))]` are type-level
  attributes `derive(Traceable)` reads off the derived type —
  `noun-assertion`'s, delivered by its "Amendment 2026-09-26 (trace
  policies)". Deferred 1.
- **Not the seventeen LLDs' prose links.** No LLD links a type today. A rewrite
  from nothing, landing per slice as each is next touched. Deferred 2.
- **Not a rule that an LLD must link its nouns.** Check 2 is
  `rustdoc::broken_intra_doc_links` (`README.md:591`) and fires only on a link
  that is *written* and fails to resolve, so a document with no links passes
  it. Enforcing the positive needs `lld-check` to read the document, which is
  slice 13's. Deferred 3.
- **Not a `TRACEABLES` registry.** A trait bound needs no registry, and the
  fourth and fifth distributed slices are already spoken for (`OUTCOMES`,
  `CLAIMED_OWNERS`, `lid-rs/src/lib.rs:33-36`).

### This slice's own claims name no noun, and that is legal today

Its subjects are two traits, a seal and a function. A trait is not a type, so
none of them can satisfy `T: Noun`; this slice is in exactly the position it
puts every other slice in. It is not a contradiction: none of the five ever
reaches a bound. `noun_of`'s two claims carry no subject at all, the arm
`AClaimWithNoSubjectCarriesNoBound` describes; the other three name `Noun` or
`Traceable`, each marked `trait@`, the arm
`ATraitOrStaticSubjectCarriesNoBound` describes — read straight off the
registered `ClaimMeta` for all five (`lid-rs/src/vocab/spec.rs`). These
claims stay legal for that reason, not because the assertion goes unemitted.

The alternative — inventing nouns in `lid_rs::vocab` for this slice's own
claims to link before anything requires it — was rejected: it would make this
slice define types whose only purpose is to be linked, before the rule that
would need them exists.

### Terms

**A noun** is a type implementing `lid_rs::vocab::Noun`, which in practice
means a type carrying `derive(Traceable)`. **This slice** is called `vocab` and
is a directory, `lid-rs/src/vocab/`. README §11.1's per-slice
`src/<slice>/vocab.rs` — the file a slice keeps *its own* nouns in
(`README.md:1766`) — is the **vocabulary file**, and no slice in this workspace
has one; which slices gain one lands with Deferred 2. The two spellings
collide, and the collision is inherited from README rather than introduced
here; where this document means the file it says "vocabulary file".

## Burn-down: the shape ramp's one finding is pinned

**Amendment 2026-09-23, shape ramp burn-down.** `lid-rs/docs/intent/shape.md`
reports one finding for this slice: `B lid-rs/src/vocab/mod.rs noun_of — a leaf
under F1` — rule B, check 16, "Opaque public surface": "A slice exposes a
non-prose function without `#[leaf]`" (`README.md:858`). `noun_of` is exactly
what the shape pass already calls it, "a leaf under F1": it has no branch, and
`lid-rs-shape/src/verdict.rs`'s `marked_leaf` (`:70`) is what the mark would
satisfy — `attrs.iter().any(|attribute| attribute.path().is_ident("leaf"))`, a
bare `#[leaf]` attribute path, nothing about its expansion.

**PO ruling: pin it, don't hide it, don't exempt it.** `noun_of` must stay
`pub`: `NounOfCarriesTheNameItsTypeRecords` and
`APrimitiveRecordsTheSpellingOfItsOwnType` are cited on it
(`#[implements(...)]` above), and a public doc link to a private item would
fail this crate's own `#![deny(rustdoc::private_intra_doc_links)]`
(`lib.rs:3`) — the same reason the registry burn-down above rejected linking a
private function. Making `noun_of` private is rejected for exactly that: it breaks the
claim links, not the finding. Restating rule B to exempt a cited item is also
rejected: the shape slice's own document states rule B with no such carve-out,
and now that `#[leaf]` exists there is nothing left to build to avoid it —
`noun_of` is a leaf, and the mark says so.

**The mark exists and is reachable from inside `lid-rs`.** `#[flow]` and
`#[leaf]` are attribute macros in `lid-rs-macros`, re-exported at the crate
root: `pub use ::lid_rs_macros::{flow, leaf};` (`lid-rs/src/lib.rs:57`).
`extern crate self as lid_rs;` (`lib.rs:6`) is what already lets this slice's
own `mod.rs` write `use lid_rs::implements;` (`vocab/mod.rs:2`) rather than
`use crate::implements;`; `use lid_rs::leaf;` resolves the same way, added to
the same `use` line.

**Verified before writing this document.** `use lid_rs::{implements, leaf};`
replaced the existing import and `#[leaf]` was added directly above `pub fn
noun_of` in `lid-rs/src/vocab/mod.rs`. `cargo check -q -p lid-rs --all-targets`
exited 0; `cargo clippy -q --all-targets -- -D warnings` exited 0; `cargo run
-q -p cargo-lid-rs -- shape` exited 0 and rewrote
`lid-rs/docs/intent/shape.md` to read `| vocab | warn | 0 |` (was `1`), with
the `noun_of` line no longer among rule B's findings. Both files were then
restored with `git checkout --`.

**No claim changes, no behaviour change.** `noun_of`'s signature, body and
citations are unchanged; the mark changes no verdict
(`lid-rs-shape/src/verdict.rs`'s own doc comment on `marked_leaf`: "The mark
changes no verdict... it is carried on the shape"). Nothing here needs a
skeleton or a red set, so the Shape table above is unchanged: its `noun_of` row
already describes the item's behaviour and states no attribute list for any
item to update.

**Phases.** 1 (this amendment) → 7 (add `#[leaf]` and the import, run the
gate, commit; no Phase 2 claim edits, no Phase 3 skeleton, no Phase 5 red
set).

**After this lands.** This slice's shape count is 0, and — as `noun_assertion`
and `registry` did once their own counts reached 0 — it is expected to flip to
`deny` in `[workspace.metadata.lid_rs.shape.slices]`, in a separate hand config
commit, not this one.

**A stale fact noted, not fixed here.** `lid-rs/src/trace/lld.md:85` and
`:625` still say "`#[flow]` and `#[leaf]` do not exist" and read the shape pass
as having no escape hatch for a rule B finding. Both pins now exist
(`lib.rs:57`); that document is slice 21's, not this one's, and its correction
is left for a docs cleanup rather than folded into this amendment.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| HLD row 17 is split, and this half is a module slice in `lid-rs` | `lid-rs/src/vocab/`: the traits, the seal, the primitive impls, the re-exports | Keep one `vocab` slice spanning both crates; put the traits in `lid-rs-macros`; make `vocab` a crate-root slice of a new crate | One slice spanning both crates is what the undivided draft was, and its Phase 5 could not exist: a proc-macro crate exports only macros, has no dev-dependencies (`lid-rs-macros/Cargo.toml:17-20`) and holds zero `#[cfg(test)]` items, so nothing could name the function under test. Splitting makes this half `Ordinary` (`policy.rs:753-760`), which needs no acceptance file and can be built today. The traits cannot live in `lid-rs-macros` because a proc-macro crate's types are unreachable from consumers. A new crate would add a publishable member for three items. |
| The macros half is renamed `noun_assertion` | `lid-rs-macros/src/noun_assertion/`, with `lid-rs-macros/src/vocab/lld.md` removed in the same commit | Leave both directories named `vocab`; name this half `nouns` and leave the macros half `vocab` | `crate_holding` takes the **first** member holding a module of the name (`layout/mod.rs:443-449`) over a members list that opens with `lid-rs` (`Cargo.toml:3`), and a directory is a slice's as soon as it holds `lld.md` (`layout/mod.rs:605-612`). Two `vocab` directories would silently give both slices `lid-rs` as their crate, with no ambiguity error and no phase of the macros half able to write anything. Renaming this half instead would put the collision on the half that is already blocked and leave the reachable one mis-named. |
| The seal is called `Declared` | `lid_rs::vocab::Declared`, `#[doc(hidden)]`, re-exported at `lid_rs::__private::Declared` | `Sealed`; a private module `sealed`; no seal, with `Noun` a plain sub-trait of `Traceable` | The undivided draft named it `Declared` in its prose and `Sealed` in the *chosen* cell of its own decisions table, and Phase 3 reads the table as the decision. `Declared` is chosen and the table's `Sealed` was the wrong cell. The name is user-visible in one place — the spike gives `E0277: the trait bound \`Forged: Declared\` is not satisfied` — and "declared" says what the author did, where "sealed" says what the library did. No seal at all makes `Noun` reachable by writing one impl, which is the accident the trait exists to prevent. |
| The seal is public, and this document claims deliberateness rather than impossibility | One statement: the seal makes a noun a deliberate declaration, not an unforgeable one | Claim the seal is unforgeable; make the seal `pub(crate)`; a sealed-trait pattern with a private witness type in the method signature | `pub(crate)` makes `derive(Traceable)` work only inside `lid-rs`, which is the whole consumer story. The spike shows a hand-written `impl Declared` compiles, so "nothing outside the derive can be a noun" is false as written and the undivided draft disproved it three paragraphs after asserting it. A private-witness pattern would hold, and it would put a hidden parameter on the recording trait that slice 20 has to carry through every span. |
| The primitive impls carry real values from Phase 3, uncited, and the claims about them are cited on `noun_of` | `impl Traceable for u8 { const NOUN: &'static str = "u8"; }` at Phase 3; `noun_of` `todo!()` until Phase 6 | Skeleton the impls with `const NOUN = todo!()`; cite the claims on the impl blocks and accept a green Phase 5; a `primitives()` leaf returning the list | Spiked today: a `todo!()` associated const passes `cargo check --all-targets` and fails the first real build with `error[E0080]`, taking the whole `lid-rs` test binary — every other slice's tests included — out from Phase 3 to Phase 6, and leaving `red_verdict` reading a build failure as a correct red. A claim whose only implementer is data can never be red (`phase/mod.rs:912-919`), which is precisely what `document_path` was introduced for on the trace slice. `noun_of` is also the surface slice 20 reads `NOUN` through, so it is not an artefact of the machinery alone. |
| The negative facts are pinned by `trybuild` fixtures that write the bound by hand | `lid-rs/tests/ui/vocab/fail/` — a primitive failing `T: Noun`, and a type with `Traceable` but no seal failing `impl Noun` | Assert the negative at runtime; defer every negative claim to the `noun-assertion` half; a `static_assertions`-style const trick | "No primitive is a `Noun`" cannot be observed from a passing program; only a compile failure states it. Deferring it leaves the trait's `#[diagnostic::on_unimplemented]` message — this slice's item — unpinned by this slice, and check 13's contract is that a rule is one compile error naming the rule. A hand-written bound is the *wrong* test for the emission and the *right* one for the trait, which is what this half owns. A new dependency is refused under tenet 3. |
| The message is shaped, not left to a bare `E0277` | `#[diagnostic::on_unimplemented]` on `Noun`, reading *"`{Self}` is not a vocabulary noun: a claim may name only a type carrying `derive(Traceable)`"* | Accept the raw trait error; put the message on `Declared` instead | Spiked today: the attribute on `Noun` produces exactly one error with that message for a `Traceable` non-noun (`String`), for a type implementing neither (`Plain`), and for a primitive (`u32`). Putting it on `Declared` would leave the common case — a claim naming an ordinary type — reporting a `#[doc(hidden)]` trait the author has never heard of. The attribute is stable since 1.78 and this workspace pins `rust-version = "1.97"` (`Cargo.toml:8`). |
| The re-exports stand at the crate root beside `SPECS` | `pub use vocab::{Noun, Traceable};` in `lid-rs/src/lib.rs` | `lid_rs::vocab::Traceable` only; a prelude module | `derive(Traceable)`'s expansion addresses `::lid_rs::…` in every consumer crate, and `lid_rs::Outcome` already stands at the root beside its derive for the same reason (`lid-rs/src/lib.rs:40-42`). Without the re-export the derive is unusable from `lid-rs` itself, which is where its first noun will be. A prelude is a second import surface for two names. |
| A noun's visibility is not this slice's rule | No rule | Require `pub`; deny `private_intra_doc_links` workspace-wide | The bound is a type error and not a lint, so the check holds for a private noun either way. What the lint reads is the *document link* beside it; `private_intra_doc_links` was warn-by-default and denied nowhere in this workspace at Phase 2. `lid-rs` denies it now (owner decision 2026-09-25 Q9, `lib.rs:3`), a per-crate `#![deny(...)]` rather than the workspace-manifest edit this row declined, and it changes no claim of this slice, so it does not reopen Phase 2. |
| The shape ramp's one finding (`noun_of` under rule B) is pinned rather than routed around | `#[leaf]` on `noun_of`, `leaf` imported alongside `implements` from `lid_rs` | Make `noun_of` private; exempt cited items from rule B's document | A private `noun_of` breaks the two claims' intra-doc links and would now fail `lid-rs`'s own `#![deny(rustdoc::private_intra_doc_links)]` (`lib.rs:3`) ("Burn-down: the shape ramp's one finding is pinned," above). Exempting cited items would edit rule B's own document for one slice's convenience, and the mark this fix needs already exists (`lib.rs:57`) with nothing left to build. |

## Open Questions & Future Decisions

### Open

**1. Whether `Traceable` should carry a method now rather than only
`const NOUN`.** Slice 20 records a span's fields through this trait, and adding
a required method to a published trait is a breaking change that only `cargo
package` reports. Shipping the const alone is the constrained-first choice and
is what this document assumes. The cost of getting it wrong is one breaking
release at slice 20, on a crate with one consumer; the cost of guessing the
method's shape now is a signature written against spans that do not exist. Not
a blocker for any phase of this slice, and named so that slice 20 meets it as a
known cost.

**Closed 2026-09-26.** `Traceable` gained `record` and `RECORDED` as provided
members (the "recording" amendment, below); the breaking-release cost this
question named does not apply, because neither is required.

**2. Whether the `NOUN` const should be the type's identifier or its full
path.** `Spec::NAME` is `module_path!()` plus the identifier
(`lid-rs/src/lib.rs:229-233`), and a span field named `Username` is more
readable than `myapp::auth::vocab::Username` while being ambiguous across
slices. The derive is what would produce either, so the decision is
`noun-assertion`'s to *implement* — but the primitive impls in this slice fix
the convention for `String` and `u8`, which have no module path at all, so this
slice must pick one and say so. **Chosen for the primitives: the identifier**,
because there is no alternative for `u8`. If `noun-assertion` chooses the full
path for derived nouns the two disagree, and the cost is a span whose fields
are spelled two ways. Recorded rather than settled because the evidence is
slice 20's.

### Deferred

1. Closed. `#[trace(redact)]`, `#[trace(skip)]` and README §6.5's field
   selection, all type-level, are `noun_assertion`'s, gated through its
   "Amendment 2026-09-26 (trace policies)"; this slice's part — `record`,
   `RECORDED`, and `RECORDED`'s forwarding — is delivered above. `redact`
   overrides `record`'s rendering to the literal `[redacted]`; `skip` sets
   `RECORDED` to `false`; the field selection names fields in declaration
   order, each field's own type deciding through `RECORDED` whether it is
   present. None of the three reads a field- or variant-level marker: the
   policy is the derived type's own, read once, not per field.
2. The seventeen LLDs' prose vocabulary links, and which slices gain a
   vocabulary file. Cause: a rewrite from zero, per slice as each is next
   touched. The ledger is the trace document
   (`lid-rs/src/trace/lld.md`, Deferred 3 names this dependency in the other
   direction and is discharged by the split: the glossary is `lid-rs-site`'s
   and needs the vocabulary files, not this slice).
3. A rule that an LLD must link its nouns. Cause: check 2 fires only on a
   written link that fails to resolve (`README.md:591`), so the positive rule
   needs `lld-check` to read the document, which is slice 13's.
4. README's amendment, and the HLD's. §3.5's "vocabulary type"
   (`README.md:417-423`) needs the marker named; §6.5 (`:1136-1145`) needs to
   say that `Traceable` is recording while `Noun` is identity; §11.1's tree
   (`:1766`) needs the collision between the slice named `vocab` and the file
   called `vocab.rs` resolved in words. HLD row 17 (`hld.md:196`) owes the
   split into two slices, the move of the policy attributes to slice 20, and
   the move of the LLD rewrite to per-slice. Cause: no gate step reads README
   against the code, so nothing stops on it — which is why it needs a named
   boundary. **One documentation commit from the main session after this
   slice's Phase 7**, written against what was built. `README.md` is at the
   workspace root, outside every crate, so `seat_of` refuses it before any
   table is consulted (`policy.rs:109-118`).

## What lands by hand, and in what order

Two things no phase of `lld/vocab` may write. Each was checked against
`policy.rs` and against what the phase after it needs.

**1. `pub mod vocab;` in `lid-rs/src/lib.rs`, and `lid-rs/src/vocab/mod.rs`
holding `#![doc = include_str!("lld.md")]` and `pub mod spec;` — between Phases
2 and 3.** Phase 2's row is the claims file and `src/spec/mod.rs`
(`policy.rs:455-461`), so it can write `lid-rs/src/vocab/spec.rs` and cannot
declare it; Phase 2's check is `cargo check --all-targets`
(`phase/mod.rs:580-582`), which passes happily over a file no module compiles,
so **check 13 never reads the claims** and the failure surfaces at Phase 5 as
"nothing registers". `src/lib.rs` *is* in Phase 3's row, so the declaration
could land there — and doing so puts check 13's rejections inside an agent that
may not open the claims file to fix them. Slice 18 (`4b036c7`), slice 19
(`705ab1b`) and slice 21 (`04f1388`) all landed it by hand between Phases 2 and
3, and all three then had every claim accepted first time. Do that.

**2. The `trybuild` fixtures under `lid-rs/tests/ui/vocab/fail/` — before Phase
5.** `tests/ui` is in the companion table's Phase 5/7 row and not the own
table's (`policy.rs:417-424`, `:434-441`), and this slice takes the own table,
so no phase of this branch may create a fixture file. They must precede Phase 5
rather than follow it because a harness whose glob matches nothing reports zero
failures, which is a vacuous green that `red_verdict` refuses — slice 19's
recorded amendment (`lid-rs/src/outcome/lld.md:498-508`). They need **no**
`.stderr` pins to be red: a `fail` fixture with no pin makes trybuild write a
`.wip` and report failure. The pins are generated with `TRYBUILD=overwrite`
once the traits exist, in the same commit as Phase 7 or immediately after, and
are **never** hand-edited (`docs/intent/publish/lld.md:83`).

Refused, and stated so that a phase stuck at Phase 5 does not invent it as a
way out: trybuild globs relative to `CARGO_MANIFEST_DIR` and needs no `tests/`
directory, so `t.compile_fail("src/vocab/ui/fail/*.rs")` would be legal and
in-policy. Every UI fixture in this workspace lives under `lid-rs/tests/ui/`,
the publish slice's `.stderr` regeneration is written against that path, and a
second home for fixtures is a permanent divergence bought for one hand commit.

**And one cascade to expect rather than rediscover.** A claim's trigger clause
must contain an intra-doc link (`README.md:417-423`, enforced by
`ATriggerClauseWithoutALinkFailsToCompile`), and the link must resolve from the
public `spec` module — so every item this slice's claims name ends up `pub`,
and a public doc linking a private item would fail `lid-rs`'s own
`#![deny(rustdoc::private_intra_doc_links)]` (`lib.rs:3`). Between item 1
landing and Phase 3 creating
the items, `cargo doc` is therefore **broken**: the claims file is compiled, its
links point at types that do not exist yet, and `-D
rustdoc::broken_intra_doc_links` denies them. This is expected and clears at
Phase 3. Phase 2's check is `cargo check` and does not run rustdoc, so nothing
stops; the main session should not read the broken doc build between those two
commits as a defect.

## Notes for Phase 5's red set

Six things a red test of this slice gets wrong by default.

1. **Every claim here is about data, and data is never red.** The whole slice
   is traits, impls and one `const`-shaped fact per primitive. Route every test
   through `noun_of`, which is `todo!()` until Phase 6. A test that reads
   `<u8 as Traceable>::NOUN` directly is green the moment Phase 3 writes the
   impl, and `red_verdict` refuses it (`phase/mod.rs:912-919`).

2. **Do not skeleton an associated `const` with `todo!()` to manufacture a
   red.** Spiked today: it passes `cargo check` and fails the first real build
   with `error[E0080]`, which takes out the entire `lid-rs` test binary. Every
   other slice's `#[validates]` test then fails too, the red run reports
   nonsense, and the cause is three phases away from the symptom.

3. **The negative claims need a fixture, and the fixture must exist before the
   harness.** "No primitive is a `Noun`" and "the seal is a second impl" are
   compile failures. A trybuild harness with no matching fixture files reports
   zero failures and is a vacuous green. Item 2 of "What lands by hand" is the
   deadline.

4. **A `pass` fixture is not available to this half.** A positive fixture would
   want `derive(Traceable)`, which is the other slice's. The positive case is a
   test-local type in `lid-rs/src/vocab/mod.rs`'s `#[cfg(test)]` module that
   implements `Traceable`, `Declared` and `Noun` by hand — which is also the
   demonstration that the seal is deliberate rather than impossible, so it
   earns its place twice.

5. **Check 12 will mutate `noun_of`.** A test asserting only that the result is
   non-empty hands a surviving mutant to every `""` substitution. Assert the
   exact string each primitive records, primitive by primitive; the list is
   short and the assertions are the specification.

6. **The harness cannot be named for what it is about.** Check 14 admits a
   validator named for the `snake_case` of any one claim it cites, optionally
   `_suffix`ed (`lid-rs/src/claim/spec.rs:219-229`). The trybuild harness cites
   both negative claims, so it is `no_primitive_is_a_noun` — or
   `the_noun_refusal_names_the_type_as_not_a_vocabulary_noun` — and nothing
   descriptive of its own.

7. **Claim names beginning with `A` may re-bless a fixture that has nothing to
   do with this slice.** `lid-rs/tests/ui/fail/not_a_spec.stderr` pins rustc's
   alphabetically-truncated eight-name list of `Spec` implementors. A new
   `lid-rs` claim sorting before the current eighth entry displaces a name
   and fails that fixture at Phase 7. It is re-blessed with
   `TRYBUILD=overwrite`, never hand-edited; slice 21 did exactly this at
   `2c9c59d`.

   **Superseded, 2026-09-26:** the eighth entry named above
   (`ACrateRootClaimsSliceIsEmpty`) is stale; today's eighth entry is
   `AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound` (below, "### Claims").
   The mechanism this item names is unchanged, only the name.

## Amendment 2026-09-26 (recording)

Burn-down 4.1's first step (R1 of the measured plan for recording and check
25). Owner decision Q13 = A binds every parameter at a traced boundary
through its `Traceable` policy; Q18 = A is the bundle this amendment builds —
a provided `record` method and a provided `RECORDED` const, the twenty-four
listed impls, and the conventions each family follows. Q14 = A (name only by
default, fields by selection, `redact` prints `[redacted]`, `skip` leaves the
field absent) is the default this amendment ships and the policy
`noun_assertion` attaches later. Nothing here is wired into a span: R4 reads
`record` from inside the emission, `noun_assertion`'s `#[trace(..)]`
attributes choose `redact`/`skip`/field selection, and both are later
changes.

This closes Open 1 above: `Traceable` now carries a method, not only
`const NOUN`, ahead of slice 20 — the slice Open 1 expected to be the one
forced to answer it. The cost it named — one breaking release "on a crate
with one consumer" — does not apply, because the method and the const are
**provided**, not required: verified below, not assumed.

### Facts, verified 2026-09-26

Measured in the `vocab-recording` worktree, branch `lld/vocab--recording`, at
main `f2206f0`. Every edit below was made to `lid-rs/src/vocab/mod.rs` and
`lid-rs/src/vocab/spec.rs`, checked, and reverted with `git checkout --`;
`git status --short` was empty before and after each spike.

| Question | Answer, measured |
|---|---|
| Is `Traceable` sealed? | No. It is a plain `pub trait` with one required const; nothing gates who may implement it, which is what lets this amendment write the standard-library impls and what already let the derive write generic ones |
| Does every `Traceable` have a `NOUN`? | Yes, required, no default. All twenty-four new impls supply one; `noun_of`'s existing claims already cover any `Traceable` type in general, so no new claim is needed for a wrapper's own `NOUN` |
| What does `NOUN` mean for a wrapper? | A fixed string naming the wrapper, not the wrapped type: `"Vec"`, `"Option"`, `"(A, B)"`, and so on. `const NOUN` cannot format `T::NOUN` into a new string at compile time without a dependency this workspace does not take (tenet 3), so a generic impl's `NOUN` is one literal regardless of `T`. The four forwarding impls (`&T`, `&mut T`, `Box<T>`, `Arc<T>`) are the one exception: `const NOUN: &'static str = T::NOUN;` forwards the constant itself, which is legal because it copies an existing `&'static str`, not builds one |
| Coherence: `&T` alongside `&str` | `impl<T: Traceable + ?Sized> Traceable for &T` and the existing `impl Traceable for &str` do not conflict. Verified by adding the blanket impl beside the untouched `&str` impl and running `cargo check -q -p lid-rs --all-targets`: exit 0, no E0119. The reason is structural: `&str` unifies the blanket's `T` with `str`, and `str` itself carries no `Traceable` impl (only `&str` does, by hand) and never will under this design, so the blanket's own bound `T: Traceable` is never satisfied for `T = str` and the two impls do not overlap. The same reasoning is why `[T]` gets a direct impl (`impl<T: Traceable> Traceable for [T]`) rather than reusing the blanket: `&[T]` is then covered by the blanket for free, verified by recording a `&[u8]` value directly (below) |
| Must a wrapper avoid becoming a `Noun`? | Yes, and it does, structurally rather than by a new rule. `Noun: Traceable + Declared`, and `Declared` is `#[doc(hidden)]` and implemented only by the derive and by hand — never blanket-implemented for any wrapper. Verified: `fn assert_noun<T: Noun>() {} assert_noun::<Vec<u8>>();` fails with `` error[E0277]: `Vec<u8>` is not a vocabulary noun: a claim may name only a type carrying `derive(Traceable)` `` — the identical shaped message that `NoPrimitiveIsANoun`'s own fixture pins for a primitive, extended to a wrapper with no new code. `NoPrimitiveIsANoun` itself is unchanged and stays true: it names the eighteen primitives, not wrappers, and nothing here writes `Declared` for either |
| Do the five existing hand impls keep compiling? | Three of the five — the test-local `Recorded`, `HandDeclared` (`vocab/mod.rs`'s own `#[cfg(test)]` module) and the fixture `Forged` (`tests/ui/vocab/fail/no_seal.rs`) — need zero edits, each still supplying only `const NOUN`. They are the direct evidence that a provided method and a provided const are additive. The other two — the `records_its_own_spelling!` macro and the hand `&str` impl — are edited to add `record`, but that is this amendment's own work (primitives recording their value), not a compatibility requirement |
| Does the derive need to change? | No. `lid-rs-macros/src/noun_assertion/mod.rs:59-69`'s `noun_impls` still emits exactly three impls (`Traceable` with `NOUN`, `Declared`, `Noun`) and nothing about `record`/`RECORDED`. Measured directly: `grep -rn '^\s*#\[derive(.*Traceable' --include="*.rs" .`, excluding `target/`, finds 76 derive sites workspace-wide — `lid-rs` 54 (mostly `tests/ui/` fixtures), `cargo-lid-rs` 18, `lid-rs-pipeline` 2, `lid-rs-shape` 2 — every one keeps the name-only default with zero edits. Verified: `cargo check -q --workspace --all-targets` with the full trait change and all twenty-four impls in place — exit 0, every crate |
| Public-API change | Additive. `cargo package -p lid-rs --allow-dirty` is unaffected by an additive trait member the same way `cargo check` is: it builds the crate as a standalone tarball and would only fail if something stopped compiling, which nothing does. This workspace has no semver-diff tool (`cargo-semver-checks` is not a dependency, tenet 3), so the only mechanical evidence "additive" gets is a clean build — which the workspace-wide check above already gives, at a strictly wider scope than `cargo package`'s own crate-by-crate build |

### Design

**The trait**, exactly as Q18 specifies:

```rust,ignore
pub trait Traceable {
    const NOUN: &'static str;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", Self::NOUN)
    }

    const RECORDED: bool = true;
}
```

`record` stays a plain formatter method: no `tracing` type in its signature,
matching the trait's own existing doc comment's constraint and the plan's
`O3(a)`. `RECORDED` is written but not read anywhere in this change — R2's
derive sets it `false` under `#[trace(skip)]`, and R4's emission reads it to
leave that field absent. No claim is written for `RECORDED` alone, the same
reason none was written for `NOUN` alone: a bare provided-default const is
data, uncited, until something reads it — and nothing does yet.

**The twenty-four impls**, by family:

- **Forwarding (the owner's `&`, `Box`, `Arc`, plus `&mut`; four impls).**
  `&T`, `&mut T`, `Box<T>`, `Arc<T>`, each `T: Traceable + ?Sized`. `NOUN`
  forwards `T::NOUN`; `record` forwards to `T`'s own `record` through a
  double deref and reborrow, `(**self).record(f)`, the one form that
  type-checks uniformly across a shared reference, a mutable one read
  immutably, and the two smart pointers' `Deref`.
- **Text, unquoted (the sixteen non-string primitives; no new impl, `record`
  added to the existing macro).** `bool`, `char`, the six unsigned and six
  signed integer types, `usize`, `isize`, `f32`, `f64` — `record` is
  `core::fmt::Display::fmt(self, f)`.
- **Text, quoted (`String`, `&str`, `Path`, `PathBuf`, `OsStr`; five
  impls, two of them edits to existing ones).** `record` is
  `core::fmt::Debug::fmt(self, f)` on all five, called with no adaptor:
  `Path` and `OsStr` implement `Debug` directly, and `PathBuf`'s own `Debug`
  impl already forwards to `Path`'s through `Deref` internally, so
  `core::fmt::Debug::fmt(self, f)` is the whole body for each — verified by
  compiling a standalone check calling it on both `&Path` and `&PathBuf` and
  asserting `"\"a b\""` from each. `String` moves out of
  `records_its_own_spelling!` into its own impl, beside `&str`, because it
  needs the quoted body and the macro's other sixteen types do not.
- **Bounded summaries (`Vec<T>`, `[T]`, `BTreeSet<T>`, `BTreeMap<K, V>`; four
  impls).** `record` writes `[{len} × {Noun}]` (`BTreeMap` names both
  `K::NOUN` and `V::NOUN`), never the elements. `NOUN` is `"Vec"`, `"[T]"`,
  `"BTreeSet"`, `"BTreeMap"`.
- **Parts, rendered in turn (2-tuple, 3-tuple, `Range<T>`; three impls).**
  Each field or bound recorded through its own `record`, joined by literal
  punctuation the design specifies (`(a, b)`, `(a, b, c)`, `a..b`).
- **A decision, per family (`Option<T>`, `Result<T, E>`; two impls, each with
  an internal match).** `Option` records `None`'s literal text or the inner
  value's own `record`; `Result` records `Ok(...)`/`Err(...)` wrapping the
  inner value's own `record` through the same `Ok`/`Err` adaptor,
  `` fn record_wrapped<T: Traceable>(tag: &str, value: &T, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result ``:
  it writes the literal tag, then the wrapped value's own `record`, in three
  `?`-guarded statements, one copy per arm.
- **Default only, no override (`()`, `Command`, `ExitStatus`, `Instant`; four
  impls carrying `NOUN` alone).** `()`'s `NOUN` is `"()"` and needs no
  override, since the default already writes it. `Command`, `ExitStatus` and
  `Instant` have no value this design chooses to render — they exist only to
  clear a std leaf type the parameter census names (`stage4-probe`'s M2
  column) — so they carry `NOUN` and take the default.
- **The four `tracing` types (`span::Id`, `Metadata`, `Attributes`,
  `Record`; four impls, `NOUN` alone, default `record`).** They exist solely
  because `impl tracing::Subscriber for Capture`'s own methods
  (`validate/mod.rs:304`, `:327`) take them by reference and that signature
  cannot change; nothing chooses a richer rendering for them.

Twenty-four new impls in total, matching the plan's own count exactly: the
owner's eight (`&T`, `Option`, `Vec`, `[T]`, `Box`, `Arc`, `Path`,
`PathBuf`), the twelve more std (`&mut T`, the 2- and 3-tuples, `BTreeMap`,
`BTreeSet`, `Result`, `Range`, `()`, `OsStr`, `Command`, `ExitStatus`,
`Instant`), and the four `tracing` types. Two more sites are *edited*, not
added — the `records_its_own_spelling!` macro (loses `String`, gains
`record` on its remaining sixteen types) and the hand `&str` impl (gains
`record`) — because primitives recording their value, not merely their
name, is this amendment's own work, not a new impl the plan's count
includes.

### Claims

Ten. Five families forward or render straight-line, with no internal
decision — the dispatch/work rule's own test is whether a *function* branches,
and delegation, `Display`/`Debug` forwarding, and a fixed-shape join of
already-recorded parts are none of those, so no claim is invented for them
beyond the two that already state the general and the primitive-specific
fact about what a type records (`NounOfCarriesTheNameItsTypeRecords`,
`APrimitiveRecordsTheSpellingOfItsOwnType`, both unchanged, both about `NOUN`
not `record`). The ten below are the *new* facts: what the **default**
records, and the two families whose `record` body genuinely branches
(`Option`, `Result`), split one claim per branch as `Returned`'s own
two-outcome pair already is (`validate/mod.rs`,
`TheReturnedGuardRecordsAnOutcomeWhenItsBodyReturns`/
`TheReturnedGuardRecordsNoOutcomeWhileItsBodyUnwinds`) — plus one claim per
remaining family. Only two of the ten families' bodies branch, but check 12's
own mechanics (below) make every family need a validator that observes its
exact text regardless, and a claim is what gives that validator something to
cite; see the Decisions row.

Every trigger links the same actor — `recorded`, the public reader below,
not `Traceable::record` — marked `fn@` so it binds no subject, the same
shape the async amendment's five claims use for `implements`/`validates`
(`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"). No claim links
`Option<T>`, `Result<T, E>`, `Vec<T>` or any other generic type by name: none
of them is definable as a rustdoc target inside this crate (they are
foreign, and a generic impl is not a page rustdoc renders), so each is named
in plain backticks in the response, never a link. Verified: pasting the
trigger link into a scratch claim and running `cargo doc` with
broken-intra-doc-links denied resolves clean, and
`cargo check` afterward shows the `fn@` mark keeps `derive(Spec)`'s subject
extraction from binding anything; an unmarked link is read as a subject and
bound on `Noun`, producing `expected a type, found a trait`.

None of the five claim names beginning with `A` displaces
`lid-rs/tests/ui/fail/not_a_spec.stderr`'s pinned eight-name list ("Notes for
Phase 5's red set," item 7, above): `ACollectionRecordsABoundedSummary`,
`AReferenceOrSmartPointerForwardsItsRecording`,
`APrimitiveRecordsItsValueAsPlainText`, `AStringOrPathRecordsItsValueQuoted`
and `ATupleOrRangeRecordsEachOfItsParts` all sort, character by character,
after `AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound` (today's eighth
entry) — `"ACl"` precedes `"ACo"`, `"AP"`, `"AR"` and `"AS"` — so none enters
rustc's alphabetically-truncated top eight. Verified by compiling: all ten
claims plus a trait `record` stub were added and the `not_a_spec.rs`
trybuild fixture's own test passed with no `.stderr` mismatch, no re-bless
needed.

```rust,ignore
/// When [`recorded`](fn@crate::vocab::recorded) is called on a value whose
/// type leaves it unoverridden, it shall carry that type's own `NOUN`.
#[derive(Spec)]
pub struct RecordCarriesTheNounByDefault;

/// When [`recorded`](fn@crate::vocab::recorded) is called on `bool` or
/// `char` or one of Rust's integer or floating-point types, it shall carry
/// that value's own text unquoted.
#[derive(Spec)]
pub struct APrimitiveRecordsItsValueAsPlainText;

/// When [`recorded`](fn@crate::vocab::recorded) is called on `String` or
/// `&str` or `Path` or `PathBuf` or `OsStr`, it shall carry that value's own
/// text quoted.
#[derive(Spec)]
pub struct AStringOrPathRecordsItsValueQuoted;

/// When [`recorded`](fn@crate::vocab::recorded) is called on `&T` or
/// `&mut T` or `Box<T>` or `Arc<T>`, it shall carry the same text the
/// referenced value's own implementation carries.
#[derive(Spec)]
pub struct AReferenceOrSmartPointerForwardsItsRecording;

/// When [`recorded`](fn@crate::vocab::recorded) is called on `Vec<T>` or
/// `[T]` or `BTreeSet<T>` or `BTreeMap<K, V>`, it shall carry a bounded
/// summary of its length and element noun rather than its elements.
#[derive(Spec)]
pub struct ACollectionRecordsABoundedSummary;

/// When [`recorded`](fn@crate::vocab::recorded) is called on a 2-tuple or a
/// 3-tuple or `Range<T>`, it shall carry each of its parts recorded in
/// turn.
#[derive(Spec)]
pub struct ATupleOrRangeRecordsEachOfItsParts;

/// When [`recorded`](fn@crate::vocab::recorded) is called on an `Option<T>`
/// holding `Some`, it shall carry that value's own recorded text.
#[derive(Spec)]
pub struct OptionRecordsTheInnerValueWhenSomeIsGiven;

/// When [`recorded`](fn@crate::vocab::recorded) is called on an `Option<T>`
/// holding `None`, it shall carry the text `None`.
#[derive(Spec)]
pub struct OptionRecordsTheTextNoneWhenNoneIsGiven;

/// When [`recorded`](fn@crate::vocab::recorded) is called on a
/// `Result<T, E>` holding `Ok`, it shall carry the text `Ok` wrapping that
/// value's own recorded text.
#[derive(Spec)]
pub struct ResultRecordsTheOkValueWhenOkIsGiven;

/// When [`recorded`](fn@crate::vocab::recorded) is called on a
/// `Result<T, E>` holding `Err`, it shall carry the text `Err` wrapping that
/// value's own recorded text.
#[derive(Spec)]
pub struct ResultRecordsTheErrValueWhenErrIsGiven;
```

All ten verified together: pasted into a scratch copy of `spec.rs` beside the
five existing claims, `cargo check -q -p lid-rs --all-targets` exits 0.

### Citations: a public reader, not the module

**Containment is rejected.** Citing all ten claims on the module through a
second `lid_rs::implements_module!` invocation was measured against
`cargo-lid-rs`'s own conformance mapping and found to fail S2-op.
`cargo-lid-rs/src/conformance/mod.rs`'s `resolved_actor` strips a method
actor's capitalised owner segment (`without_method_owner`) and then
crate-roots it: `` `Traceable::record` `` (marked `fn@`) resolves to
`` `lid_rs::vocab::record` ``. No citing edge has that as its `item` — a
containment edge's item is the module path, `` `lid_rs::vocab` `` itself — so
`actor_join` reports every one of the ten claims `Unmatched`, exactly the
outcome `lid-rs/docs/intent/conformance.md:32-35` already records for
validate's four `render` claims, cited the same way. `vocab`'s conformance
count would rise from 3 to 13 and `Step::ConformCounts` refuses any per-slice
rise, so Phase 7 would refuse.

**Chosen: the `noun_of` precedent.** A public reader, carrying the
citations, the same shape `noun_of` already carries them for the two
`NOUN` claims — `#[leaf]` included, on this reader as on `noun_of`
(below, "Rule B, and `#[leaf]` anyway"):

```rust,ignore
/// The bridge between [`Traceable::record`] and a [`Display`] context: wraps
/// a value and calls its own `record` from `fmt`.
///
/// [`Display`]: core::fmt::Display
struct Recording<'a, T: ?Sized>(&'a T);

impl<T: Traceable + ?Sized> core::fmt::Display for Recording<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.record(f)
    }
}

/// What a value's own [`Traceable::record`] carries, formatted inside
/// `recorded`'s own span.
#[implements(
    spec::RecordCarriesTheNounByDefault,
    spec::APrimitiveRecordsItsValueAsPlainText,
    spec::AStringOrPathRecordsItsValueQuoted,
    spec::AReferenceOrSmartPointerForwardsItsRecording,
    spec::ACollectionRecordsABoundedSummary,
    spec::ATupleOrRangeRecordsEachOfItsParts,
    spec::OptionRecordsTheInnerValueWhenSomeIsGiven,
    spec::OptionRecordsTheTextNoneWhenNoneIsGiven,
    spec::ResultRecordsTheOkValueWhenOkIsGiven,
    spec::ResultRecordsTheErrValueWhenErrIsGiven,
)]
#[leaf]
pub fn recorded<T: Traceable + ?Sized>(value: &T) -> String {
    Recording(value).to_string()
}
```

`recorded`'s actor resolves cleanly: a free function has no owner segment for
`without_method_owner` to strip, so `` `crate::vocab::recorded` `` (marked
`fn@`) crate-roots straight to `` `lid_rs::vocab::recorded` `` — exactly the
`item` an ordinary `#[implements]` edge on a free function registers
(`module_path!()` plus the identifier, the same shape `noun_of`'s own two
claims already resolve through). `actor_join` finds it, `S2-op` is satisfied,
and `vocab`'s conformance count stays at 3.

**`Recording` is private and named, not anonymous.** A later change (R4)
re-exports it under `lid_rs::__private` for the span emission to construct
directly and hand to `tracing::field::display(...)` — **not** by calling
`recorded`, because `recorded` now carries `#[implements]` and is
span-instrumented like any other cited function; calling it from inside the
span already open for the parameter being recorded would open a second,
nested span merely to format one field, for every parameter that takes the
default. This is stated here as a constraint on R4, not built now.

**Rule B, and `#[leaf]` anyway.** `recorded` is `pub` (the claims' triggers
must resolve from the public `spec` module, so every item they name ends up
public, same as `noun_of`), which is what makes `noun_of` need `#[leaf]`.
`recorded`'s own body, `Recording(value).to_string()`, is one admitted method
call, passing F1 through F6 on its own — F3 never reads a method call's
receiver, so a call whose receiver is the very value being recorded reads no
differently to the shape pass than any other one-call forwarder. Measured,
not assumed: adding `#[leaf]` and re-reading `shape.md` left `vocab`'s Pinned
count at 1, unchanged; removing the mark again and re-reading left it at 1
again and Findings still 0 — `is_pinned`
(`cargo-lid-rs/src/shape_report/mod.rs:346`) requires `!shape.flow`, and
`recorded`'s own shape is flow, mark or no mark (`function.rs`'s reading of a
body's shape is untouched by either mark). Against today's rule B the mark is
inert, not a fix for anything it currently fires on.

It is carried anyway. `recorded` renders one value — a unit of work by the
same reading `noun_of`'s own leaf mark states — and the mark says that,
rather than deferring to what F3 happens to measure this month. It is inert
protection: if F3 is ever taught to read a method call's receiver,
`recorded`'s own receiver is the value being recorded, and rule B would then
have something to ask about a function this document already calls a leaf.
The rejected alternative — no mark, relying on the flow verdict alone — costs
nothing today and forfeits that protection for nothing; carrying the mark
costs nothing either (Pinned stays 1 either way), so there is no reason to
take the alternative (Decisions, below).

**Check 23** has nothing to warn about for these ten claims: a citation on a
real function reaches a runtime span, the same reason `noun_of`'s own two
claims raise no check-23 warning today.

**Rejected, and why:**

- **Cite `record` directly on each of the 24 impls (and the trait's own
  default), or on a private per-family helper.** Both were spiked and
  compile, and both resolve cleanly for S2-op: a method's actor, stripped of
  its owner and crate-rooted, is a real edge, not the module-containment
  failure above. Rejected anyway, for two reasons: it is 24+1 separate
  citation sites for one convention rather than one, and — measured
  separately, below under Check 12 — it buys no mutation precision either
  way, since `cargo-mutants` never names a method actor in the
  `module_path!()::ident` shape `#[implements]` registers regardless of
  citation style, while paying for a provided-default span on each of those
  24+1 sites plus one nested span per recorded parameter that takes the
  default.
- **Accept the conformance rise.** `docs/intent/conformance.md` is a gate
  artefact `Step::Conform` regenerates every Phase 7; the ratchet
  (`Step::ConformCounts`) has no path for a deliberate per-slice rise other
  than hand-seeding the file, which would be editing the gate's own record
  of itself rather than making the claims conform.

### Validation

Ten validators, one per claim, each asserting the exact recorded text — not
"non-empty" — because check 12's own mutant for every one of these bodies is
`replace .. -> core::fmt::Result with Ok(Default::default())` (`()` is
`Default`), which prints nothing and would satisfy a non-empty check just as
badly as the vocab slice's existing primitive test already refuses to accept
`assert!(!name.is_empty())` for the same reason. `recorded` itself is the
reader every assertion below calls; no second helper is needed, and none of
these assertions goes through `noun_of`, which reads `NOUN` and not
`record`.

```rust,ignore
assert_eq!(recorded(&Recorded), "a name of its own");                     // default; NOUN differs from spelling
assert_eq!(recorded(&true), "true");                                       // plain text
assert_eq!(recorded(&42u32), "42");
assert_eq!(recorded(&'x'), "x");                                           // char: Display, not Debug's "'x'"
assert_eq!(recorded(&1.0f64), "1");                                        // float: Display's "1", not Debug's "1.0"
assert_eq!(recorded(&String::from("brad")), "\"brad\"");                  // quoted
assert_eq!(recorded(&"brad"), "\"brad\"");
assert_eq!(recorded(&String::from("a\"b")), "\"a\\\"b\"");                // Debug's own escaping, embedded quote included
assert_eq!(recorded(std::path::Path::new("a b")), "\"a b\"");
assert_eq!(recorded(&std::path::PathBuf::from("a b")), "\"a b\"");
assert_eq!(recorded(std::ffi::OsStr::new("a b")), "\"a b\"");
assert_eq!(recorded(&(&42u32)), "42");                                     // forwarding
assert_eq!(recorded(&(&mut 42u32)), "42");
assert_eq!(recorded(&Box::new(42u32)), "42");
assert_eq!(recorded(&std::sync::Arc::new(42u32)), "42");
assert_eq!(recorded(&vec![String::from("a"), String::from("b")]), "[2 × String]"); // bounded summary
assert_eq!(recorded(&[String::from("a"), String::from("b")][..]), "[2 × String]");
assert_eq!(recorded(&std::collections::BTreeSet::from([String::from("a"), String::from("b")])), "[2 × String]");
assert_eq!(recorded(&std::collections::BTreeMap::from([(7u8, String::from("x")), (9u8, String::from("y"))])), "[2 × (u8, String)]");
assert_eq!(recorded(&(1u8, 2u8)), "(1, 2)");                               // parts
assert_eq!(recorded(&(1u8, 2u8, 3u8)), "(1, 2, 3)");
assert_eq!(recorded(&(1u8..3u8)), "1..3");
assert_eq!(recorded(&Some(7u8)), "7");                                     // Option
assert_eq!(recorded(&None::<u8>), "None");
assert_eq!(recorded(&(Ok(5u8) as Result<u8, u8>)), "Ok(5)");               // Result
assert_eq!(recorded(&(Err(9u8) as Result<u8, u8>)), "Err(9)");
```

`Recorded` (`vocab/mod.rs`'s own `#[cfg(test)]` module) is the default's
case, not `HandDeclared`: `Recorded`'s `NOUN` is `"a name of its own"`, a
value deliberately unlike its own identifier, so a default reading
`Self::NOUN` is distinguished from a hypothetical default reading
`stringify!(Self)` — asserting through `HandDeclared`, whose `NOUN` happens
to equal its spelling, would leave the two indistinguishable.

Nineteen of the twenty-six assertions above are unchanged since the spike
and ran green there, against the real impls (no `todo!()` in that tree).
Seven were changed or added afterward, against no built implementation: the
float case (`1.0f64`, replacing a spiked `3.5f64`), the string case with an
embedded quote, the `bool` case, and the four collection inputs
(`Vec<String>`, `[String]`, `BTreeSet<String>`, `BTreeMap<u8, String>`,
replacing spiked `u8`-element inputs). Phase 5 is these seven's first red
run, Phase 7 their first green one. Clippy and the doc build (`-D warnings`,
`-D rustdoc::broken_intra_doc_links`) both exited 0 over the spiked tree,
and a workspace-wide `cargo check` confirmed no other crate needs an edit.

### The red set

All ten claims are new (`#[derive(Spec)]` struct lines added since the last
`phase 7:` commit, `4d1aab5`). Every one is red the ordinary way, through a
`todo!()` leaf — unlike `noun_of`'s own claims, `record` is a runtime
function, not a `const`, so the spike above's E0080 concern (an associated
`const` panicking at the first real build, `vocab/lld.md`'s own
"Why there is a function in a slice made of traits") does not apply here: a
`todo!()`-bodied `record` compiles clean under `cargo check --all-targets`
and only panics when a test actually calls it.

**Every new or edited function this amendment touches is `todo!()`'d at
Phase 3, with no exception for a body that looks trivial.** Phase 3's row is
signatures, citations and `todo!()`; Phase 6 is where a leaf's body is
written, and a forwarding one-liner is still a leaf. That is: the trait's
own default `record`, the sixteen-type macro's `record`, `&str`'s edited
`record`, `String`'s new `record`, all sixteen new overriding impls'
`record` (`&T`, `&mut T`, `Box<T>`, `Arc<T>`, `Vec<T>`, `[T]`,
`BTreeSet<T>`, `BTreeMap<K, V>`, `Option<T>`, `Result<T, E>`, `(A, B)`,
`(A, B, C)`, `Range<T>`, `Path`, `PathBuf`, `OsStr`), and `recorded` itself
— every one is `let _ = f; todo!("record")` (or, for `recorded`,
`let _ = value; todo!("recorded")`), naming the parameter besides `&self` so
`-D warnings`' `unused_variables` does not fire before Phase 6 replaces the
body. The eight impls that take no override at all — `()`, `Command`,
`ExitStatus`, `Instant`, and the four `tracing` types — need no skeleton:
they carry only `NOUN` and inherit the trait's own (also `todo!()`'d)
default until Phase 6.

Between Phase 3 and Phase 6, `Recording` and `record_wrapped` are expected
dead code: `recorded`'s own `todo!()` body never constructs a `Recording`,
and `Result`'s `todo!()`'d `record` never calls `record_wrapped`, so
`dead_code` fires on both the same way an entry composition's reset-to-
`todo!()` subtree does (`a86f3e7`). No phase agent suppresses either warning
or removes the `todo!()` that causes it; both clear the moment Phase 6 wires
the real bodies through.

Phase 5's ten validators (`### Validation`) go red through `recorded`'s own
`todo!()` directly: `recorded` is the one function every assertion calls, and
it stays `todo!()`'d until Phase 6 regardless of which impl its argument's
type carries. This is the same granularity as `noun_of`'s own two claims,
which redden the same way — through `noun_of`'s own `todo!()` alone, not
through any specific impl's `NOUN`. With no lower layer to descend into
(below, "Per-phase sequence," Phase 4), the mutation gate — not the red
run — is what proves each family's own body once Phase 6 replaces it.

### Shape classification of the new items

`vocab` is `deny`-level with a Findings count of 0
(`lid-rs/docs/intent/shape.md`). `lid-rs-shape/src/lib.rs`'s `Shape` struct
(`:36-40`) keys a finding by `file` and `function` alone — the bare
identifier as written, e.g. `` `record` `` — with no owner field; a
function's *owner* (an impl block's self type as written, or a trait's name
for a bodied trait method, `function.rs:106-122`) exists in the separate
`Signature` reading `cargo-lid-rs`'s conformance pass uses, not in the one
`Shape`'s own findings are keyed by. So every occurrence below keys
identically as `` (vocab/mod.rs, record) `` to the shape pass, and the table
groups occurrences by their written body rather than by an owner the tool
itself does not carry into a finding.

Confirmed by adding every impl and re-reading `shape.public` in a scratch
test: `functions_of` (`function.rs:78-122`) reaches all nineteen `record`
bodies through two branches, both landing on `false`. Eighteen are `impl`
block methods, whose `Item::Impl` branch reads `method.vis` as written —
never `pub` inside a trait impl, since Rust's grammar refuses that keyword
there. The one remaining occurrence, the trait's own default `record`,
comes through the separate `Item::Trait` branch, which does not read a
visibility at all: it passes `syn::Visibility::Inherited` outright for
every trait method (`function.rs:115`), default or not. **`shape.public` is
`false` for all nineteen**, before rule B's other two terms are even asked.
Rule B therefore cannot fire on any `record` body (the other eight new
impls carry only `NOUN`, no `fn` of their own, so shape has nothing new to
classify there).

| Occurrence (as written) | Role | Verdict, F-rule, findings |
|---|---|---|
| The trait's own default `record` | Provided method, writes `Self::NOUN` | Leaf, fails F6 (`write!`); `dispatch_arity` 0; no finding |
| `String`, `&str`, `Path`, `PathBuf`, `OsStr` — five occurrences | Quoted text via `core::fmt::Debug::fmt(self, f)` | **Flow** — a plain `Expr::Call`, not a method call, passes F1 through F6 (no macro, no literal, one call); `denied_parameters`/`denied_ok_type` (rule V) read the receiver's type as the literal token `Self`, never a concrete name, and the return as `core::fmt::Result` (no `Result<..>` text), so rule V finds nothing either |
| `&T`, `&mut T`, `Box<T>`, `Arc<T>` — four occurrences | Forwarding via `(**self).record(f)` | **Flow** — one method call, admitted argument (`f`), same rule V reasoning as above; zero findings |
| `Vec<T>`, `[T]`, `BTreeSet<T>`, `BTreeMap<K, V>` — four occurrences | Bounded summary via one `write!` | Leaf, fails F6; `dispatch_arity` 0 (no decision structure); no finding |
| `(A, B)`, `(A, B, C)`, `Range<T>` — three occurrences | Parts joined by several `?`-guarded `write!`/method-call statements | Leaf, fails F6; every statement is individually an admitted call form (F1 passes in full), so the only failing rule is F6; `dispatch_arity` 0; no finding |
| `Option<T>`, `Result<T, E>` — two occurrences | One inline `match`; `Option`'s two arms are each a single call, `Result`'s two arms each call the private `record_wrapped` adaptor with a literal tag argument | Leaf either way, but not for the same rule: `Option`'s `None` arm fails F6 (its own `write!`); `Result`'s arms fail F3 instead (the literal tag argument to `record_wrapped`, not a macro) — not F2, every arm *is* a single call; `dispatch_arity` 2; below `dispatch_arms = 3`, so rule A does not fire either |

That is nineteen `record`-family occurrences (1 + 5 + 4 + 4 + 3 + 2), all
private-owner methods or the trait's own default. Three more functions this
amendment adds sit outside that family and were classified the same way,
measured, not assumed, against the built implementation:

| Item | Role | Verdict, findings |
|---|---|---|
| `record_wrapped` | Private helper: writes the literal tag, then the wrapped value's own `record`, in three `?`-guarded statements | Leaf, fails F6, `dispatch_arity` 0; private (`shape.public` false), so rule B has nothing to ask regardless |
| `Recording`'s own `Display::fmt` | Private bridge type's `fmt`: one method call, `self.0.record(f)` | Flow — same one-call shape as the forwarding impls; private, so moot for rule B either way |
| `recorded` | Public reader: one method call, `Recording(value).to_string()` | **Flow**, measured — carries `#[leaf]` anyway (below, "Rule B, and `#[leaf]` anyway") |

Net effect on `lid-rs/docs/intent/shape.md`'s `vocab` row: Findings stays 0
(confirmed by rerunning `cargo lid-rs shape` over the built implementation
in a throwaway worktree), Pinned stays 1 (`noun_of`'s own mark, unchanged —
measured with and without `#[leaf]` on `recorded`: `is_pinned` requires
`!shape.flow`, and `recorded`'s own shape is flow either way, so its own mark
is inert against Pinned regardless of whether it is carried; see "Rule B, and
`#[leaf]` anyway" above).

### Check 12

Twenty-five viable mutants in `vocab/mod.rs`, measured against the
**built** implementation (not `todo!()`) with `cargo mutants --list` scoped
to the file, in the throwaway end-to-end spike
(`lld/vocab--recording--spike`, off `lld/vocab--recording` at `f2206f0`):
two are `noun_of`'s own pre-existing pair (`""`, `"xyzzy"`), unaffected;
twenty-three are new. Nineteen are the whole-body replacement
`Ok(Default::default())` (`()` is `Default`) on the `record` family the
Shape table above lists — one on the trait's own default, one per
overriding impl (`String`, `&str`, `Path`, `PathBuf`, `OsStr`, `&T`,
`&mut T`, `Box<T>`, `Arc<T>`, `Vec<T>`, `[T]`, `BTreeSet<T>`,
`BTreeMap<K, V>`, `(A, B)`, `(A, B, C)`, `Range<T>`, `Option<T>`,
`Result<T, E>`) — plus one on `record_wrapped`, the same replacement.
`Recording`'s own `Display::fmt` gets one `Ok(Default::default())` mutant
of its own. `recorded` gets two, both whole-body replacements of its
`String` return: `String::new()` and `"xyzzy".into()`. The macro's sixteen
non-string primitives contribute **no** mutants at all: `cargo-mutants`
reads source before macro expansion, so a `macro_rules!` invocation is one
opaque call site to it, never sixteen bodies — measured, not assumed, by
the same `--list` run showing zero entries for `bool`, `u8`..`f64`.

Every `record`-body mutant, `record_wrapped`'s own mutant, and
`Recording::fmt`'s own mutant all fall back to `ModuleFallback` (`###
Citations` above: `specs_for_fn` matches `item.ends_with("::record")` or
`item.ends_with("::fmt")`, and none of these spells its own `function` as
`recorded`), so the tests that can kill any of them are the union of every
claim's validator cited anywhere in `vocab/mod.rs` — the four existing plus
these ten. `recorded`'s own two mutants alone are **Traced**: `recorded`'s
own `function` field is exactly `` `lid_rs::vocab::recorded` ``, matched by
the bare function name through the `::recorded` suffix, which `specs_for_fn`
matches directly against the ten claims cited on it. A killer is any
validator in that union whose assertion the mutant's output (`Ok(())` prints
nothing; `recorded`'s two mutants return `""` or `"xyzzy"`) would fail:

| Mutant | Killer |
|---|---|
| The trait's own default `record` | `record_carries_the_noun_by_default` — `Recorded` records `"a name of its own"`, not `""` (this mutant's own output; `"xyzzy"` is `recorded`'s mutant, below) |
| `String::record`, `&str::record` | `a_string_or_path_records_its_value_quoted` — both asserted, `"\"brad\""` each |
| `Path::record`, `PathBuf::record`, `OsStr::record` | the same validator, extended to a `Path`, a `PathBuf` and an `OsStr` value, each `"\"a b\""` |
| `&T::record`, `&mut T::record`, `Box<T>::record`, `Arc<T>::record` | `a_reference_or_smart_pointer_forwards_its_recording` — all four asserted `"42"` |
| `Vec<T>::record`, `[T]::record` | `a_collection_records_a_bounded_summary` — both asserted `"[2 × String]"` |
| `BTreeSet<T>::record`, `BTreeMap<K, V>::record` | the same validator, extended — `"[2 × String]"`, `"[2 × (u8, String)]"` |
| `(A, B)::record`, `(A, B, C)::record`, `Range<T>::record` | `a_tuple_or_range_records_each_of_its_parts` — `"(1, 2)"`, `"(1, 2, 3)"`, `"1..3"` |
| `Option<T>::record` | either `option_records_the_inner_value_when_some_is_given` or `option_records_the_text_none_when_none_is_given` — the whole-body mutant collapses both arms to `""`, so either alone kills it; both are kept because they are separate specification facts |
| `Result<T, E>::record`, `record_wrapped` | either `result_records_the_ok_value_when_ok_is_given` or `result_records_the_err_value_when_err_is_given` — both arms of `Result::record` call `record_wrapped`, so either validator kills both mutants |
| `Recording`'s own `Display::fmt` | any of the ten new validators — every one of them reaches its assertion through `recorded`, which reaches it through this one `fmt` |
| `recorded` itself (both mutants) | any of the ten new validators — neither `""` nor `"xyzzy"` matches any asserted text |

All twenty-three have a named killer; none is left unaccounted. **Measured,
not estimated:** running `cargo mutants` scoped to this file, filtered to
the fourteen validator names the `ModuleFallback` mapping selects, reported
`25 mutants tested in 63s: 25 caught`, zero missed and zero unviable, timed
with the wall clock around the same invocation. `noun_of`'s own two
mutants were caught in the same run, confirmed unaffected by this
amendment.

Two counts, two methods. The spike's 25 is `cargo mutants --list` scoped to
the whole file, including `noun_of`'s own untouched pair. The real gate's
check 12 scopes mutants to the diff against `main` ("Gate mutation scope
anchored to main"), and this amendment changes nothing about `noun_of`'s own
two mutants, so they sit outside that diff: the gate itself is expected to
list 23, not 25, when this amendment lands, with the same 23 killers named
above.

### Per-phase sequence

**1** (this amendment).

**2** (`lid-rs/src/vocab/spec.rs`): add the ten claims above, after the
existing five. No existing claim's doc comment changes. The module doc
comment's own "The five claims" (`:8-9`) and "slice 20's (Deferred 1)"
(`:69-70`) both become stale the moment these ten land; Phase 2 corrects
them in the same commit, since it is the phase that owns this file.

**3** (`lid-rs/src/vocab/mod.rs`): add `record` and `RECORDED` to the trait,
`todo!()`'d per `### The red set`; add the private `Recording` bridge type
and its `Display` impl, and the private `record_wrapped` helper, both
`todo!()`'d like every other new function this phase adds — "The red set"
above applies to all of them alike, trivial-looking bodies included; add
`pub fn recorded`, `todo!()`'d, carrying the ten claims and `#[leaf]`
(below, "Rule B, and `#[leaf]` anyway"); add all sixteen new
overriding impls with `record` bodies `todo!()`'d (`&T`, `&mut T`, `Box<T>`,
`Arc<T>`, `Vec<T>`, `[T]`, `BTreeSet<T>`, `BTreeMap<K, V>`, `Option<T>`,
`Result<T, E>`, `(A, B)`, `(A, B, C)`, `Range<T>`, `Path`, `PathBuf`,
`OsStr`) and `NOUN`-only where the design takes the default (`()`,
`Command`, `ExitStatus`, `Instant`, the four `tracing` types); edit
`records_its_own_spelling!` to add a `todo!()`'d `record`; move `String`
out of the macro into its own `todo!()`'d impl beside `&str`, whose own
`record` is also `todo!()`'d. Rewrite the trait's own doc comment (exact
text, `### Landing obligations` below). A plain `cargo check` over all
targets passes: nothing calls `.record()` or `recorded()` anywhere yet
except the ten new validators (not written until Phase 5).

**4**: none. Every new function's callees are either siblings this same
phase adds (other `Traceable::record` impls, `record_wrapped`, `Recording`)
or external `core`/`std` formatting calls, so there is no lower layer of
this slice's own to descend into, whether the function's own shape reads
leaf (the trait default, the bounded summaries, the parts joins,
`record_wrapped`, `Option`'s and `Result`'s match arms) or flow (the quoted-
text impls, the forwarding impls, `Recording::fmt`, `recorded` itself). The
Phase 4 stop refuses an empty commit.

**5** (`lid-rs/src/vocab/mod.rs`'s `#[cfg(test)]` module): add the ten
validators, each asserting one family (widened to every type the claim's
trigger names, per `### Validation`, including the `char` and `f64` cases).
Confirm red: every one panics through `recorded`'s own `todo!()`, per "The
red set" above. Rename the test module's const declared at `mod.rs:171`
today (`const RECORDED: &str = "a name of its own";`) to `SPELLING_DIFFERS`,
discharging the homonym with `Traceable::RECORDED`.

**6**: implement every `todo!()` body to what `### Design` specifies.

**7**: the gate. `cargo lid-rs shape` is re-read, expecting `vocab`'s row
unchanged at Findings 0, Pinned 1 (`### Shape classification of the new
items`). `cargo lid-rs mutants` is expected to report the twenty-three new
mutants of `### Check 12`, all caught; `noun_of`'s own two are outside the
diff against main and are not listed.
`cargo lid-rs conform` is expected to leave `vocab`'s conformance count
unchanged at 3: all ten claims are actor-only, resolved through `recorded`
(`### Citations`), and none binds a subject, so S2-noun has nothing to check
either.

### Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| The recording surface is a provided method plus a provided const | `fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result` defaulting to `Self::NOUN`; `const RECORDED: bool = true` | A required method (Open 1's own framing); `-> String`; a `tracing_core::field::Value` return | A required method breaks the seventy-six existing `derive(Traceable)` sites and this slice's own three test-local/fixture hand impls in one commit, forcing `noun_assertion` into the same landing. `-> String` allocates on every enabled span, for every recorded parameter. `tracing_core::field::Value` is sealed outside `tracing_core` and would put `tracing` in the trait's own signature, which the plan and Open 1 both rule out |
| The ten claims cite a public reader, `recorded`, not `Traceable::record` on each impl or through module containment | `pub fn recorded<T: Traceable + ?Sized>(value: &T) -> String`, carrying all ten `#[implements]` and `#[leaf]`, following the `noun_of` precedent for both the citation and the mark | Direct `#[implements]` on each impl's `record`; a second `lid_rs::implements_module!` invocation citing the module by containment | Measured against `cargo-lid-rs/src/conformance/mod.rs`: a containment edge's item is the module path, which no claim's method-stripped, crate-rooted actor ever equals, so all ten fail S2-op and `vocab`'s conformance count would rise from 3 to 13, refusing Phase 7 (`Step::ConformCounts`). A direct per-impl citation resolves S2-op cleanly, but it is 24+1 separate citation sites for one convention, and — measured separately — buys check 12 no precision either way, since `cargo-mutants`' own `function_name` for a method never matches the `module_path!()::ident` shape `#[implements]` registers regardless of citation style, while paying for a provided-default span on each of those 24+1 sites. A free function's actor has no owner segment to strip and resolves directly, and its own span is the *only* one opened, matching `noun_of`'s existing precedent exactly |
| `recorded` carries `#[leaf]` although its own shape measures as flow | `#[leaf]` on `recorded`, matching `noun_of`'s own mark | No mark, relying on the flow verdict alone | Measured: `is_pinned` requires `!shape.flow`, and `recorded`'s own shape is flow with or without the mark (`function.rs`'s reading is untouched by either), so the mark is inert against today's rule B — Findings stays 0 and Pinned stays 1 either way. Carried anyway because the measurement is a fact about F3, not about `recorded`: F3 never reads a method call's receiver, so a function whose whole body is one call on the value it renders reads as flow no matter how much work that call does. `recorded` renders one value — a unit of work by the same reading `noun_of`'s own leaf mark states — and the mark protects rule B if F3 is ever taught to read a receiver, at zero cost today |
| `String` moves out of `records_its_own_spelling!`; `&str` keeps its own hand impl | Two separate one-off impls, both quoting via `Debug` | Keep `String` in the macro with a second, quoting variant of the macro; give the macro a per-invocation formatting flag | The macro's whole value is "seventeen impls as one statement of one decision" (`vocab/mod.rs`'s own comment) for types that share **the same** convention; splitting it by a formatting flag reintroduces exactly the "seventeen chances to disagree" the macro exists to avoid, for a distinction (quoted vs not) that already has a natural home beside `&str`'s own hand impl |
| Only two of the ten families' `record` bodies branch (`Option`, `Result`); whether the other eight, straight-line families still get a claim each | Every family gets a claim, branching or not | Claim only the two branching families, per the dispatch/work rule's own text | Measured, not assumed: `plan_for_mutant`'s file-level fallback means an unclaimed family's mutant is checked only against whichever *other* claims happen to be cited in the same file — none of which exercises that family — so it would survive uncaught and fail the gate. The dispatch/work rule governs when a *function* needs a claim for making a decision; it does not exempt a straight-line function from needing *some* validator once check 12's own mechanics are read, and a validator needs a claim to be admitted at all (check 14) |
| No claim links `Option<T>`, `Result<T, E>`, `Vec<T>`, or any other generic type by name | Plain backticks in every response and in the trigger's own narrowing clause | Link one instantiation, e.g. `Option<u8>` | None of these types is defined in this crate or re-exported from it, so no intra-doc path resolves to them; `rustdoc::broken_intra_doc_links` is denied crate-wide (`lib.rs:3`) and would refuse the doc build the first time any of these claims compiled into the crate's own docs |
| `Command`, `ExitStatus`, `Instant`, `()`, and the four `tracing` types take the default recording | No override, `NOUN` only (`()` needs neither) | Design a rendering for each | The plan adds these purely to clear a std-leaf-type obligation the parameter census names (`M2` column); none of them has a design-specified rendering in Q18's bundle, and inventing one now would be a decision this document has no evidence for. Named so a later change meets it as a known gap, not a surprise |
| The collection validation inputs use `String` elements, not `u8` | `Vec<String>`, `[String]`, `BTreeSet<String>`, `BTreeMap<u8, String>`, each with two distinct elements | `u8` elements | `core::any::type_name::<u8>()` equals `u8::NOUN` ("u8"), so a body reading the type name instead of `NOUN` would still pass; a length equal to an element's own value is separately ambiguous between the two |

### Not in this change

- **Nothing calls `record` or `recorded` in production.** R4 wires `record`
  into the span emission through the re-exported `Recording` bridge; this
  change is the surface alone.
- **The compile-time `Traceable` bound on every parameter.** Also R4 —
  today's `#[implements]` still accepts an unbound parameter.
- **`#[trace(redact)]`, `#[trace(skip)]`, field selection.** `noun_assertion`'s
  derive, not this slice's.
- **The counted `#[lid(untraced)]` mark and its ratchet.** R3/R4.
- **The typed-error bound.** R5. (`lid.outcome`'s value has landed:
  `lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
  value)".) Built, 2026-09-28: `lid-rs-macros/src/lld.md`, "Amendment
  2026-09-28 (the error bound)".
- **Check 25 and trace persistence.** K1/K2, unrelated to recording; they
  need span presence and a file, not a value.
- **The `wrappers` list in `Cargo.toml`'s `[workspace.metadata.lid_rs.shape]`**
  (rule V's own unwrap list, used for a *different* purpose — denying a flow
  function's signature, not choosing what `Traceable::record` prints).
  Unaffected: none of this amendment's items is a flow function whose
  signature rule V examines with a denied name (`### Shape classification of
  the new items` above), so there is no new finding to accommodate and no
  reason to widen or narrow that list here.

### Landing obligations

- **`Traceable`'s own doc comment**, above `pub trait Traceable` in
  `vocab/mod.rs`, loses its "Its recording surface is one associated const
  today... adding a required method... is the constrained-first choice"
  paragraph. Phase 3 replaces it with: "Its recording surface is `record`, a
  provided method defaulting to `Self::NOUN`, and `RECORDED`, a provided
  const. Both are additive: the 76 `derive(Traceable)` sites and the
  hand impls elsewhere in this crate need no edit. `lid-rs/src/vocab/lld.md`,
  'Amendment 2026-09-26 (recording),' states the family-by-family
  convention every non-default impl follows."
- **HLD row 17** (`lid-rs/docs/intent/hld.md:197`) — its `**Deferred:**`
  clause narrows, keeping its closing sentence. Replacement clause:
  "**Deferred:** the policy attributes `#[trace(redact)]`/`#[trace(skip)]`
  and field selection, which `noun_assertion`'s derive still has to read off
  a struct or an enum's own fields. `Traceable`'s recording surface itself —
  the provided `record` method, `RECORDED`, and the standard-library,
  collection and `tracing` impls — is delivered (`lid-rs/src/vocab/lld.md`).
  Rule V is slice 18's." A main-session `docs:` commit after Phase 7, since
  `hld.md` is outside every crate and `seat_of` refuses it before any table
  is consulted, the same reason this slice's own Deferred 4 states for
  README.
- **README §12**'s "Exists but does not yet gate" clause gains a name:
  change the sentence ending "...parameter recording not built)." to
  "...parameter recording not built); the vocab LLD's recording surface
  (`record`, `RECORDED`, and its standard-library, collection and `tracing`
  impls) exists, but nothing calls it until the parameter bound on
  `#[implements]` lands." — one sentence, one period, replacing the original
  rather than following it. Filed there, not in "Built and gating today,"
  because nothing gates on it yet. A main-session `docs:` commit after Phase
  7, for the reason HLD row 17's bullet above states.
- **Cross-slice stale text, named for the same `docs:` commit** (none of it
  this slice's own file): `validate/lld.md:119-122` and `:622-626` describe
  `Traceable` as const-only; `validate/spec.rs:122-125` states the same
  stale claim (that a recording method would be a breaking change), but it
  is prose inside a `//!` module doc, not any claim's own text, so the
  landing `docs:` commit above covers it the same as the LLD prose beside
  it — no validate Phase 8 note needed; `noun_assertion/lld.md:425-427`
  carries the same stale framing.
- **`Cargo.toml`'s `tracing` dependency comment** is unaffected: `record`'s
  signature already avoids naming `tracing`, so nothing about this change
  touches why `tracing-attributes` stays off.

### Deferred

1. **Whether a struct's derived `NOUN` is the identifier or the full path**
   (this document's own Open 2, unchanged — `noun_assertion`'s call, not
   this amendment's).
2. **A richer rendering for `Command`, `ExitStatus`, `Instant`, and the four
   `tracing` types.** Cause: no design exists for one yet (`### Decisions`
   above); named so a later change meets it as a known gap.
3. **A completion flag distinguishing a genuinely bounded collection summary
   from one whose `len()` changed mid-format.** Not a concern measured
   today — `record` takes `&self`, so nothing can mutate the collection
   between reading its length and recording it — named only because a
   reader of "bounded summary" might otherwise wonder.

## Amendment 2026-09-26 (recorded forwarding)

A defect in the recording amendment above. `RECORDED`'s own doc comment
describes it as the switch a skipped field turns off, once `#[trace(skip)]`
is read by `derive(Traceable)` — but every impl in this slice with a type
parameter, thirteen of them, left `RECORDED` on the provided default, `true`,
whatever its parameter's own `RECORDED` says. `record` already routes a part
through one of three paths for every one of the thirteen: a reference or
smart pointer forwards the pointee's own `record`; a collection writes the
element's `NOUN`; a tuple, `Range` or `Result` writes each part through that
part's own `record`. So a skipped type standing behind any of these — not
only a bare reference — is still recorded through whichever path its family
takes, contradicting owner decision Q14 ("skip records nothing: the field is
absent, not a marker") and Q18 ("skip sets a provided const `RECORDED: bool`
to `false`, and the field is left absent"). This amendment closes the gap for
all thirteen: every impl in this slice with a type parameter now forwards
`RECORDED` — one parameter's own answer for the nine with exactly one, the
logical AND of every parameter's own answer for the four with two or more —
and a new public reader, `is_recorded`, gives the resulting three facts a
Phase 5 red the same way `noun_of` gives `NOUN`'s facts one. `record` itself
is unchanged throughout: this is a defect in `RECORDED` alone.

### Facts, verified 2026-09-26

Every answer below is read directly from the built tree, or measured with
`cargo mutants --list --json` and `cargo mutants` over the standalone crate
described below, or follows from `cargo-lid-rs shape`'s own mechanics for
`is_recorded`.

| Question | Answer |
|---|---|
| Which impls in this slice have a type parameter? | `grep -n 'impl<' lid-rs/src/vocab/mod.rs` finds thirteen `Traceable` impls: `&T`, `&mut T`, `Box<T>`, `Arc<T>`, `Vec<T>`, `[T]`, `BTreeSet<T>`, `BTreeMap<K, V>`, `(A, B)`, `(A, B, C)`, `Range<T>`, `Option<T>`, `Result<T, E>`. A fourteenth match, `Recording`'s own `Display` impl, is not a `Traceable` impl and is excluded |
| Does every one of the thirteen already write a skipped part somewhere, today? | Yes. `&T`, `&mut T`, `Box<T>` and `Arc<T>` each forward through their own `record`; `Range<T>` records its `start` and `end` each through their own `record`; `Option<T>`'s `Some` arm records the held value through its own `record`; `(A, B)` and `(A, B, C)` record each part through its own `record`; `Result<T, E>`'s two arms both record the held value through its own `record`, via the private `record_wrapped`. `Vec<T>`, `[T]`, `BTreeSet<T>` and `BTreeMap<K, V>` write `T::NOUN` (or `K::NOUN`/`V::NOUN`) directly rather than a part's `record`, but a skipped type's own noun is exactly what a bounded summary would still print |
| Does `Skipped` need any bound beyond `Traceable`? | Yes: `Ord` (hence `Eq`, `PartialEq`, `PartialOrd`), so a value of it can stand as a `BTreeSet` element and a `BTreeMap` key; nothing else about it changes, and the derive adds no `fn` for the shape pass to see |
| Do any of the three new claim names displace `not_a_spec.stderr`'s pinned eight-name list? | No, checked by reading the fixture's full pinned list (`ABareLinkTargetsItsBacktickedTextLessItsMarks` through `AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound`, all `AB…`/`AC…`): all three new names' second character (`O` in `AOneParameterType…`, `T` in `ATypeThatKeeps…` and `ATypeWithTwoOrMore…`) sorts after every pinned entry's, so none enters the truncated top eight. This is a weaker check than the recording amendment's own ten claims got: those were verified by actually compiling the fixture and confirming no `.stderr` mismatch (recording amendment, above); this amendment does not touch `mod.rs`, so nothing here can be compiled against the real fixture, and the sort comparison is what stands in for it |
| Does check 12 gain a mutant from any of the thirteen `RECORDED` overrides? | Some of them. The nine one-parameter overrides (a bare `T::RECORDED`, no operator) produce none — measured with `cargo mutants --list --json` over the standalone crate below, zero entries for any of their nine lines. The four two-or-more-parameter overrides' `&&` conjunctions do: five mutants in total (`(A, B, C)`'s two operators mutated separately), every one carrying no `function` in the tool's own JSON output — untraced by construction (`cargo-lid-rs/src/mapping.rs:31-33`: "a mutant with no function — the engine lists a `const` initialiser's arithmetic that way — is untraced by construction"). `is_recorded`'s own two mutants are unaffected and stay Traced. Check 12, below, has the full count and killers |
| Does the design compile, pass its own tests, and hold up under mutation testing, built standalone? | Yes. The thirteen impls, `is_recorded`, `Skipped`, a hand-declared type with no override, and all three validators below were built as a standalone crate under the session scratchpad (`spike_check/proj`), independent of this repository — it shares no dependency on `lid-rs` and is not tied to any commit of this repo. `cargo clippy --all-targets -- -D warnings` exits 0; all three tests pass; `cargo mutants --list --json` reports twenty-two mutants, of which five carry no `function` (the `&&` conjunctions above); `cargo mutants` (the full run, not `--list`) reports "22 mutants tested … 15 missed, 7 caught" — the seven caught are `is_recorded`'s own two plus all five `&&` mutants, confirmed by reading `mutants.out/caught.txt`; the fifteen missed are every `record`-body mutant, which this narrow crate carries no `recorded` reader or validators for — that half is the recording amendment's own and is already proven by its own Check 12 |

### Design

Every impl in this slice with a type parameter forwards `RECORDED`, not only
the four references and smart pointers, and not only `Option<T>`. `record` is
unchanged throughout — every body from the recording amendment above stays
exactly as written; only `RECORDED`'s own initializer changes, on all
thirteen impls that have one to forward.

**One parameter, forwarding the parameter's own answer (nine impls).** `&T`,
`&mut T`, `Box<T>` and `Arc<T>` each gain one line beside their existing
`NOUN` forward:

```rust,ignore
impl<T: Traceable + ?Sized> Traceable for &T {
    const NOUN: &'static str = T::NOUN;
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        (**self).record(f)
    }
}
```

identically for `&mut T`, `Box<T>` and `Arc<T>`. `Vec<T>`, `[T]`,
`BTreeSet<T>` and `Range<T>` gain the same line beside their existing
bodies, `const RECORDED: bool = T::RECORDED;`; so does `Option<T>`, beside
its `record` match. `RECORDED` is a per-type constant, never per-value, so
`Option<T>`'s answer is the same whether the match arm taken at runtime is
`Some` or `None`, and a collection's answer is the same regardless of how
many elements it holds — one line settles each.

**Two or more parameters, forwarding the conjunction of every parameter's
own answer (four impls).** `(A, B)`, `(A, B, C)`, `BTreeMap<K, V>` and
`Result<T, E>` each gain a `RECORDED` line that is the logical AND of every
one of their parameters' own:

```rust,ignore
impl<A: Traceable, B: Traceable> Traceable for (A, B) {
    const NOUN: &'static str = "(A, B)";
    const RECORDED: bool = A::RECORDED && B::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(")?;
        self.0.record(f)?;
        write!(f, ", ")?;
        self.1.record(f)?;
        write!(f, ")")
    }
}
```

identically in shape for `(A, B, C)` (`A::RECORDED && B::RECORDED && C::RECORDED`), `BTreeMap<K, V>` (`K::RECORDED && V::RECORDED`), and `Result<T, E>` (`T::RECORDED && E::RECORDED`). A skipped part anywhere in the tuple, the map's key or value, or either side of the result, makes the whole `RECORDED` `false` — the same answer a skipped part standing behind a plain reference already gets.

The reader, beside `recorded`, unchanged in body:

```rust,ignore
#[implements(
    spec::ATypeThatKeepsTheDefaultIsRecorded,
    spec::AOneParameterTypeForwardsWhetherItIsRecorded,
    spec::ATypeWithTwoOrMoreParametersIsRecordedExactlyWhenEveryParameterIs,
)]
#[leaf]
pub fn is_recorded<T: Traceable + ?Sized>(value: &T) -> bool {
    let _ = value;
    T::RECORDED
}
```

`is_recorded` reads as "is this value recorded," which is exactly the
question asked of every parameter at a traced boundary. It takes `value: &T`
rather than no argument at all, matching `recorded`'s own calling convention:
a validator writes `is_recorded(&x)` the same way it writes `recorded(&x)`,
with no turbofish, even though `RECORDED` is a fact about `T` alone and the
value itself is never read.

### Claims

Three, not thirteen. A claim per impl would restate the identical fact once
per family with nothing family-specific to add, unlike `recorded`'s own ten
claims (recording amendment, above), whose families genuinely render
differently. `RECORDED`'s own provided default (`true`, unless overridden)
was left uncited by the recording amendment the same way `record`'s own
provided default was — until something read it. `record`'s default is read,
and claimed, by `recorded` (`RecordCarriesTheNounByDefault`, recording
amendment, above); `is_recorded` now reads `RECORDED`'s default the same
way, so the same precedent gives it a claim too. The three facts, split by
parameter count as well as by default-vs-overridden, so that all three admit
disjoint inputs under the "called on X" convention:

```rust,ignore
/// When [`is_recorded`](fn@crate::vocab::is_recorded) is called on a value
/// whose type leaves `RECORDED` unoverridden, it shall carry `true`.
#[derive(Spec)]
pub struct ATypeThatKeepsTheDefaultIsRecorded;

/// When [`is_recorded`](fn@crate::vocab::is_recorded) is called on a
/// standard-library type with exactly one type parameter, it shall carry
/// the parameter type's own `RECORDED`.
#[derive(Spec)]
pub struct AOneParameterTypeForwardsWhetherItIsRecorded;

/// When [`is_recorded`](fn@crate::vocab::is_recorded) is called on a
/// standard-library type with two or more type parameters, it shall carry
/// `true` exactly when every parameter type's own `RECORDED` is `true`.
#[derive(Spec)]
pub struct ATypeWithTwoOrMoreParametersIsRecordedExactlyWhenEveryParameterIs;
```

Disjoint by construction: after this amendment, every standard-library type
with a type parameter overrides `RECORDED`, so none of the thirteen is ever
left on the default the first claim describes. "Standard-library type" is in
the second and third triggers for the same reason: without it, a consumer's
own hand-written generic impl, left on the default, would falsify either
claim, since nothing requires a consumer's own type to forward anything.

Not split further by arm: `RECORDED` is a single compile-time fact about the
type, never a runtime one about which variant is held, so a body that
branched on `Option`'s `Some`/`None` or `Result`'s `Ok`/`Err` to answer it
would be answering a question `RECORDED` does not ask. The actor is
`fn@is_recorded` on all three, binding no subject, the same shape `noun_of`'s
and `recorded`'s own claims use.

### Citations

`is_recorded`, not `RECORDED` cited on each of the thirteen impls and not
module containment. The true reason a per-impl citation is not even an
option: `#[implements]` parses only `ItemFn`, `ItemStruct` and `ItemEnum`
(`lid-rs-macros/src/expand.rs:210-218`), and every one of these thirteen
overrides is an associated const, never a method, so there is no method to
cite the way `recorded`'s own ten claims cite one: `RECORDED` is data on
every impl and never a function body. The only two citable things are
therefore a function or the module. A containment edge's item is the module
path, which neither claim's actor — a free function, crate-rooted with no
owner segment to strip — ever equals, so `implements_module!` would fail
S2-op the same way it would for `recorded`'s own ten claims (recording
amendment, `### Citations`, above). `is_recorded` resolves directly, matching
`noun_of`'s and `recorded`'s own precedent.

**What guards the thirteen forwarding consts.** Two different guards for two
different shapes, measured rather than assumed (Facts, above). The nine
one-parameter overrides (a bare `T::RECORDED`, no operator) have nothing for
check 12 to mutate, so the ordinary Phase 5/7 validator is their only guard:
`AOneParameterTypeForwardsWhetherItIsRecorded`'s own validator asserts the
exact boolean back for each, with a skipped case and a recorded case per
family. The four two-or-more-parameter overrides' `&&` conjunctions do carry
a mutant apiece — `(A, B, C)`'s two operators mutated separately, five in
total — and every one is untraced (no `function` in the tool's own output,
`cargo-lid-rs/src/mapping.rs:31-33`), so it falls to `ModuleFallback` over
every validator cited anywhere in `vocab/mod.rs`;
`ATypeWithTwoOrMoreParametersIsRecordedExactlyWhenEveryParameterIs`'s own
per-position assertions already kill all five, confirmed directly by running
the mutation test (Check 12, below) — no additional assertion is needed.

**Constraint on the later parameter-recording change.** That change reads
`<T as Traceable>::RECORDED` directly in the code it emits, and must not
call `is_recorded` to do it. `is_recorded` carries `#[implements]`, so a call
to it opens a tracing span, the same reason `recorded` itself is never
called from the span emission (recording amendment, `### Citations`, above):
asking whether a parameter is worth recording at all must not itself open a
span merely to answer that question, for every parameter, on every call.
`is_recorded` exists for Phase 5's validators, not for the emission.

### Validation

**The default case,** validating `ATypeThatKeepsTheDefaultIsRecorded`: a
primitive, an owned string, and a test-local type that overrides only
`NOUN`:

```rust,ignore
assert!(is_recorded(&0u32));
assert!(is_recorded(&String::new()));
assert!(is_recorded(&Recorded));
```

`Recorded` (`vocab/mod.rs`'s own `#[cfg(test)]` module, already declared for
`record_carries_the_noun_by_default`) is reused rather than declaring a
second no-override type: it already overrides `NOUN` alone and leaves
`RECORDED` on the default, which is exactly this claim's case.

A hand-declared skipped type, the same convention `Recorded` and
`HandDeclared` already use in this module's own test list, now also ordered
so a value of it can stand as a `BTreeSet` element and a `BTreeMap` key:

```rust,ignore
/// A type whose own `RECORDED` is `false`, standing in for what
/// `#[trace(skip)]` will produce once `derive(Traceable)` reads it.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Skipped;

impl Traceable for Skipped {
    const NOUN: &'static str = "Skipped";
    const RECORDED: bool = false;
}
```

**The nine one-parameter families, each with `Skipped` and with a recorded
type,** validating `AOneParameterTypeForwardsWhetherItIsRecorded`:

```rust,ignore
assert!(!is_recorded(&(&Skipped)));                 // forwarding
assert!(is_recorded(&(&42u32)));
assert!(!is_recorded(&(&mut Skipped)));
assert!(is_recorded(&(&mut 42u32)));
assert!(!is_recorded(&Box::new(Skipped)));
assert!(is_recorded(&Box::new(42u32)));
assert!(!is_recorded(&std::sync::Arc::new(Skipped)));
assert!(is_recorded(&std::sync::Arc::new(42u32)));
assert!(!is_recorded(&vec![Skipped]));              // bounded summaries
assert!(is_recorded(&vec![42u32]));
assert!(!is_recorded(&[Skipped][..]));
assert!(is_recorded(&[42u32][..]));
assert!(!is_recorded(&std::collections::BTreeSet::from([Skipped])));
assert!(is_recorded(&std::collections::BTreeSet::from([42u32])));
assert!(!is_recorded(&(Skipped..Skipped)));         // a part
assert!(is_recorded(&(1u8..3u8)));
assert!(!is_recorded(&Some(Skipped)));              // a decision
assert!(!is_recorded(&None::<Skipped>));
assert!(is_recorded(&Some(42u8)));
```

`Some(Skipped)` and `None::<Skipped>` are both values of the one type,
`Option<Skipped>`; `RECORDED` is evaluated from the type alone, never from
the value in hand, so the two cannot diverge — no implementation could read
`Some`'s payload to decide the const, because a `const` initializer has no
value to read. Both are asserted to demonstrate that invariant directly, not
to guard against a divergence no implementation could produce.

**The four two-or-more-parameter families, with a skipped type in every
parameter position separately, plus the all-recorded case,** validating
`ATypeWithTwoOrMoreParametersIsRecordedExactlyWhenEveryParameterIs`:

```rust,ignore
assert!(!is_recorded(&(Skipped, 1u8)));
assert!(!is_recorded(&(1u8, Skipped)));
assert!(is_recorded(&(1u8, 2u8)));
assert!(!is_recorded(&(Skipped, 1u8, 2u8)));
assert!(!is_recorded(&(1u8, Skipped, 2u8)));
assert!(!is_recorded(&(1u8, 2u8, Skipped)));
assert!(is_recorded(&(1u8, 2u8, 3u8)));
assert!(!is_recorded(&Ok::<Skipped, u8>(Skipped)));
assert!(!is_recorded(&Ok::<u8, Skipped>(1)));
assert!(is_recorded(&Ok::<u8, u8>(1)));
assert!(!is_recorded(&std::collections::BTreeMap::from([(Skipped, 1u8)])));
assert!(!is_recorded(&std::collections::BTreeMap::from([(1u8, Skipped)])));
assert!(is_recorded(&std::collections::BTreeMap::from([(1u8, 2u8)])));
```

Three assertions above for the default claim, nineteen for the one-parameter
claim, thirteen for the two-or-more-parameter claim. Every position is
skipped on its own, never all at once: a body that read only the first
parameter and ignored the rest — for instance `const RECORDED: bool = A::RECORDED;` on `(A, B)`, dropping `B` — would pass the first assertion of
its family by accident and fail the second, so each family's own set of
position cases is what makes a partial read visible; no family's assertions
are satisfied by reading fewer than all of its parameters.

The one-parameter claim's validator is its overrides' only guard: check 12
has nothing to mutate in a bare `T::RECORDED` (Facts, above). The
two-or-more-parameter claim's validator does double duty: besides validating
the claim itself, its thirteen position-by-position assertions are exactly
what kills the five real `&&`-conjunction mutants check 12 does find (Check
12, below) — confirmed by running the mutation test, not assumed.

### The red set

All three claims are new. Each reddens the ordinary way, through
`is_recorded`'s own `todo!()`: a `todo!()`-bodied function compiles clean
under `cargo check --all-targets` and only panics when a validator calls it,
unlike an associated `const` skeletoned the same way, which is refused
(`### Why there is a function in a slice made of traits`, this document,
above). The thirteen new `const RECORDED` overrides are not skeletoned at
all: like every other associated `const` in this slice, they carry their
real value from Phase 3, uncited, and the three claims are cited on the
reader alone.

### Shape classification of the new item

| Item | Role | Verdict, findings |
|---|---|---|
| `is_recorded` | Public reader: `let _ = value; T::RECORDED` — a bare associated-const read, not a call | **Leaf, fails F1** — without `#[leaf]`, `shape` reports `` a leaf under F1 `` and refuses, since `vocab` is `deny`-level; with the mark, Findings returns to 0. Unlike `recorded`, whose own shape independently measures as flow (so its mark is inert protection only), `is_recorded`'s mark is what keeps this function out of rule B today; unaffected by how many or which impls override `RECORDED`, since none of them is a function the shape pass reads |

The thirteen `RECORDED` overrides add no row of their own: each is a `const`
declaration, not a `fn`, and `lid-rs-shape`'s `functions_of`
(`function.rs:78-122`) classifies functions, so an associated const carries
nothing for the shape pass to see, whether it reads one parameter or the
conjunction of three — the same reason the eight `NOUN`-only impls in the
recording amendment above added nothing either.

Net effect on `lid-rs/docs/intent/shape.md`'s `vocab` row: Findings stays 0,
Pinned rises from 1 to 2 (`is_recorded`'s own mark).

### Check 12

Seven new mutants. `is_recorded` itself contributes two, both whole-body
replacements of its `bool` return (`is_recorded -> true`, `is_recorded -> false`), Traced directly to it since `is_recorded`'s own `function` field is
its bare name. The other five are the four two-or-more-parameter overrides'
`&&` conjunctions: measured with `cargo mutants --list --json` over the
standalone crate (Facts, above), `(A, B, C)`'s two operators mutated
separately, five in total, every one carrying no `function` in the tool's
own JSON output, i.e. untraced by construction
(`cargo-lid-rs/src/mapping.rs:31-33`). The nine one-parameter overrides (a
bare `T::RECORDED`) produce none, confirmed by the same `--list` run: zero
entries for any of their nine lines.

Rust's own precedence, not source position, decides what a two-operator
conjunction's mutant computes: `&&` binds tighter than `||`, so flipping
`(A, B, C)`'s first operator (`A::RECORDED && B::RECORDED && C::RECORDED` becoming `A::RECORDED || B::RECORDED && C::RECORDED`) parses as `A || (B && C)`, and flipping its second parses as `(A && B) || C` — confirmed by
compiling and running both forms directly, and by isolating the
first-operator mutant under `cargo mutants` with only one skipped-position
case present, which caught it. Both flipped forms agree with the original
`&&`-chain only when every parameter is recorded; with exactly one
parameter skipped, either flipped form still reports `true` where the
original reports `false`, so every one of the three skipped-position cases
kills both mutants.

| Mutant | Killer |
|---|---|
| `is_recorded -> true` | `ATypeWithTwoOrMoreParametersIsRecordedExactlyWhenEveryParameterIs`'s own validator — every skipped-position case is asserted `false`, which `true` fails; `AOneParameterTypeForwardsWhetherItIsRecorded`'s own validator fails it too, on any of its skipped cases |
| `is_recorded -> false` | The same two validators, on their all-recorded cases: `is_recorded(&(1u8, 2u8, 3u8))`, `is_recorded(&Some(42u8))`, and every other recorded case above are asserted `true` |
| `BTreeMap<K, V>`'s conjunction, its one operator flipped to disjunction | `BTreeMap::from([(Skipped, 1u8)])` (`K` skipped): the conjunction is `false`; the flipped form is `true`, so the assertion fails |
| `(A, B)`'s conjunction, its one operator flipped to disjunction | `(Skipped, 1u8)` (`A` skipped): the conjunction is `false`; the flipped form is `true`, so the assertion fails |
| `(A, B, C)`'s conjunction, its first operator flipped to disjunction | `(Skipped, 1u8, 2u8)` (`A` skipped): the conjunction is `false`; the flipped form (the paragraph above) is `true`, so the assertion fails — the same reasoning kills it for `(1u8, Skipped, 2u8)` and `(1u8, 2u8, Skipped)` |
| `(A, B, C)`'s conjunction, its second operator flipped to disjunction | `(1u8, Skipped, 2u8)` (`B` skipped): the conjunction is `false`; the flipped form is `true`, so the assertion fails — the same reasoning kills it for the other two skipped-position cases |
| `Result<T, E>`'s conjunction, its one operator flipped to disjunction | `Ok::<Skipped, u8>(Skipped)` (`T` skipped): the conjunction is `false`; the flipped form is `true`, so the assertion fails |

Confirmed by running the mutation test itself, not only listing it: `cargo mutants` over the same standalone crate reports "22 mutants tested … 15
missed, 7 caught," and the seven caught are exactly these seven — read
directly from `mutants.out/caught.txt`. The fifteen missed are every
`record`-body mutant, which this narrow crate carries no `recorded` reader
or validators for; that half is the recording amendment's own and is
already proven by its own Check 12.

Check 12 runs `cargo-mutants` with `--in-diff` against the diff to `main`,
the configured scope's default (`Project::configured_scope`,
`cargo-lid-rs/src/project.rs:101-109`, wired through by `list_args`,
`cargo-lid-rs/src/mutants.rs:126-132`), so it is expected to list these
seven when this amendment lands, all caught by the killers above; the
recording amendment's own mutants sit outside that diff, unaffected.

### Per-phase sequence

**1** (this amendment).

**2** (`lid-rs/src/vocab/spec.rs`): add the three claims above, at the end of
the file. The module doc comment (`:8-10`) gets the new claim count,
eighteen, and a fourth group beside what `noun_of` answers, what `Noun`
admits and what `recorded` carries: what `is_recorded` carries for a value's
own `RECORDED`.

**3** (`lid-rs/src/vocab/mod.rs`): add `const RECORDED: bool = T::RECORDED;`
to the nine one-parameter impls (`&T`, `&mut T`, `Box<T>`, `Arc<T>`,
`Vec<T>`, `[T]`, `BTreeSet<T>`, `Range<T>`, `Option<T>`) and the conjunctive
form to the four two-or-more-parameter impls (`(A, B)`, `(A, B, C)`,
`BTreeMap<K, V>`, `Result<T, E>`), each carrying its real value immediately,
the same as every other `const` in this slice — never `todo!()`'d. Add
`is_recorded` as `let _ = value; todo!("is_recorded")`, carrying the three
claims and `#[leaf]`. `RECORDED`'s own doc comment (`mod.rs:37-43`) is
rewritten to the text below, for the correct reason: its closing clause,
about nothing in this crate reading it yet, becomes false the moment this
phase lands, because the thirteen new overrides already read their own
parameter's `T::RECORDED` (or the conjunction) to compute their value —
before `is_recorded`, still `todo!()` until Phase 6, reads anything at all.
Its "uncited" framing goes too, since `is_recorded` now carries a claim
about the default (`ATypeThatKeepsTheDefaultIsRecorded`):

```text
    /// Whether a value of this type is recorded at all: provided `true`.
    ///
    /// The switch a skipped field turns off — `#[trace(skip)]`, once
    /// `derive(Traceable)` reads it — and the one a span's emission consults to
    /// leave that field absent. Every forwarding impl's own `RECORDED`
    /// (Amendment 2026-09-26, recorded forwarding) reads this constant through
    /// its own type parameter to compute its answer, and [`is_recorded`] reads
    /// it directly, carrying the claim about what the default itself answers.
    const RECORDED: bool = true;
```

A plain `cargo check` over all targets passes: nothing calls `is_recorded`
anywhere yet except the three new validators, not written until Phase 5.

**4**: none, for the same reason the recording amendment's own Phase 4 was
empty — `is_recorded`'s only callee is `T::RECORDED`, a `const` read, not a
lower layer of this slice's own to descend into. The Phase 4 stop refuses an
empty commit.

**5** (`lid-rs/src/vocab/mod.rs`'s `#[cfg(test)]` module): add the
hand-declared `Skipped` type, with its doc comment and derives, and the
three validators above. Two of the tests-module's own doc paragraphs go
stale and are rewritten in the same commit:

`mod.rs:458-467` ("Every case that can be read at runtime is read through a
function") gains `is_recorded`:

```text
    //! **Every case that can be read at runtime is read through a function.**
    //! This slice is traits, impls, a provided `record` method and `RECORDED`
    //! const, and one associated `NOUN` const per primitive, and a claim whose
    //! only implementer is data is true from the Phase 3 skeleton onward: a case
    //! reading `<u8 as Traceable>::NOUN` directly would be green before any leaf
    //! existed, which is a validator that can never have been
    //! red. [`noun_of`](super::noun_of) reads the const `NOUN`, so a type's name
    //! is asserted through it; [`recorded`](super::recorded) reads a value's own
    //! `record`, so what a value records is asserted through it;
    //! [`is_recorded`](super::is_recorded) reads the const `RECORDED`, so
    //! whether a type is recorded at all is asserted through it — none of the
    //! three reads what either of the other two reads.
```

`mod.rs:484-491` ("Every assertion names an exact string") no longer holds
once a `bool` validator lands, and is rewritten:

```text
    //! **Every assertion names an exact value.** The mutation gate substitutes
    //! `""` for the body of anything returning `&'static str`, `String::new()`
    //! and `"xyzzy"` for the body of anything returning `String`, `true` and
    //! `false` for the body of anything returning `bool`, and `Ok(())` — which
    //! writes nothing — for a `record` body, so a case asserting only that a
    //! name, a recording, or an `is_recorded` answer was merely plausible hands
    //! it a survivor. The primitives' names are asserted one by one and the
    //! list of them is the specification; each recording claim is asserted on
    //! every type, or kind of type, its trigger names; each `is_recorded` claim
    //! is asserted with a skipped type in every parameter position separately,
    //! so a partial read cannot pass by accident.
```

Confirm red: all three panic through `is_recorded`'s own `todo!()`.

**6**: implement `is_recorded`'s body, one expression, `T::RECORDED`, behind
the `let _ = value;` line that keeps the parameter named against `-D warnings`' `unused_variables`.

**7**: the gate. `cargo lid-rs shape` is re-read, expecting `vocab`'s row
unchanged at Findings 0, Pinned risen to 2. `cargo lid-rs mutants` is
expected to report the seven new mutants of `### Check 12`, all caught.
`cargo lid-rs conform` is expected to leave `vocab`'s conformance count
unchanged at 3: all three new claims are actor-only, resolved through
`is_recorded`, and none binds a subject. Before the commit turn, the main
session runs `cargo run -q -p cargo-lid-rs -- shape` and `cargo test -q --lib --locked -- --ignored regen` with the branch's own build of
`cargo-lid-rs`, not the installed one, and leaves both results in the tree
for the phase agent's commit to include.

### Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Which impls forward `RECORDED` | Every impl in this slice with a type parameter: one parameter's own `RECORDED` for the nine with exactly one (`&T`, `&mut T`, `Box<T>`, `Arc<T>`, `Vec<T>`, `[T]`, `BTreeSet<T>`, `Range<T>`, `Option<T>`); the logical AND of every parameter's own `RECORDED` for the four with two or more (`(A, B)`, `(A, B, C)`, `BTreeMap<K, V>`, `Result<T, E>`) | Keep every aggregate — the collections, the tuples, `Range`, `Result` — at the provided default `true`; omit only the skipped part inside an aggregate, for example printing `(_, 42)` for a skipped first element | The first alternative is false, measured: a tuple, `Range` or `Result` already writes each part through that part's own `record`, the same path `&T` and `Option`'s `Some` take, and the four collections write `T::NOUN` (or `K::NOUN`/`V::NOUN`) directly — so a skipped type's own noun is written regardless, contradicting Q14's "skip records nothing (absent)." The second alternative would need a placeholder spelling no owner decision gives, and every one of these composites' `record` bodies would have to change to produce it, where the struct-level omission the trace-policies amendment gives a user is a selection on that user's own struct — std composites have no such selection to make. The trade-off is real either way and is stated rather than hidden: `Vec<Skipped>` loses its own length once the whole field is omitted, `Result<Skipped, E>` loses which arm it held, and `None::<Skipped>` is absent even though `None` itself carries nothing of `Skipped` to begin with — no `record` override can undo any of the three. This row is a PO ruling under owner decisions Q14 and Q18, not a new owner decision |
| The default gets a third claim, and all three are split by parameter count | One claim for whatever keeps `RECORDED` on the default; one for exactly one type parameter; one for two or more | Leave the default uncited, as the recording amendment left it; one claim per family, thirteen of them; split the two-or-more claim further by which family, or by which arm (`Option`'s `Some`/`None`, `Result`'s `Ok`/`Err`) | The default cannot stay uncited: `is_recorded` now reads it, and Q18 makes `true` the decided default, so a wrong default has an answer to guard against — the same reason `record`'s own default is claimed (`RecordCarriesTheNounByDefault`) rather than left as `NOUN`'s literal-only default is. A per-family claim would restate the identical fact once per family with nothing family-specific to add — unlike `recorded`'s own ten claims, whose families genuinely render differently. `RECORDED` is a single compile-time fact about the type, never a runtime one about which variant or arm is held, so a body that branched to answer it would be answering a question `RECORDED` does not ask |
| `is_recorded`, not `RECORDED` cited on each of the thirteen impls or through module containment | `pub fn is_recorded`, following `recorded`'s own precedent for both the citation and the mark | Direct `#[implements]` on each of the thirteen impls; `implements_module!` citing the module by containment | An associated const cannot carry `#[implements]` at all: the macro parses only `ItemFn`, `ItemStruct` and `ItemEnum` (`lid-rs-macros/src/expand.rs:210-218`), and every one of these thirteen overrides is a const, never a method — so a per-impl citation was never an available choice, and the real choice is between a function and the module. A containment edge's item is the module path, which neither claim's free-function actor ever equals, so `implements_module!` would fail S2-op the way `recorded`'s own ten claims would under the same alternative (recording amendment, `### Citations`, above). `is_recorded` resolves directly, matching `noun_of`'s and `recorded`'s own precedent |
| `is_recorded` carries `#[leaf]`, and the mark is load-bearing here | `#[leaf]` on `is_recorded` | No mark, relying on the shape verdict alone (as would have been sufficient for `recorded`) | Without the mark, rule B fires (`` a leaf under F1 ``) and `vocab`'s `deny`-level Findings rises to 1, refusing Phase 7. `is_recorded`'s whole body is a bare associated-const read, not a method call, so it fails F1 more completely than `recorded`'s one-call body does; unaffected by how many impls now override the const it reads |

### Not in this change

- **`is_recorded` is not called from production code.** The later
  parameter-recording change reads `<T as Traceable>::RECORDED` directly, and
  must not call this reader (`### Citations`, above).
- **`#[trace(skip)]` and `derive(Traceable)` setting `RECORDED` to `false`.**
  `noun_assertion`'s, unchanged by this amendment, which only fixes what the
  standard-library and collection impls already in this slice forward.
- **The trace-policies amendment's own field-selection constructor.** Once
  this lands, a selected field whose type carries any skipped type as a type
  parameter, at any depth, through the conjunction this amendment adds, is
  omitted the same as a directly skipped field type. That constructor is the
  other amendment's own, not built here.

### Landing obligations

None. HLD row 17 already names `RECORDED` as part of the recording surface
this slice delivers (`lid-rs/docs/intent/hld.md`, the "docs: vocab —
recording landing" commit `9de0965`); this amendment corrects a forwarding
gap inside that already-delivered surface without adding a new named item,
so the row's own text does not change.

### Deferred

None.

## Shape

| Item | Role |
|---|---|
| `lid_rs::vocab::Traceable` | The recording trait: `const NOUN: &'static str`, the type's own name, plus (Amendment 2026-09-26) two provided members — `record`, a formatter method defaulting to `Self::NOUN`, and `const RECORDED: bool`. What a span reads; what a primitive gets and a policy does not come with. |
| `lid_rs::vocab::Traceable::NOUN` | The recorded name. Data on every impl, uncited: the claims about what a primitive records are cited on `noun_of`, which reads it, so that Phase 5 has a reachable red. |
| `lid_rs::vocab::Traceable::record` (the trait's own default) | Provided method, writes `Self::NOUN`. `todo!()`'d at Phase 3, cited on `recorded` (below), not on the trait declaration. |
| `lid_rs::vocab::Traceable::RECORDED` | Data on every impl, provided `true` by default. Every impl in this slice with a type parameter overrides it (Amendment 2026-09-26, recorded forwarding): the nine one-parameter impls with `T::RECORDED`, the four two-or-more-parameter impls with the conjunction of their own; every other impl's own default is now cited too, since `is_recorded` (below) reads it the way `NOUN` is read through `noun_of`. `noun_assertion`'s derive sets it `false` under `#[trace(skip)]`, and the parameter-recording change reads the const directly, not through `is_recorded`. |
| `lid_rs::vocab::Declared` | The seal: `#[doc(hidden)]`, empty, public because a consumer's expansion must be able to name it. Implementing it is the deliberate act that makes a type eligible to be a noun. |
| `lid_rs::vocab::Noun` | `Traceable + Declared`, empty, carrying `#[diagnostic::on_unimplemented]`. What a claim may name, and the one item whose failure message is this slice's to shape. |
| `lid_rs::implements_module!` in `lid-rs/src/vocab/mod.rs` | The citation site for the three claims about the traits. `#[implements]` dispatches over a fn, a struct or an enum and nothing else (`lid-rs-macros/src/expand.rs:205-222`), so a trait declaration and a supertrait list cannot carry one; the module is cited by containment, as the registry slice's presence claim is (`lid-rs/src/registry/mod.rs:54`). The hand commit writes a bare `mod.rs`; **Phase 3 adds this invocation to it**, `mod.rs` being inside the module directory that Phase 3's row grants. |
| `lid_rs::vocab::noun_of` | Work leaf: `noun_of::<T>() -> &'static str` for `T: Traceable + ?Sized`, answering `T::NOUN` with no value in hand. The item every data-shaped claim of this slice is cited on, and the surface slice 20 reads a noun's name through. |
| `records_its_own_spelling!` | The `macro_rules!` over rule V's list, expanding one `impl Traceable` per type with `const NOUN = stringify!($ty)` and (Amendment 2026-09-26) `record` writing `core::fmt::Display::fmt(self, f)`. Sixteen impls as one statement of one decision, rather than sixteen chances to disagree: `bool`, `char`, `u8 … u128`, `usize`, `i8 … i128`, `isize`, `f32`, `f64` (`README.md:513-516`). `String` moved out into its own impl (below) once it needed the quoted `record` body the other sixteen do not share. None of them is `Declared`, which is rule V's whole point. |
| `impl Traceable for &str` | Rule V's one primitive whose spelling is not a single identifier, written out by hand with `const NOUN = "&str"` and (Amendment 2026-09-26) `record` writing `core::fmt::Debug::fmt(self, f)`, quoted. Outside the macro because `stringify!` over a reference type reproduces a token sequence and not the source spelling, and the recorded name is what a test compares exactly. |
| `impl Traceable for String` | Moved out of `records_its_own_spelling!` (Amendment 2026-09-26) into its own impl beside `&str`, for the same quoted `record` body; `NOUN` unchanged (`stringify!` still gives `"String"`). |
| `recorded` | Work function (Amendment 2026-09-26): `recorded<T: Traceable + ?Sized>(value: &T) -> String`, reading a value's own `record` through the private `Recording` bridge. The item all ten new claims are cited on, following the `noun_of` precedent for both the citation and the mark: its own body is one admitted method call and shapes as flow, not leaf, by the tool's own measure, but it carries `#[leaf]` anyway, since F3 never reads a method call's receiver and `recorded` is genuinely a unit of work ("Rule B, and `#[leaf]` anyway"). |
| `Recording` | Private bridge type (Amendment 2026-09-26): wraps a `&T` and implements `core::fmt::Display` by calling `self.0.record(f)`, one admitted method call — flow, and private, so shape has nothing to classify it under regardless. `todo!()`'d at Phase 3 like every other new function here. A later change (R4) re-exports it under `lid_rs::__private` for the span emission to use directly. |
| `record_wrapped` | Private helper (Amendment 2026-09-26): `` fn record_wrapped<T: Traceable>(tag: &str, value: &T, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result ``; writes the literal tag, then the wrapped value's own `record`, in three `?`-guarded statements — a leaf, but private, so shape has nothing to classify it under either. Shared by `Result`'s `Ok` and `Err` arms. |
| `record`, on `&T`, `&mut T`, `Box<T>`, `Arc<T>` (keyed by the shape pass as `(vocab/mod.rs, record)`, four occurrences) | Forwarding (Amendment 2026-09-26): `NOUN` forwards `T::NOUN`; `record` forwards through `(**self).record(f)`. |
| `record`, on `Path`, `PathBuf`, `OsStr` (keyed as `(vocab/mod.rs, record)`, three occurrences) | Quoted text (Amendment 2026-09-26), new impls: `core::fmt::Debug::fmt(self, f)`, same body as `String`'s and `&str`'s. |
| `record`, on `Vec<T>`, `[T]`, `BTreeSet<T>`, `BTreeMap<K, V>` (keyed as `(vocab/mod.rs, record)`, four occurrences) | Bounded summaries (Amendment 2026-09-26): `[{len} × {Noun}]`, never the elements. |
| `record`, on the 2-tuple, the 3-tuple, `Range<T>` (keyed as `(vocab/mod.rs, record)`, three occurrences) | Parts, rendered in turn (Amendment 2026-09-26): each field or bound recorded through its own `record`, joined by literal punctuation. |
| `record`, on `Option<T>`, `Result<T, E>` (keyed as `(vocab/mod.rs, record)`, two occurrences) | A decision per family (Amendment 2026-09-26): the one inline `match` each of these two carries. |
| `impl Traceable for ()`, `Command`, `ExitStatus`, `Instant`, and the four `tracing` types (`Id`, `Metadata`, `Attributes`, `Record`) | Default only (Amendment 2026-09-26): `NOUN` alone, no `record` of their own — eight impls carrying no `fn`, so shape has nothing to classify for them. |
| `lid_rs::Traceable`, `lid_rs::Noun` | The crate-root re-exports, as `lid_rs::Outcome` is (`lid-rs/src/lib.rs:40-42`): without them `derive(Traceable)` is unusable from inside `lid-rs`. Land in `src/lib.rs` at Phase 3 or 4, which is in that row. |
| `lid_rs::__private::Declared` | The seal's public address, beside the existing `linkme` re-export (`lid-rs/src/lib.rs:245-248`). A consumer's expansion writes `impl ::lid_rs::__private::Declared for TheirType`; nothing else names this path. |
| `lid_rs::vocab::tests::noun_of_carries_the_name_its_type_records` | Phase 5's case for what a type records: asks `noun_of` for the name of a test-local type whose const disagrees with its identifier, so an answer taken from the spelling fails while every primitive still agreed. |
| `lid_rs::vocab::tests::a_primitive_records_the_spelling_of_its_own_type` | All eighteen of rule V's primitives, one exact string each. Pairwise rather than "non-empty", because check 12 substitutes `""` for the body of anything returning `&'static str` and a weaker assertion hands it a survivor. |
| `lid_rs::vocab::tests::Recorded`, `SPELLING_DIFFERS` | The test-local type whose recorded name is deliberately unlike its own spelling, and the const it records under (renamed from `RECORDED`, Phase 5, to avoid a homonym with `Traceable::RECORDED`). What separates the claim about what a type records from the claim about what a primitive records: without it, one `noun_of` answering the type's spelling satisfies both. |
| `lid_rs::vocab::tests::HandDeclared` | The test-local type carrying all three impls by hand — the positive half of the seal, whose negative half is `tests/ui/vocab/fail/no_seal.rs`. |
| `lid_rs::vocab::tests::noun_name` | `noun_name::<T: Noun>() -> &'static str`, a test-local wrapper over `noun_of`. The bound is the type-level assertion and the compiler discharges it; the name carried back is what gives that assertion something to be wrong about, since a bound alone is green from the skeleton onward. |
| `lid_rs::vocab::tests::a_hand_declared_type_is_a_noun` | Phase 5's positive case: a test-local type implementing all three traits by hand. Also the demonstration that the seal is deliberate and not unforgeable, which is the one claim about the seal this slice makes. |
| `lid_rs::vocab::tests::no_primitive_is_a_noun` | The trybuild harness over `lid-rs/tests/ui/vocab/fail/`, a `#[cfg(test)]` unit test in the lib as check 14 and README §5.2 require. It validates both negative claims, and check 14 is a **naming** rule: a validator is admitted when named for the `snake_case` of any one claim it cites, optionally `_suffix`ed (`lid-rs/src/claim/spec.rs:219-229`). `not_a_noun`, which this row said in its first draft, is the `snake_case` of no claim of this slice and would be refused. Its fixtures are a hand commit; see "What lands by hand". |
| `lid_rs::vocab::tests::record_carries_the_noun_by_default` | Amendment 2026-09-26, Phase 5: asserts `recorded(&Recorded)` is `"a name of its own"`, `Recorded`'s own `NOUN` and not its spelling. |
| `lid_rs::vocab::tests::a_primitive_records_its_value_as_plain_text` | Amendment 2026-09-26, Phase 5: `bool`, an integer, `char` (proving `Display`, not `Debug`'s quoting) and `f64`, each `recorded` as its own unquoted text. |
| `lid_rs::vocab::tests::a_string_or_path_records_its_value_quoted` | Amendment 2026-09-26, Phase 5: `String`, `&str`, `Path`, `PathBuf`, `OsStr`, each `recorded` quoted via `Debug`. |
| `lid_rs::vocab::tests::a_reference_or_smart_pointer_forwards_its_recording` | Amendment 2026-09-26, Phase 5: `&T`, `&mut T`, `Box<T>`, `Arc<T>`, each `recorded` identically to the referenced value. |
| `lid_rs::vocab::tests::a_collection_records_a_bounded_summary` | Amendment 2026-09-26, Phase 5: `Vec<T>`, `[T]`, `BTreeSet<T>`, `BTreeMap<K, V>`, each `recorded` as `[{len} × {Noun}]`. |
| `lid_rs::vocab::tests::a_tuple_or_range_records_each_of_its_parts` | Amendment 2026-09-26, Phase 5: the 2-tuple, the 3-tuple, `Range<T>`, each part `recorded` in turn. |
| `lid_rs::vocab::tests::option_records_the_inner_value_when_some_is_given` | Amendment 2026-09-26, Phase 5: `Some(7u8)` `recorded` as `"7"`. |
| `lid_rs::vocab::tests::option_records_the_text_none_when_none_is_given` | Amendment 2026-09-26, Phase 5: `None::<u8>` `recorded` as `"None"`. |
| `lid_rs::vocab::tests::result_records_the_ok_value_when_ok_is_given` | Amendment 2026-09-26, Phase 5: `Ok(5u8)` `recorded` as `"Ok(5)"`. |
| `lid_rs::vocab::tests::result_records_the_err_value_when_err_is_given` | Amendment 2026-09-26, Phase 5: `Err(9u8)` `recorded` as `"Err(9)"`. |
| `RECORDED`, on `&T`, `&mut T`, `Box<T>`, `Arc<T>`, `Vec<T>`, `[T]`, `BTreeSet<T>`, `Range<T>`, `Option<T>` (nine occurrences) | Forwarding (Amendment 2026-09-26, recorded forwarding): `const RECORDED: bool = T::RECORDED;`, added beside each impl's existing body; no mutant of its own, measured. |
| `RECORDED`, on `(A, B)`, `(A, B, C)`, `BTreeMap<K, V>`, `Result<T, E>` (four occurrences) | Forwarding, conjunctively (Amendment 2026-09-26, recorded forwarding): `const RECORDED: bool` is the logical AND of every one of the impl's own type parameters' `RECORDED`, added beside each impl's existing body; each `&&` carries one untraced mutant, killed by the two-or-more-parameter validator's own position cases (Check 12, above). |
| `lid_rs::vocab::is_recorded` | Public reader (Amendment 2026-09-26, recorded forwarding): `is_recorded<T: Traceable + ?Sized>(value: &T) -> bool`, answering `T::RECORDED` with the value accepted only so its calling convention matches `recorded`'s. Carries `#[leaf]`, and unlike `recorded`'s own mark this one is load-bearing: without it, rule B fires (`` a leaf under F1 ``) and refuses. The item all three new claims are cited on. |
| `lid_rs::vocab::tests::Skipped` | Amendment 2026-09-26, Phase 5: the hand-declared type whose own `RECORDED` is `false`, standing in for what `#[trace(skip)]` will produce once `derive(Traceable)` reads it. Carries `#[derive(PartialEq, Eq, PartialOrd, Ord)]` so a value of it can stand as a `BTreeSet` element and a `BTreeMap` key. |
| `lid_rs::vocab::tests::a_type_that_keeps_the_default_is_recorded` | Amendment 2026-09-26, Phase 5: a primitive, an owned string, and `Recorded` (already declared, overriding `NOUN` alone), each `is_recorded` `true` through the trait's own default. |
| `lid_rs::vocab::tests::a_one_parameter_type_forwards_whether_it_is_recorded` | Amendment 2026-09-26, Phase 5: `&T`, `&mut T`, `Box<T>`, `Arc<T>`, `Vec<T>`, `[T]`, `BTreeSet<T>`, `Range<T>`, `Option<T>`, each `is_recorded` the same as its own parameter's `RECORDED`, for both a recorded and a skipped parameter. |
| `lid_rs::vocab::tests::a_type_with_two_or_more_parameters_is_recorded_exactly_when_every_parameter_is` | Amendment 2026-09-26, Phase 5: `(A, B)`, `(A, B, C)`, `BTreeMap<K, V>`, `Result<T, E>`, each `is_recorded` `true` exactly when every one of its own parameters' `RECORDED` is, with a skipped type in every position separately. |

Every item above is a type, an impl, a const, one `macro_rules!` over a list,
or one function. There is no dispatch anywhere in the slice, so the
dispatch/work rule has nothing to separate — which is worth saying explicitly,
because a Phase 4 descent that finds no layer beneath `noun_of` has found the
truth and not a gap. It did: the branch has no `phase 4:` commit, and it is
right not to.

**A note on doc links in this document.** It contains no intra-doc link, and
that is deliberate rather than an omission. Nothing includes this file until
`lid-rs/src/vocab/mod.rs` lands (item 1 of "What lands by hand"); from that
commit onward every link in it must resolve under `-D
rustdoc::broken_intra_doc_links`, so a link written now against a type Phase 3
has not created yet would break `cargo doc` for two commits. Locations are
plain `file:line` text, which is the form the trace document settled on for the
same class of reason.

## References

- README [§3.6](https://bradvoth.github.io/lid-rs/spec/mapping.html) — rule V's
  primitive list, and why a bound on `Traceable` is not the predicate.
- README [§6.5](https://bradvoth.github.io/lid-rs/spec/traced.html) — the
  recording trait, and the sentence that says primitives have impls with no
  policy.
- README [§3.5](https://bradvoth.github.io/lid-rs/spec/mapping.html) — the rule
  this slice makes expressible, and check 13's "unlinked noun".
- README [§11.1](https://bradvoth.github.io/lid-rs/spec/layout.html) — the
  slice directory, and the `vocab.rs` file whose name collides with this
  slice's.
- `lid-rs-macros/src/noun_assertion/lld.md` — the other half of HLD row 17: the
  derive, the assertion, the target forms, and the burn-down of 177 held
  claims.
- `lid-rs/src/trace/lld.md` — slice 21, for the precedent of giving a
  data-shaped claim a function to be cited on, and for the plain-`file:line`
  convention.
- `lid-rs/src/outcome/lld.md` — slice 19, for the fixtures-before-Phase-5
  deadline and the ordering corrections that produced it.
- `lid-rs-macros/src/claim/lld.md` — slice 15, for what a claim's trigger and
  object are, and for the ramp this slice's own claims join.
