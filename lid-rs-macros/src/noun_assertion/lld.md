# A type declares itself a noun

## Context and Design Philosophy

This change, `lld/noun_assertion`, delivers step (a) of a three-step design —
`derive(Traceable)` alone — replacing an earlier combined design that also
carried the subject assertion `derive(Spec)` will eventually emit; a
measurement showed the combined design could not land (below), so the owner
split the work into three steps. Step (b), a hand burn-down, and step (c), a
later change adding the assertion, follow this one — see "Later work,"
below.

**The measurement.** A temporary derive patch emitted
`fn __noun<T: ::lid_rs::vocab::Noun + ?Sized>(){}` for every controlled
claim's recorded subject, and `cargo check` counted the failures at
`a97de84`: 575 controlled claims, 165 carrying a subject and 410 none (the
step-3 prefix migration landed in the same commit, so 453 claims now carry an
actor). Of the 165 subjects, **zero compile** — `E0277` 124, `E0573` 27,
`E0782` 9, `E0107` 5 — because **no production type implements `Noun`
today**; only a test type, `HandDeclared`, carries the three impls, by hand
(`lid-rs/src/vocab/mod.rs:188-196`). The measurement's breakdown: 111 claims
over 26 workspace types (`lid-rs`, `cargo-lid-rs`, `lid-rs-pipeline`,
`lid_rs_shape`), 22 enum-variant claims, 9 claims naming a trait, 5 naming a
static or a module, and 18 naming a `std` or external type.

**Splitting into three steps.** This change delivers step (a) alone:
`derive(Traceable)`, its three impls, its claims, its fixtures, its phases —
nothing else. Step (b) is a hand burn-down after this change lands, giving
every workspace subject a noun. Step (c), `lld/noun_assertion--subjects`,
adds the subject assertion to `derive(Spec)`'s expansion, landing strict,
once the burn-down is done. Rejected: shipping the derive and the assertion
together, where the burn-down would have no commit of the derive to stand
on, because the derive's leaves and the assertion would land in the same
Phase 6/7 run; a new slice for the derive alone, which would add a second
acceptance file and a second set of slice machinery for no new crate
boundary — the proc-macro-crate constraint that forced this half into
`lid-rs-macros` in the first place does not change by splitting it again.
§"Later work" below outlines steps (b) and (c) and their order; neither is
this change's to design in full.

**The name stays `noun_assertion`.** The directory names the slice's eventual
full scope — steps (a), (b) and (c) together — not step (a) in isolation,
and the rename that produced it is still load-bearing:
`layout::crate_holding` returns the *first* workspace member (manifest
order) holding a module of the named directory (`cargo-lid-rs/src/layout/mod.rs:443`),
over a members list opening `lid-rs`, `lid-rs-macros` (`Cargo.toml:3`). A
`lid-rs-macros/src/vocab/lld.md` would resolve `vocab` to `lid-rs`
silently, and no phase of this slice could write a line against the right
directory. `lid-rs-macros/src/vocab/lld.md` was already deleted in the
commit that first added this file; that fact does not change here.

**This half is unblocked.** `lid-rs-macros/src/noun_assertion/compile-time-accepted`
is already committed beside this document (verified in the tree at
`a97de84`), so the acceptance gate that once refused every edit to this
slice — `cargo-lid-rs/src/phase/mod.rs:462`, `:471` — no longer applies.
Phase 2 may run once this amendment is approved.

## Facts, verified 2026-09-23 at `a97de84`

