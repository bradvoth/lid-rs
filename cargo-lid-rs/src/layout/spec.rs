//! Claims for the `layout` slice — a slice's artifacts in one directory
//! (`docs/intent/layout/lld.md`).
//!
//! The slice's phases build the *mechanism* — `cargo_lid_rs::layout` and the
//! resolvers that read it — and the migration of the repository's own tree is
//! hand-committed afterwards. So these claims are about the rule and the
//! resolution and never about the move: what `slice_dir` answers for a slice
//! of each shape, which member `own_crate` answers with, what `lld_path`,
//! `spec_file` and `intent_file` answer while both layouts stand, and what
//! `is_companion_dir` reads to tell a companion's directory from a slice's. A
//! claim that every slice's document sits beside its code would be a claim
//! about the migration, which no phase of this slice performs.
//!
//! `Form` is the one branch the four shapes are told apart at, so the
//! classification half of each claim below is its, and the path half is the
//! resolver's: a claim here holds whichever item Phase 3 seats the branch in.
//!
//! A member's `src/lld.md` records no slice name, so which member answers for a
//! crate-root slice is a claim of its own: that slice is the crate, and the
//! package names it. Read through that claim, a member's `src/lld.md` is the
//! document of the one slice the member is named for and of no other, which is
//! what `ASliceNoMemberHoldsIsRefusedByName` below means by a slice no member
//! holds a document for — so the refusal is one claim and not two.
//!
//! `own_crate` answers that crate to a caller outside this module — the `phase`
//! slice's `policy::slice_crate` resolves a slice's crate through it — so which
//! member it answers with is a claim of its own. Nothing the directory and
//! document claims state is falsified by a wrong crate from it: each of those
//! is asked about what the resolver *builds* from a crate, and a door that
//! answers the crate itself sits above them all.
//!
//! The refusal is stated for a resolver that needs a slice's crate rather than
//! for `slice_dir` alone, because one sentence — `no_crate_refusal` — is what
//! every such resolver gives, and `own_crate` is a second of them. `lld_path`
//! is not one: a slice no member holds a document for still has a document, at
//! the workspace root, which is `ASliceWithNoCrateKeepsItsDocumentAtTheWorkspaceRoot`
//! below, so it needs no crate and refuses nothing. `is_companion_dir` is handed
//! a directory and so is never asked to find one.
//!
//! `spec_file` and `intent_file` are two more resolvers that need a slice's
//! crate — neither form of either answer can be built without one — so their
//! refusals are that same claim's, and no sentence below restates them. That is
//! what its *when* was written for: a resolver of `layout` that needs the crate
//! of a slice, which is what each of these two is, and a second refusal claim
//! would be one rule in two places.
//!
//! Which layout each of them answers in is settled by the same fact `lld_path`
//! turns on — whether the slice's directory holds `lld.md` — and never by the
//! presence of the file being asked for. A file a phase is about to *write* does not exist
//! yet: Phase 2 asks where a new slice's claims go, and a human asks where a
//! compile-time slice's acceptance goes, so a door reading its own answer's
//! presence could name the colocated path for neither. The document is what
//! marks a directory a slice's, so it is what says which layout that slice is
//! in.
//!
//! They are two doors and not one because their old forms differ in shape: a
//! spec file's old path names the slice in the *filename*, in a `src/spec`
//! directory shared with every other slice of the crate, while an intent file's
//! names it in a *directory* of its own under `docs/intent`. Under colocation
//! both are a named file in the slice's directory and the two coincide; the
//! migration is the window in which they do not, which is why each form is a
//! claim.
//!
//! Which form of a claims file a slice is in is asked only of a slice whose
//! crate holds a module named for it. A crate-root slice's code is its crate,
//! so its directory is that crate's `src` and its claims are the `src/spec.rs`
//! already beside that code — the one path the two layouts agree on, and so a
//! claim of its own rather than a case inside either of theirs. Neither of the
//! two could hold it: the colocated form names the `spec.rs` in the directory
//! named for the slice, and a crate-root slice has no such directory, while
//! the old form names `src/spec/<module>.rs`, which computes from any name at
//! all and so answers a file the crate does not hold.
//!
//! Answering by what a crate holds rather than by what a slice is called is
//! what ends a fault older than this module. A claims file computed from the
//! slice's name is `src/spec/xtask.rs` for `xtask` and
//! `src/spec/intent_graph.rs` for `intent-graph` — files no crate holds, so
//! those slices' red runs have matched no claim since the slices were built,
//! and an empty red set reads exactly like a slice whose validations all
//! legitimately pass. `xtask` keeps its claims at `src/spec.rs` already; the
//! `cargo-lid-rs` slice keeps them at `src/spec/cargo_lid_rs.rs` and moves
//! that file with the migration, which is the only crate-root claims file that
//! moves at all.
//!
//! The spec-file claims name no crate where the document pair names the slice's,
//! and that is deliberate: which crate holds a slice's *claims* is not decided
//! here — a proc-macro slice's are its companion's, which is the `phase`
//! slice's rule — so these two state the path a crate holds them at, which is
//! the whole of what a mixed tree makes uncertain. The intent-file pair does
//! name the slice's crate, because an intent file has no companion form: a
//! companion directory carries no `lld.md`, and so no acceptance beside one.
//!
//! `intent_file` carries no answer for a slice no member holds a document for.
//! `lld_path`'s workspace-root answer is a special case beside it rather than
//! inside it, so a slice whose product is the workspace reaches the refusal
//! here and its document through `lld_path`.
//!
//! `slice_mod_files` is the first door here to answer a *set*, and the two
//! shapes that contribute to one contribute different files: a module slice
//! its `mod.rs`, a crate-root slice its crate's `lib.rs`. One sentence
//! covering both would need a parenthetical alternative, and the pair is the
//! one the two directory claims above already stand apart for, so each shape
//! is a claim here too. Neither is a branch the door makes: the set is two
//! enumerations mapped to paths and joined, so each of the two claims holds
//! whichever item its own enumeration is mapped in.
//!
//! A slice whose crate still holds its document under `docs/intent` is one of
//! that crate's slices and contributes no path, and that is a claim rather
//! than a consequence of the two above. Three enumerations name a crate's
//! slices; this set is built from two of them, and the third — the documents
//! not yet moved — is dropped. A set built from all three would answer a
//! `src/<slice>/mod.rs` that such a slice does not have, and the two claims
//! above both stay true of that answer, so without this sentence the door's
//! likeliest wrong reading is the one no claim forbids.
//!
//! A directory with no document beside its `mod.rs` contributes no path, and
//! that is the fourth claim, for the same reason the third is a claim: a set
//! built by reading which of a crate's directories hold a `mod.rs`, rather
//! than which hold a document, satisfies the three above it — a module
//! slice's directory holds one, an old-form slice's holds none, and a
//! crate-root slice's `lib.rs` is found by an arm of its own either way — and
//! carries those directories anyway. It is the hazard
//! `ACompanionIsNeverReadFromADirectorysShape` already names at another door,
//! met here by the same rule — the document marks the slice, and a shape does
//! not. That the exclusion falls out of the enumerations rather than from a
//! guard is a fact about how the answer is produced and not a reason to leave
//! the answer unstated; a claim says what the set carries, and this one is
//! the cheaper to keep true for having no guard behind it.
//!
//! One reading of the set is deliberately unclaimed. A crate with no slices,
//! or one whose directories cannot be read, answers the empty set because
//! this door answers a set at all: that none is an answer rather than a
//! refusal is what the signature says, and reading an unreadable directory as
//! holding none belongs to the enumerations, where no claim states it either.
//! A sentence for it would restate a return type.
//!
//! These claims are written in the controlled language from the first, like
//! the claim slice's; none is marked free.

