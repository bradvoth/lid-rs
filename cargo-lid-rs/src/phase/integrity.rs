//! Integrity at the stop (`docs/intent/phase/lld.md` § Security posture):
//! the synced artifacts unchanged, nothing changed outside the staged set,
//! and the files the hook itself wrote still as it wrote them.

use std::path::{Path, PathBuf};

use lid_rs::implements;

use super::Phase;
use super::policy::SliceCrates;
use crate::project::Project;
use super::spec;
use crate::sync;

/// The synced artifacts match the dependency's, as a refusal reason.
#[implements(spec::SyncedArtifactsMustMatchAtTheStop)]
#[lid(untyped_error)]
pub fn synced_artifacts_match(project: &Project) -> Result<(), String> {
    sync::check(project).map_err(|e| format!("the synced artifacts changed since the phase started — code the check ran may have written them: {}", String::from(e)))
}

/// Nothing outside the phase's staged set — `policy::staged_paths`: both
/// crates' allowed paths, and at Phase 7 the two root files the bump wrote —
/// is modified, untracked, or deleted; otherwise the offenders, named. The
/// two root files are not this check's to judge: `bumped_files_untouched`
/// holds them to what the bump wrote.
///
/// A regenerated document — any library member's trace, shape, conformance or
/// runtime document, `policy::tolerated_document_paths` — is tolerated at every phase,
/// staged or not: one left changed by a regen outside its own Phase 7 stop is
/// a file no phase agent's path policy admits an edit to and none can revert,
/// so refusing over it would refuse every later stop. Tolerating is not
/// staging: the staged set still carries these documents at Phase 7 alone.
/// The filter is one set, the staged set joined with that list, so tolerating
/// adds no decision here.
#[implements(
    spec::ChangesOutsideTheStagedSetRefuseTheStop,
    spec::IntegrityFiltersAgainstBothCratesStagedPaths,
    spec::ARegeneratedDocumentChangedOutsideItsStagedPhaseDoesNotRefuseTheStop,
    spec::AChangedConformanceDocumentOutsideItsStagedPhaseDoesNotRefuseTheStop,
    spec::AChangedRuntimeDocumentOutsideItsStagedPhaseDoesNotRefuseTheStop,
)]
#[lid(untyped_error)]
pub fn outside_policy_clean(project: &Project, phase: Phase, crates: &SliceCrates) -> Result<(), String> {
    let admitted: Vec<PathBuf> = super::policy::staged_paths(project, phase, crates)?
        .into_iter()
        .chain(super::policy::tolerated_document_paths(project)?)
        .collect();
    let outside: Vec<String> = changed_paths(project)?.iter().filter(|path| !under_any(path, &admitted)).map(|path| path.display().to_string()).collect();
    outside
        .is_empty()
        .then_some(())
        .ok_or_else(|| format!("changed outside the phase's staged set — code the check ran may have written them: {}", outside.join(", ")))
}

/// Each of the files the hook itself wrote — `version_files`, the root
/// `Cargo.toml` and `Cargo.lock` as the Phase 7 bump left them — still equals
/// that content byte for byte; otherwise the refusal naming the file that
/// differs. Nothing to hold at any other phase, which passes.
#[implements(spec::TheBumpedRootFilesMustStillEqualWhatTheBumpWrote)]
#[lid(untyped_error)]
pub fn bumped_files_untouched(project: &Project, version_files: &[(PathBuf, Vec<u8>)]) -> Result<(), String> {
    let root = project.root()?;
    let moved: Vec<String> = version_files
        .iter()
        .filter(|(path, written)| std::fs::read(root.join(path)).ok().as_ref() != Some(written))
        .map(|(path, _)| path.display().to_string())
        .collect();
    moved
        .is_empty()
        .then_some(())
        .ok_or_else(|| format!("changed since the bump wrote it — code the check ran may have rewritten it: {}", moved.join(", ")))
}