| Fact | Where |
|---|---|
| `compile-time-accepted` is already committed beside this document | `lid-rs-macros/src/noun_assertion/compile-time-accepted` |
| `lid-rs-macros` still declares `proc-macro = true` and names `lid-rs` its `companion` | `lid-rs-macros/Cargo.toml:14-15`, `:28` |
| `noun_assertion` is already flipped to `deny` in `shape.slices`, alongside `graph`, `registry`, `vocab` | `Cargo.toml:54-60` |
| A new slice's `ShapeCounts` baseline is 0; at `deny` any A/B/V finding — private items included — refuses the Phase 7 gate; at `warn` (the crate-root `lid-rs-macros` slice's own level) a *rise* in the count refuses it just the same | `Cargo.toml:47-60`, workspace convention |
| `derive(Outcome)` refuses a generic or non-enum target with one `syn::Error::new_spanned` message; `derive(Spec)` refuses a generic or non-unit-struct target the same way | `lid-rs-macros/src/expand.rs:156-164` (`plain_enum`), `:189-198` (`ensure_unit_struct`) |
| No existing derive in this workspace accepts both a struct and an enum target, and none admits a lifetime parameter | same two functions |
| The measurement's subjects include two lifetime-generic structs with no type or const parameter: `trace::Section<'a>` (3 claims) and `validate::Returned<'a>` (2 claims) | `lid-rs/src/trace/mod.rs:49`, `lid-rs/src/validate/mod.rs:680` |
| `wildcard_enum_match_arm = "deny"` and `shape.dispatch_arms = 3` are both set workspace-wide | `Cargo.toml:39`, `:51` |
| `lid-rs/src/lib.rs` already re-exports the trait `vocab::Traceable` at the crate root, and the macro derives `Spec`, `Outcome` from `lid-rs-macros` in the same kind of statement | `lid-rs/src/lib.rs:50`, `:52` |
| `__private` already re-exports `Declared` and `linkme`, addressed by a derive's emission | `lid-rs/src/lib.rs:297-299` |
| `ClaimMeta` already carries `actor` and `subject`, both `&'static str`, populated since `e0dceac` | `lid-rs/src/claim/mod.rs:57-72` |
| The actor-prefix migration is complete: 453 of the workspace's controlled claims carry a marked actor | measurement (above); `a97de84` |
| `derive(Outcome)`'s trybuild harness calls `t.pass(...)` and `t.compile_fail(...)` on one `TestCases` in one test fn | `lid-rs/src/outcome/mod.rs:417-419` |
| The outcome slice's own registration fixture declares its enum inside an inner module, so the derive's recorded key is checked against the definition site and not the crate root or the invocation site | `lid-rs/src/outcome/mod.rs:426-430` |
| `derive(Spec)` is applied live on hundreds of production claim structs across the workspace (976 occurrences); `derive(Outcome)` is applied only inside `tests/ui/outcome/` and by the hand-written canary — neither fact bears on this derive, whose own risk is specific to its own skeleton window (Behaviour, below) | `git grep -cE "derive.Spec." lid-rs-macros; git grep -cE "derive.Outcome."` |
| `Phase::One`'s check is `LldChecks`, `Doc`, `DocTests` — no clippy, which the workspace CLAUDE.md runs by hand for a Phase 1 commit | `cargo-lid-rs/src/phase/mod.rs:1396` |
| Phase 2's row for a proc-macro slice is the claims file, `src/spec/mod.rs`, **and the slice's own module file and directory** (`spec_files` chained with `module_and(code, &[])`), in either seat — `src/lib.rs` is not in it | `cargo-lid-rs/src/phase/policy.rs:580-585` (`own_table`), `:598-604` (`companion_table`), `:622-624` (`spec_files`), `:641-645` (`module_and`) |
| Phases 3 and 4 admit `src/lib.rs` in both seats; Phases 5 and 7 admit it in **neither** | `cargo-lid-rs/src/phase/policy.rs:584`, `:602` (admitted); `:585`, `:603` (not admitted) |
| The companion seat's Phases 5 and 7 admit `tests/ui` | `cargo-lid-rs/src/phase/policy.rs:603` |
| A claim needing a `src/lib.rs` edge after Phase 4 has run has no phase left that can add it, and check 10 fails at the gate on a file Phase 7 may not open | `lid-rs-macros/src/claim/lld.md:480-486` |
| `require_red_set` fails an empty red set, naming `no claim added since {base}` | `cargo-lid-rs/src/phase/mod.rs:2088-2090` |
| Check 12's mutant-to-test mapping selects by `(file, function)`, matching an implementation edge's own recorded `file` — a hand edge's `file` is wherever the `noun_edge!`/`macro_edge!` invocation sits (`lid-rs/src/lib.rs`, via `file!()`), never the mutated file in `lid-rs-macros`, so every mutant of a hand-edged item falls through to `TestPlan::FullSuite` | `cargo-lid-rs/src/mapping.rs:38-54` (`plan_for_mutant`), `:68-75` (`specs_for_fn`, filtered by `e.file == file`), `:80-86` (`specs_in_file`, same filter) |
| `lid-rs/src/lid_rs_macros/mod.rs` opens with a plain `//!` summary and no pointer to any LLD — the macros slice's own document is `lid-rs-macros/src/lld.md`, included from that crate's own `lib.rs`, not from its companion | `lid-rs/src/lid_rs_macros/mod.rs:1-7` |
| Verified empirically against `lid_rs_shape::classify`, not read from the rule source alone: `noun_target`'s 2-arm tuple match is `dispatch_arity: 2`, `first_failed: Some(3)` (F3); the trybuild harness shape (`let t = TestCases::new(); t.compile_fail("…")`, alone or with a `t.pass("…")` beside it) is also `first_failed: Some(3)` (F3), not F5 — a literal glob argument is inadmissible under F3 before F5 is ever asked; `noun_impls`'s emission (a `let ident = &item.ident;` binding followed by `quote!`) is `first_failed: Some(1)` (F1), a plain reference is not one of F1's call forms; `derive_traceable`'s composed body (`let item = …?; noun_target(&item)?; let impls = noun_impls(&item); Ok(impls)`) and a `lib.rs`-shaped entry copying `derive_spec`'s own single method-chain tail both report `flow: true, first_failed: None` | scratch probe against `lid_rs_shape::classify`, this session, over bodies matching Behaviour and Shape below |
| README's check-2 row ("Broken doc link") is at `README.md:613`, not `:591` (which is now inside the shape-ramp prose) | `README.md:613` |
| The trait side of HLD row 17 — `Traceable`, `Declared`, `Noun`, the primitive impls, the crate-root re-exports, and every spike of the bound's behaviour against a re-export, a forged impl, or a primitive — is `vocab`'s, delivered and gated; this document does not repeat those spikes | `lid-rs/src/vocab/lld.md`, `lid-rs/src/vocab/mod.rs` |

## Behaviour

### What this change delivers

- **`derive(Traceable)`**, in `lid-rs-macros/src/noun_assertion/`, for a
  struct or an enum carrying no type or const parameter (a lifetime
  parameter is admitted): it emits `impl Traceable` (`NOUN` the type's own
  identifier), the seal (`impl ::lid_rs::__private::Declared`), and
  `impl ::lid_rs::Noun` — the three impls `lid-rs/src/vocab/mod.rs`'s own
  hand-written `HandDeclared` test type writes by hand today.
- **The refusal**: a type or const parameter, or a union, fails to compile
  at the derive, with one message naming the rule and the type's identifier,
  spanned on that identifier — four named fixtures (a generic struct, a
  generic enum, a const-parameter struct, a union), each pinned to that
  exact message and span.
- **The re-export**: `lid_rs::Traceable` (the derive) beside `lid_rs::Spec`
  and `lid_rs::Outcome` at the crate root, occupying the macro namespace
  where `lid_rs::Traceable` (the trait, already re-exported) occupies the
  type namespace.
- **Fixtures** under `lid-rs/tests/ui/noun_assertion/{pass,fail}/`, admitted
  by the companion seat's Phase 5 and Phase 7 rows — no hand commit needed to
  land them, unlike the assertion half this document once carried.

**What it is not.** It does not read a claim, a link, or a target — that is
step (c)'s. It does not decide which workspace types get the derive — that
is step (b)'s. It adds no attribute besides the derive itself: no ramp, no
`#[lid(...)]`-shaped opt-out, because nothing here is enforced yet for an
opt-out to excuse.

### A struct or an enum, no type or const parameter, or a refusal naming the type

The measurement's own subjects are the reason both target kinds — and a
lifetime parameter — matter: workspace types that will eventually carry this
derive include ordinary structs (`validate::Trace`, `registry::SpecMeta`),
ordinary enums (`claim::Pattern`, `phase::Step`, `shape_report::Level`), and
two lifetime-generic structs with no type or const parameter,
`trace::Section<'a>` and `validate::Returned<'a>` (Facts). A struct-only
derive, matching `derive(Spec)`, or an enum-only derive, matching
`derive(Outcome)`, would leave step (b) needing two derives for one
half-page of impls; refusing every generic parameter, matching both of
those, would leave those two lifetime-generic subjects with no derive to
carry at all. So the check is one dispatch over a tuple — the target kind,
and whether every generic parameter is a lifetime:

