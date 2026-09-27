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
//! admit or refuse the target with [`noun_target`], read its trace policy
//! with [`trace_record_override`], and emit the impls with [`noun_impls`].
//!
//! [`subject_emission`] is the subject assertion's one decision: it routes a
//! claim's [`Subject`] to [`unbound`], which asserts nothing, or to
//! [`asserted_noun`], which binds the target on `Noun` or refuses a target that
//! is not a Rust path.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Field, Token, Variant};

/// Expands `derive(Traceable)`: parses the input, checks the target with
/// [`noun_target`], and returns the three impls together with whichever
/// `record` override [`trace_record_override`] finds — or, if that refuses,
/// the three impls anyway, with the refusal appended beside them.
pub(crate) fn derive_traceable(input: TokenStream) -> syn::Result<TokenStream> {
    let item: DeriveInput = syn::parse2(input)?;
    noun_target(&item)?;
    let impls = match trace_record_override(&item) {
        Ok(record) => noun_impls(&item, record),
        Err(error) => {
            let mut impls = noun_impls(&item, TokenStream::new());
            impls.extend(error.to_compile_error());
            impls
        }
    };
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
/// identifier and `record`'s own override, the seal `Declared`, and `Noun` —
/// each generic wherever the type is, addressed through `::lid_rs`.
fn noun_impls(item: &DeriveInput, record: TokenStream) -> TokenStream {
    let ident = &item.ident;
    let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();
    quote! {
        impl #impl_generics ::lid_rs::Traceable for #ident #ty_generics #where_clause {
            const NOUN: &'static str = stringify!(#ident);
            #record
        }
        impl #impl_generics ::lid_rs::__private::Declared for #ident #ty_generics #where_clause {}
        impl #impl_generics ::lid_rs::Noun for #ident #ty_generics #where_clause {}
    }
}

/// The one type-level attribute named `trace`, in the one of its three
/// well-formed shapes it named.
enum TracePolicy {
    /// `#[trace(redact)]`.
    Redact,
    /// `#[trace(skip)]`.
    Skip,
    /// `#[trace(fields(a, b))]`, the named fields it selects.
    Fields(Vec<syn::Ident>),
}

/// Whether `attr` is named `trace`.
fn is_trace_attr(attr: &syn::Attribute) -> bool {
    attr.path().is_ident("trace")
}

/// Whether `item` carries an attribute named `trace` anywhere — on the type
/// itself, or on a field or a variant.
fn any_trace_attr(item: &DeriveInput) -> bool {
    item.attrs.iter().any(is_trace_attr) || field_or_variant_trace_span(&item.data).is_some()
}

/// The span of a field's or a variant's own attribute named `trace`, if any —
/// the gate [`refuse_field_or_variant_trace_attr`] refuses on.
fn field_or_variant_trace_span(data: &Data) -> Option<Span> {
    match data {
        Data::Struct(s) => struct_field_trace_span(s),
        Data::Enum(e) => enum_variant_trace_span(e),
        Data::Union(_) => union_has_no_trace_span(),
    }
}

/// The span of a struct's own field carrying an attribute named `trace`, if
/// any.
fn struct_field_trace_span(s: &syn::DataStruct) -> Option<Span> {
    s.fields.iter().find_map(field_trace_span)
}

/// The span of an enum's own variant carrying an attribute named `trace`, if
/// any.
fn enum_variant_trace_span(e: &syn::DataEnum) -> Option<Span> {
    e.variants.iter().find_map(variant_trace_span)
}

/// `field`'s own span, if it carries an attribute named `trace`.
fn field_trace_span(field: &Field) -> Option<Span> {
    field.attrs.iter().any(is_trace_attr).then(|| field.span())
}

/// `variant`'s own span, if it or one of its own fields carries an attribute
/// named `trace`.
fn variant_trace_span(variant: &Variant) -> Option<Span> {
    if variant.attrs.iter().any(is_trace_attr) {
        return Some(variant.span());
    }
    variant.fields.iter().find_map(field_trace_span)
}

/// The type's own `record` override, read from its trace policy — empty when
/// it carries no attribute named `trace` anywhere; the refusal
/// [`refuse_field_or_variant_trace_attr`] or [`type_level_policy`] names
/// otherwise.
fn trace_record_override(item: &DeriveInput) -> syn::Result<TokenStream> {
    if !any_trace_attr(item) {
        return Ok(TokenStream::new());
    }
    refuse_field_or_variant_trace_attr(item)?;
    let policy = type_level_policy(item)?;
    Ok(policy_record_override(item, &policy))
}

