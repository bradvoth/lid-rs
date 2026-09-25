#![doc = include_str!("lld.md")]
//! `derive(Traceable)`: the three impls that make a struct or an enum a noun,
//! or one refusal naming the type; and the bound `derive(Spec)`'s expansion
//! carries on a claim's subject.
//!
//! The claims this module keeps, and the trybuild fixtures that validate them,
//! live in the companion, `lid-rs`: a proc-macro crate links into no binary, so
//! it registers nothing and cites nothing, and its implementation edges are
//! hand-authored beside the derive's re-export at `lid-rs`'s crate root.
//!
//! [`derive_traceable`] is `derive(Traceable)`'s whole flow: parse the input,
//! admit or refuse the target with [`noun_target`], and emit the impls with
//! [`noun_impls`].
//!
//! [`subject_emission`] is the subject assertion's one decision: it routes a
//! claim's [`Subject`] to [`unbound`], which asserts nothing, or to
//! [`asserted_noun`], which binds the target on `Noun` or refuses a target that
//! is not a Rust path.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Data, DeriveInput};

/// Expands `derive(Traceable)`: parses the input, checks the target, and
/// returns the three impls — or the refusal [`noun_target`] names.
pub(crate) fn derive_traceable(input: TokenStream) -> syn::Result<TokenStream> {
    let item: DeriveInput = syn::parse2(input)?;
    noun_target(&item)?;
    let impls = noun_impls(&item);
    Ok(impls)
}

/// Whether every generic parameter of the target is a lifetime — true when it
/// carries no type or const parameter, including when it carries no generic
/// parameter at all.
fn no_type_or_const_params(generics: &syn::Generics) -> bool {
    generics.params.iter().all(|p| matches!(p, syn::GenericParam::Lifetime(_)))
}

/// Admits a struct or an enum whose only generic parameters are lifetimes, and
/// refuses every other target — a union, or a type or const parameter — with
/// one error spanned on its identifier, naming the rule and the type.
fn noun_target(item: &DeriveInput) -> syn::Result<()> {
    match (&item.data, no_type_or_const_params(&item.generics)) {
        (Data::Struct(_) | Data::Enum(_), true) => Ok(()),
        _ => Err(syn::Error::new_spanned(
            &item.ident,
            format!(
                "lid-rs: derive(Traceable) applies to structs and enums with no type or const parameters; `{}` is neither",
                item.ident
            ),
        )),
    }
}

/// The three impls a noun needs — `Traceable` with `NOUN` the type's bare
/// identifier, the seal `Declared`, and `Noun` — each generic wherever the type
/// is, addressed through `::lid_rs`.
fn noun_impls(item: &DeriveInput) -> TokenStream {
    let ident = &item.ident;
    let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();
    quote! {
        impl #impl_generics ::lid_rs::Traceable for #ident #ty_generics #where_clause {
            const NOUN: &'static str = stringify!(#ident);
        }
        impl #impl_generics ::lid_rs::__private::Declared for #ident #ty_generics #where_clause {}
        impl #impl_generics ::lid_rs::Noun for #ident #ty_generics #where_clause {}
    }
}

/// The subject of one claim, as `derive(Spec)`'s expansion hands it to
/// [`subject_emission`]: every field empty for a free claim or a claim with no
/// subject, the same "empty for none" reading the claim's own parts give it.
#[derive(Default)]
pub(crate) struct Subject {
    /// The subject link's disambiguator without its `@` — `trait`, `static`,
    /// `struct` and the rest — and empty when the link carries none.
    pub(crate) mark: String,
    /// The subject link's target path, its disambiguator and its `()` or `!`
    /// taken off.
    pub(crate) path: String,
    /// The owning enum's path when the subject is shaped as an enum variant —
    /// the path less its last segment — and empty for every other subject.
    pub(crate) owner: String,
}

/// The subject assertion `derive(Spec)`'s expansion carries for one claim: the
/// one decision of which of four kinds its subject is. No subject, or one
/// marked `trait@` or `static@`, asserts nothing, through [`unbound`]; a
/// variant-shaped subject asserts its owning enum, and any other subject its
/// own path, through [`asserted_noun`]. A `syn::Result`, because a target that
/// is not a Rust path is refused at the claim rather than panicked on.
pub(crate) fn subject_emission(ident: &syn::Ident, subject: &Subject) -> syn::Result<TokenStream> {
    match (subject.path.is_empty(), subject.mark.as_str(), subject.owner.is_empty()) {
        (true, ..) => unbound(),
        (false, "trait" | "static", _) => unbound(),
        (false, _, false) => asserted_noun(ident, &subject.owner),
        (false, _, true) => asserted_noun(ident, &subject.path),
    }
}

/// No bound at all: what a claim with no subject, or with a `trait@` or
/// `static@` one, carries. A named leaf rather than an empty stream written
/// inline in each of the two arms that reach it, so the dispatch that calls it
/// stays a dispatch.
fn unbound() -> syn::Result<TokenStream> {
    Ok(TokenStream::new())
}

/// Binds `target` on `lid_rs::Noun` through a qualified-self projection on a
/// locally-declared trait, spanned on `ident`, the claim struct's own
/// identifier — or, when `target` does not parse as a Rust path, refuses the
/// claim with one error spanned on `ident`, in check 13's
/// `lid-rs: {rule}: {offending}` shape, naming the target and stating that a
/// claim's subject is a Rust path.
fn asserted_noun(ident: &syn::Ident, target: &str) -> syn::Result<TokenStream> {
    let path = syn::parse_str::<syn::Path>(target).map_err(|_| {
        syn::Error::new_spanned(ident, format!("lid-rs: a claim's subject is a Rust path: {target}"))
    })?;
    Ok(quote_spanned! { ident.span() =>
        const _: () = {
            trait __LidId { type Is: ?Sized; }
            impl<T: ?Sized> __LidId for T { type Is = T; }
            fn __lid_noun<T: ::lid_rs::Noun + ?Sized>() {}
            let _ = __lid_noun::<<#path as __LidId>::Is>;
        };
    })
}