```rust,ignore
fn no_type_or_const_params(generics: &syn::Generics) -> bool {
    generics.params.iter().all(|p| matches!(p, syn::GenericParam::Lifetime(_)))
}

match (&item.data, no_type_or_const_params(&item.generics)) {
    (Data::Struct(_) | Data::Enum(_), true) => Ok(()),
    _ => Err(syn::Error::new_spanned(
        &item.ident,
        format!(
            "lid-rs: derive(Traceable) applies to structs and enums with no type or const parameters; `{}` is neither",
            item.ident
        ),
    )),
}
```

**A type or const parameter is refused; a lifetime is admitted.** `NOUN` is
one associated constant, and a type parameter's identity is not one thing
until it is monomorphised — `stringify!(#ident)` would record the same
string for every instantiation, which is not what "a type declares itself a
noun" is meant to promise for a type parameter. A lifetime carries no such
ambiguity: erasing it changes nothing about what the type *is*, so `NOUN` is
one bare identifier whichever lifetime the caller instantiates, and there is
no per-instantiation meaning to invent. `derive(Spec)` and `derive(Outcome)`
refuse every generic parameter, lifetimes included — but their targets are
unit structs and field-less enums, which never carry one; refusing a
lifetime here would leave `Section` and `Returned` with no derive at all. A
union is refused because nothing in the measurement or in `README.md`
§3.6's vocabulary list names one.

**The two-arm tuple match, not a three-arm match on `Data`.** `syn::Data` is
`#[non_exhaustive]`, so a match directly on `&item.data` naming its three
variants still needs a wildcard arm, and `wildcard_enum_match_arm = "deny"`
(`Cargo.toml:39`) is what makes that costly here: three named arms plus a
wildcard reaches `shape.dispatch_arms = 3` (`Cargo.toml:51`), and
`noun_target` already fails F3 (below) — a leaf whose dispatch arity reaches
the threshold is rule A's finding, at `deny`. Matching the tuple
`(&item.data, no_type_or_const_params(...))` keeps the match at two arms
however many of `Data`'s variants the first element's pattern names,
because the wildcard closes the *tuple*, not `Data` alone.

### The three impls, and what `NOUN` records

```rust,ignore
impl ::lid_rs::Traceable for Username { const NOUN: &'static str = "Username"; }
impl ::lid_rs::__private::Declared for Username {}
impl ::lid_rs::Noun for Username {}

// A lifetime parameter carries through unchanged:
impl<'a> ::lid_rs::Traceable for Section<'a> { const NOUN: &'static str = "Section"; }
impl<'a> ::lid_rs::__private::Declared for Section<'a> {}
impl<'a> ::lid_rs::Noun for Section<'a> {}
```

`NOUN` is the type's identifier, read with `stringify!(#ident)`, and not its
module path. This matches the convention `vocab`'s primitive impls already
fixed (`records_its_own_spelling!`, `lid-rs/src/vocab/mod.rs:82-90`): a
noun's recorded name is what a span or a message shows a reader, and reading
as `Username` rather than `myapp::auth::Username` is the whole reason
`Traceable::NOUN` is a separate thing from `Spec::NAME` and `Outcome::NAME`,
both of which *do* carry the defining module path because their job is
citation, not display. The impls themselves are generic wherever the type
is, produced from `item.generics.split_for_impl()`:

```rust,ignore
let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();
quote::quote! {
    impl #impl_generics ::lid_rs::Traceable for #ident #ty_generics #where_clause {
        const NOUN: &'static str = stringify!(#ident);
    }
    impl #impl_generics ::lid_rs::__private::Declared for #ident #ty_generics #where_clause {}
    impl #impl_generics ::lid_rs::Noun for #ident #ty_generics #where_clause {}
}
```

### The companion, the fixtures, and how Phase 5 gets a red set safely

`lid-rs-macros` has no dev-dependencies and no `#[cfg(test)]` items — the
same fact that forced the `claim` and `outcome` slices into trybuild — so
every validation of this derive is a trybuild fixture through a harness in
the companion module, `lid-rs/src/noun_assertion/mod.rs`, exactly as
`lid-rs/src/lid_rs_macros/mod.rs` and `lid-rs/src/claim/mod.rs` already have
one each.

**Both the positive and the negative case are trybuild fixtures — neither is
an ordinary `#[cfg(test)]` unit test applying the derive to a live type.**
Between Phase 3's skeleton and the leaf's real implementation,
`derive_traceable`'s body is `todo!()`. A proc-macro's `todo!()` panics at
the call site the moment anything invokes it — so a test struct declared
`#[derive(Traceable)] struct Derived;` directly inside
`lid-rs/src/noun_assertion/mod.rs`'s own test module would panic mid-compile
of `lid-rs` itself, breaking `cargo check` and `cargo test --lib` for the
*entire* crate, not failing one assertion. A trybuild fixture does not have
this problem: trybuild compiles each fixture as its own throwaway package
under `<target>/tests/trybuild/<crate>/`, isolated from `lid-rs`'s own build,
so a `pass/` fixture applying the derive to a real struct simply fails to
compile — which is exactly Phase 5's honest red — with no risk to the crate
that hosts the harness.

**The pass fixture declares a struct and an enum — and a lifetime-generic
struct — inside an inner module**, following the outcome registration
fixture's own precedent (`lid-rs/src/outcome/mod.rs:426-430`, Facts): nesting
the types one level down is what lets `main` tell a bare identifier from
anything path-shaped.

```rust,ignore
// lid-rs/tests/ui/noun_assertion/pass/parts.rs
mod inner {
    #[derive(lid_rs::Traceable)]
    pub struct Username;

    #[derive(lid_rs::Traceable)]
    pub enum Level { Info, Warn }

    #[derive(lid_rs::Traceable)]
    pub struct Section<'a>(&'a str);
}

fn assert_noun<T: lid_rs::Noun>() {}

fn main() {
    assert_noun::<inner::Username>();
    assert_noun::<inner::Level>();
    assert_noun::<inner::Section<'_>>();
    assert_eq!(<inner::Username as lid_rs::Traceable>::NOUN, "Username");
    assert_eq!(<inner::Level as lid_rs::Traceable>::NOUN, "Level");
    assert_eq!(<inner::Section<'_> as lid_rs::Traceable>::NOUN, "Section");
}
```

