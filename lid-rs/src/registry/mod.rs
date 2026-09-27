#![doc = include_str!("lld.md")]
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
#[distributed_slice]
pub static SPECS: [SpecMeta];

/// Every implementation citation registered by `#[implements]`.
#[distributed_slice]
pub static IMPLEMENTATIONS: [Edge];

/// Every validation citation registered by `#[validates]`.
#[distributed_slice]
pub static VALIDATIONS: [Edge];

// The three slice declarations above are what deliver the enumeration claim,
// and statics cannot carry `#[implements]` — the whole module is traced by
// containment instead. `LinkedRegistrationsAreEnumerable` names only those
// three; `MARKS`'s presence is claimed separately, on `mark_is_present`.
lid_rs::implements_module!(spec::LinkedRegistrationsAreEnumerable);

/// Which of the two marks one `Mark` stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, crate::Traceable)]
pub enum MarkKind {
    /// `#[lid(untraced)]` on a parameter.
    Untraced,
    /// `#[lid(untyped_error)]` on a fn.
    UntypedError,
}

/// One registered mark: a bound's counted, never-rising exemption from the
/// ramp (owner decision Q17 A).
#[derive(Debug, crate::Traceable)]
pub struct Mark {
    /// Which of the two marks this entry stands for.
    pub kind: MarkKind,
    /// Path of the marked item, for human-readable reports.
    pub item: &'static str,
    /// The marked parameter's identifier. The empty string for a
    /// `MarkKind::UntypedError` mark, which sits on the fn and names no
    /// parameter — the registry's established "empty means absent" idiom.
    pub param: &'static str,
    /// Source file of the registration site.
    pub file: &'static str,
    /// Source line of the registration site.
    pub line: u32,
}

/// Every mark registered by `#[lid(untraced)]` and `#[lid(untyped_error)]`.
#[distributed_slice]
pub static MARKS: [Mark];

pub mod spec;

pub mod canary;