use lid_rs::Spec;

// ---- A slice's directory: the four shapes ------------------------------------

/// When [`slice_dir`](fn@crate::layout::slice_dir) is asked for a slice
/// whose crate holds a module named for that slice, the directory it
/// answers with shall be `src/<slice>` under that crate.
#[derive(Spec)]
pub struct AModuleSlicesDirectoryIsTheOneNamedForItUnderSrc;

/// When [`slice_dir`](fn@crate::layout::slice_dir) is asked for a slice
/// whose crate holds no module named for that slice, the directory it
/// answers with shall be that crate's `src`.
#[derive(Spec)]
pub struct ACrateRootSlicesDirectoryIsItsCratesSrc;

/// When [`Form::of_slice`](fn@crate::layout::Form::of_slice) is asked for a
/// slice whose name is the package name of a workspace member holding
/// `src/lld.md`, the crate it answers with shall be that member.
#[derive(Spec)]
pub struct ACrateRootSlicesCrateIsTheMemberItIsNamedFor;

// ---- A slice's crate, and the refusal a resolver needing one gives ----------

/// When [`own_crate`](fn@crate::layout::own_crate) is asked for a slice a
/// workspace member holds a document for, the crate it answers with shall be
/// that member.
#[derive(Spec)]
pub struct ASlicesOwnCrateIsTheMemberHoldingItsDocument;