This one fixture is the red-then-green for two claims at once: the `NOUN`
claim (each `assert_eq!`, and that a nested type's recorded name has no
`inner::` in it), and the enum half — and the lifetime half — of the
three-impls claim, since a struct-only precedent proves nothing about either.

**The fail set is four fixtures, each pinned to one error naming the rule
and the identifier, spanned on it — not merely "fails to compile."** A
generic struct (a type parameter), a generic enum (a type parameter), a
struct with a const parameter, and a union. The const-parameter struct is
its own fixture because it is the one dimension of the claim a
type-parameter-only check would pass: a leaf written as
`generics.type_params().next().is_none()` correctly refuses the two
type-parameter fixtures, and only a fixture that is a struct with a const
parameter and nothing else — `struct S<const N: usize>;` — catches such a
leaf wrongly admitting it. The message and the span both matter: without
them, a `compile_fail` assertion alone is close to vacuous for the three
parameter-carrying cases, because a derive that emitted nothing readable for
a type or const parameter would already fail those three fixtures with
rustc's own `E0107` (`missing generics for struct`/`enum`) the moment the
emission's `#impl_generics`/`#ty_generics` disagreed with the target — a
compile error that says nothing about *this* rule and would still fire even
if `noun_target`'s own refusal check were gutted; the const-parameter struct
is no exception to that risk, so the pin matters for it too. The union case
is the one the bare `compile_fail` expectation catches on its own even under
a vacuously-permissive `noun_target`, since nothing else in the emission has
an opinion about a union; pinning the message on all four is what makes the
refusal claim's own logic, not incidental fallout, the thing every fixture
demonstrates.

`pass/` fixtures need no `.stderr` pin — a passing trybuild case is proven by
its own `fn main()` compiling and running; the four `fail/` fixtures each
need one, and none can be written until the real refusal message exists
(What lands by hand, below).

## Later work: the burn-down and the subject assertion (steps b and c)

Not this change's phases. Recorded here only so a reader of this document
knows what follows it and in what order.

**Step (b), after this change lands.** A hand burn-down: every workspace
subject the assertion would eventually reject gets `derive(Traceable)` (a
struct or an enum, lifetime parameters included) or is relinked (a variant
target moves to its owning enum's derive; a trait, a static, or a module
target is relinked to the type it is about, or its subject link is dropped;
a `std` or external type either becomes a domain noun the workspace owns or
the claim drops the subject link). The set is defined by rule — "every
subject the assertion would reject" — not by the measurement's list, which
is evidence of the set's size today and will drift before step (c) lands.
Expect a change branch per slice, not one hand commit, on the same reasoning
`lid-rs-macros/src/claim/lld.md` already gives for its own burn-down: 111
workspace-type claims across 26 types is design work with claims of its own.

