//! Atomic claims for `lid-rs` itself. The `lid-rs-macros` slice's claims, held in its companion.
//!
//! Each item is one EARS claim. Nothing here has runtime behaviour; these
//! types exist so that citations are resolved by the compiler rather than by
//! grep.

pub mod spec;




#[cfg(test)]
mod tests {
    //! Pin tests: assert the exact observable registry state the citation
    //! macros must produce, established against the hand expansions and kept
    //! green across the swap to macro forms
    //! (`lid-rs-macros/src/lld.md § Equivalence`).

    use std::path::{Path, PathBuf};
    use std::process::Command;

    use crate::{Edge, IMPLEMENTATIONS, SPECS, Spec, VALIDATIONS, validates};

    /// True if `slice` holds an edge joining `spec` to `item`.
    fn has_edge(slice: &[Edge], spec: &str, item: &str) -> bool {
        slice.iter().any(|e| e.spec == spec && e.item == item)
    }

    #[test]
    #[validates(crate::lid_rs_macros::spec::DerivedSpecsCarryTheirDefinitionPath)]
    fn derived_specs_carry_their_definition_path() {
        assert_eq!(
            <crate::registry::spec::CanaryConfirmsRegistryPresence as Spec>::NAME,
            "lid_rs::registry::spec::CanaryConfirmsRegistryPresence"
        );
        assert_eq!(
            <crate::lid_rs_macros::spec::MalformedCitationsFailToCompile as Spec>::NAME,
            "lid_rs::lid_rs_macros::spec::MalformedCitationsFailToCompile"
        );
    }

    #[test]
    #[validates(crate::lid_rs_macros::spec::DerivedSpecsRegisterIntoSpecs)]
    fn derived_specs_register_into_specs() {
        let expected = [
            "lid_rs::registry::spec::LinkedRegistrationsAreEnumerable",
            "lid_rs::registry::spec::CanaryConfirmsRegistryPresence",
            "lid_rs::registry::spec::CanaryDetectsAStrippedRegistry",
            "lid_rs::lid_rs_macros::spec::DerivedSpecsCarryTheirDefinitionPath",
            "lid_rs::lid_rs_macros::spec::DerivedSpecsRegisterIntoSpecs",
            "lid_rs::lid_rs_macros::spec::ImplementsCitationsRegisterEdges",
            "lid_rs::lid_rs_macros::spec::ValidatesCitationsRegisterEdges",
            "lid_rs::lid_rs_macros::spec::ModuleCitationsTraceByContainment",
            "lid_rs::lid_rs_macros::spec::MalformedCitationsFailToCompile",
        ];
        for name in expected {
            assert!(
                SPECS.iter().any(|s| s.name == name),
                "spec not registered: {name}"
            );
        }
    }

    #[test]
    #[validates(crate::lid_rs_macros::spec::ImplementsCitationsRegisterEdges)]
    fn implements_citations_register_edges() {
        assert!(has_edge(
            &IMPLEMENTATIONS,
            <crate::registry::spec::CanaryConfirmsRegistryPresence as Spec>::NAME,
            "lid_rs::registry::canary::present"
        ));
        assert!(has_edge(
            &IMPLEMENTATIONS,
            <crate::registry::spec::CanaryDetectsAStrippedRegistry as Spec>::NAME,
            "lid_rs::registry::canary::triple_is_present"
        ));
    }

    #[test]
    #[validates(crate::lid_rs_macros::spec::ValidatesCitationsRegisterEdges)]
    fn validates_citations_register_edges() {
        assert!(has_edge(
            &VALIDATIONS,
            <crate::registry::spec::LinkedRegistrationsAreEnumerable as Spec>::NAME,
            "lid_rs::registry::canary::tests::linked_registrations_are_enumerable"
        ));
        assert!(has_edge(
            &VALIDATIONS,
            <crate::registry::spec::CanaryConfirmsRegistryPresence as Spec>::NAME,
            "lid_rs::registry::canary::tests::canary_confirms_registry_presence"
        ));
        assert!(has_edge(
            &VALIDATIONS,
            <crate::registry::spec::CanaryDetectsAStrippedRegistry as Spec>::NAME,
            "lid_rs::registry::canary::tests::canary_detects_a_stripped_registry"
        ));
    }

