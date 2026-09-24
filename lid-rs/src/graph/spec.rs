//! Claims for the intent-graph slice. Derived from
//! `docs/intent/intent-graph/lld.md`.
//!
//! **Check 26's two leaves are claimed apart, not together.** `trace_is_stale`
//! and `write_trace_document` refuse for one reason — a stripped registry,
//! reached through `render` — but the two refusals are not one claim. The read
//! half's is observed as `CanaryStripped` and its consequence is that a
//! stripped registry is never read as fresh; the write half's is observed as a
//! message and its consequence is that a stripped registry never erases the
//! committed document. One claim covering both would have to say "with
//! `CanaryStripped` or with a message", which is the parenthetical alternative
//! a claim may not carry.
//!
//! **The composition is the part nothing else claims.** `render`,
//! `document_path`, `committed` and `stale` are each claimed and validated in
//! `lid-rs/src/trace/spec.rs`, and no claim there says which two documents a
//! verdict is over. A `trace_is_stale` that compared a rendering against a
//! rendering, or read another directory's file, falsifies no claim of that
//! slice — and its mutants are killed by tests written against this function,
//! so the claim lives where those tests do, the way
//! `TheOutcomeCheckRequiresThePresentCanary` does for `outcome_orphans`.
//!
//! **`create_dir_all` gets no claim of its own.**
//! `TheRegenerationWritesTheRenderedDocument` says a file stands at
//! `document_path` holding what `render` carries, and a file cannot stand at a
//! path whose directory does not stand first. A second claim for the directory
//! would assert a step rather than an outcome, and a leaf whose steps are
//! claimed one by one is a leaf that grows a branch per claim. The validator is
//! what exercises the creation: it is written against a directory holding no
//! `docs/intent`, which is what `cargo-lid-rs`, `lid-rs-shape` and `xtask` hold
//! today.
//!
//! **The empty document has no claim of its own.**
//! `TheRegenerationWritesTheRenderedDocument` is universal over what `render`
//! carries, and the empty document is one of the things `render` carries
//! (`ACrateWithNoClaimsRendersTheEmptyDocument`, `lid-rs/src/trace/spec.rs`). A
//! separate claim here would assert the absence of a non-empty guard, which the
//! universal already says. `render` needs its own empty-case claim because
//! `render` branches there; this leaf does not branch at all.
//!
//! **No claim is about the emitted tests.** `trace_document_is_fresh` and
//! `regenerate_trace_document` are plain and uncited, as every test
//! `intent_graph!()` emits is — a `macro_rules!` body carries no
//! `#[implements]`, which is the whole reason the two leaves below exist.
//!
//! **All twelve claims below are held to the controlled language**:
//! `lid-rs/src/lib.rs` declares `pub mod graph;` and `mod.rs` declares
//! `pub mod spec;`, so the derive compiles this file and check 13 reads every
//! sentence here. Their verbs are the base lexicon's (`fail`, `refuse`, `be`,
//! `equal`), which is what a published crate answers to. The first six carried
//! no `#[lid(free)]` mark until burn-down 3.5 restated them
//! (`lid-rs/src/graph/lld.md`, "Burn-down 3.5: the six free claims join the
//! controlled language").

use lid_rs::Spec;

/// When [`graph_orphans`](fn@crate::graph::graph_orphans) is given
/// [`EdgeKind::Implementations`](crate::graph::EdgeKind::Implementations) and
/// a current-crate spec cited by no edge, the implementer check shall fail,
/// naming that spec and its source location.
#[derive(Spec)]
pub struct UncitedSpecsFailTheGraphCheck;

/// When [`graph_orphans`](fn@crate::graph::graph_orphans) is given
/// [`EdgeKind::Validations`](crate::graph::EdgeKind::Validations) and a
/// current-crate spec cited by no edge, the validation check shall fail,
/// naming that spec and its source location.
#[derive(Spec)]
pub struct UnvalidatedSpecsFailTheGraphCheck;

/// When the canary triple is absent from the registries
/// [`graph_orphans`](fn@crate::graph::graph_orphans) is given, it shall
/// refuse with [`CanaryStripped`](crate::graph::CanaryStripped) before
/// asserting anything over them.
#[derive(Spec)]
pub struct GraphChecksRequireThePresentCanary;

/// When [`graph_orphans`](fn@crate::graph::graph_orphans) is given a spec
/// registered by a different crate in the same binary, the current crate's
/// graph checks shall not fail on it.
#[derive(Spec)]
pub struct GraphChecksScopeToTheCurrentCrate;

/// When every current-crate spec
/// [`graph_orphans`](fn@crate::graph::graph_orphans) is given has at least
/// one edge in the checked set, the graph check shall not fail.
#[derive(Spec)]
pub struct CoveredGraphsPassTheGraphCheck;

