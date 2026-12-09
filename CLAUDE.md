# LID-rs — self-hosted workspace

This workspace builds the LID-rs toolchain (`lid-rs`, `lid-rs-macros`, `cargo-lid-rs`, `xtask`, and the
operating skill) **using the LID-rs methodology on itself**. `README.md` is the
methodology's living specification; `lid-rs-pipeline/docs/intent/pipeline.md`
is the pipeline's — how the phases run unattended; `lid-rs/docs/intent/hld.md`
is this workspace's implementation design. When implementation reveals a flaw in the README, the
README is revised, not silently diverged from; git history is the revision record.

## LID Mode: Full

## LID artifact conventions (override skill defaults)

This repo uses LID-rs conventions from README §3/§11, **not** the classic-LID
paths the `linked-intent-dev` skill defaults to:

| Artifact | Location here | Not |
|---|---|---|
| HLD | `lid-rs/docs/intent/hld.md` (included via `#![doc = include_str!]` in `lid-rs/src/lib.rs`) | `docs/high-level-design.md` |
| LLD, per slice | `<crate>/src/<slice>/lld.md`, beside the code (included via `#![doc = include_str!("lld.md")]` inside `mod.rs`); the crate's `src/lld.md` where the crate root is the slice; workspace-only slices (book, skill, publish) at `docs/intent/<slice>/lld.md` | `docs/llds/`, and the pre-colocation `<crate>/docs/intent/<slice>/` |
| Atomic claims | `#[derive(Spec)]` unit structs in `<crate>/src/<slice>/spec.rs`, beside the slice's `lld.md`; doc comment is the claim, **descriptive names not numbered IDs** | `docs/specs/` EARS files, and the pre-colocation `src/spec/<slice>.rs` |
| Code → claim link | `#[implements(spec::ClaimName)]` | `// @spec AUTH-001` comments |
| Test → claim link | `#[validates(spec::ClaimName)]` on `#[cfg(test)]` unit tests in the lib (never under `tests/`) | `@spec` comments |

The skill's *process* discipline applies unchanged: phase stops, cascade
discipline, coherence pre-flight, context-free docs. Only the artifact formats
differ. Bootstrap window: until `lid-rs-macros` compiles, claims are plain
doc-commented unit structs and one hand-expanded spec/impl/validation triple
(the future canary) stands in for macro output.

## The eight phases (README §8)

0. Name the slice (a user-visible operation, not a component)
1. Write the LLD (human-owned; agent drafts) — `<crate>/src/<slice>/lld.md`
2. Derive claims (agent proposes, human approves) — `<crate>/src/<slice>/spec.rs`
3. Layer-0 skeleton: signatures + `#[implements]` + `todo!()`; `cargo check` passes
4. Descend one layer, breadth-first; check and review at each layer
5. Failing-first `#[validates]` tests — confirm red against `todo!()`
6. Implement leaves (agent; review is a small local semantic question)
7. Gate (below), commit the slice
8. Change = LLD edit, cascaded via rename/`#[deprecated]`/`cargo check`

## The dispatch/work rule

A function either makes one flow decision (one `match` / `if-else` chain) or
does one unit of work — never both. Every branch is a decision; every decision
must exist as a claim. **A leaf with a branch in it is a requirement nobody
wrote down.** Do not raise clippy thresholds to make code fit; return to
Phase 1 and write the claim, or restructure.

## The gate (README §4.5) — run before any commit

A gate that exists, gates: run whatever subset currently applies, from the
first commit onward. Phases 2–7 of a slice are run by the phase agents
(`.claude/agents/lid-rs-phase-N.md`), whose stop hook runs the phase's check
(`cargo lid-rs phase-check N`; the full list below at `phase 7:`) and makes
the commit — the hook, not an agent, gates every phase commit. The main
session commits only Phase 1 and documentation, and runs the check by hand
for those. `phase-check 7` is the floor, and the WebAssembly compile of
`lid-rs` and `mdbook build book` are this workspace's own steps after it,
declared as `gate_extra` in the root manifest's `[workspace.metadata.lid_rs]`
and run by the same check. The hooks run the installed
`cargo-lid-rs`, not the working tree (refresh it with `cargo install --path
cargo-lid-rs --locked` after merging): a worker here edits the hook's own
source.

```bash
cargo run -p cargo-lid-rs -- lld-check   # the ten LLD document checks; needs a resolvable slice (branch `lld/<slice>`, or `--slice <name>`)
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --no-deps --document-private-items
cargo test --doc
cargo test --lib
cargo package -p lid-rs -p lid-rs-macros -p cargo-lid-rs -p lid-rs-shape --allow-dirty   # tarballs build standalone
cargo run -p cargo-lid-rs -- sync --check   # .claude/{skills,workflows,agents} == lid-rs/{skill,workflow,agent} (canonical; edit those)
cargo run -p cargo-lid-rs -- mutants   # check 12 from source (consumers: `cargo lid-rs mutants`)
cargo clippy -p lid-rs --target wasm32-wasip2 --locked -- -D warnings   # `lid-rs` on a WebAssembly target, where nothing registers (a `gate_extra` step; needs the target `rust-toolchain.toml` names)
mdbook build book                    # the site is assembled by inclusion; breaks on drift (the `gate_extra` step; phase-check 7 runs it after mutants)
```

## Tenets (order wins on conflict; full statements in the HLD)

1. **The spec follows reality it failed to predict.** Divergence between README
   and implementation is a doc bug first.
2. **A gate that exists, gates.** No development window where the repo would
   fail its own methodology.
3. **Constrained-first dependencies.** Core deps are `syn`/`quote`/`linkme`;
   escalate only with evidence the constrained option fails.

## Never

- Suppress compiler or linter warnings (`#[allow]`, threshold bumps) to make
  code pass — the firing lint is the system working. (Exception: the specific
  `#[allow]`s inside macro-generated registration statics, per README §5.1.)
- Put `#[validates]` tests under `tests/` — separate binaries never link into
  the registry (README §5.2).
- Parse Rust source to **resolve a name** — the graph comes from the registry,
  never from a second implementation of name resolution (README constraint 2).
  The constraint's own carve-out permits syntactic passes over one item's
  tokens, "classifying a body's shape, reading a signature's type tokens,
  because they resolve nothing; the line is resolution, not parsing" — which is
  what the shape pass (checks 15–18) is.