    #[test]
    #[validates(crate::lid_rs_macros::spec::ModuleCitationsTraceByContainment)]
    fn module_citations_trace_by_containment() {
        assert!(has_edge(
            &IMPLEMENTATIONS,
            <crate::registry::spec::LinkedRegistrationsAreEnumerable as Spec>::NAME,
            "lid_rs::registry"
        ));
    }

    /// One `TestCases` over the two fixture directories is the whole proof
    /// for every compile-time claim these two directories cover: the five
    /// malformations, the `#[validates]`-only async refusal
    /// (`fail/async_validates.rs`), the pins' argument refusal
    /// (`fail/pin_with_args.rs`), and the pins' unchanged expansion
    /// (`pass/pins.rs`, run as well as compiled). The `#[implements]` async
    /// citation and its runtime behaviour have their own directory and
    /// their own harness, beside this one (`lid-rs-macros/src/lld.md`,
    /// "Amendment 2026-09-25 (async)"); so does the mark vocabulary's own
    /// compile-time and registration claims, over
    /// `tests/ui/mark/{pass,fail}/` (`lid-rs-macros/src/lld.md`,
    /// "Amendment 2026-09-26 (mark vocabulary)"). A second harness over
    /// this module's own two directories would compile every fixture
    /// twice and prove nothing this one does not
    /// (`lid-rs-macros/src/lld.md`, "What lands by hand").
    #[test]
    #[validates(
        crate::lid_rs_macros::spec::MalformedCitationsFailToCompile,
        crate::lid_rs_macros::spec::AsyncCitationsFailToCompile,
        crate::lid_rs_macros::spec::PinsExpandToTheirItemUnchanged,
        crate::lid_rs_macros::spec::PinsRefuseArguments
    )]
    fn malformed_citations_fail_to_compile() {
        let t = trybuild::TestCases::new();
        t.compile_fail("tests/ui/fail/*.rs");
        t.pass("tests/ui/pass/*.rs");
    }

    /// One `TestCases` over `tests/ui/async/pass/` is the whole proof for
    /// the five claims `#[implements]` on an `async fn` makes true. Every
    /// fixture compiling is the citation compiling (`async_implements.rs`,
    /// `never_return.rs`, `macro_impl_return.rs`, `question_mark.rs`) and
    /// its returns coercing to the declared type as they would without the
    /// attribute (`coercion.rs`, which needs the fake return edge, and
    /// `impl_display.rs`, which must not get one). Every fixture is run as
    /// well as compiled, and two assert the span's runtime facts against
    /// `lid_rs::validate::captured` in their own `main`: a span opened
    /// while a second future is suspended nests under its own caller's
    /// span, never the suspended one's (`interleaved.rs`), and the span
    /// carries an outcome when its future returns and none when it panics
    /// (`outcome.rs`). The runtime assertions live in the fixtures, not in
    /// this library, because a lib-resident `async fn` citing
    /// `#[implements]` would stop this crate's own test target compiling
    /// while the macro's async arm is unimplemented
    /// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)",
    /// "Validation").
    #[test]
    #[validates(
        crate::lid_rs_macros::spec::AsyncImplementsCitationsCompile,
        crate::lid_rs_macros::spec::AsyncReturnValuesCoerceToTheDeclaredType,
        crate::lid_rs_macros::spec::AnAsyncImplementsSpanIsEnteredOnlyWhilePolledOrDropped,
        crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesAnOutcomeWhenItsFutureReturns,
        crate::lid_rs_macros::spec::AnAsyncImplementsSpanCarriesNoOutcomeWhenItsFuturePanics,
    )]
    fn an_async_implements_span_is_entered_only_while_polled_or_dropped() {
        let t = trybuild::TestCases::new();
        t.pass("tests/ui/async/pass/*.rs");
    }

    /// One `TestCases` over `tests/ui/mark/{pass,fail}/` is the whole proof
    /// for eight of the ten mark-vocabulary claims, plus the "compiles at
    /// all" half of the remaining two: a marked parameter and a marked fn
    /// each compile, run, and register one `Untraced`/`UntypedError` `Mark`
    /// into `lid_rs::MARKS` naming the citing item (`pass/marked_param.rs`,
    /// `pass/marked_fn.rs`); a `mut`-bound parameter records its bare
    /// identifier (`pass/mut_param.rs`); an unbounded generic parameter's
    /// mark passes unnoticed (`pass/unbounded_generic.rs`); an
    /// argument-position `impl Trait` parameter's mark skips the stale
    /// probe but still registers (`pass/impl_trait_param.rs`). A stale mark
    /// on an already-`Traceable` parameter, an unrecognized mark word at
    /// each position, a known word at the wrong position, a non-identifier
    /// parameter pattern, a mark left under `#[validates]` on the fn and on
    /// a parameter, and a mark on a receiver each fail to compile
    /// (`fail/`). The "no warnings" half of the two compiling claims needs
    /// a real, standalone build under the workspace's own lint table, which
    /// this harness cannot check (`rustc`'s own exit code says nothing
    /// about `-D warnings`), and gets its own validator,
    /// `a_marked_parameter_compiles_under_no_warnings`, below.
    #[test]
    #[validates(
        crate::lid_rs_macros::spec::AMarkedParameterCompilesUnderNoWarnings,
        crate::lid_rs_macros::spec::AMarkedFnCompilesUnderNoWarnings,
        crate::lid_rs_macros::spec::AnUntracedMarkRegistersItsItemAndParameter,
        crate::lid_rs_macros::spec::AnUntypedErrorMarkRegistersItsItemAlone,
        crate::lid_rs_macros::spec::AStaleMarkOnATraceableParameterFailsToCompile,
        crate::lid_rs_macros::spec::AMarkWordItsPositionDoesNotAcceptFailsToCompile,
        crate::lid_rs_macros::spec::AMarkOnANonIdentifierParameterFailsToCompile,
        crate::lid_rs_macros::spec::AnArgumentPositionImplTraitParameterSkipsTheStaleProbe,
        crate::lid_rs_macros::spec::AMarkOnAValidatesCitationFailsToCompile,
        crate::lid_rs_macros::spec::AMarkOnAReceiverFailsToCompile,
    )]
    fn a_stale_mark_on_a_traceable_parameter_fails_to_compile() {
        let t = trybuild::TestCases::new();
        t.pass("tests/ui/mark/pass/*.rs");
        t.compile_fail("tests/ui/mark/fail/*.rs");
    }

    #[test]
    #[validates(
        crate::lid_rs_macros::spec::AMarkedParameterCompilesUnderNoWarnings,
        crate::lid_rs_macros::spec::AMarkedFnCompilesUnderNoWarnings,
    )]
    fn a_marked_parameter_compiles_under_no_warnings() {
        let dir = mark_fixture_dir();
        write_mark_fixture(&dir);

        let build = cargo_in_fixture(&dir, &["build"], &[]);
        assert!(build.ok, "mark fixture failed to build:\n{}", build.output);

        let clippy = cargo_in_fixture(&dir, &["clippy"], &[]);
        assert!(
            clippy.ok,
            "mark fixture's own generated code is not clean under the workspace's own \
             lint table plus `warnings = \"deny\"` (no `-- -D warnings` needed, and none can be \
             passed: `cargo_in_fixture` appends `--offline` after its own args, which would land \
             after a `--` separator and break cargo's own flag parsing):\n{}",
            clippy.output
        );
    }

    /// A scratch directory only this test uses — never `doclink_fixture_dir()`,
    /// which the doc-link test removes concurrently.
    fn mark_fixture_dir() -> PathBuf {
        let dir = std::env::temp_dir().join("lid-rs-macros-mark-fixture");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).expect("scratch dir");
        dir
    }

    /// The real workspace root's `[workspace.lints]` table, read from
    /// `Cargo.toml` at test time and re-emitted as the fixture package's own
    /// `[lints]` table (a bare `[lints] workspace = true` would resolve against
    /// the fixture's own, absent, workspace) — delimited by its own header and
    /// the first following top-level `[` header that is not itself another
    /// `[workspace.lints...]` header (`rust`, `rustdoc` and `clippy` each open
    /// one), so the table this function returns carries all three, not only the
    /// first, and the validator cannot drift from the real table without a new
    /// dependency.
    fn workspace_lints_table() -> String {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../Cargo.toml");
        let text = std::fs::read_to_string(root).expect("root manifest reads");
        let start = text.find("[workspace.lints").expect("root manifest carries [workspace.lints...]");
        let after = &text[start..];
        let mut end = after.len();
        let mut searched_from = 0;
        while let Some(relative) = after[searched_from..].find("\n[") {
            let header_at = searched_from + relative + 1;
            if after[header_at..].starts_with("[workspace.lints") {
                searched_from = header_at + 1;
                continue;
            }
            end = header_at;
            break;
        }
        after[..end]
            .replacen("[workspace.lints.", "[lints.", usize::MAX)
            .replacen("[workspace.lints]", "[lints]", 1)
    }

    /// Writes the mark fixture package: its own `[workspace]` table (so this
    /// checkout does not adopt it, and so the workspace root's own
    /// `[workspace.lints]` table does not shadow the copy below), a path
    /// dependency on this checkout's `lid-rs`, the real root manifest's own
    /// `[workspace.lints]` table copied in as `[lints]` with one added line,
    /// `warnings = "deny"`, spliced immediately after `[lints.rust]` — cargo
    /// accepts the built-in `warnings` lint group in a `[lints.*]` table
    /// (measured, "Facts", above) — and a `src/lib.rs` carrying one marked
    /// parameter per pass-fixture shape (concrete, unbounded generic,
    /// argument-position `impl Trait`, `mut`-bound) and a marked fn, each
    /// parameter's own type not `Traceable`, each item `pub` with its own doc
    /// comment so `missing_docs` (`[lints.rust]`, denied) has nothing to find
    /// (PO ruling 2026-09-27 (mark vocabulary Phase 5 vacuity review) W1).
    fn write_mark_fixture(dir: &Path) {
        let lid_rs = Path::new(env!("CARGO_MANIFEST_DIR"));
        let lints = workspace_lints_table().replacen("[lints.rust]\n", "[lints.rust]\nwarnings = \"deny\"\n", 1);
        let manifest = format!(
            "[workspace]\n\n[package]\nname = \"lid-rs-mark-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
             [dependencies]\nlid-rs = {{ path = \"{}\" }}\n\n{}\n",
            lid_rs.display(),
            lints
        );
        std::fs::write(dir.join("Cargo.toml"), manifest).expect("fixture manifest writes");

        let lib_rs = "//! Mark-vocabulary clippy fixture: four parameter shapes and a\n\
             //! marked fn, each on a type that is not `Traceable`, built under the\n\
             //! workspace's own `[lints]` table.\n\
             \n\
             /// This fixture's own claim.\n\
             mod spec {\n    \
                 use lid_rs::Spec;\n\n    \
                 /// When probed, the fixture shall compile.\n    \
                 #[derive(Spec)]\n    \
                 #[lid(free)]\n    \
                 pub struct FixtureClaim;\n\
             }\n\n\
             /// Not `Traceable`, with a field the `mut`-bound shape mutates.\n\
             pub struct NotTraceable(u32);\n\n\
             /// A parameter marked `#[lid(untraced)]` on a concrete type that is\n\
             /// not `Traceable`.\n\
             #[lid_rs::implements(spec::FixtureClaim)]\n\
             pub fn marked_param(#[lid(untraced)] _value: &NotTraceable) {}\n\n\
             /// A parameter marked `#[lid(untraced)]` on an unbounded generic\n\
             /// parameter.\n\
             #[lid_rs::implements(spec::FixtureClaim)]\n\
             pub fn unbounded_generic<T>(#[lid(untraced)] _value: T) {}\n\n\
             /// A parameter marked `#[lid(untraced)]` on an argument-position\n\
             /// `impl Trait`, which skips the stale probe.\n\
             #[lid_rs::implements(spec::FixtureClaim)]\n\
             pub fn impl_trait_param(#[lid(untraced)] value: impl std::fmt::Display) {\n    \
                 let _ = value.to_string();\n\
             }\n\n\
             /// A parameter marked `#[lid(untraced)]` on a `mut`-bound identifier,\n\
             /// genuinely mutated so `unused_mut` cannot fire from the fixture's\n\
             /// own code.\n\
             #[lid_rs::implements(spec::FixtureClaim)]\n\
             pub fn mut_param(#[lid(untraced)] mut value: NotTraceable) -> u32 {\n    \
                 value.0 += 1;\n    \
                 value.0\n\
             }\n\n\
             /// A fn marked `#[lid(untyped_error)]`.\n\
             #[lid_rs::implements(spec::FixtureClaim)]\n\
             #[lid(untyped_error)]\n\
             pub fn marked_fn() -> Result<(), String> {\n    \
                 Ok(())\n\
             }\n";
        std::fs::write(dir.join("src/lib.rs"), lib_rs).expect("fixture lib.rs writes");
    }

    // ---- Doc-line spans -----------------------------------------------------
    //
    // `AppendedDocLinesStayCheckedForBrokenLinks` can only be witnessed by a
    // real proc-macro invocation compiled by rustc, followed by rustdoc's own
    // link-resolution pass: under `cargo test`, `expand.rs`'s functions run as
    // ordinary Rust and `proc_macro2` falls back to a zero-sized `Span` where
    // a call-site span and an identifier's span are the same value, and
    // neither `trybuild` (reads rustc's diagnostics, never runs rustdoc) nor
    // `cargo test --doc` (the gate never pairs `RUSTDOCFLAGS` with a test
    // step) can stand in (`lid-rs-macros/src/lld.md`, "Validating the fix").
    // So this test compiles a scratch package for real and runs the gate's
    // own `cargo doc` over it.

    /// The unresolvable intra-doc link the fixture's own doc comment
    /// carries — a name nothing in the fixture defines, distinctive enough
    /// that finding it in `cargo doc`'s output can only mean rustdoc's own
    /// diagnostic named it.
    const FIXTURE_LINK: &str = "TotallyUnresolvableFixtureLink";

    /// A scratch directory this test alone uses. Nothing else in the
    /// workspace shares `lid-rs-macros-doclink-fixture`, so a concurrent
    /// `cargo test` process recreating a same-named shared fixture directory
    /// cannot corrupt this one.
    fn doclink_fixture_dir() -> PathBuf {
        let dir = std::env::temp_dir().join("lid-rs-macros-doclink-fixture");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).expect("scratch dir");
        dir
    }

    /// Writes the fixture package to `dir`: its own `[workspace]` table so
    /// this checkout does not adopt it, a path dependency on this checkout's
    /// `lid-rs`, and a `src/lib.rs` shaped like the trybuild `pass/`
    /// fixtures — a local `mod spec` holding one `#[derive(Spec)]` claim and
    /// one fn carrying `#[implements(...)]` whose own doc comment carries
    /// [`FIXTURE_LINK`], which nothing in the fixture defines.
    fn write_doclink_fixture(dir: &Path) {
        let lid_rs = Path::new(env!("CARGO_MANIFEST_DIR"));
        let manifest = format!(
            "[workspace]\n\n[package]\nname = \"doclink-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nlid-rs = {{ path = \"{}\" }}\n",
            lid_rs.display()
        );
        std::fs::write(dir.join("Cargo.toml"), manifest).expect("fixture manifest");
        let lib = format!(
            "mod spec {{\n    use lid_rs::Spec;\n\n    /// When probed, the fixture shall compile.\n    #[derive(Spec)]\n    #[lid(free)]\n    pub struct FixtureClaim;\n}}\n\n/// See [`{FIXTURE_LINK}`] for details — a link nothing in this crate defines.\n#[lid_rs::implements(spec::FixtureClaim)]\npub fn traced() {{}}\n"
        );
        std::fs::write(dir.join("src/lib.rs"), lib).expect("fixture lib.rs");
    }

    /// The `cargo` binary this test binary was itself invoked through, never
    /// a different `cargo` that happens to be on `PATH`
    /// (`cargo-lid-rs/src/project.rs`'s `cargo_command`, the same pattern).
    fn fixture_cargo() -> Command {
        Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
    }

    /// One `cargo` invocation's outcome: whether it exited successfully, and
    /// its combined stdout and stderr. A named struct rather than a `(bool,
    /// String)` tuple so no function here takes a bare `bool` parameter
    /// (`clippy.toml`'s `max-fn-params-bools = 0`).
    struct Ran {
        /// Whether the command exited successfully.
        ok: bool,
        /// Combined stdout and stderr, interleaved in capture order.
        output: String,
    }

    /// Runs `cargo <args>` inside the fixture at `dir`, isolated from
    /// whatever this test binary itself inherited: a dedicated target
    /// directory so the nested build can never collide with or be
    /// redirected by this workspace's own, `RUSTFLAGS`/`RUSTDOCFLAGS`
    /// cleared so an ambient value meant for a different build cannot leak
    /// in before `envs` sets what this one call actually wants, and
    /// `--offline` so the fixture can never silently reach the network — the
    /// already-populated local registry cache is what resolves `lid-rs`'s
    /// own dependencies here.
    fn cargo_in_fixture(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> Ran {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/doclink-fixture-target");
        let mut command = fixture_cargo();
        command
            .current_dir(dir)
            .args(args)
            .arg("--offline")
            .env("CARGO_TARGET_DIR", &target)
            .env_remove("RUSTFLAGS")
            .env_remove("RUSTDOCFLAGS");
        for (key, value) in envs {
            command.env(key, value);
        }
        let output = command.output().expect("cargo runs");
        let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        Ran { ok: output.status.success(), output: text }
    }

    /// What the fixture's `cargo doc` run showed — the three-way split the
    /// test needs to fail for the right reason (`lid-rs-macros/src/lld.md`,
    /// "Validating the fix"): the link was reported, rustdoc ran and stayed
    /// silent about it, or the build never reached rustdoc's broken-link
    /// pass at all.
    enum DocOutcome {
        /// `cargo doc` failed, naming [`FIXTURE_LINK`] as unresolved: the fix
        /// is present.
        LinkReported,
        /// `cargo doc` succeeded: rustdoc's pass ran but the appended doc
        /// line's own span is still switching the check off for the whole
        /// item — today's bug.
        RanSilently,
        /// `cargo doc` failed, but never by naming [`FIXTURE_LINK`]: the
        /// build never reached rustdoc's broken-link pass at all.
        NeverReachedRustdoc,
    }

    /// Classifies a fixture `cargo doc` run into a [`DocOutcome`] — one flow
    /// decision, no work of its own.
    fn classify_doc_run(run: &Ran) -> DocOutcome {
        let names_the_link = run.output.contains(FIXTURE_LINK) && run.output.contains("unresolved link");
        match (run.ok, names_the_link) {
            (false, true) => DocOutcome::LinkReported,
            (true, _) => DocOutcome::RanSilently,
            (false, false) => DocOutcome::NeverReachedRustdoc,
        }
    }

    /// The fixture's own doc comment carries an unresolvable link;
    /// `#[implements]`'s appended doc line must not switch rustdoc's
    /// broken-link check off for the item it decorates. A real package is
    /// compiled and `cargo doc` is run over it with the gate's own
    /// `RUSTDOCFLAGS` — the only witness that can tell a real macro
    /// invocation's span from `proc_macro2`'s fallback, which a unit test
    /// cannot (`lid-rs-macros/src/lld.md`, "Validating the fix"). A
    /// preceding plain `cargo build` separates an environment or dependency
    /// failure from the property under test, so a red run here is red for
    /// the fix's absence and not for the sandbox.
    #[test]
    #[validates(crate::lid_rs_macros::spec::AppendedDocLinesStayCheckedForBrokenLinks)]
    fn appended_doc_lines_stay_checked_for_broken_links() {
        let dir = doclink_fixture_dir();
        write_doclink_fixture(&dir);

        let build = cargo_in_fixture(&dir, &["build"], &[]);
        assert!(
            build.ok,
            "fixture never reached rustdoc: `cargo build` itself failed \
             (an environment or dependency problem, not the property under test):\n{}",
            build.output
        );

        let doc = cargo_in_fixture(
            &dir,
            &["doc", "--no-deps", "--document-private-items"],
            &[("RUSTDOCFLAGS", "-D rustdoc::broken_intra_doc_links")],
        );
        match classify_doc_run(&doc) {
            DocOutcome::LinkReported => {}
            DocOutcome::RanSilently => panic!(
                "rustdoc ran and stayed silent about `{FIXTURE_LINK}`: the appended doc line's \
                 call-site span is still switching off the broken-link check for the whole item \
                 (the bug `AppendedDocLinesStayCheckedForBrokenLinks` names; fixed by respanning \
                 `doc_attrs` at Phase 7):\n{}",
                doc.output
            ),
            DocOutcome::NeverReachedRustdoc => panic!(
                "the fixture's `cargo doc` failed, but never by naming `{FIXTURE_LINK}`: the build \
                 never reached rustdoc's broken-link pass (an environment or dependency problem, \
                 not the property under test):\n{}",
                doc.output
            ),
        }
    }
}