// ---- E2 (check 22), the fifth emitted test's guard ---------------------------

/// When the outcome canary is absent from the `OUTCOMES`
/// [`outcome_orphans`](fn@crate::graph::outcome_orphans) is given, it shall
/// refuse with
/// [`OutcomeCanaryStripped`](crate::graph::OutcomeCanaryStripped) before
/// asserting anything over the outcome registries.
#[derive(Spec)]
pub struct TheOutcomeCheckRequiresThePresentCanary;

// ---- Check 26, the sixth and seventh emitted tests' leaves -------------------

/// When the canary triple is absent from the registries
/// [`trace_is_stale`](fn@crate::graph::trace_is_stale) is given, it shall
/// refuse with [`CanaryStripped`](crate::graph::CanaryStripped).
#[derive(Spec)]
pub struct TheFreshnessVerdictRefusesAStrippedRegistry;

/// When [`trace_is_stale`](fn@crate::graph::trace_is_stale) is given a crate's
/// registrations and that crate's manifest directory, the verdict it carries
/// shall be the [`stale`](fn@crate::trace::stale) verdict over the document
/// [`render`](fn@crate::trace::render) carries for those registrations and the
/// document standing at [`document_path`](fn@crate::trace::document_path) of
/// that directory.
#[derive(Spec)]
pub struct TheVerdictComparesTheCratesRegistryWithItsCommittedDocument;

/// When the canary triple is absent from the registries
/// [`write_trace_document`](fn@crate::graph::write_trace_document) is given,
/// it shall refuse, writing nothing at
/// [`document_path`](fn@crate::trace::document_path).
#[derive(Spec)]
pub struct TheRegenerationRefusesAStrippedRegistry;

/// When [`write_trace_document`](fn@crate::graph::write_trace_document) is
/// given a crate's registrations and that crate's manifest directory, the file
/// standing at [`document_path`](fn@crate::trace::document_path) of that
/// directory shall equal the document [`render`](fn@crate::trace::render)
/// carries for those registrations.
#[derive(Spec)]
pub struct TheRegenerationWritesTheRenderedDocument;

/// When [`write_trace_document`](fn@crate::graph::write_trace_document)
/// cannot write the document at
/// [`document_path`](fn@crate::trace::document_path), it shall refuse,
/// naming the path it could not reach.
#[derive(Spec)]
pub struct TheRegenerationNamesThePathItCouldNotWrite;

// ---- Stage 4.2 A, the CLAIM dump line -----------------------------------------

/// When [`claim_dump_line`](fn@crate::graph::claim_dump_line) is given a
/// [`SpecMeta`](crate::SpecMeta), the line it returns shall carry the
/// `LID-DUMP\tCLAIM` prefix, then that registration's name and its claim's
/// verb, actor, subject, object, owner, negation and templates, unchanged
/// and in that order.
#[derive(Spec)]
pub struct ClaimDumpLineCarriesTheClaimsRolesAndObject;

/// The name [`ClaimDumpLineCarriesTheClaimsRolesAndObject`] carried while
/// the line it states still read a `trigger` between the claim's verb and
/// its actor. The alias registers no claim, so the graph sees only the
/// claim it points at; every citation of this name warns with its
/// replacement, and those citations are the later phases' work list.
#[deprecated = "replaced by ClaimDumpLineCarriesTheClaimsRolesAndObject"]
pub type ClaimDumpLineCarriesTheClaimsPartsRolesAndObject =
    ClaimDumpLineCarriesTheClaimsRolesAndObject;

/// The name [`ClaimDumpLineCarriesTheClaimsRolesAndObject`] carried while
/// the line it states held no object and no owner, and still read a
/// `trigger`, running from the claim's subject straight to its templates.
/// The alias registers no claim, so the graph sees only the claim it
/// points at; every citation of this name warns with its replacement, and
/// those citations are the later phases' work list.
#[deprecated = "replaced by ClaimDumpLineCarriesTheClaimsRolesAndObject"]
pub type ClaimDumpLineCarriesTheClaimsPartsAndRoles = ClaimDumpLineCarriesTheClaimsRolesAndObject;

/// The name [`ClaimDumpLineCarriesTheClaimsRolesAndObject`] carried while
/// the line it states held no actor and no subject, and still read a
/// `trigger`, running from the claim's verb straight to its templates. The
/// alias registers no claim, so the graph sees only the claim it points
/// at; every citation of this name warns with its replacement, and those
/// citations are the later phases' work list.
#[deprecated = "replaced by ClaimDumpLineCarriesTheClaimsRolesAndObject"]
pub type ClaimDumpLineCarriesTheClaimsParts = ClaimDumpLineCarriesTheClaimsRolesAndObject;