/// When [`no_crate_refusal`](fn@crate::layout::no_crate_refusal) is handed a
/// slice that no workspace member holds a document for, it shall refuse
/// naming that slice.
#[derive(Spec)]
pub struct ASliceNoMemberHoldsIsRefusedByName;

// ---- A slice's document, while both layouts stand ----------------------------

/// When [`lld_path`](fn@crate::layout::lld_path) is asked for a slice whose
/// directory holds `lld.md`, the document it answers with shall be that file.
#[derive(Spec)]
pub struct ADocumentBesideTheCodeIsTheSlicesLld;

/// When [`lld_path`](fn@crate::layout::lld_path) is asked for a slice
/// whose directory holds no `lld.md`, the document it answers with shall
/// be `docs/intent/<slice>/lld.md` under that slice's crate.
#[derive(Spec)]
pub struct ASliceWhoseDirectoryHoldsNoDocumentKeepsTheOldPath;

/// When [`lld_path`](fn@crate::layout::lld_path) is asked for a slice that
/// no workspace member holds a document for, the document it answers with
/// shall be `docs/intent/<slice>/lld.md` under the workspace root.
#[derive(Spec)]
pub struct ASliceWithNoCrateKeepsItsDocumentAtTheWorkspaceRoot;

/// When [`lld_path`](fn@crate::layout::lld_path) is asked for a slice
/// whose companion crate holds a directory named for it, the document it
/// answers with shall be the one under the slice's own crate.
#[derive(Spec)]
pub struct ASlicesDocumentIsNeverUnderItsCompanion;

// ---- A slice's claims file, while both layouts stand -------------------------

/// When [`spec_file`](fn@crate::layout::spec_file) is asked for a slice
/// whose directory holds `lld.md`, the file it answers with shall be the
/// `spec.rs` in the directory named for that slice.
#[derive(Spec)]
pub struct ASpecFileBesideTheDocumentIsTheSlicesClaimsFile;

/// When [`spec_file`](fn@crate::layout::spec_file) is asked for a slice
/// whose directory holds no `lld.md` and whose crate holds a module named
/// for that slice, the file it answers with shall be the
/// `src/spec/<module>.rs` named for that slice's module.
#[derive(Spec)]
pub struct ASliceWhoseDirectoryHoldsNoDocumentKeepsItsClaimsUnderSpec;

/// When [`spec_file`](fn@crate::layout::spec_file) is asked for a slice whose
/// crate holds no module named for that slice, the file it answers with shall
/// be `src/spec.rs`, whether or not that slice's directory holds `lld.md`.
#[derive(Spec)]
pub struct ACrateRootSlicesClaimsFileIsTheSpecBesideItsCode;

// ---- A named file of a slice's intent, while both layouts stand --------------

/// When [`intent_file`](fn@crate::layout::intent_file) is asked for a named
/// file of a slice whose directory holds `lld.md`, the file it answers with
/// shall be the one of that name in that directory.
#[derive(Spec)]
pub struct ANamedFileBesideTheDocumentIsTheSlicesIntentFile;

/// When [`intent_file`](fn@crate::layout::intent_file) is asked for a named
/// file of a slice whose directory holds no `lld.md`, the file it answers
/// with shall be the one of that name under `docs/intent/<slice>` in that
/// slice's crate.
#[derive(Spec)]
pub struct ASliceWhoseDirectoryHoldsNoDocumentKeepsItsIntentFilesUnderDocsIntent;

// ---- A companion's directory, read from the manifest -------------------------

/// When [`is_companion_dir`](fn@crate::layout::is_companion_dir) is asked
/// about a directory whose name is a slice of the proc-macro crate whose
/// manifest names that directory's crate as its companion, its answer shall be
/// `true`.
#[derive(Spec)]
pub struct ACompanionDirectoryIsTheOneTheManifestNames;

/// When [`is_companion_dir`](fn@crate::layout::is_companion_dir) is asked
/// about a directory whose name is a slice of no proc-macro crate naming that
/// directory's crate as its companion, its answer shall be `false`, whatever
/// files that directory holds.
#[derive(Spec)]
pub struct ACompanionIsNeverReadFromADirectorysShape;

