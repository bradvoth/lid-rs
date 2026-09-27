#![doc = include_str!("lld.md")]
use lid_rs::{implements, leaf};

/// The recording trait: what a type is recorded under when a span carries it.
///
/// It is not the predicate a claim's noun is checked against. Rule V's
/// primitives carry it (`README.md:513-516`), so a bound on this trait accepts
/// `String`, `u32` and `bool` — text with no policy — which is the whole reason
/// identity is a second trait, [`Noun`], and this one only says how a recorded
/// value is named.
///
/// Its recording surface is `record`, a provided method defaulting to
/// `Self::NOUN`, and `RECORDED`, a provided const. Both are additive: the 76
/// `derive(Traceable)` sites and the hand impls elsewhere in this crate need no
/// edit. `lid-rs/src/vocab/lld.md`, 'Amendment 2026-09-26 (recording),' states
/// the family-by-family convention every non-default impl follows.
pub trait Traceable {
    /// The name this type is recorded under: the type's own spelling.
    ///
    /// Data on every impl, and uncited. A claim whose only implementer is data
    /// is true from the skeleton onward, so no test of it could be red before a
    /// leaf exists (`cargo-lid-rs/src/phase/mod.rs:912-919`) — the claims about
    /// what a type records are cited on [`noun_of`], which reads this.
    const NOUN: &'static str;

    /// Writes what a value of this type records into `f`.
    ///
    /// The default writes [`NOUN`](Traceable::NOUN) and nothing of the value,
    /// so a type with no rendering of its own is recorded by name alone. A
    /// plain formatter method, so that no `tracing` type enters the trait's
    /// signature. The claims about what each family records are cited on
    /// [`recorded`], which reads this, and not on the trait or its impls.
    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", Self::NOUN)
    }

    /// Whether a value of this type is recorded at all: provided `true`.
    ///
    /// The switch `#[trace(skip)]` turns off on the type it marks, and the one
    /// a `#[trace(fields(...))]` selection and a span's emission consult to
    /// leave a value of that type absent. Every forwarding impl's own `RECORDED`
    /// (Amendment 2026-09-26, recorded forwarding) reads this constant through
    /// its own type parameter to compute its answer, and [`is_recorded`] reads
    /// it directly, carrying the claim about what the default itself answers.
    const RECORDED: bool = true;
}

/// The seal: implementing it is the deliberate act that makes a type eligible
/// to be a [`Noun`].
///
/// Hidden from the documented surface and re-exported at
/// `lid_rs::__private::Declared`, because a derive expanding inside a
/// consumer's crate must be able to name it while nothing a reader browses
/// points at it. Public rather than `pub(crate)`, because a crate-local seal
/// would make the derive work only inside `lid-rs`.
///
/// What it guarantees is deliberateness and not impossibility: `impl Noun` for
/// a type carrying no seal is refused by an error naming this trait, and a
/// hand-written `impl Declared` followed by `impl Noun` compiles. The second is
/// a decision a consumer can take, not an accident one can fall into.
#[doc(hidden)]
pub trait Declared {}

/// What a claim may name: a type that both records ([`Traceable`]) and carries
/// the hidden seal `Declared`.
///
/// Empty, and implemented item by item — by hand, or by `derive(Traceable)`
/// once the other half of this design lands. There is no blanket
/// implementation, so the supertrait list is what refuses a primitive and what
/// names the missing seal when only one of the two was written.
///
/// The shaped message is this slice's to own: a claim naming an ordinary type
/// is the common failure, and a bare unsatisfied trait bound would leave its
/// author reading about a trait they have never heard of.
///
/// The seal is named in backticks above and not linked, as this slice's claims
/// name it: it is `#[doc(hidden)]`, so a link from a rendered page would point
/// at a page that is not rendered.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a vocabulary noun: a claim may name only a type carrying `derive(Traceable)`"
)]
pub trait Noun: Traceable + Declared {}

// The three claims cited here are kept by the trait declarations above and by
// the supertrait list, and `#[implements]` applies to a fn, a struct or an enum
// and to nothing else (`lid-rs-macros/src/expand.rs:205-222`). So the module
// holding them is cited by containment, as the registry slice's enumeration
// claim is (`lid-rs/src/registry/mod.rs:54`).
lid_rs::implements_module!(
    spec::NoPrimitiveIsANoun,
    spec::TheNounRefusalNamesTheTypeAsNotAVocabularyNoun,
    spec::AHandDeclaredTypeIsANoun,
);