**Step (c), `lld/noun_assertion--subjects`, after the burn-down.** Adds the
bound `derive(Spec)`'s expansion emits — a `const _` asserting the subject's
target implements `Noun` — and lands it **strict, with no ramp**. A proc
macro cannot warn on stable, so a `nouns` lexicon key admitting `off`,
`warn`, or `error` would mean `warn` is really `off`, a check that does not
gate; and the burn-down step (b) performs is bounded (26 derive lines plus
roughly 54 claim relinks by the measurement), unlike the 176-of-177
violation count the `#[lid(free)]` ramp pattern was built for. Whether a
claim struct can itself be a noun — two held claims in `cargo-lid-rs` link
another claim's struct as their trigger — is still open (Open Question
below) and is step (c)'s to close, not this document's.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| HLD row 17's second slice splits into three steps, not two | This change delivers step (a), `derive(Traceable)`, alone; step (b) is a hand burn-down; step (c), a later change, adds the assertion, strict | Ship the derive and the assertion together, as this document tried until 2026-09-23; a new slice for the derive alone | The measurement: 0 of 165 held subjects compile against the bound today. Shipping both together gives the burn-down no commit of the derive to stand on, since the derive's leaves and the assertion would land in the same Phase 6/7 run. A new slice adds a second acceptance file and slice machinery for no new crate boundary — the proc-macro constraint that put this in `lid-rs-macros` is unchanged either way. |
| The assertion (step c) lands strict, with no ramp | Recorded here as the owner's ruling, though it governs step (c)'s document | A `nouns` lexicon key admitting `off`, `warn`, or `error`, readable from inside the derive, as this document once recommended | A proc macro cannot warn on stable, so `warn` is really `off` — a check that does not gate. The burn-down (step b) is bounded (about 26 derive lines, about 54 claim relinks), unlike the 176-of-177 violations the `#[lid(free)]` ramp pattern exists for. A lexicon key would also change slice 15's schema for a one-time, bounded cost. |
| The burn-down's set (step b) is defined by a rule, not enumerated | "Every subject the assertion would reject" | The measurement's own list, taken as the definition | The measured list (111 workspace-type claims, 22 variant claims, 9 trait claims, 5 static/module claims, 18 std/external claims) is today's count and will drift before step (c) lands; defining the set by what the assertion rejects keeps the burn-down correct after the workspace changes, rather than re-measuring it. |
| `derive(Traceable)` accepts a struct or an enum with no type or const parameter; a lifetime parameter is admitted | One dispatch on a tuple: the target kind, and whether every generic parameter is a lifetime | Struct-only, matching `derive(Spec)`; enum-only, matching `derive(Outcome)`; refuse every generic parameter, lifetimes included, matching both | The measurement's own subjects are both target kinds, and two of them — `trace::Section<'a>`, `validate::Returned<'a>` — are lifetime-generic with no type or const parameter. Refusing every generic parameter would leave those two subjects with no derive to carry in step (b). `NOUN` is one associated constant, so a type or const parameter (which changes the type's identity per instantiation) is refused; a lifetime (which does not) is not. |
| `noun_target`'s dispatch is a two-arm match on a tuple, not a match naming `Data`'s variants directly | The tuple scrutinee `(&item.data, no_type_or_const_params(...))`, two arms | A match on `&item.data` alone, naming `Struct`/`Enum`/`Union` | `syn::Data` is `#[non_exhaustive]`, so a direct match still needs a wildcard even after naming all three variants, and `wildcard_enum_match_arm = "deny"` (`Cargo.toml:39`) makes that reach `shape.dispatch_arms = 3` (`Cargo.toml:51`) — a rule-A finding at `deny`, since `noun_target` is already a leaf. The tuple form's wildcard closes the tuple, not `Data`, so the match stays at two arms. |
| Both `derive_traceable` and the crate's `#[proc_macro_derive(Traceable)]` entry are written to verifiably classify as flow | The tail of each names its last value by a bound local (a path), never a nested call — `let impls = noun_impls(&item); Ok(impls)`, and the entry copies `derive_spec`'s own single method-chain tail | A tail nesting the call directly, e.g. `Ok(noun_impls(&item.ident))` | Verified empirically against `lid_rs_shape::classify`: a call's argument must be a path, a field access, a reference, or an accessor chain (F3) — a nested call is none of those, and would make the function a leaf. `lib.rs` is the crate-root `lid-rs-macros` slice's own rule-B file, so a `pub fn` there that read leaf without carrying `#[leaf]` would be a new finding the `warn`-level ratchet refuses on sight, not only a `deny`-level one. |
| Every edit to `src/lib.rs` this slice needs — the module declaration, the derive's entry point, the crate-root re-export, and the hand-edge block — lands at Phase 3 or Phase 4, never Phase 5 or 7 | All four land together, admitted by policy | Leave the hand-edge block, or the re-export, for a later phase or a hand commit nearer the gate | `policy.rs`'s own tables admit `src/lib.rs` at Phases 3 and 4 in both seats and at neither Phase 5 nor 7 (`policy.rs:584`, `:602` vs `:585`, `:603`). `lid-rs-macros/src/claim/lld.md:480-486`'s own lesson: a claim needing a `src/lib.rs` edge after Phase 4 has run has no phase left to add it, and check 10 fails at the gate on a file the Phase 7 agent may not open. |
| The `.stderr` pins land through a dedicated hand step between the leaves and the gate, not inside the Phase 7 seat's own run | The `lid-rs-phase-7` seat writes the leaves and ends its turn without a commit; the main session runs `TRYBUILD=overwrite`, reads each pin against the claim it promises, and commits the pins alone as a `cascade:` hand commit; the seat is then resumed to end with its commit, which starts the gate (adopting `lid-rs-macros/src/claim/lld.md`'s "Hand commit D") | Letting the worker copy trybuild's `.wip` output into a pin by hand; a deliberately failing first gate run | Phase 6 has no stop of its own — the phase-7 agent writes the leaves and its stop starts the gate — and the worker has no shell, so it cannot run `TRYBUILD=overwrite` itself. Copying `.wip` output is a guess at what the compiler would say, which this document elsewhere forbids for exactly this reason; a gate deliberately run to fail wastes the run and still needs the same hand step before a second one can pass. |
| The four `fail/` fixtures are each pinned to the refusal's exact message and span, not merely asserted to fail | One `.stderr` per fixture, naming the rule and the identifier, spanned on it | Assert only that each fixture fails to compile, with no pin | Without the message, a generic struct, a generic enum, or a const-parameter struct can fail to compile for an unrelated reason — `E0107`, if the emission's generics handling disagreed with the target — which says nothing about this rule and would still fire even with `noun_target`'s own check removed. Pinning the message is what ties each fixture's redness to the rule it exists to demonstrate, matching check 13's own contract of one compile error naming the rule and the offending text. |
| `NOUN` is the type's bare identifier (`stringify!(#ident)`), not its module path | Identifier only | The full path, as `Spec::NAME` and `Outcome::NAME` already record for citation | Matches the convention `vocab`'s primitive impls already fixed (`records_its_own_spelling!`). `Traceable::NOUN` is what a span or a message displays to a reader; `Spec::NAME`/`Outcome::NAME` exist to be cited unambiguously, a different job that needs the path. |
| The pass fixture nests its types in an inner module | One fixture, `pass/parts.rs`, a struct, an enum, and a lifetime-generic struct under `mod inner` | Top-level types, or three separate pass fixtures, one per kind | Following the outcome registration fixture's own precedent (`lid-rs/src/outcome/mod.rs:426-430`): nesting one level down is what lets `main`'s `assert_eq!` tell a bare identifier (`"Username"`) from anything a top-level declaration could not distinguish from a qualified one. One fixture, not three, because all three prove the same two claims (`NOUN`, and the three impls' enum and lifetime halves) and check 12's plan is already `FullSuite` for every mutant here regardless of how the fixtures are split (Notes for Phase 5, below). |
| Claim granularity: the three impls (any admitted target kind) are one claim; `NOUN`'s value is a second; the refusal (four fixtures, one rule) is a third | Three claims | One claim bundling all of it; one claim per target kind and per refusal case | The three impls are emitted atomically for whichever admitted kind is given — nothing here branches between struct, enum, and lifetime-generic in a way a claim could be cut along — so there is nothing for further splitting to falsify independently. `NOUN`'s value (identifier, not path) is a separate, independently-wrong-able fact. The refusal is one rule with four demonstrations, the same shape `vocab`'s `NoPrimitiveIsANoun` already takes across many primitives in one claim. |
| The derive's re-export shares the identifier `Traceable` with the trait, at the crate root | `pub use ::lid_rs_macros::Traceable;` beside `Spec`, `Outcome` | A dedicated module for the derive, to avoid one name meaning two things | Rust's macro and type namespaces are already separate — `Spec` and `Outcome` already reuse their trait's identifier for their derive with no conflict — and hiding the derive in its own module would make `use lid_rs::{Traceable, Noun}` insufficient for a consumer who wants both. |
| The directory stays `noun_assertion`, not renamed to name step (a) alone | Unchanged from the pre-split document | Rename to something like `traceable_derive` for this change, since step (a) alone does no assertion | `crate_holding` takes the first workspace member (manifest order) holding a module of the named directory (`layout/mod.rs:443`), over a members list opening `lid-rs`, `lid-rs-macros` (`Cargo.toml:3`); a second rename now would just have to be undone when step (c) adds the assertion under the same slice. The name describes the slice's full scope across all three steps, not step (a) in isolation. |

## Open Questions & Future Decisions

### Closed

**Open Question 1 — whether the burn-down completes before this slice runs,
or the assertion ships behind a ramp.** Closed by the split: this question
was about the combined design's landing precondition, and this document's
own phases now carry no assertion to precondition. Resolution: it moves
whole to step (c)'s document, where the owner's ruling already answers it —
no ramp (Decisions, above).

**Open Question 2 — what a function or module target should say when it
cannot be a subject.** Closed by the step-3 prefix migration. Every
operation link in a controlled claim is now marked (`fn@`, `derive@`,
`macro@`, `method@`, per `a97de84`), so an unmarked function or module link
is not a shapeless case for the assertion to describe badly — it is a
*subject*, and step (c)'s assertion refuses it as `E0573`, naming the type.
Evidence: the measurement's own breakdown — 22 enum-variant claims, 9 trait
claims, 5 static/module claims — is what step (c)'s assertion will actually
reject.

**Open Question 3 — whether `derive(Traceable)` and the assertion should be
two slices.** Closed: neither two slices nor one — three steps of one slice.
Resolution and rejected alternatives are recorded in Decisions, above.

### Open

**4. Whether a claim item can itself be a noun.** Two held claims in
`cargo-lid-rs` link another claim's struct as their trigger (`catalog`'s
`AnUnbuiltCommandRefusesWithTheCatalogsReason`, `sync`'s
`PackageNamesEveryPublishingMemberInOneInvocation`). A claim struct is a unit
struct and could carry `derive(Traceable)`, which would make "a claim" a
noun of the `claim` slice. The measurement found no claim-struct subjects
among the 165 held today, so nothing forces the answer now; it is step (b)'s
or step (c)'s to close, not this document's.

