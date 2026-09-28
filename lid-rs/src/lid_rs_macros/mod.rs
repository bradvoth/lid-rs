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

    // ---- The parameter bound -------------------------------------------------
    //
    // Two validators, one per red-table shape (`lid-rs-macros/src/lld.md`,
    // "Amendment 2026-09-27 (the parameter bound)", "Validation" and "Red at
    // Phase 5, per claim"): the shared trybuild harness over
    // `tests/ui/param_bound/{pass,fail}/`, and the widened clippy scratch-crate
    // validator, whose own fixture crate carries two `#[cfg(test)]` tests of
    // its own — the async counter test and the end-to-end validator, over a
    // real, `#[implements]`-cited fn and a real captured trace (Phase 1
    // correction 0b9fbda: an earlier draft ran the end-to-end validator as a
    // fixture claim inside this crate's own test module instead, which rose
    // `trace.md`'s own free-claim count and so was refused by
    // `Step::FreeMarks`).

    /// One `TestCases` over `tests/ui/param_bound/{pass,fail}/` is the whole
    /// proof for six of this document's own nine claims. `observed` is still
    /// today's, so neither `fail/` fixture is refused: `compile_fail` reports
    /// both as unexpected passes and the one shared test is red for that
    /// reason alone — which is also why the three claims implemented by
    /// `recordable_param`'s own filtering data
    /// (`AReceiverIsNeverRecorded`, `AMarkedParameterCarriesNoParamField`,
    /// `AClosureOrFnValueParameterCarriesNoParamField`) and the trybuild half
    /// of `ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded` are red
    /// only through this same neighbour, never on their own `pass/` fixture
    /// (README §6.4; `lid-rs-macros/src/lld.md`, "Red at Phase 5, per
    /// claim"). `ARecordableParametersFieldIsCarriedOnTheSpan`'s own sync
    /// half, `ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded`, and
    /// `AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll` share the
    /// widened clippy scratch-crate validator below, whose own fixture crate
    /// carries both the end-to-end check and the async counter check as its
    /// own two tests.
    #[test]
    #[validates(
        crate::lid_rs_macros::spec::AReceiverIsNeverRecorded,
        crate::lid_rs_macros::spec::AMarkedParameterCarriesNoParamField,
        crate::lid_rs_macros::spec::AClosureOrFnValueParameterCarriesNoParamField,
        crate::lid_rs_macros::spec::ANonIdentifierPatternCoveredParameterFailsToCompile,
        crate::lid_rs_macros::spec::ACoveredParameterThatIsNotTraceableFailsToCompile,
        crate::lid_rs_macros::spec::ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded,
    )]
    fn a_receiver_is_never_recorded() {
        let t = trybuild::TestCases::new();
        t.pass("tests/ui/param_bound/pass/*.rs");
        t.compile_fail("tests/ui/param_bound/fail/*.rs");
    }

    // ---- The parameter bound: the widened clippy scratch-crate validator ----

    /// A scratch directory only this test uses — distinct from
    /// [`mark_fixture_dir`] and [`doclink_fixture_dir`], which other tests
    /// use concurrently.
    fn param_bound_fixture_dir() -> PathBuf {
        let dir = std::env::temp_dir().join("lid-rs-macros-param-bound-fixture");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).expect("scratch dir");
        dir
    }

    /// The parameter-bound clippy fixture's own `src/lib.rs`: one `pub`,
    /// documented, `#[implements]`-cited fn per `pass/` shape under
    /// `tests/ui/param_bound/pass/`, plus one `async fn` shape whose covered
    /// parameter's own `Traceable::record` increments a static counter, and
    /// one further, private `#[implements]`-cited fn on the fixture's own
    /// claim. Its own `#[cfg(test)] mod tests` reads the counter back three
    /// times, the only place its increment can be observed, and calls the
    /// further fn under two real captured traces so `distinct_inputs` can be
    /// asked of a real, recorded trace rather than a hand-built one
    /// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
    /// bound)", "Validation").
    const PARAM_BOUND_FIXTURE_LIB: &str = r#"
//! Parameter-bound clippy fixture: one `pub`, documented, `#[implements]`-
//! cited fn per `pass/` shape under `tests/ui/param_bound/pass/`, plus one
//! `async fn` shape with a covered parameter, and one further, private
//! `#[implements]`-cited fn its own `#[cfg(test)] mod tests` calls under a
//! real captured trace, built under the workspace's own `[lints]` table.

use std::sync::atomic::{AtomicUsize, Ordering};

/// This fixture's own claim.
mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

/// Not `Traceable`: the receiver and marked-parameter shapes' own type.
pub struct NotTraceable(u32);

