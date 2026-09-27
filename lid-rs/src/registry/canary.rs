//! The registry canary: a known spec/implementation/validation triple, and a
//! known mark, shipped unconditionally, so a stripped or silently-empty
//! registry becomes a named failure instead of a vacuous pass. Design in
//! [`crate::registry`]'s LLD.
//!
//! Everything here is registered in the library proper — not `#[cfg(test)]` —
//! because downstream crates link `lid-rs` compiled without `cfg(test)`, and the
//! canary must reach *their* test binaries for their registry checks to be
//! guarded.

use crate::registry::{Edge, Mark, MarkKind, SpecMeta};
use lid_rs::implements;

/// The join key the canary triple is looked up by: the type name of
/// [`crate::registry::spec::CanaryConfirmsRegistryPresence`].
const CANARY_SPEC: &str =
    <crate::registry::spec::CanaryConfirmsRegistryPresence as ::lid_rs::Spec>::NAME;

/// The join key the mark canary is looked up by: the path its registration
/// names.
///
/// `pub(crate)`: a count over `MARKS` that must exclude the canary compares
/// against this key, rather than against a second copy of the string.
pub(crate) const CANARY_MARK_ITEM: &str = concat!(module_path!(), "::canary_mark");

/// Reports whether the canary triple survived linking into this binary.
///
/// Every registry-based check asserts this first (README §5.3): if LTO,
/// `--gc-sections`, or an unusual target stripped the linker sections, checks
/// over the registries would otherwise pass trivially over nothing.
#[implements(crate::registry::spec::CanaryConfirmsRegistryPresence)]
pub fn present() -> bool {
    triple_is_present(&crate::SPECS, &crate::IMPLEMENTATIONS, &crate::VALIDATIONS)
}

/// Checks that each canary entry appears in its slice.
///
/// Parameterized over the slices rather than reading the real registries so
/// the stripped case — which cannot be produced at runtime from the real
/// statics — is testable with empty inputs.
#[implements(crate::registry::spec::CanaryDetectsAStrippedRegistry)]
pub(crate) fn triple_is_present(specs: &[SpecMeta], impls: &[Edge], validations: &[Edge]) -> bool {
    specs.iter().any(|s| s.name == CANARY_SPEC)
        && impls.iter().any(|e| e.spec == CANARY_SPEC)
        && validations.iter().any(|e| e.spec == CANARY_SPEC)
}

/// Reports whether the mark canary survived linking into this binary.
///
/// Parameterized over the slice rather than reading `crate::MARKS` directly,
/// so the stripped case — which cannot be produced at runtime from the real
/// static — is testable with an empty input, while the validation applies it
/// to the real static.
#[implements(crate::registry::spec::TheMarkCanaryIsEnumerableWhereverTheCrateIsLinked)]
pub fn mark_is_present(marks: &[Mark]) -> bool {
    marks.iter().any(|m| m.kind == MarkKind::Untraced && m.item == CANARY_MARK_ITEM)
}

// The sentinel validation edge (see the registry LLD): proves the VALIDATIONS
// section survives linking in every binary that links lid. It names no
// runnable test — the runnable validation of the canary claim is the
// `#[cfg(test)]` unit test below.
const _: () = {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::VALIDATIONS)]
    #[linkme(crate = ::lid_rs::__private::linkme)]
    static EDGE: ::lid_rs::Edge = ::lid_rs::Edge {
        spec: <crate::registry::spec::CanaryConfirmsRegistryPresence as ::lid_rs::Spec>::NAME,
        item: concat!(module_path!(), "::sentinel"),
        file: file!(),
        line: line!(),
    };
};

