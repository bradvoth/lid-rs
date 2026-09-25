# A type declares itself a noun

## Context and Design Philosophy

This document designs the `noun_assertion` slice in three steps. Step (a),
`derive(Traceable)` alone, delivered on `lld/noun_assertion` — see "Facts" and
"Behaviour," below — replaced an earlier combined design that also carried the
subject assertion `derive(Spec)` would emit; a measurement showed the combined
design could not land (below), so the owner split the work into three steps.
Step (b), a hand burn-down, is done (`1404509`). Step (c), the subject
assertion, is designed in full in this document's own
`## Amendment 2026-09-25 (subjects)`, below, on its own change branch
`lld/noun_assertion--subjects` — see "Later work," below.

**The measurement, `a97de84`, before the burn-down.** A temporary derive patch
emitted `fn __noun<T: ::lid_rs::vocab::Noun + ?Sized>(){}` for every
controlled claim's recorded subject, and `cargo check` counted the failures:
575 controlled claims, 165 carrying a subject and 410 none (the step-3 prefix
migration landed in the same commit, so 453 claims now carry an actor). Of
the 165 subjects, **zero compiled** — `E0277` 124, `E0573` 27, `E0782` 9,
`E0107` 5 — because **no production type implemented `Noun`** at that
commit; only a test type, `HandDeclared`, carried the three impls, by hand
(`lid-rs/src/vocab/mod.rs:188-196`). The measurement's breakdown: 111 claims
over 26 workspace types (`lid-rs`, `cargo-lid-rs`, `lid-rs-pipeline`,
`lid_rs_shape`), 22 enum-variant claims, 9 claims naming a trait, 5 naming a
static or a module, and 18 naming a `std` or external type.

**The burn-down (step b) is done, commit `1404509`.** A census over the
*current* tree — the dump command
`LID_DUMP=1 cargo test -p <crate> --lib intent_graph::registry_dump_for_tooling -- --nocapture`
run over each of the five crates that carry claims,
deduplicated by name, each claim's kind read from the doc text at the
`file:line` the dump gives it — with the step-3 migration and the burn-down
both in place, finds 995 claims, 691 controlled, 147 carrying a subject: 113
naming a type, 29 an enum variant, 3 a `trait@`-marked trait, 2 a
`static@`-marked static. Under the strict assertion this amendment adds,
**all 147 compile** — only this workspace's own trybuild and lexicon
fixtures break, never a production claim. The 165-subject, zero-compile
picture above is what the workspace looked like *before* step (b); it is
kept here as the reason step (b) was ordered before step (c), not as a
description of the tree step (c) now lands against.

**Splitting into three steps.** This document's base sections deliver step (a)
alone: `derive(Traceable)`, its three impls, its claims, its fixtures, its
phases — nothing else. Step (b), a hand burn-down giving every workspace
subject a noun, is done (`1404509`). Step (c), on its own change branch
`lld/noun_assertion--subjects`, adds the subject assertion to
`derive(Spec)`'s expansion, landing strict, once the burn-down is done —
designed in full in this document's own
`## Amendment 2026-09-25 (subjects)`, below. Rejected: shipping the derive
and the assertion together, where the burn-down would have no commit of the
derive to stand on, because the derive's leaves and the assertion would land
in the same Phase 6/7 run; a new slice for the derive alone, which would add
a second acceptance file and a second set of slice machinery for no new
crate boundary — the proc-macro-crate constraint that forced this half into
`lid-rs-macros` in the first place does not change by splitting it again.
§"Later work" below records the order and the owner's rulings that bound the
split.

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

**This half was unblocked before its own phases ran.**
`lid-rs-macros/src/noun_assertion/compile-time-accepted` was committed
beside this document ahead of Phase 2 (verified in the tree at `a97de84`),
lifting the acceptance gate that would otherwise have refused every edit to
this slice — `cargo-lid-rs/src/phase/mod.rs:462`, `:471`. Step (a)'s own
phases ran and gated on that basis; the file is still committed, and the
same acceptance is why the Amendment's own phases (The sequence, below) need
no further human act to start once this document is approved.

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
| Verified empirically against `lid_rs_shape::classify`, not read from the rule source alone: `noun_target`'s 2-arm tuple match is `dispatch_arity: 2`, `first_failed: Some(3)` (F3); the trybuild harness shape (`let t = TestCases::new(); t.compile_fail("…")`, alone or with a `t.pass("…")` beside it) is also `first_failed: Some(3)` (F3), not F5 — a literal glob argument is inadmissible under F3 before F5 is ever asked; `noun_impls`'s emission (a `let ident = &item.ident;` binding followed by `quote!`) is `first_failed: Some(1)` (F1), a plain reference is not one of F1's call forms; `derive_traceable`'s composed body (`let item = …?; noun_target(&item)?; let impls = noun_impls(&item); Ok(impls)`) and a `lib.rs`-shaped entry copying `derive_spec`'s own single method-chain tail both report `flow: true, first_failed: None` | scratch probe against `lid_rs_shape::classify`, over bodies matching Behaviour and Shape below |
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
  land them, unlike step (c)'s own fixture repair and pin-then-swap
  (Amendment, below).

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

Step (b) is done, and step (c) is this document's own
`## Amendment 2026-09-25 (subjects)`, below.

**Step (b), done, commit `1404509`.** A hand burn-down: every workspace
subject the assertion would otherwise reject got `derive(Traceable)` (a
struct or an enum, lifetime parameters included) or was relinked (a variant
target moved to its owning enum's derive; a trait, a static, or a module
target was relinked to the type it is about, or its subject link was
dropped; a `std` or external type either became a domain noun the workspace
owns or the claim dropped the subject link). The set was defined by rule —
"every subject the assertion would reject" — not by the pre-burn-down
measurement's list, which was evidence of the set's size at `a97de84` and
did drift, as expected, before step (c) landed: the amendment's own census
finds 147 subjects today (113 type, 29 variant, 3 `trait@`, 2 `static@`)
against the earlier 165, and every one of the 147 already compiles under the
bound.

**Step (c), this document's `## Amendment 2026-09-25 (subjects)`, below,
after the burn-down.** Adds the bound `derive(Spec)`'s expansion emits — a
`const _` asserting the subject's target implements `Noun` — and lands it
**strict, with no ramp** (PO ruling R8, Amendment below). A proc macro cannot
warn on stable, so a `nouns` lexicon key admitting `off`, `warn`, or `error`
would mean `warn` is really `off`, a check that does not gate; and the
burn-down step (b) performed was bounded (26 derive lines plus roughly 54
claim relinks by the pre-burn-down measurement), unlike the 176-of-177
violation count the `#[lid(free)]` ramp pattern was built for. Whether a
claim struct can itself be a noun — two held claims in `cargo-lid-rs` link
another claim's struct as their trigger — is closed as moot by the
amendment (PO ruling R7): the census finds neither claim carries a subject
any longer.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| HLD row 17's second slice splits into three steps, not two | This document's base sections deliver step (a), `derive(Traceable)`, alone; step (b) is a hand burn-down, done; step (c), the assertion, strict, is this document's own Amendment, on its own change branch | Ship the derive and the assertion together, in one combined design; a new slice for the derive alone | The measurement, at `a97de84`: 0 of 165 held subjects compiled against the bound. Shipping both together gives the burn-down no commit of the derive to stand on, since the derive's leaves and the assertion would land in the same Phase 6/7 run. A new slice adds a second acceptance file and slice machinery for no new crate boundary — the proc-macro constraint that put this in `lid-rs-macros` is unchanged either way. |
| The assertion (step c) lands strict, with no ramp | The owner's ruling (R8, Amendment below), carried out by this same document's `## Amendment 2026-09-25 (subjects)` | A `nouns` lexicon key admitting `off`, `warn`, or `error`, readable from inside the derive | A proc macro cannot warn on stable, so `warn` is really `off` — a check that does not gate. The burn-down (step b, done at `1404509`) was bounded (about 26 derive lines, about 54 claim relinks), unlike the 176-of-177 violations the `#[lid(free)]` ramp pattern exists for. A lexicon key would also change slice 15's schema for a one-time, bounded cost. |
| The burn-down's set (step b) is defined by a rule, not enumerated | "Every subject the assertion would reject" | The measurement's own list, taken as the definition | The measured list (111 workspace-type claims, 22 variant claims, 9 trait claims, 5 static/module claims, 18 std/external claims), from the pre-burn-down measurement, drifted as expected: the amendment's own census (Amendment, below) finds 147 subjects today. Defining the set by what the assertion rejects, rather than by that list, is what kept the burn-down correct after the workspace changed. |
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
whole to step (c)'s own document, this document's
`## Amendment 2026-09-25 (subjects)` below, where the owner's ruling already
answers it — no ramp (Decisions, above).

**Open Question 2 — what a function or module target should say when it
cannot be a subject.** Closed by the step-3 prefix migration. Every
operation link in a controlled claim is now marked (`fn@`, `derive@`,
`macro@`, `method@`, per `a97de84`), so an unmarked function or module link
is not a shapeless case for the assertion to describe badly — it is a
*subject*, and step (c)'s assertion refuses it as `E0573`, naming the
function or module.
**Evidence:** the pre-burn-down breakdown — "22 enum-variant claims, 9 trait
claims, 5 static/module claims" (The measurement, above) — overstates what
step (c) actually rejects. Under the amendment's own rulings
(R2, R4, below), a variant subject is held to its *owning enum* and compiles,
and a `trait@`- or `static@`-marked subject carries no assertion at all —
neither is rejected. What this question was really about, and what step (c)
does reject, is the *unmarked function or module* case alone: a link that
carries none of the four operation prefixes and is not itself a type, which
fails as `E0573` naming the function or module (measured, Amendment below —
`E0573: expected type, found function` / `found module`). No held claim in
the current census is of this shape; the workspace's own trybuild fixtures
are (Amendment, "The fixture repair," below).

**Open Question 3 — whether `derive(Traceable)` and the assertion should be
two slices.** Closed: neither two slices nor one — three steps of one slice.
Resolution and rejected alternatives are recorded in Decisions, above.

**Open Question 4 — whether a claim item can itself be a noun. Closed as
moot (PO ruling R7).** Two held claims in `cargo-lid-rs` link another
claim's struct as their trigger — `catalog`'s
`AnUnbuiltCommandRefusesWithTheCatalogsReason` and
`PackageNamesEveryPublishingMemberInOneInvocation`
(`cargo-lid-rs/src/catalog/spec.rs:254`, `:334`). A claim struct is a unit
struct and could carry `derive(Traceable)`, which would make "a claim" a
noun of the `claim` slice. The pre-burn-down measurement found no
claim-struct subjects among the 165 held then; the amendment's own census,
against the current tree, confirms both named claims now carry an empty
subject in the dump — neither links its trigger as a subject any longer — so
there is nothing to force an answer, and none is needed for step (c) to
land.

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
   documentation commit after this change's own Phase 7 gate, updating HLD
   row 17 to name three steps (delivered: the derive and the burn-down;
   landing here: the subject assertion) and amending README §3.5/§3.6 where
   they still describe the assertion as this slice's alone.

## What lands by hand, and in what order

Step (a) alone, delivered; step (c)'s own hand steps are the Amendment's own
"The sequence," below.

Far shorter than the combined design's, because nothing in step (a) is called
from `derive(Spec)`'s expansion: there is no live claim this slice's leaves
could break by existing, and so none of the burn-down-before-Phase-6 machinery
the `claim` and `outcome` slices needed applies.