/// No union ever reaches this arm — [`noun_target`] refuses a union before
/// [`trace_record_override`] ever runs. A named leaf rather than a bare
/// `None` written inline in [`field_or_variant_trace_span`]'s own match, so
/// that dispatch stays a dispatch.
fn union_has_no_trace_span() -> Option<Span> {
    None
}

/// Refuses a field or an enum variant that carries an attribute named
/// `trace`: [`field_or_variant_trace_span`]'s `Some(span)` becomes one error
/// spanned on it, naming the rule; `None` is `Ok(())`.
fn refuse_field_or_variant_trace_attr(item: &DeriveInput) -> syn::Result<()> {
    match field_or_variant_trace_span(&item.data) {
        Some(span) => Err(syn::Error::new(
            span,
            "lid-rs: #[trace(...)] applies to a type, not to its field or variant",
        )),
        None => Ok(()),
    }
}

/// The type's own well-formed trace policy, or the refusal any of the three
/// steps names: [`the_one_trace_attr`], then [`trace_policy`], then
/// [`refuse_ineligible_fields_policy`].
fn type_level_policy(item: &DeriveInput) -> syn::Result<TracePolicy> {
    let attr = the_one_trace_attr(item)?;
    let policy = trace_policy(attr)?;
    refuse_ineligible_fields_policy(item, &policy)?;
    Ok(policy)
}

/// The type's own one attribute named `trace` — [`any_trace_attr`] and
/// [`refuse_field_or_variant_trace_attr`] together already guarantee one
/// exists by the time this runs; a second, if any, is refused through
/// [`second_trace_attribute`] first.
fn the_one_trace_attr(item: &DeriveInput) -> syn::Result<&syn::Attribute> {
    let mut matching = item.attrs.iter().filter(|attr| is_trace_attr(attr));
    let first = matching.next().expect(
        "any_trace_attr and refuse_field_or_variant_trace_attr already guarantee an attribute named `trace` on the type itself",
    );
    match matching.next() {
        Some(second) => Err(second_trace_attribute(second)),
        None => Ok(first),
    }
}

/// One error spanned on `second`, stating that a type carries at most one
/// attribute named `trace`.
fn second_trace_attribute(second: &syn::Attribute) -> syn::Error {
    syn::Error::new_spanned(second, "lid-rs: a type carries at most one attribute named `trace`")
}

/// The attribute's own policy, or the malformed refusal:
/// [`well_formed_policy`]'s `Some` becomes `Ok`, its `None` becomes
/// [`malformed_trace_attribute`]'s error — never a `syn` parse failure
/// propagated through `?`, since every one already folds into that `None`.
fn trace_policy(attr: &syn::Attribute) -> syn::Result<TracePolicy> {
    match well_formed_policy(attr) {
        Some(policy) => Ok(policy),
        None => Err(malformed_trace_attribute(attr)),
    }
}

/// One error spanned on `attr`, naming the three accepted forms:
/// `` lid-rs: expected #[trace(redact)], #[trace(skip)] or #[trace(fields(a, b))] ``.
fn malformed_trace_attribute(attr: &syn::Attribute) -> syn::Error {
    syn::Error::new_spanned(
        attr,
        "lid-rs: expected #[trace(redact)], #[trace(skip)] or #[trace(fields(a, b))]",
    )
}

/// The attribute's own policy, read through its parenthesized list:
/// [`paren_delimited`], then [`the_one_entry`], then [`entry_policy`].
fn well_formed_policy(attr: &syn::Attribute) -> Option<TracePolicy> {
    let list = paren_delimited(&attr.meta)?;
    let entry = the_one_entry(list)?;
    entry_policy(entry)
}

/// `meta` as a parenthesized list — `Some` when it is a `Meta::List` and
/// [`is_paren_delimited`] holds of it; [`no_paren_list`] for a bracket- or
/// brace-delimited list, a bare `Meta::Path`, or a `Meta::NameValue`.
fn paren_delimited(meta: &syn::Meta) -> Option<&syn::MetaList> {
    match meta {
        syn::Meta::List(list) if is_paren_delimited(list) => Some(list),
        syn::Meta::List(_) => no_paren_list(),
        syn::Meta::Path(_) | syn::Meta::NameValue(_) => no_paren_list(),
    }
}

/// Whether `list`'s own delimiter is `MacroDelimiter::Paren` — named rather
/// than an inline `matches!`, so [`paren_delimited`]'s own guard reads from a
/// call the shape pass can see; reused directly by [`is_paren_fields_list`].
fn is_paren_delimited(list: &syn::MetaList) -> bool {
    matches!(list.delimiter, syn::MacroDelimiter::Paren(_))
}