### Deferred

1. `#[trace(redact)]`, `#[trace(skip)]` and README §6.5's field selection.
   Cause: they describe what a **span** records, and there are no spans until
   slice 20 (delivered; the policy attributes themselves are not).
2. The seventeen LLDs' prose vocabulary links, and which slices gain a
   vocabulary file. Cause: a rewrite from zero, per slice as each is next
   touched. Held on `vocab`'s own Deferred 2 (`lid-rs/src/vocab/lld.md`).
3. A rule that an LLD must link its nouns. Cause: check 2 fires only on a
   written link that fails to resolve (`README.md:613`), so the positive rule
   needs `lld-check` to read the document, which is slice 13's own tool.
4. README's and the HLD's amendment for this half. Cause: no gate step reads
   README against the code, so nothing stops on it — a main-session
   documentation commit after this change's Phase 7 gate, updating HLD row
   17 to name three steps (delivered: the derive; deferred: the burn-down
   and the subject assertion) and amending README §3.5/§3.6 where they still
   describe the assertion as this slice's alone.
5. Step (b)'s burn-down and step (c)'s subject assertion, in full design.
   Cause: step (b) is a per-slice cascade with claims of its own, and step
   (c) is a later change (`lld/noun_assertion--subjects`); neither is this
   change's phases to run. §"Later work," above, records their order and the
   owner's rulings that already bind them.

## What lands by hand, and in what order

Far shorter than the combined design's, because nothing here is called from
`derive(Spec)`'s expansion: there is no live claim this slice's leaves could
break by existing, and so none of the burn-down-before-Phase-6 machinery the
`claim` and `outcome` slices needed applies.

**0. `compile-time-accepted` — already done.** Committed beside this
document before this amendment was drafted; verified in the tree. This
slice's phases may run without a further human act.

**1. `lid-rs/src/noun_assertion/mod.rs` and `pub mod noun_assertion;` in
`lid-rs/src/lib.rs` — between Phases 2 and 3.** Phase 2's *write* policy is
wide enough to cover both files: `spec_files(claims)` chained with
`module_and(code, &[])` (`cargo-lid-rs/src/phase/policy.rs:580-585`,
`:598-604`) admits the claims file and the slice's own module file and
directory alike. But a second, narrower rule judges what that widened row's
*commit* may actually contain: `forced_edit_scope` subtracts only
`spec_files` from the same widened row, never `module_and` (`policy.rs:1780-1783`),
so `mod.rs` stays inside the scope `judge_changed_entry` judges — and that
function refuses a `Created` entry by name, before any line of it is read
(`policy.rs:1292-1309`; the same seat/check disagreement is named at
`cargo-lid-rs/src/phase/lld.md:2199-2217`). `spec.rs` is spared only because
`spec_files` excludes it from that scope. So Phase 2 writes
`lid-rs/src/noun_assertion/spec.rs` as ordinary work, and a Phase 2 agent
that also *creates* `lid-rs/src/noun_assertion/mod.rs` is permitted by the
seat and then refused by phase-check 2's ForcedEdits step. The hand commit
between Phases 2 and 3 therefore carries both files this slice still needs
before Phase 3 can run: it creates `lid-rs/src/noun_assertion/mod.rs` (a
`//!` summary plus `pub mod spec;`) and adds `pub mod noun_assertion;` to
`lid-rs/src/lib.rs` — the crate-root declaration that makes the module part
of the crate at all, which is Phase 3's and 4's row, not Phase 2's. Until
both land, `cargo check` at Phase 2 has no module to pass over at all, check
13 never reads the claims, and the gap would surface at Phase 5 as "nothing
registers." Landing it here instead puts check 13's rejections inside an
agent that cannot open the claims file to fix them. Slices 18, 19 and 21 all
landed their own equivalent hand commits between Phases 2 and 3 and all
three then had every claim accepted first time. Do that.

The companion module carries no `lld.md` of its own — a slice's document is
never under its companion — so `lid-rs/src/noun_assertion/mod.rs` opens with
a plain `//!` summary, as `lid-rs/src/lid_rs_macros/mod.rs:1-7` does; neither
file points at an LLD, since the pointed-to document lives in the other
crate and a `//!` comment cannot usefully name it there.

**The Doc step is red from this line landing until Phase 3 writes the
re-export, and that is expected.** The claims' actor links —
`` [`Traceable`](derive@crate::Traceable) `` — do not resolve until
`pub use ::lid_rs_macros::Traceable;` exists in `lid-rs/src/lib.rs`, which is
Phase 3's, so `cargo doc` fails under
`-D rustdoc::broken_intra_doc_links` for the window between this hand commit
and that phase. It closes at Phase 3 and needs no workaround before then.

