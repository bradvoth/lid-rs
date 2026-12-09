#![doc = include_str!("lld.md")]
// Published library: a broken public-to-private doc link is a docs.rs defect.
#![deny(rustdoc::private_intra_doc_links)]

use proc_macro::TokenStream;

mod claim;
mod expand;
mod noun_assertion;

/// Derives `lid_rs::Spec` for a unit struct: `NAME` from the definition-site
/// module path plus the identifier, and a `SPECS` registration.
///
/// `#[lid(free)]` is the derive's helper attribute, inert until the derive
/// reads it: it marks a claim free of the controlled language, and the registry
/// counts the marks.
#[proc_macro_derive(Spec, attributes(lid))]
pub fn derive_spec(input: TokenStream) -> TokenStream {
    expand::derive_spec(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derives `lid_rs::outcome::Outcome` for an enum: `NAME` from the
/// definition-site module path plus the enum's identifier, and one `OUTCOMES`
/// registration per declared variant, each keyed by the name read back through
/// that implementation.
///
/// It applies to non-generic enums and to nothing else — an outcome is a fixed
/// set of variants, and any other target is a compile error at the item.
#[proc_macro_derive(Outcome)]
pub fn derive_outcome(input: TokenStream) -> TokenStream {
    expand::derive_outcome(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Stands where `linkme::distributed_slice` stands on a registration static,
/// on a target `linkme` has no linker-section arm for: the static becomes an
/// unnamed `const` of the same type and value, so the registration is still
/// type-checked — the `<Path as lid_rs::Spec>::NAME` projection that makes a
/// bad citation a compile error included — and nothing is placed in the binary.
///
/// `lid-rs` re-exports it as `__private::linkme::distributed_slice` on those
/// targets, which is the path every registration already names, so the
/// expansions themselves are the same on every target.
#[doc(hidden)]
#[proc_macro_attribute]
pub fn unregistered(slice: TokenStream, item: TokenStream) -> TokenStream {
    expand::unregistered(slice.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derives `lid_rs::Traceable` for a struct or an enum: `NOUN` the type's bare
/// identifier, the seal `Declared`, and `lid_rs::Noun` — the three impls that
/// make the type a noun.
///
/// It applies to structs and enums with no type or const parameter — a
/// lifetime parameter is admitted and carried through the impls — and any
/// other target is a compile error at the type's identifier.
///
/// `#[trace(...)]` admits one attribute named `trace` on the type itself,
/// exactly one of `#[trace(redact)]`, `#[trace(skip)]` or
/// `#[trace(fields(a, b))]` naming one or more fields; on a field or a
/// variant, or more than one, or any other shape, it is a compile error.
#[proc_macro_derive(Traceable, attributes(trace))]
pub fn derive_traceable(input: TokenStream) -> TokenStream {
    noun_assertion::derive_traceable(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Cites the specs an item implements: appends `Implements [...]` doc lines
/// and registers one `IMPLEMENTATIONS` edge per cited spec.
#[proc_macro_attribute]
pub fn implements(args: TokenStream, item: TokenStream) -> TokenStream {
    expand::citation(args.into(), item.into(), expand::Verb::Implements)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Cites the specs a test validates: appends `Validates [...]` doc lines and
/// registers one `VALIDATIONS` edge per cited spec. Use on `#[cfg(test)]`
/// unit tests inside the library — never under `tests/`, where separate
/// binaries never link into the registry.
#[proc_macro_attribute]
pub fn validates(args: TokenStream, item: TokenStream) -> TokenStream {
    expand::citation(args.into(), item.into(), expand::Verb::Validates)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Module-level tracing by containment: invoked inside a module, registers
/// one `IMPLEMENTATIONS` edge per cited spec with the enclosing module path
/// as the item.
#[proc_macro]
pub fn implements_module(input: TokenStream) -> TokenStream {
    expand::implements_module(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Pins a fn as routing: declares that its body is meant to stay a flow
/// decision. `lid-rs-shape` reads the mark and compares it to the shape the
/// body derives: a marked fn that acquires work is rule P (check 17),
/// reported alongside rule B (`lid-rs-macros/src/lld.md`, Resolved 2). Takes
/// no arguments and emits the fn unchanged — the mark is read from source by
/// `lid-rs-shape`, never from this expansion. Accepted on free fns, inherent
/// methods, trait method declarations and trait-impl methods; not on
/// closures, which are classified by the fn containing them.
#[proc_macro_attribute]
pub fn flow(args: TokenStream, item: TokenStream) -> TokenStream {
    expand::passthrough_pin(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Pins a fn as a leaf: declares that a public fn's work is intended, so that
/// rule B allows and counts it. Takes no arguments and emits the fn unchanged
/// — the mark is read from source by `lid-rs-shape`, never from this
/// expansion. Accepted in the same four fn positions as [`flow`].
#[proc_macro_attribute]
pub fn leaf(args: TokenStream, item: TokenStream) -> TokenStream {
    expand::passthrough_pin(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Attaches a foreign spec ID (compliance matrix, customer requirement) to a
/// spec struct as `#[doc(alias = "...")]`, keeping it greppable and
/// rustdoc-searchable.
#[proc_macro_attribute]
pub fn spec(args: TokenStream, item: TokenStream) -> TokenStream {
    expand::foreign_key(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
