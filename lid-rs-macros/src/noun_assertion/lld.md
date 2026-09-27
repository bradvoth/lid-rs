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
is step (b)'s. This step's own target check and impls read no attribute of
their own besides the derive itself: no ramp, no `#[lid(...)]`-shaped
opt-out, because nothing here is enforced yet for an opt-out to excuse. A
real attribute, `#[trace(...)]`, is read elsewhere in the same derive's
expansion ("Amendment 2026-09-26 (trace policies)," below), never by this
step's own two functions.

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

1. Closed: `#[trace(redact)]`, `#[trace(skip)]` and README §6.5's field
   selection, all type-level (Q14 = A), gated by Amendment 2026-09-26 (trace
   policies): `redact` renders the value as the literal `[redacted]`; `skip`
   sets `RECORDED` to `false`; the field selection records the named fields
   in declaration order, leaving out one whose type's `RECORDED` is `false`.
   The recording surface they build on — `Traceable::record`, `RECORDED`,
   and the public `recorded` reader — is real: `lid-rs/src/vocab/lld.md`'s
   own "Amendment 2026-09-26 (recording)" landed it (`cc19e45`).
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
implicit. "Amendment 2026-09-26 (trace policies)," below, supersedes this
table's own `derive_traceable` row and this section's own `noun_impls`
signature: `derive_traceable` gains a third call reading the trace policy,
and `noun_impls` gains a second parameter, both once that amendment's own
Phase 3 lands; its own "Shape classification of the new items" carries the
current row and signature. That same amendment's own Facts also supersede
this section's own text (above, "The two-arm tuple match") and Decisions
row 365, below, both of which say `syn::Data` is `#[non_exhaustive]`:
measured directly, it carries no such attribute, and a match naming all
three of its variants with no wildcard arm at all compiles.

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

## Amendment 2026-09-26 (trace policies)

The trace policies `derive(Traceable)` reads off a struct or an enum, depending
on the vocab recording change (`lid-rs/src/vocab/lld.md`, "Amendment
2026-09-26 (recording)"; landed, `cc19e45`, both on `main` and on this
amendment's own branch). Owner decision Q14 = A: every policy is **type-level**,
written once on the derived type itself, never on a field. A derived type
with no `#[trace(...)]` attribute records its name only; `#[trace(redact)]`
overrides its own `record` to the literal text `[redacted]`; `#[trace(skip)]`
sets its own `RECORDED` to `false`; `#[trace(fields(a, b))]`, on a struct with
named fields, overrides `record` to a constructor of those fields, each
rendered through its own `record`, a field whose type's own `RECORDED` is
`false` left out. Q18 = A is the recording surface this amendment reads from,
the vocab recording change's own: `Traceable::record`, `Traceable::RECORDED`
and the public `recorded` reader, all real code in `lid-rs/src/vocab/mod.rs`.
Q13 = A — bind every parameter at a traced boundary — is the parameter-recording
change's own bound on `#[implements]`, out of scope here (Not in this change,
below).

All three policies are type-level, per Q14 = A's own text — "Fields by
selection... on the type." README §3.6's own example,
`#[trace(redact)] pub struct Secret(zeroize::Zeroizing<String>);`, is a
type-level marker on a tuple newtype. Decisions, below, records the
field-level alternative considered and why it is rejected.

A malformed attribute is judged as a whole, never entry by entry: exactly
three shapes are well-formed, and everything else is one refusal naming
them (Design, below). How finely a malformed attribute is diagnosed is
independent of Q14 = A's own three policies and of Q18 = A's own recording
surface — both stand as stated above, unaffected by it.

### Facts, verified 2026-09-26

Measured in a throwaway spike worktree off this branch, against the real,
Phase-7-quality bodies this amendment's Design describes.

| Question | Answer, measured |
|---|---|
| How many `derive(Traceable)` sites exist today, and where | 76, unchanged from the vocab recording change's own count. `grep -rn '^\s*#\[derive(.*Traceable' --include="*.rs" .`, excluding `target/`: `lid-rs` 54, `cargo-lid-rs` 18, `lid-rs-pipeline` 2, `lid-rs-shape` 2 |
| Is a `todo!()` reachable from any of them | Yes, for eight functions: `is_trace_attr`, `any_trace_attr`, `field_or_variant_trace_span`, `struct_field_trace_span`, `enum_variant_trace_span`, `field_trace_span`, `variant_trace_span`, and `trace_record_override` itself — each measured directly, one at a time: replacing its own body with `let _ = (params…); todo!("<function name>")` and running `cargo check -q --workspace --all-targets`. Every one panics, `error: proc-macro derive panicked ... not yet implemented: <function name>`, at existing sites in `lid-rs` |
| Is `union_has_no_trace_span` reachable | No. Measured the same way: `cargo check -q --workspace --all-targets` exits `0`. A union is never an admitted `derive(Traceable)` target (`noun_target` refuses it before `trace_record_override` ever runs), so this arm of `field_or_variant_trace_span`'s own dispatch is unreached by any of the 76 sites; kept `todo!()`'d like every other leaf past the gate |
| Is a `todo!()` past the gate reachable | No. Measured the same way, one function at a time, on twenty-seven of the thirty-one other new functions the design block's own "todo!()'d until Phase 6" section lists: `cargo check -q --workspace --all-targets` exits `0` for each, with only the ordinary Phase-3-shaped `dead_code` warnings on unreferenced callees. The other four — `is_paren_fields_list`, `is_redact`, `is_skip` and `is_paren_delimited` — are each called only from inside an already-measured-unreachable caller's own match guard or scrutinee (`entry_policy`'s own guard, and `bare_word_policy`'s own scrutinee and `paren_delimited`'s own guard), so each one's own unreachability follows from that fact rather than needing a second swap of its own body. None of the 76 existing sites carries an attribute named `trace`, so `trace_record_override`'s own guard returns before any of them is ever called |
| Does this design need pin-then-swap | No: the gate the derive already reads — whether an attribute named `trace` appears anywhere on the item — is real from Phase 3, and nothing past it is reached by any of the 76 sites, since none carries the attribute |
| Does any existing `.stderr` fixture change | No. `git status --short lid-rs/tests/ui/` lists only the new files this amendment adds; every existing pinned fixture is untouched |
| Does `noun_assertion`'s Shape row rise | No. `cargo run -q -p cargo-lid-rs -- shape` over the full implementation exits `0` with no `noun_assertion` finding printed; `noun_assertion`'s own row stays `deny`, `0` (Shape classification, below). `no_recognized_policy` and `no_paren_list`, named leaves rather than a bare `None` written inline in more than one arm (the same reasoning `union_has_no_trace_span` already carries), are what keep `entry_policy`'s, `bare_word_policy`'s and `paren_delimited`'s own dispatch classified flow. `bare_word_policy`'s own match scrutinee and `paren_delimited`'s own match guard would each classify `flow` for no genuine reason if `path.is_ident("redact")` and `path.is_ident("skip")` were written inline in the tuple, or `matches!(list.delimiter, MacroDelimiter::Paren(_))` inline in the guard: a tuple's own elements and an arm's own guard are neither one walked for calls to check against F3, so `lid_rs_shape::classify` would have nothing there to fail either dispatcher on. Naming `is_redact`, `is_skip`, and `is_paren_delimited` as leaves instead (Design, above) is what keeps both dispatchers flow for a real reason, and each new leaf classifies `leaf` on its own (Shape classification, below); `noun_assertion` stays `deny`, `0` throughout |
| Does `noun_assertion`'s conformance count rise | No, in the sense the ratchet checks. `cargo run -q -p cargo-lid-rs -- conform` adds eleven `S2-op` informational lines, one per new claim, each reading `the actor crate::Traceable cannot be joined against any in-crate implementer` — the same shape the existing eight claims already carry, since every actor here is a derive, never an in-crate implementer. The row's own ratchet count, at `warn`, stays `0` |
| Does the real implementation pass clippy | Yes. `cargo clippy -q --all-targets -- -D warnings` exits `0`. `entry_policy` and `paren_delimited` each name every variant of `syn::Meta` (`Meta::List(_)`, `Meta::Path(_) \| Meta::NameValue(_)`) rather than a wildcard, and `field_or_variant_trace_span` names all three variants of `syn::Data`, `Data::Union(_)` included — required by `wildcard_enum_match_arm`, denied workspace-wide, since `syn::Data` carries no `#[non_exhaustive]` (measured directly: naming all three variants with no wildcard arm at all compiles) — superseding base lines 190-191 and Decisions row 365, above |
| Does any pair of claims admit a shared input | Three qualifications, each pair's promises holding together on the shared input rather than merely both being satisfiable: (`TheSelectionRecordsAConstructorOfItsFields`, `ASelectedFieldThatIsNotTraceableFailsToCompile`) — a selection with a recorded field beside a non-`Traceable` one; (`ASelectedFieldWhoseTypeIsNotRecordedIsOmitted`, `ASelectedFieldThatIsNotTraceableFailsToCompile`) — a selection with a skip-marked field beside a non-`Traceable` one; (`AllSelectedFieldsOmittedRendersEmptyBraces`, `ASelectedFieldWhoseTypeIsNotRecordedIsOmitted`) — every input the first admits meets the second's trigger too. Every other pair is disjoint (Disjointness, above the Claims) |
| Does `RECORDED` forward through `vocab`'s generic impls | Yes, since `fbdbd91`: `grep -n 'const RECORDED: bool = [A-Z]' lid-rs/src/vocab/mod.rs` lists thirteen overrides, one per `Traceable` impl with a type parameter, each the conjunction of its parameters' own. A plain `const RECORDED` grep finds 15 lines, the trait default and the test type `Skipped` included |

### Design

**The grammar.** At most one attribute named `trace` on the type itself,
parenthesized, carrying exactly one entry at the outer level: the bare word
`redact`, the bare word `skip`, or a parenthesized list named `fields`
holding one or more bare identifiers, `fields(a, b, ...)`, in any order —
the constructor renders them in the struct's own declaration order, not the
selection's own writing order (`declaration_order.rs`, Validation below). A
trailing comma is admitted at either level, `#[trace(redact,)]` and
`fields(a,)` alike: `the_one_entry` and `trace_field_names` both parse
through `Punctuated::parse_terminated`, which `syn` itself defines to accept
one (`skip.rs`, Validation below, pins `#[trace(skip,)]`):

```rust,ignore
#[derive(Traceable)]
pub struct Username { name: String, email: String }         // no attribute: records its name

#[derive(Traceable)]
#[trace(redact)]
pub struct Secret(zeroize::Zeroizing<String>);               // any target kind: [redacted]

#[derive(Traceable)]
#[trace(skip)]
pub struct Internal(u64);                                     // any target kind: RECORDED = false

#[derive(Traceable)]
#[trace(fields(name, age))]
pub struct Account { name: String, age: u32 }                 // named-field struct only
```

No attribute named `trace` anywhere on the type carries no override at all:
`NoTraceAttributeCarriesNoRecordOverride`, the arm every one of the 76
existing sites takes today, unchanged.

**`redact` and `skip` apply to any target `derive(Traceable)` admits** — a
named-field struct, a tuple struct, a unit struct, or an enum — because
neither reads a field at all: `redact` overrides the whole `record` to one
literal line, and `skip` overrides no method, only the `RECORDED` const.
`fields(...)` is narrower: it builds a constructor from the target's own
named fields, so a target with none — an enum, a tuple struct, a unit
struct — is refused (`AFieldsSelectionOnAnIneligibleTargetFailsToCompile`).

