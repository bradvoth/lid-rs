//! The project as `cargo metadata` describes it: where it is, which members
//! can dump a registry, and how mutation scope is configured
//! (`docs/intent/cargo-lid-rs/lld.md` § Subcommand shell, § Scope).

use std::path::{Path, PathBuf};
use std::process::Command;

use lid_rs::{Traceable, implements};

use crate::CargoLidRsError;
use crate::Foreign;
use crate::spec;

/// How much of the tree to mutate, from configuration or flags.
#[derive(Debug, PartialEq, Eq, Traceable)]
pub enum Scope {
    /// Only code touched by the diff against a base ref.
    Diff {
        /// The git ref the diff is taken against.
        base: String,
    },
    /// The whole tree.
    Full,
}

/// A project, as described by one `cargo metadata` document fetched once per
/// run.
#[derive(Debug, Traceable)]
pub struct Project {
    /// The parsed `cargo metadata --format-version 1 --no-deps` document.
    doc: serde_json::Value,
}

impl Project {
    /// Loads the project the current directory belongs to.
    pub fn load() -> Result<Self, String> {
        let out = capture(cargo_command().args(["metadata", "--format-version", "1", "--no-deps"]))?;
        Self::from_json(&out)
    }

    /// Loads the project a manifest belongs to.
    pub fn load_at(manifest: &std::path::Path) -> Result<Self, String> {
        let mut command = cargo_command();
        command
            .args(["metadata", "--format-version", "1", "--no-deps", "--manifest-path"])
            .arg(manifest);
        Self::from_json(&capture(&mut command)?)
    }

    /// Loads the project the current directory belongs to, with its resolved
    /// dependencies — needed to find what `lid-rs` the project uses.
    pub fn load_graph() -> Result<Self, String> {
        let out = capture(cargo_command().args(["metadata", "--format-version", "1"]))?;
        Self::from_json(&out)
    }

    /// Loads the project a manifest belongs to, with its resolved dependencies.
    pub fn load_graph_at(manifest: &std::path::Path) -> Result<Self, String> {
        let mut command = cargo_command();
        command.args(["metadata", "--format-version", "1", "--manifest-path"]).arg(manifest);
        Self::from_json(&capture(&mut command)?)
    }

    /// The directory of the resolved `lid-rs` package, registry or path, if
    /// the metadata includes dependencies and the project has one.
    #[implements(crate::sync::spec::TheSkillComesFromTheResolvedLidRsDependency)]
    pub fn lid_rs_package_dir(&self) -> Option<PathBuf> {
        self.packages()
            .find(|package| package.pointer("/name").and_then(serde_json::Value::as_str) == Some("lid-rs"))
            .and_then(|package| package.pointer("/manifest_path").and_then(serde_json::Value::as_str))
            .and_then(|manifest| Path::new(manifest).parent().map(Path::to_path_buf))
    }

    /// The name of the package whose manifest is at `manifest`, if any
    /// (a virtual workspace root has none).
    #[implements(crate::init::spec::InitTargetsThePackageInTheCurrentDirectory)]
    pub fn package_at(&self, manifest: &std::path::Path) -> Option<String> {
        self.package_with_manifest(manifest.to_str()?)?
            .pointer("/name")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    }

