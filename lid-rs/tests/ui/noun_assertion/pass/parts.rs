//! What `derive(Traceable)` emits for every kind of target it admits: a
//! struct, an enum, and a struct whose only generic parameter is a lifetime.
//!
//! `assert_noun` bounds its parameter on `Noun` alone, and `Noun` is declared
//! `Noun: Traceable + Declared` (`lid-rs/src/vocab/mod.rs:61`), so the one bound
//! holds the emission to all three impls at once: a derive that left out the
//! `Traceable` impl, the seal, or `Noun` itself fails to compile at a call
//! below. One target of each admitted kind is called, so a derive that emitted
//! the impls for a struct but not an enum, or that dropped the lifetime from
//! the impl's generics, fails here rather than passing on a struct alone.
//!
//! The three types are declared inside `inner`, one module below the crate
//! root, so each type's module path is observably longer than its identifier.
//! That is what lets the `assert_eq!`s in `fn main()` — which trybuild runs, so
//! this fixture asserts the emission's content and not merely that it compiled
//! — tell a bare identifier from a path: a derive that recorded `inner::Username`
//! or the full module path fails the first of them rather than agreeing by
//! accident, and one that recorded `Section<'a>` fails the third.

mod inner {
    /// A plain struct: the admitted target with no generic parameter.
    #[derive(lid_rs::Traceable)]
    pub struct Username;

    /// An enum, in two variants: the admitted target no struct-only derive
    /// would reach.
    #[derive(lid_rs::Traceable)]
    pub enum Level {
        /// The first variant.
        Info,
        /// The second variant.
        Warn,
    }

    /// A struct whose one generic parameter is a lifetime: admitted, and its
    /// recorded name carries no lifetime list.
    #[derive(lid_rs::Traceable)]
    pub struct Section<'a>(&'a str);
}

/// Compiles only for a type implementing `Noun`, and so — through its
/// supertraits — `Traceable` and the seal `Declared` as well.
fn assert_noun<T: lid_rs::Noun>() {}

fn main() {
    // Each admitted kind carries all three impls.
    assert_noun::<inner::Username>();
    assert_noun::<inner::Level>();
    assert_noun::<inner::Section<'_>>();

    // Each recorded name is the bare identifier: no `inner::`, no module path,
    // and for the lifetime-generic struct, no lifetime list.
    assert_eq!(<inner::Username as lid_rs::Traceable>::NOUN, "Username");
    assert_eq!(<inner::Level as lid_rs::Traceable>::NOUN, "Level");
    assert_eq!(<inner::Section<'_> as lid_rs::Traceable>::NOUN, "Section");
}