/// No parenthesized list at all. A named leaf rather than a bare `None`
/// written inline in [`paren_delimited`]'s own match, so that dispatch stays
/// a dispatch.
fn no_paren_list<'a>() -> Option<&'a syn::MetaList> {
    None
}

/// `list`'s own inner tokens, parsed as a comma-separated
/// `Punctuated<syn::Meta, Token![,]>` via `.parse_args_with(...).ok()`: `None`
/// for a parse failure, an empty list, or more than one entry; the one entry
/// otherwise.
fn the_one_entry(list: &syn::MetaList) -> Option<syn::Meta> {
    let mut entries = list
        .parse_args_with(Punctuated::<syn::Meta, Token![,]>::parse_terminated)
        .ok()?
        .into_iter();
    let first = entries.next()?;
    entries.next().is_none().then_some(first)
}

/// The one entry's own policy: a `Meta::Path` through [`bare_word_policy`]; a
/// `Meta::List` for which [`is_paren_fields_list`] holds through
/// [`fields_policy`]; any other `Meta::List`, or a `Meta::NameValue`,
/// [`no_recognized_policy`].
fn entry_policy(entry: syn::Meta) -> Option<TracePolicy> {
    match entry {
        syn::Meta::Path(path) => bare_word_policy(&path),
        syn::Meta::List(list) if is_paren_fields_list(&list) => fields_policy(&list),
        syn::Meta::List(_) | syn::Meta::NameValue(_) => no_recognized_policy(),
    }
}

/// Whether `list` is a parenthesized `fields(...)` list —
/// `list.path.is_ident("fields")` and [`is_paren_delimited`]; false for a
/// bracket or brace delimiter, which [`entry_policy`]'s own guard then routes
/// to [`no_recognized_policy`].
fn is_paren_fields_list(list: &syn::MetaList) -> bool {
    list.path.is_ident("fields") && is_paren_delimited(list)
}

/// The bare word's own policy: [`is_redact`] to `Some(TracePolicy::Redact)`,
/// [`is_skip`] to `Some(TracePolicy::Skip)`, neither to
/// [`no_recognized_policy`].
fn bare_word_policy(path: &syn::Path) -> Option<TracePolicy> {
    match (is_redact(path), is_skip(path)) {
        (true, _) => Some(TracePolicy::Redact),
        (false, true) => Some(TracePolicy::Skip),
        (false, false) => no_recognized_policy(),
    }
}

/// Whether `path` is the bare word `redact` — named rather than inlined in
/// [`bare_word_policy`]'s own match scrutinee tuple, so the real decision is
/// not hidden from the shape pass.
fn is_redact(path: &syn::Path) -> bool {
    path.is_ident("redact")
}

/// Whether `path` is the bare word `skip` — the same reasoning as
/// [`is_redact`].
fn is_skip(path: &syn::Path) -> bool {
    path.is_ident("skip")
}

/// No recognized policy. A named leaf rather than a bare `None` written
/// inline in more than one arm, so [`entry_policy`]'s and
/// [`bare_word_policy`]'s own dispatch each stay a dispatch.
fn no_recognized_policy() -> Option<TracePolicy> {
    None
}

/// The parenthesized `fields(...)` list's own policy: [`trace_field_names`],
/// then `Some(TracePolicy::Fields(names))` if `names` is non-empty, else
/// `None`.
fn fields_policy(list: &syn::MetaList) -> Option<TracePolicy> {
    let names = trace_field_names(list)?;
    (!names.is_empty()).then_some(TracePolicy::Fields(names))
}

/// `list`'s own inner tokens, parsed as a comma-separated
/// `Punctuated<syn::Expr, Token![,]>`, each through [`one_field_name`],
/// collected into one `Option<Vec<_>>`.
fn trace_field_names(list: &syn::MetaList) -> Option<Vec<syn::Ident>> {
    let entries = list
        .parse_args_with(Punctuated::<syn::Expr, Token![,]>::parse_terminated)
        .ok()?;
    entries.iter().map(one_field_name).collect()
}

/// One entry of a `fields(...)` selection as a bare identifier: `Expr::Path`
/// with a single-segment path, `Some` of it; anything else, `Expr::Assign`
/// (`a = 1`) included, `None`.
fn one_field_name(expr: &syn::Expr) -> Option<syn::Ident> {
    if let syn::Expr::Path(p) = expr {
        p.path.get_ident().cloned()
    } else {
        None
    }
}