    /// Parses a metadata document.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let doc = serde_json::from_str(json).map_err(|e| format!("parsing cargo metadata: {e}"))?;
        Ok(Self { doc })
    }

    /// The workspace root cargo reports.
    #[implements(spec::TheProjectRootComesFromCargoMetadata)]
    pub fn root(&self) -> Result<PathBuf, CargoLidRsError> {
        self.path_at("/workspace_root").map_err(CargoLidRsError::from)
    }

    /// The build directory cargo reports, where the diff file is written.
    #[implements(spec::TheProjectRootComesFromCargoMetadata)]
    pub fn target_directory(&self) -> Result<PathBuf, CargoLidRsError> {
        self.path_at("/target_directory").map_err(CargoLidRsError::from)
    }

    /// The configured mutation scope, with its fallback chain applied.
    #[implements(spec::MutationScopeFallsBackFromWorkspaceToPackageToDiff)]
    pub fn configured_scope(&self) -> Scope {
        let setting = self
            .workspace_setting("mutation_scope")
            .or_else(|| self.root_package_setting("mutation_scope"));
        if setting.as_deref() == Some("full") {
            Scope::Full
        } else {
            Scope::Diff { base: "main".to_string() }
        }
    }

    /// Names of the members that have a library target to dump a registry
    /// from.
    #[implements(spec::MembersWithoutALibraryTargetAreSkipped)]
    pub fn library_members(&self) -> Vec<String> {
        self.packages()
            .filter(|package| self.is_member(Foreign(*package)))
            .filter(|package| has_library_target(package))
            .filter_map(|package| package.pointer("/name").and_then(serde_json::Value::as_str))
            .map(str::to_string)
            .collect()
    }

    /// Names of the members that publish — those whose manifest does not
    /// say `publish = false` — which the gate runs `cargo package` for
    /// (`cargo-lid-rs/src/phase/lld.md`).
    #[implements(crate::phase::spec::PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish)]
    pub fn publishing_members(&self) -> Vec<String> {
        self.packages()
            .filter(|package| self.is_member(Foreign(*package)))
            .filter(|package| package.pointer("/publish") != Some(&serde_json::json!([])))
            .filter_map(|package| package.pointer("/name").and_then(serde_json::Value::as_str))
            .map(str::to_string)
            .collect()
    }

    /// The manifest directories of the workspace members — where a slice's
    /// `docs/intent/<slice>/lld.md` is looked for.
    #[implements(crate::phase::spec::TheSlicesCrateIsTheOneHoldingItsLld)]
    pub fn member_manifest_dirs(&self) -> Vec<PathBuf> {
        self.packages()
            .filter(|package| self.is_member(Foreign(*package)))
            .filter_map(|package| package.pointer("/manifest_path").and_then(serde_json::Value::as_str))
            .filter_map(|manifest| Path::new(manifest).parent().map(Path::to_path_buf))
            .collect()
    }

    /// A `[package.metadata.lid_rs]` setting of the package whose manifest
    /// directory is `dir`, if the package declares it.
    #[implements(crate::phase::spec::TheCompanionIsTheMemberTheProcMacroCratesMetadataNames)]
    pub fn package_setting_at(&self, dir: &Path, key: &str) -> Option<String> {
        self.packages()
            .find(|package| self.package_dir_is(Foreign(*package), dir))
            .and_then(|package| setting_in(package, key))
    }

    /// The manifest directory of the workspace member named `name`, if
    /// there is one.
    #[implements(crate::phase::spec::ACompanionThatIsNotAWorkspaceMemberRefusesEveryEdit)]
    pub fn member_dir_named(&self, name: &str) -> Option<PathBuf> {
        self.packages()
            .filter(|package| self.is_member(Foreign(*package)))
            .find(|package| package.pointer("/name").and_then(serde_json::Value::as_str) == Some(name))
            .and_then(|package| package.pointer("/manifest_path").and_then(serde_json::Value::as_str))
            .and_then(|manifest| Path::new(manifest).parent().map(Path::to_path_buf))
    }

    /// The target kinds (`lib`, `bin`, `proc-macro`, `custom-build`, …) of
    /// the package whose manifest directory is `dir`.
    #[implements(crate::phase::spec::ACompileTimeSliceIsDisclosed)]
    pub fn target_kinds_at(&self, dir: &Path) -> Vec<String> {
        self.packages()
            .filter(|package| self.package_dir_is(Foreign(*package), dir))
            .flat_map(|package| package.pointer("/targets").and_then(serde_json::Value::as_array).cloned().unwrap_or_default())
            .flat_map(|target| target.pointer("/kind").and_then(serde_json::Value::as_array).cloned().unwrap_or_default())
            .filter_map(|kind| kind.as_str().map(str::to_string))
            .collect()
    }

    /// Whether a package's manifest directory is `dir`, compared canonically.
    #[implements(crate::phase::spec::ACompileTimeSliceIsDisclosed)]
    fn package_dir_is(&self, package: Foreign<'_, serde_json::Value>, dir: &Path) -> bool {
        let canonical = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        package
            .pointer("/manifest_path")
            .and_then(serde_json::Value::as_str)
            .and_then(|manifest| Path::new(manifest).parent().map(canonical))
            .is_some_and(|package_dir| package_dir == canonical(dir))
    }

    /// Whether a package is a workspace member: under full metadata,
    /// `packages` lists every dependency too, and `workspace_members` says
    /// which are the workspace's; a document without that list names only
    /// members.
    #[implements(crate::phase::spec::PhaseSevenRunsTheGateInOrderBeginningWithTheLldChecksPackagingEveryPublisherAtOnceWhenAnyPublish, crate::phase::spec::TheSlicesCrateIsTheOneHoldingItsLld)]
    fn is_member(&self, package: Foreign<'_, serde_json::Value>) -> bool {
        self.doc
            .pointer("/workspace_members")
            .and_then(serde_json::Value::as_array)
            .is_none_or(|members| package.pointer("/id").is_some_and(|id| members.contains(id)))
    }

    /// A cargo invocation rooted at the project.
    #[implements(spec::TheProjectRootComesFromCargoMetadata)]
    pub fn cargo(&self) -> Result<Command, CargoLidRsError> {
        let mut command = cargo_command();
        command.current_dir(self.root()?);
        Ok(command)
    }

    /// A git invocation rooted at the project.
    #[implements(spec::TheProjectRootComesFromCargoMetadata)]
    pub fn git(&self) -> Result<Command, CargoLidRsError> {
        let mut command = Command::new("git");
        command.current_dir(self.root()?);
        Ok(command)
    }
}