/// One [`Traceable`] impl per primitive named, each recorded under that type's
/// own identifier, each recording a value as its own unquoted text, and none of
/// them carrying the seal.
///
/// A macro over the list rather than sixteen hand-written impls: rule V's list
/// is one decision (`README.md:513-516`), and sixteen copies of it are sixteen
/// chances to disagree. The recorded name is the identifier, which is the only
/// spelling `u8` has — the convention for a *derived* noun's name is the other
/// half's to settle. `String` and `&str`, the rest of rule V's list, are written
/// out below: they record a value quoted, which none of these does.
macro_rules! records_its_own_spelling {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl Traceable for $ty {
                const NOUN: &'static str = stringify!($ty);

                fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    core::fmt::Display::fmt(self, f)
                }
            }
        )+
    };
}

records_its_own_spelling!(
    bool, char, u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32, f64,
);

// ---- Text, quoted: rule V's two string primitives, and the path types --------

/// The one primitive of rule V's list whose spelling is not a single
/// identifier, recorded as the list writes it (`README.md:513-516`).
///
/// Outside the macro because `stringify!` over a reference type reproduces a
/// token sequence rather than the source spelling, and this const is what a
/// test of a primitive's recorded name compares against. A value records
/// quoted, as `String`'s does.
impl Traceable for &str {
    const NOUN: &'static str = "&str";

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(self, f)
    }
}

/// Rule V's owned string, recorded under `String` and recording a value
/// quoted.
///
/// Beside `&str` rather than in the macro over the other primitives, because
/// its value records quoted and theirs do not.
impl Traceable for String {
    const NOUN: &'static str = "String";

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(self, f)
    }
}

/// A borrowed path, recording its value quoted, as `String` does.
impl Traceable for std::path::Path {
    const NOUN: &'static str = "Path";

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(self, f)
    }
}

/// An owned path, recording its value quoted, as `Path` does.
impl Traceable for std::path::PathBuf {
    const NOUN: &'static str = "PathBuf";

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(self, f)
    }
}

/// A borrowed platform string, recording its value quoted, as `String` does.
impl Traceable for std::ffi::OsStr {
    const NOUN: &'static str = "OsStr";

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Debug::fmt(self, f)
    }
}

// ---- Forwarding: a reference or a smart pointer records what it points at ----

/// A shared reference: recorded under the referenced type's name, recording
/// what the referenced value records.
///
/// `&str` keeps its own impl above without overlapping this one: `str` carries
/// no [`Traceable`] impl, so this impl's bound is never met for `T = str`.
impl<T: Traceable + ?Sized> Traceable for &T {
    const NOUN: &'static str = T::NOUN;
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        (**self).record(f)
    }
}

/// A mutable reference, read immutably: recorded under the referenced type's
/// name, recording what the referenced value records.
impl<T: Traceable + ?Sized> Traceable for &mut T {
    const NOUN: &'static str = T::NOUN;
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        (**self).record(f)
    }
}

/// A box: recorded under the boxed type's name, recording what the boxed value
/// records.
impl<T: Traceable + ?Sized> Traceable for Box<T> {
    const NOUN: &'static str = T::NOUN;
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        (**self).record(f)
    }
}

/// A shared pointer: recorded under the shared type's name, recording what the
/// shared value records.
impl<T: Traceable + ?Sized> Traceable for std::sync::Arc<T> {
    const NOUN: &'static str = T::NOUN;
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        (**self).record(f)
    }
}

// ---- Bounded summaries: a collection records its length, never its elements --

/// A vector, recording `[{len} × {Noun}]` of its element type.
impl<T: Traceable> Traceable for Vec<T> {
    const NOUN: &'static str = "Vec";
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "[{} × {}]", self.len(), T::NOUN)
    }
}

/// A slice, recording `[{len} × {Noun}]` of its element type; a borrowed slice
/// is recorded through the shared-reference impl above.
impl<T: Traceable> Traceable for [T] {
    const NOUN: &'static str = "[T]";
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "[{} × {}]", self.len(), T::NOUN)
    }
}

/// An ordered set, recording `[{len} × {Noun}]` of its element type.
impl<T: Traceable> Traceable for std::collections::BTreeSet<T> {
    const NOUN: &'static str = "BTreeSet";
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "[{} × {}]", self.len(), T::NOUN)
    }
}

/// An ordered map, recording `[{len} × ({Key}, {Value})]`, naming both its key
/// and its value type.
impl<K: Traceable, V: Traceable> Traceable for std::collections::BTreeMap<K, V> {
    const NOUN: &'static str = "BTreeMap";
    const RECORDED: bool = K::RECORDED && V::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "[{} × ({}, {})]", self.len(), K::NOUN, V::NOUN)
    }
}

// ---- Parts, recorded in turn -------------------------------------------------