**Every other `src/lib.rs` edit this slice needs lands at Phase 3 or 4,
never later.** The derive's `#[proc_macro_derive(Traceable)]` entry, the
`pub use ::lid_rs_macros::Traceable;` re-export, and the hand-authored
`noun_edge!` block are all admitted at Phases 3 and 4 in their respective
seats (`policy.rs:584`, `:602`) and in **neither** Phase 5 nor 7
(`:585`, `:603`) — so all three are ordinary phase work, and none is a hand
commit, but none may be deferred past Phase 4 either.
`lid-rs-macros/src/claim/lld.md:480-486` names the cost of missing that
window: a claim needing a `src/lib.rs` edge after Phase 4 has run has no
phase left to add it, and check 10 fails at the gate on a file the Phase 7
agent may not open.

Three `noun_edge!` invocations, each naming which item the claim is kept by:
the refusal claim names `"lid_rs_macros::noun_assertion::noun_target"`; the
three-impls claim and the `NOUN`-value claim both name
`"lid_rs_macros::noun_assertion::noun_impls"`, as two separate
`noun_edge!(spec, item)` invocations sharing one item string — the macro
takes exactly one (claim, item) pair per invocation, as `macro_edge!` and
`claim_edge!` already do (`lid-rs/src/lib.rs:76-90`, `:117-…`).

**2. The `.stderr` pins — a dedicated hand step between the leaves and the
gate.** Phase 6 has no stop of its own: the `lid-rs-phase-7` agent writes the
leaves and its stop is what starts the gate, and the worker has no shell, so
it cannot run `TRYBUILD=overwrite` itself. Adopting
`lid-rs-macros/src/claim/lld.md`'s "Hand commit D" pattern:

1. The `lid-rs-phase-7` seat implements the two remaining leaves,
   `no_type_or_const_params` and `noun_impls` — `derive_traceable`'s flow
   body (Phase 3) and `noun_target`'s two-arm tuple match, the one decision
   of the layer below (Phase 4), are already written — then ends its turn
   without a commit, ready for the hand step, not for the gate.
2. The main session runs `TRYBUILD=overwrite` over the now-real leaves,
   reads each of the four generated `.stderr` files against the exact text
   its claim promises — the rule's message and the identifier it names,
   spanned on it — and commits the four pins alone, as a `cascade:` hand
   commit.
3. The `lid-rs-phase-7` seat is resumed on the same branch. It re-reads the
   now-pinned fixtures and ends its turn with its ordinary commit, which
   runs this phase's check and, on a pass, makes the phase commit — starting
   the gate.

Rejected: letting the worker copy trybuild's `.wip` output into a pin by
hand, which is a guess at what the compiler says and not a reading of it,
the same guess this document refuses to manufacture elsewhere (Notes for
Phase 5, below); and running the gate once knowing it will fail, which wastes
the run and still needs the same hand step before a second attempt can pass.

**No other hand commit is needed.** The fixtures themselves (`pass/` and
`fail/`) are the companion seat's Phase 5 and Phase 7 row
(`cargo-lid-rs/src/phase/policy.rs:603`), so Phase 5 writes the harness and
its fixtures together, in one commit, with no widened policy required.

## Notes for Phase 5's red set

**1. There is no live unit test of this derive.** Every claim's validator is
a trybuild fixture, through a harness in `lid-rs/src/noun_assertion/mod.rs`.
A Phase 5 that writes a `#[cfg(test)]` fn applying `#[derive(Traceable)]`
directly to a type in that module will panic `cargo test --lib` for the
whole crate, not fail one assertion — see Decisions, above.

**2. The red is the unwired derive, and it needs no hand-written `.stderr`
to be honest.** With the leaf `todo!()`, both the `pass/` fixture (expected
to compile) and the four `fail/` fixtures (expected to fail, but not yet
for the right reason) fail to compile, and trybuild reports the mismatch on
the `pass/` side without any pin at all. Do not hand-write a `fail/`
fixture's `.stderr` to manufacture red: the pin would be a guess at a
message that does not exist yet, and What lands by hand's hand step 2
regenerates it once the leaf is real, from the compiler's own output, never
from a guess.

**3. A harness whose glob matches nothing does not fail.** trybuild calls
`message::no_tests_enabled()` and records zero failures, so a harness
written before its fixtures is a vacuous green that `red_verdict` refuses.
The companion seat's Phase 5 row admits `tests/ui`
(`cargo-lid-rs/src/phase/policy.rs:603`), so write the harness and its
fixtures in the same commit — no hand commit stands between them here, unlike
the slices that needed one.

**4. Splitting the harness buys readable reds here, not narrower mutation
coverage — check 12 already runs the full suite on every mutant of this
slice, however the tests are split.** `plan_for_mutant` selects tests by
matching a mutant's `(file, function)` against an implementation edge's own
`file` field (`cargo-lid-rs/src/mapping.rs:38-54`, `:68-75`, `:80-86`); a
hand-authored edge's `file` is wherever the `noun_edge!` invocation sits —
`lid-rs/src/lib.rs` — never the mutated file inside
`lid-rs-macros/src/noun_assertion/`, so no mutant here ever matches, and
every one falls through to `TestPlan::FullSuite` regardless of which test
cites which claim. `lid-rs-macros/src/claim/lld.md` paid for a different
cost once — check 12 unable to tell which rule a mutant broke, because one
shared trybuild call demonstrated all of them — and that cost is still worth
avoiding here for a human reading a failing test's name: give the refusal
claim its own `#[test] #[validates(...)]` calling `t.compile_fail(...)` over
the four named fixtures, and the `NOUN`/impls claims their own calling
`t.pass("pass/parts.rs")`.

## Shape

Every item below is new; none exists in the tree yet, so `ShapeAgrees` has
nothing to compare against and none of these rows can fail it. Every row's
F1–F6 verdict was checked against `lid_rs_shape::classify` itself, over a
scratch crate holding a body of the exact shape Behaviour describes — not
read from the rule source alone — because two labels in an earlier draft
were wrong (below). `derive_traceable` and the crate's own derive entry are
`pub(crate)`/`pub` respectively and must classify as flow (Decisions,
above); everything else is private, so rule B — which reads a slice's public
surface, and reads `lib.rs` as the crate-root slice's own — cannot fire on
them regardless of their verdict. The module's `deny` level
(`Cargo.toml:54-60`) is why every row is classified rather than left
implicit.

