//! `lid.outcome` on cancellation: an `async fn` polled at least once, left
//! `Pending`, and dropped before it resumes, driven end to end through
//! `#[implements]`'s real emission (`lid-rs/src/validate/lld.md`, "Amendment
//! 2026-09-29 (cancellation)"). Every claim below is marked `#[lid(free)]` so
//! this fixture adds no trace section and no implementer row to any real
//! claim (README §5.2): the real claim the emission answers for is cited by a
//! hand edge in `lib.rs`, not from here.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct RecordedCompletedClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct UnrecordedCompletedClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct RecordedCancelledClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct UnrecordedCancelledClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct UnrecordedCompletedEarlyReturnClaim;
}

use lid_rs::{Outcome, Traceable};

/// The outcome enum the recorded rows below name as their error type, reused
/// from `tests/ui/async/pass/outcome_value.rs`'s own convention.
#[derive(Debug, Traceable, Outcome)]
pub enum Typed {
    /// The one variant a typed-`Err` row would name; unconstructed here,
    /// since every recorded row below completes `Ok`.
    Refused,
}

#[lid_rs::implements(spec::RecordedCompletedClaim)]
async fn recorded_completed() -> Result<u32, Typed> {
    Ok(7)
}

#[lid_rs::implements(spec::UnrecordedCompletedClaim)]
async fn unrecorded_completed() -> impl core::fmt::Display {
    3u8
}

#[lid_rs::implements(spec::RecordedCancelledClaim)]
async fn recorded_cancelled() -> Result<u32, Typed> {
    std::future::pending::<()>().await;
    Ok(7)
}

#[lid_rs::implements(spec::UnrecordedCancelledClaim)]
async fn unrecorded_cancelled() -> impl core::fmt::Display {
    std::future::pending::<()>().await;
    3u8
}

/// Varies from [`unrecorded_completed`] by exactly one thing: the return is
/// early, taken before the body's end, rather than the tail expression.
/// `std::hint::black_box` keeps the compiler from proving the `if` always
/// takes that branch, so the trailing `9u8` stays reachable code — the point
/// being that the return is genuinely *taken*, not merely present as dead
/// code, and completion (not cancellation) is what exercises it: a cancelled
/// future never reaches either arm, so no cancelled row can distinguish a
/// record placed after the inner block's `.await` (this design) from one
/// placed at the body's own tail (a record a taken early return would skip).
#[lid_rs::implements(spec::UnrecordedCompletedEarlyReturnClaim)]
async fn unrecorded_completed_early_return() -> impl core::fmt::Display {
    if std::hint::black_box(true) {
        return 3u8;
    }
    9u8
}

/// A hand-written, dependency-free, single-threaded `block_on`: polls with a
/// no-op waker until the future is `Ready`, panicking after a bounded number
/// of polls so a future that never wakes fails the fixture instead of
/// hanging it. Drives the two completed rows above to a real value
/// (`tests/ui/async/pass/outcome_value.rs`'s own `block_on`, unchanged).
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

/// Polls `future` exactly once, asserting it suspended rather than
/// completing, then drops it without ever resuming it — the "cancelled"
/// drive every `*_cancelled` row above uses. Its waker is
/// [`std::task::Waker::noop`]: nothing here drives an executor's own wake
/// queue, since the future is polled by hand, once, and dropped.
fn poll_once_and_drop<T>(future: impl std::future::Future<Output = T>) {
    use std::task::{Context, Poll, Waker};

    let mut cx = Context::from_waker(Waker::noop());
    let mut future = std::pin::pin!(future);
    match future.as_mut().poll(&mut cx) {
        Poll::Pending => {}
        Poll::Ready(_) => panic!("the future should have suspended at its first poll"),
    }
}

fn main() {
    let (trace, done) = lid_rs::validate::captured(|| {
        let _ = block_on(recorded_completed());
        let _ = block_on(unrecorded_completed());
        poll_once_and_drop(recorded_cancelled());
        poll_once_and_drop(unrecorded_cancelled());
        let _ = block_on(unrecorded_completed_early_return());
    });
    assert!(done.is_ok(), "the fixture body should not panic");

    let outcome_of =
        |name: &str| trace.spans.iter().find(|span| span.name == name).and_then(|span| span.outcome.clone());

    assert_eq!(
        outcome_of("recorded_completed").as_deref(),
        Some("Ok(u32)"),
        "the completed recorded future recorded its Ok value"
    );
    assert_eq!(
        outcome_of("unrecorded_completed").as_deref(),
        Some("()"),
        "the completed unrecorded future recorded unit"
    );
    assert_eq!(outcome_of("recorded_cancelled"), None, "the cancelled recorded future recorded no outcome");
    assert_eq!(outcome_of("unrecorded_cancelled"), None, "the cancelled unrecorded future recorded no outcome");
    assert_eq!(
        outcome_of("unrecorded_completed_early_return").as_deref(),
        Some("()"),
        "the completed unrecorded future with a taken early return recorded unit"
    );
}