/// A pair, recording `(a, b)`, each part through its own
/// [`record`](Traceable::record).
impl<A: Traceable, B: Traceable> Traceable for (A, B) {
    const NOUN: &'static str = "(A, B)";
    const RECORDED: bool = A::RECORDED && B::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(")?;
        self.0.record(f)?;
        write!(f, ", ")?;
        self.1.record(f)?;
        write!(f, ")")
    }
}

/// A triple, recording `(a, b, c)`, each part through its own
/// [`record`](Traceable::record).
impl<A: Traceable, B: Traceable, C: Traceable> Traceable for (A, B, C) {
    const NOUN: &'static str = "(A, B, C)";
    const RECORDED: bool = A::RECORDED && B::RECORDED && C::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(")?;
        self.0.record(f)?;
        write!(f, ", ")?;
        self.1.record(f)?;
        write!(f, ", ")?;
        self.2.record(f)?;
        write!(f, ")")
    }
}

/// A half-open range, recording `a..b`, each bound through its own
/// [`record`](Traceable::record).
impl<T: Traceable> Traceable for core::ops::Range<T> {
    const NOUN: &'static str = "Range";
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.start.record(f)?;
        write!(f, "..")?;
        self.end.record(f)
    }
}

// ---- A decision per family: which variant is held ----------------------------

/// An option, recording the held value's own record for `Some` and the text
/// `None` for `None`.
impl<T: Traceable> Traceable for Option<T> {
    const NOUN: &'static str = "Option";
    const RECORDED: bool = T::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Some(value) => value.record(f),
            None => write!(f, "None"),
        }
    }
}

/// A result, recording `Ok(…)` or `Err(…)` around the held value's own record,
/// both arms through one private adaptor, `record_wrapped`.
///
/// Named in backticks and not linked: the adaptor is private, and this impl's
/// documentation is rendered on a public page.
impl<T: Traceable, E: Traceable> Traceable for Result<T, E> {
    const NOUN: &'static str = "Result";
    const RECORDED: bool = T::RECORDED && E::RECORDED;

    fn record(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Ok(value) => record_wrapped("Ok", value, f),
            Err(error) => record_wrapped("Err", error, f),
        }
    }
}

/// Writes the literal `tag`, then `value`'s own [`Traceable::record`] in
/// parentheses after it: the `Ok(5)` and `Err(9)` a `Result` records.
///
/// One adaptor shared by both of the `Result` impl's arms, so that the two
/// cannot disagree about the punctuation around the value they wrap.
fn record_wrapped<T: Traceable>(
    tag: &str,
    value: &T,
    f: &mut core::fmt::Formatter<'_>,
) -> core::fmt::Result {
    write!(f, "{tag}(")?;
    value.record(f)?;
    write!(f, ")")
}

// ---- Default only: recorded by name, with no rendering of their own ----------

/// The unit type, recorded by its name `()`, which is all the default writes.
impl Traceable for () {
    const NOUN: &'static str = "()";
}

/// A process builder, recorded by name alone.
impl Traceable for std::process::Command {
    const NOUN: &'static str = "Command";
}

/// A process's exit status, recorded by name alone.
impl Traceable for std::process::ExitStatus {
    const NOUN: &'static str = "ExitStatus";
}

/// A monotonic instant, recorded by name alone.
impl Traceable for std::time::Instant {
    const NOUN: &'static str = "Instant";
}

/// A `tracing` span's identifier, recorded by name alone: a subscriber's own
/// methods take it, and their signatures are `tracing`'s.
impl Traceable for tracing::span::Id {
    const NOUN: &'static str = "Id";
}

/// A `tracing` callsite's metadata, recorded by name alone, for the reason
/// `Id` is.
impl Traceable for tracing::Metadata<'_> {
    const NOUN: &'static str = "Metadata";
}

/// A new `tracing` span's attributes, recorded by name alone, for the reason
/// `Id` is.
impl Traceable for tracing::span::Attributes<'_> {
    const NOUN: &'static str = "Attributes";
}

/// A `tracing` span's recorded values, recorded by name alone, for the reason
/// `Id` is.
impl Traceable for tracing::span::Record<'_> {
    const NOUN: &'static str = "Record";
}

/// The name a type is recorded under, read from the type with no value of it in
/// hand.
///
/// The surface a noun's name is reached through: slice 20's spans state the
/// bound `T: Traceable` here once instead of at every field, and this slice's
/// claims about what a type records are cited here rather than on the impls,
/// because [`Traceable::NOUN`] is data and a claim implemented by data is true
/// from the skeleton onward. That is the answer the trace slice reached for
/// `DOCUMENT` and [`document_path`](crate::trace::document_path).
///
/// `?Sized`, because the name is read from the type and never from a value:
/// nothing here needs a size.
#[implements(
    spec::NounOfCarriesTheNameItsTypeRecords,
    spec::APrimitiveRecordsTheSpellingOfItsOwnType,
)]
#[leaf]
pub fn noun_of<T: Traceable + ?Sized>() -> &'static str {
    T::NOUN
}

