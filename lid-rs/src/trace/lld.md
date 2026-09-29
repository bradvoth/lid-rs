# The registry is readable as a committed page

## Context and Design Philosophy

HLD row 21 is "The intent graph is readable as a page", and it names two
products in one row (`lid-rs/docs/intent/hld.md:200`):

> `regen` and `docs/intent/trace.md` with check 26; `lid-rs-site`: claim cards,
> the observed flow graph, the trace matrix, the glossary

**The row is split, and this slice is its first half.** `trace` is a module
slice in `lid-rs` at `lid-rs/src/trace/`, delivering the generator, the
committed document, and check 26 — and nothing else. `lid-rs-site` becomes a
slice of its own (Deferred 3).

Two reasons, recorded because the split is a scope decision and not a
discovery. The first is that it unblocks slice 18 soonest: the shape pass ships
with a `warn` ramp whose legitimacy README conditions on committed counts, and
slice 18's own document says the counts have no home
(`lid-rs-shape/src/lld.md:185-193`). The second is that the site half needs
things that do not exist. §11.2 makes a claim card show "the validator's
captured trace as the worked example", which is slice 20's and unbuilt; and the
glossary's vocabulary ledger is circular with this document — the vocab slice
defers it to "the trace document slice 21 builds"
(`lid-rs-macros/src/vocab/lld.md:281-283`) while this document would be reading
a ledger nobody has written.

**What that leaves is a document generated from the registry alone, and the
argument this slice turns on is whether such a document is worth a check.** The
HLD anticipated the objection:

> the page (21) needs everything it renders, and check 26 compares `trace.md`
> against the registry *and* the shape pass, so a registry-only document would
> ship a check gating half of what it names (`hld.md:219-221`)

That is true of a document that *contains* shape counts and gates only the
registry half. It is not true of the document below, which contains no shape
counts: check 26 gates every line of what it holds, and nothing in it is
ungated. The difference is the whole of Decision 1, and README §11.2 gets an
amendment rather than a divergence.

## Facts, verified 2026-09-12

Every row was read from the tree on this branch (`lld/trace`, stacked on
`lld/outcome` at `9527253`), or produced by running the command named.

| Fact | Where |
|---|---|
| `docs/intent/trace.md` does not exist anywhere in the tree; neither does `lid-rs/src/trace/`, nor a `lid-rs-site` crate | `find`, workspace-wide |
| Check 26, Tier 1: "`docs/intent/trace.md` doesn't match the registry and the shape pass" | `README.md:629` |
| §11.2: "one section per slice, one row per claim, with links, plus the shape and conformance `warn` counts — generated from the registry and the shape pass, committed, and freshness-gated (check 26)" | `README.md:1847-1852` |
| The gate runs check 26 under `cargo test --lib` | `README.md:792` |
| The knob `trace = "docs/intent/trace.md"` is declared in `[workspace.metadata.lid_rs]` | `README.md:1200` |
| §3.7 conditions the shape `warn` ramp on counts committed in `trace.md` | `README.md:565-571` |
| §11.1 puts the document under `docs/intent/`, "generated, committed, freshness-gated" | `README.md:1761` |
| §11.1's placement rule: "In a workspace, an intent document lives inside the package root of the crate that includes it" | `README.md:1806-1809` |
| Constraint 3: "Every check gates, or it gets deleted. A report nobody reads is worse than an absent check" | `README.md:160` |
| `regen` is specified as `cargo test --lib -- --ignored regen`, writing `docs/intent/trace.md`, running no check | `lid-rs-pipeline/docs/intent/pipeline.md:226` |
| `graph` is specified as `cargo test --lib intent_graph::graph`, covering "canary, 10, 11, 26", reading `trace.md` | `lid-rs-pipeline/docs/intent/pipeline.md:222` |
| No emitted test's name matches the filter `intent_graph::graph` today: the four are `registry_is_populated`, `every_spec_has_an_implementer`, `every_spec_has_a_validation`, `registry_dump_for_tooling` | `lid-rs/src/graph/mod.rs:79,87,100,117` |
| `intent_graph!()` is a `macro_rules!` in the **`graph`** slice's module, and emits four `#[test]`s | `lid-rs/src/graph/mod.rs:76-131` |
| The graph slice's standing rule: emitted tests are "Plain `#[test]`s, uncited" | `lid-rs/src/graph/lld.md`, Decisions table |
| `graph_orphans` refuses over a stripped registry, returning `Err(CanaryStripped)`; `CanaryStripped` is `pub` | `lid-rs/src/graph/mod.rs:16-42` |
| Checks are crate-scoped by `Spec::NAME` prefix, from `env!("CARGO_CRATE_NAME")` at the invocation site | `lid-rs/src/graph/mod.rs:54,88` |
| Five workspace members invoke `intent_graph!()`: `lid-rs`, `cargo-lid-rs`, `lid-rs-shape`, `lid-rs-pipeline`, `xtask` | `lid-rs/src/lib.rs:22`, `cargo-lid-rs/src/lib.rs:61`, `lid-rs-shape/src/lib.rs:331`, `lid-rs-pipeline/src/lib.rs:638`, `xtask/src/lib.rs:30` |
| `lid-rs-macros` invokes none: a proc-macro crate links into no binary, and its claims register from `lid-rs` | `lid-rs-macros/Cargo.toml:15`, `lid-rs/src/lib.rs:44-75` |
| `#[validates]` edges are `#[cfg(test)]` and exist only in their home crate's test binary; the registry is otherwise binary-global | `README.md:659-666`, `lid-rs/src/graph/lld.md:17-25` |
| Registered claims by crate: `lid-rs` 111, `cargo-lid-rs` 316, `lid-rs-shape` 25, `lid-rs-pipeline` 17, `xtask` 1 | `grep -rc "derive(Spec)"` over each `src` |
| Marked `#[lid(free)]`: `lid-rs` 27, `cargo-lid-rs` 280, `lid-rs-shape` 1, `lid-rs-pipeline` 0, `xtask` 1 | the same, on `lid(free)` |
| `SpecMeta` is `{ name, file, line, claim: ClaimMeta }` — no sentence, no crate field, no free field of its own | `lid-rs/src/registry/mod.rs:5-22` |
| `ClaimMeta` carries `language, pattern, actor, subject, verb, negated, object, owner, templates` — parts, never the sentence | `lid-rs/src/claim/mod.rs:53-81` |
| A free claim carries `Language::Free` **and empty parts** | `lid-rs/src/registry/mod.rs:16-20`, `lid-rs/src/claim/mod.rs:40-47` |
| The free mark **is** on the registered struct: `is_free(meta)` is `meta.claim.language == Language::Free`, and `claim::free()` already enumerates them | `lid-rs/src/claim/mod.rs:82-96` |
| `SpecMeta.file` is **workspace-root-relative** — `lid-rs/src/graph/mod.rs`, not `src/graph/mod.rs` | live `LID_DUMP=1 cargo test -p lid-rs --lib registry_dump_for_tooling -- --nocapture` |
| `Spec::NAME` is `module_path!()` plus the item's identifier, so a claim's name spells crate, slice and `spec` | `lid-rs/src/lib.rs`, `Spec::NAME` doc; confirmed in the dump (`lid_rs::graph::spec::CoveredGraphsPassTheGraphCheck`) |
| `lid-rs` depends on exactly `lid-rs-macros` and `linkme`, with `trybuild` as a dev-dependency | `lid-rs/Cargo.toml:13-19` |
| `lid-rs-shape` depends on `lid-rs` | `lid-rs-shape/Cargo.toml:30` |
| A normal dependency the other way is refused: `error: cyclic package dependency` | spiked, `cargo metadata` exit 101, scratch workspace |
| A **dev**-dependency cycle is accepted | spiked, `cargo metadata` exit 0, same workspace |
| **`lid_rs_shape::classify` and `lid_rs_shape::check` have no call site anywhere in the workspace** — narrower than this row read on 2026-09-12: `cargo-lid-rs` has since taken a dependency on `lid-rs-shape` (`1f7d71e`, 2026-09-13) to call `signatures` alone, for `lld_review`'s Shape-table check, unrelated to the pass | `grep -rn "lid_rs_shape::classify\|lid_rs_shape::check"` over `*.rs`, empty; `cargo-lid-rs/Cargo.toml:17` names the dependency |
| `lid-rs-shape` "derives no serialisation of its own — it knows no workspace path, writes no file" | `lid-rs-shape/src/lib.rs:56-63` |
| `cargo lid-rs shape` has no dispatch arm; the arms are `mutants, init, new, sync, phase-check, lld-check, canopy, coach, hook` | `cargo-lid-rs/src/lib.rs:41-56` |
| The catalog's dispatch arm is deferred to the crate-root slice | `cargo-lid-rs/src/catalog/lld.md:271-276` |
| The catalog marks `site` unbuilt on "slice 21", and `regen`/`graph` unbuilt on its own Deferred 1 | `cargo-lid-rs/src/catalog/mod.rs:212-224` |
| `#[flow]` and `#[leaf]` exist: `pub use ::lid_rs_macros::{flow, leaf};` stands at the crate root | `lid-rs/src/lib.rs:57` |
| Slice 19 shipped **no** conformance level — "Severity is fixed, not read from `conformance.level`" | `lid-rs/src/outcome/lld.md:260` |
| Phase 2, 3 and 4 run `cargo check --all-targets` only; Phase 5 runs the red check; **Phase 7 runs `cargo test --lib`** | `cargo-lid-rs/src/phase/mod.rs:578-601`, `:631` |
| Phases 5 and 7 may write the slice's module directory and nothing else in the crate; Phases 3 and 4 add `src/lib.rs` | `cargo-lid-rs/src/phase/policy.rs:417-424` |
| `seat_of` refuses every path outside the slice's crates before any table is consulted | `cargo-lid-rs/src/phase/policy.rs:108-118` |
| Phase 2's row is the claims file and `src/spec/mod.rs` | `cargo-lid-rs/src/phase/policy.rs:444-462` |
| The `cargo lid-rs init` claims template holds **no** claims | `cargo-lid-rs/templates/spec.rs` |
| `init` wires `intent_graph!()` into every scaffolded package | `cargo-lid-rs/templates/lib_footer.rs:4-8` |
| `cargo-lid-rs`, `lid-rs-shape` and `xtask` hold **no** `docs/intent/` directory today | `find . -type d -name intent` |
| `cargo-lid-rs` already reaches every crate's registry out-of-process, by parsing `LID-DUMP` lines | `cargo-lid-rs/src/mutants.rs:147,160,174-180` |
| `target/lid/` is "per-run reports and traces, not committed" | `lid-rs-pipeline/docs/intent/pipeline.md:676` |
| `lld-check` requires a `## Decisions & Alternatives` table with four filled cells per row, a `## Shape` table whose rows name a backticked identifier and a role, and numbered `### Deferred` items | `cargo-lid-rs/src/lld_review/mod.rs:17-23`, `:288-360` |

One fact I could **not** verify: whether `cargo package -p lid-rs` tolerates a
dev-dependency on an unpublished sibling version. It is only reachable under an
alternative this document rejects for other reasons, so it was not spiked.

## Behaviour

### What this slice is not

- **`lid-rs-site`.** Deferred 3, and a slice of its own. Nothing here writes
  HTML, reads a trace, or renders a claim card.
- **The shape `warn` counts.** Deferred 1, with the cause stated below rather
  than promised away.
- **The conformance `warn` counts.** Deferred 2, for a different cause.
- **A `cargo lid-rs regen` subcommand.** The catalog's dispatch is the
  crate-root slice's (`catalog/lld.md:271-276`). `regen` here is a test, run by
  the `cargo test` invocation pipeline §5.1 already specifies.

### Check 26 can compare the registry, and cannot reach the shape pass

README states check 26 over two inputs. The registry half is available where
the check must run — inside a crate's own test binary, which is the only place
`VALIDATIONS` exists (README §5.2). The shape half is not, and the obstruction
is structural rather than a matter of effort.

`lid-rs-shape` depends on `lid-rs` (`lid-rs-shape/Cargo.toml:30`). A normal
dependency the other way is a package cycle, spiked and refused by cargo with
`error: cyclic package dependency` before any build begins. A **dev**-dependency
cycle is accepted — also spiked — but buys nothing, because the check is emitted
by `intent_graph!()` into *consumer* crates: the expansion may only address
`$crate::…`, and a dev-dependency is absent from `lid-rs`'s library. A consumer's
test binary would have no `lid_rs_shape` to reach at all.

The remaining route is a file. Pipeline §5.1 names `shape-classify.json` as the
`shape` command's second output, and `regen` as a reader of it
(`pipeline.md:222-226`). **Nothing writes it.** `lid-rs-shape` writes no file by
design (`lib.rs:56-63`); `cargo lid-rs shape` has no dispatch arm
(`lib.rs:41-56`); and — the fact that settles it — *neither `classify` nor
`check` has a call site anywhere in the workspace* (`cargo-lid-rs` depends on
`lid-rs-shape` since `1f7d71e`, but calls only `signatures`, for `lld_review`'s
Shape-table check, unrelated to the pass), so the pass has no caller of any
kind. Even
with a writer, reading JSON from inside `lid-rs` would cost a parser dependency
against tenet 3, and would make a *committed* document's freshness depend on an
uncommitted build artifact under `target/lid/` (`pipeline.md:676`) — so a fresh
clone would compare against an input it does not have, which is constraint 3's
"reports nothing" arriving by the back door.

**So this slice's check 26 is the registry half, and the document holds no
shape section.** That is a narrower check than README's sentence, and it is not
a check gating half of what it names: it gates all of what the document holds.
The distinction matters because the failure mode the HLD warned about is a
document with an ungated region in it, and a document with no such region has
none. When a producer exists, the section is added to the same generator and
check 26 widens with it without changing shape.

### One document per crate, because no binary sees the whole workspace

README shows a single root `trace.md` (`:1761`), and the natural reading is one
document for the repository. It cannot be produced from where the generator has
to run.

`#[validates]` edges are `#[cfg(test)]`. In `cargo-lid-rs`'s test binary,
`VALIDATIONS` holds `cargo-lid-rs`'s validators and nobody else's; `lid-rs`'s
own validators exist only in `lid-rs`'s test binary. This is exactly the fact
README's scoping note is written about (`:659-666`) and the reason checks 10
and 11 filter by crate. A workspace-wide document would need the union of five
binaries' validation edges, and no single run of `cargo test --lib` has it.

**So: one document per library member that invokes `intent_graph!()`, at that
package's `docs/intent/trace.md`.** The path the emitted test uses is
`env!("CARGO_MANIFEST_DIR")` joined with `docs/intent/trace.md` — README's own
spelling, read package-relative, which is what §11.1 already says an intent
document is ("inside the package root of the crate that includes it",
`:1806-1809`). For the single-package project §11.1's tree actually depicts,
and for every project `cargo lid-rs init` creates, the package root *is* the
repository root and README's picture is unchanged. In this workspace it means
five documents, three of which create a `docs/intent/` directory that does not
exist yet.

`env!` is expanded while the *invoking* crate is compiled, which is the same
mechanism `intent_graph!()` already relies on for `env!("CARGO_CRATE_NAME")` —
demonstrated by crate scoping working per-crate today, so this is applied
behaviour rather than an assumption.

### The generator is a pure function; the writing and the comparing are emitted tests

The graph slice's shape transfers unchanged and is followed deliberately: pure
functions over registry slices in `lid-rs/src/trace/`, and a `macro_rules!`
expansion that applies them to the real registries. Every branch is an ordinary
unit test with synthetic inputs; the emitted tests hold no logic worth claiming.

`render` refuses over a stripped registry, returning `Err(CanaryStripped)` the
way `graph_orphans` does. This is not decoration. A stripped registry renders
the empty document, `regen` would then **erase** every row of a committed file,
and check 26 would demand the erasure. The canary is what stands between a
linker section that was stripped and a document that says the project has no
claims. `CanaryStripped` is the graph slice's `pub` type and is reused rather
than duplicated; a second stripped-registry error would be a second answer to
one question.

### What a row can say, and the one thing it cannot

A row's material is what the registry holds, and the registry holds a claim's
*parts*, not its sentence. `ClaimMeta` records language, pattern, actor,
subject, verb, negation, object, owner and templates (`claim/mod.rs:53-80`) —
and for a claim marked `#[lid(free)]`, every one of those parts is empty
(`registry/mod.rs:16-20`).

That bears directly on two README sentences. §11.2 wants the document "small
enough to belong in PR diffs, where a claim's wording change appears in the
same row as its validators" (`:1847-1852`), and §4.4 leans on the same property
for the residual it declines to gate (`:755-758`). **For a claim held to the
controlled language the property holds**: changing the verb, the object, the
owner or the negation changes the row. **For a claim marked free it
does not**, because nothing of its text reaches the registry — and 309 of the
470 claims registered in this workspace are marked free. The document says so
in its own header rather than letting a reader infer a guarantee it does not
give, and the fix (a sentence on `ClaimMeta`) is Deferred 4 on another slice.

### "With links" is refused, and the reason is determinism

§11.2 says "one row per claim, with links". The row carries locations as plain
`file:line` text instead, and this is a deliberate refusal.

`SpecMeta.file` is workspace-root-relative in this workspace — the live dump
prints `lid-rs/src/graph/mod.rs` — and package-relative in a single-package
project, because `file!()` is relative to the directory rustc was invoked from.
The document sits at `<package>/docs/intent/`. The number of `..` segments
between the two is therefore a property of the build layout, not of the
registry. A generator that probed the filesystem to discover it would make the
document's *text* depend on where it was built, and a freshness check requires
that the same registry render the same bytes everywhere. Absolute URLs are the
other candidate and are worse: they pin a crate version and a hosting domain
into a file every consumer of `lid-rs` generates.

Plain `file:line` is also the form every existing report in this tree already
uses — `orphaned_specs` formats `name (file:line)`
(`lid-rs/src/graph/mod.rs:60`), and `unclaimed_variants` copies it. README §11.2
gains an amendment saying so.

The book LLD's three-context rule (`docs/intent/book/lld.md`, Decisions) is what
would otherwise force absolute URLs, and it does not apply: this document is
included by no crate, so rustdoc is not one of its contexts, and Decision 8
below keeps it out of the book. If it ever enters the book, this decision must
be revisited before it is added to `SUMMARY.md`.

### The section per slice comes from the claim's name, not from its path

`Spec::NAME` is `module_path!()` plus the identifier, so
`lid_rs::graph::spec::CoveredGraphsPassTheGraphCheck` spells the crate, the
slice and the `spec` module in order. The section is what stands between the
crate segment and the trailing `spec::<Name>`: `graph` here, `lid_rs_macros`
for the companion module in `lid-rs`, and **empty** for a crate-root slice
whose claims live in `src/spec.rs` — `cargo_lid_rs::spec::X` — which takes the
crate's own name as its section.

Reading it from the name rather than from `SpecMeta.file` keeps the document
free of any assumption about the layout, which the layout slice moved once
already.

### The ramp section this document can honestly carry

Slice 18 handed over a question and named this document as the only one that
can answer it:

> slice 21's LLD must decide what a shape count section looks like, and it is
> the only document that can (`lid-rs-shape/src/lld.md:305-311`)

The answer has two halves. **The shape of a count section** is: one line per
section, under the section's heading, naming each counted category and its
number, with the total; and **the crate's own line** at the top of the
document summing its sections. Not a workspace line: a document is per package
by this document's own second decision, and no crate's test binary can see
another's claims, so a workspace total is not a number this slice can compute. It is a line of text in a diff, which is the entire point — §3.7
wants the ramp "visible in the PR diff" (`:565-571`).