**0. `compile-time-accepted` — done, ahead of step (a)'s own Phase 2.**
Committed beside this document; verified in the tree. Step (a)'s phases ran
with no further human act needed.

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
gate, step (a)'s own, already run.** Phase 6 has no stop of its own: the
`lid-rs-phase-7` agent writes the leaves and its stop is what starts the
gate, and the worker has no shell, so it cannot run `TRYBUILD=overwrite`
itself. Adopting `lid-rs-macros/src/claim/lld.md`'s "Hand commit D" pattern
(step (c)'s own equivalent hand step is the Amendment's "The sequence" step
8, below, for the four new subject fixtures):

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

Step (a) alone, delivered; step (c)'s own Phase 5 notes are the Amendment's
own "Validators," below.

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

Step (a) alone, delivered; step (c)'s own Shape section is the Amendment's
own "### Shape," below.

Every item below is now in the tree, delivered and gated alongside step (a)
itself; `ShapeAgrees` compares each row against the real, shipped body, and
none of these rows fails it. Every row's F1–F6 verdict was checked, before
Phase 3 landed the real bodies, against `lid_rs_shape::classify` itself, over
a scratch crate holding a body of the exact shape Behaviour describes, not
read from the rule source alone: a dispatching match (`noun_target`) and a
glob-pattern literal argument (the trybuild harness fns, below) both land
under F3, before F5 is ever asked — a call that reads as F5 from the rule
text alone. `derive_traceable` and the crate's own derive entry are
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
| `lid_rs::noun_assertion::tests` | Two trybuild harness fns: one citing the refusal claim, calling `t.compile_fail("tests/ui/noun_assertion/fail/*.rs")`; one citing the `NOUN` and impls claims, calling `t.pass("tests/ui/noun_assertion/pass/parts.rs")`. | leaf, F3 each (verified: `first_failed: Some(3)`) — the glob-pattern string is a literal argument, inadmissible before F5 is asked | none |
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

## Amendment 2026-09-25 (subjects)

Step (c): the strict subject assertion `derive(Spec)`'s expansion emits, on
its own change branch `lld/noun_assertion--subjects`, once the burn-down
(step b, `1404509`) is done. Nine owner rulings, R1 through R9, are carried
out below, each with its rejected alternative and rationale. The census this
amendment measures against — `995` claims, `691` controlled, `147` with a
subject: `113` type, `29` variant, `3` `trait@`, `2` `static@` — is the dump
command's
(`LID_DUMP=1 cargo test -p <crate> --lib intent_graph::registry_dump_for_tooling -- --nocapture`,
run over the five
crates that carry claims, deduplicated by name, each claim's kind read from
the doc text at the `file:line` the dump gives it), against the tree at
`691583d`. Every error code below is measured directly with `rustc`, against
the *chosen* emission form (R1, below) — not a simpler form a workspace-wide
census could run faster over — because the two differ; "The design," next,
says how and why.

### The design

**R1: the emission form.** The bound is asserted in *type position*, through
a qualified-self projection on a locally-declared trait, not through a bare
turbofish on `` __lid_noun ``. Both forms were measured:

```rust,ignore
// Rejected: the bare turbofish — the same shape "Facts, verified
// 2026-09-23," above, censused via `a97de84` as
// `fn __noun<T: ::lid_rs::vocab::Noun + ?Sized>(){}`, whose simplicity is
// what let a workspace-wide census run over all 995 claims quickly.
const _: () = {
    fn __lid_noun<T: ::lid_rs::Noun + ?Sized>() {}
    let _ = __lid_noun::<#target>;
};

// Chosen: the qualified-self projection. Emitted once per asserted subject,
// spanned on the claim struct's own identifier.
const _: () = {
    trait __LidId { type Is: ?Sized; }
    impl<T: ?Sized> __LidId for T { type Is = T; }
    fn __lid_noun<T: ::lid_rs::Noun + ?Sized>() {}
    let _ = __lid_noun::<<#target as __LidId>::Is>;
};
```

Measured with `rustc --edition 2024 --crate-type lib` directly — this
workspace's own edition, not `2021` (`Cargo.toml`'s `[workspace.package]`) —
against a scratch probe built from a local `Noun` trait and `__LidId`/
`__lid_noun` copied verbatim from each shape above:

| Condition | Bare turbofish | Qualified-self projection |
|---|---|---|
| Multi-segment unmarked fn (`graph::graph_orphans`) | `E0573`, `expected type, found function` | `E0573`, `expected type, found function` |
| Single-segment unmarked fn (`f`) | `E0747`, `constant provided when a type was expected` (`f` reads as a function item, not a type, in turbofish position) | `E0573`, `expected type, found function` |
| A type not implementing `Noun` | `E0277`, carries the trait's `#[diagnostic::on_unimplemented]` message | `E0277`, carries the same message |
| A lifetime-generic noun, no lifetime written (`Section`, not `Section<'_>`) | compiles, no warning | compiles, no warning |

**The generated items trigger no lint of their own.** The private trait
`__LidId`, its blanket `impl`, and the fn `__lid_noun`, all inside the
`const _` block and spanned with `quote_spanned!` on the claim struct's own
identifier, do not fire `clippy::missing_docs_in_private_items`: measured,
wired end to end, `cargo clippy --workspace --all-targets -- -D warnings`
exits `0`. README `:1001-1004` records that lint firing on a *registration*
static generated inside a `const _` block, which is why those statics carry
an explicit `#[allow(missing_docs, clippy::missing_docs_in_private_items)]`
— whether that allow is still needed once every registration site is
re-measured is a question for whichever change next touches it (Deferred,
below), not this one, since this emission needed no allow to begin with.

The bare turbofish fails exactly the case README `:421`'s own sentence
governs — "an unprefixed function link fails as `E0573`" is false for a
single-segment name under it, `` [`f()`] ``-shaped links among today's
fixtures (Fixture repair, below). The qualified-self projection gives
`E0573` uniformly, for one and for several segments alike, because
`` <PATH as __LidId>::Is `` is a qualified path: the grammar itself demands
`PATH` be a type before anything about `__LidId` is asked, where a bare
turbofish's `PATH` is ambiguous between a type and a call until resolution is
attempted. README `:421`'s sentence therefore stays true as written, with no
edit needed. The bare-turbofish form is not what ships; the census used it
because it compiles every subject the qualified-self projection does — the
difference between the two (Measured, above) is a single-segment unprefixed
function link's own error code, not whether a real subject passes — and the
distinction is why "only fixtures break" under it (Facts, above) while the
*chosen* form (below) is what the amendment's fixture repair (below) is
measured against.

**The two error kinds land at different spans, also measured.** An `E0277`
from the bound lands on the claim struct's own identifier, where
`quote_spanned!` places every literal token of the assertion block, but an
`E0573` for an unmarked function link lands on the claim's `#[derive(Spec)]`
attribute instead — because `syn::parse_str` gives the parsed path's own
tokens a call-site span, not `ident`'s — exactly as the pinned
`lid-rs/tests/ui/noun_assertion/subject/fail/unmarked_fn.stderr` shows both
`E0573`s spanned there; no claim constrains this span, and the fifth claim's
own span requirement, the refusal on the struct, is `asserted_noun`'s own
parse failure alone and is unaffected by it.

**Per subject kind, in the measured form:**

- **A type or an enum, unmarked or marked with a type-kind disambiguator**
  (`struct@`, `enum@`, `type@`, `union@`, or none) **— asserted.** The
  qualified-self projection above, `#target` the subject's own path
  (`R3`). Measured: `struct@`/unmarked on a real `Noun` compiles; a
  non-`Noun` type gives `E0277` with `crate::vocab::Noun`'s own message.
- **`trait@` or `static@` — nothing emitted (R2).** README `:422-423`
  already gives their kind check to rustdoc's own broken-link check (check
  2): a `trait@` link that resolves to something other than a trait, or a
  `static@` link to something other than a static, is a broken-link error
  under `-D rustdoc::broken_intra_doc_links` before this assertion would
  ever run. A derive-side kind check would duplicate that, and a static's
  kind cannot be told precisely inside a `const` (a `static@` link's
  `Is`-projection form cannot distinguish a static item from a plain path
  without evaluating it, which a derive does not do).
- **Another mark (`mod@`, `const@`, `primitive@`, and the rest) — asserted
  exactly as an unmarked link is (R3).** Measured directly: `mod@` on a
  module gives `E0573`, `expected type, found module`; `const@` on a const
  gives `E0573`, `expected type, found constant`; `primitive@` on `u32`
  gives `E0277`, the trait bound `u32: Noun` is not satisfied (no primitive
  implements `Noun`, per `vocab`'s own `NoPrimitiveIsANoun`). Every one of
  these fails, each for the reason its own kind gives, and none needs a
  derive-side refusal list keyed by mark: `` <PATH as __LidId>::Is `` already
  answers "is this a type implementing `Noun`" for whatever `PATH` names,
  marked or not.
- **A variant-shaped subject — the owning enum is asserted, not the variant
  (R4).** Measured: asserting a raw variant path directly, unreduced
  (`` <AuthError::Backend as __LidId>::Is ``), gives `E0573`,
  `expected type, found variant` — a variant is not itself a standalone
  type, so this shape *must* reduce before asserting, not merely may. The
  reduction reuses the one existing reader, `Link::owner`
  (`lid-rs-macros/src/claim/mod.rs:759-769`), never a second implementation of the
  two-trailing-capitalised rule; `Link::owner` already strips the same way
  for the object's own owner (claim LLD `:1155-1158`,
  `AFailureVerbsOwnerIsItsObjectLessTheLastSegment`).
- **No subject (a free claim, or a claim with an actor and no subject) —
  nothing emitted, `AClaimWithNoSubjectCarriesNoBound`.** This is an arm of
  the one dispatch below, not a fact that sits outside it: `subject_emission`
  is called for every claim, `&Subject` and all — the same unconditional-call
  shape `outcome_emission` already uses for `Unwanted` — and "nothing to
  assert" is one of the things that call can decide, cited by its own claim
  like the others.
- **A target that is not a Rust path — the claim is refused,
  `AnAssertedTargetThatIsNotARustPathFailsToCompile` (R9, below).** A
  bracketed prose link with no path target (`` [the store] ``) parses to a
  subject whose text is not `syn`-parseable; `asserted_noun` reports this at
  the claim struct's own identifier rather than emitting a bound that could
  never compile.

**One decision, in one file.** Every branch that routes among the four kinds
of subject lives in `noun_assertion::subject_emission`'s own dispatch (a
fifth branch, whether a target parses as a path at all, lives one level
deeper, in `asserted_noun` alone — R9, below); `claim::mod.rs` decides
nothing about the result, and only supplies its input. `Link` gains a new
field, `mark: &'a str`, beside `path`/`operation`/`rest` — today `Link` has
no `mark` field at all: `read` computes the mark as a local binding
(`claim/mod.rs:742`), used only to decide `operation: bool`, then discards
it (`claim/mod.rs:710-717`, the struct's current three fields); this
amendment's own `Link::read` stores that same local in the new field instead
of discarding it. `parse`
(`lid-rs-macros/src/claim/mod.rs`) fills the two new `Parts` fields,
`subject_mark` and `subject_owner`, with the same `map_or` projection it
already uses for `Parts.subject`'s own path —
`read.subject.as_ref().map_or("", |link| link.mark)` and
`read.subject.as_ref().map_or("", Link::owner)` — the claim slice's own
existing "empty for none" reading (`Parts.subject`, already empty for a
claim with no subject before this amendment ever touched it), applied to two
more fields rather than a new reading invented for this one. `Link::owner`
(`claim/mod.rs:759-769`) already returns the owning enum's path for a
variant-shaped subject and the empty string for every other one, exactly as
it does today for the object's own owner (claim LLD `:1155-1158`,
`AFailureVerbsOwnerIsItsObjectLessTheLastSegment`); `parse` calls it the same
way, with no `if` or `match` at the call site deciding whether to. `Subject`
is then built as one plain struct literal for every claim, so `claim::mod.rs`
only *constructs* data from what `parse` already read; it never decides
between "subject" and "no subject," and it never decides what a subject's
mark or shape means — every one of those decisions is `subject_emission`'s
alone.

