//! `lid.outcome` recording a real value: the tiered probe's recordable
//! forms and the one form the capture excludes, driven end to end through
//! `#[implements]`'s real emission (`lid-rs/src/validate/lld.md`, "Amendment
//! 2026-09-27 (the outcome value)"). Every claim below is marked
//! `#[lid(free)]` so this fixture adds no trace section and no implementer
//! row to any real claim (README §5.2): the real claims the emission answers
//! for are cited by a hand edge in `lib.rs`, not from here.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct TypedOkClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct TypedErrClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct UntypedErrClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct NotAResultClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct UnascribableReturnClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct GenericPathClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct TupleOkClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct CrateRootOkClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FnPointerOkClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct VecDequeOkClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct NonAsciiOkClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct MutElidedClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct MutRefClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct GenericBoundedClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct GenericUnboundedClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct AsyncOkClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct AsyncTypedErrClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct AsyncUnascribableClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct AsyncMutElidedClaim;
}

use lid_rs::Outcome;

/// The outcome enum every typed-`Err` row below names, reused as an `Ok`
/// payload for the crate-root-type row.
#[derive(Debug, Outcome)]
pub enum Typed {
    /// The one variant every typed-`Err` row below names.
    Refused,
}

/// An error type with no `Outcome` implementation.
#[derive(Debug)]
pub struct Untyped;

/// A type whose name is not ASCII.
#[derive(Debug)]
pub struct Größe;

/// A value borrowed from `&mut self`, its lifetime elided in every return
/// type below that names it.
pub struct Guard<'a>(pub &'a mut Vec<u8>);

/// The receiver the elided-lifetime rows borrow from.
pub struct Holder {
    buf: Vec<u8>,
}

#[lid_rs::implements(spec::TypedOkClaim)]
fn typed_ok() -> Result<u32, Typed> {
    Ok(7)
}

#[lid_rs::implements(spec::TypedErrClaim)]
fn typed_err() -> Result<u32, Typed> {
    Err(Typed::Refused)
}

#[lid_rs::implements(spec::UntypedErrClaim)]
#[lid(untyped_error)]
fn untyped_err() -> Result<u32, Untyped> {
    Err(Untyped)
}

#[lid_rs::implements(spec::NotAResultClaim)]
fn not_a_result() -> u8 {
    9
}

#[lid_rs::implements(spec::UnascribableReturnClaim)]
fn unascribable_return() -> impl core::fmt::Display {
    3u8
}

#[lid_rs::implements(spec::GenericPathClaim)]
fn generic_path() -> Result<Vec<u8>, Typed> {
    Ok(vec![1])
}

#[lid_rs::implements(spec::TupleOkClaim)]
fn tuple_ok() -> Result<(u8, String), Typed> {
    Ok((1, "x".to_string()))
}

#[lid_rs::implements(spec::CrateRootOkClaim)]
#[lid(untyped_error)]
fn crate_root_ok() -> Result<Typed, Untyped> {
    Ok(Typed::Refused)
}

/// Not cited: only [`fn_pointer_ok`]'s return value.
fn returns_typed() -> Typed {
    Typed::Refused
}

#[lid_rs::implements(spec::FnPointerOkClaim)]
#[lid(untyped_error)]
fn fn_pointer_ok() -> Result<fn() -> Typed, Untyped> {
    Ok(returns_typed)
}

#[lid_rs::implements(spec::VecDequeOkClaim)]
fn vec_deque_ok() -> Result<std::collections::VecDeque<u8>, Typed> {
    Ok(std::collections::VecDeque::new())
}

#[lid_rs::implements(spec::NonAsciiOkClaim)]
fn non_ascii_ok() -> Result<Größe, Typed> {
    Ok(Größe)
}

#[lid_rs::implements(spec::GenericBoundedClaim)]
fn generic_bounded<E: Outcome>(#[lid(untraced)] e: E) -> Result<u32, E> {
    Err(e)
}

#[lid_rs::implements(spec::GenericUnboundedClaim)]
#[lid(untyped_error)]
fn generic_unbounded<E>(#[lid(untraced)] e: E) -> Result<u32, E> {
    Err(e)
}

