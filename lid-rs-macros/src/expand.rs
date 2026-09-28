//! Expansion logic for the citation macros. The emitted forms are specified
//! by `docs/intent/registry/lld.md` (the expansion contract) and pinned by
//! `lid-rs`'s registry-content tests.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Block, Data, DataEnum, DeriveInput, Fields, Ident, ItemEnum, ItemFn, ItemStruct,
    LitStr, Path, Token, parse_quote, parse_quote_spanned,
};

use crate::claim::Unwanted;

/// Which citation attribute is expanding, selecting the doc verb and the
/// registry slice.
pub enum Verb {
    /// `#[implements(...)]` → `IMPLEMENTATIONS`.
    Implements,
    /// `#[validates(...)]` → `VALIDATIONS`.
    Validates,
}

impl Verb {
    /// The doc-line verb.
    fn doc_word(&self) -> &'static str {
        match self {
            Verb::Implements => "Implements",
            Verb::Validates => "Validates",
        }
    }

    /// The registry slice the edge lands in.
    fn slice(&self) -> TokenStream {
        match self {
            Verb::Implements => quote!(::lid_rs::IMPLEMENTATIONS),
            Verb::Validates => quote!(::lid_rs::VALIDATIONS),
        }
    }
}

/// Expands `derive(Spec)`.
pub fn derive_spec(input: TokenStream) -> syn::Result<TokenStream> {
    let item: DeriveInput = syn::parse2(input)?;
    ensure_unit_struct(&item)?;
    let ident = &item.ident;
    let expanded = crate::claim::expansion(&item)?;
    let claim = expanded.claim;
    let free = expanded.free;
    let outcome = outcome_emission(ident, expanded.unwanted.as_ref());
    let subject = crate::noun_assertion::subject_emission(ident, &expanded.subject)?;
    Ok(quote! {
        // The derive's own emissions reference the struct they sit on; when a
        // spec is retired with #[deprecated], only *citation* sites should
        // warn, never the definition it decorates.
        #[automatically_derived]
        #[allow(deprecated)]
        impl ::lid_rs::Spec for #ident {
            const NAME: &'static str = concat!(module_path!(), "::", stringify!(#ident));
            const FREE: bool = #free;
        }
        const _: () = {
            #[allow(deprecated, missing_docs, clippy::missing_docs_in_private_items)]
            #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::SPECS)]
            #[linkme(crate = ::lid_rs::__private::linkme)]
            static META: ::lid_rs::SpecMeta = ::lid_rs::SpecMeta {
                name: <#ident as ::lid_rs::Spec>::NAME,
                file: file!(),
                line: line!(),
                claim: #claim,
            };
        };
        #outcome
        #subject
    })
}

/// E1's emission for one claim: the const block a claim whose verb binds
/// `{owner}` (a failure verb) naming a variant carries, and no tokens at all
/// for every other claim.
///
/// The one decision is whether the claim named a variant of something that
/// resolves as a path. An owner that is not a path names no type, so there is
/// nothing to bound and nothing to register — and the empty owner an object
/// without a variant carries is never a path, which is what makes the two
/// negative cases one case here.
fn outcome_emission(ident: &Ident, unwanted: Option<&Unwanted>) -> TokenStream {
    match unwanted.and_then(named_variant) {
        Some((owner, variant)) => outcome_bound(ident, &owner, &variant),
        None => TokenStream::new(),
    }
}

/// The owner as a path, and the identifier its object's last segment names.
///
/// `None` where either is not a path: an owner or an object the author wrote as
/// something other than one — a rustdoc disambiguator, a generic argument, the
/// empty string — names no type this emission could reach, and a claim carrying
/// one is left to the checks that read the text rather than the type.
fn named_variant(unwanted: &Unwanted) -> Option<(Path, Ident)> {
    let owner: Path = syn::parse_str(&unwanted.owner).ok()?;
    let object: Path = syn::parse_str(&unwanted.object).ok()?;
    Some((owner, object.segments.last()?.ident.clone()))
}

