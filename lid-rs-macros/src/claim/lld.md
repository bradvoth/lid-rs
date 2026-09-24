# A claim is written in the controlled language

## Context and Design Philosophy

A claim is the doc comment on a `#[derive(Spec)]` unit struct, and until
this slice its text is free prose: the derive reads nothing but the struct's
identifier. Every check that exists today asks whether a claim *is cited*;
none can ask whether the code *keeps what the claim says*, because the claim
has no parts a tool can compare to a signature. README
[§3.5](https://bradvoth.github.io/lid-rs/spec/mapping.html) adopts a
controlled language so that a claim has one meaning for its readers and so
that its parts — pattern, actor, subject, verb, object — become structure the
later checks read (README [§4.7](https://bradvoth.github.io/lid-rs/spec/gates.html),
[§4.8](https://bradvoth.github.io/lid-rs/spec/gates.html)). This slice makes
the derive the place where the language is *executed*: a claim that does not
parse is a compile error at the struct that carries it (check 13), and a
claim that does parse leaves its parts in the registry for every later slice
to read. It also gives validators their claim's name (check 14), so `cargo
test` prints the requirements.

The design has three commitments. **The grammar is checked at the definition
site**, by the derive, on the doc attributes it already reads — no second
tool, no source scan, and the failure names the rule and the word. **The
lexicon is a file the derive reads**, so adding a verb means defining it and
the definition is version-controlled beside the LLDs; the derive emits an
`include_str!` of the file it read so Cargo rebuilds on a lexicon change.
**The language lands strict, with a counted ramp**: a claim may be marked
free of the grammar, the mark is visible in the registry and enumerable by a
test, and the mark's removal is the burn-down this workspace pays slice by
slice — the same shape as `#[leaf]` on a public function
(README [§3.7](https://bradvoth.github.io/lid-rs/spec/mapping.html)) and the
`warn` levels of the later passes. Nothing is enforced by opt-in; the opt-out
is the one thing the registry counts.

What this slice measured before it was written, at the LLD's first draft
(`bd1d2c7`) unless another figure says otherwise; §"Landing" recounts against a
later tree, which is why its totals are larger. Both were taken by reading the
tree, not by a command that can be re-run — a gap the catalog slice closes when
`cargo lid-rs` grows a claim census. Of the 275 claims in this workspace, every one already opens with *When … shall …* — the event-driven
pattern — and none is more than one sentence; 238 carry exactly one *shall*.
Four link a noun. Their verbs are 64 distinct words, and *be* is a hundred of
the 275. Of 372 validators, 242 already carry their claim's `snake_case` name
and 21 cite more than one claim. So the language's cost here is links and
verbs, not sentence shape; the ramp is what lets the derive land strict while
those are added claim by claim.

This slice's code is a proc macro, and the crate that holds it links into no
binary, so — as the macros slice established — its claims live in `lid-rs`,
in `src/spec/claim.rs`, cited by hand-authored edges at the re-export in
`lid-rs/src/lib.rs`, and validated by `lid-rs`'s tests, which are downstream
of the macros and can expand them. The types the derive's output names live
in `lid-rs/src/claim.rs`, the companion module. Because the derive runs
inside every `cargo check`, this is a compile-time slice
(`cargo-lid-rs/docs/intent/phase/lld.md`): the phases run only after the
human commits `compile-time-accepted` beside this document.

What is out of scope: vocabulary as `Traceable` types and the rule that flow
signatures are made of them (the next slice, README
[§3.6](https://bradvoth.github.io/lid-rs/spec/mapping.html)); matching a
verb's template against a signature (conformance, README
[§4.7](https://bradvoth.github.io/lid-rs/spec/gates.html)) — this slice
carries the templates and checks their syntax, it does not apply them; the
colocated slice layout (README [§11.1](https://bradvoth.github.io/lid-rs/spec/layout.html)),
which changes where a claim lives and not what it says, and with it the
uncitable-claim assertion, whose path is the layout's (Deferred 2).

## The language

### One sentence, one modal

The claim is the struct's doc lines joined by single spaces, trimmed. It is
one sentence: it ends with a period, and no other period, question mark, or
exclamation mark occurs outside backticks. Colons, semicolons, and dashes are
punctuation within the sentence and are not constrained. The modal is the
word `shall`, and it occurs exactly once outside backticks; a sentence with
two is two claims, and a sentence with none is prose. `should` and `may` are
not admitted by this slice (Deferred 1).

### The pattern, from the opener

The pattern is decided by the sentence's first word and the clause it opens,
compared without regard to case:

| Opener | Pattern | Clause |
|---|---|---|
| `When …,` | event-driven | the trigger clause, up to the first comma outside backticks |
| `If …, then` | unwanted | the condition clause, up to `, then` |
| `While …,` | state-driven | the state clause, up to the first comma |
| `Where …,` | optional | the feature clause, up to the first comma |
| anything else | ubiquitous | no clause; the subject runs to the modal |

Every sentence has a pattern, since the last row admits anything; what a
sentence can fail is the clause its opener promises. An `If` opener whose
sentence lacks `, then`, or a `When`, `While`, or `Where` opener whose
sentence has no comma before the modal, is malformed, and the message names
the opener and what it expected. The words between the clause (or the
sentence's start) and the modal are the ‹system› slot — README's *A* — and
the slot is unconstrained: *it*, *the run*, *compilation*, and *the
authentication service* are all admitted, because what a claim is about is
carried by its links (below). The clause and the slot together — the sentence
up to the modal — are the claim's *head*; a ubiquitous claim's clause is its
whole head.

### The parts, and which of them must be links

A *link* is an intra-doc link as rustdoc reads it: `` [`Name`] ``,
`` [`Name`](path) ``, or `[text](path)`; a `[` inside backticks opens none.
Its *target* is the path in parentheses when present — read to the `)` that
closes the one opening it, so `` (crate::f()) `` is read whole — and otherwise
the backticked text. Two things written in a target are rustdoc's marks on it
rather than part of it, and the derive strips both: a leading disambiguator,
lower-case letters and `@`, and a trailing `()` or `!`. A leading `fn@`,
`derive@`, `macro@`, or `method@` marks the link as an *operation*; no other
mark does, a trailing `()` included. So `` [`Spec`](derive@crate::Spec) ``
targets `crate::Spec` and is an operation, `` [`f`](crate::f()) `` targets
`crate::f` and is not, and `` [`Backend`](variant@crate::AuthError::Backend) ``
targets `crate::AuthError::Backend`.

A claim's links fill three roles (README §3.5). The derive extracts:

- the **actor** — the first link in the head marked as an operation: the
  operation the claim is about, in the ‹system› slot or in the clause of a
  claim such as *When `` [`op`](fn@crate::op) `` runs, …*; empty where the head
  holds none;
- the **subject** — the first link in the pattern's clause that is not marked
  as an operation, whatever other disambiguator it carries; empty where the
  clause holds none;
- the **verb** — the first word after the modal, lower-cased; `not` between
  the modal and the verb is admitted and recorded, so *shall not count* has
  verb `count` negated;
- the **object** — in its verb's *form* (§"The lexicon"): empty for a verb
  whose templates bind no placeholder, whatever follows the verb, because such
  a verb takes no object; otherwise the first link after the verb;
- the **owner** — for a *failure* verb, whose template binds `{owner}`, the
  object's target with its last segment removed, as written: `AuthError` from
  `` [`AuthError::Backend`] ``; empty for every other verb, because nothing
  else binds it. A template's `{owner}` binds to the owner's last segment,
  which is the name a signature spells;
- the **trigger**, for a transition only — the first link in the head, marks
  stripped, whatever role that link fills: a claim whose one link is an actor
  in the ‹system› slot has that actor as its trigger. It is the part the
  registry dump and `cargo lid-rs conform` read today, kept until conformance
  reads the actor and the subject instead (Deferred 9).

A claim needs an actor or a subject, ideally both: a claim with neither is
malformed, and the message names the head. The object must be in its verb's
form: a verb binding `{object}` needs a link after it, and a failure verb
needs one whose target parses as a Rust path ending in two capitalised
segments — a variant — so that E1's bound always has a path to name. Every
link is resolved by rustdoc, not by the derive: the derive requires that a
link *exist* in its role, and check 2 requires that it resolve and that its
disambiguator names the kind of item it resolves to. What a subject names is
unconstrained by this slice; the noun assertion makes it a `Noun`, which is
the target README §3.5 states.

### The lexicon

The lexicon is the set of admitted verbs, each with a definition and a
signature template, plus the project's additions to the prohibited terms.
It is two files, read by the derive:

- the **base**, `lid-rs-macros/lexicon.toml`, compiled into the derive at
  its own build. It holds exactly the sixteen verbs below and no other: the
  six README [§3.5](https://bradvoth.github.io/lid-rs/spec/mapping.html)
  names, and ten behaviour-only verbs a claim about a tool needs. A claim
  in one of this workspace's *published* crates uses no verb outside it,
  because a published crate is built by its consumers with the base and
  nothing else; the base is versioned with the crates, so a published crate
  always compiles under the base it was written against.

  | Verb | Definition | `signature` |
  |---|---|---|
  | `return` | produce as the `Ok` value of the implementing function | `["-> Result<{object}, _>", "-> {object}"]` |
  | `reject` | produce as the `Err` value of the implementing function | `["-> Result<_, {owner}>"]` |
  | `emit` | send on the named channel or sink; no value returned | `["-> Result<(), _>", "-> ()"]` |
  | `log` | write to the audit log at the stated level | `["-> Result<(), _>", "-> ()"]` |
  | `retain` | keep available for at least the stated duration | `"*"` |
  | `equal` | compare as identical under `PartialEq` | `"*"` |
  | `be` | hold the stated property; the validator observes it | `"*"` |
  | `fail` | not complete; for a derive, a compile error at the item it decorates | `"*"` |
  | `stop` | end the run at the named point, before what would follow | `"*"` |
  | `refuse` | decline the request, naming why | `"*"` |
  | `end` | reach the state from which nothing follows | `"*"` |
  | `run` | execute the named step | `"*"` |
  | `carry` | hold the named part or value, so a reader of the result finds it there | `"*"` |
  | `name` | state the identifier in the message or output | `"*"` |
  | `report` | state in the output, without stopping | `"*"` |
  | `print` | write to standard output | `"*"` |
- the **project's**, `docs/intent/lexicon.toml`, absent if the project has
  none. Its verbs add to the base, and a verb it names that the base also
  names is the project's, whole. Its prohibited terms add to the built-in
  list. This workspace's file holds prohibited extras and the verbs of its
  unpublished members; it defines no verb a published crate's claim needs.

**Finding the project's file.** The derive starts at `CARGO_MANIFEST_DIR`
and looks for `docs/intent/lexicon.toml` there; if absent it moves to the
parent, and stops — without a file — when the directory it would move to
holds no `Cargo.toml`, or after examining a directory whose `Cargo.toml` has
a line that is exactly `[workspace]`. So a member finds its workspace's
file; a crate built from the registry cache, whose parent holds no
manifest, finds none and uses the base; and a path dependency inside a
consumer's workspace is governed by that consumer's lexicon, which is stated
as a limit rather than prevented — a consumer whose `extra` prohibits a word
a vendored crate's claim uses has broken that crate's build, and the message
names the file that did it.

**The format** is a subset of TOML that the derive parses itself:

- `#` starts a comment to the end of the line; blank lines are ignored;
- `[verbs.<name>]` opens a verb, `<name>` being lower-case letters;
- inside a verb, `def = "…"` and `signature = "*"` or `signature = ["…", …]`,
  each exactly once;
- `[prohibited]` opens the prohibited table, holding `extra = ["…", …]` at
  most once;
- a string is double-quoted and contains no `"` and no backslash.

A verb's `def` is required, and its absence or repetition fails every derive;
but the parsed lexicon carries only the verb's templates. A definition is for
the reader of the file — no message quotes it and no registration records it —
so carrying it would be a field nothing reads. The file is the glossary; the
derive answers only the questions the rules ask of it.

A file outside the subset fails every derive in the crate — loud, since
every claim depends on it — and the message names the file and the line:

| The file | The message names |
|---|---|
| a line that is none of the forms above | the line |
| a verb with `def` or `signature` missing or repeated | the verb and the key |
| a key other than `def` and `signature` under a verb, or other than `extra` under `[prohibited]` | the key |
| a verb named twice in one file | the verb |
| `extra` given twice under `[prohibited]` | the key |
| a template that does not begin with `->`, or whose braces are unbalanced, or whose placeholder is not `{object}` or `{owner}` | the verb and the template |

```toml
# docs/intent/lexicon.toml

[verbs.stage]
def       = "add to the index, so the next commit carries it"
signature = "*"

[verbs.settle]
def       = "reach the state from which no further turn follows"
signature = "*"

[prohibited]
extra = ["promptly", "gracefully"]
```

A template is `->` followed by type tokens in which `{object}` and `{owner}`
are placeholders and `_` stands for any single type: `-> Result<{object}, _>`
for `return`, `-> Result<_, {owner}>` for `reject`. The derive records the
templates on the claim unmatched; matching is conformance's. `*` marks a
verb whose meaning is behaviour rather than shape.

**A verb's object form is read from its placeholders.** A verb is a
*failure* verb, whose object is a *variant*, when any of its templates binds
`{owner}`; otherwise its object is a *type* when any binds `{object}`;
otherwise it takes *no* object. `{owner}` outranks `{object}`, so a template
binding both — `-> Result<{object}, {owner}>` — makes a failure verb. The
form is decided by the templates and by nothing else, `*` binding no
placeholder: in the base, `reject` is the one failure verb and `return` the
one type verb, and the other fourteen take no object — `emit` and `log`
among them, whose templates are shapes that bind neither placeholder. E1's
bound (README §4.7, check 21) is keyed to the failure verbs, not to the
unwanted pattern. `fail` and `refuse` stay `*` in this change: making them
failure verbs is measured and deferred in §"Three roles" below.

The derive emits, with each claim, `const _: &str = include_str!("<path>")`
for the project lexicon it read, so that editing the lexicon rebuilds every
claim. The base is `include_str!`'d by the derive crate itself.

### Prohibited terms

The built-in list is the INCOSE vague-term list as the README names it:
*appropriate, adequate, as needed, as required, as appropriate, user-friendly,
reasonable, quickly, timely, easy, efficient, robust, approximately, etc.,
and/or, sufficient, normal, minimal, maximise, minimise, support*. Terms are
matched as whole words outside backticks, case-insensitively, multi-word
terms as a phrase. The project's `extra` adds to the list. A match is
malformed, naming the term.

### What the derive rejects — check 13

Each rule is one compile error at the struct, and the message names the rule
and the offending text:

| Rule | Message names |
|---|---|
| a sentence with no terminator, or with a second one | the missing period, or the second terminator |
| no modal, or more than one | the count found |
| an opener whose clause is not closed as the pattern requires | the opener and the expected `,` or `, then` |
| a verb the lexicon does not define | the verb, and the files the lexicon was read from |
| a prohibited term | the term, and the lexicon file when a project's `extra` supplied it |
| neither an actor in the head nor a subject in the clause | the head |
| an object not in its verb's form: no link after a verb binding `{object}`, or no variant after a failure verb | the verb |

The rules are checked in that order and the first failure is reported, so a
claim with two faults is fixed twice rather than reported once ambiguously.
The unit-struct rule the derive already enforces is unchanged and precedes
them all.

### What the derive records

`SpecMeta` gains one field, `claim: ClaimMeta`, and `ClaimMeta` holds the
extracted parts:

| Field | Type | Holds |
|---|---|---|
| `language` | `Language` | `Controlled` for a parsed claim, `Free` for a marked one |
| `pattern` | `Pattern` | the five patterns; `Ubiquitous` for a free claim |
| `trigger` | `&'static str` | transitional: the first link in the head, marks stripped, whatever role it fills; empty for a free claim (Deferred 9) |
| `actor` | `&'static str` | the actor link's target, its marks stripped, or empty |
| `subject` | `&'static str` | the subject link's target, its marks stripped, or empty |
| `verb` | `&'static str` | the verb, lower-cased, or empty |
| `negated` | `bool` | `not` stood between the modal and the verb |
| `object` | `&'static str` | the response object's target, its marks stripped, for a verb binding a placeholder; otherwise empty |
| `owner` | `&'static str` | for a failure verb, the object's target with its last segment removed, as written; otherwise empty |
| `templates` | `&'static [&'static str]` | the verb's templates as written; `["*"]` for a behaviour verb; empty for a free claim |

Every field is a literal or an enum, because a registration is a `static`.
The canary's hand-expanded registration in the registry LLD gains the field
with the canary's own parts, so the pin stays exact. A non-empty `owner` is
exactly a failure claim — only a failure verb records one, and check 13 has
held its object to a variant — so a reader asking whether a claim is a
failure claim reads the owner, and no field says it twice.

### The validator's name — check 14

`#[validates(path, …)]` on a test fn compares the fn's identifier with the
`snake_case` of each cited path's last segment and the code does not compile
unless, for one of them, the identifier is that name or begins with that name
followed by `_` — **unless every claim it cites is marked `#[lid(free)]`**, in
which case the rule does not apply. The mark exempts a claim from the language,
and a validator's name is a rule of the language about that claim; holding
the name while exempting the sentence would rename a test for a claim whose
words are not yet the ones the name would carry. So the naming lands with
the burn-down, slice by slice: when a slice rewrites its claims into the
language it renames their validators in the same commit, and until then
neither is held. The suffix is how several validators of one claim in one module —
this workspace has eight for `TheSliceComesFromTheBranchName` — stay
distinct while each says which claim it observes. The message names the
expected name for the first cited claim.

**The exemption is a const assertion, not an expansion failure.** An attribute
macro sees the cited paths and the fn's identifier and nothing else: whether
those claims carry `#[lid(free)]` is an attribute on another item, usually in
another file, which no expansion of *this* item can read. The name is therefore
compared at expansion, where the identifier is, and the exemption is deferred to
the compiler, where the claims are. `derive(Spec)` gives the `Spec` trait a
`const FREE: bool` from the mark, and when the identifier admits no cited path
`#[validates]` emits

```text
const _: () = assert!(
    <spec::Claim as ::lid_rs::Spec>::FREE && …,   // every cited claim
    "validator `wrongly_named` should be named `the_claim`",
);
```

one conjunct per cited path, with the expected name baked into the literal at
expansion. A held claim fails `cargo check` with that message; an all-free
citation compiles. When the identifier does admit a path the guard is not
emitted at all, so the common case costs nothing. This is check 1's mechanism —
a fact about the citation, stated at the citing site, resolved by the compiler
at the definition — and it keeps check 14 in Tier 0 where README §4.1 has it,
against the alternatives of dropping the exemption or moving the check to a
registry test (both in Decisions below).

`snake_case` of an identifier: each capital that is followed by a lower-case
letter starts a word, a run of capitals not so followed is one word, and
digits stay with the word before them; words are lower-cased and joined by
`_`. So `GainALibrary` is `gain_a_library`, `HTTPServer` is `http_server`,
and `Phase7Runs` is `phase7_runs`.

A validator that cites several claims is named after one of them; which one
is the author's choice, since the alternative — one validator per claim,
always — is a rule the shape of a test should not have to bend to.

### The ramp

`#[lid(free)]`, a derive helper attribute on the struct, exempts the claim
from every rule of the language except the unit-struct rule; its `ClaimMeta`
is `Free` with empty parts. The registry therefore counts the exemptions,
and `lid_rs::claim::free()` — an iterator over the `SpecMeta` entries whose
language is `Free`, in registry order — enumerates them: the enumeration a
test asserts against, and the number the trace page will show. `free()` is
`free_in(&SPECS)` applied to the live registry (Burn-down 3.5 below), so the
same enumeration is answerable of any slice, not only `SPECS`. The attribute
takes exactly the word `free`; any other content is malformed, naming it, so
the exemption cannot grow a second meaning.

The ramp's end is a Phase 8 on this slice: when `free()` is empty in a
project, the attribute is removed from the derive. This workspace's own
burn-down is per slice — each slice's Phase 8 rewrites its claims with links
and lexicon verbs and drops its marks — and the count is reported by the
test that enumerates them, so `cargo test` shows the distance to zero.

### Failure demonstrations

Check 13 and check 14 are demonstrated the way check 1 is: fixtures whose
compilation is the assertion, each failing one pinned by its `.stderr` so the
words the rules name are what the gate holds.

Check 14's pin is the one exception worth naming: its failure is a const-eval
panic, not a `compile_error!`, so the file holds rustc's framing —
`error[E0080]: evaluation panicked:` and `evaluation of `_` failed here` —
around this project's message, and the span is the `#[validates]` attribute
rather than the identifier the rule is about. The rule's own words survive
verbatim, which is what the pin is for; the framing is rustc's to change, and
`rust-toolchain.toml` is what keeps it still. When that file moves, expect this
one `.stderr` to need regenerating and do not read it as a regression. There are two kinds, because
one mechanism cannot reach the project lexicon.

**The base's rules — trybuild fixtures** under `lid-rs/tests/ui/claim/{fail,pass}/`,
run by a `#[validates]` harness in `lid-rs/src/claim.rs`. Every rule the base
lexicon alone can break belongs here: the terminator and the modal count, an
opener whose clause is unclosed or closes after the modal, a claim with
neither an actor nor a subject, an object not in its verb's form, a verb the
base does not define, a built-in prohibited term, the first-failure ordering,
a `#[lid(…)]` that is not `free`, a misnamed validator, and the `snake_case`
rules. Passing fixtures assert the recorded `ClaimMeta` through
`lid_rs::SPECS` in their own `fn main()`, which trybuild runs: one claim of
each pattern, a negated verb, an owner-bearing object, a free claim, a
suffixed validator name, a validator named for the second of two cited
claims, and the roles and marks §"Three roles" enumerates.

**The lexicon's rules — a fixture workspace** under
`lid-rs/tests/ui/claim/lexicon/`, one member per row of the lexicon's failure
table and per rule about which lexicon governs, each member carrying its own
`docs/intent/lexicon.toml` and one claim. A second `#[validates]` harness in
`lid-rs/src/claim.rs` runs `cargo check` over that workspace, with its
own `CARGO_TARGET_DIR` — cargo locks a target directory, so a build inside
`cargo test` must not share the outer one — and asserts that each member's
expected message appears, naming its file and its line.

**Two runs, not one, and the second is forced.** `outer_pkg/inner` demonstrates
that the walk stops at a directory whose manifest opens a workspace: it carries
`[workspace]`, no lexicon of its own, and a claim taking `orbit`, the verb its
parent defines and it therefore cannot reach. A package that opens its own
workspace can be neither a member of the outer one nor a path dependency of a
member — cargo loads a member's path dependencies, finds the second
`[workspace]`, and refuses the whole workspace with *multiple workspace roots
found in the same workspace*, checking nothing at all. `exclude` does not help,
because it governs membership and not the dependency graph. So `inner` is a
path dependency of nothing, and the harness checks it in a run of its own,
merging both reports before it asserts. Its expected message is
`` no lexicon defines the verb `orbit` `` naming the base file, which is the
whole demonstration: the base was the only lexicon read.

This cost the harness its first year of life. Every member's expectation was
asserted against a report that was always empty, and the failure was invisible
because the harness was red for the *other* reason the whole time — no rule was
enforced until the swap, so a red harness was the expected state and nobody
asked which red it was. A test whose redness is expected verifies nothing until
the day it is meant to go green, and that is the day to read its output rather
than its exit code.

The second mechanism exists because the first cannot reach a project lexicon.
trybuild compiles every fixture as a `[[bin]]` of one generated package under
`<target>/tests/trybuild/<crate>/`, whose manifest it writes itself and whose
parent directory holds no `Cargo.toml`. The walk from such a fixture therefore
examines one directory that has no `docs/intent/lexicon.toml` and stops at its
parent for want of a manifest: a lexicon file placed beside a trybuild fixture
is never read, and every trybuild fixture answers to the base alone. A member
of a real workspace finds its own lexicon in its own manifest directory, which
is what the rules are about.

The const-assertion amendment added three behaviours, and each needs a fixture
the enumerations above did not ask for. `pass/free_mark.rs` gains an assertion
on `<C as Spec>::FREE` for a marked and an unmarked claim (`TheFreeConstRecordsTheMark`).
`pass/validator_names.rs` gains a correctly-named validator of a *held* claim,
whose compilation is the demonstration that no assertion was emitted
(`AnAdmittedNameCarriesNoAssertion`) — an emitted assertion over a held claim
would fail it. A new `pass/validator_free.rs` carries a deliberately misnamed
validator citing only free claims (`AValidatorCitingOnlyFreeClaimsIsNotHeldToTheName`);
it is the one fixture whose *passing* is the whole of its point, and it must
not be marked free itself for the reason §"Landing" now gives.

**Their edges are Phase 4's, not Phase 7's.** The hand-authored `claim_edge!`
entries live in `lid-rs/src/lib.rs`, which the policy admits for Phases 3 and 4
and refuses for 5 and 7. A claim added by an amendment after Phase 4 has run
therefore has no phase left that can cite it, and check 10 fails at the gate on
a file the Phase 7 agent may not open. Phase 4 is reopened for the edge, or the
edge is hand-committed with the amendment that added the claim; it is never
Phase 7's to discover. `TheFreeConstRecordsTheMark` is kept by
`claim::expansion`, which reads the mark and emits both; the other two by
`claim::validator_name`, which decides whether a guard is emitted at all.

Each harness cites every claim its fixtures demonstrate, and each is red until
the derive enforces the language — the failing fixtures compile, so the
harness fails. That is also what makes the five claims whose response is that
something *compiles* or *is admitted* red before Phase 6 — `AFreeClaimCompilesWhateverItsText`,
`ASuffixedValidatorNameIsAdmitted`, `AValidatorIsNamedForAnyOneCitedClaim`,
`AnAdmittedNameCarriesNoAssertion` and `AValidatorCitingOnlyFreeClaimsIsNotHeldToTheName`:
they are cited by a harness whose other fixtures are wrong. They are enumerated
rather than counted because the count was left at three across an amendment and
the two it omitted were the two that reached Phase 6 with no validator at all. The cost is that those claims share a
validator with their siblings rather than having one that fails for their own
reason, and check 12 cannot tell them apart.

### Sequence: pin, then swap

The derive runs inside every `cargo check`, so a `todo!()` on its path is a
panic in the compiler on every claim in the workspace. The skeleton therefore
leaves `derive_spec` as it is and adds the new items beside it, unwired:
`claim::parse`, `claim::expansion`, `claim::validator_name` and the lexicon
exist with `todo!()` bodies and nothing calls them.

Phase 5's red is the fixtures: the failing fixtures compile, because no rule is
enforced, and the harness fails; the unit tests in `lid-rs` that call the
companion's `free()` fail because *every* claim reads as free, not because none
does: the unwired derive emits `Language::Free` for all of them, so `free()`
returns every registration and the enumeration goes red on finding this slice's
own claims among the marked.

**The swap is a hand commit, and it comes after Phase 6.** `expand.rs` is in no
phase's path, so the two call sites — `derive_spec` to `expansion`, `citation`
to `validator_name` — can only be wired by hand; and they cannot be wired while
any leaf beneath them is `todo!()`, because that is a compiler panic on every
claim in the workspace. Phase 6 therefore implements the leaves *while they are
still unreachable*: nothing calls `expansion` or `validator_name`, so filling
them in changes no behaviour and cannot break the build. Phase 6 is the one
phase with no check of its own, which is what makes this order possible — there
is no green it is required to reach. The hand commit that follows flips both
call sites at once, and the fixtures and `free()` tests turn green in that
commit. Phase 7 then gates the result.

The pin is the existing registry-content tests of the macros slice, which must
stay green unchanged across the swap.

### Where the phases write

The phase policy resolves a slice's crate from its LLD, and this LLD is in
`lid-rs-macros`, so Phases 3, 4, and 7 edit `lid-rs-macros/src/claim.rs`,
`lid-rs-macros/src/claim/`, and `lid-rs-macros/src/lib.rs`. The rest of the
slice is in `lid-rs`, and the policy must admit it: the claims at
`lid-rs/src/spec/claim.rs` (Phase 2), the companion module
`lid-rs/src/claim.rs` with its types, hand-authored edges, and validators
(Phases 3–7), and the fixtures under `lid-rs/tests/ui/` (Phase 5). That
admission — *a slice of a proc-macro crate keeps its claims, its companion
module, and its fixtures in the crate that re-exports the macros* — is a
rule of the `phase` slice, made before this slice's Phase 2 runs; the
re-exporting crate is named by `[package.metadata.lid_rs] companion` in the
proc-macro crate's manifest, read from `cargo metadata`. Three more slices
in the HLD's map extend the same crate and need the same rule.

Outside every policy, and so the human's, committed by hand as `phase 8:`
edits gated by hand. Numbered in the order they are made, each naming the
phase boundary it sits at — the list has been reordered by amendment twice,
and the numbering is the only thing that says when.

1. **The lexicon files, before Phase 3.** `lid-rs-macros/lexicon.toml` and
   `docs/intent/lexicon.toml` are Shape artifacts that no phase may write —
   for Phases 3 and 4 the policy admits `src/<slice>.rs`, `src/<slice>/` and
   `src/lib.rs`, and nothing else — so they arrive by hand, with the base's
   sixteen verbs as §"The lexicon" enumerates them. The bound is *before Phase
   3*, not before Phase 6: the base's `include_str!` is a `const` in the
   skeleton, so it must resolve for Phase 3's own `cargo check`.
2. **The registry's field, after Phase 3.** `ClaimMeta` is this slice's type
   and Phase 3 is what creates it, so `SpecMeta` cannot carry it before then;
   and `expand.rs`, `graph.rs`, and `registry.rs` are in no phase's
   allowed set. One commit therefore adds `claim: ClaimMeta` to `SpecMeta`,
   has `derive_spec` emit the `Free` literal inline and unwired, fixes the
   `SpecMeta` literal in `graph.rs`'s test helper, and amends the registry
   LLD's `SpecMeta` table and hand expansion — which is a live doctest, so
   the expansion contract stays compiler-checked. A `Free` `ClaimMeta` is
   what an unwired derive means and what the ramp already admits. The field
   is a breaking change to every crate whose registrations the derive writes,
   and `cargo package` is what says so.
3. **The migration, after the lexicon files and before Phase 5**, as below —
   except its last bullet, the marking of fixture claims, which only a phase
   that may write `tests/ui` can make and which is therefore Phase 5's.
4. **The trait's const, after Phase 2's amendment.** `Spec` gains
   `const FREE: bool` and `derive_spec` emits it as `true`, unwired, exactly as
   the `claim` field arrived. It lands here and not with the swap because the
   amended claims link `crate::Spec::FREE`, and an unresolved intra-doc link is
   check 2 failing — a Tier 0 check, which no phase of a slice may leave
   failing. Nothing reads the const yet, so it is inert; and reading `true` for
   every claim is what keeps check 14's misnamed fixture compiling, and so red,
   until the swap. The trait gains a *required* const, so every hand-written
   `impl Spec` moves with it, under the same version discipline as the field
   above.
5. **The swap, after Phase 6**, once no leaf beneath the call sites is
   `todo!()`. It makes `expand::derive_spec` and `expand::citation` delegate
   to `claim::expansion` and `claim::validator_name`, and replaces the inline
   `Free` literal and the `FREE = true` with the two things `expansion` now
   returns. This is the commit the fixtures turn green in.

### Landing in this workspace

The derive lands strict, so the workspace's 275 claims and the validators
whose names differ from their claim's must be brought under it before the
harness first runs green, or the gate fails on the slice that introduces the
gate. Both are mechanical and neither changes a claim's meaning:

- every existing claim is marked `#[lid(free)]`, and this slice's own claims
  are written in the language from the first;
- no validator is renamed now. Recounted at this section's writing — 389
  validators against the 372 above, the tree having grown in between — 133 would need it, and
  every one cites only claims the migration marks free — so check 14 does
  not hold them, and each slice renames its own when it rewrites its claims.
  Renaming them today would have produced names like
  `the_slice_comes_from_the_branch_name_phase_check_rejects_other_flags_by`:
  eight validators of one bundled claim, each forced to carry a name about
  branch names for a test about flag parsing. That the rule produces such
  names against a bundled claim is a signal the claim wants splitting, which
  is that slice's Phase 8 and not this one's;
- the `init` templates' example claim is written in the language, and
  README §3.2's example claim likewise;
- every claim inside a trybuild fixture — this slice's own passing fixtures
  and the macros slice's, which the derive compiles like any other — is
  marked `#[lid(free)]` unless the fixture exists to demonstrate the
  language itself. A fixture's claim is there to exercise a citation or a
  registration; holding it to a grammar it was not written for
  would make every such fixture a claim about the system, which it is not.
  Only a phase that may write `tests/ui` — 5 or 7 — can do this, so it is
  Phase 5's, not Phase 6's.

  **A check-14 fixture is the exception, and its claims stay held.** The mark
  is what switches check 14 off: a validator cited against a free claim is not
  held to its name, so marking the claim of a fixture that demonstrates the
  name disarms the very rule the fixture exists to show. In `fail/validator.rs`
  the fixture would stop failing and the harness would fail instead; in
  `pass/validator_names.rs` the rule would quietly stop being exercised with no
  test going red. Read the rule as: a fixture's claim is marked free unless the
  fixture is *about* the claim — its grammar or its name.

## Burn-down 3.5: `free_in` gives the enumeration claim a witness that outlives the ramp

**Amendment 2026-09-23.** `lid_rs::claim::free()` (`lid-rs/src/claim/mod.rs:87-89`)
filters the live `crate::SPECS` with the private `is_free` (`:96-98`), and its
validator `free_enumerates_the_marked_claims` (`:427-441`) needs at least one
claim still marked `#[lid(free)]` in this crate's own registry to witness that
a marked claim is enumerated. Burn-down 3.5 has already taken every free mark
out of `lid-rs`'s own slices except six, all in one file
(`lid-rs/src/lid_rs_macros/spec.rs:45,51,58,65,71,78`, verified by grep — no
other `#[lid(free)]` struct attribute remains under `lid-rs/src`). The
witness was already moved there once, by hand, when the registry slice's own
reword (`7fea0ef`) used up the claim it had been pointing at: commit `87d71dc`
repoints it to `crate::lid_rs_macros::spec::DerivedSpecsCarryTheirDefinitionPath`
and states the PO decision this amendment now carries out — "3.5c removes the
last free mark in lid-rs, leaving no workspace claim to witness with, so a
claim-slice change must land first: free's behaviour validated over a
registry slice the test builds, not over the live `SPECS`." This amendment is
that change.

**Facts, verified against this branch before writing this document:**

- `pub fn free() -> impl Iterator<Item = &'static SpecMeta>` is three lines,
  `lid-rs/src/claim/mod.rs:87-89`; `fn is_free(meta: &SpecMeta) -> bool` is
  `:96-98`.
- `free_enumerates_the_marked_claims` is `lid-rs/src/claim/mod.rs:427-441`;
  its live-registry witness assertion is `:436-440`, naming
  `crate::lid_rs_macros::spec::DerivedSpecsCarryTheirDefinitionPath`.
- `SpecMeta { name, file, line, claim }` is `lid-rs/src/registry/mod.rs:5-21`;
  every field is `pub`, so a test in this crate can build one with a struct
  literal without a constructor. It derives only `Debug` — no `Clone`, no
  `PartialEq` — which a struct-literal-per-entry fixture does not need.
- `ClaimMeta { language, pattern, trigger, verb, negated, object, owner,
  templates }` is `lid-rs/src/claim/mod.rs:56-78`, every field `pub`,
  deriving `Debug, Clone, Copy, PartialEq, Eq`. `Language` (`:38-48`) and
  `Pattern` (`:18-34`) derive the same four, so a `ClaimMeta` literal is
  built entirely from `pub`, `Copy` parts.
- `SPECS` is `#[distributed_slice] pub static SPECS: [SpecMeta];`
  (`lid-rs/src/registry/mod.rs:40-41`); `free()`'s own body already calls
  `crate::SPECS.iter()` directly, so the static coerces to `&[SpecMeta]`
  wherever one is asked for.
- `cargo run -q -p cargo-lid-rs -- lld-check --slice claim` and
  `cargo clippy -q --all-targets -- -D warnings` both exit 0 on this branch
  before this amendment, confirming the slice resolves through the
  companion (`lid-rs-macros/Cargo.toml:28`, `companion = "lid-rs"`) and that
  no doc lint is already firing for this document to inherit.
- Phase 5's red set is the claims added since the last gate commit, by
  `struct <Name>` line: `TheRedSetIsTheClaimsAddedSinceTheBase`
  (`cargo-lid-rs/src/phase/spec.rs:400-405`). An empty red set is a named
  refusal, not a pass: `AnEmptyRedSetAfterAGateFailsTheRedCheck`
  (`spec.rs:430-434`), implemented by `require_red_set`
  (`cargo-lid-rs/src/phase/mod.rs:1793-1803`), which returns
  `Err(format!("no claim added since {base}: nothing for phase 5 to be red
  about"))` when the diffed set is empty. A doc-comment-only reword of an
  existing struct adds no `struct <Name>` line to that diff.

**The new leaf.** `pub fn free_in(specs: &[SpecMeta]) -> Vec<&SpecMeta>` in
`lid_rs::claim`, filtering the given slice with the existing `is_free`, in
order — `specs.iter().filter(|meta| is_free(meta)).collect()`. `Vec<&SpecMeta>`
rather than `impl Iterator<...>`: an `impl Trait` return cannot be
skeletoned (`todo!()` under it does not compile, the hidden type infers as
`!`), and `free_in`'s single input lifetime elides onto the borrowed output
without an explicit lifetime parameter. `free()` keeps its public signature
and becomes the composition

```rust,ignore
pub fn free() -> impl Iterator<Item = &'static SpecMeta> {
    free_in(&crate::SPECS).into_iter()
}
```

— two calls, no `match`, no `if`, satisfying the dispatch/work rule as a
leaf that is pure composition. `free_in` carries
`#[implements(spec::FreeInCarriesTheFreeEntriesOfTheGivenSlice)]`, the new
claim below; `free()` carries both that and its own existing
`#[implements(spec::FreeEnumeratesTheMarkedClaims)]`, unchanged — `free()` is
a second implementer of the new claim's requirement, instantiated with
`SPECS` as the given slice, so citing it there is what makes check 12's
mutation plan for `free()` run the new claim's validator as well as the old
one's.

**A new claim, not a reword.** An earlier draft of this amendment reworded
`FreeEnumeratesTheMarkedClaims` in place. Verifying that against the phase
machinery showed it cannot pass Phase 5, so it is rejected — see "Why a new
claim, not a reword in place" below. Instead, `free_in`'s requirement is a
new claim, `FreeInCarriesTheFreeEntriesOfTheGivenSlice`:

> When `` [`free_in`](crate::claim::free_in) `` is given a slice of
> `` [`SpecMeta`](crate::SpecMeta) ``, it shall carry each entry of that
> slice whose language is `Free`, in the slice's order.

**The double backticks above are this document's own, not the pasted claim's.**
This LLD is included at `lid_rs_macros::claim`'s own module doc
(`lid-rs-macros/src/claim/mod.rs:1`), where `crate::claim::free_in` and
`crate::SpecMeta` name nothing — those items live in the companion, `lid-rs` —
so the blockquote wraps each link in a code span to keep it inert here
(`RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -p lid-rs-macros`
confirmed: without the wrapping, both fail to resolve). Phase 2 pastes the
sentence, as the doc comment of the new struct, with the wrapping code-span
backticks removed from around each link, at which point the links are real
and resolve inside `lid-rs/src/claim/spec.rs`, exactly as every other claim
in that file already does.

This parses under check 13: `When` opens an event-driven clause closed at
the first comma, whose first link (`crate::claim::free_in`) is the trigger;
`carry` is a behaviour verb (`lid-rs-macros/lexicon.toml`'s sixteen, "hold
the named part or value, so a reader of the result finds it there"), so no
object link is required and none is forced into the sentence.

**Why a new claim, not a reword in place.** Phase 5's red set is *the
claims added since the last gate commit*, found by diffing the slice's own
claims file: `TheRedSetIsTheClaimsAddedSinceTheBase`
(`cargo-lid-rs/src/phase/spec.rs:400-405`) — "the red set shall be those of
the slice's registered claims whose `struct <Name>` line is an added line of
`git diff <base>`" — and an empty result is not a pass but a named refusal,
`AnEmptyRedSetAfterAGateFailsTheRedCheck` (`spec.rs:430-434`), implemented by
`require_red_set` (`cargo-lid-rs/src/phase/mod.rs:1793-1803`): `if
red.is_empty() { Err(format!("no claim added since {base}: nothing for
phase 5 to be red about")) }`. Rewording `FreeEnumeratesTheMarkedClaims`'s
doc comment in place changes no `struct <Name>` line — the struct
declaration itself is untouched, only the lines above it — so `git diff`
against the last gate commit shows no added `struct` line for it, the red
set stays whatever else this change adds (nothing else, for a documentation
plus one-new-function change), and Phase 5 refuses outright before any
fixture is even considered. A rename with a `#[deprecated]` alias was also
considered and rejected: `FreeEnumeratesTheMarkedClaims`'s own meaning is
not changing (below), so a rename pays the alias-and-cascade cost check 14's
own naming discipline exists to *avoid* paying when nothing requires it. A
new struct is what actually lands an added `struct <Name>` line in the diff,
giving Phase 5 real red against `free_in`'s `todo!()`.

**`FreeEnumeratesTheMarkedClaims` is unchanged, and stays cited on `free()`.**
Its sentence — "When `free` is called, it shall carry each `SpecMeta` in
`SPECS` whose language is `Free`, in registry order" — is still exactly
true: `free()` still enumerates the marked claims of `SPECS`, now by
composing `free_in`. Nothing about what the claim says has changed, so
nothing about its doc comment or its struct needs to.

**The two validators.** A new test, named for the new claim,
`free_in_carries_the_free_entries_of_the_given_slice`, builds a two-entry
slice, one free and one controlled, and asserts that `free_in` returns
exactly the free one:

```rust,ignore
let free_meta = SpecMeta {
    name: "free_witness",
    file: "test",
    line: 0,
    claim: ClaimMeta {
        language: Language::Free,
        pattern: Pattern::Ubiquitous,
        trigger: "",
        verb: "",
        negated: false,
        object: "",
        owner: "",
        templates: &[],
    },
};
let controlled_meta = SpecMeta {
    name: "controlled_witness",
    file: "test",
    line: 0,
    claim: ClaimMeta {
        language: Language::Controlled,
        pattern: Pattern::Ubiquitous,
        trigger: "x",
        verb: "be",
        negated: false,
        object: "",
        owner: "",
        templates: &["*"],
    },
};
let built = [controlled_meta, free_meta];
let picked: Vec<&str> = free_in(&built).iter().map(|meta| meta.name).collect();
assert_eq!(picked, vec!["free_witness"]);
```

This is red against `free_in`'s `todo!()` skeleton, and it is red for the
right reason: a body that ignored its argument and answered from `SPECS`
instead — the exact shape of implementation the old, `SPECS`-only assertion
could never have distinguished from a correct one — fails it, because
neither `"free_witness"` nor `"controlled_witness"` is a name `SPECS`
carries. `SpecMeta`, `ClaimMeta`, `Language`, and `Pattern` are already
`pub` and already constructible by literal (Facts above), so the fixture
needs no new door opened into the registry.

`free_enumerates_the_marked_claims`, the existing validator, keeps only the
consistency assertion — `free().map(name) == SPECS.iter().filter(is_free)
.map(name)` — and drops both the live-registry witness assertion (the one
`87d71dc` repointed, and the one burn-down 3.5c would leave with nothing to
point at) and the self-non-membership assertion (a fact about this claim's
own registration, not about what `FreeEnumeratesTheMarkedClaims` itself
states, and not needed to keep the assertion meaningful). **This is not
vacuous by construction**: `free()`'s output and the registered filter are
two independent expressions over `SPECS` — one goes through
`free_in`/`is_free`, the other filters `meta.claim.language == Language::Free`
directly — and a divergence between them (a broken `free_in`, a filter
condition that drifted, a composition that reads the wrong slice) fails the
assertion whatever the count, including zero. What Deferred 8 below names is
a narrower, empirical fact about this workspace's *current* state, not a
flaw in the assertion's structure: once burn-down 3.5c removes lid-rs's last
six free marks, a mutant that only changes what `free()` returns when
`SPECS` already has no free entries becomes indistinguishable from a correct
answer, because both sides of this same independent comparison are then
computing over a registry with nothing to disagree about — the state has
become the trivial case, not the check.

**Phases.** 1 (this amendment) → 2 (add
`FreeInCarriesTheFreeEntriesOfTheGivenSlice` to the claims file with the
sentence above; `FreeEnumeratesTheMarkedClaims` is untouched) → 3 (skeleton:
`free_in` added beside `free` with `todo!()`, citing the new claim;
`free()`'s existing body is left as it is today, since a working `free()`
beside an unreachable `todo!()` compiles and Phase 3 asks nothing else of
it; `free()` gains the new claim's citation alongside its existing one) → 5
(add `free_in_carries_the_free_entries_of_the_given_slice`, confirm red
against `free_in`'s `todo!()`; trim `free_enumerates_the_marked_claims` to
the consistency assertion alone in the same commit — that edit needs no red
confirmation of its own, since the assertion it keeps was already true and
stays true throughout) → 6 (implement `free_in`'s body; swap `free()`'s body
to `free_in(&crate::SPECS).into_iter()` in the same commit, since a `free()`
still reading `SPECS` directly beside a working `free_in` is two answers to
one claim) → 7 (gate and commit). No skeleton conflict with the "pin, then
swap" sequence above: that sequence governs
`derive_spec`/`expansion`/`validator_name`, none of which this amendment
touches.

## Burn-down: the shape ramp's two rule-B findings are crate-visible

**Amendment 2026-09-23, shape ramp burn-down.** `cargo run -q -p cargo-lid-rs
-- shape 2>&1 | grep 'lid-rs-macros/src/claim/'` reports sixteen findings for
this slice; two are rule B (check 16, "Opaque public surface"): `expansion`
(`lid-rs-macros/src/claim/mod.rs:125`) and `validator_name` (`:320`). The
other fourteen — four rule A (`at_most_once`, `object`, `opener`,
`pattern_path`) and ten rule V (`&str`/`String` spacing) — are **out of
scope**: rule A needs restructuring under the dispatch/work rule, rule V
needs Stage 4's noun types, neither this amendment's business.

**PO ruling: `pub` → `pub(crate)` on both, not `#[leaf]`.**

(a) Rule B reads syntactic visibility only. `is_public`
(`lid-rs-shape/src/verdict.rs:58-59`) is `matches!(vis,
syn::Visibility::Public(_))` — a straight token match on the declaration, not
a reachability question — so `pub(crate)` (`syn::Visibility::Restricted`) is
not public to it, and stops being reported.

(b) `lid-rs-macros` is `proc-macro = true`
(`lid-rs-macros/Cargo.toml:15-16`), and `mod claim;` is private
(`lid-rs-macros/src/lib.rs:5`, no `pub`). Neither function was ever public
surface: a proc-macro crate exports only the `#[proc_macro_derive]` and
`#[proc_macro_attribute]` items `lib.rs` declares (`derive_spec`,
`derive_outcome`, `implements`, `validates`, `implements_module`, `flow`,
`leaf`, `spec`), and `claim::expansion`/`claim::validator_name` sit two
module levels below a private `mod`. `pub(crate)` states their real
visibility and changes no API — this crate has none beyond the macros
themselves.

(c) `#[leaf]` is impossible here, for the reason the module's own doc already
states (`lid-rs-macros/src/claim/mod.rs:8-9`): "a proc-macro crate links into
no binary, so it registers nothing and can cite nothing, and its
implementation edges are hand-authored at the re-export in `lid-rs`'s crate
root." `leaf` is `lid_rs_macros::leaf`, defined in this very crate; applying
it to an item inside the crate that defines it is not how a proc-macro
crate's own attribute macros work, and `lid_rs::leaf` (the re-export
`lid-rs/src/lib.rs:57` pins with) would need `lid-rs-macros` to depend on
`lid-rs`, which depends on `lid-rs-macros` — the cycle the module doc
above is written to avoid.

**Call sites, verified within the crate.** `grep -rn` over
`lid-rs-macros/src/` for both names outside `claim/mod.rs` itself finds
exactly two, both inside the crate: `crate::claim::expansion(&item)`
(`expand.rs:48`, `derive_spec`'s body) and
`crate::claim::validator_name(ident, paths)` (`expand.rs:233`, inside
`expand::citation`'s `Verb::Validates` arm). Both callers are private
functions in the same crate (`expand.rs` is `mod expand;`, also unlisted in
`lib.rs`'s re-exports); neither needs more than crate visibility.

**Claim links: none through rustdoc, several through `claim_edge!`.** Grep
for `` [`expansion`] `` / `` [`validator_name`] `` (real rustdoc intra-doc
link syntax) across the workspace finds three hits, all inside
`claim/mod.rs` itself (`:36`, `:55`, `:191`) — doc comments on the *private*
items `Pattern`, `Parts` and `free_mark` linking their sibling `expansion`,
never a link arriving from outside the module or from a `spec.rs`. Neither
function carries `#[implements]`: **no function in this crate can**, for the
same cycle as (c) — `#[implements]` is `lid_rs::implements`, and this crate
cannot depend on `lid_rs`. Instead, `lid-rs/src/claim/spec.rs`'s claims are
linked to their implementation by the hand-expanded `claim_edge!` macro
(`lid-rs/src/lib.rs:119-133`, the bootstrap canary CLAUDE.md names), which
registers an `Edge` from a `$spec:path` to an `$item:literal` **string**, not
a compiler-resolved reference — `lid-rs/src/lib.rs` cites
`"lid_rs_macros::claim::expansion"` eleven times (`:168-197`, e.g.
`TheRegistrationCarriesTheClaimsParts`, `AFreeClaimCompilesWhateverItsText`,
`TheProjectLexiconIsIncludedInTheExpansion`) and
`"lid_rs_macros::claim::validator_name"` five times (`:174-178`, e.g.
`AMisnamedValidatorFailsToCompile`, `AValidatorIsNamedForAnyOneCitedClaim`).
Being a string literal rather than a doc link, `claim_edge!` cannot produce a
`rustdoc::private_intra_doc_links` warning regardless of the cited item's
visibility — confirmed empirically below.

**Rejected: `#[leaf]`.** Impossible, reason (c).

**Rejected: teaching rule B effective visibility (reachability through
private modules).** That is name resolution — walking from a `pub fn` up
through `mod claim;`'s own visibility to decide what is reachable from
outside the crate — which README constraint 2 forbids the shape pass: it
classifies one item's tokens and resolves nothing. Rule B's syntactic
reading is the reason it fires here at all; teaching it resolution would
fix this finding by building the machinery constraint 2 rules out.

**Rejected: leaving them `pub`.** This is the status quo the finding
objects to: it reports surface that does not exist. Neither function is
reachable from outside `lid-rs-macros`, let alone from outside the crate's
private `mod claim;`; `pub` overstates that by two levels.

**The claim LLD's own Shape table states no visibility, so no row breaks.**
Its rows write the fully-qualified path form, `` `lid_rs_macros::claim::expansion` ``
and `` `lid_rs_macros::claim::validator_name` `` (below, "Shape" table), never
`pub fn ...` — `pub` appears in no first cell. `ShapeAgrees`
(`cargo-lid-rs/src/lld_review/mod.rs:994`) confirms this is moot regardless,
the same finding the trace and validate burn-downs recorded: it compares a
row's `Fragment` against a `Signature` with no visibility field at all. No
row is affected by this amendment.

**Verified before writing this document.** Both functions were changed to
`pub(crate) fn` in `lid-rs-macros/src/claim/mod.rs` (no other line touched —
same line count, so no citation-line shift and no `trace.md` regen needed).
`cargo check -q --all-targets` exited 0. `cargo clippy -q --all-targets -- -D
warnings` exited 0. `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo
doc -q --no-deps --document-private-items -p lid-rs-macros -p lid-rs` exited
0 with empty stderr — no `private_intra_doc_links` warning, confirming the
three intra-module links above tolerate the narrower visibility and the
`claim_edge!` citations, being strings, were never at risk. `cargo test -q -p
lid-rs --lib 2>&1 | grep 'test result'` reported `118 passed; 0 failed; 1
ignored` — unchanged, since no citation line moved. `cargo run -q -p
cargo-lid-rs -- shape` exited 0 and rewrote `lid-rs-macros/docs/intent/shape.md`
to read `| claim | warn | 16 |` (was `| claim | warn | 18 |`) with `| claim |
0 |` unchanged in the Pinned table — narrowing visibility pins nothing. A
fresh `cargo run -q -p cargo-lid-rs -- shape 2>&1 | grep
'lid-rs-macros/src/claim/'` printed only the four out-of-scope rule-A lines
and ten out-of-scope rule-V lines — no rule-B finding left under this
slice's path. Both files were then restored with `git checkout --`.

**No claim changes, no behaviour change.** Both functions' bodies, callers
and (absent, per above) citations are unchanged; only the visibility keyword
moves. The Shape table below is unchanged: its rows already describe these
functions' behaviour and state no visibility for any item to update.

**Phases.** 1 (this amendment) → 7 (narrow both functions to `pub(crate)`,
run the gate, commit; no Phase 2 claim edits — no claim's text or citation
changes — no Phase 3 skeleton, no Phase 5 red set).

**This slice cannot flip to `deny` while it does.** `claim`'s four rule-A and
ten rule-V findings survive this amendment untouched — they need the
dispatcher restructuring and Stage 4's noun types named above, both later
work. `claim` stays under the workspace's `warn` default (it is not listed
in `[workspace.metadata.lid_rs.shape.slices]`) until those findings clear
too.

**Deferred / Open Questions.** Rule B's syntactic `pub` over-reports any
`pub fn` inside a private module: `is_public` never asks whether the
enclosing module (or a chain of them) is itself reachable, so a function
`pub` only to satisfy its private parent's internal wiring reads as opaque
public surface it never was. This amendment's own evidence is an instance —
`mod claim;` is private, so both functions were `pub` to nothing. Other
slices may hold the same false positive; per the rejection above, the
source-level remedy is the same one applied here, `pub(crate)` (or narrower),
not a change to the rule.

## Three roles: actor, subject, object

**Amendment 2026-09-23, step 2 of the three-role work.** The owner's decision
of 2026-09-23 (`d6fd5eb`; README §3.5, §4.7) splits what this slice recorded
as one *trigger* into three roles: the **actor**, an operation, marked `fn@`,
`derive@`, `macro@` or `method@`; the **subject**, a noun, linked without an
operation mark; and the **object**, whose form the verb's template decides —
none, a type, or a variant. E1 (check 21) is keyed to the *failure* verbs,
whose template binds `{owner}`, and no longer to the unwanted pattern. This is
the second of six steps. Step 3 is a scripted migration adding the marks to
about 440 operation links; step 4 re-scopes the noun assertion to subjects,
which is what rejects an unmarked function link, as `E0573`; step 5 splits
conformance's S2 into S2-op and S2-noun. So **this change rejects nothing
that compiles today**: it fixes the link reading, records the roles, and moves
E1's key. Every rejection that depends on the marks is step 3's or step 4's.

### Facts, verified against `d6fd5eb` before writing

| Fact | Where |
|---|---|
| `link` takes the first `[` anywhere — inside backticks too — then the first `]`, then a parenthesised path up to the first `)` | `lid-rs-macros/src/claim/mod.rs:607-629` (`brackets` `:614-616`, `paren` `:621-623`) |
| A target is kept as written, disambiguator and all | `mod.rs:607-610`; 53 held triggers read `derive@crate::Spec` (Measurements) |
| `(crate::f())` is cut at the first `)`, leaving `crate::f(` | `mod.rs:621-623` |
| `owner` keeps whatever precedes the last `::`, so `variant@crate::AuthError::Backend` yields `variant@crate::AuthError` | `mod.rs:589-595` |
| E1's emission parses owner and object with `syn::parse_str::<Path>` and emits nothing when either fails, so a `variant@` object is silently unbound | `lid-rs-macros/src/expand.rs:85-102` |
| Which claims carry E1's parts is decided by the pattern: `Pattern::Unwanted` and a non-empty owner | `mod.rs:179-183` |
| A shape verb — any template that is not `*` — requires an object link, and every verb records the first link after it | `mod.rs:576-584`; `lexicon.rs:114-116` |
| The trigger must be a link in the clause | `mod.rs:389` |
| `ClaimMeta` is eight `pub` fields, built by struct literal | `lid-rs/src/claim/mod.rs:56-78` |
| The `CLAIM` dump line carries name, verb, trigger and templates; conformance reads the name and the trigger, and matches the trigger's last `::` segment | `lid-rs/src/graph/mod.rs:232-238`; `cargo-lid-rs/src/conformance/mod.rs:186-206`, `:223-225`, `:380-389` |
| Slice 19's four E1 claims are keyed to the pattern; two are kept by this module's `unwanted` through hand edges | `lid-rs/src/outcome/spec.rs:140-171`; `lid-rs/src/lib.rs:244-247` |
| E2's claimed owners are filtered by the pattern too | `lid-rs/src/outcome/mod.rs:133` |
| No production enum derives `Outcome`: only fixtures do, and the canary implements it by hand | `git grep -E 'derive\([^)]*Outcome' -- '*.rs'` finds `lid-rs/tests/ui/outcome/` alone; `lid-rs/src/outcome/canary.rs:35` |
| The base binds `{owner}` in `reject` alone and `{object}` in `return` alone; `fail` and `refuse` are `*` | `lid-rs-macros/lexicon.toml:12-18`, `:40-50` |

### Measurements

**Method.** `LID_DUMP=1 cargo test -p <crate> --lib registry_dump_for_tooling
-- --nocapture`, in each of the five crates that invoke `intent_graph!()`,
gave 863 distinct `SPEC` and `CLAIM` lines: the registry as the real derive
parsed it, 559 of them controlled. The doc lines above each `#[derive(Spec)]`
at the dumped `file:line` were then parsed by a replica of `parse`, and the
replica agreed with the dump's verb and trigger on all 559 — which is what
licenses reading objects and owners from it, parts the dump does not carry.
The claims of the fixtures under `lid-rs/tests/ui/` were read the same way.

**The verbs in use.** The 559 held claims use ten verbs, all `*`: `be` 267,
`carry` 136, `name` 40, `fail` 40, `refuse` 39, `report` 16, `run` 12, `end` 4,
`equal` 3, `stop` 2. None uses `return`, `reject`, `emit` or `log`, and none
opens with `If`.

**E1 by verb.** Of the 79 `fail` and `refuse` claims, all event-driven, 73
have no link after the verb and 6 have one that names no variant; none has an
owner.

- Keyed to the verbs with the lexicon as it is, E1 emits **0** assertions
  over the held claims and fails **0**: the one failure verb, `reject`, is
  used by none.
- With `fail` and `refuse` given `-> Result<_, {owner}>`, E1 still emits 0,
  and **all 79 fail check 13** — 73 with no object, 6 with an object that is
  no variant. So the lexicon's tables do not change here (Deferred 11).
- Keyed instead to a non-empty owner as the derive records it today, E1 would
  emit for **32** held claims — `be`, `carry` and `name` claims whose object is
  a variant path such as `crate::claim::Language::Free` — and all 32 would fail
  `E0277`, since no production enum derives `Outcome`. That is why the owner
  is recorded for a failure verb only.
- Among the fixtures, the verb key moves three: `pass/parts.rs`'s `reject`
  claim starts emitting a bound, so its enum must exist and derive `Outcome`;
  slice 19's `fail/underived.rs` and `fail/variant.rs`, whose verb is `report`,
  would stop failing.

**Check 13's new rules, over the 559 held claims.** *Neither actor nor
subject*: **0**. Every held claim's first clause link is `derive@`-marked (53,
an actor) or unmarked (506, a subject); 510 have a subject, 53 an actor, 4
both, and all 53 actors stand in the clause. *An object not in its verb's
form*: **0**, since no held claim uses a verb that binds a placeholder. Both
therefore land at error, each in the place of the rule it replaces. What they
reject today is fixtures written to fail, in `fail/links.rs`, whose messages
change.

**What the recording changes, with no compile effect.** 121 held claims'
`object` empties, a link after a verb that takes no object no longer being
recorded — `be` 50, `carry` 45, `report` 12, `name` 7, `refuse` 6, `equal` 1 —
and 32 of them lose an owner. 53 triggers lose their `derive@`, which leaves
conformance's noun, the last segment, unchanged. Four held claims hold a `[`
inside backticks after the verb that today's reading takes as a link; all four
are `be` claims, so their object empties either way.

### What changes

1. **The link reading.** A `Link` — its target and its operation mark —
   replaces the string `link` returns: `[` sought outside backticks, the
   parenthesised path read to the `)` that closes it, the disambiguator and the
   call suffix stripped, the mark read from the four prefixes. This fixes the
   three defects the facts name, and the fourth the census found.
2. **The roles.** `Parts` and `ClaimMeta` gain `actor` and `subject`;
   `trigger` stays for the transition, as the first link in the head with its
   marks stripped — the clause's first link on every claim that compiled
   before. The neither
   rule replaces the trigger-link rule.
3. **The object's form.** `Verb::form` replaces `Verb::is_shape`, and
   `response_object` replaces `object`: no object for a verb binding no
   placeholder, a link for a type verb, a variant path for a failure verb, and
   the owner recorded for a failure verb only.
4. **E1 by verb.** `unwanted` keys on a non-empty owner — exactly a failure
   claim — and drops the pattern. `Expansion`, `Unwanted` and `expand.rs` do
   not change: E1's emission reads the same two strings, now always paths, so
   `named_variant`'s silent `None` no longer arises for a failure claim.
5. **The lexicon file does not change.** Only its reading does.

### Claims

A rename is Phase 8's: the struct takes the new name and sentence, and a
`#[deprecated]` alias keeps the old name for one step, never chained. Every
claim below is validated by the base harness,
`the_registration_carries_the_claims_parts`, through a fixture that is red
before the swap for its own reason — the last column — and is kept, through a
hand edge in `lid-rs/src/lib.rs`, by the item in the third.
`AFailureVerbWithoutAVariantObjectFailsToCompile` is cited by the lexicon
harness, `a_member_finds_its_workspaces_lexicon`, as well, since its fixture
member is read there.

| Claim | Status | Kept by | Red before the swap because |
|---|---|---|---|
| `AClaimWithNeitherActorNorSubjectFailsToCompile` | renames `ATriggerClauseWithoutALinkFailsToCompile`: an actor in the ‹system› slot now suffices | `roles` | `fail/links.rs`'s three messages change, and `fail/roles.rs`'s *When the run ends, the* `` [`Store`] `` *shall stop.* fails today under the trigger rule's message, not this one's; a `pass` claim whose only link is an actor in the slot fails today |
| `AVerbBindingNoPlaceholderRecordsTheEmptyObject` | renames `NoLinkAfterABehaviourVerbLeavesTheObjectEmpty`: whatever follows the verb | `response_object` | `pass/parts.rs`'s negated `carry` records `Entry` today |
| `AnObjectIsTheFirstLinkAfterAVerbThatBindsOne` | renames `TheObjectIsTheFirstLinkAfterTheVerb`: a verb binding a placeholder only | `response_object` | through the row above only: what changed is what a verb binding nothing records, and that is the row above's fixture, in the same harness |
| `AVerbBindingObjectWithoutAnObjectLinkFailsToCompile` | renames `AShapeVerbWithoutAnObjectLinkFailsToCompile`: `emit` and `log` need none | `typed` | `fail/links.rs`'s message changes; a `pass` `emit` with no object fails today |
| `AFailureVerbsOwnerIsItsObjectLessTheLastSegment` | renames `TheOwnerIsTheObjectTargetWithItsLastSegmentRemoved`: a failure verb only | `variant`, `Link::owner` | a `variant@`-marked object's owner reads `variant@crate::AuthError` today |
| `ALinkWithAPathTargetsThePathLessItsMarks` | renames `ALinkWithAPathTargetsThePath`: the path read to the `)` that closes it, less its disambiguator and its `()` or `!` | `Link::first`, `Link::read` | `` [x](derive@crate::Spec) `` records `derive@crate::Spec` today, and `(crate::f())` records `crate::f(` |
| `ABareLinkTargetsItsBacktickedTextLessItsMarks` | renames `ABareLinkTargetsItsBacktickedText`: the backticked text less its `()` or `!` and its disambiguator | `Link::first`, `Link::read` | `` [`f()`] `` records `f()` today |
| `ABracketInsideBackticksOpensNoLink` | new | `Link::first` | a clause holding `` `[x]` `` before its link records `x` today |
| `ADisambiguatorIsNotPartOfTheTarget` | new: an exclusion, not the whole target | `Link::read` | a `derive@crate::Spec` trigger is recorded whole today |
| `ACallOrMacroSuffixIsNotPartOfTheTarget` | new: an exclusion, not the whole target | `Link::read` | `(crate::f())`, `` [`f()`] `` and `` [`m!`] `` record `crate::f(`, `f()` and `m!` today |
| `TheActorIsTheFirstOperationLinkInTheHead` | new | `actor` | each of the four prefixes, and an actor in the slot, read the empty actor hand commit A emits. `` [`f()`] `` in the head must read an empty actor too: green before the swap, since A emits every actor empty, and there to fail an actor rule that takes rustdoc's `()` for a prefix |
| `TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation` | new | `subject` | a `struct@` link, and an unmarked link after an actor, read the empty subject; `fail/roles.rs`'s unmarked link in the ‹system› slot of a `When` claim is the fixture that holds the subject to the clause, since a `roles` seeking it in the whole head compiles that claim |
| `AFailureVerbWithoutAVariantObjectFailsToCompile` | new | `variant`, `Verb::form` | `fail/forms.rs`'s `reject` of a type compiles today; the fixture member `both_placeholders` compiles today |
| `AVerbBindingNoOwnerRecordsTheEmptyOwner` | new | `typed` | `pass/parts.rs`'s `return` of `Language::Free` records an owner today |
| `AFailureVerbCarriesTheOutcomeBoundWhateverThePattern` | new | `unwanted` | `fail/forms.rs`'s event-driven `reject` of an underived enum's variant compiles today; a `pass` one's `CLAIMED_OWNERS` entry is missing today |
| `AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound` | new | `unwanted` | a `pass` unwanted `report` claim naming an underived enum's variant fails `E0277` today |
| `TheTriggerIsTheFirstLinkInTheClause` | reworded in place, no rename: *the opener's clause* becomes *its head* | `roles` | the actor-only `pass` fixture — a `When` claim whose one link is an actor in the ‹system› slot, whose trigger is that actor — fails to compile today |
| `AUbiquitousTriggerIsTheFirstLinkInTheSubject` | reworded in place, no rename: *the subject* becomes *its head*, since *subject* is now a role | `roles` | none of its own: a ubiquitous claim's head is its clause, so no fixture separates the two wordings |
| `AClaimOutsideTheUnwantedPatternCarriesNoOutcomeBound` (slice 19) | retired, false once the key moves: a `#[deprecated]` alias of the row above, by hand commit B | — | — |

The sentences, as Phase 2 writes them in `lid-rs/src/claim/spec.rs` (a text
fence here, so their links stay inert in this crate's documentation):

```text
AClaimWithNeitherActorNorSubjectFailsToCompile
  When the claim of a struct deriving [`Spec`](derive@crate::Spec) holds neither a link that
  would be its actor nor a link that would be its subject, compilation shall fail naming the
  words before `shall`.
AVerbBindingNoPlaceholderRecordsTheEmptyObject
  When the verb in the claim of a struct deriving [`Spec`](derive@crate::Spec) has no template
  that binds `{object}` or `{owner}`, the `object` of its [`ClaimMeta`](crate::claim::ClaimMeta)
  shall be empty whatever follows the verb.
AnObjectIsTheFirstLinkAfterAVerbThatBindsOne
  When the verb in the claim of a struct deriving [`Spec`](derive@crate::Spec) has a template
  that binds `{object}` or `{owner}`, the `object` of its [`ClaimMeta`](crate::claim::ClaimMeta)
  shall be the target of the first link after the verb.
AVerbBindingObjectWithoutAnObjectLinkFailsToCompile
  When the verb in the claim of a struct deriving [`Spec`](derive@crate::Spec) has a template
  that binds `{object}` and none that binds `{owner}` and no link follows the verb, compilation
  shall fail naming the verb.
AFailureVerbsOwnerIsItsObjectLessTheLastSegment
  When the verb in the claim of a struct deriving [`Spec`](derive@crate::Spec) has a template
  that binds `{owner}`, the `owner` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be the
  `object` target with its last segment removed, as written.
ALinkWithAPathTargetsThePathLessItsMarks
  When a link in the claim of a struct deriving [`Spec`](derive@crate::Spec) carries a
  parenthesised path, the target the derive records for it shall be that path, read to the `)`
  that closes it, less its disambiguator and its `()` or `!`.
ABareLinkTargetsItsBacktickedTextLessItsMarks
  When a link in the claim of a struct deriving [`Spec`](derive@crate::Spec) is a backticked
  name in brackets with no parenthesised path, the target the derive records for it shall be
  the backticked name less its `()` or `!` and its disambiguator.
ABracketInsideBackticksOpensNoLink
  When the claim of a struct deriving [`Spec`](derive@crate::Spec) holds a `[` inside
  backticks, the derive shall not carry a link opened by it.
ADisambiguatorIsNotPartOfTheTarget
  When a link's target in the claim of a struct deriving [`Spec`](derive@crate::Spec) opens
  with lower-case letters and `@`, the target the derive records for it shall not carry those
  letters or that `@`.
ACallOrMacroSuffixIsNotPartOfTheTarget
  When a link's target in the claim of a struct deriving [`Spec`](derive@crate::Spec) ends in
  `()` or `!`, the target the derive records for it shall not carry that `()` or `!`.
TheActorIsTheFirstOperationLinkInTheHead
  When the claim of a struct deriving [`Spec`](derive@crate::Spec) parses, the `actor` of its
  [`ClaimMeta`](crate::claim::ClaimMeta) shall be the target of the first link before `shall`
  whose written target opens with `fn@`, `derive@`, `macro@` or `method@`, and empty where
  there is none.
TheSubjectIsTheFirstLinkInTheClauseNotMarkedAsAnOperation
  When the claim of a struct deriving [`Spec`](derive@crate::Spec) parses, the `subject` of its
  [`ClaimMeta`](crate::claim::ClaimMeta) shall be the target of the first link in its clause
  whose written target opens with none of `fn@`, `derive@`, `macro@` and `method@`, a
  ubiquitous claim's clause being its words before `shall`, and empty where there is none.
TheTriggerIsTheFirstLinkInTheClause (reworded in place)
  When the claim of a struct deriving [`Spec`](derive@crate::Spec) opens with one of the four
  openers, the `trigger` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be the target of
  the first link in its head, the words before `shall`.
AUbiquitousTriggerIsTheFirstLinkInTheSubject (reworded in place)
  When the claim of a struct deriving [`Spec`](derive@crate::Spec) is ubiquitous, the `trigger`
  of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be the target of the first link in its
  head, the words before `shall`.
AFailureVerbWithoutAVariantObjectFailsToCompile
  When the verb in the claim of a struct deriving [`Spec`](derive@crate::Spec) has a template
  that binds `{owner}` and the first link after the verb is absent or targets no Rust path
  ending in two capitalised segments, compilation shall fail naming the verb.
AVerbBindingNoOwnerRecordsTheEmptyOwner
  When the verb in the claim of a struct deriving [`Spec`](derive@crate::Spec) has no template
  that binds `{owner}`, the `owner` of its [`ClaimMeta`](crate::claim::ClaimMeta) shall be
  empty.
AFailureVerbCarriesTheOutcomeBoundWhateverThePattern
  When the verb in the claim of a struct deriving [`Spec`](derive@crate::Spec) has a template
  that binds `{owner}`, the derive's expansion shall carry a const block bounding the claim's
  `owner` on [`Outcome`](crate::outcome::Outcome), whatever the claim's
  [`Pattern`](crate::claim::Pattern).
AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound
  When the verb in the claim of a struct deriving [`Spec`](derive@crate::Spec) has no template
  that binds `{owner}`, the derive's expansion shall not carry a const block bounding an owner
  on [`Outcome`](crate::outcome::Outcome), whatever the claim's
  [`Pattern`](crate::claim::Pattern) and whatever its links name.
```

**The two link claims are renamed, not reread.** As gated,
`ALinkWithAPathTargetsThePath` and `ABareLinkTargetsItsBacktickedText`
(`lid-rs/src/claim/spec.rs:83-93`) say the target is the path and the
backticked name, marks and all, which the two mark claims above contradict for
`` [x](derive@crate::Spec) `` and `` [`f()`] ``. Each renamed claim states the
whole recorded target for its link form, both strips named; the two mark
claims state only what a recorded target excludes, over both forms, and are
the ones `Link::read` is cited for alone. So each link has one recorded
target, stated once: `(fn@crate::f())` records `crate::f` by
`ALinkWithAPathTargetsThePathLessItsMarks`, and the mark claims say only that
`crate::f` holds no `fn@` and no `()`, which it does not.

**The two trigger claims are reworded in place, the wording-only
precedent.** Each said *the first link in the opener's clause* or *in the
subject*, and *subject* now names a role. Both now say *the first link in its
head*. The meaning is unchanged over every claim that compiled before this
change: each held a link in its clause, and the clause opens the head, so the
head's first link was the clause's. What is new is the claim that compiled
only now, whose one link is an actor in the ‹system› slot: its trigger is that
actor, and the actor-only `pass` fixture is cited on the two trigger claims to
say so. Both retire at step 5 (Deferred 9).

**Unchanged, and still true.**
`TheOwnerIsEmptyForAnObjectWithoutAVariant`, which slice 19's claims link; and
slice 19's three other E1 claims, which read *an unwanted claim with a
non-empty owner* and so now read an unwanted failure claim, which is bounded.

**Would an empty body or a constant satisfy one?** Two are answered by a
constant in their own arm, and that is their content:
`AVerbBindingNoPlaceholderRecordsTheEmptyObject` and
`AVerbBindingNoOwnerRecordsTheEmptyOwner`. Each is paired with the claim for
the other arm of the same decision — `AnObjectIsTheFirstLinkAfterAVerbThatBindsOne`
and `AFailureVerbsOwnerIsItsObjectLessTheLastSegment` — whose fixtures a
constant fails. The two mark claims are exclusions, which the empty target
satisfies; each is paired with the renamed link claim of the same strip, which
states the whole target and which the empty target fails. Every other claim
names two inputs its fixtures hold to two different answers: a marked and an unmarked link, an actor and no actor, a
failure verb and another verb on the same underived enum.

### Shape — every new or changed row, classified

F3 to F6 read the arguments of a body's outermost calls only, and never the
receivers a chain is written on (`lid-rs-shape/src/rule.rs:132-212`), so a
body that is one chain ending in an argument-free call is flow whatever
closures its receivers hold. That is why `owner`, `first_word` and
`capitalised` carry rule V today, and it is the reading used below. A leaf is
named by the lowest-numbered rule it fails (`lid-rs-shape/src/verdict.rs:37-43`),
and F3 rejects a closure or a literal passed as an argument before F4 or F5
is asked, so a body whose outer call takes one is an F3 leaf. The bodies named
are the ones the design implies, not ones chosen for a verdict.

| Item | Change | Body the design implies | F1–F6 | A / B / V |
|---|---|---|---|---|
| `Link::first` | new; replaces `link` and `brackets` | binds the `[` found outside backticks, then its `]`, then the target | leaf, F3: a literal argument | none: arity 0, private |
| `enclosed` | new; replaces `paren` | binds `strip_prefix('(')?`, then the `)` that closes it | leaf, F3: a literal argument | none |
| `Link::read` | new | a struct literal of the stripped path, the mark and the rest | leaf, F1 | none |
| `Link::next` | new | `Link::first` over the text after the link | flow | none: its one parameter is the receiver |
| `Link::owner` | new; replaces `owner` | one chain over the path | flow | none: receiver only, so `owner`'s rule-V finding goes |
| `Link::names_variant` | new | a non-empty owner and a path that parses, joined by `&&` | leaf, F1 | none |
| `actor`, `subject` | new | `successors(…).find(closure)` | leaf, F3: a closure argument | none |
| `roles` | new | a `let` binding the three readings as a struct literal, then a two-way `if` between the failure and `Ok` | leaf, F1: a `let` bound to no call | none: arity 2 |
| `response_object` | new; replaces `object` | one `match` over the three forms | leaf, F3 | **A, 3 kinds**: `object`'s finding, moved with its decision rather than added |
| `typed`, `variant` | new | `….ok_or_else(closure)` | leaf, F3: a closure argument | none |
| `lexicon::Verb::form` | new; replaces `Verb::is_shape` | the templates' forms, their maximum, `Absent` for none | flow | none: receiver only |
| `lexicon::Template::form` | new | a two-arm `match`, one arm a path | leaf, F2 | none: arity 2 |
| `lexicon::placeholder_form` | new | a two-arm `match` on the placeholder's name | leaf, F2 | none: arity 2 |
| `unwanted` | the condition only | `….then(closure)` | leaf, F3: a closure argument | none, as today |
| `parse`, `claim_meta`, `free_claim` | gain the roles | as today | leaf | none, as today |
| `Roles`, `Link`, `Object`, `lexicon::Form` | new types | no body: fields, or variants | not classified: the pass reads functions | none; `Form` is `pub(crate)`, the rest private |

Rule B cannot fire: every new function is private or `pub(crate)`, and
`lexicon.rs` is no slice's `mod.rs`. The slice's count goes from 16 (4 A, 12 V) to 15: `owner`'s
V goes, and `object`'s A moves to `response_object`. Between Phases 3 and 6
every new function is `todo!()`, which F6 admits, so each one taking a `&str`
reads as flow and raises a transient V; only Phase 7's gate counts, by which
time the bodies exist. `roles` and `Link::read` take `&'a str`, which rule V
cannot see (Deferred 15); both are leaves by their bodies, so nothing here
leans on that gap.

The signatures, once Phase 3 lands:

```rust,ignore
/// One intra-doc link of a claim, read.
struct Link<'a> {
    /// The target, its disambiguator and its `()` or `!` stripped.
    path: &'a str,
    /// A `fn@`, `derive@`, `macro@` or `method@` disambiguator marked it.
    operation: bool,
    /// The text after the link, where the next one is sought.
    rest: &'a str,
}

impl<'a> Link<'a> {
    fn first(text: &'a str) -> Option<Link<'a>>;
    fn read(target: &'a str, rest: &'a str) -> Link<'a>;
    fn next(&self) -> Option<Link<'a>>;
    fn owner(&self) -> &'a str;
    fn names_variant(&self) -> bool;
}

fn enclosed(text: &str) -> Option<(&str, &str)>;
fn actor(head: &str) -> Option<Link<'_>>;
fn subject(clause: &str) -> Option<Link<'_>>;

struct Roles<'a> {
    actor: Option<Link<'a>>,
    subject: Option<Link<'a>>,
    trigger: Option<Link<'a>>,
}
fn roles<'a>(head: &'a str, clause: &'a str) -> Result<Roles<'a>, String>;

/// The object and its owner, both empty by default.
#[derive(Default)]
struct Object {
    target: String,
    owner: String,
}
fn response_object(response: &str, verb: &str, admitted: &Verb) -> Result<Object, String>;
fn typed(found: Option<Link<'_>>, verb: &str) -> Result<Object, String>;
fn variant(found: Option<Link<'_>>, verb: &str) -> Result<Object, String>;

// `Parts` gains `actor: String` and `subject: String`.

// lexicon.rs — declaration order is the precedence the maximum reads.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Form { Absent, Type, Variant }
impl Verb { pub(crate) fn form(&self) -> Form; }
impl Template { pub(crate) fn form(&self) -> Form; }
fn placeholder_form(name: &str) -> Form;

// lid-rs/src/claim/mod.rs, by hand commit A: two fields beside `trigger`.
pub actor: &'static str,
pub subject: &'static str,
```

The messages: the neither rule reads `a claim names its actor or its subject by
a link` and names the head; the type verb's reads `a claim whose verb binds
{object} names its response object by a link` and the failure verb's `a claim
whose verb binds {owner} names a variant as its response object by a link`,
each naming the verb. Both keep the words *response object*, which the fixture
workspace's `project_verb` and `verb_replaced` rows expect.

### Cross-slice breaks, and the four hand commits

**Hand commit A, `cascade:` — `ClaimMeta` gains `actor` and `subject`, after
Phase 1 and before Phase 2.** A field added to a struct built by literal is
`E0063` at every literal, and the field compiles only together with them, so
one commit carries all of these:

- the test helpers of four other slices: `lid-rs/src/graph/mod.rs:368` and
  `:748`, `lid-rs/src/validate/mod.rs:848`, `lid-rs/src/trace/mod.rs:592`,
  `lid-rs/src/outcome/mod.rs:354`, each gaining `actor: ""` and `subject: ""`;
- the registry LLD's hand expansion, `lid-rs/src/registry/lld.md:68-77`, which
  is a live doctest;
- this slice's own: `free_claim` and `claim_meta`
  (`lid-rs-macros/src/claim/mod.rs:236-247`, `:272-287`) emitting both fields
  empty — unwired, as the `Free` literal once arrived — and `built_entry`
  (`lid-rs/src/claim/mod.rs:450-466`).

Nothing behaves differently after it; the fixtures that assert the fields go
red against the empty emission at Phase 5. `lid-rs` and `lid-rs-macros` move in
lockstep, as they did when the field itself arrived.

**Hand commit B, `cascade:` — slice 19 follows E1's verb key, after Phase 2
and before Phase 3.** Any point before the swap would do; before Phase 3 is
where nothing is yet unwired, and it is checked as Phase 2's commit is, since
the renamed claims' old names stay cited until Phases 3 and 5 repoint them.

- `AClaimOutsideTheUnwantedPatternCarriesNoOutcomeBound`
  (`lid-rs/src/outcome/spec.rs:156-162`) becomes a `#[deprecated]` alias of
  `crate::claim::spec::AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound`. In
  the same commit its citation leaves slice 19's E1 harness
  (`lid-rs/src/outcome/mod.rs:412`) and its hand edge leaves
  `lid-rs/src/lib.rs:246`, since a cited deprecated alias fails
  `-D warnings`. The harness keeps its name, which is a claim it still cites.
- `lid-rs/tests/ui/outcome/fail/underived.rs:17` and `fail/variant.rs:20`
  change `shall report` to `shall reject with`. The edit is line-neutral, so
  both `.stderr` pins hold, and the fixtures are green on both sides of the
  swap: unwanted with an owner before it, a failure verb after. Without it,
  both compile once the key moves, and slice 19's harness fails.
- The comments of `lid-rs/tests/ui/outcome/pass/no_bound.rs` and of the
  harness (`lid-rs/src/outcome/mod.rs:403-407`) describe the pattern key and
  are reworded; the fixture stays green on both sides. So is slice 19's
  module doc (`lid-rs/src/outcome/spec.rs:19-34`), which still says an
  expansion bounding every pattern falsifies the pattern-key claim "and no
  other".
- `lid-rs/tests/ui/fail/not_a_spec.stderr:12-21` is regenerated with
  `TRYBUILD=overwrite`. It pins the first eight `Spec` implementors in
  alphabetical order, under the macros slice's harness
  (`lid-rs/src/lid_rs_macros/mod.rs:125`). Phase 2 moves that list — four of
  its names sort into the first eight, `ABareLinkTargetsItsBacktickedText`
  leaves it for its alias, and the renamed claim takes its place — and this
  commit's own alias takes `AClaimOutsideTheUnwantedPatternCarriesNoOutcomeBound`
  out of it. Measured against today's pin, the eight become
  `ABareLinkTargetsItsBacktickedTextLessItsMarks`,
  `ABehaviourVerbRecordsTheStarTemplate`, `ABracketInsideBackticksOpensNoLink`,
  `ACallOrMacroSuffixIsNotPartOfTheTarget`,
  `ACitationIsNotMadeForAnotherClaimsEdge`,
  `ACitationNamesTheCitingItemWithItsSite`,
  `AClaimOutsideTheUnwantedPatternIsNoClaimedOwner` and
  `AClaimWhoseVerbBindsNoOwnerCarriesNoOutcomeBound`. No later phase adds an
  implementor, so the pin holds from here to the gate.
- Slice 19's LLD gains a note: a main-session documentation commit.

No seat of this change may write `lid-rs/src/outcome/`, and no seat may fix
another slice's test, so A and B are the main session's, as C and D below
are.

**Hand commit C — the fixtures' sources, after Phase 4 and before Phase 5.**
A trybuild harness over an empty glob passes, so the fixtures must exist
before Phase 5's red run. The seats have no shell, so they write none of them:

- `pass/roles.rs` and `pass/forms.rs`; `fail/roles.rs`, holding *When the run
  ends, the* `` [`Store`] `` *shall stop.*; `fail/forms.rs`, holding the
  event-driven `reject` of an underived enum's variant and the `reject` of a
  type; the `variant@`-marked object; and the changes to `pass/parts.rs` and
  `fail/links.rs`'s header;
- every pass fixture holding a `reject` claim defines the claim's enum at the
  crate root with `derive(Outcome)` — `pass/parts.rs:25`'s `AuthError` among
  them — because once the swap lands, E1 bounds that enum where the claim
  names it;
- the fixture member `both_placeholders`, with its line in the fixture
  workspace's `members`.

**Hand commit D — the fixtures' `.stderr` files, after Phase 7's bodies and
before its gate.** The seat writes the leaves and the swap and ends with a
`stop` block; the main session generates every new or changed `.stderr` with
`TRYBUILD=overwrite`, reads each against the exact text its claim promises —
the rule's words and the part named — and commits them alone; the seat is then
resumed to end with its commit block. A `.stderr` is compiler output, which a
seat without a shell cannot write except blind.

**What does not break.** The graph's `claim_dump_line` and conformance read
`trigger`, which stays; its text loses `derive@` for 53 claims, and the noun
conformance matches, the last segment, is unchanged. No test of another slice
pins a live registration's trigger, object or owner. Two byte-exact tests
do break, and commit B holds both: slice 19's two E1 `.stderr` files, by the
fixtures' verb, and the macros slice's `not_a_spec.stderr`, by the names
Phase 2 adds and B's alias removes.
Check 24 reads `object` as the value an event-driven, unwanted or optional
claim's spans must close with (`lid-rs/src/validate/mod.rs:454`, `:466`,
`:481`), so its expected value empties for the 121 claims above; it runs at
`Ramp::Warn` (`:45`), which prints and fails nothing, and its tests build
`ClaimMeta` by literal. Which rule a failure verb's claim answers there is
Deferred 13. The gate regenerates `lid-rs/docs/intent/trace.md` and
`lid-rs-macros/docs/intent/shape.md`, the latter with the branch's own build.

### Sequence

1 (this amendment) → hand commit A → 2 (the sixteen claims above, nine new
and seven renamed with aliases, and the claims file's header) → hand commit B →
3 (the skeleton, unwired: every new item beside the one it replaces, with a
`todo!()` body and no caller; in `lid-rs/src/lib.rs`, the hand edges for the
new claims, and the renamed ones repointed — the two link claims from `link`
to `Link::first` and `Link::read`, since an edge's item is a string nothing
resolves and check 12 plans a mutant's validators from it, so an edge naming a
deleted item is one no gate refuses)
→ 4 → hand commit C (the fixtures' sources, every pass fixture's `reject`
enum at the crate root deriving `Outcome`) → 5 (the harness's citations
repointed and added, and `both_placeholders`' `LEXICON_FIXTURES` row, red
against the unwired derive) → 7, whose seat is Phase 6's too: the leaves, then
**the swap inside this module** — `parse` reads `roles` and
`response_object`, `Parts` gains the two roles, `claim_meta` emits them,
`unwanted` reads the owner, and `link`, `brackets`, `paren`, `owner`, `object`
and `Verb::is_shape` are deleted — then hand commit D (the `.stderr` files,
`fail/links.rs`'s among them), then the gate.
The swap is a phase's this time rather than a hand commit: every call site is
under `lid-rs-macros/src/claim/`, and `expand.rs` does not change. From
Phase 3 to the swap, clippy's post-edit context reports the unwired items as
never used, as it did at this slice's first skeleton (`ad3b3f6`); nothing is
suppressed, the Phase 3 to 5 checks do not run clippy, and the swap clears it
before Phase 7's gate does. Run `lld-check` and `phase-check 5` as Phase 3's
exit checks. No Shape row writes a signature, so none needs a second edit
after Phase 3.

**The claims file's header**, as Phase 2 writes it (`lid-rs/src/claim/spec.rs:10-19`
today calls the `validates` link a subject, which README §3.5 at
`README.md:426-429` contradicts): *These claims are the first written in the
language they describe: one sentence, one `shall`, an actor or a subject named
by an intra-doc link, a verb the base lexicon defines, and — for a verb whose
template binds `{object}` or `{owner}` — the response object named by a link
too. A claim about the derive names the derive macro as its actor, through
the `derive@` disambiguator that both tells it from the trait of the same name
and marks the link as an operation. A claim about check 14 names the
`validates` attribute as its actor the same way, through `macro@`: it is the
operation whose expansion compares the name and emits the assertion that check
ends in, and README §3.5 marks every actor.* The eight `validates` links that
header describes (`lid-rs/src/claim/spec.rs:351-398`) gain `macro@` in the
same Phase 2 edit, so that it is true of the file: wording only, since the
noun conformance matches is the same last segment and the recorded target,
once the swap strips the mark, is the same path.

After Phase 7, a main-session documentation commit amends README §3.5's owner
sentence, moves the three roles' extraction and the verb-keyed E1 into §12's
built list, and rewords the doc comments of `outcome_emission` and
`outcome_bound` (`lid-rs-macros/src/expand.rs:77`, `:104`), which say *an
unwanted claim* (Deferred 14).

### Not in this change

The noun assertion over subjects (step 4); the prefix migration (step 3); S2-op
and S2-noun (step 5), with which `trigger` goes (Deferred 9); E2's key
(Deferred 10); `fail` and `refuse` as failure verbs (Deferred 11); check 24's
failure-verb rule (Deferred 13).

## Shape

| Item | Role |
|---|---|
| `lid_rs::claim::Pattern` | The five EARS patterns, as an enum a registration can name. |
| `lid_rs::claim::Language` | `Controlled` or `Free`. |
| `lid_rs::claim::ClaimMeta` | The extracted parts of one claim; the new field of `SpecMeta`. Gains `actor` and `subject` beside a transitional `trigger` by hand commit A (§"Three roles"). |
| `lid_rs::claim::free_in` | The entries of a given slice marked free, in order — the leaf `free` composes over `SPECS` (Burn-down 3.5). |
| `lid_rs::claim::free` | The registered claims marked free, from `SPECS`, as an iterator — `free_in(&SPECS).into_iter()`. |
| `lid_rs::Spec::FREE` | Whether the claim carries `#[lid(free)]`, as a const a citation can project. The trait's second associated const, emitted by `derive(Spec)` from the same read of the mark that yields `ClaimMeta.language`. |
| `lid_rs::claim` tests | The harness over `lid-rs/tests/ui/`, and the tests over `free()`. |
| `lid_rs_macros::claim::expansion` | The derive's expansion, in this slice's module: reads `#[lid(free)]`, calls `parse` with the lexicon, and yields **both** what the registration carries — the `ClaimMeta` expression and the `include_str!` of the project lexicon — **and the mark it read, as the `bool` the trait's `FREE` is emitted from**. One read of the mark, two emissions; `derive_spec` names them in one line each. It does not yield the `ClaimMeta` alone, because then `FREE` could only be recovered by re-emitting that expression and matching on its `language`, which duplicates the literal and the `include_str!` in every one of this workspace's claims. |
| `lid_rs_macros::claim::validator_name` | Check 14, in this slice's module: compares the test's identifier with each cited path's `snake_case` and yields the guard the citation emits — nothing when one path is admitted, else the `FREE` assertion naming the expected name. `expand::citation` delegates to it for `#[validates]`; `#[implements]` is untouched. |
| `lid_rs_macros::claim::parse` | The sentence to its parts, or the first rule it fails; pure over the joined doc text and a lexicon. From the swap of §"Three roles", it reads the roles through `roles` and the object through `response_object`. |
| `lid_rs_macros::claim::sentence` | The doc attributes joined, trimmed, and checked for one terminator. |
| `lid_rs_macros::claim::pattern` | The opener to its pattern and clause, or the clause it lacks. |
| `lid_rs_macros::claim::link` | The first link in a span of text, and its target. Deleted at the swap of §"Three roles", with `brackets` and `paren`, for `Link::first`. |
| `lid_rs_macros::claim::Link` | One link of a claim, read: its target with the disambiguator and the `()` or `!` stripped, whether `fn@`, `derive@`, `macro@` or `method@` marked it, and the text after it. New at Phase 3. |
| `lid_rs_macros::claim::Link::first` | The first link in a span: the first `[` outside backticks, its `]`, and a parenthesised target read to the `)` that closes it, else the backticked text. |
| `lid_rs_macros::claim::Link::read` | A written target to its path and its operation mark. |
| `lid_rs_macros::claim::Link::next` | The link after this one, sought in the text after it. |
| `lid_rs_macros::claim::Link::owner` | The path less its last segment where it ends in two capitalised segments, and empty otherwise; replaces `owner` at the swap. |
| `lid_rs_macros::claim::Link::names_variant` | Whether the target is a Rust path ending in two capitalised segments. |
| `lid_rs_macros::claim::enclosed` | A parenthesised target and the text after it; replaces `paren` at the swap. |
| `lid_rs_macros::claim::actor` | The first link in the head that an operation mark marks. |
| `lid_rs_macros::claim::subject` | The first link in the clause that no operation mark marks. |
| `lid_rs_macros::claim::roles` | The actor, the subject and the transitional trigger as one `Roles`, or the failure for a claim with neither an actor nor a subject, naming the head. |
| `lid_rs_macros::claim::response_object` | The object and its owner by the verb's form: the one place the three forms branch. Replaces `object` at the swap. |
| `lid_rs_macros::claim::typed` | A type verb's object, or its failure naming the verb. |
| `lid_rs_macros::claim::variant` | A failure verb's object and owner, or its failure naming the verb. |
| `lid_rs_macros::claim::Object` | The object's target and its owner, both empty by default. |
| `lid_rs_macros::claim::unwanted` | E1's parts, for a claim with a non-empty owner, which is exactly a failure claim, whatever its pattern (§"Three roles"). The name is kept: it names what E1 bounds, and the rename would reach `expand.rs`. |
| `lid_rs_macros::claim::snake_case` | The identifier to its name, by the rule check 14 states. |
| `lid_rs_macros::claim::Parts` | The derive side's own reading of one claim — pattern, trigger, verb, negation, object, owner, and from the swap actor and subject — which `expansion` renders into the registration's literals. `lid-rs` depends on `lid-rs-macros`, not the reverse, so the macro side cannot name `lid_rs::claim::ClaimMeta`. |
| `lid_rs_macros::claim::Pattern` | The five patterns on the derive side, for the same reason. |
| `lid_rs_macros::claim::lexicon::Lexicon` | The admitted verbs with their templates, and the prohibited terms; base merged with project, read through `verb`, `extra`, and `project`. |
| `lid_rs_macros::claim::lexicon::Verb` | One admitted verb's templates, and the object form they bind. `Verb::form` reads it as the maximum of its templates' forms, and replaces `is_shape` at the swap. |
| `lid_rs_macros::claim::lexicon::Form` | `Absent`, `Type`, `Variant`: the object a verb's templates bind, declared in the order a maximum reads as precedence. New at Phase 3. |
| `lid_rs_macros::claim::lexicon::placeholder_form` | A placeholder's name to its form: `{owner}` to `Variant`, `{object}` to `Type`. The one place a placeholder's name is a decision. |
| `lid_rs_macros::claim::lexicon::read` | The base, `locate`, and `parse` composed into the lexicon a crate answers to; where a project verb is admitted whole. |
| `lid_rs_macros::claim::lexicon::Template::parse` | The template syntax check, taking the verb and the file its message names. |
| `lid_rs_macros::claim::lexicon::BASE_FILE` | The base's name, the other half of "the files the lexicon was read from". |
| `lid_rs_macros::claim::lexicon::locate` | The walk up from `CARGO_MANIFEST_DIR` to the project's file, if any, with its bound. |
| `lid_rs_macros::claim::lexicon::parse` | The TOML subset to a `Lexicon`, or the line and key that are outside it. |
| `lid_rs_macros::claim::lexicon::Template` | One signature template: `Any` for `*`, `Shape` for a template as written. The distinction is data here and a decision only in `Verb::is_shape`, which reads it — until the swap, when `Template::form` reads it instead: `Absent` for `Any`, and for `Shape` the maximum of its placeholders' forms, `Absent` where it holds none. |
| `lid-rs-macros/lexicon.toml` | The base lexicon. |
| `docs/intent/lexicon.toml` | This workspace's lexicon: prohibited extras and unpublished members' verbs. |
| `lid-rs/tests/ui/claim/{fail,pass}` | The trybuild fixtures of *Failure demonstrations*, with their `.stderr` pins. |
| `lid-rs/tests/ui/claim/lexicon/` | The fixture workspace: one member per lexicon rule, each with its own `docs/intent/lexicon.toml`. |

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the grammar is checked | In `derive(Spec)`, at the definition site | A test over the registry (a check 10-style intersection); a `cargo lid-rs` command over source | The derive already holds the doc text and can fail at the struct with the word named; a test can only report a claim after it compiled and registered, and a command over source is a parser the design forbids. |
| Where the slice lives | The LLD in `lid-rs-macros`; claims, companion, and fixtures in `lid-rs` under a `phase` rule that admits them | Two LLDs, one per crate; the slice built by hand as the macros slice was; a phase agent with a widened policy | Two LLDs split one operation in half and each half fails question 8's converse. Building by hand abandons the gate that holds the shape. A widened policy is a hole; a *stated* rule for proc-macro slices is a policy, and three more slices need it. |
| The lexicon's home and discovery | A base file compiled into the derive crate, plus a project file found by walking up from `CARGO_MANIFEST_DIR`, bounded by the manifests | A path in `[workspace.metadata.lid_rs]`; a `lexicon!` macro invoked once per crate; one file per crate with no base; an unbounded walk | A proc macro cannot read workspace metadata without parsing every `Cargo.toml` above it, and cannot see items another macro defined. The bounded walk finds the workspace's file from any member with no manifest parse, and finds nothing from the registry cache, so a published crate's claims answer to the base alone — which is what makes them publishable. |
| Parsing the lexicon | A hand-written parser for the stated TOML subset | The `toml` crate in `lid-rs-macros` | The format is this project's — five forms, enumerated with their failures — and a subset parser is a hundred lines, against a dependency in a proc-macro crate that every consumer compiles. Tenet 3; revisit if the format grows a sixth form. |
| Behaviour-only verbs | First-class, `signature = "*"`, no object link required, and from §"Three roles" no object recorded | Every verb has a template; rewrite claims that use *be* | A hundred of this workspace's claims say *shall be*; a copula has no return shape and forcing one invents structure the claim does not have. `*` is the honest marker README §3.5 already names. |
| Landing strict, with `#[lid(free)]` | Every existing claim marked, marks counted and enumerable, burned down per slice | Land the derive lenient and tighten later; rewrite all 275 claims before the derive lands; a `level = "warn"` a proc macro cannot emit on stable | A lenient derive is a check that does not gate (constraint 3). A prior rewrite is eleven slices' Phase 8 inside one branch with no gate holding the shape until the end. A proc macro has no stable warning channel, so the ramp must be a mark the registry can count — the shape `#[leaf]` already has. |
| The mark is a derive helper attribute | `#[lid(free)]`, declared by `derive(Spec)` | Extending the `#[spec("…")]` attribute macro; a doc-comment marker | A helper attribute is inert until the derive reads it, so it cannot change the item, and it is visible at the struct; the `spec` attribute rewrites the item for a different purpose, and a marker inside the claim's text is text the language would have to parse around. |
| The skeleton leaves the derive unwired | New items beside `derive_spec`, wired at Phase 6; red is the fixtures | Wire at Phase 3 with `todo!()` on the path | A `todo!()` inside a derive is a compiler panic on every claim in the workspace at every `cargo check` from Phase 3 to Phase 6. The macros slice's pin-then-swap is the precedent. |
| The response object is required only for a verb that binds one | Object link required iff a template of the verb binds `{object}` or `{owner}` — before §"Three roles", iff the verb has a template | Always required; never required; required for any template, as first built | *shall end* has no object; *shall return a* `` [`Session`] `` has one and conformance needs it. A template with no placeholder — `emit`'s `-> ()` — promises a shape and names nothing, so what says an object is needed is the placeholder, not the template. |
| Check 14 admits a suffix and any cited claim | The name, or the name followed by `_…`, of any one cited path | Exact equality; equal to the first cited path; one validator per claim, one test module per claim | Eight validators of one claim in one module cannot share a name; a suffix keeps each saying which claim it observes. "The first" makes citation order load-bearing; a module per claim reshapes tests for no structural gain. |
| The free-claim exemption from check 14 | A const assertion over `Spec::FREE` emitted by `#[validates]`, check 14 staying Tier 0 | Drop the exemption and rename the 133 validators now; move check 14 to Tier 1 as a registry test over `SPECS` and `VALIDATIONS` | The macro cannot read another item's attributes, which is what made the first two look like the only options. It can emit a condition the compiler resolves — check 1's mechanism, and Deferred 2's. Renaming now produces names about the wrong claim (see Landing); a registry test moves a check out of the compiler for a fact the compiler already has, and costs README a tier move. |
| Struct names are not checked for a verb | No rule on the identifier | README §3.2's "the derive checks that the name contains a lexicon verb" | Identifiers conjugate — *Stops*, *Refused* — so the check either admits a form list per verb or fires on good names. Constraint 3: a check with that false-positive rate is deleted before it is written; README §3.2 says the name *follows* the discipline. |
| `should` and `may` | Not admitted | Admit and record; admit and relax checks 10 and 11 | Recording them without relaxing 10 and 11 makes a `may` claim fail check 11 for having no validator, which is the relaxation's job — and that is the intent-graph slice's LLD. Deferred with the relaxation, as one change; README §3.5 states the target. |
| The workspace's migration edits | Hand-committed `phase 8:` edits between this slice's Phase 3 and Phase 5 | A migration subcommand; a phase agent with a widened policy | The edits are mechanical, one-time, and touch every slice; a subcommand is code with a lifetime of one use, and a widened policy is a hole in the thing the policy exists for. Precedent: the cross-slice fixes the canopy slice hand-committed. |
| `free_in` over a given slice (Burn-down 3.5) | A new claim, `FreeInCarriesTheFreeEntriesOfTheGivenSlice`, cited on both `free_in` and `free`; `FreeEnumeratesTheMarkedClaims` left unchanged, still cited on `free()` alone, its validator trimmed to the consistency assertion; the live-registry witness assertion removed | Reword `FreeEnumeratesTheMarkedClaims` in place over `free_in`'s parameter, as `lid-rs/src/validate/lld.md`'s `enough_spans`/`min_inputs` amendment reworded two existing claims in place; rename it with a `#[deprecated]` alias | A reword changes no `struct <Name>` line, so `TheRedSetIsTheClaimsAddedSinceTheBase` finds nothing added, and, with nothing else in this change touching the claims file, `AnEmptyRedSetAfterAGateFailsTheRedCheck` refuses Phase 5 outright (`cargo-lid-rs/src/phase/spec.rs:400-405,430-434`; `mod.rs:1793-1803`). The `enough_spans` precedent is not a counter-example: that commit reworded two claims in place *and* added three new ones (`MinInputsFromDefaultsWhenUnset` and its two siblings, `lid-rs/src/validate/spec.rs`, commit `5564301`) in the same diff, so its red set was never empty — the new structs carried it. This change has no such companion claim to add one for free, so a bare reword here is exactly the empty-red-set case check 5 exists to catch, not an exception to it. A rename pays an alias-and-cascade cost for a claim whose meaning is not changing — `FreeEnumeratesTheMarkedClaims`'s sentence is still true of `free()` word for word — so nothing here calls for it. A new claim is what actually lands an added `struct <Name>` line and gives Phase 5 real red. |
| How a link's role is marked (§"Three roles") | rustdoc's own disambiguators: `fn@`, `derive@`, `macro@` and `method@` mark an operation; every other link, `struct@` included, is a noun | A trailing `()` or `!` as a mark as well; a list of operation words; resolving what the target is | README §3.5 (`d6fd5eb`) names the four prefixes. `cargo doc` checks a disambiguator against the item's kind, so a wrong mark is a broken build rather than a wrong role. A suffix is rustdoc's too, but two spellings of one role would make step 3's migration and step 4's assertion each test both, and no held claim writes one (Measurements), so the choice costs nothing today. Resolving the target is what constraint 2 forbids. |
| Where the actor and the subject are sought | The actor anywhere in the head, the ‹system› slot included; the subject in the clause alone | Both in the clause, where the trigger was sought; both anywhere in the head | README's *A* is the slot: a claim of the form *the* `` [derive](derive@crate::Spec) `` *shall …* names its actor there and has no clause to name it in. A noun in the slot is the system, which is not what the claim is about, so *When the run ends, the* `` [`Store`] `` *shall stop.* has neither role and fails; `fail/roles.rs` holds exactly that claim, which is what tells a subject sought in the clause from one sought in the whole head. |
| The two gated link claims the mark claims contradict | Phase 8 renames, `ALinkWithAPathTargetsThePathLessItsMarks` and `ABareLinkTargetsItsBacktickedTextLessItsMarks`, each naming both strips, with `#[deprecated]` aliases | Leave both as gated beside the new mark claims; reword them in place | Left as they are, `spec.rs` gives two answers for a marked or suffixed link, and a claims file that contradicts itself has no implementation that satisfies it. A reword in place leaves the gated validator green on a changed meaning, which a rename's red set does not. |
| What a link's target is | The path alone: disambiguator and `()` or `!` stripped, a parenthesised path read to the `)` that closes it, a `[` inside backticks no link | The text as written, as first built | rustdoc resolves the path and not the marks, so a target with its mark is no path; conformance's noun and E1's `syn` parse both need the path. The three defects of the facts table and the census's fourth are all this row. |
| The trigger, in the transition | Kept, as the first link in the head with its marks stripped, whatever role that link fills; not `#[deprecated]` | Removed now; kept verbatim; marked `#[deprecated]` | The graph dump and conformance's S2 read it until step 5 splits S2 (Deferred 9). Stripping keeps the dump's noun unchanged under step 3's migration, which adds marks. A deprecated field warns at every reader and at every literal under `-D warnings`, which no phase of this change could clear. |
| The roles in the registry | Two `&'static str` fields, `actor` and `subject`, empty for none | One nested `Roles` struct; `Option<&'static str>` each | The registry's parts are strings, empty for none, as `object` and `owner` are; a nested struct changes every `ClaimMeta` literal now and again at step 5. |
| What object a verb records | By its form: nothing for a verb binding no placeholder, a type link for `{object}`, a variant link for `{owner}` | The first link after any verb, as first built | A link after `be` or `carry` is a noun of the predicate and not a return; recording it is what gave 32 held `be`, `carry` and `name` claims an owner. 121 held objects empty, and the only reader, check 24, runs at warn (§"Three roles"). |
| Where the owner is recorded | For a failure verb only | For any object ending in two capitalised segments, as README §3.5's letter reads and as first built | The recorded owner is then the one E1 bounds and E2 claims. Recorded for any verb, it would make E1's key fire on those 32 claims, every one `E0277`, since no production enum derives `Outcome`. The README sentence is amended after Phase 7 (Deferred 14). |
| E1's key | A non-empty owner, which is exactly a failure verb's claim, whatever the pattern | The pattern, as built; the pattern and the verb together | The owner's decision of `d6fd5eb`: a claim that says a variant is produced bounds that variant however the claim is triggered. Reading the owner rather than the verb again leaves `Unwanted`, `Expansion` and `expand.rs` unchanged. |
| The base lexicon's tables | Unchanged: `reject` the one failure verb, `fail` and `refuse` `*` | Give `fail` and `refuse` `-> Result<_, {owner}>` now | Measured: every one of the 79 held `fail` and `refuse` claims would then fail check 13, 73 naming no object and 6 naming no variant. Their migration is a step of its own (Deferred 11). |
| The level of the two new rules | Error, each in the place of the rule it replaces | Warn; a ramp | Measured: no held claim hits either, and a proc macro has no stable warning to ramp through. |
| A failure verb's object | A link whose target parses as a Rust path ending in two capitalised segments | Two capitalised segments alone, as the owner is read; any link, as built | E1's emission parses owner and object with `syn` and emits nothing when either fails: a rule that admitted what the emission cannot parse would be the silent pass the facts name. |
| A verb whose templates bind both placeholders | `{owner}` wins, and the verb is a failure verb | `{object}` wins; a lexicon error | A template that names an error type promises a variant, the stricter object. Declaring `Form` in that order makes the precedence a maximum rather than a branch; the fixture member `both_placeholders` holds it. |
| The names `unwanted`, `Unwanted` and `Expansion::unwanted` | Kept | Renamed for failure verbs | The rename reaches `expand.rs`, which no seat of this change writes, and the word still names what E1 bounds: the unwanted outcome a claim says is produced. |

## Open Questions & Future Decisions

### Deferred

1. `should` and `may` as modals, with checks 10 and 11 relaxed for
   non-normative claims — one change across this slice and the intent-graph
   slice.
2. The uncitable-claim assertion — a const projection through the claim's
   citable path, emitted by the derive — lands with the layout slice, since
   the citable path is the layout's to define.
3. The end of the ramp: removing `#[lid(free)]` from the derive when
   `free()` is empty here.
4. Matching templates against implementer signatures — the conformance slice.
5. The trace page's column for the free count and the lexicon's verbs — the
   page slice.
6. **Check 12's mapping and cost for this slice, unresolved.** `plan_for_mutant`
   matches an implementation edge by `Edge::file`, and this slice's edges are
   hand-authored in `lid-rs/src/lib.rs`, so their `file!()` is never
   `lid-rs-macros/src/claim.rs`. Every mutant in the macro code therefore falls
   to `TestPlan::FullSuite` and runs the whole workspace suite — which this
   slice has just extended with a nested `cargo check --workspace` over the
   fixture workspace's members and a trybuild run over some forty fixtures.
   With `--baseline skip` cargo-mutants has no measured baseline to scale its
   timeout from, and a timeout is counted a survivor, so the predictable
   failure is a wall of false survivors on a gate that already runs seventeen
   minutes. The fix is a mapping that reaches a hand-authored edge's *subject*
   rather than its file, which is the catalog slice's or the layout's — under
   the colocated layout the edge and the code share a directory and the
   question may dissolve. Named here because it is a cost this slice creates
   and cannot pay.
7. `cargo lid-rs init` writing a project lexicon, once a scaffolded
   project's first claim needs a verb the base lacks.
8. **This amendment's own gate is timing-bound to burn-down 3.5c, and the
   cause is check 12, not the claim.** `free_in`'s own hand-built-slice
   validator (Burn-down 3.5 above) catches a mutant of `free_in`'s body
   directly, with no timing dependency. `free()`'s own new one-line body,
   `free_in(&crate::SPECS).into_iter()`, has no fixture of its own — it is
   covered only by the consistency assertion the same test keeps,
   `free().map(name) == SPECS.iter().filter(is_free).map(name)`, which is
   satisfiable by a mutant (for example, one that returns an empty iterator)
   only when `SPECS` truly holds at least one free entry at gate time to
   disagree with it. Today it does — the six in
   `lid-rs/src/lid_rs_macros/spec.rs` (Facts above). Once burn-down 3.5c
   removes them, both sides of that assertion are the empty list whatever
   `free()`'s body does, and check 12's mutants of `free()` itself become
   unviable — the same "vacuous once the count is zero" shape Deferred 3
   already names for the ramp as a whole. So this amendment must gate before
   3.5c, while a live free claim still exists to make the assertion
   non-vacuous; after 3.5c, `free()`'s own composition is out of any later
   diff's mutation coverage until a fixture is written that does not depend
   on the live registry's count.

9. **The trigger's removal, step 5.** `trigger` leaves `ClaimMeta` and the
   dump when conformance splits S2 into S2-op over the actor and S2-noun over
   the subject. `TheTriggerIsTheFirstLinkInTheClause` and
   `AUbiquitousTriggerIsTheFirstLinkInTheSubject` retire with it.
10. **E2's key.** `claimed_owners` still filters on `Pattern::Unwanted`
    (`lid-rs/src/outcome/mod.rs:133`), so between this change and slice 19's
    an event-driven failure claim is bounded by E1 and registers into
    `CLAIMED_OWNERS`, yet its enum is no claimed owner and its unnamed
    variants go unreported. Keying E2 on the owner is slice 19's change; no
    held claim is in the window today, since none uses `reject`.
11. **The `fail`/`refuse` flip is its own later burn-down step**: `Outcome`
    enums per slice plus variant objects for the 79 claims (measured: 73 with
    no object, 6 with no variant).
12. **The suffix as a mark.** Whether `()` and `!`, which rustdoc also reads,
    should mark an operation as the four prefixes do; no held claim writes
    one today.
13. **Check 24's rule for a failure claim.** Check 24 dispatches on the
    pattern (`lid-rs/src/validate/mod.rs:432-440`), so an event-driven failure
    claim is held to `Ok` of its variant. The validate slice's change.
14. **The documentation after Phase 7.** README §3.5's owner sentence, §12's
    built list, the HLD, and the doc comments of `expand.rs:77` and `:104`.
15. **Rule V misses `&'a str` parameters** (`lid-rs-shape`, `tested_name`
    at `violations.rs:150`); fixing it raises counts, so it needs its own
    ratchet plan.

## References

- README [§3.5](https://bradvoth.github.io/lid-rs/spec/mapping.html) — the
  language and the executable lexicon; [§4.1](https://bradvoth.github.io/lid-rs/spec/gates.html)
  checks 13 and 14; [§3.2](https://bradvoth.github.io/lid-rs/spec/mapping.html)
  names.
- `lid-rs/docs/intent/registry/lld.md` — `SpecMeta`, the registration form,
  and the canary expansion this slice extends by one field.
- `lid-rs-macros/docs/intent/macros/lld.md` — the derive this slice extends,
  the pin-then-swap sequence, and the proc-macro-crate exception under which
  its claims live in `lid-rs` and are cited by hand at the re-export.
- `cargo-lid-rs/docs/intent/phase/lld.md` — the path policy and the
  compile-time disclosure this slice is subject to.
- EARS (Mavin et al., 2009), RFC 2119, the INCOSE Guide for Writing
  Requirements (vague terms), ASD-STE100 (a closed verb set) — the four
  standards the profile stacks; each is cited for its idea, none for its
  dictionary.
- `lid-rs/src/registry/lld.md` and `lid-rs/src/graph/lld.md`, both
  "Burn-down 3.5" — reword-in-place amendments that add no claim, and whose
  own text says why that is safe for them: "no skeleton, no red set, no
  leaves — nothing here changes a signature or a test," so Phase 5 is never
  invoked and `AnEmptyRedSetAfterAGateFailsTheRedCheck` never has a chance to
  refuse. Not this amendment's shape: `free_in` is new code needing a new
  Phase 5 validator, so Phase 5 *does* run, and a reword alone would meet the
  refusal those two never faced; commit `87d71dc` — the interim hand-repoint
  of this slice's own witness that this amendment now supersedes.
- `lid-rs/src/validate/lld.md`, `enough_spans`/`min_inputs` (commit
  `5564301`) — reworded two existing claims in place *inside a commit that
  also added three new ones*, so its red set was never empty; read carefully
  rather than as a "reword needs no new claim" precedent, which it is not.