/// The bridge between [`Traceable::record`] and a [`Display`] context: wraps
/// a value and calls its own `record` from `fmt`.
///
/// [`Display`]: core::fmt::Display
struct Recording<'a, T: ?Sized>(&'a T);

impl<T: Traceable + ?Sized> core::fmt::Display for Recording<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.record(f)
    }
}

/// What a value's own [`Traceable::record`] carries, formatted inside
/// `recorded`'s own span.
#[implements(
    spec::RecordCarriesTheNounByDefault,
    spec::APrimitiveRecordsItsValueAsPlainText,
    spec::AStringOrPathRecordsItsValueQuoted,
    spec::AReferenceOrSmartPointerForwardsItsRecording,
    spec::ACollectionRecordsABoundedSummary,
    spec::ATupleOrRangeRecordsEachOfItsParts,
    spec::OptionRecordsTheInnerValueWhenSomeIsGiven,
    spec::OptionRecordsTheTextNoneWhenNoneIsGiven,
    spec::ResultRecordsTheOkValueWhenOkIsGiven,
    spec::ResultRecordsTheErrValueWhenErrIsGiven,
)]
#[leaf]
pub fn recorded<T: Traceable + ?Sized>(value: &T) -> String {
    Recording(value).to_string()
}

/// Whether a value is recorded at all: its type's own
/// [`Traceable::RECORDED`].
///
/// The value is accepted only so that a caller asks `is_recorded(&x)` the way
/// it asks [`recorded`]`(&x)`, with no turbofish; the answer is a fact about
/// the type alone and the value is never read. The claims about what the
/// default and each forwarding impl answer are cited here rather than on the
/// impls, because [`Traceable::RECORDED`] is data and an associated const
/// cannot carry a citation.
///
/// Not for a span's emission, which reads the const directly: this function's
/// own citation opens a span, and asking whether a parameter is recorded must
/// not open one.
#[implements(
    spec::ATypeThatKeepsTheDefaultIsRecorded,
    spec::AOneParameterTypeForwardsWhetherItIsRecorded,
    spec::ATypeWithTwoOrMoreParametersIsRecordedExactlyWhenEveryParameterIs,
)]
#[leaf]
pub fn is_recorded<T: Traceable + ?Sized>(value: &T) -> bool {
    let _ = value;
    T::RECORDED
}

#[cfg(test)]
mod tests {
    //! What [`noun_of`](super::noun_of) answers, what [`Noun`](super::Noun)
    //! admits, the two refusals only a compile failure can state, and what
    //! [`recorded`](super::recorded) carries for a value of each family of
    //! [`Traceable`](super::Traceable) impls.
    //!
    //! **Every case that can be read at runtime is read through a function.**
    //! This slice is traits, impls, a provided `record` method and `RECORDED`
    //! const, and one associated `NOUN` const per primitive, and a claim whose
    //! only implementer is data is true from the Phase 3 skeleton onward: a case
    //! reading `<u8 as Traceable>::NOUN` directly would be green before any leaf
    //! existed, which is a validator that can never have been
    //! red. [`noun_of`](super::noun_of) reads the const `NOUN`, so a type's name
    //! is asserted through it; [`recorded`](super::recorded) reads a value's own
    //! `record`, so what a value records is asserted through it;
    //! [`is_recorded`](super::is_recorded) reads the const `RECORDED`, so
    //! whether a type is recorded at all is asserted through it — none of the
    //! three reads what either of the other two reads.
    //!
    //! **The type-level facts are asserted by bounds, not by values.** A type is
    //! a [`Noun`](super::Noun) or it is not, and nothing about that is
    //! observable from a value; [`noun_name`] states the bound in its signature
    //! and the compiler discharges it, while the name it carries back is what
    //! gives the case something to be wrong about.
    //!
    //! **The negatives are trybuild fixtures, because a program that compiles
    //! cannot state them.** There is no way to ask whether `u32: Noun` is false
    //! from a passing test — only a refusal says so. The fixtures under
    //! `lid-rs/tests/ui/vocab/fail/` are a hand commit that precedes this phase,
    //! since a harness whose glob matches nothing records zero failures and is a
    //! vacuous green. There is no `pass` directory to glob: a positive fixture
    //! would want `derive(Traceable)`, which is the other half of HLD row 17,
    //! and the positive case is [`a_hand_declared_type_is_a_noun`] instead.
    //!
    //! **Every assertion names an exact value.** The mutation gate substitutes
    //! `""` for the body of anything returning `&'static str`, `String::new()`
    //! and `"xyzzy"` for the body of anything returning `String`, `true` and
    //! `false` for the body of anything returning `bool`, and `Ok(())` — which
    //! writes nothing — for a `record` body, so a case asserting only that a
    //! name, a recording, or an `is_recorded` answer was merely plausible hands
    //! it a survivor. The primitives' names are asserted one by one and the
    //! list of them is the specification; each recording claim is asserted on
    //! every type, or kind of type, its trigger names; each `is_recorded` claim
    //! is asserted with a skipped type in every parameter position separately,
    //! so a partial read cannot pass by accident.