`fields(...)`'s own constructor carries no noun — README §6.4's own
`creds = { username: "brad", secret: [redacted] }` names the value by the
*caller's* field name, not by `Credentials`'s own `NOUN`, so the braces
alone are what `record` writes: `{ ` before the first written field, `", "`
between fields, ` }` after the last, or `{}` alone where nothing is
written. A selected field whose type's own `RECORDED` is `false` is left
out, key included, because that fact is knowable only to the compiler after
macro expansion, never to `syn`'s tokens at this derive's own expansion
time — the guard is emitted as *code*,
`if <FieldTy as Traceable>::RECORDED { ... }`, not decided while emitting
it. A `wrote: bool` flag local to the generated `record`, not a field's own
position, decides the separator,
because a field's own survival is exactly the fact under runtime doubt.
`selected_field_write` emits this guard through two separate
`quote_spanned!` calls, one per pinned span: the `RECORDED` reference,
`` quote_spanned! { ty.span() => <#ty as ::lid_rs::Traceable>::RECORDED } ``,
spanned on the field's own declared type — the first `E0277`
(`ASelectedFieldThatIsNotTraceableFailsToCompile`) points here; and the
`record` call, `` quote_spanned! { name.span() => ::lid_rs::Traceable::record(&self.#name, f) } ``,
spanned on the field's own identifier — the second `E0277` points here. The
separator is plain `quote!`, not spanned:
`if wrote { write!(f, ", ")?; } else { write!(f, " ")?; }`, read off the
local `wrote` before this field's own name and text are written, and
`wrote = true` set after — `" "` for the first written field's own leading
space inside the opening brace, `", "`
between any two.
`selected_field_write` is asked once per declared field and keeps it only
if `names` contains its identifier, so an unmatched name is never
consulted; `fields(typo)` alone renders `{}` (Deferred 1, below; Not in
this change, below).
The guard reads `<FieldTy as Traceable>::RECORDED`, so it omits every
selected field whose type is not recorded: a type marked `#[trace(skip)]`
itself, and any type carrying such a type as a type parameter at any depth —
`&Internal`, `Box<Internal>`, `Vec<Internal>`, `Option<&Internal>`,
`(u8, Internal)` — because every `Traceable` impl in `vocab` with a type
parameter forwards `RECORDED` as the conjunction of its parameters' own
(`lid-rs/src/vocab/lld.md`, "Amendment 2026-09-26 (recorded forwarding)",
landed `fbdbd91`). The derive emits the one guard and decides none of this.

**The bound is enforced at the call site, not read from `syn`'s tokens.**
Each selected field's own text goes through a fully-qualified call,
`` ::lid_rs::Traceable::record(&self.#name, f) ``, and its own
`RECORDED` through `` <#ty as ::lid_rs::Traceable>::RECORDED `` —
both require the field's declared type to implement `Traceable`, a
fact only the compiler has after macro expansion. A selected field whose
type is not `Traceable` fails with `E0277` at the `RECORDED` reference,
spanned on the field's own declared type, and again at the `record` call,
spanned on the field's own identifier — two compiler errors from the one
unmet bound, not a message this derive writes
(`ASelectedFieldThatIsNotTraceableFailsToCompile`).

**A malformed attribute is judged as a whole, never entry by entry.** Every
other refusal decides one narrow fact — a field or variant carries the
attribute; the type carries a second one; a well-formed `fields(...)` names
an ineligible target — but a *malformed* attribute is not diagnosed by which
of its own parts is wrong. `trace_policy` matches the attribute's own tokens
against the three well-formed shapes exactly and returns one refusal for
everything else, spanned on the attribute, naming the three accepted forms:
`lid-rs: expected #[trace(redact)], #[trace(skip)] or #[trace(fields(a, b))]`.
This is one claim with one message, not a claim per malformed shape: the
span still points at the offending attribute, and the three accepted forms
fit on the one line the message already is (Decisions, below).

Every shape below is malformed, all refused identically: a bare `#[trace]`;
`#[trace = ".."]`; `#[trace()]`; an unknown word (`#[trace(bogus)]`),
`fields` itself used bare among them (`#[trace(fields)]`, no parenthesized
list at all); a list naming an unrecognized shape (`#[trace(redact(x))]`,
`#[trace(skip = 1)]`); two or more entries at the outer level, duplicates
included (`#[trace(redact, redact)]`, `#[trace(redact, fields(a))]`); a
non-identifier inside `fields(...)` (`#[trace(fields(a = 1))]`), one
well-formed name beside it no exception (`#[trace(fields(a, 1))]`); an
empty `fields()`; and a non-parenthesis delimiter at either level
(`#[trace[redact]]`, `#[trace(fields[a])]`). A `syn` parse failure inside
the attribute's own list — `#[trace(1)]`, which `syn`'s own expression
grammar cannot parse as a `Meta` at all — maps to this same one refusal:
`the_one_entry` and `trace_field_names` each discard `syn`'s own parse
error through `.ok()`, never propagate it through `?`, so there is no
second, unclaimed failure path whether `syn`'s own grammar rejects a shape
or this derive's own code does.

**The refusal order, stated once, four steps** (Validation's fixtures below
observe each; Decisions, below, records the rejected per-entry
alternative):

| Order | What is refused | Claim | Spanned on |
|---|---|---|---|
| 1 | A field or an enum variant carries an attribute named `trace` | `ATraceAttributeOnAFieldOrVariantFailsToCompile` | The field or variant |
| 2 | The type carries a second attribute named `trace` | `ASecondTraceAttributeFailsToCompile` | The second attribute |
| 3 | The type's one attribute named `trace` is none of the three accepted forms `#[trace(redact)]` or `#[trace(skip)]` or `#[trace(fields(a, b))]` naming one or more bare identifiers (each parenthesised list in any of the three may end with one trailing comma) | `AMalformedTraceAttributeFailsToCompile` | The attribute |
| 4 | The one attribute is `#[trace(fields(a, b))]` (either parenthesised list may end with one trailing comma) and the type is not a struct with named fields | `AFieldsSelectionOnAnIneligibleTargetFailsToCompile` | The type's own identifier |

Field or variant, first: the gate itself widens to notice an attribute
named `trace` anywhere on the item, and `refuse_field_or_variant_trace_attr`
asks about a field or a variant before anything about the type's own
attribute is read at all. Second, whether the type carries more than one
such attribute — `the_one_trace_attr` refuses a second before either of
them is ever read for shape. Third, whether the one remaining attribute is
one of the three well-formed shapes at all — `trace_policy`. Fourth and
last, once the attribute is exactly the well-formed `fields(...)` form,
whether the target actually has named fields to build a constructor from —
`refuse_ineligible_fields_policy`. Every step excludes every earlier one by
construction: a claim ordered later is reached only once every earlier
step's own condition has already failed to apply.

### Disjointness

Eleven claims, C(11, 2) = 55 pairs. Checked by the refusal order above (a
claim ordered later already excludes every earlier one by construction, so
no ordered pair admits the same input) and, for the six claims after order
4 that all read the same well-formed `#[trace(fields(a, b))]`
attribute, by what each one's trigger says about a different fact.

- "Its one attribute is `#[trace(...)]`" (one of the three accepted forms,
  each parenthesised list of which may end with one trailing comma) is the
  phrase every one of the seven claims from order 4 onward carries — order
  4's own refusal, `AFieldsSelectionOnAnIneligibleTargetFailsToCompile`,
  plus the six positive claims after it — and it is doing two jobs at
  once: "its one attribute" already excludes a second attribute (order 2),
  and naming one of the three accepted forms already excludes a malformed
  one (order 3), for all seven. No separate exclusion clause is needed
  beyond this phrase.
- `ARedactedTypeRecordsTheLiteralTextRedacted` and
  `ASkippedTypeSetsRECORDEDToFalse` are mutually exclusive by the grammar
  itself: the one attribute is `#[trace(redact)]` for one claim and
  `#[trace(skip)]` for the other (either's parenthesised list may end with
  one trailing comma), and an attribute carrying one well-formed shape does
  not also carry a different one.
- `AFieldsSelectionOnAnIneligibleTargetFailsToCompile` (order 4, the type is
  *not* a struct with named fields) and the four fields-selection claims
  below (a struct with named fields) are disjoint by the same fact, read
  oppositely.

**The four claims about a selected field's own state are not four disjoint
shapes of one input** — this is the qualification the Facts table's own
last row promises. `TheSelectionRecordsAConstructorOfItsFields` (at least
one selected field's type has `RECORDED` true) and
`ASelectedFieldWhoseTypeIsNotRecordedIsOmitted` (some selected field's type
has `RECORDED` false) can both be true of the same struct at once: a
selection with a mix of recorded and skip-marked fields satisfies both, one
about the whole constructor and the other about one field of it —
`skipped_field_omitted.rs` is exactly this fixture, and its own harness
citation lists both claims for it. `AllSelectedFieldsOmittedRendersEmptyBraces`
is disjoint from `TheSelectionRecordsAConstructorOfItsFields` on the same
input a mix could satisfy both on: the first needs every selected field's
type to have `RECORDED` false, the second at least one to have it true, and
no field is both. `AllSelectedFieldsOmittedRendersEmptyBraces` holds
jointly with `ASelectedFieldWhoseTypeIsNotRecordedIsOmitted`, though: every
input the first admits — every selected field's type has `RECORDED`
false — meets the second's trigger too, since "every" entails "some" for
any selection with at least one field. `ASelectedFieldThatIsNotTraceableFailsToCompile`
holds jointly with both `TheSelectionRecordsAConstructorOfItsFields` and
`ASelectedFieldWhoseTypeIsNotRecordedIsOmitted`, not disjointly as an
earlier reading of this passage claimed: `TheSelectionRecordsAConstructorOfItsFields`
promises the expansion's own tokens, not that they compile, so a selection
naming a non-`Traceable` field beside a recorded or skip-marked one meets
both triggers at once — `fields(a, b)` with `a: String, b: NotTraceable`
is exactly this input. The expansion still carries the constructor
override, and compilation still fails at the unmet bound.
`ASelectedFieldThatIsNotTraceableFailsToCompile` stays disjoint from
`AllSelectedFieldsOmittedRendersEmptyBraces` alone: that claim's own
trigger presupposes every selected field already meets the `Traceable`
bound (`RECORDED` is defined only through the trait), which a
non-`Traceable` field never does.

`NoTraceAttributeCarriesNoRecordOverride` is disjoint from all ten others by
definition — it is the arm every other claim's own trigger excludes
("carries no attribute named `trace` anywhere").

### Claims

Eleven, cut where the derive can be wrong independently — five fewer than a
per-entry design would need, because a malformed attribute is one claim
regardless of which of its own parts is wrong (Design, above). Every
trigger carries "no type or const parameter" (`noun_target` refuses that
target before this derive's own logic ever runs) and uses "or," never a raw
comma, joining any list of alternatives — a claim's clause is the words up
to the first comma outside backticks (`lid_rs_macros::claim::pattern`,
`TheClauseIsTheWordsUpToTheFirstCommaOutsideBackticks`), and a comma-joined
list inside the clause would truncate it early. The eleven claims:

```rust,ignore
/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and carries no attribute named
/// `trace` anywhere on itself or a field or a variant, the derive's
/// expansion shall carry no override of `Traceable::record` or of
/// `RECORDED`.
#[derive(Spec)]
pub struct NoTraceAttributeCarriesNoRecordOverride;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and a field or an enum variant of
/// it carries an attribute named `trace`, compilation shall fail with one
/// error spanned on that field or variant.
#[derive(Spec)]
pub struct ATraceAttributeOnAFieldOrVariantFailsToCompile;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and it carries a second attribute
/// named `trace`, compilation shall fail with one error spanned on the
/// second attribute.
#[derive(Spec)]
pub struct ASecondTraceAttributeFailsToCompile;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and it carries exactly one attribute
/// named `trace` that is none of the three accepted forms `#[trace(redact)]`
/// or `#[trace(skip)]` or `#[trace(fields(a, b))]` naming one or more bare
/// identifiers (each parenthesised list in any of the three may end with
/// one trailing comma), compilation shall fail with one error spanned on
/// the attribute, whose message names the three accepted forms.
#[derive(Spec)]
pub struct AMalformedTraceAttributeFailsToCompile;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and it carries exactly one attribute
/// named `trace` that is `#[trace(fields(a, b))]` (either parenthesised
/// list may end with one trailing comma) naming one or more bare
/// identifiers and the type is not a struct with named fields,
/// compilation shall fail with one error spanned on the type's identifier,
/// whose message names the type.
#[derive(Spec)]
pub struct AFieldsSelectionOnAnIneligibleTargetFailsToCompile;

/// When a struct with named fields carrying no type or const parameter
/// derives [`Traceable`](derive@crate::Traceable) and no field or variant of
/// it carries an attribute named `trace` and its one attribute named `trace`
/// is `#[trace(fields(a, b))]` (either parenthesised list may end with one
/// trailing comma) naming at least one field whose type implements
/// `Traceable` and whose type's own `RECORDED` is `true`, the derive's
/// expansion shall carry an override of `Traceable::record` that writes,
/// in the struct's own declaration order and nothing of a field the
/// selection does not name, `{ ` before the first such field, `", "` between
/// any two such fields, each as its name followed by `: ` followed by its
/// own recorded text, and ` }` after the last.
#[derive(Spec)]
pub struct TheSelectionRecordsAConstructorOfItsFields;

/// When a struct with named fields carrying no type or const parameter
/// derives [`Traceable`](derive@crate::Traceable) and no field or variant of
/// it carries an attribute named `trace` and its one attribute named `trace`
/// is `#[trace(fields(a, b))]` (either parenthesised list may end with one
/// trailing comma) naming a field whose type implements `Traceable` and
/// whose type's own `RECORDED` is `false`, the constructor
/// [`TheSelectionRecordsAConstructorOfItsFields`] describes shall carry no
/// key and no value for that field.
#[derive(Spec)]
pub struct ASelectedFieldWhoseTypeIsNotRecordedIsOmitted;

/// When a struct with named fields carrying no type or const parameter
/// derives [`Traceable`](derive@crate::Traceable) and no field or variant of
/// it carries an attribute named `trace` and its one attribute named `trace`
/// is `#[trace(fields(a, b))]` (either parenthesised list may end with one
/// trailing comma) naming only fields whose types' own `RECORDED` is
/// `false`, the constructor
/// [`TheSelectionRecordsAConstructorOfItsFields`] describes shall carry no
/// field at all, written as the two braces alone, `{}`, with no space
/// between them.
#[derive(Spec)]
pub struct AllSelectedFieldsOmittedRendersEmptyBraces;

/// When a struct with named fields carrying no type or const parameter
/// derives [`Traceable`](derive@crate::Traceable) and no field or variant of
/// it carries an attribute named `trace` and its one attribute named `trace`
/// is `#[trace(fields(a, b))]` (either parenthesised list may end with one
/// trailing comma) naming a field whose type does not implement
/// `Traceable`, compilation shall fail, one error
/// spanned on that field's declared type and one on that field's
/// identifier.
#[derive(Spec)]
pub struct ASelectedFieldThatIsNotTraceableFailsToCompile;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and its one attribute named `trace` is
/// `#[trace(redact)]` (its parenthesised list may end with one trailing
/// comma), the derive's expansion shall carry an override of
/// `Traceable::record` that writes the literal text `[redacted]` and
/// nothing of the value.
#[derive(Spec)]
pub struct ARedactedTypeRecordsTheLiteralTextRedacted;

/// When a struct or an enum carrying no type or const parameter derives
/// [`Traceable`](derive@crate::Traceable) and no field or variant of it
/// carries an attribute named `trace` and its one attribute named `trace` is
/// `#[trace(skip)]` (its parenthesised list may end with one trailing
/// comma), the derive's expansion shall carry an override setting
/// `RECORDED` to `false`, and no override of `record`.
#[derive(Spec)]
pub struct ASkippedTypeSetsRECORDEDToFalse;
```

**Kept by**, once Phase 3 lands: sixteen `noun_edge!` invocations across
the eleven claims, plus one more for the base claim
`TheDeriveImplementsTraceableTheSealAndNoun` — seventeen lines in total —
landing beside the base step's own three and the subjects amendment's own
ten in `lid-rs/src/lib.rs`'s existing block. `trace_record_override` keeps
`NoTraceAttributeCarriesNoRecordOverride` (its own guard);
`refuse_field_or_variant_trace_attr` keeps
`ATraceAttributeOnAFieldOrVariantFailsToCompile`; `the_one_trace_attr` keeps
`ASecondTraceAttributeFailsToCompile`; `trace_policy` keeps
`AMalformedTraceAttributeFailsToCompile`, the leaf Design names for exactly
this refusal; `refuse_ineligible_fields_policy` keeps
`AFieldsSelectionOnAnIneligibleTargetFailsToCompile`. Following the
`subject_emission` precedent (base document above, "Kept by"), the
dispatcher that routes to a claim's own leaf keeps that claim too, beside
the leaf itself: `policy_record_override` keeps
`ARedactedTypeRecordsTheLiteralTextRedacted`, `ASkippedTypeSetsRECORDEDToFalse`,
and `TheSelectionRecordsAConstructorOfItsFields` — its own `Redact`, `Skip`
and `Fields` arms in order — beside `redact_record_override` and
`skip_record_override`, which keep the first two respectively; and
`derive_traceable` keeps `TheDeriveImplementsTraceableTheSealAndNoun`
beside `noun_impls` (base document above), since `derive_traceable`'s own
`Err` arm is what decides that the three impls still land, refusal or not
(Decisions, below, "adopt option (b)"). `derive_traceable`'s own two arms
are themselves claimed, not merely routed: the `Ok` arm, by whichever
policy claim its own `record` override answers to
(`ARedactedTypeRecordsTheLiteralTextRedacted`,
`ASkippedTypeSetsRECORDEDToFalse`,
`TheSelectionRecordsAConstructorOfItsFields` and its own field claims —
`ASelectedFieldWhoseTypeIsNotRecordedIsOmitted`,
`AllSelectedFieldsOmittedRendersEmptyBraces` — or
`NoTraceAttributeCarriesNoRecordOverride` for an empty override); the `Err` arm, by
`TheDeriveImplementsTraceableTheSealAndNoun` together with the four
refusal claims `trace_record_override`'s own call chain can return
(`ATraceAttributeOnAFieldOrVariantFailsToCompile`,
`ASecondTraceAttributeFailsToCompile`,
`AMalformedTraceAttributeFailsToCompile`,
`AFieldsSelectionOnAnIneligibleTargetFailsToCompile`).
`TheSelectionRecordsAConstructorOfItsFields`
has three keepers below `policy_record_override` too:
`fields_record_override` (its own composition) and, since the constructor's
own frame — `{ `, `", "`, ` }` — is `record_body`'s and every selected
field's own text is `selected_field_write`'s, both of those keep it as
well. `selected_field_write` also keeps
`ASelectedFieldWhoseTypeIsNotRecordedIsOmitted` and
`ASelectedFieldThatIsNotTraceableFailsToCompile` — the runtime guard and
the compile-time bound both live in the tokens this one function emits;
`record_body` also keeps `AllSelectedFieldsOmittedRendersEmptyBraces` (its
own closing-brace arm). These seventeen lines land inside Phase 3's own
commit, the same "never later" rule the base step's own three and the
subjects amendment's own ten are held to (What lands by hand, above; the
subjects amendment's own "Kept by," above) — `src/lib.rs` is admitted at
Phases 3 and 4 in the companion seat's own row
(`cargo-lid-rs/src/phase/policy.rs:602`) and in neither Phase 5 nor 7.

Every clause carries exactly one link, `` [`Traceable`](derive@crate::Traceable) ``,
placed first — a second mention of `Traceable` or `RECORDED` inside the same
clause is written in plain backticks, never linked, because a claim's
subject is the first *unmarked* link in its clause: a stray second link
there binds on `Noun` by the subject assertion and fails,
`expected a type, found a trait`, `E0782`, since the unmarked second link
resolves to the trait `Traceable` itself, not a type. Unlinking it, not
marking it `trait@`, matches
`lid-rs/src/vocab/spec.rs`'s own established convention ("every trigger
names a Rust item by intra-doc link, placed first in its clause").

All eleven verified together, in the spike: pasted into a copy of
`lid-rs/src/noun_assertion/spec.rs` beside the existing eight,
`cargo check -q -p lid-rs --all-targets` exits `0`; the registry dump
(`LID_DUMP=1 cargo test -q -p lid-rs --lib intent_graph::registry_dump_for_tooling -- --nocapture`)
shows every one resolving `actor=crate::Traceable`, empty subject, the same
shape the existing eight already carry.

### The design block

Exact text for every item real from Phase 3 (the Facts table's own eight,
plus the type declaration below); a signature and a body or a call list for
every other new item — every leaf's own body is
`let _ = (params…); todo!("<function name>")` until Phase 6, so every
parameter stays named rather than unused, and is written out here because
Design has already settled what each one does. Every private function,
private type, and private type's own variant also carries a `///` doc
comment once real — clippy's own `missing_docs_in_private_items`
(`Cargo.toml:42`), denied under `-D warnings`. A function's is omitted
below for brevity, the same convention "Amendment 2026-09-25 (subjects)"'s
own design block already follows; `TracePolicy`'s and its three variants'
are given below, since it needs no skeleton at all (Facts, below) and so
carries only its one, final form:

```rust,ignore
// ---- Real from Phase 3 -----------------------------------------------------

pub(crate) fn derive_traceable(input: TokenStream) -> syn::Result<TokenStream> {
    let item: DeriveInput = syn::parse2(input)?;
    noun_target(&item)?;
    let impls = match trace_record_override(&item) {
        Ok(record) => noun_impls(&item, record),
        Err(error) => {
            let mut impls = noun_impls(&item, TokenStream::new());
            impls.extend(error.to_compile_error());
            impls
        }
    };
    Ok(impls)
}

/// The one type-level attribute named `trace`, in the one of its three
/// well-formed shapes it named.
enum TracePolicy {
    /// `#[trace(redact)]`.
    Redact,
    /// `#[trace(skip)]`.
    Skip,
    /// `#[trace(fields(a, b))]`, the named fields it selects.
    Fields(Vec<syn::Ident>),
}

fn is_trace_attr(attr: &syn::Attribute) -> bool {
    attr.path().is_ident("trace")
}

fn any_trace_attr(item: &DeriveInput) -> bool {
    item.attrs.iter().any(is_trace_attr) || field_or_variant_trace_span(&item.data).is_some()
}

fn field_or_variant_trace_span(data: &Data) -> Option<Span> {
    match data {
        Data::Struct(s) => struct_field_trace_span(s),
        Data::Enum(e) => enum_variant_trace_span(e),
        Data::Union(_) => union_has_no_trace_span(),
    }
}

fn struct_field_trace_span(s: &syn::DataStruct) -> Option<Span> {
    s.fields.iter().find_map(field_trace_span)
}

fn enum_variant_trace_span(e: &syn::DataEnum) -> Option<Span> {
    e.variants.iter().find_map(variant_trace_span)
}

fn field_trace_span(field: &Field) -> Option<Span> {
    field.attrs.iter().any(is_trace_attr).then(|| field.span())
}

fn variant_trace_span(variant: &Variant) -> Option<Span> {
    if variant.attrs.iter().any(is_trace_attr) {
        return Some(variant.span());
    }
    variant.fields.iter().find_map(field_trace_span)
}

fn trace_record_override(item: &DeriveInput) -> syn::Result<TokenStream> {
    if !any_trace_attr(item) {
        return Ok(TokenStream::new());
    }
    refuse_field_or_variant_trace_attr(item)?;
    let policy = type_level_policy(item)?;
    Ok(policy_record_override(item, &policy))
}

// ---- todo!()'d until Phase 6 ------------------------------------------------

fn union_has_no_trace_span() -> Option<Span> { todo!("union_has_no_trace_span") }

fn refuse_field_or_variant_trace_attr(item: &DeriveInput) -> syn::Result<()> {
    let _ = (item,);
    todo!("refuse_field_or_variant_trace_attr")
}
// Calls field_or_variant_trace_span; on Some(span), a refusal naming the
// rule, spanned on it; on None, Ok(()).

fn type_level_policy(item: &DeriveInput) -> syn::Result<TracePolicy> {
    let _ = (item,);
    todo!("type_level_policy")
}
// the_one_trace_attr(item)?, then trace_policy(attr)?, then
// refuse_ineligible_fields_policy(item, &policy)?, then Ok(policy).

fn the_one_trace_attr(item: &DeriveInput) -> syn::Result<&syn::Attribute> {
    let _ = (item,);
    todo!("the_one_trace_attr")
}
// A filter over item.attrs matching is_trace_attr; the first via .expect(...)
// — any_trace_attr and refuse_field_or_variant_trace_attr together already
// guarantee one exists on the type itself; a second, if any, refused through
// second_trace_attribute(second) before the first is ever returned.

fn second_trace_attribute(second: &syn::Attribute) -> syn::Error {
    let _ = (second,);
    todo!("second_trace_attribute")
}

fn trace_policy(attr: &syn::Attribute) -> syn::Result<TracePolicy> {
    let _ = (attr,);
    todo!("trace_policy")
}
// A two-arm match on well_formed_policy(attr): Some(policy) => Ok(policy);
// None => Err(malformed_trace_attribute(attr)). Never propagates a syn parse
// failure through `?` — every one already folds into well_formed_policy's
// own None.

fn malformed_trace_attribute(attr: &syn::Attribute) -> syn::Error {
    let _ = (attr,);
    todo!("malformed_trace_attribute")
}
// One error spanned on attr, this exact message, used nowhere else in a
// different wording:
//   lid-rs: expected #[trace(redact)], #[trace(skip)] or #[trace(fields(a, b))]

fn well_formed_policy(attr: &syn::Attribute) -> Option<TracePolicy> {
    let _ = (attr,);
    todo!("well_formed_policy")
}
// paren_delimited(&attr.meta)?, then the_one_entry(list)?, then
// entry_policy(entry).

fn paren_delimited(meta: &syn::Meta) -> Option<&syn::MetaList> {
    let _ = (meta,);
    todo!("paren_delimited")
}
// A Meta::List whose own is_paren_delimited(list) is true: Some(list). A
// Meta::List it is false for, delimited by brackets or braces, a bare
// Meta::Path, or a Meta::NameValue: no_paren_list().

fn is_paren_delimited(list: &syn::MetaList) -> bool {
    let _ = (list,);
    todo!("is_paren_delimited")
}
// Whether list's own delimiter is MacroDelimiter::Paren, named rather than
// an inline matches!, so paren_delimited's own guard reads from a call F3
// can see — the same reasoning is_paren_fields_list already carries for its
// own delimiter check, and reused there directly (Facts, above).

fn no_paren_list<'a>() -> Option<&'a syn::MetaList> { todo!("no_paren_list") }

fn the_one_entry(list: &syn::MetaList) -> Option<syn::Meta> {
    let _ = (list,);
    todo!("the_one_entry")
}
// list's own inner tokens, parsed as a comma-separated
// Punctuated<Meta, Token![,]>, via .parse_args_with(...).ok(); None for a
// parse failure, an empty list, or more than one entry; the one entry
// otherwise.

fn entry_policy(entry: syn::Meta) -> Option<TracePolicy> {
    let _ = (entry,);
    todo!("entry_policy")
}
// Meta::Path(path): bare_word_policy(&path). Meta::List(list) where
// is_paren_fields_list(&list): fields_policy(&list). Any other Meta::List,
// or a Meta::NameValue: no_recognized_policy().

fn is_paren_fields_list(list: &syn::MetaList) -> bool {
    let _ = (list,);
    todo!("is_paren_fields_list")
}
// list.path.is_ident("fields") && is_paren_delimited(list) — false for a
// bracket or brace delimiter (`fields[a]`, `fields{a}`), which
// entry_policy's own guard then routes to no_recognized_policy(), the same
// malformed refusal a bracket-delimited outer attribute already reaches
// through paren_delimited.

fn bare_word_policy(path: &syn::Path) -> Option<TracePolicy> {
    let _ = (path,);
    todo!("bare_word_policy")
}
// is_redact(path): Some(Redact). is_skip(path): Some(Skip). Neither:
// no_recognized_policy().

fn is_redact(path: &syn::Path) -> bool {
    let _ = (path,);
    todo!("is_redact")
}
// path.is_ident("redact"), named rather than inlined in the match scrutinee
// tuple below, for the same reason as is_paren_delimited: a literal
// argument to is_ident, buried inside a tuple expression, is invisible to
// F3 — this leaf is what a mutant of the real decision must go
// through.

fn is_skip(path: &syn::Path) -> bool {
    let _ = (path,);
    todo!("is_skip")
}
// path.is_ident("skip"), the same reasoning as is_redact.

fn no_recognized_policy() -> Option<TracePolicy> { todo!("no_recognized_policy") }

fn fields_policy(list: &syn::MetaList) -> Option<TracePolicy> {
    let _ = (list,);
    todo!("fields_policy")
}
// trace_field_names(list)?, then Some(Fields(names)) if names is non-empty,
// else None.

fn trace_field_names(list: &syn::MetaList) -> Option<Vec<syn::Ident>> {
    let _ = (list,);
    todo!("trace_field_names")
}
// list's own inner tokens, parsed as a comma-separated
// Punctuated<Expr, Token![,]>, each through one_field_name, collected into
// one Option<Vec<_>>.

fn one_field_name(expr: &syn::Expr) -> Option<syn::Ident> {
    let _ = (expr,);
    todo!("one_field_name")
}
// Expr::Path with a single-segment path: Some(that ident). Anything else,
// Expr::Assign (`a = 1`) included: None.

fn refuse_ineligible_fields_policy(item: &DeriveInput, policy: &TracePolicy) -> syn::Result<()> {
    let _ = (item, policy);
    todo!("refuse_ineligible_fields_policy")
}
// Fields(_) where the type is not a named-field struct:
// Err(trace_target_refusal(item)). Anything else: Ok(()).

fn is_named_struct(item: &DeriveInput) -> bool {
    let _ = (item,);
    todo!("is_named_struct")
}

fn trace_target_refusal(item: &DeriveInput) -> syn::Error {
    let _ = (item,);
    todo!("trace_target_refusal")
}
// One error spanned on item.ident, this exact message, `{}` the target's own
// identifier, used nowhere else in a different wording:
//   lid-rs: #[trace(fields(...))] applies to a struct with named fields; `{}` is not one

fn policy_record_override(item: &DeriveInput, policy: &TracePolicy) -> TokenStream {
    let _ = (item, policy);
    todo!("policy_record_override")
}
// Redact: redact_record_override(). Skip: skip_record_override().
// Fields(names): fields_record_override(item, names).

fn redact_record_override() -> TokenStream { todo!("redact_record_override") }
fn skip_record_override() -> TokenStream { todo!("skip_record_override") }

fn fields_record_override(item: &DeriveInput, names: &[syn::Ident]) -> TokenStream {
    let _ = (item, names);
    todo!("fields_record_override")
}
// named_struct_fields(item), then record_body(fields, names), spliced into
// a `record` fn. Infallible: refuse_ineligible_fields_policy already
// refused every ineligible target before this runs.

fn named_struct_fields(item: &DeriveInput) -> &Punctuated<Field, Token![,]> {
    let _ = (item,);
    todo!("named_struct_fields")
}
// Data::Struct with Fields::Named: the named fields, via two let-else
// .expect()-shaped panics naming the precondition
// refuse_ineligible_fields_policy already established — never reached by
// any admitted policy.

fn record_body(fields: &Punctuated<Field, Token![,]>, names: &[syn::Ident]) -> TokenStream {
    let _ = (fields, names);
    todo!("record_body")
}
// One selected_field_write per field, filtered to Some, spliced between
// the opening brace, a `wrote: bool` local, and the trailing-space-if-wrote
// closing brace.

fn selected_field_write(field: &Field, names: &[syn::Ident]) -> Option<TokenStream> {
    let _ = (field, names);
    todo!("selected_field_write")
}
// Not one of names: None. Selected: a runtime `if <Ty as Traceable>::RECORDED`
// block writing the separator, the name, and the recorded call, setting
// wrote = true.
```

`derive_traceable`'s own body changes with this amendment, to the exact text
the design block above now gives: its one decision becomes a `match` on
`trace_record_override(&item)`'s own `Result`, the `Ok` arm
`noun_impls(&item, record)`, the `Err` arm's own three statements
(`noun_impls(&item, TokenStream::new())`, `impls.extend(error.to_compile_error())`,
tail `impls`) — still the three impls, plus the refusal beside them, never
instead of them (Decisions, below, "adopt option (b)"). This keeps the
landed claim `TheDeriveImplementsTraceableTheSealAndNoun` true exactly as
worded: every admitted target still gets all three impls, whether or not
its trace attribute was refused. The `Ok` arm is claimed by whichever
policy claim its own `record` override answers to
(`ARedactedTypeRecordsTheLiteralTextRedacted`,
`ASkippedTypeSetsRECORDEDToFalse`,
`TheSelectionRecordsAConstructorOfItsFields` and its own field claims, or
`NoTraceAttributeCarriesNoRecordOverride` for an empty override); the `Err`
arm is claimed by `TheDeriveImplementsTraceableTheSealAndNoun` (the three
impls, still emitted) together with whichever refusal claim named the
error (`ATraceAttributeOnAFieldOrVariantFailsToCompile`,
`ASecondTraceAttributeFailsToCompile`,
`AMalformedTraceAttributeFailsToCompile`, or
`AFieldsSelectionOnAnIneligibleTargetFailsToCompile`).

This supersedes base Decisions row 366, "Both `derive_traceable` and the
crate's `#[proc_macro_derive(Traceable)]` entry are written to verifiably
classify as flow," for `derive_traceable` alone: measured with
`lid_rs_shape::classify` in the spike, it now classifies as a leaf (Shape
classification, below). The crate's own `#[proc_macro_derive(Traceable)]`
entry in `lid-rs-macros/src/lib.rs` — the thin wrapper that calls into
`noun_assertion::derive_traceable` — is untouched by this amendment and
stays flow exactly as base row 366 describes.

`refuse_field_or_variant_trace_attr`'s own `Err` arm against
`the_one_trace_attr`'s own `.expect(...)`: both are true at once, not in
conflict. `the_one_trace_attr` panics only if called with zero attributes
named `trace` on the type — a precondition `trace_record_override`'s own
gate (`any_trace_attr`) and `refuse_field_or_variant_trace_attr`'s own
refusal together already guarantee holds by the time `type_level_policy`
calls it, never re-checked inside the function itself. The `.expect(...)`
message states exactly that precondition, so a reader of the leaf alone
does not have to re-derive it from the caller. `named_struct_fields`'s own
two panics are the same shape, for the same reason, one call further down.

`noun_impls`'s own signature gains a second parameter, `#record` spliced
inside the `impl Traceable` block the base document's own version emits:

```rust,ignore
fn noun_impls(item: &DeriveInput, record: TokenStream) -> TokenStream {
    let ident = &item.ident;
    let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();
    quote! {
        impl #impl_generics ::lid_rs::Traceable for #ident #ty_generics #where_clause {
            const NOUN: &'static str = stringify!(#ident);
            #record
        }
        impl #impl_generics ::lid_rs::__private::Declared for #ident #ty_generics #where_clause {}
        impl #impl_generics ::lid_rs::Noun for #ident #ty_generics #where_clause {}
    }
}
```

— superseding the base Shape section's own `noun_impls` signature and the
base document's own `derive_traceable` row (base Shape, above, around the
derive's own Facts and Behaviour), both written for step (a) alone, before
this amendment existed.

`is_paren_fields_list` needs no claim of its own: it is the mechanism
realizing one of `AMalformedTraceAttributeFailsToCompile`'s own already-named
malformed shapes, a bracket or brace delimiter on the inner list
(`#[trace(fields[a])]`, Design above) — the same relationship
`paren_delimited` already has to the outer attribute's own delimiter, one
layer further in.

### Validation

A fourth trybuild directory beside `noun_assertion`'s existing three,
`lid-rs/tests/ui/noun_assertion/trace/{pass,fail}/`, and one `#[test]`
citing all eleven claims, plus the base claim
`TheDeriveImplementsTraceableTheSealAndNoun` (option (b)'s own observer,
below):

```rust,ignore
#[test]
#[validates(
    spec::NoTraceAttributeCarriesNoRecordOverride,
    spec::ATraceAttributeOnAFieldOrVariantFailsToCompile,
    spec::ASecondTraceAttributeFailsToCompile,
    spec::AMalformedTraceAttributeFailsToCompile,
    spec::AFieldsSelectionOnAnIneligibleTargetFailsToCompile,
    spec::TheSelectionRecordsAConstructorOfItsFields,
    spec::ASelectedFieldWhoseTypeIsNotRecordedIsOmitted,
    spec::AllSelectedFieldsOmittedRendersEmptyBraces,
    spec::ASelectedFieldThatIsNotTraceableFailsToCompile,
    spec::ARedactedTypeRecordsTheLiteralTextRedacted,
    spec::ASkippedTypeSetsRECORDEDToFalse,
    spec::TheDeriveImplementsTraceableTheSealAndNoun,
)]
fn the_selection_records_a_constructor_of_its_fields() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/noun_assertion/trace/pass/*.rs");
    t.compile_fail("tests/ui/noun_assertion/trace/fail/*.rs");
}
```

One harness over both globs, for the reason the module gives its third
harness: `NoTraceAttributeCarriesNoRecordOverride` is an absence, and
`default.rs` passes from Phase 3 onward because no `todo!()` is reachable
without an attribute named `trace`, so that claim can be red only through a
harness it shares with the fail fixtures. Trybuild still reports each
fixture's own outcome.

Seven pass fixtures, one per positive fact, each asserting the exact
recorded text — never a substring or a non-empty check, since check 12's
own mutant for every one of these bodies is a whole-body replacement that
prints nothing, which a non-empty check would not catch:

| Fixture | Asserts |
|---|---|
| `default.rs` | No attribute: `recorded` equals the type's own name, and `RECORDED` is `true` |
| `redact.rs` | `#[trace(redact)]` on a tuple struct (README §3.6's own shape) and on an enum, each asserted in `main`: `[redacted]` for both, since the claim and Design cover any target `derive(Traceable)` admits |
| `skip.rs` | `#[trace(skip,)]`, a trailing comma at the outer level, on a tuple struct and on an enum, each asserted in `main`: `RECORDED` is `false` for both, `recorded` still equals each type's own name |
| `fields.rs` | `#[trace(fields(name, age,))]`, a trailing comma inside `fields(...)`, on a struct declaring a third field, `note`, that the selection does not name: `{ name: "brad", age: 40 }`, `note` carrying no key and no value at all |
| `declaration_order.rs` | The selection names `name` before `age`; the struct declares `age` before `name`; the render follows the struct |
| `skipped_field_omitted.rs` | The first and last selected fields' types are `#[trace(skip)]`-marked: both are absent, and the surviving middle field carries no leading separator and no trailing one either |
| `all_selected_fields_omitted.rs` | Every selected field's type is `#[trace(skip)]`-marked: `{}` |

`default.rs` asserting `RECORDED` as well as the recorded name is what tells
`NoTraceAttributeCarriesNoRecordOverride` — no override of either — from a
fixture that only left `record` unoverridden. `NoTraceAttributeCarriesNoRecordOverride`
is also guarded structurally, by all 76 pre-existing sites carrying no
attribute named `trace` at all: a mutant that flipped `trace_record_override`'s
own guard to build a policy regardless panics `the_one_trace_attr`'s own
`.expect(...)` at macro-expansion time on every one of them — caught here,
under this measurement's own `-p lid-rs --lib` scope (Check 12, above),
because building `lid-rs`'s own 54 real derive sites already exercises it;
under the gate's own `--test-workspace true`, the identical panic reaches
`cargo-lid-rs`'s, `lid-rs-pipeline`'s, and `lid-rs-shape`'s own sites too, a
build failure check 12 counts as unviable there instead (Check 12, above) —
refused before any fixture is asked, either way.

Each fail fixture's own `//!` states the expected `line:col` of its own
error, and the error count where it is two — `selected_field_not_traceable.rs`'s
own two `E0277`s, the second on `b`; `second_trace_attribute.rs`'s own error
on the second attribute's own line; `field_level_wins_over_second_attribute.rs`'s
own error on the field, never the attribute. Hand commit D (Per-phase
sequence, below) reads the pin this way too: it checks every generated
`.stderr` against its fixture's own stated span, as well as the message the
claim promises; a `.stderr` reading "proc-macro derive panicked" is always a
defect there, never a pin, whatever fixture it comes from.

Twenty-three fail fixtures, each pinned whole with a `.stderr`, one per row
of the refusal table above plus the compiler's own two-error case, three
that observe the order between two rules on one input, and three that each
probe a malformed shape Design (above) already names but no earlier fixture
reached:

- `field_level_trace.rs`, `variant_level_trace.rs`, `variant_field_level_trace.rs` —
  the three dimensions of `ATraceAttributeOnAFieldOrVariantFailsToCompile`:
  a struct's own field, an enum variant itself, and a named field of one
  variant, proving `variant_trace_span` scans a variant's own fields and
  not only the variant's own attributes:
  ```text
  error: lid-rs: #[trace(...)] applies to a type, not to its field or variant
  ```
- `second_trace_attribute.rs` — `ASecondTraceAttributeFailsToCompile`:
  ```text
  error: lid-rs: a type carries at most one attribute named `trace`
  ```
- `unknown_word.rs`, `duplicate_entries.rs`, `empty_fields.rs`,
  `non_identifier_in_fields.rs`, `conflicting_entries.rs`, `bare_trace.rs`,
  `name_value_trace.rs`, `non_paren_delimiter.rs`, `unparseable_entry.rs`,
  `fields_bracket.rs`, `redact_with_list.rs`, `skip_name_value.rs` — twelve
  distinct malformed shapes, all one claim,
  `AMalformedTraceAttributeFailsToCompile`: an unknown word (`bogus`); the
  same entry twice (`redact, redact`); an empty `fields()`; a non-identifier
  entry beside a well-formed one inside `fields(...)`, no exception for the
  one that parses (`a, 1`); two recognized entries at once (`redact,
  fields(a)`); a bare `#[trace]`; a name-value `#[trace = 1]`; a bracket
  delimiter at the attribute's own outer level (`#[trace[redact]]`); a list
  `syn` itself cannot parse as a `Meta` (`#[trace(1)]`), which
  `the_one_entry`'s own `.ok()` folds into the same `None` every other
  malformed shape reaches — no second, unclaimed failure path; a bracket
  delimiter inside `fields(...)` itself, the one recognized name at the
  wrong level (`#[trace(fields[a])]`); a recognized bare word carrying a
  parenthesized list of its own, never bare (`#[trace(redact(x))]`); and a
  recognized bare word carrying a value, never bare (`#[trace(skip = 1)]`).
  Each of the last three targets a struct with named fields, so a wrong
  body's own acceptance compiles outright rather than merely missing its
  pin:
  ```text
  error: lid-rs: expected #[trace(redact)], #[trace(skip)] or #[trace(fields(a, b))]
  ```
- `fields_on_enum.rs`, `fields_on_tuple_struct.rs`, `fields_on_unit_struct.rs` —
  the three dimensions of `AFieldsSelectionOnAnIneligibleTargetFailsToCompile`:
  ```text
  error: lid-rs: #[trace(fields(...))] applies to a struct with named fields; `Level` is not one
  ```
- `field_level_wins_over_second_attribute.rs`,
  `second_attribute_wins_over_malformed.rs`,
  `malformed_wins_over_ineligible.rs` — the refusal order's own three
  boundaries, each an input two rules could both name, resolved by which
  one is checked first: a field carries `#[trace(...)]` and the type
  carries a second attribute too (order 1 wins, the same message
  `field_level_trace.rs` pins); a malformed first attribute and a
  well-formed second (order 2 wins, the same message
  `second_trace_attribute.rs` pins); and `#[trace(fields())]` — malformed,
  an empty selection — on an enum, which would also be an ineligible target
  for a well-formed `fields(...)` (order 3 wins, the same message the nine
  malformed fixtures pin)
- `selected_field_not_traceable.rs` — `ASelectedFieldThatIsNotTraceableFailsToCompile`,
  the compiler's own two `E0277`s, one spanned on the field's declared type
  and one on its identifier:
  ```text
  error[E0277]: the trait bound `NotTraceable: Traceable` is not satisfied
  ```
  Sorted, not build-order-sensitive: rustc's own "the following other types
  implement trait" hint lists the first eight `Traceable` implementors by
  name, alphabetically, followed by `and $N others` — the identical shape
  `non_noun_type.stderr` and `non_noun_variant.stderr` already pin for
  `Noun` (`lid-rs/tests/ui/noun_assertion/subject/fail/`) — verified against
  the real, whole-workspace build
  (`cargo test -q -p lid-rs --lib noun_assertion` exits `0` with this pin
  unchanged). The cascade cost is
  the same those two already carry: a new `Traceable`-deriving type whose
  name sorts alphabetically ahead of the eighth name currently shown
  displaces one of the eight and invalidates this pin, needing a
  `TRYBUILD=overwrite` regeneration.

Every fail fixture except `selected_field_not_traceable.rs` ends `fn main`
by requiring the refused type on `::lid_rs::Noun`
(`fn noun<T: ::lid_rs::Noun>() {}` … `noun::<T>();`). The pin's single
error is what observes that the `Err` arm still emits the three impls; a
derive emitting the refusal alone adds an `E0277` the pin does not hold.
`selected_field_not_traceable.rs` needs no such observer: its own two
`E0277`s already come from the field's declared type failing the bound
`selected_field_write` emits, not from a missing `Noun` impl on the
selecting type itself, which the derive's refusal path never touches.

The spike's own run verified the original twenty-seven fixtures, plus the
existing three harnesses, together: `cargo test -q -p lid-rs --lib
noun_assertion` exits `0`, `4 passed; 0 failed`. The three this amendment
adds — `fields_bracket.rs`, `redact_with_list.rs`, `skip_name_value.rs` —
were not part of that run; Phase 5's redo adds them and re-verifies all
thirty together, the harness still reporting `4 passed; 0 failed`.

### The red set

All eleven claims are new. Six are observed at run time: five through
`recorded`'s return string, and `ASkippedTypeSetsRECORDEDToFalse` through
the const `RECORDED`. The other five —
`ATraceAttributeOnAFieldOrVariantFailsToCompile`,
`ASecondTraceAttributeFailsToCompile`,
`AMalformedTraceAttributeFailsToCompile`,
`AFieldsSelectionOnAnIneligibleTargetFailsToCompile`, and
`ASelectedFieldThatIsNotTraceableFailsToCompile` — are compile-fail claims:
nothing at runtime ever asks `recorded` at all, because the fixture never
compiles. An ordinary `todo!()` leaf still reddens every one of the eleven
— with the eight-function safety boundary the Facts table states, measured, not
assumed: `is_trace_attr`, `any_trace_attr`, `field_or_variant_trace_span`,
`struct_field_trace_span`, `enum_variant_trace_span`, `field_trace_span`,
`variant_trace_span`, and `trace_record_override` itself are written for
real at Phase 3, never `todo!()`'d; every other new function — thirty-one
of them — is `todo!()`'d, named-parameter form, including
`union_has_no_trace_span`, which is reachable by no existing site (Facts,
above) despite sitting inside the same dispatch as the eight that are. The
design block, above, gives the skeleton's own exact text. `TracePolicy`,
the enum, needs no skeleton at all: a type declaration, not a body.

Between Phase 3 and Phase 6, `cargo check --all-targets` passes with no
panic, and warns `dead_code` on whichever of the `todo!()`'d items Phase 4
has not yet reached from any real caller — the same expected shape the base
document's own "Phase 3 reset leaves dead code until Phase 7" reasoning
describes for an unrelated case.

Phase 5's one new validator goes red the same way for all twenty-nine
non-`default.rs` fixtures at once, not through each one's own distinct
leaf: every one carries an attribute named `trace` somewhere, so
`any_trace_attr` is `true` for all of them and every one reaches
`refuse_field_or_variant_trace_attr` first — still `todo!()`'d — before any
fixture-specific behaviour is ever asked. `default.rs` alone takes the
`any_trace_attr` false arm and needs no leaf at all, so it is green from
Phase 3 onward. Mutation testing (Check 12, below), not this phase, is what
proves each leaf's own body once Phase 6 replaces it.

### Shape classification of the new items

`noun_assertion` is `deny`-level with a Findings count of `0`
(`lid-rs-macros/docs/intent/shape.md`), private items included. Measured in
the spike, against the real, Phase-7-quality bodies, two ways:
`cargo run -q -p cargo-lid-rs -- shape` over the whole workspace reports no
`noun_assertion` finding and leaves both `lid-rs-macros/docs/intent/shape.md`
and `lid-rs/docs/intent/shape.md` diffing empty against the committed ones;
and a temporary test calling `lid_rs_shape::classify` directly gives one
verdict per item below — the CLI's own `shape` command reports only
findings, not every item's own F1–F6 result, so the row-by-row table needs
the direct call. `first_failed` names the first of F1–F6 that does not hold,
`None` where every one does (flow); `dispatch_arity` is the classifier's own
count of a flow item's match arms.

| Item | F1–F6 verdict | A / B / V |
|---|---|---|
| `derive_traceable` | Leaf, `first_failed` F1, `dispatch_arity` 2 — the tail is a `let impls = match trace_record_override(&item) { ... };` followed by `Ok(impls)`; a `let` bound to a `match` is not one of F1's admitted single-binding forms. No finding: it is `pub(crate)`, and 2 is below `dispatch_arms` 3 (measured with `lid_rs_shape::classify` in the spike) | none |
| `noun_impls` | Leaf, `first_failed` F1 — `let ident = &item.ident;`'s own initializer, `&item.ident`, is a reference expression, not one of F1's admitted call forms (F1 tests the initializer's own shape, not the binding pattern's, so the later tuple-destructuring `let` — bound to `item.generics.split_for_impl()`, a method call — is itself admitted); unaffected in shape by the new `record` parameter it now splices into the same `quote!` block | none |
| `TracePolicy` | not classified: a data type, no body | none |
| `is_trace_attr` | Leaf, `first_failed` F3 — `"trace"`, a string-literal argument to `.is_ident` | none |
| `any_trace_attr` | Leaf, `first_failed` F1 — a boolean `\|\|` between two expressions is not one of F1's admitted statement forms | none |
| `field_or_variant_trace_span` | Flow, `first_failed` `None`, `dispatch_arity` 3 — one `match` on `syn::Data`, three arms (`Data::Struct(s)`, `Data::Enum(e)`, `Data::Union(_)`, no wildcard), each a single admitted call | none |
| `struct_field_trace_span` | Flow, `first_failed` `None` — `s.fields.iter().find_map(field_trace_span)`, one admitted accessor chain whose own argument is the bare path `field_trace_span` | none |
| `enum_variant_trace_span` | Flow, `first_failed` `None` — the same chain shape over `e.variants` | none |
| `union_has_no_trace_span` | Leaf, `first_failed` F1 — a bare `None` tail, kept named rather than inlined so `field_or_variant_trace_span`'s own dispatch stays a dispatch, the same reasoning the base document's own `unbound` doc comment states | none |
| `field_trace_span` | Leaf, `first_failed` F3 — `.then(\|\| field.span())`'s own closure argument is not one of F3's admitted forms | none |
| `variant_trace_span` | Leaf, `first_failed` F1, `dispatch_arity` 1 — one early-return `if` (`if variant.attrs.iter().any(is_trace_attr) { return Some(variant.span()); }`) is not itself an F1-admitted statement form, followed by a bare accessor-chain tail | none |
| `trace_record_override` | Leaf, `first_failed` F1, `dispatch_arity` 1 — the early-return `if !any_trace_attr(item) { return Ok(TokenStream::new()); }`, then two `?`-chained calls and a tail `Ok(policy_record_override(item, &policy))` | none |
| `refuse_field_or_variant_trace_attr` | Leaf, `first_failed` F3, `dispatch_arity` 2 — the `Some(span)` arm's own `Err(syn::Error::new(span, "..."))` nests a call as `Err`'s own argument | none |
| `type_level_policy` | Flow, `first_failed` `None` — `the_one_trace_attr(item)?`, `trace_policy(attr)?`, `refuse_ineligible_fields_policy(item, &policy)?`, tail `Ok(policy)`, every argument a bound local's own path | none |
| `the_one_trace_attr` | Leaf, `first_failed` F3, `dispatch_arity` 2 — `.filter(\|attr\| is_trace_attr(attr))`'s own closure argument and `.expect("...")`'s own string-literal argument, ahead of the trailing two-arm `match` | none |
| `second_trace_attribute` | Leaf, `first_failed` F3, `dispatch_arity` 0 — `` syn::Error::new_spanned(second, "lid-rs: a type carries at most one attribute named `trace`") ``'s own string-literal argument | none |
| `trace_policy` | Leaf, `first_failed` F3, `dispatch_arity` 2 — the `None` arm's own `Err(malformed_trace_attribute(attr))` nests a call as `Err`'s own argument | none |
| `malformed_trace_attribute` | Leaf, `first_failed` F3, `dispatch_arity` 0 — `syn::Error::new_spanned(attr, "lid-rs: expected #[trace(redact)], #[trace(skip)] or #[trace(fields(a, b))]")`'s own string-literal argument | none |
| `well_formed_policy` | Flow, `first_failed` `None` — `paren_delimited(&attr.meta)?`, `the_one_entry(list)?`, tail `entry_policy(entry)`, every argument a reference or a bound local's own path | none |
| `paren_delimited` | Flow, `first_failed` `None`, `dispatch_arity` 3 — one `match` on `meta`, three arms (a guarded `Meta::List(list) if is_paren_delimited(list)`, a bare `Meta::List(_)`, `Meta::Path(_) \| Meta::NameValue(_)`), each a single admitted call | none |
| `is_paren_delimited` | Leaf, `first_failed` F6 (`matches!`), `dispatch_arity` 0 — named rather than left inline in `paren_delimited`'s own guard, because a match arm's own guard is never itself walked for F3 (`branched_calls` reads only `arm.body`), which would let the real decision hide there unmeasured | none |
| `no_paren_list` | Leaf, `first_failed` F1 — a bare `None` tail, kept named rather than inlined so `paren_delimited`'s own dispatch stays a dispatch, the same reasoning `union_has_no_trace_span` already carries | none |
| `the_one_entry` | Flow, `first_failed` `None` — three sequential statements, each an admitted accessor chain (`.parse_args_with(...).ok()?.into_iter()`, `.next()?`, `.next().is_none().then_some(first)`), no `match` or `if` at all | none |
| `entry_policy` | Flow, `first_failed` `None`, `dispatch_arity` 3 — one `match` on `entry`, three arms (`Meta::Path(path)`, a guarded `Meta::List(list) if is_paren_fields_list(&list)`, `Meta::List(_) \| Meta::NameValue(_)`), each a single admitted call | none |
| `is_paren_fields_list` | Leaf, `first_failed` F1 — a boolean `&&` between `list.path.is_ident("fields")` and `is_paren_delimited(list)` is not one of F1's admitted statement forms, the same shape `any_trace_attr` already carries | none |
| `bare_word_policy` | Flow, `first_failed` `None`, `dispatch_arity` 3 — one `match` on `(is_redact(path), is_skip(path))`, three arms, each a single admitted call | none |
| `is_redact`, `is_skip` | Leaf, `first_failed` F3 each (a string-literal argument to `.is_ident`), `dispatch_arity` 0 — named rather than left inline in `bare_word_policy`'s own match scrutinee, because a tuple expression is not itself a call, so `arguments_of` never descends into it and a literal argument buried inside one is invisible to F3, which would let the real decision hide there unmeasured | none |
| `no_recognized_policy` | Leaf, `first_failed` F1 — a bare `None` tail, kept named rather than inlined so `entry_policy`'s and `bare_word_policy`'s own dispatch each stay a dispatch | none |
| `fields_policy` | Leaf, `first_failed` F3 — `(!names.is_empty()).then_some(TracePolicy::Fields(names))`'s own `.then_some(...)` argument is itself a call, `TracePolicy::Fields(names)`, not an admitted form | none |
| `trace_field_names` | Flow, `first_failed` `None` — `.parse_args_with(...).ok()?`, tail `.iter().map(one_field_name).collect()`, both admitted chains, `one_field_name` a bare path argument to `.map` | none |
| `one_field_name` | Leaf, `first_failed` F2, `dispatch_arity` 2 — `if let syn::Expr::Path(p) = expr { p.path.get_ident().cloned() } else { None }`: the `then` arm is itself an admitted single call (a bare `syn::Expr::MethodCall`, `.cloned()` on `p.path.get_ident()` — F2 tests only the arm's own outer expression form, not its receiver); the `else` arm, `None`, is a bare path, not a call, and that is what fails F2 | none |
| `refuse_ineligible_fields_policy` | Leaf, `first_failed` F3, `dispatch_arity` 2 — the `(TracePolicy::Fields(_), false)` arm's own `Err(trace_target_refusal(item))` nests a call as `Err`'s own argument | none |
| `is_named_struct` | Leaf, `first_failed` F6 — `matches!(&item.data, Data::Struct(s) if matches!(s.fields, syn::Fields::Named(_)))`, a `matches!` invocation as the sole tail, and `matches!` is not in this crate's own `allow_macros` list | none |
| `trace_target_refusal` | Leaf, `first_failed` F3 — `` syn::Error::new_spanned(&item.ident, format!("lid-rs: #[trace(fields(...))] applies to a struct with named fields; `{}` is not one", item.ident)) ``'s own `format!` nested as `syn::Error::new_spanned`'s second argument | none |
| `policy_record_override` | Flow, `first_failed` `None`, `dispatch_arity` 3 — one `match` on `policy`, three arms (`TracePolicy::Redact`, `TracePolicy::Skip`, `TracePolicy::Fields(names)`), each a single admitted call | none |
| `redact_record_override`, `skip_record_override` | Leaf, `first_failed` F6 (`quote!`) each, `dispatch_arity` 0 | none |
| `fields_record_override` | Leaf, `first_failed` F6 — two simple, single-identifier `let` bindings (`fields`, `body`), each to an admitted call, then a `quote!` block splicing `#body` in | none |
| `named_struct_fields` | Leaf, `first_failed` F1 — two early-return `let else`s (scrutinees `&item.data` against `Data::Struct(s)`, then `&s.fields` against `syn::Fields::Named(named)`), neither an F1-admitted single-binding form | none |
| `record_body` | Leaf, `first_failed` F6 (`quote!`) — `.filter_map(\|field\| selected_field_write(field, names)).collect()` builds the write list first | none |
| `selected_field_write` | Leaf, `first_failed` F1, `dispatch_arity` 1 — the early-return `if !names.contains(name) { return None; }`, then a `quote!`-built runtime `if <#ty as Traceable>::RECORDED { ... }` inside the emitted tokens, not this function's own body | none |

Net effect: `noun_assertion`'s own row is unchanged, `deny`, `0`. No new item
is `pub` and reachable from `lid-rs-macros`'s own crate root: every one is
declared inside `mod noun_assertion;`, private, so rule B has no surface to
fire on regardless of verdict — the same observation the base document's
own Shape section already makes for `derive_traceable`. Three new items —
`entry_policy`, `bare_word_policy`, `paren_delimited` — route their own
unrecognized or non-parenthesized case through a named leaf
(`no_recognized_policy`, `no_paren_list`) rather than a bare `None` written
inline in more than one arm, the same reasoning `union_has_no_trace_span`
already carries: naming it keeps each function's own dispatch a dispatch.
`is_redact`, `is_skip`, and `is_paren_delimited` are also named leaves
rather than left inline, because a match arm's own guard is never itself
walked for calls (`lid_rs_shape::rule::branched_calls` reads only
`arm.body`) and a tuple expression's own elements are never inspected by
`arguments_of`: leaving a literal `.is_ident` argument inside
`bare_word_policy`'s own match scrutinee, or a delimiter check inside
`paren_delimited`'s own guard, would earn a flow verdict only because the
classifier does not look there. Naming them independently measured leaves
(Facts, above; row table above) keeps the verdict resting on what the code
decides, not on where the pass happens to look; `is_paren_fields_list`
reuses `is_paren_delimited` rather than repeating its own `matches!`.
Phase 4's own breadth-first
list (Per-phase sequence, below) names exactly the flow items this table
marks `first_failed` `None` that are not already real from Phase 3:
`type_level_policy`, `well_formed_policy`, `paren_delimited`,
`the_one_entry`, `entry_policy`, `bare_word_policy`, `trace_field_names`,
`policy_record_override` — eight; `field_or_variant_trace_span`,
`struct_field_trace_span`, and `enum_variant_trace_span` also verify flow
but are excluded, real from Phase 3 already.

### Check 12

Every mutant of `lid-rs-macros/src/noun_assertion/mod.rs`, the whole file,
measured against the real, Phase-7-quality implementation, not `todo!()`'d:
`cargo mutants --baseline skip -f lid-rs-macros/src/noun_assertion/mod.rs -- -p lid-rs --lib`,
run to completion in the spike. `-p lid-rs --lib` narrows the real gate's
`--test-workspace true` to the one package that exercises this derive at
all — every trybuild fixture and every existing `#[test]` that could
possibly be affected — cheaper to run and no less faithful for it: the
gate's own `--test-workspace true` runs a *superset* of the tests this
narrower run already exercises, so a mutant this scope catches is caught
or unviable under the gate, and neither fails check 12; and a mutant this
scope leaves uncaught is either still uncaught under the gate or becomes
*unviable* there instead — if it stops some downstream crate's own build,
`--test-workspace true` reports that as a build failure, not a missed
mutant. Missed cannot rise between the two scopes; it can only fall.
`cargo-mutants` passes the args after `--` to its own test step alone
(`cargo-mutants-27.1.0/src/cargo.rs:160-162`): under `-p lid-rs --lib`, the
build step needs only `lid-rs-macros` and `lid-rs` themselves, so a mutant
that breaks a real derive site fails during the narrower *test* step here
and is caught; under the gate's own `--test-workspace true`
(`cargo-lid-rs/src/mutants.rs:538`), that same build extends to every
workspace member, so the identical mutant fails during the *build* step
instead and is unviable there. Measured here as caught but unviable under
the gate this way: `any_trace_attr`→`true` and `trace_record_override`'s
own guard's `!` deleted — both leave `the_one_trace_attr`'s own
`.expect(...)` reachable from a site that carries no trace attribute at
all, which panics during macro expansion the moment any of
`cargo-lid-rs`'s, `lid-rs-pipeline`'s, or `lid-rs-shape`'s own derive sites
are built, not merely this crate's own. By the same reasoning, not
measured: `is_trace_attr`→`true`, and the whole-body replacements of
`derive_traceable` and `noun_impls`.

The exact tally, measured: **79 mutants tested in 25 minutes, 57 caught, 22
unviable, 0 missed, 0 timeout.** The whole file's own scope reaches four
functions this amendment does not touch — `no_type_or_const_params` and
`noun_target` (the base document's own target-eligibility check),
`subject_emission` and `asserted_noun` (the subjects amendment's own subject
assertion) — whose own six mutants (all caught) are caught here as a side
effect of scoping the file, not new evidence: each is already this
amendment's own Check 12 elsewhere (base document above; Amendment
2026-09-25 above), and none of the eleven claims here cites any of the
four. The other seventy-three — fifty-one caught, twenty-two unviable — are
this amendment's own. Measured with the spike's own twenty-seven fixtures,
before this amendment's three (Validation, above): a fixture only ever
raises how many mutants a scope catches, never turns a caught one to
missed, so this tally is a floor the redo's own thirty fixtures can only
meet or exceed, not fall short of.

| Claim | Mutant group | Practical killer |
|---|---|---|
| `TheDeriveImplementsTraceableTheSealAndNoun` (base document's own claim; Kept-by above, `lib.rs:309`) | `derive_traceable`, `noun_impls` (each to `Default::default()`) — two mutants, both caught | Every pass fixture: either whole-function replacement loses the three impls entirely, which every fixture's own compile depends on |
| `NoTraceAttributeCarriesNoRecordOverride` | `is_trace_attr`→`true`/`false`, `any_trace_attr`→`true`/`false`/`\|\|`↔`&&`, `trace_record_override` (to `Ok(Default::default())` and its own guard's `!` deleted) — seven mutants, all caught | `default.rs`, and every other pass fixture with no field-level attribute: a stuck-`true` `any_trace_attr` panics in `the_one_trace_attr`'s own `.expect(...)`, first at `lid-rs`'s own real derive sites |
| `ATraceAttributeOnAFieldOrVariantFailsToCompile` | `field_or_variant_trace_span`, `struct_field_trace_span`, `enum_variant_trace_span`, `field_trace_span`, `variant_trace_span` (each to `None`, caught; each also to `Some(Default::default())`, unviable: `proc_macro2::Span` derives no `Default`), `union_has_no_trace_span` (its one mutant, same reason, unviable — the bare-`None` leaf does get an unviable `Some(...)` mutant), `refuse_field_or_variant_trace_attr` (to `Ok(())`, caught) — `field_or_variant_trace_span`'s own three-arm match on `syn::Data` (no wildcard) gets no arm-deletion mutant at all, unlike `noun_target`'s two-arm tuple match and `refuse_ineligible_fields_policy`'s own two-arm match elsewhere in this file; its only two mutants are the whole-function `None` and `Some(Default::default())` above. `struct_field_trace_span`, `enum_variant_trace_span`, `field_trace_span` and `variant_trace_span` are each a single accessor chain or early-return, never a `match` at all, and carry the same two mutants apiece for the same reason | `field_level_trace.rs`, `variant_level_trace.rs`, `variant_field_level_trace.rs`, `field_level_wins_over_second_attribute.rs` |
| `ASecondTraceAttributeFailsToCompile` | `the_one_trace_attr` (its one mutant, `Ok(Box::leak(Box::new(Default::default())))`, unviable: `syn::Attribute` derives no `Default`), `second_trace_attribute` (its one mutant, `Default::default()`, unviable: `syn::Error` derives no `Default`) | `second_trace_attribute.rs`, `second_attribute_wins_over_malformed.rs` |
| `AMalformedTraceAttributeFailsToCompile` | `trace_policy`, `malformed_trace_attribute` (each unviable: `TracePolicy`/`syn::Error` derive no `Default`); `well_formed_policy` (to `None`, caught; to `Some(Default::default())`, unviable); `paren_delimited` (to `None` and its own delimiter guard to `true`/`false`, all caught; to `Some(Box::leak(Box::new(Default::default())))`, unviable); `is_paren_delimited` (to `true`/`false`, caught, independently of the guard above); `no_paren_list` (its one mutant unviable, same reason as `paren_delimited`'s); `the_one_entry` (to `None`, caught; to `Some(Default::default())`, unviable: `syn::Meta` derives no `Default`); `entry_policy` (to `None` and its own `fields`-guard to `true`/`false`, all caught; to `Some(Default::default())`, unviable); `is_paren_fields_list` (to `true`/`false`/`&&`↔`\|\|`, caught); `bare_word_policy` (to `None`, caught; to `Some(Default::default())`, unviable); `is_redact`, `is_skip` (each to `true`/`false`, caught); `no_recognized_policy` (its one mutant unviable, same reason as `bare_word_policy`'s); `fields_policy` (to `None` and its own `!` deleted, caught; to `Some(Default::default())`, unviable); `trace_field_names` (to `None` and to `Some(vec![])`, caught; to `Some(vec![Default::default()])`, unviable: `syn::Ident` derives no `Default`); `one_field_name` (to `None`, caught; to `Some(Default::default())`, unviable) | The twelve malformed fail fixtures, and `malformed_wins_over_ineligible.rs`. `is_paren_fields_list`'s own true-forced mutant, its `&&`↔`\|\|` flip, and `entry_policy`'s own fields-guard forced `true` are each killed alike by `redact_with_list.rs` and `fields_bracket.rs`: a single-entry `Meta::List` whose real `is_paren_fields_list` answer is `false` on a different axis each — a non-`fields` path in one, a non-paren delimiter in the other — which any of the three mutants misroutes to `fields_policy` and lets compile |
| `AFieldsSelectionOnAnIneligibleTargetFailsToCompile` | `refuse_ineligible_fields_policy` (to `Ok(())` and its own match arm deleted, both caught), `is_named_struct`→`true`/`false` (caught), `trace_target_refusal` (its one mutant unviable: `syn::Error` derives no `Default`) | `fields_on_enum.rs`, `fields_on_tuple_struct.rs`, `fields_on_unit_struct.rs` |
| `TheSelectionRecordsAConstructorOfItsFields`, `ASelectedFieldWhoseTypeIsNotRecordedIsOmitted`, `AllSelectedFieldsOmittedRendersEmptyBraces` | `policy_record_override`'s own `Fields` arm (via its whole-function `Default::default()` mutant, caught), `fields_record_override` (to `Default::default()`, caught), `named_struct_fields` (to `Box::leak(Box::new(Default::default()))`, caught — `syn::punctuated::Punctuated` does implement `Default`, an empty list, so this mutant is viable and a fixture with at least one selected field catches it), `record_body` (to `Default::default()`, caught), `selected_field_write` (to `None`, to `Some(Default::default())` — `proc_macro2::TokenStream` does implement `Default` — and its own `!` deleted, all caught) | `fields.rs`, `declaration_order.rs`, `skipped_field_omitted.rs`, `all_selected_fields_omitted.rs` |
| `ASelectedFieldThatIsNotTraceableFailsToCompile` | `selected_field_write` (to `None` or to `Some(Default::default())`, both already listed above) — either removes the `<Ty as ::lid_rs::Traceable>::RECORDED` reference this claim's own compile-time bound depends on, letting a struct with a non-`Traceable` selected field compile when it should not | `selected_field_not_traceable.rs`: its own harness reports an unexpected pass exactly when either mutant lands; the compiler's own `E0277` is checked at every build regardless |
| `ARedactedTypeRecordsTheLiteralTextRedacted` | `policy_record_override`'s own `Redact` arm (same whole-function mutant as above), `redact_record_override` (to `Default::default()`, caught) | `redact.rs` |
| `ASkippedTypeSetsRECORDEDToFalse` | `policy_record_override`'s own `Skip` arm (same whole-function mutant as above), `skip_record_override` (to `Default::default()`, caught) | `skip.rs` |

`policy_record_override` itself contributes one mutant to Check 12 — its
whole return value replaced with `Default::default()` — reachable from any
of its own three arms, so it appears once above rather than three times;
which fixture would catch it is not itself something the mutant's own text
distinguishes, since `cargo-mutants` mutates the return value, not one
match arm at a time (unlike `paren_delimited`'s and `entry_policy`'s own
match-guard mutants, which do name one arm each). `type_level_policy`
itself contributes one further mutant the same way — its whole return
value replaced with `Ok(Default::default())`, unviable (`TracePolicy`
again) — reachable from all three of `ASecondTraceAttributeFailsToCompile`,
`AMalformedTraceAttributeFailsToCompile` and
`AFieldsSelectionOnAnIneligibleTargetFailsToCompile` at once, which is why
it appears in none of their own rows above rather than three times.

Unviable, twenty-two, all this amendment's own, none needing a
`.cargo/mutants.toml` exemption: eighteen replace a whole
`Option<T>`/`syn::Result<T>` return with `Some(Default::default())` or
`Ok(Default::default())` on a `T` this crate never derives `Default` for —
`Span` (six), `TracePolicy` (seven), `&syn::Attribute` (one),
`&syn::MetaList` (two), `syn::Meta` (one), `syn::Ident` (one, plain
`Option<syn::Ident>`). The remaining four each a narrower shape: the three
`syn::Error` leaves (`second_trace_attribute`, `malformed_trace_attribute`,
`trace_target_refusal`) return `syn::Error` directly, not wrapped in
`Option`/`Result`, so their own mutant is a bare `Default::default()`; and
`trace_field_names`'s own `Option<Vec<syn::Ident>>` return gets
`Some(vec![Default::default()])` — one `Ident` element, not the whole
`Vec`, since `Vec<T>` itself derives `Default` regardless of `T`. Measured,
not assumed:
`syn::punctuated::Punctuated` does implement `Default` (an empty list),
so `named_struct_fields`'s own return-value mutant is viable and caught,
not unviable, the one place this shape does not hold. `cargo-mutants`'s
own "unviable" outcome already excludes a mutant that does not compile,
with no configuration needed. `unbound`'s pre-existing exemption
(Decisions, base document above) is untouched by this amendment.

One mutant timed separately under the real gate's own
`--test-workspace true`: `redact_record_override`'s own single mutant,
`1 mutant tested in 78s: 1 caught`, from
`cargo mutants --baseline skip --test-workspace true -f lid-rs-macros/src/noun_assertion/mod.rs -F redact_record_override`.
At that rate, the full 79-mutant count under the full suite is roughly
`79 × 78s`, about an hour and three-quarters — an extrapolation from one mutant's own
timing, not a run to completion, accepted here as sufficient evidence that
the full-suite figure is in the low hours rather than measured to the
second, since no claim in this document depends on the exact wall time.

### Per-phase sequence

**1** (this amendment).

**2** (`lid-rs/src/noun_assertion/spec.rs`): add the eleven claims above,
after the existing eight. Five passages in the module's own doc comment
become stale the moment these eleven land, and Phase 2 corrects all five
in the same commit:

- The opening two sentences, "the slice is two expansions, and its eight
  claims are cut between them. The first three are the derive: the three
  impls a noun needs, for a struct or an enum carrying no type or const
  parameter; a `NOUN` that names the type; and a refusal for every other
  target. The last five are the subject assertion `derive(Spec)` emits,
  strict, with no ramp:" become "the slice is two expansions, and its
  nineteen claims are cut between them. Fourteen are the derive: the three
  impls a noun needs, `NOUN`'s own value, a refusal for every other target,
  and eleven about the one type-level attribute named `trace` it reads.
  Five are the subject assertion `derive(Spec)` emits, strict, with no
  ramp:" — recounted against the real `spec.rs`: three base derive claims
  plus eleven trace claims is fourteen, plus five subject-assertion claims
  is nineteen; the rest of the sentence, "a claim's subject is bound on
  `Noun` ... fails to compile at the claim," is unchanged.
- "`derive(Traceable)`'s three claims, cut where the derive can be wrong
  independently" becomes "`derive(Traceable)`'s three original claims, cut
  where the derive can be wrong independently on any admitted target —
  eleven more, about the one type-level attribute named `trace` it reads,
  are this amendment's own (Where the claims are kept, below)."
- "the subject assertion's five beside `derive(Traceable)`'s three. Of
  `derive(Traceable)`'s claims, the refusal is kept by `noun_target` and
  the other two by `noun_impls`" becomes "the subject assertion's five
  beside `derive(Traceable)`'s three original claims — this amendment's
  own eleven are kept as the next paragraph states. Of `derive(Traceable)`'s
  three original claims, the refusal is kept by `noun_target` and the
  other two by `noun_impls`"; "Where the claims are kept" gains, verbatim
  from the Kept-by list above: "Of the trace policy's claims,
  `trace_record_override` keeps `NoTraceAttributeCarriesNoRecordOverride`;
  `refuse_field_or_variant_trace_attr` keeps
  `ATraceAttributeOnAFieldOrVariantFailsToCompile`; `the_one_trace_attr`
  keeps `ASecondTraceAttributeFailsToCompile`; `trace_policy` keeps
  `AMalformedTraceAttributeFailsToCompile`;
  `refuse_ineligible_fields_policy` keeps
  `AFieldsSelectionOnAnIneligibleTargetFailsToCompile`;
  `policy_record_override`, `fields_record_override`, `record_body` and
  `selected_field_write` together keep
  `TheSelectionRecordsAConstructorOfItsFields`; `policy_record_override`
  also keeps `ARedactedTypeRecordsTheLiteralTextRedacted` and
  `ASkippedTypeSetsRECORDEDToFalse`, beside `redact_record_override` and
  `skip_record_override`, which keep them too; `selected_field_write` also
  keeps `ASelectedFieldWhoseTypeIsNotRecordedIsOmitted` and
  `ASelectedFieldThatIsNotTraceableFailsToCompile`; `record_body` also
  keeps `AllSelectedFieldsOmittedRendersEmptyBraces`; and
  `derive_traceable` keeps `TheDeriveImplementsTraceableTheSealAndNoun`
  beside `noun_impls`."
- "All five of those items are in `lid-rs-macros/src/noun_assertion/`"
  becomes "All five of those items — and this amendment's own, the
  paragraph above states — are in `lid-rs-macros/src/noun_assertion/`."
- "What has no claim here" drops its own closing sentence, "No claim
  states an attribute other than the two derives, because the design adds
  none" — false the moment an attribute named `trace` is a claimed
  attribute.

**3** (`lid-rs-macros/src/noun_assertion/mod.rs`, `lid-rs/src/lib.rs`,
`lid-rs-macros/src/lib.rs`): this module's own doc comment (`:1-18`) names
`derive_traceable`'s flow as parse, admit-or-refuse with `noun_target`, emit
with `noun_impls` — a third step, reading the trace policy with
`trace_record_override`, is added in the same commit. The gate is written
for real — the design block's own "Real from Phase 3" section, above, is
this phase's exact text. Every other new function is declared with its
real signature and `todo!()`'d (the design block's own "todo!()'d until
Phase 6" section); `TracePolicy` needs no body. The seventeen new
`noun_edge!` lines land in `lid-rs/src/lib.rs` (Kept by, above); the
comment immediately above the macro's own definition, naming only
`noun_target` and `noun_impls` as the claims' keepers, gains
`trace_record_override`, `refuse_field_or_variant_trace_attr`,
`the_one_trace_attr`, `trace_policy`, `refuse_ineligible_fields_policy`,
`policy_record_override`, `fields_record_override`, `selected_field_write`,
`record_body`, `redact_record_override`, `skip_record_override`, and
`derive_traceable` in the same edit. `lid-rs-macros/src/lib.rs`'s own
derive declaration gains `#[proc_macro_derive(Traceable, attributes(trace))]`
and its doc comment's own sentence naming what `#[trace(...)]` admits —
this crate's own `src/lib.rs`, admitted at Phases 3 and 4 in the slice's own
seat (`cargo-lid-rs/src/phase/policy.rs:584`), the same row the derive's
original entry already landed through, so it is this phase's edit, not a
hand commit. `cargo check --all-targets` passes: no `todo!()` is reachable
from any of the 76 existing sites (Facts, above), so nothing panics;
`dead_code` fires on whichever of the skeletoned items nothing calls yet.

**4**: breadth-first, guided by the Shape classification above — a flow
item not already real from Phase 3 (`type_level_policy`, `well_formed_policy`,
`paren_delimited`, `the_one_entry`, `entry_policy`, `bare_word_policy`,
`trace_field_names`, `policy_record_override`) is written for real once this
phase reaches it, each still calling whichever leaf below it remains
`todo!()`'d; a leaf item stays `todo!()`'d through this phase, deferred to
Phase 6.

**5** (`lid-rs/src/noun_assertion/mod.rs`'s `mod tests`, and the
thirty new fixture `.rs` files under
`lid-rs/tests/ui/noun_assertion/trace/`): the module's own doc comment
(`:6-7`) says "three trybuild harnesses"; "three" becomes "four". The test
module's own doc comment (`:13-15`) becomes: "Four trybuild harnesses:
three for `derive(Traceable)` — its refusal, its emission, and its trace
policies — and a fourth for the subject assertion `derive(Spec)`'s
expansion carries." A new paragraph, after the third harness's own
paragraph, states this fourth harness's one-harness-over-both-globs
rationale (Validation, above): `NoTraceAttributeCarriesNoRecordOverride` is
an absence, and `default.rs` passes from Phase 3 onward because no
`todo!()` is reachable without an attribute named `trace`, so that claim
can be red only through a harness it shares with the fail fixtures. The
test module's own doc comment (`:25-29`), "Two harnesses for
`derive(Traceable)` and not one: the refusal and the emission are
independent outcomes of the derive, and one harness over both directories
would report a regression in either as the same failure," becomes "Three
harnesses for `derive(Traceable)` and not one: the refusal, the emission,
and the trace policies are independent outcomes of the derive, and one
harness over any two or more of their own directories would report a
regression in any as the same failure. Check 14 is a naming rule, so the
emission's harness cites both claims its one fixture demonstrates and is
named for the first, and the trace-policies harness cites all eleven of
its own claims and is named for
`spec::TheSelectionRecordsAConstructorOfItsFields`." Add the
one new `#[test]` (Validation, above) and the seven pass and twenty-three
fail fixtures, in the same commit as the harness — the companion seat's
Phase 5 row admits `tests/ui` already, and a harness whose glob matches nothing
does not fail, so no hand commit stands between the harness and its
fixtures, the same reasoning the base document's own Phase 5 notes give for
its four original fail fixtures. The `.stderr` pins are not written here:
every `fail/` fixture panics through the still-`todo!()`'d
`refuse_field_or_variant_trace_attr` (the policy is not wired), never
compiles today, so the harness is honestly red without a pin, and a
hand-written one would be a guess at a message that does not exist yet
(Notes for Phase 5, base document above).

**6**: the `lid-rs-phase-7` seat implements every remaining `todo!()` body
to what Design specifies, then ends its turn with a fenced `stop` block
beginning `READY:` — no commit. Adopting the base document's own "Hand
commit D" pattern (`lid-rs-macros/src/claim/lld.md`, "Hand commit D"): a
`.stderr` is compiler output, and the seat has no shell to generate one.

**Hand `cascade:` commit — the twenty-three `.stderr` pins.** Between step
6's stop and step 7's resume: the main session runs
`TRYBUILD=overwrite cargo test -p lid-rs --lib noun_assertion::tests::the_selection_records_a_constructor_of_its_fields`,
scoped to this one harness so no other harness's pins move; reads each
generated `.stderr` against the exact message its own claim promises and
the exact span its own fixture states (the fixture table and each
fixture's own `//!`, Validation above) — a `.stderr` reading "proc-macro
derive panicked" is always a defect there, never a pin; runs
`cargo run -q -p cargo-lid-rs -- shape` and
`cargo test -q --lib --locked -- --ignored regen` to regenerate,
with this same branch's build, `lid-rs-macros/docs/intent/shape.md`,
`lid-rs/docs/intent/shape.md`, `lid-rs/docs/intent/trace.md`, and each
crate's own `docs/intent/conformance.md` that changes; and commits the
twenty-three `.stderr` files together with every regenerated document in
the same commit. Rejected: copying trybuild's own `.wip` output by hand, which is a
guess at what the compiler says rather than a reading of it — the same
guess this document refuses to manufacture elsewhere. Expect the gate to
run twice regardless: a companion seat's own `lid-rs/tests/ui/Cargo.lock`,
git-ignored, is rewritten by the gate's own first run, which rekeys the job
and starts a second — the same cost every companion slice already pays,
that this hand commit's own regeneration step does not add to.

**7**: the seat is resumed on the same branch; it re-reads the now-pinned
fixtures and ends its turn with its ordinary commit, which starts the gate.
`cargo lid-rs shape` is expected to leave `noun_assertion`'s row unchanged
at Findings `0` (Shape classification, above). `cargo lid-rs mutants` is
expected to report the new or changed mutants of Check 12, above, all
caught or unviable, zero missed. `cargo lid-rs conform` is expected to
leave `noun_assertion`'s conformance ratchet unchanged: all eleven claims
are actor-only, and `S2-op`'s own "cannot be joined" note extends to them
the same way the existing eight already carry it (Facts, above).

### Decisions & Alternatives

| Decision | Chosen | Rejected alternative | Rationale |
|---|---|---|---|
| Where a policy lives | Type-level: `redact`, `skip`, and `fields(...)` all sit in one attribute named `trace` on the derived type itself | `redact`/`skip` as field-level markers, read only through a struct's own `fields(...)` selection, refused at the type level | Q14 = A states this explicitly — "Fields by selection... on the type" — and README §3.6's own example, `#[trace(redact)] pub struct Secret(...)`, is a type-level marker on a tuple newtype, which a field-level-only design could not even accept as a target (its own eligibility rule would admit only named-field structs). A field of type `Secret` is redacted because `Secret` is; nothing about redaction is a property of the *containing* struct's own field list |
| Whether `#[trace(...)]` on a field or variant is refused | Refused, naming the rule, at that field or variant's own span | Silently ignored, since nothing in the design reads it there anyway | Not part of the design, and silently ignoring it would be a trap. A consumer writing a field-level marker out of habit from another crate's convention would otherwise see no effect and no error — the worst kind of silent divergence between what is written and what runs |
| A malformed attribute's own diagnosis | One claim, one message, judged as a whole against the three well-formed shapes — `AMalformedTraceAttributeFailsToCompile` | A refusal per malformed shape, in a fixed per-entry order — an unknown word, then a non-identifier, then an empty selection, then a duplicate entry, each its own claim and its own validator | No validator can observe the *order* between two malformed shapes on one input, since only one shape is ever presented at a time by any fixture, and per-entry diagnosis bought nine claims' worth of mutants for a distinction nothing tests. One claim, spanned on the attribute and naming the three accepted forms, states the fact every fixture actually exercises — malformed or not — and costs one mutant group, not nine, for the same coverage (Check 12, above) |
| The refusal order among the grammar's own rules | Field-or-variant, then a second attribute, then malformed-vs-well-formed judged as a whole, then target eligibility — stated once in Design (the four-step table) and reused unchanged in the per-phase sequence | Target-eligibility first, so `fields(...)` on an enum reports "wrong target" even when its own attribute is also malformed | No claim needs both facts true of one input, and ordering the malformed check ahead of eligibility keeps every claim's own scope disjoint without a compound "and" condition — re-verified below (Disjointness) rather than merely asserted; `malformed_wins_over_ineligible.rs` observes the one input both rules could name, an empty `#[trace(fields())]` on an enum, and pins the malformed message |
| Splitting `entry_policy`, `bare_word_policy`, and `paren_delimited` into flow dispatchers over new named leaves | Each rewritten so its own unrecognized or non-parenthesized case is a named leaf, `no_recognized_policy` or `no_paren_list`, rather than a bare `None` written inline in more than one arm | The bare `None` left inline, on the reading that a fact this simple needs no name | A leaf with a branch inside it is a requirement nobody wrote down, and rule A read the inline form as exactly that shape — one leaf routing among three kinds without being classified flow. Measured, not assumed: `cargo lid-rs shape` classifies all three as flow once this naming and the row below's (for `is_redact`, `is_skip`, and `is_paren_delimited`) are both in place — `bare_word_policy` and `paren_delimited` need both namings, `entry_policy` this one alone — `noun_assertion` still `deny`, `0` (Facts, above) |
| Extracting `is_redact`, `is_skip`, and `is_paren_delimited` as named leaves | Each named rather than left inline — `is_redact` and `is_skip` in `bare_word_policy`'s own match scrutinee, `is_paren_delimited` in `paren_delimited`'s own match guard | The inline literal (`path.is_ident("redact")`, `path.is_ident("skip")`) or the inline guard (`matches!(list.delimiter, MacroDelimiter::Paren(_))`), which would leave `bare_word_policy` and `paren_delimited` classified flow for no genuine reason | A tuple's own elements and a match arm's own guard are neither one walked for calls to check against F3, so an inline literal or guard would earn a flow verdict only because the classifier does not look there, not because the decision is genuinely absent from the function. Measured, not assumed: `cargo lid-rs shape` classifies `bare_word_policy` and `paren_delimited` as flow only once these three are also named leaves, beside the row above's own naming; `noun_assertion` stays `deny`, `0` (Facts, above) |
| Whether a refused trace policy still gets the three impls | (b) — `noun_impls(&item, TokenStream::new())` plus the refusal, both, never instead | (a) — the refusal alone, no impls at all | The landed claim `TheDeriveImplementsTraceableTheSealAndNoun` already reads "every admitted target," with no exception for one whose trace policy is malformed — a target can be admitted by `noun_target` and still have a bad `#[trace(...)]`, and (a) would make that target's own claim false the moment its trace attribute is wrong, for a fact the claim's own trigger never mentions |
| Fixture landing | Every fixture lands at Phase 5, through the companion seat's own row admitting `tests/ui` | A hand commit between Phase 5 and Phase 6, as `.stderr` pins need | The base document's own Notes for Phase 5 already establish this for its four original fail fixtures: a harness whose glob matches nothing does not fail, so the harness and its fixtures land together with no hand commit between them. Only the *pins* need a hand commit, because they are compiler output a shell-less seat cannot generate (Hand commit D, per-phase sequence above) |

### Not in this change

- **Duplicate field names inside `fields(...)`.** `selected_field_write` is
  asked once per the struct's own field, never once per selection entry, so
  a name written twice contributes nothing extra — harmless by
  construction, not merely unchecked.
- **A name inside `fields(...)` matching no field of the struct.** Silently
  inert (Design, above; Deferred, below).
- **`fields(...)` on an enum, a tuple struct, or a unit struct.** Refused,
  naming the type, at the type's own identifier
  (`AFieldsSelectionOnAnIneligibleTargetFailsToCompile`) — `redact` and
  `skip` are not narrowed this way, since neither reads a field at all
  (Design, above); only a *named-field selection* has a target it can be
  ineligible against.
- **A richer per-value rendering for a redacted or a recorded field beyond
  what the vocab recording change's own impls already give.** This
  amendment calls `Traceable::record` and nothing else.
- **The compile-time `Traceable` bound on every `#[implements]`
  parameter.** HLD row 20's "`Traceable` recording on spans" and README
  §12; unaffected by this amendment. Nothing records through `record` on a
  span yet.
- **`RECORDED` forwarding through `vocab`'s generic impls.** `vocab`'s,
  landed (`fbdbd91`; `lid-rs/src/vocab/lld.md`, "Amendment 2026-09-26
  (recorded forwarding)"). This amendment emits the guard; what the const
  answers for a composite type is `vocab`'s.
- **Check 25, trace persistence, the counted `#[lid(untraced)]` mark.**
  Unrelated; they need span presence and a file, not what a value records.

### Landing obligations

A main-session `docs:` commit, after this amendment's own Phase 7 gate:

- **README §6.5** gains the exact grammar and the constructor sentence:
  "`#[trace(fields(a, b))]` selects fields to record, in declaration order,
  into a constructor rendering `{ a: <a>, b: <b> }`; a selected field whose
  type's own `RECORDED` is `false` is absent entirely, key included. A
  selected field whose type is not `Traceable` fails to compile, naming it.
  `#[trace(redact)]` and `#[trace(skip)]` apply to the type itself, of any
  kind this derive admits: `redact` overrides `record` to the literal text
  `[redacted]`; `skip` sets `RECORDED` to `false`. With no attribute named
  `trace` at all, a derived type records its name only." One further
  sentence: a redacted noun's constructor either takes its input already
  wrapped, or is not a traced boundary.
- **README §3.6's example** gains `#[trace(fields(username, secret))]` on
  `Credentials`, since without it `Credentials` records its name only.
- **README §6.4's line** becomes
  `creds = { username: Username, secret: [redacted] }` — `Username` has no
  selection and so records its name, the honest consequence of Q14 = A's
  default.
- **README §12's ledger** gains a line moving these eleven claims into
  the same "Exists but does not yet gate" category the vocab recording
  change's own `record`/`RECORDED`/`recorded` entry already sits under —
  not "Delivered," since gating is a Phase 7 fact this landing commit
  follows, not one it grants.
- **HLD row 17** gains, after step (c): "and the type-level policy
  attributes `derive(Traceable)` reads — `#[trace(redact)]`,
  `#[trace(skip)]`, and `#[trace(fields(a, b))]` on a struct with named
  fields"; its `**Deferred:**` clause, whose only item that was, is
  deleted. Nothing about `RECORDED` forwarding enters the row.
- **`lid-rs/src/validate/lld.md`'s Deferred item 7** (`:633-646`) — not
  item 6, which cites no acceptance file and is untouched — becomes: "7.
  **The policy attributes `#[trace(redact)]`, `#[trace(skip)]` and the
  field selection (README §6.5), and wiring `Traceable`'s own `record`
  method into a span.** Cause: vocab's Deferred 1 and Open 1 handed
  forward. `Traceable` now has a provided `record` method and a provided
  `RECORDED` const — additive, landed in the vocab slice's own 2026-09-26
  (recording) amendment. The policy attributes themselves are
  `noun_assertion`'s own, delivered by its "Amendment 2026-09-26 (trace
  policies)" — no longer blocked on a human's acceptance file. What
  remains open: wiring `Traceable`'s own `record` method into a span,
  which nothing calls yet, since no span-side caller exists for it to be
  wired into." This narrows item 7 without closing it; the span-wiring
  half is a later slice's own.
- **`lid-rs/src/vocab/lld.md`'s "Not the policy attributes" bullet**
  becomes: "- **Not the policy attributes.** `#[trace(redact)]`,
  `#[trace(skip)]` and `#[trace(fields(...))]` are type-level attributes
  `derive(Traceable)` reads off the derived type — `noun-assertion`'s,
  delivered by its "Amendment 2026-09-26 (trace policies)". Deferred 1."
- **`lid-rs/src/vocab/lld.md`'s Deferred 1** becomes: "1. Closed.
  `#[trace(redact)]`, `#[trace(skip)]` and README §6.5's field selection,
  all type-level, are `noun_assertion`'s, gated through its "Amendment
  2026-09-26 (trace policies)"; this slice's part — `record`, `RECORDED`,
  and `RECORDED`'s forwarding — is delivered above."
- **`lid-rs/src/vocab/spec.rs`'s module doc, the "What has no claim here"
  passage,** becomes: "No claim states a policy attribute —
  `#[trace(redact)]`, `#[trace(skip)]` or `#[trace(fields(...))]`, each
  read off the derived type by `derive(Traceable)` — because each is
  `noun_assertion`'s (Deferred 1);" — the same four lines.
- **`lid-rs/src/vocab/mod.rs`'s doc comment on `RECORDED`** reads "the
  switch a skipped field turns off — `#[trace(skip)]`, once
  `derive(Traceable)` reads it" — still accurate at `vocab/mod.rs:39-41` —
  corrected to:
  ```text
  /// The switch `#[trace(skip)]` turns off on the type it marks, and the one
  /// a `#[trace(fields(...))]` selection and a span's emission consult to
  /// leave a value of that type absent. Every forwarding impl's own `RECORDED`
  ```
  the policy marks the field's *type*, never the field itself (Design,
  above), and the unnarrowed phrasing reads like the field-level design
  this document's own Decisions (above) rejects.
- **`lid-rs/src/vocab/mod.rs`'s doc comment on the test type `Skipped`**
  reads "standing in for what `#[trace(skip)]` will produce once
  `derive(Traceable)` reads it" — corrected to:
  ```text
  /// A type whose own `RECORDED` is `false`, set by hand, as
  /// `#[trace(skip)]` sets it on a type deriving `Traceable`.
  ```
- **This document's own base Deferred 1** (`lld.md:426-435`, under "Open
  Questions & Future Decisions" — not the subjects amendment's own Deferred
  1, above, which is about a different fact entirely) becomes: "1. Closed:
  `#[trace(redact)]`, `#[trace(skip)]` and
  README §6.5's field selection, all type-level (Q14 = A), gated by
  Amendment 2026-09-26 (trace policies). The recording surface they build
  on — `Traceable::record`, `RECORDED`, and the public `recorded` reader —
  is real: `lid-rs/src/vocab/lld.md`'s own "Amendment 2026-09-26
  (recording)" landed it (`cc19e45`)."
- **This document's own base Deferred 3** — "A rule that an LLD must link
  its nouns. Cause: check 2 fires only on a written link that fails to
  resolve (`README.md:613`), so the positive rule needs `lld-check` to read
  the document, which is slice 13's own tool" — is unaffected by this
  amendment and needs no edit; its own dependency is slice 13's tool, not
  this one.

### Deferred

1. A name inside `fields(...)` that matches no field of the struct at
   all. Not refused; silently inert (Design, above). Cause: no design
   exists yet for whether this should be a compile error, and naming it now
   would be a decision this document has no evidence for.
2. A richer, per-family rendering convention for a specific `Traceable`
   implementer inside a selected field. Cause: entirely the vocab recording
   change's own convention (`lid-rs/src/vocab/lld.md`), unchanged by this
   amendment, which only calls `Traceable::record` and renders whatever it
   writes.
3. The compile-time `Traceable` bound on every `#[implements]` parameter.
   Cause: HLD row 20's "`Traceable` recording on spans" and README §12;
   unaffected by this amendment. Nothing records through `record` on a span
   yet.
