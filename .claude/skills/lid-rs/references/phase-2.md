# Phase 2 — Derive claims (you propose, human approves)

One `#[derive(Spec)]` unit struct per atomic claim in `src/<slice>/spec.rs`,
beside the slice's `lld.md`; the EARS-shaped doc comment *is* the claim ("When
X, the system shall Y"). Nothing re-exports it — a claim's path names the slice
that owns it, so another slice cites it as `<slice>::spec::ClaimName`:

```rust
use lid_rs::Spec;

/// When a user submits valid credentials, the authentication service shall
/// return a session scoped to that user.
#[derive(Spec)]
pub struct ValidCredentialsYieldScopedSession;
```

Names are descriptive sentences, never numbers ([§3.2](https://bradvoth.github.io/lid-rs/spec/mapping.html)) — except genuine
foreign keys, which get `#[lid_rs::spec("SOC2-CC6.1-003")]` as a doc alias.

Checklist per claim, before proposing it:

- One *when*, one *shall* — no parenthetical alternatives.
- Both halves name something a test can construct or observe.
- An implementer for it exists in the LLD's shape table.
- It asserts something; a claim that only restates the LLD is rejected.
- It is one claim, not two — a claim needing "and" to state usually is.

If the slice's central mechanism has no claim, its tests will end up
attached to the wrong ones — check that before moving on.

Check `references/discipline.md` for this phase's rows (claim reuse across
slices) before stopping.

If the slice's directory is new, nothing declares `spec.rs` yet — and writing
that declaration is now this phase's job, not Phase 3's. Add it yourself, as
**one exact `pub mod spec;` line inserted at column zero** — no leading
whitespace, which would declare a different, private item nested inside an
inner `mod` — in the file resolved by existence: `src/lib.rs` for a
crate-root seat; else the slice's `mod.rs`; else its sibling `<slice>.rs`.

A claim reword that forces a validator's name through check 14 is likewise
this phase's to make, in the forced form alone: the changed line's first
token must be `fn` (modulo leading whitespace and `pub`/`pub(..)`/`async`/
`unsafe`/`const`/`extern "..."`), both names must be plain Rust identifiers,
and every byte the two lines differ by must lie inside the name token.
Nothing else in the declaration file or a renamed validator's file may
change alongside it.

This phase's check now **fails** on an in-scope changed entry that matches
neither form — naming the file and, for a rename, the first differing line
pair. An edit outside those two shapes that used to pass silently is refused
by name now.

Until the declaration line lands, the claims file is not compiled, so the
derive never reads it and the controlled language is not enforced on it —
hold the language by hand and say so in the commit.

**STOP for review.** Commit as `phase 2: claims for <slice>` once approved.
