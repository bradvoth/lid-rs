#![doc = include_str!("lld.md")]

pub mod catalog;
pub mod coach;
pub mod conformance;
pub mod headless_canopy_agent;
pub mod layout;
pub mod lld_review;
pub mod init;
pub mod mapping;
pub mod mutants;
pub mod phase;
pub mod project;
pub mod runtime;
pub mod shape_report;
pub mod spec;
pub mod sync;

use lid_rs::{Outcome, Traceable, implements};

/// A borrowed view of a type this crate does not own, so that a cited fn's
/// parameter can meet the [`Traceable`] bound.
///
/// Records by the fixed name `"Foreign"`, following the wrapper convention in
/// `lid-rs/src/vocab/lld.md` — "a generic impl's `NOUN` is one literal
/// regardless of `T`" — with the parameter's own name distinguishing one
/// recording from another.
///
/// One per crate that needs it: this is cargo-lid-rs's own, not
/// lid-rs-shape's. It is crate-private, the least visibility the compiler
/// accepts, `pub` signatures that name it included.
pub(crate) struct Foreign<'a, T: ?Sized>(pub(crate) &'a T);

impl<T: ?Sized> Clone for Foreign<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: ?Sized> Copy for Foreign<'_, T> {}

impl<T: ?Sized> core::ops::Deref for Foreign<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.0
    }
}

impl<T: ?Sized> Traceable for Foreign<'_, T> {
    const NOUN: &'static str = "Foreign";
}

/// Wraps a reference, so a caller can pass `borrowed.into()` where a
/// `Foreign` is expected.
impl<'a, T: ?Sized> From<&'a T> for Foreign<'a, T> {
    fn from(borrowed: &'a T) -> Self {
        Self(borrowed)
    }
}

/// Usage shown for missing or unknown subcommands.
const USAGE: &str = "usage: cargo lid-rs <mutants [--full] [--diff-base <ref>] | init [--lid-rs-path <dir>] | new <name> [--lid-rs-path <dir>] | sync [--check] | phase-check <n> [--slice <name>] | gate-status [--slice <name>] | lld-check [--slice <name>] | canopy [--slice <name>] [--door <url>] [--max-cost <amount>] | coach [--package <name> | --workspace] [--slice <name>] [--door <url>] [--max-cost <amount>] | shape | conform | runtime | hook <pre-tool | post-edit | stop>>";

/// The name cargo inserts as the first argument when it runs an external
/// subcommand: `cargo lid-rs mutants` arrives as `["lid-rs", "mutants"]`.
const CARGO_SUBCOMMAND: &str = "lid-rs";

/// Entry point: normalises cargo's argument protocol, then dispatches.
pub fn run(args: &[String]) -> Result<(), String> {
    Ok(dispatch(without_cargo_subcommand_name(args))?)
}

/// The arguments with cargo's inserted subcommand name removed, if present.
#[implements(spec::CargoInsertedSubcommandNameIsDiscarded)]
fn without_cargo_subcommand_name(args: &[String]) -> &[String] {
    if args.first().is_some_and(|first| first == CARGO_SUBCOMMAND) {
        &args[1..]
    } else {
        args
    }
}

/// The crate root's message error: the text a failing leaf composed, for
/// [`dispatch`], [`Project`](crate::project::Project)'s four cargo-metadata
/// accessors — [`root`](crate::project::Project::root),
/// [`target_directory`](crate::project::Project::target_directory),
/// [`cargo`](crate::project::Project::cargo) and
/// [`git`](crate::project::Project::git) — and the nine fns of
/// [`mutants`] that run cargo, cargo-mutants and git to plan and execute the
/// mutation gate.
///
/// A one-variant enum rather than a bare `String`, because the error bound
/// (README §6.5) requires the `Result` error type of every `#[implements]`-cited
/// fn to implement [`Outcome`] unless the fn carries `#[lid(untyped_error)]`.
/// `From` both ways keeps each `String` producer and consumer of the error
/// unchanged.
///
/// The variant's field is named, not positional, and that is chosen for the
/// shape pass: `From<String>`'s body is then a struct literal, which is not a
/// call form F1 admits, so the conversion is a leaf. A tuple constructor reads
/// as a call, since telling it from one would mean resolving the name; the
/// conversion would then be flow, and rule V would deny its `String`
/// parameter, which the trait fixes.
#[derive(Debug, Outcome)]
pub enum CargoLidRsError {
    /// The one way this error occurs: a message a failing leaf composed.
    Failed {
        /// The message text, unchanged from what the failing leaf composed.
        message: String,
    },
}