/// The workspace-relative `paths` with each one's bytes as it is now — what
/// the bump wrote, read back right after it for `bumped_files_untouched` to
/// hold the tree to after the check.
#[implements(spec::TheBumpedRootFilesMustStillEqualWhatTheBumpWrote)]
#[lid(untyped_error)]
pub fn contents_of(project: &Project, paths: &[PathBuf]) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let root = project.root()?;
    paths
        .iter()
        .map(|path| std::fs::read(root.join(path)).map(|bytes| (path.clone(), bytes)).map_err(|e| format!("reading {}: {e}", path.display())))
        .collect()
}

/// The changed paths within `set` — the editing set for the nothing-to-commit
/// test, the staged set for what a commit stages.
///
/// It is cited by both, because it is the one reading behind both: the refusal
/// every phase but Seven earns from an empty answer here, and the set the stop
/// stages from a full one. What it computes is phase-blind, which is why
/// narrowing the refusal to the phases that still make it left this leaf
/// unchanged.
#[implements(spec::NothingChangedInTheEditingSetIsARefusalAtEveryPhaseButSeven, spec::TheStopStagesExactlyTheStagedSet)]
#[lid(untyped_error)]
pub fn changed_within(project: &Project, set: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    Ok(changed_paths(project)?.into_iter().filter(|path| under_any(path, set)).collect())
}

#[implements(spec::ADirtyCheckoutMakesAlreadyCommittedAnswerNoneWithNothingStaged)]
#[lid(untyped_error)]
/// Whether `changed_entries` answers no entry at all.
pub fn checkout_is_clean(project: &Project) -> Result<bool, String> {
    Ok(changed_entries(project)?.is_empty())
}

/// `git status --porcelain` as workspace-relative paths, without the
/// target directory: the hooks themselves write there (the tally).
///
/// The signature is the one this module already gave it, and the reading
/// beneath it is [`changed_entries`]' — the same flag, the same exclusion, the
/// same paths in the same order, with the status code dropped. Its callers
/// ask only which paths changed, so they see no difference; the crate still
/// holds exactly one `git status --porcelain` reader, and it is the one below.
fn changed_paths(project: &Project) -> Result<Vec<PathBuf>, String> {
    Ok(changed_entries(project)?.into_iter().map(|(_, path)| path).collect())
}

/// Every changed workspace-relative path with the two-letter porcelain status
/// git reports it under, without the target directory: the hooks themselves
/// write there (the tally).
///
/// `--untracked-files=all` is what makes a brand-new file a changed entry —
/// the ordinary Phase 2 run writes a `spec.rs` that is untracked until the
/// stop stages it, and a tracked-only diff would not name it at all.
///
/// The status is what the forced-edit rule needs and `changed_paths` does
/// not: an index-column `R` or `C` names a file with no `before` blob under
/// its new name, and `ChangeKind::of` reads only that column, so the rule
/// refuses it by name before any file is read. A worktree-column rename or
/// copy — porcelain's `" R"`/`" C"` — classifies as `Modified` instead, and
/// `read_declaration` still runs `git show HEAD:<path>` on it and fails the
/// same way; that failure is wrapped into a named refusal, not refused by
/// name up front.
/// It is `pub(super)` so `super::policy` can read it without the code becoming
/// a second reader of the same command.
pub(super) fn changed_entries(project: &Project) -> Result<Vec<(String, PathBuf)>, String> {
    let output = crate::project::capture(project.git()?.args(["status", "--porcelain", "--untracked-files=all"]))?;
    let target = project.target_directory()?.strip_prefix(project.root()?).map(Path::to_path_buf).ok();
    Ok(output
        .lines()
        .filter_map(|line| status_path(line).map(|path| (line[0..2].to_string(), path)))
        .filter(|(_, path)| target.as_deref().is_none_or(|t| !path.starts_with(t)))
        .collect())
}

/// The path of one porcelain status line; a rename's new name.
fn status_path(line: &str) -> Option<PathBuf> {
    let entry = line.get(3..)?;
    let path = entry.rsplit(" -> ").next().unwrap_or(entry);
    Some(PathBuf::from(path.trim_matches('"')))
}