impl Holder {
    #[lid_rs::implements(spec::MutElidedClaim)]
    fn mut_elided(&mut self) -> Result<Guard<'_>, Typed> {
        Ok(Guard(&mut self.buf))
    }

    #[lid_rs::implements(spec::MutRefClaim)]
    fn mut_ref(&mut self) -> Result<&mut u8, Typed> {
        self.buf.first_mut().ok_or(Typed::Refused)
    }

    #[lid_rs::implements(spec::AsyncMutElidedClaim)]
    async fn async_mut_elided(&mut self) -> Result<Guard<'_>, Typed> {
        Ok(Guard(&mut self.buf))
    }
}

#[lid_rs::implements(spec::AsyncOkClaim)]
async fn async_ok() -> Result<u32, Typed> {
    Ok(1)
}

#[lid_rs::implements(spec::AsyncTypedErrClaim)]
async fn async_typed_err() -> Result<u32, Typed> {
    Err(Typed::Refused)
}

#[lid_rs::implements(spec::AsyncUnascribableClaim)]
async fn async_unascribable() -> impl core::fmt::Display {
    4u8
}

/// A hand-written, dependency-free, single-threaded `block_on`: polls with a
/// no-op waker until the future is `Ready`, panicking after a bounded number
/// of polls so a future that never wakes fails the fixture instead of
/// hanging it.
fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    fn no_op(_: *const ()) {}
    fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, no_op, no_op, no_op);

    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    for _ in 0..1_000 {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
    panic!("block_on: exceeded poll limit without a wake")
}

fn main() {
    let mut holder = Holder { buf: vec![1] };
    let (trace, done) = lid_rs::validate::captured(|| {
        let _ = typed_ok();
        let _ = typed_err();
        let _ = untyped_err();
        let _ = not_a_result();
        let _ = unascribable_return();
        let _ = generic_path();
        let _ = tuple_ok();
        let _ = crate_root_ok();
        let _ = fn_pointer_ok();
        let _ = vec_deque_ok();
        let _ = non_ascii_ok();
        let _ = generic_bounded(Typed::Refused);
        let _ = generic_unbounded(Typed::Refused);
        let _ = holder.mut_elided();
        let _ = holder.mut_ref();
        let _ = block_on(async_ok());
        let _ = block_on(async_typed_err());
        let _ = block_on(async_unascribable());
        let _ = block_on(holder.async_mut_elided());
    });
    assert!(done.is_ok(), "the fixture body should not panic");

    let outcome_of =
        |name: &str| trace.spans.iter().find(|span| span.name == name).and_then(|span| span.outcome.clone());

    assert_eq!(outcome_of("typed_ok").as_deref(), Some("Ok(u32)"));
    assert_eq!(outcome_of("typed_err").as_deref(), Some("Err(Refused)"));
    assert_eq!(outcome_of("untyped_err").as_deref(), Some("Err(?)"));
    assert_eq!(outcome_of("not_a_result").as_deref(), Some("()"));
    assert_eq!(outcome_of("unascribable_return").as_deref(), Some("()"));
    assert_eq!(outcome_of("generic_path").as_deref(), Some("Ok(Vec)"));
    assert_eq!(outcome_of("tuple_ok").as_deref(), Some("Ok((u8, alloc::string::String))"));
    assert_eq!(outcome_of("crate_root_ok").as_deref(), Some("Ok(Typed)"));

    let fn_pointer = outcome_of("fn_pointer_ok").expect("fn_pointer_ok should have recorded lid.outcome");
    assert!(fn_pointer.starts_with("Ok(fn() -> "), "unexpected prefix: {fn_pointer}");
    assert!(fn_pointer.ends_with("::Typed)"), "unexpected suffix: {fn_pointer}");

    assert_eq!(outcome_of("vec_deque_ok").as_deref(), Some("Ok(VecDeque)"));
    assert_eq!(outcome_of("non_ascii_ok").as_deref(), Some("Ok(Größe)"));
    assert_eq!(outcome_of("generic_bounded").as_deref(), Some("Err(Refused)"));
    assert_eq!(outcome_of("generic_unbounded").as_deref(), Some("Err(?)"));
    assert_eq!(outcome_of("mut_elided").as_deref(), Some("Ok(Guard)"));
    assert_eq!(outcome_of("mut_ref").as_deref(), Some("Ok(&mut u8)"));
    assert_eq!(outcome_of("async_ok").as_deref(), Some("Ok(u32)"));
    assert_eq!(outcome_of("async_typed_err").as_deref(), Some("Err(Refused)"));
    assert_eq!(outcome_of("async_unascribable").as_deref(), Some("()"));
    assert_eq!(outcome_of("async_mut_elided").as_deref(), Some("Ok(Guard)"));
}
