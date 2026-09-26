//! Expansion logic for the citation macros. The emitted forms are specified
//! by `docs/intent/registry/lld.md` (the expansion contract) and pinned by
//! `lid-rs`'s registry-content tests.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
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
    let registrations = data.variants.iter().map(|v| outcome_registration(ident, &v.ident));
    Ok(quote! {
        #[automatically_derived]
        impl ::lid_rs::outcome::Outcome for #ident {
            const NAME: &'static str = concat!(module_path!(), "::", stringify!(#ident));
        }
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

/// Cites a fn: the runtime observation around its body, one registration per
/// spec at the top of it, and the doc lines — uniform for free fns and
/// methods, since `impl` blocks admit no free consts but every fn body admits
/// items.
///
/// Its first act is [`refuse_async`], so a signature that cannot be wrapped is
/// an error at `citation`'s `?` rather than a wrapping that has already
/// happened.
fn cite_fn(mut f: ItemFn, paths: &[Path], verb: &Verb) -> syn::Result<TokenStream> {
    refuse_async(&f.sig, verb)?;
    let item_expr = item_path_expr(&f.sig.ident);
    f.block = Box::new(observed(&f, paths, verb));
    for path in paths {
        let registration = edge_registration(verb, path, &item_expr);
        f.block.stmts.insert(0, parse_quote!(#registration));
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
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").
fn observed(f: &ItemFn, paths: &[Path], verb: &Verb) -> Block {
    match (verb, f.sig.asyncness.is_some()) {
        (Verb::Implements, true) => async_span_around(&f.sig, paths, &f.block),
        (Verb::Implements, false) => span_around(&f.sig.ident, paths, &f.block),
        (Verb::Validates, _) => capture_around(paths, &f.block),
    }
}

/// `#[implements]`'s span: `target = "lid"`, the cited claims, and the outcome
/// recorded on the way out.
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
/// `lid_rs::validate::no_panics` reads. It records `()` and not the value: a
/// rendering of the returned value needs a bound on the return type that this
/// workspace's 549 citation sites do not carry, and that is deferred with the
/// `Traceable` recording method.
fn span_around(ident: &Ident, paths: &[Path], body: &Block) -> Block {
    let name = ident.to_string();
    parse_quote!({
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
        );
        let __lid_entered = __lid_span.enter();
        let __lid_returned = ::lid_rs::validate::Returned::of(&__lid_span);
        #body
    })
}

/// `#[implements]`'s span for an `async fn`: the span [`span_around`] opens for
/// a synchronous one — the same target, level, name, `lid.claims` and
/// `lid.outcome` — entered only while the fn's future is polled or dropped.
///
/// The body is wrapped in `async move { .. }` and instrumented through
/// `tracing::Instrument`, never by an entered guard held across its `.await`s,
/// which would attribute every future polled in the interval to the cited
/// claim; the `Returned` guard sits inside that inner future, so it drops with
/// it. It takes the whole signature rather than the name alone because the
/// wrapped block needs the declared return type back as well
/// (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").
fn async_span_around(sig: &syn::Signature, paths: &[Path], body: &Block) -> Block {
    let name = sig.ident.to_string();
    let fake_return_edge = fake_return_edge(&sig.output);
    parse_quote! {{
        let __lid_span = ::lid_rs::__private::tracing::span!(
            target: ::lid_rs::validate::TARGET,
            ::lid_rs::validate::SPAN_LEVEL,
            #name,
            lid.claims = [#(<#paths as ::lid_rs::Spec>::NAME),*]
                .join(&::lid_rs::validate::SEPARATOR.to_string())
                .as_str(),
            lid.outcome = ::lid_rs::__private::tracing::field::Empty,
        );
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
    }}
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
fn capture_around(paths: &[Path], body: &Block) -> Block {
    parse_quote!({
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
    })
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