| Item | Role | F1–F6 | A / B / V |
|---|---|---|---|
| `lid_rs_macros::noun_assertion` | The module: `derive(Traceable)`'s whole expansion. Private, as `mod claim;` is. | not classified: the pass reads functions | none |
| `lid_rs_macros::noun_assertion::no_type_or_const_params` | Leaf: whether every generic parameter of the target is a lifetime. `fn(&syn::Generics) -> bool` | leaf, F3: `.all(closure)` passes a closure as an argument, which F3 does not admit | none: arity 1, private |
| `lid_rs_macros::noun_assertion::noun_target` | Leaf: the struct-or-enum, no-type-or-const-parameter check, or the refusal naming the type. `fn(&DeriveInput) -> syn::Result<()>` | leaf, F3 (verified: `dispatch_arity: 2`, `first_failed: Some(3)`) — a nested-call argument to `Err(...)` is inadmissible before F5 is ever asked | none: arity 1, private; dispatch arity 2, below `shape.dispatch_arms = 3` |
| `lid_rs_macros::noun_assertion::noun_impls` | Leaf: the three `impl` blocks, generic wherever the target is, addressed as `::lid_rs::Traceable`, `::lid_rs::__private::Declared`, `::lid_rs::Noun`. `fn(&DeriveInput) -> TokenStream` | leaf, F1 (verified: `first_failed: Some(1)`) — `let ident = &item.ident;` binds a plain reference, not one of F1's call forms | none: arity 1, private |
| `lid_rs_macros::noun_assertion::derive_traceable` | Flow: parse the input, check the target, build the impls. `fn(TokenStream) -> syn::Result<TokenStream>` | flow (verified: `flow: true, first_failed: None`) — `let item = syn::parse2(input)?; noun_target(&item)?; let impls = noun_impls(&item); Ok(impls)`, the tail naming `impls` by path | none: `pub(crate)`, not `pub`, so not subject to rule B even if it read leaf |
| `lid_rs_macros::Traceable` (the `#[proc_macro_derive(Traceable)]` entry, in `lib.rs`) | Flow: the single method-chain tail delegating to `noun_assertion::derive_traceable`, copying `derive_spec`'s and `derive_outcome`'s own shape exactly (`lid-rs-macros/src/lib.rs:15-19`) | flow (verified against a body of that exact shape: `flow: true, first_failed: None`) | none: `pub`, in `lib.rs` — the crate-root `lid-rs-macros` slice's own rule-B file — so it must read flow, and does |
| `lid_rs::noun_assertion` | The companion module: this slice's claims and its trybuild harness, nothing with runtime behaviour. | not classified: no body | none |
| `lid_rs::noun_assertion::spec` | This slice's claims. In the companion because a proc-macro crate registers nothing. | not classified | none |
| `lid_rs::noun_assertion::tests` | Two trybuild harness fns: one citing the refusal claim, calling `t.compile_fail("tests/ui/noun_assertion/fail/*.rs")`; one citing the `NOUN` and impls claims, calling `t.pass("tests/ui/noun_assertion/pass/parts.rs")`. | leaf, F3 each (verified: `first_failed: Some(3)`) — the glob-pattern string is a literal argument, inadmissible before F5 is asked; an earlier draft of this table read F5, corrected here | none |
| `lid_rs::lib`'s `noun_edge!` block | Three hand-authored `#[implements]`-shaped edges, one per (claim, item) pair, beside `macro_edge!`, `claim_edge!`, `outcome_edge!` (What lands by hand, above, names which claim names which item). | not classified: a macro invocation, not a fn | none: in Phases 3/4's row, not a hand commit |
| `lid_rs::Traceable` (the derive re-export) | `pub use ::lid_rs_macros::Traceable;` beside `Spec`, `Outcome`, in the macro namespace the trait's own re-export does not occupy. | not classified | none |

The signatures, once Phase 3 lands:

```rust,ignore
// lid-rs-macros/src/noun_assertion/mod.rs
fn no_type_or_const_params(generics: &syn::Generics) -> bool;
fn noun_target(item: &syn::DeriveInput) -> syn::Result<()>;
fn noun_impls(item: &syn::DeriveInput) -> proc_macro2::TokenStream;
pub(crate) fn derive_traceable(input: proc_macro2::TokenStream) -> syn::Result<proc_macro2::TokenStream>;

// lid-rs-macros/src/lib.rs
mod noun_assertion;

#[proc_macro_derive(Traceable)]
pub fn derive_traceable(input: TokenStream) -> TokenStream {
    noun_assertion::derive_traceable(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

// lid-rs/src/lib.rs
pub use ::lid_rs_macros::Traceable;
```

**A note on doc links in this document.** It contains no intra-doc link.
This file is included by `#![doc = include_str!("lld.md")]` in
`lid-rs-macros/src/noun_assertion/mod.rs` from Phase 3 onward, and from that
commit every link in it must resolve under
`-D rustdoc::broken_intra_doc_links`. Every item this document names that
lives outside `lid-rs-macros` — everything in `lid-rs` — resolves to nothing
from inside this crate, so locations are plain `file:line` text, the
convention `lid-rs-macros/src/claim/lld.md`'s own amendments already settled
on for the same reason.

## References

- README [§3.5](https://bradvoth.github.io/lid-rs/spec/mapping.html) — the
  three roles, the actor/subject split, and why an unmarked function link is
  a subject.
- README [§3.6](https://bradvoth.github.io/lid-rs/spec/mapping.html) — the
  vocabulary, and rule V, which this derive's targets will eventually
  satisfy.
- `lid-rs/src/vocab/lld.md` — the trait side of HLD row 17: `Traceable`,
  `Declared`, `Noun`, the primitive impls, and every spike of the bound's
  behaviour this document does not repeat.
- `lid-rs-macros/src/claim/lld.md` — the three-role decision (`e0dceac`,
  `a97de84`) that closes Open Questions 1–3 of this document's own
  predecessor; "Hand commit D," which §"What lands by hand" adopts; and the
  `src/lib.rs`-after-Phase-4 lesson Decisions and "What lands by hand" both
  cite.
- `lid-rs/src/outcome/lld.md` — the fixtures-before-Phase-5 precedent this
  document's simpler case no longer needs a hand commit to reach, the
  `t.pass`/`t.compile_fail` harness shape this document follows, and the
  inner-module registration fixture the pass fixture's own shape copies.