    use super::{Declared, Noun, Traceable, is_recorded, noun_of, recorded, spec};
    use lid_rs::validates;

    /// The name [`Recorded`] records, deliberately unlike that type's own
    /// spelling.
    ///
    /// What [`noun_of`](super::noun_of) carries, and what
    /// [`recorded`](super::recorded) carries for a type that leaves `record`
    /// unoverridden, is the const the impl declared and not the type's
    /// identifier, and the two are only distinguishable on a type whose const
    /// disagrees with its name.
    const SPELLING_DIFFERS: &str = "a name of its own";

    /// A type that records under [`SPELLING_DIFFERS`], leaves `record`
    /// unoverridden, and carries no seal.
    struct Recorded;

    impl Traceable for Recorded {
        const NOUN: &'static str = SPELLING_DIFFERS;
    }

    /// A type declared a noun by hand: it records, it carries the seal, and it
    /// is a [`Noun`](super::Noun).
    ///
    /// The three impls a consumer writes where no derive is available, and the
    /// demonstration that the seal makes a noun a deliberate declaration rather
    /// than an unforgeable one. Its sibling — a type carrying the recording
    /// impl and no seal — is `tests/ui/vocab/fail/no_seal.rs`, which does not
    /// compile.
    struct HandDeclared;

    impl Traceable for HandDeclared {
        const NOUN: &'static str = "HandDeclared";
    }

    impl Declared for HandDeclared {}

    impl Noun for HandDeclared {}

    /// A type whose own `RECORDED` is `false`, set by hand, as
    /// `#[trace(skip)]` sets it on a type deriving `Traceable`.
    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    struct Skipped;

    impl Traceable for Skipped {
        const NOUN: &'static str = "Skipped";
        const RECORDED: bool = false;
    }