// ---- The set of a crate's slice mod files, for rule B -----------------------

/// When [`slice_mod_files`](fn@crate::layout::slice_mod_files) is asked for
/// a crate holding a directory named for a slice with that slice's `lld.md`
/// in it, the set it answers with shall carry the `mod.rs` in that
/// directory.
#[derive(Spec)]
pub struct AModuleSlicesModFileIsTheOneBesideItsDocument;

/// When [`slice_mod_files`](fn@crate::layout::slice_mod_files) is asked for
/// a workspace member whose `src/lld.md` makes the member itself a slice,
/// the set it answers with shall carry that member's `src/lib.rs`.
#[derive(Spec)]
pub struct ACrateRootSlicesModFileIsItsCratesLibRs;

/// When [`slice_mod_files`](fn@crate::layout::slice_mod_files) is asked
/// for a crate holding a slice's document under `docs/intent` rather than
/// beside that slice's code, the set it answers with shall carry no path
/// for that slice.
#[derive(Spec)]
pub struct ASliceWhoseDocumentIsStillUnderDocsIntentContributesNoModFile;

// Today's instances of a directory holding a `mod.rs` with no document beside
// it are `lid-rs/src/claim/` and `lid-rs/src/lid_rs_macros/`, each the
// presence in a companion crate of a slice whose own crate is the proc-macro
// one. Two is a property of this workspace and not of the rule — it grows by
// one with every proc-macro slice — so a reader wanting the set finds it
// again rather than taking these for it.

/// When [`slice_mod_files`](fn@crate::layout::slice_mod_files) is asked for
/// a crate holding a directory whose `mod.rs` no `lld.md` sits beside, the
/// set it answers with shall carry no path for that directory.
#[derive(Spec)]
pub struct ADirectoryHoldingNoDocumentBesideItsModContributesNoPath;

// ---- The slice owning a file, for shape_report's per-slice join -------------

// `slices_of` is made public beside this door and derives no claim: its answer
// does not move, and visibility alone is not a decision the phases track. The
// cases below are the door's answers in the order its question is asked — a
// slice's directory, a companion's presence, the crate itself — and an answer
// can be a slice of another crate, which `slices_of` of this one never lists.

/// When [`slice_owning`](fn@crate::layout::slice_owning) is asked about a file
/// under a directory in the asked crate's `src` named for a slice of that crate,
/// the slice it answers with shall be that slice.
#[derive(Spec)]
pub struct AFileUnderAModuleSlicesDirectoryIsOwnedByThatSlice;

/// When [`slice_owning`](fn@crate::layout::slice_owning) is asked about a
/// file under a directory whose name is a slice of the proc-macro crate whose
/// manifest names the asked crate as its companion, the slice it answers with
/// shall be that slice, though that slice's own crate is another.
#[derive(Spec)]
pub struct AFileInACompanionDirectoryIsOwnedByTheSliceItIsThePresenceOf;

/// When [`slice_owning`](fn@crate::layout::slice_owning) is asked about a
/// file under the `src` of a workspace member holding a document for the
/// slice its package name names, and in no directory there named for a slice,
/// the slice it answers with shall be that member's, whether its document is
/// `src/lld.md` or under `docs/intent`.
#[derive(Spec)]
pub struct AFileUnderACrateRootSlicesSrcIsOwnedByThatSliceInEitherForm;

/// When [`slice_owning`](fn@crate::layout::slice_owning) is asked about a file
/// under the asked crate's `src` that is in no directory named for a slice and
/// is the flat file of no slice, where that crate is itself no slice, its
/// answer shall be `None`.
#[derive(Spec)]
pub struct AFileOwnedByNoSliceAnswersNone;

/// When [`slice_owning`](fn@crate::layout::slice_owning) is asked about a
/// crate's `src/<module>.rs` for a module named for a slice of that crate, the
/// slice it answers with shall be that slice, whether or not a directory named
/// for that slice holds its `lld.md`.
#[derive(Spec)]
pub struct AModuleSlicesFlatFileIsOwnedByThatSlice;

/// When [`slice_owning`](fn@crate::layout::slice_owning) is asked about a
/// file under a crate but outside that crate's `src`, its answer shall be
/// `None`, whether or not that crate is itself a slice.
#[derive(Spec)]
pub struct AFileOutsideTheCratesSrcIsOwnedByNoSlice;