/// Refuses a `TracePolicy::Fields` selection whose target is not a
/// named-field struct, through [`trace_target_refusal`]; anything else,
/// `Ok(())`.
fn refuse_ineligible_fields_policy(item: &DeriveInput, policy: &TracePolicy) -> syn::Result<()> {
    match (policy, is_named_struct(item)) {
        (TracePolicy::Fields(_), false) => Err(trace_target_refusal(item)),
        _ => Ok(()),
    }
}

/// Whether `item`'s own target is a struct with named fields.
fn is_named_struct(item: &DeriveInput) -> bool {
    matches!(&item.data, Data::Struct(s) if matches!(s.fields, syn::Fields::Named(_)))
}

/// One error spanned on `item.ident`, naming the target:
/// `` lid-rs: #[trace(fields(...))] applies to a struct with named fields; `{}` is not one ``.
fn trace_target_refusal(item: &DeriveInput) -> syn::Error {
    syn::Error::new_spanned(
        &item.ident,
        format!(
            "lid-rs: #[trace(fields(...))] applies to a struct with named fields; `{}` is not one",
            item.ident
        ),
    )
}

/// The `record` override `policy` names: [`redact_record_override`] for
/// `Redact`, [`skip_record_override`] for `Skip`, [`fields_record_override`]
/// for `Fields`.
fn policy_record_override(item: &DeriveInput, policy: &TracePolicy) -> TokenStream {
    match policy {
        TracePolicy::Redact => redact_record_override(),
        TracePolicy::Skip => skip_record_override(),
        TracePolicy::Fields(names) => fields_record_override(item, names),
    }
}

/// The override `#[trace(redact)]` names: `record` writes the literal text
/// `[redacted]` and nothing of the value.
fn redact_record_override() -> TokenStream {
    quote! {
        fn record(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            write!(f, "[redacted]")
        }
    }
}

/// The override `#[trace(skip)]` names: `RECORDED` set to `false`, and no
/// override of `record`.
fn skip_record_override() -> TokenStream {
    quote! {
        const RECORDED: bool = false;
    }
}

/// The override `#[trace(fields(a, b))]` names: [`named_struct_fields`], then
/// [`record_body`], spliced into a `record` fn. Infallible —
/// [`refuse_ineligible_fields_policy`] already refused every ineligible
/// target before this runs.
fn fields_record_override(item: &DeriveInput, names: &[syn::Ident]) -> TokenStream {
    let fields = named_struct_fields(item);
    let body = record_body(fields, names);
    quote! {
        fn record(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            #body
        }
    }
}

/// `item`'s own named fields — a `Data::Struct` with `Fields::Named`, via two
/// panics naming the precondition [`refuse_ineligible_fields_policy`] already
/// established; never reached by any admitted policy.
fn named_struct_fields(item: &DeriveInput) -> &Punctuated<Field, Token![,]> {
    let Data::Struct(s) = &item.data else {
        panic!("refuse_ineligible_fields_policy already established that this target is a named-field struct");
    };
    let syn::Fields::Named(named) = &s.fields else {
        panic!("refuse_ineligible_fields_policy already established that this target is a named-field struct");
    };
    &named.named
}

/// The constructor's own body: one [`selected_field_write`] per field,
/// filtered to `Some`, spliced between the opening brace, a `wrote: bool`
/// local, and the closing brace.
fn record_body(fields: &Punctuated<Field, Token![,]>, names: &[syn::Ident]) -> TokenStream {
    let writes: Vec<TokenStream> =
        fields.iter().filter_map(|field| selected_field_write(field, names)).collect();
    quote! {
        write!(f, "{{")?;
        let mut wrote = false;
        #(#writes)*
        write!(f, "{}}}", if wrote { " " } else { "" })?;
        Ok(())
    }
}

/// `field`'s own write, if `names` selects it: a runtime
/// `if <Ty as Traceable>::RECORDED` block writing the separator, the name,
/// and the recorded call, setting `wrote = true`; `None` for a field `names`
/// does not select.
fn selected_field_write(field: &Field, names: &[syn::Ident]) -> Option<TokenStream> {
    let name = field
        .ident
        .as_ref()
        .expect("record_body only calls this over named_struct_fields's own named fields");
    if !names.contains(name) {
        return None;
    }
    let ty = &field.ty;
    let recorded = quote_spanned! { ty.span() => <#ty as ::lid_rs::Traceable>::RECORDED };
    let call = quote_spanned! { name.span() => ::lid_rs::Traceable::record(&self.#name, f) };
    Some(quote! {
        if #recorded {
            if wrote { write!(f, ", ")?; } else { write!(f, " ")?; }
            write!(f, "{}: ", stringify!(#name))?;
            #call?;
            wrote = true;
        }
    })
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
