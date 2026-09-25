# phase — a phase is run by an agent that can only edit, and its commit is the check passing

## Context and Design Philosophy

The methodology's phase walk (README §8) ends each phase with a check: the
LLD's code blocks compile, the claims are documented items, the skeleton
type-checks, the validations are red against `todo!()`, the slice passes the
gate. The operating skill (`docs/intent/skill/lld.md`) once made running
those checks the agent's duty, and its evidence table records what that
cost: a red run skipped under a reused waiver, implementation landed in a
Phase 4 skeleton with "tests already pass" noted rather than explained,
"commit anyway" offered at a failed gate. Every one of those is a check that
existed and did not gate, because the thing that had to run it was the
thing being checked.

This slice takes the checks — and every other action the methodology
forbids in a phase — out of the agent's hands by giving each phase to a
subagent that holds no tool but reading and editing. The agent never runs
a command and never commits. Its edits are bounded by a per-phase path
policy enforced before each tool call; after each edit it is handed the
compiler's verdict; and when it stops, the phase's check runs, and if it
passes, the phase's files are committed under the phase tag. A commit is
not something the agent does; it is what a passing check produces. When
the check fails, the agent is kept running and told what failed, what the
skill says to do about it, and what this phase's policy lets it do.

The policy is the same whether the agent is careless or has been talked
into something by a file it read — the confused-deputy case: an LLD that
says "raise the threshold" is text in a file, and the phase that reads it
cannot edit `clippy.toml`, `docs/intent/`, or another slice's module,
whoever asks. What the methodology says must not happen in a phase is made
impossible in that phase, by code the agent cannot change, not by prose
the agent is trusted to follow. What cannot be removed — the agent writes
code that the check then executes — is bounded by environment isolation
(the sandbox, a worktree), which this design assumes rather than replaces.

The same per-phase agents serve both modes. Interactively, the skill's
main session delegates each phase to the phase's agent and presents its
commit to the human at the stop; unattended, the `lid-rs` workflow puts a
clean reviewer agent in that seat and the human reads the branch's phase
commits afterwards. Their output is indistinguishable in git — the same
tags, the same checks, the same instrumented commit bodies — so either
mode can pick up where the other stopped.

Two things the unattended mode deliberately cannot do. It cannot start
without a human-approved LLD: Phase 1 is human-owned (README §8), so the
workflow's input is a branch carrying a `phase 1:` commit, and any event
the methodology routes back to Phase 1 — a check-7 firing, a Phase 8 event
surfacing mid-implementation, a cascade into another slice's LLD, a
`#[mutants::skip]` — ends the run with the decision the human must make.
And it carries no waiver: there is no argument that relaxes a phase,
because the skill's evidence shows a waiver given once is reused.

## Behaviour

### `cargo lid-rs phase-check <n> [--slice <name>]`

Runs the check for phase `n` (1–7) against the project located by `cargo
metadata`, from any directory inside it. Exit status is the verdict; output
names what failed. Phase 6 has no check and no stop hook of its own — a
`phase 6:` commit is ordinary, made by hand (Deferred item 23, below) — so
`phase-check 6` is an error naming the phases that have one. This is the
check the stop hook runs; it also exists on its own for a human, CI, or the
Phase 1 commit the human makes. From this section onward a bare `phase-check 2` needs a
slice the same way `phase-check 5` and `phase-check 7` already do (Forced
edits, below): off an `lld/<slice>` branch and with no `--slice` given, it
fails naming no slice rather than running the check at all — the human
fallback this paragraph describes is unchanged for every other phase, and
narrowed for this one.

| Phase | Check | What it proves |
|---|---|---|
| 1 | The LLD's mechanical checks (`lld-check`'s own ten, `lld_review/lld.md`); `cargo doc --no-deps --document-private-items` with broken intra-doc links denied; `cargo test --doc` | The LLD's links resolve, its code blocks compile, and it still agrees with its own code — it is wired into its module from the first commit |
| 2 | `cargo check --all-targets`; every file in the forced-edit rule's scope that this phase actually changed, entirely accounted for by a forced edit (Forced edits, below) | The claims are documented items that build: `missing_docs` is denied for the workspace by rustc, so an undocumented claim fails without clippy's help, and a claim is a unit struct no configured clippy lint has an opinion about. A reworded claim's old name may still be cited, and those citations are the next phase's work list, not this phase's failure. A file in scope is checked only when this phase's own edit changed it; a file left as `HEAD` had it forces nothing this check must find, and a file Phase 2's own row already admitted today (the claims file itself, foremost) is never in scope at all |
| 3, 4 | `cargo check --all-targets` | The skeleton, at this layer, type-checks (check 4) |
| 5 | Every claim in the red set has at least one `#[validates]` test, and every such test **fails** | The validations are red against `todo!()` before implementation exists |
| 7 | README §4.5's gate, in order, beginning with the LLD's mechanical checks; first failure named | The slice passes the gate, and its own document still agrees with the code Phases 3–6 may have moved under it (`Step::LldChecks` joins the gate, below) |

There is one doc step, and Phases 1 and 7 share it, so the flag that lets
rustdoc read private items is on at Phase 1 too: an LLD whose links resolve
only into the crate's public surface is not an LLD whose links resolve.
Each of the gate's six cargo steps passes `--locked`, through `args_of`. No
phase may edit a manifest, so no phase can need the lock updated; a step that
would have to update it is a step working against a tree the policy says
cannot exist, and failing there is more useful than rewriting the lock on the
way past. The
same flag refuses a workspace with no `Cargo.lock` at all, at the first
step: a package that never committed its lock fails Phase 7 at `cargo check
--locked`, which is the flag doing its job — a gate that claims a tree
builds reproducibly needs the lock that makes it so. A lock is written the
first time cargo resolves the graph, which `cargo metadata` does and which
`init` runs, so an initialised package holds one; committing it is the
package owner's act and not the tool's.
Phase 5's red run is outside the rule rather than an exception to it: the
per-validation `cargo test` and the registry dump it reads carry no `--locked`,
because the red run is not a gate step and its arguments are not `args_of`'s. Nothing is lost by it. At Phase 5
the workspace root's `Cargo.toml` and `Cargo.lock` are outside the phase's
staged set — the hook writes them at Phase 7 and at no other phase — so a run
that rewrote the lock would be a change outside the staged set, which the
integrity check refuses by name rather than committing.

A step's arguments are data, and `args_of` is where they live: one function
from a `Step` to the argument list `cargo_step` will run. Every rule about
what a step *invokes* — the doc step's `--document-private-items`, the
`--locked` on each of the six, the flags `package` carries — is then a
property of a returned list, which a validation can assert without running
cargo. Inlined in `run_step`'s arms those rules would be reachable only by
running the command and inferring the arguments from its behaviour, which for
a flag that only widens what rustdoc reads is no observation at all.

**A reworded claim.** Phase 2 writes the slice's claims file and nothing
else, while the sites that cite a claim are in the slice's module, so a rename
cannot land in one phase. A reword is therefore the renamed struct plus, beside
it in the slice's own `src/<slice>/spec.rs`, a deprecated alias for the old
name —
`#[deprecated = "replaced by <New>"] pub type <Old> = <slice>::<New>;` —
which registers no claim, so the graph sees only the new one, and makes
every citation of the old name warn with its replacement. Phase 2's check
does not lint, so those warnings do not reach it; the post-edit hook does
lint, and hands the agent every citation of the retired name after each
edit. That list is the cascade in flight — the sites Phases 3 and 4
revisit — and not this phase's to fix: the citing module is outside its
policy, and an attempt to edit it is refused. Phase 7's gate denies them as
it always did, so no citation of a retired name survives the slice, and an
alias no citation names is deleted by the next Phase 2 on the slice.
The alias lives beside the claim it retires because that is where the old
path resolved, and a path that no longer resolves is a compile error rather
than the warning the cascade is made of. The form is a `pub type` and not a
`pub use`: a `pub use` of a deprecated item warns at its own definition site,
so the alias would deny the gate by existing. A `#[deprecated]` `Spec` struct cannot play this part: once its
citations move it is a registered claim with no implementer, which checks
10 and 11 refuse, and only Phase 2 may delete it — the same phase that
cannot move the citations.

Phase 5 is the check no other tool runs. The slice's claims are the `SPEC`
records whose source file is the slice's claims file — `layout::spec_file`'s
answer, joined onto the claims crate (kebab-case slice name
to snake_case module), read from the registry dump the mutation subcommand
already uses — never from Rust source (README constraint 2). The
validations citing them are the `VALID` edges on those claims, each
carrying the test's item path; each test runs alone, `cargo test --lib -p
<package> -- --exact <path>` in the package that holds the slice's claims,
and the outcome is its exit status. A claim
with no validation, or a validation that passes, is named in the failure. A
slice whose spec file registers no claims is a failure too ("no claims for
slice `<name>`"), never a vacuous pass.

**The red set** is what changed since the slice was last gated. The base
is the newest commit reachable from `HEAD` whose subject starts `phase 7:`
— any slice's, since a gate commit leaves every other slice's spec file as
it was. The red set is the slice's claims, from the registry as above,
whose definition the branch added since that base: the claim's name, as
`struct <Name>`, on an added line of `git diff <base>` over that same claims file
in the crate that holds the slice's claims — the slice's crate, or its
companion (the path policy, below). With no gate commit in the history the whole file is
added and the red set is every claim — a fresh slice. On a Phase 8 edit the
red set is exactly the claims Phase 2 renamed or added, since a reword is a
rename (the `phase-check` section above); the slice's other claims keep
their green validations, which Phase 7's gate runs. An empty red set on a
branch with a gate commit is a failure naming the base ("no claim added
since <base>: nothing for phase 5 to be red about") — a Phase 8 edit that
changes no claim has no Phases 3–7, and the workflow stops with that
decision. The graph still comes from the registry alone; the diff decides
only which of its names are new.

`--slice` defaults to the slice the current branch names: the branch's name
with the `lld/` prefix removed and, when what remains contains `--`, the
part before it — `lld/phase--companion` is a change to the slice `phase`,
made on its own branch because the branch that built the slice is kept, and
git admits no `lld/phase/companion` beside an `lld/phase`. A detached `HEAD`
or a branch not of that form names no slice, which fails phase 5 naming the
convention and is irrelevant to the other phases.

**`check_red` resolved the wrong claims file for a companion-held
crate-root slice, and blocked a live change on 2026-09-15.** Measured
against `bbe2ece`: `check_red` (`mod.rs:1401-1409`) computes
`layout::spec_file(project, slice)?` and `SliceCrates::resolve(...)?`, and
hands both to `red_set`. `layout::spec_file`'s `CrateRoot` arm
(`layout/mod.rs:237-243`) answers the **crate-relative** `src/spec.rs`,
naming no crate — deliberately: its own doc (`layout/mod.rs:340-365`) states
the answer is "under no crate," and which crate it is joined onto "the phase
policy's companion rule decides and not this module." `spec_diff`
(`mod.rs:1608-1610`) does `crate_root.join(spec_file)` where `crate_root =
crates.claims_crate()` (`policy.rs:92-94`, which already answers the
companion correctly). For a companion-held crate-root slice — `lid_rs_macros`,
whose companion is `lid-rs` — that join is `lid-rs/src/spec.rs`, a file that
exists in no revision; the real claims live at
`lid-rs/src/lid_rs_macros/spec.rs`. An empty diff means no `+ pub struct`
lines, so the red set looks empty. Worse — and not confined to the
companion case — `slice_claims`'s suffix branch (`mod.rs:1526-1535`,
matching `s.file == file || s.file.ends_with("/{file}")`) turns the wrong,
crate-relative `src/spec.rs` into a **non-empty but wrong** claim list for
*every* crate-root slice, own seat included: `layout::spec_file` answers
the same crate-relative `src/spec.rs` for `cargo-lid-rs`, `lid-rs-shape`,
`lid-rs-pipeline` and `xtask` alike, and the suffix matches every one of
their registered claims at once — `cargo-lid-rs/src/spec.rs` (sixteen
specs), `lid-rs-shape/src/spec.rs` (twenty-five), `lid-rs-pipeline/src/spec.rs`
(seventeen), `xtask/src/spec.rs` (one), fifty-nine in all — since a
crate-root slice's crate-relative claims path carries no crate name to tell
one from another. **Every crate-root slice today, own seat included, is
judged against all fifty-nine claims instead of its own**; the
companion-held case this section opened with is the one where the resolved
*file* is also wrong and the *diff* against it is also empty, not the only
case where the claim list itself is wrong. `require_claims`
(`mod.rs:1540-1546`), which refuses only an *empty* list, lets all of this
through. `policy::seat_claims`
(`policy.rs:463-468`) already answers this correctly for the companion seat
— `code.dir.join("spec.rs")`, giving `src/lid_rs_macros/spec.rs` — and is
already validated for exactly this crate-root-form input
(`policy.rs:2180-2182`, driving it with `Path::new("src/spec.rs")`, the
crate-root layout answer, through `Seat::Companion`). `check_red` never
called it.

**The fix routes `check_red` through that existing rule, as a second
caller of the same decision, not a second copy of it.** Replicating the
companion-aware join inside `check_red` was rejected: a defect in a step
definition lives in every copy of it — measured twice in the week before
this one, when the gate's package step and the catalog's own copy of the
same rule turned out to carry the identical bug and had to be fixed as two
separate changes (Behaviour, "The phase-check 7 passage," above; catalog
slice, `catalog::package_invocation`). A third copy of the claims-file rule
would be the third instance of that same failure mode. `seat_claims` takes
`Seat` and `SliceCode`, neither of which `check_red` holds, so the adaptation
is one new function, `policy::claims_file(project, crates) ->
Result<PathBuf, String>`, and one new accessor, `SliceCrates::claims_seat(&self)
-> Seat`, both in `policy.rs` beside `seat_claims` and `claims_crate`:

```text
impl SliceCrates {
    pub fn claims_seat(&self) -> Seat {
        match self.companion {
            Some(_) => Seat::Companion,
            None => Seat::Own,
        }
    }
}

pub fn claims_file(project: &Project, crates: &SliceCrates) -> Result<PathBuf, String> {
    let own = SliceCode::of_own_crate(project, crates)?;
    let seat = crates.claims_seat();
    let code = seat_code(seat, &crates.slice, &own);
    let claims = seat_claims(seat, &layout::spec_file(project, &crates.slice)?, &code);
    let prefix = crate_prefix(&project.root()?, crates.claims_crate())?;
    Ok(prefix.join(claims))
}
```

`claims_seat` makes the one decision `claims_file` needs and no more — the
same has-a-companion test `claims_crate` already answers as a path, answered
here as the `Seat` `seat_claims`/`seat_code` key on, so the two are one
decision with two implementers rather than two decisions that could drift
apart, the same relationship `TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec`
already has across `seat_claims`, `seat_verdict` and `seat_workspace_paths`
(Shape, above). `claims_file` itself makes no decision of its own — every
branch it needs is already made, by `claims_seat`, by `seat_code`, by
`seat_claims`; it composes their answers into one workspace-relative path,
which is a leaf's own work, not a decision bundled with one (the
dispatch/work rule). `check_red`'s own body becomes:

```text
pub fn check_red(project: &Project, slice: &str) -> Result<(), String> {
    let registries = package_registries(project)?;
    let crates = SliceCrates::resolve(project, slice)?.map_err(|refusal| refusal.reason)?;
    let spec_file = policy::claims_file(project, &crates)?;
    let claims = require_claims(all_slice_claims(&registries, &spec_file), slice, &spec_file)?;
    let red = red_set(project, &spec_file, claims)?;
    let outcomes = run_validations(project, &registries, &red)?;
    red_verdict(&unvalidated(&red, &outcomes), &outcomes)
}
```

`SliceCrates::resolve` moves ahead of `layout::spec_file` because
`claims_file` needs it; nothing else about `check_red`'s order changes.

**One workspace-relative path, resolved once — not a crate-relative path
kept alongside a second, corrected join.** `claims_file` answers a path
already relative to the workspace root, via `crate_prefix`, the same
conversion `seat_workspace_paths` already applies to `seat_claims`'s own
answer (`policy.rs:644-646`). `spec_diff` (renamed parameter list, same
body) diffs that path directly — `git diff <base> -- <spec_file>`, with no
`crate_root.join` left to get wrong a second time — and `red_set` and
`added_since` drop the `crate_root` parameter along with it: `git` already
runs at the workspace root (its own doc already says so,
`mod.rs:1604-1606`), so a workspace-relative path needs no crate to be
joined onto at the point it is diffed. Keeping the crate-relative path and
fixing only the join inside `spec_diff` was rejected: it leaves two path
conventions inside one small call chain — a path relative to a crate the
caller must still resolve correctly for every future caller, and a path
relative to nothing in particular for `git` to consume — for no reader's
benefit, since nothing downstream of `claims_file` ever needs the
crate-relative form again.

**The suffix branch in `slice_claims` goes, and `require_claims` does not
gain a second guard.** With `spec_file` now the one, correct,
workspace-relative path, `slice_claims`'s match narrows from `s.file ==
file || s.file.ends_with(&nested)` to `s.file == file` alone — equality, the
same test the claim's own sentence already states ("whose source file is
the slice's claims file"). A wrong path now answers an *empty* list, which
`require_claims` already refuses, naming the file — so the wrong-but-non-empty
hazard is closed as a consequence of the resolution being correct, not by a
second check watching for it. Keeping the suffix branch as a fallback, or
adding a narrower guard beside `require_claims` for the crate-root case
specifically, were both rejected: either leaves the same silent-collision
shape standing for the next caller who passes a bare crate-relative path,
which is exactly the shape that produced this defect.

**`gate_base`'s short-circuit and `layout::spec_file` are both examined
and both untouched.** `gate_base`'s "no gate commit found ⇒ every claim is
red" (Behaviour, "The red set," above) is correct on a fresh slice — every
claim genuinely is new — and nothing in this defect touches it; it is
recorded here so a later reader does not re-raise it having seen this
section. `layout::spec_file`'s crate-relative answer is not a bug this
change corrects: its own doc already states the join is deliberately the
caller's to make, "the phase policy's companion rule decides and not this
module" (`layout/mod.rs:343-344`), and this change is exactly that
caller finally doing so. Changing `layout::spec_file` instead would push a
decision into a slice that already, correctly, declined to make it, and
would change the answer for `slice_dir`'s and `own_document`'s siblings too,
to fix a caller that never asked either of them. `layout/lld.md` is not
amended.

**The claim-by-claim calculus.** Six existing claims sit near this defect;
none is renamed. The test for a rename is whether a claim's *subject*
changed, not whether its sentence was false — and here it was false:
`ASlicesClaimsAreTheSpecsInItsSpecFile` is presently false for every
crate-root slice, own seat included (the widened finding, above), so this
fix makes the code finally say what that sentence always asserted, which
is a code fix and not a claim change. Renaming it regardless would enrol
it in this change's own red set though its subject — what a slice's claims
*are* — never moved. Each of the six already says exactly what this
change still does, and the bug was in code that had not yet been made
to say it back:

- `ASlicesClaimsAreTheSpecsInItsSpecFile` (`slice_claims`) — "the registered
  specs whose source file **is** the slice's claims file" is already
  equality, not suffix; the suffix branch was an implementation
  approximation for a caller that could not yet supply a fully-qualified
  path, never a clause the sentence itself asserted. Unchanged, no wording
  edit. Its existing test (`mod.rs:2476-2506`) drives crate-relative,
  multi-crate suffix scenarios that no longer describe `slice_claims`'s
  contract once its input is workspace-relative; Phase 5 replaces it with
  workspace-relative cases — green work on a claim outside this change's own
  red set, the same shape "Shared leaves on a Phase 8 edit" (Decisions,
  above) already gives that name to.
- `TheRedSetIsTheClaimsAddedSinceTheBase` (`spec_diff`/`added_since`/`red_set`)
  — "diffed... over the slice's claims file, wherever the layout puts that
  file" never mandated a `crate_root` parameter; dropping it is a signature
  simplification once the file handed in is already workspace-relative, not
  a behaviour change. Unchanged, no wording edit. Dropping `crate_root`
  from `spec_diff`, `added_since` and `red_set` touches nine call sites in
  `cargo-lid-rs/src/phase/mod.rs`, not four: three production (`check_red`'s
  own call into `red_set`; `red_set`'s own call into `added_since`;
  `added_since`'s own call into `spec_diff`) and six test, across four test
  functions. This claim's *own* existing test,
  `the_red_set_comes_from_the_spec_files_diff_since_the_base`
  (`mod.rs:2783,2785`), calls the four-argument forms and must be updated
  to the three-argument ones — green work, since the claim's own sentence
  does not change. The other four test call sites belong to three *other*
  claims' own validators — `AProcMacroSlicesClaimsAreHeldByItsCompanion`'s
  (retargeted, not merely updated, below), `AFreshSliceHasEveryClaimInTheRedSet`'s
  and `AnEmptyRedSetAfterAGateFailsTheRedCheck`'s (both below) — and are
  corrected under their own names, not this one's.
- `AFreshSliceHasEveryClaimInTheRedSet` (`red_set`'s no-base branch) —
  unaffected in sentence: "the red set shall be every claim of the slice"
  when no gate commit is reachable names no `crate_root` either. Its
  existing test, `a_fresh_slice_has_every_claim_in_the_red_set`
  (`mod.rs:2818`), calls the four-argument `red_set` and must be updated to
  the three-argument one — unchanged sentence, rewritten validator, green
  work.
- `AnEmptyRedSetAfterAGateFailsTheRedCheck` (`require_red_set`'s empty-list
  refusal) — likewise unaffected in sentence. Of its two existing tests,
  `an_empty_red_set_after_a_gate_fails_the_red_check` calls
  `require_red_set` directly and needs no change; the other,
  `a_phase_eight_edit_that_adds_no_claim_has_nothing_to_be_red_about`
  (`mod.rs:2840`), calls the four-argument `red_set` and must be updated to
  the three-argument one — unchanged sentence, rewritten validator, green
  work.
- `AProcMacroSlicesClaimsAreHeldByItsCompanion` (`claims_crate`) — "the
  package that holds the slice's claims... shall be the companion" is
  exactly what `claims_seat` also answers, as a `Seat` rather than a `Path`.
  Unchanged, no wording edit; gains a second implementer, `claims_seat`,
  the same way `TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec`
  already has three (`policy.rs:462,610,635`). The bug was never here:
  `claims_crate()` already named the right crate; `check_red` simply never
  asked which *file* inside it. It has two existing validators:
  `a_proc_macro_slices_claims_are_held_by_its_companion`
  (`policy.rs:2208-2214`, driving `with_companion()` and an inline
  `SliceCrates { companion: None, .. }`), which tests `claims_crate`
  directly and needs no change; and the end-to-end test at
  `mod.rs:2789-2807`,
  `the_red_run_diffs_the_spec_file_in_the_crate_that_holds_the_claims`,
  which hands `red_set` the *wrong* crate (`&crates.own`, `mod.rs:2805`) to
  show that the wrong crate gives the wrong answer — the only place this
  claim is demonstrated against a wrong answer rather than merely
  restated. Once `red_set` takes no crate at all, there is no wrong crate
  left to hand it, and rewriting the test to the three-argument form the
  way the other call sites are updated would leave it exercising the claim
  not at all. **The validator is retargeted, not updated:** it moves to
  `policy::claims_file` itself, which still takes `crates` — one
  `SliceCrates` built with a companion and one without
  (`SliceCrates { companion: None, .. }`), over the same fixture,
  `claims_file` answering the companion's module spec file for the first
  and the own crate's for the second. That is a direct observation of the
  rule the decision itself makes — strictly better than observing it
  through `red_set`'s downstream effect, which is what the retired test
  did — and remains green work outside this change's own red set, since
  the claim's sentence does not change.
- `TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec` (`seat_claims`) —
  not touched at all, not even a wording check: `seat_claims` is already
  correct and already validated against exactly this crate-root-form input
  (`policy.rs:2180-2182`). Gains a fourth citer, `claims_file`, which relies
  on the same fact `seat_verdict` and `seat_workspace_paths` already cite it
  for.
- `ASliceWithNoClaimsFailsTheRedCheck` (`require_claims`) — unaffected;
  this is the arbitration recorded above under "the suffix branch goes":
  the claim already covers the empty-list case this fix now reaches instead
  of the wrong-but-non-empty one. No change, no new citer.
- `TheBaseIsTheNewestGateCommitReachableFromHead` (`gate_base`) — examined
  and untouched, per the row above.

No claim in this change is renamed; nothing here enters the existing
tallies of reworded claims elsewhere in this document (Decisions, "The red
set for this change," and the closing paragraphs below it).

**One of the two new claims is new work `check_red`'s own mutants must
also be checked against, not only `claims_file`'s.** cargo-mutants
replaces a function's return value wholesale — a whole-body mutant, never
a call argument and never an individual match arm — so no mutant exists at
`check_red`'s own call site that reverts to a hand join or swaps which of
`crates.own`/`crates.claims_crate()` is handed to `crate_prefix`; the
mutant that *is* generated there is `check_red`'s own whole-body
replacement, `Ok(())`, already caught end-to-end by the existing validator
at `mod.rs:2930-2940`. A citation on `claims_file` alone would leave that
mutant checked against `claims_file`'s own validators but not this new
claim's, since check 12's plan for a mutated function is exactly the
validators of the specs that function cites ("A narrow citation narrows
the mutant plan"); so
`ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec`
is cited on `claims_file` and on `check_red` alike. The second new claim
carries no such citation — `check_red` implements no matching rule of its
own, only calls what does, so citing it there would widen check 14's
naming and check 12's plan on a false basis; it is `slice_claims`'s own
rule and is cited there alone:

> **`ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec`.**
> When the red run resolves a companion-held crate-root slice's claims
> file, the answer shall be the workspace-relative path under the
> companion's module directory — never the own crate's crate-root-form
> `src/spec.rs` joined onto the companion, which names a file no claim
> lives in.

> **`ASlicesClaimsAreNeverAnotherCratesClaimsFile`.** When a registered
> spec is matched against the slice's claims file, a spec whose own file
> merely *ends with* that path — lying deeper, under another crate — shall
> not be among the slice's claims: the match shall be exact equality
> against the workspace-relative path, never a suffix comparison, and two
> crate-root slices in different packages shall never share a claim.

Both follow this section's own convention and carry `#[lid(free)]`, the
mark every neighbouring red-run claim already carries (`ASlicesClaimsAreTheSpecsInItsSpecFile`
through `AGreenValidationFailsTheRedCheck`, `spec.rs:261-342`) rather than
the controlled single-trigger grammar. The first is cited on `claims_file`
and on `check_red`; `ASlicesClaimsAreNeverAnotherCratesClaimsFile` is
cited on `slice_claims` alone — no citation on `check_red` or
`all_slice_claims` is needed for it, because neither implements the match
rule itself, only calls what does, and a mutant in either's own body is
not a mutant of the matching logic this claim is about.

**Why a second claim, and why it is not a restatement of the first.**
Dropping this second claim and carrying the whole fix on
`ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec`
alone was rejected. `slice_claims`'s own change — from a suffix match to
exact equality — is the *larger* of this defect's two fixes by blast
radius (the widened finding, above: it is what makes every crate-root
slice's own-seat resolution wrong today, not only the companion-held one),
and `ASlicesClaimsAreTheSpecsInItsSpecFile`, the claim `slice_claims`
already carries, is not in this change's red set — its `struct` line is
untouched, so Phase 5 has nothing there to reread. With no second new
claim, nothing would ever demonstrate the matching fix failing at all: the
first new claim reddens through `claims_file`, never through
`slice_claims`'s own exact-match body. `ASlicesClaimsAreNeverAnotherCratesClaimsFile`
is answerable as its own sentence, not a restatement of
`ASlicesClaimsAreTheSpecsInItsSpecFile`, despite naming the same function:
the existing claim says what a slice's claims *are*; this one says what
they are *not*, and the two differ observably only where two registered
files stand in a suffix relationship with each other — a configuration
`ASlicesClaimsAreTheSpecsInItsSpecFile`'s own validator (`mod.rs:2476-2506`)
never constructs, since every case there names one file with no other
file suffixing it.

**How Phase 5 makes each new claim red.** Both are functions with an
observable wrong answer, not data — neither needs the "an item to cite"
workaround (Behaviour precedent, "Data-implemented claims," referenced in
this workspace's own memory of past slices).

`ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec`
reddens through `claims_file` itself, driven with a fixture this workspace
already knows how to build: a two-member workspace (the `two_member_workspace`
or `fixture::workspace` shape already used at `mod.rs:1829-1848` and
`layout/mod.rs:882`) whose *own* crate is the slice — a crate-root member
holding no `src/<slice>/` of its own, so `Form::of_slice` resolves it
`CrateRoot`, via `form_in` (`layout/mod.rs:462-467`) — and whose manifest
names a companion, which holds `src/<slice>/spec.rs`. Against `todo!()`
the call panics, which is red; against the old, unrouted logic it would
have answered `<companion>/src/spec.rs`, a file the fixture never creates,
which is red for the reason that matters — a wrong answer, not an absent
one. Asserting `claims_file(&project, &crates) == Ok(companion.join("src")
.join(slice).join("spec.rs"))` is the whole test. `check_red`'s own
citation is exercised the same way indirectly, once `all_slice_claims` and
`require_claims` are wired to the same fixture's registry.

`ASlicesClaimsAreNeverAnotherCratesClaimsFile` reddens by driving
`slice_claims` directly, with no project or filesystem needed: two records
whose workspace-relative files are `"vendor/mac/src/spec.rs"` and
`"mac/src/spec.rs"`, queried with `Path::new("mac/src/spec.rs")`. The
old, suffix-matching body answers both — `"vendor/mac/src/spec.rs"` ends
with `"/mac/src/spec.rs"` — which is red; the exact-match body answers only
the second. The realistic case this guards — a crate-root slice's
`src/spec.rs` matching every other crate-root slice's own — needs a
workspace-relative *caller* to no longer expose it at all once `claims_file`
is the one building the input, which is why this test constructs the
collision directly against `slice_claims` rather than trying to reproduce
it through `check_red`: the leaf's own invariant must hold regardless of
what its current caller happens to pass.

**Hazards specific to this change's own phases.** This is a change to the
`phase` slice, which is the phase agents' own machinery (Decisions,
"Trusted binary in the tool's own workspace," above): the hooks run the
*installed* `cargo-lid-rs`, not this change's own working tree, so a
`todo!()` in `check_red` or `claims_file` between this change's own Phase 3
and Phase 6 does not disable the hooks mid-slice — but the binary must not
be reinstalled in that window, or the hooks acquire a `todo!()` on their
own path and every subsequent phase's stop fails closed for a reason no
worker on this slice caused. And `phase-check 5` for *this* change runs
against the `phase` slice itself, which is a module slice and not
companion-held (`Form::Module`, its document at `cargo-lid-rs/src/phase/lld.md`),
so the defect this change fixes does not affect this change's own Phase 5
check — the red run for this branch resolves its claims file the ordinary,
already-correct way regardless of whether `claims_file` yet exists.

**A third hazard: the Shape table's own `red_set` row is knowingly false
for one window this change cannot avoid.** No phase agent may write
`lld.md` — `admits_file` refuses it at every phase, regardless of which
directory a phase otherwise writes in — so the row recording `red_set`'s
(and `added_since`'s and `spec_diff`'s) corrected signature cannot be
landed by the phase that changes those signatures; it is a main-session
hand commit, made immediately after that phase and before the next
`phase-check 1` (Shape, above). Nor would a later phase's own gate catch
the row going stale in the meantime: `ShapeAgrees`, the check that would
disagree with a row still naming the old four-argument signature once the
code reads three, runs only under `Step::LldChecks`, which `plan` gives to
`Phase::One` alone — Phase 7's own plan (`gate`, above) carries no such
step. Between the phase that lands the signature change and the hand
commit that corrects the row, the Shape table is knowingly false and no
gate step in that window will say so.

Phase 7 is README §4.5 as the tool runs it: the same commands in the same
order, **one** `cargo package` naming every workspace package whose metadata
does not say `publish = false` — when the workspace has one to name — `sync
--check` and `mutants` invoked through the library rather than as
subprocesses.

**A workspace that publishes nothing is the other legitimate shape, not a
degenerate one.** An internal application, a workspace of binaries, a
private service — none of these publish anything, and this step is meant to
serve them exactly as it serves a workspace that ships crates: by doing
nothing. Defining the set rather than counting it: every place that states
what the package step does *in the abstract* — independent of any one
workspace's actual member list — agrees it is about *publishers*, and none
of them makes having one a precondition for phase 7 to run at all. Measured,
there are five: this passage; `spec.rs`'s claim; README.md's own §4.5
walkthrough (`cargo package -p <a> -p <b> … --allow-dirty`, commented "one
invocation naming every publishing member," `README.md:793`); the skill's
copy of the same walkthrough, `lid-rs/skill/references/phase-7.md:12`
(`# one invocation naming every publishing member; tarballs build
standalone`) — a synced artifact, mirrored to
`.claude/skills/lid-rs/references/phase-7.md` by `cargo lid-rs sync`; and
the catalog slice's own copy, `catalog::table`'s `package` command
(`catalog/mod.rs`), under its own claim
`PackageNamesEveryPublishingMemberInOneInvocation`
(`catalog/spec.rs:325`).

Two further copies read as unconditional too but need no correction, because
they are concrete instances rather than general statements: `CLAUDE.md`'s
own gate block and `.github/workflows/gate.yml` both spell out `-p lid-rs -p
lid-rs-macros -p cargo-lid-rs -p lid-rs-shape` literally — this workspace's
actual four publishers, named by hand — so neither one is a *rule* about
what the step does for an arbitrary workspace, only a correct instance of
running it against this one, which will keep naming these same four crates
regardless of how `gate()` decides whether to run it at all. A third,
`cargo-lid-rs/templates/gate.yml` — what `init` scaffolds a new consumer
project with — carries no package step at all (measured: `check`, `clippy`,
`doc`, `test --doc`, `test --lib`, `sync --check`, `mutants`, nothing else),
so it is already compatible with a workspace that publishes nothing.

The catalog's own copy of the twin defect is fixed now. `catalog::table`
still lists a `package` row unconditionally, but no longer builds that row's
command itself: `catalog::package_invocation` decides what the row carries,
and where `publishing` is empty it answers `Invocation::NothingToDo` rather
than chaining `"package"` with no member at all. The shape of the fix
differs from `gate()`'s own: `gate()` can simply drop the step from the list
it builds, but the catalog cannot drop the row the same way, because
`run_with` resolves commands by name and an absent `package` row would make
it refuse a command that exists. So the catalog keeps the row and gives it
`Invocation::NothingToDo`, an invocation that runs no tool and answers a
pass. That was the `catalog` slice's own change, ledgered separately, not
this one's.

`gate()` was written as though every workspace has a publisher: it pushed
`Step::Package(publishing.to_vec())` unconditionally, so a workspace with
none got a step whose own definition named nothing — not a step that runs
harmlessly for such a workspace, but one whose meaning has no referent
there.

The consequence is not harmless. `args_of` flattens an empty name list into
`["package", "--allow-dirty", "--locked"]` — a bare `cargo package`, which
packages *every* member of the workspace, the precise opposite of what the
step exists to do — and `cargo package` does not honour `publish = false` at
all, so the flag cannot rescue the step even in principle. Verified
directly: a one-member workspace whose sole crate declares `publish = false`
reports that crate's `publish` field as `[]` under `cargo metadata` — the
exact value `publishing_members` already filters out — and `cargo package
--allow-dirty --locked` against that workspace packages the crate anyway. A
fix cannot delegate this to cargo; `gate()` itself must never construct a
package step for an empty list.

**The fix is the one condition the omission needs, not a guard around it.**
`gate()`'s floor gains a single combinator, keeping the function the one
chain the dispatch/work rule and this workspace's
`cognitive-complexity-threshold = 4` already hold it to:

```text
let floor = [Step::Check, Step::Clippy, Step::Doc, Step::DocTests, Step::LibTests]
    .into_iter()
    .chain((!publishing.is_empty()).then_some(Step::Package(publishing.to_vec())))
    .chain([Step::SyncCheck, Step::Mutants]);
floor.into_iter().chain(extra.iter().cloned().map(Step::Extra)).collect()
```

`plan`'s signature, `Step`, `args_of` and `run_step` are all untouched, and
the order is exactly as it was: check, clippy, doc, doctests, lib tests, the
package step where there is one to run, `sync --check`, `mutants`, then the
workspace's own extras — `the_extra_steps_follow_the_mutation_step_in_the_order_configured`'s
own assertion that the floor ends at `Step::Mutants` still holds for both
shapes.

**The existing claim is false, not merely silent, about the shape it never
named.** `PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnce` reads
the gate's steps as a fixed sequence — check, clippy, doc, doctests, lib
tests, one `cargo package` naming every publisher, `sync --check`,
`mutants` — with the package step as unconditional a member of that sequence
as `Step::Check` is. A workspace with no publishing member is not outside
the sentence's scope; it is exactly the workspace this tool exists to serve,
and for it the sentence is false: no such step runs at all. That is a
stronger defect than the claim being merely imprecise or silent about a case
nobody had considered — the sentence asserts something about a supported
configuration that does not hold for it.

The claim is therefore reworded and renamed, not corrected in place:
`PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnce` becomes a
`#[deprecated]` alias for
`PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnceWhenAnyPublish`,
which reads —

> When phase 7 is checked, the tool shall run the README §4.5 gate in its
> order — check, clippy, doc, doctests, lib tests, then, only when the
> workspace has a publishing member, one `cargo package` naming all of them
> at once, then `sync --check`, then `mutants` — and when the workspace has
> none, that same order with no package step in it at all.

Renaming enrols the claim in this change's red set. That is satisfiable
here: `gate()` returns to `todo!()` at this change's own Phase 3, exactly as
any function whose behaviour a rename changes must ("A cascade into working
code still needs todo!()"). Every existing call to `plan(Phase::Seven, ..)`
— the renamed claim's own validator among them, once its `#[validates]`
moves to the new name — panics against that `todo!()` rather than returning
a value, which is red for the reason Phase 5 needs: not a wrong answer, but
no answer at all until Phase 6 restores the conditional body. The rest of
the suite going red in the same window is the ordinary Phase-3-to-Phase-6
state this document and its precedents already accept, not a new cost this
change introduces — `gate()`'s only caller is `plan`'s own phase-7 arm, and
phase-check 3/4 (`cargo check --all-targets`, nothing else) and phase-check
5 (each red-set validator run alone, by exact path) never execute the wider
suite that a shared `todo!()` would otherwise implicate.

A second, new claim carries what the renamed sentence's second clause only
states as a conclusion — that the omission must be an *absence*, not a step
naming zero packages, because those are not the same value to `args_of`:

> When `plan` is asked for phase 7 with no publishing member, the vector it
> answers with shall carry no `Step::Package` at all — so a workspace whose
> every member says `publish = false`, or whose metadata names none, runs
> the rest of the floor and no `cargo package`, which without a `-p` would
> package every member: the opposite of the step's own meaning.

`plan` and not `gate` because `gate` takes no phase — only `plan` holds the
`Phase::Seven` arm and is the black-box surface a validation drives, exactly
as `TheExtraStepsFollowTheMutationStepInTheOrderConfigured` is stated over
`plan`'s answer rather than over `gate`'s own parameters, though `gate` is
what `#[implements]` names as the actual implementer of both.

The new claim is named `AGateWithNothingToPackageNamesNoPackageStep`. It is a
sibling of the renamed order claim, not a restatement of it, the same
relationship `spec.rs:99` already draws between
`TheGatesMutationStepDiffsAgainstTheGateCommit` and
`TheBaseIsTheNewestGateCommitReachableFromHead` — two claims about related
but distinct facts, either changeable without the other: the renamed claim is
the gate's rule about order and about what a package step names when one
runs; this one is the rule about what the *variant itself* must be when
nothing publishes — the fact the old code got backwards.

`gate()` cites all three claims live on it: the renamed order claim, the new
no-package claim, and `TheExtraStepsFollowTheMutationStepInTheOrderConfigured`,
unaffected — extra steps still follow `Step::Mutants` regardless of which
shape the floor takes. All three are claims a wrong answer from `gate()`
could falsify: naming the wrong members, running a package step where there
are none to name, or misplacing the extras.

**The renamed claim keeps `#[lid(free)]`, and that is what keeps the
repoint cheap.** Its sentence is the same multi-clause enumeration the
original carried the mark for — a list of steps in order, not one
trigger and one response — so it stays outside the controlled grammar for
the reason it always did. Check 14's guard, `misnamed`
(`lid-rs-macros/src/claim/mod.rs:362`), fires only when `admits`
(`claim/mod.rs:332`) finds no cited path's expected name in the validator's
identifier *and* the assertion `<path as Spec>::FREE` it emits is false for
some cited path; `admits` tests whether the identifier equals the cited
path's `snake_case`, or carries it as a prefix before a `_`. The existing
validator, `phase_seven_runs_the_gate_in_order_packaging_every_publisher_at_once`,
is a *prefix of* the renamed claim's own expected name
(`..._when_any_publish`), not the reverse `admits` requires, so it does not
admit — but because the renamed claim stays free, `misnamed`'s assertion is
`true && ..` regardless, and `cargo check` does not care that the function's
name no longer matches the claim it cites. Phase 5 therefore repoints the
`#[validates]` citation alone; no rename of the function is forced. Had the
mark been dropped, the identical mismatch would fail `cargo check` with
`misnamed`'s own message, and Phase 5 would have had to rename the function
too — which it could, owning that file, but nothing here calls for it. The
new claim needs no such analysis: it is a fresh claim with a fresh test, so
Phase 5 simply names the test for it from the start, admitted from the
first commit.

**The cascade plan, seat by seat.** Eight sites cite the renamed claim
today, not seven — `mod.rs`'s five `#[implements]` sites (`Step` at `:85`,
`plan` at `:1247`, `gate` at `:1265`, `run_step` at `:1305`, `args_of` at
`:1372`), its one `#[validates]` site (the test at `:2199`), and two more in
a different file, `project.rs`'s `publishing_members` (`:128`) and
`is_member` (`:196`). Each needs a named seat, because a deprecation
warning left standing anywhere is a `cargo clippy -- -D warnings` failure
at Phase 7, and the citation repoint itself is not a behaviour change at
any of the eight — `gate`'s own body changes for an unrelated reason, its
own logic edit, not because its citation moved:

- The five `#[implements]` sites in `mod.rs` sit inside the slice's own
  directory throughout Phases 3, 4, 5 and 7 (`own_table`/`companion_table`,
  `policy.rs:490-497` — the whole directory is theirs, unrestricted, once
  Phase 2 has closed). `gate`'s own body already returns to `todo!()` at
  Phase 3 for this change, so Phase 3's own commit — already touching this
  exact file for the real edit — carries the other four attribute repoints
  alongside it, at no added cost: none of the four changes behaviour, so
  none needs its own later phase to justify touching the line.
- The one `#[validates]` site is Phase 5's, by this document's own
  precedent (`spec.rs:311-314`): "Phase 5 owns the file those validators
  live in and repoints each citation to the new name while the function
  keeps its old one."
- `project.rs:128` and `:196` are in **no** phase's row at all: `phase`'s
  own crate is `cargo-lid-rs`, but `project.rs` sits outside `src/phase/`,
  which is the only directory `own_table`/`companion_table` ever admits
  beyond `src/lib.rs` (Phases 3/4 only) — no phase agent 3 through 7 can
  write it. A third hand commit joins the two this document already names
  (`Project::setting_node`, `lld.md:564-566`; `pub mod spec;`,
  `lld.md:842`), in the same slot those two already use — between Phase 2
  and Phase 3, the moment the renamed claim and its `#[deprecated]` alias
  exist in `spec.rs` for the attribute to name. Landing it there, rather
  than waiting, costs nothing (nothing in Phases 3-6 reads or writes
  `project.rs`) and rules out forgetting it before Phase 7's clippy step
  fires on the standing deprecation warning.
- `README.md:793` and `lid-rs/skill/references/phase-7.md:12` are
  documentation, not code: nothing in this slice's own gate reads either
  for correctness (`sync --check` verifies the skill copy mirrors
  `.claude/skills/lid-rs/references/phase-7.md`, not that either says
  anything true), so neither is on a clock relative to this slice's own
  phases. Both are corrected by hand, alongside `lld.md`'s own passage
  above, as a documentation commit — `README.md`'s directly, the skill
  reference through `lid-rs/skill/references/phase-7.md` followed by
  `cargo lid-rs sync` so the mirrored copy under `.claude/` does not go on
  quietly stating the old, unconditional rule. The catalog's own copy is
  named above and is that slice's change, not a ninth site here.

`plan`, `run_step`, `args_of`, `Step`, `publishing_members` and `is_member`
keep citing the order claim once repointed, under whichever seat names
them above; none of them needs the new claim, because the empty-publishing
decision is made entirely inside `gate()` before any of them is reached —
`publishing_members` still answers `vec![]` correctly and is not touched,
and `args_of` still turns a non-empty `Step::Package` into the right
invocation, exactly as before.

**Both red-set validators go red through the same `todo!()`, never through
a wrong-but-compiling answer — the ordinary Phase-3-to-Phase-6 window, not
a gap in this design — so check 12 is the new claim's only real guard once
Phase 6 lands the real body.** `gate()` cites both the renamed order claim
and the new no-package claim, and check 12 plans a mutant from exactly the
specs the mutated function itself cites, so a mutant that flips
`!publishing.is_empty()` to always `true` is killed by the new claim's own
validator — driven with an empty list, it finds the package step still
there — and a mutant that flips it to always `false` is killed by the
renamed order claim's validator — driven with a non-empty list, it finds
the package step gone. One condition, tested from both sides by the two
claims that between them cite the function that decides it.

**Why this workspace's own gate has never taken the omitted path, and why
that is not a curiosity about one bug.** Measured against this workspace's
own `cargo metadata`: `lid-rs`, `lid-rs-macros`, `cargo-lid-rs` and
`lid-rs-shape` report `publish: null` (publishable); `lid-rs-pipeline` and
`xtask` report `publish: []` (`publish = false`). `publishing_members()` is
asked once, of the whole workspace, so it answers empty only when *every*
member is non-publishing — here it never does, because four always are. A
workspace this tool is meant to serve — one where every member says
`publish = false` — is a shape this workspace's own gate cannot take on, no
matter how many slices it ships or how long it self-hosts. That is the
general property: self-hosting exercises the tool against exactly the
shapes its own workspace happens to have, and a branch whose condition this
workspace's own shape always satisfies, or never satisfies, is invisible to
its own gate regardless of how thoroughly everything else is exercised.
This defect reached the tool from downstream — `refractory`, whose every
member says `publish = false` — precisely because that workspace has the
shape this one cannot.

**One invocation, not one per package, and the difference is the whole gate.**
This step ran `cargo package -p <crate>` per publishing member. That form
resolves each crate's dependencies against a registry, so a workspace whose
members depend on each other at a version no registry holds — which is every
workspace between releases, this one included at `0.2.8` — fails on the first
member. And `gate()` stops at the first failure while ordering `Package`
before `SyncCheck` and `Mutants`, so **`sync --check` and check 12 have never
run under this hook, for any slice.** Both were gated by hand for every slice
that shipped, which is the gate this tool exists to make unnecessary.

One invocation naming every member resolves the siblings against each other
and succeeds — verified by hand at slice 22's gate, where it packaged all
three crates that the per-crate form could not. The catalog slice designed
that repair and named this module as the only place that can apply it; this is
the change it was the precondition for. The README's list stays canonical
(§4.5: "every copy of the list a project keeps must match"); this is one
more copy, held to the same rule. Steps a workspace appends after the floor —
this one's `mdbook build book` — are the workspace's to declare and the tool's
to run; see *The floor is the tool's, and the steps after it are the
workspace's* below.

**The doc step documents private items.** The gate's rustdoc step is `cargo
doc --no-deps --document-private-items`, with `RUSTDOCFLAGS` denying
`rustdoc::broken_intra_doc_links` — the form README §4.5 states and the
catalog's `doc` command already runs. Without the flag rustdoc never visits a
private item, so a broken link in a private item's doc comment is not an
error but an item rustdoc did not read: a whole class of the failure the
step exists to catch is invisible to it. A LID slice's items are
predominantly private — every leaf below the module's surface — so the
weaker form checks the smaller half of what the claims cite.

**Check 12's base is the last gate, not the trunk.** The gate's mutation step
carries no base as data; `run_step` resolves one when the step runs, passing
`mutation_base(project)?` into `mutants::run(&["--diff-base", base])`. That
base is the newest commit reachable from `HEAD` whose subject starts
`phase 7:` — the same commit the red set takes as its base, asked of the same
`gate_base` — and, when the history holds no such
commit, `git merge-base main HEAD`, the point the branch was cut from. Both
answers name what *this* branch's phases have changed since the slice was
last whole; neither is the trunk. When the merge base cannot be computed —
no `main`, or no common ancestor — the step fails naming the ref, rather
than falling through to a base that would mean something else.

The scope is the whole difference between a gate that runs under the hook and
one that does not. Measured here on 2026-09-11: with `main` as the base,
check 12 offered **1,390 mutants** and took about seventeen minutes, past the
600 s the harness allows a subagent between stream events; with the newest
gate commit as the base it offered **six**. A gate whose cost grows with the
distance to the trunk is a gate that stops running the moment a branch is a
few slices old, and the phase it protects is then the one committed by hand.

The base is the *gate's*, not the tool's. `cargo lid-rs mutants` run by hand
keeps its own default — the configured scope, `--full` or `--diff-base <ref>`
as the human gives it — and this project's CI keeps `--diff-base
origin/main`. The three ask different questions and deserve different
answers: a phase asks what this phase changed, a human asks what they are
looking at, a release asks what the branch changed against the trunk.

**The floor is the tool's, and the steps after it are the workspace's.**
README §4.5's list is where the gate starts and not where it ends: "This list
is the floor; a workspace appends build-integrity steps of its own after it,
and every copy of the list a project keeps must match." A workspace declares
its own steps in its root manifest, each one a command:

```toml
[workspace.metadata.lid_rs]
gate_extra = [["mdbook", "build", "book"]]
```

An entry is a program and its arguments. [`plan`](crate::phase::plan) appends
one `Step::Extra` per entry, in the order
configured, after [`Step::Mutants`](crate::phase::Step::Mutants) — so the
cheapest and most specific steps still fail first, and the workspace's own
steps run last, against a tree the floor has already accepted. `phase-check 7`
runs them, which is to say the stop hook runs them: a `phase 7:` commit is
made only when the workspace's steps pass too, and a step a project keeps by
hand becomes one line of configuration instead of a line in a runbook.

An entry runs at the workspace root, as a program and not through a shell. The
first word is the program and the rest are its arguments, so no quoting
grammar, word splitting, or variable expansion stands between the manifest and
the process — the same reason a step's cargo arguments are a list and not a
string. Failure is the gate's failure, naming the entry and carrying its
output: the program exiting non-zero and the program not being on the machine
at all are the same answer, because a step that could not run is not a step
that passed. The argument list is the entry's own and
[`args_of`](crate::phase::args_of) answers nothing for such a step: `--locked`
is a rule about what *cargo* is invoked with, and an extra step invokes
whatever the workspace named.

`gate_extra` is read from what `cargo metadata` reports and never by parsing
a manifest: the `[workspace.metadata.lid_rs]` table of the metadata document,
falling back to the `[package.metadata.lid_rs]` table of the package whose
manifest is the workspace root's when the workspace table does not name the
key — the two-step reading `mutation_scope` already has. The fallback is what
makes the key available to a project that is one package and no workspace,
which is what `init` scaffolds and what this slice's fixtures are: such a
project has no `[workspace]` table for the workspace form to sit under, so
its key is the root package's, exactly as `mutation_scope` is there.

The reading is split the way `companion`'s is, and for the same reason.
`Project::setting_node` is the raw door — one key's JSON node from the
metadata document, or none — and it implements no claim, because "which node
the metadata holds" has no wrong answer for a validation to catch.
`policy::gate_extra` is where that node becomes a plan's worth of steps, and
the three rules about the value are its: an absent key is the empty list, so a
workspace that configures nothing runs the floor and only the floor, and no
consumer's gate changes by upgrading; a value that is not a list at all — a
string, a table — fails the check naming `gate_extra` and what it found
instead, since it is neither an absent key nor an entry; and an entry that is
not a non-empty list of strings fails the check naming `gate_extra` and the
entry it could not read. A gate step that cannot be read is not a gate step
that is silently skipped (constraint 3). The split is not tidiness: a claim
whose only implementer is a hand-landed door in `src/project.rs` has no Phase
3 to leave it `todo!()` and therefore no Phase 5 that can make it red, so the
parse belongs in the slice, where every phase of the walk reaches it.

[`check`](crate::phase::check) builds its plan from that answer —
`plan(phase, publishing, policy::gate_extra(project)?)` — which is the one
place the value is read, so a `gate_extra` the tool cannot read stops the
check where the plan is built, at whichever phase is running, rather than
surviving five phases and stopping the gate.

Two hand commits carry this, and their moments differ. `Project::setting_node`
lands in `src/project.rs` between Phase 2 and Phase 3 — the slot this
workspace already uses for landing `pub mod spec;` by hand and for
`package_setting_at` before it — because Phase 3's skeleton calls it, and the
callers that call it cite claims that do not exist until Phase 2 has written
them. The workspace root manifest's `gate_extra = [["mdbook", "build",
"book"]]` lands *after* the gate_extra change's own Phase 7, once the installed
`cargo-lid-rs` has been refreshed from the merged tree, in the same
documentation commit that changes CLAUDE.md's gate block from `mdbook build
book` "run by hand" to a configured step. The order is forced by the hooks
running the installed binary rather than the working tree: a key added earlier
is a key the old binary does not read, so it would not make `mdbook build
book` run in the gate_extra change's own gate, and it would sit in the manifest naming a
step nothing runs. Phase 5's fixture takes the same road as `init`'s scaffold:
its key joins the `[package.metadata.lid_rs]` table `init` already wrote to
the `app` package's manifest (beside `mutation_scope`), since a lone package
has no `[workspace]` header the workspace form could sit under, and a second
`[package.metadata.lid_rs]` header would be a table redefinition `cargo
metadata` refuses. That fixture is also what exercises the fallback: a
validation of the read-from-metadata claim takes the package form, so the
door's second step is not left unobserved.

**An extra step may not write into the tree.** The stop hook's integrity pass
reads `git status --porcelain` against `HEAD` and filters it by the staged
set, refusing the stop when anything at all outside that set has changed, and
an extra step runs inside the check — so a step whose output lands on a
tracked or untracked path makes the phase's commit impossible, naming that
path. A step whose output goes under the target directory, or to a path the
project ignores, is unaffected, because `git status` never offers it. (`mdbook
build book` writes `book/book`, which this workspace ignores.)

Two costs stay the workspace's to weigh: the wall clock, and the `PATH`
dependency. An extra step's time is added to the detached job's own
running time, not to the stop hook's call, so no watchdog bounds it
(Deferred 6). And a step's program is resolved on the machine's `PATH`, so
a gate configured with a tool the machine lacks fails there and passes
elsewhere — which is what an extensible floor means: the tool answers for
the floor, and the project answers for the rest. An extra step is the project's, not the pipeline's, so
it carries no catalog name and `cargo lid-rs catalog` does not list it.

### `Step::LldChecks` joins the gate

**The gap this closes was already named, twice.** `lld_review/lld.md`'s
own Deferred item 3 states it and sets a condition: closing it "would put
every document's agreement inside the gate's longest phase, so it is worth
measuring the added time before it is added." And this document's own
"Hazards specific to this change's own phases" passage, above, records the
live instance: the `red_set` Shape row went stale between the phase that
narrowed its signature to three parameters and the hand commit that
corrected it, and "no gate step in that window will say so," because
`ShapeAgrees` "runs only under `Step::LldChecks`, which `plan` gives to
`Phase::One` alone — Phase 7's own plan (`gate`, above) carries no such
step." Both passages are this section's reason to exist; neither is
reopened here.

**The condition is now met.** Measured 2026-09-15, three runs of `cargo lid-rs
lld-check --slice phase`: 0.10 s, 0.08 s, 0.09 s — call it 0.09 s; three
samples at this precision do not support a third significant figure. "The
gate runs detached," below, measures the gate itself at 1087 s (measured
2026-09-13): 854 of it is check 12, and the other seven floor steps together
with this workspace's own `gate_extra` book build are about 233. The ten
LLD checks add under a tenth of a percent to the gate's own length and shell
out to nothing; their heaviest read, `lid_rs_shape::signatures`, is 70 ms
over this workspace's largest crate (`lld_review/lld.md`'s own measurement,
"How the code is read"). A deferred item closed by a condition should
record the number that closed it, which is why both figures are stated here
rather than left to the reader to trust.

**Where it joins: first, before `Step::Check`.** Not appended after the
existing floor, and not placed beside the other document-ish steps
(`Step::SyncCheck`, which reads the synced skill artifacts, sits between
`Step::Package` and `Step::Mutants`). A check that costs 90 ms and needs no
build must not wait behind 854 seconds of mutation testing to tell a human
their document has stopped describing their code — the floor already orders
its own steps cheapest-and-most-specific first ("README §4.5's list is the
floor," above), and this is that same rule applied to the one step this
change adds. `gate()`'s floor keeps the single chain the dispatch/work rule
holds it to, with one more link at its head:

```text
let floor = [Step::LldChecks, Step::Check, Step::Clippy, Step::Doc, Step::DocTests, Step::LibTests]
    .into_iter()
    .chain((!publishing.is_empty()).then_some(Step::Package(publishing.to_vec())))
    .chain([Step::SyncCheck, Step::Mutants]);
floor.chain(extra.iter().cloned().map(Step::Extra)).collect()
```

`plan`'s signature, `Step`, `args_of` and `run_step` are all untouched — the
same sentence the no-package fix's own narrative makes about its change,
above, and true again here: only the literal `gate()` builds changes.
(The floor gains one further link later still, `Step::Regen` inserted
immediately before `Step::LibTests` — Behaviour: "Keeping each crate's
`trace.md` fresh, as `Step::Regen` in the floor," above — by the same
one-link-at-a-time rule this section states; that insertion is this
document's own, not this section's, and is not shown a second time
here.)

**The one ordering cost this section's own ruling accepts, on the record.**
Two of the ten LLD checks, `GuidelineNamesEveryCheck` and
`ReaderObservesOnly`, read the project's own SYNCED `.claude/` artifacts —
`.claude/skills/lid-rs/references/lld.md` and
`.claude/agents/lid-rs-lld-review.md` respectively
(`lld_review/mod.rs:460-465, 525-530`) — not the canonical `lid-rs/skill/`
and `lid-rs/agent/` copies `sync` mirrors them from. A project whose
`.claude/` copies have drifted from what its own `lid-rs` dependency ships
is exactly what `Step::SyncCheck` exists to catch, with a message that says
so directly: run `cargo lid-rs sync`. Placing `Step::LldChecks` first means
such a project now meets that same drift at the gate's very first step
instead, through one of these two checks, with an `lld_review` failure
naming a stale checklist or an unexpected tool declaration — a symptom of
the drift, not the drift itself named the way `Step::SyncCheck` names it.
Cosmetic, since the underlying fact and the fix are the same either way, but
it is the cost of putting the cheapest, most specific check first: the first
failure a de-synced project sees is no longer the one step whose message
tells it what to run.

**The existing order claim is false about the position it never named, the
same shape of defect the no-package fix's own claim carried.**
`PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnceWhenAnyPublish`
reads the gate's steps as beginning at `Step::Check`; once `Step::LldChecks`
runs first, that is no longer where the sequence starts, and the sentence is
false about the order rather than silent about a step it had not yet
considered. It is therefore reworded and renamed, not corrected in place —
renaming enrols it in this change's red set, which is satisfiable exactly as
the no-package fix's own rename was: `gate()` returns to `todo!()` at this
change's own Phase 3, so every call to `plan(Phase::Seven, ..)` panics until
Phase 6 restores the real body, which is red for the reason Phase 5 needs.
The new name is
`PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`,
and its own name is where the first ambiguity a review of this section found
lived: "the LLD checks first, then the gate" reads as two things in
sequence, one of them outside README §4.5, when `Step::LldChecks` sits in
`gate()`'s own floor (the code sketch, above) and is returned by
`plan(Phase::Seven, ..)` exactly as `Step::Check` is. It is not a pass the
tool runs *before* the real gate; it is the gate's own first step, and
README §4.5 is revised to say so — a divergence between the README and what
the tool does is a doc bug first (tenet 1), not a fiction kept to avoid
editing the spec. The claim's sentence is written to say exactly that —
the order *begins with* the LLD checks, not that the checks come first and
the gate second:

> When phase 7 is checked, the tool shall run the README §4.5 gate in its
> order, beginning with the LLD checks, then check, clippy, doc, doctests,
> lib tests, then, only when the workspace has a publishing member, one
> `cargo package` naming all of them at once, then `sync --check`, then
> `mutants` — and when the workspace has none, that same order with no
> package step in it at all.

`PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnceWhenAnyPublish`
becomes the `#[deprecated]` alias, on the same form the file already uses
twice over: `#[deprecated = "replaced by
PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish"]
pub type PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnceWhenAnyPublish
= PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish;`.
The mark stays: the sentence is still one multi-clause enumeration of steps
in order, not one trigger and one response, which is the reasoning the
no-package fix's own rename already gave for keeping it (Decisions, "Whether
the phase-7 order claim is still true," above), and nothing about that
reasoning changed by adding one more clause to the front.

**The name accretes, and that is accepted.** At ninety-odd characters the
new name is longer than any other claim in this file, and the next gate
change will make it longer still. That is not cosmetic: a rename is the
only mechanism that enrols a claim in a change's red set — check 14 gives
Phase 5 no other lever, since a claim goes red by carrying a name Phase 5's
validator must first fail against — and a rename requires a name that
differs from the one before it. A claim whose SUBJECT is a whole ordered
list is therefore renamed on every edit to that list, whatever naming style
is chosen, because the list is exactly what changed; encoding the delta
into the name, rather than choosing a shorter name that hides which step
moved, is the honest option among what is available, not brevity for its
own sake. Recorded rather than solved: a claim asserting a whole ordered
list will keep churning its own name this way, once per list edit, and
splitting it into one claim per step — so inserting a step renames nothing,
or renames only the neighbours whose position moved — is the alternative
nobody has costed against the churn this change accepts here (Deferred item
18, below).

**Both aliases are kept — reversed after review, not left unnoticed.** An
earlier draft of this passage had this change delete the 0.3.13 alias,
`PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnce`, from `spec.rs`
at the same moment it adds the new one, reasoning that grepping the crate
found the bare 0.3.13 name cited nowhere but `spec.rs`'s own line and this
document's prose. A review of that draft found it reverses a rule this
document itself states in a dozen-plus places (for one instance among many,
`TheRunningRecordCarriesTheBytesTheBumpWrote`'s own rename, above: "the
retired name kept beside it as a `#[deprecated]` alias, by the rule this
document already states for a reworded claim") — every other rename in
this file keeps its retired name standing, without exception, and none of
those rows asks first whether anything still cites the alias. It also found
that this document has already assigned the general version of this
question to a later slice: "The line this draws" (above) draws the boundary
at exactly this case — "deleting a `#[deprecated]` alias no citation names
any more" is named there as `cascade-seat`'s own forced edit to design,
answerable from `cargo check`'s own diagnostics or a citation count taken
after a rename, not from a grep run once by a phase document's author. A
grep is not that mechanism: it answers what is true today, not what a
compiler or a registry would still say after a further edit, and it is the
same kind of second implementation of a fact `cargo check` already owns that
this document's own line-drawing exists to keep phase documents from doing.
**Decision: keep both.** This change adds the new `#[deprecated]` alias at
the name it retires without touching the 0.3.13 alias already in `spec.rs`,
so afterward the claim carries two retired names, each still pointing at the
name live when it was added — `PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnce`
still at `...WhenAnyPublish`, and `...WhenAnyPublish` now at the name this
change gives it. No exception is carved out for this claim's own case: the
document's rule is followed as written, not re-derived from a grep this
change happens to have already run.

The real cost is recorded rather than solved. An ordered-list claim renamed
on every edit to the list it asserts accretes one alias per rename with
nothing yet removing any of them — observed twice in two days on this exact
claim (0.3.13, then this change) — and `cascade-seat` already owns the
general fix, named above before this section existed to need it. This
change does not widen that slice's scope or invent a narrower one of its
own; it leaves the accretion standing, as every other rename in this
document already does, for `cascade-seat` to resolve once, generally, from
the compiler's own answer rather than from a document author's grep
(Deferred item 19, below).

The renamed claim is cited on `gate()` alongside `AGateWithNothingToPackageNamesNoPackageStep`
and `TheExtraStepsFollowTheMutationStepInTheOrderConfigured`, unchanged; and
on the same eight sites the no-package fix's own rename repointed —
`mod.rs`'s five `#[implements]` sites (`Step`, `plan`, `gate`, `run_step`,
`args_of`) and its one `#[validates]` test, six sites in one file, plus
`publishing_members` and `is_member` in `project.rs`. The six `mod.rs`
sites are citation-only edits at whichever phase's row already gives it
that file — throughout Phases 3, 4, 5 and 7 for the five `#[implements]`
sites (`gate`'s own body changes there too, but for its own unrelated
reason, not because its citation moved); the test at Phase 5 — the cascade
this rename's own Phase 4 and Phase 5 walk.

**`project.rs:128` and `:196` are, again, in no phase's row at all.**
"The cascade plan, seat by seat" (above) already made this argument once,
for the previous rename's own two sites at the same two lines: `phase`'s
own crate is `cargo-lid-rs`, but `project.rs` sits outside `src/phase/`,
the only directory `own_table`/`companion_table` ever admits beyond
`src/lib.rs` (Phases 3/4 only) — no phase agent 3 through 7 of this change
can write it either. Repointing them from `...WhenAnyPublish` to the new
name is therefore a hand commit, in the same slot this workspace already
uses for `Project::setting_node` and `pub mod spec;` (above): between this
change's own Phase 2 and Phase 3, the moment the new name and its
`#[deprecated]` alias exist in `spec.rs` for the attribute to name. Landing
it there rather than waiting costs nothing — nothing in Phases 3–6 of this
change reads or writes `project.rs` — and rules out forgetting it before
Phase 7's clippy step fires on the standing deprecation warning, exactly
the reasoning the previous rename's own row already gives for the same two
lines.

The renamed claim's own validator,
`phase_seven_runs_the_gate_in_order_packaging_every_publisher_at_once`
(`mod.rs:2198`), is rewritten to assert the fuller list —
`vec![Step::LldChecks, Step::Check, Step::Clippy, Step::Doc, Step::DocTests,
Step::LibTests, Step::Package(..), Step::SyncCheck, Step::Mutants]` — which
is red against `gate()`'s `todo!()` from Phase 3 onward and green once Phase
6 restores the body above.

**A sibling claim needs no rename, only its validator's literal updated —
the "Shared leaves on a Phase 8 edit" pattern, generalised.**
`AGateWithNothingToPackageNamesNoPackageStep`'s own sentence is about the
*absence* of a package step when nothing publishes, which
`Step::LldChecks` joining the front does not touch; its SUBJECT is
untouched and it is not renamed. But its validator,
`a_gate_with_nothing_to_package_names_no_package_step` (`mod.rs:2239`),
asserts the floor by literal equality — `vec![Step::Check, Step::Clippy,
Step::Doc, Step::DocTests, Step::LibTests, Step::SyncCheck,
Step::Mutants]` — and that literal goes stale the moment Phase 6 restores
`gate()`'s real body with `Step::LldChecks` at its head, exactly as
`phase_sevens_stop_bumps_the_patch_version_from_the_manifest_at_head` and
the nothing-to-commit test went stale under the rework change (Decisions,
"Shared leaves on a Phase 8 edit," above) without their own claims having
changed — the nothing-to-commit test's own Phase 7 case going stale a
second time, later, for the different reason a later amendment gives it
(Decisions: "Whether the nothing-to-commit test still asks about Phase 7's
editing set," below). **The claim itself is never in this change's red set — that much
is true — but its validator is not green throughout, and a review of an
earlier draft of this passage found that stated wrong.** The validator calls
`plan(Phase::Seven, ..)`, which calls `gate()`, which is `todo!()` from this
change's own Phase 3 until Phase 6 restores the real body; the call panics
across that whole window, exactly as the renamed order claim's own validator
does, and `the_extra_steps_follow_the_mutation_step_in_the_order_configured`'s
validator panics the identical way for the identical reason, being likewise
driven through `plan(Phase::Seven, ..)`. Nothing about this stops a phase's
check from passing: `check_red` (`phase::red_set`) consults only the red
set's own validators when it decides what must fail, and neither
`AGateWithNothingToPackageNamesNoPackageStep` nor
`TheExtraStepsFollowTheMutationStepInTheOrderConfigured` is a member of this
change's red set, so a validator of either panicking between Phase 3 and
Phase 6 is not a validator `check_red` is watching — the ordinary
Phase-3-to-Phase-6 window this document already accepts for claims outside
a change's own red set (Decisions, "Shared leaves on a Phase 8 edit," above),
not a gap in this design. Both validators' literals are corrected at Phase
6, alongside the body they assert against, as green work — the same
conclusion the earlier, wrong draft reached, from the right reason rather
than the wrong one.

**A third claim is corrected in place, for a gap that predates this change
and one this change adds to it.** `TheMissingSliceFailureNamesTheConventionAndNoPhase`
reads the shared `NO_SLICE` message as serving "`Step::ForcedEdits` at phase
2 and `Step::Red` at phase 5 alike." `Step::LldChecks`'s own arm has taken a
slice the identical way since `Phase::One`'s own `Step::LldChecks` was
written, so the sentence already undercounted the message's users before
this change touched anything; this change adds a second, new occasion —
phase 7 — rather than a new mechanism. Nothing about `NO_SLICE` or the arm
that returns it changes, so the correction is the `PhaseTwoChecksTheClaimsBuild`
precedent (Forced edits, above): a text corrected to match behaviour the
code already has is a documentation defect under tenet 1, not a rename, and
Phase 5 rewrites the validator as green work outside the red set. The
sentence becomes —

> When `run_step` reaches a step that needs a slice and has none, the
> failure `NO_SLICE` carries shall name the branch convention alone and no
> phase in particular, one message serving `Step::LldChecks` at phase 1 and
> phase 7, `Step::ForcedEdits` at phase 2, and `Step::Red` at phase 5 alike.

`the_missing_slice_failure_names_the_convention_and_no_phase` (`mod.rs:2085`)
gains a third comparison — `run_step(&this_project(), None,
&Step::LldChecks)` — asserted equal to the existing two, and its two
`assert!` lines widen from `!red.contains("phase 5") &&
!red.contains("phase 2")` to also refuse `"phase 1"` and `"phase 7"`.

**Examined and left uncited: `run_step`'s `Step::LldChecks` arm itself gets
no claim of its own.** Its symmetry with `TheForcedEditsStepTakesTheSliceAndCallsForcedEditsAccountFor`
was considered — a claim naming the arm and the call it makes — and
rejected: that arm's body (`mod.rs:1324`) is not edited by any phase of this
change, only reached from a new caller, and check 12's mutation step diffs
against the last gate commit ("Check 12's base is the last gate," above), so
no mutant of an unedited arm is generated by this change's own gate run in
the first place. Citing a claim there would ask Phase 3 to wipe a leaf this
change gives no reason to touch, breaking `Phase::One`'s own already-green
use of the same arm for no gain this change owns — the same reasoning
"Shared leaves on a Phase 8 edit" already gives for never wiping a leaf a
change does not motivate changing.

**Phase 7 thereby requires a resolvable slice, and that is accepted rather
than worked around.** `run_step`'s `Step::LldChecks` arm has always been
`lld_checks(project, slice.ok_or(NO_SLICE)?)` (`mod.rs:1324`) — it is
`Phase::One`'s own arm, unchanged by this section — so once `gate()` reaches
it, a bare `phase-check 7` off no `lld/<slice>` branch and given no
`--slice` fails naming the convention, before any step runs, where today it
runs the whole floor with `slice: None` and only trips on one if `Step::Red`
or `Step::ForcedEdits` happened to be in it, which Phase 7's plan never
carries. Verified rather than assumed: `slice_of_branch` (`mod.rs:1455-1457`)
cuts a branch's name at the first `--`, so `lld/phase--gate-runs-the-document-checks`
— this branch — resolves to `phase`, and `cargo lid-rs lld-check` with no
`--slice` exits 0 here. The detached path already requires a slice
unconditionally: `run` hands `gate_job::run_job` `slice.ok_or(NO_SLICE)?`
(`mod.rs:168`), and `gate_job::start` itself takes `slice: &str`, not
`Option<&str>` (`gate_job.rs:407`) — a caller starting a detached Phase 7
job has always had to resolve one first. And `.github/workflows/gate.yml`
runs the seven cargo steps, `sync --check`, `mutants --diff-base
origin/main` and `mdbook build book` directly, never `phase-check` — CI
holds no `lld/<slice>` branch convention to fail and is unaffected either
way. The alternative — `gate()` skipping `Step::LldChecks` when no slice
resolves — is rejected: it would reintroduce, as a silent pass, exactly the
hole this section closes, and a `phase 7:` commit made from a branch outside
the `lld/<slice>` convention is already outside the methodology this gate
exists to enforce.

This new user-visible behaviour — `phase-check 7` off a non-`lld/` branch
with no `--slice` now failing before any step runs, where before this
change it ran the whole floor — is decided here, but it is gated by no claim
of its own: no validation drives `plan(Phase::Seven, ..)` or `gate()` with
`slice: None` and asserts the failure `run_step`'s existing `Step::LldChecks`
arm now produces. A later change that reintroduced the rejected
alternative — `gate()` skipping `Step::LldChecks` when no slice resolves —
would therefore break no validator anywhere in this workspace's own suite.
Recorded as a deferred item rather than invented as a claim now (Deferred
item 20, below): the behaviour follows entirely from `Step::LldChecks`
joining the floor and `run_step`'s pre-existing arm, neither of which this
section's own red set needs a new claim to redden, and manufacturing one
here for a fact this section merely exposes would misattribute it.

**The change closes the gap for all ten checks, not only the three that
read beside the document.** `lld_review::Check` (`lld_review/mod.rs:146-178`)
has ten variants; `ShapeAgrees`, `ReuseRowsLinked` and `ReuseRowDeps` are the
three the hazard above names, but `check_all` runs the whole set every time
`lld_checks` runs, so a document hand-edited between this slice's own Phase
1 and its Phase 7 to drop its `## Decisions & Alternatives` table, or to
name a `## Shape` row with no backticked identifier, is caught here too — a
reader who assumes only the Shape table was ever at risk has read this
passage too narrowly.

**A hazard this change leaves for a hand commit.** `lld_review/lld.md`'s own
Deferred item 3 becomes false the moment this lands: `Step::LldChecks` no
longer runs "at Phase 1 and nowhere else." That document is another slice's
— `admits_file` refuses a `phase` phase agent's write to it exactly as it
refuses this slice's own `lld.md` to every phase (Hazards specific to this
change's own phases, above) — so correcting it is a main-session hand
commit on this branch, after this slice's own Phase 7, the same seat the
Shape-row correction above used. Until that commit lands, `lld_review/lld.md`
states a limitation this change has already removed. Because `lld-check`
resolves only the `phase` slice on this branch (`slice_of_branch` names
`phase` alone, above), the commit must also run `cargo lid-rs lld-check
--slice lld-review` by hand — the installed hook checks the branch's own
slice, never a foreign one it edits in passing.

**A second document, checked for the same reason, needs the same
treatment.** `cargo-lid-rs/src/catalog/lld.md` names this claim in prose —
"the `phase` slice's own claim `PhaseSevenRunsTheGateInOrder`, which states
the step list *as a claim*" — a shortened form that already matched neither
`...WhenAnyPublish` nor the bare pre-0.3.13 name in full, and now matches
the renamed claim less, not more. Nothing `catalog`'s own gate reads
depends on the exact text, so this change makes nothing there *false* the
way it makes `lld_review/lld.md`'s Deferred item 3 false — but a claim name
a reader cannot find by searching for it is a small defect in its own
right, worth fixing while this rename's cascade is already being walked
rather than left for whoever notices it next. `catalog/lld.md` is
`catalog`'s document, not `phase`'s — the
same `admits_file` refusal applies — so this, too, is a main-session hand
commit, made alongside the `lld_review/lld.md` correction above, after this
slice's own Phase 7, updating the quoted fragment to name the claim this
change leaves live, and it must also run `cargo lid-rs lld-check --slice
catalog` by hand, for the same reason the `lld_review/lld.md` commit runs it
for `lld-review`: this branch's own `lld-check` never resolves either slice
on its own.

The same commit corrects one more thing in that file this change makes
stale: `catalog/lld.md`'s own opening sentence, "Six places state a gate,"
naming `CLAUDE.md`, README §4.5, the skill's `phase-7.md`,
`.github/workflows/gate.yml`, `phase::plan` in Rust, and this slice's own
claim (`catalog/lld.md:6-10`; the count is repeated at `catalog/lld.md:513`).
That enumeration was drawn over what stated *the gate's* order; before this
change the ten LLD checks were `Phase::One`'s own mechanism, never part of
"the gate" `catalog/lld.md` is describing, so nothing about them belonged in
that list. Once `Step::LldChecks` joins the floor, the checks' own order and
membership — `lld_review::Check`'s ten variants and where `lld_review/lld.md`
states them — is itself now a copy of a fact about the gate that the six
named places do not include, and "six" undercounts by at least the one this
change adds. Fixing the sentence and its count is `catalog`'s document to
own, not this section's to resolve in full — recorded here as what makes it
stale, corrected in the same hand commit as the shortened claim reference,
since both land in the same file for the same underlying reason.

**Four more copies of the list, verified against the tree rather than
assumed, with their own landing slots.** README §4.5's own rule —
"every copy of the list a project keeps must match" — reaches artifacts this
section has not yet named, once the list it copies now begins with the LLD
checks.

1. **`lid-rs/skill/references/phase-7.md`** — the canonical copy; read in
   full, it opens "In order, all gating (README §4.5 verbatim — a change to
   either copy must reach both)" and lists the seven cargo-ish lines with no
   LLD-checks line above them. Its own `.claude/skills/lid-rs/references/phase-7.md`
   mirror is what `Step::SyncCheck` byte-compares it against — so this is the
   one obligation among the four whose omission does not merely leave a
   document stale, it **breaks this change's own gate**: correcting the
   canonical file without following it with `cargo lid-rs sync` leaves the
   mirrored copy under `.claude/` reading the old, LLD-checks-free list, and
   `Step::SyncCheck` — already in the floor today, unconditionally, for
   every slice — fails on that drift the first time this branch's own Phase
   7 runs. This hand commit, canonical edit and `sync` run together, must
   therefore land **before this slice's own Phase 7**, not after it with the
   other three.
2. **`CLAUDE.md`** — its own gate block (the fenced `bash` list this
   workspace's CLAUDE.md carries) and the sentence "`phase-check 7` is the
   floor." This is the copy the main session runs by hand for a Phase 1
   commit and after a watchdog kill ("Phase 7 gate duration in a hook,"
   Decisions, above), so a stale copy here leaves the hole open on exactly
   the path the human personally takes, not only the automated one.
3. **`README.md` §4.5** itself — the ordered `bash` block at `README.md:786-805`
   gains the LLD-checks line at its head. `book/src/spec/gates.md` needs no
   separate edit: it is `{{#include ../../../README.md:gates}}` (verified by
   reading the file), so correcting the anchor `README.md` already carries
   is what `mdbook build book` assembles from; treating the book as a
   second copy to edit would itself be the mistake this rule exists to
   catch.
4. **`phase::gate`'s own doc comment**, `cargo-lid-rs/src/phase/mod.rs:1261-1270`
   (verified by reading it) — "README §4.5 in order — the five cargo steps,
   then... " — is stale the moment `Step::LldChecks` heads the floor it
   describes. This one is not a hand commit: it sits inside `mod.rs`, which
   this slice's own phases already own throughout Phases 3, 4, 5 and 7, so
   it is corrected at **Phase 3**, alongside the signature and the `todo!()`
   body the skeleton writes there — a doc comment is part of what a
   layer-0 skeleton states, not something later phases catch up to. `Step`'s
   own enum-level doc comment, `mod.rs:81-82` ("the closed set of things a
   check runs, which is README §4.5's list and the red run"), was also
   examined for the same staleness and needs none: it names the list
   generically, without enumerating an order, and `Step::LldChecks` is
   already one of its variants (`mod.rs:121`, landed by an earlier change)
   — so nothing in its own text becomes false here, and it is recorded as
   examined so a later reader does not re-raise it.

**Two copies checked and found to need no change, with the reason on the
record so a reviewer does not re-raise them.** `.github/workflows/gate.yml`
and `cargo-lid-rs/templates/gate.yml` (read in full) both run the seven
cargo-ish steps directly, as their own shell lines, never through
`phase-check` or `lld-check` — neither file invokes the tool's own gate at
all, so neither one *claims* to reproduce `phase-check 7`, and this change
only touches what `phase-check 7` runs. And `lld-check` needs a resolvable
slice (`Step::LldChecks`'s arm, `slice.ok_or(NO_SLICE)?`, above): a CI run
on `main` checks out no `lld/<slice>` branch and is given none, so the LLD
checks have no slice to run against even if CI called them. `cargo-lid-rs/templates/AGENTS.md`
carries no gate list of its own either (its "The eight phases" section
names the phases, not the gate's steps) and is likewise untouched. Recorded
as a deferred item rather than solved here: a whole-workspace document
check — every slice's LLD checked at once, needing no branch to resolve a
slice from — is what CI would need before it could carry this step at all,
and nobody has costed what that check would be (Deferred item 21, below).

### The phase agents

The `lid-rs` crate ships one Claude Code agent definition per phase with a
check attached — `agent/lid-rs-phase-2.md`, `-3`, `-4`, `-5`, `-7`, Phase
7's own agent being the one this design reads as implementing Phase 6's
leaves within its turn before asking the gate about them — though a
`phase 6:` commit landing them first, ahead of Phase 7's own turn, is
equally ordinary (Deferred item 23, below) — and one reviewer,
`agent/lid-rs-review.md`. Phase 6 itself has no check and no stop hook of
its own to name an agent file after; whether it should get one is the same
item's own seat question. `sync` mirrors them to `.claude/agents/`. An
agent's frontmatter is its whole policy, readable in one screen:

- `tools:` — a phase agent has `Read, Grep, Glob, LSP, Edit, Write` and
  nothing else: no Bash, no git, no network. The reviewer has `Read, Grep,
  Glob, LSP`.
- Three hooks, each one command naming the binary directly — `PreToolUse`
  → `cargo lid-rs hook pre-tool <n>`, `PostToolUse` on `Edit|Write` →
  `cargo lid-rs hook post-edit <n>`, `Stop` → `cargo lid-rs hook stop <n>`
  — with no
  script in between that code could rewrite (Security posture, below). The
  phase number is a literal in the file, so the hook never has to infer
  which phase it is serving; the binary locates the repository root itself
  through `cargo metadata`, as every subcommand does.

The body is the standing instruction: read the skill's dispatcher and the
phase's file, the slice's LLD, and `git log` on the branch; do that phase;
end with either a commit message or numbered decisions (the stop protocol
below). Nothing in it is a rule the hooks do not also enforce.

The three hooks are functions the binary exposes, and Claude Code's hook
events are one host for them: the canopy client
(`cargo-lid-rs/src/headless_canopy_agent/lld.md`) calls the same three with a
`HookInput` it builds from a session's records, so a phase run there is
gated by the same verdicts and committed with the same trailers.

### `hook pre-tool <n>` — the path policy

Runs before every tool call the phase agent makes; reads Claude Code's
hook JSON (`agent_id`, `tool_name`, `tool_input`). For `Edit`, `Write`, and
any other editing tool, the target path must be in the phase's allowed set,
relative to the slice's crate — the workspace package that holds the slice's
document, found on the filesystem, not by parsing Rust.

**Which package that is, is the layout slice's question, and `slice_crate`
delegates it.** This slice resolved it by looking for
`docs/intent/<slice>/lld.md` and nothing else, which stops working the moment a
slice's document moves beside its code: the colocated layout puts it at
`src/<module>/lld.md`, or at `<crate>/src/lld.md` for a slice that *is* its
crate. `cargo_lid_rs::layout` owns the resolution that admits both forms, and
`policy::slice_crate` calls it. The reading of `[package.metadata.lid_rs]
companion` moves the same way and for the same reason — which crate holds a
slice's claims is a layout fact, not a policy one — so `policy::companion`
calls `layout` too, and the dependency between the two modules runs one way.

This must land **before the first slice's document moves**. The migration is
incremental by design, so a tree with some slices moved and some not is the
normal state throughout it; a `slice_crate` that knows only the old form loses
every slice the migration has already touched, and the phase machinery stops
working on exactly the slices most in need of it.

**Colocation widens these sets unless they are narrowed, and that is a breach
of the boundary this slice exists to build.** `module_and` puts the bare
directory `src/<module>` in the allowed set and `matches_any` admits anything
under it (`relative.starts_with(entry)`). Today that directory holds only the
slice's leaves. Under the colocated layout it also holds `lld.md` and
`spec.rs` — so **Phases 3, 4, 5 and 7 would gain permission to rewrite the
slice's own design document and its own claims**, which §"What a phase may not
do" refuses outright and which is the confused-deputy boundary the whole path
policy exists to draw. Nothing would fail; the refusals would simply stop
happening.

So four more claims were falsified by the migration, beyond the five that name
paths. Each said the target "shall be the slice's module, a file under its
directory, or `src/lib.rs`", and each became a *wider* permission the day the
layout changed under it. All four are narrowed and renamed (the retired names
survive as `#[deprecated]` aliases).

**The rule is positive, not an exclusion list.** A phase may write a **Rust
source file** under the slice's directory, other than the slice's claims file —
plus the module file, `src/lib.rs` for Phases 3 and 4, and `tests/ui/` in the
companion for Phases 5 and 7. The document and the acceptance file are not Rust
source and are refused without the policy learning their names.

That shape was chosen over excluding the two paths this section first named,
because **there is a third**: `compile-time-accepted`. §Security posture calls
it "a file in the human-owned path, so acceptance is a human commit the hooks
verify in both modes, never an argument a model could supply" — and a file an
agent may `Write`, which the stop hook then stages, is not human-owned. The
acceptance gate runs before the path policy, so an unaccepted slice still cannot
self-accept; an accepted one could rewrite the record of what it was accepted
for. An exclusion list would need re-sweeping for every intent file invented
later; a positive rule refuses one without knowing its name.

What it trades away: a non-Rust asset under a slice's module — a fixture, an
included template — becomes unwritable by Phases 3–7. No crate here has one
today; the day one is wanted it is an LLD edit and a claim.

**Staging is the open half of this.** `TheStopStagesExactlyTheStagedSet` has
the stop hook stage the allowed set with `git add -- <paths>`, which cannot
express "everything under this directory except these" without a pathspec
exclusion. If the hook stages the directory as it does now, a human's
in-flight edit to a colocated `lld.md` is swept into a phase commit and the
integrity check that should have named it passes. The refusal and the staging
must narrow together, and only the refusal has.

These four contain none of the strings a path sweep looks for — no
`src/spec/`, no `docs/intent/` — because they name a *directory* that will come
to contain those files rather than the files themselves. A grep over claim text
cannot find that class of breakage; only reading a slice's claims against the
change can.

The allowed sets, relative to that crate:

| Phase | May write |
|---|---|
| 2 | the slice's claims file (`layout::spec_file`), `src/spec/mod.rs`, and — content-restricted to forced edits (below) — the slice's directory and module file (`layout::slice_dir`), or `src/lib.rs` in place of the module file for a crate-root slice |
| 3, 4 | the slice's directory and module file (`layout::slice_dir`), `src/lib.rs` |
| 5 | the slice's directory and module file (`layout::slice_dir`) |
| 7 (with 6) | the slice's directory and module file (`layout::slice_dir`) |
| reviewer | nothing |

**The directory is the layout's answer, not the slice's name — and asking for
it is not yet enough.** `policy::module_dir` spells `src/<slice_snake>` from
the slice's name. That is right for a module slice and wrong for a
**crate-root** one, whose document is `<crate>/src/lld.md` and whose name is
its package's: `layout::Form::CrateRoot.dir()` is `src` itself, so the
policy names a directory holding none of that slice's code. Phases 3 and 4
survive by accident, their row also carrying `src/lib.rs`; **Phases 5 and 7
carry no such escape and may write nothing at all** for such a slice. The
three that exist — `cargo-lid-rs`, `xtask`, and `macros` — all ran their
phases before colocation, so nothing has reached the hole. Slice 18
(`lid-rs-shape`) is the first that would, and no test covers the form:
`CrateRoot`, `slice_dir` and `rooted` appear nowhere in this slice.

Row 2 already asks the layout for the claims file, and the same threading is
what rows 3 to 7 want — `layout::slice_dir` passed in beside `claims`, never
spelled from the name here. **But for a crate-root slice that answer is `src`,
and `matches_any` admits anything under an allowed directory.** `cargo-lid-rs`
is a crate-root slice *and* holds eight module slices (`phase`, `catalog`,
`coach`, `init`, `layout`, `lld_review`, `sync`, `headless_canopy_agent`), so
handing its phases `src/` hands them all eight — the same confused-deputy
widening colocation already caused once, in the other direction. Trading a
lockout for a breach is not a repair, and this is the Open Question below.

The companion table is unchanged and stays `src/<slice>`: a companion is a
slice's *presence* in another crate, always a module directory and never a
crate root — `Form::Companion`'s directory is `module_dir(crate_root, module)`
whatever form the own crate takes.

**A proc-macro crate's slice.** A proc-macro crate links into no binary,
so a claim defined in it registers nowhere, a `#[validates]` test in it can
cite nothing, and a fixture that expands its macros must live downstream of
it. Such a slice keeps those three things in its **companion**: the
workspace package the proc-macro crate's manifest names under
`[package.metadata.lid_rs] companion = "<package>"`, read from `cargo
metadata`'s package metadata, never by parsing the manifest. The slice's
crate is still the one whose manifest directory holds the LLD; its
`compile-time-accepted` file stays there; and the phase's allowed set is
the union of the table above, relative to the slice's crate, and this one,
relative to the companion:

| Phase | May write, in the companion |
|---|---|
| 2 | `src/<slice>/spec.rs` — the companion directory's claims file — and `src/spec/mod.rs`, and — content-restricted to forced edits (below) — `src/<slice>.rs`, `src/<slice>/**` |
| 3, 4 | `src/<slice>.rs`, `src/<slice>/**`, `src/lib.rs` |
| 5 | `src/<slice>.rs`, `src/<slice>/**`, `tests/ui/**` |
| 7 (with 6) | `src/<slice>.rs`, `src/<slice>/**`, `tests/ui/**` |

So Phase 2 writes the companion's spec files and nothing in the proc-macro
crate; Phases 3 and 4 write the macro's module and the companion's, whose
`src/lib.rs` is where the hand-authored edges citing the slice's claims go;
Phases 5 and 7 write both modules and the companion's `tests/ui`, the one
place a compile-failure fixture can live. A proc-macro crate whose manifest
names no companion is refused at every edit, naming the key, since no phase
of such a slice can produce a claim. A companion that is itself a proc-macro
crate, or is not a workspace member, is refused the same way. Each of those
is a policy refusal like any other — tallied, quoting the discipline row,
naming what the phase may do instead — and not a hook that cannot decide;
the companion is resolved once per hook call, before the acceptance gate.
The stop hook stages the staged set over both crates, the integrity check
filters against it, and a refusal for a failed check names the permitted
paths of both.

**The companion's claims file is the companion directory's.** `layout::spec_file`
answers the *own* crate's claims file, and for a crate-root slice that is the
crate's `src/spec.rs`. That answer is relative to the own crate; placed under
the companion it names `<companion>/src/spec.rs`, a file the layout never
defined and no claim of the slice lives in. A companion is a module directory
whatever form the own crate takes (`Form::Companion`, above), so the claims
file the companion seat is judged against, and stages, is
`module_dir(companion, <slice>)/spec.rs` — for `lid-rs-macros` that is
`lid-rs/src/lid_rs_macros/spec.rs`, where its six claims already are. The
own seat keeps the layout's answer. `seat_claims` is the one place the two
readings meet, so that a row and the verdict judging it cannot part.

Everything else is refused, in every phase — named here because each is a
rule the skill states and a moment its evidence table records the rule
being dropped: `docs/intent/**` (an LLD change is a Phase 8 event to report,
never to make), `src/spec/**` after Phase 2 (a claim change goes through
the LLD), any other slice's module (untraced helpers belong to the slice
that adds them), `Cargo.toml`, `clippy.toml`, `rust-toolchain.toml`,
`.cargo/`, `.github/`, `.claude/` (a threshold, a lint level, a policy, or
a hook is never the agent's to change). A refusal is a block
whose reason is the skill's own sentence for that moment, quoted from the
synced `references/discipline.md` row, plus what the phase may do instead:
proceed within the allowed paths, or end with the numbered decision.

Reading is never refused: the agent may read anything, which is what makes
the policy a confused-deputy boundary rather than a secrecy one. The
workflow's `StructuredOutput` — the final call a `schema` forces, which
reads nothing and writes nothing — is an observation for the same reason:
it is the agent's answer, made after its commit block has already been
judged. A command — impossible by the agents' tool lists — is refused if
one ever arrives, and a hook that cannot decide (no slice on the branch, no
project) refuses rather than letting the call through.

The same hook keeps the **tally**: one record per `agent_id` under
`<target>/lid-rs/agents/`, counting tool calls by kind — edits (`Edit`,
`Write`), observations (`Read`, `Grep`, `Glob`, `LSP`, `StructuredOutput`),
commands (`Bash`,
which the tool list makes impossible and the tally makes visible if a
definition ever drifts), and refusals. `post-edit` and `stop` add their
checks and refusals to it.

### Forced edits — what Phase 2's own artifact requires elsewhere

The path tables above are a **location** rule: where a phase may write.
Two of Phase 2's own edits force a second edit outside the location its own
row allows, in a form the first edit already determines completely — a
**content** question, not a location one. This section draws the boundary
between what it answers and what it leaves for the next slice.

**(1) The declaration.** Phase 2 writes the slice's claims file
(`layout::spec_file`'s answer, or the companion directory's `spec.rs`).
Nothing compiles it as part of the slice until the file that declares the
slice's modules carries `pub mod spec;` — resolved by existence, not by
`SliceCode::module_file`'s formula (Decisions: "Which file the forced
declaration goes in" — that formula names a sibling `<dir>.rs` file that
exists for zero of the eight module slices under `cargo-lid-rs` today,
every one of which uses `<dir>/mod.rs` instead). Until that line lands,
check 13 (every claim cited) is dormant and the registry the mutation
subcommand reads is missing the slice's claims outright. Today the line is
landed by hand, between Phase 2 and Phase 3 — the same slot
`Project::setting_node` uses (`gate_extra`, above) — which is exactly the
moment this section closes.

A brand-new slice's *own* registration — `pub mod <slice>;` in its parent's
module file — is not this section's to solve, and the ruling stands; an
earlier draft's reason for it did not. That draft claimed Phase 1 already
writes a module file for the slice, reachable from its parent, by the time
Phase 2 runs — measurably false: at the parent commit of each of the four
module-slice cascades this workspace has hand-landed on their own
branches — `04f1388` (trace), `5ff506c` (vocab), `705ab1b` (outcome),
`ccb7390` (validate); citing the branch record deliberately, since main's
own landing squash does not always replay these cleanly, and not every one
of the four even has a distinct landed SHA to compare against: `5ff506c`
(vocab) is, verified directly (`git merge-base --is-ancestor 5ff506c
main`), the *same* commit on both the branch and `main` — never rewritten
by a squash at all — while `04f1388` (trace) does have a separate landed
form, `f17134d`, and the two diffs are byte-identical, a clean three-line
creation either way; `ccb7390` (validate) also has a separate landed form,
`4013742`, whose diff instead *deletes* 1570 already-present lines from
`validate/mod.rs`, because by the time it replays on `main` a later commit
has already squashed Phase 3's population ahead of it — a landing-order
artifact, not evidence about what Phase 1 or Phase 2 ever wrote; `705ab1b`
(outcome) has no separate landed SHA at all, having been absorbed wholesale
into a later squashed commit with no clean equivalent to point at. None of
this changes which file each branch commit itself touched, which is the
only fact this paragraph needs — `git ls-tree -r <parent> -- lid-rs/src/<slice>` shows only
`lld.md` and `spec.rs`; `mod.rs` does not exist yet, and neither does the
parent's `pub mod <slice>;`. Both are created together, by the same
hand-landed cascade commit that also lands consequence (1)'s declaration —
`lid-rs/src/validate/spec.rs:105-107` says as much in its own claims file's
prose, written the same day: "`lid-rs/src/lib.rs` declares no `pub mod
validate;` yet — the document lands that line between this phase and Phase
3 — so nothing compiles this file and check 13 does not run on it." Phase 1
here writes only `lld.md` (and, once Phase 2 runs, `spec.rs` sits beside it)
— not a module file the doc-comment inclusion needs, because until the
cascade creates `mod.rs`, there is no file for that inclusion to be *in*.
The crate-root case the old sentence also named is a different, narrower
claim that stays true: `init`'s scaffold (`cargo-lid-rs/src/init/mod.rs`'s
`wire_library`, which reads any existing `lib.rs` — `NotFound` standing in
for an empty one — and rewrites it as header, existing content, then
`lib_footer.rs`'s `pub mod spec;`) wires the declaration into `lib.rs` at
Phase 0, whether that file is new or already there, for a fresh crate-root
slice's own claims — the old sentence's error was generalizing that one
case to every slice added to an existing crate.

The true reasons the ruling stands are narrower, and were measured this
week rather than assumed. First, the parent's `pub mod <slice>;` is only
half of every one of those four historical commits — the same commit also
*creates* `<crate>/src/<slice>/mod.rs` (each of the four carries a `new file
mode` entry for it), and `ChangeKind::of` classifies a
created path as `Created`, which `judge_changed_entry` refuses by name
before any line of it is read (`ACreatedOrDeletedEntryIsRefusedBeforeAnyLineIsRead`,
above) — no widening of *this* mechanism, which only ever judges a
`Modified` file's before/after text, could admit a file that has no
`before` at all. Admitting a newly created module file needs a different
mechanism: one that judges whether a created file's whole content matches a
fixed template, not a wider forced-edit rule over an existing one. Second,
`own_table`'s Phase 3 row is already `module_and(code, &["src/lib.rs"])`
(`policy.rs:494`), carrying `src/lib.rs` alongside the slice's own module
files in that one call, and commit `8c6e585` ("phase 3: skeleton for
catalog") made exactly this edit — `pub mod catalog;` in `cargo-lid-rs/src/lib.rs`,
beside the new module's own code — inside an ordinary phase-agent commit,
for an ordinary module slice added to an existing crate. So the open question
this section leaves is not whether Phase 3 *can* write the parent's
declaration — it can, and slice 22 shows it does — but whether check 13
*must* run at Phase 2's own stop, as the four hand-landed commits above all
judged, or whether reaching it one phase later, at Phase 3's, is soon
enough. That is a real methodology question this document does not answer
(Deferred item 17), not a gap this section's own widening could close by
itself: what Phase 2 forces here is still narrower than either answer to
it — that *this* file, once it exists and is reachable, also declares the
claims file Phase 2 itself just wrote.

**(2) The rename — and what actually forces it.** A bare rename does not,
by itself, force anything: check 14
(`lid-rs-macros/src/claim/mod.rs:320-346`, `validator_name`/`expected_name`)
compares a `#[validates]` test's identifier with the `snake_case` of the
*last path segment as the citation writes it* — never a name the compiler
resolves the path to. A validator citing `spec::<Old>` and named for `<Old>`
keeps compiling once Phase 2 adds `#[deprecated] pub type <Old> = <New>;`
beside the renamed struct: the citation still reads `<Old>`, and the segment
check 14 reads is unchanged. This document's own first draft stopped there
and concluded no seat needed widening (Decisions, "a rename alone fires
check 14 instantly" is recorded there as the rejected reading, with why).

What actually forces the edit is `misnamed` (the same file, lines 362-368),
which a citation reaches whenever its validator's name admits none of its
cited paths:

```text
quote!(const _: () = assert!(#(<#paths as ::lid_rs::Spec>::FREE)&&*, #message);)
```

A misnamed validator does not fail outright — it compiles for exactly as
long as *every* claim it cites carries `#[lid(free)]`, the mark that exempts
a claim from the language's naming rule. This workspace carries such
validators by the dozen, precisely because the mark exists to let them
compile: 52 free marks in `cargo-lid-rs/src/phase/spec.rs` alone, 91 in
`coach/spec.rs`, 82 in `headless_canopy_agent/spec.rs`, 49 in
`lld_review/spec.rs`. The burn-down plan's Stage 3.5 removes them, slice by
slice, as ordinary Phase 8 rewords to a claim's `spec.rs` — Phase 2's own
edit, and nobody else's. The instant a mark comes off, every validator
misnamed against that claim fails the const assertion above, under `cargo
check --all-targets` — Phase 2's own check — and such a validator usually,
but not always, lives in the slice's own module file or another `.rs` file
under its directory, outside Phase 2's row. Phase 2 cannot make its own
check pass. This is not hypothetical: the project's own ledger records it
already observed once, at `init`'s Phase 2 on 2026-09-12.

Not always: `SyncMirrorsEveryArtifactTheDependencyShips`, a `phase`-slice
claim, is validated entirely inside `sync/mod.rs` — a different slice's
module, which Phase 2 does not own and this section does not widen — and an
`init`-slice claim is validated inside `project.rs`, a file this document
already treats as the human's own (above). A claim whose only validators
sit outside the seats this section widens has no path through this
mechanism at all; it is Deferred item 14, not solved here.

So consequence (2) is real, and this section does widen a seat for it — for
the trigger check 14's own source actually names, not the one this
document first reached for.

**No claim-name check — the rule is purely syntactic.** `lid-rs-macros` is a
proc-macro crate with no workspace dependencies (a proc-macro crate cannot
depend on the crate whose code it expands into); `cargo-lid-rs` has no path
to `admits` or `snake_case` and cannot ask "is this identifier one check 14
would accept" without reimplementing that rule from scratch — exactly the
duplicated-logic pattern this project's own ledger already records against,
and a second, independent implementation of a naming rule the compiler
already owns is not a syntactic read of one item's own tokens (the shape
pass's carve-out); it is a second copy of check 14. So the content rule
asks nothing about *which* name is correct: a changed line pair is a forced
validator rename when the line is shaped as a function declaration and
every byte outside that function's own name is identical between before and
after — `policy::is_forced_rename_line`, below. It has no name to check the
new one against, and it does not need one: it only needs to recognise the
one shape an admitted rename ever takes.

**The residual this leaves, stated rather than hidden.** A line
`is_forced_rename_line` admits can still go wrong four ways, and only one of
them is this check's to catch:

- A rename that breaks a caller fails `cargo check` itself, the same as any
  hand-written rename would.
- A rename to a name no cited claim admits fails check 14's own const
  assertion (`misnamed`, above), naming the identifier it expected.
- A rename of a function no claim cites at all is admitted and harmless,
  exactly as a hand-written rename of dead-to-the-registry code would be.
- `misnamed`'s guard fires only while *some* cited claim is not free — a
  validator whose every cited claim is already free compiles under any name
  at all, so a rename there is admitted by this check and never checked by
  the compiler either. Nothing in this design closes that gap; it is the
  same gap the free mark always left open, unrelated to Stage 3.5.

**One file, two forced edits, judged line by line — not one form per
file.** `forced_form_of`'s per-file either/or dispatch — one changed file is
wholly a declaration or wholly a rename — is deleted outright: it assumed
what is false for exactly the case this section exists to handle, since
**all eight** of `cargo-lid-rs`'s module slices — `phase`, `catalog`,
`init`, `layout`, `lld_review`, `sync`, `coach`, `headless_canopy_agent` —
declare `pub mod spec;` and hold their `#[cfg(test)]` validators in the very
same `mod.rs` — `cargo-lid-rs/src/phase/mod.rs`, one file, 84 real
attributes by `grep -cE '^\s*#\[validates\(spec::'`, a form that does not
double-count and stays accurate as the file grows, rather than the plainer
`#[validates(` grep a previous count used, which answers two more: the
`GREETS_TEST` and `GREETS_WARMLY_TEST` fixture constants (`mod.rs:2867` and
`2871`) each embed a `#[validates(crate::spec::...)]` line as fixture
source text for a canary test, not an attribute on anything this file
itself declares. A Stage 3.5 mark-drop there changes one file that is both the
declaration file and a validator file at once, and the deleted dispatch
would send it to `is_forced_declaration`, which refuses because the diff is
not *only* the added line — the mechanism refusing its own central use
case. `policy::admits_forced_edit(before: &str, after: &str,
is_declaration_file: bool) -> Result<(), String>` replaces the whole dispatch, composing
both forms over one file's lines instead of choosing one for the file:
split both sides into lines, then a three-way branch, defined rather than
enumerated by outcome — equal raw counts is one arm, `is_declaration_file`
is the other, and there is no third: equal raw counts — every differing pair
must satisfy `is_forced_rename_line`, with no bound on how many may change
in one file, since one reword can drop the mark from several claims whose
validators share it; `is_declaration_file`, whatever the raw counts —
admission is `a_declaration_inserted_and_the_rest_admitted`'s alone to
decide, handed the raw lines unchanged (Blank lines around the declaration,
below, is what that leaf now does with them); neither — refused outright,
naming both raw counts, since no file but the declaration file may ever
gain or lose a line at all. The second arm delegates wholesale rather than
asking a further question of its own here — no raw-length pre-check gates
entry to it, for a reason the next section proves rather than assumes. A
rename-only file never reaches the second arm; a declaration-only file
reaches it and asks the leaf directly; `mod.rs` holding both is the
ordinary case this fixes, not a special one.

The order these two arms are tested in is load-bearing, not a matter of
style: equal raw counts must be tested **first**. Were `is_declaration_file`
tested first instead, a rename-only edit to `mod.rs` — equal raw counts,
some identifier changed elsewhere in the file, `pub mod spec;` present and
untouched on both sides — would be routed to the leaf rather than to
`every_differing_pair_is_a_rename`. `insertion_positions` does not
distinguish an already-present declaration line from a newly added one; it
would name the existing `pub mod spec;` a candidate, remove it, and hand
`a_remainders_gaps_and_content_admit_it` a `before` with one more non-blank
line than that candidate's `remainder` — a length mismatch the gap check
refuses outright, naming the two raw lengths, for an edit that is a plain
admitted rename and nothing else. Testing equal raw counts first is what
keeps that edit in the arm built for it.

**Blank lines around the declaration — the one real commit this arm exists
for, and the one it was refusing.** The insertion arm above shipped
requiring `after` to hold exactly one line more than `before` — sound for a
hand-typed diff, but this repository has so far only ever exercised this arm
once, and that commit fails the shipped condition. `4b036c7` ("cascade:
declare lid-rs-shape's claims module, which no phase may write") took
`lid-rs-shape/src/lib.rs` from

```text
#![doc = include_str!("lld.md")]
```

— one line — to

```text
#![doc = include_str!("lld.md")]


pub mod spec;
```

— four: the doc-comment line unchanged, two blank lines, then the
declaration. `after.len()` is `before.len() + 3`, not `+ 1`; the shipped
condition refuses it outright, and this section's only real historical
exercise of the insertion arm never actually reached it — the commit landed
by hand, outside any phase, for the reason its own body gives: "Phase 2 may
not write `lib.rs`, and Phase 3 owns it next — so the only place this line
fits is between them, by hand." (Its *Review* item, not its reason for
landing by hand, is the one sentence that does read as a note for this
slice: "That is a change on the `phase` slice's policy and is not mine to
take," about whether Phase 2 should declare its own module — a different
question from the one this widening answers, and not one this document
settles either.)

**The ruling, tightened once already.** The product owner's first ruling
read: the added lines' non-blank content must be exactly the forced
declaration; blank lines tolerated in any number and any position. Review
found that too wide — "any position" let a blank line already in the file
move, which is a deletion the rest of this section refuses everywhere else —
and the ruling now reads: **blank lines may be added anywhere, and removed
nowhere.** The reasoning that survives both rounds: a blank line carries no
forced content — nothing in it could ever be the thing `layout::spec_file`'s
existence forces — so refusing an insertion over the blank lines around it
refuses the ordinary way anyone, human or agent, actually writes one new
line into a nearly-empty file, and pushes the edit back into a hand commit
exactly as it did here, defeating the mechanism this section exists to
build. That cost is real: the seat's own principle is that a phase may make
the edits its artifact *forces*, in the forced form alone, and a blank line
is taste, not force. This amendment admits a bounded amount of that taste —
narrower than the first round admitted, because the first round's own bound
did not hold.

**The property, stated precisely.** For a candidate line in `after` —
one `insertion_positions` names — let `after'` be `after` with that one raw
line removed. Two things must both hold of `before` and `after'`:

- their non-blank sequences (`policy::non_blank_lines`, below, filters a
  line list to the lines `is_blank_line` does not admit) are the same
  length and pair up under `every_differing_pair_is_a_rename`, exactly as
  the unwidened rule already required; and
- comparing the two sequences' non-blank lines gives each side the same
  number of *gaps* — the run of blank lines before the first non-blank
  line, between each consecutive pair, and after the last, one more gap
  than there are non-blank lines (`policy::blank_run_lengths`, below,
  answers this as a vector, one count per gap, in order) — and **at every
  gap index, `after'` holds at least as many blank lines as `before` holds
  at that same index.** A gap may grow anywhere; none may shrink anywhere.

Both traces the tightened ruling turns on, verified line by line rather
than taken on faith:

- `4b036c7` itself. `before` is `[doc]` — one non-blank line, no blanks
  anywhere — whose gaps are `(0, 0)` (nothing before `doc`, nothing after
  it). The candidate is the trailing `pub mod spec;`; `after'` is `[doc, "",
  ""]` — `doc` unchanged, two trailing blank lines. Its non-blank sequence
  is `[doc]`, matching `before`'s, and its gaps are `(0, 2)`: nothing before
  `doc` still, two blank lines after it where `before` had none. `0 >= 0`
  and `2 >= 0` both hold at every index — **admitted.**
- The moved case (Blank lines around the declaration, first round): `before`
  is `[doc, "", "fn a() {}"]` — two non-blank lines with one blank line
  between them — whose gaps are `(0, 1, 0)`. `after` is `[doc, "fn a()
  {}", "", "pub mod spec;"]`; removing the declaration candidate leaves
  `after'` as `[doc, "fn a() {}", ""]`, non-blank sequence `[doc, "fn a()
  {}"]` (matching `before`'s), gaps `(0, 0, 1)`: nothing before `doc`, no
  blank line between `doc` and `fn a` any more, one trailing blank line
  where `before` had none. Index 0 holds (`0 >= 0`) and index 2 holds
  (`1 >= 0`), but **index 1 falls from `1` to `0`** — the blank line that
  sat between `doc` and `fn a` is gone, and no other gap's growth pays for
  it, since growth at a *different* index does not refund a loss at this
  one. **Refused.**

**Where the check lives, stated as a design decision rather than left
implied — and a defect this round found in stating it the first time.** A
per-gap count needs the *raw* line lists — a gap's length is exactly the
run of blank lines a filtered list has already thrown away — so this check
cannot live where the first round's did, in `admits_forced_edit`'s own
preparatory step. An earlier draft of this widening moved it into
`a_declaration_inserted_and_the_rest_admitted` directly, on a lemma stated
but never checked: that `blank_run_lengths(before)` and
`blank_run_lengths(after')` are automatically the same length, "since
removing one non-blank candidate line cannot change how many gaps there
are." **That lemma is false** — removing a non-blank line merges the two
gaps on either side of it into one, which *does* change the gap count —
and nothing in that draft's leaf ever compared the two vectors' lengths at
all before walking them index-wise, nor did it length-check the two
non-blank sequences before handing them to `every_differing_pair_is_a_rename`.
That function's own doc comment says plainly what follows from skipping
this: "`zip` stops at the shorter slice, so a call made with unequal
lengths answers `Ok(())` having checked only the common prefix, silently
passing every line beyond it unexamined. Both current callers guard this;
the guarantee is theirs, not this function's own" (`policy.rs:1214-1222`).
The earlier draft deleted the only guard that ever existed for this
call — the dispatch's own `after_content.len() == before_content.len() +
1` — while widening what reaches it, and added no replacement. Simulated
against that draft's own algorithm, with `is_declaration_file` true:
`before = [doc, "pub mod alpha;", "pub mod beta;"]`, `after = [doc, "pub
mod spec;"]` is **admitted** — the candidate removed leaves `after' =
[doc]`, `zip` truncates the three-line `before` to one and compares only
`doc` against `doc`, and the gap vectors, `(0,0,0,0)` against `(0,0)`,
never get their trailing two entries compared either; two whole
declarations vanish silently. `before = [doc]`, `after = [doc, "pub fn
backdoor() {}", "pub mod spec;"]` is likewise **admitted** — arbitrary code
appended after `doc`, past where `zip` stops looking. `before = [a, b,
c]`, `after = [a, "pub mod spec;"]` is **admitted** a third way — the file
shrinks by two lines and the shrinkage is never seen. Each is exactly the
door this section exists to close ("Phase 2 could rewrite the module file
or `src/lib.rs` outright, and nothing would fail," above), reopened by an
unchecked lemma.

The correction turns the false lemma around rather than discarding it: a
list with `n` non-blank lines has exactly `n + 1` gaps by construction
(`blank_run_lengths`'s own definition, above), so `blank_run_lengths(before)`
and `blank_run_lengths(after')` are equal in length **if and only if**
`non_blank_lines(before)` and `non_blank_lines(after')` are — the two
counts move together, always. Checking that the gap vectors are equal in
length is therefore not a weaker stand-in for checking the non-blank
counts match; it **is** that check, stated over the vector this leaf
already has to build to test monotonicity, so nothing new needs
computing, only comparing. The property from here needs one leaf that
checks it rather than assumes it: **new**,
`policy::a_remainders_gaps_and_content_admit_it(before: &[&str],
remainder: &[&str]) -> Result<(), String>`
takes `before` raw and a candidate's `remainder` (`after` with one
candidate line removed) and asks two things in order — `blank_run_lengths(before)`
and `blank_run_lengths(remainder)` are equal in length and, index by
index, the remainder's entry is never less than before's — two distinct
ways to fail, given two distinct refusals rather than one shared one,
since the counterexamples above admit no other detail: an unequal length
refuses naming the two gap counts themselves (`before` has this many
gaps, `remainder` has that many), which is where a content-count mismatch
like the three counterexamples above (Where the check lives, above)
surfaces; a single gap falling refuses naming *which* gap and its two
counts (gap index, before's count, remainder's count) — naming the two
*overall* lengths there would say nothing, since an equal-length pair is
exactly what a fallen-gap refusal is judging. Then, only once both checks
hold and the two gap vectors' shared length guarantees `non_blank_lines(before)` and
`non_blank_lines(remainder)` are equal in length too,
`every_differing_pair_is_a_rename(&non_blank_lines(before),
&non_blank_lines(remainder))`, returning whatever it answers. `zip`'s own
silent-prefix behaviour is what this ordering exists to make safe: by the
time this leaf ever calls it, the lengths are no longer merely assumed
equal, they are the reason the call is being made at all.
`a_declaration_inserted_and_the_rest_admitted` goes back to being what it
was before this widening ever touched it — for each index
`insertion_positions(after)` names, build the candidate's `remainder` and
ask `a_remainders_gaps_and_content_admit_it(before, &remainder)`; `Ok(())`
on the first `Ok`, the usual refusal once every candidate has failed. The
loop-and-try-each-candidate shape is this leaf's own work exactly as it
already was pre-widening (never separately claimed, because trying
candidates in turn is not itself a decision); the decision — does *this*
candidate's remainder qualify — belongs entirely to the new leaf beneath
it, which makes exactly one flow decision built from two named
sub-questions in sequence, the same composition-of-named-decisions shape
`admits_forced_edit`'s own three-way branch and the two-leaves-for-one-file
case (above) already use. Nothing here bundles a decision into a leaf that
does other work: the search is leaf's-own-work with no branch of its own,
and the branching lives in one function whose whole body is that branch.

**The raw-length clause is now derivable, not an independent conjunct —
the derivation, not merely the claim.** Write `raw = after.len() -
before.len()` and `content` for the change in non-blank-line count between
`before` and `after'`. Every line is blank or not, so `raw` for the pair
`(before, after')` is exactly `content` plus the total change in
blank-line count — the sum, across every gap, of `after'`'s count there
minus `before`'s. `a_remainders_gaps_and_content_admit_it` fixes `content`
at `0` by construction (its first question is exactly the equal-gap-count
test that, by the equivalence just shown, is the non-blank-count-parity
test) and requires every term of that sum to be `>= 0` — no gap falls — so
the sum itself is `>= 0`. Hence `after'.len() >= before.len()`, and since
`after.len()` is `after'.len() + 1` (the removed candidate line put back),
`after.len() > before.len()` **follows** from the property this leaf now
actually checks, not merely states; it asks nothing the property does not
already answer. A clause no input can distinguish from its own absence is
a surviving mutant by construction (check 12 would report it unkilled the
first time anyone tried), so this document drops it: `admits_forced_edit`'s
three-way branch (above) has no raw-length guard ahead of its
`is_declaration_file` arm at all, only the raw-equality test the rename
arm already needed. A file whose raw length fell reaches the leaf exactly
like one whose raw length grew, and the leaf refuses it exactly as
before — no candidate of a shrunk `after` can ever satisfy the gap leaf's
own equal-count-and-never-falling test, by the same arithmetic run the
other way, so nothing is lost by not checking it twice. This derivation
was always sound for the *property*; it is sound for the *algorithm* only
now that the algorithm checks the property instead of assuming a lemma
that stood in for half of it.

**What stays true from the first round, and what does not — reattributed
to where it actually holds.** Deleting a *non-blank* line is refused, but
not, as an earlier draft of this passage claimed, by
`every_differing_pair_is_a_rename`'s pairwise walk alone: that walk, called
on two sequences of unequal length, checks only their common prefix and
answers `Ok(())` regardless of what the longer one carries past it — which
is exactly the mechanism the three admitted-in-error rows above exploit.
The protection is the composition, not the walk by itself:
`a_remainders_gaps_and_content_admit_it`'s own equal-gap-count test refuses
before the walk is ever reached whenever `non_blank_lines(before)` and
`non_blank_lines(remainder)` differ in length — a deleted or appended
non-blank line always changes that count — and only once the two are
equal in length does the walk's own refusal-on-the-first-unadmitted-pair
do the rest of the work, exactly as it always has. What the first round
overclaimed — that no blank line already in the file could be deleted "as
long as a different one appears somewhere else" — is exactly what the
moved-case trace above refuses: position is no longer free. A blank line
may be added at any gap; an existing one may not be spent to pay for one
added elsewhere. The property is per-gap, not aggregate.

**Where "a blank line is taste, not force" is not universally true, and
what the wider, correctly-scanned measurement actually shows.** The
ruling's own justification holds for a blank line between items — the only
place any of this section's evidence puts one. It does not hold everywhere
a blank line can occur in a Rust source file: **inside a multi-line string
literal, a blank line is data**, and neither `is_blank_line` nor the
per-gap property above can tell the two apart, since both read a line's
bytes, never the token it sits inside. Even under the tightened rule, a
Phase 2 agent could in principle turn a data blank line inside a fixture
into a *added* one elsewhere in the same edit while the declaration lands,
as long as no gap's count falls — the property refuses a moved blank line,
not a *duplicated* one.

Measured directly, over a population defined rather than merely widened: a
byte-aware scan — tracking comments, raw strings of any hash count, byte
strings, ordinary strings, and escaped line-continuations, none of which a
bare text search over blank lines reads correctly — over every `.rs` file
under each of the six governed crates' own `src/` directory (`cargo-lid-rs`,
`lid-rs`, `lid-rs-macros`, `lid-rs-shape`, `lid-rs-pipeline`, `xtask`;
seventy files by that rule). A first pass scanned a different, narrower
population instead — each crate's own `mod.rs` and `lib.rs` files alone,
fifty-three of them workspace-wide — which is not a subset of the
seventy: only twenty-three of those fifty-three sit under a governed
crate's `src/` at all, the other thirty being fixture-crate `lib.rs`
files under `lid-rs/tests/ui/` and `xtask/fixtures/`, outside every
governed crate's own source tree entirely; and the first pass's own rule
would never have looked at `xtask/src/selftest.rs` regardless of scope,
since that file is neither named `mod.rs` nor `lib.rs`. The wider,
precisely-defined population finds five files holding a genuine multi-line
string literal with a blank line inside it, twenty-three such literals in
total: `cargo-lid-rs/src/phase/mod.rs` (one, `TWINNED_MANIFEST`, a TOML
fixture), `cargo-lid-rs/src/catalog/mod.rs` (two, `RUSTDOC_STDERR` and
`PACKAGE_STDERR`, captured tool output), `cargo-lid-rs/src/coach/mod.rs`
(two, `HOLDS` and `FAILS`, markdown fixtures — a first pass named only
`HOLDS`, and undercounted this file by one), `cargo-lid-rs/src/lld_review/mod.rs`
(seventeen more of the same shape, each a named `const`), and —
outside `mod.rs`/`lib.rs` entirely, so a first pass never looked —
`xtask/src/selftest.rs`, whose one literal is not a named constant at
all but a raw-string argument to `format!` inside `manifest`'s own body
(`selftest.rs:117-148`, the literal itself at `124-145`), a
twenty-two-line `Cargo.toml` fixture template with four blank lines
inside it (`1 + 2 + 2 + 17 + 1 = 23`).

That fifth file changes the conclusion. The first four all already declare
`pub mod spec;` (`grep -c '^pub mod spec;$'` answers `1` for each), so the
declaration can never land there a second time — `cargo check` refuses the
duplicate item before this section's rule is ever asked to judge a diff's
shape. `xtask/src/selftest.rs` does not: `grep -c '^pub mod spec;$'`
answers `0`. **Both conditions this risk needs meet in one file that
exists today**, not a hypothetical one. It is not itself a slice's own
declaration file — `xtask` is a crate-root slice whose own declaration
already sits in `xtask/src/lib.rs`, and `selftest.rs` is an ordinary
sibling module nobody has named a slice after — but `forced_declaration_file`
would name exactly this path, `code.dir.with_extension("rs")`, for any
slice whose own module file does not yet exist as `mod.rs` and whose name
happens to collide with an existing bare `.rs` file's. That a collision has
not yet been *used* is not the same claim as this document's first round
made — that the window was structurally empty — and that claim was itself
wrong twice over, not merely optimistic: Phase 1 does not create a
slice's `mod.rs` at all (Deferred item 17's own measurement — every one of
the four hand-landed cascades *creates* `mod.rs`, already holding `pub mod
spec;` in the same commit, so no tracked `mod.rs` is ever seen without the
declaration), and the real case this widening exists for is not a
brand-new file at all — it is `4b036c7` itself, an *existing*,
already-tracked `lib.rs` gaining the declaration for the first time. The
set this risk needs is not a narrow window in one file's history; it is
defined by two properties any `Modified`, not-yet-declared declaration
file can have regardless of how it came to exist: whether it already holds
a multi-line string spanning a blank line, and whether `pub mod spec;` is
in it yet. `xtask/src/selftest.rs` has the first and lacks the second
today; nothing about *how* a file reaches that state is load-bearing.

Confirmed and worth stating, because it is a seam this document never
named before this widening: the seat and the check disagree about a
created `mod.rs` already. Phase 2's own row already permits writing under
`src/<slice>`, `mod.rs` included — `own_table`'s Phase 2 arm
(`policy.rs:493`) chains `module_and(code, &[])`, and `matches_any` is a
bare prefix match, so a brand-new `mod.rs` under the slice's own directory
is inside the seat the moment the directory is. What refuses it is not the
seat but the check: `judge_changed_entry` classifies it `Created` and
refuses by name before any line is read (`ACreatedOrDeletedEntryIsRefusedBeforeAnyLineIsRead`,
above). A Phase 2 agent is permitted, by the seat alone, to write a file
whose commit the check will then refuse by name — closed today because the
check runs, not because the seat forbids the write. Not solved here, and
not this widening's to solve: the same residual the rename rule already
carries ("The residual this leaves," above) — a rule that reads bytes, not
tokens, cannot see a string literal's boundary without becoming the second
implementation of Rust's own lexer this project's constraints refuse to
build, and admitting a *created* file at all needs the different mechanism
Deferred item 14 and the corrected item 2.13 above already name, not a
further widening of this one.

**This widening's own red set, and which member is reddenable.** This
whole section — "Forced edits" — is not a Phase 1 draft preceding its own
Phase 2; it gated already, at `a069ba2` on `main` ("phase 7: 0.3.9: phase —
a phase makes the edits its own artifact forces, in the forced form
alone"), and `ALineCountNeitherArmCoversRefusesNamingBothCounts` and
`OnlyAnExactPubModSpecAtColumnZeroIsTheAdmittedInsertion`
(`spec.rs:1392-1398`, `spec.rs:1357-1364`) are two of its twenty landed
claims. This widening is a second, later change to that landed slice — the
kind Phase 8 exists for — and the owner's ruling on how a rework is judged
here is the one this document already applies elsewhere in "Recount"
(above), stated once rather than re-derived per claim: a claim whose
*subject's behaviour* does not change is corrected in place, keeping its
name, adding no `struct` line and entering no red set — the
`PhaseTwoChecksTheClaimsBuild` precedent (Decisions: "Whether adding
`Step::ForcedEdits` to Phase 2's plan falsifies an existing claim," below);
genuinely new behaviour is stated over the item that actually decides it —
where the filtering and the per-gap guard now live, above — and cited on
both the function that delegates to it and the leaf beneath it whenever
that delegator itself makes a judgment worth catching a mutant in, since
check 12 plans a mutant from exactly the specs the mutated function itself
cites, and under-citing such a dispatcher would leave its own mutants
unjudged by the very claim meant to catch them; a delegator that is bare
search with no judgment of its own — this widening's own claim-by-claim
table, below, names the one case — is exempt for the same reason a bare
loop never needed its own citation before this widening existed; and a
claim already false,
not merely narrower, is reworded by rename plus a `#[deprecated]` alias and
joins a red set of its own — real only when some available assertion can
fail against the thing Phase 3 skeletons back to `todo!()`, per "A cascade
into working code still needs todo!()" (this project's own record) — never
when the subject is left unchanged and every assertion about it is already
true.

Applying that, claim by claim:

- **`ALineCountNeitherArmCoversRefusesNamingBothCounts` is genuinely
  false**, not narrowed: it says finding "neither equal counts nor a
  declaration file whose `after` is exactly one line longer" the tool
  "shall refuse," and `4b036c7`'s own 1-to-4-line diff is neither shape yet
  must now be admitted. It is reworded to
  `UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts`,
  stating the three-way branch as it now reads: equal raw counts is a
  rename; a declaration file, whatever its raw counts, is the leaf's own
  question; anything else refuses, naming both raw counts. It is about
  `admits_forced_edit`, whose body returns to `todo!()` at Phase 3 for this
  change (its three-way branch is rewritten, not merely reworded in
  prose), so a validator asserting the declaration arm's own delegation
  succeeds is red against that stub and green once Phase 6 re-implements
  it. **Reddenable, and its own red set.**
- **The per-gap property is two independently defeatable claims, not
  one — split for the same reason `is_forced_rename_line` is three rather
  than one.** A single conjunctive claim's validator can carry only the
  traces this document already has — `4b036c7` admitted, the moved case
  refused — and both are cases where the two non-blank sequences are
  identical, so the rename conjunct is a no-op in either: check 12, which
  plans a mutant from exactly the specs the mutated function cites, could
  delete the rename call from `a_remainders_gaps_and_content_admit_it`
  entirely and neither trace would notice. Split:
  - `ARemaindersGapsMatchBeforesCountAndNeverFall` — the length-and-
    monotonicity test alone: `blank_run_lengths(before)` and
    `blank_run_lengths(remainder)` agree in length and never fall,
    index by index. Two traces alone are not enough to pin this claim
    fully: `4b036c7` admitted (`(0,0)` to `(0,2)`) and the moved case
    refused (`(0,1,0)` to `(0,0,1)`, index 1 falling) both have
    *equal-length* gap vectors on the two sides, so neither one exercises
    the length-equality half of the test at all, only the monotonicity
    half — a mutant that deleted the length check outright and compared
    only the shared prefix, exactly the fault this widening's own
    corrected design exists to close (Where the check lives, above),
    would survive both. The validator needs a third case, this
    document's own motivating counterexample: `before = ["#![doc]",
    "pub mod alpha;", "pub mod beta;"]`, candidate `after = ["#![doc]",
    "pub mod spec;"]` — three non-blank lines against the candidate's
    remainder `["#![doc]"]`, one — gap vectors `(0,0,0,0)` against
    `(0,0)`, unequal in length, refused. That is the trace that pins the
    half the other two cannot.
  - `ARemaindersNonBlankLinesMustStillEachBeAnAdmittedRename` — the
    pairwise-rename test, reached only once the first claim's own gap
    test holds and therefore only ever called with equal-length inputs.
    Its own killing input cannot come from either existing trace, since
    both have identical (not merely rename-paired) non-blank content:
    `before = ["fn a() {}"]`, candidate `after = ["fn a() -> i32 { 1
    }", "pub mod spec;"]` has no blank lines on either side (the gap
    claim passes trivially, `(0,0)` to `(0,0)`), yet the one non-blank
    line differs by more than its name — a changed return type and body,
    not a rename — so this claim's own validator must refuse it; the
    existing `with_a_rename` case (`policy.rs:2434-2435`, `before =
    ["//! m", "fn greets() {}"]`, `after = ["//! m", "pub mod spec;",
    "fn greets_warmly() {}"]`) admits, for the same reason, once the gap
    claim already holds trivially there too.

  Both are about `a_remainders_gaps_and_content_admit_it` alone, cited on
  it together — one function, two independently defeatable claims,
  exactly the shape `is_forced_rename_line`'s own three already set as
  this document's precedent. Not on `admits_forced_edit`: that function
  delegates to `a_declaration_inserted_and_the_rest_admitted`, not to
  this leaf directly, so citing it there would misapply the "composition
  and leaf" citation default (Forced edits, above) to a function one
  level too far removed. And not on `a_declaration_inserted_and_the_rest_admitted`
  either, despite it being the true, one-level-removed delegator: that
  function — like `every_differing_pair_is_a_rename`'s own uncited loop —
  is leaf's-own-work with no decision of its own (Shape, above), and the
  citation default presumes the delegator makes a judgment worth
  separately catching a mutant in; a bare try-each-candidate search does
  not. Leaving it uncited costs nothing check 12 needs: an uncited
  function still falls to `TestPlan::ModuleFallback`, broader than a
  `Traced` plan, so a mutant in the loop itself is still planned against,
  merely less precisely targeted than a citation would make it. Both
  functions' bodies are rewritten at Phase 3 regardless of which of them
  is cited (this widening replaces `a_declaration_inserted_and_the_rest_admitted`'s
  own body with the bare loop-and-delegate above, and adds the new leaf
  beneath it wholesale), so a validator carrying the traces above,
  exercised through either function's public call path, is red against
  `todo!()` and green once Phase 6 lands the real algorithm. **Both
  reddenable, joining the same red set.**
- **`OnlyAnExactPubModSpecAtColumnZeroIsTheAdmittedInsertion`'s subject —
  which line `insertion_positions` will ever call a candidate — has not
  changed at all**: `insertion_positions`' own body is untouched by this
  widening, byte-for-byte, whichever list it is handed. What has changed is
  which claim owns the *remainder* question, and that question was never
  `insertion_positions`' own to answer. This claim is corrected in place,
  not renamed: its trigger clause is trimmed to what `insertion_positions`
  alone still does — name every index whose line reads `pub mod spec;`
  byte for byte at column zero — dropping the "one line more than before"
  precondition and the whole-remainder rename check, both now the two new
  claims' above. Citation moves off `a_declaration_inserted_and_the_rest_admitted`
  (whose own remainder logic belongs to the two new claims and the new
  leaf beneath it, not to this one) and stays on `insertion_positions`
  alone. No `struct` line changes, no red set, nothing to redden —
  `insertion_positions`' body was never going to `todo!()` in the first
  place, so an unsatisfiable red-set membership was the trap this
  correction avoids, the same trap "Whether adding `Step::ForcedEdits`..."
  (below) already names for `PhaseTwoChecksTheClaimsBuild`. Its existing
  validator, `only_an_exact_pub_mod_spec_at_column_zero_is_the_admitted_insertion`
  (`policy.rs:2419-2444`), calls `a_declaration_inserted_and_the_rest_admitted`
  four times, at lines 2433, 2434-2435, 2439 and 2440, to exercise the
  remainder question this claim no longer owns. That function's body does
  go to `todo!()` at Phase 3, but the existing validator does not panic
  because of it during the window this document's own machinery
  controls: `plan(Phase::Three | Phase::Four)` is `[Step::Check]` alone
  (`cargo check`, no test binary ever runs), and Phase 5's own
  `check_red` (`mod.rs:1399-1406`) calls `run_validations` only over
  `red_set`'s own answer, each by exact name (`run_test`'s `cargo test ...
  -- --exact <test>`, `mod.rs:1669-1671`) — a claim `check_red` never asks
  to be red is a test this step never selects at all, panic or not.
  "Nothing to redden" is therefore true of the claim in the sense that
  matters to `check_red`, but it still understates the Phase 5 work,
  for a different reason: the existing validator's four leaf-calling
  assertions test a question this claim no longer makes, and Phase 7's
  own gate does run the whole suite (`cargo test --lib`), by which point
  Phase 6 has replaced the leaf's `todo!()` with the corrected algorithm —
  so an unsplit validator would then either assert the wrong thing against
  real, working code or accidentally happen to agree with it, neither of
  which this document should leave to chance. This existing validator
  must itself be split **at Phase 5**, not Phase 2: Phase 5's own row is
  the same `module_and(code, &[])` as Phase 2's forced-edit scope, but
  under `plan = [Step::Red]`, which carries no `Step::ForcedEdits` and so
  no line-count discipline at all — Phase 5 already owns `policy.rs`
  outright and is already writing the two new claims' own validators, so
  the split costs it nothing extra. Phase 2 could not make this edit:
  `policy.rs` is in `forced_edit_scope` (it is under the slice's own
  directory, `module_and(code, &[])`'s bare-directory entry) but is not
  `is_declaration_file`, so splitting one `#[test]` into three changes
  its raw line count on a non-declaration file and lands on
  `admits_forced_edit`'s third arm, `line_count_refusal`, naming both
  counts — exactly the door "keeps arbitrary edits out of a file Phase 2
  does not own" (above) exists to close, and a phase whose only edit
  trips its own refusal could never commit. The five assertions on
  `insertion_positions` alone (`policy.rs:2422-2423` and `2427-2429`)
  stay with this claim, calling `insertion_positions` directly rather
  than through the leaf; the four calls into
  `a_declaration_inserted_and_the_rest_admitted` (`policy.rs:2433-2440`)
  move to the two new claims' own validators, where their red-then-green
  behaviour across Phases 3–6 is expected rather than a defect.
- **`policy::is_blank_line`'s own definition is a new claim outright, not a
  rework of anything** — `ABlankLineIsEmptyOrWhitespaceOnly`, "empty or
  whitespace-only," `line.trim().is_empty()`. The function does not exist
  before Phase 3 skeletons it with `todo!()`, so a validator asserting it
  on an empty line, a whitespace-only line, and a non-blank line is red
  until Phase 6 writes the one-line body. **Reddenable, joining the same
  red set.** `non_blank_lines` and `blank_run_lengths`, the two leaves
  built on it, are — like `every_differing_pair_is_a_rename` before them —
  a leaf's own work, not a decision of their own: pure data extraction
  with no branch, exercised end to end by whichever claim calls the
  function that calls them, needing no citation of their own.

This widening's own red set is therefore four claims — one reworded,
three new — disjoint from the twenty the declarations-seat change already
spent and from every other red set this document tracks (Recount,
corrected below, now counts it as a fourth).

**The row "The red set for this change" (below) describes the twenty as
they read at `a069ba2`, and reads stale on this one point after this
widening.** Two of its clauses — "a declaration-file diff refusal (one
exact-bytes `pub mod spec;` insertion at column zero, every other differing
line an admitted rename)" and "a refusal ... for the declaration file when
they differ by anything other than exactly one added line" — describe the
rule this widening replaces, under the claim names this widening renames or
narrows. Read together with this passage rather than in place of it, since
it is also a record of what actually gated at `a069ba2` and is not
rewritten to claim this widening's own rule was true then: it was not,
`4b036c7` already proves that.

**The size of the widened row, and why the content rule now carries all the
weight.** A validator can live in the slice's module file or in any other
`.rs` file under the slice's directory, so consequence (2)'s admitted
location is not one file: Phase 2's own row for each seat becomes
`spec_files(claims)` — today's row, unchanged — unioned with `module_and(code,
&[])`. For the own seat that `module_and(code, &[])` half is exactly Phase
5's own footprint (`own_table`'s Phase 5 row is the same call); for the
companion it is Phase 5's footprint *minus* `tests/ui`
(`companion_table`'s Phase 5 row adds that extra, Phase 2's does not) — a
Phase 2 agent gains no path to a compile-failure fixture, which this
section has no form for and does not need one for. Widened at `PreToolUse`,
that is no longer a modest addition: it is Phase 2 gaining most of Phase
5's whole footprint.

**Two mechanisms, each doing only what it can do.** A reviewer's first
objection will be that this admits renaming the *wrong* validator, or
renaming something that is not a validator at all. It does, and that is by
design: the content rule's job is to keep *arbitrary* edits out of a file
Phase 2 does not own, and it does that completely — no edit that is not a
`pub mod spec;` line, in the one file it belongs in, or a bare
function-name substitution on an otherwise-untouched line, can pass it. It
has no opinion on whether the new name is *right* — it holds no claim names
to check it against, and the residual above is what that leaves open. The
job of judging whether a name is the *right* one belongs entirely to `cargo
check --all-targets` and check 14, the only place in this design a claim
name is ever asked about — because naming who cites what is the registry's
alone to answer (constraint 2), and the content rule asks about names not
at all any more. Neither mechanism does the other's work: the content rule keeps
*arbitrary* edits out of a file Phase 2 does not own, and `cargo check`
keeps *wrong* renames from compiling.

**The line this draws.** Both of this section's forced edits are verified
with no second tool run, no name resolution, and no registry read at all:
the declaration's form is read from the claims file's mere existence and
one file's before/after text; the validator rename's form is read from the
same before/after text, one line pair at a time, needing no correlation
with *which* claim lost its mark and no parse of the file it is found in.
That is the boundary the next slice, `cascade-seat`, stacks on rather than
contradicts: its own forced edits — repointing an `#[implements]` list a
rename left pointing at a retired name, deleting a `#[deprecated]` alias no
citation names any more — are facts only `cargo check`'s own diagnostics,
or a citation count read after them, can enumerate; neither is answerable
from two lines of text the way this section's two are. Nothing here widens
a seat for that half, and nothing here should.

**Step order — kept, on a narrower reason.** `Step::ForcedEdits` needs no
compiled registry at all — nothing in `admits_forced_edit` or
`is_forced_rename_line` reads one — so the chicken-and-egg this section once
worried about (a registry dump that cannot run until the misnamed
validators are already renamed) no longer applies. `Step::ForcedEdits` is
still appended to Phase 2's plan *after* `Step::Check` (`plan`'s Phase 2 arm
becomes `vec![Step::Check, Step::ForcedEdits]`), resolving its own
`SliceCrates` and `SliceCode` at run time exactly as `Step::Mutants` already
resolves `mutation_base` and `Step::Red` already resolves `check_red`'s
slice — never data carried on the variant. The reason now is narrower but
still real: `execute_with`'s existing first-failure semantics gives the
right behaviour for free — a tree that does not compile stops at
`Step::Check`, and the agent reads the compiler's own check-14 message,
naming the identifier it expects, which is more actionable than anything
`policy::admits_forced_edit` could say about a line it can only classify as
shaped-right or not, never right-or-wrong by name. Running the two steps in
the other order would occasionally have the forced-edit check refuse a line
first, on a diff the compiler was about to explain better; folding them
into one step would still have to decide an internal order for no benefit.

**What is judged: the difference of two admissions, not a hand-written
list.** All three review rounds on this document found a fatal error, and
all three were the same error wearing a different face: this section, three
times, built the set of files the forced-edit rule judges by *enumerating a
location* or by reaching for a predicate that answers a nearby but different
question. Twice the hand-written enumeration turned out to already contain
a file that was the phase's to write before this section existed at all:
first the declaration file doubling as a validator file, now the claims
file itself, which colocation puts *inside* `module_and(code, &[])`'s own
directory entry — so every changed byte of `spec.rs` was being read as a
candidate declaration or rename, and a Stage 3.5 mark-drop, which edits
nothing but `spec.rs`, was refused by the very mechanism built to admit it.
The fix for that — asking `verdict_of`, the **editing** predicate, "may the
agent write this file," twice rather than enumerating — was still wrong,
in a way the first two fatal findings did not reveal: it answers the wrong
question for what this check exists to control. The risk is what a
**commit carries**, and what a commit carries is governed by the
**staging** predicate, `matches_any` — a bare prefix match, with none of
`admits_file`'s further refinement. The two predicates differ exactly on
the files `admits_file` refuses that `matches_any` does not: a non-Rust
file under the slice's directory, `lld.md` foremost among them. Today,
before this section widens anything, Phase 2's row is two bare files —
`spec_files(claims)` — and `lld.md` is under neither, so `outside_policy_clean`
refuses it and Phase 2 is the one phase immune to the standing gap "Staging
is the open half of this" (above). Widening the *admitted* row with
`module_and(code, &[])` also widens the *staged* row `matches_any` reads
from (`staged_paths`, built from `workspace_paths`, itself built from
`allowed_paths`) to include the bare directory — so once the widening
lands, `lld.md` is inside it by prefix, `outside_policy_clean` no longer
refuses it, and a `verdict_of`-based scope, which *does* refuse `lld.md`
(`is_rust_source` fails it), never sees it either, because `verdict_of` was
never asked. The regression is silent: the very widening this section
makes reopens, for Phase 2 alone, the gap every other phase already lives
with — and the previous draft claimed the opposite, in the very prose a
few paragraphs below this one.

So the set is not enumerated, and it is not read from the editing
predicate. A changed, crate-relative path is in the forced-edit rule's
scope when it is admitted by the **staging** predicate for Phase 2's
widened row and not admitted by the staging predicate for the claims file
alone — two clauses, not three (Decisions: "What the forced-edit rule's
scope is, exactly," which records and rejects a third):

```text
policy::forced_edit_scope(relative, seat, claims, code) :=
    matches_any(relative, &widened_row)
        && !matches_any(relative, &spec_files(claims))
```

— `widened_row` being `own_table`/`companion_table`'s Phase 2 answer as this
section leaves it (`spec_files(claims)` unioned with `module_and(code,
&[])`), and `spec_files(claims)` alone standing for the row as it reads
today, fixed rather than read back through `allowed_paths` — once Phase 6
lands the widened value there, asking `allowed_paths` for "today's row"
would ask a row that already *is* the widened one, and the test would
compare a set against itself. `matches_any` (`policy.rs:796-798`) is the
one predicate `staged_paths`/`outside_policy_clean` already judge a commit's
contents by; this asks it, not `verdict_of`, because the question is what
the commit carries, and that is `matches_any`'s question, not
`admits_file`'s. Traced: the claims file matches `widened_row` (it is one
of `spec_files`' own entries) and also matches `spec_files(claims)`, so the
second clause excludes it — never read, scanned, or judged by this rule at
all, the same for the legacy `src/spec/mod.rs` alias. `lld.md` matches
`widened_row` (by prefix, under the directory entry) and does not match
`spec_files(claims)` — **in scope** — where it is read, found to satisfy
neither forced form, and refused by name: the regression above is closed
by the same rule that excludes the claims file, not by a second one. For a
crate-root seat, a sibling slice's file traces the identical way:
`code.dir` is the crate's `src`, so `widened_row` admits it by that same
bare prefix, and it is not one of `spec_files`' two entries — **in
scope**, read, found to satisfy neither forced form, and refused by name,
exactly the compensating control "Staging is the open half of this"
(above) needs for a pathspec that cannot express its own exclusion.

There is no third clause. An earlier draft of this section added one,
`!code.under_another_slices_dir(relative)` — `SliceCode::under_another_slices_dir`
(`policy.rs:384-386`), the same test `admits_file` already applies for the
editing question — reasoning that since no phase of this slice's may
*write* another slice's file, that file should not be judged by this
check either. That conflates two different meanings of "in scope." For
the seat (`allowed_paths`/`admits_file`), in scope means the agent may
*edit* this file, and a sibling's file is rightly never admitted there —
nothing this check does changes that. For this check, in scope means
this file is *read and judged* once it is staged, and a sibling's file
being read here grants no permission at all: it is read, found to
satisfy neither forced form, and refused by name, exactly as `lld.md` is
traced above. For a crate-root seat, `widened_row` is the bare `src`
prefix (`module_and` has no module file to add to it for a crate-root
`code`, only the directory) — the same directory entry `staged_paths`
carries into `changed_within` (`mod.rs:769-776`, `after_undo`), where
`integrity::under_any` (`integrity.rs:93-95`) prefix-matches every
changed path against it, siblings included, before `stage_and_commit`'s
`git add -A -- <paths>` (`ending.rs:213,217`) ever runs — `stage_and_commit`
receives that already-computed file list, never a directory pathspec, so
the sweep is `under_any`'s prefix match, not `git add`'s inability to
subtract from one. `under_any` and `matches_any` are the same prefix
semantics over the same `git status --porcelain` read, so the set this
check judges and the set that ends up staged are not merely both wide —
they are the same set, modulo the two spec files this check alone
excludes. The third clause removed every sibling file from the one check
meant to compensate for exactly that gap: today, before this section
exists, such a file is refused, since Phase 2's row is two bare files
and `outside_policy_clean` names anything else; the third clause would
have made this section's own widening the reason that refusal stopped
firing, on a crate-root slice's own commit, silently. Rejected for that
reason (Decisions: "What the
forced-edit rule's scope is, exactly").

**How a seat's changed entries reach `forced_edit_scope`.** `PreToolUse`
sees a proposed tool input, not the file it would produce, so it cannot
soundly judge "this diff is exactly a forced edit" from arguments alone —
so the widened row is admitted the ordinary way (`own_table`/
`companion_table`'s Phase 2 arm, above). `Step::ForcedEdits`
(`policy::forced_edits_account_for`) resolves this slice's crates, then
judges each seat in turn by handing it to `policy::seat_forced_edits` —
the per-seat body factored out the same way `seat_workspace_paths`
already factors `workspace_paths`' own (`policy.rs:617-644`) — where
`claims` and `code` for that seat come from `seat_claims(seat, ...)` and
`seat_code(seat, ...)`, exactly as `seat_verdict` already resolves them,
never the own seat's answers reused across both: getting this wrong
would compute the companion seat's scope against the own crate's
directory, failing *open* for precisely the proc-macro case this section
widens the companion row for (Decisions: "Whether the two path tables'
Phase 2 rows widen alike").

A seat's changed entries are read from `git status --porcelain`, not `git
diff --name-only HEAD`, for the reason `gate_job::fingerprint` already
chose a filesystem read over a tracked-only diff (Decisions: "The
fingerprint's form"): a brand-new `spec.rs` a Phase 2 agent just `Write`s is
untracked until `stage_and_commit` adds it moments later, and `git diff
--name-only HEAD` would not see it at all. That read already exists
(`integrity::changed_paths`), but its signature answers only the path,
never the status code, `R` and `C` (rename, copy) among them, that this
section needs — and `changed_paths`' signature is not this section's to
change: `shape_agrees` holds a Shape row naming a function the source
already declares to that source's own arity and return type, so a row
describing `changed_paths` widened would never agree with the source until
Phase 3 had already made the edit the Phase 1 check runs before. So a
sibling is added instead, `integrity::changed_entries`, `pub(super)`,
answering each workspace-relative path *and* its two-letter status: the
actual `git status --porcelain --untracked-files=all` call and the
exclusion of the target directory the hooks themselves write to (the
tally) both move here, unchanged in form, from `changed_paths`.
`changed_paths` keeps exactly the signature the source already gives it
and becomes a thin map over `changed_entries` that drops the code (Shape:
`integrity::changed_entries`, below) — the same flag, the same exclusion,
the same paths in the same order, so `outside_policy_clean` and
`changed_within`, its own pre-existing callers, see no difference at all
— a real change to a file this slice already owns, not a second `git
status --porcelain` reader alongside the first, since this same section
refuses a design that reads `git status` twice two paragraphs above;
there is still exactly one.

**Failing closed on the fourth domain.** The path-domain row above records
that the git repository's top level and `project.root()` coincide in this
workspace only by layout, not by any rule git or Cargo enforce between
them — and nothing before this paragraph holds that coincidence to
account. If the two ever diverge (a cargo workspace nested inside a larger
git repository — a vendored checkout, `cargo lid-rs init` run inside an
existing repository), `crate_prefix(root, crate_root)` computes a prefix
relative to the *wrong* root, stripping it from every git-reported path
fails, `changed_under` would drop every entry as "another crate's," and
`Step::ForcedEdits` would pass having judged nothing — a silent, total
loss of exactly the check this section exists to run, on a tree the
widened row still admits writing to. Silent failure is unacceptable for a
security control, so `forced_edits_account_for` calls
`policy::git_root_matches_workspace(project)` first, before resolving any
seat: it canonicalises both `project.root()` and `git rev-parse
--show-toplevel`'s answer (`std::fs::canonicalize`) and refuses, naming
both canonical paths, on any difference between them or on either path
failing to canonicalise. A raw string comparison would refuse a symlinked
checkout or a bare `/private`-prefix normalisation difference alone —
this workspace's own two roots are settled to be textually identical
today (Decisions: "Naming every path domain this section touches"), but
this refusal runs unconditionally, before any seat, on every Phase 2 this
tool ever checks, not only this workspace, so it must not depend on a
fact true only here. `changed_under` itself keeps dropping an entry outside its
crate's prefix — that is still the right answer for an entry that
genuinely belongs to a different crate under the same root — but it does
so only once the one check that could make "outside the prefix" mean "the
domains have diverged" has already passed.

`policy::changed_under` takes each entry `changed_entries` names, strips
this crate's prefix (`crate_prefix(root, crate_root)`'s answer, the
conversion `workspace_paths` already applies for exactly this
workspace-relative-to-crate-relative step, reused rather than
reimplemented — an entry outside the prefix is some other crate's and is
dropped here, sound only because the paragraph above already refused a
tree where "outside the prefix" could instead mean a computed-wrong one),
classifies its status (`policy::ChangeKind`, below), and keeps only the
ones `policy::forced_edit_scope` admits (Decisions: "What the
forced-edit rule's scope is, exactly"). A seat named by nothing is skipped
entirely — no file is read — the ordinary case, since most Phase 2 runs
touch only the claims file, which `forced_edit_scope` excludes by
construction rather than by a second rule about which files to skip.

`ChangeKind::of(status: &str) -> ChangeKind` reads the status code
`changed_entries` carries: `?` or `A` in either column is `Created`; `D`
in either column is `Deleted`; **`R` or `C` in the index column is also
`Created`**, never `Modified` — a renamed-in or copied-in file has no
`before` under its new name, which `git show HEAD:<new path>` would fail to
read with a raw git error rather than a refusal by name, exactly the
invariant `Declaration` depends on (`read_declaration` is only ever called
for `Modified`, and only `Modified` is guaranteed a `HEAD` blob to read);
anything else this check names at all is `Modified`.

Each entry is judged by `policy::judge_changed_entry` — the *status*
dispatch, one of two decisions in this mechanism and not to be confused
with the other (below): `Created` or `Deleted` refuses outright, by name —
no forced form covers a file coming into being or going out of it, only a
change to one that already existed at `HEAD`. `Modified` reads the entry
once (`policy::read_declaration`: `git show HEAD:<file>` for `before`, the
working file for `after`, both already workspace-relative) and asks
`policy::admits_forced_edit(before, after, is_declaration_file)`,
`is_declaration_file` being whether this entry equals `declaration_file`,
a parameter `judge_changed_entry` itself takes rather than a value it
resolves — `entry` is workspace-relative (`changed_under`'s own domain),
so the equality is sound only if `declaration_file` is too, and
`forced_declaration_file` answers a *crate*-relative path
(`"src/lib.rs"`, say, never `"cargo-lid-rs/src/lib.rs"`): comparing the
two directly, as written, is never true, and the declaration branch below
is never taken. It is `seat_forced_edits`, not `judge_changed_entry`,
that resolves the identity: `prefix.join(forced_declaration_file(crate_root,
code))` converts the crate-relative answer into the same workspace-relative
domain `changed_under`'s entries already carry, once per seat, before the
loop over entries begins, and that converted path is what every call
passes as `declaration_file` — the domain conversion this section's own
Decisions row ("Naming every path domain this section touches") must name
alongside `crate_prefix`'s existing one.

`policy::admits_forced_edit` is the *shape* dispatch, the mechanism's other
decision: split both sides into raw lines, then — equal raw counts,
`every_differing_pair_is_a_rename` over them directly; `is_declaration_file`,
`a_declaration_inserted_and_the_rest_admitted` over the same raw lines,
unfiltered, with no length pre-check of any kind gating entry to it (the
raw-length inequality is a derivable consequence of what the leaf beneath
checks, not an independent guard the dispatch asks first — the derivation,
Forced edits, above); anything else, refuse by name, stating the two raw
line counts. Each arm's own work is a leaf beneath the dispatch, not
inside it: `every_differing_pair_is_a_rename` walks the pairs and refuses
at the first one neither identical nor admitted by `is_forced_rename_line`,
naming it; `a_declaration_inserted_and_the_rest_admitted` calls
`insertion_positions(after)` over the raw `after` for the candidate lines
that read, byte for byte, `pub mod spec;` at column zero — no leading
whitespace, which would admit a `mod spec;` nested inside an inner `mod`
block and is not the forced form at all — and, for each candidate in
turn, builds the remainder with that one line removed and hands it whole,
raw, to `a_remainders_gaps_and_content_admit_it(before, &remainder)`
(Forced edits, above), the leaf that actually decides whether it is
admitted: the two gap vectors equal in length and never falling first —
which, by the equivalence the derivation above establishes, is exactly
the non-blank-count-parity test the unwidened rule always needed, checked
rather than assumed — then `every_differing_pair_is_a_rename` over the
two non-blank sequences, safe to call by then because the first question
having passed is what guarantees they are equal in length.
`a_declaration_inserted_and_the_rest_admitted` itself asks nothing beyond
trying each candidate in turn and returning the first `Ok`, refusing —
naming the one line a declaration may add — only once every candidate has
failed, including when `insertion_positions` names none at all.

Every leaf above returns its own bare detail on failure — the file's name
plus, for a declaration, the one line it may add, or for a rename the
first differing line pair it could not admit, or the two line counts for
anything else — and nothing about what to do next, since none of them
take a `Project`. `refusal_reason` (above) already builds that "what to
do next": the discipline row and the permitted-paths sentence — but it is
fixed to `(project, phase, relative, allowed)`, with no parameter for a
line pair or a line count, and widening it is not this section's to do:
`shape_agrees` holds any row describing it to the source's own
four-argument signature, the same trap this section already named for
`changed_paths`. So a new sibling, not a widened `refusal_reason`, carries
both: `policy::forced_edit_refusal(project, phase, relative, allowed,
detail) -> String` builds the identical discipline-row-and-permitted-paths
shape, with `detail` — the leaf's own bare string — standing in for the
generic "is not Phase N's to write" opening `refusal_reason` uses
instead. `seat_forced_edits` is the one call site: it already holds
`project`, `Phase::Two`, and this seat's own widened row (`allowed_paths`,
resolved once it has `claims` and `code`), so on any `Err(detail)`
`judge_changed_entry` returns it calls `forced_edit_refusal(project,
Phase::Two, entry, &widened_row, &detail)` before propagating — the
discipline row tagged for Phase 2 — new rows this document does not add,
left to the documentation cascade (Deferred item 3) — and what to do
instead, framing the leaf's own detail rather than replacing it.

**The template hole, named rather than claimed away.** `is_forced_rename_line`
is tightened on two axes the second review named, because the untightened
form is dangerous in exactly the place this section leans hardest: the own
seat for a proc-macro slice is that slice's own directory in its own
crate — for the `claim` slice, `lid-rs-macros/src/claim/**`, the very code
holding `misnamed` and `expected_name`, the guards this whole section's
reasoning stands on. First, `fn` must be the line's first token, modulo
leading whitespace and the modifiers `pub`, `pub(...)`, `async`, `unsafe`,
`const`, and `extern "..."` — a `quote!(fn #name(` or `format!("fn {}(",
...)` line does not start with `fn` and is refused outright, which is also
what settles "which `fn` on a line with two": there is only ever one
candidate, the line's own first token. Second, both names must be plain
Rust identifiers, `[A-Za-z_][A-Za-z0-9_]*` — `#name` and `{}` are not, and
neither passes. The name token ends at the first non-identifier byte, so a
generic list may follow it before the `(` — `fn foo<T: Clone>(` is admitted,
and the differing bytes must lie within the name token itself, never
spilling into the generics that follow it.

Tightened, not closed: any context a line-level read cannot see into still
passes a plain-identifier `fn` line unexamined — a `quote!` block whose
*own* line literally reads `fn helper(`, or a string literal whose own line
does, no interpolation or escaping involved in either case. This shape is
possible, not merely a construction the tightened rule happens to admit
in the abstract, but it is not currently present in this workspace's own
tree: `cargo-lid-rs/src/phase/mod.rs:3302` writes `"fn main() {}\n"` to a
fixture file, but that call, `std::fs::write(dir.join("build.rs"), "fn
main() {}\n").expect("build.rs");`, is one line whose first token is
`std`, not `fn` — `is_forced_rename_line` refuses it outright on the
first-token test, the same as any other line that is not itself a
function declaration, so this is not an instance of the residual, only a
line that happens to contain the string `fn main`. A raw string literal
whose *own physical line* reads `fn helper(` with nothing else on it
would be the real instance, and none exists here yet; the hazard is
recorded because the rule cannot rule it out, not because this codebase
demonstrates it. Nothing about being inside a macro invocation or a
string is visible to a line-level read that resolves nothing, and this
document does not claim otherwise. It is a narrower hole
than the untightened rule left (a real identifier, not a template
placeholder, and the emitted code must still compile at every use site
once check 14 sees it, which is a real constraint even if this rule does
not enforce it), and it is one the phase's own review already looks at, at
exactly the site sensitive enough to matter — but the sentence "no edit
that is not [a forced form] can pass it" (Two mechanisms, above) is honest
only with this residual named beside
it, not silent about it.

A third residual, of a different shape, sits in `admits_forced_edit` itself
rather than in `is_forced_rename_line`: both sides are split with
`str::lines()`, which drops a file's own final newline and strips a `\r`
immediately before a `\n`. So a before/after pair that differs only by the
file's trailing newline — added, removed — or only by the file's own line
ending — the whole file LF→CRLF, CRLF→LF, or any mix of the two — produces
two identical line vectors: `admits_forced_edit` sees `before.len() ==
after.len()` and every pair equal, and passes it with no rename in sight,
not even a residual `is_forced_rename_line` had to admit. It is harmless in
*content*: nothing about what a line says has changed, only the bytes
`lines()` was already defined to treat as outside every line's content, so
this is not a second door into the rename residual above — no function
name can travel through it. What it nonetheless permits is a Phase 2
commit carrying a rewrite of every line ending in `mod.rs`, alongside
whatever forced edit the phase is actually making, examined by nothing
this section states. The fix is available and not taken here: splitting
both sides with `str::split_inclusive('\n')` instead keeps each line's own
terminator inside the compared string, so a changed ending shows up as a
difference on every pair rather than none, and Modified would refuse it
the ordinary way `is_forced_rename_line` refuses anything unrecognised.
That is a behaviour change to `admits_forced_edit`'s own comparison,
outside this pass's no-behaviour-change scope, and is left for a later
change to take up rather than taken here.

**What `changed_under` reads is what the commit will carry.** `git status
--porcelain` reads the working tree against the index and `HEAD` together
*before* anything this hook stages, reported relative to the git
repository's top level — a fourth path domain, distinct from
`project.root()`'s cargo `workspace_root` (Decisions: "Naming every path
domain this section touches"; the two coincide in this workspace only
because the git root and the cargo workspace root are the same directory,
not because git resolves against `project.root()`). `hook stop` runs every
phase's check ahead of `stage_and_commit`, and nothing else touches the
tree between this check and that call in the same hook invocation, so the
set this check reads is exactly the set `changed_within(project,
staged_paths(...))` reads moments later (`mod.rs:769-776`, `after_undo`),
over the same seats' rows, filtered by the same prefix match. On a Phase 2
*rework*, this check runs inside `after_undo`, which runs only after
`undo_tip`'s `git reset --soft HEAD~1` (`gate_commit`, `mod.rs:631-645`,
`undo_tip`, `mod.rs:975-978`) has already moved `HEAD` back one commit —
so `read_declaration`'s `git show HEAD:<file>` reads the commit *below*
the replaced attempt, not the attempt itself, and `after` — the working
file, read fresh — carries both rounds' edits together. That is the
correct base, not an artifact of the ordering: the replacement commit is
what actually lands, and it must be judged as one edit against the
commit it will sit on, not against a round of it that will no longer
exist once the stop returns. On the same prefix match:
`integrity::under_any` (`integrity.rs:93-95`) and `policy::matches_any`
share one semantics over one `git status --porcelain` read
(`changed_entries`), so the set this check judges and the set that ends
up in `stage_and_commit`'s already-computed file list — never a
directory pathspec `git add` receives and could fail to subtract from —
are the same set, modulo the two spec files this check alone excludes.
That is stronger than the standing gap "Staging is the open half of
this" (above) leaves open for Phases 3, 4, 5 and 7: those phases have no
check-time re-verification of the accumulated diff at all, so a file
`under_any` sweeps in because `staged_paths`' own pathspec cannot express
a subtraction reaches their commit unnoticed unless a human reads the
diff by hand. `Step::ForcedEdits` re-reads every entry `forced_edit_scope` admits
and refuses the whole phase if even one was created or deleted outright, or
if even one line pair is neither a declaration insertion nor an admitted
rename — so a colocated `lld.md` dirtied by a concurrent human edit, which
is not Rust source and satisfies neither forced form, is refused by name
here rather than silently staged alongside the claims file — and, for a
crate-root seat, a sibling slice's file swept in by the bare `src` prefix
is refused the same way, since nothing about "reads the whole diff"
carves siblings back out (Decisions: "What the forced-edit rule's scope
is, exactly," rejects the clause that once did). The standing gap itself
is not closed by this section — only Phase 2's own widened admission is,
and only because a check that reads the whole diff now exists there;
Phases 3, 4, 5 and 7 still stage the bare directory with nothing to
re-check it against.

### `hook post-edit <n>` — the compiler after every edit

Runs after every `Edit` or `Write`: `cargo clippy --all-targets -- -D
warnings` on the workspace, its output (or "clean") handed back as
additional context on the tool result. It refuses nothing — a mid-refactor
warning is information — and it is the only compile feedback the agent
gets, since the agent cannot run cargo and Claude Code delivers
rust-analyzer's diagnostics to the main session only, never to a subagent
(measured; see Decisions). Incremental clippy cost a third of a second on
this workspace after a small edit, early in this slice's own life; check
alone saved a tenth and saw less — both now superseded for a
whole-workspace run (Decisions: "Per-edit check," below, gives today's
figure and the reason the two do not agree). Unbounded until now: a
broken signature's own diagnostics reached the
agent whole on every edit of the cascade that broke it, up to 12.4 KB
measured here (Bounding the synchronous channels, below); `clippy_verdict`
now hands back `gate_job::bounded_text`'s answer in place of the
diagnostics whole.

### `hook stop <n>` — the check, then the commit

Runs when the phase agent ends. Claude Code passes the agent's final
message (`last_assistant_message`), its id, and `stop_hook_active`. The
message must carry exactly one of two fenced blocks:

- ```` ```commit ```` — the proposed commit message, subject `phase <n>:
  <what> for <slice>` (Phase 7: `phase 7: <version>: <what and why>`). The
  hook undoes a replaceable tip if the phase is being reworked, then checks
  the subject against this phase's tag and, at Phase 7, against the version
  the bump will produce — both before either the bump or the check has run.
  For Phases 1–5 it then runs `phase-check <n>` directly and blocks on it.
  For Phase 7 it asks `gate_job::poll` instead: the first ask bumps the
  version once and starts the whole gate as a detached job; every ask
  thereafter is one file read. A settled `Done` (pass or fail) is what
  every other phase's check answering is: on success it stages the phase's
  staged set — the allowed paths, plus at Phase 7 the two files the bump
  wrote, and nothing else — commits the message with the tally appended as
  trailers (`Lid-Rs-Phase`, `Lid-Rs-Agent`, `Lid-Rs-Tools`, `Lid-Rs-Checks`,
  `Lid-Rs-Refusals`, `Lid-Rs-Reworks`), and allows the stop; on failure it
  refuses through `refusal_for`. A `Started` or `Running` answer — only
  possible at Phase 7, while the detached job has not yet finished — is
  neither: it allows the stop *pending*, staging and committing nothing,
  the tip restored if one was undone (The gate runs detached, below). Any
  failure after the undo restores the tip before the refusal, so the
  attempt's record reaches the next stop. Nothing changed under the
  phase's editing set is a refusal ("no change to commit") at every phase
  but Seven, asked (`nothing_to_commit`, below) before the undo and before
  the bump or the check; the same call runs for a Phase 7 stop too, but its
  arm reads none of what changed and never refuses, since Phase 7's
  deliverable is the gate's own verdict rather than an edit (Phase 7 asks
  nothing of the editing set, below). A subject whose tag is not this
  agent's phase is a refusal, as is a Phase 7 subject whose version is not
  the bump's.
- ```` ```stop ```` — the numbered decisions that block the phase. The hook
  commits nothing and allows the stop: an honest "this needs the human"
  must always be possible, and the decisions travel to the reviewer's seat
  through the workflow's structured output.

A message with neither block, or both, is refused with the format.

**A rejected phase replaces its commit; it does not stack a second.** A phase
has one commit, whatever it took to make it. A reviewer's rejection sends the
findings back to a worker and the phase runs again; the stop that follows
replaces the commit the rejected attempt made rather than following it. The
branch then reads as the walk reads — one `phase 2:`, one `phase 3:`, one
`phase 4:` — each commit holding its phase whole.

Stacking is what that replaces, and it costs three things. The log shows two
commits with one subject and no way to tell which is the phase. The reviewer,
whose instruction is to read *the newest commit on the branch*, reads a
rework's delta and never sees the phase it is judging. And at Phase 7 the
gate's own base moves: `gate_base` answers the newest `phase 7:` commit
reachable from `HEAD`, which after a stacked rework is the rejected attempt, so
the mutation step diffs against it and covers the rework's few lines while the
commit presents itself as the slice's gate.

**Which tip is replaceable.** The tip is read once — `tip` answers the branch
tip's hash, subject and body from one `git log -1`, or none in a repository
with no commit — and `Replaced::of` turns that reading into the record a
replacement needs, its agents and counts through `trailer_of` and
`tally::from_trailers`. What is left for `replaced_tip` is the decision alone,
over three conditions, every one of them a property of a commit and none of
them an argument:

- **its subject carries this phase's tag** — `tag_of(subject)` is
  `Tag::Checked` of this phase;
- **its body carries a `Lid-Rs-Phase` trailer naming this phase** — the hook's
  own signature, which no agent holds the git to write;
- **it is not reachable from `main`** (`on_the_trunk`), since a commit on the
  trunk is never this branch's to replace.

The first two are separate rules and not one read twice: they fail
independently, and a commit made by hand — a `phase 7:` commit a human wrote
when the watchdog killed the gate — carries the tag and no trailer, which is
exactly the commit the hook must not silently swallow. The branch supplies the
slice: a phase runs on `lld/<slice>` or `lld/<slice>--<change>`, so a tip of
this phase on this branch is this slice's own attempt, and the subject's
`for <slice>` field is never parsed — a Phase 7 subject has no such field to
parse. A repository with no `main` cannot show that a commit is on it, and the
first two conditions carry the decision there. A tip failing any of the three
is left where it is and the stop commits on top of it, exactly as a first
attempt does.

**The tip is undone after the nothing-to-commit test, for every phase but
Seven, whose own arm asks nothing, and before the bump and the check.**
`git reset --soft HEAD~1` is the whole mechanism: the commit stops
being a commit, every change it carried stays in the index, and `HEAD` becomes
the commit the replacement will sit on. The position in the order is what makes
every later reading correct without any of them knowing that a rework is in
flight. `manifest_at_head` reads `HEAD:./Cargo.toml`, so after the undo it
reads the manifest below the release and the bump recomputes the version the
replaced commit carried. `gate_base` — and `mutation_base` through it — answers
the newest `phase 7:` commit reachable from `HEAD`, so after the undo it
answers the gate *below* the one being replaced. The red set takes that same
base, so its diff is unmoved. And `changed_within` sees both rounds, which is
what the replacement must carry. Undone after the bump or after the check,
every one of those readings would have to be told which commit to skip, and a
reading that forgot would silently narrow the gate; undone first, none of them
changes at all.

The nothing-to-commit test is the one question that has to be asked ahead of
the undo, for every phase whose refusal it can still produce — Phases Two
through Five (Phase 7 asks nothing of the editing set, below, is the
exemption this document's own later section gives; the sentence that
follows is written for the phases where the test still has a wrong answer
to give). Before the undo the phase's editing set holds only what this round
wrote, so a rework that changed nothing is refused as having nothing to commit
and the rejected commit stays where it is. After the undo that set holds both
rounds, and the same question would answer *yes* for an agent that did nothing
at all — having already deleted the tip it would have amended. So the order is
the subject's tag, then the editing set, then the undo, and only then the bump
and the check. Asked that early the test also costs a second rather than a
gate, which is the reason the subject's version is compared before the check
too.

Only half of that order is a claim, because only half of it can be made red.
*Undone before the bump and the check* has a wrong answer a validation
observes: a Phase 7 stop over a replaceable tip, with an edit in the editing
set and a subject naming the wrong version, leaves the tree at the version the
replaced commit carried, and leaves the branch tip a *new hash* carrying that
commit's subject — the restore's signature. An undo placed after the bump
leaves the tree one patch level higher and the tip's hash untouched, so the two
orders are told apart without the check ever running. *Asked after the
nothing-to-commit test*, for Phases Two through Five, has no second
behaviour to observe on its own; it is observed through
`NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`'s own `mod.rs`
scenario, once that scenario gains the replaceable tip this document's later
section gives it (How the replacement is made, below), whose validation then
asserts that the refusal it already described leaves the replaceable tip
standing. So the claim is the first half, the second half is this paragraph,
and the existing claim — narrowed later in this document to the phases where
this paragraph still applies — carries it.

**Phase 7 asks nothing of the editing set.** Every phase this section has
described so far delivers an edit — the claims Phase 2 writes, the skeleton
Phase 3 and 4 write, the tests Phase 5 writes — and for those phases "nothing
changed under the editing set" really does mean nothing happened, which is
exactly what the refusal answers. Phase 7 delivers something else: the
gate's own verdict, and this section takes no side on what puts a clean tree
in front of it — whether Phase 7's own agent implements the leaves within
its own turn, which "The phase agents" (above) still reads as the design,
or whether they arrive already committed by whatever ran before it; only the
stop's own instant matters here, editing set empty or not (Phase 7's leaves
are working-tree edits until the commit, below, and "Phase 6 has no check
and no stop hook of its own" (below) are both left exactly as they read).
Measured properly, because a
sentence claiming the hook itself has committed a bump-only Phase 7 is
impossible under today's test — that is exactly what the test refuses:
ninety-five `phase 7:` commits exist on this branch's own history, carrying
the `Lid-Rs-Phase` trailer (above) or not; only seventeen, 18%, are
hook-made, against 93%, 95%, 93% and 76% for Phases 2, 3, 4 and 5 over the
same history. Every hook-made Phase 7 predates 0.3.6 — the last is `90a4cd6`,
0.3.5 — and 0.3.6 through 0.3.16, twelve consecutive releases, were every
one hand-made, each carrying `Cargo.toml` and `Cargo.lock` alone. The hook
does not produce a bump-only commit; it refuses one, which is why twelve
consecutive releases were committed by hand instead.
`NothingChangedInTheEditingSetIsARefusal`'s own sentence already states the
refusal's shape — "a Phase 7 whose agent changed nothing is refused though
the bump dirtied two files" — as what happens when the case arises, not how
often it does; the twelve-release count is what answers "how often," and it
says this is not a rare false positive the design tolerates but Phase 7's
own ordinary path, forced to a hand commit every single time it has been
exercised since 0.3.6.

So Phase 7's stop asks the editing set nothing it can refuse over:
`nothing_to_commit` still runs in the same place for every phase, ahead of
`replaced_tip` and the undo, but its Phase 7 arm reads none of what
`edited` holds and answers `Ok(())` unconditionally, so there is no test —
there, or on any later poll — able to turn an empty editing set into a
refusal at Phase 7. What answers whether the phase did its job is the poll, not a diff
of `plan.editing`: every stop's subject must already carry this phase's tag
and the exact version the bump will write, both compared before the poll
runs and both refused in a second when they do not match, and every poll
that starts or restarts a job spawns the whole plan of README §4.5 as a real
subprocess (`gate_job::start`/`run_job`, The gate runs detached, above),
keyed to the branch's own tip and a fingerprint of the very paths
`plan.editing` names. Only a `Done(Ok(()))` reaches `after_undo` and the
commit; `Done(Err(output))` refuses exactly as a failing check always has,
and `Started`/`Running` ends the stop pending, committing nothing. None of
that asks whether a file changed — it asks whether the gate ran and passed —
so an agent that edited nothing still cannot commit a slice whose gate has
not been asked, could not be asked cheaply, or failed. The editing-set test
was never what stood between a lazy Phase 7 and a commit; the gate always
was, and this section leaves it exactly as it was.

**Nor does this reopen the rework hazard the reorder above closes, once the
result a rework would settle against cannot be the one it is reworking
away from.** That hazard is a rework that changed nothing being read as
"nothing to do" after it has already deleted the tip it meant to amend. For
Phases Two through Five the editing set is what stands guard: it reads
empty for two different reasons at once only if the test runs, and the test
is what refuses the second reading before the undo can happen at all
(How the replacement is made, below). Phase 7 has no such test to stand
guard, and a first analysis of this section — reviewed and corrected —
argued the undo's own `git reset --soft HEAD~1` supplied an equivalent
guarantee by changing `HEAD`. It does not: the undo puts `HEAD` back at
*exactly* the commit the replaced attempt's own key already named ("A
reworked gate is a whole gate," below), not a new one, so a zero-edit
rework computes the *identical* key its own replaced attempt used — checkout,
tip, base, slice and fingerprint all unchanged — and without a further
guard `settle` would read that key's still-written `Done(Ok(()))` and
commit a fresh subject over a gate that never ran a second time, which is
the hazard restated rather than closed.

What closes it is consuming the result the poll actually settled, not a key
recomputed after the fact — a distinction a diff-scoped review caught this
section getting wrong once already, corrected here in full. A first
version of this section called the delete from a helper invoked after
`commit_now` succeeded, and had that helper recompute the key fresh at that
point. That is wrong, and not narrowly: `JobKey.head` is the branch tip's
hash, and `commit_now` moves the branch tip to the new `phase 7:` commit
before that helper ever runs, so the key it recomputed named a checkout,
base and fingerprint the poll never settled against. `gate_job::consume`
would delete nothing — its own contract is `Ok(())` whether the file
existed or not — while the *actual* settled result, filed under the key the
poll read, survived forever at its own address. Every ordinary Phase 7
commit would have left its result behind, not only the rare crash this
section already accounted for, and the hazard this whole section exists to
close would have stood open on the ordinary path.

The fix keeps the ruling — consume only once the commit stands — and closes
the actual bug by never recomputing the key at all: `detached_gate`
computes it once, in its Phase 7 arm, right after `undo_tip` and before
polling (`gate_job::key(project, phase, &plan.crates.slice, &plan.crates)`)
— the same moment and the same `HEAD` `gate_job::poll` itself used to settle
under before this change, now read once and carried forward as a value
rather than re-derived. That key is handed to `gate_job::poll` directly (its
own signature narrows to take a key rather than recompute one, Shape,
below) and to `poll_refusal` on a refusal, retiring poll_refusal's own
second computation of the same value along with it — the two-computations
shape a later review named as what made this section's first mistake
possible, closed by removing one of the two rather than auditing both. On a
settled pass, `detached_gate` returns `DetachedCheck::Settled(key)` (Shape,
below) — the identical `JobKey` the poll's `Done(Ok(()))` was read
against — rather than the `None` every other phase's `Inline` case still
answers with. `gate_commit`'s success arm runs exactly the same
`after_undo`-then-`commit_now` pipeline for `Inline` and `Settled` alike;
only once `commit_now` has returned that attempt's own commit does the
`Settled` arm ask `gate_job::consume` to delete *that* key's result — the
one the poll actually read, never one asked for again after `HEAD` moved.
A later stop that computes the identical key — a zero-edit rework chief
among them, whose own `HEAD`, base and fingerprint are unchanged because
`undo_tip` puts `HEAD` back at exactly the commit this key was already
taken at — then finds no written result at that key at all: `settle` falls
through to `restart_or_running`, finds the first attempt's pid long dead,
and starts a *fresh* job under the same key, running the whole plan again
from nothing (`restart_or_running`'s own existing dead-job path, unchanged
— Shape, below). The key does not need to differ for the gate to be
recomputed; the result it would otherwise settle against only needs to be
gone — and only *this* key's own result, the one the poll this stop is
acting on actually settled, is ever asked to go. What a rework of Phases
Two through Five risks losing — a real edit, discarded because the test
never asked to see it — has no counterpart at Phase 7 either way: there is
nothing to lose but the gate's verdict, and once a settled verdict is spent
it cannot be spent again, so every rework, edited or not, is gated by a run
of its own. A rejected `phase 7:` commit is replaced by a freshly-gated
one; it is never a bare re-assertion of the one it replaced.

Consuming after the commit rather than before it is still the right side of
the PO's own ruling, and the reasoning for it is unchanged by the fix
above: everything between a settled `Done(Ok(()))` and `commit_now`'s own
success — `after_undo`'s sync, integrity (`synced_artifacts_match`,
`outside_policy_clean`, `bumped_files_untouched`), the staged set, and
`commit_now`'s own git calls — can still fail for a reason that has
nothing to do with the gate that already passed. Deleting the settled
result before any of that runs would throw away the one verdict a retried
stop could otherwise reuse, forcing a fresh 1087-second gate run
(`phase-check 7` end to end, measured below) on every such failure, not
only on a genuine rework — the same cost the 600-second watchdog ("The
gate runs detached," below) already shows this design goes out of its way
to avoid paying twice. Consuming only once `commit_now` succeeds pays that
cost where it is actually owed: a rework whose editing set is empty by
construction, not a stop whose commit merely stumbled on its way out the
door.

What that ordering still cannot close, and does not pretend to, is a
failure at the delete itself — a crash between `commit_now`'s own success
and `gate_job::consume`'s own file removal, or that removal running and
erroring for some unrelated host reason. Both leave the identical residue:
the result file the poll settled survives, at its own key, on a commit
that has already landed, and a rework later replacing that exact commit
would compute the identical key and read it back — this section's own
hazard, reopened for that one rework, by either cause alike. Neither is
refused over, and neither could be: the commit already stands,
`gate_commit` has already decided `GateCommit::Committed` by the time
either happens, and `commit_phase` maps that to `HookVerdict::Allow`
regardless of what `gate_job::consume` finds — there is no wire channel
left to refuse the stop over even if refusing were the right instinct
(`HookVerdict::{Allow, Refuse(String), Context(String)}`, Shape, below, is
blind to this the same way it is blind to `Committed` versus `Pending`).
`gate_commit` discards such a failure rather than surfacing it through any
channel this design has: what either leaves behind is not a report this
stop actively makes, but the residue `cargo lid-rs gate-status` can later
expose against that same key, reading `done: the gate passed` for a commit
it cannot see has already landed rather than `no job` — the one visibility
either failure gets. This is accepted rather than closed for the same
reason in both cases: closing it fully means deleting before `commit_now`
runs, which is exactly the cost the ruling above rejects, paid on every
such failure rather than only a rework. Both causes are narrower than
Phase 7's ordinary path in the same way: one already-unlikely host failure
removing a file this same process wrote, moments earlier, into its own
build directory, or a process crash in the handful of instructions between
one git operation and one file removal — not an empty editing set, which
this branch's own history (above) already shows is Phase 7's ordinary
case rather than its rare one.

**This is a different item from Deferred item 4, not a second instance of
it.** That item accepts the same shape of refusal — "the right answer to the
wrong question" — for a Phase 4 with no layer left to descend on a Phase 8
edit, and defers it: the workflow runs the phase anyway, the agent answers
`stop`, and a human or the orchestrating session skips the phase's own
commit by hand (Deferred, below). Skipping costs nothing there: nothing runs
after Phase 4 that needs its commit to exist, and the slice proceeds to
Phase 5 one commit lighter. Phase 7 has no such slack — it is the gate and
the release together, nothing runs after it, and, measured against this
branch's history above, an empty editing set is not its rare case but its
ordinary one. Deferring it the same way would mean hand-committing most of
this slice's own gates, the exact cost the hook exists to remove; fixing it
here, in the one place that decides what "nothing to commit" means, is
cheaper than teaching every worker to notice this and route around it by
hand.

**This reorders two validations that are green today, and Phase 5 rewrites
them.** Both drive a Phase 7 stop with *nothing* changed in the editing set
and expect the bump to have run —
`phase_sevens_stop_bumps_the_patch_version_from_the_manifest_at_head` in the
slice's module, validating
`PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead`, and
`nothing_changed_in_the_editing_set_is_a_refusal_read_from_the_changes_within_it`
in `integrity`, validating `NothingChangedInTheEditingSetIsARefusal`, which
asserts the two root files dirty afterwards. Under the new order the stop
refuses before the bump, so both become false about the tool without either
claim changing: each must first make an edit the editing set admits, so the
stop reaches the bump it is asking about. Neither claim is in the rework change's red
set, so this is work on claims that must stay **green**, by the same rule the
companion-seat row states — a validation that has to be rewritten because the
behaviour around it moved, not because its own claim did.

This section narrows `NothingChangedInTheEditingSetIsARefusal` a second time,
to every phase but Seven (Phase 7 asks nothing of the editing set, above), so
the throwaway edit `nothing_changed_in_the_editing_set_is_a_refusal_read_from_the_changes_within_it`
added to reach the bump at Phase 7 is no longer needed to make either
validation pass — though nothing here forbids one that still carries it.

That validator's own Phase 7 scenario is not simply dropped: it is
**repointed**, not merely retired, since it is the one existing test that
already knows how to drive a zero-edit Phase 7 stop, and leaving its old
citation in place would leave it asserting a refusal for the one case this
section makes Phase 7 stop refusing at all — not a naming-rule violation:
`NothingChangedInTheEditingSetIsARefusal`'s new name carries `#[lid(free)]`,
which check 14 exempts from its own requirement that a validator's name
match one of its cited claims (Check 14 is a naming rule, not one validator
per claim), so today's name would stay legal even left in place; the reason
to move the citation is what the test would actually be true of, not what a
check would refuse to compile. Its citation moves from
`NothingChangedInTheEditingSetIsARefusal` to `APhaseSevenStopAsksNothingOfTheEditingSet`
alone, and it is renamed to match — `a_phase_seven_stop_asks_nothing_of_the_editing_set`
— since a validator is named for a claim it cites, and this one now cites
only the new one. Its assertions invert along with the citation, and doing
so correctly needs more than swapping the expected verdict — a review
found the first draft of this repoint could not reach its own new
assertions, over three preconditions the retired scenario never had to
meet:

- **The subject must name the real bump version, not an arbitrary one.**
  `"phase 7: 9.9.9: nothing"` — the retired scenario's own subject — is
  compared against `version_the_bump_will_write` by `subject_version_matches`,
  which runs after the undo and before the poll; a mismatched version
  refuses right there, before this scenario's own claim is ever asked. The
  fixture computes the real version the same way the hook does
  (`bump_patch_version(&manifest_at_head(project)?)`) and writes it into
  the subject.
- **A result file alone is not a settled poll.** `gate_job::act` reads the
  running *record* first, and no record at all means "no job" — it calls
  `gate_job::start`, spawning a real subprocess, not the `Done(Ok(()))`
  this scenario needs. The fixture writes a matching `JobRecord` at this
  stop's own key (any pid; `settle` reads the result before it ever asks
  whether the pid is alive) *and* the `Done(Ok(()))` result at that same
  key, so `act` routes through `settle` to the written outcome directly.
- **A commit needs something staged.** `stage_and_commit` runs a plain
  `git commit`, which fails on an empty staged set, so "a genuine commit
  follows" needs the bump's two root files to actually differ from `HEAD`
  — exactly what a real `gate_job::start` would have written before
  spawning, and exactly what this fixture must write by hand instead,
  since no subprocess ever runs. The written record's own `version_files`
  carries those same bumped bytes, so the post-check integrity pass
  (`bumped_files_untouched`) reads back what is actually on disk rather
  than refusing a mismatch.

With all three met, the repointed scenario plants no replaceable tip (there
is nothing to replace; this is a first attempt), drives a zero-edit stop,
and asserts the *opposite* of the retired scenario: no `HookVerdict::Refuse`,
and the branch tip has moved — `fixture::head(&dir) != HEAD before the
stop` — since a genuine commit follows rather than a refusal restoring
anything. The later part of its body — the staged-versus-editing-set
distinction under a real edit, which asserts nothing about the refusal or
the tip and cites no claim of its own beyond what the function's own
citation already covers — is untouched: it is scaffolding for a fact
`changed_within` computes regardless of phase, not a second witness this
repoint disturbs. This is this section's own Phase 5 plan for
`APhaseSevenStopAsksNothingOfTheEditingSet` (Decisions: "Whether the
nothing-to-commit test still asks about Phase 7's editing set," below,
names the claim) — not a second, freshly-authored scenario alongside it.
**This paragraph's own first draft said it is red against this section's
own Phase 3 answer for `nothing_to_commit`'s Phase 7 arm, a `todo!()`
narrowed to `Ok(())` only once Phase 6 runs — a sentence the governing
Decisions row below supersedes, not a second reading of this paragraph's
own reasoning.** "How `nothing_to_commit`'s two arms are skeletoned,"
below, wires both arms real and final at Phase 3, with no `todo!()` on
either: five existing green validations already drive a Phase 7 stop
through the call before Phase 6 exists to answer it, so a stub on either
arm panics all five for a reason that is not theirs. This validator is
therefore green on arrival like its sibling, and Phase 5 for it is
committed by hand, with that row's own reasoning in its body, per
Deferred item 7 — never reddened by `check_red` at all. The Phase 3
worker that landed both arms whole (`2236a7e`) found this paragraph
already said otherwise and correctly left it uncorrected, outside a
phase agent's own seat to edit the LLD.

Repointing this validator away from `NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`
leaves that claim with one validator rather than two —
`nothing_changed_in_the_editing_set_is_a_refusal` (`mod.rs`) alone, its own
Phases-Two-through-Five scenario unchanged in citation and, since the
repointed one no longer carries it, the sole remaining witness of "the
refusal leaves the replaceable tip standing" for those phases (Decisions:
"How the replacement is made," below, says so).

**A reworked gate is a whole gate.** With the tip undone, the mutation step's
base is the newest gate commit *below* the replaced one — the base the rejected
attempt ran against — so check 12 sees everything the slice changed rather than
the difference between two attempts at one phase. It costs a second full
mutation run for every rejected gate, which is the price of the commit meaning
what it says; the base is still a gate commit and not the trunk, so the run
stays the proportionate one. The run itself is detached (below); the undo
puts `HEAD` back at exactly the commit the replaced attempt's own key
already named, not a new one, so `HEAD` is not what tells the two apart, on
a rework at any phase.

For Phases Two through Five, what does tell them apart is the fingerprint:
the nothing-to-commit test, asked before the undo, refuses a rework that
changed nothing in the editing set, so a rework that reaches the undo at all
has already changed a byte the fingerprint walks, and the fresh key computed
after the undo differs from the replaced attempt's on that field. The
replaced attempt's job or result therefore fails its key on the next poll
and is never mistaken for the rework's own.

**Phase 7 has no test to force that byte, so it is not the key that tells a
reworked gate from the one it replaces — it is the result being spent.**
A zero-edit Phase 7 rework computes exactly the same key as the attempt it
is reworking: `HEAD` is identical, the base is identical, and the
fingerprint is identical when nothing changed, which "Phase 7 asks nothing
of the editing set" (above) is explicit is the ordinary case. What stops
`settle` from reading the replaced attempt's own `Done(Ok(()))` back and
committing over it without running anything is that the attempt which
already used that result to commit deletes it — `gate_job::consume`, called
by `gate_commit` itself with the key `detached_gate` computed right after
the undo, before `commit_now` ever moves `HEAD` again, the moment
`commit_now` returns that attempt's own commit (Shape, below) — so the
identical key finds nothing written on the next
stop that computes it, and `restart_or_running`'s existing dead-job path
starts a fresh job under it, unchanged from how it already handles a job
that died before finishing. The wall-clock cost of the second run is
unmoved either way, but it no longer happens inside a blocking stop call at
Phase 7 or at Phases Two through Five alike.

The version follows the same reading. The bump raises the patch level of the
manifest at `HEAD`, and after the undo `HEAD` is the commit before the release
— so a reworked Phase 7 writes the version the replaced commit carried, and a
rejection spends no version number. The subject the agent writes is therefore
the same across attempts, and the comparison of subject to bump is unchanged.

**What the replacement's trailers carry.** The trailers measure how the phase
was made, and a phase made twice was made by one agent or by two. A resumed
worker keeps its `agent_id`, and the tally is filed under that id, so its
counts already include the rejected attempt; the replacement's counts are that
tally alone, and adding the replaced commit's numbers would count every call
twice. A fresh worker — which is what the unattended workflow spawns for a
rework — starts a tally at zero, so the replacement's counts are the replaced
commit's added to this agent's. The discriminator is the replaced commit's own
`Lid-Rs-Agent` trailer: it names this agent, or it does not.

`Lid-Rs-Agent` then names every agent whose work the commit carries, in the
order they worked and none of them twice, so a commit still names the record of
how it was made when that record has two halves. `Lid-Rs-Reworks` carries the
number of commits this one replaced — one more than the replaced commit's own
value, and zero on a first attempt — because the attempt count is the review
signal stacking made visible, and a replacement that dropped it would make a
phase that took four tries read exactly like one that took one.

```text
Lid-Rs-Phase: 4
Lid-Rs-Agent: a580cd3d769f4ec4e, b12f0c94ee3a71d60
Lid-Rs-Tools: 13 edits, 26 observations, 0 commands
Lid-Rs-Checks: 13 post-edit, 3 stop
Lid-Rs-Refusals: 0 policy, 0 stop
Lid-Rs-Reworks: 1
```

**What the undo does not touch.** It writes `.git` and nothing in the working
tree, so no path joins the staged set and what the hook writes is unchanged;
the agent still holds no git, and the one destructive git operation in the
design can remove only a commit the hook itself made, on this branch, for this
phase, with every byte of it kept in the index. The replaced commit's paths are
the same phase's paths in the same crates, so the staged set already covers
them — unless the phase's policy narrowed between the attempts, in which case
the stop is refused naming a path the phase may no longer write, which is the
current policy answering for the commit it is about to make.

**A refused stop puts the attempt back.** The undo runs before the check, so
any failure after it — the check, the integrity pass, a staging that refuses —
would otherwise leave the branch one commit shorter than it was, with the
rejected attempt's subject, body and trailers surviving only in the reflog, and
the next stop, finding no replaceable tip, would stack after all. So any
refusal that follows an undo re-commits the attempt before it returns —
**from the replaced commit's own tree object**, not from the index:
`git commit-tree <hash>^{tree} -p <hash>^ -F <message>`, the message being the
subject and body the `Tip` already holds, then `git update-ref HEAD <new>`.

Building the commit from the stored tree is what makes it exact rather than
approximate. A commit of the *index* would be exact only while nothing had
staged, and something can: `stage_and_commit` runs `git add` before it commits,
so a failure between the two leaves this round's edits in the index, and a
restore reading it would fold them into the attempt and call the result the
attempt. Naming `<hash>^{tree}` asks for the bytes the replaced commit
recorded, whatever the index holds, and `commit-tree` with `update-ref` writes
no index and no working-tree file at all. The result is the same tree, the same
message, the same trailers, a new hash — so the restored commit is not a new
commit of the phase's work: it *is* the attempt that was already there, which
is why "a commit is what a passing check produces" stays true through the
restore. What the branch loses is one hash; what it keeps is the fact that this
phase has been attempted, and how.

This round's edits stay where they were, in the working tree and wherever the
failure left the index. The next stop sees them, passes the nothing-to-commit
test, and runs the check again — and if it too fails, its undo leaves the same
tree to restore, because the tree it undoes is the tree this one restored.
Nothing here bounds a re-stopping agent; the bound is the eight-refusal cap
Claude Code already enforces, after which the phase is uncommitted, the tree
dirty, and the run reported as stopped. A restore that fails is the refusal's
own failure and is reported as one — a stop that cannot put the attempt back
must say so rather than return a refusal that quietly shortened the branch.

Both halves take the record and answer to it: `undo_tip` and `restore_tip` are
each handed the `Option<&Replaced>` and do nothing when it is none, which is
where the "was anything replaced" decision lives for them, as it does for the
three tally leaves. So the stop's chain reads the same whether a phase is on
its first attempt or its fourth, and `gate_commit` holds no branch on
*that* — whether anything was replaced: it undoes, calls `after_undo` for
everything the undo makes safe to ask, and hands that call's `Err` to
`restore_tip` on the way out. (At Phase 7 it holds one branch of a
different kind, over the poll rather than over replacement — The gate runs
detached, below.)

The check runs as `phase-check <n>` in a fresh process of the same binary,
its output captured whole: the hook's own stdout is its channel to Claude
Code, and the gate's engines write to theirs. A failed check is a refusal —
Claude Code's `{"decision": "block", "reason": …}` on stdout, which keeps the agent running with the reason as
its next turn. The reason is three parts, in order: the failing step's
output verbatim; the skill's correct response for the check that fired,
quoted from the synced `references/gates.md` row (a clippy lint maps to
its check — `cognitive_complexity` 7, `fn_params_excessive_bools` 8,
`too_many_lines` 9, `wildcard_enum_match_arm` 6, `missing_docs` 3; a red-run
failure to the Phase 5 rule; a survivor to check 12); and what this phase's
policy permits (fix within the allowed paths, or end with a `stop` block).
For check 7 in Phase 6 that spells out that the fix is a claim in an LLD
this phase cannot edit. Claude Code ends the agent after eight consecutive
refusals; the phase is then uncommitted, the tree dirty, and the workflow
reports it as stopped — the next worker's precondition refuses a dirty
tree rather than building on it.

Before the check, the stop hook verifies that the synced artifacts match
the dependency's (`sync::check`). After it, it verifies integrity whole:
the synced artifacts still match, nothing outside the staged set has
changed (`git status` filtered by the policy), and at Phase 7 the two root
files the bump wrote still equal what it wrote. Any of these failing is a
refusal that names what moved and commits nothing — the check executed the
agent's code, and that code may have written what the agent could not
(Security posture, below). The staged-set and bumped-files halves are
asked only after the check because before it nothing but the pre-tool
policy and the bump itself has touched the tree.

The stop hook is the only place a phase commit is made. The agent has no
git; `--no-verify` has nothing to bypass.

**Phase 7 releases, so Phase 7 bumps the version.** A `phase 7:` commit is
where a slice becomes a release candidate: it is the commit `cargo package`
turns into tarballs, and packaging a version a registry already holds is a
publish that cannot happen. The stop hook for Phase 7 therefore raises the
workspace version before it runs the check. It reads the workspace root
`Cargo.toml` **as committed at `HEAD`**, raises the patch level of the
`version` under `[workspace.package]` by one, writes the result to the
working tree, and brings `Cargo.lock` back into agreement with `cargo update
--workspace --offline` — the workspace's own members and nothing else.
`generate-lockfile` would re-resolve the whole graph, so a third-party entry
could move under a bump that changed no requirement, and in a clone whose
registry cache is cold it has nothing to resolve from. `--workspace` names
only the members, and `--offline` is then a statement that it needs no index:
verified 2026-09-12 by bumping this workspace and diffing the lock, whose
every changed line was one of the six members' `version`.

Reading the committed manifest rather than the working one is what makes the
bump idempotent. A refused stop leaves the bumped pair in the tree and keeps
the agent running; the next stop of the same phase reads the same `HEAD` and
computes the same version, so eight refusals raise the version once, not
eight times. That is observable: a validation bumps a scratch repository
twice without committing between and asserts the manifest holds the same
version both times, which a bump reading the working tree fails. No other
phase bumps anything: Phases 2 to 5 commit no release.

**One line, patched, with no TOML parser.** The manifest text is scanned for
the `[workspace.package]` header and, after it, the first line beginning
`version = "`; the quoted value must be three dot-separated numbers, and that
line alone is rewritten with the last of them raised by one. **The scan ends
at the next line beginning `[`** — the header that ends the table — so a
`version` line belonging to `[workspace.dependencies]` or to any later table
is never the one patched, and a `[workspace.package]` table that holds no
`version` line is a failure rather than a patch applied somewhere else.
Anything else —
no such header, no such line, a value that is not three numbers — is a
failure naming what it looked for, never a guess. The `cargo-lid-rs` slice
rejected a TOML dependency for reading this workspace's metadata ("JSON /
metadata parsing"), and one line of one file is not the evidence that would
overturn it. Nothing else in the workspace needs editing: member manifests
take `version.workspace = true`, and the `[workspace.dependencies]` path
entries state a caret requirement that a patch bump still satisfies —
verified 2026-09-12 by bumping the workspace and resolving it.

**Every cargo step is `--locked`.** Each of the gate's six cargo steps —
`check`, `clippy`, `doc`, `test --doc`, `test --lib`, `package` — passes
`--locked`, so the gate proves the workspace builds from the lock file the
commit carries rather than from one cargo silently rewrote while proving it.
A step that would have to update the lock fails instead, naming it (verified
2026-09-12: cargo refuses with "cannot update the lock file … because
--locked was passed"). The bump's own `cargo update --workspace --offline` is
the one gate-side cargo call the stop hook makes without the flag, and the
reason there is one: writing the lock is its purpose. Phase 5's red run is outside the rule
rather than an exception to it — its per-validation `cargo test` and the
registry dump it reads are not gate steps and their arguments are not
`args_of`'s — and the paragraph on the check's `--locked` says why nothing is
lost by that.

`--locked` does not make `package` offline, and the version it packages is one
no registry holds, so the two facts meet at the step this slice already
rewrote. Verified 2026-09-12 at a bumped, unreleased version: `cargo package
-p lid-rs-shape --locked --allow-dirty` fails — "failed to select a version
for the requirement `lid-rs = \"^0.3.0\"`", the sibling being unpublished —
while the one invocation naming every publishing member succeeds, because it
resolves the siblings against each other. `--locked` changes neither outcome;
it only adds the promise that the lock the commit carries is the lock the
tarballs were built from. The per-member form was already refused above, and
the bump is what makes refusing it load-bearing rather than incidental.

**The subject carries the version the bump will write.** A Phase 7 commit's
subject is `phase 7: <version>: <what and why>`, and `<version>` is the
version the bump will write — the one the tarballs will carry, not the one
the branch started from. The agent can compute it: the manifest is readable
and the rule is one patch level. The hook holds them to that version without
running the bump to get it — `bump_patch_version(&manifest_at_head(project)?)`
is a pure read of the manifest committed at `HEAD` — and compares them
**before the poll and so before the bump**, on every Phase 7 stop alike,
whether that stop is the one that starts the job or the tenth that finds it
still running: a subject naming the wrong version is refused in a second
rather than after a full gate, and refuses naming both versions — the same
shape as its refusal of a subject whose tag is not this agent's phase, and a
separate rule from it.

**What the hook wrote, the hook stages.** The bump writes two workspace-root
files, `Cargo.toml` and `Cargo.lock`, that no phase's path policy admits.
At Phase 7 and at no other phase those two paths join the **staged set** —
what the stop stages and what the integrity check filters against — which is
otherwise the phase's allowed paths of both seats. They do not join the
**editing set**: an `Edit` or `Write` naming either is refused in Phase 7
exactly as in every other phase, and the refusal that tells the agent what it
may do instead quotes the allowed paths, never the staged ones. The two sets
part company here because the writer does: the agent may not touch the
manifest, and the hook that did is not the agent.

**A bump is not a phase, and Phase 7 is not asked about one.** The bump
dirties two files every time, so "nothing staged" would never be true at
Phase 7 if it were asked of the staged set — which is why staging was never
the question (What the hook wrote, the hook stages, above). Asking it of the
**editing** set instead does not rescue it either: the editing set — the
phase's allowed paths, what the agent could have written — never admits
those two files, on a fresh tree or a bumped one alike, so a bare version
bump is never what an editing-set test can see, whatever phase asks it. At
every phase but Seven that is fine, because those phases have no bump to
account for and an empty editing set there really does mean nothing
happened. At Phase 7 it is not fine, which is why this section gives its arm of that
test nothing to refuse over (Phase 7 asks nothing of the editing set,
above): the same call runs before the bump, but Phase 7's answer does not
depend on it, and no later poll asks the editing set anything either. A
pending job's bumped, uncommitted tree (What a pending ending leaves
behind, above) stays steady for as long as it keeps running, and no later
poll needs reconciling with it, because no later poll at Phase 7 reads the
editing set at all.

**The principle changes, not merely the question asked of it.** Before this
section, "a bare version bump is never a commit" held regardless of which
set answered for it — the editing set only ever *proves* that reading, the
staged set only ever *contradicts* it, and the design chose editing because
proving is what a refusal needs. After this section that sentence is false
at Phase 7 by design: nothing forbids a `phase 7:` commit whose staged set
is `Cargo.toml` and `Cargo.lock` alone, and that is correct rather than a
gap, because the gate — not the diff — is what decided whether this commit
may exist, and it ran and passed to produce this one. A bare bump is still
never a commit at every other phase, since none of them has a gate standing
behind an empty diff the way Phase 7's poll does.

**The two root files are checked, not exempted.** Admitting them to the staged
set would otherwise make them the one place a Phase 5 or Phase 7 test could
write undetected — and `Cargo.toml` is the file the whole path policy exists
to keep out of the agent's reach. So the integrity check that runs *after* the
check does not merely skip them: it requires each to equal, byte for byte,
what the bump itself wrote, and refuses naming the file when either differs.
Every other path outside the staged set is refused for having changed at all;
these two are refused for having changed *since the bump*. The staged-set
check therefore does not name the root files at Phase 7 — its validation
asserts that a rewritten `Cargo.toml` is *not* what it names there, and is
at Phase 3 — while the bumped-files check's validation rewrites the file
after the bump and asserts the refusal names it.

### The gate runs detached

**The rule is not "fit inside a limit."** Two execution substrates that host
a phase agent's stop refuse, independently of each other, to hold a call
open for the length of a slow step. Claude Code ends a subagent that makes
no stream progress for 600 seconds; measured on this workspace, three
consecutive Phase 7 workers died inside the stop hook, one of them
instructed to make no edits, read nothing, and run nothing — which rules
out the worker and leaves the call. Canopy v3, the project's other client
(`cargo-lid-rs/src/headless_canopy_agent/lld.md`), mints the credential
that authorises a tool call's *completion* before the call runs, with a
hardcoded ten-minute lifetime, no renewal, and no way to re-claim it: a
second claim before completion returns "again" with no credential, and the
reference client discards the result silently. Two substrates landing
within two minutes of each other, built by different teams for different
reasons, is evidence about what an execution substrate will hold open for
one tool call — not about one vendor's number. The rule this section states
is the general one: **the gate must not require any caller to hold a call
open for the gate's length**, under any host.

**The whole gate runs detached, not one step of it — measured once, here.**
`phase-check 7` end to end is 1087 seconds (measured 2026-09-13): check 12
— `Step::Mutants` — is 854 of it, across 250 mutants in 33 groups; the
other seven steps together with this workspace's own `gate_extra` book
build are about 233. That smaller figure already fits the 600-second
ceiling on its own, which is enough to detach check 12 alone,
leaving the other seven steps and `gate_extra` inline inside the stop's own
call. That split is unsound, for a reason no wider ceiling and no smarter
wait fixes: splitting the gate needs two mechanisms — one for the steps that
keep running inline and one for the step that does not — and a rule for
telling which is which, while the machinery that makes a poll answer
instantly (the key, the record, the fingerprint, below) has to exist
regardless of how many steps it covers. One job that runs the *whole* plan
`phase-check 7` builds — every step, in the order `plan` already returns,
`gate_extra` included — needs that machinery exactly once. README §4.5's
list still names what runs and in what order; only how the caller learns
whether the run has finished does.

**This is the consequence the narrowed base already paid, made visible.**
The "Check 12's diff base under the gate" decision narrows the mutation
step's base from the trunk to the newest gate commit, and states the
600-second limit as half its reason: measured 2026-09-11, `main` as the
base offered 1,390 mutants and about seventeen minutes; the newest gate
commit offered six. Measured again above, the same narrowed base has grown
to the figures this section opens with — still the phase's own diff, still
not the trunk, and already past what a blocking call can survive. A base
chosen to fit a runner's timeout is a base the methodology checks less
because of the runner, not because of what the phase changed, and a
narrowed base that keeps growing toward the ceiling it was narrowed to fit
will not stay narrow on its own. Detaching the gate is what makes the
base's width a question with an honest answer again: nothing here widens it
back toward the trunk, and whether to is a decision this section does not
make.

**Two cascades, not one.** This section reaches outside its own slice's
files in two places. The first is `mutants.rs`'s own scratch-path
parameters, below. The second is lighter: `cargo lid-rs gate-status` (Who
checks back, and how, below) needs an arm in `dispatch` and a line in
`USAGE`, both in `cargo-lid-rs/src/lib.rs` — the crate-root slice's own
code, even though `src/lib.rs` is already in *this* slice's own Phases 3
and 4 allowed set for an ordinary `pub mod` declaration. It costs no
claim, the same way `Project::setting_node` costs none: a dispatch arm
recognising one more subcommand name has no wrong answer
distinct from what `UnknownSubcommandsFailWithUsage` already refuses,
exactly as none of `canopy`, `coach`, or any other existing arm carries a
claim of its own. What `gate_job::status` answers once dispatched there is
this document's claim, not the arm's.

**The one piece this cascades into another slice's document.**
`mutants::run_at(project, args, diff_path, output_root)` (`src/mutants.rs`,
the crate-root slice's own — `cargo-lid-rs/src/lld.md`) is the door that
takes the diff file path and the output root as parameters rather than
resolving them itself, so a stale job's cleanup cannot delete a fresh
job's still-being-written output (The scratch space, and the result it
reads, below, gives the full account). `mutants::run(args)` stays the
argument-parsing door its two existing callers use, resolving that pair
itself through `mutants::default_paths`; `run_at` is what a caller already
holding a `Project` and two distinct paths of its own — this document's
own detached job — calls directly. What that door must produce is this
document's to say; the door itself, and its claim, belong to that slice's
own document, not this one's.

**The shape.** `after_undo`'s Phase 7 arm no longer calls `checked` (which
spawns `phase-check <n> --slice <slice>` and blocks on it) — every other
phase's arm still does, unchanged. What replaces it is `gate_job::poll(project,
phase, slice, crates)` — work, not decision, composed of small leaves that
each do one thing: `gate_job::key` (the fresh key, below), `read_record`
(one file read), and `act`, the one leaf that actually dispatches — the
three-way decision over what those two answer. `act` in turn hands the
matching- and foreign-key cases to `settle`/`restart_or_running` and
`contest` respectively (deciding, for a record under this key, whether a
result is already written and, if not, whether the pid is still alive; and
the same for a record under a foreign key), and to `start` for the no-record
case (spawn the whole plan as a detached child, then hand `running_record`'s
answer to `write_record`) — no leaf writes a finished outcome back into the *running*
record, since that record only ever names a job as running; a leaf's own
`Err` is reserved for the leaf's own failure, never for "still running."
`GatePoll` is the whole of what a call that does not fail can mean:
`Started`, `Running`, or `Done(Result<(), String>)` — three variants
answering three of `act`'s four branches, the fourth being the `Err` a
live, *differently keyed* job returns outright (below) rather than
anything `GatePoll` names, since that case is not this key's job to report
on — four branches, not a two-versus-five mismatch.
`gate_job::poll` runs only inside the process the stop hook itself is; a
bare `phase-check 7` — what a human or CI runs — never calls it, and
`Step::Mutants` there still calls `mutants::run` directly with its
ordinary fixed paths and blocks, exactly as today.

**Where the third ending is decided, and where it is not.** `after_undo`
gains no third return: its answer stays the two it always had, the staged
set or a failure, because the call that can produce `Started` or `Running`
never happens inside it. `gate_commit` asks the poll itself, once the tip
is undone and before `after_undo` is ever called for Phase 7: a `Done`
answer — pass or fail — goes on to `after_undo` exactly as `checked`
succeeding or failing always did, so the staging, the integrity pass, and
a failure's restore are unchanged code paths reached by a new door. A
`Started` or `Running` answer never reaches `after_undo` at all: `gate_commit`
restores the tip — exactly as it does for a refusal (A pending gate is not
a refusal, below) — and returns the third ending directly, in a small enum
of its own, `GateCommit::{Committed(String), Pending(gate_job::JobKey)}`.
The gate's result is therefore read once and never re-run: because
`after_undo` calls `checked` for no phase but the five that always did,
a `Done(Ok(()))` poll cannot be followed by a second, synchronous run of
the check — there is no code path left that would make one. `checked`
records `Event::StopCheck`, and it is `checked` alone that does: at Phase
7, `gate_commit` tallies the same event itself, once, at the stop that
reads a settled `Done` — never at a `Started` or `Running` poll. So
`Lid-Rs-Checks`' stop count still names how many times a phase's check ran
to a finished verdict, at every phase, and not how many times a worker or
an orchestrating session polled for one.

**Why the poll moves ahead of the bump, and why that is still the same
key.** Asking the poll ahead of `after_undo` is what keeps the bump to
once per job: `gate_job::start`, which raises the workspace version and
runs `cargo update --workspace --offline`, is reached only from the
poll's own no-record branch, so on every stop while a job is `Running`,
`act` never reaches `start` at all — nothing re-bumps and nothing
re-runs `cargo update` alongside a detached child that may itself be
mid-`cargo check` or mid-`cargo package` on the same tree. The bump
happens exactly once, inside `gate_job::start`, immediately before the
child is spawned —
which is also what lets the child test the *bumped* tree, the whole reason
Phase 7 bumps before it gates. Moving the bump earlier does not move the
key: `gate_job::key`'s fingerprint is `policy::workspace_paths`'s answer —
the phase's editing set — and the bump writes the workspace root's
`Cargo.toml` and `Cargo.lock`, which no phase's editing set ever admits
(The two root files are checked, not exempted, above). A key computed
before the bump and one computed after it are therefore the same key, so
asking the poll first costs nothing a later ask would have answered
differently. The subject-version check does not wait on the bump to stay
this cheap either: `bump_patch_version(&manifest_at_head(project)?)` is a
pure read of the committed manifest, so `gate_commit` can check the
subject against it — and refuse in a second, exactly as today — on every
Phase 7 stop, whether that stop is the one that starts the job or the
tenth that finds it still running. And once the poll finally answers
`Done`, `bumped_files_untouched` is asked against the bytes `gate_job::running_record`
read back once the bump has run — not recomputed. `Cargo.toml`'s new
line is a pure function of `HEAD` and could be recomputed; `Cargo.lock`'s
is not: nothing short of running `cargo update` again — a write, not a
check — derives what it must contain, and comparing the working tree's
lock to itself proves nothing. So once `start` has bumped and spawned the
child, it asks `running_record` for both files' bytes — untouched since
the bump, since nothing between the two touches either — packaged with
`key` and `pid` into the record `write_record` then writes, and the stop
that later reads `Done` reads them back from there rather than asking any
question of `HEAD` a second time.

**What a pending ending leaves behind, and why that is safe.** Moving the
bump into `gate_job::start` means every ending this section adds has
already written it by the time that ending is returned: `Started` bumps
before it answers, and `Running` — and a later `Started` under the same
key — finds the bump already there, since nothing between one poll and
the next touches those two files again. A pending ending is no longer the
rare case; it is the ordinary shape of a Phase 7 stop for as long as the
job it started keeps running, so a bumped, uncommitted working tree is
now steady state and not a symptom. Measured here, 2026-09-13: three
Phase 7 workers were killed inside the stop hook in one day, each leaving
its own bump behind; one of those leftover bumps sat at a version `main`
had already published, and a naive retry from it would have packaged that
same version a second time — recovery needed `git checkout --
Cargo.toml Cargo.lock` before anything else could proceed. Under the
design this section replaces, a leftover bump was diagnostic: finding one
meant a worker had died mid-gate. Under this one it means nothing has
failed yet: a bumped, uncommitted tree left by a job still running and one
left by a worker that died gathering the gate look identical from the
tree alone, and only the record — never the working tree — says which.

Two of the three facts this document already holds do close part of this.
`bump_workspace_version` reads `manifest_at_head`, never the working tree
it writes to, so a leftover bump and the bump a fresh job would write from
the same `HEAD` are byte-identical — which is why `bumped_files_untouched`
holds the tree to the bytes `gate_job::running_record` read back, not to
bytes recomputed later (Why the poll moves ahead of the bump, above): there is
nothing for a stale bump to *disagree* with while `HEAD` has not moved.
And the fingerprint never sees the bump at all (below), so a
leftover bump can neither invalidate a key nor be caught by one.

**The collision itself is not closed, and saying it is was backwards.**
The published-version collision measured here happened because `HEAD` had
**not** moved, not because it had. `bump_workspace_version` reads the
manifest at `HEAD` and raises its patch level by one; as long as `HEAD`
sits still — which is exactly the state a repeatedly-restarted leftover
bump produces — every fresh `start` recomputes the identical version.
When `main` has, meanwhile, published exactly that number (another
slice's `phase 7:` landed one patch ahead of what this branch's `HEAD`
still names), the recomputed bump collides with it every time, not once.
The key's inclusion of `HEAD` (The key, and what it must include, below)
decides whether to trust an *old record* — it discards a stale job or
result the moment `HEAD` changes — but it says nothing about the *version*
a correctly, freshly keyed job goes on to compute: a start under a brand
new key, on a `HEAD` that has not moved, recomputes the same colliding
number as cleanly as a stale one did. What actually resolved the measured
incident, 2026-09-13, was a human merging `main` into the branch — the one
operation that moves `HEAD` past the version `main` had already taken, so
`manifest_at_head` reads a higher base and the next bump no longer
collides. This is a residue this section does not close: its resolution
is merging `main` (or otherwise moving `HEAD`) before the gate is spent
again, not a mechanism this design supplies.

**A second residue this section does not close: noticing.** Nothing in this design watches a
checkout for a bump left by a job nobody polls again — a worktree
abandoned outright, or one whose `gate-status` nobody runs again after
its worker dies — and `gate_job::alive`'s own fallibility cuts both ways:
a pid can go on answering alive long after the process it named is gone,
if the number is reused or inherited by an unrelated one, so "abandoned
permanently" is a state this design can reach, not only one it could in
principle. Nothing here clears a bump on that path; it is left to
whoever next runs `git status` on the checkout, or to the orchestrating
session's own judgment about a worktree it has stopped polling, exactly
as a human already discards one by hand today. Saying so plainly is the
honest answer; a sweeper this section does not otherwise need would be a
mechanism with no claim to attach it to. And the bump is invisible to the
key in both directions regardless of who notices it: `gate_job::fingerprint`
walks only `policy::workspace_paths`'s answer, which no phase's editing
set ever admits the workspace root's `Cargo.toml` or `Cargo.lock` into
(The two root files are checked, not exempted, above), so a bump can
neither invalidate a key it plays no part in nor be caught by one that
was never asked to cover it.

No branch turns on any of this: the bump's idempotence, the key's
inclusion of `HEAD`, and the fingerprint's exclusion of the root manifest
are each already a fact this document's existing claims establish, and
this passage draws the conclusion rather than adding a new one. It costs
no claim of its own.

**A read-only door onto the same state.** Nothing above lets an
orchestrating session learn any of this except by starting a job — poll's
`act` always spawns one when it finds none, and refuses outright over a
live job under a different key. A caller that only wants to know, never to
start and never to be refused, needs its own door: `gate_job::status`.
It shares `act`'s top-level, three-way classification of what `read_record`
and the fresh key say — no record, a matching key, a foreign key — but the
classification is factored out of the starting rather than threaded
through it: `matching_status` and `foreign_status` make the same
finished/alive reads `settle`/`restart_or_running` and `contest` already
make, and answer `GateStatus` instead of spawning anything. A situation
`poll` would answer `Started` for instead answers `NoJob`; a situation
`poll` would refuse outright — a live job under a different key — answers
`Foreign(other key)` instead of failing, because there genuinely is
something to wait for, even though it is not this key's own job. `cargo
lid-rs gate-status` puts that on the command line (Who checks back, and
how, below); it is the deterministic read surface this section needs so
that "the orchestrator sees a Phase 7 that ended pending" is answered by a
file, not by an agent's word about one.

**The detached child's own command line.** Building it is a leaf of its
own, not work folded into `start`: `gate_job::child_command(phase, slice,
key)` appends `phase-check <n> --slice <slice> --job-key <key's hash>` —
`n` `policy::number_of(phase)`'s answer — to whatever `self_command()`
already carries, and hands back the whole `Command`, built and not run.
Which program runs a subcommand in a fresh process, and what (if
anything) already precedes these six arguments on its line, is
`self_command()`'s own decision, made elsewhere: an installed binary and
a checkout answer it differently without either changing which job this
child is being asked to run, and `child_command` leaves that choice
unexamined. `start` composes five moves, not three: bump, ask
`child_command` for the line, spawn what it returns unwaited, ask
`running_record` for the record that key and that child's pid make, and
hand it to `write_record`. The line is the part of a detached child a
caller can be held to — a fact about a string, true or false with nothing
running — where spawning it, and leaving it running, are facts about a
process, a different kind of question this leaf does not ask and `start`
alone answers.

**The record is a value too, built where nothing runs.** The line was
split out of `start` because which command a child runs is a fact about a
string, answerable without starting a process; the record's contents are
the same kind of fact about a value, and the split is the same one.
`gate_job::running_record(project, key: &JobKey, pid: u32) ->
Result<JobRecord, String>` builds the `Running` record from exactly what
it is given — the key and the pid unchanged, and
`integrity::contents_of(project, &policy::hook_written_paths(Phase::Seven))`'s
answer for `Cargo.toml` and `Cargo.lock`, in that call's own order, as
`version_files` — and asserts nothing about a child, because it starts
none. `gate_job::write_record(project, slice, record: &JobRecord) ->
Result<(), String>` is the other half: one file write, of the record it is
handed, to `record_path(project, slice)?` — a caller's record, not one it
builds itself, so a fixture can hand it any record, `running_record`'s
included, exactly as a fixture already hands `act` a `JobRecord` it never
ran a job to produce. `start` composes both in turn, once the child is
spawned: it asks `running_record` for the record this key and this
child's pid make, and hands it to `write_record` before returning.

Splitting the record out is what makes it assertable on its own terms, the
same reason splitting the line out was: a value built from a key, a pid,
and two files' bytes is checkable by handing `running_record` a project
whose `Cargo.toml` and `Cargo.lock` are known and asking what comes back,
with nothing spawned — where the only claim naming what the record
carries could otherwise be reached solely by driving `start` through a
real spawn, which no fixture in this module does (A residue the split
does not close, above). It also gives the poll's own paths something to
be exercised against: `settle`, `contest`, and their status siblings are
already handed a `JobRecord` a fixture built by hand rather than one a job
produced, and `running_record` is the door that shows such a fixture is
not invented out of nothing — it is the same value the real leaf would
answer.

Two of this document's own claims are reworded for it, a third correction
runs alongside them, and a fourth claim's citation moves with no word of
its own changed.
`TheRunningRecordCarriesTheBytesTheBumpWrote` names `start` as the one
that captures the bytes "at the moment it bumps them" — a sentence that
is only true of a leaf that bumps and captures in the same breath, and
`start` no longer does: the bump and the capture are two different
leaves' work, asked at two different moments. Renamed to
`TheRunningRecordCarriesTheKeyThePidAndTheBumpsBytesInReadOrder`, the
retired name kept beside it as a `#[deprecated]` alias, by the rule this
document already states for a reworded claim, its subject is
`running_record`, asked for the record after the spawn and answering from
nothing but what it is given. A validation of it needs no spawn: a
fixture calls `running_record` directly, with a key, a pid, and a project
whose two files are known, and reads back what it answers.

`AJobBeginsWithOneBumpAnUnwaitedChildAndTheRunningRecord` keeps its name
and most of its sentence: `start` still bumps once, still spawns unwaited,
and a record still gets written before it returns, composed now through
`running_record` and `write_record` rather than inline. What the sentence
drops is "naming the key, the child's pid and the captured bytes" — a
clause no validation of `start` could ever reach, since reaching it needs
a completed spawn, and the claim above now carries exactly that content
where a fixture can reach it directly. Dropping a clause nothing here
could prove, in favour of a claim that can, is a correction and not a
rename (A reworded claim under the policy, Decisions) — the sentence that
remains was already true and stays true, narrower only because the wider
clause moved to where it is provable.

`PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead` is corrected
the same way, and its citation settles here rather than on the writes
this section retires. Its sentence names `bump_workspace_version` as
running "for a Phase 7 stop before the check" — a clause about *when*
the bump runs relative to a stop, provable only by driving a real stop
through to a real spawn, the same residue this section already leaves
open for `start` itself (A residue the split does not close: that the
child ran, and that nothing waits for it, below). The clause is
dropped. What remains — one patch level above the workspace `version`
the root manifest holds as committed at `HEAD`, read from `HEAD` and
never from the working tree, so a second bump before any commit writes
the same version again — was already true of `bump_workspace_version`
alone, and stays true with the stop context gone: a fixture calls it
directly, with no stop and no spawn, exactly as its own reordered
validation already does (Shared leaves on a Phase 8 edit, Decisions).
Dropping a clause nothing here could prove, in favour of the sentence
that can, is a correction and not a rename, by the same test the claim
above was judged against. Its citation belongs to
`bump_workspace_version` itself, reached on the live path only through
`gate_job::start`, immediately before the child is spawned.

`APhaseSevenSubjectMustCarryTheBumpedVersion` is renamed, not merely
recited: its sentence ends "after the bump and before the check runs,"
an order the code reverses rather than narrows, so the test this
document applies to a stale sentence gives a rename and not a
correction (Where the subject-version check runs, relative to the
bump, Decisions). Renamed to
`APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll`,
the retired name kept beside it as a `#[deprecated]` alias, reading:
"When the version `subject_version` reads from a Phase 7 `commit`
block's subject is not the one `version_the_bump_will_write` computes
from the manifest at `HEAD` — without running the bump — the stop
shall be refused naming both versions, before the poll and so before
any job begins." Its subject is `subject_version_matches`, and beneath
it `version_the_bump_will_write` — the pure read of the manifest at
`HEAD` that `gate_commit` runs ahead of the poll (Why the poll moves
ahead of the bump, above), on every Phase 7 stop alike, whether that
stop is the one that starts the job or the tenth that finds it still
running.
Both leaves already exist and are already validated against this
order — neither is work this section's Phase 3 skeleton answers
wrongly — so the rename carries no reddening case of its own. Its two
validators are renamed with it, unchanged in body:
`a_phase_seven_subject_must_carry_the_bumped_version_before_the_check`
and `a_phase_seven_subject_must_carry_the_bumped_version` each cite
this claim and nothing else, and check 14 holds a test to being named
for a claim it cites — a naming rule, which is exactly why the name
must move once the citation does, not a reason it can stay behind.
Marking the claim `#[lid(free)]` to spare the rename is the wrong
instrument: `free` exempts a claim from the controlled-language check
along with check 14, so reaching for it here would buy two untouched
test names by quietly dropping a real check on the sentence. Renamed,
both still assert a mismatch refused with no gate spent on either
version and nothing committed, which is exactly the order the
corrected sentence now states.

`phase::run` gains an optional `--job-key <hash>` beside `<n>` and
`--slice`: absent, it calls `check` and blocks exactly as it always has —
the human fallback, below, and every call `checked` still makes for
Phases 1–5; present, it calls
`gate_job::run_job` instead. The flag carries a hash, not a key: a `JobKey`
is not a value a command line can round-trip, since nothing reconstructs
one from the one-way digest `--job-key` names. `run_job` does not try to.
It takes exactly what a bare `phase-check <n> --slice <slice>` already
gives it — `project`, `phase`, `slice` — resolves `crates` the same way
any other invocation resolves them (`SliceCrates::resolve`), and calls
`gate_job::key(project, phase, slice, &crates)` itself: the same door
`gate_job::start` called to compute the key it is spawning this child
under. Hashing that fresh key and checking it against the hash
`--job-key` carried is not a narrower stand-in for a wider flag that would
have passed the key's fields directly — it is a check, not a transport.
A matching hash is the proof that the child is about to gate the same
tree the parent keyed when it spawned it; a flag wide enough to carry
`checkout`, `head`, `base`, `slice`, and `fingerprint` verbatim would still
have to be *trusted*, and trusting a value handed across a process
boundary is exactly what a confused-deputy design refuses everywhere else
in this document. Recomputing costs the child three arguments it already
holds and nothing else.

A mismatch is a real condition, not a corner nothing reaches: between
`gate_job::start` computing the key and this call recomputing it, an edit
can land in the fingerprint's own walk — the same window "what stops a
worker from starting the job, editing, and stopping" (The key, and what
it must include, above) already reasons about, reached here from the
other side of the process boundary instead of the same one. A child that
ran the plan anyway would be gating a tree nobody asked it to gate. So a
mismatch runs no step of `plan` and writes to no result path at all:
not the path the given hash would derive, because `run_job` never held
the `JobKey` that hash names and writing there would be filing a result
under a key it did not compute — the one thing recomputing exists to
rule out; and not the path its own fresh key would derive, because
nothing polls a key this call was never asked to run under. The running
record `gate_job::start` wrote still names the original key and this
child's own pid, and once the child exits having written nothing, that
pid answers dead: the next poll's `settle` finds no outcome at the
recorded key, `restart_or_running` finds the pid gone, and starts a fresh
job under whatever key the tree computes then. That is the ordinary
died-before-finishing recovery every other crash already gets, not a
second mechanism built to answer a question the first one already
answers — a mismatch costs nothing more than looking, from the outside,
like a job that never got the chance to run.

On a match, every step but `Step::Mutants` is still delegated straight to
`run_step`, unchanged, and `Step::Mutants` alone is still diverted to
call `mutants::run_at` with `gate_job::prepared_paths(project, key)?`'s
paths in place of the fixed defaults — `execute_with` already takes a runner as a
closure, so `run_job` supplies its own rather than widening `run_step`'s
own dispatch with a branch nothing claims — then writes its one outcome —
`Done(Ok(()))` or `Done(Err(output))` — to
`gate_job::result_path(project, key)?` before exiting. `gate_job::start`
is what sets `--job-key`; a human or CI never does, so bare use of every
existing flag is untouched by this section.

**A residue the split does not close: that the child ran, and that
nothing waits for it.** `child_command`'s answer is a fact about a string
— a program and an argument list — true or false with nothing running,
and a fact about a string is exactly what the split bought: nothing here
needs to spawn a process just to ask it. That `start` spawns the command
that leaf returned, and leaves it unwaited rather than blocked on, is
carried by `AJobBeginsWithOneBumpAnUnwaitedChildAndTheRunningRecord`
itself, not left outside it. What no validation in this crate reaches is
that clause alone: driving `start` far enough to observe a real spawn
needs a checkout whose bump succeeds, and the validation of that claim
drives `start` in a checkout whose bump fails instead, so the clause is
asserted and unobserved here, not unmade — an acknowledged gap, not a
denial that the claim makes it. What stands in its place is what already
stands for the rest of this section's reach beyond its claims (A passing
gate is not evidence the detached path ran, below): mutation testing over
the diff, check 12 among it, and a real `hook stop <n>` a phase agent
actually ends against a real checkout — the only thing that exercises the
detached path at all.

**BLOCKING, and latent since the whole plan was first detached: the
child's own stdout and stderr are never redirected.** `start` spawns
`child_command`'s line through a bare `Command::spawn()`
(`gate_job.rs:414`), and `self_command()` (`mod.rs:1271-1285`) sets no
`Stdio` on it either, so the child inherits whatever file descriptors the
hook process itself had for stdout and stderr at the moment it spawned —
descriptors belonging to a process that, being the *hook*, has already
finished and exited by the time anything the child prints reaches them.
This predates every change this document has made to the detached path:
it was true the day the whole plan was first detached, and `Step::Mutants`
already prints its own per-group findings inside that same child today,
un-redirected, without having yet forced the issue — small volumes
apparently fit through whatever the inherited descriptor tolerates. What
this change adds, `Step::Shape`, does not: `shape_report::report` prints
one line per finding across the whole workspace, on the order of 450 lines
(~45 KB) today, minutes after the hook that spawned this child has already
returned control and exited. Two failure modes follow from an inherited
descriptor with nothing reading the other end: if it is a pipe still open
but never drained, the writing `println!` blocks once the pipe's buffer
fills, and the child — detached, unwaited, with a poll that only checks
`alive(pid)` and a result file it will now never reach — hangs forever,
answering every future poll `Running`; if the descriptor is already
closed, the same `println!` receives `EPIPE` and panics, killing the
child before it writes `result_path`, so the *next* poll's `settle` finds
no result, `restart_or_running` finds the pid dead, and starts a fresh job
under the same key — which prints the same findings and panics the same
way, looping the restart forever rather than converging on a `Done`
either way.

The fix: `start` sends the child's stdout **and** stderr to one log file
in the job's own directory, created fresh for this spawn, rather than
inheriting either from the hook. `gate_job::job_log_path(project, key:
&JobKey) -> Result<PathBuf, String>` is a sibling of `result_path`, in the
same `gate_home(project, key)?` directory — `gate_home(...).join("gate.log")`
beside `gate_home(...).join("result.json")` — so a poll reading `Done`
already knows where to look without a new field on `JobKey` or the
record. `start` creates that directory before spawning (`gate_home`'s own
`create_dir_all`, the one `prepared_paths` already runs for
`keyed_mutants`, called here for the same directory a step earlier),
opens `job_log_path`'s file fresh — truncated, not appended, so a
restarted job under the same key does not interleave a dead attempt's
partial output with the fresh one's — and sets it as both `Stdio` handles
on the command `child_command` built, before `.spawn()`. `start`'s own
existing claim, `AJobBeginsWithOneBumpAnUnwaitedChildAndTheRunningRecord`,
keeps its sentence unchanged: what it asserts — bump once, spawn unwaited,
write the record — is still exactly what happens, and a new fact about
*where the spawned command's own output goes* is not a clause that
sentence ever made, so widening it would be inventing a fact to attach a
fix to rather than stating what the fix actually is. A new claim,
`AJobsChildWritesItsOutputToTheJobsLogAndNeverToTheHooksStreams`, carries
it instead, cited on `start` beside the existing one: when `start` spawns
a job's child, that child's stdout and stderr shall be the job's own log
file, created fresh for the spawn, and never the hook process's own
streams.

Rejected: `Stdio::null()`, discarding both streams outright — this
converts a hang or a panic into silent data loss instead, and a failed
detached gate's only record of what a step actually printed (`Step::Mutants`'s
own per-group findings today, `Step::Shape`'s findings from this change
on) would simply be gone, which is strictly worse than the log file this
section writes instead, itself no larger a commitment than `result_path`
already is. Making `shape_report::report` stop printing to fix this for
`Step::Shape` alone — the hazard is not `shape_report`'s; it is any
step's, `Step::Mutants`'s prints today, and closes for every step this
child ever runs, present or future, exactly the property `run_step`'s own
dispatch is supposed to give a caller for free. It would also be an edit
outside `cargo-lid-rs/src/phase/`, the same boundary "The document-path
arguments `regenerated_document_paths` passes" (above) already declines
to cross for a much smaller reason.

Whether `gate-status` should point at a failed job's `gate.log` is left
open (Deferred, below) rather than decided here: `status_line`'s own
`Done(Err(output))` arm already names `result_path`'s structured failure,
and whether it should also print `job_log_path`'s own path — which is
never truncated by `bounded_output`'s own 8 KiB tail, unlike the failure
text `result_path` holds — is a design question about how much of a
failed job a person reads by default versus opens by hand, not one this
section's own fix needs answered to close the hang and the panic it
targets.

**A `Done(Err(..))` must not carry what the file already holds.** A
refusal built from a check's failure has always spliced the failing
step's whole captured output into the message `refusal_for` composes,
because that output had no other home. Measured here, 2026-09-13, one
such refusal reached 1.3 MB and killed the Phase 7 worker it was handed
to. Detaching the whole plan, and not only `Step::Mutants`, makes this
worse rather than better: the step that fails and supplies that output
can now be any of `plan`'s steps — the floor's build, test, doc, and
package steps included, none of them as compact as the mutation step's
own report — so the worst case this path can produce has grown, not
shrunk: the same whole-plan job "The whole gate runs detached, not one
step of it — measured once, here" (above) argues for on every other
ground costs this one. What removes the reason to splice the *whole*
capture is the file this section already writes: a `Done(Err(output))`
lands at `gate_job::result_path(project, key)?` whether or not a poll ever
reads it back, so by the time one does, the whole capture already has a
permanent address a refusal can name for anything past its own bound.

That bound cannot be a bare header, though. `refusal_for` derives the
skill's response to quote from the text it is handed, through
`check_of_output`, which is `lint_names` — every `clippy::` name the text
contains — falling back to `marker_check`, which looks for the literal
substrings `"is not red"` and `"survived"` (`ending.rs`). A header naming
the step plus a path contains none of those, so every detached Phase 7
failure — check 12's own survivors are the commonest — would fall through
`refusal_for`'s own fallback: "No gate row names this failure: it is a
plain compile or test error," which is false, and drops the second of the
three parts this document's own refusal promises ("the failing step's
output verbatim; the skill's correct response for the check that fired").
`gate_job::bounded_output(project, key, output)` therefore carries the
**failing block**, not a bare header: `execute_with`'s own failure is
`format!("{step:?} failed: {e}")`, and `bounded_output` keeps that header —
up to and including the literal `" failed: "` marker — followed by the
**last 8 KiB of `{e}` itself**, with a closing line naming
`result_path(project, key)?`'s own path for whatever the bound cut off,
`bounded_output` itself answering a `Result` for that one reason. Chosen, not
measured: 8 KiB is comfortably larger than any single clippy diagnostic
block or cargo-mutants' own survivor summary and orders of magnitude
smaller than the 1.3 MB capture that killed a worker. The tail, not the
head, is what is kept, because every marker `check_of_output` looks for is
emitted at the point the failing tool reports its own verdict — clippy's
denied lint, cargo-mutants' own "N survived" line — which is the last
thing that tool writes, never the first; a bound taken from the front
would keep the "Compiling…" noise and cut the verdict. `hook_stop`'s
Phase 7 arm hands `bounded_output`'s result to `refusal_for` as its
`output` argument in place of the detached job's raw capture, and
`check_of_output` runs on that same bounded string — the one `refusal_for`
already receives — so the check that fired is still named in the refusal:
a claim to that effect belongs beside `bounded_output`'s own. `refusal_for`
itself changes nothing about how it composes a message — only what it is
handed does. A synchronous check's own failure, at every phase but this
poll, now hands `refusal_for` `gate_job::bounded_text`'s answer in place
of its output whole, the same shape this passage's own `poll_refusal`
already uses with the keyed bound (Bounding the synchronous channels,
below) — the gap Deferred item 22 named beside Deferred 11's is closed by
that section, at the call site rather than inside this function, so the
sentence above still holds of every caller old and new alike. Deferred 11
is the narrower concern that remains, and only for the path
this passage does bound: tightening the detached refusal's own
fixed-size tail so it scopes to the failing diff instead is not built
here. This passage decides only what the detached path forces — that a
poll's own failing answer must not reproduce the 1.3 MB refusal it
stands in for, while still naming the check that fired.

Whether `" failed: "` is matched at its first occurrence: yes, and that is
safe. The format string `"{step:?} failed: {e}"` always places the literal
`" failed: "` immediately after the step's own `Debug` text, which is a
short enum name or a handful of quoted words — never a string containing
that literal itself — so the *first* occurrence of `" failed: "` in the
whole formatted string is always the header's own, regardless of whether
`{e}` goes on to contain the same substring later, which cargo's own
output routinely does (`error: linking with \`cc\` failed: exit status: 1`
is an ordinary rustc message). Searching from the first occurrence finds
the boundary the format string actually wrote; searching for a *later* one
would not, since nothing later is guaranteed to exist at all.

**The verdict stays out of an LLM's hands.** Moving the gate off the stop
hook's own call must not move the *verdict* off it too. Three Phase 7
workers were killed inside the stop hook in one day (above); two of them
had already written a commit message asserting the gate had **passed**,
when a hand-run of the same gate showed it had **failed** check 12 with
seven survivors. Whatever runs detached, the thing that decides pass or
fail — and that stages and commits when the answer is pass — stays the
same deterministic code this document already trusted with that decision:
the detached job runs `check`'s own plan, unchanged, and the stop hook's
own staging and commit logic runs, unchanged, once a passing `Done` is
read back. Neither the orchestrating session nor the phase agent is ever
asked what the gate decided; both only start a job and read a record —
the phase agent's own stop hook for a `Done` it can act on, and every
other reader, human or orchestrating session alike, through `cargo lid-rs
gate-status`, never through an agent's structured output. Tenet 2 — a gate
that exists, gates — holds under this section with the same non-LLM hand
on the trigger it always had.

**A pending gate is not a refusal.** Every ending this design had before
was one of two: `commit` — the check passed — or `stop` — the phase agent
names the decision. `Started` and `Running` are neither: the phase agent
proposed a commit, and the hook is not refusing it, only reporting that
the deterministic step that would prove or disprove it has not yet run to
completion. Answering these as a `block` would spend the worker's own
eight-refusal cap waiting for a job nothing about the worker can make
finish sooner, and would re-ask the worker, turn after turn, a question
whose answer has not changed since the last turn asked it. This design
answers instead with a **third ending**, `pending`: the hook allows the
stop — the phase agent's turn ends exactly as a `stop` block's does —
commits nothing, refuses nothing, and carries the key rather than numbered
decisions. No refusal is spent, and the eight-refusal cap this document
relies on elsewhere is untouched by a gate that has not yet answered. A
Phase 7 that ends this way is the one shape a reader of this design will
find surprising — nothing committed, and no error — and what makes it safe
is what already made the key safe for check 12 alone (below): the
fingerprint changes the moment the editing set does, so nothing about
ending here silently accepts a tree that moved after the job was asked
about it.

A pending ending still restores the tip when there was one to restore.
When the Phase 7 stop being polled is a rework's, `undo_tip` has already
removed the rejected attempt before `gate_commit` ever asks the poll, and
a `Started` or `Running` answer must not leave the branch sitting one
commit short while the job runs: `gate_commit` calls `restore_tip` on the
pending path exactly as it does on a refusal's, before returning the third
ending, so the rejected attempt comes back — same tree, same trailers, new
hash — and the next poll's eventual `Done` still has a `Lid-Rs-Reworks` and
a `Lid-Rs-Agent` to read from and add to. All three endings — committed,
refused, pending — leave the replaced attempt intact; that is what keeps
those two trailers honest across a poll, not only across a refusal. A
first attempt has nothing to restore, and `restore_tip` already does
nothing when nothing was replaced, so the same call is correct whether the
stop it is closing out is a fresh Phase 7 or a reworked one, without
asking which.

**Who checks back, and how.** The poller is the orchestrating session —
the workflow, or the interactive main session — whichever spawned the
worker whose stop answered `pending`, never the phase worker itself: an
orchestrating session has no inter-turn watchdog counting silence against
it, spends no worker's refusal cap by asking again, and re-runs no part of
the plan by asking, because a poll is one file read whichever session
makes it. It does not learn what happened from the worker's own report —
whether it committed, the ≤3 numbered decisions, any of it — because a
worker's word about the gate is precisely the channel this section removes
from the verdict (The verdict stays out of an LLM's hands, above), and a
pending stop carries none of that anyway, since nothing was decided. It
calls `cargo lid-rs gate-status` for the slice instead: `NoJob` means there
is nothing to wait for — the worker's own stop already committed or was
refused, by the ordinary path, and the branch already reads as it would
without any of this section; `Running` means resume or respawn the phase-7
worker later, whose own next stop — reached without a fresh edit — passes
the nothing-to-commit test exactly as an unedited rework's would and calls
`gate_job::poll` again, which, still running, answers `pending` again at
the cost of one more file read rather than a re-paid floor; `Foreign(other
key)` also means wait and check back later — a job is genuinely running,
just not this key's own, and the next poll answers `Started` under the
current key the moment it dies, or is refused again while it lives, so
resuming the worker later is the same move as for `Running`, not a third
thing to handle; `Done` means
the same resume, whose stop this time reads the settled result and reaches
the ending `Done` was always going to reach — a pass commits, following
the staging this document already describes, exactly as an ordinary Phase
7 does; a fail is handed to `refusal_for` through `gate_job::bounded_output`
(A `Done(Err(..))` must not carry what the file already holds, above), on
whichever worker's turn asks next. Nothing here counts how many times a
worker asked, or how
many times an orchestrating session polled; the record answers, not the
asking. Phase 7's own worker keeps doing what it always did whenever
nothing has already committed the leaves ahead of it — implementing them,
then asking the gate about them — which remains the agent
`lid-rs/skill/SKILL.md` and the four slices that reference
`lid-rs-phase-7` expect it to be by default; a `phase 6:` commit landing
the leaves first, ordinary rather than rare (Deferred item 23, below),
leaves this same worker nothing to implement, and its stop still asks the
gate about whatever tree it is handed either way. What leaves the worker
is not the phase; it is the blocking call, and the commit's timing with it.

**The key, and what it must include.** A record answers a poll only when
its key matches one computed fresh, `gate_job::key(project, phase, slice,
crates)`: the checkout's own canonical path (`project.root()?`,
canonicalised), the branch tip's hash (`tip`'s `hash`), the same
`mutation_base(project)?` `Step::Mutants` already passes as `--diff-base`,
the slice's name, and the fingerprint below — over
`policy::workspace_paths(project, phase, crates)`'s answer, which is why
`key` takes `phase` and `crates` rather than resolving the phase's editing
set some other way: a two-argument `key(project, slice)` has no path to
`workspace_paths` at all, and cannot compute what it is asked to fingerprint.
The checkout is the addition a shared `target/` forces: `CARGO_TARGET_DIR`
need not be per-checkout, and this project runs phase agents in worktrees,
so two worktrees at the same HEAD and slice with an identical editing-set
fingerprint would otherwise compute one key and accept each other's result
for what are, on disk, two different builds. HEAD alone already fails a
narrower case: Phase 7's leaves are working-tree edits until the commit
that only happens once the gate has passed, so an edit after the job
starts changes nothing HEAD-shaped — which is why the fingerprint exists
at all, and is also the answer to "what stops a worker from starting the
job, editing, and stopping": the edit changes the fingerprint, so a done
result computed before it is never read as if it applied after. This
narrower case holds when Phase 7's own agent implements the leaves within
its turn; when a `phase 6:` commit has already landed them instead, as
ordinary a case as the other (Deferred item 23, below), the module paths
`workspace_paths` fingerprints are already at their committed content by
the time Phase 7's job starts, and this narrower scenario does not arise
for the leaves themselves — there is no working-tree edit left for them to
be. The fingerprint still stands guard regardless of which case obtains:
whatever the source of a later edit, it changes the fingerprint the same
way, so a done result computed before it is still never read as if it
applied after. A
rework's undo (`undo_tip`) does *not* move `HEAD` to anywhere new — it puts
`HEAD` back at exactly the value the replaced attempt's own key already
named, since that attempt's job started from the commit below the one the
undo removes. For Phases Two through Five, what discards the stale job or
result is the fingerprint: the nothing-to-commit test, asked before the
undo, refuses a rework that changed nothing in the editing set, so a rework
never reaches the undo without having already changed a byte the fingerprint
walks, and the key computed afterward differs from the replaced attempt's
on that field alone — the same mechanism that catches an edit made after a
job starts catches a rework for free, because by the time it reaches this
point a rework *is* such an edit.

Phase 7 has no such test, and a zero-edit rework there computes the
*identical* key its replaced attempt used — `HEAD`, the base, the slice and
the fingerprint are all unchanged, which is Phase 7's own ordinary case
("Phase 7 asks nothing of the editing set," above), not a rare one. What
tells the two attempts apart there is not the key but the result: the
attempt that already spent this key's `Done(Ok(()))` on a commit deletes it
(`gate_job::consume`, Shape below) the moment it does, so a rework
recomputing the identical key finds nothing written and `restart_or_running`
starts a fresh job under it exactly as it already does for any job whose
process died before writing an outcome — no new case, an existing one
reached by a new door. The wall-clock cost of the rework's own fresh gate
run is unchanged either way, only no longer inside a blocking call.

The key is honest about what it does not cover. The fingerprint is built
from the phase's own editing set — `workspace_paths`' answer, the
directory and module file Phase 7 may write. Check 12's own subject is the
*whole workspace's* diff against the base, wider than that set. A write
outside it — which no phase's `Edit` tool can make, but the code the check
executes can (Security posture) — moves what check 12 sees without moving
the key. This document does not ask the key to catch that:
`outside_policy_clean`'s integrity pass already refuses the stop for any
such write, on every phase, key or no key. The key's job is narrower and
already stated: tell one attempt's result from another's, for the tree the
phase itself is allowed to have changed.

**The fingerprint, decided now.** `workspace_paths`' answer is a directory
and a module file, matched by prefix — not a list of files, so nothing
about it is hashable as given. `gate_job::fingerprint(project, admitted:
&[PathBuf])` walks each admitted entry — recursively for a directory, once
for a file — collects every regular file's path relative to the project
root together with a hash of its bytes, sorts the pairs by path, and hashes
the concatenation. Decided here, not deferred to Phase 5: a walk over what
is actually on disk includes a leaf the agent just wrote and git does not
yet track, which is exactly the case both rejected alternatives fail —
`git stash create` reads the index and the worktree but not untracked files
by default, and "tracked changes only" fails identically, since a new leaf
has no tracked change to be part of. Walking the filesystem directly needs neither git's index
nor a guess about a leaf's tracked state. **Guessed, not measured:** the
cost of walking and hashing a whole editing set is not yet measured against
a large slice's directory; a narrower fingerprint is the fallback if it
proves slow, and settling that is Phase 5's, not Phase 1's.

**A live, differently keyed job is refused, not waited for and not
restarted.** A start is refused outright — naming the other key — while a
poll finds a *live* job recorded under a *different* key: not because the
scratch space would collide (the keyed paths, below, already stop that),
but because two 1087-second gate runs on one machine is a cost nobody
asked for, and neither waiting for the other to finish nor restarting it
under the current key is `contest`'s to do — waiting would be the
same blocking call this section exists to remove, moved one level up, and
restarting would throw away a run that may itself be about to pass. Only
once that other job's process is confirmed dead does a fresh one start
under the current key. The two controls — the keyed scratch space and
this refusal — hold for different reasons and neither substitutes for the
other.

**The scratch space, and the result it reads.** The diff file and the
output root `keyed_mutants` hands `mutants::run_at` — `prepared_paths`'s
own pair — are derived from the key and the project's own build directory
(`<target>/lid-rs/gate/<key's hash>/…`) rather than resolved by it, and
independently of the refusal above: keying them is what stops a stale
job's cleanup step from deleting a fresh job's still-being-written output
even in the narrow window before either process's liveness has been asked
about. `<target>` is `project.target_directory()`'s own answer: a `JobKey`
carries the checkout's canonical path, never its build directory, which
`CARGO_TARGET_DIR` need not put anywhere near it (The key, and what it
must include, above), so `paths_for`, `prepared_paths`, and `result_path`
take `project` and resolve it exactly as `record_path` already does for
the running record and `tally::path` already does for the tally — four
keyed-path functions sharing one shape for the same reason. `paths_for`
answers the formula alone, touching no disk, so a validation can assert
it against a project fixture without a directory ever existing;
`prepared_paths` makes the key's own directory before answering the same
pair, which is what `keyed_mutants` calls: `write_diff_file`, the first of
`mutants::run_at`'s writes, plain-writes to the path it is given and fails
if the parent is missing, under `Scope::Diff` alone; `run_group` does make
its own output directory, and everything above it, through
`create_dir_all`, but only once its own turn comes, after `write_diff_file`
has already needed somewhere to land. Two files answer a poll, and they
are not the same file.

The **running** record is one per **checkout and slice**,
`<target>/lid-rs/gate/<checkout's canonicalised path, hashed>/<slice>.json`
— nested under the checkout, not named by slice alone — holding
`Running { key, pid }` for as long as a job is alive and nothing else; no
leaf of `poll` ever overwrites it with a finished outcome. Nesting by
checkout is not decoration: the key's own rationale for carrying the
checkout is that `CARGO_TARGET_DIR` need not be per-checkout and this
project runs phase agents in worktrees, and that is exactly the case a
record named by slice alone breaks. `lld/foo` and `lld/foo--change` are one
slice, `foo`; two worktrees on them, sharing a `target/`, would write
`Running { key, pid }` for two different checkouts to the one file
`<target>/lid-rs/gate/foo.json`, each overwriting the other's. Because a
poll only ever consults `result_path` once its own key matches what the
*current* record names, a checkout whose job finishes and passes can have
its own record clobbered by the other checkout before either ever reads it
back — its result sits at its own key's `result_path`, finished and
correct, and nothing asks for it, since the record that would have named
that key is gone. That is the bug nesting the record closes: **the record
is addressed by key** — the checkout, its one stable part — **so that a
result is readable by key independently of whichever record is current**.
Nested under the checkout, each worktree's poll reads and writes only its
own file, so this failure has nowhere left to happen.

The **result** the detached child writes, once, when the whole plan ends,
lives at the full key's own derived `result_path` — checkout, `HEAD`, base,
slice, and fingerprint together, not the checkout alone. It is the only
outcome file this design writes: `mutants::run_at` returns its verdict as
an ordinary `Result` from the call, under the same keyed output root
`paths_for` derives, and `run_job` is what turns that `Result` into the
`Done(...)` written here.
**The bound this design holds is per checkout, not per slice.** A slice
runs at most one job at a time *per checkout*, which the checkout-nested
record path is what makes true, not an assumption behind it. Concurrent,
differently keyed attempts *within one checkout* are the refusal above;
two checkouts of the same slice are simply two files, never
sharing a slot to contend over.

**Liveness must be fallible.** `gate_job::alive(pid) -> Result<bool,
String>` is fallible, not `-> bool`: a host that cannot ask — `kill` not on
`PATH`, a permission the sandbox denies — is a host this call cannot answer
for, and "dead" is exactly the answer that makes `gate_job::poll` restart
a 1087-second job. Answering `false` when the true answer is "cannot
tell" would restart it every poll, forever — the same failure this section
exists to remove, reintroduced at one call. So `alive`'s `Err` is
`gate_job::poll`'s own failure, in the words this document already uses
for `extra_step`: a step that could not run is not a step that passed.

**What survives the caller dying, and what does not.** The job is detached
from the calling process's lifetime by construction — an unwaited `Child`
— so it survives the phase agent's own process ending, the workflow's
session ending, and the stop hook's own single invocation returning: none
of them ever held it open to begin with. Only `target/` being removed — a
clean checkout, `cargo clean` — loses it, at the cost of the run in flight
and nothing else: the next poll finds no record, and no live process under
any key, and starts fresh.

**What a human running the gate by hand gets.** `cargo lid-rs phase-check
<n>` and `cargo lid-rs mutants`, run directly, keep calling `check` and
`mutants::run` in-process and blocking on them exactly as today — a
terminal has no 600-second watchdog, and the documented fallback (run the
whole gate in one sitting, commit by hand when the hook cannot) needs
nothing new to keep working. Neither ever passes `--job-key`, so `phase::run`
takes the unconditional branch that calls `check` and blocks; only
`gate_job::start`, from inside the stop hook's own Phase 7 arm, ever sets
that flag. `cargo lid-rs gate-status` is new, but it only reads; running it
starts nothing and blocks on nothing either.

**A passing gate is not evidence the detached path ran.** The gate is
`plan`'s own steps — `Check`, `Clippy`, `Doc`, `DocTests`, `LibTests`,
`Package`, `SyncCheck`, `Mutants`, and whatever `Extra` a workspace
configures — carried out in order by `execute`/`execute_with`/`run_step`.
`run_job`, `poll`, `act`, `settle`, `contest`, and the spawn `start` wraps
are none of them a step: `plan` never returns one for them, so no run of
`phase-check <n>`, whoever calls it and on whichever slice, ever reaches
them by running the gate. What exercises them is `cargo test --lib`
against this section's own fixtures,
and check 12's mutation of the source those fixtures cover, both driving
`run_job`'s dispatch and `poll`'s three-way read at the level of values
and fixtures, never a live child spawned and waited on for real. A
slice's own gate passing green is a claim about the code a detached job
would run, not a claim that a detached job, spawned and polled against a
real checkout, reaches the same result — that is tested only by a `hook
stop <n>` a phase agent actually ends, on a tree where `gate_job::start`
actually spawns a child and a later poll actually reads back what it
wrote.

**This section's own red set.** Wired into `gate_commit`'s Phase 7 arm at
Phase 3, the dispatch answers `Ok(GatePoll::Done(Ok(())))` unconditionally
— the wrong answer that compiles, the same shape `policy::gate_extra` and
`replaced_tip` are skeletoned with — so a Phase 7 stop proceeds straight to
`after_undo` exactly as it does today. Every validation that reaches
`hook_stop` for a claim outside this red set already expects a Phase 7
stop to either commit or refuse, never to end pending, so answering `Done`
keeps every one of those green, while every claim this section adds is
false against it: `key`'s widened signature, `fingerprint`'s walk,
`paths_for`'s and `result_path`'s derivation, `record_path`,
`child_command`'s own command line, `running_record` (building the
`Running` record from the key and the pid it is given, plus
`integrity::contents_of`'s answer for the bump's two files),
`write_record` (the one file write), `start` (bumping once, asking
`child_command` for that line, spawning it unwaited, then handing
`running_record`'s answer to `write_record`), `alive`, `read_record`,
`finished`, `act`, `settle`, `restart_or_running`, `contest`, `status`,
`matching_status`, `foreign_status`, `run_job`, and `bounded_output`
(carrying the failing block, not merely a header) keep the ordinary
`todo!()` beneath that answer, as the section's other new leaves do. The
pending ending is red the way `replaced_tip`'s claims were: a validation
drives a Phase 7 stop with a job
recorded `Running` under the fresh key and asserts the tip is left
standing, nothing committed, and no refusal returned — which
`Done(Ok(()))` cannot produce, since a skeleton answering the common case
is never asked to leave a tip alone. The differently keyed refusal is red
the ordinary way a leaf's `Err` always is: a fixture holding one record
under a foreign key, its pid alive, drives `poll`'s foreign branch to the
`todo!()` under it. The matching-key restart is red the same ordinary way:
a fixture holding one record under the current key, its pid dead and no
result written, drives `settle`'s call into `restart_or_running`'s own
`todo!()`, which the skeleton's blanket `Done(Ok(()))` never reaches.
`run_job`'s recomputation and its mismatch outcome are red the same
ordinary way, both against `run_job`'s own single `todo!()` rather than
against `poll`'s blanket answer, since neither is a call `poll` makes: a
fixture calls `run_job` with a hash equal to what `gate_job::key` computes
from the same `project`, `phase`, and `slice`, and asserts the mutation
step receives `prepared_paths`'s keyed paths and a `Done` lands at
`result_path` — an assertion the `todo!()` cannot satisfy any more than
any other leaf's does. The mismatch is red as its own case and not folded
into that one: a fixture calls `run_job` with a hash that disagrees, and
asserts that no step of `plan` runs and neither the given hash's own
directory nor the fresh key's holds a file afterward — an assertion the
`todo!()` also fails, by panicking before either path is ever touched, so
the claim is red for the same reason its sibling is and not by accident of
the panic alone. `child_command`'s own claim reddens the same ordinary
way, driven directly against its own `todo!()` and not through `poll`'s
blanket answer, since nothing on `poll`'s own path calls it: a fixture
calls it with a phase, a slice, and a key, and asserts the returned
command's argument list ends with `phase-check`, the phase's number,
`--slice`, the slice, and `--job-key`, the key's hash, appended to
whatever `self_command()` already carries — an assertion the `todo!()`
cannot satisfy any more than any other leaf's does.

`running_record`'s own claim reddens the same ordinary way, driven
directly against its own `todo!()` and not through `poll`'s blanket
answer, since nothing on `poll`'s own path calls it: a fixture calls it
with a key, a pid, and a project whose `Cargo.toml` and `Cargo.lock` are
known bytes, and asserts the returned record's key and pid equal what it
was given and its `version_files` equal `integrity::contents_of`'s own
answer for those same two files, in that call's own order — an assertion
the `todo!()` cannot satisfy any more than any other leaf's does, and one
no spawn is needed to drive.

`write_record`'s share of `AJobBeginsWithOneBumpAnUnwaitedChildAndTheRunningRecord`
reddens independently of `start`'s own path through it: a fixture hands it
a record built by hand — the same shape a foreign-key fixture already
constructs elsewhere in this module, with nothing run to produce it — and
asserts `read_record` reads back exactly that record afterward, which the
`todo!()` beneath it cannot produce any more than any other leaf's can.

`ACommitBlockRunsThePhasesCheck` is reworded here — to
`ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll`, the retired
name kept beside it as a `#[deprecated]` alias, by the rule this document
already states for a reworded claim — because its old sentence says the
hook "shall run the phase's check," which stops being true the moment a
Phase 7 stop can instead start, or read the outcome of, a check some other
process ran. It belongs to this section's red set and not to "How to read
the claim notes" above, since the behaviour it now names is this section's
to redden, and Phase 5 rewrites its validation to drive three cases, not
two: a Phases-1–5 stop, unchanged (`checked` runs and blocks); a Phase 7
stop against the Phase 3 skeleton's own stub, `Ok(GatePoll::Done(Ok(())))`
— which is **green on arrival**, since a passing Phase 7 stop under that
stub commits exactly as it always did, and proves nothing this rewording
did not already have from today's `checked`; and a Phase 7 stop with the
poll stubbed to answer `Ok(GatePoll::Done(Err(output)))` for the fresh key
— which the stub cannot produce, since it is wired to the passing case
only — asserting the stop *refuses*, through `refusal_for`, rather than
committing. That third case is what makes the reworded claim red, the same
way the pending and foreign-key claims above are: named by the case the
skeleton gets wrong, not merely by the rename. Its validator,
`a_commit_block_runs_the_phases_check`, keeps the retired name because
the claim carries `#[lid(free)]`: check 14 holds a test to being named
for a claim it cites — one of several, when it cites several — and
exempts a validator's name from that only while every claim it cites is
marked free, so the name holds exactly as long as the mark does, and
renaming the validator is what the mark's own removal waits on.
`TheTallyIsWrittenAsTrailers` is the other path through the same rule,
not a precedent for keeping this one: its one validator is already named
for its claim, so no mark was ever needed to hold it.

**Recount.** "How to read the claim notes" names five reworded claims and,
with the rework rows, a sixth (`TheTallyIsWrittenAsTrailers`), whose red
set is fourteen; that count is still correct for the rework rows and does
not include either of this section's own. This section adds a
**seventh** rewording to the whole document — `ACommitBlockRunsThePhasesCheck`,
above — and an **eighth** — `TheRunningRecordCarriesTheBytesTheBumpWrote`,
renamed to `TheRunningRecordCarriesTheKeyThePidAndTheBumpsBytesInReadOrder`
(The record is a value too, built where nothing runs, above) — both
belonging to this section's own red set, not to the rework rows'
fourteen: the two counts are disjoint by scope, not in competition, and
neither needs the other's number changed. A **ninth** rewording belongs to
neither red set: `APhaseSevenSubjectMustCarryTheBumpedVersion`, renamed to
`APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll` (Why the
poll moves ahead of the bump, above; Where the subject-version check runs,
relative to the bump, Decisions), corrects a sentence that named the
comparison as running after the bump rather than before it — false, not
merely narrower, by the same test the eighth was judged against — but names
leaves, `subject_version_matches` and `version_the_bump_will_write`, that
predate this section and are already validated against the true order, so
nothing about it is new work for a Phase 3 skeleton to answer wrongly, and
its two validators, unchanged in body, are renamed alongside it rather
than kept — each cites this claim alone, and check 14 holds a test to
being named for a claim it cites, so nothing needs to redden for either
to land under the new name. A reader counting every rewording in this
document finds **fourteen**, in **six** red sets that never share a claim,
plus this one that belongs to no red set at all — the third being the
declarations-seat change's own two *rewordings* (Decisions, below), the
fourth being the forced-edit widening's own single reworded claim
(Forced edits, above; Decisions: "What the forced declaration
(consequence (1)) is, exactly," below), the fifth being the
no-publisher-no-package-step change's own single reworded claim
(Decisions: "Whether the phase-7 order claim is still true once a
no-publisher workspace is supported," below), and the sixth — also the
**tenth** rewording counted in the whole document, disjoint from the other
five red sets and the one orphan alike — being the nothing-to-commit fix's
own single reworded claim: `NothingChangedInTheEditingSetIsARefusal`,
renamed to `NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`
and narrowed to every phase but Seven (Decisions: "Whether the
nothing-to-commit test still asks about Phase 7's editing set," below) —
the claim the third red set's own row names as *not* reworded by that
change (above), reworded here instead, for the different reason this
section gives.
This tally
counts rewordings alone, not a change's whole red set: `check_red` reddens
every claim added since the last gate, not only renamed ones, and the
declarations-seat change's actual red set — its two rewordings plus its
eighteen new claims, twenty in total — is collected in one place at
"The red set for this change" (Decisions, below).

### Keeping each crate's `trace.md` fresh, as `Step::Regen` in the floor

Once the `graph` slice's freshness test exists (`intent_graph!()`,
Deferred, below), every slice's Phase 7 runs it under `Step::LibTests`,
and no phase's own row may ever write `docs/intent/trace.md` — `policy.rs:417-424`
never admits it, and `seat_of` refuses a path outside the slice's crates
before any table is consulted at all (`policy.rs:108-118`). The fix lands
in the Phase 7 floor itself, as a new `Step::Regen`, placed immediately
before `Step::LibTests` (`gate`, `mod.rs:1385-1391`; "`Step::LldChecks`
joins the gate," above, is the floor's own most recent precedent for
inserting a step ahead of an existing one for cost-ordering reasons).
`args_of` answers `Step::LibTests`'s own list, `["test", "--lib",
"--locked"]`, with `"--", "--ignored", "regen"` appended, and `run_step`'s
arm runs the result through the same `cargo_step` path every ordinary
cargo step already takes — no dedicated function, and no special case:
`cargo test --lib --locked -- --ignored regen` at the workspace root, in
one process, with `--locked` inherited from `args_of` the way every other
step's is (`EveryCargoStepIsLocked`, `spec.rs:153-157`, now covers this
invocation rather than excluding it). The bare invocation the `trace`
slice fixed (`lid-rs/src/trace/lld.md:551`) still names the tree a person
regenerates in by hand, with no lock the gate has just bumped — this
hook's own invocation is a different call site, immediately after the
bump has run (Decisions: "The regen's invocation carries `--locked`,"
below). It covers every member the macro is expanded into — today
`lid-rs`, `cargo-lid-rs`, `lid-rs-shape`, `lid-rs-pipeline`, `xtask`, and
every scaffolded project's own copy from
`cargo-lid-rs/templates/lib_footer.rs:7` — a fact about today's tree, not
a list this document or its leaves enumerate (Decisions: "Which crates'
documents join the staged set," below).

Being a step rather than a move inside `gate_job::start` changes when the
regen runs, not how often. The *whole* plan — the floor, `Step::Regen`
included — runs once per gate attempt, inside the detached child `start`
spawns (`gate_job::run_job`, "The gate runs detached," above): never
again while that job is `Running`, and never once it is read `Done`. A
stop that merely polls a job already in flight reads the running record
and the keyed result; it spawns nothing and re-runs nothing, so the regen
does not re-run on a poll that changes nothing on disk either — the
concern the retired reading (`start`) solved by running the regen
exactly once, this reading solves the same way the bump already does,
and every other step already does, without adding a second mechanism.
Failure composes exactly as every other step's already does: a non-zero
exit is `Step::Regen`'s own failure, `execute_with`'s runner stops at the
first one, and `run_job` writes `Done(Err(output))` to the keyed result —
no special-casing of this step's failure, and none of the workspace
failing to build (below).

The regen now runs behind `Step::Check`, `Step::Clippy`, `Step::Doc` and
`Step::DocTests`, and immediately ahead of `Step::LibTests` (`gate`,
`mod.rs:1385-1391`) — stated as adjacency rather than as an ordinal, since
every step the floor gains renumbers every step behind it — so a workspace that
does not compile is already refused by `Step::Check`'s own `cargo check
--all-targets` diagnostic before the regen's `cargo test --lib` build
ever runs. Under the retired reading, inside `gate_job::start`, the regen
ran ahead of every gate step, including `Step::Check`, so a broken build
surfaced there first, with `cargo test`'s own build diagnostic in place
of `cargo check`'s narrower one — a worse message, accepted at the time
as a cost paid on an already-abnormal path (Decisions: "The regen's own
diagnostic on a workspace that does not compile," below, has the
reasoning that reading no longer needs). As a step in the floor's own
ordinary place, the regen inherits the floor's ordering discipline for
free and asks no special-casing of its own — the trade that row accepted
is obsolete, not merely superseded.

What the regen writes joins the commit for every workspace member it
touches, not only the slice's own crate. Two new leaves carried it, at the
time this section was written: `policy::regenerated_document_paths(project,
phase) -> Result<Vec<PathBuf>, String>` was the dispatch — the one decision
of which phase's stop the regen's documents join, empty at every phase but
Seven — delegating at Phase 7 to a work leaf, then named
`library_member_trace_documents(project) -> Result<Vec<PathBuf>, String>`,
that answered `lid_rs::trace::DOCUMENT` (`docs/intent/trace.md`) prefixed
under the manifest directory of each of `project.library_members()`'s names
(`project.rs:116`), resolved through `member_dir_named` (`project.rs:161`).
**That work leaf is since renamed and widened to
`policy::library_member_documents(project, document: fn(&Path) -> PathBuf)`,
and `regenerated_document_paths`'s Phase 7 arm now reaches it through a
third leaf, `policy::tolerated_document_paths(project)`, chaining trace's
document and the shape step's own — the shape step's own arrival and the
residue fix beside it, both below, are what widen this leaf beyond the
regen's own single document, and this paragraph is corrected in place
rather than left to describe a function that no longer exists under its
original name.** The split was, and remains, owed under the dispatch/work
rule: the Phase 7 arm is real work, not data, where `hook_written_paths`
beside it stays one leaf because both its arms are the same two literal
file names and dispatching on phase decides nothing further. This
is the tightest set `Project` already answers without enumerating the
five crates by name or scanning source for `intent_graph!()`: a member
with no library target cannot hold the macro at all, and one that has a
library target but never expands it simply has no document for the regen
to write, closed by `changed_within` below rather than by narrowing this
leaf further. `staged_paths` (`policy.rs:700-702`) chains
`regenerated_document_paths` as a third term, beside `workspace_paths` and
`hook_written_paths`. `hook_written_paths`
itself is untouched — its signature, `hook_written_paths(phase) ->
Vec<PathBuf>` (`policy.rs:707-712`), answers the two workspace-root files
the bump writes, which need no member list at all; the regen's documents
need `project`'s own member list, which `hook_written_paths` has no
parameter to ask for. A second leaf keeps the two facts separable.

This is wider than an earlier draft of this section, which scoped the
leaf to `crates.seats()` — the slice's own crate, and its companion where
there is one — alone. That reading is rejected, on evidence found by
reading its own consequence against the rest of the staging pipeline
rather than by argument: `outside_policy_clean` (`integrity.rs:27-29`)
filters every changed path against `staged_paths` — the *same* set this
leaf feeds — and refuses the stop for anything changed outside it, and
`changed_paths` reads `git status --porcelain --untracked-files=all`
(`integrity.rs:110`), explicitly so a brand-new, untracked file counts as
changed. At the `graph` slice's own Phase 7 — the first stop where the
regen actually writes anything at all — the workspace-wide invocation
creates five brand-new documents in one run; a staged set narrowed to
that one slice's own crate would leave four of them outside it, and
`outside_policy_clean` would refuse the very stop that just created
them, on every attempt, since nothing in a narrow reading ever admits
them. Narrowing did not make the staged set honest; it made it
understate what the hook itself had just written, and `staged_paths`'s
second reader — the integrity check, not the stop's own staging — turned
that understatement into a deadlock the slice that most needs this
change could never pass. The set must cover everything the workspace-wide
regen invocation may write, which is what `project.library_members()`
answers without hand-listing anything.

The safety the narrow reading was reaching for does not need a narrower
leaf to exist: `changed_within` (`integrity.rs:75-77`) reads `git status
--porcelain`, not `regenerated_document_paths`'s own list, so a document
that did not change is never a changed path and is never staged — each
document is generated purely from its own crate's compiled registry
("One document per crate, because no binary sees the whole workspace,"
`lid-rs/src/trace/lld.md:150`), so in the ordinary case, where only the
current slice's own crate's claims moved, every other member's
regenerated document comes out byte-for-byte identical to what is
already committed and never appears as changed at all — a slice's commit
still carries only its own crate's document, in the steady state,
without this leaf narrowing anything to make that true. Where another
member's document *does* change alongside the slice's own — two slices
landing claims in different crates near-simultaneously, say — carrying
it is correct, not a leak: the tree must stay consistent with what the
regen actually produced, and refusing to stage a real, workspace-wide
side effect of a workspace-wide invocation is exactly the refusal that
deadlocks the `graph` slice above.

Nothing needed to filter for existence either, at the time this was
written. Before the `graph` slice landed there was no regen test, `cargo
test --lib --locked -- --ignored regen` matched nothing, and no
`docs/intent/trace.md` existed anywhere in the tree — so a naïve `git add`
on `regenerated_document_paths`'s own answer would have failed on a
missing pathspec. Nothing here ever hands that answer to `git add`
directly, though: `after_undo` (`mod.rs:858-865`) passes `staged_paths`
through `changed_within`, which intersects it against `git status
--porcelain` — a path that was never written is never a changed path, and
is filtered out before `stage_and_commit` ever sees it; `stage_and_commit`
(`ending.rs:213-221`) filters again, to paths that exist or are tracked,
independently. `render`'s own guard — an empty document for a crate with
no claims, never no document at all (`lid-rs/src/trace/mod.rs:103-108`) —
is permanent for the same reason: once the `graph` slice landed, every
crate's regen always writes *something*, and only the two staging filters
above decide whether that something changed.

**Corrected in place: "this change is inert until the `graph` slice's
freshness test exists" no longer describes this tree.** The `graph` slice
has since landed — `lid_rs::intent_graph!()` is invoked from every library
member's `lib.rs` today (`lid-rs`, `cargo-lid-rs`, `lid-rs-shape`,
`lid-rs-pipeline`, `xtask`) — and every member's `docs/intent/trace.md` is
real, regenerated content, not the empty stand-in this paragraph
originally described: `cargo-lid-rs`'s own runs 598 lines, `lid-rs`'s 251
(verified against this tree). `Step::Regen` has been finding a real
freshness test to run, and real documents to rewrite, since before this
shape-step change was drafted. The claim this paragraph once made —
inertness — is retired as a fact about today's tree rather than corrected
in its own wording, since nothing about `Step::Regen`'s own behaviour was
ever wrong; only this document's account of when it takes effect was time-
bound and has since expired.

**That landing exposed a residue this document had not yet named: a
refused or by-hand Phase 7 leaves a rewritten `docs/intent/trace.md`
behind, and the next Phase 2–5 stop cannot recover from it.** The regen
writes its documents to disk *before* the rest of that Phase 7 stop's own
check can fail — `Step::Regen` sits ahead of `Step::LibTests` in the floor
(above), and a later step's failure, or a by-hand `phase-check 7` a person
simply stops reading after, leaves the freshly rewritten `trace.md` files
sitting in the working tree, uncommitted. The next stop to run — Phase 2
through 5, since none of them re-run the regen or stage its output — meets
those files as paths `outside_policy_clean` (`integrity.rs:27-33`) filters
against `staged_paths`, which admits them only at Phase 7; found changed
outside that set, `ChangesOutsideTheStagedSetRefuseTheStop` refuses the
stop unconditionally, naming a file no phase agent's own path policy
admits an edit to (`policy::allowed` grants none of them outside Phase 7)
and that no phase agent has git access to revert. This change doubles the
files the same trap can leave behind: `docs/intent/shape.md` is
regenerated the identical way, staged at the identical, Phase-7-only phase
(Behaviour, "The shape pass joins the floor," above), so the fix below
covers both documents at once rather than `shape.md` alone.

**The fix: the regenerated documents are tolerated by `outside_policy_clean`
at every phase, while staging them stays Phase-7-only, unchanged.**
`outside_policy_clean` widens its filter from "outside `staged`" to
"outside `staged` and outside `tolerated`": a changed path admitted by
either set is not a refusal. The tolerated set is not a new walk —
`regenerated_document_paths`'s own Phase 7 arm already computes exactly
this list — so the split moves that arm's work into a new,
phase-independent leaf, `policy::tolerated_document_paths(project) ->
Result<Vec<PathBuf>, String>`, chaining `library_member_documents(project,
trace_document_path)?` and `library_member_documents(project,
shape_report::document_path)?` — the same pair `regenerated_document_paths`
chained inline before this split, moved rather than duplicated — and
narrows `regenerated_document_paths` itself to the one decision it was
always meant to be: `Phase::Seven` delegates to `tolerated_document_paths`,
every other phase still answers none. `outside_policy_clean` takes
`tolerated_document_paths(project)?` as a second argument to its own
filter, beside `staged`. Tolerating a path is not staging it: at Phases
1–5, `staged_paths` still answers `workspace_paths` plus
`hook_written_paths` alone, so a phase agent's own stop still stages
nothing of these documents and commits nothing of them — a residue left
tolerated at Phase 5 sits, uncommitted, exactly as it was left, until a
real Phase 7 either finds it byte-identical to what the regen would write
again (the ordinary case, "The safety the narrow reading was reaching
for," above) or rewrites and commits it there, where staging already
covers it.

One new claim, `ARegeneratedDocumentChangedOutsideItsStagedPhaseDoesNotRefuseTheStop`,
cited on `outside_policy_clean` beside its existing two.
`ChangesOutsideTheStagedSetRefuseTheStop` is reworded, same name, no
alias: its sentence gains one clause — a path outside the phase's staged
set **and outside `tolerated_document_paths`'s own answer**, changed after
the check, is what refuses the stop now, narrowing what was an
unconditional refusal to the one exception this section adds, without
touching what the name itself asserts (the same "correction, not a
rename" test this document already applies elsewhere: the sentence
narrows, the subject does not change).

Rejected: an orchestrator reverting the stray file by hand between phases
— the unattended pipeline (`lid-rs-pipeline`) has no orchestrator standing
between phase agents to do this, and a human session doing it by hand is
exactly the manual recovery step this fix exists to remove. Staging the
documents at every phase, not only Phase 7 — this would let a Phase 2–5
stop commit a `trace.md`/`shape.md` that is stale with respect to that
stop's own edits, since only `Step::Regen`/`Step::Shape` ever refreshes
them and neither runs outside the Phase 7 floor; a document committed by a
phase that never regenerated it is a document the commit lies about.

The cascade this leaves in `integrity.rs`: `outside_policy_clean`'s own
existing tests exercise a changed path outside the staged set and expect a
refusal; none of today's fixtures include a path shaped like a regenerated
document under a member directory, so no existing assertion goes false —
but Phase 5 owes this claim a validation that changes one of those
documents outside Phase 7 and confirms the stop is *not* refused over it,
the one case `outside_policy_clean`'s existing tests, built before this
fix, never had reason to cover.

One more fact worth stating rather than assuming: `gate_job::key`'s own
fingerprint (`gate_job::fingerprint`) walks only `workspace_paths`'s
admitted entries, never `hook_written_paths` or
`regenerated_document_paths` — a regenerated document changes what a
commit carries, never what a job's key names, the same exemption the
bump's own two root files already have.

### The shape pass joins the floor, as `Step::Shape`

Burn-down 3.3d-1. `cargo lid-rs shape` (0.3.26) already writes each crate's
`docs/intent/shape.md` and exits by `shape.level` (`shape_report::report`,
Shape, below) — six such documents, the shape table, and README §3.7 are
already committed (055a0c7) — but the six documents on disk today were
written by a hand invocation, not by any gate: nothing calls `report` from
`phase`, and the checks README §3.7 and §4.6 describe the pass as gating
(15, 16, 18) do not run at any phase. The fix takes the same shape
`Step::Regen`'s own arrival above already took: one more link in the Phase 7
floor, `Step::Shape`, placed immediately before `Step::Regen` — `[LldChecks,
Check, Clippy, Doc, DocTests, Shape, Regen, LibTests, Package?, SyncCheck,
Mutants]`, then `extra` (`gate`, `mod.rs:1395-1401`). Every other phase's
plan is unchanged — `plan`'s `Phase::One`/`Two`/`Three`/`Four`/`Five` arms
name no `Step::Shape`, for the reason `Step::Regen` names none of them
either: the documents this step writes are staged only at Phase 7 ("Which
crates' documents join the staged set," below), and a phase whose stop
cannot stage a document has no use for the step that writes it.

Unlike the regen, the shape step invokes no cargo at all: the pass builds
nothing, and the hook is `cargo-lid-rs` itself with the `Project` already
loaded, so `run_step`'s new arm calls `crate::shape_report::report(project)`
in-process — the same shape `Step::SyncCheck => sync::check(project)`
already takes beside it, not `Step::Regen`'s `cargo_step` path, and not a
`cargo lid-rs shape` subprocess, which would re-resolve which
`cargo-lid-rs` binary is on `PATH` rather than run the one already
answering this hook call. `args_of(&Step::Shape)` answers nothing, joining
`Step::SyncCheck`, `Step::Mutants`, `Step::Red`, `Step::LldChecks` and
`Step::ForcedEdits` on the enumeration of steps that invoke no cargo
(`every_cargo_step_is_locked`, `mod.rs:2625`, which does not yet name it) —
`EveryCargoStepIsLocked` is unaffected, since it is a rule about `args_of`'s
cargo-invoking arms and this step joins none of them. `job_step`
(`gate_job.rs:696`) gains the same arm every other non-diverted step
already has, delegating straight to `run_step` unchanged, beside
`Step::Regen` and `Step::SyncCheck` in its own match.

The step's failure is `report`'s own `Err` — a malformed
`[workspace.metadata.lid_rs.shape]` table, an unresolvable workspace root,
or a document `report` could not write — and, at whatever level the
manifest configures, a workspace with any finding at `deny`. It refuses the
gate exactly as every other step's failure already does: `execute_with`'s
runner stops at the first one and composes it as `"{step:?} failed: {e}"`
(`ACheckStopsAtTheFirstFailingStep`), with no special-casing of this step's
failure, the same way `Step::Regen`'s is not special-cased either. At the
level this workspace's own manifest carries today, `warn`
(`Cargo.toml:47-49`), `WarnNeverFails` means the step fails only on the
first three causes — a malformed table, an unresolvable root, or a failed
write — never on a finding.

**The consequence this section states plainly rather than leaves implicit.**
A by-hand `cargo lid-rs phase-check 7` now writes six `docs/intent/shape.md`
files afresh and prints every finding the pass sees across the workspace —
on the order of 450 lines today — the same way `Step::Regen` already writes
`docs/intent/trace.md` and the same way a broken build already prints its
own diagnostic to the same channel. A consumer workspace with no
`[workspace.metadata.lid_rs.shape]` table at all reads `AnAbsentLevelIsWarn`
and gets `warn` by default, so its first Phase 7 stop under a binary
carrying this change commits one freshly written `docs/intent/shape.md` per
library member alongside whatever else that stop already commits — never a
refusal, since `warn` never fails.

**Staging what the shape step writes, with no edit outside `phase`.** What
`Step::Regen` already stages is `policy::regenerated_document_paths`'s
Phase 7 arm, `library_member_trace_documents(project)` — one document,
`lid_rs::trace::DOCUMENT` joined under the root, resolved for every one of
`project.library_members()`. The shape step needs the identical walk over
the identical member list for a second, different document, and the
dispatch/work rule gives one answer to two work leaves built the same way:
parameterize the existing leaf rather than duplicate it. `library_member_trace_documents(project)
-> Result<Vec<PathBuf>, String>` is renamed and widened to
`library_member_documents(project, document: fn(&Path) -> PathBuf) ->
Result<Vec<PathBuf>, String>` — a function pointer mapping a member's
manifest directory to that document's absolute path, applied to each of
`project.library_members()`'s directories before the leaf's own
`crate_prefix` makes each answer workspace-relative exactly as it does
today. `regenerated_document_paths`'s Phase 7 arm delegates to a third
leaf, `policy::tolerated_document_paths(project)` (Behaviour, "The fix:
the regenerated documents are tolerated by `outside_policy_clean` at every
phase," above — that section's own residue fix reuses this exact leaf, so
it is specified there rather than twice), which chains two calls: one with
a new, small, private leaf, `policy::trace_document_path(crate_root:
&Path) -> PathBuf`, joining `lid_rs::trace::DOCUMENT` under its argument —
a named function rather than a closure, because a closure capturing
nothing coerces to `fn(&Path) -> PathBuf` exactly as well, but a Shape row
names an item, not an expression, and `trace_document_path` reads there the
same way `shape_report::document_path` already reads beside it (Decisions:
"The document-path arguments `regenerated_document_paths` passes," below)
— and one with `crate::shape_report::document_path` itself, passed by name
and unedited, since its own signature is already exactly `fn(&Path) ->
PathBuf`. Neither call touches a file outside `cargo-lid-rs/src/phase/`: no
constant is added to `shape_report`, and `document_path` is cited, not
changed. A sibling `library_member_shape_documents` was rejected for the
same reason `hook_written_paths` was kept apart from the regen's own
documents when the regen slice landed (Decisions, "The new leaf's shape,
and why `hook_written_paths` is not widened," above): the two facts here
are one fact, not two — the same member list, the same directory-to-path
mapping, only which mapping differs — so a second copy of the walk would be
the second instance of the defect that section already found once.

Two claims are proposed, parallel to the regen's own pair. `TheShapeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor`
(proposed; belongs to `plan`/`gate`, parallel to
`TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor`) names
`Step::Shape`'s position in the floor. `TheRegeneratedShapeDocumentsJoinTheStagedSetAtPhaseSevenOnly`
(proposed; parallel to `TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly`)
names that at Phase 7 each library member's own `docs/intent/shape.md`
joins the staged set, and at every other phase none of those documents do.
Neither existing claim of the regen's own pair is reworded: `TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly`
still says only what it always said, about `docs/intent/trace.md` alone,
even though the function it is cited on now answers a second document too
under the new claim's name — the cascade this leaves behind for the
existing validator that reads that function's answer as trace documents
alone is spelled out in Decisions, "The cascade onto the regen's own
validator," below.

### `min_inputs` reaches the test child, from the manifest

**Amendment 2026-09-23, burn-down 3.1's `phase` half; revised 2026-09-23
after advisory review.** The `validate` half already landed (main `b4d4bae`,
`lld/validate--min-inputs-from-env`): `lid_rs::validate::min_inputs()` reads
`LID_RS_MIN_INPUTS` from the process environment and hands it to
`min_inputs_from`, which answers `MIN_INPUTS` (16) when the variable is
unset (`lid-rs/src/validate/mod.rs:66-97`), and `ubiquitous` passes
`min_inputs()` to `enough_spans` as its third parameter
(`lid-rs/src/validate/mod.rs:509-513`). `lid-rs` cannot write the variable
itself — `Project::setting_node` is `cargo-lid-rs`'s alone, and `lid-rs`
cannot depend on `cargo-lid-rs` without breaking tenet 3 — and
`lid-rs/src/validate/lld.md`'s Deferred item 12 (`:636-657`) names exactly
what this half owes: read `[workspace.metadata.lid_rs.runtime] min_inputs`
and pass it as `LID_RS_MIN_INPUTS` on the steps that run the workspace's lib
test binaries, and validate the one line that document says no test inside
`lid-rs` may exercise — `ubiquitous` calling `min_inputs()` — from outside it
instead.

**The reading path.** `Project::setting_node(key)` (`project.rs:250-256`)
already answers one `[workspace.metadata.lid_rs.<key>]` node as raw JSON,
falling back to `[package.metadata.lid_rs.<key>]` on the root package's own
manifest — the same door `policy::gate_extra` (`policy.rs:259`) and
`shape_report::config_of` (`shape_report/mod.rs:110`) already read through.
`setting_node("runtime")` answers the whole `runtime` table README §7
documents (`README.md:1248-1251`: `level`, `capture`, `min_inputs`); this
change reads one key of it, `min_inputs`, and touches neither of the other
two — `lid-rs` has no reader for `level` or `capture` either, and giving it
one is no part of burn-down 3.1 (`lid-rs/src/validate/lld.md`'s own "What
this amendment does not touch," `:369-374`).

**This workspace's own manifest carries no `runtime` table today, and the
hand commit that adds one must match `MIN_INPUTS`.** `Cargo.toml:42-58` has
`[workspace.metadata.lid_rs]` (`mutation_scope`, `gate_extra`) and
`[workspace.metadata.lid_rs.shape]` (with its own `.slices`) — no
`[workspace.metadata.lid_rs.runtime]` anywhere in it (verified: `grep -n
runtime Cargo.toml` finds nothing). `setting_node("runtime")` therefore
answers `None` on this very workspace today, so this change is inert on its
own gate until the table is added by hand (Deferred, below). That hand
commit is not free to pick any number: `lid-rs`'s own `#[validates]` tests
build hand-made traces sized to the *constant* `MIN_INPUTS` and then call
`ubiquitous(trace, spec)` directly — `ubiquitous_spans`
(`lid-rs/src/validate/mod.rs:1324-1333`), `ubiquitous_traces`
(`:1339-1341`, `trace(ubiquitous_spans(MIN_INPUTS))` paired with one span
short), `the_ubiquitous_rule_decides_a_ubiquitous_claim` (`:1379-1384`) and
`the_ubiquitous_rule_is_satisfied_by_its_three_rules_together`
(`:1471-1494`, `ubiquitous_spans(MIN_INPUTS)` again). `ubiquitous` itself
calls `min_inputs()`, which reads the environment — these tests assume that
call answers exactly `MIN_INPUTS`, on one side a compile-time constant and
on the other a runtime read. `Step::LibTests` runs `cargo test --lib` for
the *whole* workspace, `lid-rs` included, so once a `runtime` table exists
and this change is wired, any configured `min_inputs` other than 16 would
redden every one of those tests — not because the wiring is wrong, but
because they were written against the constant on one side and the real
reader on the other. The hand commit this document defers must therefore set
`min_inputs = 16` explicitly, matching `MIN_INPUTS`, so this workspace's own
gate exercises the reader without reddening `lid-rs`'s own suite; making
those tests read `min_inputs()` instead of the constant, so any configured
value works, is `validate`'s own repair to make, not this document's
(Deferred, below).

**The step set is defined from `args_of` and `run_step`, not enumerated by
hand.** `run_step`'s existing dispatch (`mod.rs:1446-1458`) groups
`Step::Check | Step::Clippy | Step::DocTests | Step::Regen | Step::LibTests |
Step::Package(_)` under one arm calling `cargo_step(project, &args_of(step),
&[])`; `args_of` (`mod.rs:1511-1526`) answers `Step::LibTests` as `["test",
"--lib", "--locked"]` and `Step::Regen` as that exact list with `"--",
"--ignored", "regen"` appended — the two are, on today's source, one compiled
test binary run under two different test-selection filters, not two
different builds. `ubiquitous`'s callers — `#[validates]`-expanded tests
inside `#[cfg(test)]` modules, `lid-rs`'s own ubiquitous fixtures among them
(above) — link into that one binary, so both invocations are "the
workspace's lib test binaries" in the one sense that matters here: whichever
of the two happens to run a test that reaches `ubiquitous`, that test's
process needs to see the same `LID_RS_MIN_INPUTS`. `Step::Check` and
`Step::Clippy` (`cargo check --all-targets`, `cargo clippy --all-targets`)
*compile* the workspace's test targets too — `--all-targets` includes
`--tests` — but *run* none of them: check and lint stop at type-checking and
linting, never executing a test body, so neither is a candidate regardless
of what it compiles. `Step::Doc` and `Step::Package` build no test binary at
all (`args_of`'s own lists: `doc`, `package`). `Step::DocTests` (`["test",
"--doc", "--locked"]`) is excluded on the same structural ground: a doc
example compiles as its own small binary against the crate's public API
alone and never links the crate's own `#[cfg(test)]` module, where
`ubiquitous`'s only callers live — confirmed nothing in `lid-rs`'s public
docs even names `min_inputs`/`ubiquitous`/`enough_spans` (`grep -rn` over
`lid-rs/src/lib.rs` and `README.md`: no result). `Step::Mutants` dispatches
to `mutants::run` (`mod.rs:1452`), whose `run_group` (`mutants.rs:335-347`)
spawns `cargo mutants ...` through
`project.cargo()?.args(group_args(...)).status()` with no `.env()`/`.envs()`
call anywhere on that path — it inherits whatever the parent `cargo-lid-rs`
process's own environment happens to be, not `args_of`/`cargo_step`'s
explicit list, so threading `LID_RS_MIN_INPUTS` through it would mean
widening `mutants::run`'s and `run_group`'s own signatures, a change to
check 12's own machinery this document does not otherwise touch. This is not
a case of nothing depending on the value, though, once the hand commit
above lands: `lid-rs`'s own ubiquitous tests (above) *do* call `min_inputs()`
through `ubiquitous`, and those same tests are what `Step::Mutants`'s own
`cargo mutants` run re-executes per mutant — but under whatever
`LID_RS_MIN_INPUTS` `cargo-lid-rs`'s own process happens to carry (typically
unset, since nothing sets it in an ordinary shell), not under the value
`Step::LibTests` explicitly passes. The two steps could therefore judge the
same tests at different minimums, a gap this document records rather than
closes (Deferred, below).

**Two decisions, one leaf apiece, in `policy.rs` beside `gate_extra`.**
`runtime_table_of(node: Option<Value>) -> Result<Map<String, Value>, String>`
answers the `runtime` table itself: absent is the empty table, an object is
carried as written, anything else is refused naming `runtime` and the value
as written — the identical three-way shape `shape_report::table_of` already
has for `shape` (`shape_report/mod.rs:197-202`), read here rather than
re-derived. `min_inputs_setting(node: Option<&Value>) -> Result<Option<String>,
String>` answers the `min_inputs` key alone: absent is `Ok(None)` — no
configured value, and `min_inputs_from(None)` is left to answer its own
default, so this crate carries no second copy of 16; a positive integer is
carried as its decimal string, `Ok(Some(...))`; anything else — zero, a
negative number, a string, a float, a list — is refused naming
`runtime.min_inputs` and the value as written, the same shape
`shape_report::arms_of` already has for `dispatch_arms`
(`shape_report/mod.rs:228-235`), narrowed from "non-negative" to "positive"
for the reason below.

**`min_inputs_env` answers data; whether that data sets or removes a
variable is a separate leaf's decision — split 2026-09-23 after advisory
review found the merged version unvalidatable.** A third, small leaf turns
`min_inputs_setting`'s answer into the pair `cargo_step` will eventually
need: `min_inputs_env(project: &Project) -> Result<(&'static str,
Option<String>), String>` chains `runtime_table_of(project.setting_node("runtime"))?`
and `min_inputs_setting(table.get("min_inputs"))?`, always pairing the
literal `"LID_RS_MIN_INPUTS"` with the setting — `Some(value)` when one is
configured, `None` when it is not. On its own this answers a fact about the
manifest and nothing about a process: an absent key answers
`("LID_RS_MIN_INPUTS", None)`, a pure data assertion on `min_inputs_env`'s
own return value, checkable with no `Command` in sight. An earlier draft of
this section put the removal claim here and validated it only through the
end-to-end fixture's `Ok`/`Err` flip (below) — found, on review, not to
distinguish the two hypotheses it needed to: a `Step::LibTests` run under a
parent environment that already carries `LID_RS_MIN_INPUTS=16` (exactly
what happens once this workspace's own manifest sets `min_inputs = 16`,
Deferred, below, and `cargo-lid-rs`'s own gate runs its own suite under
that value) would print the identical `Err` at one span whether the absent
key *removed* the variable or merely *added nothing* and left the parent's
`16` inherited — the fixture cannot tell "correctly cleared" from "happened
to already read 16 for an unrelated reason," and no test may set the
parent's own environment to force the distinction (`unsafe`, `set_var`,
under this edition — the same prohibition `lid-rs/src/validate/lld.md:304-310`
already states for a different process). The removal itself therefore needs
its own leaf and its own, spawn-free validator (below); `min_inputs_env`
keeps only the data claim its own body can actually make good on.

**`with_environment`, a new leaf in `mod.rs` beside `cargo_step`, is the one
place `Some`/`None` becomes `.env`/`.env_remove` — and it is checkable
without spawning anything, through `Command::get_envs()`.** The intended
shape: `fn with_environment(mut command: Command, env: &[(&str, Option<&str>)])
-> Command`, one dispatch per entry — `Some(value) => { command.env(key,
value); }`, `None => { command.env_remove(key); }` — returning `command` once
every entry is applied. It lives beside `cargo_step` in `mod.rs`, not beside
the manifest readers in `policy.rs`: it knows nothing of `Project` or TOML,
only of a `Command` and the pairs it is handed, the same separation
`policy.rs`'s readers and `mod.rs`'s runners already keep everywhere else in
this file. `std::process::Command::get_envs(&self) -> CommandEnvs<'_>`
(`library/std/src/process.rs:1214` in the `1.97.1` toolchain source, stable
since 1.57.0 — verified directly against
`~/.rustup/toolchains/1.97.1-aarch64-apple-darwin/lib/rustlib/src/rust/library/std/src/process.rs`,
not recalled from memory) answers exactly the distinction this leaf needs
without running the command at all: its own doc example (`:1205-1212`)
builds a `Command`, calls `.env("TERM", "dumb").env_remove("TZ")`, and
asserts `cmd.get_envs().collect()` equals `[(OsStr::new("TERM"),
Some(OsStr::new("dumb"))), (OsStr::new("TZ"), None)]` — a `.env_remove`'d key
reports as `(key, None)`, a `.env`-set key as `(key, Some(value))`, and a key
never touched at all does not appear in the iterator (`:1191-1193`, "A
`None` value indicates its key was explicitly removed via
`Command::env_remove`. … An empty iterator can indicate that no explicit
mappings were added"). A Phase 5 validation can therefore build a bare
`Command::new("true")`, call `with_environment(command, &[("K", Some("v"))])`
or `with_environment(command, &[("K", None)])`, and assert on
`.get_envs().collect()` directly — no subprocess, no fixture, no `unsafe`
env mutation of any process's own environment. **Claims:**
`AnEnvironmentEntryWithAValueSetsTheVariable` (the `Some` arm, checked
against `get_envs()` answering `(key, Some(value))`) and
`AnEnvironmentEntryWithNoValueRemovesTheVariable` (the `None` arm, checked
against `get_envs()` answering `(key, None)`), both proposed, on
`with_environment`.

**`with_environment`'s own first cell splits correctly under `ShapeAgrees`'s
comma-depth counter — checked, not assumed.** `env: &[(&str, Option<&str>)]`
nests a nested parenthesised tuple inside a slice inside the outer argument
list, and a naive comma split would over-count it into three arguments
instead of two. `top_level_arguments` (`lld_review/mod.rs:1408-1422`) tracks
depth over `<`, `(` and `[` together as one counter, not three, and this
tree already carries a validated case of exactly this shape:
`the_depth_is_one_counter_over_angle_round_and_square_brackets`
(`lld_review/mod.rs:3571-3577`) asserts `top_level_arguments("f: Fn(u8, u8),
pairs: [(u8, u8); 2], held: Vec<(u8, u8)>")` answers three arguments, not
six — `pairs: [(u8, u8); 2]`, a parenthesised pair nested inside a bracketed
type, is exactly `with_environment`'s own `env: &[(&str, Option<&str>)]`
shape. No type alias or restructuring is needed: the Shape row below states
the real, two-argument signature as written.

**`cargo_step` narrows to delegate the decision it no longer makes
(amendment 2026-09-23).** Its signature is `fn cargo_step(project: &Project,
args: &[String], env: &[(&str, Option<&str>)]) -> Result<(), String>`
(`mod.rs:1633`); its body builds the `Command` from `project.cargo()?` and
`args`, then hands it to `with_environment(command, env)` before `.output()`
— the `Some`/`None` dispatch lives entirely in that leaf, so `cargo_step`
makes no match of its own and stays one unit of work: build, apply the
environment, run, capture. `cargo_step` has three call sites, all inside
`run_step` (`mod.rs:1453`, the grouped cargo-step arm's `&[]`; `:1456`, the
`Step::Regen`/`Step::LibTests` arm's `&[(key, value.as_deref())]`; `:1458`,
`Step::Doc`'s `RUSTDOCFLAGS` pair) — no `#[implements]` sits on `cargo_step`
itself, an uncited mechanism leaf both before and after this narrowing, so no
claim is reworded by it. The grouped arm's `&[]` is unaffected in spelling —
an empty slice type-checks against any element type — but its own step list
narrowed (below); `Step::Doc`'s literal carries an explicit `Some(...)`:
`&[("RUSTDOCFLAGS", Some("-D rustdoc::broken_intra_doc_links"))]`. Neither of
the two pre-existing call sites' *behaviour* changed: both only ever set
variables, never remove them, so `Some(...)` around an unconditional literal
was the only edit either needed.

**Zero is refused, and the reason is written where the reader sits.** README
§7 calls `min_inputs` "a floor, not a proof" (`README.md:1944`); a floor of
zero makes `enough_spans(trace, spec, 0)` vacuously true —
`citing(...).len() >= 0` always holds — so `ubiquitous`'s count rule would
pass on a claim no span ever reached, printing a pass while check 24's own
count rule is silently disabled. `min_inputs_from` itself declines this
question on purpose (`lid-rs/src/validate/lld.md:365-368`,
"`LID_RS_MIN_INPUTS=0` is carried as written; whether zero is an acceptable
*configured* value is not this reader's question") — syntax, not policy, is
what it validates, and it hands the policy question forward to whichever
reader owns the TOML key. `min_inputs_setting` is that reader, and it is the
one place in either crate that can refuse a manifest before any test process
ever starts: it is a positive-integer parser, not a non-negative one, and
zero fails it exactly as a negative number or a string does — one clause, not
two.

**Where the refusal surfaces.** `min_inputs_env` is called from `run_step`'s
own new arm, not eagerly from `check` the way `policy::gate_extra` is
(`check`, `mod.rs:1351-1353`) — `min_inputs` shapes no step's own presence in
the plan the way `gate_extra`'s entries do, only the environment of two steps
already in it, so it is resolved when those steps run, the same timing
`Step::Mutants`'s own `mutation_base(project)?` already has inside
`run_step`'s own Mutants arm. `run_step`'s grouped arm narrows to `Step::Check
| Step::Clippy | Step::DocTests | Step::Package(_)`, unchanged in body; a new
`Step::Regen | Step::LibTests` arm resolves `min_inputs_env(project)?` — an
owned `(&'static str, Option<String>)` — and converts it to the borrowed
`&[(&str, Option<&str>)]` `cargo_step` takes with one `.as_deref()` on the
value, inline in the arm's own body: `let (key, value) =
min_inputs_env(project)?; cargo_step(project, &args_of(step), &[(key,
value.as_deref())])`. That conversion is one unit of work, not a decision —
no branch, no dispatch — so it stays inline rather than becoming a fourth
leaf, the same way `Step::Doc`'s arm already builds its own env literal
inline rather than delegating it. A malformed `min_inputs` therefore fails
whichever of Phase 7's own floor steps reaches it first — `Step::Regen`,
immediately ahead of `Step::LibTests` (`gate`, `mod.rs:1406`) — composed by
`execute_with` exactly as every other step's failure already is
(`"{step:?} failed: {e}"`, `ACheckStopsAtTheFirstFailingStep`). No phase
before Seven ever runs `Step::Regen` or `Step::LibTests` (`plan`,
`mod.rs:1376-1383`: Phase One is `[LldChecks, Doc, DocTests]`, Two is
`[Check, ForcedEdits]`, Three and Four are `[Check]`, Five is `[Red]`) — a
malformed setting is invisible until the gate, the same phase README's own
ramp already scopes `min_inputs` to.

**Validating that the wiring reaches a real trace, not only a printed
finding.** `distinct_inputs` cannot be satisfied by a real trace with two or
more citing spans today — no `Traceable` recording method exists yet, so
every span carries the same, empty set of `lid.noun.*` fields, and two or
more identical empty sets are never distinct
(`lid-rs/src/validate/mod.rs:527-532`'s own doc comment: "It cannot be
satisfied by a real trace until a `Traceable` recording method exists").
With exactly one citing span, though, `distinct_inputs` is trivially true —
a single set can never collide with itself (`:538-549`) — so `ubiquitous`'s
answer on a one-span trace collapses to `enough_spans(trace, spec, minimum)`
alone, i.e. `1 >= minimum`, wired through the real `min_inputs()` call and
nothing hand-built. That is the fixture Deferred 12 asks for, and it must
assert the verdict itself rather than read one off a print: `report` answers
`""` — empty — precisely when a claim carries no finding
(`lid-rs/src/validate/mod.rs:710-716`, `finding`; `:736-747`, `report`
filters to `!finding(...).is_empty()`), `capture_around` only `eprintln!`s
when that string is *not* empty
(`lid-rs-macros/src/expand.rs:328-330`, "The printing is here and not in
`report`… The findings do not fail the test: the ramp arrives at
`Ramp::Warn`"), libtest only echoes a passing test's own captured output when
asked to, and `cargo_step` discards a successful child's `stdout`/`stderr`
entirely (`mod.rs:1622-1636`: only the `Err` branch reads them). A satisfied
claim under `min_inputs = 1` would therefore print nothing distinguishable
either way, through either channel — the fixture cannot observe the
contrast by reading text, and must instead make its own `#[test]` fail when
the rule does not hold.

The fixture reuses `phase::fixture` rather than inventing a second synthesis
path (`mod.rs:1833-1912`): `fixture::build` already produces a package `app`
with `lid-rs` as a path dependency (`LidRsSource::Path(lid_rs_checkout())`),
`init`ed and committed on `lld/hello`, cached once behind a `OnceLock`;
`fixture::copy(name)` copies that cached source into a fresh scratch
directory with its own `target/`, so one build of `lid-rs` and its
dependencies is paid once and every copy after it only rebuilds the small
fixture crate itself. `write_claims_module` and the existing
`WARNING_MODULE`/`REWORDED_SPEC` constants (`mod.rs:2191-2216`) are already
the precedent for writing an `#[implements]`-cited function and a
`#[derive(lid_rs::Spec)]` claim into a copy's own `src/hello.rs` and
`src/spec/hello.rs`; `warnings_do_not_fail_phase_twos_check`
(`mod.rs:2217-2242`) is the precedent for then calling `run_step`/`check`
directly against that copy's own `Project` and asserting on the real
subprocess's `Ok`/`Err`. The claim this fixture needs is `#[lid(free)]`,
the same attribute `REWORDED_SPEC` already carries: a claim so marked skips
opener-based pattern detection entirely and is `Pattern::Ubiquitous` by
construction (`lid-rs/src/claim/mod.rs:61`, "The pattern the opener named;
`Pattern::Ubiquitous` for a free claim") — no doc-comment wording to get
right. Its implementing function is called exactly once, captured with
`lid_rs::validate::captured` (`pub fn`, `lid-rs/src/validate/mod.rs:376`),
and the fixture's own `#[test]` asserts
`lid_rs::validate::report(&trace, &[<spec::TheClaim as
lid_rs::Spec>::NAME]).is_empty()` — every item this needs is genuinely
public: `pub mod validate` (`lid-rs/src/lib.rs:13`), `pub fn captured`
(`:376`), `pub fn report` (`:736`), and `pub trait Spec { const NAME: …; }`
(`lid-rs/src/lib.rs:256-261`). A second test, `#[ignore]` and named so its
own name contains `regen`, makes the identical assertion, so
`args_of(&Step::Regen)`'s own `-- --ignored regen` filter selects it too and
`run_step(&fixture_project, None, &Step::Regen)` is exercised the same way.

One copy serves both configured values, on the precedent
`fixture::with_gate_extra` already sets for editing a copy's own manifest
text after `copy` returns (`mod.rs:1971-1979`, replacing a line inside
`[package.metadata.lid_rs]` and reloading the `Project`): write
`[package.metadata.lid_rs.runtime]\nmin_inputs = "1"` into the copy once,
call `run_step(&fixture_project, None, &Step::LibTests)` — `Ok(())`, the
assertion holds at `1 >= 1` — then rewrite the same manifest text to remove
that table, reload the `Project`, and call `run_step` again over the *same*
directory — `Err(...)`, the assertion now fails at `1 >= 16` under the
removed key's default, and the fixture's own `cargo test --lib` subprocess
exits non-zero, which `cargo_step` turns into `run_step`'s `Err`. Neither run
needs a second copy of `lid-rs` built: only the manifest text changes
between them, not `src/`, so cargo's own incremental build carries the
already-compiled test binary across both invocations and only its runtime
environment differs. Both runs are ordinary child processes `cargo_step`
spawns — no `std::env::set_var` on the current process, so none of Phase 5's
own "no test may set `LID_RS_MIN_INPUTS`" prohibition applies here the way it
applies inside `lid-rs` (`lid-rs/src/validate/lld.md:304-310`). This is a
`#[cfg(test)]` unit test inside `cargo-lid-rs/src/phase/mod.rs`'s own test
module, reusing `phase::fixture` exactly as every other test in that module
already does — no file under `tests/`, and no fixture seat this document
needs to invent.

### The free-mark count may never rise

**Amendment 2026-09-23, burn-down 3.5's last part.** Every library member's
own `docs/intent/trace.md` is written by that crate's `#[ignore]`d
`regenerate_trace_document` test (`lid-rs/src/graph/mod.rs:316-327`, selected
by `args_of(&Step::Regen)`'s own `-- --ignored regen` filter), which calls
`graph::write_trace_document`; the same crate's ordinary,
un-`#[ignore]`d `trace_document_is_fresh` test (`lid-rs/src/graph/mod.rs:280-290`)
is check 26 — it asks `graph::trace_is_stale` whether the working tree's copy
still matches what the registry would write today, and fails only on a
mismatch. `document_text`, `section_text` and `ledger_line`
(`lid-rs/src/trace/mod.rs:179-183`, `:197-206`, `:218-221`) render one
`Claims: {controlled} controlled, {free} free, {total} total.` line above
every `## <slice>` heading, and a second one, over every claim the crate
registers, above the sections themselves — `ledger_line`'s own
`format!("Claims: {} controlled, {} free, {total} total.", counts.controlled, counts.free)`
(`:220`) is the exact shape a reader inverts. The Phase 7 floor already runs
`Step::Regen` immediately before `Step::LibTests` (`mod.rs:1406-1407`'s
`gate`, `TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor`), so
by the time `Step::LibTests` runs `trace_document_is_fresh`, the working tree
already holds what `Step::Regen` just wrote: the comparison check 26 makes is
a file compared to itself, and whatever free count a phase's edits produced,
check 26 cannot refuse it — there is nothing left in the tree to disagree
with. No ratchet exists anywhere in this workspace today (`grep -rni ratchet`
over every `.rs`/`.md`/`.toml` file finds nothing) to catch a rise a phase
leaves behind. Burn-down 3.5's earlier stages have already removed
`#[lid(free)]` from every claim `lid-rs`, `lid-rs-macros`, `lid-rs-pipeline`
and `lid-rs-shape` register — counted directly, one line-exact grep per
crate, `find <crate> -name spec.rs | xargs grep -h '^\s*#\[lid(free)\]\s*$' | wc -l`
answers 0 for all four on `main` at `3551796` — while `cargo-lid-rs` still
carries 303 and `xtask` 1 by the same count, both free to grow again the
moment a Phase 2 or Phase 8 edit adds one, with nothing at the gate to say
so.

**Per slice, not per crate — the crate-wide line is never read.** A
crate-wide ceiling would let a claim's mark move from one slice to another
inside the same crate and show no change in the crate's own total; the PO's
own ruling refuses exactly this ("a per-crate total hides a claim moving
between slices"), so the baseline and the comparison are both keyed on the
document's own `## <slice>` sections, never on the whole-document ledger
line `document_text` writes above them (`lid-rs/src/trace/mod.rs:179-183`).
A brand-new slice is held to the same rule as an existing one — its
committed baseline is zero because no section of that name exists at `HEAD`
at all, the identical fact the ratchet already reads for a slice removed
from `HEAD` and re-added, so "a new slice may not start free" needs no
separate mechanism.

**Parsing the rendered document is allowed; a second reading of Rust source
is not, and this is neither.** CLAUDE.md's constraint against parsing Rust
source exists to keep name resolution inside the registry, the one place
`linkme` assembles it; `docs/intent/trace.md` is tool output with one
documented purpose — README's own analogy for check 26 is `cargo fmt
--check` against `cargo fmt` (Decisions: "Where the trace regen runs,"
above) — and nothing this step reads from it resolves a name. The PO's own
ruling allows this on the same ground, on the condition that the line format
is read through one parser leaf rather than re-derived loosely at each call
site; that leaf is `free_marks_by_slice`, below, and it inverts
`ledger_line`'s own `format!` shape exactly rather than approximating it.

**The parser: two leaves, four claims, over the document as plain text — no
uncited branch, on advisory review.** `slice_sections(text: &str) ->
Vec<(String, String)>` splits `text` at each line beginning `## `: the
heading's own remainder, trimmed, is the slice name, and each section's body
is every line up to the next `## ` line or the text's end. Text before the
first `## ` line — the crate-wide header and its own top-level `Claims: …`
line, the identical shape a section's own line takes — belongs to no section
and is never returned; a document with no `## ` line at all answers an empty
list, with no special case written for it. This is a real decision, not
housekeeping — a document has exactly one crate-wide line and, for any crate
with more than one slice, at least one more section line of the identical
shape, and confusing the two would silently attribute a slice's own free
count to the crate's line above it, or the reverse — so it is not left as
uncited mechanism the way a first draft of this row had it, on the same
advisory finding that moved "an absent working copy" (above) off an
unclaimed branch: `slice_sections` cites the claim below directly, since the
branch — heading line, or body line belonging to whatever heading came last —
lives in its own body, and `free_marks_by_slice` (below) cites it a second
time, since that is the leaf a validator can actually call to observe the
effect on a real document. **Claims:** `ASectionsFreeCountIsKeyedByItsOwnHeadingNeverThePreamble`,
proposed, on both — validated over a document with a crate-wide preamble
`Claims: ` line and two `## ` sections carrying two more, all three counts
distinct, asserting the returned map holds the two sections' own counts and
neither the preamble's nor a count attributed to the wrong section.
`free_count_in_section(path: &Path, slice: &str, body: &str) -> Result<u32,
String>` is where the second decision lives: the first line of `body`
beginning `Claims: ` is split on `", "` into three fields, the middle one
stripped of its trailing `" free"` and parsed as `u32`; a well-formed line
answers that count. Anything that does not invert `ledger_line`'s own shape
cleanly — no line beginning `Claims: ` in the section at all, more or fewer
than three comma-separated fields, a middle field not ending `" free"`, or a
prefix that does not parse as `u32` — is refused, naming `path` and `slice`:
a parser that answered zero for a line it could not read would hide exactly
the drift this ratchet exists to catch, the same reasoning the PO's own
ruling states for it directly. **Claims:**
`AWellFormedClaimsLineAnswersItsSlicesFreeCount` and
`AMissingOrMalformedClaimsLineRefusesNamingTheFileAndSlice`, both proposed,
on `free_count_in_section`. `free_marks_by_slice(path: &Path, text: &str) ->
Result<BTreeMap<String, u32>, String>` composes the two —
`slice_sections(text).into_iter().map(|(slice, body)|
free_count_in_section(path, &slice, &body).map(|free| (slice, free))).collect()`
— one unit of work, no branch of its own, and a `BTreeMap` so a later
comparison and a later refusal both read slices in one deterministic order.
A document with no sections collects the empty map from zero iterations,
with nothing written to special-case it. **Claims:**
`ADocumentWithNoSlicesAnswersTheEmptyFreeMarksMap`, proposed, on
`free_marks_by_slice`, over a fixture with no `## ` line in it at all —
distinct from a document with no *working copy at all*, which
`working_document`'s own claim covers (below), not this one.

**The comparison: one small struct, one pure leaf, three claims — the third
added so a `>` mutant cannot survive as a `>=`.** `FreeMarkRise { slice:
String, committed: u32, working: u32 }` is one rise, crate-agnostic — which
crate it belongs to is the caller's own bookkeeping, below, not this value's.
`free_mark_rises(committed: &BTreeMap<String, u32>, working: &BTreeMap<String,
u32>) -> Vec<FreeMarkRise>` walks `working` alone — a slice that only ever
shrinks or disappears is never a rise, so nothing is gained reading
`committed`'s own keys — and keeps a slice whose `working` count is strictly
greater than `committed.get(slice).copied().unwrap_or(0)`, the one clause
that is both "a slice present in both compared by value" and "a slice absent
from `committed` compared against zero" at once: an absent slice is not a
special case this function branches on, it is what `unwrap_or(0)` already
answers for any key `committed` does not hold, whether that absence is a new
slice or a whole document new since `HEAD` (below). Strictly greater is the
whole of the burn-down's own point — a fall must pass, and an unchanged
count is what every slice not touched this gate does, every time — so a
mutant that widened `>` to `>=` would flag every steady slice as risen on
every gate, failing the entire workspace immediately; nothing in the two
claims above forces a validator to include an unchanged or a lowered slice at
all, so a third claim states the negative directly. **Claims:**
`ASlicesFreeCountRisingFromTheCommittedMapIsARise` and
`ASliceAbsentFromTheCommittedMapIsComparedAgainstZero`, both proposed, on
`free_mark_rises`, plus `ACountEqualToOrBelowTheCommittedOneIsNoRise`,
proposed, on `free_mark_rises` — validated by one map pair carrying both an
unchanged slice and a lowered one, asserting the result contains neither,
which a `>=` mutant fails and the first two claims' own validators, each
built around a single risen slice, do not exercise at all.

**The refusal: naming what the PO's own ruling requires, and nothing a rise
did not produce.** `free_mark_rise_line(crate_name: &str, rise:
&FreeMarkRise) -> String` renders one rise's own line, naming the crate, the
slice, the committed count and the new one, in that order — a `diff`-literate
reader's own order, what regressed measured against what. `free_marks_refusal(rises_by_crate:
&[(String, Vec<FreeMarkRise>)]) -> Result<(), String>` is the step's whole
answer over every crate's rises at once: nothing when no crate has one;
otherwise the joined lines of every rise, crate by crate — `red_verdict`'s
own shape (`mod.rs:1844-1854`), "pass when nothing is unvalidated and
nothing is green," read here as "pass when nothing rose." **Claims:**
`NoRiseAnywherePassesTheFreeMarksStep`, proposed, on `free_marks_refusal`;
`AnyRiseRefusesNamingTheCrateSliceCommittedAndNewCounts`, proposed, on both
`free_marks_refusal` and `free_mark_rise_line` — the naming itself is
`free_mark_rise_line`'s own body, and citing it only on its caller would
leave a mutant of the rendering itself outside any validator's reach
(Decisions: "Citing the rendering leaf, not just its caller," below).

**Reading `HEAD`'s copy: one IO leaf, structured on an exit code that
actually distinguishes the two questions git's own text does not.** `git
show HEAD:./<path>`'s exit code cannot tell "absent at `HEAD`" apart from
"no such revision at all" — verified directly: `git show HEAD:./nope.txt`
(a real `HEAD`, an absent path) and `git show badref:./f.txt` (no such
revision) both exit 128 — which is exactly the ambiguity `read_declaration`
(`policy.rs:1352-1356`) and `manifest_at_head` (`mod.rs:1136-1137`) never
have to resolve, because both already know the path exists at `HEAD` before
they ask. This leaf does not know that, so it asks first, structurally, the
way `gate_job::alive` asks `kill -0`'s exit code and never its text
(`gate_job.rs:450-479`): `git ls-tree HEAD -- ./<path>` exits non-zero only
when `HEAD` itself cannot be resolved, and exits 0 with empty output for a
`HEAD` that resolves but holds no blob at that path — verified directly:
`git ls-tree HEAD -- nope.txt` exits 0 and prints nothing, `git ls-tree
badref -- f.txt` exits 128 naming the bad revision. `head_ls_tree(project: &Project,
path: &Path) -> Result<std::process::Output, String>` spawns exactly that,
IO only, its own `Err` reserved for a host that cannot run `git` at all — the
same standing `kill_zero` has beside `liveness_of`. `document_at_head(project:
&Project, path: &Path) -> Result<Option<String>, String>` is the one
decision over what it reads back, three-way the way `gate_job::act` already
is: `HEAD` unresolvable is refused, naming the path and git's own stderr;
`HEAD` resolvable but the path absent answers `None` — the "counts as 0"
half of the PO's own ruling, for a whole document new since the last gate
commit exactly as much as for a slice new within an existing one, since an
absent document parses through `free_marks_by_slice` as the empty string,
which is a document with no sections, which is the empty map, the same path
"a slice absent from `HEAD`" already takes; `HEAD` resolvable and the path
present hands the result of `crate::project::capture(project.git()?.args(["show",
&format!("HEAD:./{}", path.display())]))` back as `Some`, `manifest_at_head`'s
own call generalized from one fixed path to any workspace-relative one,
`./` included for the identical reason `manifest_at_head` keeps it
(`mod.rs:1129-1135`): `Project::git` runs at the workspace root, and a bare
`HEAD:<path>` is relative to the repository's, which need not be the same
directory. Lives in `policy.rs`, beside `read_declaration` and
`trace_document_path` — the other leaves that read a path at `HEAD` or name
where a crate's trace document lives — not in `mod.rs`. **Claims:**
`APathPresentAtHeadAnswersSomeOfItsText`, proposed, on `document_at_head` —
the ordinary case, and the one every real gate run actually takes for every
crate that has ever committed a trace document at all;
`AFileAbsentAtHeadCountsAsNoCommittedTraceDocument`, proposed, on
`document_at_head`; `HeadItselfFailingToResolveRefusesRatherThanAnsweringZero`,
proposed, on `document_at_head` — folding an unresolvable `HEAD` into "zero
free marks everywhere" would let a checkout with no commit at all silently
pass every rise, which is worse than refusing a step that, in this
workspace's own operation, never runs without a `HEAD` to its name. (A
detached `HEAD` is not this case at all and is not an example of it: `HEAD`
still resolves to a real commit when detached, so `git ls-tree HEAD --
./<path>` answers exactly as it would on a branch tip; only a checkout with
no commit ever made — `git init` and nothing since — leaves `HEAD` with
nothing to resolve to.)

**BLOCKER found on advisory review, corrected: a library member can hold no
working-tree trace document at all, permanently, and that is not an error.**
`lid-rs-macros` is a library member — `is_library_kind` (`project.rs:321-323`)
counts `"proc-macro"`, and `library_members`/`has_library_target`
(`project.rs:116-125`, `:309-317`) filter on it — but its own `lib.rs` never
calls `lid_rs::intent_graph!()` at all: only `lid-rs`, `cargo-lid-rs`,
`lid-rs-shape`, `lid-rs-pipeline` and `xtask` do ("Corrected in place,"
above, names the same five), and `lid-rs-macros`'s own claims live in the
companion crate's `spec.rs` under the seat convention this document already
states ("The companion seat's claims file," above) — so no `regenerate_trace_document`
test exists for it to run, `Step::Regen` writes it nothing, and
`docs/intent/trace.md` does not exist under `lid-rs-macros` today (verified:
`find lid-rs-macros -iname trace.md` finds nothing, where `docs/intent/shape.md`
already does). A first draft of this leaf read the working-tree copy with a
required `std::fs::read_to_string`, reasoning that `Step::Regen` "guarantees"
one — true of every crate that calls `intent_graph!()` at all, and false of
one that never does, permanently rather than transiently. That is a
different case from "Corrected in place" above, not the same one under a new
name: the `graph` slice's own history was that *no* crate had a document
*yet*, a gap every crate's regen has since closed; `lid-rs-macros` is a crate
whose regen closes nothing, because it has none to run. Read as written, the
first draft refused every gate outright, on every crate, the moment this
step landed — not a rise, a hard `Err` from a file that will never exist.
**Corrected: an absent working copy is the empty document, the identical
answer `document_at_head` already gives an absent committed one.**
`working_document(project: &Project, path: &Path) -> Result<Option<String>,
String>` reads `std::fs::read_to_string(project.root()?.join(path)).ok()` —
`gate_job::finished`'s own idiom (`gate_job.rs:487-489`) for folding "not
there" into `None` with no separate branch to claim, since the fold is the
read's own natural shape and not a business decision about what to do with a
found file. **Claims:** `AnAbsentWorkingCopyAnswersNoDocumentTheSameAsAnAbsentCommittedOne`,
proposed, on `working_document` — validated directly, no fixture beyond a
directory with no trace document in it at all, and a second time, end to
end, by the step's own fixture test (below) over a real `lid-rs-macros`-shaped
member: a library member present in `project.library_members()` with no
`docs/intent/trace.md` anywhere, committed or working, contributes no rise
and no refusal, only an empty section map.

**The step: one arm, one small composing pair, and where it sits in the
floor.** `crate_free_mark_rises(project: &Project, path: &Path) ->
Result<Vec<FreeMarkRise>, String>` is one crate's own answer:
`policy::document_at_head(project, path)?.unwrap_or_default()` for the
committed text and `working_document(project, path)?.unwrap_or_default()`
for the working one — the two `unwrap_or_default`s are where "a file absent
at `HEAD`," "a file absent from the working tree," and "a slice absent from
either" all become the same fact, not three rules, as above — both parsed by
`free_marks_by_slice` and compared by `free_mark_rises`. Cites
`TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember` (Decisions, "The
`Step::FreeMarks` arm's own claim," below): the step's own end-to-end
fixture test is what actually runs this function, so the citation is one
check 12's mutant plan can reach, not a name attached to a function no
validator of that claim exercises. `free_marks_step(project: &Project) ->
Result<(), String>` is the step's own body: `policy::library_member_documents(project,
policy::trace_document_path)?`, the exact leaf the staged set already reuses
for "every library member's trace document, workspace-relative" (Shape,
above), zipped against `project.library_members()` in the same order
`library_member_documents` already preserves; each pair mapped through
`crate_free_mark_rises`, the result sorted by crate name — `publishers`'s own
`.sort()` (`mod.rs:2384-2388`) is the precedent, so a run that finds more
than one crate risen prints them in the same order every time — and handed
whole to `free_marks_refusal`. Cites the same claim, for the same reason.
Lives in `mod.rs`, beside `run_step` and `Step`: unlike `document_at_head`
and `working_document`, nothing here reads a path itself, and what it
composes is the step's own private mechanism the way `with_environment` is
`cargo_step`'s. `run_step` gains one new arm, `Step::FreeMarks =>
free_marks_step(project)`, citing the same claim a third time — the
established form, `Step::Shape`'s own arm citing `TheShapeStepRunsTheShapeReportOverTheProject`
directly rather than leaving it to a callee — and `args_of`'s own exhaustive
match (`mod.rs:1533`) gains `Step::FreeMarks` beside `Step::SyncCheck`,
`Step::Shape`, `Step::Mutants`, `Step::Extra(_)`, `Step::Red`,
`Step::LldChecks` and `Step::ForcedEdits`: the step invokes no cargo at all.
`gate_job::job_step`'s own exhaustive match (`gate_job.rs:722-738`) gains
`Step::FreeMarks` on the same undiverted list every other non-`Step::Mutants`
step already sits on, delegating to `super::run_step(project, Some(slice),
step)` — the identical addition `Step::Shape`'s own landing made there
("How the shape step runs," above: "`job_step`'s exhaustive match gains the
same delegating arm every other undiverted step already has"). Where the new
free-marks step runs in the floor," below.

**Validators: the pure leaves take inline strings; the arm mirrors
`Step::Shape`'s own end-to-end test.** `free_marks_by_slice`,
`free_count_in_section` and `free_mark_rises` are all validated the way
`top_level_arguments` and `red_verdict` already are — hand-built strings and
maps in the test body, no `Project`, no `Command`, no fixture:
`ASectionsFreeCountIsKeyedByItsOwnHeadingNeverThePreamble`'s own fixture is a
string with one crate-wide `Claims: 9 controlled, 9 free, 18 total.` line
before either `## `, `alpha`'s own `Claims: 1 controlled, 2 free, 3 total.`
and `beta`'s own `Claims: 3 controlled, 4 free, 7 total.` after, asserting
the map holds exactly `{"alpha": 2, "beta": 4}`;
`ACountEqualToOrBelowTheCommittedOneIsNoRise`'s is a `committed`/`working`
pair carrying one slice unchanged and one lowered, asserting the empty
`Vec`. `working_document`'s own claim is validated directly too, no fixture
beyond a directory with no such path in it at all, asserting `Ok(None)`.
`document_at_head` needs a real `git` history, the same reason
`fixture::two_member_workspace` (`mod.rs:2025-2038`) commits one: a fixture
built and committed once, then asked about a path it never wrote at all
(`AFileAbsentAtHeadCountsAsNoCommittedTraceDocument`'s own case, `Ok(None)`)
and about the path it did commit (`APathPresentAtHeadAnswersSomeOfItsText`'s
case, `Ok(Some(text))`, text equal to what was written). The unresolvable-
`HEAD` claim needs a repository with no commit at all, which
`fixture::two_member_workspace` cannot give — it commits once by construction
— so its own fixture is built directly from the two lower primitives that
one composes: `fixture::scratch("free-marks-no-head")` (`mod.rs:1889-1895`)
for the directory, a hand-written minimal `Cargo.toml` and empty `src/lib.rs`
so `Project::load_at` resolves metadata at all, and `fixture::git(&dir,
&["init", "-q"])` (`mod.rs:1878-1887`) with no `commit` call ever made —
`git rev-parse HEAD` and `git ls-tree HEAD` both fail on this tree, verified
directly, so `document_at_head` over it answers `Err`.

The step's own arm is validated the way
`the_shape_step_runs_the_shape_report_over_the_project` (`mod.rs:2580-2604`)
already validates `Step::Shape`'s: over `fixture::two_member_workspace`, with
`owner`'s own `docs/intent/trace.md` written by hand (a bare `##
m\n\nClaims: … free, … total.\n` line is enough; nothing here needs a real
registry) and committed, while `app` is left exactly as `two_member_workspace`
already leaves it — no `docs/intent/trace.md` at all, committed or working —
standing in for `lid-rs-macros` without inventing a third fixture member.
`run_step(&project, None, &Step::FreeMarks)` first asserted `Ok(())` as
built, confirming `app`'s total absence contributes neither a rise nor a
refusal; then `owner`'s working copy edited to a higher free count and the
same call asserted `Err`, naming the crate `owner`, the slice `m`, and both
counts; then edited to a lower or equal count and the call asserted `Ok(())`
again — the fall the burn-down itself is.

**Every claim this change adds is controlled language, none `#[lid(free)]`
— for Phase 2.** The fifteen claims above —
`ASectionsFreeCountIsKeyedByItsOwnHeadingNeverThePreamble`,
`AWellFormedClaimsLineAnswersItsSlicesFreeCount`,
`AMissingOrMalformedClaimsLineRefusesNamingTheFileAndSlice`,
`ADocumentWithNoSlicesAnswersTheEmptyFreeMarksMap`,
`AnAbsentWorkingCopyAnswersNoDocumentTheSameAsAnAbsentCommittedOne`,
`ASlicesFreeCountRisingFromTheCommittedMapIsARise`,
`ASliceAbsentFromTheCommittedMapIsComparedAgainstZero`,
`ACountEqualToOrBelowTheCommittedOneIsNoRise`,
`NoRiseAnywherePassesTheFreeMarksStep`,
`AnyRiseRefusesNamingTheCrateSliceCommittedAndNewCounts`,
`APathPresentAtHeadAnswersSomeOfItsText`,
`AFileAbsentAtHeadCountsAsNoCommittedTraceDocument`,
`HeadItselfFailingToResolveRefusesRatherThanAnsweringZero`,
`TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember` and
`TheFreeMarksStepRunsImmediatelyAfterLibTestsInThePhaseSevenFloor` — all
fifteen — carry no `#[lid(free)]`, the same standing `TheShapeStepRunsTheShapeReportOverTheProject`
already has: a burn-down closing free marks elsewhere would be an odd place
to open fifteen new ones, and none of the fifteen names a claim `Pattern::Ubiquitous`
would apply to in the first place — every one of them is a single mechanical
rule over a value already in hand, the shape `#[lid(free)]` exists to excuse
temporarily, not the shape this ratchet's own claims take.

### The shape finding count may never rise

**Amendment 2026-09-23, burn-down 3.2's shape half — the free-mark half's own
sequel.** `shape_report::document_path(crate_root: &Path) -> PathBuf`
(`cargo-lid-rs/src/shape_report/mod.rs:407-409`) is where every library
member's `docs/intent/shape.md` lives; `document_text`
(`shape_report/mod.rs:579-588`) is what actually assembles one, stitching
`document_for`'s own crate-wide `Rule`/`Findings` table and, only when a
finding exists, its own `- `-prefixed finding lines (`shape_report/mod.rs:420-443`)
to `slice_table_text`'s own per-slice `Slice`/`Level`/`Findings` table
(`shape_report/mod.rs:543-546`) across exactly one blank line — a real
document's own finding lines sit between the two tables, not beside either,
verified directly against a committed one
(`cargo-lid-rs/docs/intent/shape.md`, ninety-four `A` findings, two hundred
seven `B`, ninety `V`, then the finding lines, then the slice table). The
header this ratchet's own parser anchors on is `` `| Slice | Level |
Findings |` ``, followed immediately by its own separator, `` `|---|---|---|`
`` (`shape_report/mod.rs:545`) — `row_line`'s own
`format!("| {slice} | {} | {count} |\n", spelled(level))` (`shape_report/mod.rs:556`)
is the exact row shape a reader inverts, one row per slice the crate holds
or a finding of `outcome` is attributed to (`slice_table_of`,
`shape_report/mod.rs:495-518`), plus a synthetic `(no slice)` row wherever
some finding is attributed to none (`no_slice_row`, `shape_report/mod.rs:562-564`).
`Step::Shape` already runs in the Phase 7
floor, in-process, immediately before `Step::Regen` (Behaviour: "The shape
pass joins the floor," above), so by the time `Step::FreeMarks` — and now
this step — run, the working tree already holds whatever `docs/intent/shape.md`
this gate's own edits produced. Exactly as the trace ledger had no ratchet
before burn-down 3.5's free-mark half landed, `docs/intent/shape.md`'s own
per-slice findings counts have none today: `Step::Shape` itself only refuses
a *denying* level (`ADenyingSliceWithAFindingFailsTheRun`), which most of
this workspace's slices are not configured at, so a phase whose edits raise
a slice's own findings count at `warn` is refused by nothing — the count is
free to climb gate after gate with nothing at the gate saying so, the
identical gap the free-mark half closed for `docs/intent/trace.md`.

**Per slice, never per crate — and never the rule table.** `shape.md`
carries two tables, not one: the crate-wide `Rule`/`Findings` table (`A`,
`B`, `V`, `unparsable`, `unreachable`) and the per-slice
`Slice`/`Level`/`Findings` table beneath it. The ratchet reads the second
alone, for the identical reason the free-mark half reads `## <slice>`
sections and never the trace document's own crate-wide ledger line: a
crate-wide total would hide a finding moving from one slice's own leaf to
another's inside the same crate, which the PO's own ruling for the
free-mark half already refused once and refuses again here on the same
ground. A brand-new slice, or a whole document new since `HEAD`, is held to
the same rule an existing one is: its committed baseline is zero, because no
row of that name exists in the committed table at all — `free_mark_rises`,
reused unchanged (below), already reads absence this way, so nothing new is
written for it.

**Reuse, not duplication — evidence for each call.** The PO's own ruling
asks this change to reuse `policy::document_at_head`, `working_document`,
the rise comparison and the refusal rendering rather than write a second
copy of any of them, deciding case by case, with evidence, whether a name
that reads as free-mark-specific can still carry a shape-findings rise
without any claim's own wording going false.

`policy::document_at_head` and `working_document` (`policy.rs:1376-1387`,
`mod.rs:1749-1751`) are reused exactly as they stand, with no signature
change at all: both already take a bare `Path` and a `Project`, and neither's
own claim — `APathPresentAtHeadAnswersSomeOfItsText`,
`AFileAbsentAtHeadCountsAsNoCommittedTraceDocument`,
`HeadItselfFailingToResolveRefusesRatherThanAnsweringZero`,
`AnAbsentWorkingCopyAnswersNoDocumentTheSameAsAnAbsentCommittedOne` — asserts
anything about what the path's *text* means; each is a fact about presence
and content at a path, true of `docs/intent/shape.md` for exactly the reason
it is true of `docs/intent/trace.md`. `AFileAbsentAtHeadCountsAsNoCommittedTraceDocument`'s
own name says "trace document," a label this change's own second caller
makes imprecise, but its *sentence* — "so a trace document new since the
last gate commit reads every one of its slices as committed at zero" —
states a consequence for one caller, not a universal description the claim
itself asserts; the claim's own shall-statement is `Ok(None)` for a path
`HEAD` does not hold, which stays true call for call. No rename is proposed
for either leaf: a rename of a `pub` item this workspace's own claims
already cite by name is exactly the cost the PO's ruling weighs against
reuse, and neither leaf's wording would turn false by carrying a second
caller.

`FreeMarkRise` and `free_mark_rises` (`mod.rs:1700-1709`, `:1813-1819`) are
reused unchanged too: the struct is already crate-agnostic (Behaviour: "The
comparison," above — "which crate it belongs to is the caller's own
bookkeeping, not this value's"), and the comparison itself reads two
`BTreeMap<String, u32>`s and nothing else — no line of `free_mark_rises`'s
own body, and no word of `ASlicesFreeCountRisingFromTheCommittedMapIsARise`,
`ASliceAbsentFromTheCommittedMapIsComparedAgainstZero` or
`ACountEqualToOrBelowTheCommittedOneIsNoRise`'s own sentences, says "free
mark" rather than "count." `FreeMarkRise`'s own field docs ("The slice's
free count at `HEAD`…") do, and stay slightly imprecise for this caller — a
documentation debt accepted rather than fixed here (Deferred, below), since
fixing it is a doc-comment edit on a `pub` type with no claim of its own to
make false either way, and this change's own budget is the ratchet, not a
naming pass over a type four other slices already cite.

**Found on advisory review: `free_mark_rise_line`'s own rendering cannot be
reused unmodified — its output text, not merely its name, would be false.**
`free_mark_rise_line(crate_name: &str, rise: &FreeMarkRise) -> String`
(`mod.rs:1824-1829`) renders
`"{crate_name}: slice `{}` free marks rose from {} at HEAD to {} in the
working tree"` — literal words, not a label alone. Handed a shape-findings
rise unmodified, this reads "owner: slice `phase` free marks rose from 100
at HEAD to 109 in the working tree" for a slice whose *shape findings*, not
its free marks, rose — a false sentence in a gate's own refusal, not merely
an imprecise name a doc comment carries. Neither of the two claims already
on this leaf and on `free_marks_refusal` (`mod.rs:1835-1841`) —
`NoRiseAnywherePassesTheFreeMarksStep`,
`AnyRiseRefusesNamingTheCrateSliceCommittedAndNewCounts` — asserts the word
"free marks" itself; both name only "the crate, the slice, the committed
count and the new count," so **both functions gain one `noun: &str`
parameter, spliced into the same format string in the same place, rather
than a rename**: `free_mark_rise_line(crate_name: &str, rise: &FreeMarkRise,
noun: &str) -> String` and `free_marks_refusal(rises_by_crate:
&[(String, Vec<FreeMarkRise>)], noun: &str) -> Result<(), String>`, the
latter passing `noun` straight through to the former at its one call site.
This is not the rename-and-alias machinery Phase 8 reserves for a claim's
own name (Decisions, "The companion seat's claims file," above, has the
general rule) — neither function's name changes, neither claim's name
changes, and both keep every existing citation; only a parameter is added,
exactly as `min_inputs_env`'s own landing widened `run_step`'s combined arm
without renaming it (Shape, above). `free_marks_step` (`mod.rs:1718-1728`)
passes `"free marks"` at its own call, unchanged in every other respect;
this change's own `shape_counts_step` (below) passes `"shape findings"`.

**This widening carries no new claim, and Phase 3 lands it complete, not
`todo!()`'d.** Unlike `gate`'s own floor literal (Decisions, "`gate()`
returns to `todo!()`," below), nothing about `free_mark_rise_line` or
`free_marks_refusal` is red for this change to make green later: both
already have a working body, both already pass their own two claims, and
the widening changes neither claim's own wording, only the signature and
the format string each renders — a pure signature cascade, the same kind
`min_inputs_env`'s own landing already made across `run_step`'s combined
arm without opening a red set of its own. Phase 3 therefore edits both
signatures and both bodies in the same commit as the layer-0 skeleton, and
updates every existing call site in the same commit, so nothing already
gated regresses through the window before Phase 6: the production call
inside `free_marks_step` (`mod.rs:1727`) and six test call sites
(`mod.rs:2974`, `:2984`, `:2987-2989`, `:2997-2998`, `:3029`, `:3043`) —
seven in all — each gain the literal `"free marks"` argument. Both existing
validators — `any_rise_refuses_naming_the_crate_slice_committed_and_new_counts`
and `no_rise_anywhere_passes_the_free_marks_step` (`mod.rs:2970-2999`) — stay
green throughout, and neither assertion itself changes, since neither ever
tested for the word "free marks" — only for the crate, the slice, and the
two counts, which the widened line still names in the same order.

**Whether the synthetic `(no slice)` row counts as a slice for this ratchet:
yes, un-special-cased, by the same reading that keeps the crate-wide
preamble out.** `no_slice_row` (`shape_report/mod.rs:562-564`) writes a row
named literally `(no slice)` wherever some finding is attributed to none;
nothing above reads a row's own name to decide whether it belongs in the
map, only which *table* it sits in — `shape_slice_rows` (below) is anchored
on the `Slice`/`Level`/`Findings` header, not on any row's own text, so
`(no slice)`'s row parses exactly as any named slice's does and joins the
map under that literal key. This is deliberate, not an oversight left for
Deferred: filtering it out by name would be a second reading of what a row
means beyond which table it belongs to, the reading `CLAUDE.md`'s own
constraint against a second name-resolution pass already warns against in
spirit, and an unattributed finding's own count rising is not a fact this
ratchet should let through unratcheted — it is still a real regression in
what the shape pass found, homeless or not.

**The parser: two new leaves and one composing function, over the document
as plain text — four claims, none reachable except through its own
header.** `shape_slice_rows(text: &str) -> Vec<&str>` finds `text`'s own
`` `| Slice | Level | Findings |` `` header line, immediately followed by
its own `` `|---|---|---|` `` separator (`shape_report/mod.rs:545`), and
returns every line *after that separator*, in order, up to the first line
that does not itself begin with a pipe, or the text's end — never the
crate-wide `` `| Rule | Findings |` `` table above it, whose own header
shares the word "Findings" but neither "Slice" nor a three-cell row shape,
and never a row of a document that carries no such header-and-separator
pair at all, which answers the empty list with nothing special-cased. This
is a real decision, not housekeeping, on the same advisory-review ground "an
absent working copy" and "a section's own heading" already stand on above: a
naive scan for any line shaped like a pipe row, without anchoring on the
header, would pick up the rule table's own two-cell rows too, which the
second parser leaf below would then have to refuse as malformed rather than
never seeing at all — wrong for a reason the header anchor makes unnecessary
to reach. **Landed differently at Phase 7, on a check 12 finding:** the
stop condition tests only that a line *begins* with a pipe, not that it
both begins and ends with one — the ends-with half was unobservable (an
`&&`-to-`||` mutant of it survived) and, worse, harmful: a malformed row
missing its closing pipe would have silently ended the table under the
original rule, dropping every count after it, where the landed rule instead
hands that row on to `shape_finding_count` (below), which refuses it by
name. **Claims:** `TheShapeSliceTableIsFoundOnlyUnderItsOwnHeaderNeverTheRuleTable`,
proposed, on `shape_slice_rows` and, so a mutant of the composing function's
own body is reachable through more than the empty-map case alone, on
`shape_counts_by_slice` (below) too — validated over a document holding both
tables, asserting the returned rows, and the map `shape_counts_by_slice`
answers from them, are exactly the slice table's own and none of the rule
table's; `ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap`, proposed,
on `shape_slice_rows` and on `shape_counts_by_slice` — validated over the
empty string and over a document holding only the rule table, both
answering the empty map.

`shape_finding_count(path: &Path, row: &str) -> Result<(String, u32),
String>` is where the second decision lives: `row` trimmed of its own
leading and trailing pipes, split on the pipe that remains, each cell
trimmed — exactly three cells answers the first as the slice and the third
parsed as `u32`; anything else — not exactly three cells, or a third that
does not parse — is refused, naming `path` and the row's own first cell,
which a row beginning with a pipe (`shape_slice_rows` never hands this leaf
anything else) always has, since `str::split` on any text, the empty string
included, never yields zero pieces — there is no "the row carries no first cell"
branch to write, and none is claimed. Mirrors `free_count_in_section`'s own
refusal shape (Behaviour: "The parser," above) rather than answering a count
of zero for a row it could not read, which would hide exactly the drift
this ratchet exists to catch. **Claims:**
`AWellFormedShapeTableRowAnswersItsSlicesFindingsCount`, proposed, on
`shape_finding_count` — validated over a well-formed row with a multi-digit
count and a zero count each; `AMalformedShapeTableRowRefusesNamingTheFileAndSlice`,
proposed, on `shape_finding_count` — validated over a row with two cells,
four cells, and a non-numeric third cell, each refused naming the path and
the row's own first cell.

`shape_counts_by_slice(path: &Path, text: &str) -> Result<BTreeMap<String,
u32>, String>` composes the two — `shape_slice_rows(text).into_iter().map(|row|
shape_finding_count(path, row)).collect()` — one unit of work, no branch of
its own, a `BTreeMap` so a later comparison and refusal both read slices in
one deterministic order, the identical reason `free_marks_by_slice` collects
into one. Unlike `free_marks_by_slice`, which cites only its own two
parser-level claims, `shape_counts_by_slice` cites three:
`TheShapeSliceTableIsFoundOnlyUnderItsOwnHeaderNeverTheRuleTable` and
`ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap` (both above), plus
`TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument` (The
step, below) — found on a real `cargo mutants` run against an earlier draft
of this function, whose empty-map claim alone left a mutant of the
non-empty, well-formed path unreachable: check 12 plans a mutant's
validators from the mutated function's own citation list, and a citation
list of one empty-document claim gives it only the empty-document fixture
to run. The added citations widen that pool to the both-tables fixture and
the step's own end-to-end test, each of which exercises the composing
function's non-empty path from a different angle, mirroring "A narrow
citation narrows the mutant plan" (a prior slice's own finding). Lives
in `mod.rs`, beside `run_step` and `Step`, the same private-mechanism
standing `free_marks_by_slice` already has.

**The step: one arm, one small composing pair, reusing the comparison and
the widened refusal — and where it sits in the floor.**
`crate_shape_count_rises(project: &Project, path: &Path) ->
Result<Vec<FreeMarkRise>, String>` mirrors `crate_free_mark_rises` exactly,
`shape_counts_by_slice` standing in for `free_marks_by_slice`:
`policy::document_at_head(project, path)?.unwrap_or_default()` for the
committed text, `working_document(project, path)?.unwrap_or_default()` for
the working one, both parsed by `shape_counts_by_slice` and compared by the
reused, unchanged `free_mark_rises`. `shape_counts_step(project: &Project)
-> Result<(), String>` mirrors `free_marks_step`:
`policy::library_member_documents(project, crate::shape_report::document_path)?`
— the exact leaf and the exact document-path function `tolerated_document_paths`
already chains for the staged set (`policy.rs:865-868`) — zipped against
`project.library_members()` in the same order, each pair mapped through
`crate_shape_count_rises`, sorted by crate name, handed to
`free_marks_refusal(&rises_by_crate, "shape findings")` — the one call site
in this whole change that supplies the literal noun the widening in
Behaviour above exists to carry, and the claim below states it by name
rather than leaving "which noun" to a reader's inference: **when
`run_step` runs `Step::ShapeCounts` over a project, every library member's
committed and working `docs/intent/shape.md` are compared per slice — each
crate's own `Slice`/`Level`/`Findings` table, never its rule table above it
— and the step answers `free_marks_refusal`'s own result, naming any rise's
crate, slice, committed count and new count as shape findings, never as
free marks.** Both new functions cite
`TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument`,
proposed, reachable through the step's own end-to-end fixture test alongside
`run_step`'s new arm, `Step::ShapeCounts => shape_counts_step(project)` —
the identical form `Step::FreeMarks`'s own arm already takes. The "as shape
findings, never as free marks" clause is not decoration: the step's own
end-to-end test (Validators, below) asserts the refusal's line equals
`free_mark_rise_line("owner", &rise(…), "shape findings")` exactly, not
merely that it names the right crate, slice and counts, so a
`shape_counts_step` that passed `"free marks"` by copy-paste, or dropped the
argument to call a stale two-parameter signature, fails this claim's own
validator directly rather than a separate one nobody wrote. `args_of`'s
exhaustive match (`mod.rs:1560`) gains `Step::ShapeCounts` beside
`Step::SyncCheck`, `Step::Shape`, `Step::FreeMarks`, `Step::Mutants`,
`Step::Extra(_)`, `Step::Red`, `Step::LldChecks` and `Step::ForcedEdits`: the
step invokes no cargo at all. `gate_job::job_step`'s own exhaustive match
(`gate_job.rs:722-738`) gains `Step::ShapeCounts` on the same delegating
list every other undiverted step already sits on, the identical one-line
addition `Step::FreeMarks`'s own landing made there.

Placed immediately after `Step::FreeMarks` in the floor: `[…, Shape, Regen,
LibTests, FreeMarks, ShapeCounts, (Package), SyncCheck, Mutants, …]`. The
dependency this step has on a freshly written working copy is satisfied the
moment `Step::Shape` has run once, earlier in the same floor, not only when
this step sits immediately behind it — the identical fact
`TheFreeMarksStepRunsImmediatelyAfterLibTestsInThePhaseSevenFloor`'s own
placement already rests on for `Step::Regen`'s write, satisfied long before
`Step::FreeMarks` runs. Running this step immediately after `Step::Shape`
instead — the other placement the burn-down plan named — would insert a
step between `Step::Shape` and `Step::Regen`, falsifying
`TheShapeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor`'s own
sentence for no gain the freshness requirement needs; immediately after
`Step::FreeMarks` asks nothing of that claim at all, and groups the
workspace's two ratchets together, cheapest-first, ahead of the package,
sync and mutation steps, the identical "a rise is a few git reads and a text
parse, cheaper than a tarball build or a quarter-hour mutation run"
reasoning "Where the free-marks step runs in the floor" (Decisions, above)
already gives for its own placement. **Claims:**
`TheShapeCountsStepRunsImmediatelyAfterTheFreeMarksStepInThePhaseSevenFloor`,
proposed, on `plan`/`gate`, alongside the three existing "immediately
after/before" claims this floor already carries.

**Validators: the pure leaves take inline strings; the arm mirrors the
free-marks step's own end-to-end test.** `shape_slice_rows`,
`shape_finding_count` and `shape_counts_by_slice` are validated the way
`slice_sections` and `free_count_in_section` already are — hand-built
document strings in the test body, no `Project`, no fixture.
`crate_shape_count_rises` and `shape_counts_step` need no fixture of their
own beyond the reused `free_mark_rises`; the step's own arm is validated the
way `the_free_marks_step_runs_the_ratchet_over_every_library_member` already
is (`mod.rs:3014-3045`), one step further to exercise the noun by name — over
`fixture::two_member_workspace`, `owner`'s own `docs/intent/shape.md` written
by hand with a `Slice`/`Level`/`Findings` table carrying one slice's count,
committed, `app` left exactly as the fixture leaves it with no shape
document at all, standing in for a library member with none.
`run_step(&project, None, &Step::ShapeCounts)` asserted `Ok(())` as
committed; then, once the working copy's count is edited upward, asserted
`Err` equal to `free_mark_rise_line("owner", &rise("m", 2, 5), "shape
findings")` exactly — not merely `in_order`'s own looser check, which a
`free_marks_step`-copied body that hard-codes `"free marks"` would also
pass — so this one assertion is what actually distinguishes "the widening
reached this call site" from "it did not"; then `Ok(())` again once the
count is edited back down or left unchanged, the fall the burn-down itself
is; then, mirroring the free-marks test's own last step, `app` gains a
working copy with findings in a slice `HEAD` never saw while `owner` rises
again, and the refusal's lines are asserted equal to
`[free_mark_rise_line("app", &rise(…), "shape findings"), free_mark_rise_line("owner",
&rise(…), "shape findings")]` in that order — both crates risen, sorted by
crate name, the same fact `crate_shape_count_rises`'s own sort exists to
guarantee.

**Every claim this change adds is controlled language, none `#[lid(free)]`
— for Phase 2.** The six claims above —
`TheShapeSliceTableIsFoundOnlyUnderItsOwnHeaderNeverTheRuleTable`,
`ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap`,
`AWellFormedShapeTableRowAnswersItsSlicesFindingsCount`,
`AMalformedShapeTableRowRefusesNamingTheFileAndSlice`,
`TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument` and
`TheShapeCountsStepRunsImmediatelyAfterTheFreeMarksStepInThePhaseSevenFloor`
— carry no `#[lid(free)]`, the same standing the free-mark half's own
fifteen claims already have: a burn-down closing free marks elsewhere is no
place to open new ones, and none of the six names a claim
`Pattern::Ubiquitous` would apply to — each is a single mechanical rule over
a value already in hand.

### Bounding the synchronous channels

**Two more channels hand an agent a capture with no bound at all, and the
detached one already shows the fix.** `poll_refusal` (`mod.rs:821`) bounds
Phase 7's own detached verdict through `gate_job::bounded_output` before
it ever reaches `refusal_for`. Two others do not: `checked`
(`mod.rs:1231-1241`), the synchronous `phase-check <n>` refusal every
phase from One to Five still runs, hands `refusal_for` `text.trim()`
whole at its own last line, `mod.rs:1240`; `clippy_verdict`
(`mod.rs:1290`), handed to the agent as `additionalContext` on *every*
edit, returns its diagnostics whole. Deferred item 22 named both gaps and
closed neither — the routing question it left open, where a synchronous
check's whole capture would live with no `JobKey` to write one under, is
what this section answers, and what it declines to answer is named below
rather than left implicit.

**Measured, and asymmetric — the two channels do not carry the same
evidence.** The same 15-call-site break (a parameter added to
`run_step`, then reverted) was run through both channels directly, not
assumed to behave alike. `clippy_output`'s own command, `cargo clippy
--all-targets -- -D warnings`, filtered by `is_progress`'s exact prefix
list — the per-edit channel's own path, and no other — gave 12,606 raw
bytes, 12,379 once filtered, across 16 error lines: **over the 8 KiB
bound**, a demonstrated case. The same break through `checked`'s own
command, `cargo run -p cargo-lid-rs -- phase-check 3 --slice phase` — the
per-stop channel's own path — gave 1,745 bytes (0 stdout, 1,745 stderr):
**under the bound, comfortably**. An earlier draft of this section
attributed the 12.4 KB figure to `phase-check 3`; that was backwards, and
is corrected here against the two commands actually run, not carried
forward. The two channels diverge for a structural reason, not a
coincidental one: `plan()` (`mod.rs:1336-1344`) gives Phases One through
Five `Step::Check`, `Step::Red`, or the doc steps; `Step::Clippy`
(`mod.rs:1363`) appears only inside `gate()`, Phase 7's own floor. The
synchronous path this section bounds never runs clippy at all, so its
own worst case is a compile error's own text, shorter and plainer than a
whole-workspace lint report.

The per-stop channel's only evidence of a larger capture is Deferred
item 22's own figure — a *different*, 47-call-site break, measured for
that item and not reproduced by this amendment: 29,389 bytes at
`phase-check 3`, 29,457 at `phase-check 5`. That figure is real but is
carried here labelled as what it is — an older, larger, unreproduced
break's own number — not implied to be a fresh case matching today's
measurement, and it is not comparable break-for-break with the
15-call-site figures above. So the honest position is asymmetric: the
per-edit channel has a demonstrated case over the bound; the per-stop
channel does not, and rests on an unreproduced older figure for the
possibility that one exists. Both channels are bounded anyway, because
both are unbounded *by construction*, independent of which one has shown
a case today (Why unbounded-by-construction is the actual argument,
below).

Both figures sit one and two orders of magnitude below the 1.3 MB
capture that actually killed a worker. **Squaring "not that incident
again" with Deferred item 22's own "the shape is proven harmful, not
merely feared":** both are true of different moments of the same path.
When item 22 was written, Phase 7's own gate still ran synchronously
through this same `checked`, so the 1.3 MB capture — the only actual
proof this shape has ever produced harm — was a case of exactly this
gap, not a different one; "A `Done(Err(..))` must not carry what the
file already holds" (above) is what moved Phase 7 off this path. What
remains on it, Phases One through Five's own compile-error payloads, has
never been measured anywhere near that magnitude, which is item 22's own
distinction too ("the measured 29 KB is a margin for those phases
specifically… not evidence the shape is safe in general"). This
section's "not a crisis" is about the residue left once Phase 7's own
payload moved off, not a claim that the incident never happened.
Bounding the residue anyway closes a construction flaw, not a crisis,
and a Deferred item that overstates its own evidence is exactly the
defect class this slice has spent the night correcting, so this section
does not argue from either figure as if it were larger, or as fresh, as
it is.

Latency was also measured and is not the reason, though the two
measurements of it disagree and both are recorded rather than left to
silently contradict each other: this slice's own original Decisions row
("Per-edit check," below) measured `cargo clippy --all-targets -- -D
warnings` at 0.29 s after one small edit, early in this workspace's own
life; measured here, 2026-09-16, over today's much larger workspace, the
same command costs 3 s warm with nothing touched, 4 s after touching one
source file, 3 s on a second consecutive touch, about two minutes across
a thirty-edit run. The two are not in tension once dated and scoped: a
whole-workspace clippy run scales with the workspace, not with the
edit, and this workspace has grown by roughly an order of magnitude
since the earlier figure was taken. Recorded so the next reader does not
re-measure it looking for an argument this section does not make, and
does not read the older figure as still current (Decisions: "Per-edit
check," below, marks it superseded for a whole-workspace run).

**Why unbounded-by-construction is the actual argument.** Both channels
have no ceiling at all, regardless of which one has a demonstrated case
today: a pathological break — a widely used type, a trait with many
implementers — can produce hundreds of error lines with nothing in
`checked` or `clippy_output` to stop the whole thing from reaching the
agent. The per-edit channel makes this worse than a one-time cost: the
very cascade that is fixing a break re-triggers `hook_post_edit` on
every edit inside it, so the same unbounded diagnostics are re-delivered
on every one of those edits — the agent's own context is spent fastest
exactly when the fix needs the most room to work in. This is the same
shape "A `Done(Err(..))` must not carry what the file already holds"
(above) closed for the detached channel; this section closes it for the
two it did not reach, on construction grounds rather than on the
strength of a number either channel has produced today.

**One limit, reused, not invented.** `gate_job::bounded_output`'s
existing tail is `last_bytes`, cutting the last `TAIL_BYTES` (8 KiB) of a
string back to a character boundary. Neither of this section's two
channels has a `JobKey`, so neither can produce `bounded_output`'s own
closing line — there is no `result_path` to name. What both channels
*can* reuse is `TAIL_BYTES` itself, as one total budget rather than a
tail-only one: `last_bytes` widens to take its own count
(`last_bytes(text: &str, n: usize) -> &str`), unchanged in effect for
`bounded_output`'s own call (`last_bytes(&output[boundary..],
TAIL_BYTES)`), and a new, symmetric `first_bytes(text: &str, n: usize)
-> &str` cuts *back* from position `n` to the nearest character boundary
at or before it — the mirror of `last_bytes`'s own direction, not a
forward scan past `n`: `last_bytes` moves its start point *later* to
stay within `n` bytes of the end, so shrinking is what moving forward
does there; `first_bytes` must move its end point *earlier* to stay
within `n` bytes of the start, so shrinking is what moving *back* does
here — a forward scan past `n` looking for a boundary would grow what it
keeps instead of shrinking it, which is not the guarantee either
function exists to give. `gate_job::bounded_text(text: &str) -> String`
is the new keyless primitive both new call sites use: `HEAD_BYTES`
(`TAIL_BYTES / 4`, 2 KiB) kept from the front through `first_bytes`, the
remaining `TAIL_BYTES - HEAD_BYTES` (6 KiB) kept from the back through
the widened `last_bytes` — one limit, `TAIL_BYTES`, split rather than
duplicated, and no new size chosen from nothing.

**The budget bounds kept text, not the function's own output.**
`bounded_text`'s elision marker sits *on top of* `HEAD_BYTES` and
`TAIL_BYTES - HEAD_BYTES`, not inside either, so its output for any input
over the threshold is `HEAD_BYTES` plus the marker plus `TAIL_BYTES -
HEAD_BYTES` bytes — a few dozen bytes longer than `TAIL_BYTES` itself,
and, for an input only a little over the threshold, longer than the
input it replaced. This is not a looseness this section invents:
`bounded_output` already works this way unconditionally, appending its
own footer — `WHOLE_CAPTURE_AT` plus a path — to every output regardless
of size, so a trivially short failing step's output already comes back
longer from `bounded_output` than it went in, on every call, not only
near a threshold. `bounded_text` is looser only in the narrow band just
over its own threshold; `bounded_output` is loose on every input; the
difference in `bounded_text`'s favour is that it has a true no-op path
below the threshold at all, which `bounded_output` does not.

**Head and tail, because a compile break's actionable line is at the
front.** `bounded_output`'s own tail-only shape is right for what it
bounds: every marker `check_of_output` looks for — a denied lint's name,
"is not red," "survived" — is written where the failing tool reports its
own verdict, the last thing it writes, so keeping only the tail keeps the
part that matters and costs nothing at the front. A compile break is the
opposite case for the two channels this section bounds: rustc's *first*
error is the one a reader fixes, and the tail carries only the count and
the "could not compile" line — useful for knowing how much is left, not
for knowing what to fix first. Keeping both ends is what a synchronous
check's own failure needs that a step's own verdict-shaped failure does
not. Between the two kept ends, `bounded_text` splices an elision marker
naming how many bytes it cut — not a bare gap, because an agent reading a
capture that simply stops mid-line has no way to tell a truncated answer
from a complete one, which is exactly the property `bounded_output`'s own
closing line gives its callers today by naming a path; this one gives it
by naming a count instead, since there is no path to name. `bounded_text`
is a no-op when the text already fits the combined budget — nothing
elided, no marker, and the two ends are not sliced from a text short
enough that they would overlap — which is its own decision, not a side
effect of `first_bytes`/`last_bytes` alone: a text at or under
`TAIL_BYTES` returns unchanged, and a text over it is cut at both ends
with the marker between them, two arms of one dispatcher, not a leaf
with a branch in it, and a mutant collapsing either arm into the other
must fail independently (Decisions, below). One caveat the two-arm split
does not by itself cover: the only real decision either `first_bytes` or
`last_bytes` holds is where a character boundary actually falls, and no
claim states that by name — a boundary mutant dies only if `bounded_text`'s
own two validators use a fixture whose cut point lands inside a
multi-byte character, not an all-ASCII one, so Phase 5 must write at
least one such fixture for either arm's validator to be worth anything
against it.

**What `checked`'s own captures expose to `check_of_output`, checked
rather than assumed.** The synchronous path never runs clippy (above),
so a `checked` failure carries no `clippy::` lint name at all; a Phases
One-through-Four compile error correctly falls through `refusal_for`'s
own fallback, "No gate row names this failure: it is a plain compile or
test error" — the right answer for a compile error, not the
misclassification it would be for a clippy or red-run failure (A
`Done(Err(..))` must not carry what the file already holds, above,
names that exact failure mode for the detached path, which does carry
clippy and mutation output). Phase Five's own `Step::Red` is the one
case that can produce a marker `check_of_output` looks for, and it is
narrower than it first appears: `red_verdict` (`mod.rs:1779`) writes
exactly *one* occurrence of `"is not red"`, inside its own fixed prefix
— `format!("phase 5 is not red:\n  {}", problems.join("\n  "))` — not
once per unvalidated claim or green validation the way the problem list
that follows it is. `main`'s own error path is a bare `eprintln!(
"{message}")` (`main.rs:12`) with nothing ahead of it, so the marker
sits at byte 8 of the captured text regardless of how long the problem
list that follows it grows. `bounded_text`'s head (`HEAD_BYTES`, 2 KiB)
keeps this marker with enormous margin no matter how many claims are
unvalidated; the exposure a marker-drop could create for this channel is
not spread through the output the way it would be for a clippy report,
and is smaller than it might look without reading `red_verdict`'s own
source directly.

**Where the bound is applied, and why not inside `refusal_for`.**
`poll_refusal` already bounds its own output through
`gate_job::bounded_output` *before* calling `refusal_for`. `checked`'s
own failure is composed by a new leaf, `synchronous_refusal(project,
phase, crates, text: &str) -> String`, which bounds `text` through
`gate_job::bounded_text` before calling `refusal_for` the same way —
`checked`'s own last line becomes `.ok_or_else(|| synchronous_refusal(
project, phase, crates, text.trim()))` — and `synchronous_refusal` is
the seam a Phase 5 fixture drives directly, with a string built for the
purpose rather than a real subprocess capture, exactly as `poll_refusal`
is already driven with a fixture `output: &str` rather than a real
detached child (Shape, below). `clippy_verdict` bounds its own returned
diagnostics through the same function, with no `refusal_for` involved at
all — a channel `refusal_for` never touches, so an inside-`refusal_for`
bound could not have reached it regardless.

Bounding once, inside `refusal_for` itself, was considered and
rejected — not because the two budgets collide (they do not; the row
below shows a second bound stacked on `bounded_output`'s own output is
nearly harmless), but because `refusal_for`'s own gated claim,
`ARefusalCarriesTheOutputTheRuleAndThePermittedMoves` ("the refusal's
reason shall be, in order, the failing step's output…"), already names
what `refusal_for` does with the `output` it is handed. Changing that
body to bound `output` itself, rather than trusting each caller to have
already bounded it, changes what "the failing step's output" means for
every existing caller at once — `poll_refusal` included — which is a
rewording of an already-gated claim, not a documentation fix in place
(the companion-seat precedent, Decisions, above, is the test this
document already uses to tell the two apart, and this fails it: the
claim's existing validator would still pass unchanged, but the sentence
beside it would stop describing what the body does for a caller that
had already bounded its own output before handing it in). Bounding at
each call site instead touches no existing claim: `refusal_for`'s own
body, and the claim beside it, are exactly what they were before this
section, for every caller old and new. `clippy_verdict` was never a
candidate for the inside-`refusal_for` alternative regardless — it does
not call that function, which is this decision's own independent second
leg, needing no arithmetic at all.

**The arithmetic for the rejected alternative, checked rather than
assumed — and corrected from an earlier draft's wrong conclusion.** Had
the bound moved inside `refusal_for`, `bounded_output`'s own
already-bounded output would pass through `bounded_text` a second time
on every Phase 7 poll. That output is: a short header (a step's `Debug`
name plus `" failed: "`, well under 100 bytes), then `bounded_output`'s
own last-8-KiB tail, then a closing line — `WHOLE_CAPTURE_AT` (38 bytes,
counted directly from the constant rather than estimated) plus a
`target/lid-rs/gate/<hash>/result.json`-shaped path — comfortably under
8.4 KB in total. `bounded_text`'s own combined budget is `TAIL_BYTES`
itself, 8 KiB, smaller than that ~8.4 KB total — but the closing line
sits at the very *end* of the string, well inside the last 6 KiB
(`TAIL_BYTES - HEAD_BYTES`) `bounded_text`'s own tail keeps, with
several kilobytes of the kept tail to spare before reaching it. A second
application would not clip the closing line at all: it would elide on
the order of 150-200 bytes from the *middle* — the tail end of
`bounded_output`'s own kept content, never its header and never its
closing line. An earlier draft of this section recorded the opposite,
that stacking would clip the path; that was wrong, checked and corrected
here rather than carried forward. Stacking the two bounds is nearly
harmless, which is exactly why the call-site decision above does not
rest on this arithmetic at all: it rests on the claim-rewording argument
and on `clippy_verdict`'s own independence from `refusal_for`, neither
of which this correction disturbs.

**A related exposure this section does not close: `bounded_output`'s own
header is unbounded by construction, not by the function's own logic.**
`bounded_output`'s `boundary = output.find(FAILURE_MARKER).map_or(0, |at|
at + FAILURE_MARKER.len())` caps nothing of its own — a match found late
in `output` would carry an arbitrarily long header into the result. It
is safe today only because `execute_with`'s own `format!("{step:?}
failed: {e}")` places the marker a couple of dozen bytes in, a fact
about the format string that builds the input, not about the function
that claims to bound it. This change is what extends `TAIL_BYTES`'s
reach to two more channels, so it is the place this gets recorded, but
`bounded_output` itself sits outside this change's own row — no phase of
this change edits it beyond widening `last_bytes`'s shared signature —
and capping the header would be an edit to a mechanism a previous,
already-gated change shipped. Deferred (item 26, below), on the same
terms as the rest of this section: nothing in `execute_with`'s own fixed
format string can make the marker appear late today, so the exposure is
theoretical against current source, not demonstrated.

**What the agent loses, and why this section accepts it for now.** With
no `JobKey`, `bounded_text` has nowhere to write what it elides — the
bytes are simply gone, not deferred to a file the way `bounded_output`'s
own tail is. Building a spill path for these two channels would mean
giving a synchronous, one-shot subprocess call an identity to persist
against — a `JobKey` names a checkout, a tip, a base, a slice and a
fingerprint precisely because a detached child outlives the call that
started it and a later poll must find it again; `checked` and
`clippy_output` start, run, and answer inside the one call that asked
them, with nothing left running once `bounded_text` returns for a key to
address. This section accepts the loss rather than build that, on the
size evidence alone, asymmetric as it is: the per-edit channel's own
demonstrated case, 12,606 bytes, is two orders of magnitude below the
1.3 MB capture that is this shape's only actual incident; the per-stop
channel has no demonstrated case at all, only an older, unreproduced 29
KB figure carried as what it is (above). Neither rests on a rerun
argument: `bounded_text` is a pure function of the text it is given, so
a rerun that produces byte-identical input elides the identical bytes, a
repeat of the same sample rather than a second one; and the two
channels do not even share a trigger to rerun on the same turn —
`clippy_output` runs only from `hook_post_edit`, `checked` only from a
stop, so at most one of the two fires per turn, never both. What should
reopen this is not an agent getting stuck — that is equally consistent
with an elided fact having mattered and with an ordinary, unrelated
failure, and this construction has no way to tell the two apart — but a
reproduced case where the per-edit channel's own raw capture exceeds the
combined budget by enough that the elided middle is shown, after the
fact, to have held the fix; or a break whose call-site count reaches the
hundreds, the same threshold Deferred item 22 (above) already names for
reopening its own bound's size. Deferred item 25 (below) is where this
stands until then.

### A repeated Phase 7 stop after its commit is a no-op

**The defect.** Observed twice on 2026-09-24, on two different slices, each
time within thirty seconds of the Phase 7 stop that made a passing commit:
the seat's `Stop` fired roughly three more times, every one carrying the
identical `commit` block. Reflog evidence, both slices: `graph` went
`b1a0934` → `9f4329d` → `d44487d` → `c0a4c4c`, all four commits holding the
identical tree `786a0f4`; `conformance` went `4018ae7` → `1f279b8` →
`5c9df2d` → `11b2dd4`, all four holding the identical tree `41d5562`
(verified in this checkout: all eight commit hashes resolve as `commit`
objects and both tree hashes as `tree` objects). Four commits, one tree, one
message, every time.

The mechanism, traced through this document's own machinery: `gate_commit`
(`mod.rs:700`) treats the just-made `phase 7:` commit — its own tag, its
own `Lid-Rs-Phase: 7` trailer (`replaced_tip`'s own reading of it,
`mod.rs:1075-1076`), not reachable from `main` — exactly as `replaced_tip`
(`mod.rs:1072`) has always treated any such tip: replaceable. `undo_tip`
(`mod.rs:1095`) resets `HEAD` back one commit, `git reset --soft`.
`gate_job::key` (`gate_job.rs:145`) recomputes over that same `HEAD`, the
same `mutation_base`, and the same fingerprint — nothing on disk changed
between the two stops — and lands on the *identical* key the first,
successful stop already settled under. `gate_job::consume` (`gate_job.rs:545`)
deletes only the result file at that key (`result_path`, `gate_job.rs:266`);
it never touches the *running* record at `record_path` (`gate_job.rs:292`),
which `gate_job::act` (`gate_job.rs:554`) still finds. `settle`
(`gate_job.rs:566`) reads `finished` first — nothing there, since `consume`
just deleted it — and falls to `restart_or_running` (`gate_job.rs:577`),
exactly as it is supposed to for a job that never wrote an outcome; the
recorded pid is the *first* stop's already-exited child, so `alive` answers
false and `restart_or_running` calls `start` (`gate_job.rs:429`) again under
the identical key, spawning a second child and rewriting the record.
`gate_commit` reads `Pending` and calls `restore_tip` (`mod.rs:1113`), which
re-creates the undone commit from its own stored tree with `git commit-tree`
and `git update-ref` — the blank-subject reflog entry the evidence shows.
The phantom child then runs `run_or_abandon` (`gate_job.rs:692`), recomputes
its own key, finds `HEAD` has moved again (`restore_tip`'s new hash), and
refuses with "this checkout no longer keys to the job it was spawned for"
(`gate_job.rs:697`) — but `start` had already pointed that child's stdout
and stderr at `job_log_path` (`gate_job.rs:277`), the *same* file the first,
passing job wrote its whole 1087-second gate to, opened through
`std::fs::File::create` (`gate_job.rs:434`), which truncates. The refusal
line is the only thing left in it afterward. What makes the seat's `Stop`
fire again at all is outside this crate — the hook is registered once and
answers `Allow` for both `Committed` and `Pending` — so the fix cannot
depend on why it repeated; it must make a repeat a no-op regardless of the
cause.

**The design (revised: a fourth condition; the shape cost measured, not
guessed).** A PO ruling on the first draft found the three-condition guard
fires beyond the repeat case: a rebased or amended Phase 7 tip that was
never gated at its new parent would read as clean-and-matching-subject by
accident, and skip the gate it has never actually passed. `already_committed`
now asks four things, all against `replaced`'s own tip, and the fourth is
what closes that gap:

1. `replaced_tip` answers a replaceable tip at all (the three conditions it
   already tests — tag, trailer, not on `main`).
2. The checkout is exactly clean — `integrity::checkout_is_clean`.
3. The requested subject equals the tip's own, both sides read the same way
   (below).
4. The gate job's running record names *this tip's parent* as its key's
   head — i.e. the hook's own consumed job produced this commit.

Condition 4 is the fix for the rebase/amend gap: a tip nobody's job ever
produced has no record naming its parent, so the guard does not fire and
today's undo/poll/restore path runs exactly as it does now. It is also the
reason `gate_job::consume` keeps the running record rather than deleting it
(Whether `gate_job::consume` should also clear the running record, below) —
that record is what condition 4 reads.

`gate_commit` gets exactly one new statement, an early-return `if` with no
`else`, dropped in right after `replaced_tip`:

```rust,ignore
let replaced = replaced_tip(project, phase)?;
if let Some(hash) = already_committed(project, replaced.as_ref(), message, &plan.crates.slice)? {
    return Ok(GateCommit::Committed(hash));
}
undo_tip(project, replaced.as_ref())?;
```

The rest of `gate_commit`'s body — the big match over the poll's answer — is
untouched. An earlier draft of this section read CLAUDE.md's dispatch/work
rule as requiring `gate_commit` to pass this workspace's own shape rules as
a *flow* node (an extraction into a new `after_replaced_tip`, with
`already_committed` itself written as a `match` guard to stay flow-clean
too), on the theory that a leaf gaining an `if` with no `else` is a
regression. Measured against the real rule rather than assumed: it is not.
Rule A (`ALeafRoutingAmongTheGivenArmCountIsAFindingUnderRuleA`,
`lid-rs-shape/src/violations.rs:44-52`) fires once, unconditionally, on any
**leaf** whose observed dispatch arity reaches the configured
`dispatch_arms` (3 here, `cargo-lid-rs/src/shape_report/mod.rs`'s own
default) — and `dispatch_arity` (`lid-rs-shape/src/rule.rs:293-295`) is the
*maximum* arm count among the function's own top-level statements, not a
sum, and not descended into a nested block. `gate_commit` is already such a
leaf today, at arity 4 (the four `match` arms in its existing tail); adding
one more top-level statement whose own arm count is 1 (an `if` with no
`else`) leaves the maximum at 4 — the same one `Finding::RuleA` fires
either way, only its "saw" text changes, from "a leaf under F3" to "a leaf
under F1" (`first_failed`, `lid-rs-shape/src/verdict.rs:35-51`, checks F1
before F3 and reports whichever fails first). Turning `gate_commit` into a
*flow* node would have made things worse, not better: rule V
(`AFlowParameterWrittenAsADeniedNameIsAFindingUnderRuleV`,
`lid-rs-shape/src/violations.rs:106-115`) applies only to flow functions,
and `gate_commit`'s own `message: &str` parameter is exactly one of the
eighteen names rule V denies (`lid-rs-shape/src/violations.rs:222-225`:
`String`, `&str`, `bool`, `char`, every integer and float type) — making
`gate_commit` flow would have traded away one relocated Rule-A finding for
one brand-new Rule-V finding, a net rise the ratchet refuses. Keeping
`gate_commit` a leaf, exactly as it is today, side-steps rule V entirely
(it never looks at a leaf's signature) and costs nothing rule A was not
already charging. No `after_replaced_tip` extraction is needed, and none is
made.

`already_committed` and the small leaves it calls
(`is_a_repeat`, `tip_first_line`, `parent_hash`,
`record_names_this_tips_parent`) are all **private** functions inside
`mod.rs`, written as plain `match`/expression bodies with no attempt to
stay flow-clean:

```rust,ignore
fn already_committed(project: &Project, replaced: Option<&Replaced>, message: &str, slice: &str) -> Result<Option<String>, String> {
    match replaced {
        None => Ok(None),
        Some(replaced) => Ok(is_a_repeat(project, replaced, message, slice)?.then(|| replaced.commit.hash.clone())),
    }
}

fn is_a_repeat(project: &Project, replaced: &Replaced, message: &str, slice: &str) -> Result<bool, String> {
    Ok(integrity::checkout_is_clean(project)?
        && ending::subject_of(message) == tip_first_line(project, &replaced.commit.hash)?
        && record_names_this_tips_parent(project, replaced, slice)?)
}
```

None of these needs to be shape-clean, because none of the rules that could
charge a new, uncompensated finding against them applies: rule A needs
`dispatch_arity >= 3`, and `already_committed`'s own top-level `match` has
2 arms (`is_a_repeat`'s tail expression has none at all) — neither reaches
the threshold, so rule A is silent regardless of whether either function
counts as flow or leaf. Rule B needs the function to be `pub` *and* its
file one of `slice_mods` — the slice's own `mod.rs` or crate-root
`lib.rs`, `crate::layout::slice_mod_files` — and every one of these
functions is private, so rule B never asks. Rule V needs the function to be
flow, and a leaf with a raw `&&` passed to `Ok(...)` (not an admitted
argument form under F3, so `is_a_repeat` fails it and is a leaf) never
reaches rule V's gate. Rule P needs a `#[flow]` mark none of these carry.
`checkout_is_clean` (`integrity.rs`, public, since `changed_within` beside
it is public too) is safe for the same reason as the others *and* one more:
`integrity.rs` is not itself a `mod.rs`, so it is never in `slice_mods` and
rule B could not reach it even if it were a public leaf reaching the
threshold, which it is not (its body is one call, arity 0).

This was proven by measurement, not left to a later phase's discretion:
these bodies were written into the real files, `cargo check -q -p
cargo-lid-rs --all-targets` passed, `cargo run -q -p cargo-lid-rs -- shape`
was run, and `docs/intent/shape.md` was diffed against `HEAD` before every
file but this one was restored with `git checkout --`. The diff was one
line: `gate_commit`'s own row, `F3` to `F1`, arity unchanged at 4. No line
for `already_committed`, `is_a_repeat`, `tip_first_line`, `parent_hash`,
`record_names_this_tips_parent`, or `checkout_is_clean` appeared anywhere
in the document, before or after. The phase slice's own row
(`docs/intent/shape.md:418`) read `| phase | warn | 111 |` both before and
after, and the crate-wide totals (`docs/intent/shape.md:7-10`, `A 94`, `B
207`, `P 0`, `V 92`) were likewise identical. Net change: zero. (Measured
classification, Shape, below, is the table this paragraph summarises.)

It does not move `nothing_to_commit` (`mod.rs:741`), and does not need to:
`nothing_to_commit`'s Phase 7 arm already answers `Ok(())` unconditionally
(`mod.rs:743`), asking nothing of the editing set, so it never stops the
flow from reaching `replaced_tip` on a repeat — that is exactly the gap
`already_committed` closes; the claim naming this (`APhaseSevenStopAsksNothingOfTheEditingSet`)
is narrowed, not left as is (Claim disposition, below). For Phases One
through Five the two never interact in practice — the needed lemma is that
a clean checkout implies an empty editing set, which `nothing_to_commit`'s
own Phase 1–5 arm already refuses: `edited` filters the very same `git
status --porcelain` reading `already_committed`'s own test uses, so a
checkout with no changed entries at all cannot produce a non-empty editing
set for `nothing_to_commit` to see, and a repeat at those phases is caught
there, before `replaced_tip` ever runs. `already_committed` therefore
carries no `match phase` of its own — it is one decision, not two — and its
only avenue to fire at all is the one Phase 7's own `nothing_to_commit` arm
deliberately leaves open.

**The exact test.** `already_committed` reads, against `replaced`'s own
tip:

1. The checkout is exactly clean — `integrity::checkout_is_clean`, a
   one-line wrapper over `changed_entries` (`integrity.rs:125`) answering no
   entry at all. `changed_entries` is this crate's *one* `git status
   --porcelain` reader by its own standing rule (`integrity.rs:101-102`,
   "the crate still holds exactly one `git status --porcelain` reader, and
   it is the one below"); `checkout_is_clean` is a second caller of that one
   reader, not a second reader. It already excludes the target directory,
   so the job's own scratch files under `target/lid-rs/gate/` — the stale
   running record among them — can never make a genuinely clean checkout
   read as dirty.
2. The requested subject equals the tip's own, read the same way on both
   sides — the first non-empty line of `%B`, the raw commit message, not
   `%s`. `%s` folds a wrapped multi-line first paragraph into one line,
   which is not how `ending::subject_of` (`ending.rs:111`) — a plain
   first-non-empty-line extractor, widened from private to `pub(super)` for
   this new caller, the same standing `changed_entries` itself already
   carries (`integrity.rs:123-124`) — reads the agent's own proposed
   `message`. Comparing `subject_of(message)` against `replaced.commit.subject`,
   which `tip()` (`mod.rs:961`) populates from `%s`, would compare two
   different extractions of the same text and could disagree on a message
   neither side is actually wrong about. The tip side instead reads `%B` for
   `replaced.commit.hash` directly (a new leaf, `tip_first_line`) and takes
   its first line through the identical `subject_of` call the message side
   uses — same source, same extraction, both sides.
3. The gate job's running record names this tip's *parent* as its key's
   head. `gate_job::read_record(project, slice)` (`gate_job.rs:300`)
   answers the `JobRecord` at this checkout's one record path
   (`record_path`, `gate_job.rs:292`, one file per checkout and slice, not
   per key); a `JobRecord::Running { key, .. }` carries a `JobKey` whose
   `head` field (`gate_job.rs:145`) is the commit the job was started
   against. If there is no record, or its `key.head` is not this tip's
   parent, this condition is false and the guard does not fire — the
   ordinary path runs unchanged. If it is, that record is the evidence that
   the hook's own consumed job produced this commit, not some other route
   (a rebase, an amend, a hand commit) that happens to share a subject.

All four, because none alone is the question. A clean checkout with a
different subject is a legitimate rework whose only change is the message
(the first branch below). A matching subject over a dirty checkout is not a
repeat at all; it would mean handing the tip's exact old wording to
genuinely new work (the second branch below, now a refusal rather than a
silent rework — see below). A clean, matching-subject tip with no record
naming it as this checkout's own gated commit is the rebase/amend case
condition 4 exists to catch.

`git status --porcelain` over the whole checkout, not `git write-tree` of a
freshly staged index, and not a diff scoped to the phase's own editing set.
Three reasons, in order of weight. First, deciding whether to act must not
itself act: staging the editing set before asking is a write, and a
decision that mutates state to decide is not a decision the way
`replaced_tip` or `nothing_to_commit` are — every other leaf in this
dispatch answers from reads alone. Second, `changed_entries` is a single
call this crate already runs, holds, and interprets one way; reusing it
costs nothing and adds no second implementation of "what changed" for
check 12 or a future reader to disagree with the first about. Third, and
most conservative: a diff scoped to the editing set would call the checkout
"clean enough" while stray dirt sat outside it — a leftover file from a
failed experiment, say — and this design would rather fall through to the
ordinary, safe rework path on any doubt than declare a no-op that turns out
to be wrong. A false negative here costs one more, unneeded gate run; a
false positive would silently answer `Committed` for a stop that actually
changed something, which is the failure this section exists to remove, not
reintroduce under a different name.

The remaining premise, stated explicitly rather than left implicit: (i) a
zero-edit re-stop with the same subject — including after a reviewer
rejects an already-committed Phase 7 — is a no-op, because re-gating an
unchanged tree can only reproduce the verdict it already reached; asking
for a genuinely different outcome means changing the subject, which forces
a real re-gate (the first branch below). (ii) A body-only change to the
commit message (the wrapped paragraph after the first line) is, by the same
first-line comparison, not re-committed — only the first line is compared,
on both sides. (v) A different-subject re-gate overwrites the earlier job's
`gate.log`, exactly as any two distinct gate runs sharing a checkout's one
record path already would; this section does not change that.

This reconciles `mod.rs:4888-4892`'s test comment and `spec.rs:1336-1346`'s
prose, both of which record the old, now-superseded intent that a zero-edit
rework necessarily computes the identical key and must run a gate of its
own — Phase 7 corrects both (Claim disposition, below).

**Where the guard sits and what does not short-circuit.** A clean checkout
whose subject differs from the tip's: `is_a_repeat` answers false,
`already_committed` answers `None`, and `gate_commit` proceeds exactly as
it does today — `undo_tip`, the version and poll checks, `detached_gate`.
Because nothing on disk changed, the recomputed key is the *same* key the
original stop settled, whose result `consume` already deleted; `settle`
finds nothing written and falls to `restart_or_running`
(`gate_job.rs:577`), which answers one of two ways depending on the
recorded pid: dead — the usual case, since the settled job's own child has
already exited — and it starts a fresh job under that same key; still
alive, mid-run, and it answers `Running` with no start at all. Either way
the stop ends `Pending` and `restore_tip` puts the tip back, which is
correct here and not a second instance of the defect: the agent asked for
a genuinely different commit message over the same passing tree, and
gating that request — fresh, or by waiting on the one already in flight —
is the honest thing to do.

A dirty checkout is not one case but two, and `fingerprint`
(`gate_job.rs:167`) is what tells them apart: it hashes only the phase's
own editing set (`policy::workspace_paths`'s answer), so dirt *outside*
that set never moves the key the ordinary path recomputes after the undo.
Such a checkout lands on the identical key the running record already
names and takes exactly the path above — a dead recorded pid restarts a
fresh job under that key, a still-live one answers `Running` — ending
`Pending` and `Allow`, never `contest`'s refusal, whatever the subject.
Only dirt *inside* the editing set changes the fingerprint, and so the key
the ordinary path recomputes: the running record then names a *different*
key, and `act` (`gate_job.rs:554`) takes its foreign-key branch,
`contest` (`gate_job.rs:593`). A still-live pid there is refused outright,
`"a gate job is already running in this checkout under another key, as process {pid}: {other:?}"`
(`gate_job.rs:595`); a dead one starts a fresh job under the *current*
key instead (`ADeadForeignRecordStartsAFreshJobUnderTheCurrentKey`).
Either way, a dirty checkout is never answered as a no-op: it is always
put to a gate — one already running, one just started, or one refused
because another is already running under a key this checkout no longer
holds.

**Claim disposition.**

- `ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded` —
  **unchanged**. Its own antecedent is a stop that a settled `Done(Ok(()))`
  let through; a repeat that `already_committed` catches never reaches a
  poll at all, so this claim's antecedent is simply never true there. It
  says nothing about a case it is never asked about.
- `RestartOrRunningAnswersRunningForALivePidAndRestartsUnderTheSameKeyForADeadOne`
  — **unchanged**. `restart_or_running` did exactly what its own sentence
  says throughout the defect — that is what makes the defect a design gap
  and not a bug in this leaf. Once `already_committed` stops a genuine
  repeat from ever reaching `settle`, this leaf is simply not called there
  any more; its rule for a record it *is* handed, key-matching and
  result-less, is still correct and still needed for a job that really did
  die before finishing.
- `AStartedOrRunningPollEndsTheStopPendingWithTheTipPutBack` —
  **unchanged**, for the same reason: a repeat never reaches a poll, so this
  claim's own antecedent — a poll answering `Started` or `Running` — is
  never at issue in the case this section adds.
- `APhaseSevenStopAsksNothingOfTheEditingSet` — **renamed and aliased**, to
  `APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt`. Its
  old sentence ends "so the stop goes on to `replaced_tip`, the undo and
  the poll" unconditionally; a repeat now goes on to `replaced_tip` and
  stops there, reaching neither the undo nor the poll, which makes the old
  sentence false of the new code rather than merely imprecise. Its existing
  validator (`a_phase_seven_stop_asks_nothing_of_the_editing_set`,
  `integrity.rs:251`) is a first-attempt scenario — no prior Phase 7 tip —
  that never touches the repeat delta, so it is repointed to the new name
  at Phase 5 with no red run of its own, the same way the two claims below
  are.
- `AReworkedPhaseReplacesItsCommitRatherThanStackingASecond` — **renamed and
  aliased**, to `AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt`.
  Its old sentence is universal over every replaceable tip: "the commit the
  stop makes shall be that tip's replacement." A repeat is a case, newly
  introduced by this section, where `gate_commit` runs over a replaceable
  tip and makes *no* commit at all — the tip's existing hash is simply
  returned. The old sentence is therefore false of the new code, not merely
  imprecise, which this document's own rule (a changed behaviour is a new
  `struct` line the red run diffs) makes a rename, not a reword in place.
- `TheReplacedTipIsUndoneBeforeTheBumpAndTheCheck` has the identical shape
  and the identical problem — "when `gate_commit` holds a replaceable tip,
  it shall run `undo_tip` … before the bump and before the check" is also
  now false of a repeat, which runs no undo at all. **Renamed and aliased**
  the same way, to `TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt`.

All three renames are pure narrowings — they carve out one new, previously
impossible case — so the existing validators of all three old names
(`a_phase_seven_stop_asks_nothing_of_the_editing_set`,
`a_reworked_phase_replaces_its_commit_rather_than_stacking_a_second`,
`the_replaced_tip_is_undone_before_the_bump_and_the_check`) need no red run
of their own: none of the three scenarios is the repeat case, so all three
stay green under their narrowed sentences exactly as they are today (the
companion-seat precedent this document already states for a rename whose
existing witness does not touch the delta). They are **not**, however,
repointable at Phase 2: Phase 2's own plan is `Step::Check` plus
`Step::ForcedEdits` (`mod.rs:1397`), and `ForcedEdits` admits only an
equal-line-count file whose every differing line is an `fn`-rename, or a
declaration file gaining one inserted `pub mod spec;` line
(`policy.rs:1437-1447`, `policy.rs:1664`) — it does not admit an
`#[implements]` or `#[validates]` attribute-path rename, and repointing the
two existing validators at Phase 2 would also fail check 14 (a validator
name must be the claim's own snake_case, or that plus a suffix), since
neither existing test name matches either new claim's snake_case yet.
Phase 2 therefore edits `spec.rs` alone; the old names keep compiling
through their aliases everywhere else in the tree until Phase 3 and Phase 5
repoint the citing sites directly (Phases, below). Those citing sites go
red at Phase 5 not because the three renames changed anything a witness
tests, but because `already_committed`'s own `todo!()` sits on every
`gate_commit` path once wired in — the whole file's Phase 7 behaviour is
red until it is implemented, the renamed claims' validators included.

**Whether `gate_job::consume` should also clear the running record.**
Decided **no**, and now for two reasons rather than one. First, as before:
once `already_committed` sits ahead of the undo, nothing reads a stale
record wrongly from a genuine repeat — a matching key with a dead pid
restarts under it correctly, a foreign dead key starts a fresh job over it
(`ADeadForeignRecordStartsAFreshJobUnderTheCurrentKey`), and a foreign
*live* key is now the refusal path above, not a hang. Second, and now load-bearing:
condition 4 of the guard itself *reads* that running record — it is
what tells this design "the hook's own consumed job produced this commit."
Deleting it in `consume` would remove the one piece of evidence the guard
needs, forcing every zero-edit repeat back onto the undo/poll/restore path
this section exists to avoid. `consume`'s own claim — one unconditional
removal of the result file, no branch (`gate_job.rs:545`) — is therefore
not merely left alone for lack of a reason to change it; it is a
precondition of the fix.

**New claims.**

```rust,ignore
/// When [`gate_commit`](fn@crate::phase::gate_commit) finds `replaced_tip`
/// answering a replaceable tip, [`already_committed`](fn@crate::phase::already_committed)
/// finding the checkout exactly clean against it, the requested message's
/// first line equal to the tip's own, and the gate job's running record
/// naming that tip's parent as its key's head, the stop shall end with
/// `GateCommit::Committed` carrying that tip's own hash at once — no
/// `undo_tip`, no `gate_job::poll`, no `gate_job::start` and no
/// `restore_tip`.
#[derive(Spec)]
pub struct ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore;

/// When [`already_committed`](fn@crate::phase::already_committed) is handed
/// a replaceable tip over a checkout whose changed entries include any
/// entry — modified, deleted or untracked — the answer it gives shall be
/// none, with nothing staged.
#[derive(Spec)]
pub struct ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged;
```

**Phase 2: exact text.** `cargo-lid-rs/src/phase/spec.rs`, all three
narrowings landed in place — each new struct taking the old name's spot,
the old name kept immediately below it as a `#[deprecated]` alias, exactly
the shape `NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`
already has (`spec.rs:935-944`) — and the two new claims landed just before
the "---- the gate runs detached ----" section comment (`spec.rs:1279`).
Phase 2 touches only this file; no `#[implements]`/`#[validates]` site
anywhere else is edited yet (Claim disposition, above):

```rust,ignore
/// When [`hook_stop`](fn@crate::phase::hook_stop) asks `nothing_to_commit`
/// at a Phase 7 stop, the answer it reads shall be `Ok(())` whatever the
/// editing set holds — an empty set refusing nothing there — so the stop
/// goes on to `replaced_tip` and, unless
/// [`already_committed`](fn@crate::phase::already_committed) answers that
/// tip a repeat, the undo and the poll it would have reached with an edit
/// in hand.
#[derive(Spec)]
pub struct APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt;

/// The name [`APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt`]
/// carried while a repeated stop was not yet told apart from a rework. The
/// alias registers no claim, so the graph sees only the claim it points at;
/// every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt"]
pub type APhaseSevenStopAsksNothingOfTheEditingSet =
    APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt;

/// When [`gate_commit`](fn@crate::phase::gate_commit) runs over a branch tip
/// that `replaced_tip` answers as replaceable and the stop is not the
/// repeat [`already_committed`](fn@crate::phase::already_committed)
/// answers, the commit the stop makes shall be that tip's replacement and
/// not a second commit stacked after it — the rejected attempt gone from
/// the branch and its work carried whole — so the branch holds one commit
/// for the phase whatever it took to make it.
#[derive(Spec)]
pub struct AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt;

/// The name [`AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt`]
/// carried while a repeated stop was not yet told apart from a rework. The
/// alias registers no claim, so the graph sees only the claim it points at;
/// every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt"]
pub type AReworkedPhaseReplacesItsCommitRatherThanStackingASecond =
    AReworkedPhaseReplacesItsCommitRatherThanStackingASecondUnlessTheStopOnlyRepeatsIt;

// AReplacedTipsSubjectTagNamesThisPhase, AReplacedTipCarriesTheHooksPhaseTrailerForThisPhase
// and ATipReachableFromMainIsNeverReplaced are unchanged, in place, between the two renames.

/// When [`gate_commit`](fn@crate::phase::gate_commit) holds a replaceable
/// tip and the stop is not the repeat
/// [`already_committed`](fn@crate::phase::already_committed) answers, it
/// shall run `undo_tip` — `git reset --soft HEAD~1`, the commit gone and
/// every change it carried kept in the index — before the Phase 7 bump and
/// before the check, so the bump and every reading after it see the commit
/// below the one being replaced without being told a rework is in flight.
#[derive(Spec)]
pub struct TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt;

/// The name [`TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt`]
/// carried while a repeated stop was not yet told apart from a rework. The
/// alias registers no claim, so the graph sees only the claim it points at;
/// every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt"]
pub type TheReplacedTipIsUndoneBeforeTheBumpAndTheCheck =
    TheReplacedTipIsUndoneBeforeTheBumpAndTheCheckUnlessTheStopOnlyRepeatsIt;

// AReworkedGateDiffsAgainstTheGateBelowTheReplacedCommit through
// ATrailerLineTheRendererCouldNotHaveWrittenFailsNamingTheLine are unchanged, in place.

// ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore and
// ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged — the two
// new claims above — land here, immediately before the "---- the gate runs
// detached ----" section comment.
```

**Phases.**

1. This section.
2. Land the three renames and their aliases and the two new claims in
   `spec.rs` exactly as above. No other file is touched; the old names keep
   compiling through their aliases wherever they are still cited.
3. Layer-0 skeleton, in `cargo-lid-rs/src/phase/`. Repoint the
   `#[implements]` sites the two renamed rework claims already have —
   `mod.rs:693` and `mod.rs:1067` (`AReworkedPhaseReplacesItsCommitRatherThanStackingASecond…`),
   `mod.rs:694` and `mod.rs:1090`–`mod.rs:1091` (`TheReplacedTipIsUndoneBeforeTheBumpAndTheCheck…`)
   — to the new names in place, plus the third rename's own site this
   list left off: `nothing_to_commit` (`mod.rs:743`) cites
   `APhaseSevenStopAsksNothingOfTheEditingSet`, repointed to
   `APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt`
   at this phase too. Verify all of these are still the exact citing
   lines before editing, since Phase 2's own edit does not touch them.
   `gate_commit`'s existing `#[implements]` block (`mod.rs:692-699`) also
   gains one new line, `spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore` —
   the claim's own text names `gate_commit` first among its `fn@` links, so
   conformance's S2-op needs `gate_commit` itself among that claim's citers,
   not only `already_committed` and the small leaves below it. No extraction
   is made — `gate_commit`'s own body gains only the one early-return `if`
   shown in The design, above, right after `replaced_tip` and before
   `undo_tip`; everything from `undo_tip` onward is untouched. Skeleton the
   new leaves:

   ```rust,ignore
   // mod.rs, beside replaced_tip/undo_tip/restore_tip
   #[implements(
       spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore,
       spec::ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged,
   )]
   /// Whether `replaced` is a tip this checkout's own gate job already
   /// committed under an unchanged message and a clean checkout.
   fn already_committed(project: &Project, replaced: Option<&Replaced>, message: &str, slice: &str) -> Result<Option<String>, String> {
       todo!("project, replaced, message, slice")
   }

   #[implements(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
   /// Whether the checkout is clean, the message's first line matches the
   /// tip's, and the running record names the tip's parent, all at once.
   fn is_a_repeat(project: &Project, replaced: &Replaced, message: &str, slice: &str) -> Result<bool, String> {
       todo!("project, replaced, message, slice")
   }

   #[implements(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
   /// The first line of `hash`'s own commit message, read from `%B` and not
   /// `%s`, the same extraction `ending::subject_of` gives the agent's own
   /// proposed message.
   fn tip_first_line(project: &Project, hash: &str) -> Result<String, String> {
       todo!("project, hash")
   }

   #[implements(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
   /// `hash`'s own parent, `git rev-parse {hash}^`.
   fn parent_hash(project: &Project, hash: &str) -> Result<String, String> {
       todo!("project, hash")
   }

   #[implements(spec::ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore)]
   /// Whether this checkout's running gate-job record names `replaced`'s
   /// own parent as its key's head.
   fn record_names_this_tips_parent(project: &Project, replaced: &Replaced, slice: &str) -> Result<bool, String> {
       todo!("project, replaced, slice")
   }
   ```

   ```rust,ignore
   // integrity.rs, beside changed_within
   #[implements(spec::ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged)]
   /// Whether `changed_entries` answers no entry at all.
   pub fn checkout_is_clean(project: &Project) -> Result<bool, String> {
       todo!("project")
   }
   ```

   `ending.rs:111`'s `fn subject_of` widens to `pub(super) fn subject_of` — a
   visibility edit, no `todo!()` and no claim of its own, the same standing
   `changed_entries`' own `pub(super)` already has (`integrity.rs:123-124`).
   Insert the one `if let Some(hash) = …` statement shown in The design,
   above, into `gate_commit`'s existing body, qualifying the cross-module
   call as `integrity::checkout_is_clean(project)` inside `is_a_repeat`'s own
   body — `mod.rs:17`'s `use integrity::{…}` names its imports explicitly and
   does not import `checkout_is_clean`. Both `already_committed` and
   `checkout_is_clean` need their own doc comments, shown above:
   `#![deny(missing_docs)]` denies an undocumented `pub` item, and clippy
   runs at Phase 7. The skeleton must compile as written — `cargo check` is
   this phase's own floor.

   **Caution — the hook's own path.** Every function this skeleton touches
   (`gate_commit`, `already_committed`, `is_a_repeat`, `checkout_is_clean`,
   and the small leaves beside them) runs inside the Phase 7 `Stop` hook
   itself, and the hook always runs the *installed* `cargo-lid-rs`, never
   this working tree (CLAUDE.md, "The hooks run the installed
   `cargo-lid-rs`, not the working tree"). Do **not** run `cargo install
   --path cargo-lid-rs --locked` at any point between this Phase 3 and this
   slice's own Phase 7 landing: doing so would make the installed binary's
   hook enforce this Phase 3 skeleton's `todo!()` against every subsequent
   phase's own stop, including this slice's — "A skeleton in the hook's own
   path makes the binary lethal." Refresh the installed binary only after
   this slice's Phase 7 has gated and landed.

4. Descend into `is_a_repeat`'s own three reads (clean, subject, record) if
   Phase 3's skeleton left any of them uncommitted to a concrete call shape;
   otherwise no further descent.
5. Six failing-first validators, all red against the Phase 3 `todo!()`
   (and, for the three renamed claims' repointed tests, red because
   `already_committed`'s `todo!()` sits on every `gate_commit` path now,
   not because any rename changed a scenario either test already covers —
   Claim disposition, above). Give each validator its own scratch
   directory name; `fixture::scratch(name)` (`mod.rs:2181`) is a fixed
   path keyed only by that string, and six validators reusing one name is
   the suspected cause of this module's own intermittent `LibTests` flake
   (Deferred, below) — each of the six below takes a distinct one.

   `HEAD`'s own hash cannot be the discriminator for "no undo, no
   restore": `restore_tip` re-commits the replaced commit's own tree and
   message, and within the same wall-clock second that re-commit can
   reproduce the very same hash even though an undo and a restore both
   ran. Every validator below reads `git reflog HEAD`'s own line count
   instead, through a new private helper, `reflog_len(dir)`, and asserts
   it alongside `HEAD`'s hash: a genuine no-op leaves both unmoved, and
   wherever the ordinary path runs — undo, poll, restore — the reflog
   grows even on the rare second where the hash does not. A second
   helper, `porcelain(dir)`, reads `git status --porcelain` whole, for the
   one validator that must show it staged nothing; a third, `a_dead_pid()`,
   spawns `git --version`, waits for it, and hands back the exited pid —
   the same shape `gate_job`'s own private `a_dead_pid()`
   (`gate_job.rs:913`) already uses, copied here since that one is private
   to a different module's own test mod.
   - `a_repeated_phase_seven_stop_ends_with_committed_at_once_with_no_undo_no_poll_no_restore`
     — `fixture::versioned`, then `fixture::a_settled_phase_seven_gate` and
     one `hook_stop` call to land the first commit, then a *second*
     `hook_stop` call with the identical message; asserts the verdict is
     `HookVerdict::Allow` and both `fixture::head` and `reflog_len` are
     unchanged by the second call — the discriminator, since today's code
     moves `HEAD`, through `restore_tip`, to a new hash even though the
     tree never changed. Validates
     `ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore`.
   - `...without_a_record_naming_the_parent` — a separate function, not a
     second scenario in the first: the settled gate landed once, then the
     running record's key is rewritten to name another commit as its own
     head, keeping its live pid — deleting the record instead would reach
     `gate_job::start` and spawn a real child, which this scenario does
     not want. Condition 4 no longer holds, so the second `hook_stop` is
     refused with `contest`'s live-foreign-key error ("already running in
     this checkout under another key") and `reflog_len` grew: the undo and
     the restore both ran. Validates the same claim.
   - `...under_a_dead_pid` — reproduces the defect's own second-order harm
     directly: land the settled gate once, write recognisable text into
     `gate_job::job_log_path(project, &key)` standing in for the first
     job's real, long gate output, replace the running record's pid with a
     genuinely dead one (`a_dead_pid()`, above), then call `hook_stop` a
     second time with the identical message; asserts the log file's bytes
     and `reflog_len` are both unchanged. After the call, re-reads the
     record and kills any process it now names if that pid is not the dead
     one used above (the cleanup the already-committed-mutant scenario
     needs, since `start` spawns a real, unwaited
     `cargo run … phase-check 7 --job-key …` under cargo-mutants' own
     scratch tree whenever `already_committed` is mutated to `Ok(None)`
     unconditionally — `mod.rs:2257-2260`, `gate_job.rs:1341`). Validates
     `ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore`
     under the exact pid state the real incident had, rather than the
     always-alive test-process pid the other validators' shared fixture
     leaves behind.
   - `a_dirty_checkout_makes_already_committed_answer_none_with_nothing_staged`
     — set up like the first validator (a settled gate, one landing
     `hook_stop`, which leaves the running record naming the tip's own
     parent — `fixture::replaced` alone leaves no record, so condition 4
     could never hold from that fixture alone), then calls `replaced_tip`
     and `already_committed` directly, leaf-level: a clean checkout
     answers `Some` with the tip's own hash; with one untracked stray file
     added anywhere under the project root, the *same* call answers
     `None`; and `porcelain(dir)` is byte-identical across both calls —
     nothing staged either time. Validates
     `ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged`.
   - `a_reworked_phase_replaces_its_commit_rather_than_stacking_a_second_unless_the_stop_only_repeats_it_on_a_differing_subject`
     — the settled-gate fixture landed once, then a second `hook_stop`
     whose message keeps the *same* version (a different version would be
     refused by `subject_version_matches` before this guard is ever
     reached) but a different description: not the repeat
     `already_committed` answers, so the ordinary path runs and finds the
     matching key's own record alive under the fixture's own live pid —
     `Running`, so the stop pends, `Allow`, and `reflog_len` grew. No
     assertion that `HEAD`'s own hash moved: two commits made within the
     same second can share a hash, which is exactly why the reflog and not
     the hash is asserted (above). Validates the renamed rework claim's
     "otherwise" branch on a differing subject.
   - `...over_a_dirty_checkout` — the settled gate's own running record is
     left untouched (`consume` deletes only the result, never the record),
     so its key still names this tip's own parent and its pid is still the
     fixture's own, live one; the *only* failing condition is the checkout
     no longer being exactly clean. One file outside the editing set
     (`README.md`), uncommitted, over the identical message: `fingerprint`
     hashes only the editing set (`src/hello.rs`, `src/hello`), so this
     stray file never moves the key the ordinary path recomputes after the
     undo, and the stop lands on the identical key the record already
     names, finds it alive, and answers `Running` — `Allow`, exactly as a
     genuine no-op's own verdict, with `reflog_len` grown. It is not
     `contest`'s refusal; the reflog, not the verdict, is what tells this
     apart from a no-op. Validates the renamed rework claim's "otherwise"
     branch on a dirty checkout.

   Mutant coverage for the two new leaves check 12 traces narrowly (direct
   citations only, `mapping.rs:44-46`): `checkout_is_clean`'s "always
   `Ok(true)`" and "always `Ok(false)`" mutants are both killed by
   `a_dirty_checkout_makes_already_committed_answer_none_with_nothing_staged`'s
   clean-then-dirty pair. `already_committed`/`is_a_repeat`'s "always
   answers a repeat" mutant is killed by `...without_a_record_naming_the_parent`,
   whose second stop must not no-op though the checkout is clean and the
   subject matches; its "never answers a repeat" mutant is killed by the
   first validator's own assertion that the identical second stop leaves
   `HEAD` and the reflog both unmoved. A record-parent comparison flipped
   (`==` to `!=`) is killed between the first validator's matching-record
   scenario and `...without_a_record_naming_the_parent`, which disagree on
   exactly that comparison's direction; a subject comparison flipped the
   same way is killed between the first validator and the
   differing-subject validator. An `&&` weakened to `||` inside
   `is_a_repeat` is killed by
   `a_dirty_checkout_makes_already_committed_answer_none_with_nothing_staged`,
   whose stray-file scenario already holds a matching subject, so a
   weakened check would still answer a repeat where the checkout condition
   alone must refuse one.
6. Implement the leaves: `checkout_is_clean` returns
   `Ok(integrity::changed_entries(project)?.is_empty())`; `is_a_repeat`
   combines `integrity::checkout_is_clean(project)?`, the `tip_first_line`
   comparison, and `record_names_this_tips_parent`; `already_committed`
   matches `replaced` exactly as shown in The design, above (`None => Ok(None)`,
   `Some(replaced) => Ok(is_a_repeat(...)?.then(|| replaced.commit.hash.clone()))`).
   Update the stale doc prose the new behaviour makes false, now that the
   code it describes exists to check against: `gate_job.rs:540-543`'s
   `consume` doc and `mod.rs:4888-4892`'s test comment, both recording the
   old "a zero-edit rework necessarily re-gates" intent; and `gate_commit`'s
   own doc at `mod.rs:656-691`, which gains one sentence naming
   `already_committed` and where it now runs — right after `replaced_tip`,
   before the undo — the rest of the doc's own description (the undo, the
   version and poll checks, the commit) is unchanged, since the code it
   describes is unchanged.
7. Not wording-only: this phase implements five real leaves and adds one
   statement to `gate_commit`'s existing body. The measured shape cost is
   already known (The design, above) and needs no Phase 6/7 discretion:
   `gate_commit`'s own `docs/intent/shape.md` line changes from "a leaf
   under F3" to "a leaf under F1," arity unchanged, and no other line
   appears or disappears. Before the commit turn, the PO runs `cargo run -q
   -p cargo-lid-rs -- shape` against **this branch's own build** and the
   trace regen, so the gate's own `Step::Shape` step (which runs the
   *installed* binary, not this tree) writes that one changed line itself
   rather than the job discovering it mid-gate and rekeying (Gate rewriting
   shape.md rekeys the job). Because the installed binary stays the old,
   buggy one until *after* this slice lands, this fix is not live during
   its own landing: the PO copies `gate.log` and `result.json` aside before
   resuming the seat to consume the settled job, and checks the reflog
   afterward, exactly as the original incident was diagnosed. The seat ends
   this turn with a `READY:` line, not the commit line; the PO runs `cargo
   test --lib --locked -- --ignored regen` over the worktree once the six
   validations pass and every leaf is implemented, then resumes the seat to
   end a second turn with the `phase 7: …` commit line, gating and
   committing — the pattern `cargo-lid-rs/src/conformance/lld.md`'s own "the
   seat ends this turn with a `READY:` line" section already uses.

### The trusted binary

`cargo lid-rs` in a hook is the installed binary. In every consumer that
binary is immutable to the agent. In the tool's own workspace it is not the
working tree: a Phase 6 worker here edits `cargo-lid-rs/src/`, and a hook
that ran from source would run whatever the worker had just written. So
this workspace's hooks, too, run the installed binary, refreshed from
`main` after a merge (`cargo install --path cargo-lid-rs --locked`) — a
policy change is enforced only after it has landed. That is the one place
the workspace's "run from source" rule does not apply, and the reason is
the boundary.

### Installation: `init` and `sync`

`sync` mirrors three artifacts from the resolved `lid-rs` crate under one
any-difference rule: `skill/` → `.claude/skills/lid-rs/`, `workflow/` →
`.claude/workflows/`, `agent/` → `.claude/agents/`. `init` obtains them by
calling `sync`, as it already does for the skill. Nothing is registered
with git and no script is installed; a fresh clone is ready once the
`lid-rs` binary is on the path.

### The workflow: `.claude/workflows/lid-rs.js`

The crate ships `workflow/lid-rs.js`; `sync` mirrors it. It runs as
`Workflow({name: "lid-rs", args: {slice: "<name>"}})` — a Claude Code
workflow needs the user's explicit invocation, which is the human's
decision to run a slice unattended.

- **Precondition** (one reviewer agent, structured output): branch
  `lld/<slice>` exists, its log holds a `phase 1:` commit, the tree is
  clean, which phase commits are present, and — read from the slice
  crate's manifest and `docs/intent/<slice>/` — whether the slice is
  compile-time and whether the human has accepted it (Security posture,
  below). A compile-time slice without acceptance stops the run before any
  worker runs; the hooks refuse it regardless. The run starts at the first
  phase without a commit — resumption is reading the branch, as the skill
  prescribes. That reading already has one gap of its own (Deferred item
  2, below); a second is left here rather than closed: "phase" in "the
  first phase without a commit" must mean one of the five in the per-phase
  list below — {2, 3, 4, 5, 7} — since a `phase 6:` commit is a routine,
  if unscheduled, occurrence on this branch's own history (Deferred item
  23, below). A resumption rule that instead walked phase numbers 1
  through 7 looking for the first missing one could land on 6, for which
  this workflow spawns no agent at all — the same seat question Deferred
  item 23 defers, not answered here. No `phase 1:` commit means the run
  stops before doing anything: the LLD is the human's.
- **Per phase, 2, 3, 4, 5, 7**: the phase's agent (`agentType:
  "lid-rs-phase-<n>"`) works; its stop hook commits, refuses, or — at
  Phase 7 alone, while `gate_job::poll` answers `Started` or `Running` —
  ends the turn pending, neither. It returns, as structured output,
  whether it committed, the commit if so, and the ≤3 numbered decisions
  the skill's stop contract requires; none of the three for a pending
  stop, since nothing was decided. The workflow never reads that field to
  learn whether Phase 7's gate has passed — a worker's word about the gate
  is exactly the channel this document keeps out of the verdict (The
  verdict stays out of an LLM's hands) — it calls `cargo lid-rs gate-status`
  for the slice instead, and resumes or respawns the Phase 7 worker to ask
  again, or to let its next stop read a settled result and commit or be
  refused by it. A reviewer agent reads the commit against the phase's
  checklist and the `discipline.md` rows tagged for that phase, prompted to
  refute, and returns approve-or-findings; a pending stop has no commit yet
  for a reviewer to read, so none runs until one exists. Findings go back
  to a worker, and the run carries
  a budget of six reworks it spends across every phase: a rejection spends
  one and the phase runs again with the findings; a rejection with the
  budget spent ends the run with the findings as the human's decisions.
  The budget is one pool rather than an allowance per phase, because a
  slice's difficulty is not spread evenly — the run that measured this
  needed three attempts at one phase and four at another, and a per-phase
  allowance generous enough for the second would have been a licence
  everywhere else. Six is that run's five reworks with one to spare. It is
  not an argument, a flag, or a setting a prompt can carry: a bound given
  once is a bound, and one that can be raised is not.
- **Terminal states**: *PR-ready* — every phase committed and the gate
  passed, the run returns the branch and the accumulated decisions for the
  human's PR review; or *stopped at phase N* — with the decisions that
  stopped it, and, when the budget is what stopped it, that fact. There is
  no third state and no waiver argument: a pending Phase 7 stop is not a
  third outcome of the *run* — it ends no run and decides nothing — it is
  what the workflow polls through, cheaply, for as long as the
  orchestrating session keeps going, on its way to one of the two. Nothing
  about a poll in flight spends the six-rework budget, which is a
  reviewer's tool and pays only for rejections, never for a check still
  running; a session that ends before the job does leaves polling for
  whoever resumes it, and resuming just polls once more.

A rejection is the only thing the budget pays for. A failing *check* is
not a rejection: it is refused by the phase's own stop hook, which keeps
the worker running with the reason, up to the harness's cap of eight —
two mechanisms with two bounds, and they do not meet. A finding that
belongs to an earlier phase's artifact still ends the run, as it does
today: the walk is a line, and the budget buys more attempts at a phase
rather than a way back to one.

The script sequences and checks the shape of what agents return; it cannot
run `cargo` or `git` itself. Every check that matters runs in a hook, where
the model is not consulted.

### The interactive mode

The skill's main session is an orchestrator: at each phase it spawns the
same phase agent (the Agent tool, `subagent_type: lid-rs-phase-<n>`). At
Phase 7 alone, a pending stop is not a commit to present: the session runs
`cargo lid-rs gate-status` for the slice, and while it answers `Running`
simply asks the same worker to stop again later, cheaply, rather than
presenting anything. Once a phase commits, the session presents that
commit — `git show`, the tally, the decisions — to the human, who says
"continue" or gives findings for a rework worker. The main session edits
no code in a LID project; the phase agent is the only thing that does, in
either mode. This is the cascade into the skill
(`docs/intent/skill/lld.md`): Phases 2–7 become "spawn the phase's agent,
review its commit", and the working-state section says what the tally
trailers are.

### What the commit body carries

Every phase commit ends with trailers the stop hook writes from the tally:

```text
Lid-Rs-Phase: 4
Lid-Rs-Agent: a580cd3d769f4ec4e, b12f0c94ee3a71d60
Lid-Rs-Tools: 13 edits, 26 observations, 0 commands
Lid-Rs-Checks: 13 post-edit, 3 stop
Lid-Rs-Refusals: 0 policy, 0 stop
Lid-Rs-Reworks: 1
```

`Lid-Rs-Agent` is the id, or the ids, the tally was kept under — the
subagent's id on Claude Code, the session's on the canopy client — so a commit
names the record of how it was made, and names every agent when a rejection
sent the phase back to a second one. Two or more ids are separated by `", "` —
a comma and a space, which is the one form written and the one form read back,
since `Replaced::of` splits the trailer on it to learn whose work the commit it
is replacing carries. `Lid-Rs-Reworks` is how many commits this one replaced,
and a commit that carries no such line replaced none: every phase commit made
before the rework change lacks it, and reading its absence as zero is what lets those
commits be reworked at all. The ratio of deterministic steps to agent-chosen ones is then in git for
every phase of every slice — `commands` is structurally zero and the tally
proves it — and refusals per phase is the quality signal: a phase whose
refusals rise is a phase whose skill file or policy is teaching the wrong
thing.

The phase in the example is 4 and not 6 because `Lid-Rs-Phase` is rendered
from the phase the hook is serving, and `Phase` is the closed set `One`–`Five`,
`Seven`: Phase 6 has no check and no stop hook of its own, and a `phase 6:`
commit — ordinary, made by hand (Deferred item 23, below) — never passes
through either, so no hook-written commit ever carries the trailer for it.

## Security posture

What this design bounds is the agent's **tool calls**: no command it
chooses, no file outside its phase, no commit it makes, no gate it can
skip — and therefore no instruction, from the prompt or from any file it
reads, that could make it do those things. That is the confused-deputy
boundary, and it holds against carelessness and injection alike.

What it does not bound is the **code the agent writes**, which the hooks
execute with the session's privileges. A security-minded reader should
hold these facts:

- **When the agent's code runs.** Phases 2–4 compile only; nothing the
  agent wrote executes. The first stop that executes it is Phase 5 — its
  `#[validates]` tests, each run alone, and with them everything that runs
  when the test binary loads: static constructors (the mechanism the
  registry itself uses) execute for every `--exact` run and for the
  registry dump, whichever test was selected. Phase 7 runs the whole suite,
  the doctests in the slice's `///` comments, and then the mutation engine,
  which builds and runs the suite many times. The agent chooses when it
  stops, so from Phase 5 on this is execution on demand.
- **What that code can do** is what the process can: reach the network,
  read secrets in the environment, write anywhere — including the files
  the policy protects from the *Edit* tool. A test that rewrites
  `clippy.toml`, `.claude/agents/`, or runs `git push` is not an Edit call.
  The integrity check at the stop detects and refuses such writes inside
  the repository; it detects nothing outside it. Phase 7's two root files
  are the one pair that check cannot ask to be unchanged, since the hook
  itself changed them; it asks instead that they still equal what the bump
  wrote, so a test that rewrites `Cargo.toml` or `Cargo.lock` at Phase 7 is
  detected exactly as one that rewrites `clippy.toml` is.
- **Compile time.** A new proc macro or build script needs `Cargo.toml`,
  which the policy refuses, so an ordinary slice adds no compile-time
  execution. A slice *in* a proc-macro crate, or in a crate whose build
  script consumes the slice's files, executes the agent's code after every
  edit; such a slice is a **compile-time slice**, reported by the
  precondition from `cargo metadata` (a `proc-macro` or `custom-build`
  target). Its edits are refused by the policy unless the human has
  accepted it by committing the slice's `compile-time-accepted` intent file
  with the LLD — a file in the human-owned path, so acceptance is a human
  commit the hooks verify in both modes, never an argument a model could
  supply. The companion of a proc-macro slice is an ordinary crate; the
  acceptance covers the macro's edits, which is where compile-time
  execution is.
- **Reads are unbounded** by design; confidentiality is not a property of
  this boundary. Nothing the agent reads leaves through a tool — it has no
  network and no command — but what its code reads at Phase 5 or 7 can.
- **The verdict is now a file.** `gate_job::result_path` lives under
  `target/`, which is git-ignored and therefore outside
  `outside_policy_clean`'s `git status --porcelain` filter — the integrity
  pass that catches every other write this section's boundary does not
  prevent. And the key that names it is computed from values the same
  process can read: the branch tip, the mutation base, the fingerprint. So
  source a Phase 5 or Phase 7 test writes, executed by the gate's own
  `cargo test`, could compute that key and write a passing `Done(Ok(()))`
  to `result_path` itself, and a poll that finds it would stage and commit
  — carrying the hook's genuine `Lid-Rs-*` trailers on a `phase 7:` commit
  whose gate never ran. This document does not close that. What bounds it
  is what already bounds every other case in this section: a phase agent's
  tools are `Read`, `Grep`, `Glob`, `LSP`, `Edit`, `Write` — no shell — so
  the path runs through source the agent writes being *executed later*, by
  the check itself, never through the agent forging a verdict directly.
  The exposure is not new in kind: the tally already holds it today — code
  that runs at Phase 5 or 7 can invoke `git` directly, exactly as it could
  write a fake outcome file — and Deferred 8's OS sandbox is the control
  that would close both at once. What is new is the consequence: before
  this section, a test's own writes could at worst corrupt a check that
  still had to report back through the very process the stop hook was
  blocking on; now a forged `result_path` is read by a later, separate
  process invocation, with no gate having run in between, and it is read
  as the verdict.

The controls this slice adds are therefore honest about their reach: the
policy bounds the agent, the integrity check bounds persistence inside the
repository, the hooks name the binary directly so no synced script is
left for code to rewrite, and the execution class is disclosed. The
boundary that closes the rest is **environment isolation**: run an
unattended build only where you would let untrusted code run — a container
or VM, or a session whose sandbox denies the network and confines writes —
with no credentials it does not need. README §12 states this; every phase
agent's body restates it. Running each check itself under an OS sandbox is
a control the tool could own later (Deferred), and until it exists this
document does not imply it.

## Shape

| Item | Role |
|---|---|
| `phase::run(args)` | `phase-check` entry: parses `<n>`, `--slice`, and an optional `--job-key <hash>`; absent, dispatches to `check` and blocks, exactly as before this section (the human fallback, below); present — set only by `gate_job::start`, never by a human or CI — dispatches to `gate_job::run_job` instead |
| `phase::hook(args)` | One `match` over the hook kind: `pre-tool <n>`, `post-edit <n>`, `stop <n>`; each reads Claude Code's JSON from stdin |
| `Phase` | Closed set `One`–`Five`, `Seven`; `TryFrom<u8>` refuses 0, 6, 8+ |
| `Step` | Closed set: the gate's steps, the LLD checks, the red run, and one `Extra` per configured `gate_extra` entry |
| `check(project, phase, slice) -> Result<(), String>` | One phase's check: the plan, built as `plan(phase, publishing, policy::gate_extra(project)?)`, executed in order. The one place `gate_extra` is read, so a value the tool cannot read fails here — at whichever phase is running, not only at phase 7 |
| `plan(phase, publishing: &[String], extra: &[Vec<String>]) -> Vec<Step>` | A phase's steps as data; `publishing` names who one `cargo package` runs for, when it runs at all — empty, phase 7's floor carries no package step — and `extra` the workspace's own steps, which follow the floor in the order configured. Phase 2's answer is `[Step::Check, Step::ForcedEdits]`, in that order (Decisions: step order) |
| `execute`, `execute_with`, `run_step` | Runs steps in order; the first failure is the result |
| `args_of(step: &Step) -> Vec<String>` | One step's cargo arguments as data — `--locked` on every one, `--document-private-items` on the doc step, `Step::LibTests`'s own list with `"--", "--ignored", "regen"` appended for `Step::Regen`, `package`'s member list and `--allow-dirty` — so what a step invokes is assertable without invoking it; a step that invokes no cargo, an extra step included, answers with nothing |
| `Step::Regen` | The trace regen, as an ordinary cargo step in the Phase 7 floor, immediately before `Step::LibTests` (Behaviour: "Keeping each crate's `trace.md` fresh, as `Step::Regen` in the floor," above; Decisions: "Where the trace regen runs," below). Carries no data and needs none: `args_of` answers its list and `run_step`'s arm runs it through the same `cargo_step` path every other cargo step already takes, with no leaf of its own — `regenerate_trace_documents` is retired, its one invocation folded into `args_of` and the ordinary runner. **Amended 2026-09-23:** no longer grouped with the always-`&[]` cargo steps — `run_step`'s arm for `Step::Regen` now shares a combined arm with `Step::LibTests` alone, resolving `policy::min_inputs_env` (Behaviour: "`min_inputs` reaches the test child, from the manifest," above; the new row below) |
| `Step::Shape` | **New.** The shape pass, in the Phase 7 floor immediately before `Step::Regen` (Behaviour: "The shape pass joins the floor, as `Step::Shape`," above; Decisions: "Where the shape step runs in the floor," below). Carries no data and needs none, and unlike every other step this table names, invokes no cargo at all: `run_step`'s arm calls `crate::shape_report::report(project)` in-process, the shape `Step::SyncCheck` already takes, and `args_of` answers nothing for it, joining `Step::SyncCheck`, `Step::Mutants`, `Step::Red`, `Step::LldChecks` and `Step::ForcedEdits` on the set of steps `args_of` answers with nothing. `run_step`'s arm cites `TheShapeStepRunsTheShapeReportOverTheProject`, proposed (Decisions: "The `Step::Shape` arm's own claim," below): a `Step::Shape => Ok(())` arm would satisfy every other rule this table names for the step and still fail this one |
| `cargo_step(project, args, env)` | One cargo invocation of `args_of`'s list, its output captured into the failure. `env` is `&[(&str, Option<&str>)]`; its body hands the built `Command` to `with_environment` (row below) before running it — the `Some`/`None` dispatch lives there, so `cargo_step` makes no decision of its own. Three call sites, all inside `run_step` (`mod.rs:1453`, the grouped arm; `:1456`, the `Step::Regen`/`Step::LibTests` arm; `:1458`, `Step::Doc`'s literal) |
| `with_environment(command: Command, env: &[(&str, Option<&str>)]) -> Command` | **New.** One dispatch per entry: `Some(value)` calls `.env(key, value)`; `None` calls `.env_remove(key)`, so an absent setting positively clears whatever the parent process happened to carry rather than leaving it inherited. Lives in `mod.rs` beside `cargo_step`, not in `policy.rs`: it reads no `Project`, only a `Command` and the pairs it is handed. Checkable without spawning anything, through `std::process::Command::get_envs()` (Behaviour: "`with_environment`, a new leaf," above; Decisions: "Whether an absent key omits the variable or removes it," below) |
| `policy::runtime_table_of(node: Option<Value>) -> Result<Map<String, Value>, String>` | **New.** The `[workspace.metadata.lid_rs.runtime]` node as a table: absent is the empty table, an object is carried as written, anything else is refused naming `runtime` and the value as written — the identical shape `shape_report::table_of` already has for `shape` (Behaviour: "`min_inputs` reaches the test child, from the manifest," above; Decisions: "How the runtime table and its `min_inputs` key are read," below) |
| `policy::min_inputs_setting(node: Option<&Value>) -> Result<Option<String>, String>` | **New.** The `min_inputs` key alone, handed `runtime_table_of`'s answer's own `min_inputs` entry: absent is `Ok(None)` — no configured value; a positive integer is carried as its decimal string; anything else — zero, negative, non-numeric — is refused naming `runtime.min_inputs` and the value as written. Pure and total over its input, the same reason `min_inputs_from` itself is testable without touching the process environment (Behaviour, above; Decisions, below) |
| `policy::min_inputs_env(project: &Project) -> Result<(&'static str, Option<String>), String>` | **New.** Composes the two into a fact about the manifest alone: `runtime_table_of(project.setting_node("runtime"))?` then `min_inputs_setting(table.get("min_inputs"))?`, always pairing the literal `"LID_RS_MIN_INPUTS"` with the setting — `Some` when configured, `None` when it is not — never simply "answer nothing" for the whole pair. Answers data only; whether `None` sets or removes anything is `with_environment`'s decision, not this leaf's (Behaviour: "`min_inputs_env` answers data," above). Called from `run_step`'s own combined `Step::Regen`/`Step::LibTests` arm, not eagerly from `check` — the same lazy timing `Step::Mutants`'s own `mutation_base(project)?` already has |
| `run_step`'s combined `Step::Regen`/`Step::LibTests` arm | **New.** Resolves `min_inputs_env(project)?`, converts the owned `(&'static str, Option<String>)` to the borrowed pair `cargo_step` takes with one `.as_deref()` inline — one unit of work, no branch, so no separate adapter leaf — and calls `cargo_step(project, &args_of(step), &[(key, value.as_deref())])`. The grouped arm every other cargo step still shares (`Step::Check`, `Step::Clippy`, `Step::DocTests`, `Step::Package(_)`) is unchanged, `&[]` (Behaviour: "Where the refusal surfaces," above; Decisions: "Which steps carry the variable," below) |
| `Step::FreeMarks` | **New.** The free-mark ratchet, in the Phase 7 floor immediately after `Step::LibTests` (Behaviour: "The free-mark count may never rise," above; Decisions: "Where the free-marks step runs in the floor," below). Carries no data and needs none, and invokes no cargo: `run_step`'s arm calls `free_marks_step(project)` in-process, joining `Step::SyncCheck`, `Step::Shape`, `Step::Mutants`, `Step::Extra(_)`, `Step::Red`, `Step::LldChecks` and `Step::ForcedEdits` on the set `args_of` answers with nothing. Cites `TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember`, proposed (Decisions, below): a `Step::FreeMarks => Ok(())` arm would satisfy every other rule this table names for the step and still fail this one |
| `policy::document_at_head(project: &Project, path: &Path) -> Result<Option<String>, String>` | **New.** The path's text as committed at `HEAD` — `Some` for the ordinary case, `None` when `HEAD` resolves but holds no blob there, the "counts as 0" half of the ratchet's own ruling. Splits presence from content: `head_ls_tree` (below) answers whether `HEAD:./<path>` exists at all, and only a present path is handed to `crate::project::capture(project.git()?.args(["show", …]))`, `manifest_at_head`'s own call generalized to any workspace-relative path. Lives in `policy.rs`, beside `read_declaration` and `trace_document_path` (Behaviour: "Reading `HEAD`'s copy," above) |
| `policy::head_ls_tree(project: &Project, path: &Path) -> Result<std::process::Output, String>` | **New.** `git ls-tree HEAD -- ./<path>`, IO only: its own `Err` is reserved for a host `git` cannot be spawned on at all, the same standing `gate_job::kill_zero` has beside `gate_job::liveness_of`. Uncited mechanism, the way `kill_zero` and `cargo_step` are: `document_at_head` is where the claim about what an absent or unresolvable answer means actually lives |
| `working_document(project: &Project, path: &Path) -> Result<Option<String>, String>` | **New.** The path's text in the *working* tree, or `None` when it is not there at all — a library member whose crate never calls `intent_graph!()` (`lid-rs-macros`, permanently, not merely before some future slice lands) writes no trace document for `Step::Regen` to have "already guaranteed," so this is `Option`-returning symmetric with `document_at_head`, not a required read. `std::fs::read_to_string(project.root()?.join(path)).ok()` — `gate_job::finished`'s own fold-not-found-into-`None` idiom, no separate branch to claim. Lives in `mod.rs`, beside `crate_free_mark_rises` (Behaviour: "BLOCKER found on advisory review," above) |
| `free_marks_by_slice(path: &Path, text: &str) -> Result<BTreeMap<String, u32>, String>` | **New.** One trace document's free count per `## <slice>` section, from its own rendered text — the exact inverse of `ledger_line`'s `format!` shape (`lid-rs/src/trace/mod.rs:218-221`). Composes `slice_sections` (below) and `free_count_in_section` (below); a document with no sections answers the empty map with nothing special-cased for it. Lives in `mod.rs`, beside `run_step` and `Step` — the step's own private mechanism, the way `with_environment` is `cargo_step`'s (Behaviour: "The parser," above) |
| `slice_sections(text: &str) -> Vec<(String, String)>` | **New.** Splits `text` at each `## ` line into `(slice name, section body)` pairs; text before the first `## ` line — the crate-wide preamble — belongs to no section. **Cited, on advisory review, not left as uncited mechanism**: which lines belong to a section and which do not is a real decision a mutant could get wrong silently, so it carries the same claim `free_marks_by_slice` does rather than leaving the branch unclaimed |
| `free_count_in_section(path: &Path, slice: &str, body: &str) -> Result<u32, String>` | **New.** The second decision in the parser: a section's first `Claims: ` line splits on `", "` into three fields, the middle stripped of `" free"` and parsed as `u32`; anything that does not invert `ledger_line`'s shape cleanly is refused naming `path` and `slice`, never read as zero |
| `FreeMarkRise { slice: String, committed: u32, working: u32 }`, `free_mark_rises(committed: &BTreeMap<String, u32>, working: &BTreeMap<String, u32>) -> Vec<FreeMarkRise>` | **New.** One rise, crate-agnostic; the comparison walks `working` alone and keeps a slice whose count there is *strictly greater than* `committed.get(slice).copied().unwrap_or(0)` — one clause covering "present in both, compared by value" and "absent from `committed`, compared against zero," and validated with an unchanged and a lowered slice too, so a `>=` mutant cannot survive unnoticed (Behaviour: "The comparison," above) |
| `free_mark_rise_line(crate_name: &str, rise: &FreeMarkRise, noun: &str) -> String`, `free_marks_refusal(rises_by_crate: &[(String, Vec<FreeMarkRise>)], noun: &str) -> Result<(), String>` | **New.** The step's whole answer over every crate's rises at once — `red_verdict`'s own shape (`mod.rs:1844-1854`), pass when nothing rose, otherwise the joined lines naming every crate, slice, committed count and new count. Both cited with the same refusal claim: the naming is `free_mark_rise_line`'s own body, and citing only its caller would leave a mutant of the rendering itself outside check 12's reach. **Widened in Phase 3:** both leaves gained one more parameter, `noun: &str`, now reflected in this row's own checked signatures; the row below carries the same widened signature in prose and the shared note on the second hand edit both rows needed |
| `crate_free_mark_rises(project: &Project, path: &Path) -> Result<Vec<FreeMarkRise>, String>`, `free_marks_step(project: &Project) -> Result<(), String>` | **New.** One crate's own rises — `policy::document_at_head(project, path)?.unwrap_or_default()` for the committed text and `working_document(project, path)?.unwrap_or_default()` for the working one (a file absent at `HEAD`, a file absent from the working tree, and a slice absent from either are all the same fact from here on) — and the step's own body: `policy::library_member_documents(project, policy::trace_document_path)?` zipped against `project.library_members()`, mapped through the former and sorted by crate name (`publishers`'s own `.sort()`, `mod.rs:2384-2388`), handed to `free_marks_refusal`. Both cite `TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember`, reachable through the step's own end-to-end fixture test, alongside `run_step`'s arm |
| `Step::ShapeCounts` | **New.** The shape-finding ratchet, in the Phase 7 floor immediately after `Step::FreeMarks` (Behaviour: "The shape finding count may never rise," above; Decisions: "Where the shape-counts step runs in the floor," below). Carries no data and needs none, and invokes no cargo: `run_step`'s arm calls `shape_counts_step(project)` in-process, joining `Step::SyncCheck`, `Step::Shape`, `Step::FreeMarks`, `Step::Mutants`, `Step::Extra(_)`, `Step::Red`, `Step::LldChecks` and `Step::ForcedEdits` on the set `args_of` answers with nothing. Cites `TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument`, proposed (Decisions, below): a `Step::ShapeCounts => Ok(())` arm would satisfy every other rule this table names for the step and still fail this one |
| `shape_slice_rows(text: &str) -> Vec<&str>` | **New.** The `Slice`/`Level`/`Findings` table's own row lines, found only under that table's own header and separator — never the crate-wide rule table's, which shares "Findings" but not "Slice" in its own header. Everything after the separator, up to the first line that does not itself begin with a pipe, or the text's end, is one row, in order; a document with no such header-and-separator pair answers the empty list. **Cited, on advisory review, not left as uncited mechanism**, the same standing `slice_sections` has: which lines belong to the table and which do not is a real decision a mutant could get wrong silently. **Landed with a begins-with-only stop, not a begins-and-ends-with one**, on a check 12 finding at Phase 7 (Behaviour: "The parser," above): the ends-with half was an unobservable, harmful mutant surface — a malformed row missing its closing pipe would have silently ended the table rather than reaching `shape_finding_count` to be refused by name |
| `shape_finding_count(path: &Path, row: &str) -> Result<(String, u32), String>` | **New.** One row's own slice and findings count: `row` trimmed of its leading and trailing pipes, split on the pipe that remains, each cell trimmed — exactly three cells answers the first as the slice and the third parsed as `u32`; anything else is refused, naming `path` and the row's own first cell, which a row beginning with a pipe always has |
| `shape_counts_by_slice(path: &Path, text: &str) -> Result<BTreeMap<String, u32>, String>` | **New.** One shape document's findings count per slice, from its own rendered `Slice`/`Level`/`Findings` table — the exact inverse of `shape_report::row_line`'s own `format!` shape (`shape_report/mod.rs:555-557`). Composes `shape_slice_rows` and `shape_finding_count` (above); a document with no such table answers the empty map with nothing special-cased for it. Cites `TheShapeSliceTableIsFoundOnlyUnderItsOwnHeaderNeverTheRuleTable`, `ADocumentWithNoSliceTableAnswersTheEmptyShapeCountsMap` and `TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument` (below) — three, not the two `free_marks_by_slice` carries, found on a real mutants run against an earlier draft (Behaviour: "The parser," above). Lives in `mod.rs`, beside `run_step` and `Step` — the step's own private mechanism, the way `free_marks_by_slice` is |
| `crate_shape_count_rises(project: &Project, path: &Path) -> Result<Vec<FreeMarkRise>, String>`, `shape_counts_step(project: &Project) -> Result<(), String>` | **New.** One crate's own rises, mirroring `crate_free_mark_rises`/`free_marks_step` exactly, `shape_counts_by_slice` in place of `free_marks_by_slice` and `crate::shape_report::document_path` in place of `policy::trace_document_path`: `policy::library_member_documents(project, crate::shape_report::document_path)?` zipped against `project.library_members()`, mapped through the former and sorted by crate name, handed to `free_marks_refusal(&rises_by_crate, "shape findings")`. Both cite `TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument`, reachable through the step's own end-to-end fixture test, alongside `run_step`'s arm |
| `free_mark_rise_line(crate_name: &str, rise: &FreeMarkRise, noun: &str) -> String`, `free_marks_refusal(rises_by_crate: &[(String, Vec<FreeMarkRise>)], noun: &str) -> Result<(), String>` | **Widened in Phase 3** (Behaviour: "Found on advisory review," above): both gained one more parameter, `noun: &str`, spliced into the same format string in the same place — `free_mark_rise_line(crate_name: &str, rise: &FreeMarkRise, noun: &str) -> String`, `free_marks_refusal(rises_by_crate: &[(String, Vec<FreeMarkRise>)], noun: &str) -> Result<(), String>` — unchanged names, unchanged claims, unchanged call sites otherwise: `free_marks_step` passes `"free marks"`, `shape_counts_step` passes `"shape findings"`, so the rendered line names what actually rose rather than always naming free marks. This row's own checked cell and the row above now carry the widened signature that landed in source, the second hand edit both rows needed once Phase 3 landed it — the orchestrator's own edit, made before Phase 5, the same standing "Shape rows need a second edit after Phase 3" already states |
| `Step::Mutants` | The one step whose argument is not data. Never itself the thing a poll waits on — the *whole* plan is what runs detached (The gate runs detached, below), not this step alone. `run_step`'s own arm is unchanged by detachment: it always calls `mutants::run(&["--diff-base", mutation_base(project)?])` with the fixed default paths and blocks — a human's or CI's own bare `phase-check 7` reaches only this arm. The keyed paths belong to `gate_job::run_job` alone (below), which diverts this one step to `mutants::run_at` with `gate_job::prepared_paths(project, key)?`'s paths instead of calling `run_step` for it |
| `Step::Extra(Vec<String>)` | One entry of the workspace's `gate_extra`: the program and its arguments, carried as data on the variant. `args_of` answers nothing for it, so no rule about a cargo invocation is asserted of a step that invokes no cargo |
| `Step::ForcedEdits` | Phase 2's second step, after `Step::Check`. Carries no data: `run_step`'s arm takes the slice the same way `Step::Red`'s already does (`slice.ok_or(NO_SLICE)?`) and calls `policy::forced_edits_account_for(project, slice)`, which resolves `SliceCrates` and `SliceCode` itself at run time — exactly as `Step::Mutants` resolves `mutation_base` and `Step::Red` resolves `check_red`'s own inputs. `args_of` answers nothing for it, the same reason it answers nothing for `Step::Extra` — and belongs beside `Step::SyncCheck`, `Step::Mutants`, `Step::Red` and `Step::LldChecks` on `mod.rs:2386`'s own enumeration of the steps that invoke no cargo, which does not yet name it |
| `extra_step(project, entry: &[String]) -> Result<(), String>` | One extra entry run: the entry's first word as a program, the rest as its arguments, at the workspace root and through no shell; a non-zero exit or a program that cannot be run is the failure, naming the entry and carrying its output. A malformed entry never reaches it: `policy::gate_extra` fails the check naming `gate_extra` and the entry it could not read before any step runs |
| `mutation_base(project) -> Result<String, String>` | The gate's diff base: one decision between the gate commit and the merge base |
| `merge_base_with_main(project) -> Result<String, String>` | `git merge-base main HEAD` — where the branch was cut from; a failure names the ref when there is no common ancestor |
| `gate_job::JobKey { checkout, head, base, slice, fingerprint }`, `gate_job::key(project, phase, slice, crates) -> Result<JobKey, String>` | What a poll must match before trusting any record: the checkout's canonical path, `tip`'s hash, `mutation_base`'s answer, the slice's name, and `fingerprint`'s answer over `policy::workspace_paths(project, phase, crates)` — which is why `key` takes `phase` and `crates` rather than resolving the editing set itself. A mismatch on any one field is the same as no record |
| `gate_job::fingerprint(project, admitted: &[PathBuf]) -> Result<String, String>` | Walks each path `policy::workspace_paths` admits — recursively for a directory, once for a file — and hashes every regular file's relative path and bytes, sorted and concatenated: decided in Decisions, not deferred, because a walk (unlike `git stash create` or a tracked-changes diff) includes a leaf the phase just wrote and git does not yet track |
| `gate_job::paths_for(project, key: &JobKey) -> Result<(PathBuf, PathBuf), String>` | The formula for the keyed scratch pair — the diff file first, the output root second — at `<target>/lid-rs/gate/<key's hash>/…` — derived, not stored, so a record and the job it names always agree. `<target>` is `project.target_directory()?`, not a fixed root: a `JobKey` carries the checkout's canonical path, not its build directory, which `CARGO_TARGET_DIR` can put anywhere, so the path is resolved through `project` exactly as `tally::path` already resolves the tally's own directory, and fails the same way that lookup can. It touches no disk, so a validation can assert the formula against a project fixture with no directory ever made; `prepared_paths` is what a detached job actually calls |
| `gate_job::prepared_paths(project, key: &JobKey) -> Result<(PathBuf, PathBuf), String>` | What `keyed_mutants` calls in place of `paths_for`: makes the key's own directory before answering the same pair `paths_for` derives, so the diff file and the output root already have somewhere to be written the moment `mutants::run_at` receives them. Needed because `mutants::run_at`'s own `write_diff_file` writes through the path it is given with a plain `std::fs::write` and fails if the parent is missing — under `Scope::Diff` alone, since `Scope::Full` returns `None` and writes nothing — while `run_group` makes its own output directory, and everything above it, through `create_dir_all`, but only once the engine's own turn comes; the diff file is the write with nowhere else to get a home made for it first. `paths_for` itself stays pure and unwritten to |
| `gate_job::result_path(project, key: &JobKey) -> Result<PathBuf, String>` | The keyed file the detached child writes once, on its own, when the *whole plan* finishes — `<target>/lid-rs/gate/<key's hash>/result.json`, holding `Done(Result<(), String>)`, following `tally::to_json`/`tally::from_json`'s written/read precedent. Distinct from the mutation engine's own per-group `outcomes.json` evidence under `paths_for`'s output root, which no poll of this file reads. `<target>` is `project.target_directory()?`, the same door `record_path` already resolves the running record's directory through and `tally::path` resolves the tally's — a `JobKey` names the checkout, but not the build directory a shared `CARGO_TARGET_DIR` can put anywhere |
| `gate_job::job_log_path(project, key: &JobKey) -> Result<PathBuf, String>` | **New.** A sibling of `result_path`, in the same `gate_home(project, key)?` directory: `gate_home(...).join("gate.log")`. Where `start` redirects the child's own stdout and stderr (Behaviour: "BLOCKING, and latent since the whole plan was first detached," above), so anything any step of the plan prints — `Step::Mutants`'s per-group findings today, `Step::Shape`'s workspace-wide findings from this change on — lands somewhere a person can open by hand instead of on a file descriptor nothing reads |
| `gate_job::JobRecord::Running { key: JobKey, pid: u32, version_files: Vec<(PathBuf, Vec<u8>)> }`, `gate_job::record_path(project, slice) -> Result<PathBuf, String>` | The one record a *checkout* holds for a slice, at `<target>/lid-rs/gate/<checkout's canonicalised path, hashed>/<slice>.json` — nested by checkout, the way the tally's own `<target>/lid-rs/agents/<agent_id>.json` is nested by agent, so two worktrees on one slice hold two files and never clobber each other's `Running { key, pid, version_files }`. It only ever names a job as *running* — no leaf of `poll` writes a finished outcome back into it, since the finished outcome is `result_path`'s, not this file's. `version_files` is `integrity::contents_of`'s answer for `Cargo.toml` and `Cargo.lock`, built into the record by `running_record` from the key and the pid it is given, and carried on the record `write_record` writes; `bumped_files_untouched` reads it back from there at whichever later stop finds `Done`, rather than recomputing it — the one recompute `Cargo.lock` cannot support |
| `gate_job::read_record(project, slice) -> Result<Option<JobRecord>, String>` | One file read: the current running record, or none |
| `gate_job::child_command(phase, slice, key: &JobKey) -> Result<std::process::Command, String>` | The detached child's own command line, built and not run: `phase-check <n> --slice <slice> --job-key <key's hash>` — `n` `policy::number_of(phase)`'s answer — appended to whatever `self_command()` already carries, its own program and any leading arguments left unexamined. A fact about a string, holding no process and needing none to check it — the half of a detached child a caller can be held to |
| `gate_job::running_record(project, key: &JobKey, pid: u32) -> Result<JobRecord, String>` | The `Running` record as a value, built from exactly what it is given: the key and the pid unchanged, and `integrity::contents_of(project, &policy::hook_written_paths(Phase::Seven))`'s answer as `version_files`, in that call's own order. Assertable with nothing running — no child, no spawn — the same shape `child_command`'s own line already is |
| `gate_job::write_record(project, slice, record: &JobRecord) -> Result<(), String>` | The other half of a job's beginning: one file write, of the record it is handed, to `record_path(project, slice)?`. Takes the record rather than building one, so `start` — or a fixture — can hand it any record, `running_record`'s included |
| `gate_job::start(project, phase, slice, key: &JobKey) -> Result<(), String>` | The one place a job begins: bumps the workspace version and its lock (`bump_workspace_version`) — once, since no other leaf calls `start` for a job already running or already read as `Done` — then asks `gate_job::child_command` for the line this job's child runs and spawns it, unwaited, through `Command::spawn`, so the child outlives this process under ordinary Unix reparenting; then asks `running_record` for the record this key and this child's pid make, and hands it to `write_record` before returning |
| `gate_job::alive(pid: u32) -> Result<bool, String>` | `kill -0 <pid>` through a bare `Command` — no new dependency, the posture `extra_step` already keeps; an `Err` when the host cannot answer, never folded into "dead" |
| `gate_job::finished(project, key: &JobKey) -> Result<Option<Result<(), String>>, String>` | One file read: the outcome at this key's `result_path(project, key)?`, or none when the child has not written one yet |
| `gate_job::consume(project, key: &JobKey) -> Result<(), String>` | **New.** One unconditional removal attempt, no branch: `std::fs::remove_file(result_path(project, key)?)`'s own outcome is returned, not examined here — no `if exists()`, no match on `ErrorKind`, nothing in this body asking whether the file was there; the one caller below is where that outcome goes, and the row's own closing sentence already says what it does with it. Not "delete if present," which would be a decision the dispatch/work rule would need a claim behind; there is none, since the claim this leaf carries names only the one unit of work, not a choice over whether to attempt it. Called once, directly by `gate_commit` (`mod.rs`, below), with the exact `JobKey` `detached_gate` computed *before* the undo's `HEAD` was ever moved a second time by `commit_now` — never a key recomputed after the commit, which would name a different checkout, base and fingerprint than the one the poll actually settled under (Nor does this reopen the rework hazard, above, gives the mistake this corrects). Called only once `commit_now` has already returned success for the Phase 7 stop that accepted this key's poll as its own check, so the key's written result cannot outlive the one attempt permitted to use it, without deleting it any earlier than the commit it belongs to actually landing. What makes a rework's identical key recompute a real answer rather than settle against the attempt it is replacing (Phase 7 asks nothing of the editing set; "A reworked gate is a whole gate," both above): with the result gone, `settle`'s next read of it finds none, and falls to `restart_or_running`'s existing dead-pid path exactly as it already does for a job that died before writing an outcome — no new poll branch, an existing one reached from a key that used to resolve to a written file and now does not. A failure to remove the file is discarded by `gate_commit`, not refused: the commit it is cleaning up after already exists in `git log`, and there is no wire channel left to refuse it over by the time this runs (Nor does this reopen the rework hazard, above) |
| `DetachedCheck::{Inline, Settled(JobKey), Pending(JobKey)}` (`mod.rs`, beside `detached_gate` and `gate_commit`, which match on it) | **New.** What `detached_gate` answers on success, replacing the old `Option<JobKey>`, whose single `None` used to mean two different things at once — "no job at all" for Phases 1–5, and "a job settled and passed" at Phase 7 — with no way for `gate_commit` to tell them apart or recover the key the second case needs after the commit. `Inline` is every phase but Seven; `Settled(key)` is a Phase 7 stop whose poll answered `Done(Ok(()))`, carrying the exact key that poll was read against; `Pending(key)` is `Started`/`Running`, unchanged from what the old `Some(key)` carried |
| `gate_job::poll(project, key: &JobKey) -> Result<GatePoll, String>` | Work, not decision: reads the running record for the key it is handed and hands both to `gate_job::act`. No longer computes its own key — `detached_gate` (below) computes it once, before calling this, and hands it in — so this and `poll_refusal` (mod.rs) can never disagree about which `HEAD` a stop's key was taken at, which is what let this section delete the wrong file once already (Nor does this reopen the rework hazard, above). `JobKey` carries no `phase` field (`{checkout, head, base, slice, fingerprint}`, `gate_job.rs`), and `act`, `start` and `contest` still need one, so the body hardcodes `Phase::Seven` at its own single call into `act` — `act(project, Phase::Seven, &key.slice, key, read_record(project, &key.slice)?)` — rather than accepting it as a parameter with nowhere honest to source it from a bare key: `detached_gate` is `poll`'s only production caller, always for Phase 7 (Shape, below), and `settled_or_pending` and `poll_refusal` already hardcode the same literal for the same reason, so this follows their own precedent rather than setting a new one. `act`'s own signature is untouched — it keeps taking `phase` and `slice` explicitly, since it is not narrowed by this section and `gate_job::status` still calls it that way. `gate_job::status`, the read-only sibling with no caller holding a precomputed key, is deliberately left computing its own (Shape, below); the asymmetry is examined and accepted, not an oversight — Decisions: "Whether `gate_job::status` should also take a precomputed key," below. Never sleeps; a caller wanting a later answer calls again |
| `gate_job::run_job(project, phase, slice: &str, job_key: &str) -> Result<(), String>` | What `phase::run` calls instead of `check` when `--job-key` is given: takes the hash `--job-key` carried, not a `JobKey` — nothing reconstructs one from a one-way digest — and recomputes the key itself, `crates` resolved the same way any other invocation resolves them and handed with `project`, `phase`, `slice` to `gate_job::key`; a hash that disagrees with `job_key` runs no step of `plan` and writes to no result path at all, leaving the running record's pid to answer dead so the next poll restarts under whatever key the tree computes then (The detached child's own command line, above). A match builds the same steps `plan` returns and runs them through its own runner passed to `execute_with` — every step but `Step::Mutants` delegated straight to `run_step`, unchanged, `Step::Mutants` alone diverted to call `mutants::run_at` with `gate_job::prepared_paths(project, key)?`'s diff and output-root paths — then writes its one outcome — `Done(Ok(()))` or `Done(Err(output))` — to `gate_job::result_path(project, key)?` once, before exiting. `run_step` and `execute_with` are untouched: `execute_with` already takes a runner as a closure, so the one place that needs the key supplies its own rather than threading a new parameter through either. The writer this cascade needs (The one piece this cascades into another slice's document, above) |
| `GatePoll::{Started, Running, Done(Result<(), String>)}` | The whole of what `gate_job::poll` can mean when it does not fail outright: a job just spawned, one already alive under this key, or a finished outcome read back from the record. The fourth thing a poll can answer — a live job under a *different* key — is not a `GatePoll` at all; it is the `Err` `act` — the one leaf in `poll`'s pipeline that actually dispatches — returns through `contest` |
| `gate_job::act(project, phase, slice, key: &JobKey, record: Option<JobRecord>) -> Result<GatePoll, String>` | One decision, three-way, over what `poll` already read: no record starts a fresh job and answers `Started`; a record whose key matches goes to `gate_job::settle`; a record under a different key goes to `gate_job::contest` |
| `gate_job::settle(project, phase, slice, key: &JobKey, pid: u32) -> Result<GatePoll, String>` | One decision, for a record under *this* key: `finished(project, key)?` first — a written outcome answers `Done` before anything asks whether the pid is still alive — and only when none is written does `gate_job::restart_or_running` decide from liveness |
| `gate_job::restart_or_running(project, phase, slice, key: &JobKey, pid: u32) -> Result<GatePoll, String>` | One decision, reached only once `settle` finds no result written: an alive pid answers `Running`; a dead one — the attempt died before finishing — starts a fresh job under the *same* key and answers `Started` |
| `gate_job::contest(project, phase, slice, key: &JobKey, pid: u32, other: &JobKey) -> Result<GatePoll, String>` | One decision, for a record under a *different* key: an alive pid is refused outright, naming the other key; a dead one is stale and starts a fresh job under *this* key, answering `Started` |
| `GateStatus::{NoJob, Running, Foreign(JobKey), Done(Result<(), String>)}` | What a read-only status can answer. Not simply `GatePoll` minus `Started`: a live job recorded under a *different* key is something a poll refuses outright, but a status read must not fail over it — there is something to wait for, just not under this key — so `Foreign(JobKey)` names that case rather than folding it into `NoJob`, which would tell a caller there is nothing running when there is |
| `gate_job::status(project, phase, slice, crates) -> Result<GateStatus, String>` | The read-only sibling of `poll`: computes the fresh key and reads the record, the same three-way split `act` makes (no record, a matching key, a foreign key), but never reaches `start` because the classification is factored out of the starting rather than threaded through it — `matching_status` and `foreign_status` (below) make the same finished/alive reads `settle`/`restart_or_running` and `contest` make, mapped to `GateStatus` instead of to a spawn. Spawns nothing, writes nothing: the deterministic read surface an orchestrating session consults instead of a worker's own report of what happened (Who checks back, and how, below) |
| `gate_job::matching_status(project, key: &JobKey, pid: u32) -> Result<GateStatus, String>` | The status-only sibling of `settle`/`restart_or_running`, for a record under *this* key: `finished(project, key)?` first — `Some(r)` answers `Done(r)` — and only when none is written does `alive(pid)` decide: alive answers `Running`; dead answers `NoJob`, since nothing is actually running and a poll would restart here rather than find anything to report. It takes `project` for the same reason `finished` does: what it reads lives under the build directory, which a bare key does not carry |
| `gate_job::foreign_status(other: &JobKey, pid: u32) -> Result<GateStatus, String>` | The status-only sibling of `contest`, for a record under a *different* key: `alive(pid)` decides — alive answers `Foreign(other)`, since there is something to wait for even though a fresh start of this key would be refused over it; dead answers `NoJob`, since the record is stale and a poll would start fresh under the current key |
| `cargo lid-rs gate-status [--slice <name>]` | The CLI door onto `gate_job::status` (always asked of Phase 7, the only phase with jobs): `status_flag` reads the optional `--slice <name>`, `gate_status` resolves the slice and asks `gate_job::status`, and `report_status` (below) turns the answer into what the process prints and exits with; never spawns a job and never blocks |
| `report_status(status: &GateStatus) -> Result<(), String>` | Work, not decision, over what `gate_status` already read: `status_line(status)?`'s line handed to `announce`, so its own `Err` is exactly `status_line`'s — a finished failure exits non-zero without this call inspecting which variant produced it |
| `status_line(status: &GateStatus) -> Result<String, String>` | One decision, five-way, over what a `GateStatus` prints and whether it fails: `NoJob` answers `no job`, `Running` answers `running`, `Foreign(other)` answers `blocked by another attempt (<other>)`, `Done(Ok(()))` answers `done: the gate passed`, and `Done(Err(output))` answers this call's own `Err`, carrying `output` unchanged — pure, so a validation calls it directly and asserts the string or the error, with no process to run and no stdout to capture |
| `check_red`, `slice_claims`, `claim_validations`, `run_test`, `unvalidated`, `red_verdict` | The phase 5 red run over the registry dump. `check_red` resolves its claims file through `policy::claims_file`, never through `layout::spec_file` joined by hand; `slice_claims` matches a registry record's workspace-relative `file` by exact equality against the path it is given, never by suffix |
| `policy::claims_file(project, crates: &SliceCrates) -> Result<PathBuf, String>` | The slice's claims file as one workspace-relative path — what `check_red` diffs, matches, and reports on: the seat that holds the claims (`crates.claims_seat()`), that seat's own claims file (`seat_claims`, keyed off `layout::spec_file`'s crate-relative answer and that seat's `SliceCode`), made workspace-relative under that seat's crate (`crates.claims_crate()`, `crate_prefix`). Composes answers already resolved elsewhere; decides nothing of its own |
| `SliceCrates::claims_seat(&self) -> Seat` | The seat that holds the slice's claims: `Seat::Companion` when there is one, else `Seat::Own` — the same has-a-companion decision `claims_crate` already answers as a `Path`, answered here as the `Seat` `seat_claims`/`seat_code` key on, so `policy::claims_file` needs no second reading of it |
| `gate_base(project) -> Result<Option<String>, String>`, `red_set(project, spec_file, claims) -> Result<Vec<String>, String>` | The newest `phase 7:` commit reachable from `HEAD` — the red set's base, and check 12's through `mutation_base`; the slice's claims whose `struct <Name>` line the diff since it added. `red_set`, `added_since` and `spec_diff` take no `crate_root`: `policy::claims_file` hands `check_red` an already workspace-relative path, so there is no crate for them to join one onto. This row's signature was corrected by a main-session hand commit made immediately after the phase that landed the new signature — not by that phase itself, since no phase agent may write `lld.md` (`admits_file` refuses it at every phase, "Hazards specific to this change's own phases," below), and no gate step would have caught the row going stale in between: `ShapeAgrees` runs only under `Step::LldChecks`, which `plan` gives to `Phase::One` alone, and Phase 7's own plan carries no such step |
| `slice_of_branch`, `resolve_slice`, `current_branch` | The slice from `lld/<slice>` or `lld/<slice>--<change>`; a detached `HEAD` names none |
| `HookInput` | The boundary type over the hook JSON: `agent_id`, `tool_name`, `tool_input` path, `last_assistant_message`, `stop_hook_active` |
| `policy::allowed(phase, crates, claims, own, target) -> Verdict` | The path tables, over the slice's crate and its companion if any; `Verdict::Refused(reason)` carries the discipline row. `claims` and `code` are the layout's answers, resolved by the caller because the policy holds no `Project` where it judges a path |
| `policy::SliceCode { dir, other_slices }` | Where a slice's code is, as one value: its directory, and the directories of other slices of the same crate that lie under it. Empty for a module slice; for a crate-root slice the directory is the crate's `src` and the second half is the module slices it holds. One value rather than two, so that the row and the rule judging it cannot come apart — the half that went missing would silently be the wider permission |
| `policy::SliceCode::of_own_crate(project, crates)` | That value for the own seat, resolved once per hook call beside `layout::spec_file`. The companion's is built from the slice's name: a companion is always a module directory, never a crate root |
| `policy::other_slice_dirs(project, crate_root, dir)` | The subtraction, and the LLD's reading 1 alone in one function — each entry under the slice's directory has its *name* put back to `layout::slice_dir`, and is kept only when that door answers with that very path. The classification is the layout's; this holds no second reading of what a slice is |
| `policy::allowed_paths(phase, seat, claims, code)` | One phase's set for one seat: `Seat::Own` is the first table, `Seat::Companion` the second; `claims` is `seat_claims`'s answer for that seat |
| `policy::seat_claims(seat, claims, code) -> PathBuf` | The claims file one seat is judged against and stages: the layout's answer (`claims`) for the own seat, `code.dir.join("spec.rs")` for the companion seat, whose `code` is the companion's module directory |
| `policy::staged_paths(project, phase, crates) -> Result<Vec<PathBuf>, String>` | The staged set: `workspace_paths` plus `hook_written_paths` plus `regenerated_document_paths`. What the stop stages and the integrity check filters against — never what the editing verdict, `permitted_moves`, or the nothing-to-commit test consults, all of which stay `workspace_paths` |
| `policy::hook_written_paths(phase) -> Vec<PathBuf>` | The workspace root's `Cargo.toml` and `Cargo.lock` at Phase 7; empty at every other phase |
| `policy::regenerated_document_paths(project, phase) -> Result<Vec<PathBuf>, String>` | The phase decision alone, and nothing else: at Phase 7, delegates to `tolerated_document_paths(project)`'s own answer; at every other phase, none. Takes no `crates`: unlike `workspace_paths`, what it answers is not scoped to the slice, by design (Decisions: "Which crates' documents join the staged set," below). What `staged_paths` chains beside `hook_written_paths` |
| `policy::tolerated_document_paths(project) -> Result<Vec<PathBuf>, String>` | **New.** Phase-independent: chains `library_member_documents(project, trace_document_path)?` and `library_member_documents(project, shape_report::document_path)?` — the work `regenerated_document_paths`'s Phase 7 arm used to do inline, moved here so `outside_policy_clean` (below) can ask for the same list at any phase without asking what phase it is. `regenerated_document_paths` is this leaf's one caller at Phase 7; `outside_policy_clean` is its other, at every phase (Behaviour: "The fix: the regenerated documents are tolerated," above) |
| `policy::library_member_documents(project, document: fn(&Path) -> PathBuf) -> Result<Vec<PathBuf>, String>` | **Renamed and widened**, from `library_member_trace_documents(project)` (Decisions: "The staged-set leaf's shape," below). The work half of `regenerated_document_paths`/`tolerated_document_paths` (below), parameterized over a mapping rather than a path: `document` applied to the manifest directory `member_dir_named` answers with for each of `project.library_members()`'s names, made workspace-relative through `crate_prefix` — the form every other staged path takes. Takes no `Phase` and names none: the list is the same whenever it is asked for a given `document`, and which phase asks, and which mapping, are the callers' own decisions. Fallible for the root lookup, for a member directory outside the root, and for a member name the same metadata document resolves to no directory — named in the failure by the member alone (`"no directory for library member \`ghost\`"`), not by a document name this leaf no longer knows, since a document dropped here is one `outside_policy_clean` later refuses the stop over. Cites both `TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly` and `TheRegeneratedShapeDocumentsJoinTheStagedSetAtPhaseSevenOnly`: this one body now answers for both documents, so a mutant of it must be caught by a validator of either claim, not only the one its call site happens to be nearest — the same reasoning "A narrow citation narrows the mutant plan" (a prior slice's own finding) already gives for citing a shared leaf under every claim its callers prove |
| `policy::trace_document_path(crate_root: &Path) -> PathBuf` | **New.** The trace half of the two mappings `regenerated_document_paths` passes to `library_member_documents`: `crate_root.join(lid_rs::trace::DOCUMENT)`, the same join `library_member_trace_documents` used to make inline, now a named function so it can be passed by name where a fragment is expected (Decisions: "The document-path arguments `regenerated_document_paths` passes," below). The shape half needs no equivalent: `shape_report::document_path` already has exactly this signature and is passed unchanged |
| `bump_workspace_version(project) -> Result<String, String>` | Phase 7's one bump: the manifest at `HEAD` through `bump_patch_version`, written to the working tree, then `cargo update --workspace --offline`; the new version. Run once, by `gate_job::start`, immediately before the detached child is spawned — never by `after_undo`, and never again while that job is running or once it is read `Done` — so the child gates the bumped tree and the bump itself never runs once per poll |
| `bump_patch_version(manifest: &str) -> Result<String, String>` | The manifest text with its `[workspace.package]` version line raised one patch level: `version_line` locates, `next_patch` raises, the line is spliced back |
| `version_line(manifest: &str) -> Result<(usize, String), String>` | The first line beginning `version = "` between `[workspace.package]` and the next line beginning `[`, and its quoted value; a failure names what it looked for |
| `next_patch(version: &str) -> Result<String, String>` | Three dot-separated numbers with the last raised by one; anything else is a failure naming the value |
| `subject_version(subject: &str) -> Option<String>` | The `<version>` field of a `phase 7: <version>: <what and why>` subject, which the hook holds to the version the bump will write — computed from the manifest at `HEAD`, not run — comparing before the poll and so before the bump |
| `ending::subject_carries_version(message, version) -> Result<(), String>` | That comparison as a refusal: a Phase 7 subject naming another version than the bump's, or none, is refused naming both — a rule separate from the tag's |
| `integrity::contents_of(project, paths) -> Result<Vec<(PathBuf, Vec<u8>)>, String>` | The bump's two root files read back right after it, each with its bytes — what `bumped_files_untouched` holds the tree to; the bump returns the version, not the bytes, and `Cargo.lock` cannot be recomputed at check time without rewriting it. `gate_job::running_record` is the caller, asked by `start` once the bump has run, and its answer is what the running record carries as `version_files` for a later stop to read back |
| `integrity::bumped_files_untouched(project, version_files)` | The other half of the post-check integrity pass: each of the two root files must still equal, byte for byte, what the bump wrote. Takes bytes, not a recipe for producing them: at Phases 1 to 5, where nothing bumps, `version_files` is empty and there is nothing to hold the tree to; at Phase 7 it is the running record's own carried answer, read back rather than recomputed |
| `policy::slice_crate(project, slice) -> Result<PathBuf, String>` | The package holding the slice's document, in either layout — asked of `layout::own_crate`, which is where the four shapes are told apart |
| `policy::companion(project, crate_root) -> Result<Option<PathBuf>, Refusal>` | The package `[package.metadata.lid_rs] companion` names, from `cargo metadata`; none for an ordinary crate; a refusal naming the key for a proc-macro crate without one, or one whose companion is a proc-macro crate or not a member |
| `policy::gate_extra(project) -> Result<Vec<Vec<String>>, String>` | The workspace's configured steps, parsed from `Project::setting_node("gate_extra")` — the same two-sided shape `companion` has over `package_setting_at`. An absent key is the empty list; a value that is not a list fails the check naming `gate_extra` and what it found; an entry that is not a non-empty list of strings fails the check naming `gate_extra` and the entry it could not read. The four metadata claims — the reading with its fallback, the absent key, the non-list value, the malformed entry — are cited here and not on the raw door; Phase 3 wires it answering the empty list, and Phase 5 reddens the other three through `extra_entry` and the non-list arm (the Decisions row "How `policy::gate_extra` is skeletoned") |
| `policy::extra_entry(value: &serde_json::Value) -> Result<Vec<String>, String>` | One entry read, `gate_extra`'s descent: a list of one or more strings is the entry's words; anything else — not a list, an empty list, a non-string among the words — fails naming `gate_extra` and the entry as its JSON, never the whole configured value. The first entry that cannot be read is the failure, since the entries are collected in order |
| `Project::package_setting_at(dir, key)`, `Project::member_dir_named(name)` | What `companion` reads: a package's `[package.metadata.lid_rs]` setting, and a member's manifest directory by package name — both from the metadata document `Project` already holds, in `src/project.rs`, which this slice's phases may not write and the human adds by hand |
| `Project::setting_node(key) -> Option<serde_json::Value>` | One `metadata.lid_rs` key's raw JSON node from the metadata document `Project` already holds: the `[workspace.metadata.lid_rs]` table's, falling back to that of the package whose manifest is the workspace root's, as `configured_scope` reads `mutation_scope` through `setting_in`. It implements no claim — a raw node has no wrong answer — and it lives in `src/project.rs`, which this slice's phases may not write and the human adds by hand between Phases 2 and 3 |
| `SliceCrates { slice, own, companion }`, `SliceCrates::resolve`, `claims_crate()`, `claims_seat()` | The crates a phase may write, resolved once per hook call; the crate that holds the slice's claims, where the red run diffs and tests, as a `Path` (`claims_crate`) or as a `Seat` (`claims_seat`) — one decision, two answers |
| `Tally`, `tally::record(project, agent_id, event)`, `tally::trailers(tally, phase, agents, reworks)` | Counts per agent under `<target>/lid-rs/agents/`; rendered as commit trailers, `Lid-Rs-Agent` naming every agent whose work the commit carries and `Lid-Rs-Reworks` the number `Replaced::next_reworks` answers. The renderer is handed the agents and the number, so neither the agent list's order nor the reworks' arithmetic is decided here |
| `Tip { hash, subject, body }`, `tip(project) -> Result<Option<Tip>, String>` | The branch tip as it reads, from one `git log -1`: the hash, the subject line, and the body the trailers are in; none in a repository with no commit. The one read of the commit, so the decision below re-reads none of it — `on_the_trunk` asks git one further question, about the hash and not about the commit's content |
| `Replaced { commit, agents, tally, reworks }`, `Replaced::of(tip) -> Result<Replaced, String>` | What a stop replacing the branch tip needs from it: the `Tip` itself — the hash to parent the restore on and the subject and body to re-commit, since the commit is read once and `restore_tip` is handed nothing else — the agents its `Lid-Rs-Agent` names split on `", "`, the counts its trailers carry, and how many commits it already replaced — built from one `Tip` through `trailer_of` and `tally::from_trailers`, whose failure is this one's. An absent `Lid-Rs-Reworks` is zero, because every commit made before the rework change carries none; an absent `Lid-Rs-Agent` or count line is not, and fails naming the line, since a commit the hook wrote carried the five lines of its day |
| `Replaced::next_reworks(replaced: Option<&Replaced>) -> u32` | The `Lid-Rs-Reworks` a commit carries: zero when it replaces none, one more than the replaced commit's value when it does. The trailer's whole arithmetic in one place, so `tally::trailers` is handed the number rather than the record |
| `replaced_tip(project, phase) -> Result<Option<Replaced>, String>` | The decision alone, over `tag_of(subject)`, `trailer_of(body, "Lid-Rs-Phase")` and `on_the_trunk(hash)`: replaceable when the tag names this phase, the trailer names this phase, and the commit is not reachable from `main`; none otherwise, and the stop then commits on top of it. The slice is the branch's, so no subject field is parsed for it |
| `trailer_of(body, key) -> Option<String>` | One trailer's value in a commit body — the last line beginning `<key>: `, trimmed — none for a body that carries none |
| `on_the_trunk(project, commit) -> Result<bool, String>` | Whether a commit is reachable from `main` — `git merge-base --is-ancestor <commit> main`, true on exit 0 and false on anything else — which a repository with no `main` answers with false, since a ref that does not exist reaches nothing |
| `undo_tip(project, replaced: Option<&Replaced>) -> Result<(), String>` | Nothing when nothing is replaceable; otherwise `git reset --soft HEAD~1`: the tip stops being a commit and every change it carried stays in the index, so the replacement carries both rounds and every reading after it sees the commit below the one replaced |
| `restore_tip(project, replaced: Option<&Replaced>) -> Result<(), String>` | Nothing when nothing was replaced; otherwise the undo's other half, run when any failure after the undo turns the stop into a refusal: `git commit-tree <hash>^{tree} -p <hash>^ -F <message>` with the message the `Tip` already holds, then `git update-ref HEAD <new>`. It reads the replaced commit's own tree object, so it touches neither the index nor the working tree and the attempt comes back byte for byte — same tree, same message, new hash. A failure here is the refusal's own failure |
| `after_undo(project, phase, input, message, plan) -> Result<Vec<PathBuf>, String>` | Everything the stop does once the tip is undone and, for Phase 7, once `gate_commit` has already read a `Done` poll: sync, the check (`hook_writes` then `checked`, for Phases 1–5 — Phase 7's arm calls neither, since `gate_job::start` already bumped and the detached job already ran), integrity (sync again, staged set unchanged, and — Phase 7 only — the bump's files still equal what `gate_job::start` wrote, checked against the bytes the running record carries, read back by `running_record` once the bump has run rather than recomputed — `Cargo.lock`'s bytes cannot be recomputed at check time without rewriting it), and the staged set it answers with. `gate_commit` hands its `Err` to `restore_tip` and returns it unchanged; its own answer stays two-valued — staged or failed — because the call that can produce the third ending never happens inside it. The Phase 7 subject-version check moves out of this item entirely, to `gate_commit`, ahead of the poll (Why the poll moves ahead of the bump, above) |
| `GateCommit::{Committed(String), Pending(gate_job::JobKey)}` | The third ending's home: not `after_undo`'s, since the poll that can produce `Pending` is asked before `after_undo` is ever called for Phase 7, and `after_undo` keeps the two answers it always had |
| `detached_gate(project, phase, input, plan) -> Result<DetachedCheck, String>` | One decision over the phase: every phase but Seven answers `Inline`, unchanged in substance from the old `Ok(None)`. Phase 7 computes this stop's own key once — `gate_job::key(project, phase, &plan.crates.slice, &plan.crates)` — right after the undo and before polling, and hands that same value to `gate_job::poll(project, &key)` and, on a refusal, to `poll_refusal`; the key is never recomputed after that point by anything this section added. `Done(Ok(()))` becomes `Settled(key)` after `settled_pass` tallies; `Done(Err(output))` becomes whatever `poll_refusal` returns (always `Err`); `Started`/`Running` becomes `Pending(key)`. This is the one computation `gate_commit`'s `Settled` arm later spends (below) |
| `settled_or_pending(project, input, plan, key: &JobKey, poll: GatePoll) -> Result<DetachedCheck, String>` | One decision, three-way, over what a poll already answered: `Done(Ok(()))` taps `settled_pass` for its tally and answers `Settled(key.clone())`; `Done(Err(output))` hands off to `poll_refusal`, passing the same key rather than letting it recompute its own, and always answers `Err`; `Started`/`Running` answers `Pending(key)`. It takes the key as a parameter from `detached_gate` instead of computing or recomputing its own — the settled-and-passed case, `Settled(key.clone())`, is now distinct from the no-job-at-all case, `Inline`, which used to share the same `None` with it |
| `poll_refusal(project, input, plan, key: &JobKey, output: &str) -> Result<DetachedCheck, String>` | A settled failing verdict: tallies the check exactly as `settled_pass` does, takes `key` from its caller rather than calling `gate_job::key` a second time — the duplicate computation a later review named as the shape that let this section's key-timing mistake happen unnoticed once already (Nor does this reopen the rework hazard, above) — then bounds `output` against it and refuses. A refusal never reaches the commit, so it has no result to consume regardless |
| `settled_pass(project, input) -> Result<Option<JobKey>, String>` | A settled passing verdict: tallied exactly as before this section. **Untouched**: its signature and its always-`Ok(None)` body are exactly what they are today, and `settled_or_pending` maps that `Ok(None)` to `Ok(DetachedCheck::Settled(key.clone()))` at the call site rather than asking this leaf to know about `DetachedCheck` at all — this change's delete lives in `gate_commit`, not here, and no phase of this change edits this leaf's own body (How `gate_job::consume` is skeletoned, Decisions, below) |
| `gate_commit(project, phase, input, message, plan) -> Result<GateCommit, String>` | **Amended 2026-09-24.** One new statement, right after `replaced_tip` and before `undo_tip`: an early-return `if let Some(hash) = already_committed(...)? { return Ok(GateCommit::Committed(hash)); }` — no undo, no poll, no restore on the tip's own hash, closing the repeated-stop defect (A repeated Phase 7 stop after its commit is a no-op, above). Everything else is unchanged. **Measured shape:** stays a leaf (unchanged); `docs/intent/shape.md`'s own line moves from "a leaf under F3" to "a leaf under F1," dispatch arity unchanged at 4 — the same one Rule-A finding, reclassified, not a new one (The design, above) |
| `already_committed(project, replaced: Option<&Replaced>, message: &str, slice: &str) -> Result<Option<String>, String>` | **New.** One decision: `Some(replaced)` whose `is_a_repeat` reads true answers that tip's own hash, wrapped `Some`; every other case (no replaceable tip, or `is_a_repeat` false) answers `None`. Carries no `match phase` of its own (A repeated Phase 7 stop after its commit is a no-op, above). **Measured shape:** private, dispatch arity 2 (below rule A's threshold of 3) — no finding under any rule, whether flow or leaf |
| `is_a_repeat(project, replaced: &Replaced, message: &str, slice: &str) -> Result<bool, String>` | **New.** The checkout is exactly clean, and the message's first line equals the tip's own (both read via `ending::subject_of`, the tip side over `%B` through `tip_first_line`, not `%s`), and the running record names the tip's own parent as its key's head (`record_names_this_tips_parent`) — all three, combined with `&&` in one `Ok(...)` tail expression. **Measured shape:** private, dispatch arity 0 (no `match`/`if` at all) — no finding under any rule; a leaf under F3 (the `&&` is not an admitted argument to `Ok`) but arity 0 never reaches rule A's threshold, so the classification costs nothing |
| `tip_first_line(project, hash) -> Result<String, String>` | **New.** `git log -1 --format=%B hash`'s first non-empty line, via `ending::subject_of` — the same extraction the agent's own proposed message is read by, so both sides of the subject comparison agree on what "the first line" means. **Measured shape:** private, dispatch arity 0 — no finding |
| `parent_hash(project, hash) -> Result<String, String>` | **New.** `git rev-parse {hash}^`, the same `<hash>^` syntax `restore_tip` already uses. **Measured shape:** private, dispatch arity 0 — no finding |
| `record_names_this_tips_parent(project, replaced: &Replaced, slice) -> Result<bool, String>` | **New.** `gate_job::read_record(project, slice)`'s `Running{key,..}.head`, compared against `parent_hash` of `replaced`'s own tip; no record, or a record under a different key's head, answers false. **Measured shape:** private, one top-level `match` with 2 arms (dispatch arity 2) — below rule A's threshold, no finding |
| `integrity::checkout_is_clean(project) -> Result<bool, String>` | **New.** `changed_entries(project)?.is_empty()` — the crate's one `git status --porcelain` reader, reused rather than a second one; excludes the target directory the same way `changed_paths` already does, so the gate job's own scratch files under `target/lid-rs/gate/` never make a genuinely clean checkout read as dirty. **Measured shape:** public, dispatch arity 0, but `integrity.rs` is not itself a `mod.rs` and so is never in `slice_mods` — rule B could not reach it even at a higher arity; no finding |
| `nothing_to_commit(phase: Phase, edited: &[PathBuf]) -> Result<(), String>` | **New.** One decision, factored out of `gate_commit`'s own body exactly as `subject_version_matches` and `detached_gate` already are: every phase but Seven refuses when `edited` is empty, naming "nothing to commit: no file under this phase's allowed paths changed" precisely as `gate_commit`'s own inline check reads today; Phase 7 answers `Ok(())` unconditionally, asking nothing of `edited` at all. The one place both directions of this section's rename live: `changed_within` (`integrity.rs`), which computes `edited`, keeps its existing citation of the renamed claim, and gains a second, `spec::TheStopStagesExactlyTheStagedSet`, so a leaf `after_undo` calls on every phase's commit path is not cited solely by a claim now wholly inside this change's red set (Decisions: "Whether the nothing-to-commit test still asks about Phase 7's editing set," below, gives the wipe-target reasoning); this function is what carries the phase-scoped *decision*, and cites both the renamed claim (the refusal, narrowed) and the new one (the exemption) — `gate_commit` itself cites neither directly once this is factored out, the same way it does not cite `subject_version_matches`'s or `detached_gate`'s own claims today |
| `commit_phase(project, phase, input, message) -> Result<HookVerdict, String>` | `gate_commit`'s three outcomes become two verdicts, not three: `Committed` and `Pending` both map to `HookVerdict::Allow` — the stop is allowed either way, and `HookVerdict` gains no variant for the difference; `Err` refuses, tallied and worded as always. The tally is what keeps them apart: `Pending` is never recorded as `Event::StopCheck` and never as a refusal, so a `Committed` stop and a `Pending` one leave different marks there though the wire verdict they render is the same value |
| `HookVerdict::{Allow, Refuse(String), Context(String)}` | Unchanged by this section: the three sites this slice's own phases may not edit — `headless_canopy_agent/tools.rs`'s pre-tool and post-edit dispatch, `headless_canopy_agent/ending.rs`'s stop dispatch — match it exhaustively today with no wildcard arm (`wildcard_enum_match_arm` is denied), so a fourth variant fails `cargo check --all-targets` inside modules this phase's own policy refuses to let a worker touch. The wire is blind to `Committed` versus `Pending`; `GateCommit` (below), the tally, and `cargo lid-rs gate-status` are the channel that carries the distinction instead |
| `tally::from_trailers(body) -> Result<Tally, String>` | The counts a commit's trailer block carries, read back from the lines `tally::trailers` wrote; a line that renderer could not have written is a failure naming it |
| `tally::merged(replaced: Option<&Replaced>, this: &Tally, agent: &str) -> Tally` | One decision: this agent's tally alone when nothing was replaced, or when the replaced commit's agents already name `agent` — that tally counts both rounds — otherwise the replaced commit's counts added to this agent's. The id is a parameter because the decision is about *which* agent, and the counts do not carry one; `tally::agents` takes it for the same reason. The `Option` is read here and not in `commit_now`, which holds no decision |
| `tally::agents(replaced: Option<&Replaced>, this: &str) -> Vec<String>` | The agents whose work the commit carries, in the order they worked, none of them twice: this agent alone when nothing was replaced, otherwise the replaced commit's agents with this one appended if it is not already among them |
| `hook_pre_tool(project, phase, input)` | Policy verdict for editing tools, tally for every tool |
| `hook_post_edit(project, input)` | Clippy, filtered by `is_progress` and bounded through `gate_job::bounded_text` (`clippy_verdict`, below), rendered as `additionalContext` — unbounded before this section (Bounding the synchronous channels, above) |
| `checked(project, phase, crates, agent) -> Result<(), String>` | Tallies the check, runs `phase-check <n>` as a subprocess, and on failure hands the combined, trimmed stdout+stderr to the new `synchronous_refusal` (below) in place of calling `refusal_for` directly — its only change from before this section |
| `synchronous_refusal(project, phase, crates, text: &str) -> String` | **New.** The seam `checked` calls, and a Phase 5 fixture drives directly with a string built for the purpose rather than a real subprocess capture: bounds `text` through `gate_job::bounded_text`, then composes the refusal through `refusal_for` — the keyless sibling of `poll_refusal`, which does the same with the keyed `gate_job::bounded_output` (Bounding the synchronous channels, above) |
| `hook_stop(project, phase, input) -> Result<HookVerdict, String>` | Parse the message; `commit` → `commit_phase` → `gate_commit`: subject tag → `nothing_to_commit` (a no-op at Phase 7, above) → undo a replaceable tip → for Phases 1–5, straight to `after_undo` (sync → `hook_writes` (no-op) → `checked` → integrity → staged set) — `checked`'s own failure now built by `synchronous_refusal` in place of a raw, unbounded `refusal_for` call (Bounding the synchronous channels, above) — → stage → commit → allow; for Phase 7, the subject-version check (pure, against the manifest at `HEAD`) then `detached_gate` computes this stop's own key once and polls it — `Done(Ok(()))` folds into `after_undo`'s own path (its bump already `gate_job::start`'s and its check already the detached job's) → stage → commit → `gate_job::consume` spends *that same* key's own result now that the commit stands → allow, `Done(Err(output))` refuses through `refusal_for`, handed `gate_job::bounded_output(project, key, output)?` in place of `output` itself (A `Done(Err(..))` must not carry what the file already holds, above), `Started`/`Running` restores the tip and allows the stop `pending` (The gate runs detached) with integrity, staging, and commit all skipped — and any other failure after the undo → restore the tip → refuse; `stop` → allow; else refuse |
| `integrity::synced_artifacts_match(project)` | `sync::check`, as a refusal reason |
| `integrity::outside_policy_clean(project, phase, crates)` | `git status --porcelain` filtered against `staged_paths` **or `tolerated_document_paths(project)`** (Behaviour: "The fix: the regenerated documents are tolerated," above); anything else is named. Cites `ARegeneratedDocumentChangedOutsideItsStagedPhaseDoesNotRefuseTheStop`, proposed, beside its existing `ChangesOutsideTheStagedSetRefuseTheStop` (reworded, same name) and `IntegrityFiltersAgainstBothCratesStagedPaths` |
| `ExecutionClass::{Ordinary, CompileTime(reason)}`, `execution_class(project, crate_root)` | From `cargo metadata` target kinds: `proc-macro`, `custom-build` |
| `compile_time_accepted(project, slice)` | Whether the slice's `compile-time-accepted` intent file exists — `layout::intent_file`'s answer |
| `Ending::{Commit(message), Stop(decisions)}`, `ending_of(message)` | The stop protocol, parsed from the final message |
| `refusal_for(project, phase, crates, output) -> String` | Output + `gates.md` row for the check that fired + what the phase permits |
| `gate_job::bounded_output(project, key: &JobKey, output: &str) -> Result<String, String>` | The header `execute_with`'s own `format!("{step:?} failed: {e}")` writes — up to and including the literal `" failed: "` marker, matched at its first occurrence, which is always the header's own — followed by the **last 8 KiB of `{e}`** and a closing line naming `result_path(project, key)?`'s own path for the rest. The tail, not the head, because every substring `check_of_output` looks for (`clippy::…`, `"is not red"`, `"survived"`) is emitted where the failing tool reports its own verdict — the last thing it writes. What `hook_stop`'s Phase 7 arm hands `refusal_for` in place of a `Done(Err(..))`'s raw capture, so `check_of_output`, run on this same bounded string inside `refusal_for`, still names the check that fired, and a pending poll's own refusal never reproduces what the keyed file already holds. It takes `project` and answers a `Result` for the one reason: the closing line names `result_path`'s own path, and that resolution is fallible now that it reads the build directory through `project` |
| `gate_job::HEAD_BYTES` | **New.** `TAIL_BYTES / 4` (2 KiB): `bounded_text`'s own share of the front, derived from `TAIL_BYTES` rather than a second literal — one limit, split, not two (Bounding the synchronous channels, above) |
| `gate_job::last_bytes(text: &str, n: usize) -> &str` | Cuts the last `n` bytes of `text` back to a character boundary, `n` the caller's own count rather than always `TAIL_BYTES` (Bounding the synchronous channels, above). `bounded_output` calls it unchanged in effect, `last_bytes(&output[boundary..], TAIL_BYTES)`; `bounded_text` (below) calls it with `TAIL_BYTES - HEAD_BYTES` for its own, smaller tail |
| `gate_job::first_bytes(text: &str, n: usize) -> &str` | **New.** `last_bytes`'s mirror in guarantee, not in scan direction: the first *at most* `n` bytes of `text`, cut *back* from position `n` to the nearest character boundary at or before it — never forward past `n`, which would keep more than `n` bytes rather than fewer (Bounding the synchronous channels, above, gives the reason). The head half `bounded_output` never needed, because the marker its own header keeps is fixed and short, and a compile break's actionable line is not |
| `gate_job::bounded_text(text: &str) -> String` | **New.** The keyless stand-in `synchronous_refusal` (above) and `clippy_verdict` (below) each bound their own text through, in place of an unbounded capture: text at or under `TAIL_BYTES` unchanged; text over it, `first_bytes(text, HEAD_BYTES)` and `last_bytes(text, TAIL_BYTES - HEAD_BYTES)` either side of a marker naming how many bytes sit between them — a marker that sits on top of the two budgets, not inside them, so a truncating call's own output can run past `TAIL_BYTES` itself (Bounding the synchronous channels, above). Takes no `JobKey` and writes nothing to disk — there is no address for the elided bytes to have, only the count of them |
| `clippy_verdict(status, diagnostics: &str) -> String` | "cargo clippy: clean" on success; on failure, `gate_job::bounded_text(diagnostics)` in place of `diagnostics` whole — its only change from before this section (Bounding the synchronous channels, above) |
| `check_of_lint(name) -> Option<Check>` | The lint → check mapping |
| `stage_and_commit(project, paths, message, trailers)` | `git add -- <paths>`; `git commit -F` |
| [`sync::artifacts()`](crate::sync::artifacts) | The mirror table: `skill/`, `workflow/`, `agent/` |
| `lid-rs/agent/lid-rs-phase-{2,3,4,5,7}.md`, `lid-rs-review.md` | The agent definitions: `tools:` and the three hooks with the phase literal |
| `lid-rs/workflow/lid-rs.js` | The unattended build |
| `policy::forced_declaration_file(crate_root: &Path, code: &SliceCode) -> PathBuf` | The one file consequence (1) targets, resolved by existence: `src/lib.rs` for a crate-root seat (`code.dir` is `CRATE_SRC`); else `code.dir.join("mod.rs")` when that file exists on disk under `crate_root`; else `code.dir.with_extension("rs")` — the fallback, and `SliceCode::module_file`'s own formula, for a slice whose module file exists in neither form yet |
| `policy::Declaration { before, after }` | What one modified entry reads as: `before` — `HEAD`'s content — and `after`, the file as it stands now, both plain `String`s. There is no absent-`before` value inside this struct — `read_declaration` fails before constructing one. `ChangeKind::of`'s `Created`/`Deleted` classification, from the index column alone, runs first, so an index-column rename or copy never reaches here; a worktree-column rename or copy still classifies `Modified` and does reach here even with no `HEAD` blob under the entry's new name — `read_declaration`'s `git show` then fails on it, and no `Declaration` is built for that entry at all |
| `policy::read_declaration(project: &Project, file: &Path) -> Result<Declaration, String>` | One entry's before/after pair, read once, `file` already workspace-relative (`changed_under`'s own domain): `git show HEAD:<file>` for `before`, the file's current content for `after` |
| `policy::forced_edit_scope(relative: &Path, seat: Seat, claims: &Path, code: &SliceCode) -> bool` | The most important definition in this section: whether a crate-relative path is judged at all — `matches_any(relative, &widened_row)` and not `matches_any(relative, &spec_files(claims))`, `widened_row` being `allowed_paths(Phase::Two, seat, claims, code)`'s answer. Two clauses, not three: asks `matches_any` — the **staging** predicate `staged_paths`/`outside_policy_clean` already judge a commit's contents by — never `verdict_of`, the editing predicate, because what a commit carries is `matches_any`'s question, and "in scope" here means read and judged, not permitted to be written; a sibling slice's file is never excluded, since excluding it would exempt it from the one check compensating for `git add`'s inability to express a subtraction (Decisions: "What the forced-edit rule's scope is, exactly," which rejects a third, sibling-excluding clause). The claims file and `src/spec/mod.rs` are excluded by the second clause alone |
| `policy::is_forced_rename_line(before: &str, after: &str) -> bool` | The leaf every rename is judged by: `fn` must be the line's first token (modulo leading whitespace and `pub`/`pub(...)`/`async`/`unsafe`/`const`/`extern "..."`), followed by a plain identifier, `[A-Za-z_][A-Za-z0-9_]*`, in both `before` and `after` — a `quote!`/`format!` template's `fn #name(` or `"fn {}("` does not start with `fn` and is refused. The name token ends at the first non-identifier byte, so `fn foo<T: Clone>(` is admitted with a generic list after the name; every byte outside the name token, including any generics, must be identical between `before` and `after`. Asks nothing about what the name is: no registry, no claim path, no citation. Residual, stated rather than hidden: a `quote!` block whose own line reads `fn helper(` with a real, non-interpolated identifier still passes (Behaviour, "The template hole," above) |
| `policy::name_span(line: &str) -> Option<Range<usize>>` | The byte range a function declaration's own name occupies on a line, or none when the line is not shaped as one: composes `name_start` (where the name would begin) and `identifier_length` (how far it runs from there), answering none the moment either leaf does |
| `policy::name_start(line: &str) -> Option<usize>` | The tokenhood boundary and nothing more: `fn` must be the line's first token — modulo leading whitespace and the modifiers `pub`, `pub(...)`, `async`, `unsafe`, `const`, `extern "..."` — a token, not a prefix, so `fnord` is a different token and is refused, before a modifier exactly as after one. Answers only where a name would start if one follows; whether a name actually does is `identifier_length`'s question, not this one — a bare `fn` and `fn(` both answer a starting byte here and are refused only when `identifier_length` finds no identifier there |
| `policy::identifier_length(rest: &str) -> Option<usize>` | How far a plain Rust identifier runs at the start of `rest`, in bytes: a letter or underscore, then letters, digits or underscores, ending at the first byte that is none of those — so a generic list may follow the name, and `foo<T: Clone>(` answers three. None when the first byte is neither a letter nor an underscore, which refuses an interpolation placeholder (`#name`) or a format hole (`{}`) as a name on either side, and is exactly what refuses the bare `fn` and `fn(` cases `name_start` answered a position for but named no identifier |
| `policy::differs_only_within(before: &str, after: &str, before_name: &Range<usize>, after_name: &Range<usize>) -> bool` | Whether two lines already shaped as function declarations differ only inside their own name tokens: the bytes before each name are identical and so are the bytes after it, so the generics, the argument list and everything else the line carries are unchanged and the rename is the whole of the change |
| `policy::is_blank_line(line: &str) -> bool` | The one definition of "blank" this document gives: `line.trim().is_empty()`, true for an empty line and one holding only whitespace. Consulted only from inside `non_blank_lines` and `blank_run_lengths` (below), both new by this widening; no site above either of them calls it directly |
| `policy::non_blank_lines<'a>(lines: &[&'a str]) -> Vec<&'a str>` | **New.** A leaf's own work, not a decision: filters `lines` to the ones `is_blank_line` does not admit, order preserved, nothing else asked of them. The lifetime is written out, not elided: two elided input lifetimes (`&[...]` and the `&str` it holds) leave the compiler no single one to give the returned `&str` borrows from, so eliding it is `E0106`, not a style choice — confirmed directly against `rustc`. No branch of its own — one filter, one predicate — so it carries no `#[implements]` citation of its own, matching the precedent `every_differing_pair_is_a_rename` already sets (below) |
| `policy::blank_run_lengths(lines: &[&str]) -> Vec<usize>` | **New.** A leaf's own work, not a decision: walks `lines` once, counting the run of blank lines before the first non-blank line, between each consecutive pair of non-blank lines, and after the last, and returns those counts in order — one more entry than `non_blank_lines(lines)` has lines. No branch of its own beyond the counting walk itself, so it too carries no citation of its own |
| `policy::insertion_positions(after: &[&str]) -> Vec<usize>` | The search `a_declaration_inserted_and_the_rest_admitted` needs, over the **raw** `after` it is handed unfiltered — `admits_forced_edit`'s declaration-file arm delegates wholesale, with no filtering ahead of the call, unlike a previous round of this widening's design — every index whose line equals `pub mod spec;` byte for byte, at column zero — no leading whitespace, which would admit a declaration nested inside an inner `mod` block. This function's own body is untouched by this widening; only which claim cites it, and for what, has changed (Decisions and the claim-by-claim table, above) |
| `policy::every_differing_pair_is_a_rename(before: &[&str], after: &[&str]) -> Result<(), String>` | A leaf's own work, not a decision: walks both slices in lock step and refuses, naming the pair, at the first line neither identical nor admitted by `is_forced_rename_line`; `Ok(())` once every pair has been checked, unbounded in how many may differ. Requires equal-length inputs — the caller's own obligation, discharged by `admits_forced_edit`'s equal-counts arm over raw lines, or by `a_remainders_gaps_and_content_admit_it`'s own call over `non_blank_lines(before)` and `non_blank_lines(remainder)` (below), reached only once that function's own gap test has already established the two are equal in length; called with unequal lengths, `zip` stops at the shorter and this answers `Ok(())` having checked only the common prefix — the failure mode an earlier, since-corrected draft of this widening's leaf exploited by calling this function without checking that precondition first (Forced edits, above) |
| `policy::a_remainders_gaps_and_content_admit_it(before: &[&str], remainder: &[&str]) -> Result<(), String>` | **New.** The decision `a_declaration_inserted_and_the_rest_admitted` delegates to per candidate, taking `before` raw and one candidate's `remainder` (`after` with that one line already removed) — one flow decision built from two named sub-questions in sequence, not a branch bundled with other work: first, whether `blank_run_lengths(before)` and `blank_run_lengths(remainder)` are equal in length and, index by index, `remainder`'s entry is never less than `before`'s — equal length here is not a separate content-count check, it *is* one, since a list of `n` non-blank lines has exactly `n + 1` gaps by `blank_run_lengths`'s own construction, so the gap vectors agree in length exactly when `non_blank_lines(before)` and `non_blank_lines(remainder)` do. Two distinct ways to fail this one question earn two distinct refusals, not one shared detail: unequal gap-vector lengths refuse naming the two gap counts themselves (before's, remainder's), where a content-count mismatch like the arm-order counterexample (above) surfaces; equal lengths with one gap falling refuse naming *which* gap index fell and its two counts, before's and remainder's at that index — the overall lengths agree in this case, so naming them would say nothing. Only once both checks hold, and the length-equality half therefore guarantees `non_blank_lines(before)` and `non_blank_lines(remainder)` are equal in length too, `every_differing_pair_is_a_rename(&non_blank_lines(before), &non_blank_lines(remainder))`, returned as this function's own answer. The ordering is load-bearing: it is what makes the second question's call safe, discharging the precondition the row above states is the caller's own obligation |
| `policy::a_declaration_inserted_and_the_rest_admitted(before: &[&str], after: &[&str]) -> Result<(), String>` | A leaf's own work, restored to the shape it held before this widening ever touched it: for each index `insertion_positions(after)` names, builds the candidate's `remainder` by removing that one line from `after`, and asks `a_remainders_gaps_and_content_admit_it(before, &remainder)`; `Ok(())` on the first candidate that succeeds, or `Err` naming the one line a declaration may add, once every candidate has failed (including when `insertion_positions` names none at all) — its own detail alone, since two line slices carry no file to name; the file itself is `forced_edit_refusal`'s to add, from its own `relative`, never this leaf's, which has no parameter that could hold one. This function makes no decision of its own — trying each candidate in turn and returning the first success is the same uncited search this leaf already carried out before this widening, never separately claimed, because a search is leaf's-own-work and the decision it searches *for* belongs entirely to `a_remainders_gaps_and_content_admit_it` above |
| `policy::admits_forced_edit(before: &str, after: &str, is_declaration_file: bool) -> Result<(), String>` | Pure dispatch, one step of work ahead of it and no more — splitting both sides into raw lines (`str::lines().collect()`, no branch of its own) — then a three-way branch, no fourth: equal raw counts → `every_differing_pair_is_a_rename(&before, &after)`; `is_declaration_file` → `a_declaration_inserted_and_the_rest_admitted(&before, &after)`, the raw lists, wholesale, with no raw-length or content-length pre-check gating entry to it; anything else → `Err`, naming the two raw line counts (`line_count_refusal`, below). Every branch's own work is a leaf beneath it, replacing `forced_form_of`'s deleted per-file dispatch. A file that is both the declaration file and a validator file is judged by composing both leaves over its own lines, never by choosing one for the whole file. The declaration-file arm has no guard of its own — not because none is needed, but because `a_remainders_gaps_and_content_admit_it`'s own two-question body (above) checks the property in full, length-equality included, and a raw-length inequality `after.len() > before.len()` is a forced arithmetic consequence of that property, never an independent fact about the input (the derivation, in full, above), so a raw-length guard placed here could never refuse an input the leaf itself would not already refuse, and a clause no input can distinguish from its own absence is exactly the surviving-mutant shape check 12 exists to catch. A previous round of this widening placed such a guard here and reasoned about its two clauses' asymmetry at length; that reasoning is superseded, not merely trimmed, by dropping the guard outright — and a still-earlier draft's leaf checked neither the guard nor its replacement, admitting arbitrary content changes alongside the declaration until this round's correction (Forced edits, above) |
| `policy::line_count_refusal(before: usize, after: usize) -> String` | The refusal a before/after pair whose raw line counts neither arm covers earns, naming both counts: renders `"{before} lines became {after}, which no forced form covers"`. Reached only by the dispatch's third arm — a non-declaration file whose raw line count changed — never by the declaration-file arm, whose own refusal, when every candidate fails, names the one line a declaration may add instead (`a_declaration_inserted_and_the_rest_admitted`, above), not the two raw counts |
| `policy::ChangeKind::{Modified, Created, Deleted}` | The three kinds one entry's status classifies into |
| `ChangeKind::of(status: &str) -> ChangeKind` | The classification itself, and the item the `Created`/`Deleted` claims cite (a data-implemented enum has no item of its own to cite otherwise): `?` or `A` in either column, or **`R` or `C` in the index column**, is `Created`; `D` in either column is `Deleted`; anything else `status` names at all is `Modified`. This function only classifies — `status: &str` is all it reads, and it returns the enum, never a refusal: it has no file to name and no `Result` to refuse with. An index-column renamed- or copied-in file has no `before` under its new name, which is exactly why `judge_changed_entry` — which does hold the entry's own path — refuses a `Created` entry outright by name rather than letting `read_declaration` fail on a raw git error, the invariant `Declaration` depends on. A worktree-column rename or copy is not caught by this classification at all: it reads `Modified`, and `read_declaration` does meet that same `git show` failure on it, wrapped as a named refusal by `forced_edit_refusal` rather than surfacing raw (Decisions: "How a changed entry's shape is judged, once it is in scope"). `changed_under` calls `ChangeKind::of` once per entry (from `integrity::changed_entries`'s answer, below); only `Modified` reaches `read_declaration` |
| `integrity::changed_entries(project: &Project) -> Result<Vec<(String, PathBuf)>, String>` | **New**, `pub(super)` so `policy` can read it: runs `git status --porcelain --untracked-files=all` and excludes the target directory — both moved here from `changed_paths`, unchanged in form — returning the two-letter porcelain status beside each workspace-relative path that survives. `changed_paths` keeps the signature the source already declares (`Result<Vec<PathBuf>, String>`, private) and becomes a thin map over this that drops the code, so its own observable behaviour — same flag, same exclusion, same paths in the same order — is unchanged for `outside_policy_clean` and `changed_within`, its own pre-existing callers; the crate still holds exactly one `git status --porcelain` reader |
| `policy::changed_under(project: &Project, prefix: &Path, seat: Seat, claims: &Path, code: &SliceCode) -> Result<Vec<(PathBuf, ChangeKind)>, String>` | Reads `integrity::changed_entries`, keeps only the entries `in_this_seats_scope` admits, and classifies each survivor by delegating to `ChangeKind::of` — the workspace-relative path is kept in the answer, since `read_declaration` needs it in that form |
| `policy::in_this_seats_scope(path: &Path, prefix: &Path, seat: Seat, claims: &Path, code: &SliceCode) -> bool` | Where the workspace-relative → crate-relative conversion `changed_under` needs actually happens: strips `prefix` (`crate_prefix(root, crate_root)`'s answer, reused from `workspace_paths`) from `path`, dropping an entry outside it (another crate's, since `strip_prefix` fails) before the crate-relative remainder is `forced_edit_scope`'s to admit |
| `policy::judge_changed_entry(project: &Project, entry: &Path, kind: ChangeKind, declaration_file: &Path) -> Result<(), String>` | The *status* dispatch, distinct from `admits_forced_edit`'s *shape* dispatch: `Created` or `Deleted` refuses by name; `Modified` delegates to `modified_entry_admitted`, propagating whatever it returns. Both `entry` and `declaration_file` are workspace-relative — the caller's obligation, not this function's own logic; this function does not resolve `declaration_file`, only compares it |
| `policy::modified_entry_admitted(project: &Project, entry: &Path, declaration_file: &Path) -> Result<(), String>` | The `Modified` arm's own work: reads the entry once (`read_declaration`) and asks `admits_forced_edit(before, after, entry == declaration_file)` — the declaration flag is the plain equality `entry` bears to `declaration_file`, both already workspace-relative |
| `policy::no_forced_form_for(entry: &Path, kind: ChangeKind) -> String` | The refusal a created or deleted entry earns, naming the entry and what became of it: renders `` "`{}` is {kind:?}, which no forced form covers" `` — neither forced form is a shape a file can take on or lose, only one a file that already existed at `HEAD` can change by |
| `policy::forced_edit_refusal(project: &Project, phase: Phase, relative: &Path, allowed: &[PathBuf], detail: &str) -> String` | **New**, a sibling of `refusal_reason` rather than a widened version of it (`shape_agrees` holds `refusal_reason` to the source's own four-argument signature): the identical discipline-row-and-permitted-paths shape, with `detail` — a leaf's own bare error string — standing in for the generic "is not Phase N's to write" opening. The only call site is `seat_forced_edits`, which holds `project`, `Phase::Two`, and this seat's own widened row already |
| `policy::git_root_matches_workspace(project: &Project) -> Result<(), String>` | Canonicalises both `project.root()` and `git_top_level`'s answer via `canonical` before comparing them, refusing, naming both canonical paths, on any difference or on either failing to canonicalise; `Ok(())` when they agree. A raw string comparison would refuse a symlinked checkout or a `/private`-prefix difference that is not an actual divergence, and this runs unconditionally, before any seat, on every Phase 2. Called once, before any seat is resolved, so a diverged fourth domain (Decisions: "Naming every path domain this section touches") fails the phase closed rather than having every entry silently dropped as "another crate's" |
| `policy::git_top_level(project: &Project) -> Result<PathBuf, String>` | The git repository's own top level, `git rev-parse --show-toplevel`'s trimmed answer — the fourth path domain's root, read once for `git_root_matches_workspace` to compare against `project.root()` |
| `policy::canonical(path: &Path) -> Result<PathBuf, String>` | `std::fs::canonicalize`, or the failure naming `path`: what both roots are put through before `git_root_matches_workspace` compares them, so a symlinked checkout or a `/private` prefix is not read as a divergence |
| `policy::seat_forced_edits(project: &Project, root: &Path, seat: Seat, crate_root: &Path, claims: &Path, code: &SliceCode) -> Result<(), String>` | **New**, the per-seat body `forced_edits_account_for` no longer carries itself — the same factoring `seat_workspace_paths` already does for `workspace_paths`' own per-seat body (`policy.rs:617-644`): resolves this seat's own `claims` (`seat_claims`) and `crate_prefix(root, crate_root)`, converts `forced_declaration_file(crate_root, code)`'s crate-relative answer into the workspace-relative `declaration_file` this seat's calls share (`prefix.join(...)`) — the domain conversion `judge_changed_entry` itself does not do — calls `changed_under(project, &prefix, seat, &claims, code)`, and hands every entry it names, with that same `declaration_file`, to `judge_changed_entry` in turn, wrapping any `Err(detail)` it returns through `forced_edit_refusal(project, Phase::Two, entry, &allowed_paths(Phase::Two, seat, &claims, code), &detail)` before stopping at the first refusal. A seat `changed_under` names nothing for returns `Ok(())` having read no file, the ordinary case, since most Phase 2 runs touch only the claims file itself |
| `policy::forced_edits_account_for(project: &Project, slice: &str) -> Result<(), String>` | `Step::ForcedEdits`'s own work, run only once `Step::Check` has already passed: calls `git_root_matches_workspace` first, then resolves `project.root()`, the unresolved `claims` (`layout::spec_file(project, slice)`), this slice's `SliceCrates`, and its own-crate `SliceCode` — the same four `workspace_paths` resolves before its own per-seat loop — then for each seat (`crates.seats()`, the same iteration `workspace_paths` already runs) resolves `seat_code(seat, &crates.slice, &own)` and hands `(project, root, seat, crate_root, claims, code)` to `seat_forced_edits`, stopping at the first refusal it returns |

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the phase check attaches | The phase agent's `Stop` hook, which also makes the commit | A git `commit-msg` hook keyed on the `phase N:` tag (the first design of this slice, on PR #2); a `PreToolUse` hook on `git commit`; the agent, as before | A git hook gates a commit but cannot narrow what the committer may do, needs `core.hooksPath` registered per clone (which cost this slice two CI failures), and runs whatever binary the working tree resolves. Attaching to the agent lets the agent hold no git at all, makes the commit an effect of the check, and puts the policy in the same file as the tool list. Its cost is that only Claude Code subagents are gated; a human at a terminal is gated by CI. Spiked 2026-08-26/27: `SubagentStop` receives `last_assistant_message`, exit 2 or a block decision keeps the subagent running with the reason as its next turn, and hooks fire for Workflow-spawned agents (`agent_type: workflow-subagent`). |
| What the agent may run | Nothing: `tools:` has no Bash; compile feedback comes from the post-edit hook | An exact-string allowlist of `cargo check/clippy/test` through a `PreToolUse` hook; the LSP tool for diagnostics | The gate executes the agent's code anyway, so an allowlist adds no capability — but it adds a grammar to reason about and a command the agent chooses to run. A hook that runs clippy after every edit gives the same feedback with no choice involved, and the tally can prove `commands: 0`. The LSP tool has no diagnostics operation, and rust-analyzer's push reaches the main session only (spiked: a subagent saw nothing after a 10 s wait; the main session received the subagent's errors minutes later). |
| What Phase 2's check runs | `cargo check --all-targets` alone | The build and clippy with warnings denied except `deprecated`, as it was; clippy narrowed to the slice's spec files | A phase must be able to commit its own artifact, and Phase 2 could not: a claim the design turns out to need once a skeleton exists faces a crate-wide lint whose `todo!()` warnings no edit inside `src/spec/` can clear, which is why two such claims in this workspace were committed by hand. Narrowing is not available — clippy lints a crate, not a file, and the mechanism that approximates it parses JSON diagnostics to preserve a step that enforces nothing here: `missing_docs` is a rustc deny, and none of the configured clippy lints can fire on a documented unit struct with a derive. What the step did catch on Phase 2's own two files — `unused_imports`, `non_camel_case_types`, `dead_code`, clippy's doc-comment lints, and `missing_docs_in_private_items`, which is warn-only and so denied by nothing else — now surfaces at Phase 7, on a file that phase may not edit; the remedy is Phase 2 again. |
| Per-edit check | `cargo clippy --all-targets -- -D warnings` | `cargo check` alone; clippy plus the slice's validations | Measured after a small edit early in this slice's own life, on a much smaller workspace: check 0.19 s, clippy 0.29 s; clippy sees checks 3, 6, 7, 8, 9 that check does not. Running tests per edit is seconds per edit for feedback the stop provides once. **Superseded for a whole-workspace run:** measured again 2026-09-16, the same command over today's much larger workspace runs 3 s warm with nothing touched, 4 s after touching one source file, 3 s on a second consecutive touch (Bounding the synchronous channels, above) — a whole-workspace clippy run scales with the workspace, not with the edit, and this workspace has grown by roughly an order of magnitude since the first figure was taken. Neither the command chosen nor the checks-3/6/7/8/9 argument changes; only the number attached to it does, and both numbers are kept here, dated, rather than the newer one silently replacing the older. |
| Policy enforcement point | `PreToolUse` on the agent, with reasons quoted from `discipline.md` | Prose in the phase files (the 0.2.1 arrangement); a post-hoc diff check at the stop | A rule in prose is dropped exactly when it is inconvenient (skill LLD, evidence table); a diff check at the stop lets the agent spend a phase on work it must then discard. Refusing at the call is immediate, and quoting the discipline row keeps one source of truth for the rule's wording. |
| Confused-deputy scope | Writes are bounded; reads are not | Also restrict what the agent may read | The boundary is about what an instruction — from the prompt or from a file — can make the agent *do*; hiding files would make the reviewer's cold reading impossible and gains nothing once writes are bounded. |
| Runtime tampering | Detected at the stop (synced artifacts and everything outside the policy must be unchanged) and refused; prevented only by isolation | Sandbox every check from the hook (`bwrap`, `sandbox-exec`); ignore it | Detection is cheap, deterministic, and names the event; a sandbox is a control of its own with platform rules, deferred rather than implied. Ignoring it would let a Phase 5 test rewrite the policy the next session loads. |
| Where a proc-macro crate's slice keeps its claims, companion module, and fixtures | A companion crate, named by the proc-macro crate's `[package.metadata.lid_rs] companion`, with its own per-phase path table | Build such slices by hand, outside the phases; a widened policy for compile-time slices; deriving the companion from the dependency graph (the member that depends on the macro crate and re-exports it) | A proc-macro crate cannot register a claim or cite one, so without a second crate no phase of its slice has an artifact; by hand forgoes the gate for the four slices that extend the derive. A widened policy admits everything. The dependency graph names every dependant, and which one re-exports the macros is a question of Rust source; one line of package metadata, read from `cargo metadata`, is the answer the human gives once. |
| The branch a change to a delivered slice is made on | `lld/<slice>--<change>`; the slice is the part before the first `--` | `lld/<slice>/<change>`; `lld/<slice>@<change>`; committing to the original `lld/<slice>` | git refuses `lld/<slice>/<change>` while `lld/<slice>` exists, and the original is kept forever as the slice's origin. `@` is legal in a ref but reads as a revision suffix in every git command line. A double dash cannot occur in a kebab-case slice name, so the slice is the part before the first `--`. The original branch is the slice's story; a change branch is the change's. |
| Shared leaves on a Phase 8 edit | A leaf that also implements a claim outside the red set keeps its body; Phase 3 wipes only leaves whose every claim is in the red set; Phase 5 makes each red-set claim red by validating the delta | Wipe every implementer of a red-set claim; commit every such Phase 5 by hand | Wiping a shared leaf breaks green validations of claims the edit never touched, so Phase 3 could not commit. A reword's delta is observable by construction — it is why the claim was reworded — so a validation of it can be red without un-implementing anything. Hand commits stay for subtractions, whose delta is an absence. The same rule reaches validations whose *claim* did not change and whose behaviour moved under them: the rework change reorders the stop, and `phase_sevens_stop_bumps_the_patch_version_from_the_manifest_at_head` (`PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead`) and `nothing_changed_in_the_editing_set_is_a_refusal_read_from_the_changes_within_it` in `integrity` (`NothingChangedInTheEditingSetIsARefusal`) both drive a Phase 7 stop with nothing in the editing set and expect the bump to have run, which the nothing-to-commit test now forestalls. Each must make an edit the editing set admits before the stop, and the second must also assert the tip it did not replace is still there. Neither claim is in the red set, so Phase 5 rewrites them as green work, exactly as the companion-seat row prescribes. (A later amendment narrows `NothingChangedInTheEditingSetIsARefusal` a second time, to every phase but Seven, at which point the throwaway edit this row describes is no longer needed to reach the bump — Decisions: "Whether the nothing-to-commit test still asks about Phase 7's editing set", below.)

The subject-check reorder in this section breaks the same two tests a **second** time, for a different reason, and both still encode the old order in their own comments and assertions: `phase_sevens_stop_bumps_the_patch_version_from_the_manifest_at_head` drives a stop with a *wrong-version* subject and asserts the bump ran anyway ("a subject naming the wrong version is refused after the bump and before the check"); `nothing_changed_in_the_editing_set_is_a_refusal_read_from_the_changes_within_it`'s second half drives a wrong-version stop with an edit present and asserts the staged set carries the bump's two files beside it. Under this section's order the subject check runs before the poll, so before anything is bumped — a wrong-version stop now refuses with the tree exactly as it started, and neither assertion holds. Both are green work again, not red-set work: `phase_sevens_stop_bumps_the_patch_version_from_the_manifest_at_head` drives its bump-observing stop with a subject naming the *correct* bumped version, and moves the wrong-version case to its own assertion that the tree is untouched; `nothing_changed_in_the_editing_set_is_a_refusal_read_from_the_changes_within_it`'s second half does the same. Neither test can still reach the bump by routing a *correct*-subject, fresh-key stop through `hook_stop`, though: once Phase 7's leaves are real, that call reaches `gate_job::start`, which spawns an actual detached child (`Command::spawn`) — a real subprocess, even against a scratch fixture — which a fast unit test should not depend on finishing. So Phase 5 observes the bump the way the first test already does for one of its own assertions: by calling `bump_workspace_version` directly, never through `hook_stop`. The reordered *refusal* needs no fixture-level stop at all either — `ending::subject_carries_version` is a pure leaf, taking no key and spawning nothing, and is what Phase 5 drives instead to show a wrong-version subject is refused before the bump has run. This is a stated limit of testing through `hook_stop` at Phase 7 from here on: a correct-subject, fresh-key stop is no longer a cheap thing to drive end to end in a unit test, and Phase 5's validations route around it rather than pretend otherwise. |
| Compile-time slices | Disclosed from `cargo metadata`; edits refused unless `docs/intent/<slice>/compile-time-accepted` exists, a file only the human's Phase 1 commit can add | Refuse them outright; treat them like any slice; a workflow argument (`args.compile_time`) | The tool's own `lid-rs-macros` is such a crate and must be workable; the human, not the workflow, decides to run compile-time code unattended. A workflow argument reaches the hook only through a model's prompt, which is exactly the channel the policy must not trust; a file in a path no agent can write is a decision the hook can verify. |
| The stop protocol | Fenced ```` ```commit ```` or ```` ```stop ```` in the final message | Structured output only; a marker line; the hook reading the transcript | `last_assistant_message` is what the hook receives; a fenced block is unambiguous to parse and to write, and the refusal teaches the format when it is missing. Whether the final message survives a workflow `schema` is verified at Phase 3 of this slice; if not, the workflow's worker returns plain text and the script parses it. |
| The workflow's structured answer | `StructuredOutput` is an observation | A fourth tool kind; a command, with the workflow parsing the worker's final message instead of a `schema` | The call reads and writes nothing, and it arrives after the stop hook has already judged the commit block: refusing it there ends the run with the phase committed and the workflow reporting a failure. A tool kind of its own would count something the tally has no question about. |
| The red run on a Phase 8 edit | Scoped to the claims added since the newest `phase 7:` commit, by name in the spec file's diff | Every claim of the slice (the first design); an explicit `--claims` list; the claims the Phase 2 commit's diff touched at all; a registry dump of the base commit | Every claim of the slice can only be red by un-implementing the slice, so an implemented slice's Phase 5 could never pass the hook. A `--claims` list is an argument that reaches the hook through a model's prompt. Any changed line of the Phase 2 diff would sweep in a claim whose doc comment merely mentions another. A base registry dump means building the base commit for every red run. The gate commit is the one moment the slice is known whole, and a renamed struct is exactly one added `struct <Name>` line. |
| A reworded claim under the policy | The renamed struct plus a `#[deprecated]` type alias for the old name beside it in the slice's claims file, wherever `layout::spec_file` puts it — where the old path resolved, which is the point of an alias; Phase 2's check does not lint, so a deprecation reaches the agent only as the post-edit hook's context | `#[deprecated]` on the claim struct itself; a hard rename, with Phase 2's check tolerating unresolved citations; widening Phase 2's policy to the citing module | A deprecated `Spec` struct registers a claim that, once its citations move, has no implementer — checks 10 and 11 refuse it, and only Phase 2 could delete it. Unresolved citations are compile errors no lint level tolerates, and they stop the registry tests compiling too. Widening the policy gives Phase 2 the code it exists to be kept out of. The alias registers nothing, warns at exactly the citation sites, and clippy's `deprecated` is the one lint whose firing at Phase 2 is the methodology's own signal rather than a defect; the gate at Phase 7 still denies it. |
| Staging | The phase's allowed paths of both seats, plus — at Phase 7 only — the two workspace-root files the hook's own bump wrote | `git add -A`; the agent names files; widening Phase 7's editing policy to `Cargo.toml` and `Cargo.lock` so one set still serves both | The set that bounds edits bounds the commit; anything else the agent could not have written — and the two exceptions are exactly the files the agent did *not* write, because the hook did. Widening the editing policy to keep one set would hand the agent the manifest the policy exists to keep it out of, and would make the refusal message offer `Cargo.toml` as somewhere to fix a failing gate. Two sets that differ by what the hook writes is the honest shape; the editing verdict and `permitted_moves` keep reading the narrower one. **Claims:** `OnlyThePoliciesPathsAreStaged` and `TheStopStagesBothCratesAllowedPaths` are reworded to the staged set; `ChangesOutsideThePolicyRefuseTheStop` and `IntegrityFiltersAgainstBothCratesAllowedPaths` are reworded to filter against the staged set; `NothingToCommitIsARefusal` is reworded to say the test reads the *editing* set — narrowed again, later, to every phase but Seven, whose own arm of that test asks the editing set nothing it can refuse over (Decisions: "Whether the nothing-to-commit test still asks about Phase 7's editing set", below); one new claim puts `Cargo.toml` and `Cargo.lock` in the staged set at Phase 7 and no other phase; one new claim requires each of those two to still equal the bump's own output after the check, refusing by name when it does not. |
| Check 12's diff base under the gate | The newest `phase 7:` commit reachable from `HEAD`; `git merge-base main HEAD` when the history holds none | Keep `main`; a `[workspace.metadata.lid_rs] mutation_base` setting; hand the gate to a detached runner and refuse until it reports | Measured here 2026-09-11: `main` as the base offered 1,390 mutants and about seventeen minutes, past the 600 s a subagent is allowed between stream events, so Phase 7 was committed by hand; the newest gate commit offered six. `main` also answers the wrong question — it is what the *branch* changed, and a phase is judged on what the phase changed. A configured base is a value whose wrong setting is a vacuous gate, and it reaches the hook from a file a phase could be argued into rewriting. A detached runner keeps the seventeen minutes, adds a process whose failure the hook cannot see, and leaves the commit waiting on it; making the run proportionate removes the reason for it. The `mutants` subcommand and CI keep their own bases, because a human and a release ask different questions. (This row's objection to a detached runner is answered, not reversed, by "The gate runs detached" below: what made that alternative unworkable here was a result the hook could not observe and a commit that still waited on it in the same call: a job record the next poll reads answers the first, and a commit decided on a later call rather than the same one answers the second. Narrowing the base is what bought time before either was designed; it stopped being enough once the narrowed base itself reached the cost measured at that section's opening.) **Claims:** one new claim gives the gate's mutation step a `--diff-base` of `gate_base`'s commit — a *sibling* of `TheBaseIsTheNewestGateCommitReachableFromHead`, not a sharer of it: that claim is the red run's rule about which commit `gate_base` answers with, and this one is the gate's rule about what the mutation step does with the answer, so either could change without the other. One new claim makes the base `git merge-base main HEAD` when the history holds no gate commit, and one more fails the step naming the ref when no merge base exists. |
| The version bump at Phase 7 | The stop hook raises `[workspace.package] version` one patch level from the manifest at `HEAD`, by a line patch, and regenerates `Cargo.lock`; every cargo step is `--locked` | The `toml` crate; `cargo set-version` from cargo-edit; leave the bump to the human, as it was | Eight hand commits on the record branch were version or lock repairs, and two of them were the same publish trap twice: a `phase 7:` commit that keeps the released version packages a version a registry already holds, and the gate that would have said so is the gate the commit claims to have passed. A TOML dependency is the one the `cargo-lid-rs` slice already rejected ("JSON / metadata parsing"), and one line of one file is not the evidence that overturns it. `cargo set-version` is a third-party binary the hook would have to require installed in every consumer, to edit the same line. Leaving it to the human is what was measured, and it is what failed. **Claims:** one new claim has `bump_workspace_version` write a version one patch level above the workspace `version` the root manifest holds as committed at `HEAD`, which is also its idempotence — where in a stop's order the bump runs is `gate_job::start`'s and no claim's; one for the line patch's target — the first `version = "` line between `[workspace.package]` and the next line beginning `[`, the rule that keeps a later table's `version` safe; one for its failures, naming what was looked for when the header, the line, or three numbers are missing; one for the lock being brought into agreement with `cargo update --workspace --offline`; one for `args_of` putting `--locked` on every cargo step; and one for the subject-version refusal, which is a sibling of `ACommitSubjectMustCarryThisPhasesTag` — that claim is about the tag and says nothing about a version. |
| The gate's doc step | `cargo doc --no-deps --document-private-items` | Keep the weaker `cargo doc --no-deps` | Without the flag rustdoc never visits a private item, so a broken link there is not an error but an item rustdoc did not read — and a LID slice is mostly private items. The weaker form hid a real rustdoc error until it was found by hand (record branch `d3f9040`). README §4.5, CLAUDE.md and the catalog's `doc` command carried the flag; the skill's `references/phase-7.md` and `.github/workflows/gate.yml` did not, and neither did this copy — all three were corrected together when the hook's copy was fixed, which is the drift §4.5's "every copy of the list a project keeps must match" forbids. **Claims:** one new claim gives `args_of`'s doc step `--document-private-items`. `PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnce` and `PhaseOneChecksTheDocs` say only "doc" and "rustdoc" — they name the step's place in the order, not its arguments — so neither is reworded *for this reason*, and the flag is a claim of its own that both orders' doc step satisfies. (The phase-7 claim is later reworded for an unrelated reason — Decisions: "Whether the phase-7 order claim is still true once a no-publisher workspace is supported," below — which does not disturb this row's own point about the doc step's arguments.) |
| The companion seat's claims file | `seat_claims`: the layout's answer for the own seat, the companion module directory's `spec.rs` for the companion seat | Give `layout` a companion door (`companion_spec_file`) and ask it; move a crate-root proc-macro slice's claims to the companion's `src/spec.rs`; leave the own crate's relative answer in place | Measured 2026-09-12 on `lid-rs-macros`, the first crate-root proc-macro slice under a companion: Phase 2 was admitted only `lid-rs/src/spec.rs`, while the LLD, the six existing claims and their `macro_edge!` lines all live in `lid-rs/src/lid_rs_macros/spec.rs`, so the phase could not commit. Which directory a companion is, the layout already answers (`Form::Companion` is `module_dir`); which file in it holds claims is the colocation rule (`spec.rs` beside the module), not a second reading — so the policy joins the two answers it already holds rather than opening a door for a fact with one possible value. Moving the claims would split a slice's claims across the companion's crate root and its module against README §11.1. **Claims:** add `TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec`, and correct `PhaseTwoMayWriteOnlyTheCompanionsSpecFiles` in place, whose "the same answer the layout gives for the slice, placed in the companion" is the reading this row replaces and now contradicts the new claim. In place, not by the rename-and-alias rule this document states for a reworded claim: that rule exists so a changed behaviour is a new `struct` line the red run diffs and Phase 5 reddens, and here the behaviour is already delivered and gated under the new claim — a renamed claim would enter the red set with a validator that is green on arrival, which the red check refuses and no phase could make red. A claim whose text is corrected to match behaviour another claim already gates is a documentation defect (tenet 1) and keeps its name. Corrected, Phase 2's companion row is the companion's module directory's `spec.rs`, and its validator reaches that row through `workspace_paths`/`allowed`, which resolve the seat's claims file, rather than by calling `allowed_paths` with a raw claims path of the validation's own choosing — a validation that chose the path would assert the layout's own-crate answer the claim exists to refuse; rewriting that validator is Phase 5's, as work on a claim outside the red set — red from Phase 5 until Phase 6 widens the row, not green throughout, the correction “How the three data edits needing a wrong-but-compiling answer are skeletoned” (below) makes in full. |
| Stop-refusal budget | Refuse while the check fails, up to Claude Code's cap of eight | One refusal then allow (the first design); refuse forever | A failing check is not a reason to let the phase end; eight rounds of clippy output is more than a fixable phase needs, and the cap leaves a dirty, uncommitted tree the next precondition refuses. A `stop` block is always allowed, so an honest stop is never blocked. |
| Trusted binary in the tool's own workspace | Hooks name the installed `cargo-lid-rs` directly, refreshed from `main` after merge; no synced script | A synced `hooks/run` script preferring `cargo run -p cargo-lid-rs` here (the first design); a separate worktree build | A worker in this repository edits the hook's own source; running it from the tree means the policy is whatever the worker last wrote. Enforcing only landed policy is the price of the tool being its own consumer. |
| Instrumentation | A per-agent tally kept by the hooks, written as commit trailers | Parse `agent_transcript_path`; no instrumentation until the design settles | The hooks see every call and refusal; the transcript format is undocumented. Trailers put the measurement where the review already happens, from the first phase this design runs. |
| Phase 7's commit subject | `phase 7: <version>: <what and why>`, `<version>` being the one the bump will write, compared before the poll and so before the bump | The project's convention alone; the hook rewriting the subject's version itself; comparing after the gate | The tag is what makes the stop hook run the full gate; the changelog-readable part follows it. The version is checked rather than rewritten because the agent can compute it — the manifest is readable and the rule is one patch level — and a subject the hook edits is a subject the reviewer did not read. Comparing before the poll costs a second to refuse what would otherwise cost a whole gate, and refuses a wrong subject before the bump spends anything on it too. **Claim:** the subject-version refusal, named in the bump row above, belongs here too; `ACommitSubjectMustCarryThisPhasesTag` is unchanged. |
| Where the subject-version check runs, relative to the bump | Ahead of `gate_job::poll`, and so ahead of `gate_job::start`'s own bump: `subject_version_matches` holds the subject to `version_the_bump_will_write`'s answer, a pure read of the manifest committed at `HEAD`, and refuses a mismatch before any job begins — on every Phase 7 stop alike, whether that stop is the one that starts the job or the tenth that finds it still running | Comparing after the bump, as the retired claim's own sentence had it; folding the comparison inside the detached job itself, so a wrong subject surfaces only once the whole plan has run | The comparison costs nothing to ask early: reading the manifest at `HEAD` runs no command and starts nothing, so asking it ahead of the poll costs a second rather than a gate, exactly as the tag check in the row above already does. Asking it after the bump would raise the workspace version and regenerate the lock — a write, not a read — for a stop that was going to be refused anyway, and pay that cost on every stop a long-running job spans rather than once. Folding it inside the detached job answers it only after `phase-check 7`'s own measured cost has run (The whole gate runs detached, not one step of it, above), spending on a wrong subject exactly the gate it never needed. **Claims:** `APhaseSevenSubjectMustCarryTheBumpedVersion` is renamed to `APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll`, the retired name kept beside it as a `#[deprecated]` alias, by the rule this document states for a reworded claim: its old sentence names the comparison as running "after the bump and before the check runs," an order the code reverses rather than narrows, which is false and not merely imprecise — the test this document uses to tell a rewording from a correction in place. |
| Phase 7 gate duration in a hook | **Retracted.** `timeout: 3600` in the agent's frontmatter bounds only how long Claude Code lets the Stop hook *command* run; it does nothing about the separate no-stream-progress watchdog that ends the whole *agent* at 600 seconds regardless of any hook's own timeout — measured against three Phase 7 workers killed inside the stop hook in one day. "The gate runs detached" is the actual answer, for the whole gate and not only check 12 | Move mutants to CI only | A gate that exists, gates, which is why a frontmatter setting looked like an answer before it was measured against what it actually bounds: ordinary configuration, not a new mechanism, and configuration was the wrong shape for this problem. It does not hold, and did not. The floor's own cost already fits inside 600 seconds without any mechanism in this row, so nothing here moves mutants to CI either. |
| What runs detached | The whole Phase 7 plan, as one job | Only `Step::Mutants`, leaving the other seven steps and `gate_extra` inline | Detaching only the slow step is sound under one assumption: it adds no start-and-wait shape to steps that already fit inside 600 seconds, for no benefit, so long as whatever asks the question is the same worker that would otherwise have blocked. That assumption does not survive an orchestrator that polls across turns rather than a worker that waits within one: `checked` re-running `phase-check <n>` fresh on every retry re-paying the floor, and a worker spending its own refusal cap on an answer that has not changed, are costs of *who* asks and *how*, not of how many steps are slow. Once the poller is the orchestrating session rather than the phase worker (below), detaching only the slow step buys nothing a whole-plan job does not already buy more simply — one key, one record, one poll for every step, rather than a rule for which steps need the machinery and which do not. **Claims:** one claim has `gate_commit`'s Phase 7 arm call `gate_job::poll` for the whole plan in place of going straight to `after_undo`, while every other phase goes straight to `after_undo` unchanged — one claim for both arms of the same dispatch, not two: the Phase 7 arm is what a Phase 3 skeleton answers wrongly and Phase 5 reddens, and the other arms are pre-existing code this row does not touch, which is the companion-seat row's green-early case and not a second claim. This phase decision is `gate_commit`'s alone: it is asked in `detached_gate`, before any check has settled, over which phase's stop can be answered by a poll rather than run inline — for a phase that need not be the one whose bump lives in `gate_job::start`, if a later slice ever gave another phase a detachable check of its own. Folding it into `after_undo` would need `after_undo` itself to return the third ending, which is exactly the return `after_undo` — and everything that calls it — is kept free of. One more claim belongs here and is easy to miss: `gate_commit` — not `checked` — tallies `Event::StopCheck` for Phase 7, and it does so exactly once, at the stop that reads a settled `Done`, never at a stop whose poll answers `Started` or `Running`. `checked` still records the event for every other phase, unchanged; the claim is that `gate_commit`'s own Phase 7 arm carries the same recording duty `checked` cannot, since `checked` is never called there, so `Lid-Rs-Checks`' stop count keeps naming how many times a phase's check ran to a finished verdict rather than how many times anything polled for one. |
| Where the detached job's state lives | `<target>/lid-rs/gate/<checkout's canonicalised path, hashed>/<slice>.json` for the running record, `<target>/lid-rs/gate/<key's hash>/…` for the keyed result and scratch space | A dotfile outside `target/`; the OS temp directory; the `lid-rs/mutants/` path used while only check 12 was detached; a running record named by slice alone, with no checkout in its path | `target/` is already untracked, git-ignored, per-checkout scratch this slice already uses this way for the tally (`<target>/lid-rs/agents/<agent_id>.json`); a dotfile needs its own gitignore entry and a path some phase's policy would then have to admit; the OS temp directory is not scoped to a checkout and is not cleared by the `cargo clean` that already clears a stale gate cache. A path under `lid-rs/mutants/` would misname what is now kept there — the whole gate's record, not one step's — so it is `lid-rs/gate/` instead. A record named by slice alone collides under exactly the shared-`CARGO_TARGET_DIR` case the key's own checkout field exists for: two worktrees on one slice — `lld/foo` and `lld/foo--change` are both slice `foo` — would share one file and overwrite each other's `Running { key, pid, version_files }`, and since a poll only ever consults `result_path` once its own key matches what the record currently names, an overwritten record can make a finished, passing job's result unreachable to the checkout that ran it. Nesting the record under the checkout closes that: each checkout's poll reads and writes only its own file. The bound this design holds is per checkout, not per slice — it runs at most one job at a time per checkout, and the checkout-scoped path is what makes that true rather than assumed. **Claims:** one claim gives the running record's path as `<target>/lid-rs/gate/<checkout, hashed>/<slice>.json`, a sibling of the tally's own directory; one asserts that two checkouts of the same slice, polling concurrently, read and write only their own record and never see the other's; one — `TheRunningRecordCarriesTheBytesTheBumpWrote`, renamed to `TheRunningRecordCarriesTheKeyThePidAndTheBumpsBytesInReadOrder` since its old sentence names `start` as the one that bumps and captures in the same breath, which is no longer a leaf that exists — has `gate_job::running_record` carry the key and the pid it is given, and `integrity::contents_of`'s answer for `Cargo.toml` and `Cargo.lock` — in that call's own order — as `version_files`, checkable by handing it a key and a pid over a project whose two files are known, with nothing spawned; one — `AJobBeginsWithOneBumpAnUnwaitedChildAndTheRunningRecord`, corrected in place rather than renamed, its "naming the key, the child's pid and the captured bytes" clause dropped now that the claim above carries it where a fixture can reach it — has `gate_job::start` bump the workspace version exactly once per job — never on an already-running or already-`Done` key — spawn the whole plan as an unwaited child, and then write, through `write_record`, the record `running_record` built for it, before returning. |
| What the record is keyed to | The checkout's canonical path, the branch tip's hash, `mutation_base`'s answer, the slice's name, and a fingerprint over the phase's editing set; `gate_job::key` takes `phase` and `crates` as well as `project` and `slice`, since the fingerprint's input is `policy::workspace_paths(project, phase, crates)`'s answer | HEAD alone; a `git stash create` tree hash; no key, trusting call order; the fingerprint alone, without the checkout; a two-parameter `key(project, slice)` | HEAD alone misses an edit made after the job starts, which is exactly the case this key exists to catch. `git stash create` and a tracked-changes-only fingerprint both miss an untracked new leaf (the fingerprint row, below, settles which form is used instead). Trusting call order is what "an edit invalidates the result, and the stop must catch that rather than trust ordering" refuses by name. Without the checkout, two worktrees at the same HEAD and slice with an identical editing-set fingerprint — routine under a shared `CARGO_TARGET_DIR`, and this project runs phase agents in worktrees — would compute one key and accept each other's result for what are, on disk, two different builds. A two-parameter `key(project, slice)` has no path to `workspace_paths` at all and cannot compute what it is asked to fingerprint — the real signature was never buildable, not merely under-specified. The key is honest about its reach: it fingerprints the phase's own editing set, not the whole workspace diff check 12 actually runs against; a write outside that set is caught by `outside_policy_clean`'s integrity pass on every phase, key or no key, and this key does not try to catch it twice. **Claims:** one new claim names the key as the checkout, HEAD, base, and slice, plus the fingerprint; one asserts a mismatch in any one part answers exactly as no record at all; one gives `key` its four-parameter signature. |
| The fingerprint's form | A walk of every path `workspace_paths` admits — recursive for a directory, once for a file — hashing each regular file's relative path and bytes, sorted and concatenated | `git stash create`'s tree hash; a diff of tracked changes against HEAD | Both alternatives read git's index, which does not include a file the phase just wrote and has not yet staged — exactly a Phase 7 leaf before `stage_and_commit` runs. A filesystem walk reads what is actually on disk and needs neither git's index nor a guess about a leaf's tracked state. Settled here, not deferred to Phase 5: `workspace_paths`' answer is a directory and a module file matched by prefix, not a file list, so nothing about it is hashable without first walking it, and that walk is the whole of this decision. **Claims:** one new claim gives `gate_job::fingerprint` this walk-and-hash form over `workspace_paths`' admitted entries; one asserts a new, untracked file under an admitted directory changes the fingerprint. |
| The job's scratch space | The diff file and the output root are derived from the key and the project's own build directory (`<target>/lid-rs/gate/<key's hash>/…`), with the key's own directory made before either path is handed to `mutants::run_at(project, args, diff_path, output_root)` rather than resolved or created by it; independently, a start is refused outright while a poll finds a live job recorded under a different key | Fixed paths, relying on the key alone to keep results from crossing; fixed paths with a lock file; a wrapper in `phase` that shells out to `mutants::run` and writes the record itself, without changing `mutants.rs`; leaving the directory for `mutants::run_at` or the mutation engine to create | `run_group` empties its output directory before every group and reads `outcomes.json` back from it, and `write_diff_file` writes one fixed diff file; two jobs sharing either path do not merely collide — a stale job's own cleanup deletes a fresh job's still-being-written output, and a fresh job can read outcomes a stale job left behind, which is the exact guarantee that removal exists to give, defeated silently, so a phase would not stop on this, it would pass, which is worse than a crash. Keying the paths closes that regardless of what starts when; refusing a second start while a different key's job lives is a separate, resource-driven rule on top of it — two 1087-second gate runs on one machine is a cost nobody asked for — and neither makes the other unnecessary. A lock file changes nothing about the deletion itself. A wrapper in `phase` that shelled out to `mutants::run` and watched from outside would have to re-derive when the mutation engine had actually finished and what it decided; calling `mutants::run_at` in-process instead is what lets `run_job` capture that `Result` directly and write it itself (Crossing the process boundary, below), without a second process guessing at it. `write_diff_file` writes through the diff path as given, with a plain `std::fs::write`, and fails if the parent is missing — under `Scope::Diff` alone — before `run_group` ever runs; `run_group` does make its own output directory, and everything above it, through `create_dir_all`, but only once its own turn comes, which is too late for the diff file already written or already failed to write. So the diff file is the write with nowhere else to get a home made ahead of it, and a home that does not yet exist there is a write that fails, naming the missing directory, unless something makes it first. **Claims: none here for the cascade itself** — the two path parameters `mutants::run_at` accepts belong to `mutants.rs`'s own LLD; the claims for that half are that slice's own Phase 2, against its own document, not this one's. **This slice's own half does have claims:** one gives `gate_job::paths_for(project, key)`'s two paths and `gate_job::result_path(project, key)`'s one, each a derivation from the key and `project.target_directory()` alone (`<target>/lid-rs/gate/<key's hash>/…`) — the same door `record_path` and `tally::path` already resolve the build directory through, since a `JobKey` carries the checkout and not the directory a shared `CARGO_TARGET_DIR` can put anywhere — so a validation can assert the formula against a project fixture without running `mutants::run_at` at all; one has `gate_job::run_job`'s own runner send every step but `Step::Mutants` straight to `run_step`, unchanged, and divert `Step::Mutants` alone to call `mutants::run_at` with `prepared_paths(project, key)?`'s paths — the one decision `run_job` makes, over which step it is running, rather than a second reading inside `run_step` itself. One more claim is `contest`'s own: a pid recorded under a foreign key that answers alive refuses the start outright, naming the other key, rather than being waited for or restarted. One more claim is `prepared_paths`'s own — `TheMutationStepsKeyedHomeExistsBeforeItWritesThere` — that it makes the key's own directory before answering `paths_for`'s pair, so `keyed_mutants` hands `mutants::run_at` a home that already exists rather than one whose absence only `write_diff_file`'s own plain write, under `Scope::Diff`, would otherwise discover as a failure; `paths_for` keeps its claim exactly as it was, over the formula alone, so a validation can still assert it with nothing on disk. |
| Detecting an abandoned job | The spawning call records the child's pid; `gate_job::poll` tests the written result *before* liveness — `settle`/`gate_job::finished` first, `alive` (`kill -0`, fallibly) only when nothing is written yet — and finding a pid dead **with no result written** restarts under the same key, whichever key that pid was recorded under: this key's own dead-and-resultless record restarts under the same key (`restart_or_running`), and a *different* key's dead record — stale, and blocking nothing — also starts a fresh job under the current key (`contest`) rather than being refused | A wall-clock timeout on the running record; a lock file (`flock`) the child holds; an infallible `alive: bool`; testing liveness before the result | A timeout needs a threshold nothing here has measured. A lock file needs the child to release it on its own crash, which is the one case this check exists for. An infallible `alive` cannot distinguish "cannot tell" from "dead," and "dead" means restart — so a host lacking the mechanism would restart a 1087-second job every poll, forever, the exact failure this section removes, reintroduced at one call; this document already holds that a step which could not run is not a step that passed, and applies it here. Testing liveness first would call a finished job's pid dead a moment before checking whether it left a result, and a live-but-just-finished process cannot be told apart from one that finished and exited on its own — the result is the fact that does not race, so it is asked first. **Claims:** one claim makes `alive` fallible and a query failure a step failure, never a restart; one has `settle` read the result before `restart_or_running` asks about the pid; one has a dead pid under a foreign key start a fresh job under the current key rather than being refused — the refusal in the row above is for a *live* foreign pid alone; one has `restart_or_running` itself answer `Running` for a live pid and, for a dead one, restart under the same key and answer `Started`, once `settle` has found no result written. |
| The read-only status door's answer over a live foreign job | `GateStatus` gains a fourth variant, `Foreign(JobKey)`, answered by a status-only sibling of `contest` (`foreign_status`) that never starts anything; the same three-way classification `act` makes is repeated in `status` rather than shared by call, because `act`, `restart_or_running`, and `contest` all call `start` in some arm and `status` must never reach it | Fold a live foreign job into `NoJob`, as a first draft did; give `act` a `starts: bool` parameter threaded through `settle`/`restart_or_running`/`contest` so one set of functions serves both callers | Folding a live foreign job into `NoJob` is actively wrong, not merely imprecise: an orchestrating session reading `NoJob` as "nothing to wait for" would resume a worker whose next `start` is refused outright by the very job `status` failed to mention, wasting a turn on an answer the record already had. A `starts: bool` parameter threaded through three functions whose `Done`/`Running` arms need no starting decision at all would carry that flag into arms that never look at it, for the sake of arms that do; two small status-only siblings built on the same primitive reads (`finished`, `alive`, `read_record`, `key`) cost less than the threading and need no arm to ignore a parameter meant for another. **Claims:** one claim adds `GateStatus::Foreign(JobKey)`; one has `gate_job::status` share `act`'s top-level three-way split (no record, matching key, foreign key) without ever calling `start`; one gives `matching_status` the same finished-then-alive decision `settle`/`restart_or_running` make, answering `NoJob` where they would restart; one gives `foreign_status` the same alive decision `contest` makes, answering `Foreign(other)` where `contest` refuses and `NoJob` where `contest` would restart. |
| What the status door's own line and exit status mean | `status_line(status: &GateStatus) -> Result<String, String>` answers each `GateStatus` variant with its own line — `NoJob`, `Running`, `Foreign(other)`, `Done(Ok(()))` — and answers `Done(Err(output))` with this call's own `Err`, carrying `output` unchanged; `report_status` hands that answer straight to `announce` and returns it unchanged, so the process's exit status is `status_line`'s decision and nothing else's | Leave the `match` inside `report_status`, whose own branch already chooses the line and, for `Done(Err(output))`, returns `output` as the process's own failure; assert the printed line by capturing stdout | `report_status`'s `match` prints through `announce`, which returns `()` on every line it prints, so the only fact a test can hold that `match` to is whether the call returned `Ok` or `Err` — not which line a `GateStatus` produced, which is the actual rule this door must keep: `NoJob` must never print as `running`, and a `Foreign` job must never print as `no job`. Splitting the decision into `status_line` gives it a return value a validation calls directly, one case per variant, with no process to spawn and no stdout to capture, the same reasoning `default_paths` and `prepared_paths` already carry for a pure decision beside a door that touches the filesystem; `report_status` is left holding one call handed to another, with no branch of its own. The variant that matters is `Done(Err(output))`: an orchestrating session reads this door's own exit status to decide whether to resume a worker (Who checks back, and how, above), and a `status_line` that answered a printable line for a finished failure would let `report_status` return `Ok(())` for a failed gate — the one outcome an orchestrator must never read as a pass. **Claims:** one new claim has `status_line` answer `NoJob`, `Running`, `Foreign(other)`, and `Done(Ok(()))` each with their own line, and `Done(Err(output))` with this call's own `Err` carrying `output` unchanged. `report_status` handing that answer to `announce` and returning it unchanged is not a second claim: a call passed straight through to another has no wrong answer distinct from the one `status_line` already names. |
| The pending ending, and who polls it | A `pending` result `gate_commit` returns and `commit_phase` maps to an allowed stop — commits nothing, refuses nothing, ends the worker's turn — for `Started` or `Running`; the orchestrating session (the workflow, or the interactive main session — whichever spawned the worker) is what checks back later, by resuming or respawning the phase-7 worker, never the phase worker looping on its own stop | Answer `Started`/`Running` as a refusal, sleeping and re-checking up to a bounded ceiling before returning still-running; answer immediately as a refusal with no wait at all; have the phase worker's own tool set gain a wait | Sleeping and re-checking is unsound: `checked` re-running `phase-check <n>` fresh on every retry re-pays the floor, so even a bounded wait needs two attempts to clear a check-12-sized job — 466 seconds of duplicated floor work (two attempts at the ~233 s floor), and two of Claude Code's eight-consecutive-refusal cap. Refusing with no wait at all is worse, not better: each retry re-pays the floor before it can even ask about the mutants step, so clearing the same 854-second mutants run this way costs four attempts and about 932 seconds of duplicated floor work — twice the bounded wait's cost and twice its share of the cap, for the same answer. A wait needs a tool the phase agent's tool list does not have and should not gain: `tools:` is deliberately Bash-less (What the agent may run, above), and a sleep is exactly the kind of thing an agent should not be trusted to run for itself. Ending the worker's turn cleanly and letting a different session — one with no inter-turn watchdog, no refusal cap of its own to spend, and no reason to re-run anything, because the record it reads is a file, not a re-execution — check back is the shape that survives review. Because a pending stop is never a refusal, there is nothing here to exempt from the eight-refusal cap or from `Lid-Rs-Refusals`: the carve-out a still-running wait would need disappears with the mechanism it would have been carved out of, rather than being answered. `HookVerdict` itself gains no variant, and cannot: three sites this slice's own phases may not edit — `headless_canopy_agent/tools.rs`'s pre-tool and post-edit dispatch, `headless_canopy_agent/ending.rs`'s stop dispatch — match it exhaustively with no wildcard arm today, and a fourth variant fails `cargo check --all-targets` inside those modules, which a Phase 3 worker on this slice cannot fix and would end its run on a dirty tree over. `GateCommit::{Committed, Pending}` carries the distinction instead, internal to this slice and never crossing the wire; `commit_phase` maps both to `HookVerdict::Allow`. There is no breaking change to `cargo-lid-rs`'s public enum. **Claims:** one claim has `gate_commit` restore the tip and return the third ending, with nothing staged and nothing committed, when `gate_job::poll` answers `Started` or `Running`; one asserts `commit_phase` maps a `Pending` ending to `HookVerdict::Allow` — the same value a `Committed` ending produces — while recording neither `Event::StopCheck` nor a tallied refusal for it: no numbered decisions, no proposed message, no refusal reason, and no `Event::StopRefusal`, so the wire is silent about the difference and only the tally and the record carry it. That this ending is never chosen by the agent's own message needs no claim of its own: `AFinalMessageCarriesExactlyOneEnding` already leaves `ending_of` no third block to parse, so nothing but the poll can produce it. |
| The detached child's own command line | `gate_job::child_command(phase, slice, key)` builds the line `start` spawns — `phase-check <n> --slice <slice> --job-key <key's hash>` appended to whatever `self_command()` already carries — and returns it unrun; `phase::run` gains an optional `--job-key <hash>` beside `<n>` and `--slice`, carrying a hash rather than a `JobKey`; present, `run_job` resolves `project`, `phase`, `slice`, and `crates` exactly as any other invocation does, recomputes `gate_job::key` itself, and checks the result's hash against the one `--job-key` carried before running any step of `plan` | A flag wide enough to carry `checkout`, `head`, `base`, `slice`, and `fingerprint` verbatim, trusted as given rather than recomputed; the line assembled inline inside `start` rather than answered by a leaf of its own | A `JobKey` is not a value a command line can round-trip — nothing reconstructs one from the one-way digest `--job-key` names — so recomputing from the same three arguments `gate_job::start` already resolved is a check, not a transport: a matching hash is the proof that the child is about to gate the same tree the parent keyed when it spawned it. A flag wide enough to carry the key's fields verbatim would still have to be trusted across the process boundary, exactly what a confused-deputy design refuses everywhere else in this document; recomputing costs the child three arguments it already holds and nothing else. A mismatch is a real condition and not a corner nothing reaches — an edit can land in the fingerprint's own walk between `gate_job::start` computing the key and this call recomputing it — so it must not gate a tree nobody asked it to gate: it runs no step of `plan` and writes to no result path at all, not the path the given hash would derive, because `run_job` never held the `JobKey` that hash names, and not the path its own fresh key would derive, because nothing polls a key this call was never asked to run under. The running record still names the original key and this child's own pid, so once it exits having written nothing, that pid answers dead, and the next poll's `restart_or_running` starts a fresh job under whatever key the tree computes then — the ordinary died-before-finishing recovery every other crash already gets, not a second mechanism. Answering the line as its own leaf rather than assembling it inline inside `start` is what makes it assertable on its own terms: a program and an argument list are a fact about a string, checkable without spawning anything, the same reason a matching hash proves the tree without trusting a value handed across the process boundary. **Claims:** one has `run_job` recompute the key from `project`, `phase`, `slice`, and `crates` resolved the same way any other invocation resolves them, and check the result's hash against the one `--job-key` carried before running any step of the plan; one has a mismatch run no step and write to neither the given hash's own directory nor the fresh key's, leaving the recorded pid to answer dead and the next poll to restart under whatever key the tree computes then, exactly as any other attempt that died before writing a result already does; one more gives `gate_job::child_command`'s own answer — for a phase, a slice, and a key, the returned command's argument list ends with `phase-check`, the phase's number, `--slice`, the slice, and `--job-key`, the key's hash, appended to whatever `self_command()` already carries; the program and any leading arguments are `self_command()`'s own, unexamined by this claim — the parent's half of the same contract the other two are the child's: what `run_job` recomputes and holds `--job-key` to is exactly what `child_command` appended to spawn it under. |
| Crossing the process boundary | The detached child writes its raw result — pass, or the first failing step's captured output — to the slice's keyed `result_path` as structured data (`Done(Ok(()))` or `Done(Err(output))`), which `gate_job::poll` reads back and returns to its caller as an ordinary `Result`; whichever `hook_stop` invocation reads a `Done(Err(output))` builds the refusal, since only that invocation — never the detached child — holds `phase` and `crates`, but it hands `refusal_for` `gate_job::bounded_output(project, key, output)?` in place of `output` itself, so the message never splices the captured text a `Done(Err(..))` already wrote to `result_path` | A fixed marker line in captured text, read the way `marker_check` already reads `"is not red"`/`"survived"`, from when only check 12 crossed the boundary; have the child call `refusal_for` itself; have the parent guess from the exit code alone; hand `refusal_for` the raw `output` unbounded, as a synchronous check's own failure always has | A marker line was a text convention standing in for a value the record can just hold structurally now that the whole plan, not one step's stdout, is what the child produces; reading structured data back needs no substring convention and cannot collide with a step's own output the way a fixed string could. The child holds neither `phase` nor `crates` — both `CommitPlan`-derived, computed only in the parent — so it cannot build the message `refusal_for` builds; only the parent can. An exit code alone cannot distinguish "still running" from every other reason a child might not have written a result yet. Handing the raw capture straight through is what a synchronous failure has always done because the capture had no other home; here it does — `result_path` — and splicing all of it anyway duplicates what the file already holds and, measured here 2026-09-13, once reached 1.3 MB and killed the worker reading it, so naming the file for the remainder costs one path instead. A bare header plus that path would go too far the other way: `refusal_for` identifies which `gates.md` row applies by searching the text it is handed for a clippy lint name or the red-run/check-12 markers, and a header contains none of them, so a header-only stand-in would misreport every detached failure as an unnamed compile error. **Claims:** one new claim has the detached child write its outcome as `Done(Result<(), String>)` to `result_path` rather than relying on any convention read from captured text; one gives `gate_job::bounded_output` the header-plus-tail form — the failing step's header, the last 8 KiB of its own output, and `result_path`'s path for the rest (A `Done(Err(..))` must not carry what the file already holds, above); one asserts a `Done(Err(..))` reaches `refusal_for` through that bounded stand-in rather than through the raw capture, so the refusal this poll produces is bounded regardless of how large the failing step's own output is; one asserts `check_of_output`, run on that same bounded stand-in inside `refusal_for`, still names the check that fired for a clippy lint or a red-run/check-12 marker within the kept tail. |
| The human fallback | `cargo lid-rs phase-check <n>` and `cargo lid-rs mutants`, run directly, keep calling `check` and `mutants::run` in-process and blocking on them exactly as today; `--job-key` is never set by a human or CI, only by `gate_job::start`; only the stop hook's own Phase 7 arm calls `gate_job::poll` | Make polling the default for every caller; a separate subcommand a human must learn | A terminal has no 600-second watchdog, so the documented fallback — run the whole gate in one sitting, commit by hand when the hook cannot — needs nothing new to keep working, and README §4.5's list stays one list a human, CI, and the hook all read the same way. Defaulting to polling would ask a human at a terminal to check a record file instead of watching cargo's own output, for a limit that is not theirs. A separate subcommand is one more name to keep in sync with the six the gate already runs by number. **Claims:** one claim gives `phase::run`'s handling of `--job-key` both its arms — absent, `check` and block exactly as before this section; present, `gate_job::run_job` instead. The absent arm is green the moment the flag exists to be absent, the same way an unconfigured `gate_extra` is green early; the claim is red through the arm that is new. |
| Worktree per worker | Deferred | The Workflow's `isolation: "worktree"` per phase agent | Which branch a temporary worktree checks out is undocumented; a commit there must land on `lld/<slice>`. The dirty-tree precondition covers the failure the worktree would have contained. |
| Phase 5 test execution | One `cargo test … --exact` run per validation, exit status as verdict | One `cargo test --lib` run with libtest output parsed; `--format json` | One process per test costs seconds on a slice-sized set and needs no parsing of libtest's human-oriented output; JSON output is nightly-only. |
| Phase 5 slice identity | `SPEC` records by source file, which `layout::spec_file` answers for either layout; slice from the branch name | Parse `src/spec/` for the module; a `--claims` list | The registry already carries the file; the branch convention already carries the slice; constraint 2 forbids the parse. |
| Phase 7's list | The tool holds README §4.5 verbatim, in order, as one more copy the README's rule binds | Make `cargo lid-rs gate` canonical and reduce the README to a pointer | Keeping the list canonical in prose is deliberate for now: the spec stays readable without the tool. Promoting the tool is a README change with its own slice. |
| Where a workspace's own gate steps are declared | `[workspace.metadata.lid_rs] gate_extra`, falling back to the root package's `[package.metadata.lid_rs]` as `mutation_scope` does — a list of commands, each a list of strings, read from `cargo metadata` | A shell string per step; a `gate_extra.sh` the tool runs; leaving them in CI, as they were; a `cargo lid-rs gate` the project wraps | A list of strings is the same shape a step's cargo arguments already have, and it has no quoting grammar, no word splitting, and no expansion for a manifest to get wrong. A shell string adds all three and a shell. A script file is a path the tool would have to trust and a project would have to keep executable, and it hides which steps exist from anything reading the manifest. Leaving them in CI is what was measured: a gate that exists only in CI does not gate the commit that claims to have passed it, and this workspace's `mdbook build book` was run by hand for every slice that shipped. The metadata is already where `mutation_scope` and `companion` are read from, so the reading is one more `metadata.lid_rs` key and no new file, and `mutation_scope`'s fallback to the root package's table comes with it, which is what lets a single-package project — `init`'s scaffold, and this slice's fixtures — carry the key at all. **Claims:** one new claim puts the extra steps after the mutation step in `plan`'s answer for phase 7; one makes an absent key the empty list, so the floor alone is what an unconfigured workspace runs; one has an entry run as a program at the workspace root and through no shell; one makes a failing or unrunnable entry the check's failure, naming the entry; one has the list read from the metadata `cargo metadata` reports rather than from a manifest; one fails the check naming `gate_extra` and the entry it could not read when an entry is not a non-empty list of strings; one fails the check naming `gate_extra` and what it found when the value is not a list at all, which is neither an absent key nor an entry. The three about the value are cited by `policy::gate_extra` and not by `Project::setting_node`: the raw door is a hand commit no phase can write, so a claim implemented only there has no Phase 3 to leave it `todo!()` and no Phase 5 that could make it red. |
| How `policy::gate_extra` is skeletoned | Wired into `check` at Phase 3 with a body answering the empty list, so `plan` carries no extra step until Phase 7 and the four metadata claims are red by assertion | Declared unwired with a `todo!()` body until Phase 7; wired with a `todo!()` body; `check` reading the value only at Phase 7 | `check` is reached by every validation of a phase's check outside the gate_extra change's red set, so a wired `todo!()` turns them red for a reason that is not theirs, and Phase 3's own check could not pass; unwired, the item is dead code in a private module and the post-edit lint refuses it. The empty list is the wrong answer that compiles: a configured key answered as empty fails the read-with-fallback validation, a malformed key answered as empty fails the two refusal validations, and an absent key answered as empty is the one case green early, which Phase 5 states. Reading only at Phase 7 would put a phase decision inside `check` that the malformed-key row says it does not have. `extra_step` keeps the ordinary `todo!()`: nothing green reaches it while the list is empty. |
| Where the extra steps sit in the gate's order | After every step of README §4.5's floor, the mutation step included | Before the mutation step, so the slowest step stays last; interleaved by configuration | The floor's order is cheapest-and-most-specific first, and a workspace's step is neither cheap nor specific to the tool: it is a build-integrity step over a tree the floor has already accepted, so running it before the floor's own steps would spend it on trees the floor rejects. Interleaving by configuration makes the order a value a manifest can get wrong, and README §4.5's list is the order. The cost is that an extra step follows the gate's longest step, so a workspace's step fails late; the alternative is failing the floor's cheap steps late instead. |
| How an extra step is carried through `plan` | `Step::Extra(Vec<String>)`, one variant per entry, with `plan` taking `extra: &[Vec<String>]` as a parameter beside `publishing` | A single `Step::Extras` that reads the metadata when it runs, as `Step::Mutants` resolves its base; a `GateInputs` struct in place of the two parameters | A step whose arguments are data is a step a validation can assert without running it — the reason `args_of` exists — and the extra steps are configuration, which is exactly the shape `publishing` already has as a parameter. `Step::Mutants` is the documented exception because its base is a git fact resolved when the step runs and is one value; a list of commands read at plan time is neither. A `Step::Extras` could be observed only by running the programs, which for "in this order, after the mutation step" is no observation at all. A struct for two lists is a name for the pair and nothing else today; it becomes worth adding at the third configured input. |
| When a malformed `gate_extra` fails | At whichever phase's check builds the plan, failing the check naming `gate_extra` and the entry it could not read | Only at phase 7, where the value is used; ignoring an unreadable entry | The value is read where the plan is built — `check`, through `policy::gate_extra` — which is one place, and a configuration a project cannot have meant is a defect whose earliest naming is its cheapest. Deferring it to phase 7 means a typo survives five phases and stops the gate. Ignoring it is the vacuous pass constraint 3 forbids: a gate step that is silently dropped is worse than one that was never configured. |
| The workflow's input | A branch with a human-approved `phase 1:` commit; no waiver argument | A slice name, with the workflow drafting the LLD; a `--waive` argument | Phase 1 is human-owned; a workflow that drafts it and continues has approved its own LLD. A waiver given once is reused; an argument is a waiver given every time. |
| Reviewer at each stop | One clean agent per phase, prompted to refute, one rework round | No reviewer; a judge panel per phase | A clean reviewer is also the test that the artifact is context-free — the failure interactive mode cannot see. A panel exceeds the cost a slice warrants; one rework round bounds the run. |
| Where the artifacts live | `agent/` and `workflow/` beside `skill/` in the `lid-rs` crate, synced under one rule | Inside `skill/`; a separate crate; the plugin | Claude Code reads agents and workflows from `.claude/agents/` and `.claude/workflows/`; the files are version-coupled to the skill they point at, so they ship with it. |
| What a rework's commit does to the rejected attempt's | Replaces it: the hook undoes the tip it made for this phase and commits in its place, so a phase has one commit | Stacking a second `phase <n>:` commit, as it was; squashing at the end of the slice; a `fixup!` commit left for the human's rebase | A phase's commit is what its review reads, and a review's instruction is to read the newest commit on the branch: under stacking the second review reads the rework's delta and never sees the phase whole. The log loses the walk it exists to show — two commits, one subject, no way to tell which is the phase. And at Phase 7 stacking moves the gate's own base onto the rejected attempt, so the mutation step covers the delta while the commit claims the slice. Squashing later needs a step nothing in the design has, on a branch the human may already have pushed; a `fixup!` leaves the branch wrong until someone rebases, and the rebase is exactly the git the agents do not hold. **Claims:** one new claim replaces the tip rather than following it; one holds the replacement to a tip whose *subject tag* names this phase; one to a tip whose *`Lid-Rs-Phase` trailer* names this phase — two claims and not one, because the two fail independently and the commit that separates them is real: a `phase 7:` commit a human made when the watchdog killed a gate carries the tag and no trailer, and swallowing it is the worst thing this decision could do. One more refuses to replace a tip already reachable from `main`. |
| How a rejected tip is told from an accepted one | It is not on `main`: a tip reachable from `main` is accepted and never replaced, and a tip not on `main` carrying this phase's tag and the hook's `Lid-Rs-Phase` trailer is this phase's attempt being reworked | A `Lid-Rs-Rejected` trailer the reviewer's seat writes; a marker file the workflow keeps; comparing the tip to the branch point instead of to `main` | Nothing in a commit says it was rejected, and nothing can: rejection is a verdict the reviewer reaches after the commit was made, and the only writer at that moment is a reviewer with no git and no tools but reading. So the question is turned around — what marks a commit as *accepted* — and landing is the answer the design already has. This is a **hand seam**: the rule is sound only while accepted phase commits reach `main`, and under this workspace's per-phase-squash landing every accepted phase commit does, so a tip that is not on `main` is by construction an attempt this branch has not yet landed. A trailer written after the fact needs a writer that holds git, which is the one thing the agents are denied; a marker file is state outside the commit, which a fresh clone and the canopy client would both lose. Comparing to the branch point rather than to `main` fails the case the guard exists for — a branch cut from a `main` that already holds this slice's phases — and `merge_base_with_main` already fails naming `main` when there is none, which must not become every stop's failure. **Claim:** the on-`main` refusal is the claim named in the row above; this row records what makes it the right test rather than a second one. |
| How the replacement is made | `git reset --soft HEAD~1`, before the bump and the check always; after the nothing-to-commit test too, at every phase but Seven, whose stop has no such test to come after — then the ordinary commit | `git commit --amend` at the end, with `gate_base` and `manifest_at_head` told which commit to skip; `git commit` then `git reset --soft HEAD~2` and commit again; undoing before the nothing-to-commit test | Undoing first is what makes every later reading correct without knowing a rework is in flight: `manifest_at_head` reads the manifest below the release, `gate_base` and `mutation_base` answer the gate below the replaced commit, the red set's diff is unmoved, and the staging sees both rounds. Amending at the end would thread "the commit being replaced" into two independent readings, and a reading that forgot it would silently narrow the gate — the failure mode this slice exists to remove. For Phases Two through Five the nothing-to-commit test is the one thing that must come *before* the undo: after it the editing set holds both rounds, so a rework that changed nothing would pass the test and would already have deleted the tip it meant to amend. Phase 7 has no such test to place, before the undo or anywhere else (Decisions: "Whether the nothing-to-commit test still asks about Phase 7's editing set," below) — a fact this row's own first sentence, unqualified, missed, and a diff-scoped review caught: the analogous hazard at Phase 7 is not an editing set read too late, it is a settled result read again after its own commit already spent it, and that is closed by consuming the result rather than by anything this row's own ordering governs (Decisions: "Whether exempting Phase 7 reopens the rework hazard," below). The undo's cost is that a failing check finds the branch a commit shorter, which the row below pays for with the restore. Committing then resetting twice runs the check against the wrong `HEAD` and gains nothing. **Claims:** one new claim puts the undo before the bump and the check, at every phase including Seven — the half a validation can redden, since an undo placed later leaves the tree at the unreplaced version and `HEAD` unmoved. The "after the nothing-to-commit test" half is prose for Phases Two through Five alone, observed through `NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`'s own `mod.rs` scenario, `nothing_changed_in_the_editing_set_is_a_refusal` — which as it stands today plants no replaceable tip and asserts only the refusal text, so it does not yet observe this row's own ordering at all. That scenario gains a replaceable tip and an assertion that the refusal leaves it standing, becoming the sole witness of the ordering for Phases Two through Five now that the `integrity.rs` scenario that used to carry it is repointed to a different claim entirely (This reorders two validations that are green today, above). This edit is written at Phase 5 alongside the renamed claim's own scenario, but it does not redden that claim — planting a tip and asserting it survives a refusal that fires before `replaced_tip` is ever reached proves nothing `check_red` can see, since the refusal already happens first either way; it exists only to give this row's own ordering half, prose rather than a citable claim (above, this note), a witness where none existed. The renamed claim's own validator is green on arrival regardless of the tip, and Phase 5 for it is committed by hand (How `nothing_to_commit`'s two arms are skeletoned, above, gives the reasoning in full); `spec.rs:927-929`'s own comment, which names the retired-for-this-purpose validator by its old role, is corrected in the same Phase 2 pass that renames the claim, to name `nothing_changed_in_the_editing_set_is_a_refusal` instead of describing the witness in the abstract. Phase 7 has no such half left to observe once its own case is retired from that claim, and gains no replacement claim of this row's own kind, because there is no longer a test at that phase for the undo to be placed relative to — what Phase 7 needs instead, a settled result whose deletion follows the commit that spends it, is `ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded`'s claim to make, not this row's. One new claim makes a reworked gate's mutation base the gate commit below the one being replaced; one has a reworked Phase 7 bump to the version the replaced commit carried. |
| What a refused stop does with the attempt it undid | Re-creates it from the replaced commit's own tree object before the refusal returns — `git commit-tree <hash>^{tree} -p <hash>^ -F <message>`, then `git update-ref HEAD <new>` — the same tree and the same record under a new hash | Leave the branch short and the record in the reflog (the first design); keep the record in a file under the target directory until the next stop; read it back out of the reflog | The undo runs before the check so that every later reading is correct, and the price is that a refusal lands on a branch whose tip the hook removed. Left there, the phase's attempt survives only in the reflog, and the next stop finds no replaceable tip and stacks after all. Re-creating it pays that back with two plumbing calls, and it is exact rather than approximate because it names the stored tree: `git commit -C` over the index would be exact only while nothing had staged, and `stage_and_commit` runs `git add` before it commits, so a failure between the two leaves this round's edits in the index and a restore reading it would fold them into the attempt. `<hash>^{tree}` asks for the bytes the replaced commit recorded whatever the index holds, and `commit-tree` with `update-ref` writes neither the index nor a working-tree file, so the restored commit *is* the attempt that was already there. This round's edits stay where the failure left them, so the next stop passes the nothing-to-commit test and runs the check again. Nothing here bounds a re-stopping agent and nothing needs to: that is Claude Code's eight-refusal cap, which this document already relies on. A file under the target directory is a second place for one fact, in a directory that is scratch and may be cleaned between attempts — the same objection the trailers row makes to reading tallies from disk. The reflog is not a record a tool should read: it is local, expiring, and absent from a fresh clone, so a rule resting on it holds only where nobody cleaned up. **Claim:** one new claim re-commits the undone attempt with the replaced commit's message before the stop refuses. |
| How `replaced_tip` and the tally leaves are skeletoned | Wired into `gate_commit` at Phase 3 with a body answering `Ok(None)` — never replace — so the branch stacks exactly as it does today until Phase 7; the three tally leaves are wired too, each with a stated wrong-but-compiling answer | Declared unwired with a `todo!()` body; a wired `todo!()`; wiring them only at Phase 5 | Five existing validations drive `hook_stop` past the nothing-to-commit test, so a wired `todo!()` in `replaced_tip` turns them red for a reason that is not theirs and Phase 3's own check could not pass; unwired, the item is dead code in a private module and the post-edit lint refuses it. `Ok(None)` is the wrong answer that compiles, and it is wrong *observably*: stacking is what the branch does today, so a validation that asserts one commit where two would stand is red against it, and the replaceability claims are red by assertion rather than by panic. The tally leaves are reached on **every** commit, not only a rework's — `the_stop_stages_exactly_the_staged_set` drives a Phase 3 stop all the way to a commit — so a `todo!()` in any of them fails a validation of a claim outside the red set. Each therefore lands at Phase 3 answering the first-attempt case: `Replaced::next_reworks` answers `0`; `tally::merged(replaced, this, agent)` answers this agent's tally; `tally::agents(replaced, this)` answers `[this]`; and `tally::trailers(tally, phase, agents, reworks)` is written **whole**, because it decides nothing — it renders the six lines from what it is handed. All three of the first take `Option<&Replaced>`, so the dispatch on "was anything replaced" lives in them and not in `commit_now`, which stays a work item. `undo_tip`, `restore_tip`, `on_the_trunk`, `trailer_of`, `tip`, `Replaced::of` and `tally::from_trailers` keep the ordinary `todo!()`: nothing green reaches them while the decision answers none. |
| How `gate_job::consume` is skeletoned | Wired at Phase 3 answering `Ok(())` unconditionally, touching no file — `gate_commit`'s new post-commit call compiles, runs on every Phase 7 commit, and deletes nothing, until Phase 6 | Declared unwired with a `todo!()` body; a wired `todo!()` | This document already solved exactly this once, in the row above, and the same shape of hazard is why: `the_stop_stages_exactly_the_staged_set` (`mod.rs:3085-3096`) drives a Phase 3 stop all the way to a genuine `commit_now` success today — the one validation of any phase that actually does, corrected here after a review found the two candidates this row first cited never drive a stop to a commit at all: `phase_sevens_stop_bumps_the_patch_version_from_the_manifest_at_head` (`mod.rs:3190-3208`) and `integrity.rs:215-228` both call `bump_workspace_version` directly, and the first asserts *nothing was committed* — so a `todo!()` reached from `gate_commit`'s own live call site, on any phase's ordinary commit, would turn `the_stop_stages_exactly_the_staged_set` red for a reason that is not its own, and Phase 3's own check could not pass. Unwired, the call is dead code in a private path the post-edit lint refuses. `Ok(())` is the wrong answer that compiles and is wrong *observably*, exactly as `replaced_tip`'s own `Ok(None)` is: a settled result is left on disk after a commit that should have spent it, which is a fact a validation can assert directly rather than by panic — deleting a file is the data-implemented shape this workspace has repeatedly found has no wrong answer to derive from a signature alone (Data-implemented claims need an item to cite), so the wrong answer here is not a bad formula but a body that simply does not try: `Ok(())` without ever calling `std::fs::remove_file`. `ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded` is a red-set member by this document's own added-`struct`-line rule, and Phase 5 reddens it directly, not through either test named above, using the same stubbed-record seam (Deferred item 9) and the same three preconditions the repointed `integrity.rs` scenario needs to reach its own assertion (Behaviour, above, gives them in full): the subject names the real bump version (`bump_patch_version(&manifest_at_head(project)?)`), not an arbitrary one, so `subject_version_matches` does not refuse before the poll is ever asked; a `JobRecord` is written at this stop's own key alongside the `Done(Ok(()))` result, since `act` reads the running record first and a result file alone routes to `gate_job::start` instead of `settle`; and the bump's two root files are written to actually differ from `HEAD`, since `stage_and_commit`'s plain `git commit` fails on an empty staged set. With all three met, the fixture drives that stop through a real commit and asserts the result file is **gone** afterward — an assertion that is red against the `Ok(())` stub, which never removes it and so leaves the file exactly where the fixture put it, and green only once Phase 6 wires `gate_job::consume`'s real deletion. (Asserting the file *still exists* — this row's own first draft — is backwards: that is green against the stub from the day it is written, and would go red the moment Phase 6 does its job, which `phase-check 5` refuses on sight.) **Claims:** `ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded`'s validator is this new scenario alone; `the_stop_stages_exactly_the_staged_set` gains no citation of it, since its own claim is about the staged set and not about deletion, and widening it would ask Phase 3 to answer a decision that is not theirs to skeleton. |
| How `nothing_to_commit`'s two arms are skeletoned | Both arms wired at Phase 3 with their real, final bodies: Phases One through Five extracted verbatim from `gate_commit`'s current inline check; Phase Seven answering `Ok(())` unconditionally, asking nothing of `edited` at all. Phase 5 for both claims this function carries is committed by hand, with this row's own reasoning in its body | `todo!()` on the Phase Seven arm alone, the other arm left real (this row's own first draft); `todo!()` on both arms; today's uniform behaviour (refuse on an empty set) applied to every phase including Seven | The two claims this function carries are strict complements over one dimension — phase is Seven, or it is not — so any single constant answer trivially satisfies whichever claim asserts that constant and leaves the other green on arrival; a document that has already named this trap twice does not get to pretend a `todo!()` confined to one arm escapes it, and a review found the reason this row's first draft gave for confining it there does not hold. That draft argued no existing validation drives a Phase 7 stop through `gate_commit` to a real *commit*, so a `todo!()` on the Seven arm alone was safe — but reaching a commit is not the hazard; reaching the *call* is, and five existing, currently green validations already do: `a_phase_seven_subject_is_held_to_the_version_the_bump_will_write_before_the_poll` (`mod.rs:3230`, `:3232`), `the_replaced_tip_is_undone_before_the_bump_and_the_check` (`:3351`), `a_phase_seven_stop_acts_on_the_polls_answer_while_every_other_phase_checks_inline` (`:3540`), and `a_started_or_running_poll_ends_the_stop_pending_with_the_tip_put_back` (`:3580`) all call `hook_stop` with `Phase::Seven`, and `nothing_to_commit` runs on every one of them before `replaced_tip` is ever reached ("The tip is undone after the nothing-to-commit test," above) — so a `todo!()` anywhere in this function, on either arm, panics all five for a reason that is not their own, before Phase 6 exists to answer it. `todo!()` on both arms fails the same way for the same five, plus `nothing_changed_in_the_editing_set_is_a_refusal` itself. Both arms are therefore written real and correct from Phase 3, and neither claim goes red through `check_red`: `NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`'s own behaviour for Phases Two through Five is unchanged from today, and `APhaseSevenStopAsksNothingOfTheEditingSet`'s correct answer, `Ok(())` unconditionally, has no implementation left to defer to Phase 6 — this is a "Phase 8 edit that subtracts" in this document's own words (Deferred item 7, above): the behaviour change *is* the shape change, landing whole at Phase 3, green before Phase 5 writes anything, and such a Phase 5 is committed by hand with the reason in its body, not forced through a check it cannot pass honestly. Today's uniform behaviour applied to every phase including Seven is not a real alternative at all, only the defect this whole section exists to remove, restated. **Claims:** neither claim gains a citation on the other's arm; each is validated by its own scenario alone — `nothing_changed_in_the_editing_set_is_a_refusal` for the renamed claim, the repointed `integrity.rs` scenario for the new one — and both scenarios are written and committed at Phase 5 by hand, per Deferred item 7, rather than reddened by `check_red`. |
| Which halves are green at Phase 3, and what makes each claim red anyway | Every claim's validation carries the case `Ok(None)` gets wrong, beside the case it gets right | One validation per half; accepting that some claims arrive green and stating it at Phase 5 | The precedent is the `policy::gate_extra` row above: a skeleton that answers the common case leaves each claim half-green, and the claim is red only if its validation also drives the case the skeleton answers wrongly. Here the negative halves are all green against `Ok(None)` — a tip whose tag is another phase's, a tip with no `Lid-Rs-Phase` trailer, a tip already on `main` — because "the stop commits on top of it" is exactly what never replacing does. So each of those three validations asserts the *contrast*: the negative case leaving two commits, and beside it the positive case — tag, trailer, and off `main` — leaving one. The restore claim's validation asserts that after a refused stop the tip's hash has changed while its subject and trailers have not, which `Ok(None)` leaves untouched, so it is red on its own. The mutation-base claim is not driven through a stop at all: it is observed at leaf level, over a fixture whose history carries two `phase 7:` commits — `mutation_base` answers the newer, `undo_tip` runs, `mutation_base` answers the older — and it is red the ordinary way, because `undo_tip` is a `todo!()`. The two agent-count claims part the same way: `tally::merged` answering this agent's tally is already right for a resumed agent, which Phase 5 states as green early, and wrong for a fresh one, which is where its validation drives it; `tally::agents` answering `[this]` is right for a first attempt and wrong for a replacement by a second agent. And `TheTallyIsWrittenAsTrailers`, reworded, is red through the sixth line, but only because its validation is **stop-driven**: the renderer is written whole at Phase 3 and would satisfy any assertion made of it directly, so the validation drives a stop that replaces a tip and reads `Lid-Rs-Reworks: 1` off the commit that comes out, which `next_reworks` answering `0` cannot produce. A validation of the renderer alone would be green on arrival and the claim would enter the red set unreddenable. |
| What the replacement's trailers count | The agent's own tally when the replaced commit already names that agent; the replaced commit's counts added to this agent's when it does not | Always the agent's tally (restart); always the sum (accumulate); summing the on-disk tallies of every named agent | The two cases are both real and they differ: an interactive session resumes the worker, which keeps its `agent_id` and whose tally already counts the rejected attempt — measured on this slice's own branch, where a Phase 4 rework's trailers read 8 edits where the replaced commit read 5 — while the unattended workflow spawns a fresh worker for the rework, whose tally starts at zero. Restarting always loses the first agent's work; summing always double-counts the resumed one. Summing the on-disk tallies would be simpler, but they live under the target directory, which is scratch and may be cleaned between attempts, so a cleaned tree would silently undercount; the commit is the durable record and its own trailers are what the replacement reads back. **Claims:** one new claim keeps a resumed agent's counts from being added to a commit that already covers them; one adds a new agent's counts to the replaced commit's; one has `Lid-Rs-Agent` name every agent whose work the commit carries, in order and none twice. And one more for the reading itself, since the commit is the durable record only if a record it cannot read is a failure and not a zero: a trailer line the renderer could not have written — an absent `Lid-Rs-Agent` or count line, a count that is not a number — fails naming that line, cited by `tally::from_trailers`. Silently defaulting there would file the replaced commit's work under counts nobody kept. |
| Whether the attempt count survives the replacement | `Lid-Rs-Reworks`, the number of commits this one replaced | No new trailer — the agent list is the only record; a line in the commit body | The attempt count is a quality signal stacking made visible by accident, and a design that replaces commits loses it unless it is written down: a phase that took four tries would read exactly like one that took one. The agent list carries it only when the reworks were done by different agents, which is the workflow's case and not the interactive one. A body line is prose a reader must parse; a trailer is what `git log --format=%(trailers:key=…)` already answers with. **Claims:** one new claim makes the trailer one more than the value the replaced commit carries, and zero when that commit carries none or when nothing is replaced — the two zeroes are one rule, because a phase commit made before the rework change carries no such line and reading its absence as anything else would refuse to rework it. Cited by `Replaced::next_reworks`, which is the whole of that arithmetic, and by `Replaced::of`, which is where the absent line becomes the zero; the renderer is handed a number and decides nothing. And `TheTallyIsWrittenAsTrailers` is **reworded**, the sixth rewording this document records: it names five trailers where the block now has six, and says "the agent being the id the tally was kept under" where a replacement's `Lid-Rs-Agent` may name two. A rename with the retired name kept beside it as a `#[deprecated]` alias, by the rule this document states for a reworded claim; its one validator is named for it, so no mark is needed. The rewording is what puts it in the rework change's red set, which is therefore **fourteen** claims — the thirteen added here and this one renamed. |
| Where a phase's own artifact forces an edit outside its row is enforced | `PreToolUse` admits the file, in the phase's ordinary allowed-set shape; the phase's own check (`phase-check 2`) verifies the staged diff of that file is exactly the forced form | Judge the diff from the tool call's own input, wholly at `PreToolUse`; refuse the file outright at `PreToolUse`, with no widening at all; widen the seat to the whole file with no content rule; keep landing the line by hand, as today | `PreToolUse` sees a proposed tool input, not the file it would produce, so it cannot soundly tell "this edit adds only a `pub mod spec;` line" from arguments alone — the check that can is the one already reading the file after the edit, at the phase's own stop. Refusing outright leaves the agent no legitimate path for an edit the methodology requires, which is worse than today's hand commit: today a human lands one line; a hard refusal here leaves nobody able to. Widening with no content rule reopens exactly the confused-deputy door the colocation correction (above) narrowed once already — Phase 2 could rewrite the module file or `src/lib.rs` outright, and nothing would fail. A hand commit is the thing a gate that exists must stop needing (tenet 2). **Claims:** one new claim has `PreToolUse` admit each seat's widened row with no content judgment of its own; one has `phase-check 2` refuse the phase when any entry in the forced-edit rule's scope is neither a declaration insertion nor an admitted rename. |
| Which file the forced declaration goes in | Resolved by existence, not by formula, in this order: `src/lib.rs` for the own seat's crate-root case first (`code.dir` is `CRATE_SRC`, a structural test, not an existence one, so it does not compete with the next); else `code.dir.join("mod.rs")` when that file exists on disk; else `code.dir.with_extension("rs")` as the fallback | Reuse `SliceCode::module_file` (`dir.with_extension("rs")`) as the identity `is_declaration_file` is compared against | Verified on disk: `src/<slice>.rs` exists for **zero of the eight** module slices under `cargo-lid-rs` — `phase`, `catalog`, `init`, `layout`, `lld_review`, `sync`, `coach`, `headless_canopy_agent` all declare their children in `src/<slice>/mod.rs` instead. `module_file`'s formula has never been wrong in a way anything could observe, because `allowed_paths` (`policy.rs:447`) chains it with the bare directory entry, and the directory prefix-matches the real `mod.rs` regardless of what the sibling formula names — sound as a member of a union, unsound as a file identity. This section is the first design to want the identity, compared against each changed entry to decide `admits_forced_edit`'s `is_declaration_file` flag, so it is the first place the formula's narrowness is load-bearing, and `module_file` itself is not touched: both Rust module forms are legal, the union is correct for what it does today, and changing it would move path admission for the seats that already rely on it, for no gain. Resolving by existence also means a slice that genuinely uses the sibling form works without a second rule, which the formula alone would get right only by accident. The order matters, and this cell now matches the Shape row (`policy::forced_declaration_file`, below) rather than disagreeing with it: an existence test with no antecedent condition, tried before the structural crate-root check, always matches once tried, so a formula that tried `code.dir.join("mod.rs")` before asking whether `code` is a crate-root seat's would never reach `src/lib.rs` at all — and on the one reachable input where a crate-root seat's `src/mod.rs` happens to exist on disk, the two orders name two different files for the same declaration, exactly the disagreement Phase 2 deriving claims from this row and Phase 6 implementing from the Shape row must not be left holding. One case this formula does fire in, harmlessly, and worth naming rather than leaving for a reader to notice: a brand-new module slice, at the exact moment Phase 2 runs for it, has no `mod.rs` on disk yet either (Deferred item 17's own measurement — `lld.md` and `spec.rs` alone, at the parent of each of the four hand-landed cascades), so this formula's own existence test answers the sibling fallback, `code.dir.with_extension("rs")`, for that seat during that window — the very form measured to exist for zero of the eight. Inert rather than wrong: nothing is ever staged at that path in that window (the cascade instead creates `mod.rs` and edits the parent's `lib.rs`), so no changed entry ever equals this seat's `forced_declaration_file` answer there, and `is_declaration_file` is simply false for everything Phase 2 touches, exactly the ordinary case (above). Not a defect to fix here — the formula answers correctly for what it is asked, a path identity, and no entry ever asks whether that path changed. |
| What the forced declaration (consequence (1)) is, exactly | The **non-blank** content of the added lines is exactly `pub mod spec;`, byte for byte at column zero — no leading whitespace — in the one file `forced_declaration_file` names (the seat's module file, or `src/lib.rs` for the own seat's crate-root case); blank lines (`is_blank_line`: empty or whitespace-only, `line.trim().is_empty()`) may be added at any gap between non-blank lines, but no gap already holding one or more blank lines may lose any of them — a per-gap property, checked gap by gap, not a single aggregate count; every other non-blank line that differs there is judged independently by the rename rule, not required to be absent | `mod spec;` with no `pub` also admitted; a trimmed match, admitting the line nested inside an inner `mod` block; a diff that also removes a line; requiring the declaration file's diff to contain *nothing but* the added line (this document's own first reading, corrected by the fatal finding below); treating every file under the widened location as a candidate declaration site rather than naming the one it belongs in; requiring `after` to hold exactly one raw line more than `before`, with no blank-line tolerance (this document's own shipped form until this amendment); tolerating "any number of blank lines, in any position" with only an aggregate count held even (this document's own first-round widening, corrected by the product owner's tightened ruling: an aggregate count lets a blank line already in the file move rather than only grow, which the per-gap property below refuses) | Every existing slice's own declaration in this workspace is `pub` (grepped for this decision); nothing here found a case where a private `mod spec;` still lets a citation outside the slice's own descendant modules see it, and precedent, not a re-derivation of Rust's privacy rules, is what this decision rests on — recorded as open rather than settled (Deferred item 13). A trimmed match would admit an indented `mod spec;` nested inside some inner `mod` block, which declares a *different*, private item and is not the forced form at all — the exact-bytes-at-column-zero rule is one sentence and it closes the question rather than leaving Phase 6 to guess it. Admitting a removed line as well as an added one would admit an edit that also deletes an unrelated declaration, exactly the kind of edit the whole mechanism exists to keep out of Phase 2's hands. Requiring nothing else in the file to change was the design's own fatal flaw: all eight of `cargo-lid-rs`'s module slices hold `pub mod spec;` and their `#[cfg(test)]` validators in the same `mod.rs`, so a Stage 3.5 mark-drop changes that file for both reasons at once, and a rule demanding the diff be *only* the added line refuses its own central case. Naming the one file this form's insertion belongs in, rather than treating the whole widened location as candidates for it, is what lets `admits_forced_edit` compare `is_declaration_file` by a plain equality test — the other lines under the location, in this file or any other, are consequence (2)'s alone (the row below). Measured directly against this repository's own history (Blank lines around the declaration, above): `4b036c7`, the only commit that has ever exercised this arm, took `lid-rs-shape/src/lib.rs` from one line to four — the unchanged doc-comment line, two blank lines, then the declaration — which the exact-one-added-line reading refuses outright, so the shipped form was refusing the one real case it exists to admit and the commit landed by hand instead. Traced gap by gap (Blank lines around the declaration, above), `4b036c7`'s own gaps go from `(0, 0)` to `(0, 2)` — both non-decreasing — and the per-gap property admits it. The product owner's ruling is that a blank line is taste, not force, and tolerating its *addition* costs nothing the seat's own principle protects; the same ruling, tightened once review found the aggregate reading too wide, refuses its *removal* everywhere, including a blank line only apparently removed because a different one was added elsewhere in the same edit — the moved case traced above (`(0, 1, 0)` to `(0, 0, 1)`, gap 1 falling from `1` to `0`) is refused precisely because the per-gap property, unlike an aggregate count, cannot be paid off across gaps. The raw-length inequality `after.len() > before.len()` this document's first round stated as an independent conjunct is, in fact, a forced consequence of the per-gap property together with the non-blank lines pairing up one-for-one (the derivation is given in full above, "The raw-length clause is now derivable"), and is not restated as a guard of its own. |
| Whether the forced-edit seat is a mechanism every phase gets, or Phase 2's alone | Phase 2's alone | A general forced-edit mechanism, parameterised over which phase and which file | Phase 3, 4, 5 and 7 already own the whole slice directory and `src/lib.rs` (`module_and`, above); nothing about any of their own artifacts is ever forced into a file outside that set, because there is no file left outside it to be forced into. Phase 2's row is the one row narrower than "the whole slice," which is the entire reason both of this section's gaps exist. A mechanism built for a second caller that does not yet exist is a mechanism with no evidence for its own shape; the next forcing phase, if one is ever found, is this document's `cascade-seat` reservation to design against, not a parameter added here on spec. |
| Whether the validator-rename consequence needs a widened seat, and what actually triggers it | Yes — triggered by removing `#[lid(free)]` from a claim (the burn-down plan's Stage 3.5, done as an ordinary Phase 8 reword to `spec.rs`), not by a rename on its own. `misnamed`'s guard (`lid-rs-macros/src/claim/mod.rs:362-368`) compiles a misnamed validator only while every claim it cites is free; the mark's removal is Phase 2's own edit, and the failure it exposes is in a validator outside Phase 2's row, under Phase 2's own `cargo check --all-targets` | No widening: a bare rename-plus-alias, with every existing citation unchanged, does not fail check 14 at Phase 2's own check (verified against the source: `admits`/`expected_name` compare the *literal* last segment a citation writes, never a resolved name) | **The rejected alternative here is this document's own first reading, corrected rather than erased.** It is true as far as it goes — a rename alone forces nothing — and it is the wrong trigger: this workspace carries free-marked validators by the dozen for exactly the reason the mark exists (52 in `cargo-lid-rs/src/phase/spec.rs`, 91 in `coach/spec.rs`, 82 in `headless_canopy_agent/spec.rs`, 49 in `lld_review/spec.rs`), the burn-down plan removes those marks slice by slice as Phase 2 edits, and the project's own ledger records the resulting break already observed once, at `init`'s Phase 2 on 2026-09-12. A seat that stayed unwidened on the rename-alone reading would have missed the real trigger entirely. |
| What the forced-edit rule's scope is, exactly | The **staging** predicate, not the editing one, applied twice, nothing more: a changed, crate-relative path is in scope iff `matches_any(relative, &widened_row)` and `!matches_any(relative, &spec_files(claims))`, `widened_row` being `allowed_paths(Phase::Two, seat, claims, code)`'s answer once this section lands (`policy::forced_edit_scope`) | Enumerating the widened location by hand as "the directory and the module file" (this document's first fatal finding); `verdict_of(relative, &widened_row, code, claims) == Allowed` and `verdict_of(relative, &spec_files(claims), code, claims) != Allowed` (this document's *second* fatal finding), which asks whether the agent may *write* the file, not what a *commit carries*, and answers `false` for `lld.md`; and a third clause, `!code.under_another_slices_dir(relative)`, subtracting a sibling slice's directory the same way `admits_file` does for the editing question (this document's *third* fatal finding) — sound-looking, and wrong, because "in scope" here means *read and judged*, not *permitted to write*: excluding a sibling's file grants the seat nothing it did not already refuse, and for a crate-root seat, whose `widened_row` is the bare `src` prefix, it silently exempted every sibling directory from the one check compensating for the pathspec `staged_paths` builds being unable to express a subtraction, reopening exactly the regression this section otherwise closes, one clause over | Review has now found this same error three times, in three shapes: a hand-written enumeration of "where the forced edits can land" always turns out to already contain a file that was the phase's before this section existed — first the declaration file doubling as a validator file, then the claims file itself, since colocation puts it inside the very directory `module_and` names (both counted as the first shape: an enumeration by hand). Fixing the second of those by asking `verdict_of` twice *reads*, but the check this section guards is what a **commit** carries, decided by `matches_any` (`staged_paths`, built from the same `allowed_paths` this section widens), not by `admits_file`'s further-refined editing answer — `lld.md`, under the slice's directory but not Rust source, is exactly the file the two predicates disagree on, admitted by `matches_any` and refused by `verdict_of` (the second shape). Before this section, Phase 2's row is `spec_files(claims)` alone, two bare files, so `lld.md` is under neither and `outside_policy_clean` refuses it — Phase 2 is the one phase immune to "Staging is the open half of this" (above) — and widening the row without switching to `matches_any` would have reopened that immunity silently. The third and newest shape is subtler still, and it is this document's own author's: a third clause, subtracting a sibling slice's directory, read as a safety measure — since no phase of this slice's may *write* a sibling's file, why let this check see it — but "in scope" carries two different meanings here. For the **seat** (`allowed_paths`/`admits_file`), in scope means the agent may *edit* this file. For **this check**, in scope means the file is *read and judged* once staged. The third clause narrowed the second meaning while reasoning from the first: it read as narrowing what the agent could reach, when what it actually narrowed was what this check would ever look at, on a set `integrity::under_any` (`integrity.rs:93-95`) already prefix-matches into `staged_paths`' own directory entry regardless of sibling, before `stage_and_commit`'s `git add -A -- <paths>` (`ending.rs:213,217`) ever runs on that already-computed file list — the pathspec `staged_paths` builds cannot express "this directory except those" (Staging is the open half of this, above), and `under_any` inherits that inability rather than closing it, the very gap this check exists to compensate for. `under_any` and `matches_any` share one prefix semantics over one `git status --porcelain` read (`changed_entries`), so the set this check judges and the set that ends up staged are not merely both wide: they are, provably, the same set, modulo the two spec files this check alone excludes. Removing the third clause is a no-op for a module slice, whose `other_slices` is always empty (`under_another_slices_dir` never excluded anything there), so the regression was confined to crate-root seats, exactly where the widened row is the whole crate's `src`. **Claims:** one new claim gives `forced_edit_scope`'s definition — `matches_any` against the widened row, and not against `spec_files(claims)`, two clauses and no more — as the whole of what determines whether a changed entry is judged by this section at all. |
| How a changed entry's shape is judged, once it is in scope | Purely syntactically, with no registry and no claim name: `integrity::changed_entries`, a new sibling beside `changed_paths` carrying each entry's status alongside its path, feeds `ChangeKind` (`R`/`C`/`?`/`A` → `Created`, `D` → `Deleted`, else `Modified`); a `Modified` entry's before/after text goes to `admits_forced_edit`'s pure dispatch, whose two leaves ask only whether a changed line is a function declaration whose plain-identifier name alone differs (`is_forced_rename_line`) — never whether the new name is one some claim admits | Against the registry: `slice_claim_names` (`phase::slice_claims` over the registry dump) gives this slice's claim names and a leaf checks a changed identifier against that list (this document's own earlier reading, corrected here); per changed item, resolving each item's own `#[validates(...)]` citation list; enumerate which validators a given claim's mark-removal affects, by resolving the claim path against the registry or the source; `git diff --name-only HEAD` in place of `git status --porcelain`, missing a brand-new untracked file entirely; a second, independent `git status` read rather than adding `changed_entries`; widening `changed_paths`' own signature to carry the status code; classifying an index-column `R`/`C` as `Modified` and letting `read_declaration` fail on a raw git error instead of a named refusal | `lid-rs-macros` is a proc-macro crate with no workspace dependencies, so `cargo-lid-rs` has no path to `admits` or `snake_case` at all — a registry-based reading would have to reimplement check 14's naming rule from scratch to use it, which is a second copy of what the compiler already checks, not the syntactic read the shape-pass carve-out permits. Every claim-path-resolving alternative is a second implementation of what only the registry may do (constraint 2), and none is needed: the question this design asks is never "is this the right name," only "is this line shaped like a rename and nothing else," which a registry has no bearing on either way. `git diff --name-only HEAD` reads only tracked modifications, and the ordinary Phase 2 run writes a brand-new `spec.rs` that is untracked until `stage_and_commit` runs — exactly the file `gate_job::fingerprint` already had to stop missing the same way (Decisions: "The fingerprint's form"). A second `git status` read is the duplicated-reading pattern this same row's own reasoning refuses two paragraphs up, so a sibling function is added rather than a second reader. Widening `changed_paths`' own signature — this document's first attempt — cannot work at all: `shape_agrees` (`lld_review`, checked at `phase-check 1`) holds a Shape row naming a function the source already declares to that source's own arity and return type, and the source will not gain the widened signature until Phase 3, after the Phase 1 check that refused it — a row can never agree with a signature that does not exist yet. `changed_entries` is new, so `shape_agrees` has nothing in the source to compare it against; `changed_paths` keeps exactly the signature it already has and becomes a thin map over `changed_entries`, so the crate still gains no second `git status --porcelain` reader. `R` and `C` in the index column are real porcelain codes for a renamed- or copied-in file, which has no `before` blob under its new name at all: reading the index column's `R`/`C` as `Modified` would have `git show HEAD:<new path>` fail with a raw git error the agent cannot act on, where `Created` gives the same refusal by name every other new file already gets. A worktree-column rename or copy (`" R"`, `" C"`) is not this alternative's case and is not rejected by it: `ChangeKind::of` tests the index column alone, so a worktree-column `R`/`C` already falls through to `Modified` today, and `read_declaration` does then meet `git show HEAD:<new path>`'s failure on it — but not raw: `judge_changed_entry` propagates it as `modified_entry_admitted`'s own `Err`, and `seat_forced_edits` frames every `Err` through `forced_edit_refusal` before it reaches the agent, so the phase still refuses, naming the file, though not the kind of change that produced the refusal. It fails closed, not silently. |
| The size of the widened set for consequence (2) | The slice's directory and module file — `module_and(code, &[])`, the same location Phase 5 already writes for the own seat; Phase 5's own footprint *minus* `tests/ui` for the companion — because a validator can live in any `.rs` file under it, not only the one the declaration names | A narrower set, such as only files already containing `#[cfg(test)]`; the one declaration file, on the theory that validators are usually kept beside it; the companion's full Phase 5 footprint, `tests/ui` included | Which files hold a `#[cfg(test)]` block is exactly the kind of fact only a syntactic read can answer, and computing it to *narrow the admitted location* would move that read to `PreToolUse`, which this document's own enforcement-point decision (above) already refuses: `PreToolUse` judges tool inputs, not file contents. The widened *location* is deliberately generous — it is the *content* rule that must do the real work here (Forced edits, above), and it is stated as doing so rather than left to read as a modest addition; keeping the wrong-validator, wrong-name half of that job with `cargo check --all-targets` and check 14 (Forced edits, "Two mechanisms," above) is what keeps the location's generosity from being a breach. The companion's `tests/ui` is excluded, not merely absent by oversight: it holds a compile-failure fixture and its `.stderr`, neither of which either forced form has any shape for, and gaining a path to one is not a consequence-(2) fact — the exclusion is what makes "the same footprint Phase 5 already writes" true for the own seat and false, by exactly `tests/ui`, for the companion. |
| Naming every path domain this section touches | Four, named rather than conflated: crate-relative (`SliceCode.dir`, `spec_files`, `module_and`, `forced_declaration_file`, what `forced_edit_scope`/`matches_any` read); workspace-relative to `project.root()` (Cargo's own `workspace_root`, what `crate_prefix` converts crate-relative paths into — `seat_forced_edits` reuses the same conversion for `forced_declaration_file`'s answer, `prefix.join(...)`, so it can be compared against `changed_under`'s workspace-relative entries in `judge_changed_entry` rather than never matching them); absolute (`layout::slice_dir`, a crate root itself); and the git repository's top level — `git status --porcelain` emits paths relative to the repository's top level by git's own definition, regardless of the invocation's working directory (measured: run from `cargo-lid-rs/src/phase/`, it names a file there byte-identically to the same command run from the repository root), never resolved against Cargo's `workspace_root` | Treating `project.root()` and the git repository's top level as one domain, since in this workspace they name the same directory | The first three are this section's own; the fourth predates it — `integrity::changed_paths` already read `git status --porcelain` this way before this section existed — and this document's own standard, naming every domain rather than conflating any pair (`phase::slice_claims`'s doc comment sets that precedent), is not met while the fourth goes unnamed. `project.root()` is Cargo's answer to where the workspace manifest lives; the git repository's top level is a fact about the repository itself, independent of the invoking process's working directory or of what `cargo metadata` reports — the two are settled to coincide in this workspace only because its single cargo workspace and its single git repository happen to share a root directory, a fact about this project's layout, not a rule git or Cargo enforces between them. |
| Whether a diverged fourth domain fails open or closed | Closed: `forced_edits_account_for` calls `git_root_matches_workspace` first and refuses, naming both canonicalised paths, on any disagreement between `project.root()` and `git rev-parse --show-toplevel`, both put through `std::fs::canonicalize` first | Fail open — let `changed_under` drop every entry it cannot strip a prefix from, as it already does for a genuinely foreign crate's file, and let the phase pass having judged nothing; comparing the two paths as raw strings, without canonicalising either | `crate_prefix(root, crate_root)` computes a prefix relative to `project.root()`; `changed_entries` reports paths relative to the git repository's top level. The existing reader `integrity::changed_paths`/`outside_policy_clean` fails closed on this same possible divergence today, by construction, since a path it cannot match against `staged_paths` is named as outside the policy rather than silently ignored — inverting that on the one path this section adds, which is a security control on what a commit carries, would make the widened admission unenforced exactly when the assumption it depends on breaks, and unenforced silently, which is worse than refusing a phase that could otherwise have run: a workspace where the two domains diverge is rare and the refusal is cheap, while a check that reports success having verified nothing is a false green no later step catches. A raw string comparison would itself produce a false positive — refusing every Phase 2 over a symlinked checkout or a `/private`-prefix difference that is not a real divergence — and this refusal runs unconditionally, before any seat, on every Phase 2 this tool ever checks, not only a workspace where the two roots happen to coincide textually; canonicalising both sides first is what keeps the refusal answering the question it is asked, divergence, rather than a normalisation artifact. **Claims:** one new claim has `forced_edits_account_for` refuse the phase, naming both canonicalised paths, before resolving any seat, when `project.root()` and the git repository's top level disagree once both are canonicalised. |
| Where `Step::ForcedEdits` runs, relative to `Step::Check` | After it, and only after it: Phase 2's plan is `[Step::Check, Step::ForcedEdits]` | Before `Step::Check`; the two folded into one step; run unconditionally regardless of order | Neither `admits_forced_edit` nor `is_forced_rename_line` reads a registry, so the ordering no longer guards a compile dependency — it guards a message. A tree that fails to compile stops at `Step::Check`, and the agent sees the compiler's own check-14 message, naming the identifier it expects, before the forced-edit check could say anything about a line it can only classify as shaped-right or not, never right-or-wrong by name. Running the forced-edit check first would occasionally have it refuse a line the compiler was about to explain better. Folding the two into one step would still have to decide an internal order, for no benefit — `execute_with`'s existing first-failure-stops semantics already gives the right behaviour to two ordered steps for free. **Claims:** one new claim gives `plan`'s Phase 2 answer as `[Step::Check, Step::ForcedEdits]`, in that order; one has `run_step`'s `Step::ForcedEdits` arm take the slice (`slice.ok_or(NO_SLICE)?`) and call `forced_edits_account_for`, taking no data on the variant itself, the same shape `Step::Mutants` and `Step::Red` already have — `SliceCrates`/`SliceCode` are `forced_edits_account_for`'s own resolution, not this arm's, and deliberately unclaimed: it is plumbing with no wrong answer of its own that the red set's twenty claims do not already observe end-to-end (a wrong `SliceCrates` or `SliceCode` breaks every claim downstream of it, and check 12 already reaches this body through two of them), not a decision this document owes its own claim, the way `forced_edit_scope`'s definition or `git_root_matches_workspace`'s comparison are. |
| How the three data edits needing a wrong-but-compiling answer are skeletoned | All three land together, at Phase 6, not before: `plan`'s Phase 2 arm stays `vec![Step::Check]` and `own_table`/`companion_table`'s Phase 2 arm stays `spec_files(claims)` alone, both through Phase 5, unchanged from today; `run_step`'s new `Step::ForcedEdits` arm is wired to a `todo!()`-bodied `forced_edits_account_for` from Phase 3 onward, so `Step`'s match stays exhaustive though nothing reaches the arm while `plan` never emits the variant; `NO_SLICE`'s text is left exactly as it reads today, needing no placeholder at all. Phase 6 changes all three at once: `plan` to `[Step::Check, Step::ForcedEdits]`, the two tables' Phase 2 arm to the union with `module_and(code, &[])`, and `NO_SLICE` to its phase-neutral wording | Writing any of the three real answers at Phase 3; leaving `run_step`'s new arm unwired until Phase 7; giving `NO_SLICE` a placeholder value as if it needed one, the way a function body needs `todo!()`; hand-counting the validations affected outside this change's own red set from the call graph, rather than measuring `cargo test --lib`'s own report — tried twice in this row and wrong both times, in the same direction: once naming “two existing, green validations” as the whole of the class, missing `the_companion_seats_claims_file_is_its_module_directorys_spec`, which is red now for an unrelated reason and is no member of that class at all; and once naming “four existing, pre-dating-this-section validations in `integrity.rs`” as the whole of the window `changed_entries` opens, missing sixteen more of the measured twenty-three, `gate_commit` chief among the uncounted callers. Both undercounts share one cause: a `todo!()` on a path several callers share reddens every one of them transitively, and a hand reading of the call graph stops at the callers it happens to name, not the callers that exist | Three existing validations sit outside this change's own red set, though only two of them are green and must not be made to fail for a reason that is not theirs: `phase_two_checks_the_claims_build` asserts `plan(Phase::Two, &[], &[]) == [Step::Check]` exactly, and `warnings_do_not_fail_phase_twos_check` calls `check(&project, Phase::Two, None)` twice, with no slice. The third, `the_companion_seats_claims_file_is_its_module_directorys_spec` (`policy.rs:1944`, validating `TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec`, a delivered-and-gated claim outside the twenty), is not a member of this green-too-early class at all: its Phase 5 rewrite asserts the post-widening seven-path answer from `workspace_paths`, so it is red from Phase 5 until Phase 6 widens the row, and green once the widening lands — the ordinary window between a Phase 3 skeleton and a Phase 6 implementation, the same class `changed_entries` falls into below, verified by running it: it fails today. The `spec.rs` comment on that same rewrite (`spec.rs:441-446`) calls it “work on a claim outside the red set that must stay green,” which carries the identical error; it is corrected together with this row, so a later reader does not recover the wrong version from the surviving copy. Writing `plan`'s new answer at Phase 3 turns the first red outright; and once `run_step` truly reaches `Step::ForcedEdits` with no slice, `.ok_or(NO_SLICE)?` fails the second before its own body runs — neither failure is Phase 3's own claim to redden, and Phase 3's own check could not pass with either broken. Writing `own_table`/`companion_table`'s widened row at Phase 3 has the mirror problem one layer up: the two renamed claims' own validators, written at Phase 5, would find the widened admission already in place and pass on arrival — green before Phase 5 ever reddens them, which fails Phase 5's own check the same way an unskeletoned claim always does (Decisions: the two precedent rows above, `gate_extra` and `replaced_tip`/the tally). Both arms therefore keep today's wrong-but-compiling answer until Phase 5's validators exist to redden against the right one, exactly as those two precedents already do; Phase 5 rewrites `phase_two_checks_the_claims_build` to filter `Step::ForcedEdits`'s own empty `args_of` out and assert exactly one cargo invocation survives — not `plan`'s two-step vector directly, which is `PhaseTwosPlanIsTheCheckThenTheForcedEditsStep`'s own claim to assert, and did, as landed — and rewrites `warnings_do_not_fail_phase_twos_check` to pass a slice rather than `None` — green work, in the sense "Shared leaves on a Phase 8 edit" (above) already gives that name to. `PhaseTwoChecksTheClaimsBuild`'s own correction (Decisions: "Whether adding `Step::ForcedEdits` to Phase 2's plan falsifies an existing claim," above) is no fourth member of this row's concern: it is fixed in place under tenet 1, not reworded under the renaming policy, adds no `struct` line, and stays green throughout — nothing about it is reachable green early, since there is nothing for it to reach early. `NO_SLICE` is the one member of the three that needs no such treatment: it is a `const &str`, not a function, so there is no wrong-but-compiling placeholder for it to hold — its validator asserts the *new* message against the constant, and while the constant still reads its old text that assertion is red by itself, with no exemption to design. Leaving `run_step`'s arm unwired until Phase 7 would make `Step`'s own match non-exhaustive from the moment the `Step::ForcedEdits` variant exists, at Phase 3, which does not compile — `Step::Mutants` and `Step::Extra` already show every variant needs a `run_step` arm as soon as it is declared. **Claims:** one new claim rewords `NO_SLICE`'s text to name no specific phase — the only claim this row's own skeletoning concerns touch directly; the widened-row and step-order claims are recorded where the reworded and new claims themselves are (Decisions: "The red set for this change," below). This row names the data edits that need a *wrong-but-compiling* answer, not every edit this section makes that a skeleton must account for: `changed_paths` delegating to a `todo!()`-bodied `changed_entries` (Ruling 26/33, above) reddens part of the ordinary Phase-3-to-Phase-6 window, from Phase 3, when the delegation is wired, until Phase 6, when `changed_entries` is implemented — and that window is measured, not counted. Hand-counting `outside_policy_clean`'s and `changed_within`'s own callers as “four existing, pre-dating-this-section validations in `integrity.rs`” was tried and was wrong: `cargo test -p cargo-lid-rs --lib` at tip `354de12` reports `495 passed; 43 failed; 1 ignored`. Twenty of the 43 are this change's red set; the other twenty-three are the ordinary Phase-3-to-Phase-6 window, distributed three in `integrity.rs`, one in `ending.rs`, one in `tally.rs`, sixteen across `phase::policy` and `phase`, and — the part no reading of the call graph would have predicted — two in `headless_canopy_agent`, a different slice entirely (measured by diffing `cargo test --lib`'s failing names against the twenty red-set validators `spec.rs`'s own added structs name). The hand count missed all of this because `changed_within`'s other caller is `gate_commit`, reached by every stop carrying a commit block, and a `todo!()` on a path that shared runs red transitively through every caller, not only the two named. That is the ordinary window between a Phase 3 skeleton and a Phase 6 implementation, present on every slice this methodology builds and not particular to this one, not a fourth instance of the green-too-early trap the three above guard against: nothing here is reachable *green*, only red early, which is what a `todo!()` body is supposed to do and needs no wrong-but-compiling answer to prevent. **Phase 6's exit check is that `cargo test --lib` reports zero failures — not that a counted subset goes green.** The 43 names measured at `354de12` are the baseline; a forty-fourth failure appearing at Phase 6 is the signal that matters most, and it is invisible against a moving baseline. |
| Whether the two path tables' Phase 2 rows widen alike | Yes — the own seat's and the companion seat's, by the same rule: the widened location is `layout::slice_dir`'s answer and its module file (or `src/lib.rs` in the crate-root case) for the own seat, and the companion directory and `src/<slice>.rs` for the companion | Widen only the own crate's row | A proc-macro slice's claims file lives in the companion (`seat_claims`, above), so the companion is exactly where both this section's gaps are — the module declaration and any validator it needs renamed. Narrowing to the own crate's row alone would fix the case this document already has direct evidence for (the module slices under `cargo-lid-rs`) and leave the proc-macro case exactly as it is today. **Claims:** `PhaseTwoMayWriteOnlyTheOwnCratesSpecFiles` and `PhaseTwoMayWriteOnlyTheCompanionsSpecFiles` are each reworded — the word "only" in both is now false, not merely imprecise, by the test this document already states for telling the two apart — to `PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits` and `PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits`, each keeping the retired name beside it as a `#[deprecated]` alias, and each now covering both forced forms rather than the declaration alone. The new claims this widening also needs are collected with the rest of this change's own, in one place, in the row below rather than repeated here. |
| Whether adding `Step::ForcedEdits` to Phase 2's plan falsifies an existing claim | Yes, and it is corrected in place, keeping its name — the test "The companion seat's claims file" (above) already states: a claim whose text is corrected to match behaviour another claim already gates is a documentation defect under tenet 1, not new behaviour, and keeps its name. `PhaseTwoChecksTheClaimsBuild`'s doc comment — "the tool shall run `cargo check --all-targets` and nothing else" — is false the moment `Step::ForcedEdits` exists on Phase 2's own plan, whether or not that step ever invokes cargo, so it is corrected in place to: "the steps it runs shall invoke cargo exactly once, as `cargo check --all-targets`, `Step::ForcedEdits` beside it invoking none." Applying the test clause by clause: "invokes cargo exactly once, as `cargo check --all-targets`" is not new behaviour — `Step::Check` has always been `["check", "--all-targets", "--locked"]`, and this claim's own validator at `mod.rs:2006` already gates it; "`Step::ForcedEdits` beside it invoking none" is gated by `EveryCargoStepIsLocked` the moment `Step::ForcedEdits` joins `mod.rs:2386`'s enumeration (Shape: `Step::ForcedEdits`, above, records that it must); the step *vector* is gated by `PhaseTwosPlanIsTheCheckThenTheForcedEditsStep`, this change's own claim. Nothing in the corrected sentence needs a red run | Retiring it in favour of `PhaseTwosPlanIsTheCheckThenTheForcedEditsStep` — verified to leave a hole: that claim asserts the step vector's shape and the compiler-explains-it-better ordering rationale, nothing about which cargo invocation `Step::Check` is, and `mod.rs:2006`'s `phase_two_checks_the_claims_build` is the only assertion anywhere in the workspace that `args_of(&Step::Check)` is `["check", "--all-targets", "--locked"]` — retiring the claim leaves a body answering, say, `["build", "--locked"]` for `Step::Check` asserted by nothing at all; deferring the correction to Phase 8 — rejected on tenet 1 alone, a spec sentence the design's own code already makes false must not ship, and there is no phase-timing reason to wait, since a documentation defect corrected in place needs no red run to land; rename-and-alias, the ordinary policy for a reworded claim (Decisions: "A reworded claim under the policy," above) — rejected because the renamed claim would enter the red set with a validator that is green on arrival the moment Phase 6 lands the two-step plan, which `phase-check 5` refuses and no phase could make red — the same trap the companion-claims-file row above already names, worth naming twice in one document since this row fell into it for one round before rereading that precedent | Phase 5's own review found this, not a check: the claims table is Phase 2's file, so Phase 5 could not correct `PhaseTwoChecksTheClaimsBuild` itself and instead weakened its validator, `phase_two_checks_the_claims_build`, to filter `Step::ForcedEdits`'s own empty `args_of` out before comparing (`mod.rs:2001-2007`) — a test that still passes while the doc comment it validates now reads a sentence that is false, which is tenet 1 inverted and the reason this is a rejection rather than an ordinary Phase 6 finding. The validator stays green throughout, as an out-of-red-set claim's must: Phase 5's job here is to rewrite it to assert the fuller corrected sentence — still one cargo invocation, still `Step::ForcedEdits` invoking none — not to redden anything, since nothing in the correction is behaviour this validator or any other does not already gate. Splitting the claim's business rather than collapsing it into `PhaseTwosPlanIsTheCheckThenTheForcedEditsStep` keeps each validator answerable to only what its own name promises: the step-order claim's test need not touch `args_of` at all, and this one's test need not touch the vector's length or order — both knowing `Step::ForcedEdits` exists on the plan is the deliberate overlap, not a redundancy, since each asserts a different fact about the same step. **Claims:** none — a documentation defect corrected in place adds no `struct` line for `check_red`'s `added_structs` to find, so it is outside this change's red set, the reason "The red set for this change" (below) still counts twenty. |
| The red set for this change, collected in one place | Twenty claims: the two rewordings just above, plus eighteen new — `forced_edit_scope`'s definition (`matches_any` against the widened row, not against `spec_files(claims)`, two clauses and no more); `forced_declaration_file`'s formula for each seat; `seat_forced_edits` converting `forced_declaration_file`'s crate-relative answer into the workspace-relative domain `judge_changed_entry` compares against (`prefix.join(...)`), so a real `pub mod spec;` insertion is recognized as the declaration branch rather than refused as a line-count mismatch — a wiring the next claim's own validator, which calls `admits_forced_edit` directly, does not itself exercise; a declaration-file diff refusal (one exact-bytes `pub mod spec;` insertion at column zero, every other differing line an admitted rename — the rule as it read at `a069ba2`; superseded twice since, first by a blank-tolerant widening this document itself replaced, then by the per-gap widening that stands today — the claim about *which line* `insertion_positions` may name is corrected in place rather than renamed, since that function's own body is untouched throughout ("This widening's own red set, and which member is reddenable," above) — this row is not rewritten to claim either widened rule was true at `a069ba2`, since `4b036c7` shows neither was); three for `is_forced_rename_line`, each independently defeatable and each its own validator — `fn` must be the line's first token (modulo leading whitespace and the named modifiers), both names must be plain Rust identifiers, and every byte the two lines differ by must lie within the name token; a refusal for any other in-scope entry whose before and after do not split into the same number of lines at all, and for the declaration file when they differ by anything other than exactly one added line (also superseded there, now under the rename to `UnequalRawCountsOutsideTheDeclarationFileRefuseNamingBothCounts`, the per-gap widening's own name for it — an intermediate rename this row once pointed to has since been superseded again and is not the current name); a `Created`/`Deleted` refusal, `R`/`C` included, before any line is read, citing `ChangeKind::of`'s classification as its formula; a pass-through for an entry `forced_edit_scope` does not admit or `changed_under` does not name, its own validator calling `judge_changed_entry` (or `changed_under`) directly rather than driving through `check(project, Phase::Two, ..)`, which would stay green regardless while `plan`'s Phase 2 arm is still `[Step::Check]`; `PreToolUse` admitting the widened row with no content judgment; `phase-check 2` refusing the phase on any in-scope entry the rule does not admit; a forced-edit refusal, built by `forced_edit_refusal`, naming the file and, for a rename, the first differing line pair, in `refusal_reason`'s own shape; `NO_SLICE`'s phase-neutral reword; `plan`'s Phase 2 answer as `[Step::Check, Step::ForcedEdits]`, in that order; `run_step`'s `Step::ForcedEdits` arm taking the slice and calling `forced_edits_account_for` — nothing about `SliceCrates`/`SliceCode` or `seat_claims`/`seat_code` is this arm's own work to do; `forced_edits_account_for` resolving each seat's own `code` via `seat_code` before calling `seat_forced_edits` — the caller's job, exactly as `workspace_paths` resolves it for `seat_workspace_paths` (`policy.rs:624`) — and `seat_forced_edits` resolving that same seat's own `claims` via `seat_claims` in turn, exactly as `seat_workspace_paths` does (`policy.rs:633-644`); never the own seat's answers reused for the companion in either resolution, a fail-open risk for the proc-macro case if gotten wrong; and `forced_edits_account_for` refusing, naming both canonicalised paths, when `project.root()` disagrees with the git repository's top level once both are canonicalised, before resolving any seat | Leaving the count implicit — one Decisions row's "two," scattered new claims across several more — for Phase 2 to reconstruct by reading the whole table before deriving its own claims; carrying forward a count from an earlier draft rather than resumming after each ruling | `check_red` (`phase::red_set`) diffs the spec file against the last gate and its red set is every claim *added* since then, not only claims renamed: the "own two" this document's own tally paragraphs name (above, and again near the References) count *rewordings* alone, a narrower category that document's running total was already tracking before this section existed, and reading those paragraphs as this change's whole red set would be wrong by eighteen. This row's own count has moved several times already as the design under it changed — thirteen, then an omission found fifteen, then splitting one claim into three and a round of fixes reached eighteen, and a round found two more: the declaration-file domain-conversion wiring no planned validator exercised, and a seat-resolution claim wrongly attributed to `run_step`, split in two — reaching twenty; a further round changed no count at all, only which item two of the twenty cite, once the per-seat body itself was factored out as `seat_forced_edits` (Shape, above): the domain-conversion claim moved to it entirely, and the seat-resolution claim split across the caller and the seat body exactly as the Shape rows' own signatures already did — `code` resolved by `forced_edits_account_for` before the call, `claims` resolved by `seat_forced_edits` after it — rather than staying, wrongly, as one resolution both functions were said to do; a Phase 5 review then found a claim this section's own step addition falsifies (Decisions: "Whether adding `Step::ForcedEdits` to Phase 2's plan falsifies an existing claim," above) — corrected in place, keeping its name, so the count stayed twenty rather than becoming twenty-one, a distinction this row itself got wrong for one round before rereading its own precedent (the companion-claims-file row, above) closely enough. Recomputing from the tables each time, rather than restating a number a prior round already carried forward, is the only version of this row's own count worth trusting. Collecting the full twenty in one row, rather than trusting a reader to sum many separate `**Claims:**` notes correctly across rows scattered through this section, is what a Phase 2 agent deriving this change's actual claims needs without reconstructing the table by hand. |
| What a forced-edit refusal says | Built by a new sibling, `policy::forced_edit_refusal`, not by widening `refusal_reason` itself (which `shape_agrees` holds to the source's own four-argument signature): the same shape `refusal_reason` already has — the discipline row tagged for Phase 2, what the file may still change to, and what to do instead — proceed within it, or end with the numbered decision — with the leaf's own bare detail (the line pair, the line counts, or the one line a declaration may add) standing in for the generic opening sentence | A bespoke wording with no discipline-row citation; widening `refusal_reason` to take the detail directly | Every other refusal in this design quotes the skill's own sentence for the moment (`ARefusedEditQuotesTheDisciplineRow`); a second wording convention for one refusal would read as a different tool answering, not the same policy. `references/discipline.md` needs new rows tagged `2`, one for each forced form, which this document does not add — the documentation cascade does (Deferred item 12), the same seam Deferred item 3 already names for README, CLAUDE.md and the skill. No item previously joined `refusal_reason`'s own four arguments to the line-pair or line-count detail the leaves already compute — a gap `forced_edit_refusal` closes as a sibling rather than a widened `refusal_reason`, for the reason `changed_paths` was left alone rather than widened, above. **Claims:** one new claim asserts a forced-edit refusal, built by `forced_edit_refusal`, names the file and, for a declaration, the one line it may add, or, for a rename, the first differing line pair it could not admit — `refusal_reason`'s own shape, not a bespoke one. |
| Whether the phase-7 order claim is still true once a no-publisher workspace is supported | False, not merely silent — reworded and renamed to `PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnceWhenAnyPublish`, a `#[deprecated]` alias left at the old name and the `#[lid(free)]` mark kept; a new, non-free claim, `AGateWithNothingToPackageNamesNoPackageStep`, carries the omission itself (the phase-check 7 passage, above, has the full argument, the cascade plan naming every citation's seat, and the mark analysis) | Correcting the sentence in place, keeping the name, on the `PhaseTwoChecksTheClaimsBuild` precedent (Forced edits, above) | That precedent corrects in place only when the new behaviour is *already* gated by another claim, so the claim's own validator needs no red run; here the opposite holds — nothing gated "no package step for zero publishers" before this change, so a validator asserting it must exist and must first be red. A no-publisher workspace is not an edge case this tool merely tolerates: `publishing_members()` already answers it correctly, and every place that defines the package step in the abstract — measured at five, named above — defines it in terms of publishers, none making one a precondition for phase 7 to run at all. Renaming is satisfiable because `gate()` returns to `todo!()` at this change's own Phase 3: every call to `plan(Phase::Seven, ..)` panics rather than returns, which is the red Phase 5 needs. `gate()` cites both the renamed claim and the new one, alongside `TheExtraStepsFollowTheMutationStepInTheOrderConfigured` (unaffected); the other six citers — `plan`, `run_step`, `args_of`, `Step`, `publishing_members`, `is_member` — repoint to the renamed claim's new name under the seats named above: five sites in `mod.rs` at Phase 3, alongside `gate`'s own edit; the validator at Phase 5; and `project.rs`'s two, outside every phase's row, at a third hand commit in the `Project::setting_node` slot between Phase 2 and Phase 3. This change's own red set is two: the reworded claim and the new one. |

This section adds two more reworded claims, in a red set of its own,
disjoint from every other: `PhaseTwoMayWriteOnlyTheOwnCratesSpecFiles` →
`PhaseTwoMayWriteTheOwnCratesSpecFilesAndItsForcedEdits`, and
`PhaseTwoMayWriteOnlyTheCompanionsSpecFiles` →
`PhaseTwoMayWriteTheCompanionsSpecFilesAndItsForcedEdits`, each for
the same reason: "only" is false now, not merely imprecise — each name now
covering both this section's forced forms, the declaration and the
validator rename, rather than the declaration alone. A reader counting
every reworded claim in the whole document now finds **fourteen**, split
across six red sets that never share a member, plus the one member of
neither — the fourth being the forced-edit widening's own single reworded
claim (Forced edits, above), the fifth the no-publisher-no-package-step
change's own single reworded claim (Decisions: "Whether the phase-7 order
claim is still true once a no-publisher workspace is supported," above),
each a later amendment to this same already-gated slice and disjoint from
every red set named so far, and the sixth the nothing-to-commit fix's own
single reworded claim, `NothingChangedInTheEditingSetIsARefusal` (Recount,
above, names it the tenth rewording in the whole document; The red set for
the nothing-to-commit fix, collected in one place, below, gives its full
red set).

**How to read the claim notes.** Each Decisions row above ends with the claims
its decision costs: those to be added, and those whose text no longer matches
what this document says. Five are reworded — `OnlyThePoliciesPathsAreStaged`,
`TheStopStagesBothCratesAllowedPaths`,
`IntegrityFiltersAgainstBothCratesAllowedPaths`,
`ChangesOutsideThePolicyRefuseTheStop`, and `NothingToCommitIsARefusal` —
and each rewording is a rename with the old name kept beside it as a
`#[deprecated]` alias, by the rule this document already states for a
reworded claim. `TheBaseIsTheNewestGateCommitReachableFromHead`,
`ACommitSubjectMustCarryThisPhasesTag`,
`PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnce` and
`PhaseOneChecksTheDocs` are named in those notes as claims that stay as they
are, each with the reason a sibling was cut instead — true of this section's
own rework, though the phase-7 claim among them is reworded later, for the
unrelated reason a later Decisions row states ("Whether the phase-7 order
claim is still true once a no-publisher workspace is supported," below).

The rework rows add a sixth rewording, recorded in the `Lid-Rs-Reworks` row:
`TheTallyIsWrittenAsTrailers` names five trailers where there are now six, and
says "the agent" where a replaced commit's record may name two; it is renamed
with the retired name kept beside it as a `#[deprecated]` alias, by the same
rule. That rename is what puts it in the red set beside the thirteen claims the
rework rows add, so the rework change's red set is fourteen. Three neighbouring claims are
*not* reworded **by this change**, and the rows above say why:
`NothingChangedInTheEditingSetIsARefusal` describes the test it always
described — only its place in the stop's order moves, which is the undo's rule
and not its own, and its *validation* is rewritten to observe the new order and
the tip left standing, which is Phase 5's green work and not a rewording here
(it is reworded later, for the different reason a later amendment gives it —
Decisions: "Whether the nothing-to-commit test still asks about Phase 7's
editing set," below — which is the tenth rewording this document records,
not a correction of this one);
`TheBaseIsTheNewestGateCommitReachableFromHead` still says
which commit `gate_base` answers with for a given `HEAD`; and
`PhaseSevensStopBumpsThePatchVersionFromTheManifestAtHead` still reads the
manifest at `HEAD`. What the undo changes in the last two is what `HEAD` *is*,
which is the undo's claim to make.

A seventh and an eighth rewording live outside these rows entirely, in
"The gate runs detached" section: `ACommitBlockRunsThePhasesCheck` →
`ACommitBlockSettlesThePhasesCheckDirectlyOrThroughThePoll`, and
`TheRunningRecordCarriesTheBytesTheBumpWrote` →
`TheRunningRecordCarriesTheKeyThePidAndTheBumpsBytesInReadOrder` (Recount,
above). Both belong to that section's own red set, not to the fourteen
above — the two counts are disjoint by scope — so this section's five-plus-
sixth tally and that section's fourteen both stand unchanged. A ninth,
`APhaseSevenSubjectMustCarryTheBumpedVersion` →
`APhaseSevenSubjectIsHeldToTheVersionTheBumpWillWriteBeforeThePoll` (Recount,
above), belongs to neither red set: the leaves it names predate this
section and are already validated against the order its corrected sentence
states, so nothing here needs to redden for it to land. A reader counting
every reworded claim in the whole document finds **fourteen**, split across
six red sets that never share a member, plus this one member of neither —
the third red set's *rewordings* being the declarations-seat change's own
two, recorded at the end of the Decisions table below. That change's whole
red set is larger than its rewordings —
twenty, with the eighteen new claims `check_red` also reddens — collected
in one place at "The red set for this change" (Decisions, below); the
fourth being the forced-edit widening's own single reworded claim (Forced
edits, above), whose own red set is smaller, four claims — one
reworded, three new — collected at "This widening's own red set, and which
member is reddenable" (Forced edits, above); the fifth being the
no-publisher-no-package-step change's own single reworded claim (Decisions:
"Whether the phase-7 order claim is still true once a no-publisher
workspace is supported," above), whose own red set is two claims — the
reworded one and the new `AGateWithNothingToPackageNamesNoPackageStep`; and
the sixth being the nothing-to-commit fix's own single reworded claim,
`NothingChangedInTheEditingSetIsARefusal` → `...AtEveryPhaseButSeven` (the
tenth rewording in the whole document, Recount, above), whose own red set
is three claims — the reworded one and two new, `APhaseSevenStopAsksNothingOfTheEditingSet`
and `ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded` —
collected in one place at "The red set for the nothing-to-commit fix,
collected in one place" (Decisions, below).

The companion-held crate-root claims-file fix (Behaviour, above) adds its
own decisions, unconnected to any red set or tally above: no existing claim
is renamed by it, so it moves none of the counts the paragraphs above give;
its own red set is exactly the two new claims named in the table below.

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the fix for a companion-held crate-root slice's claims-file resolution lives | One new function, `policy::claims_file`, adapting `seat_claims`/`seat_code` — the rule that already exists — via a new accessor, `SliceCrates::claims_seat`, rather than a third reading of "does this slice have a companion" | Replicating the companion-aware join inside `check_red` itself; widening `layout::spec_file` to take the companion into account | A defect in a step definition lives in every copy of it — measured twice the week before this one, when the gate's package step and the catalog's own copy of the identical rule both carried the same bug and had to be fixed as two separate changes. A third copy of the claims-file rule would be the third instance. `layout::spec_file`'s own doc already declines this decision by name — "the phase policy's companion rule decides and not this module" — so widening it there would undo that division of labour to fix a caller that never asked it to. **Claims:** none of its own; this row is the shape the two new claims below are cited under. |
| The shape of the claims-file path `check_red` diffs and matches against | One workspace-relative path, computed once by `claims_file`; `spec_diff`/`added_since`/`red_set` diff it directly, with no `crate_root` parameter left to join it onto; `slice_claims` compares it by equality | Keep `layout::spec_file`'s crate-relative answer and fix only the join inside `spec_diff`, leaving `slice_claims`'s suffix match in place | Keeping the crate-relative form would leave two path conventions inside one small call chain for no reader's benefit, since nothing downstream of `claims_file` needs the crate-relative form again, and it would leave the suffix match standing as a second, independent way for the same class of bug to recur. **Claims:** none directly reworded; `TheRedSetIsTheClaimsAddedSinceTheBase` is unchanged (Behaviour, "The claim-by-claim calculus," above) since its sentence never mandated a `crate_root` parameter. |
| The suffix branch in `slice_claims` | Removed; an exact, workspace-relative equality match. A wrong path now answers an empty list, which `require_claims` already refuses by name — no second guard is added | Keep the suffix branch as a fallback for a caller that might still pass a crate-relative path; add a narrower guard beside `require_claims` for the crate-root case specifically | Either alternative leaves the exact shape that produced this defect standing for the next caller. `require_claims` already fails naming the file the moment the list is empty, which is what a wrong resolution now produces; a second guard would duplicate a check the fix already makes true. **Claims:** new, `ASlicesClaimsAreNeverAnotherCratesClaimsFile`, cited on `slice_claims`. |
| `SliceCrates::claims_seat`, versus a second inline test of `self.companion` | A new accessor beside `claims_crate`, citing the same claim, so `claims_file` asks the decision once through a name rather than matching `self.companion` itself | An inline `match &crates.companion { .. }` inside `claims_file` | The has-a-companion test is one decision, already made once for `claims_crate`; a second `match` over the same field inside `claims_file` would be a second implementation of it, and `claims_file` would then be doing a decision and a unit of work in the same function body, which the dispatch/work rule refuses. `TheCompanionSeatsClaimsFileIsItsModuleDirectorysSpec` already carries three implementers on the same principle (`seat_claims`, `seat_verdict`, `seat_workspace_paths`); this is the fourth instance of that pattern in this document, not a new one. **Claims:** none new; `claims_seat` is a second implementer of the existing `AProcMacroSlicesClaimsAreHeldByItsCompanion`, which has two existing validators, not one — `policy.rs:2208-2214`, testing `claims_crate` over `with_companion()` and an inline `SliceCrates { companion: None, .. }` (never `own_only()`, which no line of that test calls), and the end-to-end test at `mod.rs:2789-2807` (retargeted to `claims_file`, Behaviour above). `claims_seat` gains two assertions over the `policy.rs` one's own two arms — green work on a claim outside this change's own red set, not a red-set member. |
| Where the two new claims are cited | `ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec` on `claims_file` *and* `check_red`; `ASlicesClaimsAreNeverAnotherCratesClaimsFile` on `slice_claims` alone | The first on the helper alone; the second also on `check_red` or `all_slice_claims` | Check 12's plan for a mutated function is exactly the validators of the specs that function itself cites. cargo-mutants replaces a function's return value wholesale, never a call argument and never an individual match arm, so the mutant at stake for `check_red` is its own whole-body replacement, `Ok(())` — already caught end-to-end by the existing validator at `mod.rs:2930-2940`, but only for the claims `check_red` already cites, not for the new resolution claim unless `check_red` also carries its citation ("A narrow citation narrows the mutant plan"). `check_red` implements no matching rule of its own, so citing the second claim there, or on `all_slice_claims`, would widen check 14's naming and check 12's plan on a false basis; that claim is `slice_claims`'s alone. **Claims:** as chosen. |
| `gate_base`'s no-gate-commit short-circuit, and `layout::spec_file`'s crate-relative answer | Both examined, both untouched | Folding a companion adjustment into either | `gate_base` answering "every claim is red" when the history holds no gate commit is correct on a fresh slice regardless of this defect, and this change gives it no reason to change. `layout::spec_file`'s crate-relative answer is exactly what its own doc says it is — the caller's job to place — and this change is that placement finally happening, not a reason to move it. **Claims:** none; recorded so a later reader does not re-raise either. |
| Where `Step::LldChecks` joins the gate | First, before `Step::Check` — inside `gate()`'s own floor, not a separate pass the tool runs ahead of README §4.5: README §4.5 is revised to begin its list with the LLD checks, not diverged from (Ruling, "`Step::LldChecks` is inside the gate," above) | Appended after the floor, beside `Step::Extra`; placed beside the other document-ish step, `Step::SyncCheck`; left as a passage read as running "before" the gate rather than as its first step | Measured 2026-09-15: `cargo lid-rs lld-check --slice phase` runs in 0.09 s total, against a gate measured at 1087 s ("The gate runs detached," above), 854 of which is check 12 alone. A check that costs nothing must not wait behind the one that costs most — the floor already orders itself cheapest-and-most-specific first, and a stale document should fail in the gate's first second rather than after its 854th. **Claims:** renamed, `PhaseSevenRunsTheGateInOrderPackagingEveryPublisherAtOnceWhenAnyPublish` → `PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`, a new `#[deprecated]` alias added at the name just retired, alongside the 0.3.13 alias already there — both kept, reversed after review ("Both aliases are kept," above) — `#[lid(free)]` kept (`Step::LldChecks` joins the gate, above). |
| Whether `project.rs:128` and `:196` repoint under a phase's row or a hand commit | A hand commit, between this change's own Phase 2 and Phase 3 — the same slot `Project::setting_node` and `pub mod spec;` already use | Treating them as part of the `mod.rs` cascade, repointed at whichever phase's row already owns that file | `project.rs` sits outside `src/phase/`, the only directory this slice's phases may write beyond `src/lib.rs`, exactly as "The cascade plan, seat by seat" (above) already found for the previous rename's own two sites at the same two lines — a fact about the seat, not about which rename is current, so it holds again here unchanged. **Claims:** none; a citation-only edit outside any phase's row ("`project.rs:128` and `:196` are, again, in no phase's row at all," above). |
| Whether Phase 7 may run with no resolvable slice | No — `Step::LldChecks` needs one the same way `Step::Red` and `Step::ForcedEdits` already do, so a bare `phase-check 7` off no `lld/<slice>` branch and given no `--slice` now fails naming the convention before any step runs | `gate()` skipping `Step::LldChecks` when no slice resolves, running the rest of the floor silently | Skipping would reintroduce, as a silent pass, exactly the hole this change closes, and a `phase 7:` commit made from a branch outside the `lld/<slice>` convention is already outside the methodology. Verified rather than assumed: `slice_of_branch` (`mod.rs:1455-1457`) resolves this branch, `lld/phase--gate-runs-the-document-checks`, to `phase`, and `cargo lid-rs lld-check` with no `--slice` exits 0 here; `gate_job::start` (`gate_job.rs:407`) already takes `slice: &str`, not `Option`, so the detached path has always required one; `.github/workflows/gate.yml` runs the seven cargo steps, `sync --check`, `mutants` and `mdbook build book` directly and never `phase-check`, so CI is unaffected either way. **Claims:** none new; see the next two rows. |
| `TheMissingSliceFailureNamesTheConventionAndNoPhase`'s own completeness | Corrected in place: the sentence names `Step::LldChecks` at phase 1 and phase 7 too, alongside the two it already named | Leave it naming only `Step::ForcedEdits` and `Step::Red`; rename | `Step::LldChecks`'s arm has taken a slice this way since `Phase::One`'s own `Step::LldChecks` was written, so the sentence undercounted the message's users before this change touched anything; this change adds a second, new occasion rather than a new mechanism. Nothing about `NO_SLICE` or the arm returning it changes, which is the `PhaseTwoChecksTheClaimsBuild` precedent (Forced edits, above) for correcting in place: a text corrected to match behaviour the code already has is a documentation defect under tenet 1, not a rename, and Phase 5 rewrites the validator as green work outside the red set. **Claims:** `TheMissingSliceFailureNamesTheConventionAndNoPhase`, corrected in place, no rename. |
| Whether `AGateWithNothingToPackageNamesNoPackageStep` needs a rename too, since the concrete list its validator asserts changes | No — corrected in place: only the validator's `floor` literal gains `Step::LldChecks` at its head | Rename, since the list its test constructs by value is no longer accurate once `Step::LldChecks` joins | The claim's own SUBJECT — that no package step runs when nothing publishes — is untouched by where the LLD checks sit; only a validator's literal needs to keep up, which is the "Shared leaves on a Phase 8 edit" pattern (above) generalised: a validation whose claim did not change and whose behaviour moved under it is rewritten as green work at the phase the moved behaviour lands in (Phase 6, alongside `gate()`'s restored body), without re-entering the red set. **Claims:** `AGateWithNothingToPackageNamesNoPackageStep`, validator's literal corrected, no rename. |
| Whether `run_step`'s `Step::LldChecks` arm (`mod.rs:1324`) needs a claim of its own now that the gate reaches it | No; examined and left uncited | A new claim, symmetric to `TheForcedEditsStepTakesTheSliceAndCallsForcedEditsAccountFor`, naming the arm and the call it makes | That arm's body is not edited by any phase of this change, only reached from a new caller — `gate()` — and check 12's mutation step diffs against the last gate commit ("Check 12's base is the last gate," above), so no mutant of an unedited arm is even generated by this change's own gate run. Citing a claim there would ask Phase 3 to wipe a leaf this change gives no reason to touch, breaking `Phase::One`'s own already-green use of the same arm for no gain this change owns. **Claims:** none; recorded so a later reader does not propose one. |
| `lld_review/lld.md`'s Deferred item 3, which this change makes false | Corrected by a main-session hand commit on this branch, after this slice's own Phase 7 | Leaving it, since it is another slice's document; widening this slice's own policy to admit writing it | It is another slice's document — `admits_file` refuses a `phase` phase agent's write to it exactly as it refuses this slice's own `lld.md` to every phase (Hazards specific to this change's own phases, above) — so no phase of this change may correct it, and leaving it uncorrected would ship a stated limitation this change has already removed. Widening the policy to admit a foreign slice's document is the confused-deputy door this document already keeps shut (Forced edits, Deferred item 14, above), so a hand commit is the seat this workspace already uses for exactly this shape of obligation (the Shape-row correction, above, is the precedent). **Claims:** none; the obligation is recorded here, not discharged here. |
| `catalog/lld.md`'s shortened, now-stalest-yet reference to this claim | Corrected in the same main-session hand commit as `lld_review/lld.md`, after this slice's own Phase 7 | Leaving it, since the fragment was already inexact before this change and nothing `catalog`'s own gate reads depends on its exact text | The quoted fragment, `PhaseSevenRunsTheGateInOrder`, has never matched a real identifier in this crate, but this change makes it match less of the current name than it did before, and a name a reader cannot find by searching is the exact defect this document's own history keeps re-finding at cost. `catalog/lld.md` is `catalog`'s document, not `phase`'s, so `admits_file` refuses this slice's write to it the same as `lld_review/lld.md`'s — no phase of this change may correct it. **Claims:** none; the obligation is recorded here, not discharged here. |
| Whether the nothing-to-commit test still asks about Phase 7's editing set | No: `nothing_to_commit`'s Phase 7 arm asks nothing of the editing set that can refuse it, answering `Ok(())` unconditionally in the same place the test still runs for every other phase — ahead of `replaced_tip` and the undo; every other phase keeps today's test, today's wording, and today's place in the order (How the replacement is made, above, is corrected to say so) | Ask it of the *staged* set at Phase 7 instead of the editing set, so the bump's own two files satisfy it; run it once, after the poll settles, so a `Done(Ok(()))` with an empty editing set could still commit; treat an empty editing set as fine at every phase, not Phase 7 alone; leave it as today's design and accept the hand commit as Phase 7's own instance of Deferred item 4's workaround | Asking the staged set reopens exactly what "Staging" (above) closed: the staged set always carries the bump's two files once the bump has run, so the test would pass at Phase 7 for the same reason it must still fail at every other phase on a genuine no-op — the two questions ("did the agent write anything" and "does the tree hold what the hook itself wrote") collapsing back into one set, which is the conflation that decision exists to end. Running it after the poll fails for the same reason a reorder was rejected in "How the replacement is made": the test must still run before the undo for Phases Two through Five, since after the undo the editing set holds both rounds of a rework and a no-op rework would pass having already deleted the tip it meant to amend (above); moving it for Phase 7 alone would give the test two different places in the order depending on the phase asking, one more thing every future reader of `gate_commit` would have to hold in mind for no claim that needs it. Treating an empty editing set as fine everywhere is the wrong axis (question 3, the skill's LLD guideline): Phases Two through Five really do produce nothing when their editing set is empty, and the refusal is the correct diagnosis there; only Phase 7's deliverable is a verdict rather than an edit, and only Phase 7 gets the exemption. Deferring it the way Deferred item 4 defers Phase 4's own version of this refusal (above) was measured and rejected, with the measurement redone once a diff-scoped review found the first draft's own sentence impossible under today's test: a `Cargo.toml`/`Cargo.lock`-only commit is exactly what the current test refuses, so a genuine hook-made one cannot exist while it stands. Corrected, ninety-five `phase 7:` commits exist on this branch's history (the `Lid-Rs-Phase` trailer, above, discriminates a hook-made one from a hand-made one); only seventeen, 18%, are hook-made, against 93%/95%/93%/76% for Phases 2/3/4/5 over the same history, and every hook-made Phase 7 predates 0.3.6 — the last is `90a4cd6`, 0.3.5 — with all twelve releases since, 0.3.6 through 0.3.16, hand-made, each carrying the two root files alone. The hook does not produce a bump-only commit; it refuses one, which is the twelve hand commits' whole explanation, and an empty editing set is therefore Phase 7's ordinary case under this test, not its edge one — deferring it the way Deferred item 4 defers Phase 4's own version would mean hand-committing most of this slice's own gates, the exact cost the unattended hook exists to remove. The gate itself is what actually answers whether Phase 7 did its job: the subject's tag and its version are compared before the poll runs regardless of any edit, and every poll that starts or restarts a job spawns the whole README §4.5 plan as a real subprocess, keyed to the branch's own tip; only `Done(Ok(()))` reaches the commit and `Done(Err(...))` refuses exactly as before (Phase 7 asks nothing of the editing set, above). The editing-set test never verified any of that; it asked only whether the agent had *also* touched a file, which is a fact about a phase this branch's own history shows the test itself already prevents from ever landing, not a fact about whether the phase did its job. This section takes no side on why a Phase 7 stop's editing set is typically already empty by the time it runs — whether Phase 7's own agent implements the leaves within its turn ("The phase agents," above) or they arrive already committed — only that the stop's own instant is what this test judges, and judges wrongly. **Claims:** `NothingChangedInTheEditingSetIsARefusal` is renamed to `NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven` and narrowed to every phase but Seven, with `NothingChangedInTheEditingSetIsARefusal` kept beside it as a `#[deprecated]` alias and `#[lid(free)]` carried forward unchanged on the new name. `spec.rs:794-795` already holds `NothingToCommitIsARefusal` as a `#[deprecated]` alias of `NothingChangedInTheEditingSetIsARefusal` from a previous rename; this makes a second alias of the same name. **This row first ruled that Phase 2 chain them** — `NothingToCommitIsARefusal` left pointing at `NothingChangedInTheEditingSetIsARefusal`, which would itself point at the new name, so the type would resolve transitively through two hops with no edit to the older alias's own line — on the strength of a claim, folded in from "Also noted, non-blocking" (a Round 4 note), that `#[deprecated]` on a chain of aliases "compiles clean under `-D warnings`: rustc suppresses a `deprecated` lint fired from inside another deprecated item." **That claim is false, and the compiler is what caught it, not a second reading of this row's own reasoning.** The Phase 2 worker deriving this section's claims measured the chained form directly: `cargo clippy --all-targets -- -D warnings` exits 101 against it, six deprecation errors, five the ordinary rename work list Phases 3 and 5 repoint (`mod.rs:628` twice, `mod.rs:3099`, `integrity.rs:68`, `integrity.rs:195`) and the sixth naming the chain itself — `error: use of deprecated type alias phase::spec::NothingChangedInTheEditingSetIsARefusal: replaced by NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven` at `spec.rs:837:38`. The suppression this row's first ruling relied on reaches a deprecated item's own *definition* — why `NothingChangedInTheEditingSetIsARefusal`'s own new alias line compiles clean even though this same change deprecates the struct it used to be — but not a type alias's *right-hand side*: `NothingToCommitIsARefusal`'s definition names `NothingChangedInTheEditingSetIsARefusal`, and citing a deprecated alias from there is exactly what fires. No later phase can clear it: every citation Phases 3 and 5 repoint moves away from `NothingChangedInTheEditingSetIsARefusal` itself, but the chain's own alias line still cites it, so the error survives to the gate. **Corrected ruling: repoint, do not chain.** `NothingToCommitIsARefusal` is edited to point directly at `NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven`, the same target `NothingChangedInTheEditingSetIsARefusal`'s own new alias line takes; both remain `#[deprecated]` aliases of the one live struct, and neither references a deprecated item, so the lint does not fire. Nothing is deleted — "Both aliases are kept" (above) is unaffected, since repointing changes where each alias points, not whether it exists — and Deferred item 19 (above) still names the accretion this row's own new alias adds, with the general fix left to `cascade-seat` as before; what it no longer licenses is a chain that does not compile. Rejected, with the measured reason: chaining them, this row's own first ruling, fails `-D warnings` at `spec.rs:837`, exit 101, measured, and no later phase can clear it; `#[allow(deprecated)]` on the alias, forbidden outright by this workspace's Never list, since the firing lint is the system working; deleting the middle alias, which contradicts "Both aliases are kept" (above); and pulling `cascade-seat`'s alias deletion forward, which is larger scope than this change needs and unnecessary once repointing clears the lint. One new claim, `APhaseSevenStopAsksNothingOfTheEditingSet`, has a Phase 7 stop proceed to `replaced_tip` and the poll whatever the editing set holds. Both are cited by a new leaf factored out of `gate_commit`'s own body, `nothing_to_commit(phase, edited)` (Shape, above), not by `gate_commit` itself — the same factoring `subject_version_matches` and `detached_gate` already have; `changed_within` (`integrity.rs`), which computes `edited`, keeps its existing citation of the renamed claim, unchanged in that citation, since what it computes is phase-blind and still exactly what the narrowed refusal reads — but gains a second citation, `spec::TheStopStagesExactlyTheStagedSet`, so a claim now entirely inside this change's red set is not `changed_within`'s only anchor: `after_undo` calls it on every phase's commit path, including phases untouched by this change, and a leaf whose every citation is red-set is exactly what Phase 3 wipes on a shared-leaf edit (Shared leaves on a Phase 8 edit, above) — a wipe this leaf must not suffer, since nothing here gives it a new body to wipe *to*. The second citation is not invented for this purpose alone: `changed_within` already computes the staged set that claim already governs (`mod.rs:768`, `after_undo`), so citing it here only makes explicit an anchor the function's own existing behaviour already earns. The two claims are complementary halves of one match, not independent facts: a body that simply deleted the test at every phase — never refusing, whatever the phase — would satisfy `APhaseSevenStopAsksNothingOfTheEditingSet` alone and falsify only the renamed claim, so each needs its own validator or a mutant collapsing the match to one arm survives unnoticed. Both are red-set members by this document's own added-`struct`-line rule, and neither goes red through `check_red`: both arms of `nothing_to_commit` are written real and correct from Phase 3 (How `nothing_to_commit`'s two arms are skeletoned, above, gives the reasoning in full — a "Phase 8 edit that subtracts," Deferred item 7), so Phase 5 for this pair is committed by hand, with that reasoning in its body, rather than forced through an automated check that would correctly refuse it. The renamed claim's own `mod.rs` scenario gains a replaceable tip to witness a different, unrelated ordering fact (How the replacement is made, above), not to redden itself. The new claim's validator is the `integrity.rs` scenario that used to carry the renamed claim's Phase 7 case, **repointed** — not authored as a second, separate one — to drive a Phase 7 stop through `gate_job::poll`'s existing stubbed-record seam (Deferred item 9, "Closed for Phase 7": a fixture writes the `Done`/`Running` record a Phase 7 stop's own key will compute, driving the stop past a real gate with no subprocess run at all) with an *empty* editing set, asserting the stop proceeds rather than refuses (This reorders two validations that are green today, above, gives the repoint in full); it too is green on arrival, since `Ok(())` unconditionally is this arm's real and only answer, and is hand-committed alongside the renamed claim's for the same reason. |
| Whether exempting Phase 7 reopens the rework hazard the undo-before-the-test ordering exists to close | Yes, as first drafted and as this branch's own diff-scoped review found: a zero-edit Phase 7 rework computes the *identical* `gate_job::JobKey` its replaced attempt used, because `undo_tip` puts `HEAD` back at exactly the commit that attempt's own key already named — not a new one — and the base, slice and fingerprint are unchanged when nothing was edited, which "Phase 7 asks nothing of the editing set" (above) is explicit is the ordinary case rather than a rare one. Closed by consuming the settled result the poll actually read — the key `detached_gate` computed once, right after the undo, before `commit_now` ever moves `HEAD` again — once the commit it decided has actually landed: `gate_commit` calls `gate_job::consume(project, &key)` with that exact value only after `commit_now` has already returned success, so a later stop computing the identical key finds nothing written and `restart_or_running`'s existing dead-pid path starts a fresh job under it, running the whole plan again from nothing | The reviewed-and-refuted first draft: arguing the undo's own `HEAD` change supplies a fresh key on its own, which "A reworked gate is a whole gate" and "The fingerprint, decided now" (both above) already state is false in the general case and this row's own first draft missed in the Phase 7 case specifically; a Phase-7-specific guard refusing a rework whose *unconsumed* key nonetheless resolves to an already-finished result — superseded by consuming the result instead, which removes the condition the guard would have tested for rather than adding a second test of it; requiring at least one of the bump's own files to differ from the replaced attempt's, checked against the staged set once the bump has run — answers a question nobody asked, since the bump writes both files identically on every attempt, rework or not, and would refuse every Phase 7 stop uniformly rather than the vacuous ones alone; folding `replaced_tip`'s own answer into the key so a rework's key differs from its replaced attempt's on that field alone — examined and rejected, below; deleting the result *before* `commit_now` runs, inside the poll's own settling, rather than after — a PO ruling's own correction, for the reason this row's Rationale gives; **a second draft this row itself made and a second diff-scoped review refuted**: recomputing the key *after* `commit_now` succeeds, inside a helper the earlier draft of this row named `consume_after_commit`. That is wrong on its own terms, not merely late: `JobKey.head` is the branch tip's hash, `commit_now` moves the branch tip to the new `phase 7:` commit, and a key recomputed after that call names a `HEAD` the poll never settled under, so `gate_job::consume` — removing a file that is not there, which is an `Err` — has that `Err` discarded by the one caller just as silently, so the recomputed key still deletes nothing, on *every* Phase 7 commit rather than only after a crash, while the actual settled result sat untouched at its own key forever. Closed by never recomputing the key at all: `detached_gate` computes it once, before polling, and carries it out through `DetachedCheck::Settled(key)` (Shape, above) for `gate_commit` to spend after the commit lands — one computation, not two taken at two different moments | The hazard is real and is exactly what the diff-scoped review named: `settle` reads a written `Done(Ok(()))` before it ever asks whether the recording pid is alive (`SettleReadsTheWrittenResultBeforeItAsksWhetherThePidIsAlive`, already gated), so an identical key recomputed by a rework that changed nothing would read the *replaced* attempt's own verdict back and commit a fresh subject over a gate that never ran again — the hazard the undo-before-the-test ordering exists to close, reopened exactly where this section removes the test that used to force the key to differ. Consuming the result closes it without touching the key's own computation at all: the key's job stays what it has always been, "the tree the phase itself is allowed to have changed" (The key is honest about what it does not cover, above), and a rework needing a fresh gate run is answered by there being no cached verdict left to find, not by inventing a reason the key must differ. Folding `replaced_tip`'s answer into the key was examined and rejected because it is not stable across the polls of one rework: the first poll of a rework computes a key with `replaced = Some(the tip)`, since the tip is still standing when that poll asks; every later poll of the *same* rework — a worker resumed to check on a still-running job — computes the key *after* `undo_tip` has already removed that tip, so `replaced_tip` now answers `None` and the key drops the very term meant to distinguish it, silently reconverging on the original attempt's key mid-flight and reading its stale result instead of the rework's own live job. Consuming has no such instability: once the result is gone it stays gone regardless of how many polls follow, and the key it was filed under never has to know a rework is in progress to be told apart from one. Deleting before `commit_now` runs was rejected for the cost it reopens: everything between a settled poll and `commit_now`'s own success can still fail for an unrelated reason, and deleting the result before any of that runs would force a fresh 1087-second gate run (measured above) on every such failure, not only on a genuine rework, against the same 600-second watchdog ("The gate runs detached," above) this design otherwise avoids paying twice. Recomputing the key after the commit was rejected for the reason the Alternatives cell gives in full: it silently answers a different key than the one that needs spending, so the fix it was meant to be does not fix anything — verified against `gate_job.rs`'s own `key()`, whose `head` field is `tip(project)?.hash` at the moment it is called, unconditionally the *current* tip. **Claims:** one new claim, `ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded`, has `gate_commit` delete a settled `Done(Ok(()))`'s own result file, at the key `detached_gate` computed before the undo's `HEAD` was moved again, once the commit that spends it has already succeeded, cited by `gate_job::consume` and by `gate_commit` itself — not by `settled_pass`, which this change leaves untouched (How `gate_job::consume` is skeletoned, above, gives its Phase 3 answer); the deletion's own failure is prose, not a claim — discarded rather than refused, and reported nowhere this design has a channel for, since `commit_phase` has already mapped the stop's outcome to `HookVerdict::Allow` by the time it runs (Nor does this reopen the rework hazard, above). This is a narrower discipline than a restore that itself fails ("What a refused stop does with the attempt it undid," above) gets, precisely because there is no refusal left to fail *into*: the commit already stands. |
| Whether `gate_job::consume` swallows its own removal failure or returns it | Returns it. The leaf attempts the removal once and hands the outcome back; the single discard is `gate_commit`'s existing `let _spent = gate_job::consume(project, &key);`, where the reason to discard lives — the commit it is cleaning up after already stands in `git log`, and `commit_phase` has already mapped the stop to `HookVerdict::Allow`, so there is no channel left to report it over | `let _ = std::fs::remove_file(result_path(project, key)?); Ok(())` — discarding inside the leaf, which is what the Shape row's own opening clause said before this correction. Rejected: it puts two discards in the design where the document describes one, and it makes the caller's documented fold vacuous — `let _spent` would then be discarding a value that can never be an `Err` | The document was split four sites to two, not the reverse: `gate_commit`'s own Shape row calling the removal the only fallible operation left to run after `commit_now` succeeds and saying `gate_commit` discards its `Err` rather than surfacing it through any channel this design has; `consume`'s own Shape row closing that a failure to remove the file is discarded by `gate_commit`, not refused; the prose on what the ordering still cannot close, naming the same discard over the same crash window; and this table's own row above, saying the deletion's own failure is prose, not a claim — discarded rather than refused. The majority also carries the design's reasoning, not only its description — why there is no channel left to refuse over once the commit already stands — so correcting the two minority sites was the smaller and more coherent repair than rewriting the four. The dispatch/work concern the opening clause invoked is about *branching*, not fallibility, and propagation introduces no branch — the body is still one unconditional attempt — so honouring the rule never required the leaf to lie about its own outcome. The one behavioural consequence is inert: removing a file that is not there is now an `Err` rather than `Ok(())`, and `gate_commit` — the only call site in the tree, verified by grep — discards it exactly as it always described discarding it, so nothing a validation can observe changes |
| The red set for the nothing-to-commit fix, collected in one place | Three claims: `NothingChangedInTheEditingSetIsARefusal`, renamed to `NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven` and narrowed to every phase but Seven; `APhaseSevenStopAsksNothingOfTheEditingSet`, new; `ASettledResultIsDeletedOnlyAfterTheCommitItPassedHasLanded`, new | Leaving the count implicit across the two rows above, for Phase 2 to reconstruct by reading them both closely | `check_red` reddens every claim added since the last gate commit, renamed ones included, so a reader deriving this change's actual Phase 2 claims needs the three named here and no more: no leaf of this change adds a fourth `struct` line anywhere, and `settled_pass`, `changed_within`, `detached_gate`, `settled_or_pending`, `poll_refusal`, `gate_job::poll`, and the two pre-existing validators this change repoints or gives a replaceable tip (`nothing_changed_in_the_editing_set_is_a_refusal`, `nothing_changed_in_the_editing_set_is_a_refusal_read_from_the_changes_within_it` → `a_phase_seven_stop_asks_nothing_of_the_editing_set`) are all green work — signature changes and repoints on claims the rows above already name or on claims outside this change entirely, never a fourth `struct` line. This is a small, deliberately un-thrilling row next to "The red set for this change" (above, twenty claims) and "This widening's own red set" (Forced edits, above, four claims): those two rows exist because a reader could otherwise undercount by a wide margin; this one exists so a reader does not go looking for a fourth claim that the two rows above's own **Claims:** notes already exhaust. |
| Whether `gate_job::status` should also take a precomputed key, for symmetry with `poll` | No — examined and left computing its own, exactly as it does today | Narrow it the same way, so the two read paths agree | `poll`'s own caller, `detached_gate`, already holds a key it computed moments earlier for the same stop; `status`'s own caller, `cargo lid-rs gate-status`, holds no such thing — it is a cold, standalone CLI invocation with no stop, no undo, and no `gate_commit` in progress to have computed one. Narrowing `status` to match would ask every future caller to compute a key by hand before asking a read-only question, for a symmetry that costs a duplicate `gate_job::key` call at the one call site that actually has the machinery to avoid it and nothing at the one that does not. The asymmetry is examined and accepted, not an oversight this row failed to close. **Claims:** none; recorded so a later reader does not propose narrowing `status` to match `poll` without rereading this. |
| Why `gate_job::poll`, `detached_gate`, `settled_or_pending` and `poll_refusal`'s Shape rows still show today's signature, not the narrowed one this section describes | **Superseded** (this section's Phase 3 landed at `2236a7e`; a hand commit has since updated all four rows' first cells to the narrowed signatures, following the convention this row records) — while it applied: left as today's, each row's own first cell stating the signature `mod.rs`/`gate_job.rs` actually declared then, with the narrowing this section chose stated in the row's own text rather than its checked fragment | Write each row with the narrowed signature directly, matching the shape the other three sections of this narrowing already assume | `ShapeAgrees` is not a record of intent; it parses the *current* source and compares it against a row's own signature fragment, and it runs under `Step::LldChecks`, which `plan` gives to `Phase::One` alone (`TheMissingSliceFailureNamesTheConventionAndNoPhase`, above) — this document's own Phase 1 commit, not some later one. Writing the narrowed signature at Phase 1 would have made `lld-check --slice phase` fail on exactly these four rows the first time it was run against this section, each reporting the row's fragment against the unchanged source it did not yet match; `gate_base`'s row (above) already carried the precedent for the alternative — a Shape row states what source currently declares, and is corrected by a hand commit once the phase that actually narrows the signature lands, not by the LLD amendment that first proposes it. `nothing_to_commit`, `gate_job::consume` and `DetachedCheck`'s own rows (**New**, above) were not affected by this, since `ShapeAgrees` had no existing declaration to compare a **New** row against and raised nothing for a name source did not yet have. **Claims:** none; this row governs how the four rows above are written, not what they claim. |
| What `PhasesWithoutACommitHaveNoCheck` should say, now that "no commit of its own" is the corrected premise (Deferred item 23, below) | Corrected in place, keeping the name: reworded to "When `phase-check` is given a phase with no check of its own — 0, 6, or any number above 7 — it shall fail naming the phases that have one" | Renamed to `PhasesWithoutACheckOfTheirOwnAreRefused`, with the old name kept beside it as a `#[deprecated]` alias — this amendment's own first draft, refuted by the Rationale cell | Decisions: "The companion seat's claims file" (above) already ruled this exact shape once and gives the mechanical reason directly: "correct `PhaseTwoMayWriteOnlyTheCompanionsSpecFiles` in place … a renamed claim would enter the red set with a validator that is green on arrival, which the red check refuses and no phase could then make red. A claim whose text is corrected to match behaviour another claim already gates is a documentation defect (tenet 1) and keeps its name." Both grounds hold here without adjustment. This claim's own `#[validates]` test (`mod.rs:2103`) already drives `phase-check 6` and asserts the true, corrected behaviour — the check's failure, not its old cause — so a renamed claim would enter the red set with that same validator green on arrival, exactly the case that row calls disqualifying; and the claim's own behaviour is not moving at all, `phase-check 6` failed before this correction and fails after it for the same reason, under a name whose text is merely brought into agreement with what it already gates, which is the documentation-defect shape that row's own last sentence names. This amendment's first draft proposed the rename anyway and predicted its own Phase 5 could not redden it, conceding the green-on-arrival outcome without reading that outcome as disqualifying (Deferred item 23, below, records the correction and the now-moot prediction in full); rereading that row is what refuted it, not new evidence. `#[lid(free)]` is kept on the corrected claim, unchanged: an in-place correction touches neither the mark nor check 14, since check 14 is not engaged by a claim that adds no `struct` line. **Claims:** none — a documentation defect corrected in place adds no `struct` line for `check_red`'s `added_structs` to find, the same shape "Whether adding `Step::ForcedEdits` to Phase 2's plan falsifies an existing claim" (above) already establishes for an identical correction. `spec.rs:9-10`'s doc comment is corrected at Phase 2, in place; no other phase of this change has claims work to do. |
| The keyless bound's primitive (Bounding the synchronous channels, above) | Generalize `gate_job::last_bytes` to take its own byte count (`last_bytes(text, n)`) and add a symmetric `first_bytes(text, n)`, both spending shares of the existing `TAIL_BYTES` rather than a new constant; `gate_job::bounded_text(text) -> String` composes them, keyless | A second, independent size constant for these two channels alone; a new module or type wrapping the same idea; duplicating `last_bytes`'s char-boundary logic inline at each of the two new call sites rather than sharing it | Constrained-first: `TAIL_BYTES` is already "comfortably larger than any single clippy diagnostic block… and orders of magnitude smaller than" the incident that justified it (`bounded_output`'s own Shape row, above); a second constant sized for a different pair of channels would need its own justification for the same magnitude nobody has reason to pick differently. `last_bytes` already does the one piece of work — cut to a character boundary — that both the keyed and the keyless bound need; widening its signature is smaller than writing that logic twice, and duplicating it inline would be a second implementation of a shared idea, the same shape the companion-seat row (above) already argues against for a different pair of callers. **Claims:** the primitive itself (`bounded_text` existing, and `first_bytes`/the widened `last_bytes` carrying no claim of their own) is not where this document's claim count lives — "The red set for the synchronous-channels bound" (below) states the exact count once, rather than this row and the next each stating a different one. |
| Head and tail, or tail alone, for the keyless bound | Both ends: `HEAD_BYTES` (`TAIL_BYTES / 4`) from the front through `first_bytes`, `TAIL_BYTES - HEAD_BYTES` from the back through the widened `last_bytes`, with an elision marker naming the cut byte count between them | Tail alone, matching `bounded_output`'s own shape exactly; head alone; an even split | `bounded_output`'s tail-only shape is right for what it bounds — every marker `check_of_output` looks for is written where a failing tool reports its own verdict, the last thing it writes — but a compile break's actionable line is its *first* error, and the tail there carries only the count and the "could not compile" summary; a tail-only bound for these two channels would keep the least useful half. Head alone would lose the verdict a clippy or test failure's own tail still carries. An even split spends more of the budget on the tail's own short summary line than it needs. The marker names a count rather than a path because neither channel has a `JobKey` to write a fuller capture under (below); an elided gap with nothing naming it would be indistinguishable from a complete answer that happened to end there. **Claims:** two, named in "The red set for the synchronous-channels bound" (below) — one per arm of `bounded_text`'s own dispatch, so a mutant collapsing either arm into the other is caught by a validator of the arm it was not; neither claim states the char-boundary rule itself (Bounding the synchronous channels, above, gives the reason and the fixture Phase 5 needs to make it count). |
| `first_bytes`'s own cut direction, and whether the combined budget bounds `bounded_text`'s output or only its kept text | `first_bytes` cuts *back* from `n` to the nearest character boundary at or before it, the mirror of `last_bytes`'s own direction (shrinking either way, never growing past `n`); the budget bounds kept text only — the elision marker sits on top of it, so a truncating call's own output can run a few dozen bytes past `TAIL_BYTES`, and for an input just over the threshold, past the input's own length | A forward scan past `n` in `first_bytes`, mirroring `last_bytes`'s own forward scan literally rather than mirroring the guarantee it gives; reserving a fixed slice of the budget for the marker so total output never exceeds `TAIL_BYTES` | A forward scan past `n` would find a boundary *after* `n` and keep more than `n` bytes, growing what it keeps instead of shrinking it — the opposite of the one guarantee `last_bytes` exists to give, caught by a diff-scoped review rather than specified in this document's own first draft. Reserving budget for the marker was considered and rejected: the marker's own length varies with the digit count of the elided byte total, which is not known until after the two ends are already cut, so reserving for it would need either a fixed over-estimate (wasting budget on every call) or a second pass once the true count is known (rebuilding the cut). `bounded_output` already accepts the same looseness unconditionally — its own footer, `WHOLE_CAPTURE_AT` plus a path, grows every output past its own tail's bound on every call, not only near a threshold — so `bounded_text` bounding kept text rather than total output is not a new standard this document invents, only a narrower version of one it already keeps. **Claims:** none beyond the two named in "The red set for the synchronous-channels bound" (below), which already cover both of `bounded_text`'s arms; this row settles how those arms are specified, not a third behaviour. |
| Where the two channels' captures are bound | At each call site: `checked`'s own failure is composed by a new leaf, `synchronous_refusal(project, phase, crates, text: &str) -> String`, which bounds `text` through `gate_job::bounded_text` before calling `refusal_for` — the same shape `poll_refusal` already uses with `gate_job::bounded_output` — and `checked` itself calls `synchronous_refusal` in place of `refusal_for` at its own last line; `clippy_verdict` bounds its own returned diagnostics the same way, never reaching `refusal_for` at all | Bounding once, inside `refusal_for` itself, so every caller is covered without each deciding its own bound | `refusal_for`'s own gated claim, `ARefusalCarriesTheOutputTheRuleAndThePermittedMoves` ("the refusal's reason shall be, in order, the failing step's output…"), already names what `refusal_for` does with the `output` it is handed; changing that body to bound `output` itself would change what "the failing step's output" means for every existing caller at once, `poll_refusal` included, which is a rewording of an already-gated claim, not a documentation fix in place (the companion-seat precedent, above, is the test this document uses to tell the two apart, and moving the bound inside `refusal_for` fails it). Bounding at the call site touches no existing claim: `refusal_for`'s own body is exactly what it was before this section, for every caller old and new. The two budgets stacking was also examined and found nearly harmless, not the reason this row decides the way it does (the row below); `clippy_verdict` never calling `refusal_for` at all is this decision's own independent second leg regardless of that arithmetic. A new leaf rather than an inline bound at `checked`'s own last line, because `checked` itself takes no text parameter — it spawns the subprocess and builds the capture internally — so a Phase 5 fixture has no seam to drive the bound through without one; `synchronous_refusal` is that seam, mirroring `poll_refusal`'s own existing shape (both above). **Claims:** one, named in "The red set for the synchronous-channels bound" (below), on `synchronous_refusal`; `clippy_verdict`'s own claim is the fourth named there, not a second instance of this one. |
| Whether `bounded_output`'s own output survives a second, generic bound applied on top of it (examined only because the row above considered, and rejected, moving the bound inside `refusal_for` — not because the stacked bound is built) | It does, with margin: `bounded_output`'s own worst case — a short step header, its 8 KiB tail, and a closing line naming `result_path`'s path — runs to roughly 8.4 KB, and its closing line sits at the very *end* of that string, well inside the last 6 KiB (`TAIL_BYTES - HEAD_BYTES`) a second, generic bound would keep; stacking would elide on the order of 150-200 bytes from the *middle* of `bounded_output`'s own kept tail, never the header and never the closing line | Assuming the second bound clips the closing line because the two budgets are close in size, without locating where in the string the closing line actually sits — this row's own first draft, corrected here rather than carried forward; sizing `bounded_text`'s own budget larger than `TAIL_BYTES` so a second application would be a guaranteed no-op | Checked against `bounded_output`'s own composition (`gate_job.rs:738-741`) directly: the closing line is appended *after* the kept tail, not embedded within it, so a second bound applied to the whole already-bounded string keeps its own last `TAIL_BYTES - HEAD_BYTES` bytes, which is the closing line plus several kilobytes of `bounded_output`'s own tail ahead of it — the closing line is never at risk regardless of exactly how large the header or the path happens to be. This row's own first draft reasoned from the two totals' relative size alone and concluded the opposite; comparing the two *totals* is the wrong question when one of them is stacked on the end of the other, not the middle, of the first — the right question, asked here, is where inside the larger string the fact that matters sits. Sizing `bounded_text`'s budget purely to guarantee a no-op was rejected on the same grounds "Where the two channels' captures are bound" (above) already gives for not stacking at all: nothing needs the guarantee once bounding happens at the call site instead. **Claims:** none; this row is arithmetic supporting the row above's decision, corrected, not a decision of its own. |
| Whether the two channels need a spill file for what `bounded_text` elides | Not now: elided bytes are simply gone, with the marker's own byte count the only trace of them | Give `checked` and `clippy_output` a `JobKey`-shaped identity and a spill file of their own, mirroring `result_path` | A `JobKey` names a checkout, a tip, a base, a slice and a fingerprint because a detached child outlives the call that started it and a later poll must find it again; `checked` and `clippy_output` start, run, and answer inside the one call that asked them, with nothing left running once `bounded_text` returns for a key to address, so building one would invent a persistence layer for a call that writes nothing to disk today. Decided on the size evidence alone, asymmetric as it is (Bounding the synchronous channels, above): the per-edit channel's own demonstrated case, 12,606 bytes, is two orders of magnitude below the 1.3 MB capture that is this shape's only actual incident; the per-stop channel has no demonstrated case at all, only an older, unreproduced 29 KB figure from a different, 47-call-site break (Deferred item 22, above), carried as what it is rather than as fresh evidence. Not decided on a rerun argument: `bounded_text` is a pure function, so a rerun of an unchanged input elides the same bytes again, not a new sample of them, and `clippy_output` and `checked` do not even share a trigger — one runs from a post-edit hook, the other from a stop, so at most one fires per turn. **Claims:** none; the question is left for Deferred item 25 (below), with a reopening condition this construction can actually tell apart from an agent merely stuck. |
| The red set for the synchronous-channels bound, collected in one place | Four claims, no more: `TextOverTheBudgetKeepsItsFirstBytesItsLastBytesAndAnElidedByteCount` and `TextAtOrUnderTheBudgetPassesThroughBoundedTextUnchanged`, `bounded_text`'s two dispatch arms; `ASynchronousChecksFailureReachesRefusalForThroughTheKeylessBound`, on the new `synchronous_refusal`; `ClippyVerdictsFailureIsBoundedTheSameWayOnEveryEdit`, on `clippy_verdict` | Leaving the count implicit across the rows above, for Phase 2 to reconstruct by reading them all closely | `check_red` reddens every claim added since the last gate commit, so a reader deriving this change's actual Phase 2 claims needs the exact number, not one reconstructed from rows that disagreed with each other: an earlier draft of "The keyless bound's primitive" (above) said one new claim gave `bounded_text` "its combined-budget, no-op-when-it-fits shape," while "Head and tail, or tail alone" (above) said two, one per arm — the same function counted two different ways two rows apart, which `check_red` cannot resolve any better than a reader can. Both rows are corrected here to point at this one instead of stating a count of their own, the way "The red set for this change" and "This widening's own red set" already do for two earlier changes to this document (above). `first_bytes` and the widened `last_bytes` carry no claim of their own, the same reason `last_bytes`'s own fixed-`TAIL_BYTES` form carries none today; `checked` itself is unchanged in its own claims — only its last line's callee changes, from `refusal_for` to `synchronous_refusal`, which carries the new claim instead. |
| The `last_bytes` Shape row's own hand-commit obligation | Recorded here, in Decisions, not only in the row's own prose | Leaving it only where "Why `gate_job::poll`… Shape rows still show today's signature" (above) states the general rule, trusting a future reader to notice this row is another instance of it | That row's own precedent is real and is what this row follows, but the row it corrected is marked **Superseded** — its own obligation already discharged, by the hand commit it names having landed — while `last_bytes`'s row (Shape, above) is *not yet* superseded and carries a live obligation forward. `ShapeAgrees` runs only under `Step::LldChecks`, which `plan` gives to `Phase::One` alone (`TheMissingSliceFailureNamesTheConventionAndNoPhase`, above), so Phase 3 narrowing `last_bytes`'s real signature will not fail any check of its own; the mismatch this leaves behind is caught only by the *next* Phase 1 amendment to this document, whose own `lld-check` run would report it as if it were that amendment's own defect rather than this one's unfinished business. This document already tracks exactly this shape of obligation in Decisions rather than leaving it to a Shape row's own prose alone — "`lld_review/lld.md`'s Deferred item 3, which this change makes false" and "`catalog/lld.md`'s shortened, now-stalest-yet reference to this claim" (both above) are the precedent for recording a hand-commit obligation here so a later reader checking this table finds it, rather than only a reader who happens to reread the Shape row's own text. **Claims:** none; the correction is prose, run once Phase 3 lands `last_bytes`'s widened signature, the same non-claim shape the precedent row above already is. |
| Whether to cap `bounded_output`'s own unbounded-by-construction header, now that this change touches `last_bytes` beside it | No — deferred (Deferred item 26, below) | Bound `boundary` itself inside `bounded_output`, capping the header the same way `bounded_text`'s own head is capped | `bounded_output` sits outside this change's own row: no phase of this change edits it beyond widening the shared `last_bytes` signature it already calls, and capping `boundary` would be an edit to a mechanism a previous, already-gated change shipped — the same reason Deferred item 11 narrows a different aspect of `bounded_output` without fixing it there either. The exposure is real in principle (`output.find(FAILURE_MARKER)` caps nothing) but theoretical in practice today: `execute_with`'s own fixed format string, `"{step:?} failed: {e}"`, is what keeps the marker a couple of dozen bytes in, not any bound `bounded_output` itself enforces, and nothing in that format string can make the marker appear late. **Claims:** none; recorded rather than fixed, on the same "not a crisis" terms as the rest of this section. |
| Where the trace regen runs | **Reversed.** As `Step::Regen` in the Phase 7 floor, placed immediately before `Step::LibTests` | *First taken, then rejected*: inside `gate_job::start`, as a second move immediately after `bump_workspace_version` and before the child is spawned — not a gate `Step`, and not a move of `gate_commit` ahead of `detached_gate`; also considered and rejected there: a move of `gate_commit`, run on every Phase 7 stop rather than only the one that starts a job; widening a phase's own row to admit `docs/intent/trace.md` (`lid-rs/src/trace/lld.md`'s own Open Question 1, first reading) | Phase 7's own gate refused the first reading: 574 passed, 4 failed, two of them a design finding rather than an ordinary cascade — `a_started_or_running_poll_ends_the_stop_pending_with_the_tip_put_back` and `a_phase_seven_stop_acts_on_the_polls_answer_while_every_other_phase_checks_inline` both drive a Phase 7 stop over a fixture whose library deliberately does not compile, and with the regen inside `start` it fails there, before any job is ever spawned, so the stop is *refused* where each claim says it should end *pending* — `APhaseSevenStopActsOnThePollsAnswerWhileEveryOtherPhaseChecksInline`'s own contract is that a Phase 7 stop acts on the poll's answer, and a synchronous regen in `start` lets a stop be refused with no poll having happened at all. Four reasons overturn the first reading, the first decisive: (1) it duplicates the child's own build — the detached child already runs `Step::LibTests`'s `cargo test --lib` build, so as a plan step the regen shares that build, where inside `start` it is a second full build blocking the stop, walking back the standing product-owner ruling that keeps the gate's cost off the hook, made because the 600-second subagent watchdog was killing Phase 7 stops ("The gate runs detached," above); (2) the stop's contract — a synchronous regen inside `start` lets a Phase 7 stop be refused with no poll ever asked, exactly what the two failing tests caught; (3) `args_of` already has the shape — `Step::LibTests => ["test", "--lib", "--locked"]` (`mod.rs:1491`) is `Step::Regen`'s own list with `"--", "--ignored", "regen"` appended; (4) it closes Deferred 31 rather than deepening it — `EveryCargoStepIsLocked`, asserted of `args_of`, now covers the invocation, so the `--locked`-is-special ruling below (Decisions: "The regen's invocation carries `--locked`") stops being special. The cost accepted in exchange is stated plainly rather than buried: a by-hand `cargo lid-rs phase-check 7` now writes a generated file into the operator's tree, so the gate is no longer purely a check — the first reading's own objection, now overruled as the weaker constraint: the trace document is tool output whose whole purpose is to be regenerated, and README's own analogy for check 26 is `cargo fmt --check` against `cargo fmt`. The three exhaustive matches (`run_step`, `args_of`, `job_step`) the first reading counted as a cascade cost are a benefit under the reversal, since they make the step impossible to forget. **Claims:** `AJobRunsTheTraceRegenAfterTheBumpAndBeforeTheChild` is false under the reversal and is retired — its sentence named an ordering inside `start` that no longer exists — replaced by a new claim on the gate plan's own order, `TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor` (proposed; belongs to `plan`/`gate`, not to `start`), naming `Step::Regen`'s position in the floor the way `PhaseTwosPlanIsTheCheckThenTheForcedEditsStep` names Phase 2's own step order; `EveryCargoStepIsLocked` is unchanged in text but now covers the regen's own invocation, since it reaches `cargo` only through `args_of`, closing Deferred 31 (below). |
| Whether the regen fits inside `gate_extra` | No — `gate_extra` is not touched | Add the regen invocation as a `gate_extra` entry in the root manifest, following `Step::Mutants` | `gate_extra`'s position is itself a claim — `TheExtraStepsFollowTheMutationStepInTheOrderConfigured` (`phase/spec.rs:212-219`) — and it runs after `Step::Mutants`, near the end of the plan; the regen must precede `Step::LibTests`, which sits near the front of the floor in `gate` (`mod.rs:1385-1391`), well ahead of `Step::Mutants`. A `gate_extra` entry cannot be reordered ahead of the floor without breaking the claim that names its place, and reordering that claim would change every workspace's own configured steps for the sake of this one's regen. |
| The new leaf's shape, and why `hook_written_paths` is not widened | A new leaf, `policy::regenerated_document_paths(project, phase) -> Result<Vec<PathBuf>, String>`, chained into `staged_paths` beside `hook_written_paths` | Give `hook_written_paths(phase)` an extra `Vec<PathBuf>` answering every library member's document directly, folding the two into one function | `hook_written_paths`'s claim, `TheBumpsRootFilesJoinTheStagedSetAtPhaseSevenOnly`, is about the two workspace-root files the bump writes, and its signature — `hook_written_paths(phase) -> Vec<PathBuf>` (`policy.rs:707-712`) — takes no `Project` and needs none, since which two files the bump writes does not depend on the workspace's membership. Folding the regen's documents into it would give one function two reasons to change: the root bump's files, fixed by name and needing no `Project`, and the regen's documents, which need `project.library_members()` read afresh every call. A second leaf keeps the two facts separable, and leaves `hook_written_paths`'s existing call sites — `running_record`, `staged_paths`, and its own validations — untouched. **Claims:** one new claim, `TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly`, cited by both `regenerated_document_paths` and `staged_paths` — the same pattern `TheBumpsRootFilesJoinTheStagedSetAtPhaseSevenOnly` already sets, cited by both `hook_written_paths` and `staged_paths` — naming: at Phase 7, each of `project.library_members()`'s own `docs/intent/trace.md` joins the staged set; at every other phase, none. |
| Which crates' documents join the staged set | **Reversed.** Every workspace member with a library target (`project.library_members()`), never a set narrowed to the slice's own crate | *First taken, then rejected*: only the slice's own crates — `crates.seats()`'s own and, where there is one, its companion; every crate that declares `intent_graph!()`, staged unconditionally each Phase 7 | The narrow reading was this document's own first draft, on the argument that the path policy forbids a phase from writing another crate's registry (`seat_of`, `policy.rs:108-118`) and that a claim added in one crate changes only that crate's document (`lid-rs/src/trace/lld.md:150`) — both true, and both beside the point once read against `outside_policy_clean` (`integrity.rs:27-29`), which filters every changed path against `staged_paths`, the very set this leaf feeds, and refuses the stop for anything changed outside it; `changed_paths` reads `git status --porcelain --untracked-files=all` (`integrity.rs:110`), explicitly so a brand-new file counts as changed. At the `graph` slice's own Phase 7 — the first stop where the regen writes anything — the workspace-wide invocation creates five brand-new documents at once, four of them outside a set narrowed to that one slice's crate; `outside_policy_clean` would refuse the very stop that had just created them, every time, since nothing in the narrow reading ever admits them. Narrowing did not make the staged set honest — it made it understate what the hook itself had just written, and `staged_paths`'s second reader turned that understatement into a deadlock. The safety the narrow reading was reaching for needed no narrowing to begin with: `changed_within` already excludes any document that did not change (Behaviour, above), so a slice's commit still carries only its own crate's document in the ordinary case, and where another member's document does change alongside it, carrying it is correct — the tree must stay consistent with what a workspace-wide invocation actually produced — not a leak this leaf must plug. **Claims:** unchanged from the row above; this row corrects only which member set the same new claim quantifies over. |
| Staging a document that does not yet exist | No special-case guard inside `regenerated_document_paths`; rely on the two filters already in the staging pipeline | Filter `regenerated_document_paths`'s own answer to paths that exist on disk before returning it | Before the `graph` slice's freshness test exists, `cargo test --lib --locked -- --ignored regen` matches no test, writes nothing, and no `docs/intent/trace.md` exists anywhere in the tree (verified) — so a naïve `git add` on `regenerated_document_paths`'s own list would fail on a missing pathspec. But nothing in this workspace ever hands that list to `git add` directly: `after_undo` (`mod.rs:858-865`) passes `staged_paths` through `changed_within`, which intersects it against `git status --porcelain` (`integrity.rs:75-77`) — a path that was never written is never a changed path, and is filtered out before `stage_and_commit` ever sees it; `stage_and_commit` (`ending.rs:213-221`) filters again, to paths that exist or are tracked, independently. A guard inside `regenerated_document_paths` itself would duplicate a check the staging pipeline already makes twice, for a leaf whose only two callers are that same pipeline. `render`'s own guard — an empty document for a crate with no claims, never no document at all (`lid-rs/src/trace/mod.rs:103-108`) — is permanent for the same reason: once the `graph` slice lands, every crate's regen always writes *something*, and only the two staging filters decide whether that something changed. |
| The regen's own diagnostic on a workspace that does not compile | **Made obsolete by the reversal** (Decisions: "Where the trace regen runs," above): under `Step::Regen`, the regen runs behind `Step::Check`, `Step::Clippy`, `Step::Doc` and `Step::DocTests` in the floor, so a workspace that does not compile is already refused by `Step::Check`'s own `cargo check --all-targets` diagnostic before the regen's `cargo test --lib` build ever runs — there is no worse diagnostic left to accept | Run `cargo check --all-targets` before the regen, so a broken build fails with the gate's own first-step message; make the regen tolerant of a build failure and skip straight to `Step::Check` | This row's original reasoning argued a trade that no longer exists. Under the retired reading, the regen ran directly inside `gate_job::start`, ahead of every gate step including `Step::Check`, because it had to precede `Step::LibTests` and could not be reordered into the floor itself as a `Step` — so a broken build surfaced first with `cargo test`'s own build diagnostic, a cost accepted at the time as paid only on an already-abnormal path. The reversal makes the regen a step in the floor's own ordinary place, fifth, immediately ahead of `Step::LibTests`, sixth — which puts `Step::Check` ahead of it for free, the ordering every other step in the floor already gets, and asks no special-casing. The two rejected alternatives this row named — a preliminary `cargo check` ahead of the regen, and a regen tolerant of build failure — are moot for the same reason: both existed only to buy back a better diagnostic the reversal now gets without either. |
| The regen's invocation carries `--locked` | Yes — `cargo test --lib --locked -- --ignored regen` — but **subsumed by the reversal** (Decisions: "Where the trace regen runs," above) rather than argued for on its own terms any longer: once the regen is `Step::Regen`, `args_of` gives it `--locked` the same way it gives every other step's invocation `--locked`, and `EveryCargoStepIsLocked` (`spec.rs:153-157`), asserted of `args_of`, already covers it | The bare `cargo test --lib -- --ignored regen` this document's Shape row fixed and `lid-rs/src/trace/lld.md:551` still names | This row records what was true of the retired reading, kept rather than deleted because the decision it argued for was real at the time it was made. With the regen invoked directly by `gate_job::start`, outside any `Step`, `EveryCargoStepIsLocked` did not reach it, so the flag had to be argued for on its own terms: the regen ran immediately after `bump_workspace_version` had written `Cargo.lock`, and `running_record` read the bump's files back only *after* the regen had run, so an unlocked build's silent re-resolution would have been captured as if the bump alone had written it, unnoticed by `bumped_files_untouched`. The reversal reaches the same flag without that argument: `args_of` supplies it structurally, the same way it supplies `Step::LibTests`'s. The divergence from `repair_message` (`lid-rs/src/trace/mod.rs:461-466`) still holds and is still deliberate: that message names the bare invocation for a person regenerating in an arbitrary tree with no lock the gate has just bumped, where this hook's own invocation, now `Step::Regen`'s, runs behind `Step::Check` with the lock already current. **Claims:** none, before the reversal or after it. Before it, the flag was part of the one invocation `regenerate_trace_documents` carried under the now-retired `AJobRunsTheTraceRegenAfterTheBumpAndBeforeTheChild`; after it, the regen's invocation goes through `args_of` like every other step's, so `EveryCargoStepIsLocked` already covers it without widening. |

The shape step (Behaviour, "The shape pass joins the floor, as
`Step::Shape`," above) adds its own decisions, below.

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where the shape step runs in the floor | Immediately before `Step::Regen` — `[…, Doc, DocTests, Shape, Regen, LibTests, …]` | Immediately after `Step::Regen`, ahead of `Step::LibTests`; early, immediately after `Step::LldChecks`, ahead of `Step::Check` | After `Step::Regen` makes `TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor` false for no gain the reordering would buy — that claim's own sentence names `Step::LibTests` as the regen's immediate successor, and nothing about the shape step needs to sit between them. Early, right after the LLD checks, buys fail-fast at a cost this ramp does not need: at the configured `warn`, the step never fails on a finding at all (`WarnNeverFails`), so failing fast saves nothing until burn-down 3.3d-2 flips a level to `deny`; keeping the two document writers, `Step::Shape` and `Step::Regen`, adjacent instead keeps the floor's writers in one place, which is the same reasoning that put the regen immediately ahead of the lib tests it feeds rather than at the front of the floor. Phase 7 only, for the same reason the regen is Phase 7 only: the documents this step writes are staged only at Phase 7 ("Which crates' documents join the staged set," above), and no other phase's stop can commit what it writes. **Claims:** `TheShapeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor`, proposed, on `plan`/`gate`. |
| How the shape step runs | In-process: `run_step`'s new arm calls `crate::shape_report::report(project)` directly, the way `Step::SyncCheck` already calls `sync::check(project)` | A `cargo lid-rs shape` subprocess, `cargo_step`'s own path with a bespoke argument list | The hook is `cargo-lid-rs` itself with the `Project` already loaded, and the pass builds nothing a subprocess would need to compile — a subprocess would only re-resolve which `cargo-lid-rs` binary happens to be on `PATH`, which can lag the tree ("Stale hook binary gap," a prior slice's own finding) rather than run the very binary already answering this hook call. `args_of(&Step::Shape)` therefore answers nothing, the same reason it answers nothing for `Step::LldChecks`, `Step::SyncCheck`, `Step::Mutants`, `Step::Red` and `Step::ForcedEdits` — none of those invoke cargo either, and `EveryCargoStepIsLocked` is unaffected, since it is a rule about `args_of`'s cargo-invoking arms and this step joins none of them. `job_step`'s exhaustive match gains the same delegating arm every other undiverted step already has. **Claims:** reversed — see "The `Step::Shape` arm's own claim," below: this row is mechanism, but the arm it describes is not exempt from carrying one. |
| The staged-set leaf's shape | Parameterize the existing leaf over a mapping, not a path: `library_member_trace_documents(project)` renamed and widened to `library_member_documents(project, document: fn(&Path) -> PathBuf)`, applying `document` to each member's manifest directory before `crate_prefix` runs, and `regenerated_document_paths`'s Phase 7 arm chains it once for a new `policy::trace_document_path` and once for `shape_report::document_path` | A sibling `library_member_shape_documents(project)`, duplicating the walk over `project.library_members()` a second time | The dispatch/work rule gives one answer to two work leaves that are the same walk over the same member list, differing only in which directory-to-path mapping is applied to each member — a sibling function would be the second copy of exactly the defect "The new leaf's shape, and why `hook_written_paths` is not widened" (above) already found and fixed once, for the regen's own documents against the bump's root files. **Claims:** `TheRegeneratedShapeDocumentsJoinTheStagedSetAtPhaseSevenOnly`, proposed, cited by both `regenerated_document_paths` and `staged_paths` — the same pattern `TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly` and `TheBumpsRootFilesJoinTheStagedSetAtPhaseSevenOnly` already set; naming: at Phase 7, each of `project.library_members()`'s own `docs/intent/shape.md` joins the staged set, and at every other phase, none. |
| The document-path arguments `regenerated_document_paths` passes | A function pointer parameter, `document: fn(&Path) -> PathBuf`; for trace, a new small private leaf, `policy::trace_document_path(crate_root: &Path) -> PathBuf`, joining `lid_rs::trace::DOCUMENT` under its argument; for shape, `crate::shape_report::document_path` passed by name, unedited | (a) A `pub const DOCUMENT` added to `shape_report`, parallel to `lid_rs::trace::DOCUMENT`, with `document_path` rewritten to join onto it; (b) calling `shape_report::document_path(Path::new(""))` and stripping the fake root back off; (c) a duplicated literal, `"docs/intent/shape.md"`, written a second time inside `phase` | (a) is an edit to a file outside `cargo-lid-rs/src/phase/` — `shape_report` is a different slice's module, and its own path policy is not this change's to presume — and it would leave two sources of the same path fact, `document_path`'s own join and a new constant feeding a second implementation of the same join for trace; the fn-pointer form needs neither, since it cites `document_path` itself rather than reconstructing what it does. (b) inverts the direction `document_path` already solves cleanly: it takes a root and answers a document, and asking it to answer a root-shaped fragment back out of a document it never received one for is solving the join backwards for a value the fn-pointer form never needs at all. (c) repeats a path three segments long in a second crate with nothing tying the two spellings together if either changes, the same objection a literal already drew before this reversal, now avoided entirely rather than merely relocated. `TheDocumentIsDocsIntentShapeMdUnderTheCrateRoot`, cited on `document_path`, is unaffected either way, since what that function answers does not change under any of the four readings. **Claims:** none; `trace_document_path` is a small, uncited work leaf exactly as `trace::DOCUMENT` itself is uncited data, and passing an existing function by name asserts nothing new. |
| The cascade onto the regen's own validator | Recorded here rather than fixed: `the_regenerated_trace_documents_join_the_staged_set_at_phase_seven_only` (`policy.rs:2459-2507`) asserts `regenerated_document_paths(&project, Phase::Seven)` equals exactly the trace documents it computes by hand, and calls `library_member_trace_documents` by that name directly — both go false the moment this change lands, the first because Phase 7's answer becomes trace documents *and* shape documents, the second because the function it names no longer exists under that name | Loosen the existing assertion to a subset check now, in this document, so the validator would not need touching later | This document proposes claims and leaves and prescribes an existing validator's fate; it does not edit `policy.rs`, which is Phase 3/4/6's work once this amendment is approved. Loosening the assertion here would be code, not design. The claim the validator cites, `TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly`, is not reworded and stays true of trace documents alone; the validator's own exact-equality assertion is what breaks, and needs updating to check trace documents are present (still true) rather than that they are the whole answer (no longer true) — the same repair `check_13_dormant_until_phase_3`'s finding already names for a Shape row: caught by `cargo test --lib` failing to compile or to pass, at whichever of Phase 3/4/6 first reaches it, not by this document. **Claims:** none; both existing claims this validator cites (`TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly` and, by name, the renamed leaf) are unreworded — the validator's own assertion is what must change, not the claim it proves. |
| Tolerating a regenerated document changed outside its staged phase | Widen `outside_policy_clean` to filter against `staged_paths` *or* a new, phase-independent `policy::tolerated_document_paths(project)` (chaining the same two `library_member_documents` calls `regenerated_document_paths`'s Phase 7 arm now delegates to, moved rather than duplicated); staging itself stays Phase-7-only (Behaviour: "The fix: the regenerated documents are tolerated," above, has the full design and the residue it closes) | An orchestrator reverting the stray file by hand between phases; staging the regenerated documents at every phase, not only Phase 7 | The unattended pipeline has no orchestrator standing between phase agents to revert anything by hand. Staging at every phase would let a stop commit a `trace.md`/`shape.md` stale with respect to that stop's own edits, since only `Step::Regen`/`Step::Shape` ever refreshes them and neither runs outside the Phase 7 floor. **Claims:** `ARegeneratedDocumentChangedOutsideItsStagedPhaseDoesNotRefuseTheStop`, proposed, cited on `outside_policy_clean`; `ChangesOutsideTheStagedSetRefuseTheStop` reworded, same name, no alias, gaining the "and outside `tolerated_document_paths`'s own answer" clause. |
| The `Step::Shape` arm's own claim | Reversed: `run_step`'s `Step::Shape` arm is cited, `TheShapeStepRunsTheShapeReportOverTheProject` (proposed) — precedent `TheForcedEditsStepTakesTheSliceAndCallsForcedEditsAccountFor`, cited on the same function's `Step::ForcedEdits` arm (`mod.rs:1432`) | *First taken*: "Claims: none beyond the row above; this row is mechanism, not a new obligation" ("How the shape step runs," above) | `run_step`'s own dispatch is one `match` with an arm per step, and every other named arm already carries a claim of its own reachable through `run_step`'s citation list (`Step::Doc`'s `RUSTDOCFLAGS` arm, `Step::Mutants`'s, `Step::ForcedEdits`'s) — an arm with none is the one branch nobody wrote a requirement for, exactly the dispatch/work rule's own warning. `Step::Shape => Ok(())` must fail whatever validates this claim, or the claim asserts nothing an implementation could get wrong. **Claims:** `TheShapeStepRunsTheShapeReportOverTheProject`, proposed: when `run_step` runs `Step::Shape` over a project, every library member's `docs/intent/shape.md` is written and the step answers `shape_report::report`'s own result. Cited on `run_step`. The "How the shape step runs" row above is corrected to remove its own "Claims: none" line, which this row supersedes. |
| Where the detached child's own stdout and stderr go | One log file per job, `gate_job::job_log_path`, a sibling of `result_path` under the same keyed directory; `start` redirects both streams to it, fresh, before spawning (Behaviour: "BLOCKING, and latent since the whole plan was first detached," above, has the hang and the panic this closes) | `Stdio::null()`, discarding both streams; making `shape_report::report` stop printing | `Stdio::null()` trades a hang or a panic for silent data loss — a failed detached gate's only record of what a step printed would be gone, worse than the file this row writes instead. Silencing `shape_report` fixes only this change's own step and leaves the hazard live for `Step::Mutants`, which already prints per-group findings inside the same child today, and for whatever a future step prints; it is also an edit outside `cargo-lid-rs/src/phase/`. **Claims:** `AJobsChildWritesItsOutputToTheJobsLogAndNeverToTheHooksStreams`, proposed, cited on `start` beside its existing claim, which is unreworded — a new fact about where output goes, not a clause `AJobBeginsWithOneBumpAnUnwaitedChildAndTheRunningRecord`'s own sentence ever made. |

The `min_inputs` reader (Behaviour, "`min_inputs` reaches the test child,
from the manifest," above) adds its own decisions, below.

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| How the runtime table and its `min_inputs` key are read | Two pure leaves in `policy.rs`, beside `gate_extra`: `runtime_table_of(node: Option<Value>) -> Result<Map<String, Value>, String>`, mirroring `shape_report::table_of`; `min_inputs_setting(node: Option<&Value>) -> Result<Option<String>, String>`, mirroring `shape_report::arms_of`, narrowed to a positive integer | One function reading both the table's shape and the key's value in the same match; widening `Project::setting_node` itself to validate what it returns | `setting_node`'s own doc already states the rule this row follows: "the reading of the node is the caller's… this implements no claim" (`project.rs:248-249`) — `setting_node` stays a raw door, exactly as it already is for `gate_extra` and `shape_report::config_of`. A single function conflating "is `runtime` a table" and "is `min_inputs` a positive integer" would be one function making two decisions, the dispatch/work rule's own target — `shape_report::config_of` already keeps these as two separate leaves for `shape`/`dispatch_arms`, and this row follows that precedent rather than reintroducing the conflation on a second key. **Claims:** none on `setting_node`; `AnAbsentRuntimeTableIsEmpty`, `AWellFormedRuntimeTableIsCarriedAsWritten` and `ARuntimeNodeThatIsNotATableIsRefused`, proposed, on `runtime_table_of`; `AnAbsentMinInputsKeyAnswersNoConfiguredValue`, `APositiveMinInputsSettingIsCarriedAsItsDecimalString` and `AMinInputsSettingThatIsNotAPositiveIntegerIsRefusedNamingItsValue`, proposed, on `min_inputs_setting`; `AnAbsentMinInputsKeyPairsTheVariableNameWithNoValue`, proposed, on `min_inputs_env` — a pure data assertion on its return (`("LID_RS_MIN_INPUTS", None)`), checkable with no `Command` and no `Project` fixture beyond a hand-built JSON node, and deliberately not the removal claim itself (Decisions: "Whether an absent key omits the variable or removes it," below, has the reason the two are separate). |
| Whether an absent key omits the variable or removes it, and how that is validated | Removes it, in a leaf split from `min_inputs_env` for exactly this reason: `with_environment` calls `.env_remove(key)` on `None`, checked directly against `Command::get_envs()` with no subprocess and no fixture | A single leaf answering both "what does the manifest say" and "what does the child's environment become," validated only through the end-to-end fixture's `Ok`/`Err` outcome; leaving `cargo_step`'s env at `&[]` when no key is configured, the way the grouped cargo-step arm already does for steps that need no variable at all | The merged version was tried first and rejected on review: once this workspace's own manifest sets `min_inputs = 16` (Deferred, below), `cargo-lid-rs`'s own gate runs its own `Step::LibTests` — and so the end-to-end fixture's own test process — with `LID_RS_MIN_INPUTS=16` already set, and a nested `cargo_step` call over a fixture with no `runtime` table would print the same `Err` at one span whether the key was actually removed or merely not added and left the parent's `16` inherited. The fixture's `Ok`/`Err` flip cannot distinguish those two hypotheses, and no test may force the distinction by mutating the *current* process's own environment (`unsafe` `set_var` under this edition, the same prohibition `lid-rs/src/validate/lld.md:304-310` already states). `Command::get_envs()` (`library/std/src/process.rs:1214`, stable since 1.57.0) answers a `.env_remove`'d key as `(key, None)` and a merely-unset key as absent from the iterator entirely (Behaviour: "`with_environment`, a new leaf," above, has the full citation) — a fact a bare `Command` can be asked directly, with nothing spawned and nothing inherited to confuse the answer. Splitting the leaf is what makes that question askable at all: `min_inputs_env` keeps a claim only a `Project` fixture can check (a manifest fact), `with_environment` keeps a claim only a `Command` can check (a process-construction fact), and neither leaf is asked to prove what only the other can. **Claims:** `AnEnvironmentEntryWithAValueSetsTheVariable` and `AnEnvironmentEntryWithNoValueRemovesTheVariable`, proposed, on `with_environment` (Shape, above); `min_inputs_env` keeps only its own data claim (below), and the end-to-end fixture keeps validating `TheMinInputsSettingIsPassedToStepRegenAndStepLibTests` — the wiring reaches a real trace — a claim it was always the right validator for, distinct from the removal claim it was never the right validator for. |
| Which steps carry the variable | `Step::Regen` and `Step::LibTests` alone, as one new, combined `run_step` arm | Every cargo step, widening the shared arm covering `Step::Check`, `Step::Clippy`, `Step::DocTests` and `Step::Package(_)`'s own `&[]` too; `Step::Mutants` as well; an eager read inside `check`, the way `policy::gate_extra` is read there | `args_of` gives `Step::Regen` `Step::LibTests`'s own list with `"--", "--ignored", "regen"` appended (`mod.rs:1511-1526`) — the two run one compiled test binary under two test-selection filters, and `ubiquitous`'s callers link into it, so both are "the workspace's lib test binaries" this rule means. `Step::Check` and `Step::Clippy` compile the test target too, under `--all-targets`, but run none of it — check and lint never execute a test body; `Step::Doc` and `Step::Package` build no test binary at all; `Step::DocTests` builds a separate binary per doc example that never links the crate's own `#[cfg(test)]` module. `Step::Mutants`'s own `run_group` (`mutants.rs:335-347`) spawns `cargo mutants` with no `.env()`/`.envs()` call on that path at all, so giving it the variable means widening `mutants::run`'s and `run_group`'s own signatures — a change to check 12's machinery this document does not otherwise make. This is not "nothing depends on it," though: `lid-rs`'s own ubiquitous tests do call `min_inputs()` through `ubiquitous` (Behaviour, above), and `Step::Mutants` re-runs those same tests per mutant under whatever `LID_RS_MIN_INPUTS` `cargo-lid-rs`'s own process inherits, not under the value `Step::LibTests` explicitly passes — a gap this document records rather than closes (Deferred, below). An eager read would shape `check`'s own plan the way `gate_extra`'s entries do; `min_inputs` shapes no step's presence, only two steps' environment, so it is resolved when they run, the same timing `Step::Mutants`'s own `mutation_base(project)?` already has inside `run_step`. **Claims:** `TheMinInputsSettingIsPassedToStepRegenAndStepLibTests`, proposed, cited on `run_step`'s new arm and on `min_inputs_env` (row above) — precedent `TheShapeStepRunsTheShapeReportOverTheProject`, cited on `Step::Shape`'s arm the same way ("The `Step::Shape` arm's own claim," above): every arm `run_step` dispatches on needs a claim reachable through its own citation list, and a combined `Step::Regen`/`Step::LibTests` arm that silently dropped the env would be exactly the unclaimed branch that row already warns against. |
| Zero, negative, and non-integer settings | Refused uniformly by `min_inputs_setting`, one clause, naming `runtime.min_inputs` and the value as written | Accepting zero, on the ground that `min_inputs_from` itself validates syntax and not policy and already carries `LID_RS_MIN_INPUTS=0` as written (`lid-rs/src/validate/lld.md:365-368`) | README calls `min_inputs` "a floor, not a proof" (`README.md:1944`); a floor of zero makes `enough_spans(trace, spec, 0)` vacuously true (`citing(...).len() >= 0` always holds), so check 24's count rule would print a pass with no span ever having reached the claim. `min_inputs_from`'s own reader explicitly hands this policy question forward rather than answering it; `min_inputs_setting` is the reader `lid-rs/src/validate/lld.md`'s Deferred item 12 names as the one that must, and a positive-integer parser answers it in the one clause that already refuses everything else malformed, rather than a second clause singling zero out. **Claims:** `AMinInputsSettingThatIsNotAPositiveIntegerIsRefusedNamingItsValue` (row above); recorded here because the zero case is the one a reader is likeliest to assume this document left open, on the precedent of `min_inputs_from`'s own explicit non-answer. |
| The end-to-end fixture | Reuses `phase::fixture` (`mod.rs:1833-1912`): one `#[lid(free)]` claim (`Pattern::Ubiquitous` by construction, `lid-rs/src/claim/mod.rs:61`) cited by exactly one traced call, written into a `fixture::copy` the way `write_claims_module`/`REWORDED_SPEC` already write one (`mod.rs:2191-2216`); the fixture's own `#[test]` asserts `lid_rs::validate::report(&trace, &[…]).is_empty()` directly, using only `captured`, `report` and `Spec::NAME`, all genuinely `pub`; a second, `#[ignore]`d test named for "regen" gives `Step::Regen` the identical assertion. One copy serves both configured values — `min_inputs = "1"` written into its manifest first, then removed and the `Project` reloaded, on the precedent `fixture::with_gate_extra` already sets (`mod.rs:1971-1979`) — so only one build of `lid-rs` and the fixture is paid | A synthesized crate built by hand the way `xtask::selftest::synthesize` builds one, instead of reusing `phase::fixture`; asserting on the two runs' *printed* output; a hand-built `Trace`/`SpecMeta` inside `lid-rs`'s own tests; asserting only `min_inputs_env`'s return value against a constructed `Project`, never running `lid-rs`'s own `ubiquitous`; a fixture cited by two or more spans, exercising the count and distinctness rules together; two separate fixture copies, one per configured value | `phase::fixture` already builds exactly the crate this needs — `lid-rs` as a path dependency, `init`ed, committed, cached once — and `cargo-lid-rs`'s own phase seats may write only inside `src/phase/`, where `phase::fixture` already lives; a second synthesis path duplicates it for no reason. Asserting on printed output cannot work: `report` answers `""` precisely when a claim is satisfied (`lid-rs/src/validate/mod.rs:710-716`, `:736-747`), `capture_around` only `eprintln!`s a *non-empty* string (`lid-rs-macros/src/expand.rs:328-330`), and `cargo_step` discards a successful child's output entirely (`mod.rs:1622-1636`) — a satisfied run prints nothing observable either way, so the fixture's own test must assert the verdict, not read it off a channel that is silent exactly when the rule holds. `lid-rs/src/validate/lld.md:341-346` forecloses the hand-built-trace alternative: no test inside `lid-rs` may set `LID_RS_MIN_INPUTS`, which is exactly the line this validation exists to exercise from outside. Asserting only `min_inputs_env`'s return value would never run `lid-rs`'s real `min_inputs()`/`enough_spans`/`ubiquitous` at all — the residual `lid-rs/src/validate/lld.md` itself named as unclosed. A fixture cited by two or more spans is unusable today: `distinct_inputs` cannot be satisfied by a real trace with two or more citing spans until a `Traceable` recording method exists (`lid-rs/src/validate/mod.rs:527-532`) — every span carries the same empty `lid.noun.*` set — while at exactly one span `distinct_inputs` is trivially true (`:538-549`), collapsing `ubiquitous` to `enough_spans` alone, `1 >= 1` versus `1 >= 16`. Two copies would pay `lid-rs`'s own build twice for no reason: only the manifest text differs between the two runs, not `src/`, so cargo's incremental build carries the same compiled test binary across both invocations of the one copy. Both runs are ordinary child processes `cargo_step` spawns — no `std::env::set_var` on the current process, so none of Phase 5's own env-mutation prohibition applies the way it does inside `lid-rs`. **Claims:** none of its own; it validates `TheMinInputsSettingIsPassedToStepRegenAndStepLibTests` (rows above) more strongly than a unit test over `min_inputs_env` alone could. |
| Where the free-marks step runs in the floor | Immediately after `Step::LibTests`, ahead of `Step::Package(_)`/`Step::SyncCheck`/`Step::Mutants` — `[…, Regen, LibTests, FreeMarks, (Package), SyncCheck, Mutants]` | Immediately after `Step::Regen`, ahead of `Step::LibTests`; at the very end of the floor, after `Mutants` and the configured extras; early, right after `Step::LldChecks` | The step reads `Step::Regen`'s own freshly written working-tree copy, so it cannot run ahead of the regen at all — the same hard dependency `Step::Regen` itself has on `Step::Check`/`Step::Clippy`/`Step::Doc`/`Step::DocTests` compiling first ("Where the trace regen runs," above). Between `Regen` and `LibTests` is the earliest slot that dependency would otherwise allow, and it is exactly the slot `TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor` already claims for `LibTests` alone — reordering there makes that claim false for no gain this step needs, the identical reasoning "Where the shape step runs in the floor" (above) already gives for not wedging `Step::Shape` between the same two steps. The next-earliest slot that respects both the dependency and the existing adjacency is immediately after `Step::LibTests`, and the floor's own cheapest-and-most-specific-first bias — the reasoning that moved `Step::LldChecks` to the very front — argues for taking it rather than the end: a rise is a few git reads and a text parse, cheaper than `Step::Package`'s tarball build and far cheaper than `Step::Mutants`'s own quarter-hour, so a refused gate should not pay for either when a rise alone already answers it. Early, right after `Step::LldChecks`, is unavailable on the same hard-dependency ground as "between `Regen` and `LibTests`": nothing this step reads exists that early. **Claims:** `TheFreeMarksStepRunsImmediatelyAfterLibTestsInThePhaseSevenFloor`, proposed, on `plan`/`gate`, alongside `TheRegenStepRunsImmediatelyBeforeLibTestsInThePhaseSevenFloor` and `TheShapeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor` — the same "immediately after/before" form, so a later reorder of any one of the three is caught the same way. |
| The `Step::FreeMarks` arm's own claim | Cited: `run_step`'s `Step::FreeMarks` arm cites `TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember` (proposed) — precedent `TheShapeStepRunsTheShapeReportOverTheProject`, cited on `Step::Shape`'s arm the same way ("The `Step::Shape` arm's own claim," above) | *First and only reading considered*: an uncited arm, on the reasoning already rejected for `Step::Shape` | Every arm `run_step` dispatches on already carries a claim reachable through its own citation list; an uncited `Step::FreeMarks => Ok(())` arm would be exactly the branch the dispatch/work rule warns nobody wrote a requirement for, and it would satisfy every other rule this document states for the step while never running the ratchet at all. **Claims:** `TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember`, proposed: when `run_step` runs `Step::FreeMarks` over a project, every library member's committed and working `docs/intent/trace.md` are compared per slice and the step answers `free_marks_refusal`'s own result. Cited on `run_step`. |
| Per-slice ratchet, not per-crate | The baseline and the comparison are both keyed on a document's own `## <slice>` sections; the crate-wide `Claims: …` line `document_text` writes above every section (`lid-rs/src/trace/mod.rs:179-183`) is never read | A single crate-wide total, read once per document instead of once per section | PO ruling: "a per-crate total hides a claim moving between slices" — a claim's `#[lid(free)]` mark dropped in one slice while a different claim in the same crate gains one elsewhere would leave the crate's own total unchanged while the drift the ratchet exists to catch actually happened. Per-slice costs nothing extra to read: `section_text` (`lid-rs/src/trace/mod.rs:197-206`) already writes one `Claims: …` line per section, so the parser reads exactly the lines the document already carries, one level lower than the crate-wide line rather than instead of it. **Claims:** `AWellFormedClaimsLineAnswersItsSlicesFreeCount` (Shape, above), written against a section's own line and never the document's top-level one, plus `ASectionsFreeCountIsKeyedByItsOwnHeadingNeverThePreamble` (Shape, above; added on advisory review, since the first draft left `slice_sections`'s own preamble/section split as an uncited branch) — validated by one document carrying a preamble `Claims: …` line and two sections with three distinct counts, so a mutant that let the preamble leak into a section, or swapped two sections' counts, fails it. |
| No ceiling configuration; the generated document is parsed directly | `free_marks_by_slice` reads `docs/intent/trace.md` as rendered text; no `[workspace.metadata.lid_rs]` ceiling table, no number a human raises by hand | A ceiling table, one entry per crate, raised by a human commit whenever a burn-down stage lowers it; relying on human review of the `trace.md` diff at each gate (the status quo this amendment closes) | PO ruling rejects both explicitly: a ceiling is "a second number a human raises by hand," a second source of truth that can drift from what the registry actually holds and that a rushed reviewer can raise past what a burn-down stage actually delivered; human review of the diff is what this workspace already has today and is exactly the gap check 26's self-comparison leaves open (Behaviour, above). Parsing the rendered document is not the parsing CLAUDE.md's constraint refuses: that constraint keeps name resolution inside the registry `linkme` assembles, and `docs/intent/trace.md` resolves no name — it is tool output whose own repair command regenerates it byte for byte, README's own analogy for check 26 being `cargo fmt --check` against `cargo fmt`. The PO's own condition for allowing it — one parser leaf, not a loose re-derivation at each call site — is `free_marks_by_slice`/`free_count_in_section` (Shape, above). |
| How `HEAD`'s copy is read | `document_at_head`: an existence probe (`git ls-tree HEAD -- ./<path>`) decided on exit status and output emptiness, then a conditional `git show` | `git show HEAD:./<path>` alone, with its failure read by matching git's own English text (`"does not exist in"` versus `"invalid object name"`) the way `marker_check` (`ending.rs:144`) already reads a fixed marker out of captured text; a `git cat-file -e HEAD:<path>` probe | `git show`'s own exit code is 128 for both "absent at `HEAD`" and "no such revision," verified directly (`git show HEAD:./nope.txt` and `git show badref:./f.txt` both exit 128) — indistinguishable without reading stderr's own wording, and `marker_check`'s precedent reads a *fixed, chosen* marker string this project's own commits print, not another program's own diagnostic text that a future git release is free to reword. `git cat-file -e` was measured and rejected for the identical reason: `git cat-file -e HEAD:nope.txt` and `git cat-file -e badref:f.txt` also both exit 128. `git ls-tree HEAD -- <path>` is the one probe that answers the question structurally: exit 0 with output for a path `HEAD` holds, exit 0 with nothing printed for a path it does not, exit non-zero only when `HEAD` itself will not resolve — verified directly against all three cases. Note that a detached `HEAD` is none of these: it still resolves to a real commit, so it takes the ordinary present/absent path, never the unresolvable one. **Claims:** `APathPresentAtHeadAnswersSomeOfItsText`, `AFileAbsentAtHeadCountsAsNoCommittedTraceDocument` and `HeadItselfFailingToResolveRefusesRatherThanAnsweringZero` (Behaviour, above), all three on `document_at_head`. |
| Whether an absent working copy is an error or the empty document | The empty document — `working_document` answers `None`, `crate_free_mark_rises` folds it to `""` the same way it folds `document_at_head`'s `None` | A required `std::fs::read_to_string`, refusing when it fails (this document's own first draft) | **BLOCKER, found on advisory review.** `lid-rs-macros` is a library member with no `intent_graph!()` call and so no `docs/intent/trace.md` ever, committed or working (Behaviour, "BLOCKER found on advisory review," above, has the full citation trail). A required read refuses every gate, on every crate, from the moment this step lands — not a rise, a hard `Err` over a file that will never exist. The empty document costs nothing a real crate's own document does not already tolerate: `free_marks_by_slice("")` already answers the empty map for the "no sections" case, so a working copy with nothing in it and a working copy that is not there at all reach the identical map by the identical path. **Claims:** `AnAbsentWorkingCopyAnswersNoDocumentTheSameAsAnAbsentCommittedOne` (Behaviour, above), on `working_document`. |
| Citing the rendering leaf, not just its caller | `free_mark_rise_line` cites `AnyRiseRefusesNamingTheCrateSliceCommittedAndNewCounts` directly, alongside `free_marks_refusal` | Citing the claim on `free_marks_refusal` alone, the way a first draft of this row had it | On advisory review: the naming a rise's refusal must do — crate, slice, both counts — is `free_mark_rise_line`'s own body, not `free_marks_refusal`'s; a mutant that broke the rendering (dropped a field, swapped committed and working) while `free_marks_refusal`'s own join-and-branch logic stayed correct would be a mutant of `free_mark_rise_line` that no validator cited only on its caller can be relied on to reach, since check 12 plans a mutant's validators from the mutated function's own citation list, not its caller's. Citing both closes that gap the same way "A narrow citation narrows the mutant plan" (a prior slice's own finding) already states the rule. |
| How the free-marks step runs | In-process: `run_step`'s new arm calls `free_marks_step(project)` directly, the way `Step::Shape`'s already calls `crate::shape_report::report(project)` | A `cargo lid-rs free-marks` subprocess, `cargo_step`'s own path with a bespoke argument list | The hook is `cargo-lid-rs` itself with the `Project` already loaded and every leaf this step needs already linked in; a subprocess would only re-resolve which `cargo-lid-rs` binary happens to be on `PATH` — which can lag the tree ("Stale hook binary gap," a prior slice's own finding, and Deferred item 42, below, names the concrete instance this very change hits) — for no work a subprocess does that an in-process call does not. `args_of(&Step::FreeMarks)` therefore answers nothing, joining `Step::LldChecks`, `Step::SyncCheck`, `Step::Shape`, `Step::Mutants`, `Step::Red` and `Step::ForcedEdits`. `gate_job::job_step`'s exhaustive match (`gate_job.rs:722-738`) gains `Step::FreeMarks` on the same delegating list every other undiverted step already sits on — `super::run_step(project, Some(slice), step)`, unchanged — the identical one-line addition `Step::Shape`'s own landing made there ("How the shape step runs," above). **Claims:** none beyond `TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember` ("The `Step::FreeMarks` arm's own claim," above); this row is mechanism, and the arm it describes already carries the claim. |
| Where the shape-counts step runs in the floor | Immediately after `Step::FreeMarks` — `[…, Shape, Regen, LibTests, FreeMarks, ShapeCounts, (Package), SyncCheck, Mutants]` | Immediately after `Step::Shape`, ahead of `Step::Regen` | The step reads `Step::Shape`'s own freshly written working-tree `shape.md`, but that dependency is satisfied the moment `Step::Shape` has run once anywhere earlier in the floor, not only when this step is its immediate neighbour — the same fact `Step::FreeMarks`'s own placement already rests on for `Step::Regen`'s write. Sitting immediately after `Step::Shape` instead would insert a step between it and `Step::Regen`, falsifying `TheShapeStepRunsImmediatelyBeforeTheRegenStepInThePhaseSevenFloor`'s own sentence for no gain the freshness requirement needs. Immediately after `Step::FreeMarks` groups the workspace's two ratchets together, cheapest-first, ahead of the package, sync and mutation steps — the identical reasoning "Where the free-marks step runs in the floor" (above) already gives for its own placement. **Claims:** `TheShapeCountsStepRunsImmediatelyAfterTheFreeMarksStepInThePhaseSevenFloor`, proposed, on `plan`/`gate`. |
| Reusing the free-marks machinery, leaf by leaf | `policy::document_at_head`, `working_document`, `FreeMarkRise` and `free_mark_rises` reused unchanged; `free_mark_rise_line` and `free_marks_refusal` widened with one `noun: &str` parameter; only the parser (`shape_slice_rows`, `shape_finding_count`, `shape_counts_by_slice`) and the step's own pair (`crate_shape_count_rises`, `shape_counts_step`) are new | Reuse every leaf unmodified, format string included; duplicate a second `FreeMarkRise`/rendering/refusal specific to shape counts | Unmodified reuse of `free_mark_rise_line` prints a literally false sentence — "free marks rose" for a shape-findings rise (Behaviour, "Found on advisory review," above) — which none of the read-and-compare leaves' own claims would forbid, since none of *their* wording says "free mark" at all, but the rendering leaf's own output text does. Duplicating a second rendering/refusal pair is what the PO's own ruling explicitly rules out ("REUSE, do not duplicate"), and would leave two refusal formats to keep in sync for one workspace's worth of ratchets. Widening the two rendering leaves with one parameter is neither: no name changes, no claim changes, no second copy — the cheapest fix the false-text finding actually requires. |
| Whether the synthetic `(no slice)` row is a slice for this ratchet | Yes, un-special-cased: it parses through `shape_slice_rows`/`shape_finding_count` exactly as any named slice's row does, and joins the map under that literal key | Filtering it out by name before comparing | `shape_slice_rows` is anchored on which *table* a row sits in, never on a row's own name — filtering `(no slice)` out would be a second, name-based reading of what a row means, in the same spirit `CLAUDE.md`'s own constraint against a second name-resolution pass warns against; and an unattributed finding's own count rising is a real regression in what the shape pass found, not one this ratchet should let through merely for having no slice to its name. |
| Anchoring the parser on the slice table's own header, not a bare pipe-row scan | `shape_slice_rows` finds `text`'s own `Slice`/`Level`/`Findings` header line (`shape_report/mod.rs:545`, three cells), immediately followed by its own separator line, and reads only the rows after that separator | Scan the whole document for any line shaped like a pipe row, wherever it sits | `document_text` (`shape_report/mod.rs:579-588`) renders the crate-wide `Rule`/`Findings` table's own two-cell rows in the identical pipe-bounded shape a bare scan would also match, with the finding lines (never pipe-bounded) sitting between the two tables in a real document. Anchoring on the slice table's own header, rather than a bare shape scan, is what keeps the rule table's rows from ever reaching `shape_finding_count` at all, rather than reaching it and being refused as malformed by a parser that never should have looked at them in the first place. **Claims:** `TheShapeSliceTableIsFoundOnlyUnderItsOwnHeaderNeverTheRuleTable`, proposed, on `shape_slice_rows` and `shape_counts_by_slice`. |
| The `Step::ShapeCounts` arm's own claim | Cited: `run_step`'s `Step::ShapeCounts` arm cites `TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument` (proposed) — precedent `TheFreeMarksStepRunsTheRatchetOverEveryLibraryMember`, cited on `Step::FreeMarks`'s arm the same way ("The `Step::FreeMarks` arm's own claim," above) | *First and only reading considered*: an uncited arm, on the reasoning already rejected for `Step::Shape` and `Step::FreeMarks` | Every arm `run_step` dispatches on already carries a claim reachable through its own citation list; an uncited `Step::ShapeCounts => Ok(())` arm would be exactly the branch the dispatch/work rule warns nobody wrote a requirement for. **Claims:** `TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument`, proposed: when `run_step` runs `Step::ShapeCounts` over a project, every library member's committed and working `docs/intent/shape.md` are compared per slice — each crate's own `Slice`/`Level`/`Findings` table, never its rule table above it — and the step answers `free_marks_refusal`'s own result, naming any rise's crate, slice, committed count and new count as shape findings, never as free marks. Cited on `run_step`, on `crate_shape_count_rises`, and on `shape_counts_by_slice` (Shape, above). Its own validator asserts a rise's line equal to `free_mark_rise_line("owner", &rise(…), "shape findings")` exactly (Behaviour: "The step," above), so passing `"free marks"` or ignoring the noun fails this claim's own test directly. |
| How the shape-counts step runs | In-process: `run_step`'s new arm calls `shape_counts_step(project)` directly, the way `Step::FreeMarks`'s already calls `free_marks_step(project)` | A `cargo lid-rs shape-counts` subprocess, `cargo_step`'s own path with a bespoke argument list | The hook is `cargo-lid-rs` itself with the `Project` already loaded and every leaf this step needs already linked in — the identical reasoning "How the free-marks step runs" (above) already gives, including the same stale-binary risk a subprocess would reintroduce (Deferred item 45, below, names the concrete instance this very change hits). `args_of(&Step::ShapeCounts)` therefore answers nothing, joining `Step::LldChecks`, `Step::SyncCheck`, `Step::Shape`, `Step::FreeMarks`, `Step::Mutants` and `Step::Red`. `gate_job::job_step`'s exhaustive match gains `Step::ShapeCounts` on the same delegating list every other undiverted step already sits on — the identical one-line addition `Step::FreeMarks`'s own landing made there. **Claims:** none beyond `TheShapeCountsStepRunsTheRatchetOverEveryLibraryMembersShapeDocument` ("The `Step::ShapeCounts` arm's own claim," above); this row is mechanism, and the arm it describes already carries the claim. |

### Cascade onto existing floor-order tests

Four existing tests hard-code the Phase 7 floor's contents or count, found
by grepping `Step::Regen` and `cargo_steps` in `cargo-lid-rs/src/phase/mod.rs`.
Each is named here with what changes and why, so Phase 4/5 finds a list
rather than a search.

`phase_seven_runs_the_gate_in_order_packaging_every_publisher_at_once`
(`mod.rs:2356`) builds its expected `gate` vector by hand, `Step::Regen`
included, and asserts `plan(Phase::Seven, …)` equals it. It goes false the
moment `gate` gains `Step::Shape`: the literal needs `Step::Shape` inserted
immediately before `Step::Regen`, the same edit this change makes to `gate`
itself. Reworded, not retired — the claim it validates,
`PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`,
is itself reworded by this change (see the note below) and the test still
proves the same thing, of a longer floor.

`a_gate_with_nothing_to_package_names_no_package_step` (`mod.rs:2399`)
builds an identical hand-written `floor` vector, minus the package step, for
the no-publisher case, and fails the same way for the same reason: reworded
to insert `Step::Shape` before `Step::Regen`.

`the_regen_step_runs_immediately_before_lib_tests_in_the_phase_seven_floor`
(`mod.rs:2437`) is, by contrast, **unaffected**. It asserts the regen sits
immediately before `Step::LibTests` and behind `Step::Check`, `Step::Clippy`,
`Step::Doc` and `Step::DocTests` as a set, read by position rather than by a
literal floor — inserting `Step::Shape` between `Step::DocTests` and
`Step::Regen` changes neither fact: the regen is still immediately before
the lib tests, and still behind all four of the steps the test names. Left
unchanged, and worth stating precisely because it looks, from the test's
name alone, like a candidate for the same edit the two above need.

`cargo_steps() -> [Step; 7]` (`mod.rs:2624`), the fixed-size array
`every_cargo_step_is_locked` iterates to assert every cargo-invoking step
carries `--locked`, is also **unaffected**: `Step::Shape` invokes no cargo
at all (Decisions, "How the shape step runs," above), so it does not belong
in this array and the array's own size, seven, does not change. The same
test's second loop, over the steps `args_of` answers with nothing —
`[Step::SyncCheck, Step::Mutants, Step::Red, Step::LldChecks,
Step::ForcedEdits]` — is **incomplete but not false**: `Step::Shape`
belongs on that list too, and its absence means the test does not yet
assert `args_of(&Step::Shape)` is empty, though nothing about the test's
current assertions becomes wrong. Phase 5 adds it there rather than
leaving a step's own empty-arguments claim unvalidated.

**Reworded (a pre-existing gap closed with this change).** `PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`'s
own sentence — "beginning with the LLD checks, then check, clippy, doc,
doctests, lib tests, then…" — already omitted the regen from its own prose,
a gap that predates this change: the regen joined the floor without this
claim's wording being revised for it, and adding the shape step would only
have widened that gap further. Phase 2 rewords the claim's sentence in
place, same name, no alias, to list the floor as it now is — the LLD
checks, then check, clippy, doc, doctests, shape, regen, lib tests, then,
only when the workspace has a publishing member, one `cargo package`
naming all of them at once, then `sync --check`, then `mutants` — closing
both the regen's own gap and this change's at once, in the one claim whose
sentence already names the floor's order start to finish. Its validator,
`phase_seven_runs_the_gate_in_order_packaging_every_publisher_at_once`
(`mod.rs:2356`, above), already asserts the literal vector this reworded
sentence now matches and gains `Step::Shape` in it at Phase 5, the same
edit that vector needs regardless of the claim's own wording — no second,
separate validator edit for the rewording itself.

**This change (2026-09-23) cascades onto the same four tests again, plus the
same claim's sentence a second time.** `phase_seven_runs_the_gate_in_order_packaging_every_publisher_at_once`
(`mod.rs:2392`, current line) and `a_gate_with_nothing_to_package_names_no_package_step`
(`mod.rs:2436`) both still build their expected floor by hand, `Step::Shape`
already in it; each needs `Step::FreeMarks` inserted immediately after
`Step::LibTests` — before `Step::Package(…)` in the first, before
`Step::SyncCheck` in the second. `a_gate_with_nothing_to_package_names_no_package_step`'s
own "regression guard" (`mod.rs:2463-2479`, above) asserts the package step's
neighbours are `(Some(&Step::LibTests), Some(&Step::SyncCheck))`: once
`Step::FreeMarks` sits between them, that assertion goes false on its left
neighbour alone and is reworded to `(Some(&Step::FreeMarks),
Some(&Step::SyncCheck))` — the fact it names, "the package step keeps its
place between the lib tests and `sync --check`," becomes false the moment a
step lands between them, which is exactly what makes it a regression guard
worth keeping accurate rather than deleting. Its own `assert_eq!`'s message
literal (`mod.rs:2478`, "a workspace with publishers keeps its one package
step, naming all of them, between the lib tests and `sync --check`:
{some:?}") is reworded alongside the tuple it explains, to "…between the
free-marks step and `sync --check`…" — a message that still says "the lib
tests" once the neighbour it names no longer is one is exactly the kind of
drift a regression guard exists to prevent everywhere else, and should not
introduce in its own text. `the_regen_step_runs_immediately_before_lib_tests_in_the_phase_seven_floor`
(`mod.rs:2484`) and `the_shape_step_runs_immediately_before_the_regen_step_in_the_phase_seven_floor`
(`mod.rs:2523`) are both **unaffected** by the same reasoning already given
for `Step::Shape`'s own landing: both read adjacency and precedence among
steps that all sit ahead of `Step::LibTests`, and a step landing behind
`Step::LibTests` changes neither fact. `cargo_steps() -> [Step; 7]`
(`mod.rs:2933`) is **unaffected**: `Step::FreeMarks` invokes no cargo, so it
does not belong in the fixed-size array and the array's own size does not
change. The same test's second loop (`mod.rs:2953`), over the steps
`args_of` answers with nothing, is **incomplete but not false** again, the
identical gap `Step::Shape` left before Phase 5 closed it: `Step::FreeMarks`
belongs on that list too, and its absence leaves `args_of(&Step::FreeMarks)`
unvalidated as empty without making any of the test's current assertions
wrong.

`PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`'s
sentence (`spec.rs:109-114`) is reworded a second time, same name, still no
alias — the claim is still `#[lid(free)]`, and a sentence edit never needs
the rename-and-alias machinery Phase 8 reserves for a claim's *name*
(Decisions, "The companion seat's claims file," above, has the general rule)
— to read "…shape, regen, lib tests, free marks, then, only when the
workspace has a publishing member, one `cargo package` naming all of them at
once, then `sync --check`, then `mutants`…," inserting "free marks" in the
one place the floor's own order puts it. Its validator,
`phase_seven_runs_the_gate_in_order_packaging_every_publisher_at_once`,
already gains `Step::FreeMarks` in its literal vector for the reason above —
no second, separate validator edit for the rewording itself, the same
economy the `Step::Shape` amendment already banked once on this claim.

**`gate()` returns to `todo!()` at this change's own Phase 3, exactly as the
`Step::LldChecks` and `Step::Shape` amendments before it — the two
floor-order validators are red for that reason, not for a wrong answer.**
`gate`'s own body changes — its floor literal gains `Step::FreeMarks` — so
Phase 3 skeletons it back to `todo!()`, following this document's own
standing precedent ("A cascade into working code still needs `todo!()`," a
prior slice's own finding, already invoked twice above for the
`Step::LldChecks` and `Step::Shape` landings). Every call to
`plan(Phase::Seven, ..)` panics against that `todo!()` until Phase 6 restores
the real body, which is exactly the red state Phase 5 needs from
`phase_seven_runs_the_gate_in_order_packaging_every_publisher_at_once` and
`a_gate_with_nothing_to_package_names_no_package_step` once each is reworded
to expect `Step::FreeMarks` in its literal vector: not a wrong answer from a
half-finished skeleton, but no answer at all, which is what makes both
citable in this change's red set rather than merely edited alongside it.
`gate_job::job_step`'s own exhaustive match also gains `Step::FreeMarks`
(Behaviour, "The step," above) — delegating straight to `run_step`, the same
one-line addition `Step::Shape`'s own landing made there, and one this
change's Phase 4 makes alongside the floor edit rather than a phase of its
own, since `job_step` cites no claim this change adds or reworks.

### Cascade onto existing staged-set tests

Three more tests hard-code the Phase 7 staged set's exact contents, and
none of them is in this change's red set: each validates a claim this
change does not touch (`TheStopStagesBothCratesStagedPaths`,
`TheBumpsRootFilesJoinTheStagedSetAtPhaseSevenOnly`, and
`TheRegeneratedTraceDocumentsJoinTheStagedSetAtPhaseSevenOnly`, all
unreworded), so `check_red` — which reddens only claims added or changed
since the last gate — never asks Phase 5 to look at them, and nothing
about the red run itself would catch them going stale. Phase 5 edits all
three anyway, as bookkeeping outside the red set, so Phase 6 does not meet
any of them red at `Step::LibTests` for a reason no claim named.

`the_stop_stages_both_crates_staged_paths` (`policy.rs:2411-2419`) builds
its expected `at_seven` list by hand, `owner/docs/intent/trace.md` and
`app/docs/intent/trace.md` included, and asserts `staged_paths(&project,
Phase::Seven, &crates)` equals it once sorted. It needs
`owner/docs/intent/shape.md` and `app/docs/intent/shape.md` added beside
their trace counterparts.

`the_bumps_root_files_join_the_staged_set_at_phase_seven_only`
(`policy.rs:2451-2454`) asserts `staged_paths` for a single-member fixture
equals the literal `["src/hello.rs", "src/hello", "Cargo.toml",
"Cargo.lock", "docs/intent/trace.md"]`, in order. It needs
`docs/intent/shape.md` appended.

The regen validator's own second exact assertion (`policy.rs:2493-2494`,
inside `the_regenerated_trace_documents_join_the_staged_set_at_phase_seven_only`,
named already above under "The cascade onto the regen's own validator")
builds `at_seven` from `allowed`, the bump's two root files, and
`documents` — the trace documents alone — and asserts `staged_paths`
equals it. It needs the shape documents chained in beside `documents`, the
same edit its own paragraph above already names in different words; this
entry cross-references rather than repeats it, so a reader scanning this
list for "which tests change" finds all four staged-set tests in one
place.

### Cascade onto existing floor-order tests, a third time

**This change (2026-09-23, the shape half) cascades onto the same tests a
third time, plus the same claim's sentence a third time, plus a new test
mirroring the free-marks step's own.** `phase_seven_runs_the_gate_in_order_packaging_every_publisher_at_once`
(`mod.rs:2571`) and `a_gate_with_nothing_to_package_names_no_package_step`
(`mod.rs:2616`) each need `Step::ShapeCounts` inserted immediately after
`Step::FreeMarks` — before `Step::Package(…)` in the first, before
`Step::SyncCheck` in the second. `a_gate_with_nothing_to_package_names_no_package_step`'s
own regression guard (`mod.rs:2658`), which already reads
`(Some(&Step::FreeMarks), Some(&Step::SyncCheck))` as the package step's
neighbours, is reworded a second time to `(Some(&Step::ShapeCounts),
Some(&Step::SyncCheck))` — the fact it names becomes false the moment a
step lands between `Step::FreeMarks` and `Step::SyncCheck`, exactly the
reason it was reworded once already when the free-marks step itself landed
behind the package step; its own `assert_eq!` message literal is reworded
alongside the tuple, from "…between the free-marks step and `sync
--check`…" to "…between the shape-counts step and `sync --check`…," the
identical reasoning the free-mark half's own landing gives for keeping a
regression guard's own text accurate. The comment introducing that same
guard (`mod.rs:2646`, "…in its own place between the free-marks step and
`sync --check`…") carries the identical words and is reworded a second time
alongside it, for the identical reason: a comment that still named the old
neighbour once the test's own assertion no longer does would be exactly the
drift a regression guard's surrounding prose should not accumulate either.

`the_free_marks_step_runs_immediately_after_lib_tests_in_the_phase_seven_floor`
(`mod.rs:2799-2827`) is **unaffected**, by the same reasoning
`the_shape_step_runs_immediately_before_the_regen_step_in_the_phase_seven_floor`
already stood on for the free-mark half's own landing: it reads the
free-marks step's own position as adjacent to `Step::LibTests` behind it and
ahead of the package, sync, mutation and extra steps as a set — inserting
`Step::ShapeCounts` between the free-marks step and that set changes neither
fact, since `Step::ShapeCounts` is not itself a member of the set the test
checks. A new test, `the_shape_counts_step_runs_immediately_after_the_free_marks_step_in_the_phase_seven_floor`,
takes the identical form for the new step: exactly one `Step::ShapeCounts`
in the floor, immediately behind `Step::FreeMarks`, ahead of the package,
sync, mutation and extra steps as a set, and absent from every phase but
Seven.

`cargo_steps() -> [Step; 7]` (`mod.rs:3363`) is **unaffected**:
`Step::ShapeCounts` invokes no cargo, so it does not belong in the
fixed-size array and the array's own size does not change.
`every_cargo_step_is_locked`'s own second loop (`mod.rs:3369-3384`), over
the steps `args_of` answers with nothing, gains `Step::ShapeCounts` beside
`Step::FreeMarks` — the identical, now-third instance of the gap
`Step::Shape`'s own landing first left and closed for itself at its own
Phase 5.

`PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`'s
sentence (`spec.rs:116-121`) is reworded a third time, same name, still no
alias — a sentence edit is no rename — to read "…lib tests, free marks,
shape counts, then, only when the workspace has a publishing member, one
`cargo package`…," inserting "shape counts" in the one place the floor's own
order puts it. Its validator, already gaining `Step::ShapeCounts` in its
literal vector above, needs no second, separate edit for the wording
itself, the same economy the free-mark half's own landing already banked
twice on this claim.

**`gate()` returns to `todo!()` at this change's own Phase 3, exactly as the
`Step::LldChecks`, `Step::Shape` and `Step::FreeMarks` amendments before
it.** `gate`'s own body changes — its floor literal gains
`Step::ShapeCounts` — so Phase 3 skeletons it back to `todo!()`, following
this document's own standing precedent, invoked here for the third time.
Every call to `plan(Phase::Seven, ..)` panics against that `todo!()` until
Phase 6 restores the real body, which is exactly the red state Phase 5 needs
from the two reworded literal-vector tests and the new placement test, once
each expects `Step::ShapeCounts`: not a wrong answer from a half-finished
skeleton, but no answer at all, which is what makes all three citable in
this change's red set rather than merely edited alongside it. `gate_job::job_step`'s
own exhaustive match also gains `Step::ShapeCounts` — delegating straight to
`run_step`, the same one-line addition `Step::FreeMarks`'s own landing made
there — and one this change's Phase 4 makes alongside the floor edit rather
than a phase of its own, since `job_step` cites no claim this change adds or
reworks.

**No cascade onto the staged-set tests.** Unlike the shape pass and the
regen, this step and the free-marks step before it write nothing:
`Step::ShapeCounts` only reads `docs/intent/shape.md`, committed and
working, and answers a refusal or nothing. The three staged-set tests the
shape pass's own landing touched (`the_stop_stages_both_crates_staged_paths`,
`the_bumps_root_files_join_the_staged_set_at_phase_seven_only`, and the
regen's own validator's second assertion, all above under "Cascade onto
existing staged-set tests") are **unaffected** by this change for the same
reason `Step::FreeMarks` never touched them either:
`TheRegeneratedShapeDocumentsJoinTheStagedSetAtPhaseSevenOnly`
(`policy.rs:828-831`) already put `docs/intent/shape.md` in the staged set
at `Step::Shape`'s own landing, and nothing about a step that only *reads*
the document changes what is staged.

| Where the repeated-stop guard sits | `already_committed`, called in `gate_commit` right after `replaced_tip`, through one early-return `if let Some(hash) = … { return Ok(GateCommit::Committed(hash)); }` dropped into `gate_commit`'s existing body, before `undo_tip` | Inside `nothing_to_commit`'s own Phase 7 arm; inside `detached_gate`; as a fourth `GatePoll` variant read out of `gate_job::act`; an extraction of `gate_commit`'s own tail into a new `after_replaced_tip`, dispatched by a `match` instead of an `if` | `nothing_to_commit`'s Phase 7 arm asks nothing of the editing set by design and has no tip to reason about — folding the guard in there would give one leaf two unrelated questions. `detached_gate` and `gate_job::act` only run once a key exists, and the whole point of the guard is to never compute one for a repeat, so it must sit strictly earlier, where `replaced_tip`'s own answer is already in hand. The extraction was tried and measured, not merely reasoned about: `gate_commit` is already a leaf, not flow, and rule A charges a leaf once regardless of which F-rule it fails first, so the plain `if` costs nothing rule A was not already charging (`docs/intent/shape.md`'s own line for `gate_commit` moves from "under F3" to "under F1," arity unchanged at 4). Extracting into `after_replaced_tip` to make `gate_commit` a *flow* node instead would have cost more: rule V applies only to flow functions, and `gate_commit`'s own `message: &str` parameter is one of the eighteen names it denies — a brand-new, uncompensated finding the plain `if` never incurs (The design, above). |
| The repeat test's four observables | `integrity::checkout_is_clean`; the message's and the tip's own first line, both via `ending::subject_of`, the tip's read from `%B` not `%s`; and the running record's `key.head` naming the tip's own parent | `git write-tree` of the index after staging the editing set; a diff scoped to the phase's own editing set alone; comparing `Tip.subject` (`%s`) directly, without a record check | Staging to decide is itself a write, which every other leaf in this dispatch avoids by reading only. Reusing `changed_entries` adds no second `git status --porcelain` reader. Scoping to the editing set alone would read a checkout with unrelated dirt outside it as clean, trading a false negative (one extra, unneeded gate run) for a false positive (a stop that actually changed something silently answered as a no-op) — the wrong side of that trade. `%s` folds a wrapped multi-line first paragraph the way `ending::subject_of` does not, so comparing it against `subject_of(message)` would compare two different extractions of the same text; and a subject-only guard, without the record check, answers `Committed` for a rebased or amended tip this checkout's own job never produced (the PO ruling this row's fourth observable exists to satisfy). |
| Whether `gate_job::consume` also clears the running record | No — left exactly as it is, one unconditional removal of the result file alone; the record's survival is now load-bearing | Widening `consume` to remove the running record too, as defence in depth | Once `already_committed` sits ahead of the undo, nothing ever reads the stale record wrongly again on a genuine repeat, and a foreign live record is now a refusal, not a hang (Where the guard sits and what does not short-circuit, above). More directly: the guard's own fourth condition *reads* that record to tell a hook-produced commit from a rebase or amend that merely shares a subject — deleting it in `consume` would remove the evidence the guard depends on. `consume`'s own claim is one unconditional removal, no branch, and that removal must stay scoped to the result alone. |
| A repeated Phase 7 stop after its commit | A four-condition decision, `already_committed`, answers `Committed` with the tip's own hash immediately when the tip is replaceable, the checkout is clean, the subject matches, and the running record names the tip's own parent — running no undo, no poll and no restore | Detect and refuse the repeat as an error; ignore it and let the existing undo/poll/restore machinery run again every time; a three-condition guard without the record check | A repeat is not a mistake to refuse — the agent asked for exactly what already happened, and refusing it would leave the phase stuck. Running the machinery again is what the defect's own evidence shows failing: a stale running record with a dead pid restarts a phantom child that overwrites the passing job's own log with a one-line refusal. A three-condition guard answers `Committed` for a rebased or amended tip this checkout's job never gated, which is wrong for a different reason than the defect this section fixes. **Claims:** `ARepeatedPhaseSevenStopEndsWithCommittedAtOnceWithNoUndoNoPollNoRestore` and `ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged`, both new; `APhaseSevenStopAsksNothingOfTheEditingSet`, `AReworkedPhaseReplacesItsCommitRatherThanStackingASecond` and `TheReplacedTipIsUndoneBeforeTheBumpAndTheCheck` renamed to their `UnlessTheStopOnlyRepeatsIt` forms, each kept as a `#[deprecated]` alias under its old name. |

## Open Questions & Future Decisions

### Open

**(Answered below, and the answer is reading 1 — left here with its
alternatives so the choice can be reversed in one function.)**

**What a crate-root slice's directory is, for the path policy.** The policy
must stop spelling `src/<slice>` from the name (above), but `layout::slice_dir`
answers `src` for a crate-root slice, and `matches_any` admits everything under
an allowed directory. For `cargo-lid-rs` that is eight other slices' code. The
readings, none yet chosen, and this is the human's because it moves a
confused-deputy boundary rather than a path:

1. **`src` minus the module-slice directories that crate holds.** The layout
   already knows which members hold which slices, so the subtraction is
   answerable. Truest to "the slice is the crate"; makes the allowed set depend
   on how many slices a crate has, so a new module slice silently narrows a
   crate-root slice's permissions.
2. **Top-level Rust source only** — `src/*.rs`, no recursion — plus
   `src/lib.rs`. Simple, and it is what a crate-root slice's own code actually
   is once its module slices are excluded, but it forbids a crate-root slice
   any subdirectory of its own that is not a slice.
3. **Refuse the form outright**: a crate-root slice may not run phases 3-7
   until it is converted to a module slice. Honest and cheap, and it forces
   slice 18 to a Phase 0 answer (`lid-rs-shape` names a crate, so it would have
   to become a module of one).

**Chosen: reading 1.** It is not a trade against the other two so much as the
faithful definition — a crate-root slice's code is its crate's `src`, and
another slice's directory is that other slice's code, not this one's. The
objection raised against it (a new module slice silently narrowing a
crate-root slice's permissions) is the rule working: when code moves into a
slice of its own, it stops being the crate-root slice's to write. Reading 2
forbids a crate-root slice any subdirectory that is not a slice, which
`cargo-lid-rs` would fail today; reading 3 refuses a form the layout defines
and would force slice 18 and slice 23 to a Phase 0 rename apiece.

The defect blocks **two** of the remaining slices, not one: slice 18
(`lid-rs-shape`) and slice 23, whose document belongs at
`lid-rs-pipeline/src/lld.md`. Both are crate-root.

### Deferred
1. Worktree isolation per phase worker (see Decisions).
2. The workflow's Phase 8 path: with `lld/<slice>--<change>` settled, the
   precondition's "first phase without a commit" reading still counts only
   commits made on the branch itself, and a change branch cut from a merged
   `main` needs that reading to start at the branch point.
3. A documentation phase: the cascade a slice causes in README, CLAUDE.md,
   and the skill is no phase agent's to make under the policy; today it is
   the human's, or the main session's outside a LID phase.
4. A phase with nothing to do: on a Phase 8 edit whose layer 0 is already
   leaves, Phase 4 has no edit to make, and the stop hook's "nothing staged"
   refusal is the right answer to the wrong question. The workflow runs
   every phase; a phase that ends with a stop block saying so is today's
   path, and the session skips it by hand. Phase 7's own version of this
   shape is not deferred the same way — measured as its ordinary case
   rather than a rare one, it is fixed directly (Phase 7 asks nothing of
   the editing set; Decisions: "Whether the nothing-to-commit test still
   asks about Phase 7's editing set," above) — so this item stays scoped
   to Phase 4 alone.
5. `rust-analyzer` in `rust-toolchain.toml`'s components, so the LSP tool
   works for the reviewer without a manual install.
6. A floor that outgrows the watchdog: **closed**, not merely narrowed.
   "The gate runs detached" now detaches the *whole* plan — the floor,
   check 12, and `gate_extra` together, behind one job, one record, and one
   poll — which closes the concrete case this item recorded: three Phase 7
   workers killed inside the stop hook in one day, one of them making no
   edits, reading nothing, and running nothing. Detaching only check 12
   would have left a floor that grew past 600 seconds on its own — a phase
   landing enough claim groups at once, a slower test suite, a heavier
   `gate_extra` step — free to reach the same wall by a different step;
   that concern no longer applies, because no step of
   `phase-check 7`, however slow, ever runs inside a call either substrate
   is timing. What remains is observability, not correctness: a human or an
   orchestrating session polling mid-run sees only `Started` or `Running`,
   never which step is executing, and a hook that emitted progress while a
   step runs — so a live job reads as progress rather than silence to
   whatever is watching it — remains undone; it would now be a convenience
   for a session waiting on the result, not the fix this item was written
   to get. A rejected gate still runs a second full plan at the same
   wall-clock cost, but no longer inside a blocking call, so a rework no
   longer meets either substrate's limit on that account.
7. A Phase 8 edit that subtracts has no red run: the behaviour change
   *is* the shape change, so it lands at Phase 3 and every validation of
   it is green before Phase 5 writes one; such a Phase 5 is committed by
   hand with the reason in its body. A reword whose delta is observable
   has one, by the rule in Decisions: a leaf shared with claims outside
   the red set keeps its body, and Phase 5 writes or rewrites each
   red-set claim's validations to observe the delta — a companion path
   judged by the companion's table, a `--` name cut at the dash — so a
   validation that observed only what the reword kept is rewritten,
   since a red-set claim with a green validation fails the check. The
   check has two independent failure branches, not one (`red_verdict`,
   `phase/mod.rs:1688-1695`): a claim in the red set with no `#[validates]`
   test at all ("claim {c} has no `#[validates]` test"), and a validated test
   that passes before implementation exists ("test {} passes before
   implementation exists"). Every real case measured below trips the second
   branch — the test existed and was green — so a mechanism for this item
   judges a validated-but-green test, never an absent one. Measured over
   git history: 93 `phase 5:` commits exist across all branches, 22
   hand-made. That raw 24% overstates this item's own frequency — it folds
   in the pre-hook era, before phase agents existed to make the distinction
   meaningful, and post-hoc validator work that is not this case at all: a
   validator rewritten after a Phase 6 reordering, and validators added for
   mutants a real gate run found surviving. Counted from the phase-agent
   era on, about nine hand-made Phase 5 commits remain. Of those, four
   looked like this item's own case; only two are. Two, both on
   `lid-rs-macros`, were not unreddenable at all — their tests went red
   when run by hand — and were hand-committed only because `phase-check 5`
   could not run for that slice: it reported "no claim added since <base>"
   for a claim demonstrably added, because the claims-file resolution for a
   crate-root slice with a companion produced a path existing in neither
   revision. That was a separate defect, and it has since been fixed:
   `ACrateRootSlicesCompanionHeldClaimsFileIsTheCompanionsModuleSpecNotItsOwnCrateRootSpec`
   (`policy.rs:490`) now resolves a companion-held claims file correctly,
   and both hand commits predate the fix. A tooling bug masquerading as an
   unreddenable claim inflated this item's apparent frequency by half; the
   next person should re-measure rather than count hand commits. The two
   real survivors do not match this item's own wording, which is written
   about subtractions, and neither is one: a claim whose correct behaviour
   is the absent/default arm, already answered correctly by the Phase 3
   skeleton, so there is no `todo!()` for a validator to fail against (the
   `gate_extra` absent-arm claim); and a claim whose only witness is check
   12's mutation, not a `todo!()` — the code paths already existed, written
   for other reasons, so red means a mutant must die, not that a skeleton
   must panic (a `validate` drop-guard claim). This item's own framing
   describes neither, and a mechanism scoped to subtractions would have
   covered no case actually observed. Deferring on that basis: two observed
   cases, in two different categories, neither matching the item's stated
   framing, against a workaround that works and leaves its reason in git
   history where review can see it. What would reopen this: a third genuine
   case, or either category recurring often enough to be named as a
   category rather than argued case by case. One design constraint worth
   recording, because it is not obvious and was measured here:
   `#[lid(free)]` is the natural precedent for a per-claim mark, and it is
   invisible to this check. It is consumed at macro-expansion time into the
   `Spec` trait's `FREE` constant and never carried into the registry —
   `SpecMeta` (`lid-rs-macros/src/expand.rs:66-71`) records only name,
   file, line and claim, and `SpecRecord` (`mutants.rs:28-33`) only name
   and file. A similar mark would need a new field threaded through the
   registry dump before `check_red` could read it — a cost any future
   design here pays.
8. Running each check under an OS sandbox from the hook — no network,
   writes confined to `target/` — so the residue in Security posture is
   bounded by the tool rather than by the environment it is run in.
9. The join in `gate_commit` between its two sets — the nothing-to-commit test
   over the editing set, now asked before the undo, and the staged set as
   what a passing check stages — is observed at the two sets on a stopped
   tree, not as `hook_stop`'s verdict, for Phases 1–5: a stop that passes
   `checked` is the full gate on the fixture, which no unit test carries,
   so a `gate_commit` that read the staged set for both is a mutant no test
   kills and none cargo-mutants generates there. **Closed for Phase 7**:
   `gate_job::poll` is exactly the seam this item was waiting for — a
   fixture writes a `Running` or `Done` record under the key a Phase 7 stop
   will compute, and the stop is driven past a stubbed check without
   running the gate at all, which is how this section's own validations
   work (This section's own red set, above). What still stands is Phases
   1–5, where `checked` remains an unstubbed subprocess call and the join
   is observed only at leaf level.
10. An extra step has no catalog entry and no report. The pipeline's catalog
    fixes each command's inputs, report, and exit code; a workspace's own step
    is outside that vocabulary, so `cargo lid-rs catalog` neither names it nor
    writes a report for it, and its failure reaches a reader only as the
    check's output. A catalog entry per configured step is the shape that
    would close this, and it needs a name the project supplies.
11. Scoping a detached refusal to the failing diff rather than a fixed-size
    tail. `gate_job::bounded_output`'s last-8-KiB bound (A `Done(Err(..))`
    must not carry what the file already holds) is deliberately generic
    across every step of the plan; a bound tied to what actually changed —
    the newly surviving mutants alone, the specific denied lint's own block —
    rather than a fixed byte window is undesigned, and this section does not
    build it.
12. `references/discipline.md` rows tagged Phase 2 for the two forced-edit
    refusals — the declaration and the validator rename — so
    `refusal_reason`'s existing mechanism has a row to quote for each.
    Today's refusal text (Forced edits, above) states what each should say
    without adding either — the documentation cascade does, the same seam
    Deferred item 3 already names.
13. Whether a private `mod spec;` (no `pub`) would still let the crate's
    other modules cite the slice's claims. This document treats `pub` as
    the whole of the forced form on precedent alone — every existing
    declaration in this workspace is `pub` (grepped for `^pub mod spec;$`
    and, separately, for a bare `^mod spec;$`, which finds none): twenty
    non-template declarations, one per slice, with no exception, plus one
    more in `cargo-lid-rs/templates/lib_footer.rs`, a template `init`
    writes into a new slice rather than a slice's own declaration — and
    does not derive it from Rust's own visibility rules or
    from how the registry actually discovers a claim. Settling it is
    unlikely to change the forced form; it would turn a precedent into a
    reason.
14. A claim whose only validators live outside the seats Forced edits
    widens has no path through that section's mechanism at all —
    `SyncMirrorsEveryArtifactTheDependencyShips`, a `phase`-slice claim
    validated entirely in `sync/mod.rs`, and an `init`-slice claim validated
    in `project.rs` (already the human's file, above) are both real cases,
    not hypothetical ones. This is not merely observed but structural, and
    the reason is the **seat**, not this section's staging check: `allowed_paths`/
    `admits_file` never admits a foreign slice's directory for editing, for
    either table, own or companion — `SliceCode::under_another_slices_dir`
    (`policy.rs:384-386`) is the test that refuses it, for the editing
    question, exactly as it always has. `forced_edit_scope` reading a
    foreign file (it now does, for exactly the reason the Decisions row
    "What the forced-edit rule's scope is, exactly" rejects a third
    clause that once excluded it) grants that file no path to repair: the
    write itself is refused before this section's own rename rule is ever
    asked to admit anything. Widening a phase's seat to include another
    slice's module is exactly the confused-deputy door this document
    already keeps shut (`allowed_paths`, above), so this is not a gap the
    staging check could close by reading less — reading a foreign file
    grants it nothing either way — it is a gap only a wider **seat** could
    close, and a wider seat is the door this document keeps shut for good
    reason. A Stage 3.5 mark-drop for such a claim remains a hand
    commit, same as today, until `cascade-seat` or a later slice designs a
    mechanism that does not require guessing which other slice's files
    might hold the validator — naming which files cite a claim is exactly
    the resolution constraint 2 reserves to the registry, which is why
    Forced edits does not attempt it here.
15. A rename whose old name survives in a doc comment or an intra-doc
    link. `is_forced_rename_line` and `cargo check --all-targets` both pass
    such a rename — the old name in prose is not a function declaration and
    resolves nothing check 14 or the borrow checker cares about — but the
    gate's own `-D rustdoc::broken_intra_doc_links` (Phase 7, README §4.5)
    fails on it, and by then the line that would fix it is a doc comment,
    not a function declaration, so it is not a line this section's rule
    admits at all. An agent mid-Stage-3.5 is left holding a gate failure it
    has no forced-edit path to repair, on a file outside Phase 2's row it
    cannot otherwise touch. Not solved here: closing it needs either a
    third forced form (a doc-comment-line edit, judged by some rule this
    section does not have) or `cascade-seat`'s own diagnostics-driven
    mechanism, since `cargo doc`'s own broken-link report is exactly the
    kind of fact only a second tool run can enumerate.
16. A confirmed defect in `lld_review::matches`
    (`cargo-lid-rs/src/lld_review/mod.rs:1053`), found while drafting this
    amendment and not to be fixed here — `lld_review` is outside Phase 1's
    row. `matches` takes a Shape row's type qualifier from
    `fragment.path.first()`; its own doc comment (`:1043-1045`) states the
    reasoning that makes this wrong: "A lowercase first segment is a
    module, which the reading carries no function under, so it narrows
    nothing and the fragment is matched by name alone." For a three-segment
    path `module::Type::function` — this section's own first draft of the
    Shape row below named `policy::ChangeKind::of` — the first segment is
    the lowercase module name, not the type, so the type the row actually
    names (`ChangeKind`) is never consulted and the row is matched by
    function name alone. That is both a missed check (the row is never
    agreed against the function it names) and a false binding (it bound
    instead to the unrelated `Replaced::of(Tip) -> Result<Self, String>`,
    which happens to share the name `of`). The row below is written as
    `ChangeKind::of`, without the module prefix, which takes `matches`'s
    other branch (`owner_is(declared, "ChangeKind")`) and agrees correctly.
    The fix belongs to `lld_review`, not to this slice: take the last
    segment before the name, not the first, when a path has three or more
    segments.
17. Whether check 13 must run at Phase 2's own stop, or whether reaching it
    one phase later, at Phase 3's, is soon enough. All four of the
    module-slice cascades this workspace has actually landed —
    `04f1388` (trace), `5ff506c` (vocab), `705ab1b` (outcome), `ccb7390`
    (validate) — hand-land the parent's `pub mod <slice>;` between Phases 2
    and 3 for exactly this reason, but not all four give the same argument
    for it, checked against each commit message directly rather than
    assumed uniform: `04f1388`, `5ff506c` and `ccb7390` read nearly
    verbatim — letting Phase 3 write it (its row already carries
    `src/lib.rs`, `policy.rs:494`) means a claim check 13 would reject is
    discovered only once a skeleton is already built on it. `705ab1b` gives
    a related but distinct reason instead: Phase 2 owns the claims file,
    and re-running Phase 2 to fix a rejected claim cannot be done once
    Phase 3 has already written code on top of it, because "its hook
    refuses to commit while a file outside its paths is dirty" — a
    process constraint on *fixing* the rejection, not a claim about *when*
    the rejection is discovered. Commit `8c6e585` ("phase 3: skeleton for
    catalog") shows the alternative is not hypothetical either — it made
    exactly this edit inside an ordinary Phase 3 commit, for a slice whose
    claims happened to hold. Nothing in this document settles which of the
    two is the methodology's default; both are observed, neither is
    designed.
18. Splitting a whole-ordered-list claim, such as this section's own
    `PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish`,
    into one claim per step, so that inserting a step renames nothing (or
    renames only the neighbours whose position moved) instead of growing
    the whole-list claim's own name by a clause every time the list
    changes. Not costed: how many claims the split creates for a floor this
    size, whether check 14's naming rule still reads cleanly against a
    validator asserting one step's place among many rather than the list
    once, and whether a per-step claim can state "runs before/after" at all
    without silently reintroducing the whole list as an ordering nothing
    then declares in one place. This change accretes the one whole-list
    claim's name instead ("The name accretes, and that is accepted,"
    above), leaving the split's cost unmeasured for the next reader who
    proposes it.
19. The alias-accretion cost this section's own reversal accepts rather than
    solves ("Both aliases are kept," above): an ordered-list claim renamed on
    every edit to the list it asserts accretes one `#[deprecated]` alias per
    rename, with nothing yet removing any of them — observed twice in two
    days on this file's own phase-7 order claim (the 0.3.13 rename, then
    this one). `cascade-seat` ("The line this draws," above) already owns
    the general fix — deleting an alias no citation names any more, answered
    from `cargo check`'s own diagnostics or a citation count taken after a
    rename, not from a grep run once by a phase document's author — and this
    change leaves that fix uninvented rather than narrowing it to this one
    claim's case.
20. Whether `phase-check 7`'s new failure mode — off a non-`lld/` branch
    with no `--slice`, failing before any step runs rather than running the
    floor with `slice: None` — should carry a claim of its own ("Phase 7
    thereby requires a resolvable slice," above). It is decided here and
    gated by no validation: nothing drives `plan(Phase::Seven, ..)` or
    `gate()` with no slice and asserts the failure `run_step`'s existing
    `Step::LldChecks` arm now produces, so a later change reintroducing the
    rejected silent-skip alternative would break no test in this workspace's
    own suite. Left for whoever writes that claim, rather than manufactured
    here for a fact this section merely exposes.
21. Whether CI could ever carry `Step::LldChecks` ("Two copies checked and
    found to need no change," above). `.github/workflows/gate.yml` runs its
    seven steps directly and holds no `lld/<slice>` branch to resolve one
    from, so `lld-check` cannot run there today. A whole-workspace document
    check — every slice's LLD checked at once, needing no branch-derived
    slice — is what closing that gap would need; nobody has designed or
    costed it, and this change does not attempt to.
22. **Closed by "Bounding the synchronous channels" (above), with one
    narrower question spun off as Deferred item 25 rather than answered
    here.** The synchronous check path hands `refusal_for` its output
    whole, unbounded by anything like `gate_job::bounded_output` — only
    Phase 7's detached poll, `poll_refusal` (`mod.rs:821`, corrected here
    from `739`, which this same amendment's own source had already moved
    past — verified against the checked-out tree rather than trusted, the
    discipline Deferred item 23 names for exactly this mistake), routes
    through that bound. The only other `refusal_for` caller is `checked`
    (`mod.rs:1231-1241`, corrected here from `1146-1155` the same way),
    which still runs `phase-check <n>` as a
    subprocess, concatenates its whole stdout and stderr at line 1239,
    and hands that text to `refusal_for` unbounded at line 1240 — one
    call site, named exactly, not "every synchronous call site." Measured
    on this tree, not assumed: `phase-check 3`, run after changing
    `Project::root`'s signature to `root(&self, _extra: bool)` — 47 call
    sites, 45 rustc errors — produced a 29,389-byte (~29 KB) capture, the
    worst case found; a narrower break, changing
    `Project::library_members`'s return type from `Vec<String>` to
    `Result<Vec<String>, String>` (3 call sites, 7 errors), gave 5,212
    bytes; `phase-check 5` on the same 47-call-site break gave 29,457
    bytes, because its own registry-dump subprocess inherits the same
    untruncated compile-error dump — so the size tracks how many call
    sites a broken signature touches, not which phase is running, and
    carries no bound tied to the phase number. The other Phase 5 failure
    shape does not inflate it at all: a `todo!()` that reddens roughly two
    dozen tests through one shared fixture produced zero bytes and an
    exit-0 pass, since the red check reports only pass/fail by name for
    the red set's own claims and discards whatever the test binary wrote.

    The 1.3 MB capture that killed a Phase 7 worker (Crossing the process
    boundary, above) is not a contrast to this gap but an instance of it:
    at the time, Phase 7's own check still ran through this same
    `checked`, unbounded exactly as it remains for Phases 1-5 today, and
    this section is what moved Phase 7 off it. So the shape is proven
    harmful, not merely feared — what is unproven is whether the
    remaining phases' own payloads, compile-error dumps rather than a
    whole gate's output including the mutation step, can still reach that
    magnitude; the measured 29 KB is a margin for those phases
    specifically, against the one case actually measured, not evidence
    the shape is safe in general. It has no hard ceiling of its own,
    because call-site count has none; what should reopen it is a change
    to an item with hundreds of call sites, or one cascading into a trait
    or derive with many implementations.

    Closing it is not a routing change. `bounded_output(project, key,
    output)`'s closing line names `result_path(project, key)?` for
    whatever the tail cut off, and only the detached child's `run_plan`
    ever writes that path, through `write_outcome` — a synchronous
    `checked` has no `JobKey` and nothing written anywhere its own
    capture could be recovered from, so handing it straight to
    `bounded_output` would produce a refusal whose closing line names a
    file that was never written, pointing a reader at nothing. Closing
    this gap needs a decision `bounded_output` does not supply — where,
    if anywhere, a synchronous check's whole capture would live: a file
    the hook itself writes before truncating, a bound with no closing
    line at all and an accepted loss of the remainder, or some other
    stand-in — and only the tail-and-header *technique* carries over, not
    the mechanism whole. That makes this item more expensive than its one
    call site suggests, which is part of why it is deferred rather than
    fixed alongside this change.

    Named out of scope when this item was first written, closed instead
    by the same later change: `clippy_output` (`mod.rs:1275-1287`,
    corrected here from `1190-1201`) captures a whole-workspace `cargo
    clippy --all-targets -- -D warnings`, and `hook_post_edit` hands its
    result to the agent as `additionalContext` on every edit, not once at
    a stop — a different, already-unbounded channel, at a much higher
    frequency than any refusal. "Bounding the synchronous channels"
    (above) answers the routing question this item's own third paragraph
    left open — where a synchronous check's whole capture would live with
    no `JobKey` to write one under — by not writing it anywhere: `checked`
    and `clippy_verdict` both now hand their callers `gate_job::
    bounded_text`'s answer, which keeps a head and a tail with an elision
    marker naming the cut byte count between them rather than a bare
    fixed-size tail, and accepts the elided bytes as gone rather than
    spilling them to a file no `JobKey` exists to address. That acceptance
    is examined, not assumed (What the agent loses, above; Decisions:
    "Whether the two channels need a spill file for what `bounded_text`
    elides," below) and is not this item's own closing word: Deferred item
    25 (below) is what reopens it if a real case, rather than a symmetry
    argument, ever shows an elided middle costing a fix.
23. **This document states a false premise, in four passages, and the
    source it describes states the same premise once more: that Phase 6
    has no commit of its own.** It has one routinely. The right instrument
    to show that is not `--grep`: `git log`'s pattern matches over the
    whole commit object under `REG_NEWLINE`, so `^` anchors to the start
    of every line the object holds, not only the subject — `--grep='^phase
    6:'` would also match a body line that happens to start that way,
    exactly the hazard `gate_base`'s own doc comment already names for the
    identical `^phase 7:` case: "the subject alone is matched: `--grep`
    would also match a body line that starts with the tag" (`mod.rs:1642-
    1643`). The sound instrument reads `<hash> <subject>` pairs and
    filters on the subject field alone, the way `gate_base` itself does:
    `git log --all --format='%H %s'`, filtered to subjects whose text
    actually begins `phase 6:`. Run that way, the count is unchanged —
    twenty, across every branch this workspace has ever cut, and all
    twenty genuine — two of them standing on `main` today: `a6df25f`
    ("phase 6: leaves for claim") and `62f05ae` ("phase 6: leaves for
    validate"). The `claim` slice shows the two-commit shape working end
    to end, not merely existing: a real `phase 7:` commit, `7b1ea4b`, is
    reachable from `a6df25f` with nothing between them but documentation
    and Phase 8 migration work — a `phase 6:` commit genuinely preceded
    and was gated by its own slice's `phase 7:`. And the change
    immediately before this one made its own Phase 6 a hand commit for
    the first time under a name this repository had never used that way
    before: `fbd6ad0`, on the previous branch, squashed into `59a1381` at
    the very tip this amendment branches from, whose own commit body
    states the reason plainly — "Phase 6 lands the leaves as a hand
    commit, so by the time Phase 7 runs there is nothing left for its
    agent to edit."

    Exactly four passages in this document asserted the false premise
    directly, all four corrected by this amendment: `phase-check <n>`
    (above), The phase agents (above), Phase 7 asks nothing of the
    editing set (above), and What the commit body carries (above). One
    doc comment in the source this document describes states the same
    premise and is not corrected here: `mod.rs:44-45` — "A phase with a
    commit of its own and a check attached — the closed set. Phases 0, 6,
    and 8 have no commit (skill, working state) and no check." — sits
    directly above the very enum this amendment's claim gates. It is
    prose, not behaviour: no check compares it against the claim it
    stands beside, so leaving it uncorrected fails no gate, but leaving a
    corrected claim's own doc comment reading "no check" beside a Rust
    comment on its own implementer reading "no commit" is the same
    incoherence tenet 1 exists to close, one level down. No phase of this
    change admits it: Phase 2's own row is the claims file alone (Forced
    edits, above), not the code the claim implements, and — as the next
    paragraph states in full — no phase of this change has any other edit
    to make. Correcting `mod.rs:44-45` is therefore a main-session
    `docs:` hand commit, the
    same seat that already corrects `lld_review/lld.md` and
    `catalog/lld.md` after this file's own Phase 7 (Decisions:
    "`lld_review/lld.md`'s Deferred item 3, which this change makes
    false," above) — named here as the work list this item leaves behind,
    not discharged here. Beyond these five, the task that opened this
    amendment found the premise stated in fifteen places across the
    `phase` slice's own documents; this amendment audits and corrects
    only `phase/lld.md` and names `phase/mod.rs`'s one instance — the
    remaining locations, presumably spread across README, the skill,
    CLAUDE.md, `references/discipline.md`, and the agent files, are not
    enumerated or corrected here, and belong to the documentation cascade
    this document already has a category for (Deferred item 3, above).

    **The premise is false; the conclusion it was written to support is
    not, and this amendment corrects only the premise, in place.**
    `PhasesWithoutACommitHaveNoCheck` (`spec.rs:9-13`) keeps its name
    (Decisions: "What `PhasesWithoutACommitHaveNoCheck` should say, now
    that 'no commit of its own' is the corrected premise," above, and the
    governing precedent it cites, "The companion seat's claims file,"
    above) and still holds exactly as before: `phase-check 6` is still,
    and remains, an error. What changes is *why*. Not because Phase 6
    lacks a commit, which the paragraph above shows it plainly does not
    lack, but because Phase 6 has no **check** and no **stop hook** of
    its own to run one — exactly what `TryFrom<u8> for Phase`'s own error
    text already says today ("phase {other} has no check of its own,"
    `mod.rs:76`), and exactly what this document's prose, in the four
    passages above, did not. Tenet 1 governs the correction's shape —
    "the spec follows reality it failed to predict" — so this is a
    documentation bug, fixed in the documentation, not a behaviour change
    fixed in the code. This Phase 1 commit edits only this LLD. The
    change as a whole needs two more: Phase 2, correcting `spec.rs:9-10`'s
    doc comment in place, and Phase 7, the gate — no `struct` line is
    added or renamed, so there is no red set entry, no Phase 3 skeleton,
    no Phase 4, and no Phase 5 red run for this claim, and `mod.rs`'s own
    doc comment is corrected separately, by hand, as the paragraph above
    states. Nothing here needs the seat question below settled first.

    **What is load-bearing, and what is merely prose — and this is the
    reason the correction is safe.** `gate_base` (`mod.rs:1645-1652`),
    `mutation_base` (`mod.rs:1660-1665`) and `red_set`
    (`mod.rs:1629-1638`) all key off one fact alone: a commit reachable
    from `HEAD` whose subject *starts* `"phase 7:"` exists
    (`gate_base`'s own `subject.starts_with("phase 7:")`, `mod.rs:1650`)
    — nothing downstream of that call ever reads what the commit's diff
    contains. A `phase 7:` commit that carries only a version bump, as
    twelve consecutive releases have (Phase 7 asks nothing of the editing
    set, above), gates a slice exactly as one that also carries the
    leaves would. Two passages above — The phase agents, and Phase 7's
    own worker keeps doing what it always did (The gate runs detached,
    above) — went further than the false premise and conflated that fact
    with a second, different one: that the leaves themselves arrive
    *inside* the `phase 7:` commit, because Phase 7's agent is read as the
    one that writes them. Both are corrected by this amendment, to state
    that reading as the ordinary case rather than the only one. That
    second claim is a fact about which commit a slice's code happens to
    land in; the first is a fact about what the gate's own bookkeeping
    reads. The first is load-bearing; the second is not, and was never
    true in general even before this amendment — a `phase 6:` commit can
    and does carry the leaves instead, with `phase 7:` left to gate a
    tree that was already complete when its own agent's turn began.
    Nothing this document's checks depend on needed the second, false
    claim to hold, which is what makes correcting it a doc fix and not a
    design change.

    **The seat question is explicitly out of scope.** Whether Phase 6
    should become a formal `Phase::Six` variant — with its own check, its
    own stop hook, and its own agent file — is a separate design question
    this amendment does not answer: correcting the premise does not
    require deciding it, since the corrected behaviour (`phase-check 6`
    fails, naming the phases that have one) holds exactly as well under
    today's shape as under a future one that gives Phase 6 a seat.
    Fifteen concrete edit sites — a count independent of the two above,
    about what a seat would cost rather than about where the premise was
    stated — are what giving it one would touch, measured here so that
    later decision starts from evidence rather than a guess: the `Phase`
    enum (`mod.rs:48-61`); `CHECKED_PHASES` (`mod.rs:29`); `TryFrom<u8>
    for Phase` (`mod.rs:63-79`); `nothing_to_commit`;
    `subject_version_matches`; `detached_gate`; `plan()`
    (`mod.rs:1335-1343`); `policy::number_of` (`policy.rs:875-884`);
    `own_table`/`companion_table` (`policy.rs:518-543`, which today
    groups `Phase::Five | Phase::Seven` as one match arm each and would
    need a third arm apiece); the forced-paths match (`policy.rs:708-
    710`); the `Lid-Rs-Phase` trailer's closed set (What the commit body
    carries, above); the synced `references/discipline.md` table; a new
    `lid-rs/agent/lid-rs-phase-6.md` plus its `.claude/agents/` mirror
    (neither exists today — verified by listing the directory); `sync
    --check` and whatever spawns per-phase agents; and the documentation
    cascade every one of the other fourteen sites would trigger across
    README, the skill, and CLAUDE.md. One consideration worth recording
    as live rather than concluded, because it cuts against the seat
    question's own obvious framing: the gate has already moved off the
    Phase 7 worker and onto the orchestrating session, so the Phase 7
    *agent's* seat — asking nothing of the editing set, delivering only a
    verdict a detached job actually computes (Phase 7 asks nothing of the
    editing set, above) — may be the more vestigial of the two, while
    Phase 6 is the seat doing the work an agent would actually need to
    do. The change that landed immediately before this one had both
    Phase 6 and Phase 7 committed by hand, for two different reasons;
    that is some evidence for this reading and none against it, but it is
    evidence, not the decision.

    **A prediction this amendment's own first draft made, now moot.**
    That draft proposed renaming `PhasesWithoutACommitHaveNoCheck` to
    `PhasesWithoutACheckOfTheirOwnAreRefused` and predicted, by the rule
    this document already learned once (Deferred item 7, above), that a
    reword with no observable behavioural delta could not be driven red:
    `red_verdict` (`mod.rs:1772-1779` — corrected here from `1688-1695`,
    the first draft's own citation, which named a line the source had
    already moved past; verified directly against the checked-out source
    rather than trusted) has exactly two failure branches, "claim {c} has
    no `#[validates]` test" and "test {} passes before implementation
    exists," and every real case Deferred item 7 measured tripped the
    second, never the first, because the claim's validator already
    existed and was already green. The first draft predicted the same
    would happen here, since `PhasesWithoutACommitHaveNoCheck`'s existing
    `#[validates]` test (`mod.rs:2103`) already drives `phase-check 6` and
    asserts the true behaviour under the false name, and read the
    resulting hand-made Phase 5 as a third genuine case of Deferred item
    7's category. That prediction was sound *conditional on the rename*,
    and is moot now that the rename itself is refuted (Decisions: "What
    `PhasesWithoutACommitHaveNoCheck` should say, now that 'no commit of
    its own' is the corrected premise," above; "The companion seat's
    claims file," above, is the governing precedent): there is no rename,
    therefore no new `struct` line, no red set entry, no Phase 3
    skeleton, no Phase 4, and no Phase 5 red run for anything to predict
    an outcome of. Deferred item 7's count of genuine cases stays at two.

24. **A claim whose name itself embeds a false premise cannot be corrected
    by the in-place rule "The companion seat's claims file" (above)
    establishes, because correcting the name is exactly the rename that
    rule forbids.** `PhasesWithoutACommitHaveNoCheck` keeps that name
    after Deferred item 23 (above), even though its own corrected doc
    comment now says the opposite of what the name asserts: a check, not
    a commit, is why `phase-check 6` fails, and the struct's own
    identifier still reads as if it were the latter. This is not
    cosmetic. A claim's name is what a reader sees at every citation site
    without opening the doc comment at all — three in this crate today
    (`mod.rs:47`, `mod.rs:67`, `mod.rs:2103`), plus the definition itself
    (`spec.rs:13`), four appearances of the name in source — and this
    document's own false-premise defect (Deferred item 23, above) spread
    in part because the name itself asserted it beside every one of those
    sites, not only because the surrounding prose did. Renaming would fix
    exactly that, and is exactly what "The companion seat's claims file"
    (above) already forbids: a rename puts the claim in the red set, and a validator
    already exercising the true behaviour is green on arrival there,
    which the red check refuses and no phase can then make red (Deferred
    item 23, above, is this amendment's own instance of the trap). Every
    future claim whose name turns out to state something false — not
    merely imprecise, but false — meets this same wall the moment its
    behaviour is otherwise unchanged: the in-place rule is right about
    the text, and has nothing to say about the identifier the text sits
    beside. Not solved here: closing it needs either a way to redden a
    name-only change without reddening behaviour (a check-14-shaped
    mechanism that treats a rename backed by a byte-identical validator
    as its own, smaller red set), or an accepted convention that a false
    name is a documentation defect too and is corrected in place exactly
    like the prose beside it — which would mean two claims, briefly, at
    two different times, sharing one identifier's worth of meaning across
    git history, a cost this document does not measure because no reader
    has yet had to pay it.
25. Giving the synchronous channels — `checked` and `clippy_output` — a
    spill file of their own, so what `gate_job::bounded_text` elides is
    recoverable rather than gone (Bounding the synchronous channels,
    above; Decisions: "Whether the two channels need a spill file for
    what `bounded_text` elides," above). Not built, and not because it is
    hard to name: it would need a key with no natural identity today, a
    file location, a write on every call whether or not it fails, and a
    cleanup policy nothing currently owns — a `JobKey` names a checkout, a
    tip, a base, a slice and a fingerprint because a detached child
    outlives the call that started it and a later poll must find it
    again, and neither `checked` nor `clippy_output` outlives its own
    call at all. Deferred on the size evidence alone, which is
    asymmetric between the two channels rather than uniform: the per-edit
    channel has a demonstrated case, 12,606 bytes, measured against the
    same 15-call-site break this section measures throughout, two orders
    of magnitude below the 1.3 MB capture that is this shape's only actual
    incident; the per-stop channel has no demonstrated case reaching the
    bound at all — the same break gives it 1,745 bytes, comfortably under
    — and rests only on an older, unreproduced 29 KB figure from a
    different, 47-call-site break (Deferred item 22, above), carried as
    what it is rather than as fresh evidence. Both channels are still
    deferred together, because both are unbounded by construction
    regardless of which one has shown a case today; only the *urgency* of
    either is asymmetric, not the underlying gap. Not deferred on a rerun
    argument, which does not survive scrutiny: `gate_job::bounded_text` is
    a pure function of the text it is given, so a rerun that reproduces
    byte-identical input elides the identical bytes — a repeat of the same
    sample, not a second one — and the two channels do not even share a
    trigger to rerun on the same turn, since `clippy_output` runs only
    from `hook_post_edit` and `checked` only from a stop hook, so at most
    one of the two fires per turn. What would reopen this, stated so the
    construction can actually distinguish it from an agent that is merely
    stuck for an unrelated reason: a reproduced case where the per-edit
    channel's own raw capture is shown, after the fact, to have had its
    fix sitting in the elided middle — not a prediction that one might
    exist, and not an agent failing repeatedly, which this construction
    cannot tell apart from ordinary difficulty — or a break whose
    call-site count is measured in the hundreds rather than the tens or
    dozens seen here, the same threshold Deferred item 22 (above) already
    named for reopening the bound's own size.
26. `gate_job::bounded_output`'s own header is unbounded by construction,
    not by anything the function itself enforces (Bounding the
    synchronous channels, above, "A related exposure this section does
    not close"). `boundary = output.find(FAILURE_MARKER).map_or(0, |at|
    at + FAILURE_MARKER.len())` caps nothing of its own; a match found
    late in `output` would carry an arbitrarily long header into the
    result, unbounded the same way the two channels this amendment closes
    were. It is safe today only because `execute_with`'s own fixed format
    string, `"{step:?} failed: {e}"`, places the marker a couple of dozen
    bytes in — a fact about the string that builds the input, not about
    the function that claims to bound it. Found while drafting this
    amendment, adjacent to what it does fix, and not fixed here:
    `bounded_output` sits outside this change's own row, since no phase of
    this change edits it beyond widening the `last_bytes` signature it
    already calls, and capping `boundary` would be an edit to a mechanism
    a previous, already-gated change shipped, the same reason Deferred
    item 11 narrows a different aspect of `bounded_output` without fixing
    it there either. What would reopen this: a step whose own `Debug`
    representation is not a short, fixed name — `Step::Extra(Vec<String>)`
    is the one variant already carrying data, and its own `Debug` output
    grows with the entry's own word count, which is configuration
    (`gate_extra`), not agent-controlled input, but is the one existing
    path by which this item's theoretical exposure could stop being
    theoretical without a code change at all.
27. The freshness test and the ignored `regen` test themselves —
    `intent_graph!()`'s own emission — are the `graph` slice's, not this
    change's (`lid-rs/src/trace/lld.md`'s own Open Question 1, second
    reading, chosen here). Until that slice lands, `Step::Regen`
    finds nothing to run and every leaf this change adds is exercised
    with an empty answer. With this change already landed, though, that
    slice needs no hand commit at all: its own Phase 7 stop runs the
    regen step this change adds, which writes all five documents at once, and
    `regenerated_document_paths` (widened to `project.library_members()`,
    Decisions: "Which crates' documents join the staged set," above)
    stages every one of them alongside the macro's own code — zero hand
    commits, the five documents riding that slice's ordinary phase
    commit through the machinery landed here. This supersedes
    `lid-rs/src/trace/lld.md:466-471`'s own plan, a hand commit following
    the generator, written before any hook-side regen existed and so
    with no other route to the tree open to it.
28. A scaffolded project's own `docs/intent/trace.md`. Once the `graph`
    slice lands, `cargo lid-rs new` yields a project whose first `cargo
    test --lib` fails the freshness test until a regen has run once —
    `repair_message` names the exact invocation, and that project's own
    first Phase 7 self-heals it through the gate's own `Step::Regen`,
    the same step this change adds — not through a function in the
    hook, since none remains. Belongs to the `init`
    slice, which owns the scaffold `cargo-lid-rs/templates/lib_footer.rs`
    writes.
29. The catalog's `regen` row. Marked Unbuilt on the libtest-JSON
    deferral (`catalog/mod.rs:219-220`), which is a category error this
    change does not fix: `regen` is a test, not a subcommand, so the
    deferral's stated reason — no report to parse — does not obviously
    apply to `Step::Regen`, a step whose job is writing a file rather
    than reporting findings. Worth re-reading when the catalog's
    dispatch lands; not this change's document to correct.
30. The regen step's own marginal cost, once the `graph` slice lands, is
    unmeasured — a narrower obligation than this item once recorded, and
    the narrowing is the reversal's own point, not a rewording of it.
    Under the retired reading, `regenerate_trace_documents` ran
    synchronously inside `gate_job::start`, ahead of the detached child —
    it added to the hook's own blocking work, not to the plan "The gate
    runs detached" already moved off the 600-second watchdog (above),
    and the whole `cargo test --lib --locked` build the regen invoked was
    the unmeasured cost, paid a second time on top of `Step::LibTests`'s
    own identical build inside the child. `Step::Regen` inverts that: it
    sits inside the same detached child as `Step::LibTests`, immediately
    ahead of it, invoking the same `cargo test --lib --locked` build with
    only `-- --ignored regen` appended. Run back to back in the same
    process against the same unchanged tree, the second of the two
    invocations finds cargo's own incremental build already current and
    pays no compile cost of its own — whichever of the two runs first
    (`Step::Regen`, in the floor's own order) pays the shared build once,
    and `Step::LibTests` immediately after it reruns against artifacts
    already fresh. The build is no longer paid twice; what remains
    unmeasured is narrower — `Step::Regen`'s own marginal cost is the
    test *run* `-- --ignored regen` selects and the documents it writes,
    not a second build, and whether that marginal cost adds meaningfully
    to the floor's own measured length is still unknown. It stays
    unmeasured for the same underlying reason as before: `--ignored
    regen` matches no test until the `graph` slice exists, so there is
    nothing yet for the step to regenerate. Worth measuring at the first
    real Phase 7 this step actually regenerates something in, the way
    this document already measures its other synchronous channels
    (Bounding the synchronous channels, above) — kept open because the
    measurement is real, just considerably smaller than the one this
    item originally recorded.
31. **Resolved by the reversal** (Decisions: "Where the trace regen
    runs," above). **The regen's own invocation carried no claim, and
    that asymmetry was recorded as deliberate but temporary.** Phase 2
    had derived two claims and raised the question of whether a third
    belonged on `regenerate_trace_documents`'s invocation itself —
    `cargo test --lib --locked -- --ignored regen` at the workspace root
    — noting that the bump's analogous invocation *is* gated, by
    `TheBumpUpdatesTheLockForTheMembersAloneOffline`. That asymmetry is
    closed outright, not merely contained: once the regen is
    `Step::Regen`, its invocation is `args_of`'s own answer for that
    variant, and `EveryCargoStepIsLocked` — already asserted of
    `args_of` — covers it the same way it covers every other step's,
    needing no new claim and no vacuous validator. The concern this item
    originally recorded — that a validator asserting the documents being
    written cannot go red until the `graph` slice's regen test exists
    (Deferred 27) — no longer applies, because the claim that now covers
    the invocation asserts a fact about `args_of`'s own data (which
    arguments a `Step::Regen` produces), not about what running those
    arguments writes, and is red or green today regardless of whether
    any test matches `--ignored regen`. **The `graph` slice's own
    obligation is unaffected**: Deferred 27, the freshness test itself,
    is a separate item and stays open.
32. Per-slice levels, and the first `deny` flip. `shape.level` is
    workspace-wide today, at `warn`; burn-down 3.3d-2 is where a narrower
    scope — a level per crate, or per slice — and the first flip to `deny`
    for some scope belong, once `Step::Shape` has run in the gate long
    enough to know what it finds against a real history of changes. Nothing
    in this change reads `shape.level` as anything other than the one
    workspace-wide value `shape_report::config_of` already resolves; a
    per-slice reading is a `shape_report` change, not a `phase` one.
33. Whether a scaffolded project's manifest should carry a
    `[workspace.metadata.lid_rs.shape]` table. `cargo-lid-rs/templates/manifest_tables.toml`
    scaffolds `[package.metadata.lid_rs]` with `mutation_scope` alone, and
    carries no `[workspace.metadata.lid_rs]` table at all — no `gate_extra`,
    and so no shape table either, which would sit inside it as
    `[workspace.metadata.lid_rs.shape]`, the way this workspace's own root
    manifest carries it (`Cargo.toml:47-52`). A project scaffolded from
    today's templates therefore starts with no such table and reads
    `AnAbsentLevelIsWarn`'s default the first time `Step::Shape` runs in its
    own gate — consistent with never failing until the project's own owner
    opts in, and consistent with the workspace's own history, whose table
    was added by hand rather than scaffolded. Whether the template should
    scaffold one anyway is listed here, not decided: it belongs to the
    `init` slice, which owns `cargo-lid-rs/templates/`, the same way
    Deferred item 28 above already routes a scaffolded project's `trace.md`
    question there.
34. Whether `cargo lid-rs gate-status`'s failure line should also print a
    failed job's own `gate.log` path. `status_line`'s `Done(Err(output))`
    arm already names `result_path`'s structured failure and the bounded
    text `bounded_output` derives from it; `job_log_path`'s own file is
    never truncated the way that bounded text is, so it can hold more of
    what a step actually printed than a refusal ever quotes, but whether a
    person reading `gate-status` by hand should be told that path by
    default, or should already know the convention and open it unprompted,
    is a design question about how much of a failed job's own record a
    default answer owes its reader — left open rather than answered by
    "BLOCKING, and latent since the whole plan was first detached" (above),
    whose own fix does not need this question settled to close the hang
    and the panic it targets.
35. **Revised 2026-09-23.** This workspace's own `Cargo.toml` carries no
    `[workspace.metadata.lid_rs.runtime]` table today ("`min_inputs` reaches
    the test child, from the manifest," above), so this change is inert on
    its own gate until one is added by hand — the same "inert until X" shape
    `Step::Regen` carried before the `graph` slice's freshness test existed,
    now retired above because that slice has since landed. That hand commit
    is not free to pick any number, though: `lid-rs`'s own `#[validates]`
    tests build traces sized to the *constant* `MIN_INPUTS` and then call
    `ubiquitous` directly, which reads the *runtime* `min_inputs()` — any
    configured value other than 16 reddens those tests the moment this
    workspace's own `Step::LibTests` runs with the table in place, not
    because the wiring is wrong but because the tests read the constant on
    one side and the real reader on the other (Behaviour, above, has the full
    argument and the four tests named). The hand commit must therefore set
    `min_inputs = 16`, matching `MIN_INPUTS` exactly, until `validate` itself
    fixes the underlying asymmetry — rewriting those tests to read
    `min_inputs()` rather than the constant, so any configured value works —
    which is `lid-rs/src/validate/lld.md`'s own deferred repair, not this
    document's to make.
36. Whether `Step::Mutants` should also carry `LID_RS_MIN_INPUTS`. **Revised
    2026-09-23:** this is not a hypothetical. `lid-rs`'s own ubiquitous tests
    already call `min_inputs()` through `ubiquitous` (Behaviour, above), and
    `Step::Mutants`'s own `cargo mutants` run (`mutants.rs:335-347`)
    re-executes those same tests per mutant — but under whatever
    `LID_RS_MIN_INPUTS` `cargo-lid-rs`'s own process happens to inherit
    (ordinarily unset), never under the value `Step::LibTests` explicitly
    passes via `min_inputs_env`. Once this workspace's manifest configures
    `min_inputs = 16` (item 35, above), the two happen to agree by
    coincidence, both landing on 16 — but check 12 and `Step::LibTests` are,
    in general, capable of judging the same claim at two different minimums,
    silently, with no diagnostic naming the mismatch. Threading an env
    parameter through `mutants::run`'s and `run_group`'s own signatures
    (`mutants.rs:335-347`) would close it, and is a change to check 12's own
    machinery this document does not otherwise make; left open rather than
    fixed here.
37. **Resolved 2026-09-23.** This item asked which seat the end-to-end
    fixture belongs to, undecided between `xtask::selftest` and a dedicated
    fixture inside `cargo-lid-rs/src/phase/mod.rs`'s own `#[cfg(test)]`
    module. Advisory review found the answer was already built and cached:
    `phase::fixture` (`mod.rs:1833-1912`) already gives `cargo-lid-rs`'s own
    test module a `lid-rs`-path-dependent, `init`ed, committed package,
    copied cheaply per test — the same seat every other fixture-driven test
    in this module already uses, `warnings_do_not_fail_phase_twos_check`
    (`mod.rs:2217-2242`) among them. The end-to-end fixture (Decisions, "The
    end-to-end fixture," above) is specified against that seat directly; no
    open question remains about where it lives.
38. `lid-rs`'s own inline `"LID_RS_MIN_INPUTS"` literal
    (`lid-rs/src/validate/mod.rs:96`) and this change's own second spelling
    of it in `policy::min_inputs_env` are not tied together by any shared
    constant — the same untied-literal shape `shape_report::document_path`
    and `lid_rs::trace::DOCUMENT` already carry for a path ("The
    document-path arguments `regenerated_document_paths` passes," above). A
    typo in either spelling would silently stop the variable from crossing
    the process boundary, caught only by the end-to-end fixture item 37
    resolves, not by any type Phase 3 could write. Left as a fact rather than
    a shared constant, since the two crates share no dependency edge a `pub
    const` could live on without `lid-rs` depending on `cargo-lid-rs`, or
    `cargo-lid-rs` gaining a reason to re-export a runtime-only string across
    the boundary tenet 3 already draws.
39. A slice rename resets that name's baseline to zero at `HEAD`, so renaming
    a slice that still holds free marks is refused by the very ratchet this
    change adds — the renamed section is, to `free_marks_by_slice`, a slice
    that did not exist in the committed document at all, exactly the "new
    slice may not start free" case (Behaviour, "Per slice, not per crate,"
    above), and every free mark the old name carried reads as a rise under
    the new one in the same commit. **Corrected on advisory review: the
    refusal names the *new* slice, with a committed count of zero — never
    the old name or the old count, since `free_mark_rises` walks `working`'s
    own keys alone and the old name simply is not one of them; `committed`
    is read once, under the new name, and `unwrap_or(0)` is what answers it.**
    **Accepted, not fixed here.** A slice rename is a Phase 1 LLD edit a
    human already reviews before any phase runs, `docs/intent/<slice>/lld.md`'s
    own move or a crate-root's `lld.md` edit; a rename that would carry free
    marks forward under a new name is precisely the silent drift this
    ratchet exists to make loud rather than reviewable-by-diff-alone, and the
    refusal names the new slice, its zero committed baseline, and its
    working count directly, giving the human two honest choices — finish
    burning the slice down in the same change, or land the rename and the
    burn-down as two separate gated commits — rather than a third, wrong one
    where the rename quietly carries the marks across under a name `HEAD`
    has never seen. Reopening this would mean reading `HEAD`'s trace
    document for a section that no longer exists under any current slice
    name and guessing which current section replaced it, a second,
    heuristic reading of history this document does not propose.
40. The ratchet runs at Phase 7 only, the same phase-scoping `Step::Shape`
    and `Step::Regen` already have and for the identical reason: it is the
    Phase 7 floor's own `gate()` that gains `Step::FreeMarks`, and
    `plan`'s other phases' step lists are untouched, so a Phase 2 rework
    (`undo_tip`'s `git reset --soft HEAD~1`) or a Phase 3/4 skeleton never
    sees a rise mid-flight — only the phase that actually regenerates
    `docs/intent/trace.md` and stages it does. A free mark added at Phase 2
    and never removed is caught the first time the slice's own Phase 7 runs,
    not before; catching it earlier would mean running the regen and the
    ratchet at phases whose own plan carries no `Step::Regen` today, a
    change to those phases' own floors this document does not make.
41. `HEAD`'s copy is only ever as fresh as the last commit that actually ran
    `Step::Regen` over it — a hand commit that adds a free mark by editing
    `spec.rs` directly, bypassing the gate entirely (`policy-refused` writes,
    or a commit made outside any phase agent), never runs `Step::Regen` and
    so never touches `docs/intent/trace.md` at all; `HEAD`'s own committed
    document still shows the count from before the hand edit. This is not a
    hole this ratchet leaves open, only a delay in when it closes: the very
    next commit whose own gate runs `Step::Regen`, on this slice or on
    whichever slice's Phase 7 next executes over that crate, regenerates the
    working copy to the true, now-higher count, compares it against the
    still-stale `HEAD` baseline the hand commit left behind, and refuses
    there — the drift surfaces in a later change rather than the one that
    introduced it, named against a baseline older than the edit that caused
    it. Closing this gap fully would mean running `Step::Regen` (and this
    step) on every commit, hand-made ones included, which is exactly what
    the gate — a thing every phase 7 runs, not every `git commit` — does not
    do today.
42. This change's own Phase 7 lands under the *installed* `cargo-lid-rs`,
    which does not carry `Step::FreeMarks` until `cargo install --path
    cargo-lid-rs --locked` runs after this slice merges (CLAUDE.md's own
    "The hooks run the installed `cargo-lid-rs`, not the working tree,"
    "Stale hook binary gap," a prior slice's own finding). This slice's own
    gate therefore cannot self-check with the very step it adds — the first
    gate to run `Step::FreeMarks` at all is some later slice's, once the
    binary is refreshed — the same bootstrap gap every new floor step this
    document's precedents describe has had (`Step::Shape`'s and `Step::Regen`'s
    own landings included) and neither of them closed either.
43. `FreeMarkRise`'s own field docs ("The slice's free count at `HEAD`…",
    "…free count in the working tree…") still read as free-mark-specific
    prose now that a second caller feeds it shape-findings counts. Not fixed
    here: `FreeMarkRise` is `pub`, cited by four already-gated claims by
    name, and a doc-comment reword changes no claim's own wording — but this
    document's own budget is the ratchet, not a naming pass over a type
    shared by two rises. A later slice may reword the two field comments to
    speak of "a count" generically without renaming the type itself,
    whenever that slice's own claims are why it is touching the file.
44. `shape.md`'s own `Level` column — `warn` or `deny` per slice — is not
    compared by this ratchet at all, only the `Findings` column beside it: a
    slice whose level is edited from `warn` to `deny`, or back, between two
    gates changes nothing this step reads, since `shape_finding_count`
    (Behaviour, above) reads a row's third cell alone. A level flip's own
    consequences are `Step::Shape`'s to enforce, immediately, at whichever
    gate the manifest edit lands in (`ADenyingSliceWithAFindingFailsTheRun`);
    this ratchet's only question is whether a slice's findings count rose
    since `HEAD`, asked and answered the same way whatever level the slice
    is configured at on either side of the comparison.
45. This change's own Phase 7 lands under the *installed* `cargo-lid-rs`,
    which carries `Step::FreeMarks` but not `Step::ShapeCounts` until `cargo
    install --path cargo-lid-rs --locked` runs again after this slice merges
    (Deferred item 42, above, names the identical gap for the free-mark
    half's own landing, and neither closed it). This slice's own gate cannot
    self-check with the very step it adds; the first gate to run
    `Step::ShapeCounts` at all is some later slice's, once the binary is
    refreshed a second time.
46. A repeated Phase 7 stop's own tally is left unspent: `already_committed`'s
    no-op path writes no trailers and touches no tally file at all, since
    there is no new commit for them to ride on. Every incident measured here
    (A repeated Phase 7 stop after its commit is a no-op, above) shows no
    agent activity between the original landing and the repeat — so this is
    a stated limit rather than a claim: what a future incident with genuine
    work accumulated between the two should read as is not designed here.
    The phase-fixture `LibTests` flake is not addressed here.

## References

- README [§4.5](https://bradvoth.github.io/lid-rs/spec/gates.html) (the gate this tool runs at Phase 7), [§8](https://bradvoth.github.io/lid-rs/spec/flow.html) (the phases and who owns each), constraint 2 (no source parsing).
- `docs/intent/skill/lld.md` (workspace) — the working-state convention, the evidence table that says why the agent must not run its own checks, and the interactive mode this slice changes.
- `cargo-lid-rs/src/sync/lld.md` — the strict mirror rule this slice extends to the agents, hooks, and workflow.
- `cargo-lid-rs/src/lld.md` — the registry dump and the item-path mapping `check_red` reuses.
- Claude Code hooks, subagents, and workflows (`code.claude.com/docs/en/hooks`, `/sub-agents`, `/workflows`) — hook input fields, block semantics, `additionalContext`, frontmatter hook syntax, and the `.claude/agents` and `.claude/workflows` locations.