impl NotTraceable {
    /// A method whose receiver's own type is not `Traceable`, plus one
    /// concrete, covered parameter — the receiver shape.
    #[lid_rs::implements(spec::FixtureClaim)]
    pub fn receiver_shape(&self, value: u32) -> u32 {
        value
    }
}

/// A parameter marked `#[lid(untraced)]` on a type that is not `Traceable`
/// — the marked-parameter shape.
#[lid_rs::implements(spec::FixtureClaim)]
pub fn marked_param_shape(#[lid(untraced)] value: NotTraceable) -> u32 {
    value.0
}

/// `handler: impl FnMut(&str)` — the `impl Fn` closure shape.
#[lid_rs::implements(spec::FixtureClaim)]
pub fn closure_param_shape(mut handler: impl FnMut(&str)) {
    handler("closure_param_shape");
}

/// `handler: &mut dyn FnMut(&str)` — the reference-to-closure shape.
#[lid_rs::implements(spec::FixtureClaim)]
pub fn reference_to_closure_param_shape(handler: &mut dyn FnMut(&str)) {
    handler("reference_to_closure_param_shape");
}

/// A bare generic parameter bounded by `FnMut` — the bare-generic-bound
/// shape.
#[lid_rs::implements(spec::FixtureClaim)]
pub fn bare_generic_fn_param_shape<F: FnMut(&str)>(mut handler: F) {
    handler("bare_generic_fn_param_shape");
}

/// Three closure/fn-value shapes at once: boxed, optionally referenced, and
/// nested inside a `Vec` — the container-of-closure shape.
#[lid_rs::implements(spec::FixtureClaim)]
pub fn container_of_closure_param_shape(
    boxed: Box<dyn Fn()>,
    optional: Option<&dyn Fn(u8)>,
    nested: Vec<Box<dyn Fn()>>,
) {
    boxed();
    if let Some(f) = optional {
        f(1);
    }
    for f in &nested {
        f();
    }
}

/// `value: impl core::fmt::Debug + lid_rs::Traceable` — the non-`Fn`-family
/// `impl Trait` shape, whose own written bound names `Traceable`.
#[lid_rs::implements(spec::FixtureClaim)]
pub fn non_fn_impl_trait_param_shape(value: impl core::fmt::Debug + lid_rs::Traceable) -> String {
    format!("{value:?}")
}

/// `#[trace(skip)]`: `RECORDED` is `false` — the recorded-skip shape's own
/// type.
#[derive(lid_rs::Traceable)]
#[trace(skip)]
pub struct Hidden(u32);

/// A parameter whose type's `RECORDED` is `false` — the recorded-skip
/// shape.
#[lid_rs::implements(spec::FixtureClaim)]
pub fn recorded_skip_param_shape(value: Hidden) -> u32 {
    value.0
}

/// How many times [`Counted`]'s own `record` ran.
pub static CALLS: AtomicUsize = AtomicUsize::new(0);

/// A `Traceable` type whose `record` increments [`CALLS`] — how the async
/// shape's "exactly one call" is read back, in the same process it was
/// incremented.
pub struct Counted(pub u32);

impl lid_rs::Traceable for Counted {
    const NOUN: &'static str = "Counted";

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        CALLS.fetch_add(1, Ordering::SeqCst);
        write!(f, "{}", self.0)
    }
}

/// A future that returns `Pending` exactly once, waking itself first, then
/// `Ready(())` — so the async shape below is polled more than once, which
/// is what a once-per-poll bug would over-count against.
struct Yield {
    /// Whether this future has already returned `Pending` once.
    yielded: bool,
}

impl std::future::Future for Yield {
    type Output = ();

    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<()> {
        if self.yielded {
            std::task::Poll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        }
    }
}

/// An `async fn` with one covered parameter, yielding twice before it
/// returns — the async shape.
#[lid_rs::implements(spec::FixtureClaim)]
pub async fn async_shape(value: Counted) -> u32 {
    Yield { yielded: false }.await;
    Yield { yielded: false }.await;
    value.0
}

#[cfg(test)]
mod tests {
    //! Two end-to-end checks over this fixture's own real, `#[implements]`-
    //! cited fns: [`AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll`]'s
    //! own "compiles, and only one call is made" half, where
    //! [`super::async_shape`] is driven to completion under a captured
    //! trace, polled by hand more than once, and [`super::CALLS`] is read
    //! back in this same process three times — the only place its
    //! increment can be observed; and a real-trace check of
    //! `distinct_inputs` over [`traced`], a second `#[implements]`-cited fn
    //! this module adds.

    use super::*;
    use std::task::{Context, Poll};

