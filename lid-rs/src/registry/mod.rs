#![doc = include_str!("lld.md")]
#[cfg(not(target_family = "wasm"))]
use linkme::distributed_slice;

/// One registered claim.
#[derive(Debug, crate::Traceable)]
pub struct SpecMeta {
    /// The spec struct's [`Spec::NAME`](crate::Spec::NAME). The join key:
    /// every [`Edge`] produces its `spec` field from the same associated
    /// const, so the two sides of a join can never disagree about naming.
    pub name: &'static str,
    /// Source file of the registration site.
    pub file: &'static str,
    /// Source line of the registration site.
    pub line: u32,
    /// What `derive(Spec)` read of the claim's own sentence.
    ///
    /// A claim the ramp exempts carries
    /// [`Language::Free`](crate::claim::Language::Free) with empty parts —
    /// which is what "no rule of the language was applied" means, and what
    /// the ramp admits. One held to the language carries what the derive read
    /// of its sentence.
    pub claim: crate::claim::ClaimMeta,
}

/// One citation: an implementation or validation site naming a claim.
#[derive(Debug, crate::Traceable)]
pub struct Edge {
    /// The cited spec struct's [`Spec::NAME`](crate::Spec::NAME) (joins
    /// [`SpecMeta::name`]).
    pub spec: &'static str,
    /// Path of the citing item, for human-readable reports.
    pub item: &'static str,
    /// Source file of the citation site.
    pub file: &'static str,
    /// Source line of the citation site.
    pub line: u32,
}

/// Every claim registered by `derive(Spec)`, gathered at link time.
#[cfg(not(target_family = "wasm"))]
#[distributed_slice]
pub static SPECS: [SpecMeta];

/// [`SPECS`] on a WebAssembly target, where `linkme` gathers nothing: declared
/// empty, and nothing registers into it.
#[cfg(target_family = "wasm")]
pub static SPECS: [SpecMeta; 0] = [];

/// Every implementation citation registered by `#[implements]`.
#[cfg(not(target_family = "wasm"))]
#[distributed_slice]
pub static IMPLEMENTATIONS: [Edge];

/// [`IMPLEMENTATIONS`] on a WebAssembly target, where `linkme` gathers nothing: declared
/// empty, and nothing registers into it.
#[cfg(target_family = "wasm")]
pub static IMPLEMENTATIONS: [Edge; 0] = [];

/// Every validation citation registered by `#[validates]`.
#[cfg(not(target_family = "wasm"))]
#[distributed_slice]
pub static VALIDATIONS: [Edge];

/// [`VALIDATIONS`] on a WebAssembly target, where `linkme` gathers nothing: declared
/// empty, and nothing registers into it.
#[cfg(target_family = "wasm")]
pub static VALIDATIONS: [Edge; 0] = [];

// The slice declarations above are what deliver the enumeration claim, and
// statics cannot carry `#[implements]` — the whole module is traced by
// containment instead.
lid_rs::implements_module!(spec::LinkedRegistrationsAreEnumerable);

pub mod spec;

pub mod canary;
