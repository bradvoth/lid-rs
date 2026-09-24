#![doc = include_str!("lld.md")]
//! `derive(Traceable)`: the three impls that make a struct or an enum a noun,
//! or one refusal naming the type.
//!
//! The claims this module keeps, and the trybuild fixtures that validate them,
//! live in the companion, `lid-rs`: a proc-macro crate links into no binary, so
//! it registers nothing and cites nothing, and its implementation edges are
//! hand-authored beside the derive's re-export at `lid-rs`'s crate root.
//!
//! [`derive_traceable`] is the whole flow: parse the input, admit or refuse the
//! target with [`noun_target`], and emit the impls with [`noun_impls`].

use proc_macro2::TokenStream;
use quote::quote;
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