impl Project {
    /// A path-valued field of the metadata document.
    fn path_at(&self, pointer: &str) -> Result<PathBuf, String> {
        self.doc
            .pointer(pointer)
            .and_then(serde_json::Value::as_str)
            .map(PathBuf::from)
            .ok_or_else(|| format!("cargo metadata has no {pointer}"))
    }

    /// A `[workspace.metadata.lid_rs]` setting.
    fn workspace_setting(&self, key: &str) -> Option<String> {
        setting_in(&self.doc, key)
    }

    /// A `[package.metadata.lid_rs]` setting of the package whose manifest
    /// is at the workspace root, if there is one.
    fn root_package_setting(&self, key: &str) -> Option<String> {
        let root_manifest = self.root().ok()?.join("Cargo.toml");
        self.package_with_manifest(root_manifest.to_str()?)
            .and_then(|package| setting_in(package, key))
    }

    /// One `[workspace.metadata.lid_rs]` setting as the JSON node `cargo
    /// metadata` reports it, whatever its shape — falling back to the root
    /// package's `[package.metadata.lid_rs]` the way `mutation_scope` is
    /// read, since a lone package has no workspace table. A raw door: the
    /// reading of the node is the caller's (`phase::policy::gate_extra`), and
    /// this implements no claim.
    pub fn setting_node(&self, key: &str) -> Option<serde_json::Value> {
        node_in(&self.doc, key).or_else(|| {
            let root_manifest = self.root().ok()?.join("Cargo.toml");
            self.package_with_manifest(root_manifest.to_str()?)
                .and_then(|package| node_in(package, key))
        })
    }