```rust,ignore
// lid-rs-macros/src/claim/mod.rs — the swap. One struct literal, always; the
// rejected alternative (Decisions, below) is a NEW `Option<Subject>` here,
// which would duplicate `subject_emission`'s own first arm.
pub struct Expansion {
    // ...unchanged fields...
    /// The subject noun_assertion's own emitter asserts — every field empty
    /// for a free claim or a claim with no subject (`Subject`'s own "empty
    /// for none" convention, matching `Parts.subject`'s own).
    pub subject: crate::noun_assertion::Subject,
}

// The free-claim early return (`lid-rs-macros/src/claim/mod.rs:130-132`)
// never calls `parse`, so it has no `Parts` to read a subject from — it supplies the
// same empty `Subject` `#[derive(Default)]` gives, by name:
if free_mark(&item.attrs).map_err(|m| error(item, &m))? {
    return Ok(Expansion { claim: free_claim(), free: true, unwanted: None, subject: crate::noun_assertion::Subject::default() });
}
// ...
let subject = crate::noun_assertion::Subject {
    mark: parts.subject_mark.clone(),
    path: parts.subject.clone(),
    owner: parts.subject_owner.clone(),
};
Ok(Expansion { claim: quote!({ #include #meta }), free: false, unwanted, subject })

// lid-rs-macros/src/noun_assertion/mod.rs — Phase 3's own path, unwired
// until the swap. The one decision: which of four kinds of subject applies.
// `syn::Result`, not a bare `TokenStream`: a target that does not parse as a
// path (R9) is a refusal, not a panic, and `derive_spec` propagates it with
// the same `?` it already uses for every other refusal (R9, below).
#[derive(Default)]
pub(crate) struct Subject {
    pub(crate) mark: String,
    pub(crate) path: String,
    pub(crate) owner: String,
}

pub(crate) fn subject_emission(ident: &syn::Ident, subject: &Subject) -> syn::Result<TokenStream> {
    match (subject.path.is_empty(), subject.mark.as_str(), subject.owner.is_empty()) {
        (true, ..) => unbound(),
        (false, "trait" | "static", _) => unbound(),
        (false, _, false) => asserted_noun(ident, &subject.owner),
        (false, _, true) => asserted_noun(ident, &subject.path),
    }
}

// A named leaf, not `Ok(TokenStream::new())` written inline in two arms:
// inline, `TokenStream::new()` becomes an *argument to* `Ok`, which fails F3
// (below, Shape) the moment the return type stops being a bare `TokenStream`
// — a zero-argument call has nothing for F3 to reject.
fn unbound() -> syn::Result<TokenStream> {
    Ok(TokenStream::new())
}

// The target is bound on `Noun` (the qualified-self projection, R1, spanned
// on `ident` — the claim struct's own identifier), or the refusal (R9): a
// target that does not parse as a `syn::Path` fails with one error, in
// check 13's own `lid-rs: {rule}: {offending}` shape
// (`lid-rs-macros/src/claim/mod.rs:813-814`, `broken`), naming the rule and
// the offending target text, spanned on the claim struct rather than on
// anything inside the unparseable target.
fn asserted_noun(ident: &syn::Ident, target: &str) -> syn::Result<TokenStream> {
    let path = syn::parse_str::<syn::Path>(target).map_err(|_| {
        syn::Error::new_spanned(ident, format!("lid-rs: a claim's subject is a Rust path: {target}"))
    })?;
    Ok(quote::quote_spanned! { ident.span() =>
        const _: () = {
            trait __LidId { type Is: ?Sized; }
            impl<T: ?Sized> __LidId for T { type Is = T; }
            fn __lid_noun<T: ::lid_rs::Noun + ?Sized>() {}
            let _ = __lid_noun::<<#path as __LidId>::Is>;
        };
    })
}
```

Measured, with this exact body pasted into the working tree and a scratch
fixture whose subject is a bracketed prose link with no path target
(`` [the store] ``, giving the subject text `"the store"`, R9 below): the
compile error reads
`` error: lid-rs: a claim's subject is a Rust path: the store ``, spanned on
the claim struct's own identifier — not on anything inside the target text,
which never becomes a token — confirming the message names the target and
lands where check 13's own refusals land.

**A free claim reaches the empty-path arm; it never reaches the parser.**
`expansion`'s free-claim branch (`lid-rs-macros/src/claim/mod.rs:130-132`)
returns before `parse` is ever called, so a free claim's `Subject` is never
read off a sentence at all — it is the all-empty literal above, built the
same way `free: true` and `unwanted: None` already are in that same early
return. `subject.path` is therefore empty for a free claim by construction,
landing it in `subject_emission`'s first arm, the same as any other claim
with no subject. Neither `expansion`'s existing free/non-free branch, present
before this amendment, nor anything this amendment adds, decides between
"subject" and "no subject" a second time: the one `if` at line 130 decides
only which `Expansion` literal's *shape* to build (unchanged since the base
slice), and every value that literal's `subject` field takes, on either side
of it, is a plain `Subject` literal, built the same way regardless of which
side it is.

The design above, pasted into the working tree,
gives `cargo check -q -p lid-rs-macros --all-targets` exit `0` with only the
expected dead-code warnings (nothing calls `subject_emission` until the
swap), and — wired end to end in a throwaway measurement, reverted —
`cargo check -q --workspace --all-targets` exit `0` across the whole
`995`-claim workspace, confirming the burn-down (step b) really did leave
every subject a real noun.

### Decisions

| Decision | Chosen | Rejected alternative | Rationale |
|---|---|---|---|
| R1: emission form | A qualified-self projection, `` <#target as __LidId>::Is ``, in type position | The bare turbofish `` __lid_noun::<#target> `` | Measured directly with `rustc --edition 2024` (this workspace's own edition): the bare form gives `E0747` (not `E0573`) for a single-segment name, which would make README `:421`'s sentence false for it; the qualified-self form gives `E0573` uniformly for one segment and several, and still gives `E0277` with `vocab`'s own message for a non-`Noun` type, and still compiles a lifetime-generic noun with no lifetime written. |
| R2: `trait@`/`static@` subjects | The derive emits nothing for them | A derive-side kind check, refusing a `static@` link that does not resolve to a static | README `:422-423` already gives their kind check to rustdoc's own broken-link check (check 2, under `-D rustdoc::broken_intra_doc_links`). A static's kind cannot be told precisely inside a `const` projection without evaluating the item, which a derive does not do; a derive-side check would duplicate check 2 for a case it already covers. |
| R3: every other mark | Held to `Noun` exactly as an unmarked link is — `struct@`, `enum@`, `type@`, `union@`, `mod@`, `const@`, `primitive@`, and the rest all pass through the same projection | A check-13 refusal list keyed by mark, admitting only the marks a subject "should" carry | Measured per mark: a type-kind mark on a real `Noun` compiles (as `roles.rs`'s `AStructSubjectLink` already pins); `mod@`, `const@`, `primitive@` each fail, each for the reason its own kind gives (`E0573` for a module or a constant, `E0277` for a primitive) — `` <PATH as __LidId>::Is `` already answers the question for every mark uniformly, so a second, mark-keyed rule would be a duplicate check for a case rustdoc's own kind-check and this projection between them already decide correctly. README `:423-424`'s "no other mark is admitted for a subject" is corrected, line-neutrally, to read "no other mark exempts a subject from being a `Noun`" (Landing, below) — the old wording read as a refusal list, which this ruling is not. |
| R4: variant subjects | Held to the owning enum, reusing `Link::owner` | A second implementation of the two-trailing-capitalised rule inside `noun_assertion`, reading the raw path itself | Measured: asserting a raw, unreduced variant path directly gives `E0573`, `expected type, found variant` — a variant is not a type, so the reduction is required, not optional. `Link::owner` (`claim/mod.rs:759-769`) is the one existing reader of exactly this shape; a second implementation would duplicate it for no new information, against constraint 2's own spirit (one reading of a shape, not two). |
| R5: ownership and sequence | `noun_assertion` owns the change, on `lld/noun_assertion--subjects`; `claim/mod.rs` and `expand.rs` are edited by one hand `swap` commit, following the claim slice's own pin-then-swap | Wiring the assertion at Phase 3 with `todo!()` on the path derive(Spec) actually runs | A `todo!()` reachable from `derive_spec` panics the compiler on every claim in the workspace, at every `cargo check`, from the moment it lands until the leaf is real — the same reasoning the claim slice's own pin-then-swap already establishes for itself. |
| R6: fixture repair | Every broken fixture's subject becomes a real noun. Where a fixture has a `.stderr` pin, the noun is appended after every pinned line, never inserted before one; where it has none (`validator_names.rs`, `roles.rs`), the noun is added wherever reads simplest — inside the nested `mod spec` a bare subject there must resolve in, or in place on a struct the fixture already declares. Of `roles.rs`'s three call-syntax subjects, two (`AParenCallSuffixStripped`, `AMacroSuffixStripped`) relocate to actor-marked forms — dropping the actor rule's only unmarked-`!` evidence, which the file regains as a new claim, `AnUnmarkedBangMakesNoActor` — and one, `AnEmptyActorFromCallSyntax`, keeps its shape and its target changes from `f()` to `crate::Log()`, a real noun already in the file (below). `clauses_and_links.rs`'s `ATextLink` relocates the same way, from an unmarked text link to `fn@crate::turn::end`, an actor | Editing every fixture's existing lines in place; deleting `AnEmptyActorFromCallSyntax` and reproving its observation in a new fail fixture | A fail fixture's `.stderr` pins a byte-exact rustc message at a byte-exact line; inserting a definition before a pinned line shifts every line after it and invalidates the pin for a reason unrelated to the rule the fixture demonstrates. Deleting `AnEmptyActorFromCallSyntax` would silently drop the fail-side half of the evidence two other claims share with it (below). Measured (Fixture repair, below): the repair is green both without and with the assertion wired, which is the "green before and after" the hand cascade commit (step 3) needs. |
| R7: Open Question 4 | Closed as moot: the census finds both named claims now carry an empty subject | Leaving it open, unresolved, into step (c)'s own document as it was deferred to | The measurement this amendment already runs to verify R1–R6 answers it for free: neither `catalog::spec::AnUnbuiltCommandRefusesWithTheCatalogsReason` nor `catalog::spec::PackageNamesEveryPublishingMemberInOneInvocation` (`cargo-lid-rs/src/catalog/spec.rs:254`, `:334`) links a subject in the current dump, so there is nothing for a claim-as-noun rule to bind today. |
| R8: strict, no ramp | Confirmed, no change from the existing Decisions row | A `nouns` lexicon key admitting `off`/`warn`/`error` | Already the owner's ruling and already recorded in this document's own Decisions table, above; this amendment carries it out rather than re-deciding it. |
| Variant reduction, ownership | `claim::mod.rs` calls `Link::owner` through `read.subject.as_ref().map_or("", Link::owner)` — one call, not a branch — and constructs `Subject`; every decision about the result is `noun_assertion::subject_emission`'s alone, which alone keeps every claim of this dispatch | A decision inside `claim::mod.rs` about whether to call `Link::owner` at all | That decision would sit inside a hand `swap` commit no phase seat's shape check ever runs over (The design, above) — a branch cited by no claim and gated by no check, which the dispatch/work rule forbids regardless of which file it sits in. |
| `subject_emission`'s own shape | One `match`, four arms, four claims — no subject; `trait@`/`static@`; variant-shaped; any other subject | A `let...else` early return followed by a two-arm `match`, with the early-return arm cited by no claim | Two decision forms (`let...else` plus `match`) doing the work of one; an uncited arm is a branch nobody wrote down, the same defect R1–R8 exist to keep out of this slice's own new code. |
| `Expansion.subject`'s own type | `crate::noun_assertion::Subject`, a plain struct, built unconditionally for every claim; `Parts.subject`'s own pre-existing "empty for none" convention carries "no subject" as data | `Option<crate::noun_assertion::Subject>`, built by `(!parts.subject.is_empty()).then(\|\| Subject { .. })` in the swap | `bool::then` decides whether the `Option` is `Some` or `None` — the same "does a subject exist" question `subject_emission`'s own first arm already answers — asked a second time inside a hand commit no phase's shape check ever runs over. |
| R9: a non-path target | `asserted_noun(ident: &syn::Ident, target: &str) -> syn::Result<TokenStream>` parses `target` as a `syn::Path` with `syn::parse_str::<syn::Path>(target)`; a target that does not parse is refused with `.map_err(\|_\| syn::Error::new_spanned(ident, format!("lid-rs: a claim's subject is a Rust path: {target}")))`, spanned on the claim struct's own identifier and naming the target, in check 13's own `lid-rs: {rule}: {offending}` shape (README §3.5's "a subject that is not a `Noun`" covers it). `subject_emission` returns `syn::Result` too, and `derive_spec` propagates it with the `?` it already uses for its other refusals. A fifth claim, `AnAssertedTargetThatIsNotARustPathFailsToCompile`, is kept by `asserted_noun` alone | `expect`/`panic!` inside the derive; a silent skip, the shape `expand::named_variant` already takes for an unrelated case; a parse-time refusal inside the claim slice itself | Measured: `` [the store] `` in a clause yields the subject text `"the store"`, which is not a Rust path — an unclaimed branch under the four original claims, since none of them says what happens to a subject that cannot even be asked whether it is a `Noun`. `expect`/`panic!` inside the derive would still compile-error at the claim — rustc catches a proc-macro panic and reports `error: proc-macro derive panicked` on the `#[derive(Spec)]` attribute itself, with the panic message as a `help:` note (measured: a scratch `panic!` in `asserted_noun`, wired, gives exactly this on every claim with a subject) — but the message and span are rustc's own generic ones, not this rule's; a silent skip is indistinguishable, to a reader of the expansion, from `AClaimWithNoSubjectCarriesNoBound`'s own arm, so it would misreport what happened; and a parse-time refusal belongs to whichever slice reads the sentence into a `Link`, not to `noun_assertion`, which only reads what that slice already extracted. |
| Zero-argument dispatch arms | A named leaf, `unbound() -> syn::Result<TokenStream>`, called from both of `subject_emission`'s "nothing to assert" arms | `Ok(TokenStream::new())` written inline in each arm | Measured (Shape, below): once `subject_emission` returns `syn::Result`, `Ok(TokenStream::new())` makes `TokenStream::new()` an *argument* to the outer `Ok(..)` call, and F3 does not admit a call as another call's argument — `subject_emission` reclassifies from flow to leaf and draws rule A (arity 4). A zero-argument call has no argument for F3 to reject; naming it `unbound` states what the arm means (there is no bound to assert) rather than steering the classifier around an unnamed one. |
| `unbound`'s equivalent mutant | Exempted from check 12: a `.cargo/mutants.toml` `exclude_re` entry, `'noun_assertion/mod\.rs.*\bunbound\b'`, with a comment block in that file's own form (matching `coach`'s and `conformance`'s own entries) citing this row | (a) Inlining `Ok(TokenStream::new())` into `subject_emission`'s two "nothing to assert" arms; (b) writing `unbound`'s body to textually match the mutant | Measured first, not assumed: `unbound` (and the rest of this section's new items) pasted into `lid-rs-macros/src/noun_assertion/mod.rs`, `cargo mutants --list --file lid-rs-macros/src/noun_assertion/mod.rs` lists `lid-rs-macros/src/noun_assertion/mod.rs:89:5: replace unbound -> syn::Result<TokenStream> with Ok(Default::default())` — the mutant is generated. It is genuinely equivalent, not merely hard to kill: `proc-macro2` 1.0.107's own `impl Default for TokenStream` reads `fn default() -> Self { TokenStream::new() }` (`proc-macro2-1.0.107/src/lib.rs:250-254`), so `Ok(Default::default())` and `Ok(TokenStream::new())` are the same value, byte for byte, and no test can ever distinguish them — the same finding `empty_table`'s own row already establishes for `Map::new()`/`Map::default()` (`cargo-lid-rs/src/conformance/lld.md` § Decisions & Alternatives, "`empty_table`'s equivalent mutant"), not the overruled R-S1-18 shape, where the named mutant was never generated at all (cargo-mutants 27.1.0 does not generate a mutant textually identical to the body it replaces) — this one is real and does need the exemption. (a) is rejected because it reclassifies `subject_emission` from flow to leaf and draws rule A, the finding the "Zero-argument dispatch arms" row above already records. (b) is rejected as tool-steering: shaping a leaf's body to read the way the mutation tool's own output would read is not a reason born of what the leaf means. **`subject_emission`'s and `asserted_noun`'s own mutants, same listing, are not equivalent.** Each lists exactly one — `replace subject_emission -> syn::Result<TokenStream> with Ok(Default::default())` and `replace asserted_noun -> syn::Result<TokenStream> with Ok(Default::default())` — because cargo-mutants mutates a function's whole return value, not each match arm inside it. Neither is the same value `unbound`'s is: `subject_emission`'s mutant makes the dispatch always return the empty stream, so `asserted_noun` is never reached at all, and each of `subject/fail/non_noun_variant.rs`, `subject/fail/non_noun_type.rs`, `subject/fail/unmarked_fn.rs`, and `subject/fail/non_path_target.rs` (Validators, below) would then compile instead of failing — `t.compile_fail(...)` on any one of them turns the harness red under `TestPlan::FullSuite` (check 12 falls through to the full suite for every mutant in this slice regardless of which one is cited — Facts, above; Notes for Phase 5, item 4). `asserted_noun`'s mutant drops the same real bound and the same parse-time refusal, so the same four fixtures each turn its harness red the same way. A PO hand `config:` commit lands the exemption (The sequence, below); no seat's own row admits `.cargo/`. |

### Claims: Phase 2, exact text

Five claims: four for `subject_emission`'s own dispatch (The design, above),
one per arm in the arm's own order, and a fifth for `asserted_noun`'s own
refusal (R9, above). A claim's **asserted target**, throughout: the owning
enum's own path for a variant-shaped subject (R4, above), the subject's own
path for any other subject, and nothing for the first two claims below (no
subject at all, or a subject marked `trait@`/`static@`) — neither ever reaches
`asserted_noun` (The design, above). Worded so that no two ever admit the
same subject: no subject at all; a subject marked `trait@` or `static@`; a
subject shaped as an enum variant, carrying neither mark, whose asserted
target *is* a Rust path; any other subject — carrying neither mark, not
shaped as an enum variant, whose asserted target *is* a Rust path — which by
the third claim's own exclusion can no longer be variant-shaped; and a
subject carrying neither a `trait@` nor a `static@` mark whose asserted
target — the owning enum's path or the subject's own, per the definition
above — does not parse as a Rust path at all. The third and fourth
claims' own "is a Rust path" clause is what keeps them from also admitting
the fifth's own case: without it, a variant subject whose owner fails to
parse would fall under both the third claim and the fifth, and an unmarked,
non-variant subject whose target fails to parse would fall under both the
fourth and the fifth; the fifth's own `trait@`/`static@` exclusion is what
keeps the first two from also admitting it, since neither of them ever calls
`asserted_noun` to begin with (`subject_emission`'s own dispatch,
The design, above) — without it, a `trait@`/`static@` subject whose text
cannot parse as a Rust path would read as if it fell under the fifth claim
too, when the dispatch never lets it reach `asserted_noun` at all. Each of
the first four parses under check 13 with actor `` derive@crate::Spec ``
found in the ‹system› slot, after the comma. The fifth's own actor sits
inside the *When* clause itself, before the comma —
`` When [`Spec`](derive@crate::Spec) is derived on a claim... `` — since what
it states is a fact about the derive's own compile-time behaviour, not a
bound the system carries in response to a trigger; the actor's own search
zone is "the first link before `shall`"
(`TheActorIsTheFirstOperationLinkInTheHead`, `lid-rs/src/claim/spec.rs:157-162`),
which is why either slot admits one. All five were
pasted, temporarily, into the real `lid-rs/src/noun_assertion/spec.rs` and
checked with `cargo check -q -p lid-rs`: exit `0`, no derive refusal, for
all five together;
`RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -q --no-deps --document-private-items -p lid-rs`
also exited `0` over the same paste.

```rust,ignore
// lid-rs/src/noun_assertion/spec.rs

/// When a claim carries no subject, [`Spec`](derive@crate::Spec)'s
/// expansion shall carry no bound on [`Noun`](crate::vocab::Noun).
#[derive(Spec)]
pub struct AClaimWithNoSubjectCarriesNoBound;

/// When a claim's subject carries a `trait@` or `static@` mark,
/// [`Spec`](derive@crate::Spec)'s expansion shall carry no bound of that
/// subject.
#[derive(Spec)]
pub struct ATraitOrStaticSubjectCarriesNoBound;

/// When a claim's subject is shaped as an enum variant and carries neither a
/// `trait@` nor a `static@` mark and its asserted target is a Rust path,
/// [`Spec`](derive@crate::Spec)'s expansion shall carry a bound naming the
/// variant's owning enum, not the variant, on [`Noun`](crate::vocab::Noun).
#[derive(Spec)]
pub struct AVariantShapedSubjectCarriesItsOwningEnumsBound;

/// When a claim's subject carries neither a `trait@` nor a `static@` mark
/// and is not shaped as an enum variant and its asserted target is a Rust
/// path, [`Spec`](derive@crate::Spec)'s expansion shall carry a bound naming
/// the subject's own target on [`Noun`](crate::vocab::Noun).
#[derive(Spec)]
pub struct TheAssertedSubjectIsBoundOnNoun;

/// When [`Spec`](derive@crate::Spec) is derived on a claim whose subject
/// carries neither a `trait@` nor a `static@` mark and whose asserted target
/// is not a Rust path, compilation shall fail with one error spanned on the
/// claim struct's identifier, whose message names the target and states that
/// a claim's subject is a Rust path.
#[derive(Spec)]
pub struct AnAssertedTargetThatIsNotARustPathFailsToCompile;
```

Each has an actor (the derive) and no subject: once this amendment lands, a
claim's own subject must itself be a `Noun`, and none of these five claims
is about a noun-shaped thing at the sentence level — they are about the
derive's own behaviour, which is what an actor-only claim, prose objects
included, is for. `bind` is not a lexicon verb (`lid-rs-macros/lexicon.toml`'s
sixteen do not include it — measured: pasting a claim worded "...shall bind
the variant's owning enum..." refuses with "no lexicon defines the verb
`bind`"), so the first four are worded with `carry`, matching the existing
three claims in this same file; the fifth is worded with `fail`, matching
the base step's own `AUnionOrATypeOrConstParameterFailsToCompile` — both
`*`-signature (behaviour) verbs needing no object link.

**Kept by**, once Phase 3 lands: ten `noun_edge!` invocations, two per
claim, landing after the base step's own three (`:298`, before the closing
`};` at `:299`) in `lid-rs/src/lib.rs`'s existing block — `unbound` keeps
the first two claims (`AClaimWithNoSubjectCarriesNoBound`,
`ATraitOrStaticSubjectCarriesNoBound`); `asserted_noun` keeps the last three
(`AVariantShapedSubjectCarriesItsOwningEnumsBound`,
`TheAssertedSubjectIsBoundOnNoun`,
`AnAssertedTargetThatIsNotARustPathFailsToCompile`); and
`subject_emission` keeps all five as well, since its own dispatch is what
routes every claim to the leaf that decides it. No claim here is kept by
`claim::expansion` or any other cross-slice edge: `claim::expansion`'s swap
constructs data and decides nothing, so it keeps nothing.

**These ten lines are Phase 3's own work, not a hand commit — the same
question "What lands by hand," above, already rules on for the base step's
own three.** That section states plainly: "Every other `src/lib.rs` edit
this slice needs lands at Phase 3 or 4, never later. The derive's
`#[proc_macro_derive(Traceable)]` entry, the
`pub use ::lid_rs_macros::Traceable;` re-export, and the hand-authored `noun_edge!`
block are all admitted at Phases 3 and 4 in their respective seats
(`policy.rs:584`, `:602`) and in neither Phase 5 nor 7 — so all three are
ordinary phase work, and none is a hand commit." "Hand-authored" there
describes how the *edge itself* is written — by a person or a seat editing
`lib.rs` directly, since a proc-macro crate registers nothing a
`#[implements]` citation could reach — not that landing it is a *hand
commit* the way the fixture repair (step 3) or the swap (step 8) are. The
ten new lines this amendment needs land inside Phase 3's own commit — the
companion seat's own row admits `lib.rs` at Phase 3 (`policy.rs:602`, the
companion table; `:584` is the *slice's own* crate's row and names
`lid-rs-macros/src/lib.rs`, a different file) — and there is no reason to
defer past it (the same "never later" rule the base step's own three are
held to).

**Not claims here:** the lifetime-generic case (a corollary of
`TheAssertedSubjectIsBoundOnNoun` — if `Section<'a>: Noun` for every `'a`,
the bound trivially holds without a lifetime being written; nothing branches
on it) and the unmarked-function-link `E0573` case (also a corollary of
`TheAssertedSubjectIsBoundOnNoun` — a function is not a type, so the same
bound refuses it; README `:421` already states this as the bound's own
consequence, not a separate rule). Both are demonstrated by fixtures under
`TheAssertedSubjectIsBoundOnNoun`'s own citation, not by claims of their own
(Validators, below).

### Validators

A new directory, `lid-rs/tests/ui/noun_assertion/subject/{pass,fail}/`, and
one harness, following `noun_assertion`'s own existing two-harness pattern
(`lid-rs/src/noun_assertion/mod.rs`) and the shared-harness precedent for an
absence claim, `outcome`'s own
`an_unwanted_claim_naming_a_variant_bounds_its_owner_on_outcome`
(`lid-rs/src/outcome/mod.rs:407-418`), which already runs `compile_fail` over
a `fail/` directory and `pass` over one file in the same `#[test]`, citing
both the fail side's own claims and the two the pass side alone could never
turn red.

```rust,ignore
// lid-rs/src/noun_assertion/mod.rs, inside `mod tests`

/// The subject assertion `derive(Spec)`'s expansion carries: nothing for a
/// claim with no subject or a `trait@`/`static@` one; the owning enum's own
/// bound for a variant; the target's own bound otherwise; a refusal for a
/// target that is not a Rust path.
#[test]
#[validates(
    spec::AClaimWithNoSubjectCarriesNoBound,
    spec::ATraitOrStaticSubjectCarriesNoBound,
    spec::AVariantShapedSubjectCarriesItsOwningEnumsBound,
    spec::TheAssertedSubjectIsBoundOnNoun,
    spec::AnAssertedTargetThatIsNotARustPathFailsToCompile,
)]
fn the_asserted_subject_is_bound_on_noun() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/noun_assertion/subject/pass/*.rs");
    t.compile_fail("tests/ui/noun_assertion/subject/fail/*.rs");
}
```

| Fixture | Claim it serves | Shape |
|---|---|---|
| `subject/pass/actor_only.rs` | `AClaimWithNoSubjectCarriesNoBound` | An actor-only claim, no subject link at all — compiles because nothing is asserted, not by accident. |
| `subject/pass/trait_and_static.rs` | `ATraitOrStaticSubjectCarriesNoBound` | One claim naming a `trait@` subject, one naming a `static@` subject, neither a `Noun`. |
| `subject/pass/variant.rs` | `AVariantShapedSubjectCarriesItsOwningEnumsBound` | A claim whose subject is a variant of an enum that derives `Traceable` — compiles because the bound names the enum, not the variant. |
| `subject/fail/non_noun_variant.rs` | `AVariantShapedSubjectCarriesItsOwningEnumsBound` | A variant of an enum that derives nothing — `E0277` naming the enum. |
| `subject/fail/non_noun_type.rs` | `TheAssertedSubjectIsBoundOnNoun` | A plain type subject that derives nothing — `E0277`. |
| `subject/fail/unmarked_fn.rs` | `TheAssertedSubjectIsBoundOnNoun` | Two structs, one naming a single-segment unmarked fn link and one a multi-segment one — `E0573` for both ("Not claims here," above). |
| `subject/fail/non_path_target.rs` | `AnAssertedTargetThatIsNotARustPathFailsToCompile` | A bracketed prose subject with no link target (R9, above) — the derive's own compile error, spanned on the claim struct rather than carrying one of rustc's own diagnostic codes. Holds this claim's case alone, in its own file: a claim whose own expansion refuses first (as this one's does) would silence rustc's later name-resolution pass for a sibling claim's subject in the same file, the same shield `claim/fail/forms.rs` demonstrates (The fixture repair, below), so no sibling claim shares this fixture. |

**`non_noun_variant.rs` and `non_noun_type.rs` pin the trait's own
`#[diagnostic::on_unimplemented]` help note, not a one-line message.** Each
`.stderr` carries
`` = help: the following other types implement trait `Noun`: `` followed by
the first eight implementors `rustc` enumerates, one per line, then
`and $N others` — `trybuild`'s own placeholder for a count that varies
between builds — the same shape `lid-rs/tests/ui/vocab/fail/primitive.stderr:7-16`
already pins for the same trait. A later change that registers a
`derive(Traceable)` impl earlier in the crate than these eight would change
which eight names appear and reprint both pins; that reordering is a cost of
whichever later change causes it, not of this amendment.

**`AClaimWithNoSubjectCarriesNoBound` and `ATraitOrStaticSubjectCarriesNoBound`
are absence claims — proven red only through the harness they share.** At
Phase 5, nothing in the crate calls `subject_emission` yet — the swap that
wires it into `derive_spec` is step 8, below — so every fixture under
`subject/{pass,fail}/` compiles the same way, subject or not, including the
four `fail/` fixtures, which are meant to fail once the assertion is real.
That is the harness's own red at Phase 5: `t.compile_fail(...)` on
`non_noun_variant.rs`, `non_noun_type.rs`, `unmarked_fn.rs`, and
`non_path_target.rs` reports each as a failed sub-test because each
unexpectedly compiles — `asserted_noun` is reachable only through
`subject_emission`, so its own refusal (R9) is as unreachable at Phase 5 as
the other three fixtures' bounds are — and `red_verdict`
reads the harness's redness from that mismatch
(`cargo-lid-rs/src/phase/mod.rs:2253-2260`), not from
`subject/pass/actor_only.rs` or `subject/pass/trait_and_static.rs`, which
correctly compile either way and give the two absence claims no red of their
own at Phase 5 — the same shape `outcome/pass/no_bound.rs:9-12`'s own claims
are proven red by. A wrong emission would instead fail one of *these two*
claims' own pass fixtures once wired, but that wiring is step 8's, not
Phase 5's: once the swap lands, the whole harness turns green together.
Neither the Phase 5 red check nor check 12 ever observes claims 1–2 go red:
`unbound`'s only mutant is exempted (Decisions, "`unbound`'s equivalent
mutant," above), and `subject_emission`'s own mutant is killed by the
`subject/fail/*.rs` fixtures, not by either pass fixture these two claims
cite. Their regression guard, once wired, is the pass fixtures themselves —
`subject/pass/actor_only.rs` and `subject/pass/trait_and_static.rs`: a wrong
emission on either arm fails to compile, because a `trait@` subject
projected in type position gives `E0782` (measured: a bare trait name in
`<PATH as __LidId>::Is` position gives `` expected a type, found a trait ``)
and a `static@` subject gives `E0573`
(measured: `` expected type, found static ``), the same kind-check shape
R3's row above already establishes for `mod@`/`const@`.

### The sequence

Nine steps, each against what that phase's own check actually runs
(`cargo-lid-rs/src/phase/mod.rs:1466-1473`, `plan`):

1. **Phase 1 — this amendment, PO commit.** No check but `lld-check`,
   `Doc`, `DocTests` (`Phase::One`); clippy is run by hand, per this
   workspace's `CLAUDE.md`.
2. **Phase 2 — the five claims land in `lid-rs/src/noun_assertion/spec.rs`.**
   `Phase::Two`'s check is `Step::Check` (`cargo check --all-targets --locked`)
   then `Step::ForcedEdits`; the claims compile (verified above)
   and the row admits `spec.rs` (Facts, above), so this check passes on the
   claims alone, unwired. Three of that same module doc's own paragraphs go
   false the moment these five land beside the existing three, and this
   phase rewrites all three, in the same commit: the summary
   (`:4-9`, "The subject assertion `derive(Spec)` will emit... are later
   work of the same slice, and nothing below is about them"), to describe
   eight claims instead of three; "Where the claims are kept"
   (`:42-48`, "the refusal is kept by `noun_target`, and the other two
   claims by `noun_impls`"), which names only the base step's three keepers
   and nothing of `unbound`/`asserted_noun`/`subject_emission` (Kept by,
   above); and "What has no claim here" (`:50-54`, "No claim reads a claim,
   a link or a subject, which is the later assertion's"), which the five new
   claims themselves falsify — each is about exactly what a claim's subject
   is.
3. **Hand `cascade:` commit — fixture repair.** Not a phase; no check of
   its own. Green before (today's tree) and after (Fixture repair, below,
   measured both ways, with the real emitter wired). Every fixture whose
   claim has a subject the wired assertion would reject gets a row (Fixture
   repair, below).
4. **Phase 3 — the skeleton.** `Subject`, `subject_emission`, `asserted_noun`,
   and `unbound` land together in `lid-rs-macros/src/noun_assertion/mod.rs`.
   `subject_emission`'s own match is written for real here, not `todo!()`:
   the dispatch is this slice's entry point, and Phase 3 is where a
   skeleton's flow lands (`references/phase-3.md`). Only the two leaves it
   calls, `asserted_noun` and `unbound`, are `todo!()`, each naming its
   params — nothing in the crate calls `subject_emission` yet. No separate
   Phase 4 follows: this is this slice's whole new surface, and nothing
   calls anything *below* either leaf for a further layer to descend into.
   `Phase::Three`'s check is `Step::Check`: plain `cargo check --all-targets --locked`,
   no `-D warnings`. **Dead code, measured, not predicted:** with these four
   items present and no caller anywhere in the crate, plain
   `cargo check -p lid-rs-macros --all-targets` gives
   `` warning: struct `Subject` is never constructed `` — not "fields never
   read": nothing anywhere yet builds a `Subject` value, since the swap that
   does is step 8 — and
   `` warning: function `subject_emission`/`asserted_noun`/`unbound` is never used ``
   on each fn, exit `0` — warnings, not failures, because `dead_code` is
   `warn`-level by default and nothing in this workspace's `[lints]` tables
   (`Cargo.toml:29-43`, `lid-rs-macros/Cargo.toml:22`) raises it. The *same*
   tree under `cargo clippy -p lid-rs-macros --all-targets -- -D warnings`
   is a hard error on every one of them, exit `101`. Phase 3's own check
   never runs clippy or `-D warnings` (`Step::Check`'s argument list is
   exactly `["check", "--all-targets", "--locked"]`, `phase/mod.rs:1645`),
   so this phase passes with the warnings present and unaddressed —
   expected, never suppressed, and never a seat's to wire early; the reason
   the pin-then-swap pattern is safe for this slice too.
5. **Phase 5 — failing-first validators.** `Phase::Five`'s check is
   `Step::Red`, the red-set check, not `Step::Check` and not clippy. This
   phase's own row already admits `tests/ui` in the companion
   (`policy.rs:603`) and this document's own "A harness whose glob matches
   nothing does not fail" (`:574-580`; the empty-glob rule itself is
   `lid-rs/src/outcome/lld.md:500`) — so the seat writes the new
   `tests/ui/noun_assertion/subject/{pass,fail}/` fixtures and the one
   harness fn (Validators, above) in this same phase, with no separate hand
   commit first. The `fail/` fixtures compile today (the assertion is still
   unwired), so the harness is honestly red against what it is pinned to
   become; `dead_code` plays no part in this check, and it is still present,
   still unaddressed, still expected.
6. **The `lid-rs-phase-7` seat implements the leaves, while unreachable.**
   Phase 6 has no check of its own (absent from `plan`'s `match` entirely:
   `Phase::One` through `Phase::Five` and `Phase::Seven` are matched,
   `Phase::Six` is not a variant `plan` is ever called with), and this is
   that seat's row, not a hand commit — `asserted_noun`'s and `unbound`'s
   bodies are what the seat makes real, still called by nothing outside
   `subject_emission`. It ends its turn with a fenced block tagged `stop`
   whose body begins `READY:` (`cargo-lid-rs/src/phase/ending.rs:43-55` wants
   exactly one fenced block, tagged `commit` or `stop`, not a bare line):
   nothing is committed
   at this stop, because the tree it would commit still carries `dead_code`
   on every item here (they remain unreachable) and the seat's own stop hook
   gates on clippy, which that warning would fail. `dead_code` is present
   here too — the third and last place it fires, after Phases 3 and 5 — and
   it is still never the seat's to wire; wiring the call site is step 8's,
   by hand.
7. **PO hand `config:` commit — `unbound`'s equivalent mutant.** Before the
   gate, right before the swap: `.cargo/mutants.toml` gains the `exclude_re`
   entry `'noun_assertion/mod\.rs.*\bunbound\b'`, with a comment block in
   that file's own form citing this document's Decisions row
   `` `unbound`'s equivalent mutant `` (above), matching `empty_table`'s own precedent
   (`.cargo/mutants.toml:36-41`). Confirmed by re-running
   `cargo mutants --list --file lid-rs-macros/src/noun_assertion/mod.rs`
   once the entry lands: `unbound`'s mutant no longer appears in the
   listing. `.cargo/mutants.toml` is outside every seat's own row — it
   names no path any table in `cargo-lid-rs/src/phase/policy.rs` admits —
   the same reason `empty_s1_lines`'s own equivalent-mutant entry landed as
   a PO hand commit ahead of Phase 7 rather than inside a seat's own commit
   (`af4f752`, `cargo-lid-rs/src/conformance/lld.md:3119`, "`.cargo/mutants.toml`
   being outside this document's own edit path"); the PO makes this one the
   same way, between the seat's step-6 stop and the step-8 swap, over the
   worktree step 6 already left.
8. **PO hand `swap` commit.** `claim/mod.rs` (`Link`'s new `mark` field and
   `Link::read`'s own extra split, `Parts`' two new fields, `parse`'s two
   more `map_or` reads, and the `Subject`/`Expansion` construction — every row Shape,
   below, lists as `lid_rs_macros::claim::{Link, Link::read, Parts, parse, Expansion, expansion}`,
   The design above) and `expand.rs`
   (the one new call, `subject_emission(ident, &expanded.subject)?`, folded into
   `derive_spec`'s existing `quote!`) together, then the new fail fixtures'
   `.stderr` pinned with `TRYBUILD=overwrite` scoped to the one new harness
   test
   (`cargo test -p lid-rs --lib noun_assertion::tests::the_asserted_subject_is_bound_on_noun`,
   not the whole suite, so no other harness's pins move), reviewed against the exact
   message each measured error code above gives. **This commit's own tree
   does not build**, and that is unavoidable rather than a mistake to fix:
   the leaves' real bodies live in step 6's *uncommitted* worktree, not in
   this commit, so wiring the call site here without them would need the
   leaves pulled in too — but the hook's own integrity step refuses a stop
   whose diff touches anything outside the phase's staged set
   (`cargo-lid-rs/src/phase/integrity.rs:41-50`, `outside_policy_clean`),
   and `claim/mod.rs`/`expand.rs` lie outside Phase 7's own-seat row
   (`policy.rs:585`), which is the actual reason they cannot be folded into
   step 6's own stop — `outside_policy_clean` judges the *stop*, not this
   hand commit. The commit therefore carries exactly `claim/mod.rs`,
   `expand.rs`, and the new `.stderr` files — nothing from
   `noun_assertion/mod.rs` — and `cargo check` on it alone fails until step
   9 completes it. Main receives one squash once the gate passes, not this
   intermediate state. Before resuming the seat, the PO regenerates
   `trace.md`, `shape.md`, and `conformance.md` with the branch build over
   the worktree — this commit's tree plus step 6's own uncommitted leaves,
   together the tree the resumed seat's gate will actually run over — so the
   gate's own regeneration step does not rewrite them again and rekey a
   second gate.
9. **Resume the seat** with the commit line. The seat re-reads its own
   worktree — the leaves' real bodies, still there from step 6 — now finds
   the call site wired, so `dead_code` no longer fires on any of the four
   items, and the hook's own gate
   (`cargo clippy --all-targets -- -D warnings` among its steps) runs clean
   and makes the phase commit.

### The fixture repair

**Measured with the real emitter, wired end to end, not the bare-turbofish
census form.** The two forms (R1, above) do not agree on every fixture this
amendment touches, so this table is measured against the *chosen* form:
`Subject`/`subject_emission`/`unbound`/`asserted_noun` pasted into
`lid-rs-macros/src/noun_assertion/mod.rs` exactly as The design gives them,
plus the one-line call
`let subject = crate::noun_assertion::subject_emission(ident, &expanded.subject)?;` and
`#subject` folded into `expand.rs`'s existing `derive_spec` — the actual
step-8/9 swap, pasted early and reverted after measuring. The repair set is
defined by rule — every fixture whose claim has a subject the wired
assertion would reject — not by a hand-written list; the whole workspace's
own trybuild suite was run this way, over every fixture the rule reaches,
not a hand-picked subset:

| Run | `cargo test -p lid-rs --lib` |
|---|---|
| Repair alone, wiring not applied (today's derive, unwired) | `123 passed; 0 failed; 1 ignored` |
| Repair and wiring both applied (the assertion live) | `123 passed; 0 failed; 1 ignored` |
| Wiring alone, repair not applied (the baseline this amendment starts from) | `121 passed; 2 failed`: `claim::tests::the_registration_carries_the_claims_parts` *and* `outcome::tests::an_unwanted_claim_naming_a_variant_bounds_its_owner_on_outcome` |

Wired for real, the outcome harness's own three fixtures
(`outcome/fail/underived.rs`, `outcome/fail/variant.rs`,
`outcome/pass/no_bound.rs` — already in the per-fixture table below) fail
too, for the same reason the claim harness's own ten do — a subject that is
not yet a `Noun`. Whole-workspace confirmation:
`cargo check -q --workspace --all-targets`, wired, exit `0` — the burn-down
(step b) really did leave
every one of the workspace's `995` claims' subjects a real noun; only these
two trybuild harnesses, each an isolated compilation of its own fixtures,
still need the repair below. The first two rows are the repair's own "green
before and after" (R6 step 3's own requirement) — identical pass counts
whether or not the assertion is wired, which is what lets the repair land as
its own hand commit *before* Phase 3 exists.

**`claim/fail/forms.rs` gets a row like every other fixture, by the same
rule.** Its `[`Card`]` (`:33`) and `[`Parcel`]` (`:49`) subjects name types
that derive nothing, so the rule — every fixture whose claim has a subject
the wired assertion would reject — reaches it exactly as it reaches
`validator.rs` and the two `outcome/fail/*.rs` fixtures: `Card` and `Parcel`
are appended after `:52`, real nouns, and the two subject links gain
`(crate::Card)`/`(crate::Parcel)` on their existing lines, `:33`/`:49`,
leaving the pinned lines `:35`/`:40`/`:51` unmoved.

Unlike those other fixtures, this one would be green even *without* the
repair, today, for a reason worth recording but not relying on: its second
claim, `ARejectOfATypeNotAVariant`, independently fails during the derive's
own expansion — `response_object`'s own shape check refuses it with a hard
`syn::Error` (the "names a variant as its response object" message,
`forms.stderr` `:1-5`) before `Parts` is ever built for it — and that
failure suppresses rustc's own later name-resolution pass for the *other
two* claims' subjects in the same file, unrepaired. Measured: wiring the
assertion with `Card`/`Parcel` left undefined and running
`TRYBUILD=overwrite cargo test -p lid-rs --lib claim::tests::the_registration_carries_the_claims_parts`
leaves
`forms.stderr` byte-for-byte unchanged (`` [should fail to compile] ... ok ``,
no `NOTE: writing`); removing `ARejectOfATypeNotAVariant` from a scratch
copy of the same file and re-running `TRYBUILD=overwrite` makes
`` error[E0425]: cannot find type `Card` `` and `` `Parcel` `` reappear
immediately (measured directly, not assumed to be `E0412`: this exact
message, code `E0425`, is what six different unresolved subjects —
`Card`, `Parcel`, and `validator.rs`'s `Turn`, `Library`, `Request`,
`Phase` — all print from inside the generated `<Path as __LidId>::Is`
projection), confirming the mechanism. This is rustc's own error-recovery
behaviour — one item's macro-expansion-time error can quiet a later
diagnostic for an unrelated item in the same crate — not a property this
design provides or may rely on: if `ARejectOfATypeNotAVariant` is ever fixed
or moved out of this file, `Card` and `Parcel` stop being shielded, and the
repair already applied is what keeps `forms.stderr` green either way — green
with or without the rustc shield.

**Per fixture, the real noun each gains, appended at the file's end
(bare structs, one `#[derive(lid_rs::Traceable)]` each, unless noted):**

| Fixture | Appended nouns | Note |
|---|---|---|
| `claim/pass/backticks_and_case.rs` | `Turn`, `Modal`, `Store` | — |
| `claim/pass/clauses_and_links.rs` | `Turn`, `Retry`, and `mod turn { #[derive(lid_rs::Traceable)] pub struct Turn; }` | `ATextLink`'s link gains `fn@` (below), so `crate::turn::end` is an actor and needs no real `fn` behind it; `Turn` inside `mod turn` must be `pub` — a private one is invisible as `crate::turn::Turn` from the assertion's own generated code (`E0603`) |
| `claim/pass/forms.rs` | `Turn`, `Store` | `AuthError` is an object's owner, not a subject — untouched |
| `claim/fail/forms.rs` | `Card`, `Parcel`, appended after `:52` | the two subject links gain a `(crate::Card)`/`(crate::Parcel)` qualifier on their existing lines, `:33`/`:49`; the pinned lines `:35`/`:40`/`:51` are unmoved; green with or without the rustc shield (above) |
| `claim/pass/free_mark.rs` | `Turn` | `AFreeClaim` has no link at all, and a free claim's subject is never asserted (The design, above) — untouched |
| `claim/pass/parts.rs` | `Turn`, `Store`, `Mark` | — |
| `claim/pass/patterns.rs` | `Turn`, `Store`, `Feature`, `Canary` | — |
| `claim/pass/validator_names.rs` | `Turn`, `Log`, `Gate`, inside `mod spec` itself | no `.stderr`, so no line-pin risk; inserted beside the claims rather than appended after `mod spec`'s own close, since a bare (unqualified) subject inside a nested module must resolve there |
| `claim/pass/verb_key.rs` | `Parcel` | `ShippingError` is an object's owner — untouched |
| `claim/pass/roles.rs` | `#[derive(lid_rs::Traceable)]` added in place to the existing `Log`, `Session`; one new claim appended (below) | no `.stderr`; in-place is simplest since both are already defined near the top |
| `claim/fail/validator.rs` | `Turn`, `Library`, `Request`, `Phase`, appended after `fn main() {}` | the four subject links gain a `(crate::X)` path qualifier *on their existing lines* (no line added or removed before the pinned `#[lid_rs::validates(...)]` lines at `36, 39, 42, 45, 48`) |
| `outcome/fail/underived.rs` | `Card`, appended after `fn main` | subject link gains `(crate::Card)` on its existing line; the pinned line (`19`, the `#[derive(Spec)]`) is unmoved |
| `outcome/fail/variant.rs` | `Store`, appended after `fn main` | subject link gains `(crate::Store)`; the pinned line (`22`) is unmoved |
| `outcome/pass/no_bound.rs` | `Turn`, `Session`, `Store` | `Receipt` is an object, not a subject — untouched |
| `claim/lexicon/included/src/lib.rs` | `Turn` | single-file crate, appended, bare name resolves at crate root |
| `claim/lexicon/outer_pkg/src/lib.rs` | `Turn` | same; `inner/`'s own claim fails earlier, at lexicon lookup, and never reaches subject extraction — untouched |

**The other nineteen lexicon-fixture crates need no repair, measured, not
assumed.** `claim/lexicon/` holds twenty-one member crates in all (counted
with `find ... -name '*.rs'`); two, `included` and `outer_pkg`,
are in the table above because their own claim compiles today. The
remaining nineteen (`verb_replaced`, `both_placeholders`,
`unbalanced_template`, `prohibited_key`, `inherits`, `prohibited_repeat`,
`bad_placeholder`, `gloss_missing`, `repeated_key`, `unknown_key`,
`gloss_repeated`, `missing_key`, `outer_pkg/inner`, `detached/pkg`,
`bad_line`, `bad_template`, `project_extra`, `verb_twice`, `project_verb`)
each demonstrate a lexicon-malformation rule whose own doc comment says the
derive fails for that reason alone — most naming a bare `Turn` subject that
is not a `Noun` either, `project_verb` naming `Index` instead, neither
mattering to the outcome. `derive_spec`'s own flow (`expand.rs`) calls
`crate::claim::expansion(&item)?` before it builds any emission,
`subject_emission` included, so a fixture whose `expansion` already returns
`Err` (an unbalanced template, a repeated key, an undefined verb, and the
rest) never reaches subject emission at all — the compile error these
fixtures pin is the lexicon check's own, unrelated to this assertion, and
stays exactly what it was.

**`roles.rs`'s three call-syntax subjects (R6's own named case) — two
relocate, one is retargeted, none is deleted.** `f()`, `crate::f()`, and
`m!` cannot survive as bare-function or bare-macro subjects — each is
function- or macro-shaped, and once wired, a bare reference to one gives
`E0573` under the projection above, same as any other unmarked function
link. Measured, per claim:

- `AParenCallSuffixStripped` — relinked to an actor: `` [`step`](fn@crate::f()) ``
  in place of `` [`step`](crate::f()) ``. Actor becomes `"crate::f"`, subject
  empty; still green today (the actor-extraction and suffix-stripping rules
  are already gated, "Three roles" delivered), so this survives the "green
  before and after" bar without depending on the new assertion at all.
- `AMacroSuffixStripped` — relinked to `` [`macro@m!`] `` (the mark and the
  suffix both inside the backticked text, no parenthesised path). Actor
  becomes `"m"`. **Measured pitfall:** the parenthesised-path form,
  `` [`m`](macro@crate::m!) `` — a parenthesised path carrying the `!` —
  does not compile:
  `` error: lid-rs: a claim is one sentence and holds one terminator ``,
  because the terminator scan reads the `!` outside
  backticks, inside the parenthesised target, as a second terminator. The
  backtick-only form keeps the `!` inside backticks, where the terminator
  rule already excuses it (`backticks_and_case.rs`'s own precedent).
- `AnEmptyActorFromCallSyntax` — **kept, not deleted, and not reborn
  elsewhere.** The validator
  `claim::tests::the_registration_carries_the_claims_parts`
  (`lid-rs/src/claim/mod.rs`) cites `spec::TheActorIsTheFirstOperationLinkInTheHead`
  and `spec::TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation`
  together, and that same fn's own doc comment names this fixture's role in
  the harness by hand: "a `()` in the head that marks no actor" — the one
  demonstration, in the *passing* set, that a trailing `()` with no mark
  fails `TheActorIsTheFirstOperationLinkInTheHead`'s own test (an operation
  mark: `fn@`, `derive@`, `macro@`, `method@` — `()` is none of them) and so
  falls through to the subject rule instead. Deleting this claim to reprove
  its observation in a new `fail/` fixture would drop that half of the
  evidence for two claims that are not this amendment's own to touch. Kept
  by retargeting instead: `` [`f()`] `` becomes
  `` [`crate::Log()`] ``, `Log` (already in this file, gaining
  `#[derive(lid_rs::Traceable)]` for `AStructSubjectLink` and
  `AnUnmarkedLinkAfterAnActor`'s own sake) is a real `Noun`, and the
  assertion `empty_actor.subject == "f"` becomes `== "crate::Log"`. The
  parser still shows exactly what it always did — `()` alone makes no
  actor, the link falls to the subject rule — and the subject that rule
  finds is now one the new assertion admits. Measured: green in the full
  wired run (the table above), which no `f`-shaped subject could ever be.

None of `AParenCallSuffixStripped`'s or `AMacroSuffixStripped`'s or
`AnEmptyActorFromCallSyntax`'s three names is cited anywhere outside
`roles.rs` itself (grepped, over every `.rs` and `.md` file in the tree) —
the two relocations and the one retargeting are all self-contained to this
fixture.

**Relinking `AMacroSuffixStripped` drops evidence, so `roles.rs` gains a new
claim, `AnUnmarkedBangMakesNoActor`, rather than losing one.** Before this
repair, `AMacroSuffixStripped`'s unmarked `` [`m!`] `` sits in the When
clause, inside `TheActorIsTheFirstOperationLinkInTheHead`'s own search zone
("the first link before `shall`," `lid-rs/src/claim/spec.rs:157-162` — the
When clause is part of that zone, not outside it); it is today's only
demonstration that an unmarked, `!`-suffixed link there still fails the
actor rule and falls through to the subject rule instead. Marking it
`macro@` to survive the wired assertion makes it pass the actor rule
instead, which is a different case (an actor-marked link, not an unmarked
one) — so the file gains this new claim to keep the old evidence rather than
losing it:
`` /// When the [`Log`](crate::Log) closes, the [`m!`] shall stop. ``
(`m!` in the head this time, still unmarked). A bare `` [`Log`] ``
would record the subject text `"Log"`, not `"crate::Log"` — the parenthesised
target is what makes the recorded path resolve from the crate root, which
the assertion's own generated code needs. Measured, with this exact claim
pasted into the wired fixture: `actor == ""`, `subject == "crate::Log"` — an
unmarked trailing `!` still makes no actor wherever it stands, and it is
never read as a subject either once a real subject already fills the
clause, so it is compatible with the wired assertion without being asserted
itself.

**`ATextLink`'s own relocation** (`clauses_and_links.rs`): its link,
`` [ends](crate::turn::end) ``, is unmarked and function-shaped ("a turn
ends") — the same call-syntax problem `roles.rs`'s trio has, on a claim
belonging to a *different* claim, `ALinkWithAPathTargetsThePathLessItsMarks`
(the text-link reading rule, not a subject/actor rule). Relinked to
`` [ends](fn@crate::turn::end) ``; the fixture's own `main` assertion moves
from `.subject` to `.actor`. `ALinkWithAPath`'s own `crate::turn::Turn`
target, in the same file, needs no relocation — `Turn` genuinely can be (and
becomes) a real noun, unlike a function named `end` — so it gains the
appended `mod turn { #[derive(lid_rs::Traceable)] pub struct Turn; }` above,
`pub` on the struct so the assertion's own generated code can name
`crate::turn::Turn` from outside the module, and nothing else changes.

**Why `.stderr` pins are safe.** For every `fail/` fixture above, the
subject's own doc line gains a parenthesised path qualifier
(`` (crate::Name) ``) *on the line it already occupies* — one line replaced
by one line, nothing inserted or removed — and the new noun definition is
appended strictly after every pinned line in the file. Verified:
`git diff --stat` over the repair, reverted, showed no fixture gaining or losing a line
count before its own pinned `#[derive(Spec)]` or `#[lid_rs::validates(...)]`
attribute.

### Landing

**Rule.** Every sentence that describes the subject assertion as unbuilt,
future, or different from this amendment becomes false the moment step (c)
gates. Measured list, today:

- README `§12` (`:2006-2008`): "Not built: ... the subject assertion
  `derive(Spec)` will add once the workspace-wide burn-down is done
  (`lld/noun_assertion--subjects`)" — false once gated; moves to the
  "Delivered" side of `§12`'s ledger.
- README `:423-424`: "no other mark is admitted for a subject" — not false,
  but read as a refusal list it is easy to misread against R3's own
  finding (every other mark *is* admitted, and held to `Noun`); the landing
  docs commit rewrites it, line-neutrally, to "no other mark exempts a
  subject from being a `Noun`."
- HLD row 17 (`lid-rs/docs/intent/hld.md`): "**Deferred:** step (b) ... step
  (c), `lld/noun_assertion--subjects`, the subject assertion added to
  `derive(Spec)`'s expansion" — both halves false: step (b) landed at
  `1404509`, and step (c) gates with this change. The row's "Deferred"
  clause is the one to edit; its "Delivered" clause gains both.
- HLD row 19 (`lid-rs/docs/intent/hld.md`): "**Not delivered:** ...
  `fail` and `refuse` as failure verbs, and the noun assertion" — the last
  four words go false the moment step (c) gates. The landing docs commit
  deletes them, leaving `fail` and `refuse` as failure verbs the row's own
  remaining gap.
- `lid-rs/src/noun_assertion/spec.rs:4-9`: "The subject assertion
  `derive(Spec)` will emit, and the burn-down that gives the workspace's
  subjects a noun before it lands, are later work of the same slice, and
  nothing below is about them" — false: the five claims above are added to
  this same file, which is then about exactly that. Rewritten at Phase 2
  (The sequence, step 2, above), not left for this landing commit — the
  module doc goes false the moment the claims land, which is before this
  commit exists.
- `lid-rs/src/vocab/lld.md:259-266`: "**This slice's own claims name no
  noun, and that is legal today** ... It is not a contradiction only
  because **the assertion is not emitted until the other half's wiring
  lands**" — false once wiring lands. `vocab`'s claims stay legal after this
  amendment gates for the same reason they were legal before it, not for a
  different one that happens to also hold: read from the registry dump
  (`LID_DUMP=1 cargo test -p lid-rs --lib intent_graph::registry_dump_for_tooling -- --nocapture`),
  two of the five claims — `NounOfCarriesTheNameItsTypeRecords` and
  `APrimitiveRecordsTheSpellingOfItsOwnType` — carry no subject at all, the
  arm `AClaimWithNoSubjectCarriesNoBound` describes; the other three name
  `Noun` or `Traceable`, each marked `trait@`, the arm
  `ATraitOrStaticSubjectCarriesNoBound` describes. Neither arm ever asserts a
  bound, so none of `vocab`'s five claims is bound on `Noun` and none needs
  to name one. The landing docs commit replaces the paragraph's "not
  emitted... yet" reasoning with this one: legal because of those two arms,
  not legal only until the assertion arrives.
- `cargo-lid-rs/src/conformance/lld.md:1291-1292`: "`noun_assertion`'s own
  LLD states the same reading for the identical shape" (of a variant-shaped
  subject reducing to its owning enum) — unsupported before R4: nothing in
  this document's own base sections states that reading. It **becomes true**
  once this amendment's R4 and
  `AVariantShapedSubjectCarriesItsOwningEnumsBound` land — no edit needed
  there once this document gates; named here only because the amendment is
  what closes the gap that sentence was already asserting existed.
- Claim LLD `:147-149`: "What a subject names is unconstrained by this
  slice; the noun assertion makes it a `Noun`, which is the target README
  §3.5 states" — becomes true rather than aspirational; no edit needed, a
  present-tense sentence about a future event reads the same once the event
  has happened.
- Claim LLD `:1935`: "every other link, `struct@` included, is a noun" — a
  Decisions-table rationale, already true and unaffected.

### Shape

**Measured, not estimated: the real, Phase-7-quality bodies pasted into the
working tree and run through `cargo run -q -p cargo-lid-rs -- shape`, the
branch build's own shape pass, over the whole workspace.** `noun_assertion`
is `deny` (Facts, above): any A/B/V finding, private items included, refuses
the gate. Verdict, read from the run's own output and cross-checked by hand
against `lid-rs-shape/src/rule.rs`'s own F1–F6 and rule A/V logic:

| Item | Change | Measured verdict | A / B / V |
|---|---|---|---|
| `lid_rs_macros::noun_assertion::subject_emission` | new, `pub(crate)`; `fn(&syn::Ident, &Subject) -> syn::Result<TokenStream>` | **flow.** Its one statement is the one decision structure F2 admits (a single `match` over a tuple), and every arm is a single, zero-or-admitted-argument call — `unbound()` or `asserted_noun(ident, X)` — so F1 and F2 both hold; the tuple scrutinee's three method calls (`.is_empty()` ×2, `.as_str()`) are invisible to F3 (a bare `Expr::Tuple` is neither `Match`/`If`/`Block` for `branched_calls` to descend into, nor a `Call`/`MethodCall` for `arguments_of` to read arguments from); no closure, no non-arm block (F4); the match *patterns*' literals (`true`, `false`, `"trait"`, `"static"`) live in `syn::Pat`, a field `branched_calls` never visits, so F5 holds; it invokes no macro (F6) | none. Being flow, rule A cannot fire (it fires only on `!shape.flow`) whatever the arm count; rule V (which *does* read a flow fn's signature) finds nothing denied in `&syn::Ident`, `&Subject`, or `syn::Result<TokenStream>` |
| `lid_rs_macros::noun_assertion::unbound` | new, private; `fn() -> syn::Result<TokenStream>` | **leaf, F3.** Its one statement, `Ok(TokenStream::new())`, is a call (`Ok`) whose own argument is itself a call (`TokenStream::new()`) — `is_admitted_argument` has no case for `Expr::Call`, so this fails F3 on its own only statement. Measured: this is *why* `subject_emission` cannot inline `Ok(TokenStream::new())` in its own two "nothing to assert" arms once its return type is `syn::Result` — the same expression, as an arm's own tail rather than a called leaf's body, makes it a call-as-argument to `subject_emission`'s own `Ok`-wrapping and reclassifies the dispatcher itself (Decisions, "Zero-argument dispatch arms," above) | none: dispatch arity 0 (no `match`/`if` in the body) is below the `3`-arm threshold rule A tests, and rule V never reads a leaf's signature |
| `lid_rs_macros::noun_assertion::asserted_noun` | new body (R9, above): `syn::parse_str::<syn::Path>(target).map_err(\|_\| syn::Error::new_spanned(ident, format!(..)))?`, then `Ok(quote::quote_spanned! { .. })` | **leaf, F3** (verified against a scratch crate holding this exact body: `flow: false, first_failed: Some(3), dispatch_arity: 0`) — `.map_err(\|_\| { .. })`'s closure argument is not one of F3's admitted forms (a path, a field access, a reference, or an accessor chain), so the fn fails F3 on its first statement, before `quote_spanned!`'s own macro invocation (F6) is ever reached; the fn's own two statements are otherwise a linear `let ... ?;` followed by one `Ok(..)` tail, so nothing else about the body is new | none: dispatch arity 0 is below the `3`-arm threshold rule A tests, and rule V never reads a leaf's signature at all — its own `target: &str` parameter, which *would* be denied on a flow fn, is invisible to V precisely because this fn is a leaf |
| `lid_rs_macros::claim::Link` | changed: `+ mark: &'a str` | not classified: a field, not a body | none: private (`struct Link<'a>`, no `pub`), a data change only |
| `lid_rs_macros::claim::Link::read` | changed: also splits and carries `mark` alongside `path`/`operation`/`rest` | unaffected: still the same statement shape, one more field read in the same constructor | none: private, arity unchanged |
| `lid_rs_macros::claim::Parts` | changed: `+ subject_mark: String`, `+ subject_owner: String` | not classified: a field, not a body | none: private (`struct Parts`, no `pub`), a data change only |
| `lid_rs_macros::claim::parse` | changed: two more fields in the one existing `Ok(Parts { .. })` literal, each `read.subject.as_ref().map_or("", \|link\| link.mark)` / `.owner()` — the identical `map_or` shape `subject`'s own field already used before this amendment | unaffected: no `match`/`if` in this fn's body at all, only a linear sequence of `?`-propagated calls ending in one struct literal; two more fields in that literal, in the field's own pre-existing shape, add no new statement and no new decision | none: private, unaffected by rule B; not newly reachable by rule A either (arity was, and stays, 0) |
| `lid_rs_macros::claim::Expansion` | changed: `+ pub subject: crate::noun_assertion::Subject` (a plain struct, never `Option<..>`) | not classified: a field, not a body | none: `Expansion` is `pub` only inside a private `mod claim;` (`lid-rs-macros/src/lib.rs:7`, no `pub` on the `mod` itself) — nothing outside the crate can name it, so rule B, which reads a slice's *public* surface, has no surface here to read regardless of the field's own visibility |
| `lid_rs_macros::claim::expansion` | changed: builds `subject: crate::noun_assertion::Subject { .. }` inline in both of its two existing `Ok(Expansion { .. })` literals (the free-claim early return and the parsed-claim return); the free-claim return uses `Subject::default()` by name | unaffected: `expansion`'s own statement shape is unchanged — the added field is one more struct-literal field in each of two already-existing `Expansion { .. }` constructions, neither a new statement nor a new decision | none: already `pub(crate)`, unaffected by rule B |
| `lid_rs_macros::noun_assertion::Subject` | new, `pub(crate)` struct, `#[derive(Default)]`, three `String` fields | not classified: a data type, no body | none: `pub(crate)` inside a private `mod noun_assertion;` (`lib.rs:9`) — same reasoning as `Expansion` |
| `lid_rs_macros::expand::derive_spec` | changed: one more `let subject = crate::noun_assertion::subject_emission(ident, &expanded.subject)?;`, in the same `?`-propagated shape every other line in this fn already uses, and `#subject` added to the tail `quote!` | unaffected: no `match`/`if` in this fn's body either, only a linear sequence of `?`-propagated calls ending in one `Ok(quote! { .. })`; one more `let` line in that sequence is not a new decision | none: `pub fn` inside the private `mod expand;` (`lib.rs:8`) — not `pub(crate)`, and not `lid-rs-macros`'s own crate-root file, so rule B (which reads `lib.rs` alone) does not apply; arity stays 0 |

**Zero findings, measured over the whole workspace, not just this table's
own rows.** The `shape` run's own output (`lid-rs-macros/docs/intent/shape.md`,
regenerated by the run and diffed against the committed one) was grepped for
every one of these eleven items' names: no `A`, `B`, or `V` line names any of
them, and `noun_assertion`'s own row in that document's summary table reads
`deny | 0`, unchanged. The only findings touching `lid-rs-macros` at all are
pre-existing ones on unrelated, already-gated `claim::mod.rs`/
`claim::lexicon.rs` items (that slice's own gate is `warn`, `15` today),
untouched by this amendment. `subject_emission`'s single match with a named,
zero-argument leaf in its two "nothing to assert" arms is a design already
reached from R1–R4 and R9 (Decisions, above), independent of the check:
`Ok(TokenStream::new())` inline fails F3 and draws rule A, and `unbound()`
named does not — the row above states the named-leaf form alone, and why
naming the leaf, not hiding it, is what clears rule A. No row is
`pub` and reachable from `lid-rs-macros`'s own crate root: both new modules
are private (`mod claim;`, `mod noun_assertion;`, `lib.rs:7,9`), so rule B
cannot fire on anything declared inside either, regardless of verdict —
matching this document's own existing Shape section's reasoning for
`derive_traceable`.

### Deferred

1. Whether README `:1001-1004`'s registration-static
   `#[allow(missing_docs, clippy::missing_docs_in_private_items)]`s are
   still needed. This emission shows a `const _` block's generated items can
   avoid the lint with no allow at all (R1, above), but that is a fact about
   *this* emission; whether the *existing* registration statics across the
   workspace could now drop theirs is a question about their own sites, a
   Tenet-1 check for whichever change next re-measures them, not this one's
   to open.