    /// A no-op waker: nothing here drives an executor's own wake queue, since
    /// the test below polls the future by hand. Lives here, not at the
    /// crate root: nothing outside this test module ever calls it, and the
    /// crate root's own `lib` build denies dead code.
    fn noop_waker() -> std::task::Waker {
        use std::task::{RawWaker, RawWakerVTable, Waker};

        /// The vtable's clone, wake, wake-by-ref and drop functions: all no-ops.
        fn no_op(_: *const ()) {}
        /// The vtable's clone function: hands back the same no-op raw waker.
        fn clone(_: *const ()) -> RawWaker {
            RawWaker::new(std::ptr::null(), &VTABLE)
        }
        /// The waker's own vtable, built from the two functions above.
        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, no_op, no_op, no_op);
        unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
    }

    /// Drives [`async_shape`](super::async_shape) to completion under a
    /// captured trace, polling it by hand more than once, and reads
    /// [`CALLS`](super::CALLS) back three times: before any poll, after the
    /// first poll (which returns `Pending`, since the body yields before it
    /// completes), and after completion — pinning the recording call to the
    /// first poll itself, not merely to some point before completion.
    #[test]
    fn async_shape_records_its_parameter_once() {
        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);

        let (trace, done) = lid_rs::validate::captured(|| {
            let mut fut = std::pin::pin!(async_shape(Counted(7)));
            let before_any_poll = CALLS.load(Ordering::SeqCst);
            let _ = fut.as_mut().poll(&mut cx);
            let after_first_poll = CALLS.load(Ordering::SeqCst);
            let value = loop {
                if let Poll::Ready(value) = fut.as_mut().poll(&mut cx) {
                    break value;
                }
            };
            let after_completion = CALLS.load(Ordering::SeqCst);
            (value, before_any_poll, after_first_poll, after_completion)
        });
        let (value, before_any_poll, after_first_poll, after_completion) =
            done.expect("async_shape must not panic");

        assert_eq!(value, 7);
        assert_eq!(trace.spans.len(), 1, "expected exactly one span, found {:?}", trace.spans);
        assert_eq!(before_any_poll, 0, "CALLS read before any poll");
        assert_eq!(after_first_poll, 1, "CALLS read after the first poll");
        assert_eq!(after_completion, 1, "CALLS read after completion");
    }

    /// A real, `#[implements]`-cited fn with one concrete, `Traceable`
    /// parameter and one `#[trace(skip)]`-typed parameter, called under a
    /// real captured trace by the test below.
    #[lid_rs::implements(super::spec::FixtureClaim)]
    fn traced(value: u32, hidden: Hidden) -> u32 {
        value + hidden.0
    }

    /// The end-to-end check (real values, real trace): with two differing
    /// values, `distinct_inputs` must accept the trace; with two repeated
    /// values, it must not; and the recorded set must be exactly the
    /// concrete parameter's own field, never the `#[trace(skip)]`-typed
    /// one's. All three conditions are checked independently — a single
    /// failing `assert!` would stop before the others ran — and reported
    /// together.
    #[test]
    fn traced_parameters_drive_distinct_inputs() {
        let fixture_spec = lid_rs::SPECS
            .iter()
            .find(|s| s.name == <super::spec::FixtureClaim as lid_rs::Spec>::NAME)
            .expect("the fixture's own claim is registered");

        let (differing, done) = lid_rs::validate::captured(|| {
            traced(1, Hidden(9));
            traced(2, Hidden(9));
        });
        done.expect("traced must not panic");

        let (repeated, done) = lid_rs::validate::captured(|| {
            traced(1, Hidden(9));
            traced(1, Hidden(9));
        });
        done.expect("traced must not panic");

        let mut failures = Vec::new();
        if !lid_rs::validate::distinct_inputs(&differing, fixture_spec) {
            failures.push(format!(
                "two differing recorded values must satisfy distinct_inputs: {:?}",
                differing.spans
            ));
        }
        if lid_rs::validate::distinct_inputs(&repeated, fixture_spec) {
            failures.push(format!(
                "two repeated recorded values must not satisfy distinct_inputs: {:?}",
                repeated.spans
            ));
        }
        let expected = vec![("lid.param.value".to_string(), "1".to_string())];
        if differing.spans[0].fields != expected {
            failures.push(format!(
                "the covered parameter's field must be recorded and the `#[trace(skip)]`-typed \
                 one must stay absent: expected {expected:?}, found {:?}",
                differing.spans[0].fields
            ));
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
"#;

    /// Writes the parameter-bound clippy fixture package: its own
    /// `[workspace]` table, a path dependency on this checkout's `lid-rs`,
    /// the real root manifest's own `[lints]` table with `warnings = "deny"`
    /// spliced in — the same manifest shape [`write_mark_fixture`] builds —
    /// and [`PARAM_BOUND_FIXTURE_LIB`] as `src/lib.rs`.
    fn write_param_bound_fixture(dir: &Path) {
        let lid_rs = Path::new(env!("CARGO_MANIFEST_DIR"));
        let lints = workspace_lints_table().replacen("[lints.rust]\n", "[lints.rust]\nwarnings = \"deny\"\n", 1);
        let manifest = format!(
            "[workspace]\n\n[package]\nname = \"lid-rs-param-bound-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
             [dependencies]\nlid-rs = {{ path = \"{}\" }}\n\n{}\n",
            lid_rs.display(),
            lints
        );
        std::fs::write(dir.join("Cargo.toml"), manifest).expect("fixture manifest writes");
        std::fs::write(dir.join("src/lib.rs"), PARAM_BOUND_FIXTURE_LIB).expect("fixture lib.rs writes");
    }

    /// The widened clippy scratch-crate validator (PO ruling 2026-09-27
    /// (mark vocabulary Phase 5 vacuity review) W1's own shape), and the home
    /// of the end-to-end validator (Phase 1 correction 0b9fbda): every
    /// `pass/` shape must compile clean under the workspace's own lint
    /// table; `cargo test` inside the fixture then runs the fixture's own two
    /// tests — the async shape's own recording call read back at exactly
    /// one, and a real, `#[implements]`-cited fn's recorded parameters
    /// driving `distinct_inputs` — both genuinely red today, since nothing
    /// calls `record_param` yet: the counter stays zero and no span carries
    /// `lid.param.*` (`lid-rs-macros/src/lld.md`, "Red at Phase 5, per
    /// claim").
    #[test]
    #[validates(
        crate::lid_rs_macros::spec::ARecordableParametersFieldIsCarriedOnTheSpan,
        crate::lid_rs_macros::spec::ACoveredParametersValueIsRecordedWhenItsTypeIsRecorded,
        crate::lid_rs_macros::spec::ACoveredParametersFieldIsEmptyWhenItsTypeIsNotRecorded,
        crate::lid_rs_macros::spec::AnAsyncImplementsSpanRecordsItsParametersOnceNotOncePerPoll,
        crate::validate::spec::TheDistinctInputsRuleIsSatisfiedByDifferingRecordedParameters,
        crate::validate::spec::TheDistinctInputsRuleIsNotSatisfiedByRepeatedRecordedParameters,
    )]
    fn an_async_implements_span_records_its_parameters_once_not_once_per_poll() {
        let dir = param_bound_fixture_dir();
        write_param_bound_fixture(&dir);

        let build = cargo_in_fixture(&dir, &["build"], &[]);
        assert!(build.ok, "param-bound fixture failed to build:\n{}", build.output);

        let clippy = cargo_in_fixture(&dir, &["clippy"], &[]);
        assert!(
            clippy.ok,
            "param-bound fixture's own generated code is not clean under the workspace's own \
             lint table plus `warnings = \"deny\"`:\n{}",
            clippy.output
        );

        let test = cargo_in_fixture(&dir, &["test"], &[]);
        assert!(
            test.ok,
            "the fixture's own tests failed — either the async shape's own recording call did \
             not run exactly once, before its future completes, not once per poll, or the traced \
             fn's own recorded parameters did not drive distinct_inputs correctly:\n{}",
            test.output
        );
    }

    // ---- Amendment 2026-09-28 (the error bound) ---------------------------

    /// One `TestCases` over `tests/ui/error_bound/{pass,fail}/` is the whole
    /// proof for the error bound and its stale rule: an unmarked fn whose
    /// resolved return type is `Result<_, E>` with `E` not provably
    /// `Outcome` fails to compile, whether `E` is a plain non-`Outcome`
    /// type, an unbounded generic, reached through a type alias, or on an
    /// `async fn` (`fail/unmarked_*.rs`); a fn marked `#[lid(untyped_error)]`
    /// is exempt, whether its error type is concrete or an unbounded
    /// generic (`pass/marked_*.rs`); and a stale `#[lid(untyped_error)]`
    /// mark fails to compile in each of its three forms — an `E` already
    /// provably `Outcome`, a return type that is not a `Result` at all, and
    /// a written return type naming `impl` (`fail/stale_*.rs`).
    #[test]
    #[validates(
        crate::lid_rs_macros::spec::AnErrorTypeThatIsNotOutcomeFailsToCompile,
        crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnAnOutcomeErrorFailsToCompile,
        crate::lid_rs_macros::spec::AStaleUntypedErrorMarkOnANonResultReturnFailsToCompile,
        crate::lid_rs_macros::spec::AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile,
    )]
    fn an_error_type_that_is_not_outcome_fails_to_compile() {
        let t = trybuild::TestCases::new();
        t.pass("tests/ui/error_bound/pass/*.rs");
        t.compile_fail("tests/ui/error_bound/fail/*.rs");
    }
}