**What fills it today** is not the shape pass, which has no producer, and not
conformance, which has no level. It is the `#[lid(free)]` ramp — the one ramp
README already calls counted ("every claim either written in the language or
carrying a counted `#[lid(free)]` mark that the ramp burns down slice by
slice", `:1946-1948`), the one the vocab slice counts *by hand* today
(`lid-rs-macros/src/vocab/lld.md:234`), and the one whose datum is on the
registered struct: `meta.claim.language == Language::Free`, already enumerated
by `lid_rs::claim::free()` (`lid-rs/src/claim/mod.rs:82-96`).

This corrects a standing assumption worth stating plainly, because it changes
the scope: the mark is **not** only on the `Spec::FREE` associated const, which
a registry consumer holding a `SpecMeta` by name cannot read. It is on
`SpecMeta.claim.language`, so the ledger needs no new machinery at all.

So the shape pass fills the section this slice defines when it has a caller,
and until then the section holds the ramp that has data. That discharges slice
18's handover in the direction it was owed — the shape *of* the section — and
records honestly that the shape pass's numbers are not in it.

### The conformance counts are not a section, and that is the answer

§11.2 promises "the shape **and conformance** `warn` counts". Slice 19 shipped
no conformance level: "Severity is fixed, not read from `conformance.level` |
E1 a compile error, E2 a failing test | … A level that cannot be read is not a
level" (`lid-rs/src/outcome/lld.md:260`), and the reason was the same private
accessor obstacle slice 18 hit for `shape.level`. Checks 19 and 20 are not
built at all.

A `warn` count over checks that report no level is a column of zeros or an
invented number. Constraint 3 is about reports nobody reads, and a permanently
empty section is exactly one. **There is no conformance section.** It returns
when there is a conformance level to count against, which is Deferred 2 and
belongs to whichever slice makes a level readable.

### The `trace` knob is not read, for the third time

`README.md:1200` declares `trace = "docs/intent/trace.md"` under
`[workspace.metadata.lid_rs]`. Nothing reads it. The accessors are
`Project::workspace_setting`, `Project::root_package_setting` and `setting_in`,
all private and all in `cargo-lid-rs` (`project.rs:232,238,261`), which `lid-rs`
cannot depend on.

This is the third slice to meet the obstacle and it takes the same answer slices
18 and 19 took: **a setting either arrives as an argument from a caller that can
read it, or there is no setting.** The path is fixed at `docs/intent/trace.md`
relative to the package root. Deferred 5.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Slice 21 is split; this slice is `trace` only | A module slice at `lid-rs/src/trace/`: the generator, the committed document, check 26. `lid-rs-site` becomes a later slice | Build the whole HLD row as one slice; build the site first and derive the document from it; drop check 26 and ship the site | The site needs slice 20's captured traces for a claim card's worked example (§11.2) and a vocabulary ledger that the vocab slice defers *to this document* — a mutual dependency that only breaks by shipping the registry half first. Splitting also unblocks slice 18's `warn` ramp, whose committed-count condition (`README.md:565-571`) has had no home since `585b212`. The HLD row's numbers are stable, so the split renames nothing. |
| Check 26 compares the registry half only, and the document holds no shape section | `render` over `SPECS`/`IMPLEMENTATIONS`/`VALIDATIONS`, compared against the committed bytes | Depend on `lid-rs-shape` from `lid-rs`; read `shape-classify.json` from the emitted test; build `cargo lid-rs shape` first and take the dependency in the caller | Spiked: `lid-rs-shape` depends on `lid-rs`, so the reverse edge is `error: cyclic package dependency` (cargo exit 101); a dev-dependency cycle is accepted (exit 0) but is invisible to `intent_graph!()`, which expands into consumer crates and may address only `$crate`. The JSON route has no writer — the pass writes no file, has no dispatch arm, and has **no dependent crate at all** — and would gate a committed document on an uncommitted `target/lid/` artifact, so a fresh clone would compare against nothing. Building the command first is the crate-root slice's dispatch work (`catalog/lld.md:271-276`). Constraint 3 is satisfied because the document contains no ungated region: the check gates all of what is there, which is not the half-gated document `hld.md:219-221` warns about. |
| One document per library member, at `<package>/docs/intent/trace.md` | Five documents in this workspace, written from `env!("CARGO_MANIFEST_DIR")` | One workspace-root document; one per crate under the workspace root, name-suffixed; a document assembled by `cargo-lid-rs` from the `LID_DUMP` route | `#[validates]` edges are `#[cfg(test)]` and exist only in their home crate's test binary (`README.md:659-666`), so no single `cargo test --lib` run can see the workspace's validators — a root document is **unproducible** from where the generator must run, not merely inconvenient. An emitted test knows only `CARGO_MANIFEST_DIR`, so it cannot address a sibling path reliably. The `LID_DUMP` union is genuinely producible (`mutants.rs:147`) and is rejected because it makes `regen` a subcommand rather than a test, puts check 26 outside `cargo test --lib` where `README.md:792` places it, and is `cargo-lid-rs`'s slice. §11.1's own rule already places an intent document inside its package root. |
| `regen` is `#[ignore]`d; the freshness test is not | Two emitted tests: `regen`, ignored, which writes; and the freshness test, which only compares | One test that writes when `LID_REGEN=1` is set, as `registry_dump_for_tooling` does with `LID_DUMP`; a freshness test that repairs the file and fails | `pipeline.md:226` already specifies `cargo test --lib -- --ignored regen`, and `--ignored` is a libtest flag rather than a private protocol. Splitting keeps `cargo test --lib` incapable of writing into the source tree, which is what makes the document safe to gate. A self-repairing check is a check that never fails twice, so it is not a check. |
| An absent document reads as the empty document | `committed(path)` answers the file's bytes or the empty string, and `stale` compares `render(...)` against that; a crate with no own claims renders the empty string | Absent is a failure naming the regen command; absent is a pass; absent is a failure unless the crate has zero claims | One rule with no exception. A crate with claims and no document fails, which is `cargo fmt --check` semantics and what README asks for. A freshly `cargo lid-rs init`ed package registers no claims — its `spec_mod.rs` template holds none — so it renders the empty document, matches an absent file, and passes its own gate on the first run, keeping HLD row 9's end-to-end proof intact **without a special case for it**. The explicit-exception form was drafted and dropped: it is the same behaviour written twice. |
| A row carries name, pattern, language, implementers and validators; locations are plain `file:line` text | `name`, the pattern, whether the claim is free or controlled, and the citing items with their sites | Markdown links relative to the document; absolute URLs to the published book or docs.rs; the claim's full sentence | `SpecMeta.file` is workspace-relative here and package-relative in a single-package project, so the `..` prefix to the document is a property of the build layout; discovering it by probing the filesystem would make the rendered text environment-dependent, and freshness requires that one registry render one byte sequence. Absolute URLs pin a version and a domain into a file every consumer generates. The sentence is not in the registry at all — `ClaimMeta` carries parts (`claim/mod.rs:53-80`) — so §11.2's "a claim's wording change appears in the same row" holds for controlled claims and not for the 309 free ones, and the document states that rather than implying otherwise. |
| The ramp section is defined here and filled by the `#[lid(free)]` ledger | One count line per section — controlled, free, total — and the crate's own line at the top, summing its sections | No count section until the shape pass has a producer; a shape section of zeros; count the free marks by hand as the vocab slice does | This answers slice 18's handover in the direction it was actually owed (`lid-rs-shape/src/lld.md:305-311`): the *shape* of a count section, which only this document can fix. Filling it with the shape pass's numbers is impossible today and filling it with zeros is constraint 3's empty report. The free ramp is the one README already calls counted (`:1946-1948`) and the one whose datum is on the registered struct — `SpecMeta.claim.language`, enumerated by `claim::free()` — so it needs nothing new. The shape pass fills the same section when it has a caller. |
| No conformance section at all | Omit it, with the cause recorded | A section of zeros; a section counting checks 21 and 22's findings as `warn`s; wait for `conformance.level` | Slice 19 fixed severity instead of reading a level (`outcome/lld.md:260`) and checks 19/20 are unbuilt, so there is no level any count could be `warn` against. A section over that is invented vocabulary — the exact defect slice 18's Open Question 1 was withdrawn for. Waiting blocks the shape ramp for a section that has no producer either. |
| The `trace` knob is not read; the path is fixed | `docs/intent/trace.md`, relative to `CARGO_MANIFEST_DIR` | Read `[workspace.metadata.lid_rs] trace`; pass the path in as a macro argument; add a `lid-rs` settings reader | The accessors are private and in `cargo-lid-rs`, which `lid-rs` cannot depend on — the identical obstacle slices 18 and 19 met for `shape.level` and `conformance.level`, and the same answer: a setting either arrives from a caller that can read it, or there is none. A macro argument would make the path a per-consumer variable that check 26 would then have to agree with, for a knob nobody has changed. |
| The document is not added to the book | `book/src/SUMMARY.md` is untouched | Add each crate's `trace.md` as a chapter; add only `lid-rs`'s | The book is assembled by inclusion and its §-reference rule forces absolute URLs in every artifact it renders (`docs/intent/book/lld.md`, Decisions) — which is the form the row decision above refuses. `SUMMARY.md` is also already stale by several LLDs, and closing that drift is a book-slice change, not a rider on this one (Deferred 7). |
| The emitted tests carry no citation, and no claim of this slice is about them | Two plain `#[test]`s in `intent_graph!()` | Emitted tests carrying `#[validates]`; a claim about the emission cited on the macro | The graph slice settled this and the reasoning is unchanged: "emitted tests are each consumer's enforcement instance, and citing lid's specs from every consumer would scatter cross-crate edges that mean nothing to the consumer's own graph" (`lid-rs/src/graph/lld.md`, Decisions). It also keeps checks 10 and 11 satisfied at this slice's Phase 7, since `intent_graph!()` is in the **graph** slice's module and no phase of `lld/trace` may write it. |
| `render` refuses over a stripped registry, reusing `CanaryStripped` | `render(...) -> Result<String, CanaryStripped>`, the emitted tests `.expect(…)` | A guard only in the emitted test, as the outcome slice put it; a `bool` parameter; a new error type of this slice's | A stripped registry renders the empty document, so an unguarded `regen` would **erase** a committed file and check 26 would demand the erasure — the most damaging failure this slice can have, and the one the canary exists for. It cannot live in the emitted test here, because that test is uncited and its behaviour would be unclaimed. A `bool` is check 8's flag argument. A second stripped-registry type would be a second answer to one question; `CanaryStripped` is `pub` (`graph/mod.rs:16-21`). |
| Check 26 does not land until a phase can regenerate the document | The emission is withheld until the `phase` slice can keep `trace.md` fresh inside a phase | Land check 26 at this slice's Phase 7 and let later slices cope; make the freshness test `#[ignore]`d too | Verified: `plan(Phase::Seven)` runs `Step::LibTests` (`phase/mod.rs:583,591-601,631`), and Phases 5 and 7 may write only the slice's module directory (`policy.rs:417-424`). Any later slice that adds a claim makes its crate's document stale and **cannot write the fix**, so its Phase 7 could never pass — the check would stop the methodology it belongs to. Ignoring the freshness test removes it from `README.md:792`'s gate line, which is constraint 3. See "What lands by hand" and Open Question 1. |

## Open Questions & Future Decisions

### Open

**1. How a phase keeps `trace.md` fresh — and this is a hard precondition, not
a preference.** **Answered — see "Settled: how a phase keeps `trace.md`
fresh," below; kept here because the reasoning that shaped the recommendation
is still the reasoning for why an answer was needed at all.** Once the
freshness test is in `intent_graph!()`, every slice's
Phase 7 runs it (`Step::LibTests`), every slice adds claims, and no phase may
write `docs/intent/trace.md`. Without an answer, **no slice after this one can
reach a Phase 7 commit.** Two shapes, both changes to the `phase` slice and
neither this document's to take:

- *Widen the path row.* Add `docs/intent/trace.md` to Phases 3–7 in both
  `own_table` and `companion_table` (`policy.rs:417-440`). One line, and it
  hands an agent a file it should never hand-edit — a hole in the thing the
  policy exists for.
- *Regenerate in the stop hook.* Have the hook run the `--ignored regen`
  invocation and stage the document before the check, the way a formatter
  would. The policy stays closed and the document stays tool output rather than
  agent output. Costs the hook a `cargo test` run per phase commit.

**The second is this document's recommendation**, on the same reasoning that
makes `sync --check` a gate step rather than an editable artifact. It is
recorded as a recommendation because the decision belongs to the slice whose
code it changes.

Cost of getting it wrong: the failure surfaces at the *next* slice's Phase 7,
not this one's, which is precisely the class of ordering defect slice 19 paid
three amendments for.

**2. Whether 316 rows is "small enough to belong in PR diffs".** §11.2's
justification for committing the document is diff size. `cargo-lid-rs` registers
316 claims; its document is the largest and is the one to measure. The rows a
given PR touches are few, so the diff is small even where the file is not, but
the file itself is what a reviewer opens. Measure it once the first documents
exist rather than guessing a column layout now; if it is unreadable, the answer
is likely one document per slice directory, which is a Phase 8 change to
`document_path` and nothing else.

**3. The pipeline's `graph` filter names no test that exists.**
`pipeline.md:222` runs check 26 as `cargo test --lib intent_graph::graph`, and
none of today's four emitted tests match that substring — verified. So the
freshness test's name is unconstrained today, and a later renaming of the
emitted tests to a `graph_` prefix must carry it. Recorded so that a name chosen
here is not mistaken for one the pipeline already depends on. It is a pipeline
document defect and belongs to slice 23.

### Settled: how a phase keeps `trace.md` fresh

**Landed as a third shape — neither widening the path row nor regenerating
inside the stop hook.** `f7d6118` on main (cargo-lid-rs 0.3.23) adds
`Step::Regen` to the Phase 7 gate floor, immediately before `Step::LibTests`,
running `cargo test --lib --locked -- --ignored regen` through the same
`cargo_step` path every other gate step takes. `policy::regenerated_document_paths`
answers every library member's `docs/intent/trace.md` at Phase 7 and nothing
at any other phase; `policy::staged_paths` chains it as a third term, so the
stop stages — and `outside_policy_clean` admits — documents the gate itself
just wrote. In `f7d6118`'s own words: "Once `intent_graph!()` emits the
freshness test, every slice's Phase 7 runs it, every slice adds claims that
make its crate's document stale, and no phase's own path row may write
`docs/intent/trace.md` — so no later slice could reach a Phase 7 commit. This
lands the repair path first, inert, so change B's emission has somewhere to
land."

This document's own recommendation above — regenerate in the stop hook — was
tried first, and reversed by its own gate: it duplicated the detached
child's `cargo test --lib` build inside the stop hook, and let a Phase 7 stop
be refused with no poll having happened (`f7d6118`: "The regen is a gate
step, not a move of the hook"). The recommendation was close but landed one
seam further out — a `Step` in the gate's own floor, not a move inside the
hook that runs it.

With `Step::Regen` in the floor, no hand commit lands the emission at all:
the emission's own Phase 7 stop regenerates, stages and commits all five
documents together with the macro change. That is change B, in progress on
this branch (`lld/graph--trace-is-emitted`); its Phase 1 commit is
`0980f5a`. "What lands by hand, and in what order" below is marked
superseded in the same place.

### Deferred

1. **The shape `warn` count section.** Cause: there is no producer. The pass
   writes no file (`lid-rs-shape/src/lib.rs:56-63`), `cargo lid-rs shape` has no
   dispatch arm (`cargo-lid-rs/src/lib.rs:41-56`), and neither `classify` nor
   `check` has a call site anywhere in the workspace (`cargo-lid-rs` depends on
   `lid-rs-shape` since `1f7d71e`, but only to call `signatures`, unrelated to
   the pass). It lands with whichever slice gives the pass a caller, into the
   section shape this document defines.
2. **The conformance `warn` count section.** Cause: slice 19 shipped no
   conformance level (`lid-rs/src/outcome/lld.md:260`) and checks 19/20 are
   unbuilt, so there is no level to count `warn`s against.
3. **`lid-rs-site`** — claim cards, the observed flow graph, the trace matrix as
   a page, the glossary, `pr-body`. Cause: a claim card's worked example is a
   captured trace, which is slice 20's and unbuilt; and the glossary's
   vocabulary ledger is deferred *to this document* by
   `lid-rs-macros/src/vocab/lld.md:281-283`, which this slice does not resolve.
   A slice of its own, named for its crate under the crate-root naming rule.
4. **The claim's sentence in the row.** Cause: `ClaimMeta` carries parts, never
   the sentence, and a free claim's parts are empty. A `sentence` field is a
   `claim`-slice change carried by all 470 registrations, so it is a cascade
   with its own cost argument. Until then §11.2's wording-change guarantee holds
   for controlled claims only, and the document says so in its header.
5. **The `trace` knob.** Cause: the metadata accessors are private and in
   `cargo-lid-rs`; `lid-rs` cannot depend on it, and an emitted test has no
   caller to hand it a setting. Identical to `shape.level` and
   `conformance.level`.
6. **A workspace-wide union document.** Cause: producible only from
   `cargo-lid-rs`'s `LID_DUMP` route (`mutants.rs:147`), which is a subcommand
   rather than a test and belongs to the catalog's dispatch slice.
7. **`book/src/SUMMARY.md`'s staleness**, and whether the trace documents join
   the book at all. Cause: a book-slice change, and it interacts with the
   plain-text location decision above.
8. **`regen` and `graph` in the catalog's built table.** Cause: they are marked
   unbuilt on the catalog's own Deferred 1, a libtest-JSON question
   (`catalog/mod.rs:219-220`). `regen`'s job is to write a file rather than
   report findings, so the deferral's stated reason may not apply to it — worth
   re-reading when the catalog's dispatch lands, not resolving here.

## What lands by hand, and in what order

Four things no phase of `lld/trace` may write. Each was checked against the
policy and against what the phase after it needs.

**1. `pub mod trace;` in `lid-rs/src/lib.rs`, and `lid-rs/src/trace/mod.rs`
holding `#![doc = include_str!("lld.md")]` and `pub mod spec;` — between Phases
2 and 3.** Phase 2's row is the claims file and `src/spec/mod.rs`
(`policy.rs:452-461`), so it can write `src/trace/spec.rs` and cannot declare
it; Phase 2's check is `cargo check --all-targets`, which passes happily over a
file no module compiles, so **check 13 never sees the claims** and the failure
surfaces at Phase 5 as "nothing registers". `src/lib.rs` is in Phase 3's row, so
the declaration *may* land there — and doing so puts check 13's rejections
inside a phase that may not fix them. Slice 18 (`4b036c7`) and slice 19
(`705ab1b`) both landed it by hand between Phases 2 and 3, and both had every
claim accepted first time. Do that.

**2. The `intent_graph!()` emission — the freshness test and the ignored
`regen` — after Phase 7, not before it.** **Superseded by `f7d6118`
(cargo-lid-rs 0.3.23), together with item 3 below: with `Step::Regen` in the
Phase 7 gate floor, no hand commit lands either the emission or the five
documents — see "Settled: how a phase keeps `trace.md` fresh," above. Kept
below because the reasoning for why the emission could land neither before
Phase 7 nor at it is unchanged; only "the hand commit that follows" is
retired.** This is the reverse of slice 19's order, and the reason is that
the dependency runs the other way.

`intent_graph!()` is in `lid-rs/src/graph/mod.rs:76-131`, another slice's
module. For a `Form::Module` slice the phase row is `src/trace` plus, at Phases
3 and 4, `src/lib.rs` (`policy.rs:417-424`), so no phase of this branch may
touch it. That much is the same as slice 19's `every_variant_has_a_claim`.

What differs is that the emission cannot land *earlier* either. Before Phase 6
the generator is `todo!()`, so both emitted tests panic and `cargo test --lib`
is red — tolerable between Phases 3 and 5, fatal at Phase 7. And it cannot land
*at* Phase 7, because the five documents it compares against have to be
generated by the leaves that same phase is implementing, and
`docs/intent/trace.md` is in no phase's row in any crate. Phase 6 has no commit
of its own — the `lid-rs-phase-7` agent implements the leaves and gates in one
run — so there is no stop between "the generator works" and "the gate runs".

**So `lld/trace` runs Phases 2 through 7 as an ordinary library slice with no
emission at all.** Its claims are all about functions in `src/trace/`,
implemented and validated there, so checks 10 and 11 are satisfied and Phase 7
passes. Then one hand commit lands the emission, the phase-policy answer from
Open Question 1, and the first five generated documents together, followed by a
hand gate run. Check 26 gates from that commit onward.

The consequence to state rather than discover: **this slice's Phase 7 gate does
not run check 26.** That much still stands. The sentence that followed it —
"the check is delivered by the commit after it," the same arrangement
`da047cd` used on `lld/outcome` for work no phase could write, order inverted
for the reason above — is superseded by `f7d6118`: the check is delivered by
change B's Phase 7 stop under `Step::Regen`, not by a standalone hand commit.

**3. The five first documents** — also superseded by `f7d6118`, per item 2's
marker above — generated by
`cargo test --lib -- --ignored regen` and committed in the same hand commit as
item 2. Three of the five create a `docs/intent/` directory that does not exist
yet (`cargo-lid-rs`, `lid-rs-shape`, `xtask`). They must never be hand-edited;
`regen` is the only writer, exactly as `.stderr` pins are only ever written by
`TRYBUILD=overwrite` (`docs/intent/publish/lld.md:83`).

**4. The README and pipeline amendments.** README §11.2 gains the
package-relative path, the plain-text locations in place of links, the
qualification on the wording-change guarantee, and the note that the shape and
conformance counts arrive with their producers; §11.1's tree line and check
26's row follow. `README.md` is at the workspace root, outside every crate, so
`seat_of` refuses it before any table (`policy.rs:106-115`) — a main-session
commit. Tenet 1 makes these doc bugs, and they are not optional: leaving §11.2
describing links this slice does not emit is the divergence tenet 1 exists to
prevent.

**Also worth sequencing:** `lld/graph--outcome-checks` is still pending — slice
19's `every_variant_has_a_claim` has not landed, and `lid-rs/src/graph/mod.rs`
still emits four tests. Item 2 touches the same macro. Whichever lands second
rebases onto the other; neither conflicts semantically.

**And a cascade inside item 2:** `graph/mod.rs:64-66` documents the macro as
expanding to "the three intent-graph tests", and `graph/lld.md`'s Shape row
says "four `#[test]` fns". Both are wrong the moment tests are added, and check
2 does not catch prose. Fix them in the same commit.

## Notes for Phase 5's red set

Five things a red test of this slice gets wrong by default.

1. **A claim implemented by data has no reachable red.** The document's
   location is the obvious candidate: written as `const DOCUMENT: &str`, a claim
   about it is correct from Phase 3 onward, its test is green before
   implementation, and `red_verdict` refuses it
   (`cargo-lid-rs/src/phase/mod.rs:912-919`). The Shape table therefore gives
   the location a function, `document_path`, which the const feeds — the same
   move `registry::canary::present` and `outcome::canary::present` already made
   for their slices. Phase 2 must not derive a claim whose only implementer
   would be the const.

2. **The empty-registry case is green without reaching a `todo!()`.** A test
   written as "no claims, so the empty document" can be satisfied by a `render`
   that returns early, and a `sections` that folds over nothing returns `vec![]`
   without calling anything. Every red test of the generator passes at least one
   `SpecMeta`. The claim most exposed to this is the one about a crate with no
   claims of its own rendering the empty document: write it with a `SpecMeta`
   belonging to *another* crate, so the filter has something to reject.

3. **Determinism is a claim and needs an assertion, not a comment.** Freshness
   is only meaningful if one registry renders one byte sequence, and `linkme`
   gives no ordering guarantee across link units. The generator sorts, and the
   test that says so must compare two renders of the same claims supplied in
   two different orders — not one render against a literal.

4. **The absence rule needs a real path, and only one item may touch the disk.**
   `committed` is the slice's only filesystem reader, so its two branches — a
   path that exists and a path that does not — are the only ones a red test
   cannot build from synthetic values. Redden it against a temporary directory,
   not against a path in the repository, and assert both branches: a missing
   file answers the empty string, and a present one answers its bytes. Every
   other leaf takes its input as a parameter and needs no disk at all.

5. **Check 12 will mutate the formatting leaves.** A row renderer whose test
   asserts only that the output is non-empty hands a surviving mutant to every
   `String::new()` substitution. Assert the row's content — the claim's name,
   the pattern, each citing item — not its length.

## Burn-down: the shape ramp's six rule-B findings

**Amendment 2026-09-23, shape ramp burn-down.** `lid-rs/docs/intent/shape.md`
reported nine findings for this slice; six are rule B (check 16), "Opaque
public surface": `citations`, `ledger`, `render`, `row`, `sections` and
`slice_of`, all in `lid-rs/src/trace/mod.rs`. The remaining three are rule V
(check 17/18, a denied `& str` spacing on `document_path` and `stale`) and are
**out of scope**: they need Stage 4's noun types, not this amendment.

**PO ruling: pin all six with `#[leaf]`.** Every one of the six is doc-linked
from a claim in this slice's own `lid-rs/src/trace/spec.rs`:
`citations` (`spec.rs:221,227,233,239`), `ledger` (`spec.rs:175,247,253`),
`row` (`spec.rs:129,196,201,207,213,219,225`), `sections`
(`spec.rs:24,35,154,160,166,173`) and `slice_of` (`spec.rs:167,182,188`).
`render` carries the same evidence twice over: it is doc-linked from this
slice's own `spec.rs` (`:34,104,109,114,121,127,133,140,147`) **and** from
another slice's, `lid-rs/src/graph/spec.rs:111,127`, **and** it is called
directly from another module, `lid-rs/src/graph/mod.rs:162,205,611,681`
(`crate::trace::render(...)`, inside `trace_is_stale` and
`write_trace_document`). A `grep -rn 'trace::<name>'` over the whole
workspace — not only `lid-rs` — turned up no reference in `cargo-lid-rs`,
`lid-rs-shape`, `lid-rs-pipeline`, `xtask` or any `intent_graph!()` expansion
for any of the six; the graph slice's own citations are the only cross-module
use, and they land on `render` alone. Every function still stays `pub` and
gets a bare `#[leaf]`: none of the six has a use that clears when made
private, because a claim doc-link forces `pub` on its own regardless of
whether anything else also uses the item.

**Rejected: a rule-B carve-out for a cited item.** Rule B's own document
states the rule with no such carve-out, and the mark this fix needs already
exists (the graph burn-down found it: `pub use ::lid_rs_macros::{flow,
leaf};`, `lid-rs/src/lib.rs:57`), so there is nothing left to build to avoid
it — the same rejection the graph and vocab burn-downs already recorded.

**Rejected: pinning everything.** Not a live alternative here, only a
symmetry check: pinning a function nothing needs `pub` for would publish a
surface nothing needs, which is not prose — it would just be hiding a rule-B
finding rather than answering it. Every one of the six survives that check on
its own evidence above, so nothing here is pinned merely to make the count
reach zero.

**Rejected: making the linked ones private.** Not available for any of the
six: each is cited by a doc link from a `spec.rs`, this slice's own or (for
`render`) another slice's, and a private item behind a public doc link would
fail `lid-rs`'s own `#![deny(rustdoc::private_intra_doc_links)]` (`lib.rs:3`).
There is no function among the six for which this alternative was live.

**The trace LLD's own Shape table states no visibility, so no row breaks.**
Its rows write the fully-qualified path form, `` `lid_rs::trace::render(...)
-> ...` ``, never `pub fn ...` — `pub` appears in no first cell. `ShapeAgrees`
(`cargo-lid-rs/src/lld_review/mod.rs:994`) confirms this is moot regardless:
it compares a row's `Fragment` (path, arguments, return) against a
`Declared` read by `lid_rs_shape::signatures`, and neither carries a
visibility field at all (`mod.rs:696-733`) — dropping `pub` on a function
changes no row's agreement, and adding `#[leaf]` changes none either, since
`#[leaf]` is an attribute, not a signature token. No row is affected by this
amendment.

**Verified before writing this document.** `use lid_rs::{implements, leaf};`
replaced the existing import in `lid-rs/src/trace/mod.rs`, and `#[leaf]` was
added directly below each of the six functions' `#[implements(...)]`
attribute and directly above each `pub fn`. `cargo check -q --all-targets`
exited 0; `cargo clippy -q --all-targets -- -D warnings` exited 0;
`RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -q --no-deps
--document-private-items -p lid-rs` exited 0 with empty stderr — no
`private_intra_doc_links` warning, confirming all six needed to stay `pub`.
`cargo run -q -p cargo-lid-rs -- shape` exited 0 and rewrote
`lid-rs/docs/intent/shape.md` to read `| trace | warn | 3 |` (was `| trace |
warn | 9 |`) with `| trace | 6 |` in the new Pinned table, and a fresh `cargo
run -q -p cargo-lid-rs -- shape 2>&1 | grep 'src/trace/'` printed only the
three out-of-scope rule-V lines — no rule-B finding left under this slice's
path. Both files were then restored with `git checkout --`.

**No claim changes, no behaviour change.** Each function's signature, body
and citations are unchanged; the mark changes no verdict
(`lid-rs-shape/src/lib.rs:210`). The Shape table above is unchanged: its six
rows for these functions already describe their behaviour and state no
attribute list for any item to update.

**Phases.** 1 (this amendment) → 7 (add the six `#[leaf]` marks and the
import, run the gate, commit; no Phase 2 claim edits, no Phase 3 skeleton, no
Phase 5 red set).

**This slice cannot flip to `deny` while it does.** Unlike `graph` and
`vocab`, whose counts reached 0, `trace`'s three rule-V findings survive this
amendment untouched — they need Stage 4's noun types, a later slice's work.
`trace` stays under `warn` in
`[workspace.metadata.lid_rs.shape.slices]` until that later amendment lands.

## Shape

| Item | Role |
|---|---|
| `lid_rs::trace::DOCUMENT` | The generated document's path relative to a package root: `docs/intent/trace.md`. Data, carrying no citation — the claim about where the document goes is cited on `document_path`, so that Phase 5 has a reachable red. |
| `lid_rs::trace::document_path(manifest_dir) -> PathBuf` | Work leaf: `DOCUMENT` joined onto the invoking package's manifest directory. The emitted tests pass `env!("CARGO_MANIFEST_DIR")`, which is what makes the document per-package without any setting being read. |
| `lid_rs::trace::render(crate_name, specs, impls, validations) -> Result<String, CanaryStripped>` | The whole document, for one crate. Canary-first, reusing the graph slice's [`CanaryStripped`](crate::graph::CanaryStripped): a stripped registry must not render the empty document, because `regen` would then erase a committed file. Below the guard it composes the header, the crate's ledger line and the sections — and holds **one** decision besides the guard: a crate whose own claims are none renders the empty string, not a header and a count line standing over no rows. An earlier draft of this row said it held no decision of its own, which the absence rule in the Decisions table contradicts; two branches is inside check 7's bound. |
| `lid_rs::trace::Section` | One slice's part of the document: the section name as the claim names spell it, **the claims in the order their rows are written**, and the section's `Ledger`. An earlier draft of this row said "the rows in order", which the code cannot honour: `sections` is handed no edge sets, so it can render no row. `render` holds the edges and turns each claim into a row. It borrows the registrations rather than copying them, so it carries a lifetime. |
| `lid_rs::trace::Ledger` | One count line's material: how many of a set of claims are controlled and how many are free. The shape a count section takes, defined here so the shape pass fills the same shape when it has a producer. |
| `lid_rs::trace::sections(crate_name, specs) -> Vec<Section>` | Work leaf: the current crate's claims, grouped by the slice their `Spec::NAME` spells, each group sorted by name and the groups sorted by section. Crate-scoped by `Spec::NAME` prefix, as `orphaned_specs` is. **`Vec`, not `impl Iterator`** — Phase 3 cannot skeleton an `impl Trait` return, since `!` does not implement `Iterator` and the workarounds fire denied lints. |
| `lid_rs::trace::slice_of(name) -> &str` | Work leaf: the segments of a `Spec::NAME` between the crate and the trailing `spec::<Name>` — `graph` from `lid_rs::graph::spec::X`, and empty from `cargo_lid_rs::spec::X`, which is a crate-root slice whose section takes the crate's name. Read from the name and never from `SpecMeta.file`, so the document assumes nothing about the layout. |
| `lid_rs::trace::row(meta, impls, validations) -> String` | Work leaf: one claim's row — its name, its pattern, whether it is controlled or free, its implementing items and its validating items, each with `file:line` as plain text. No links; see the Decisions table. |
| `lid_rs::trace::citations(spec_name, edges) -> Vec<String>` | Work leaf: the items in `edges` citing `spec_name`, formatted `item (file:line)`, sorted. One function for both edge sets, which is why it takes the set rather than an `EdgeKind`. |
| `lid_rs::trace::ledger(specs) -> Ledger` | Work leaf: the controlled and free counts over a set of claims, read from `meta.claim.language`. The one ramp count the registry can answer today. |
| `lid_rs::trace::committed(path) -> String` | Work leaf: the document as it stands, or the empty string where there is none. The **only** item that reads the filesystem, and it exists because the absence rule is a decision of this slice and had nowhere else to live: `read_to_string(path).unwrap_or_default()` written in the caller would put a governing decision inside the emitted test, which is uncited, in the graph slice's module, and lands after this slice's Phase 7 — so checks 10 and 11 would name the claim an orphan. Reading a path that is not there is also the one branch of this slice a synthetic input cannot produce. |
| `lid_rs::trace::stale(generated, committed) -> Option<String>` | Work leaf: check 26's verdict — `None` when the two agree, and otherwise a message naming the first line that differs and the command that repairs it. An absent file is passed as the empty string by the caller, so absence is staleness only when something was generated. |
| `intent_graph!()`'s freshness test | Renders, reads `document_path`, and asserts `stale` is `None`. Plain and uncited, as every emitted test is. Lands in `lid-rs/src/graph/mod.rs` by hand, after this slice's Phase 7. |
| `intent_graph!()`'s `regen` test | `#[ignore]`d, so `cargo test --lib` never writes into a source tree; renders and writes `document_path`. Run as `cargo test --lib -- --ignored regen`, which regenerates every member's document in one invocation. Lands in the same hand commit — **superseded by `f7d6118`: no hand commit lands it; it runs as `Step::Regen` in the Phase 7 gate floor, landing with change B's Phase 7 stop instead (see "Settled: how a phase keeps `trace.md` fresh," above).** |
| `trusted(specs, impls, validations) -> Result<(), CanaryStripped>` | The canary refusal, as a leaf rather than inline. `render` returns what it answers. It is a leaf and not a guard written into `render` because a refusal written inline is implemented before Phase 5 can redden it, and check 12 would have no item to mutate for it. |
| `header() -> &'static str` | The document's opening, including the qualification that a free claim's row holds none of its wording. A function and not a `const` for the reason `document_path` is a function and `DOCUMENT` is not: a claim whose only implementer is data can never be red. |
| `document_text(parts, impls, validations) -> String` | The order the document is read in — the header, the crate's ledger line, then the sections. One of the two placement decisions `render` was carrying. |
| `section_text(part, impls, validations) -> String` | A section's own order — its name, its ledger below that name, its rows below that. The other placement decision, at the other scope. Two items because two claims are about two scopes. |
| `ledger_line(counts) -> String` | The one place a count line is written, so a section's line and the crate's line are one answer. **This is the shape this slice owes the shape ramp**: `Claims: N controlled, N free, N total.` Its total is a sum over the categories the `Ledger` lists rather than an addition of two counts — the binary form leaves check 12 a surviving `+`-to-`*` mutant, because the tests that pin a count line call this function themselves and so mutate both sides of their own comparison. |
| `section_name(crate_name, spec_name) -> &str` | The crate-root branch: a claim whose slice is empty takes the crate's name for its section. |
| `section(name, claims) -> Section` | One group's own order and its claim ledger. |
| `first_difference(generated, committed) -> Option<usize>` | Whether the two documents differ and where. Its loop is bounded by the lines and not by a counter its own body increments — the other form is a hang rather than a wrong answer, and check 12 reports that as a TIMEOUT an hour later. |
| `repair_message(line) -> String` | What to tell the reader: the line at which they differ and the command that regenerates the document. |

**The last eight rows were added by Phase 4's descent (`6e7945d`) and are private to
the module.** The rows above them are the surface the thirty claims cite; these are what
the descent found beneath that surface. The table names them so that it describes the
slice rather than only its citations — Phase 7 checks that every identifier here resolves
in `src/`, and nothing checks the converse, so an under-specified table is the failure
mode to guard against by hand.

Every function above is parameterized over slices, as the graph slice's are, so
each failure branch is an ordinary unit test with synthetic inputs while the
emitted tests apply the same functions to the real registries. `committed` is
the single exception and the single item that touches the disk, which is what
makes the absence rule reachable from a test at all.

**A note on the public surface, corrected at Phase 3 — superseded by the shape
ramp burn-down, below.** This note originally recorded that rule B — "every
`pub fn` in a slice's `mod.rs` is flow, or carries `#[leaf]`" — had no escape
hatch: `#[flow]` and `#[leaf]` did not yet exist in `lid-rs-macros`, so rule B
did not fire. Both marks exist now (`pub use ::lid_rs_macros::{flow, leaf};`,
`lid-rs/src/lib.rs:57`), rule B fires on this slice as of `048f0c5`, and "the
shape ramp's six rule-B findings" (below) is where the six work leaves this
note's earlier draft worried about were pinned.

An earlier draft of this note promised the public surface would be "kept
flow-shaped where it is public". **It is not, and it cannot be.** All eleven
items are `pub`, seven of them work leaves, because the thirty claims link to
them from the public `spec` module and a public doc linking a private item
would fail `lid-rs`'s own `#![deny(rustdoc::private_intra_doc_links)]`
(`lib.rs:3`). The same is already true of the graph and outcome slices. `#[leaf]` is what the
options below settled on, not a still-open choice.

**A note on doc links in this document.** The one intra-doc link above,
[`CanaryStripped`](crate::graph::CanaryStripped), resolves only once
`src/trace/mod.rs` includes this file — hand-landing item 1. Until then nothing
includes the document and check 2 does not see it; from that commit onward it
must resolve, so no further link may be written against a type this slice has
not yet created.

## References

- README [§11.2](https://bradvoth.github.io/lid-rs/spec/layout.html) — the five
  reading surfaces, the tool-output paragraph this slice implements, and the
  site it defers.
- README [§11.1](https://bradvoth.github.io/lid-rs/spec/layout.html) — the
  layout, and the rule that an intent document lives inside its package root.
- README [§3.7](https://bradvoth.github.io/lid-rs/spec/mapping.html) — the shape
  ramp whose committed-count condition this document is the other half of.
- README [§4.2](https://bradvoth.github.io/lid-rs/spec/gates.html) — the scoping
  note, and why a workspace-wide document cannot be produced from one binary.
- `lid-rs/src/graph/lld.md` — the pattern this slice follows in full: pure
  functions over slices, a `macro_rules!` emitter, uncited emitted tests,
  canary-first refusal.
- `lid-rs/src/registry/lld.md` — the triple, the canary, and `SpecMeta.name`'s
  join principle.
- `lid-rs-shape/src/lld.md` — slice 18, which handed this document the shape of
  a count section and is owed the shape pass's numbers back.
- `lid-rs/src/outcome/lld.md` — slice 19, for the settled precedent that a
  setting which cannot be read is not a setting, and for the ordering
  corrections this document tried to anticipate.
- `lid-rs-pipeline/docs/intent/pipeline.md` §5.1 — the `regen`, `graph` and
  `site` rows, and the invocation `regen` is specified as.

## Amendment 2026-09-27 (mark counts)

### Context

Owner decision Q17 A lands the bound's counted, never-rising marks —
`#[lid(untraced)]` on a parameter and `#[lid(untyped_error)]` on a fn — with
no bound and no burn-down yet. The PO split the mark vocabulary into three
changes, landed in order: `registry` (a new `MARKS` distributed slice and its
`Mark`/`MarkKind` record, landed at `a8bcc7e`, 0.3.69, with its own canary,
`registry::canary::mark_is_present`, and `CANARY_MARK_ITEM`); the
`#[implements]` mark registration in `lid-rs-macros` (in drafting on another
branch — zero real marks exist until it lands); and this change, `trace`,
which renders each crate's own mark counts beside the free count in its
`trace.md`, and nothing else. This change ONLY renders: the never-rising
ratchet over the counts is a later `phase`-slice change, reading the line
this change writes.

`render` keeps its signature and its body's own shape exactly as they stand
today: `crate_name`, `specs`, `impls`, `validations`, no fifth parameter, and
the same four statements — a bare, `?`-terminated call, a `let`-bound call, a
one-way `if` that returns early, and a tail call. It reads `crate::MARKS`
itself and passes it straight into the two calls that shape already makes
and that need it: `trusted` and `sections`. `crate::MARKS`, read from inside
this library, is already the whole binary's marks: `linkme` aggregates every
registration linked into one final binary into one static per crate root,
the same property that already lets `render`'s existing
`specs`/`impls`/`validations` parameters carry a consumer's whole registry
rather than only `lid-rs`'s own. No caller outside this file changes: the
graph slice's `trace_is_stale`, `write_trace_document`, and the
`intent_graph!()` macro they compose all keep calling `render` with the same
four arguments, untouched by this change, in a module no phase of this slice
may write (`cargo-lid-rs/src/phase/policy.rs`'s `own_table`).

The crate-scoping filter and the mark-to-section mapping both live inside
`sections`'s own existing bucketing loop, as a second `for` loop beside the
one it already runs for claims — not as separate helper functions, per PO
ruling 2026-09-27 (trace mark counts review) follow-up (ii); the rejected
alternative and its citation are in Decisions, below. Folding both
computations directly into `sections`'s own loop removes the classification
question entirely: the code reads exactly as a second, natural
filter-then-map loop beside the first, and `sections` is unconditionally
`leaf` on its own terms (two `for` loops, neither an admitted call form nor
F2's decision structure) for a reason that has nothing to do with what
either loop's body happens to contain.

A mark's item, unlike a claim's name, carries no `::spec::` marker to read a
slice from — it is `module_path!()` plus the marked item's own identifier,
the shape `Edge::item` already has. So a mark's own section is read against
the crate's *actual* section names (the ones its own claims fall into), the
longest matching one winning, so that a nested slice's marks are not
misattributed to a parent slice whose name also prefixes the same module
path — the base slice's own `slice_of` already answers a nested slice's
*claims* correctly this way, its own test pinning `vocab::lexicon`. A mark
matching none of those names, including one registered directly in the
crate's own root module, falls to the section named for the crate.

That fallback section may not already exist: a crate with no claim of its own
at the crate root — `lid-rs` today, among others — carries no section named
for the crate at all until a mark forces one. `sections` seeds one: after
building the claim groups, it adds an empty claim group for every mark-group
name the claim groups do not already hold (`claim_groups.entry(name).or_default()`
over `mark_groups.keys()`; only the crate section can be new this way, since
every other mark-group name was read out of `known`, which is drawn from the
claim groups themselves). Without the seed, a mark falling back to the crate
section would have no section to land in and would be dropped by
`mark_groups.remove(name).unwrap_or_default()` silently discarding it — lost
from its own section and from the crate-wide total alike, since that total is
re-flattened from `parts` (`document_text`'s own existing
`parts.iter().flat_map(|part| part.marks...)`, mirroring how the claim ledger
is already summed), and a mark in no part is a mark the flattening never
sees. With the seed, the fallback section is a real part of `parts` — empty of
claims, holding the mark — so `render`'s empty-document guard can no longer
read "no section exists" off `parts.is_empty()`; it reads "no section carries
a claim" off `parts.iter().all(|part| part.claims.is_empty())` instead, which
is what keeps `ACrateWithNoClaimsRendersTheEmptyDocument` true unchanged: a
crate with a mark and no claim still renders the empty document, since every
part still has empty claims — the mark is not silently dropped by `sections`,
it is simply not yet reachable by rendering to a page nothing else populates
(Deferred 3, below).

### Facts

Measured in a throwaway worktree branched from main `3182c8d`, implementing
"Design", above, exactly, with its own private `TMPDIR`; both removed
afterward. One commit stands on the throwaway branch, for `mutants
--diff-base main` to read a diff from; it never reaches this branch.

| Fact | Measured | Method |
|---|---|---|
| Trace claims before this amendment | 30 | `grep -c "derive(Spec)" lid-rs/src/trace/spec.rs` on the unmodified tree |
| Trace claims after this amendment | 42 | the same grep, in the spike |
| `render`'s own body: 4 statements, unchanged in kind and count | confirmed | diffed against `git show main:lid-rs/src/trace/mod.rs`'s own `render`: a bare `?`-terminated call, a `let`-bound call, a one-way `if`-return, a tail call, before and after |
| `document_text`'s own signature: unchanged | confirmed — `document_text(parts: &[Section<'_>], impls: &[Edge], validations: &[Edge]) -> String`, identical to main | the marks total it needs is re-flattened from `parts` (already carrying each section's own marks), the same mechanism the claims ledger already uses, so no new parameter was needed at all |
| `registry::canary::CANARY_MARK_ITEM` | `pub(crate)`, reached as `crate::canary::CANARY_MARK_ITEM` | `lid-rs/src/registry/canary.rs:24`; `crate::canary` is the crate-root re-export of `registry::canary` (`lib.rs:22`), so a `pub(crate)` item under it resolves anywhere in `lid-rs`, `trace/mod.rs` included |
| `registry::canary::mark_is_present` | `pub fn(marks: &[Mark]) -> bool` | `lid-rs/src/registry/canary.rs:55` |
| The real mark canary is registered unconditionally (not `#[cfg(test)]`) | confirmed | `lid-rs/src/registry/canary.rs`'s hand-registered `MARK` static, linked into every binary that links `lid-rs`, including this crate's own test binary |
| `graph::trace_is_stale`/`write_trace_document` call `trace::render` at exactly two sites, plus two in `graph`'s own tests | confirmed, unaffected by this change | `graph/mod.rs:162,205` (the two functions) and `graph/mod.rs:639,709` (`graph`'s own `#[cfg(test)]` module); `git diff main -- lid-rs/src/graph/` is empty after this amendment |
| No `#[path]` module and no slice with a nested `spec.rs` exists anywhere in the workspace today | confirmed | `grep -rn '#\[path'` (workspace-wide) empty of real, non-fixture hits; every slice's `spec.rs` sits at `<crate>/src/<slice>/spec.rs`, depth 2, the crate-root crates' own `src/spec.rs` at depth 1 |
| A crate-root slice's own claims **are** implemented by fns nested below the crate root | confirmed, real, not hypothetical | `cargo-lid-rs`'s own `## cargo_lid_rs` section names claims implemented by `cargo_lid_rs::mutants::fate_of`, `cargo_lid_rs::project::root` — plain source files at the crate root, not slices with their own `spec.rs` |
| `cargo lid-rs conform`, base tree | exactly 5 findings under `lid_rs::trace::spec::*`, all S2-noun, none touched by this amendment | `cargo run -q -p cargo-lid-rs -- conform` on the unmodified tree |
| `cargo lid-rs conform`, this amendment | the same 5 findings, same claims, none added | `cargo run -q -p cargo-lid-rs -- conform` in the spike, diffed line-by-line against the unmodified tree's run |
| A one-statement `for` loop written specifically to force `leaf`, or a `.unwrap_or("")` literal argument written specifically to trip F3/F5, are both classifier-steering | ruled by the PO, citing the standing Decision "No classifier-steering" (`cargo-lid-rs/src/conformance/lld.md:3115`) | a rejected design built exactly these two constructs as standalone functions (`scoped_marks`, `mark_section_name`), each picked for its effect on the shape verdict rather than for what the code naturally does — see Decisions, below |
| `lid-rs` itself carries no claim at its own crate root today | confirmed | `lid-rs/src/spec.rs` does not exist, and `grep -c '^## lid_rs$' lid-rs/docs/intent/trace.md` on the unmodified tree is 0 — no section named for the crate stands in its own document |
| Folding both computations into `sections`'s own pre-existing `for` loop (a natural second loop beside the first, not a construct chosen for its classification) keeps `sections` unconditionally `leaf` for a reason unrelated to either loop's contents | confirmed by reading `lid-rs-shape/src/rule.rs` directly | a `for` loop is neither an admitted call form (`is_admitted_statement`) nor the two-way decision structure F2 admits (`is_decision_structure`), so `fails_f1` is true for any body holding one, regardless of what the loop's own body does — the identical reasoning that already makes `sections`'s pre-existing claims-bucketing loop `leaf` |
| `cargo lid-rs shape`, base tree | 3 warn-level (rule V) findings in `lid-rs/src/trace/` (`document_path` ×1, `stale` ×2); Pinned 6 | `cargo run -q -p cargo-lid-rs -- shape` on the unmodified tree |
| `cargo lid-rs shape`, this amendment | the same 3 warn-level findings, same three lines, none added; Pinned 7 (+1: `mark_ledger` newly `#[leaf]`, mirroring `ledger`'s own mark, since a struct-literal tail statement fails F1 unconditionally and is a public leaf in this slice's `mod.rs`) | `cargo run -q -p cargo-lid-rs -- shape` in the spike, diffed line-by-line against the unmodified tree's run — `Findings` unchanged, `Pinned` the only row that differs |
| Every section of all five regenerated `trace.md` documents (23 sections total) parses under the real `slice_sections`/`free_count_in_section` — not a reimplementation of them | confirmed by a throwaway `#[test]` added inside `cargo-lid-rs/src/phase/mod.rs`'s own existing `mod tests`, calling those two functions by name over `include_str!` of the five real, freshly regenerated documents, then removed once measured | 0 parse failures, 23 sections total (`lid-rs` 9, `cargo-lid-rs` 11, `lid-rs-shape` 1, `lid-rs-pipeline` 1, `xtask` 1); the new `Marks: ` line sits after the `Claims: ` line `free_count_in_section` reads by prefix search, never at a fixed offset, so it is not read as part of any slice's free count |
| `cargo check`/`cargo clippy -D warnings`/the doc gate, in the spike | all exit 0, both `-p lid-rs` and workspace-wide (`--all-targets`) | `cargo check -q -p lid-rs --all-targets`; `cargo check -q --all-targets`; `cargo clippy -q -p lid-rs --all-targets -- -D warnings`; `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -q -p lid-rs --no-deps --document-private-items` — no private-link fix was needed (no doc comment links a private helper, since every removed helper's name is unreferenced by any surviving doc comment) |
| `cargo test -q --lib -p lid-rs trace::` | 42 passed, 0 failed | run directly against the spike's `trace` module alone |
| `cargo test -q --lib --workspace --no-fail-fast`, after regenerating all five documents | all green: `cargo-lid-rs` 855, `lid-rs` 168, `lid-rs-pipeline` 23, `lid-rs-shape` 41, `xtask` 10 (each with 1–2 ignored); one further, empty test binary (0 tests, 0 failed) | first run (before regenerating) failed exactly one test per crate, `intent_graph::trace_document_is_fresh`, for the expected reason (Validation, below); regenerated, then re-ran clean, exit 0 |
| `cargo lid-rs mutants --diff-base main`, this amendment, one spike commit against confirmed-unchanged main (`3182c8d`) | **18 total, 16 caught, 2 unviable, 0 survived**, exit 0 — see Check 12 | `TMPDIR=<private> cargo run -q -p cargo-lid-rs -- mutants --diff-base main`, working tree clean (`git status --short` empty) before running |
| A crate with `#[implements]` fns but no claims of its own | measured: none of the five library crates today | `grep -c "derive(Spec)"` over each crate's own `spec.rs`/`src/*/spec.rs` files: all five are non-zero |
| The twelve claim structs, extracted verbatim from this document's own "Phase 2: exact text" (doc lines, `#[derive(Spec)]` and struct line, nothing else) and appended to a fresh `spec.rs` | compiles clean, no fix needed to any of the twelve: `` Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.84s ``, exit 0 | a throwaway worktree branched from main `3182c8d`, appended after `AStaleDocumentsMessageNamesTheRegenCommand`, fresh `TMPDIR`: `TMPDIR=<private> cargo check -p lid-rs --lib`, worktree removed after |

### Design

```rust,ignore
/// One count line's mark-side material: how many of a crate's own marks carry
/// each `MarkKind`, the canary mark always excluded.
///
/// A sibling of `Ledger`, not a widening of it: `Ledger`'s own count line
/// already means "claims, by language," with `total = controlled + free`, and
/// the two mark kinds are counted and burned down independently (owner
/// decision Q17 A) — a third field on `Ledger` would either redefine `total`
/// or add a number nothing reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MarkLedger {
    /// How many of the marks carry `MarkKind::Untraced`.
    pub untraced: usize,
    /// How many of the marks carry `MarkKind::UntypedError`.
    pub untyped_error: usize,
}

// ---- `Section`: the existing struct, two fields added, nothing else disturbed --

/// One slice's part of the document: the section's name, the claims it holds in
/// the order their rows are written, and the section's own `Ledger`.
///
/// The claims are borrowed from the registrations `sections` was given, which
/// is why the type carries their lifetime: a `SpecMeta` is neither `Clone` nor
/// `Copy`, and copying one here would be a second answer to what the registry
/// already holds.
///
/// The claims and not their rendered rows: `sections` is given no citation
/// edges, so it cannot render a row at all. `render` passes each of these to
/// `row` with the edges it holds.
#[derive(Debug, Traceable)]
pub struct Section<'a> {
    /// The section's name, as the claims' own names spell the slice — the
    /// crate's name where that spelling is empty.
    pub name: String,
    /// The claims of this section, in the order their rows are written.
    pub claims: Vec<&'a SpecMeta>,
    /// The `ledger` of exactly the claims above.
    pub ledger: Ledger,
    /// The marks `sections` placed in this section.
    pub marks: Vec<&'a Mark>,
    /// The `mark_ledger` of exactly the marks above.
    pub mark_ledger: MarkLedger,
}
```

The struct's own top doc comment is left exactly as it stands on the
unmodified tree — it names the pre-amendment three fields only, and this
amendment does not reword it: the sentence's own claim, "the section's name,
the claims it holds in the order their rows are written, and the section's
own `Ledger`," stays true of the struct's first three fields, and the two
new fields carry their own doc comments instead of being folded into it.

```rust,ignore
// ---- `render`: unchanged signature AND unchanged body shape -------------

/// The whole document for one crate, rendered from that crate's
/// registrations. Canary-first over both canaries: a registry whose triple or
/// whose mark is stripped renders as a crate with no claims, and regenerating
/// from that would erase every row of a committed file while check 26
/// demanded the erasure — refused with `CanaryStripped` rather than answered.
///
/// Below the guard it composes the header, the crate's ledger and mark lines
/// over all the crate's claims and marks, and one part per `Section`, each
/// naming its own `Ledger` and `MarkLedger` and carrying the `row` of every
/// claim in it. Its one other decision is the empty case: a crate whose own
/// claims are none renders the empty string even where it holds a mark, not a
/// header standing over no rows.
///
/// Parameterized over the claim, implementation and validation slices as
/// before, so every branch but the marks is reachable from synthetic
/// registrations. The marks are the one exception: this function alone reads
/// `crate::MARKS` directly rather than taking it as a parameter, so its own
/// tests reach that branch through a mark this slice's own test module
/// hand-registers, on the mark canary's own precedent.
#[implements(
    spec::RenderRefusesAStrippedRegistry,
    spec::ACrateWithNoClaimsRendersTheEmptyDocument,
    spec::TheHeaderNamesThatAFreeClaimsRowHoldsNoWording,
    spec::TheDocumentNamesEverySectionItsClaimsFallInto,
    spec::TheDocumentCarriesTheRowOfEveryClaimOfTheCrate,
    spec::TheDocumentNamesEachSectionsLedgerBelowThatSectionsName,
    spec::TheDocumentNamesTheLedgerOfAllItsClaimsAboveItsSections,
    spec::TheDocumentNamesTheCratesMarksAboveItsSections,
    spec::TheDocumentNamesEachSectionsMarksDirectlyBelowItsClaimLedger,
    spec::RenderComposesFromTheMarksLinkedIntoTheBinary,
    spec::OneRegistryRendersOneDocumentWhateverItsOrder,
)]
#[leaf]
pub fn render(
    crate_name: &str,
    specs: &[SpecMeta],
    impls: &[Edge],
    validations: &[Edge],
) -> Result<String, CanaryStripped> {
    trusted(specs, impls, validations, &crate::MARKS)?;
    let parts = sections(crate_name, specs, &crate::MARKS);
    if parts.iter().all(|part| part.claims.is_empty()) {
        return Ok(String::new());
    }
    Ok(document_text(&parts, impls, validations))
}

/// A registry whose spec/impl/validation triple, or whose mark, is absent was
/// stripped by the linker or never populated. Settled over both canaries at
/// once.
#[implements(spec::RenderRefusesAStrippedRegistry, spec::MarksWithoutTheCanaryAreRefused)]
fn trusted(
    specs: &[SpecMeta],
    impls: &[Edge],
    validations: &[Edge],
    marks: &[Mark],
) -> Result<(), CanaryStripped> {
    (canary::triple_is_present(specs, impls, validations) && canary::mark_is_present(marks))
        .then_some(())
        .ok_or(CanaryStripped)
}

// ---- `document_text`/`section_text`: unchanged signatures ---------------

#[implements(
    spec::TheHeaderNamesThatAFreeClaimsRowHoldsNoWording,
    spec::TheDocumentNamesTheLedgerOfAllItsClaimsAboveItsSections,
    spec::TheDocumentNamesTheCratesMarksAboveItsSections,
    spec::TheDocumentNamesEverySectionItsClaimsFallInto,
    spec::TheDocumentCarriesTheRowOfEveryClaimOfTheCrate,
)]
fn document_text(parts: &[Section<'_>], impls: &[Edge], validations: &[Edge]) -> String {
    let claims: Vec<&SpecMeta> = parts.iter().flat_map(|part| part.claims.iter().copied()).collect();
    let marks: Vec<&Mark> = parts.iter().flat_map(|part| part.marks.iter().copied()).collect();
    let body: Vec<String> = parts.iter().map(|part| section_text(part, impls, validations)).collect();
    format!(
        "{}\n{}\n{}\n\n{}",
        header(),
        ledger_line(ledger(&claims)),
        marks_line(mark_ledger(&marks)),
        body.join("\n"),
    )
}

#[implements(
    spec::TheDocumentNamesEverySectionItsClaimsFallInto,
    spec::TheDocumentNamesEachSectionsLedgerBelowThatSectionsName,
    spec::TheDocumentNamesEachSectionsMarksDirectlyBelowItsClaimLedger,
    spec::TheDocumentCarriesTheRowOfEveryClaimOfTheCrate,
)]
fn section_text(part: &Section<'_>, impls: &[Edge], validations: &[Edge]) -> String {
    let rows: Vec<String> = part.claims.iter().map(|meta| row(meta, impls, validations)).collect();
    format!(
        "## {}\n\n{}\n{}\n\n| Claim | Pattern | Language | Implemented by | Validated by |\n\
         | --- | --- | --- | --- | --- |\n{}\n",
        part.name,
        ledger_line(part.ledger),
        marks_line(part.mark_ledger),
        rows.join("\n"),
    )
}

/// Mirrors `ledger_line`'s own shape rather than sharing it: the two counts
/// are never read together. Rendered with the zero count included, never a
/// line whose absence could mean either "no marks" or "not generated by a
/// version of this slice that counts them."
#[implements(
    spec::TheDocumentNamesEachSectionsMarksDirectlyBelowItsClaimLedger,
    spec::TheDocumentNamesTheCratesMarksAboveItsSections,
)]
fn marks_line(counts: MarkLedger) -> String {
    format!("Marks: {} untraced, {} untyped-error.", counts.untraced, counts.untyped_error)
}

// ---- `sections`: a second, natural loop beside the first ----------------

#[implements(
    spec::SectionsGroupTheCratesClaimsByTheirSlice,
    spec::SectionsScopeToTheCrateTheyWereGiven,
    spec::ACrateRootSlicesSectionIsNamedForTheCrate,
    spec::EachSectionCarriesTheLedgerOfItsOwnClaims,
    spec::MarksAreScopedToTheCrateTheyWereGiven,
    spec::TheCanaryMarkIsExcludedFromEveryCount,
    spec::ANestedSectionsMarkOutranksItsParent,
    spec::AMarkMatchingNoSectionFallsToTheCrateSection,
    spec::AMarkAtTheCrateRootFallsToTheCrateSection,
    spec::EachSectionCarriesTheMarkLedgerOfItsOwnMarks,
    spec::OneRegistryRendersOneDocumentWhateverItsOrder,
)]
#[leaf]
pub fn sections<'a>(crate_name: &str, specs: &'a [SpecMeta], marks: &'a [Mark]) -> Vec<Section<'a>> {
    let prefix = format!("{crate_name}::");
    let mut claim_groups: BTreeMap<&str, Vec<&'a SpecMeta>> = BTreeMap::new();
    for meta in specs.iter().filter(|meta| meta.name.starts_with(&prefix)) {
        claim_groups.entry(section_name(crate_name, meta.name)).or_default().push(meta);
    }
    let known: BTreeSet<&str> = claim_groups.keys().copied().collect();
    let mut mark_groups: BTreeMap<&str, Vec<&'a Mark>> = BTreeMap::new();
    for mark in marks.iter().filter(|m| m.item.starts_with(&prefix) && m.item != canary::CANARY_MARK_ITEM) {
        let after_crate = mark.item.strip_prefix(crate_name).and_then(|rest| rest.strip_prefix("::")).unwrap_or_default();
        let mark_section = known
            .iter()
            .copied()
            .filter(|&known_section| after_crate.starts_with(&format!("{known_section}::")))
            .max_by_key(|known_section| known_section.len())
            .unwrap_or(crate_name);
        mark_groups.entry(mark_section).or_default().push(mark);
    }
    for &name in mark_groups.keys() {
        claim_groups.entry(name).or_default();
    }
    claim_groups
        .into_iter()
        .map(|(name, claims)| {
            let marks = mark_groups.remove(name).unwrap_or_default();
            section(name, claims, marks)
        })
        .collect()
}

// ---- `section`/`mark_ledger`: each section's own mark ledger ------------

#[implements(
    spec::EachSectionCarriesTheLedgerOfItsOwnClaims,
    spec::EachSectionCarriesTheMarkLedgerOfItsOwnMarks,
    spec::OneRegistryRendersOneDocumentWhateverItsOrder,
)]
fn section<'a>(name: &str, mut claims: Vec<&'a SpecMeta>, marks: Vec<&'a Mark>) -> Section<'a> {
    claims.sort_by_key(|meta| meta.name);
    let counts = ledger(&claims);
    let mark_counts = mark_ledger(&marks);
    Section { name: name.to_string(), claims, ledger: counts, marks, mark_ledger: mark_counts }
}

/// Mirrors `ledger`'s own count over claims, and its own visibility and
/// `#[leaf]` mark: a single struct-literal tail statement fails F1
/// unconditionally (a struct literal is not a call form F1 admits) — the
/// same structural reason `ledger` itself is already marked, not a construct
/// chosen for the reason.
#[implements(spec::TheUntracedCountIsTheMarksOfThatKind, spec::TheUntypedErrorCountIsTheMarksOfThatKind)]
#[leaf]
pub fn mark_ledger(marks: &[&Mark]) -> MarkLedger {
    MarkLedger {
        untraced: marks.iter().filter(|m| m.kind == MarkKind::Untraced).count(),
        untyped_error: marks.iter().filter(|m| m.kind == MarkKind::UntypedError).count(),
    }
}
```

`MarkLedger` and `mark_ledger` are `pub`, mirroring `Ledger`/`ledger`'s own
visibility. No new private helper is added at all: the crate-scoping filter
and the mark-to-section mapping fold directly into `sections`'s own loop,
which already needed a `for` loop for the reason `sections`'s own
claims-bucketing does. Two rejected standalone extractions,
`scoped_marks` and `mark_section_name`, are recorded in Decisions, below,
along with why folding rather than extracting them is what "No
classifier-steering" (`cargo-lid-rs/src/conformance/lld.md:3115`) requires
here.

### Shape

`sections` was already, unconditionally, `leaf`: its pre-existing
claims-bucketing loop is a `for` loop, which is neither an admitted call
form nor F2's own decision structure, so `fails_f1` is true for the whole
body regardless of what else the body contains (`lid-rs-shape/src/rule.rs`'s
own `is_admitted_statement`/`is_decision_structure`, read directly, not
argued from prose). Adding a *second* `for` loop for the marks — reading
exactly as a natural second pass over a second input, the same shape the
first loop already has — changes nothing about that verdict: `sections`
stays `leaf`, for the identical, pre-existing reason. `render`'s one-way
`if`-return already fails F1 unconditionally the same way, unrelated to how
many arguments its calls carry. `trusted`'s parameter types remain
non-primitive regardless of verdict. `document_text`/`section_text` keep
their existing multi-statement bodies and unchanged signatures. `mark_ledger`
is a single struct-literal tail statement — not a call form F1 admits — so
it is unconditionally `leaf`, matching `ledger`'s own shape and its own
`#[leaf]` mark.

Measured: `lid-rs`'s warn-level Findings stay at exactly 3 — the same three
lines (`document_path` ×1, `stale` ×2) — because nothing this amendment adds
or widens is flow-verdict with a denied parameter. Pinned rises 6 → 7, from
the one new `#[leaf]` mark on `mark_ledger`; `phase-check 7`'s
`Step::ShapeCounts` refuses a per-slice *Findings* rise, not a Pinned rise,
so this is expected and non-blocking.

**Rejected: two separate helper functions, each shaped to force a `leaf`
verdict.** A prior draft extracted `scoped_marks` (written as a `for` loop
*specifically because* a `.filter().collect()` chain — the form its own body
would naturally take — classifies `flow` and trips rule V on its `&str`
parameter) and `mark_section_name` (its first statement built around
`.unwrap_or("")` *specifically because* a bare literal argument trips F3/F5
and forces `leaf`, where the equally natural `.unwrap_or_default()` would
not). Both measured shape-clean, but for the wrong reason: the standing
Decision "No classifier-steering" (`cargo-lid-rs/src/conformance/lld.md:3115`)
states plainly: "Choosing a construct because of its effect on
classification is evading rule V, not satisfying it — the same class as
suppressing a lint." That same row names exactly this pattern (an atypical
construct picked because of how the shape pass would read it) among the
forms it forbids, though its own three listed remedies (a domain type, the
value it was extracted from, or a named flow dispatcher) fit none of this
slice's leaves. The fix is the design in this section's own Design, above: fold
both computations into `sections`'s own pre-existing loop, which is already,
independently, unconditionally `leaf` — the remedy **PO ruling 2026-09-27
(trace mark counts review) follow-up (ii)** adds beside the standing row,
"fold ... into a function that is already leaf by its own nature."
No construct in either loop's own body was chosen for its effect on
classification; both read exactly as a natural, idiomatic second pass over a
second input would.

This informational note is not itself a Shape table: `lld_review` reads only
the document's first `## Shape` heading (above), never a `###` one, so
nothing here is a checked cell and no cell below is written as a linkable
fragment. `render` widens only its calls' own argument lists — its own
signature, body shape and shape verdict stay exactly as they are.
`document_text` and `section_text` gain no parameter at all: the mark total
is re-flattened from `parts`, which already carries it. `trusted`, `sections`
and `section` each widen by one parameter, `marks`. The base table's rows for
these three (above) stated their pre-amendment arity until Phase 3 landed
the widened signatures, so `ShapeAgrees` found them agreeing with the source
at every phase; a hand `phase 1:` commit made straight after Phase 3 then
wrote their target arity (Per-phase sequence, below) — the same second edit
this document's Shape table has needed before (`lid-rs/src/validate/lld.md`,
`enough_spans`'s own row). `marks_line`, `mark_ledger`, `Section.marks`,
`Section.mark_ledger` and `MarkLedger` are absent from the source until Phase
3, and are new rows in the base table (above) rather than widened ones.

### Phase 2: exact text

Append to `lid-rs/src/trace/spec.rs`, after the existing
`AStaleDocumentsMessageNamesTheRegenCommand` (the file's last struct), and
replace the module doc's "The claims below are those nine items, in that
order" with "those ten items" (`document_path`, `render`, `sections`,
`slice_of`, `row`, `citations`, `ledger`, `mark_ledger`, `committed`,
`stale`) — `mark_ledger` the only addition; every other new claim's `fn@`
actor is `render` or `sections`, already in the list, except
`MarksWithoutTheCanaryAreRefused`, which carries no `fn@` actor at all:
`trusted` is private, so a `fn@` link to it would fail `lid-rs`'s own
`#![deny(rustdoc::private_intra_doc_links)]` (`lib.rs:3`) — measured
directly, `cargo doc` exits 101 on that link. The claim instead binds
`Mark` as its subject, satisfying `derive(Spec)`'s own requirement that a
claim name its actor or its subject by a link, and `trusted` appears in the
trigger as plain text:

```rust,ignore
// ---- `render`: the mark count, drawn from the marks linked into the binary --

/// When [`render`](fn@crate::trace::render) is given a crate's registrations,
/// the marks its document counts shall be drawn from every mark linked into
/// the binary.
#[derive(Spec)]
pub struct RenderComposesFromTheMarksLinkedIntoTheBinary;

// ---- `trusted`: the mark canary's own refusal --------------------------------

/// When `trusted` is given [`Mark`](crate::Mark)s without the mark canary,
/// it shall refuse with [`CanaryStripped`](crate::graph::CanaryStripped).
#[derive(Spec)]
pub struct MarksWithoutTheCanaryAreRefused;

// ---- `document_text`/`marks_line`: the crate's own mark line -----------------

/// When [`render`](fn@crate::trace::render) is given a crate's registrations,
/// the document it carries shall name the crate's own mark count above its
/// first section.
#[derive(Spec)]
pub struct TheDocumentNamesTheCratesMarksAboveItsSections;

// ---- `section_text`/`marks_line`: each section's own mark line ---------------

/// When [`render`](fn@crate::trace::render) is given a crate's registrations,
/// the document it carries shall name each section's own mark count directly
/// below that section's claim ledger.
#[derive(Spec)]
pub struct TheDocumentNamesEachSectionsMarksDirectlyBelowItsClaimLedger;

// ---- `sections`: the crate scope and the canary exclusion -----------------

/// When [`sections`](fn@crate::trace::sections) is given a mark registered by
/// another crate, the sections it carries shall not carry that mark.
#[derive(Spec)]
pub struct MarksAreScopedToTheCrateTheyWereGiven;

/// When [`sections`](fn@crate::trace::sections) is given the mark canary, the
/// sections it carries shall not carry that mark.
#[derive(Spec)]
pub struct TheCanaryMarkIsExcludedFromEveryCount;

// ---- `sections`: the mapping --------------------------------------------------

/// When [`sections`](fn@crate::trace::sections) is given a mark whose module
/// path matches more than one of the crate's own section names, the section
/// it carries that mark in shall be the longest of those names.
#[derive(Spec)]
pub struct ANestedSectionsMarkOutranksItsParent;

/// When [`sections`](fn@crate::trace::sections) is given a mark in a module
/// below the crate's root that matches none of the crate's own section names,
/// the section it carries that mark in shall be named for the crate it was
/// given.
#[derive(Spec)]
pub struct AMarkMatchingNoSectionFallsToTheCrateSection;

/// When [`sections`](fn@crate::trace::sections) is given a mark registered
/// directly in the crate's own root module, the section it carries that mark
/// in shall be named for the crate it was given.
#[derive(Spec)]
pub struct AMarkAtTheCrateRootFallsToTheCrateSection;

// ---- `sections`/`section`: each section's own mark ledger --------------------

/// When [`sections`](fn@crate::trace::sections) is given marks falling into
/// one of the crate's own sections, the mark count that section carries
/// shall be exactly those marks, by their own kind.
#[derive(Spec)]
pub struct EachSectionCarriesTheMarkLedgerOfItsOwnMarks;

// ---- `mark_ledger`: the two mark counts, mirroring `ledger` ------------------

/// When [`mark_ledger`](fn@crate::trace::mark_ledger) is given marks, the
/// untraced count it carries shall be how many of them carry
/// [`MarkKind::Untraced`](crate::MarkKind::Untraced).
#[derive(Spec)]
pub struct TheUntracedCountIsTheMarksOfThatKind;

/// When [`mark_ledger`](fn@crate::trace::mark_ledger) is given marks, the
/// untyped-error count it carries shall be how many of them carry
/// [`MarkKind::UntypedError`](crate::MarkKind::UntypedError).
#[derive(Spec)]
pub struct TheUntypedErrorCountIsTheMarksOfThatKind;
```

Twelve claims, all pasted at once. No existing claim's text is reworded, and
no `[Section]`/`[Mark]` doc link stands as any trigger's subject: `conform`'s
S2-noun binds a claim's subject from the first doc-linked type after its
trigger's actor, checked against that actor's own parameter or receiver
types, and every claim above names its input in plain English for exactly
this reason — mirroring `TheDocumentCarriesTheRowOfEveryClaimOfTheCrate`'s
own form, which links no noun either and carries none of the base's five
pre-existing findings. Measured directly (`cargo run -q -p cargo-lid-rs --
conform` in the spike): exactly the same five pre-existing findings as the
unmodified tree, none of the twelve above among them. The claims themselves
compile exactly as written above, verbatim, once pasted into `spec.rs` —
Facts, above.

The two `[MarkKind::...]` links inside `TheUntracedCountIsTheMarksOfThatKind`/
`TheUntypedErrorCountIsTheMarksOfThatKind` stand in the RESPONSE clause,
after "it shall carry" — not immediately after the trigger's own actor-verb —
so S2-noun does not bind them as the checked subject, the same position the
base's own `TheControlledCountIsTheClaimsHeldToTheLanguage` already uses for
its own `[Language::Controlled]` link.

`AMarkMatchingNoSectionFallsToTheCrateSection`'s trigger is narrowed to "a
mark in a module below the crate's root" rather than merely "matches none of
the crate's own section names": an unqualified "matches none" would also be
true of a mark registered directly at the crate's own root — no module
segment at all — which is exactly the case
`AMarkAtTheCrateRootFallsToTheCrateSection` covers. Without the narrowing the
two triggers overlap on that one case; with it, a crate-root mark satisfies
only the second claim, and a mark below the root that matches nothing
satisfies only the first — no boundary is claimed twice.

`MarksAreScopedToTheCrateTheyWereGiven` and `TheCanaryMarkIsExcludedFromEveryCount`
both say "the sections it carries shall not carry that mark" rather than "it
shall not carry a section for that mark": `sections` may still return a
section by that name — seeded for some other mark, or already holding claims
of its own — so what a foreign or canary mark is excluded from is the
sections' own `.marks` field, not the existence of a section at all.

Every mark-scoping and mark-mapping claim's fn@ actor is `sections`, the only
function that carries any of this logic — no dual citation with a second
function is needed, since none exists.

### Validation

`MarkLedger`, `Section.marks` and `Section.mark_ledger` are data — true from
the skeleton onward, so no test of a field alone is written; the twelve
claims above are each validated by one `#[validates]` unit test, following
this file's own habits (a fixture that varies only the dimension a claim
speaks to; content asserted, never only "something rendered"; a position
claim compared as two offsets, or as adjacent lines, in one rendered
document).

Since `render`'s own signature never changes, it cannot be handed synthetic
marks at all — it always reads the real `crate::MARKS`. Proving it actually
composes from that static, rather than merely tolerating the mark canary
being the only thing in it, needs a real mark this slice's own tests put
there: one `#[cfg(test)]` fixture mark, hand-registered in `trace`'s own test
module on the mark canary's own precedent (`registry::canary.rs`), under
`item = "fixture_crate::greeter::marked"` — a crate prefix (`fixture_crate`)
no real member of this workspace is named, so the fixture mark never reaches
any of the five committed documents, only this crate's own test binary.
`RenderComposesFromTheMarksLinkedIntoTheBinary` is validated by registering a
synthetic claim under the same `fixture_crate::greeter::` prefix and calling
`render("fixture_crate", ...)`, asserting the document reads
`Marks: 1 untraced, 0 untyped-error.` — a count `render` could only produce by
reading the real `crate::MARKS`, since nothing else handed it a mark.
`MarksWithoutTheCanaryAreRefused` describes `trusted`, not `render`: the
mark canary is permanent in every real binary this crate links, so
`render`'s own trigger ("the mark canary is absent") can never occur
through any test that calls `render` itself, only through `trusted`,
the parameterized leaf, called directly with the founding triple present and
`marks: &[]`. `render`'s own real-binary refusal is covered by composition
instead, not by a claim of its own: `RenderRefusesAStrippedRegistry`'s
existing render-level validator fails if `render` ever stops calling
`trusted`, and every other `render` test fails the same way if `render` ever
handed `trusted` a marks slice without the canary, since `trusted`'s own
refusal would then fire before any of them could observe a document.

Every mark-scoping and mark-mapping claim is validated by calling `sections`
directly and inspecting the resulting `Vec<Section<'_>>` — never a
standalone helper, since none exists any more:

- `TheDocumentNamesTheCratesMarksAboveItsSections`: `three_sections()` with
  three synthetic marks — two `Untraced` under `greeter`'s own module (one on
  `GREETER_MARK`'s own item, a second built by struct update from that same
  mark with only `item` differing, `lid_rs::greeter::also_marked`) and one
  `UntypedError` on `counter`'s — giving the crate total `{2, 1}`, unique
  among every section's own line (`greeter`'s own `{2, 0}`, `counter`'s
  `{0, 1}`, `registry`'s `{0, 0}`) and, unlike a symmetric `{1, 1}`, unchanged
  by swapping its own two fields: a `document_text` that passed
  `MarkLedger { untraced: m.untyped_error, untyped_error: m.untraced }` to
  `marks_line` in place of `mark_ledger(&marks)` would print
  `"Marks: 1 untraced, 2 untyped-error."`, a different string, where the
  two-mark fixture's symmetric total would have printed the same bytes
  either way. Called as `document_text(&sections(CRATE, &three_sections(),
  &marks), &edges, &edges)`, `edges` the fixture's own `canary_edges()`,
  directly (never `render`, so the marks are the fixture's own, not the real
  static's). The crate line is found by
  `.find("Marks: 2 untraced, 1 untyped-error.")` and compared against the
  first section heading's own offset, unchanged from before.
- `TheDocumentNamesEachSectionsMarksDirectlyBelowItsClaimLedger`:
  `three_sections()` with two synthetic marks, one `Untraced` on `greeter`'s
  own item and one `UntypedError` on `counter`'s, called the same way. The
  `greeter` section's own mark line is compared against its claim ledger's
  offset plus length, asserting the one byte between them is exactly `"\n"`
  — adjacency, not merely "somewhere after". The same case also locates the
  all-zero `registry` section by finding its own `` `## registry` `` heading
  (`three_sections()`'s one section with neither an `Untraced` nor an
  `UntypedError` mark placed in it) and asserts that section's own slice of
  the document contains `Marks: 0 untraced, 0 untyped-error.`, so a section
  with no marks still names the pair rather than omitting the line.
- `MarksAreScopedToTheCrateTheyWereGiven`: a foreign-crate mark built by
  struct update from a counted one, `item` the only field that differs —
  `sections(CRATE, &three_sections(), &marks)`'s own returned parts, flattened
  over every `part.marks`, carry only the counted one's item, so a scope
  filter that let the foreign mark through would fail this assertion rather
  than pass it vacuously. Measured by `cargo mutants` (Check 12, below): the
  crate-prefix filter's own `&&` and `!=` mutants are both caught.
- `TheCanaryMarkIsExcludedFromEveryCount`: the real mark canary's own item
  (`canary::CANARY_MARK_ITEM`), built by struct update from a counted mark of
  the same kind so only identity — never kind — tells them apart, alongside
  that counted mark — the same flattened check carries only the counted
  one's item.
- `ANestedSectionsMarkOutranksItsParent`: two claims, one in `vocab`, one in
  the nested `vocab::lexicon` (the same name `SLICES[1].0` pins), so `known`
  holds both names; a mark under `vocab::lexicon` lands in the
  `vocab::lexicon` section and not `vocab`, checked on both sections at once.
- `AMarkMatchingNoSectionFallsToTheCrateSection`/`AMarkAtTheCrateRootFallsToTheCrateSection`:
  the same fixture, `GREETING` alone — deliberately **without** a crate-root
  claim, so the crate-named section exists only if `sections` seeds it —
  varying only the mark's own item: one under a module matching no known
  section (`lid_rs::no_such_slice::marked`), one with no module segment
  beyond the crate at all (`lid_rs::marked`). Each asserts the crate-named
  section was seeded (`claims` empty) and holds exactly the fallback mark —
  exercising the seeding fix directly, since without it neither mark would
  land anywhere: it would be removed from `mark_groups` by
  `.remove(name).unwrap_or_default()` finding no matching claim group, and
  silently dropped.
- `EachSectionCarriesTheMarkLedgerOfItsOwnMarks`: two marks of different
  kinds in two different sections — `greeter`'s `{1, 0}` and `counter`'s
  `{0, 1}`, with `registry`'s own `MarkLedger::default()` — each asserted
  present and neither carrying the other's.
- `TheUntracedCountIsTheMarksOfThatKind`/`TheUntypedErrorCountIsTheMarksOfThatKind`:
  `mark_ledger` called directly, three marks, two of one kind and one of the
  other, the imbalance reversed between the two tests — an even split would
  let `==` and `!=` agree by accident on the count.

`OneRegistryRendersOneDocumentWhateverItsOrder`'s existing test needs no
change at all: it calls `render` with two orderings of the same claims, and
`render`'s own marks are the real, un-reorderable `crate::MARKS`, constant
across both calls regardless of claim order.

`sections`'s four existing calls (`sections(CRATE, &specs)`,
`lid-rs/src/trace/mod.rs:800,816,830,843` on the unmodified tree) each gain a
third argument, `&[]` — the only edit any pre-existing test needs, since none
of the four claims those tests validate is about marks at all. **Landed at
Phase 3**, in the same commit that widens `sections`'s signature, not at
Phase 5: `phase-check 3`'s own `cargo check --all-targets --locked`
(`cargo-lid-rs/src/phase/mod.rs:1470,1645`) compiles the test target, so an
unwidened call is an E0061 immediately, one phase earlier than a fixture
edit could otherwise wait for. A fixture edit to already-gated tests, not a
new claim, all the same.

Nothing here touches `registry_dump_for_tooling`: it emits four line kinds
(`SPEC`, `CLAIM`, `IMPL`, `VALID`) and this change adds no new registry, only
a new reader of an existing one (`MARKS`, landed by the registry change).

Freshness (`intent_graph::trace_document_is_fresh`) goes red from Phase 2
onward, once the claim count changes, and panics from Phase 3 onward, once
`sections`/`trusted`/`mark_ledger` reach a `todo!()`, for all five library
members — expected, per the rule that the gate is red between Phases 3 and
5, and it closes only at the PO's own pre-commit regen (Per-phase sequence,
below). Measured directly: the full workspace test suite
(`cargo test --lib --workspace --no-fail-fast`) failed exactly one test per
crate (the freshness test) before regenerating, and passed clean —
`cargo-lid-rs` 855, `lid-rs` 168, `lid-rs-pipeline` 23, `lid-rs-shape` 41,
`xtask` 10, each green, immediately after.

### Check 12 (per function, measured against `main`)

Each new or changed function's `#[implements]` list: `render` cites the
triple-canary claim, the empty-document claim, the header claim, four
placement claims, `RenderComposesFromTheMarksLinkedIntoTheBinary` and the
order claim; `trusted` cites both canary claims, `RenderRefusesAStrippedRegistry`
and `MarksWithoutTheCanaryAreRefused`; `sections` cites the four base
claims, `MarksAreScopedToTheCrateTheyWereGiven`,
`TheCanaryMarkIsExcludedFromEveryCount`, `ANestedSectionsMarkOutranksItsParent`,
`AMarkMatchingNoSectionFallsToTheCrateSection`,
`AMarkAtTheCrateRootFallsToTheCrateSection`,
`EachSectionCarriesTheMarkLedgerOfItsOwnMarks` and the order claim; `section`
cites the base ledger claim, `EachSectionCarriesTheMarkLedgerOfItsOwnMarks`
and the order claim; `document_text`/`section_text` each cite their four
placement claims; `marks_line` cites both placement claims;
`mark_ledger` cites both mark-count claims.

Measured: the throwaway worktree's own committed state, on its own throwaway
branch, against confirmed-unchanged `main` (`3182c8d`, verified by `git
rev-parse main` immediately before running), working tree clean, fresh
`TMPDIR`, `TMPDIR=<private> cargo run -q -p cargo-lid-rs -- mutants
--diff-base main`:

| Function | Mutants | Caught | Unviable | Survived |
|---|---|---|---|---|
| `sections` | 4 — 2 `FnValue` (`vec![]`, `vec![Default::default()]`), 2 `BinaryOperator` (the scoping filter's `&&`→`\|\|` and `!=`→`==`) | 3 | 1 | 0 |
| `render` | 2 — 2 `FnValue` (`Ok(String::new())`, `Ok("xyzzy".into())`) | 2 | 0 | 0 |
| `trusted` | 2 — 1 `FnValue` (`Ok(())`), 1 `BinaryOperator` (`&&`→`\|\|`) | 2 | 0 | 0 |
| `section` | 1 — 1 `FnValue` (`Default::default()`) | 0 | 1 | 0 |
| `document_text` | 2 — 2 `FnValue` | 2 | 0 | 0 |
| `section_text` | 2 — 2 `FnValue` | 2 | 0 | 0 |
| `marks_line` | 2 — 2 `FnValue` | 2 | 0 | 0 |
| `mark_ledger` | 3 — 1 `FnValue` (`Default::default()`), 2 `BinaryOperator` (`==`→`!=` ×2) | 3 | 0 | 0 |
| **Total** | **18** | **16** | **2** | **0** |

Exit 0. The two unviable mutants are `sections`' and `section`'s own
whole-function `Default::default()` replacements: neither `Vec<Section<'a>>`
nor `Section<'a>` implements `Default`, so the mutant does not compile. Zero
survived: every mutant this diff can produce is caught or unviable.

`cargo mutants --list` (not measured, only listed, over the whole file)
confirms no mutant reaches `.unwrap_or(crate_name)`, `.max_by_key(...)`, the
prefix `format!` calls, or the seeding loop
(`claim_groups.entry(name).or_default()` over `mark_groups.keys()`):
`cargo-mutants`'s two genres here are whole-function value replacement and
binary-operator swap, and none of those constructs contains a literal binary
operator or is itself a whole function — the validators above are their only
guard, and `cargo mutants --list -F 'lid-rs/src/trace/mod.rs'` lists no
mutant at any of their lines.

### Decisions

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| `render`'s own signature and body shape | Both unchanged; reads `crate::MARKS` inside the same four statements and passes it to `trusted`/`sections` | (1) Widen `render` itself to take `marks: &[Mark]`, threading it through `graph::trace_is_stale`/`write_trace_document`, `intent_graph!()`'s two call sites and `graph`'s own test fixtures. (2) A separate parameterized composer, `render_marked`, with `render` forwarding to it in one line. | (1) rejected: `graph/mod.rs` is another slice's module, which no phase of `lld/trace--mark-counts` may write (`cargo-lid-rs/src/phase/policy.rs`'s `own_table`/`seat_of`). (2) measured and rejected: a one-statement forward is `flow`-verdict regardless of any `#[leaf]` mark, and `crate_name: &str` then trips rule V — measured as `lid-rs`'s own warn Findings rising 3 → 6. Keeping `render`'s existing four-statement, one-way-`if`-return body is also what keeps its shape verdict `leaf` unconditionally. |
| The crate-scoping filter and the mark-to-section mapping | Both inlined directly inside `sections`'s own existing bucketing loop, as a second, natural `for` loop beside the first | Two standalone helper functions (`scoped_marks`, a `for` loop; `mark_section_name`, a `.unwrap_or("")`-anchored fallback), each shaped specifically to force a `leaf` verdict | **Rejected under the standing Decision "No classifier-steering"** (`cargo-lid-rs/src/conformance/lld.md:3115`): "Choosing a construct because of its effect on classification is evading rule V, not satisfying it — the same class as suppressing a lint." Both rejected forms measured shape-clean, but each construct (the `for` loop over an idiomatic `.filter().collect()`; the `.unwrap_or("")` literal over the equally natural `.unwrap_or_default()`) was picked *because of* how the shape pass would read it, not because it was how the code naturally reads. Folding both into `sections` itself is not one of the standing row's own three remedies (a domain type, the value it was extracted from, or a named flow dispatcher); it is authorized instead by **PO ruling 2026-09-27 (trace mark counts review) follow-up (ii)**, which permits folding a construct into a function that is already `leaf` by its own nature when none of the standing three fit. `sections` was already unconditionally `leaf` from its pre-existing claims loop, for a reason unrelated to marks at all, so adding a second natural loop changes nothing about why it is `leaf`. |
| The mark canary joins the refusal `render` answers with | `trusted` checks `canary::mark_is_present(marks)` beside `canary::triple_is_present(...)`, both required | A second, independent refusal path; ignore the mark canary and let a stripped `MARKS` report zero | One refusal point, mirroring `trusted`'s own existing shape; a stripped `MARKS` reporting zero would be indistinguishable from an honestly burned-down ramp. |
| Mark-to-slice mapping | The longest of the crate's own claim-derived section names that a mark's own module path extends past the crate | The first path segment after the crate name; every segment but the last; an exact-or-prefix match | A first-segment rule silently misattributes a nested slice's marks to its parent — real crate-root slices already implement claims from fns one segment below the root (`cargo_lid_rs::mutants::fate_of`), the exact shape a nested slice's own marks would also take, and the base's own `slice_of` already resolves multi-segment slices the same longest-match way its test pinning `vocab::lexicon` proves. |
| The crate-wide mark total | Re-flattened from `parts`, over each section's own `marks` field — the identical mechanism `document_text` already uses for the claim ledger over `claims` | Compute it independently over every scoped mark directly, before any section grouping |  Re-flattening needs no extra parameter on `document_text` and treats marks exactly as claims already are, which is only sound once no mark can fall out of `parts` — see the next row. An independent computation would have papered over that gap rather than closing it. |
| A mark whose fallback section holds no claim of its own | `sections` seeds an empty claim group for every mark-group name absent from the claim groups (`claim_groups.entry(name).or_default()` over `mark_groups.keys()`; only the crate section can be new this way), so the fallback section is a real part of `parts` | Leave the fallback section unseeded, so such a mark is silently dropped from its section and from the crate-wide total alike | Confirmed as a real defect, not a hypothetical one: `lid-rs` itself carries no claim at its own crate root today, so a mark that ever falls back there — plausible once the `#[implements]` mark registration lands, since a crate-root slice already implements claims from fns one segment below the root (`cargo_lid_rs::mutants::fate_of`) — would vanish under the unseeded design. Seeding costs one loop and keeps `render`'s empty-document guard sound: `render` reads `parts.iter().all(|part| part.claims.is_empty())` in place of `parts.is_empty()`, so `ACrateWithNoClaimsRendersTheEmptyDocument` stays true even where a seeded section holds a mark and no claim (Deferred 3, below). |
| Graph's own refusal message, under `render`'s unchanged signature | No cross-slice edit; a stripped `MARKS` surfaces through graph's existing `.expect("canary triple missing")` and the message stays true in practice | Edit graph's message to mention the mark canary explicitly | The canary mark (`registry/canary.rs`'s hand-registered `MARK` static) and the triple's sentinel (`registry/canary.rs`'s `EDGE` static) are registered in the same module, so a registry stripped of one loses both — the existing message names the fact that stays true, not a narrower one. |
| A crate with marks but no claims **anywhere** | Still renders the empty document, deferred rather than designed a visible line for | Give `render` a second empty-case reading — "no claims, but marks exist" — that renders a document holding only the mark lines | `ACrateWithNoClaimsRendersTheEmptyDocument`'s own text — "the document it carries shall be empty" — governs this case exactly as it does every other crate with no claims, and rewording it to admit an exception is a Phase 8 rename this amendment does not make. The seeding fix (above) already stops `sections` from silently dropping such a mark — every part of `parts` still has empty `claims` in this case, so `render`'s guard is unaffected — the mark is captured, not rendered. Measured: every one of the five library crates today has at least one claim of its own, so the case cannot be exercised, red or green, by any real registry (Deferred 3, below). |
| Validator-vacuity review 2026-09-27 (W1/W2) | W2, adopted: `the_document_names_the_crates_marks_above_its_sections`'s own fixture gains a second `Untraced` mark under `greeter`'s own module (`lid_rs::greeter::also_marked`, built by struct update from `GREETER_MARK`'s own mark with only `item` differing), moving the crate total from the symmetric `{1, 1}` to the asymmetric `{2, 1}`. W1, not adopted: `MarksWithoutTheCanaryAreRefused`'s own validator is left exactly as it stands. | For W2: leaving the two-mark fixture as it stood. For W1: adding a second, accepting call to `MarksWithoutTheCanaryAreRefused`'s own validator, so it exercises acceptance as well as refusal. | W2: the two-mark fixture's crate total, `{1, 1}`, reads the same swapped as not, so a `document_text` that passed `MarkLedger { untraced: m.untyped_error, untyped_error: m.untraced }` to `marks_line` in place of `mark_ledger(&marks)` would print the identical bytes and pass; the sibling section-line test never reaches that crate line at all. Measured in a throwaway worktree, since removed: the three-mark fixture's test ran RED against the `todo!()` leaves, GREEN once `trusted`/`sections`/`marks_line`/`mark_ledger` held this amendment's Design bodies verbatim (42 of 42 `trace::` tests passing), then RED again — `the crate's own mark line` — once that same field swap was injected into `document_text`, while the original two-mark fixture, run against that identical injected swap, passed. W1: an always-refusing `trusted` is not a defect of `MarksWithoutTheCanaryAreRefused`'s own claim, which states only the refusal side; `render`'s own composition already catches a `trusted` that wrongly refuses once the canary is present, since `render` calls `trusted` with the real, permanent mark canary and `a_crate_with_no_claims_renders_the_empty_document`/`render_composes_from_the_marks_linked_into_the_binary` both `.expect()` a rendered document. An accepting-case assertion added to `MarksWithoutTheCanaryAreRefused`'s own validator would test behaviour that claim does not state. |

### Deferred

1. **The never-rising ratchet over the mark counts.** Built:
   `cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-27 (mark counts)."
2. **A `MARKS`/`LID-DUMP` line in `registry_dump_for_tooling`.** Cause:
   unchanged from the registry amendment's own Deferred 1 — follows the
   `OUTCOMES` precedent, which also shipped no dump line with its own slice.
3. **A crate with marks but no claims anywhere renders no visible line for
   them.** Cause: `ACrateWithNoClaimsRendersTheEmptyDocument` — "When
   [`render`](fn@crate::trace::render) is given no claim registered by the
   crate it was given, the document it carries shall be empty" — governs this
   case exactly as it does every claim-less crate, and this amendment does
   not reword it. The seeding fix means the mark is no longer silently
   dropped from `sections`'s own return value, but the crate still renders
   the empty document, so the mark stays uncounted on the page until that
   claim is reworded and its rename carried under Phase 8. Unreachable in
   every registry this workspace can produce today (Facts, Decisions,
   above); reopened once the `#[implements]` mark registration in
   `lid-rs-macros` populates a real `MARKS` and some crate is found to hit
   it.

### Phase 3: exact bodies, and the measured red set

| Item | Phase 3 body |
|---|---|
| `trusted` | `todo!()` |
| `sections` | whole-body `let _ = (crate_name, specs, marks); todo!("sections")`, written in full by the Phase 7 seat |
| `section` | complete |
| `marks_line`, `mark_ledger` | `todo!()`, each with its own message |
| `render`, `document_text`, `section_text` | complete |

**Every call site of a function this phase widens, workspace-wide (grepped
over the whole tree at `3182c8d`, all targets, tests included; none exists
outside `lid-rs/src/trace/mod.rs`), and how this phase's own commit leaves
each one:**

- `sections`: five call sites. `render`'s own call (`mod.rs:111`) is already
  three-argument, as `render`'s complete Phase 3 body gives it (Design,
  above) — no separate edit. The four `#[cfg(test)]` calls
  (`mod.rs:800,816,830,843` on the unmodified tree), each
  `sections(CRATE, &specs)`, two-argument, each gain a third argument,
  `&[]`, **in this same phase's commit** — not a new claim, a fixture edit
  to already-gated tests, but one `phase-check 3`'s own `cargo check
  --all-targets --locked` (`cargo-lid-rs/src/phase/mod.rs:1470,1645`)
  requires immediately, since that step compiles the test target and an
  unwidened call is an E0061 there.
- `trusted`: one call site, inside `render` (`mod.rs:110`), already
  four-argument as `render`'s complete Phase 3 body gives it — no separate
  edit.
- `section`: one call site, inside `sections`'s own body (`mod.rs:254`) —
  absent entirely at this phase, since `sections`'s whole body is replaced
  by `todo!("sections")`; the real, three-argument call returns only when
  the Phase 7 seat writes `sections`'s leaf body (Design, above).

Phase 4 has no work and is skipped: every new decision lives inside
`sections`'s own existing body, which Phase 3 already skeletons whole, so
there is no new private helper for a Phase 4 descent to add.

Measured directly, in a throwaway worktree built to exactly this Phase 3
state (branched from main `3182c8d`, the twelve claims pasted into `spec.rs`,
the skeleton above applied, the four test call sites already carrying `&[]`):
`cargo check --all-targets --locked` exits **0**, printing exactly three
warning lines and no other:

```text
warning: unused import: `crate::canary`
warning: unused import: `MarkKind`
warning: unused imports: `BTreeMap` and `BTreeSet`
```

These follow the `a86f3e7` precedent: expected, never suppressed, listed in
the commit body. `grep -i 'dead_code\|dead code\|never used\|never
constructed\|never read'` over the same run's full output has no hit — no
warning names `section` or `section_name`, though neither is called from
anywhere in the crate at this state: both are `#[implements]`-cited and the
citation macro's own generated registration keeps them reachable for the
lint. Worktree and its `TMPDIR` removed after measuring.

Measured at the Phase 5 state — exactly these Phase 3 bodies, the four test
call sites carrying their third argument, `&[]`, per the call-site table
above, and the twelve Phase 5 tests added (`cargo test --lib -p lid-rs
trace::`, spike): 18 passed, 24 failed — 12
pre-existing tests reddened collaterally by the
same three `todo!()`s (every test that reaches `render`, `sections`, or both,
none of them about marks) plus the twelve new claims' own tests below, all
through the same three `todo!()`s:

- `MarksWithoutTheCanaryAreRefused` (validated directly against `trusted`),
  `RenderComposesFromTheMarksLinkedIntoTheBinary`, and every base
  `render`-side claim: `panicked at lid-rs/src/trace/mod.rs:167:5: not yet implemented: trusted`
- `MarksAreScopedToTheCrateTheyWereGiven`, `TheCanaryMarkIsExcludedFromEveryCount`,
  `ANestedSectionsMarkOutranksItsParent`, `AMarkMatchingNoSectionFallsToTheCrateSection`,
  `AMarkAtTheCrateRootFallsToTheCrateSection`, `EachSectionCarriesTheMarkLedgerOfItsOwnMarks`,
  `TheDocumentNamesTheCratesMarksAboveItsSections`, `TheDocumentNamesEachSectionsMarksDirectlyBelowItsClaimLedger`,
  and every base `sections`-side claim: `panicked at lid-rs/src/trace/mod.rs:314:5: not yet implemented: sections`
- `TheUntracedCountIsTheMarksOfThatKind`, `TheUntypedErrorCountIsTheMarksOfThatKind`:
  `panicked at lid-rs/src/trace/mod.rs:358:5: not yet implemented: mark_ledger`

**Red/own or red/neighbour, per claim.** Nine of the twelve go red through
their own cited implementer, reached directly: `MarksWithoutTheCanaryAreRefused`
(`trusted`), `MarksAreScopedToTheCrateTheyWereGiven`,
`TheCanaryMarkIsExcludedFromEveryCount`, `ANestedSectionsMarkOutranksItsParent`,
`AMarkMatchingNoSectionFallsToTheCrateSection`, `AMarkAtTheCrateRootFallsToTheCrateSection`,
`EachSectionCarriesTheMarkLedgerOfItsOwnMarks` (all six `sections`), and
`TheUntracedCountIsTheMarksOfThatKind`, `TheUntypedErrorCountIsTheMarksOfThatKind`
(`mark_ledger`) — each validator's first call is to the function the claim
cites. Three go red/neighbour instead. `TheDocumentNamesTheCratesMarksAboveItsSections`
(implemented by `document_text`/`marks_line`) and `TheDocumentNamesEachSectionsMarksDirectlyBelowItsClaimLedger`
(implemented by `section_text`/`marks_line`) both validate by first calling
`sections` to build the `Vec<Section<'_>>` fixture their assertion needs,
and only then calling `document_text`/`section_text` over it — so at this
Phase 3 state, `sections`'s own whole-body `todo!("sections")` panics before
either validator ever reaches `document_text`, `section_text` or
`marks_line` at all, which is why both appear in the `sections` bullet
above rather than their own. `RenderComposesFromTheMarksLinkedIntoTheBinary`
is neighbour too, through `trusted`: `render`'s own body is complete at this
Phase 3 state (Phase 3 table, above), so its part of the claim already
exists, but its validator calls `render` whole, which calls `trusted` first,
and `trusted`'s own `todo!()` panics before `render` ever reaches the
marks-composing statements the claim is about — the same red list entry
(`mod.rs:167:5: not yet implemented: trusted`) both `MarksWithoutTheCanaryAreRefused`
and this claim share. For all three neighbour claims, Phase 5's red run
cannot be the guard on their own implementer's behaviour, since that
implementer is never reached while its neighbour is unimplemented; the
guard is the `fixture_crate` validator (Validation, above) once `trusted`
and `sections` are green, and Check 12's own `render`, `document_text`,
`section_text` and `marks_line` rows, below, which directly mutate those
four functions and confirm their own validators still catch a wrong answer
in them specifically.

Existing gated trace tests and every crate's freshness test go red
collaterally from Phase 3 until Phase 7's regen and implementation — expected,
since `check_red` (`cargo-lid-rs/src/phase/mod.rs:1679-1687`) runs
validations only over `red_set`'s own returned claims and computes its
verdict from `unvalidated(&red, &outcomes)`, never over the whole test
suite.

### Phase 7: exact doc text

Two existing doc comments describe a guarantee this amendment narrows —
every branch reachable from a synthetic registration — because `render` now
reads `crate::MARKS` directly rather than taking marks as a parameter. The
seat replaces each verbatim; neither is a claim, so neither needs a red run
of its own.

`render`'s doc (`mod.rs:90-92` on the unmodified tree), replacing "Parameterized
over the slices as the graph slice's checks are, so every branch is reachable
from synthetic registrations while the emitted tests apply this same function
to the real registries.":

```text
Parameterized over the claim, implementation and validation slices as the
graph slice's checks are, so every branch but one is reachable from
synthetic registrations while the emitted tests apply this same function
to the real registries. The one exception is the marks: `render` reads
`crate::MARKS` itself rather than taking it as a parameter, so its own
tests reach that one branch through a mark this slice's own test module
hand-registers, on the mark canary's own precedent.
```

The test module's own doc (`mod.rs:482` on the unmodified tree), replacing
"Nothing here reads the real registries: that is the emitted tests' job, and
they land after this slice's Phase 7.":

```text
Almost nothing here reads the real registries: that is the emitted tests'
job, and they land after this slice's Phase 7. The one exception is
`render`'s own reading of `crate::MARKS`, which no longer takes marks as a
parameter — proving it composes from that real static needs a real mark, so
this module hand-registers exactly one, under a crate prefix no real
document renders.
```

`ledger_line`'s Shape-table row already reads "The one place a claim count
line is written" (base `## Shape` table, above) — the qualifier this
amendment adds at Phase 1, since `marks_line` is now the one place a mark
count line is written, and no source edit follows from it.

### Per-phase sequence

1. Phase 1 — this amendment. No hand commit accompanies it: `render`'s
   unchanged signature means no other slice's module needs editing, and the
   documents (README, HLD) land after Phase 7, as Landing obligations,
   below.
2. Phase 2 — paste the twelve claims above into `lid-rs/src/trace/spec.rs`,
   exact text given, and the module doc's replacement line; run
   `cargo lid-rs phase-check 2`.
3. Phase 3 — skeleton, exact bodies in the table above; `MarkLedger`,
   `Section.marks` and `Section.mark_ledger` are data, complete, no
   `todo!()`. **In this same phase's commit**, every call site of a widened
   function is updated (call-site list above): the four `#[cfg(test)]`
   calls to `sections` (`mod.rs:800,816,830,843` on the unmodified tree)
   each gain their third argument, `&[]` — required here, not at Phase 5,
   because `phase-check 3`'s own `cargo check --all-targets --locked`
   already compiles the test target; `render`'s and `trusted`'s own call
   sites need no separate edit, since `render`'s complete Phase 3 body
   already calls both widened. Immediately after this phase's own commit,
   the PO makes the hand `phase 1:` edit to the base `## Shape` table above,
   naming the three widened rows' new first cells exactly:
   - `` `lid_rs::trace::sections(crate_name, specs, marks) -> Vec<Section>` ``
   - `` `trusted(specs, impls, validations, marks) -> Result<(), CanaryStripped>` ``
   - `` `section(name, claims, marks) -> Section` ``

   then re-runs `lld-check --slice trace`.
4. Phase 4 — no work; skipped, per the table above.
5. Phase 5 — the twelve failing-first tests above, confirmed red against
   each leaf's `todo!()` (state above); the four existing `sections` call
   sites already carry their third argument from Phase 3, above — no
   further edit to them here.
6. Phase 6 — implement the leaves.
7. Phase 7 — the seat ends its own edits with a `READY:` stop block in
   place of the commit line (`lid-rs/src/graph/lld.md`, "The regen runs
   after Phase 7's own edits, not before"). The PO then runs, over that
   same worktree, each command prefixed with the same private `TMPDIR`:
   - `TMPDIR=<private> cargo test --lib -p lid-rs --locked -- --ignored regen`
   - `TMPDIR=<private> cargo test --lib -p cargo-lid-rs --locked -- --ignored regen`
   - `TMPDIR=<private> cargo test --lib -p lid-rs-shape --locked -- --ignored regen`
   - `TMPDIR=<private> cargo test --lib -p lid-rs-pipeline --locked -- --ignored regen`
   - `TMPDIR=<private> cargo test --lib -p xtask --locked -- --ignored regen`
   - `TMPDIR=<private> cargo run -q -p cargo-lid-rs -- shape` — `lid-rs/docs/intent/shape.md`
     changes (Facts, above: Findings unchanged at 3, Pinned 6 → 7).

   `cargo run -q -p cargo-lid-rs -- conform` is run to verify, not to stage:
   `conformance.md` does not change (Facts, above: 5 findings before and
   after). The hand commit stages exactly six files: the five
   `<crate>/docs/intent/trace.md` and `lid-rs/docs/intent/shape.md`. The PO
   then resumes the seat, which ends a second turn with the commit line,
   gating and committing; by then `Step::Regen`/shape/conform inside that
   gate write nothing the hand commit did not already write, so no
   fingerprint rekeys and one gate suffices.

No Phase 8: nothing is renamed, deprecated, or aliased.

### Landing obligations

**README §11.2** (`lid-rs/docs/intent/hld.md` cross-reference omitted; this
is `README.md`, lines 1888–1897 of `3182c8d`, quoted here as they stand):

```text
**Tool output.** `docs/intent/trace.md` holds a header, the crate's own
ledger line, then one `## <section>` per slice, each with its own ledger
line and a table of `| Claim | Pattern | Language | Implemented by |
Validated by |`; locations are plain `file:line` text, not links. The
ledger line, `Claims: N controlled, N free, N total.`, counts the
`#[lid(free)]` ramp — the one ramp whose count the registry can answer
today. The document is generated from the registry, committed, and
freshness-gated (check 26) the way `cargo fmt --check` works: small enough
to belong in PR diffs, where a claim's wording change appears in the same
row as its validators. There is no shape section and no conformance section inside `trace.md`
```

Replace with (line-neutral, 10 lines in, 10 lines out; adds that the
document's structure carries `Marks:` lines and drops the claim that the
ledger line is the one ramp the registry can answer, since the mark line is
now a second):

```text
**Tool output.** `docs/intent/trace.md` holds a header, the crate's own
ledger and mark lines, then one `## <section>` per slice, each with its own
ledger and mark lines and a table of `| Claim | Pattern | Language |
Implemented by | Validated by |`; locations are plain `file:line` text, not
links. The ledger line, `Claims: N controlled, N free, N total.`, counts the
`#[lid(free)]` ramp; the mark line, `Marks: N untraced, N untyped-error.`,
counts the registry's marks, the canary excluded. The document is generated
from the registry, committed, and freshness-gated (check 26) the way `cargo
fmt --check` works: small enough to belong in PR diffs, where a claim's
wording change appears in the same row as its validators. There is no shape section and no conformance section inside `trace.md`
```

**README §12** (lines 2023–2027 of `d50f78e`, quoted here as they stand):

```text
calls `record` until the parameter bound on `#[implements]` lands; `#[implements]` consumes and
registers both marks, stale-checks only `#[lid(untraced)]`; `MARKS` holds only its canary mark. Not
built: `fail` and `refuse` as failure verbs (79 claims wait on them), check 25, `conformance.aliases`
and `runtime.level` in [§7](https://bradvoth.github.io/lid-rs/spec/configuration.html), the site, and
the pipeline beyond `status`.
```

Replace with (5 lines in, 6 lines out; keeping "on them), check 25," exactly,
and adding that `trace.md` now counts marks too):

```text
calls `record` until the parameter bound on `#[implements]` lands; `#[implements]` consumes and
registers both marks, stale-checks only `#[lid(untraced)]`; `MARKS` holds only its canary mark;
`trace.md` counts each slice's marks, the canary excluded. Not built: `fail` and `refuse` as failure
verbs (79 claims wait on them), check 25, `conformance.aliases` and `runtime.level` in
[§7](https://bradvoth.github.io/lid-rs/spec/configuration.html), the site, and
the pipeline beyond `status`.
```

Both README hunks and the HLD row below land as one `docs:` commit after
Phase 7 gates and commits, the same ordering the two most recent commits on
this branch already show (`f465563` "phase 7: …" followed by `3182c8d`
"docs: … landing").

**HLD row 21** (`lid-rs/docs/intent/hld.md:201`). Replace the row whole:

```text
| 21 | "The intent graph is readable as a page" | **Delivered as `trace` only**: the generator, the committed page and check 26, gating from the commit that regenerated the first five documents (`d547110`); each crate's own page also names its own marks, the canary excluded, beside its free-claim ledger. `lid-rs-site` — claim cards, the observed flow graph, the trace matrix, the glossary — is a later slice |
```

Verified with `git log -S trace_document_is_fresh --oneline -- lid-rs/src/graph/mod.rs`,
whose one line of output is `d547110 phase 7: 0.3.24: check 26 gates — the
emission lands with the first five trace documents` — the commit that added
the freshness test, confirming check 26 gates from there and not from
`0.3.23` (which only added the inert `Step::Regen` floor, per "Settled: how a
phase keeps `trace.md` fresh," above). This fixes the row's own pre-existing
staleness (it read as though the emission were withheld, which `d547110`
already superseded, independent of this amendment) and adds this amendment's
clause, one edit to one line; the row's own pre-existing `lid-rs-site` clause
is unchanged.


## Amendment 2026-09-29 (marks line retired)

### Context

Every library member's own mark counts are 0, and the marks are being
deleted from the language in five changes, forced into one order.
`cargo-lid-rs/src/phase/lld.md`'s "Amendment 2026-09-29 (mark counts
retired)" gives the forcing facts and is change 1 of five: it retired
`Step::MarkCounts`, the only reader of the `Marks:` line, and the installed
`cargo-lid-rs` no longer carries it. With the reader gone from the
installed binary, nothing left in the toolchain demands a well-formed
`Marks:` line from a committed `trace.md`, so the writer can go: **this change
retires the `Marks:` lines and everything in `trace` that exists only to
produce them.** `MARKS`, the registry's canary mark, and `#[implements]`'s
acceptance of `#[lid(untraced)]`/`#[lid(untyped_error)]` are untouched
(Deferred, below); they wait on changes 3-5.

### What goes

The set is everything in `lid-rs/src/trace/` whose only reason to exist is
to count, map, or render a mark (`Mark`, `MarkKind`, `crate::MARKS`) into
the document. Derived by reading `lid-rs/src/trace/mod.rs` whole and, for
each item that mentions a mark, following every one of its callers to
confirm the mark is the only reason it is there.

- **`MarkLedger`.** Goes whole. Its only role is holding the two counts
  `marks_line` renders; nothing else reads it.
- **`marks_line`.** Goes whole. Its only role is rendering `Marks: {n}
  untraced, {n} untyped-error.`. Its two callers, `document_text` and
  `section_text`, each lose the one call — a body edit, neither signature
  moves.
- **`mark_ledger`.** Goes whole. Its only role is counting `&[&Mark]` by
  `MarkKind`. Its one caller, `section`, loses the call.
- **The mark half of `Section`.** The struct stays; it loses the `marks:
  Vec<&'a Mark>` and `mark_ledger: MarkLedger` fields. `name`, `claims` and
  `ledger` are unaffected — the struct's own top doc comment already names
  only those three (this document, "A note on the public surface").
- **The mark half of `sections`.** `sections` stays; it loses its third
  parameter, `marks: &'a [Mark]`, and everything computed from it alone:
  the `known` set (read only by the mark-to-section match), the second
  `for` loop that builds `mark_groups`, the seeding loop that adds an empty
  claim group for every mark-group name the claim groups lack, and the
  closure's `mark_groups.remove(name)` call. What survives is exactly the
  claims-only bucketing: filter by crate prefix, group by `section_name`,
  map each group through `section`.
- **`section`.** Stays; loses its third parameter, `marks: Vec<&'a Mark>`,
  its `mark_ledger(&marks)` call, and the two fields that call fed.
- **`trusted`'s canary check and its refusal variant.** `trusted` stays;
  loses its fourth parameter, `marks: &[Mark]`, and the `&&
  canary::mark_is_present(marks)` operand — its refusal reverts to
  `canary::triple_is_present(specs, impls, validations).then_some(())
  .ok_or(CanaryStripped::CanaryStripped)`. The *type* it refuses with,
  [`CanaryStripped`](crate::graph::CanaryStripped), is not this slice's own
  item — it is the graph slice's, shared with the base triple canary — and
  is untouched.
- **`render`.** Keeps its signature (`crate_name, specs, impls, validations
  -> Result<String, CanaryStripped>`, unchanged since before the marks
  landed and unchanged by this retirement too). Loses the `&crate::MARKS`
  argument from each of its two calls, and its empty-document guard reverts
  from `parts.iter().all(|part| part.claims.is_empty())` to
  `parts.is_empty()` — sound again once `sections` no longer seeds a
  claim-less section to hold a fallback mark.
- **`document_text`.** Keeps its signature. Loses the marks `flat_map`
  (`let marks: Vec<&Mark> = parts.iter().flat_map(...)`), the
  `marks_line(mark_ledger(&marks))` call, and the format string's line for
  it.
- **`section_text`.** Keeps its signature. Loses the `marks_line(part
  .mark_ledger)` call and the format string's line for it.
- **The crate-wide and per-section `Marks:` lines.** Go, as the visible
  consequence of the four items above — nothing left in `render`'s
  composition names a mark.
- **Imports.** `Mark` and `MarkKind` drop from the module's own `use
  crate::registry::{Edge, Mark, MarkKind, SpecMeta};` and from the test
  module's own copy of the same line; `crate::canary` stays, still needed
  for `canary::triple_is_present`.

**Every caller outside `trace`, named.** `render` is `trace`'s only item
any other module calls: `graph::trace_is_stale` and
`graph::write_trace_document` each call `trace::render` once; `graph`'s
own `#[cfg(test)]` module calls it twice more; and `intent_graph!()`'s own
macro body calls `trace_is_stale` and `write_trace_document`, not `render`
directly. Every one of those call sites already passes exactly
`(crate_name, specs, impls, validations)` — four arguments, the same four
`render` has always taken — so none needs editing; `render`'s signature
has never carried a `marks` parameter, before the mark counts amendment or
after this one. No other function this change
touches (`sections`, `trusted`, `section`, `MarkLedger`, `mark_ledger`,
`marks_line`) has a caller anywhere outside `lid-rs/src/trace/mod.rs`
itself — confirmed by a workspace-wide search for each name, including
`lid-rs-macros`' own source, which references no item under `trace::` at
all, and no `#[path]` or macro emission reaches into this module. So this
change widens no other crate, slice, fixture or macro emission.

### The document afterwards

A `trace.md` section today (`lid-rs/docs/intent/trace.md`, before this
change):

```text
Claims: 296 controlled, 0 free, 296 total.
Marks: 0 untraced, 0 untyped-error.

## claim

Claims: 63 controlled, 0 free, 63 total.
Marks: 0 untraced, 0 untyped-error.

| Claim | Pattern | Language | Implemented by | Validated by |
| --- | --- | --- | --- | --- |
```

After this change:

```text
Claims: 296 controlled, 0 free, 296 total.

## claim

Claims: 63 controlled, 0 free, 63 total.

| Claim | Pattern | Language | Implemented by | Validated by |
| --- | --- | --- | --- | --- |
```

Directly below the claim ledger — the crate's own, and every section's own
— stands nothing: a blank line, then the next thing in document order (the
first `## <section>` heading for the crate's own ledger, the `| Claim | ...
|` table header for a section's own), exactly as it stood before the mark
counts amendment landed.

### Claims

The full set is the twelve claims whose sentence mentions a mark,
`MARKS`, the canary mark or the `Marks:` line — every claim "Amendment
2026-09-27 (mark counts)" added, and no others. Quoted whole, from
`lid-rs/src/trace/spec.rs` as it stands today:

```rust,ignore
/// When [`render`](fn@crate::trace::render) is given a crate's registrations,
/// the marks its document counts shall be drawn from every mark linked into
/// the binary.
#[derive(Spec)]
pub struct RenderComposesFromTheMarksLinkedIntoTheBinary;

/// When `trusted` is given [`Mark`](crate::Mark)s without the mark canary,
/// it shall refuse with [`CanaryStripped`](crate::graph::CanaryStripped).
#[derive(Spec)]
pub struct MarksWithoutTheCanaryAreRefused;

/// When [`render`](fn@crate::trace::render) is given a crate's registrations,
/// the document it carries shall name the crate's own mark count above its
/// first section.
#[derive(Spec)]
pub struct TheDocumentNamesTheCratesMarksAboveItsSections;

/// When [`render`](fn@crate::trace::render) is given a crate's registrations,
/// the document it carries shall name each section's own mark count directly
/// below that section's claim ledger.
#[derive(Spec)]
pub struct TheDocumentNamesEachSectionsMarksDirectlyBelowItsClaimLedger;

/// When [`sections`](fn@crate::trace::sections) is given a mark registered by
/// another crate, the sections it carries shall not carry that mark.
#[derive(Spec)]
pub struct MarksAreScopedToTheCrateTheyWereGiven;

/// When [`sections`](fn@crate::trace::sections) is given the mark canary, the
/// sections it carries shall not carry that mark.
#[derive(Spec)]
pub struct TheCanaryMarkIsExcludedFromEveryCount;

/// When [`sections`](fn@crate::trace::sections) is given a mark whose module
/// path matches more than one of the crate's own section names, the section
/// it carries that mark in shall be the longest of those names.
#[derive(Spec)]
pub struct ANestedSectionsMarkOutranksItsParent;

/// When [`sections`](fn@crate::trace::sections) is given a mark in a module
/// below the crate's root that matches none of the crate's own section names,
/// the section it carries that mark in shall be named for the crate it was
/// given.
#[derive(Spec)]
pub struct AMarkMatchingNoSectionFallsToTheCrateSection;

/// When [`sections`](fn@crate::trace::sections) is given a mark registered
/// directly in the crate's own root module, the section it carries that mark
/// in shall be named for the crate it was given.
#[derive(Spec)]
pub struct AMarkAtTheCrateRootFallsToTheCrateSection;

/// When [`sections`](fn@crate::trace::sections) is given marks falling into
/// one of the crate's own sections, the mark count that section carries
/// shall be exactly those marks, by their own kind.
#[derive(Spec)]
pub struct EachSectionCarriesTheMarkLedgerOfItsOwnMarks;

/// When [`mark_ledger`](fn@crate::trace::mark_ledger) is given marks, the
/// untraced count it carries shall be how many of them carry
/// [`MarkKind::Untraced`](crate::MarkKind::Untraced).
#[derive(Spec)]
pub struct TheUntracedCountIsTheMarksOfThatKind;

/// When [`mark_ledger`](fn@crate::trace::mark_ledger) is given marks, the
/// untyped-error count it carries shall be how many of them carry
/// [`MarkKind::UntypedError`](crate::MarkKind::UntypedError).
#[derive(Spec)]
pub struct TheUntypedErrorCountIsTheMarksOfThatKind;
```

All twelve: **deleted**, together with `MarkLedger`, `mark_ledger`,
`marks_line`, and the mark-handling code in `sections`, `section` and
`trusted` (What goes, above) — "Deleting a spec breaks the build at every
site that implemented it" (README, Phase 8). None survives reworded: each
states a fact — a count is drawn from the binary's marks, a refusal fires
over an absent mark canary, a line names a count above or below a
boundary, a mark is scoped, excluded, mapped or counted — that has no
narrower true form once its own implementer is gone.

The module doc's own item list (`lid-rs/src/trace/spec.rs`, its `//!`
header) reverts from "those ten items... (`document_path`, `render`,
`sections`, `slice_of`, `row`, `citations`, `ledger`, `mark_ledger`,
`committed`, `stale`)" to "those nine items... (`document_path`, `render`,
`sections`, `slice_of`, `row`, `citations`, `ledger`, `committed`,
`stale`)" — dropping `mark_ledger`, the only addition "Amendment
2026-09-27 (mark counts)" made to that list.

No other claim in any `spec.rs` names the `Marks:` line: a workspace-wide
search for `Marks:`, `MarkCounts` or `MarkLedger` across every `spec.rs`
finds only this file (the twelve above) and `cargo-lid-rs/src/phase/spec.rs`
(five claims, all already retired by change 1; its own surviving
`#[deprecated]` alias names `Step::MarkCounts` in its own explanatory doc
comment, not the `Marks:` line, and registers no claim of its own).

### Validators and fixtures

Every `#[validates]` test in `lid-rs/src/trace/mod.rs`'s own `#[cfg(test)]`
module that cites one of the twelve claims above is deleted with it — one
test per claim, following this file's own stated habit ("the twelve claims
above are each validated by one `#[validates]` unit test"):

1. `render_composes_from_the_marks_linked_into_the_binary`
2. `marks_without_the_canary_are_refused`
3. `the_document_names_the_crates_marks_above_its_sections`
4. `the_document_names_each_sections_marks_directly_below_its_claim_ledger`
5. `marks_are_scoped_to_the_crate_they_were_given`
6. `the_canary_mark_is_excluded_from_every_count`
7. `a_nested_sections_mark_outranks_its_parent`
8. `a_mark_matching_no_section_falls_to_the_crate_section`
9. `a_mark_at_the_crate_root_falls_to_the_crate_section`
10. `each_section_carries_the_mark_ledger_of_its_own_marks`
11. `the_untraced_count_is_the_marks_of_that_kind`
12. `the_untyped_error_count_is_the_marks_of_that_kind`

Nothing else in the test module cites any of the twelve, and nothing
outside `trace`'s own test module cites them (`#[validates]` edges are
`#[cfg(test)]` and exist only in their home crate's own test binary; a
workspace-wide search for each struct name outside `lid-rs/src/trace/`
finds none).

Their own fixtures go with them, since nothing else calls them: the
hand-registered mark canary precedent's own fixture, `FIXTURE_MARK` (the
`const _: () = { ... }` block registering one synthetic `Mark` under
`FIXTURE_MARK_ITEM`), `FIXTURE_MARK_ITEM` and `FIXTURE_CLAIM` themselves
(used only by test 1, above); the `mark(kind, item) -> Mark` helper and
the two named fixture marks it feeds, `GREETER_MARK` and `COUNTER_MARK`
(used only by tests 3, 4, 6, 8-10 above, directly or through `mark(...)`);
and the doc comment above the `FIXTURE_MARK` block explaining why it
exists. `three_sections()`, `held`, `free_claim`, `spec_meta`, `edge`,
`canary_edges`, `CRATE`, `CONSUMER`, `CANARY`, `GREETING`, `FAREWELL`,
`COUNT`, `ROOT_CLAIM`, `FOREIGN`, `SITE`, `HEADINGS`, `SLICES`,
`GENERATED`, `COMMITTED`, `REGEN` and `scratch` all stay — every one is
shared with a still-live claim's own validator (`three_sections()` alone
feeds five surviving tests) and none constructs mark content.

The test module's own imports narrow with the deletions: `MarkLedger` and
`mark_ledger` drop from the `use super::{...}` line; `Mark` and `MarkKind`
drop from the test module's own `use crate::registry::{Edge, Mark,
MarkKind, SpecMeta};`.

Nothing outside `lid-rs/src/trace/` constructs or asserts a `Marks:` line
for a reason unrelated to this change. `cargo-lid-rs/src/phase/mod.rs`'s
own `trace_document` fixture builder — the one `fixture::two_member_workspace`
feeds to `Step::FreeMarks`, `Step::ShapeCounts` and `Step::ConformCounts`
tests, over an "owner" and an "app" member — writes only `Claims:` lines;
it was never widened to include a `Marks:` one, and its own readers
(`slice_sections`, `free_count_in_section`) read by prefix search for
`Claims:` alone, never at a fixed offset. It already matches the
post-retirement document and needs no edit — the fixture this brief's own
house rule anticipates: "A fixture document fed to a reader that ignores
the `Marks:` line may keep it." `marks_trace_document`, the one fixture
builder that did hardcode a `Marks:` line, was already deleted by change 1
along with every test that called it (`cargo-lid-rs/src/phase/lld.md`,
"Amendment 2026-09-29 (mark counts retired)", "What goes"). No scaffold
under `cargo-lid-rs/templates/` or `cargo-lid-rs/src/init/` names
`trace.md` or a mark at all (confirmed by search). The five committed
`docs/intent/trace.md` files (`lid-rs`, `cargo-lid-rs`, `lid-rs-shape`,
`lid-rs-pipeline`, `xtask` — 17 `Marks: 0 untraced, 0 untyped-error.`
lines today, one crate-wide and one per section) are not hand-edited
fixtures; they are the generator's own output and are regenerated, not
patched (Landing, below).

### Landing

This change deletes claims its own slice's code cites, so no phase agent
can land it, the same obstruction change 1 met: Phase 2's forced edits
admit only a same-position rename or the `pub mod spec;` declaration,
never a claim lost, and no later phase may edit the claims file at all
(`cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-29 (mark counts
retired)", Deferred item 1: "Every change below that retires a claim by
deletion pays this same cost, not only this one."). So it lands as one
hand `cascade:` commit following this amendment, gated by `phase-check
7`'s own floor — the same shape change 1 used, and there are no Phase 2-7
commits.

No claim survives reworded (Claims, above), so this change needs no red
run of its own: unlike change 1's ordering-claim swap, nothing here is
renamed or reworded for `check_red` to redden.

The commit carries:

- `lid-rs/src/trace/spec.rs` losing the twelve claims and the module doc's
  "ten items"/"nine items" edit (Claims, above).
- `lid-rs/src/trace/mod.rs` losing `MarkLedger`, `marks_line`,
  `mark_ledger`, `Section`'s two mark fields, the mark half of `sections`
  and `section`, `trusted`'s fourth parameter and its mark-canary operand,
  the `&crate::MARKS` arguments and `render`'s reverted empty-document
  guard, the twelve validators and their now-dead fixtures, and the two
  now-unused imports (What goes; Validators and fixtures, above).
- Three doc comments this change makes false, corrected alongside the
  source they sit on. `render`'s own closing paragraph reverts from
  "Parameterized over the claim, implementation and validation slices as
  the graph slice's checks are, so every branch but one is reachable from
  synthetic registrations while the emitted tests apply this same function
  to the real registries. The one exception is the marks: `render` reads
  `crate::MARKS` itself rather than taking it as a parameter, so its own
  tests reach that one branch through a mark this slice's own test module
  hand-registers, on the mark canary's own precedent." to "Parameterized
  over the slices as the graph slice's checks are, so every branch is
  reachable from synthetic registrations while the emitted tests apply
  this same function to the real registries." The test module's own top
  doc reverts from "Almost nothing here reads the real registries: that is
  the emitted tests' job, and they land after this slice's Phase 7. The
  one exception is `render`'s own reading of `crate::MARKS`, which no
  longer takes marks as a parameter — proving it composes from that real
  static needs a real mark, so this module hand-registers exactly one,
  under a crate prefix no real document renders." to "Nothing here reads
  the real registries: that is the emitted tests' job, and they land after
  this slice's Phase 7." `trusted`'s own doc comment reverts from "A
  registry whose spec/impl/validation triple, or whose mark, is absent was
  stripped by the linker or never populated. Settled over both canaries at
  once." to its own pre-amendment text, as it read before "Amendment
  2026-09-27 (mark counts)" widened it: "Whether the registrations
  [`render`] was given may be rendered from at all, carried as the refusal
  [`render`] answers with. A registry whose canary triple is absent was
  stripped by the linker or never populated, and it is indistinguishable
  from a crate that registered nothing: it renders as the empty document,
  regeneration then erases every row of a committed file, and the
  freshness check demands the erasure. So the question is settled before
  anything is grouped or rendered. It carries [`CanaryStripped`] rather
  than a `bool` because the answer this leaf gives is the answer [`render`]
  returns — a `bool` would leave the refusal itself written in the
  composition, where no test could tell a wrong answer from a missing
  one."
- This document's own base `## Shape` table: the `sections`, `trusted` and
  `section` rows narrow back to their pre-amendment arity
  (`sections(crate_name, specs) -> Vec<Section>`, `trusted(specs, impls,
  validations) -> Result<(), CanaryStripped>`, `section(name, claims) ->
  Section`) in this same commit, once the source narrows with it — this
  document's own established rule for exactly this tension, run in the
  direction it has not yet been run: state the arity the source holds at
  Phase 1, and hand-edit the row the moment, and the same commit, the
  source changes ("Amendment 2026-09-27 (mark counts)", the base table's
  own `sections`/`trusted`/`section` rows and "Per-phase sequence" item 3,
  which did this in the widening direction). The "Widened by
  the mark counts amendment (below) to a third/fourth parameter..." clause
  each of those three rows carries is removed in the same edit, since
  there is no longer a widening for it to explain. Those three rows are
  therefore **not** touched by this Phase 1 draft — narrowing them now,
  ahead of the source, would fail `lld-check`'s own `ShapeAgrees` (Checks,
  below).
- The five committed `docs/intent/trace.md` — `lid-rs`, `cargo-lid-rs`,
  `lid-rs-shape`, `lid-rs-pipeline`, `xtask` — regenerated by `cargo test
  --lib --locked -- --ignored regen` in each crate, once the code above
  compiles; every `Marks:` line in all five disappears, and nothing else
  in them changes (`render`'s own claim ledger lines, sections and rows
  are untouched by this change).
- `lid-rs/docs/intent/shape.md`, regenerated by `cargo run -q -p
  cargo-lid-rs -- shape`: the `trace` row's Pinned count falls from 7 to
  6, losing the one `#[leaf]` mark `mark_ledger` carried (Shape and
  conformance, below); its Findings count is unaffected.

The README, HLD and this document's own base Behaviour/Shape/Decisions
prose (everything but the base Shape table's three arity rows, above) are
corrected now, in place, alongside this amendment's own draft — not
deferred to the cascade (see the edits below this amendment): they are
documentation naming the `Marks:` line, not code or a Shape-row fragment
`lld-check` compares against source, so nothing gates them against the
tree the way `ShapeAgrees` gates a Shape row.

### Shape and conformance

`lid-rs/docs/intent/shape.md`'s only row naming an item this change
retires is the `trace` crate's own Pinned count, which counts `#[leaf]`
marks rather than naming items by name: it stands at 7 today ("Amendment
2026-09-27 (mark counts)", Facts: "Pinned rises 6 → 7, from the one new
`#[leaf]` mark on `mark_ledger`") and falls to 6 once `mark_ledger` is
deleted with its mark. No `## Findings` row anywhere in `shape.md` names
`MarkLedger`, `marks_line`, `mark_ledger`, or the mark half of
`sections`/`section`/`trusted` — none of the six was ever flagged there
(this document, "Burn-down: the shape ramp's six rule-B findings," pinned
`citations`, `ledger`, `render`, `row`, `sections` and `slice_of`;
`mark_ledger`'s own `#[leaf]` came later, from "Amendment 2026-09-27
(mark counts)" alone, and needed no Findings row of its own to begin with,
since a single struct-literal tail statement fails rule A unconditionally
— the same reason `ledger` already carried the mark). `lid-rs/docs/intent/conformance.md`'s
five findings under `lid_rs::trace::spec::*` are all S2-noun, on claims
this change does not touch (`EachSectionCarriesTheLedgerOfItsOwnClaims`
confirmed among them, unrelated to marks); none names a retired claim, so
the count stays at 5. This document's own base `## Shape` table is covered
in Landing, above.

### Decisions

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Whether `trusted`'s canary check goes now or waits for `MARKS` in change 5 | Now: `trusted` drops its fourth parameter and the `&& canary::mark_is_present(marks)` operand in this change | Wait, and leave `trusted` checking a mark canary that no crate's document renders any longer | `trusted`'s own mark-canary check exists to protect `render`'s composition of the `Marks:` line from a stripped `MARKS` — the identical reasoning the triple canary already carries for claims. Once nothing composes a `Marks:` line, the check protects a rendering this same commit deletes, in the same file, which is the divergence tenet 1 forbids. `MARKS` and the canary mark itself — `registry::canary::mark_is_present`, `CANARY_MARK_ITEM`, the hand-registered static — are not `trace`'s own items and are untouched; they still guard `MARKS`'s own presence claim, `TheMarkCanaryIsEnumerableWhereverTheCrateIsLinked`, inside `registry`'s own test. Only `trace`'s own use of that canary goes. |
| Whether a section keeps an empty line where `Marks:` stood | No: the document reverts to its pre-amendment shape exactly, a blank line then the next heading or table, with nothing standing in the `Marks:` line's old place | A blank line marking where a `Marks:` line used to stand; a comment noting the line's retirement | `document_text`/`section_text` compose the document from `format!`, not from a template with a slot to leave empty — reverting each format string to its pre-amendment form is the same one-line change either way, and an empty line marking an absence is exactly the report-nobody-reads shape constraint 3 refuses: a blank line means nothing to a reader who never saw the line it once held, and everyone who did already has `git log` (tenet 1: "git history is the revision record"). |
| How the subtraction lands | One hand `cascade:` commit following this amendment, gated by `phase-check 7`'s own floor | Phases 2-7 by their own agents; a forced edit for deletion, built first | Identical to change 1's own row and for the identical reason: Phase 2 cannot delete a claim its slice's code still cites, and no later phase may edit the claims file (`cargo-lid-rs/src/phase/lld.md`, "Amendment 2026-09-29 (mark counts retired)", Phase sequencing and Deferred item 1, which names this exact cost as paid by "every change below that retires a claim by deletion, not only this one"). Building a forced edit for deletion first would close the gap for every future retirement, but that is a change to `admits_forced_edit`'s own policy, not a claim of this one's, and using it here would make this change wait on a policy change it does not otherwise need. |

### Deferred

1. `#[implements]`'s own acceptance of `#[lid(untraced)]` and
   `#[lid(untyped_error)]` — `lid-rs-macros/src/lld.md` (change 3).
2. The outcome probe's sentinel tier — `lid-rs/src/validate/lld.md`
   (change 4).
3. `MARKS` and its vocabulary, including the mark canary
   (`registry::canary::mark_is_present`, `CANARY_MARK_ITEM`, the
   hand-registered `MARK` static) that `trusted` no longer calls but that
   still guards `MARKS`'s own presence claim — `lid-rs/src/registry/lld.md`
   (change 5).

This change decides none of their own shape, only that the writer goes
after the reader (change 1) and before them.