    /// The dependencies the workspace member whose manifest directory is
    /// `dir` declares, each as the manifest's own spelling of the name (no
    /// hyphen conversion) paired with its `kind` as `cargo metadata` reports
    /// it (`None` for `[dependencies]`, `Some("dev")`, `Some("build")`), with
    /// no kind filtering — both readings are the caller's. A raw door: like
    /// `setting_node` above, this implements no claim.
    pub fn dependency_entries_at(&self, dir: &Path) -> Vec<(String, Option<String>)> {
        self.packages()
            .find(|package| self.package_dir_is(Foreign(*package), dir))
            .and_then(|package| package.pointer("/dependencies").and_then(serde_json::Value::as_array))
            .into_iter()
            .flatten()
            .filter_map(|dependency| {
                let name = dependency.pointer("/name").and_then(serde_json::Value::as_str)?.to_string();
                let kind = dependency.pointer("/kind").and_then(serde_json::Value::as_str).map(str::to_string);
                Some((name, kind))
            })
            .collect()
    }

    /// The package whose `manifest_path` is exactly `manifest`.
    fn package_with_manifest(&self, manifest: &str) -> Option<&serde_json::Value> {
        self.packages()
            .find(|package| package.pointer("/manifest_path").and_then(serde_json::Value::as_str) == Some(manifest))
    }

    /// The member packages, in metadata order.
    fn packages(&self) -> impl Iterator<Item = &serde_json::Value> {
        self.doc
            .pointer("/packages")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
    }
}