/// Whether a path is one of, or under, the allowed entries.
fn under_any(path: &Path, allowed: &[PathBuf]) -> bool {
    allowed.iter().any(|entry| path == entry || path.starts_with(entry))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phase::fixture;
    use crate::phase::policy::{staged_paths, workspace_paths};
    use lid_rs::validates;

    fn paths(list: &[&str]) -> Vec<PathBuf> {
        list.iter().map(PathBuf::from).collect()
    }

    #[test]
    #[validates(spec::SyncedArtifactsMustMatchAtTheStop)]
    fn synced_artifacts_are_checked_against_the_dependency() {
        let (dir, project) = fixture::copy("integrity-synced");
        synced_artifacts_match(&project).expect("a fresh fixture is synced");
        std::fs::write(dir.join(".claude/agents/extra.md"), "x").expect("write");
        let err = synced_artifacts_match(&project).expect_err("an extra agent file is a difference");
        assert!(err.contains("extra.md"), "{err}");
    }

    #[test]
    #[validates(spec::ChangesOutsideTheStagedSetRefuseTheStop)]
    fn changes_outside_the_staged_set_refuse_the_stop_naming_them() {
        let (dir, project) = fixture::copy("integrity-outside");
        // Phase 7 of `hello` in the fixture's one crate: `src/hello.rs`,
        // `src/hello` — and the two root files the bump writes.
        let crates = SliceCrates { slice: "hello".to_string(), own: dir.clone(), companion: None };
        outside_policy_clean(&project, Phase::Seven, &crates).expect("clean");
        std::fs::write(dir.join("src/hello.rs"), "//! changed\n").expect("write");
        outside_policy_clean(&project, Phase::Seven, &crates).expect("a change inside the staged set is fine");
        std::fs::write(dir.join("src/stray.rs"), "").expect("write");
        std::fs::write(dir.join("Cargo.toml"), "broken").expect("write");
        let err = outside_policy_clean(&project, Phase::Seven, &crates).expect_err("outside changes are refused");
        // The root manifest is in Phase 7's staged set: `bumped_files_untouched`
        // holds it to what the bump wrote, and this check does not name it.
        assert!(err.contains("src/stray.rs") && !err.contains("hello.rs") && !err.contains("Cargo.toml"), "{err}");
        // At any other phase the root files are outside the staged set, and named like anything else.
        let at_three = outside_policy_clean(&project, Phase::Three, &crates).expect_err("outside changes are refused");
        assert!(at_three.contains("Cargo.toml") && at_three.contains("src/stray.rs"), "{at_three}");
    }

    #[test]
    #[validates(spec::IntegrityFiltersAgainstBothCratesStagedPaths)]
    fn integrity_filters_against_both_crates_staged_paths() {
        let (dir, project) = fixture::two_member_workspace("integrity-companion", "", "");
        // Phase 5 of `m`: `src/m.rs` and `src/m` in `owner`; those and `tests/ui` in `app`.
        let crates = SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: Some(dir.join("app")) };
        outside_policy_clean(&project, Phase::Five, &crates).expect("clean");
        std::fs::write(dir.join("owner/src/m.rs"), "//! m\n").expect("write");
        std::fs::create_dir_all(dir.join("app/tests/ui")).expect("dir");
        std::fs::write(dir.join("app/tests/ui/fail.rs"), "").expect("write");
        outside_policy_clean(&project, Phase::Five, &crates).expect("a change under either crate's table is the phase's own");
        std::fs::create_dir_all(dir.join("owner/tests/ui")).expect("dir");
        std::fs::write(dir.join("owner/tests/ui/fail.rs"), "").expect("write");
        std::fs::write(dir.join("app/src/lib.rs"), "// changed\n").expect("write");
        let err = outside_policy_clean(&project, Phase::Five, &crates).expect_err("outside either table is named");
        let named = err.contains("owner/tests/ui/fail.rs") && err.contains("app/src/lib.rs");
        assert!(named && !err.contains("owner/src/m.rs") && !err.contains("app/tests/ui/fail.rs"), "{err}");
        // At Phase 7 the staged set of both crates carries the two files the
        // bump writes at the workspace root, and no other manifest: the root's
        // is not named there, while a member's is, beside the two above.
        std::fs::write(dir.join("Cargo.toml"), "[workspace]\nresolver = \"2\"\nmembers = [\"owner\", \"app\"]\n# bumped\n").expect("write");
        std::fs::write(dir.join("owner/Cargo.toml"), "[package]\nname = \"owner\"\nversion = \"0.1.0\"\nedition = \"2021\"\n# bumped\n").expect("write");
        let at_seven = outside_policy_clean(&project, Phase::Seven, &crates).expect_err("outside either table is named");
        let only_the_members_manifest = at_seven.contains("owner/Cargo.toml") && !at_seven.replace("owner/Cargo.toml", "").contains("Cargo.toml");
        assert!(only_the_members_manifest && at_seven.contains("owner/tests/ui/fail.rs") && at_seven.contains("app/src/lib.rs"), "{at_seven}");
    }

    #[test]
    #[validates(spec::ARegeneratedDocumentChangedOutsideItsStagedPhaseDoesNotRefuseTheStop)]
    fn a_regenerated_document_changed_outside_its_staged_phase_does_not_refuse_the_stop() {
        let (dir, project) = fixture::two_member_workspace("integrity-tolerated-documents", "", "");
        // Phase 5 of `m` in `owner`: `src/m.rs` and `src/m`, and no
        // regenerated document — Phase 7's staged set is the only one that
        // carries them.
        let crates = SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: None };
        std::fs::write(dir.join("owner/src/m.rs"), "//! m\n").expect("the module that makes `m` a module of `owner`");
        // What a refused or by-hand Phase 7 leaves behind: each member's trace
        // document tracked and then rewritten, and each member's shape document
        // written and never committed — changed both ways git can report.
        for member in ["owner", "app"] {
            std::fs::create_dir_all(dir.join(member).join("docs/intent")).expect("dirs");
            std::fs::write(dir.join(member).join("docs/intent/trace.md"), "# the trace, as committed\n").expect("write");
        }
        fixture::git(&dir, &["add", "-A"]);
        fixture::git(&dir, &["commit", "-q", "-m", "the trace documents a gate committed"]);
        for member in ["owner", "app"] {
            std::fs::write(dir.join(member).join("docs/intent/trace.md"), "# the trace, regenerated\n").expect("write");
            std::fs::write(dir.join(member).join("docs/intent/shape.md"), "# Shape findings, regenerated\n").expect("write");
        }
        assert_eq!(
            outside_policy_clean(&project, Phase::Five, &crates),
            Ok(()),
            "a regenerated document changed at a phase that does not stage it refuses nothing"
        );
        // The tolerance is those documents and nothing else: a change beside
        // them, outside the staged set, is still refused naming it — and the
        // documents are not named with it.
        std::fs::write(dir.join("app/src/stray.rs"), "").expect("write");
        let err = outside_policy_clean(&project, Phase::Five, &crates).expect_err("a change outside the staged set is still refused");
        assert!(err.contains("app/src/stray.rs") && !err.contains("docs/intent"), "{err}");
    }

    #[test]
    #[validates(spec::AChangedConformanceDocumentOutsideItsStagedPhaseDoesNotRefuseTheStop)]
    fn a_changed_conformance_document_outside_its_staged_phase_does_not_refuse_the_stop() {
        let (dir, project) = fixture::two_member_workspace("integrity-tolerated-conformance", "", "");
        // Phase 5 of `m` in `owner`: `src/m.rs` and `src/m`, and no
        // conformance document — Phase 7's staged set is the only one that
        // carries them.
        let crates = SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: None };
        std::fs::write(dir.join("owner/src/m.rs"), "//! m\n").expect("the module that makes `m` a module of `owner`");
        // What a refused or by-hand Phase 7 leaves behind: each member's
        // conformance document committed, then rewritten — and nothing else
        // changed beside it, so the conformance documents are the whole of
        // what this stop could be refused over.
        for member in ["owner", "app"] {
            std::fs::create_dir_all(dir.join(member).join("docs/intent")).expect("dirs");
            std::fs::write(dir.join(member).join("docs/intent/conformance.md"), "# Conformance findings, as committed\n").expect("write");
        }
        fixture::git(&dir, &["add", "-A"]);
        fixture::git(&dir, &["commit", "-q", "-m", "the conformance documents a gate committed"]);
        for member in ["owner", "app"] {
            std::fs::write(dir.join(member).join("docs/intent/conformance.md"), "# Conformance findings, regenerated\n").expect("write");
        }
        assert_eq!(
            outside_policy_clean(&project, Phase::Five, &crates),
            Ok(()),
            "a conformance document changed at a phase that does not stage it refuses nothing"
        );
        // The tolerance is those documents and nothing else: a change beside
        // them, outside the staged set, is still refused naming it — and the
        // documents are not named with it. One of those changes is the
        // fixture's own tracked LLD, under the same `docs/intent` directory
        // the conformance document sits in, so a tolerance that reached the
        // whole directory rather than the document fails here.
        std::fs::write(dir.join("app/src/stray.rs"), "").expect("write");
        assert!(dir.join("owner/docs/intent/m/lld.md").is_file(), "the fixture tracks the slice's LLD");
        std::fs::write(dir.join("owner/docs/intent/m/lld.md"), "# m\n\nThe m slice, rewritten.\n").expect("write");
        let err = outside_policy_clean(&project, Phase::Five, &crates).expect_err("a change outside the staged set is still refused");
        assert!(err.contains("app/src/stray.rs") && err.contains("owner/docs/intent/m/lld.md") && !err.contains("conformance.md"), "{err}");
    }

    #[test]
    #[validates(spec::AChangedRuntimeDocumentOutsideItsStagedPhaseDoesNotRefuseTheStop)]
    fn a_changed_runtime_document_outside_its_staged_phase_does_not_refuse_the_stop() {
        let (dir, project) = fixture::two_member_workspace("integrity-tolerated-runtime", "", "");
        // Phase 5 of `m` in `owner`: `src/m.rs` and `src/m`, and no
        // runtime document — Phase 7's staged set is the only one that
        // carries them.
        let crates = SliceCrates { slice: "m".to_string(), own: dir.join("owner"), companion: None };
        std::fs::write(dir.join("owner/src/m.rs"), "//! m\n").expect("the module that makes `m` a module of `owner`");
        // What a refused or by-hand Phase 7 leaves behind: each member's
        // runtime document committed, then rewritten — and nothing else
        // changed beside it, so the runtime documents are the whole of
        // what this stop could be refused over.
        for member in ["owner", "app"] {
            std::fs::create_dir_all(dir.join(member).join("docs/intent")).expect("dirs");
            std::fs::write(dir.join(member).join("docs/intent/runtime.md"), "# Runtime findings, as committed\n").expect("write");
        }
        fixture::git(&dir, &["add", "-A"]);
        fixture::git(&dir, &["commit", "-q", "-m", "the runtime documents a gate committed"]);
        for member in ["owner", "app"] {
            std::fs::write(dir.join(member).join("docs/intent/runtime.md"), "# Runtime findings, regenerated\n").expect("write");
        }
        assert_eq!(
            outside_policy_clean(&project, Phase::Five, &crates),
            Ok(()),
            "a runtime document changed at a phase that does not stage it refuses nothing"
        );
        // The tolerance is those documents and nothing else: a change beside
        // them, outside the staged set, is still refused naming it — and the
        // documents are not named with it. One of those changes is the
        // fixture's own tracked LLD, under the same `docs/intent` directory
        // the runtime document sits in, so a tolerance that reached the
        // whole directory rather than the document fails here.
        std::fs::write(dir.join("app/src/stray.rs"), "").expect("write");
        assert!(dir.join("owner/docs/intent/m/lld.md").is_file(), "the fixture tracks the slice's LLD");
        std::fs::write(dir.join("owner/docs/intent/m/lld.md"), "# m\n\nThe m slice, rewritten.\n").expect("write");
        let err = outside_policy_clean(&project, Phase::Five, &crates).expect_err("a change outside the staged set is still refused");
        assert!(err.contains("app/src/stray.rs") && err.contains("owner/docs/intent/m/lld.md") && !err.contains("runtime.md"), "{err}");
    }

    #[test]
    #[validates(spec::APhaseSevenStopAsksNothingOfTheEditingSetUnlessTheStopOnlyRepeatsIt)]
    fn a_phase_seven_stop_asks_nothing_of_the_editing_set_unless_the_stop_only_repeats_it() {
        let (dir, project) = fixture::versioned("integrity-asks-nothing");
        let crates = SliceCrates { slice: "hello".to_string(), own: dir.clone(), companion: None };
        let editing = workspace_paths(&project, Phase::Seven, &crates).expect("the editing set");
        let staged = staged_paths(&project, Phase::Seven, &crates).expect("the staged set");
        assert_eq!(editing, paths(&["src/hello.rs", "src/hello"]));
        assert!(changed_within(&project, &editing).expect("status").is_empty(), "the agent wrote nothing this phase's editing set admits");
        // A first attempt, with nothing to replace, over a gate that has
        // already answered: what this stop then has to show for itself is the
        // verdict, which no file under the editing set records.
        let (version, _settled) = fixture::a_settled_phase_seven_gate(&project);
        let before = fixture::head(&dir);
        // At every other phase that empty editing set is the refusal. Phase 7
        // reads it for no such answer: the stop goes on to the tip, the undo
        // and the poll it would have reached with an edit in hand, and the
        // branch tip moves because a genuine commit follows.
        let message = format!("```commit\nphase 7: {version}: hello gated\n```\n");
        let verdict = crate::phase::hook_stop(&project, Phase::Seven, &fixture::stop_input("n", &message)).expect("hook");
        assert_eq!(verdict, crate::phase::HookVerdict::Allow, "an empty editing set refuses nothing at Phase 7: {verdict:?}");
        assert_ne!(fixture::head(&dir), before, "the stop reached the commit its settled gate let through");
        // With an edit the editing set admits, that stop goes on to the gate,
        // whose job bumps before it spawns — and the two root files the bump
        // writes are the staged set's and never the editing set's. The bump is
        // asked for here rather than through a second stop, which would reach
        // it only by reaching the child spawned one move after it.
        std::fs::write(dir.join("src/hello.rs"), "//! The hello slice, changed.\n").expect("write");
        crate::phase::bump_workspace_version(&project).expect("the bump a job pays before it spawns");
        assert_eq!(changed_within(&project, &staged).expect("status"), paths(&["Cargo.lock", "Cargo.toml", "src/hello.rs"]), "what the bump wrote, beside the edit");
        assert_eq!(changed_within(&project, &editing).expect("status"), paths(&["src/hello.rs"]), "and what the agent could have written is the edit alone");
        // A change elsewhere is no part of either answer.
        std::fs::create_dir_all(dir.join("src/hello")).expect("dir");
        std::fs::write(dir.join("src/hello/part.rs"), "").expect("write");
        std::fs::write(dir.join("README.md"), "x").expect("write");
        assert_eq!(changed_within(&project, &editing).expect("status"), paths(&["src/hello.rs", "src/hello/part.rs"]));
    }

    #[test]
    #[validates(spec::TheBumpedRootFilesMustStillEqualWhatTheBumpWrote)]
    fn the_bumped_root_files_must_still_equal_what_the_bump_wrote() {
        let (dir, project) = fixture::copy("integrity-bumped");
        let files = paths(&["Cargo.toml", "Cargo.lock"]);
        let written = contents_of(&project, &files).expect("read as the bump left them");
        let (names, manifest): (Vec<PathBuf>, &[u8]) = (written.iter().map(|(path, _)| path.clone()).collect(), &written[0].1);
        assert_eq!((names, manifest), (files, std::fs::read(dir.join("Cargo.toml")).expect("manifest").as_slice()));
        bumped_files_untouched(&project, &written).expect("still as the bump wrote them");
        // Something the check ran rewrote the manifest: refused naming that file, and not the lock beside it.
        std::fs::write(dir.join("Cargo.toml"), "broken").expect("write");
        let err = bumped_files_untouched(&project, &written).expect_err("Cargo.toml moved since the bump");
        assert!(err.contains("Cargo.toml") && !err.contains("Cargo.lock"), "{err}");
        // At any other phase the hook wrote nothing, so there is nothing to hold.
        bumped_files_untouched(&project, &[]).expect("nothing to hold");
    }
}