    /// The recorded name of a type the compiler accepted as a
    /// [`Noun`](super::Noun).
    ///
    /// The bound is the assertion: a type satisfying only one of the two
    /// supertraits cannot be passed here at all, so a case that calls this has
    /// already stated that its argument is a noun by compiling. Reading the name
    /// back through [`noun_of`](super::noun_of) is what gives that statement a
    /// reachable red — a bound alone is discharged from the skeleton onward.
    fn noun_name<T: Noun>() -> &'static str {
        noun_of::<T>()
    }

    /// What a type records is the const its impl declared, carried back by
    /// [`noun_of`](super::noun_of) with no value of the type in hand.
    ///
    /// [`Recorded`]'s const is not its identifier, so an answer taken from the
    /// type's spelling rather than from its impl fails here while every
    /// primitive still agreed.
    #[test]
    #[validates(spec::NounOfCarriesTheNameItsTypeRecords)]
    fn noun_of_carries_the_name_its_type_records() {
        assert_eq!(
            noun_of::<Recorded>(),
            SPELLING_DIFFERS,
            "the name carried is the one the type's impl declared"
        );
    }

    /// Each of rule V's primitives records the spelling of its own type.
    ///
    /// All eighteen, one exact string each: the list is the decision, and a
    /// pairwise assertion is what makes a single wrong impl name itself.
    /// `&str` is the one entry whose spelling is not a single identifier, and
    /// the one the macro over the list cannot produce.
    #[test]
    #[validates(spec::APrimitiveRecordsTheSpellingOfItsOwnType)]
    fn a_primitive_records_the_spelling_of_its_own_type() {
        let recorded = [
            (noun_of::<String>(), "String"),
            (noun_of::<&str>(), "&str"),
            (noun_of::<bool>(), "bool"),
            (noun_of::<char>(), "char"),
            (noun_of::<u8>(), "u8"),
            (noun_of::<u16>(), "u16"),
            (noun_of::<u32>(), "u32"),
            (noun_of::<u64>(), "u64"),
            (noun_of::<u128>(), "u128"),
            (noun_of::<usize>(), "usize"),
            (noun_of::<i8>(), "i8"),
            (noun_of::<i16>(), "i16"),
            (noun_of::<i32>(), "i32"),
            (noun_of::<i64>(), "i64"),
            (noun_of::<i128>(), "i128"),
            (noun_of::<isize>(), "isize"),
            (noun_of::<f32>(), "f32"),
            (noun_of::<f64>(), "f64"),
        ];
        for (name, spelling) in recorded {
            assert_eq!(name, spelling, "`{spelling}` records the spelling of its own type");
        }
    }

    /// A type carrying the recording impl and a hand-written seal is a
    /// [`Noun`](super::Noun), which is what makes the seal a second thing to
    /// write rather than an impossible one.
    ///
    /// The bound on [`noun_name`] is the whole of the type-level statement; the
    /// name it carries back is what a wrong [`noun_of`](super::noun_of) gets
    /// wrong.
    #[test]
    #[validates(spec::AHandDeclaredTypeIsANoun)]
    fn a_hand_declared_type_is_a_noun() {
        assert_eq!(
            noun_name::<HandDeclared>(),
            "HandDeclared",
            "a type that records and was declared is a noun, and records its own spelling"
        );
    }

    /// The two facts no passing program can state: `String` is refused where a
    /// [`Noun`](super::Noun) is required, and the refusal names the type as not
    /// a vocabulary noun.
    ///
    /// `tests/ui/vocab/fail/primitive.rs` requires the bound of a primitive and
    /// pins the shaped `#[diagnostic::on_unimplemented]` message; `no_seal.rs`
    /// writes `impl Noun` for a type carrying no seal and pins the error that
    /// names the seal. Both fixtures write the bound by hand, because the
    /// emission that would write it for them is the other half of HLD row 17
    /// and this harness is about the trait.
    ///
    /// Named for [`NoPrimitiveIsANoun`](super::spec::NoPrimitiveIsANoun) and
    /// not for what it does: check 14 admits a validator named for the
    /// `snake_case` of any one claim it cites, optionally suffixed, and a
    /// descriptive name is the `snake_case` of no claim of this slice.
    #[test]
    #[validates(
        spec::NoPrimitiveIsANoun,
        spec::TheNounRefusalNamesTheTypeAsNotAVocabularyNoun
    )]
    fn no_primitive_is_a_noun() {
        let t = trybuild::TestCases::new();
        t.compile_fail("tests/ui/vocab/fail/*.rs");
    }

    /// A value whose type leaves `record` unoverridden records the `NOUN` its
    /// impl declared, carried back by [`recorded`](super::recorded).
    ///
    /// Asserted on [`Recorded`] and not on [`HandDeclared`]: `Recorded`'s const
    /// is not its identifier, so a default writing the type's spelling rather
    /// than its `NOUN` fails here, where on `HandDeclared` the two agree.
    #[test]
    #[validates(spec::RecordCarriesTheNounByDefault)]
    fn record_carries_the_noun_by_default() {
        assert_eq!(
            recorded(&Recorded),
            SPELLING_DIFFERS,
            "a type with no rendering of its own records the name its impl declared"
        );
    }

    /// `bool`, an integer, `char` and a float each record their value as its
    /// own unquoted text.
    ///
    /// `char` and a whole-valued float are the cases that separate `Display`
    /// from `Debug`: `'x'` records `x`, where `Debug` would quote it, and
    /// `1.0` records `1`, where `Debug` would write `1.0`.
    #[test]
    #[validates(spec::APrimitiveRecordsItsValueAsPlainText)]
    fn a_primitive_records_its_value_as_plain_text() {
        let cases = [
            ("bool", recorded(&true), "true"),
            ("u32", recorded(&42u32), "42"),
            ("char", recorded(&'x'), "x"),
            ("f64", recorded(&1.0f64), "1"),
        ];
        for (ty, carried, text) in cases {
            assert_eq!(carried, text, "a `{ty}` records its value unquoted");
        }
    }

    /// `String`, `&str`, `Path`, `PathBuf` and `OsStr` each record their value
    /// quoted.
    ///
    /// `Path` and `OsStr` are recorded as the unsized types themselves, reached
    /// through the `&Path` and `&OsStr` their constructors return; `&str` is
    /// recorded as the reference type rule V names, not as `str`. A `String`
    /// holding a quote records it escaped, as `Debug` escapes it, so a body
    /// that wrapped the text in quotes by hand fails here while every
    /// quote-free case still agreed.
    #[test]
    #[validates(spec::AStringOrPathRecordsItsValueQuoted)]
    fn a_string_or_path_records_its_value_quoted() {
        let cases = [
            ("String", recorded(&String::from("brad")), "\"brad\""),
            ("&str", recorded(&"brad"), "\"brad\""),
            ("String", recorded(&String::from("a\"b")), "\"a\\\"b\""),
            ("Path", recorded(std::path::Path::new("a b")), "\"a b\""),
            (
                "PathBuf",
                recorded(&std::path::PathBuf::from("a b")),
                "\"a b\"",
            ),
            ("OsStr", recorded(std::ffi::OsStr::new("a b")), "\"a b\""),
        ];
        for (ty, carried, text) in cases {
            assert_eq!(carried, text, "a `{ty}` records its value quoted");
        }
    }

    /// A shared reference, a mutable reference, a `Box` and an `Arc` each
    /// record what the value they point at records.
    ///
    /// The pointee is a `u32`, whose own recording is its unquoted text, so a
    /// forwarding impl that recorded the pointee's name (`u32`) rather than its
    /// value fails here as surely as one that recorded nothing.
    #[test]
    #[validates(spec::AReferenceOrSmartPointerForwardsItsRecording)]
    fn a_reference_or_smart_pointer_forwards_its_recording() {
        let cases = [
            ("&u32", recorded(&(&42u32)), "42"),
            ("&mut u32", recorded(&(&mut 42u32)), "42"),
            ("Box<u32>", recorded(&Box::new(42u32)), "42"),
            ("Arc<u32>", recorded(&std::sync::Arc::new(42u32)), "42"),
        ];
        for (ty, carried, text) in cases {
            assert_eq!(carried, text, "a `{ty}` records what its `u32` records");
        }
    }

    /// A `Vec`, a slice, a `BTreeSet` and a `BTreeMap` each record their length
    /// and element noun, `[{len} × {Noun}]`, rather than their elements.
    ///
    /// The map's element noun is its key's and its value's together.
    ///
    /// The elements are two distinct `String`s, not `u8`s: `u8`'s `NOUN` is
    /// also what `core::any::type_name` spells for it, so a body naming the
    /// element by its type name rather than its `NOUN` agrees on a `u8` and
    /// fails on a `String`, whose type name is its full path. Two
    /// elements, none of whose values is `2`, keep the length from being read
    /// off an element.
    #[test]
    #[validates(spec::ACollectionRecordsABoundedSummary)]
    fn a_collection_records_a_bounded_summary() {
        let cases = [
            (
                "Vec<String>",
                recorded(&vec![String::from("a"), String::from("b")]),
                "[2 × String]",
            ),
            (
                "[String]",
                recorded(&[String::from("a"), String::from("b")][..]),
                "[2 × String]",
            ),
            (
                "BTreeSet<String>",
                recorded(&std::collections::BTreeSet::from([
                    String::from("a"),
                    String::from("b"),
                ])),
                "[2 × String]",
            ),
            (
                "BTreeMap<u8, String>",
                recorded(&std::collections::BTreeMap::from([
                    (7u8, String::from("x")),
                    (9u8, String::from("y")),
                ])),
                "[2 × (u8, String)]",
            ),
        ];
        for (ty, carried, text) in cases {
            assert_eq!(carried, text, "a `{ty}` records a bounded summary");
        }
    }

    /// A 2-tuple, a 3-tuple and a `Range` each record every one of their parts,
    /// in turn, through the part's own recording.
    #[test]
    #[validates(spec::ATupleOrRangeRecordsEachOfItsParts)]
    fn a_tuple_or_range_records_each_of_its_parts() {
        let cases = [
            ("(u8, u8)", recorded(&(1u8, 2u8)), "(1, 2)"),
            ("(u8, u8, u8)", recorded(&(1u8, 2u8, 3u8)), "(1, 2, 3)"),
            ("Range<u8>", recorded(&(1u8..3u8)), "1..3"),
        ];
        for (ty, carried, text) in cases {
            assert_eq!(carried, text, "a `{ty}` records each of its parts in turn");
        }
    }

    /// An `Option` holding `Some` records what the held value records, and
    /// nothing of the `Some` around it.
    #[test]
    #[validates(spec::OptionRecordsTheInnerValueWhenSomeIsGiven)]
    fn option_records_the_inner_value_when_some_is_given() {
        assert_eq!(
            recorded(&Some(7u8)),
            "7",
            "`Some` records the held value's own recording"
        );
    }

    /// An `Option` holding `None` records the text `None`.
    #[test]
    #[validates(spec::OptionRecordsTheTextNoneWhenNoneIsGiven)]
    fn option_records_the_text_none_when_none_is_given() {
        assert_eq!(
            recorded(&None::<u8>),
            "None",
            "`None` records the text `None`"
        );
    }

    /// A `Result` holding `Ok` records `Ok` wrapping what the held value
    /// records.
    ///
    /// Both sides are `u8`, so the tag alone is what distinguishes this case
    /// from its `Err` sibling.
    #[test]
    #[validates(spec::ResultRecordsTheOkValueWhenOkIsGiven)]
    fn result_records_the_ok_value_when_ok_is_given() {
        assert_eq!(
            recorded(&Ok::<u8, u8>(5)),
            "Ok(5)",
            "`Ok` records its tag around the held value's own recording"
        );
    }

    /// A `Result` holding `Err` records `Err` wrapping what the held value
    /// records.
    ///
    /// Both sides are `u8`, so the tag alone is what distinguishes this case
    /// from its `Ok` sibling.
    #[test]
    #[validates(spec::ResultRecordsTheErrValueWhenErrIsGiven)]
    fn result_records_the_err_value_when_err_is_given() {
        assert_eq!(
            recorded(&Err::<u8, u8>(9)),
            "Err(9)",
            "`Err` records its tag around the held value's own recording"
        );
    }

    /// A primitive, an owned string, and a type that overrides `NOUN` alone are
    /// each recorded, through the provided default of `RECORDED`.
    ///
    /// [`Recorded`] is the case no standard-library impl stands behind: it
    /// overrides `NOUN` alone, so its answer is the trait's own default and
    /// nothing else.
    #[test]
    #[validates(spec::ATypeThatKeepsTheDefaultIsRecorded)]
    fn a_type_that_keeps_the_default_is_recorded() {
        assert!(is_recorded(&0u32));
        assert!(is_recorded(&String::new()));
        assert!(is_recorded(&Recorded));
    }

    /// Each of the nine standard-library families with exactly one type
    /// parameter is recorded exactly when its parameter is: false with
    /// [`Skipped`], true with a recorded type.
    ///
    /// Both halves per family, so that an impl left on the provided default
    /// fails its `Skipped` case and an impl answering `false` outright fails
    /// its recorded case. `Some(Skipped)` and `None::<Skipped>` are one type,
    /// and `RECORDED` is read from the type alone, so the two agree.
    #[test]
    #[validates(spec::AOneParameterTypeForwardsWhetherItIsRecorded)]
    fn a_one_parameter_type_forwards_whether_it_is_recorded() {
        assert!(!is_recorded(&(&Skipped)));                 // forwarding
        assert!(is_recorded(&(&42u32)));
        assert!(!is_recorded(&(&mut Skipped)));
        assert!(is_recorded(&(&mut 42u32)));
        assert!(!is_recorded(&Box::new(Skipped)));
        assert!(is_recorded(&Box::new(42u32)));
        assert!(!is_recorded(&std::sync::Arc::new(Skipped)));
        assert!(is_recorded(&std::sync::Arc::new(42u32)));
        assert!(!is_recorded(&vec![Skipped]));              // bounded summaries
        assert!(is_recorded(&vec![42u32]));
        assert!(!is_recorded(&[Skipped][..]));
        assert!(is_recorded(&[42u32][..]));
        assert!(!is_recorded(&std::collections::BTreeSet::from([Skipped])));
        assert!(is_recorded(&std::collections::BTreeSet::from([42u32])));
        assert!(!is_recorded(&(Skipped..Skipped)));         // a part
        assert!(is_recorded(&(1u8..3u8)));
        assert!(!is_recorded(&Some(Skipped)));              // a decision
        assert!(!is_recorded(&None::<Skipped>));
        assert!(is_recorded(&Some(42u8)));
    }

    /// Each of the four standard-library families with two or more type
    /// parameters is recorded exactly when every parameter is: false with
    /// [`Skipped`] in any one position, true when every position is recorded.
    ///
    /// Every position is skipped on its own and never all at once, so an impl
    /// that read only some of its parameters passes the case for a position it
    /// reads and fails the case for one it dropped.
    #[test]
    #[validates(spec::ATypeWithTwoOrMoreParametersIsRecordedExactlyWhenEveryParameterIs)]
    fn a_type_with_two_or_more_parameters_is_recorded_exactly_when_every_parameter_is() {
        assert!(!is_recorded(&(Skipped, 1u8)));
        assert!(!is_recorded(&(1u8, Skipped)));
        assert!(is_recorded(&(1u8, 2u8)));
        assert!(!is_recorded(&(Skipped, 1u8, 2u8)));
        assert!(!is_recorded(&(1u8, Skipped, 2u8)));
        assert!(!is_recorded(&(1u8, 2u8, Skipped)));
        assert!(is_recorded(&(1u8, 2u8, 3u8)));
        assert!(!is_recorded(&Ok::<Skipped, u8>(Skipped)));
        assert!(!is_recorded(&Ok::<u8, Skipped>(1)));
        assert!(is_recorded(&Ok::<u8, u8>(1)));
        assert!(!is_recorded(&std::collections::BTreeMap::from([(Skipped, 1u8)])));
        assert!(!is_recorded(&std::collections::BTreeMap::from([(1u8, Skipped)])));
        assert!(is_recorded(&std::collections::BTreeMap::from([(1u8, 2u8)])));
    }
}

pub mod spec;