impl From<String> for CargoLidRsError {
    fn from(message: String) -> Self {
        Self::Failed { message }
    }
}

impl From<CargoLidRsError> for String {
    fn from(error: CargoLidRsError) -> Self {
        match error {
            CargoLidRsError::Failed { message } => message,
        }
    }
}

/// [`dispatch`]'s `new` arm reaches [`init::run_new`] through `.map_err`, so
/// the init slice's error crosses into this crate root's.
impl From<init::InitError> for CargoLidRsError {
    fn from(error: init::InitError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// [`dispatch`]'s `shape` arm reaches [`shape_report::run`] through
/// `.map_err`, so the shape-report slice's error crosses into this crate
/// root's.
impl From<shape_report::ShapeReportError> for CargoLidRsError {
    fn from(error: shape_report::ShapeReportError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// [`dispatch`]'s `conform` arm reaches [`conformance::run`] through
/// `.map_err`, so the conformance slice's error crosses into this crate
/// root's.
impl From<conformance::ConformanceError> for CargoLidRsError {
    fn from(error: conformance::ConformanceError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// [`dispatch`]'s `phase-check` arm reaches [`phase::run`] through
/// `.map_err`, so the phase slice's error crosses into this crate root's.
impl From<phase::PhaseError> for CargoLidRsError {
    fn from(error: phase::PhaseError) -> Self {
        Self::Failed { message: String::from(error) }
    }
}

/// Dispatches to one subcommand.
#[implements(spec::UnknownSubcommandsFailWithUsage)]
fn dispatch(args: &[String]) -> Result<(), CargoLidRsError> {
    match args.first().map(String::as_str) {
        Some("mutants") => mutants::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("init") => init::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("new") => init::run_new(&args[1..]).map_err(CargoLidRsError::from),
        Some("sync") => sync::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("phase-check") => phase::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("gate-status") => phase::gate_status(&args[1..]).map_err(CargoLidRsError::from),
        Some("lld-check") => lld_review::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("canopy") => headless_canopy_agent::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("coach") => coach::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("shape") => shape_report::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("conform") => conformance::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("runtime") => runtime::run(&args[1..]).map_err(CargoLidRsError::from),
        Some("hook") => phase::hook(&args[1..]).map_err(CargoLidRsError::from),
        Some(other) => Err(format!("unknown subcommand `{other}`\n{USAGE}").into()),
        None => Err(USAGE.to_string().into()),
    }
}

#[cfg(test)]
mod intent_graph {
    //! This crate's instance of the graph checks (README §4.2).
    lid_rs::intent_graph!();
}

#[cfg(test)]
mod tests {
    use super::*;
    use lid_rs::validates;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| (*a).to_string()).collect()
    }

    #[test]
    #[validates(spec::CargoInsertedSubcommandNameIsDiscarded)]
    fn cargo_inserted_subcommand_name_is_discarded() {
        let cases: [(&[&str], &[&str]); 4] = [
            (&["lid-rs", "mutants", "--full"], &["mutants", "--full"]),
            (&["mutants", "--full"], &["mutants", "--full"]),
            (&[], &[]),
            // Only the leading position is cargo's; elsewhere it is an ordinary argument.
            (&["mutants", "lid-rs"], &["mutants", "lid-rs"]),
        ];
        for (input, expected) in cases {
            assert_eq!(without_cargo_subcommand_name(&args(input)), args(expected).as_slice());
        }
    }

    #[test]
    #[validates(spec::UnknownSubcommandsFailWithUsage)]
    fn unknown_subcommands_fail_with_usage() {
        let unknown = run(&args(&["lid-rs", "bogus"])).expect_err("unknown subcommand must fail");
        assert!(unknown.contains("bogus") && unknown.contains("usage:"), "{unknown}");
        let missing = run(&args(&["lid-rs"])).expect_err("missing subcommand must fail");
        assert!(missing.contains("usage:") && missing.contains("mutants"), "{missing}");
    }
}