/// A `metadata.lid_rs.<key>` string setting on a metadata-bearing node.
fn setting_in(node: &serde_json::Value, key: &str) -> Option<String> {
    node.pointer(&format!("/metadata/lid_rs/{key}"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

/// The `[metadata.lid_rs] <key>` node under a workspace or package node,
/// as reported, without reading it.
fn node_in(node: &serde_json::Value, key: &str) -> Option<serde_json::Value> {
    node.pointer(&format!("/metadata/lid_rs/{key}")).cloned()
}

/// Whether any of a package's targets is a library kind — something
/// `cargo test --lib` can build.
fn has_library_target(package: &serde_json::Value) -> bool {
    package
        .pointer("/targets")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|target| target.pointer("/kind").and_then(serde_json::Value::as_array).into_iter().flatten())
        .filter_map(serde_json::Value::as_str)
        .any(is_library_kind)
}

/// The target kinds cargo builds as a library target.
fn is_library_kind(kind: &str) -> bool {
    matches!(kind, "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro")
}

/// The cargo binary this tool was itself invoked through.
pub(crate) fn cargo_command() -> Command {
    Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
}

/// Runs a command, returning stdout or a message including stderr.
pub(crate) fn capture(command: &mut Command) -> Result<String, String> {
    let output = command
        .output()
        .map_err(|e| format!("running {command:?}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{command:?} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("non-utf8 command output: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lid_rs::validates;

    /// A metadata document with the fields the project reads, for a root at
    /// `/w` whose only package is the root package.
    fn doc(workspace_metadata: &str, package_metadata: &str, kinds: &[&[&str]]) -> String {
        let packages: Vec<String> = kinds
            .iter()
            .enumerate()
            .map(|(i, kinds)| {
                let targets: Vec<String> =
                    kinds.iter().map(|k| format!(r#"{{"kind":["{k}"],"name":"p{i}"}}"#)).collect();
                let manifest = if i == 0 { "/w/Cargo.toml".to_string() } else { format!("/w/p{i}/Cargo.toml") };
                format!(
                    r#"{{"name":"p{i}","manifest_path":"{manifest}","metadata":{package_metadata},"targets":[{}]}}"#,
                    targets.join(",")
                )
            })
            .collect();
        format!(
            r#"{{"workspace_root":"/w","target_directory":"/w/target","metadata":{workspace_metadata},"packages":[{}]}}"#,
            packages.join(",")
        )
    }

    /// Two packages, the second a proc-macro crate naming `lid-rs` as its
    /// companion. Hand-gated with the accessors themselves: the phase
    /// slice's companion claims validate `policy::companion`, which reads
    /// through these.
    fn with_companion() -> Project {
        Project::from_json(&doc("null", r#"{"lid_rs":{"companion":"lid-rs"}}"#, &[&["lib"], &["proc-macro"]])).expect("parses")
    }

    #[test]
    fn a_package_setting_is_read_from_the_package_it_names() {
        let project = with_companion();
        assert_eq!(project.package_setting_at(Path::new("/w/p1"), "companion").as_deref(), Some("lid-rs"));
    }

    #[test]
    fn a_package_setting_is_absent_for_an_unset_key_or_an_unknown_directory() {
        let project = with_companion();
        assert_eq!(project.package_setting_at(Path::new("/w/p1"), "absent"), None);
        assert_eq!(project.package_setting_at(Path::new("/w/nowhere"), "companion"), None);
    }

    #[test]
    fn a_member_directory_is_found_by_package_name() {
        let project = with_companion();
        assert_eq!(project.member_dir_named("p1"), Some(PathBuf::from("/w/p1")));
        assert_eq!(project.member_dir_named("q"), None);
    }

    #[test]
    #[validates(spec::TheProjectRootComesFromCargoMetadata)]
    fn the_project_root_comes_from_cargo_metadata() {
        let project = Project::from_json(&doc("null", "null", &[&["lib"]])).expect("parses");
        assert_eq!(project.root().expect("root present"), PathBuf::from("/w"));
        assert_eq!(project.target_directory().expect("target present"), PathBuf::from("/w/target"));
    }

    #[test]
    #[validates(spec::TheProjectRootComesFromCargoMetadata)]
    fn subprocesses_run_at_the_project_root() {
        let project = Project::from_json(&doc("null", "null", &[&["lib"]])).expect("parses");
        let cargo = project.cargo().expect("cargo");
        let git = project.git().expect("git");
        assert_eq!(
            (cargo.get_current_dir(), git.get_current_dir()),
            (Some(Path::new("/w")), Some(Path::new("/w")))
        );
    }

    #[test]
    #[validates(spec::TheProjectRootComesFromCargoMetadata)]
    fn the_root_is_the_workspace_even_from_a_subdirectory() {
        // Under `cargo test` the current directory is this crate's directory,
        // a subdirectory of the workspace: the root must still be the workspace.
        let live = Project::load().expect("cargo metadata must succeed in this repository");
        let expected = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("crate dir has a parent");
        assert_eq!(live.root().expect("root present"), expected);
    }

    #[test]
    #[validates(spec::MutationScopeFallsBackFromWorkspaceToPackageToDiff)]
    fn mutation_scope_falls_back_from_workspace_to_package_to_diff() {
        let full = r#"{"lid_rs":{"mutation_scope":"full"}}"#;
        let diff = r#"{"lid_rs":{"mutation_scope":"diff"}}"#;
        let against_main = || Scope::Diff { base: "main".to_string() };
        let cases = [
            (full, "null", Scope::Full, "workspace metadata is read"),
            ("null", full, Scope::Full, "root package metadata is the fallback"),
            (diff, full, against_main(), "workspace wins over package"),
            ("null", "null", against_main(), "unset means diff against main"),
        ];
        for (workspace, package, expected, why) in cases {
            let project = Project::from_json(&doc(workspace, package, &[&["lib"]])).expect("parses");
            assert_eq!(project.configured_scope(), expected, "{why}");
        }
    }

    #[test]
    #[validates(crate::init::spec::InitTargetsThePackageInTheCurrentDirectory)]
    fn the_package_at_a_manifest_is_found_by_exact_path() {
        let project = Project::from_json(&doc("null", "null", &[&["lib"], &["bin"]])).expect("parses");
        assert_eq!(
            (project.package_at(Path::new("/w/Cargo.toml")), project.package_at(Path::new("/w/p1/Cargo.toml")), project.package_at(Path::new("/w/none/Cargo.toml"))),
            (Some("p0".to_string()), Some("p1".to_string()), None)
        );
    }

    #[test]
    #[validates(spec::MembersWithoutALibraryTargetAreSkipped)]
    fn members_without_a_library_target_are_skipped() {
        let project =
            Project::from_json(&doc("null", "null", &[&["lib"], &["bin"], &["proc-macro"], &["bin", "lib"]]))
                .expect("parses");
        assert_eq!(project.library_members(), vec!["p0", "p2", "p3"]);
    }
}