// The hand-registered canary mark: not `#[cfg(test)]`, for the same reason
// the triple's canary is not — downstream crates link this crate compiled
// without `cfg(test)`, and the canary must reach their test binaries too.
// Hand-expanded, in exactly the shape a mark registration takes, as the
// registry's own bootstrap canary was. Permanent: no macro-authoring seat may
// edit this file, so this registration can never be generated, moved, or
// replaced by one — a consuming macro proves its own registration through
// its own tests instead.
const _: () = {
    #[allow(missing_docs, clippy::missing_docs_in_private_items)]
    #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::MARKS)]
    #[linkme(crate = ::lid_rs::__private::linkme)]
    static MARK: ::lid_rs::Mark = ::lid_rs::Mark {
        kind: ::lid_rs::MarkKind::Untraced,
        item: CANARY_MARK_ITEM,
        param: "canary",
        file: file!(),
        line: line!(),
    };
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::MarkKind;
    use lid_rs::validates;

    #[test]
    #[validates(crate::registry::spec::LinkedRegistrationsAreEnumerable)]
    fn linked_registrations_are_enumerable() {
        assert!(lid_rs::SPECS.iter().any(|s| s.name == CANARY_SPEC));
        assert!(lid_rs::IMPLEMENTATIONS.iter().any(|e| e.spec == CANARY_SPEC));
        assert!(lid_rs::VALIDATIONS.iter().any(|e| e.spec == CANARY_SPEC));
    }

    #[test]
    #[validates(crate::registry::spec::CanaryConfirmsRegistryPresence)]
    fn canary_confirms_registry_presence() {
        assert!(present());
    }

    #[test]
    #[validates(crate::registry::spec::CanaryDetectsAStrippedRegistry)]
    fn canary_detects_a_stripped_registry() {
        assert!(!triple_is_present(&[], &lid_rs::IMPLEMENTATIONS, &lid_rs::VALIDATIONS));
        assert!(!triple_is_present(&lid_rs::SPECS, &[], &lid_rs::VALIDATIONS));
        assert!(!triple_is_present(&lid_rs::SPECS, &lid_rs::IMPLEMENTATIONS, &[]));
    }

    /// The mark canary reaches the registry of a binary that links this crate.
    ///
    /// The first assertion is the claim itself and must be made against the
    /// real [`lid_rs::MARKS`]: what it asserts is that the hand-registered
    /// canary mark survived linking into *this* binary, non-vacuous only
    /// because that mark is registered unconditionally. Registered outside
    /// `cfg(test)`, so the same holds for a consumer's test binary, which
    /// links this crate compiled without it.
    ///
    /// The three that follow are the cases the real static *cannot* produce,
    /// and they are why [`mark_is_present`] takes a slice rather than reading
    /// the static. Without them the assertion above holds just as well for a
    /// `mark_is_present` that answers `true` unconditionally, which is a
    /// canary that never sings. The stripped case pins the answer; the wrong-
    /// kind and wrong-item cases each pin one half of the match — a mark
    /// carrying the canary's `item` under a foreign `kind`, or the canary's
    /// `kind` under a foreign `item`, is not the canary. Each negative is the
    /// real canary mark with exactly one field changed, so no field but
    /// `kind` or `item` can tell it from the canary.
    #[test]
    #[validates(crate::registry::spec::TheMarkCanaryIsEnumerableWhereverTheCrateIsLinked)]
    fn the_mark_canary_is_enumerable_wherever_the_crate_is_linked() {
        assert!(mark_is_present(&lid_rs::MARKS), "the canary mark's registration was stripped");
        assert!(!mark_is_present(&[]), "a stripped section answers for itself");
        let canary = lid_rs::MARKS
            .iter()
            .find(|m| m.item == CANARY_MARK_ITEM)
            .expect("the canary mark's registration was stripped");
        assert!(
            !mark_is_present(&[Mark { kind: MarkKind::UntypedError, ..*canary }]),
            "the canary's item under the wrong kind is not the canary"
        );
        assert!(
            !mark_is_present(&[Mark { item: "not::the::canary::path", ..*canary }]),
            "the canary's kind under the wrong item is not the canary"
        );
    }
}