/// The const block a claim whose verb binds `{owner}` (a failure verb) naming
/// a variant carries: E1's bound in its two halves, and the `CLAIMED_OWNERS`
/// entry that stands where the bound has already held.
///
/// Reading the owner's `NAME` through the trait is the first half — an enum
/// that derives nothing is `E0277`, reported at the claim — and it is the same
/// read the registration needs, so the bound is not written twice. The pattern
/// is the second half: a segment the owner does not declare as a variant is
/// `E0599`, also at the claim. That pattern is a struct pattern, which holds
/// alike for a fieldless, a tuple, and a struct variant, and it is matched
/// through an `Option` so that the arm beside it stays reachable however few
/// variants the enum declares.
fn outcome_bound(ident: &Ident, owner: &Path, variant: &Ident) -> TokenStream {
    let name = variant.to_string();
    quote! {
        const _: () = {
            const _: fn(::core::option::Option<&#owner>) -> bool = |value| {
                ::core::matches!(value, ::core::option::Option::Some(#owner::#variant { .. }))
            };
            #[allow(deprecated, missing_docs, clippy::missing_docs_in_private_items)]
            #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::CLAIMED_OWNERS)]
            #[linkme(crate = ::lid_rs::__private::linkme)]
            static OWNER: ::lid_rs::outcome::ClaimedOwner = ::lid_rs::outcome::ClaimedOwner {
                spec: <#ident as ::lid_rs::Spec>::NAME,
                owner: <#owner as ::lid_rs::outcome::Outcome>::NAME,
                variant: #name,
            };
        };
    }
}

/// Expands `derive(Outcome)`.
pub fn derive_outcome(input: TokenStream) -> syn::Result<TokenStream> {
    let item: DeriveInput = syn::parse2(input)?;
    let data = plain_enum(&item)?;
    let ident = &item.ident;
    let trait_impl = outcome_trait_impl(ident, data);
    let registrations = data.variants.iter().map(|v| outcome_registration(ident, &v.ident));
    Ok(quote! {
        #trait_impl
        #(#registrations)*
    })
}

/// The body of a derive target that is a plain enum, or the derive's refusal.
///
/// An outcome is a fixed set of variants: a struct or a union declares none,
/// and a generic enum declares one set per instantiation while the name and the
/// registrations are one set per definition.
fn plain_enum(item: &DeriveInput) -> syn::Result<&DataEnum> {
    match &item.data {
        Data::Enum(data) if item.generics.params.is_empty() => Ok(data),
        Data::Enum(_) | Data::Struct(_) | Data::Union(_) => Err(syn::Error::new_spanned(
            &item.ident,
            "lid-rs: derive(Outcome) applies to non-generic enums only — an outcome is a fixed set of variants",
        )),
    }
}

/// The whole `impl Outcome for #ident` block: the `NAME` const, and the
/// `variant` method with one match arm per declared variant.
///
/// Matches on `*self`, not `self`: `derive(Outcome)` accepts an enum with no
/// variants, and `match *self {}` compiles where `match self {}` on a
/// reference does not. No arm binds anything, so nothing is moved.
fn outcome_trait_impl(ident: &Ident, data: &DataEnum) -> TokenStream {
    let arms = data.variants.iter().map(|v| variant_arm(&v.ident, &v.fields));
    quote! {
        #[automatically_derived]
        impl ::lid_rs::outcome::Outcome for #ident {
            const NAME: &'static str = concat!(module_path!(), "::", stringify!(#ident));

            fn variant(&self) -> &'static str {
                match *self { #(#arms,)* }
            }
        }
    }
}

/// Dispatches one variant's `variant()` match arm by its field shape.
fn variant_arm(variant: &Ident, fields: &Fields) -> TokenStream {
    match fields {
        Fields::Unit => unit_variant_arm(variant),
        Fields::Unnamed(_) => tuple_variant_arm(variant),
        Fields::Named(_) => named_variant_arm(variant),
    }
}

/// The match arm for a unit variant: nothing to ignore.
fn unit_variant_arm(variant: &Ident) -> TokenStream {
    let name = variant.to_string();
    quote!(Self::#variant => #name)
}

/// The match arm for a tuple variant: its fields are ignored positionally.
fn tuple_variant_arm(variant: &Ident) -> TokenStream {
    let name = variant.to_string();
    quote!(Self::#variant(..) => #name)
}

/// The match arm for a named-field variant: its fields are ignored by name.
fn named_variant_arm(variant: &Ident) -> TokenStream {
    let name = variant.to_string();
    quote!(Self::#variant { .. } => #name)
}

/// One `OUTCOMES` registration, in the form the hand-written canary pins.
///
/// The key is read through the enum's own implementation rather than spelled a
/// second time, so the registration and every claim that meets it produce it
/// from one const.
fn outcome_registration(ident: &Ident, variant: &Ident) -> TokenStream {
    let name = variant.to_string();
    quote! {
        const _: () = {
            #[allow(missing_docs, clippy::missing_docs_in_private_items)]
            #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::OUTCOMES)]
            #[linkme(crate = ::lid_rs::__private::linkme)]
            static ENTRY: ::lid_rs::outcome::OutcomeMeta = ::lid_rs::outcome::OutcomeMeta {
                owner: <#ident as ::lid_rs::outcome::Outcome>::NAME,
                variant: #name,
                file: file!(),
                line: line!(),
            };
        };
    }
}

/// Rejects derive targets that are not plain unit structs.
fn ensure_unit_struct(item: &DeriveInput) -> syn::Result<()> {
    let unit = matches!(&item.data, Data::Struct(s) if matches!(s.fields, Fields::Unit));
    if !unit || !item.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &item.ident,
            "lid-rs: derive(Spec) applies to non-generic unit structs only — a claim has no runtime shape",
        ));
    }
    Ok(())
}

/// Expands `#[implements]` / `#[validates]`: dispatches on the item kind.
///
/// Dispatch is by parse-attempt rather than by matching `syn::Item`: that
/// enum is foreign and `#[non_exhaustive]`, so it cannot be matched without
/// the wildcard arm check 6 denies — and rejecting unknown item kinds is the
/// wanted behaviour anyway.
pub fn citation(args: TokenStream, item: TokenStream, verb: Verb) -> syn::Result<TokenStream> {
    let paths = parse_spec_paths(args)?;
    if let Ok(f) = syn::parse2::<ItemFn>(item.clone()) {
        let guard = name_guard(&f.sig.ident, &paths, &verb);
        let cited = cite_fn(f, &paths, &verb)?;
        return Ok(quote!(#cited #guard));
    }
    if let Ok(s) = syn::parse2::<ItemStruct>(item.clone()) {
        return Ok(cite_struct(s, &paths, &verb));
    }
    if let Ok(e) = syn::parse2::<ItemEnum>(item.clone()) {
        return Ok(cite_enum(e, &paths, &verb));
    }
    Err(syn::Error::new_spanned(
        item,
        "lid-rs: citations apply to fns, structs, and enums",
    ))
}

/// Check 14's guard for the cited fn, which only a validator is held to.
///
/// `#[implements]` names the code that keeps a claim and is under no rule about
/// its name; `#[validates]` names the test that observes one, and a test's name
/// is what makes `cargo test` print the requirements. See
/// [`crate::claim::validator_name`], which decides whether a guard is emitted
/// at all.
fn name_guard(ident: &syn::Ident, paths: &[Path], verb: &Verb) -> TokenStream {
    match verb {
        Verb::Validates => crate::claim::validator_name(ident, paths),
        Verb::Implements => TokenStream::new(),
    }
}

/// Refuses `#[validates]` on an `async fn`, before anything is wrapped around
/// its body, and answers `Ok(())` for everything else — every `#[implements]`
/// citation included, async or not.
///
/// A validator is a `#[test]`, and a test cannot itself be `async` without a
/// runtime attribute this workspace does not add, so the refusal is an error
/// spanned on the `async` keyword that says so. An `#[implements]`-cited
/// `async fn` is not refused: [`observed`] routes it to [`async_span_around`],
/// which enters the span only while the fn's future is polled
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").
fn refuse_async(sig: &syn::Signature, verb: &Verb) -> syn::Result<()> {
    match (verb, sig.asyncness) {
        (Verb::Validates, Some(token)) => Err(syn::Error::new(
            token.span,
            "lid-rs: a validator is a `#[test]`, and a test cannot itself be \
             `async` — drive the body with a synchronous `block_on` instead",
        )),
        _ => Ok(()),
    }
}

// ---- Mark vocabulary (owner decision Q17 A) ------------------------------
//
// `#[lid(untraced)]` on a parameter and `#[lid(untyped_error)]` on a fn are
// consumed by `#[implements]` alone: a mark names a traced boundary, and
// `#[validates]` cites a test, not one, so `#[validates]` refuses any mark
// it finds — on the fn, on a parameter, or on a receiver — with its own
// diagnostic, never stripping it. Each mark `#[implements]` consumes
// registers one `::lid_rs::Mark` into `::lid_rs::MARKS`, and a parameter's
// mark is refused at compile time when its declared type is already
// `::lid_rs::Traceable` — the exemption would no longer be doing anything
// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark vocabulary)").

/// The marks a cited fn carries, consumed and ready to register: whether its
/// own `#[lid(untyped_error)]` was present, and each parameter's identifier
/// and declared type for a `#[lid(untraced)]` found on it, in signature
/// order.
struct Marks {
    /// Whether the fn itself carried `#[lid(untyped_error)]`.
    fn_mark: bool,
    /// One `(identifier, type)` per parameter that carried
    /// `#[lid(untraced)]`.
    params: Vec<(String, syn::Type)>,
}

/// Strips every `#[lid(...)]` mark `f` carries and answers the registrations
/// and stale-mark checks they ask for, for `#[implements]`; refuses any mark
/// found under `#[validates]` instead of stripping it.
fn mark_statements(f: &mut ItemFn, verb: &Verb, item_expr: &TokenStream) -> syn::Result<Vec<TokenStream>> {
    match verb {
        Verb::Validates => refuse_validates_marks(f),
        Verb::Implements => marks_for_implements(f, item_expr),
    }
}

/// [`mark_statements`]'s `#[validates]` case: answers `Ok(Vec::new())` when
/// neither the fn nor any of its parameters carries a `#[lid(...)]` mark —
/// true of every `#[validates]` site today ("Facts", above) — and refuses
/// the first one found otherwise.
fn refuse_validates_marks(f: &ItemFn) -> syn::Result<Vec<TokenStream>> {
    match find_validates_mark(f) {
        None => Ok(Vec::new()),
        Some(attr) => Err(refuse_mark_under_validates(attr)),
    }
}

/// The first `#[lid(...)]` attribute `f` itself or any of its parameters —
/// receiver included — carries, if any.
fn find_validates_mark(f: &ItemFn) -> Option<&Attribute> {
    lid_mark(&f.attrs).map(|i| &f.attrs[i]).or_else(|| f.sig.inputs.iter().find_map(param_lid_mark))
}

/// The first `#[lid(...)]` attribute one signature parameter carries,
/// receiver or typed — both `syn::FnArg` variants expose `attrs`.
fn param_lid_mark(arg: &syn::FnArg) -> Option<&Attribute> {
    let attrs = match arg {
        syn::FnArg::Receiver(receiver) => &receiver.attrs,
        syn::FnArg::Typed(pat_type) => &pat_type.attrs,
    };
    lid_mark(attrs).map(|i| &attrs[i])
}

/// The error a `#[lid(...)]` mark reports under `#[validates]`: the genuine
/// new content behind `AMarkOnAValidatesCitationFailsToCompile`.
fn refuse_mark_under_validates(attr: &Attribute) -> syn::Error {
    syn::Error::new_spanned(
        attr,
        "lid-rs: `#[lid(...)]` marks a traced boundary; `#[validates]` cites a test, not one — remove the mark",
    )
}

/// [`mark_statements`]'s `#[implements]` case: consumes both mark kinds, then
/// answers one stale-mark check per marked parameter whose type the probe
/// can reach, one stale-mark check for the fn mark when present
/// ([`stale_check_block_for_fn_mark`]), followed by one registration per
/// consumed mark — every stale check computed first, so a marked item with
/// an ascribable type reaches its stale-check leaf before registration ever
/// runs for it.
fn marks_for_implements(f: &mut ItemFn, item_expr: &TokenStream) -> syn::Result<Vec<TokenStream>> {
    let marks = take_marks(f)?;
    let mut statements = stale_check_blocks(&marks.params);
    if marks.fn_mark {
        statements.push(stale_check_block_for_fn_mark(&f.sig.output));
    }
    statements.extend(mark_registrations(item_expr, &marks));
    Ok(statements)
}

/// Strips `f`'s own mark attributes: `#[lid(untyped_error)]` from the fn
/// itself, then `#[lid(untraced)]` from each of its parameters.
fn take_marks(f: &mut ItemFn) -> syn::Result<Marks> {
    let fn_mark = take_fn_mark(&mut f.attrs, &f.sig.output)?;
    let params = take_param_marks(&mut f.sig)?;
    Ok(Marks { fn_mark, params })
}

/// The index of the first `#[lid(...)]` attribute in `attrs`, if any. A
/// second `#[lid(...)]` on the same item is never inspected: only the
/// first is ever found, whichever verb is expanding, so a second one
/// survives into the emitted item and reaches rustc's own "cannot find
/// attribute" resolution unstripped — this is the one case in the whole
/// design that is genuinely passive, not `#[validates]`'s own normal
/// handling, which actively refuses the first mark it finds with its own
/// diagnostic rather than leaving anything unconsumed
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark vocabulary)").
fn lid_mark(attrs: &[Attribute]) -> Option<usize> {
    attrs.iter().position(|attr| attr.path().is_ident("lid"))
}

/// A `#[lid(...)]` attribute's one word — the tokens between its
/// parentheses — or the empty string when it carries none.
fn mark_word(attr: &Attribute) -> String {
    attr.meta.require_list().map(|list| list.tokens.to_string()).unwrap_or_default()
}

/// The error a `#[lid(...)]` mark reports when its one word is not the one
/// word its position accepts: the author's own text, spanned at the
/// attribute.
fn unknown_mark(attr: &Attribute, allowed: &str) -> syn::Error {
    syn::Error::new_spanned(attr, format!("lid-rs: `#[lid(...)]` here takes only `{allowed}`, found `{}`", mark_word(attr)))
}

/// Strips `#[lid(untyped_error)]` from a fn's own attributes, answering
/// whether it was present.
fn take_fn_mark(attrs: &mut Vec<Attribute>, output: &syn::ReturnType) -> syn::Result<bool> {
    match lid_mark(attrs) {
        None => Ok(false),
        Some(index) => finish_fn_mark(attrs.remove(index), output),
    }
}

/// Validates a fn-level `#[lid(...)]`'s one word and answers `true` for it —
/// unless `output` is a written return type the error bound can never reach
/// ([`unrecorded_return`], reused unchanged: one naming `impl` or `!`
/// anywhere), which [`refuse_unreachable_untyped_error`] refuses instead
/// (the genuine new content behind
/// `AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile`).
fn finish_fn_mark(attr: Attribute, output: &syn::ReturnType) -> syn::Result<bool> {
    if mark_word(&attr) != "untyped_error" {
        return Err(unknown_mark(&attr, "untyped_error"));
    }
    if unrecorded_return(output) {
        return Err(refuse_unreachable_untyped_error(&attr));
    }
    Ok(true)
}

/// Strips `#[lid(untraced)]` from each of a signature's parameters, answering
/// one `(identifier, type)` pair per marked parameter, in signature order.
fn take_param_marks(sig: &mut syn::Signature) -> syn::Result<Vec<(String, syn::Type)>> {
    sig.inputs
        .iter_mut()
        .map(take_one_param_mark)
        .collect::<syn::Result<Vec<_>>>()
        .map(|marks| marks.into_iter().flatten().collect())
}

/// Strips `#[lid(untraced)]` from one parameter, answering its identifier
/// and declared type when it carried the mark.
fn take_one_param_mark(arg: &mut syn::FnArg) -> syn::Result<Option<(String, syn::Type)>> {
    match arg {
        syn::FnArg::Receiver(receiver) => take_receiver_mark(receiver),
        syn::FnArg::Typed(pat_type) => take_one_typed_param_mark(pat_type),
    }
}

/// A receiver never registers a mark: `#[lid(untraced)]` on `self` is
/// refused outright rather than stripped and recorded, since `self` names no
/// caller-visible parameter identity worth burning down separately from the
/// method itself. Refused, not silently unconsumed, because `syn::Receiver`
/// admits outer attributes exactly like a typed parameter does (measured:
/// `#[allow(unused)] &self` compiles today, "Facts", above), so leaving it
/// unstripped would reach rustc's own unrelated resolution failure in place
/// of a diagnostic this vocabulary wrote — the genuine new content behind
/// `AMarkOnAReceiverFailsToCompile`.
fn take_receiver_mark(receiver: &mut syn::Receiver) -> syn::Result<Option<(String, syn::Type)>> {
    match lid_mark(&receiver.attrs) {
        None => Ok(None),
        Some(index) => Err(refuse_receiver_mark(receiver.attrs.remove(index))),
    }
}

/// The error a `#[lid(...)]` mark reports on a receiver.
fn refuse_receiver_mark(attr: Attribute) -> syn::Error {
    syn::Error::new_spanned(attr, "lid-rs: `#[lid(...)]` cannot mark `self`")
}

/// Strips `#[lid(untraced)]` from one typed parameter, answering its
/// identifier and declared type when it carried the mark.
fn take_one_typed_param_mark(pat_type: &mut syn::PatType) -> syn::Result<Option<(String, syn::Type)>> {
    match lid_mark(&pat_type.attrs) {
        None => Ok(None),
        Some(index) => finish_param_mark(pat_type.attrs.remove(index), &pat_type.pat, &pat_type.ty),
    }
}

/// Validates a parameter-level `#[lid(...)]`'s one word and answers the
/// parameter's own identifier and its declared type.
fn finish_param_mark(attr: Attribute, pat: &syn::Pat, ty: &syn::Type) -> syn::Result<Option<(String, syn::Type)>> {
    match mark_word(&attr).as_str() {
        "untraced" => Ok(Some((param_identifier(pat)?, ty.clone()))),
        _ => Err(unknown_mark(&attr, "untraced")),
    }
}

/// A marked parameter's own identifier: an identifier pattern with no
/// sub-pattern, `mut`/`ref` dropped, refusing every other pattern shape —
/// `Mark::param` names an identifier (`lid-rs/src/registry/mod.rs:74`), and
/// a tuple, a struct, or a wildcard pattern has none. Pinned for `mut`
/// (`pass/mut_param.rs`, "Validation", below); `ref` takes the identical
/// `syn::Pat::Ident` branch and is not fixtured separately, since it would
/// exercise the same code path, not a different one. Complete at Phase 3:
/// the decision — is `pat` a plain identifier pattern with no sub-pattern —
/// needs nothing this change has not already built; only its refusal,
/// [`refuse_non_identifier_pattern`], is genuinely new content.
fn param_identifier(pat: &syn::Pat) -> syn::Result<String> {
    if let syn::Pat::Ident(ident) = pat
        && ident.subpat.is_none()
    {
        return Ok(ident.ident.to_string());
    }
    Err(refuse_non_identifier_pattern(pat))
}

/// The error a `#[lid(untraced)]` mark reports when its parameter's own
/// pattern is not an identifier pattern without a subpattern: the genuine
/// new content behind `AMarkOnANonIdentifierParameterFailsToCompile`.
fn refuse_non_identifier_pattern(pat: &syn::Pat) -> syn::Error {
    syn::Error::new_spanned(pat, "lid-rs: `#[lid(untraced)]` names a plain parameter identifier, not a pattern")
}

/// One mark's registration: a `const _` block registering `kind` into
/// `::lid_rs::MARKS`, naming `item_expr` and `param` — the same wrapped-scope
/// form [`edge_registration`] already uses for `Edge`
/// (`lid-rs/src/registry/lld.md`).
fn mark_registration(kind: TokenStream, item_expr: &TokenStream, param: &str) -> TokenStream {
    quote! {
        const _: () = {
            #[allow(missing_docs, clippy::missing_docs_in_private_items)]
            #[::lid_rs::__private::linkme::distributed_slice(::lid_rs::MARKS)]
            #[linkme(crate = ::lid_rs::__private::linkme)]
            static MARK: ::lid_rs::Mark = ::lid_rs::Mark {
                kind: #kind,
                item: #item_expr,
                param: #param,
                file: file!(),
                line: line!(),
            };
        };
    }
}

/// Every mark registration a cited fn's own marks ask for: one for the fn
/// mark when [`Marks::fn_mark`], and one per entry of [`Marks::params`].
fn mark_registrations(item_expr: &TokenStream, marks: &Marks) -> Vec<TokenStream> {
    let mut registrations = param_mark_registrations(item_expr, &marks.params);
    if marks.fn_mark {
        registrations.push(mark_registration(quote!(::lid_rs::MarkKind::UntypedError), item_expr, ""));
    }
    registrations
}

/// One registration per marked parameter.
fn param_mark_registrations(item_expr: &TokenStream, params: &[(String, syn::Type)]) -> Vec<TokenStream> {
    params
        .iter()
        .map(|(name, _)| mark_registration(quote!(::lid_rs::MarkKind::Untraced), item_expr, name))
        .collect()
}

/// One stale-mark check per marked parameter whose type the probe can
/// reach. `unascribable` — the same reader `fake_return_edge` already uses
/// — filters out a type whose tokens hold `impl` anywhere (argument-position
/// `impl Trait`, illegal inside `PhantomData<..>`, `E0562`) or `!` anywhere
/// (the never type, also illegal there, `E0658`, and any type macro, since
/// its own invocation syntax always carries a `!` and its expansion cannot
/// be seen without expanding it — README constraint 2 forbids that): a
/// stale mark on such a type still registers, only the stale probe does not
/// run (owner decision Q17 A; "Decisions", `lid-rs-macros/src/lld.md`,
/// "Amendment 2026-09-26 (mark vocabulary)").
fn stale_check_blocks(params: &[(String, syn::Type)]) -> Vec<TokenStream> {
    params.iter().filter(|(_, ty)| !unascribable(ty)).map(|(_, ty)| stale_check_block(ty)).collect()
}

/// The compile-time check a stale `#[lid(untraced)]` mark fails: whether `ty`
/// implements `` `::lid_rs::Traceable` `` (a link here would name nothing —
/// this crate does not depend on `lid-rs`), read by autoref specialisation rather
/// than by a trait bound this crate cannot write over the citing fn's own
/// generics. Scoped in its own block so two marked parameters in one fn
/// share no local item name.
///
/// `PhantomData<ty>` stands in for a value of the parameter's own type, so the
/// check needs no runtime value and no identifier — only the type `ty` names.
/// Two traits share one method name, `__lid_stale_check`, each implemented
/// once: on `&PhantomData<T>` for `T: Traceable`, and on `PhantomData<T>` for
/// every `T`. Calling it through two autorefs,
/// `(&&PhantomData::<ty>).__lid_stale_check()`, reaches the one-reference
/// impl — the `Traceable`-bounded one — before the bare one, so the
/// assignment below type-checks only when `ty` does not implement
/// `Traceable`. Measured directly (a standalone crate outside this
/// workspace, `lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark
/// vocabulary)", Facts): one autoref picks the bare impl every time,
/// regardless of the bound, and two picks the bounded one exactly when the
/// compiler can prove it applies — which holds for a concrete `Traceable`
/// type *and* for a generic parameter this probe's own enclosing fn already
/// bounds `T: Traceable`, since the compiler proves the bounded impl using
/// that local where-clause as its premise; only a `ty` naming an unbounded
/// generic parameter resolves through the fallback, correctly, since it is
/// not provably `Traceable` (`lid-rs-macros/src/lld.md`, "Amendment
/// 2026-09-26 (mark vocabulary)", Decisions).
fn stale_check_block(ty: &syn::Type) -> TokenStream {
    quote! {
        {
            struct __LidUntraced;
            struct RemoveTheUntracedMarkThisParameterIsTraceable;

            trait __LidViaTraceable {
                fn __lid_stale_check(&self) -> RemoveTheUntracedMarkThisParameterIsTraceable;
            }
            impl<__LidT: ::lid_rs::Traceable> __LidViaTraceable for &::core::marker::PhantomData<__LidT> {
                fn __lid_stale_check(&self) -> RemoveTheUntracedMarkThisParameterIsTraceable {
                    RemoveTheUntracedMarkThisParameterIsTraceable
                }
            }

            trait __LidViaFallback {
                fn __lid_stale_check(&self) -> __LidUntraced;
            }
            impl<__LidT> __LidViaFallback for ::core::marker::PhantomData<__LidT> {
                fn __lid_stale_check(&self) -> __LidUntraced {
                    __LidUntraced
                }
            }

            let _: __LidUntraced = (&&::core::marker::PhantomData::<#ty>).__lid_stale_check();
        }
    }
}

// ---- The error bound (owner decision Q13 A, over the error type) --------

/// The error a `#[lid(untyped_error)]` mark reports when the bound and its
/// stale rule can neither reach the fn it marks: a written return type
/// naming `impl` or `!` anywhere ([`unrecorded_return`], reused unchanged) —
/// the genuine new content behind
/// `AnUntypedErrorMarkOnAnUnreachableReturnTypeFailsToCompile`.
fn refuse_unreachable_untyped_error(attr: &Attribute) -> syn::Error {
    syn::Error::new_spanned(
        attr,
        "lid-rs: `#[lid(untyped_error)]` excuses nothing here — this fn's return type is never bound or stale-checked; remove the mark",
    )
}

/// The compile-time check a stale `#[lid(untyped_error)]` mark fails: a
/// three-tier autoref specialisation over `PhantomData<output>`, the same
/// idiom [`stale_check_block`] uses for `#[lid(untraced)]`, widened by one
/// tier to answer three outcomes rather than two — the same tiering
/// `lid_rs::__private::OutcomeDescribe` already uses in `lib.rs` to pick a
/// `Result<T, E>` whose `E` is provably `Outcome` over one where it is not.
///
/// `output`'s tokens ([`return_type_tokens`]) name a `Result<T, E>` whose
/// `E` is provably `Outcome` at the two-autoref tier
/// (`RemoveTheUntypedErrorMarkThisErrorIsAnOutcome`, form (a)); any other
/// `Result<T, E>` at the one-autoref tier (`__LidUntypedErrorOk`, not
/// stale); and every other type — including `()` for a fn declaring no
/// return type at all — at the zero-autoref fallback
/// (`RemoveTheUntypedErrorMarkThisFnReturnsNoResult`, form (b)). The
/// ascription below succeeds only in the middle case, so a stale mark of
/// either outer form fails to compile naming its own fix.
fn stale_check_block_for_fn_mark(output: &syn::ReturnType) -> TokenStream {
    let ty = return_type_tokens(output);
    quote! {
        {
            struct __LidUntypedErrorOk;
            struct RemoveTheUntypedErrorMarkThisErrorIsAnOutcome;
            struct RemoveTheUntypedErrorMarkThisFnReturnsNoResult;

            trait __LidViaOutcomeError {
                fn __lid_stale_check(&self) -> RemoveTheUntypedErrorMarkThisErrorIsAnOutcome;
            }
            impl<__LidT, __LidE: ::lid_rs::outcome::Outcome> __LidViaOutcomeError
                for &&::core::marker::PhantomData<::core::result::Result<__LidT, __LidE>>
            {
                fn __lid_stale_check(&self) -> RemoveTheUntypedErrorMarkThisErrorIsAnOutcome {
                    RemoveTheUntypedErrorMarkThisErrorIsAnOutcome
                }
            }

            trait __LidViaAnyResult {
                fn __lid_stale_check(&self) -> __LidUntypedErrorOk;
            }
            impl<__LidT, __LidE> __LidViaAnyResult
                for &::core::marker::PhantomData<::core::result::Result<__LidT, __LidE>>
            {
                fn __lid_stale_check(&self) -> __LidUntypedErrorOk {
                    __LidUntypedErrorOk
                }
            }

            trait __LidViaFallback {
                fn __lid_stale_check(&self) -> RemoveTheUntypedErrorMarkThisFnReturnsNoResult;
            }
            impl<__LidR> __LidViaFallback for ::core::marker::PhantomData<__LidR> {
                fn __lid_stale_check(&self) -> RemoveTheUntypedErrorMarkThisFnReturnsNoResult {
                    RemoveTheUntypedErrorMarkThisFnReturnsNoResult
                }
            }

            let _: __LidUntypedErrorOk =
                (&&&::core::marker::PhantomData::<#ty>).__lid_stale_check();
        }
    }
}

/// Whether `attrs` carries a `#[lid(untyped_error)]` mark — read here,
/// before [`mark_statements`] strips it, the same idiom the parameter bound
/// already established for the covered-parameter set. Reuses [`lid_mark`]'s
/// own lookup, since the recorded arms need only whether the fn opted out,
/// not the mark's own validity (which [`marks_for_implements`] still checks,
/// independently, when it strips the mark).
fn fn_carries_untyped_error(attrs: &[Attribute]) -> bool {
    lid_mark(attrs).is_some()
}

/// The error bound's own emission, spliced in right after `__lid_value` is
/// bound in both recorded span arms ([`span_around_recorded`],
/// [`async_span_around_recorded`]): an autoref pair that picks
/// `IsResultError<E>` for a `Result<T, E>`-shaped value by type alone, and
/// `NotResultError` otherwise, then calls the bounded method
/// (`lid_rs::__private::IsResultError::require`, `E: Outcome` on the
/// method's own where-clause) — an unsatisfied bound is E0277 naming
/// `Outcome`, not E0599, because the bound sits on the method, not the impl
/// (measured, `cb17d10`). Answers no tokens at all when `attrs` carries
/// `#[lid(untyped_error)]` ([`fn_carries_untyped_error`]) — the "unless"
/// half of `AnErrorTypeThatIsNotOutcomeFailsToCompile`.
/// Takes `attrs` rather than the bare `bool` `fn_carries_untyped_error`
/// already answers: this workspace's own `max-fn-params-bools = 0`
/// (`clippy.toml`) denies a bool parameter outright, and reading the mark
/// here needs no separate caller-side binding. Spanned on `span`, the span
/// choice `span_around_recorded` and `async_span_around_recorded` each make
/// from the fn's own signature.
fn error_bound_check_tokens(span: proc_macro2::Span, attrs: &[Attribute]) -> TokenStream {
    if fn_carries_untyped_error(attrs) {
        return TokenStream::new();
    }
    let call = quote_spanned! {span=>
        (&&::lid_rs::__private::ErrorBoundProbe(&__lid_value)).error_bound_kind().require()
    };
    quote! {
        {
            use ::lid_rs::__private::ErrorBoundOtherKind as _;
            use ::lid_rs::__private::ErrorBoundResultKind as _;
            #call;
        }
    }
}

// ---- The parameter bound (owner decision Q13 A, over parameters) --------

/// Every parameter of `sig` the parameter bound covers: not a receiver, not
/// marked `#[lid(untraced)]` (read here, before `mark_statements` strips
/// it — a marked parameter's own pattern stays that grammar's concern, not
/// this one's), and not a closure or fn-value type (`is_closure_or_fn_value`,
/// unchanged from the reference spike). A covered parameter whose pattern is
/// not a plain identifier is refused (`recordable_param_identifier`): the
/// field name this bound records it under needs one. Called only from
/// `observed`'s own `Implements` arms — `#[validates]` records no parameter,
/// and that is `capture_around`'s own arm never calling this at all, not a
/// dispatch decision this fn or any other makes.
fn recordable_params(sig: &syn::Signature) -> syn::Result<Vec<(Ident, syn::Type)>> {
    sig.inputs
        .iter()
        .filter_map(|arg| match arg {
            syn::FnArg::Receiver(_) => None,
            syn::FnArg::Typed(pat_type) => recordable_param(pat_type, &sig.generics),
        })
        .collect::<syn::Result<Vec<_>>>()
}

/// One typed parameter, when the bound covers it: `None` for an
/// already-marked parameter or a closure/fn-value type, `Some(Err(_))` for a
/// covered parameter whose pattern is not a plain identifier.
fn recordable_param(pat_type: &syn::PatType, generics: &syn::Generics) -> Option<syn::Result<(Ident, syn::Type)>> {
    if lid_mark(&pat_type.attrs).is_some() {
        return None;
    }
    if is_closure_or_fn_value(&pat_type.ty, generics) {
        return None;
    }
    Some(recordable_param_identifier(&pat_type.pat).map(|ident| (ident, (*pat_type.ty).clone())))
}

/// The identifier a covered parameter's pattern names, or the refusal when
/// it is not a plain identifier pattern with no sub-pattern — `mut`/`ref`
/// allowed, the same shape the mark grammar already allows of a marked
/// parameter (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-26 (mark
/// vocabulary)"). Complete at Phase 3: the decision needs nothing this
/// document has not already built; only its refusal is genuinely new.
fn recordable_param_identifier(pat: &syn::Pat) -> syn::Result<Ident> {
    if let syn::Pat::Ident(ident) = pat
        && ident.subpat.is_none()
    {
        return Ok(ident.ident.clone());
    }
    Err(refuse_non_identifier_covered_param(pat))
}

/// The error a covered parameter's own pattern reports when it is not a
/// plain identifier: the genuine new content behind
/// `ANonIdentifierPatternCoveredParameterFailsToCompile`. A separate fn from
/// the mark grammar's own `refuse_non_identifier_pattern`, not a shared one:
/// the two grammars' own wording differs (this one names the rewrite the
/// bound wants; the mark's names the mark it strips), and sharing one
/// constructor would let an edit to either message silently change the
/// other's.
fn refuse_non_identifier_covered_param(pat: &syn::Pat) -> syn::Error {
    syn::Error::new_spanned(
        pat,
        "lid-rs: `#[implements]` records this parameter by name; bind a name here and destructure in the body",
    )
}

/// Whether `ty` is a closure or fn-value type, exempt from the parameter
/// bound: an argument-position `impl Fn*`, a `dyn Fn*` trait object (bare or
/// behind `Box`/`Rc`/`Arc`/a reference), a fn-pointer type, or a bare generic
/// type parameter of the enclosing fn whose own declared bound names a `Fn`
/// family trait. Non-`Fn` argument-position `impl Trait` is not exempt: the
/// parameter's value is in hand even though its type cannot be named, so the
/// recording call still reports a comprehensible `E0277` naming it.
/// Syntactic and shallow, like every other pass in this workspace (README
/// §12) — it cannot see through a type alias.
fn is_closure_or_fn_value(ty: &syn::Type, generics: &syn::Generics) -> bool {
    if let Some(inner) = transparent_wrapper(ty) {
        return is_closure_or_fn_value(inner, generics);
    }
    if matches!(ty, syn::Type::BareFn(_)) {
        return true;
    }
    if let Some(bounds) = fn_family_bounds(ty) {
        return bounds.iter().any(bound_is_fn_family);
    }
    is_closure_or_fn_value_path(ty, generics)
}

/// The inner type a reference, a parenthesized type, or a token group
/// transparently wraps.
fn transparent_wrapper(ty: &syn::Type) -> Option<&syn::Type> {
    if let syn::Type::Reference(r) = ty {
        return Some(&r.elem);
    }
    if let syn::Type::Paren(p) = ty {
        return Some(&p.elem);
    }
    if let syn::Type::Group(g) = ty {
        return Some(&g.elem);
    }
    None
}

/// The bounds an argument-position `impl Trait` or a `dyn`-trait-object type
/// carries.
fn fn_family_bounds(ty: &syn::Type) -> Option<&syn::punctuated::Punctuated<syn::TypeParamBound, syn::Token![+]>> {
    if let syn::Type::ImplTrait(it) = ty {
        return Some(&it.bounds);
    }
    if let syn::Type::TraitObject(to) = ty {
        return Some(&to.bounds);
    }
    None
}

/// `is_closure_or_fn_value`'s `syn::Type::Path` case: an angle-bracketed
/// generic argument that is itself a closure or fn-value (recursively) makes
/// the whole path exempt; a bare path with none names a bare generic type
/// parameter of the enclosing fn, exempt when its own bound names a `Fn`
/// family trait.
fn is_closure_or_fn_value_path(ty: &syn::Type, generics: &syn::Generics) -> bool {
    let syn::Type::Path(p) = ty else { return false };
    let Some(seg) = p.path.segments.last() else { return false };
    if let syn::PathArguments::AngleBracketed(args) = &seg.arguments {
        return args
            .args
            .iter()
            .any(|arg| matches!(arg, syn::GenericArgument::Type(inner) if is_closure_or_fn_value(inner, generics)));
    }
    generics.params.iter().any(|param| {
        let syn::GenericParam::Type(tp) = param else { return false };
        tp.ident == seg.ident && tp.bounds.iter().any(bound_is_fn_family)
    })
}

/// Whether `bound` names `Fn`, `FnMut`, or `FnOnce`.
fn bound_is_fn_family(bound: &syn::TypeParamBound) -> bool {
    let syn::TypeParamBound::Trait(t) = bound else { return false };
    t.path.segments.last().is_some_and(|seg| matches!(seg.ident.to_string().as_str(), "Fn" | "FnMut" | "FnOnce"))
}

/// One recordable parameter's span field declaration: `lid.param.<name> =
/// field::Empty,`, reserved at span creation the same way `lid.outcome` is.
fn param_field_decl((ident, _ty): &(Ident, syn::Type)) -> TokenStream {
    quote! { lid.param.#ident = ::lid_rs::__private::tracing::field::Empty, }
}

/// The span `param_record_call`'s own call is attributed to: the parameter's
/// own declared type, where it can be named, or its identifier, for an
/// argument-position `impl Trait` parameter whose type cannot be named at
/// all (measured, "Facts", above). Tested with `matches!`, not a `match`
/// naming one variant and a wildcard for the rest: `syn::Type` is
/// non-exhaustive, and this workspace denies `wildcard_enum_match_arm`
/// (`Cargo.toml`, `[workspace.lints.clippy]`) — measured, "Facts", above,
/// the same idiom `is_closure_or_fn_value`'s own `matches!(ty,
/// syn::Type::BareFn(_))` already uses. `ty.span()` needs
/// `syn::spanned::Spanned` in scope, imported locally in this fn's own body
/// rather than at the file's top: no other fn in this file spans a
/// `syn::Type` directly.
fn param_record_span(ident: &Ident, ty: &syn::Type) -> proc_macro2::Span {
    use syn::spanned::Spanned;
    if matches!(ty, syn::Type::ImplTrait(_)) {
        ident.span()
    } else {
        ty.span()
    }
}

/// One recordable parameter's recording call, run once right after the span
/// opens: `::lid_rs::__private::record_param(&__lid_span, "lid.param.<name>",
/// &<name>)`, spanned by `param_record_span` so an unsatisfied `Traceable`
/// bound is reported at the parameter, not at `#[implements]`'s own
/// attribute line — the reference spike's own, plainer form did the latter
/// (measured, "Facts", above).
fn param_record_call((ident, ty): &(Ident, syn::Type)) -> TokenStream {
    let field = format!("lid.param.{ident}");
    let span = param_record_span(ident, ty);
    quote_spanned! {span=>
        ::lid_rs::__private::record_param(&__lid_span, #field, &#ident);
    }
}

/// The two token groups a slice of recordable parameters contributes to a
/// span's construction, each already joined into one stream: their
/// `field::Empty` declarations for `span!`'s own argument list (`span_around`
/// and `async_span_around` splice this once, with no repetition operator of
/// their own), and their `record_param` calls to run once the span exists.
fn param_record_tokens(recorded_params: &[(Ident, syn::Type)]) -> (TokenStream, TokenStream) {
    let fields = recorded_params.iter().map(param_field_decl).collect();
    let records = recorded_params.iter().map(param_record_call).collect();
    (fields, records)
}

/// Cites a fn: the runtime observation around its body, one registration per
/// spec at the top of it, and the doc lines — uniform for free fns and
/// methods, since `impl` blocks admit no free consts but every fn body admits
/// items.
///
/// Its first act is [`refuse_async`], so a signature that cannot be wrapped is
/// an error at `citation`'s `?` rather than a wrapping that has already
/// happened. [`observed`] is called, and its wrapped block assigned, before
/// [`mark_statements`] runs: it reads the covered-parameter set from the
/// original signature, before any mark is stripped (`lid-rs-macros/src/lld.md`,
/// "Amendment 2026-09-27 (the parameter bound)").
fn cite_fn(mut f: ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<TokenStream> {
    refuse_async(&f.sig, verb)?;
    let item_expr = item_path_expr(&f.sig.ident);
    f.block = Box::new(observed(&f, paths, verb)?);
    let marks = mark_statements(&mut f, verb, &item_expr)?;
    for path in paths {
        let registration = edge_registration(verb, path, &item_expr);
        f.block.stmts.insert(0, parse_quote!(#registration));
    }
    for statement in marks {
        f.block.stmts.insert(0, parse_quote!(#statement));
    }
    f.attrs.extend(doc_attrs(&f.sig.ident, verb, paths));
    Ok(f.into_token_stream())
}

/// The body a cited fn runs under: a span for the code that keeps a claim, a
/// capture for the test that observes one (README §6.4).
///
/// One decision, over the verb and whether the signature is `async`: an
/// `#[implements]`-cited `async fn` gets [`async_span_around`], which
/// instruments its future; a synchronous one gets [`span_around`], which holds
/// the span's guard inline around the body; a `#[validates]`-cited fn gets
/// [`capture_around`], its `async` case already refused by [`refuse_async`]
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)"). Each arm is
/// the one call and nothing else: the covered-parameter set is read inside
/// [`span_around`]/[`async_span_around`] themselves, not computed here and
/// passed down — an arm that also computed it would be a second decision,
/// which the shape pass reads correctly as a leaf's own violation of F2
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
/// bound)"). This is also why this fn, and the three it dispatches to, now
/// answer a `syn::Result`.
fn observed(f: &ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<Block> {
    match (verb, f.sig.asyncness.is_some()) {
        (Verb::Implements, true) => async_span_around(&f.sig, &f.attrs, paths, &f.block),
        (Verb::Implements, false) => span_around(&f.sig, &f.attrs, paths, &f.block),
        (Verb::Validates, _) => capture_around(paths, &f.block),
    }
}

/// `#[implements]`'s span for a synchronous fn: one decision,
/// [`unrecorded_return`]'s answer for the fn's written return type, over two
/// leaf arms — [`span_around_unrecorded`] for a return type that names `impl`
/// or `!` anywhere, [`span_around_recorded`] for every other return type.
/// `attrs` is read only by the recorded arm (the error bound's own
/// exemption), so it passes through unread here.
fn span_around(sig: &syn::Signature, attrs: &[Attribute], paths: &[Path], body: &Block) -> syn::Result<Block> {
    if unrecorded_return(&sig.output) {
        span_around_unrecorded(sig, paths, body)
    } else {
        span_around_recorded(sig, attrs, paths, body)
    }
}

/// Whether a fn's written return type routes its span to the unrecorded arm:
/// [`unascribable`] (reused unchanged from the async return edge). A fn
/// declaring no return type at all (`syn::ReturnType::Default`) names no
/// `impl` and no `!`, so it always routes to the recorded arm.
fn unrecorded_return(output: &syn::ReturnType) -> bool {
    match output {
        syn::ReturnType::Type(_, ty) => unascribable(ty),
        syn::ReturnType::Default => false,
    }
}

/// A fn's written return type, as tokens a closure's return-type position or
/// an outer `let` binding's ascription can name — `()` for a fn declaring
/// none.
fn return_type_tokens(output: &syn::ReturnType) -> proc_macro2::TokenStream {
    match output {
        syn::ReturnType::Type(_, ty) => ty.to_token_stream(),
        syn::ReturnType::Default => quote! { () },
    }
}

/// `#[implements]`'s span for a synchronous fn whose return type
/// [`unrecorded_return`] excludes: `target = "lid"`, the cited claims, and
/// `lid.outcome` reserved as `field::Empty` and left that way — today's
/// mechanism, unchanged.
///
/// The claims are joined with `lid_rs::validate::SEPARATOR` rather than a
/// character written here, because the split at the other end is
/// `lid_rs::validate::cited_claims` and a second spelling is a silent empty
/// join rather than a compile error.
///
/// The join is written *inside* the `span!` invocation and not bound to a local
/// above it, so that it is evaluated only when the callsite is enabled.
/// `tracing` skips a disabled callsite's field expressions; a `let` above the
/// macro is a `String` allocated on every call of every cited fn in the
/// workspace, subscriber or no subscriber, which is a cost README §6.7's
/// production story cannot carry.
///
/// `lid.outcome` is reserved with `field::Empty` and recorded by a `Returned`
/// guard on drop, so a body that unwinds leaves it absent — which is what
/// `lid_rs::validate::no_panics` reads.
///
/// Reads the parameter bound's covered-parameter set, with
/// [`recordable_params`], from the whole signature it is given rather than
/// the bare identifier it used to take — reading before [`mark_statements`]
/// strips any mark, the same idiom the mark vocabulary already established.
/// That read is this fn's first statement and its `?` is this fn's only
/// fallible point, which is why it answers a `syn::Result<Block>`, not a bare
/// `Block`: computing that set in [`observed`]'s arm and passing it down
/// would make that arm two statements, which the shape pass reads as a
/// second decision, not a leaf (`lid-rs-macros/src/lld.md`, "Amendment
/// 2026-09-27 (the parameter bound)"). The covered set's `lid.param.<name>`
/// field declarations are spliced into `span!`'s argument list, right after
/// `lid.outcome`, and its recording calls run once, right after the span
/// opens.
fn span_around_unrecorded(sig: &syn::Signature, paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    Ok(parse_quote!({
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_entered = __lid_span.enter();
        let __lid_returned = ::lid_rs::validate::Returned::of(&__lid_span);
        #body
    }))
}

/// `#[implements]`'s span for a synchronous fn whose return type
/// [`unrecorded_return`] does not exclude: the same span as
/// [`span_around_unrecorded`], but `lid.outcome` closes naming a real value.
/// The body runs inside a closure whose return type is ascribed to the fn's
/// declared return type, the pinning a diverging body otherwise loses,
/// passed through `lid_rs::__private::call_once` — a generic `FnOnce` call the
/// closure kind is pinned to, needed because a bare `(move || -> #ty #body)()`
/// fails to compile for a return type an elided lifetime ties to a mutable
/// capture (Decisions, `lid-rs/src/validate/lld.md`, "Amendment 2026-09-27
/// (the outcome value)"). The three-tier probe reads
/// `lid.outcome` from the closure's returned value, written directly at this
/// citation site, and `record_outcome` writes it, handing the value back so
/// it can stand in this block's tail position. The `use` that brings
/// `OutcomeDescribe` into scope for the one call it enables is nested in its
/// own block expression, not a top-level statement needing
/// `#[allow(unused_imports)]`.
///
/// Reads the error bound's own exemption from `attrs`, with
/// [`fn_carries_untyped_error`], before [`mark_statements`] strips it — the
/// same idiom the parameter bound already established for the
/// covered-parameter set. The bound's check ([`error_bound_check_tokens`])
/// is spliced in right after `__lid_value` is bound, spanned on the fn's
/// own identifier (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-28 (the
/// error bound)").
fn span_around_recorded(sig: &syn::Signature, attrs: &[Attribute], paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    let ty = return_type_tokens(&sig.output);
    let error_bound_check = error_bound_check_tokens(sig.ident.span(), attrs);
    Ok(parse_quote!({
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_entered = __lid_span.enter();
        let __lid_value: #ty = ::lid_rs::__private::call_once(move || -> #ty #body);
        #error_bound_check
        let __lid_description = {
            use ::lid_rs::__private::OutcomeDescribe as _;
            (&&&::lid_rs::__private::OutcomeProbe(&__lid_value)).describe()
        };
        drop(__lid_entered);
        ::lid_rs::__private::record_outcome(&__lid_span, __lid_description, __lid_value)
    }))
}

/// `#[implements]`'s span for an `async fn`: one decision,
/// [`unrecorded_return`]'s answer for the fn's written return type, over two
/// leaf arms — [`async_span_around_unrecorded`] for a return type that names
/// `impl` or `!` anywhere, [`async_span_around_recorded`] for every other
/// return type.
fn async_span_around(sig: &syn::Signature, attrs: &[Attribute], paths: &[Path], body: &Block) -> syn::Result<Block> {
    if unrecorded_return(&sig.output) {
        async_span_around_unrecorded(sig, paths, body)
    } else {
        async_span_around_recorded(sig, attrs, paths, body)
    }
}

/// `#[implements]`'s span for an `async fn` whose return type
/// [`unrecorded_return`] excludes: the span [`span_around_unrecorded`] opens
/// for a synchronous one — the same target, level, name, `lid.claims` and
/// `lid.outcome` — entered only while the fn's future is polled or dropped.
/// Today's mechanism, unchanged.
///
/// The body is wrapped in `async move { .. }` and instrumented through
/// `tracing::Instrument`, never by an entered guard held across its `.await`s,
/// which would attribute every future polled in the interval to the cited
/// claim; the `Returned` guard sits inside that inner future, so it drops with
/// it. It takes the whole signature rather than the name alone because the
/// wrapped block needs the declared return type back as well
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").
///
/// Reads the parameter bound's covered-parameter set itself, with
/// [`recordable_params`], the same way [`span_around_unrecorded`] does — from
/// the whole signature, as this fn's first, only-fallible statement, which is
/// why it answers a `syn::Result<Block>` rather than a bare `Block`
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
/// bound)"). Its `lid.param.<name>` fields are spliced into `span!`'s
/// argument list, and its recording calls run once, right after the span
/// opens and one line before the `async move` block that would otherwise move
/// a covered parameter's value away from them. Nothing in an `async fn`'s
/// body runs before its returned future is first polled, so those calls run
/// once, during that first poll, never once per poll.
fn async_span_around_unrecorded(sig: &syn::Signature, paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let fake_return_edge = fake_return_edge(&sig.output);
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    Ok(parse_quote! {{
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_inner = __lid_span.clone();
        ::lid_rs::__private::tracing::Instrument::instrument(
            async move {
                #fake_return_edge
                let __lid_returned = ::lid_rs::validate::Returned::of(&__lid_inner);
                #body
            },
            __lid_span,
        )
        .await
    }})
}

/// `#[implements]`'s span for an `async fn` whose return type
/// [`unrecorded_return`] does not exclude: the same span as
/// [`async_span_around_unrecorded`], but `lid.outcome` closes naming a real
/// value. The span is cloned before the `.await`, since the original is
/// needed again afterward for `record_outcome`'s call; [`fake_return_edge`]
/// still pins the inner `async move` block's inferred type, and the outer
/// `let` binding that receives the awaited value is ascribed a second time.
/// Needs no `lid_rs::__private::call_once`: an `async move` block is not a
/// closure — it owns its captures and has no closure kind to infer — so a
/// borrowing return type compiles under the plain `async move { .. }.await`
/// (Facts, `lid-rs/src/validate/lld.md`, "Amendment 2026-09-27 (the outcome
/// value)"). The same nested-block `use` carries the recorded arm here too.
///
/// Reads the error bound's own exemption from `attrs`, the same way
/// [`span_around_recorded`] does, and splices its check in right after
/// `__lid_value` is bound — textually after the `.await`. The check is a
/// compile-time obligation, not a runtime call: rustc proves it once, over
/// the generated body's declared and resolved types, before any of it
/// executes, so its position relative to `.await` has no effect on whether
/// a call that panics or is dropped while suspended — and so never reaches
/// this statement at runtime — compiles (`lid-rs-macros/src/lld.md`,
/// "Amendment 2026-09-28 (the error bound)", "Old-arm guards").
fn async_span_around_recorded(sig: &syn::Signature, attrs: &[Attribute], paths: &[Path], body: &Block) -> syn::Result<Block> {
    let recorded_params = recordable_params(sig)?;
    let name = sig.ident.to_string();
    let fake_return_edge = fake_return_edge(&sig.output);
    let (param_fields, param_records) = param_record_tokens(&recorded_params);
    let ty = return_type_tokens(&sig.output);
    let error_bound_check = error_bound_check_tokens(sig.ident.span(), attrs);
    Ok(parse_quote! {{
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
            #param_fields
        );
        #param_records
        let __lid_inner = __lid_span.clone();
        let __lid_value: #ty = ::lid_rs::__private::tracing::Instrument::instrument(
            async move {
                #fake_return_edge
                #body
            },
            __lid_inner,
        )
        .await;
        #error_bound_check
        let __lid_description = {
            use ::lid_rs::__private::OutcomeDescribe as _;
            (&&&::lid_rs::__private::OutcomeProbe(&__lid_value)).describe()
        };
        ::lid_rs::__private::record_outcome(&__lid_span, __lid_description, __lid_value)
    }})
}

/// The typed return edge an `async fn`'s wrapped body needs: `if false {
/// return ::lid_rs::__private::never::<T>(); }` for a written return type `T`
/// that names no `impl` and contains no `!`, and no tokens at all otherwise.
///
/// Wrapping the body in `async move { .. }` lets the block infer its output
/// from its own tail and early `return`s, discarding the declared type; the
/// edge, never run, hands that type back, so a return coerced to it — a
/// concrete error returned as `Box<dyn Error>` — still type-checks. A fn with
/// no `->` returns `()` on every exit and has nothing to coerce, and a type
/// [`unascribable`] answers `true` for cannot be written in `never`'s
/// turbofish at all, so both get no edge: one decision, two outcomes, both
/// `syn::ReturnType` variants named so that no arm is a wildcard
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").
fn fake_return_edge(output: &syn::ReturnType) -> proc_macro2::TokenStream {
    match output {
        syn::ReturnType::Type(_, ty) if !unascribable(ty) => quote! {
            if false {
                return ::lid_rs::__private::never::<#ty>();
            }
        },
        syn::ReturnType::Type(..) | syn::ReturnType::Default => proc_macro2::TokenStream::new(),
    }
}

/// Whether a return type cannot be named in `never`'s turbofish: its tokens,
/// rendered to a string once, hold the word `impl` anywhere, or a `!` anywhere.
///
/// `never::<impl Trait>()` names an opaque type outside the fn that returns it
/// (`E0562`), and `never::<!>()` is `E0658`; a type macro, `t!()`, carries a
/// `!` of its own and may expand to either, which no scan of its unexpanded
/// tokens can see. Words are split on every character that is neither
/// alphanumeric nor `_`, so no `syn::Type` match — and no wildcard arm over
/// it — is needed (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25
/// (async)").
fn unascribable(ty: &syn::Type) -> bool {
    let text = ty.to_token_stream().to_string();
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .any(|word| word == "impl")
        || text.contains('!')
}

/// `#[validates]`'s capture: the test's body run under a fresh subscriber, what
/// checks 23 and 24 make of it printed, and any unwind resumed so the test
/// still fails on its own assertion.
///
/// The printing is here and not in `report`, which answers a `String` so that a
/// validator can read it. The findings do not fail the test: the ramp arrives
/// at `Ramp::Warn` (`lid-rs/src/validate/lld.md`, Deferred 8).
///
/// Unchanged from before the parameter bound except its own return type,
/// always `Ok`: a `#[validates]`-cited fn records no parameter, so
/// [`observed`]'s own `Validates` arm is this call alone, with no wrapping of
/// its own needed, the same reason neither `Implements` arm needs one either
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-27 (the parameter
/// bound)").
fn capture_around(paths: &[Path], body: &Block) -> syn::Result<Block> {
    Ok(parse_quote!({
        let (__lid_trace, __lid_done) =
            ::lid_rs::validate::captured(|| #body);
        let __lid_report = ::lid_rs::validate::report(
            &__lid_trace,
            &[#(<#paths as ::lid_rs::Spec>::NAME),*],
        );
        if !__lid_report.is_empty() {
            ::std::eprintln!("{}", __lid_report);
        }
        match __lid_done {
            ::core::result::Result::Ok(__lid_answer) => __lid_answer,
            ::core::result::Result::Err(__lid_panic) => {
                ::std::panic::resume_unwind(__lid_panic)
            }
        }
    }))
}

/// Cites a struct: doc lines on the item, sibling registrations after it,
/// which is legal at the module scope where struct items live.
fn cite_struct(mut s: ItemStruct, paths: &[Path], verb: &Verb) -> TokenStream {
    s.attrs.extend(doc_attrs(&s.ident, verb, paths));
    let registrations = sibling_registrations(&s.ident, paths, verb);
    let item = s.into_token_stream();
    quote!(#item #(#registrations)*)
}

/// Cites an enum: doc lines on the item, sibling registrations after it.
fn cite_enum(mut e: ItemEnum, paths: &[Path], verb: &Verb) -> TokenStream {
    e.attrs.extend(doc_attrs(&e.ident, verb, paths));
    let registrations = sibling_registrations(&e.ident, paths, verb);
    let item = e.into_token_stream();
    quote!(#item #(#registrations)*)
}

/// The per-spec registrations emitted as siblings of a non-fn item.
fn sibling_registrations(ident: &syn::Ident, paths: &[Path], verb: &Verb) -> Vec<TokenStream> {
    let item_expr = item_path_expr(ident);
    paths
        .iter()
        .map(|p| edge_registration(verb, p, &item_expr))
        .collect()
}

/// Expands `implements_module!`: edges whose item is the enclosing module.
pub fn implements_module(input: TokenStream) -> syn::Result<TokenStream> {
    let paths = parse_spec_paths(input)?;
    let item_expr = quote!(module_path!());
    let registrations = paths
        .iter()
        .map(|p| edge_registration(&Verb::Implements, p, &item_expr));
    Ok(quote!(#(#registrations)*))
}

/// Expands `#[flow]` and `#[leaf]`: the whole expansion of both pins.
///
/// A pin is a mark `lid-rs-shape` reads from source, never from an expansion,
/// so the item's tokens are emitted unchanged and never parsed — what the
/// compiler sees is what the author wrote. Neither pin takes arguments: a
/// non-empty `args` is an error spanned on the arguments, because nothing reads
/// them and an argument accepted and ignored is a mark whose meaning the next
/// reader has to guess (`lid-rs-macros/src/lld.md`, "The shape pins").
pub fn passthrough_pin(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    if !args.is_empty() {
        return Err(syn::Error::new_spanned(
            args,
            "lid-rs: `#[flow]` and `#[leaf]` take no arguments",
        ));
    }
    Ok(item)
}

/// Expands `#[spec("FOREIGN-ID")]`: re-emits the struct with a doc alias so
/// the foreign ID stays greppable and rustdoc-searchable.
pub fn foreign_key(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let id: LitStr = syn::parse2(args)
        .map_err(|e| syn::Error::new(e.span(), "lid-rs: expected a single foreign-ID string literal"))?;
    let mut item: DeriveInput = syn::parse2(item)?;
    item.attrs.push(parse_quote!(#[doc(alias = #id)]));
    Ok(item.into_token_stream())
}

/// Parses a citation argument list: one or more plain, non-generic paths.
fn parse_spec_paths(args: TokenStream) -> syn::Result<Vec<Path>> {
    let span = proc_macro2::Span::call_site();
    let paths: Punctuated<Path, Token![,]> =
        Punctuated::parse_terminated.parse2(args).map_err(|e| {
            syn::Error::new(e.span(), "lid-rs: expected a comma-separated list of spec paths")
        })?;
    if paths.is_empty() {
        return Err(syn::Error::new(
            span,
            "lid-rs: cite at least one spec, or remove the attribute",
        ));
    }
    paths.iter().try_for_each(ensure_plain_path)?;
    Ok(paths.into_iter().collect())
}

/// Rejects path segments carrying generic arguments.
fn ensure_plain_path(path: &Path) -> syn::Result<()> {
    if path.segments.iter().any(|s| !s.arguments.is_none()) {
        return Err(syn::Error::new_spanned(
            path,
            "lid-rs: spec paths are plain paths — a claim type takes no generic arguments",
        ));
    }
    Ok(())
}

/// Renders a path for the doc line, joining segments the way it was written.
fn render_path(path: &Path) -> String {
    let joined = path
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::");
    if path.leading_colon.is_some() {
        format!("::{joined}")
    } else {
        joined
    }
}

/// Builds the appended doc lines: one paragraph break, then one line per spec.
///
/// Spanned on the decorated item's own identifier rather than the macro's call
/// site: a doc attribute spanned at the call site (what `parse_quote!` would
/// produce) turns rustdoc's broken-link check off for the whole item it
/// decorates, hand-written prose included (`lid-rs-macros/src/lld.md`,
/// "Doc-line spans").
fn doc_attrs(ident: &Ident, verb: &Verb, paths: &[Path]) -> Vec<Attribute> {
    let span = ident.span();
    let mut attrs: Vec<Attribute> = vec![parse_quote_spanned!(span=> #[doc = ""])];
    for path in paths {
        let line = format!("{} [`{}`].", verb.doc_word(), render_path(path));
        attrs.push(parse_quote_spanned!(span=> #[doc = #line]));
    }
    attrs
}

/// The `concat!(module_path!(), "::", ident)` expression naming a cited item.
fn item_path_expr(ident: &syn::Ident) -> TokenStream {
    let name = ident.to_string();
    quote!(concat!(module_path!(), "::", #name))
}

/// One registration in the contract form from `docs/intent/registry/lld.md`.
fn edge_registration(verb: &Verb, path: &Path, item_expr: &TokenStream) -> TokenStream {
    let slice = verb.slice();
    quote! {
        const _: () = {
            #[allow(missing_docs, clippy::missing_docs_in_private_items)]
            #[::lid_rs::__private::linkme::distributed_slice(#slice)]
            #[linkme(crate = ::lid_rs::__private::linkme)]
            static EDGE: ::lid_rs::Edge = ::lid_rs::Edge {
                spec: <#path as ::lid_rs::Spec>::NAME,
                item: #item_expr,
                file: file!(),
                line: line!(),
            };
        };
    }
}
