//! One `#[implements]`-cited async fn driven to a normal return, a second
//! driven to a panic from inside its `async move` block, caught with
//! `captured`'s own `std::thread::Result`. `lid.outcome` is present on the
//! first and absent on the second — `Returned::of` moving inside the wrapped
//! `async move` block is what this fixture guards, kept separate from
//! `interleaved.rs` so its own assertions are not read as depending on
//! interleaving (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct ReturnsClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct PanicsClaim;
}

#[lid_rs::implements(spec::ReturnsClaim)]
async fn returns() {}

#[lid_rs::implements(spec::PanicsClaim)]
async fn panics() {
    panic!("lid-rs: fixture panic (expected)");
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
    let (trace, done) = lid_rs::validate::captured(|| {
        block_on(returns());
        block_on(panics());
    });
    assert!(done.is_err(), "the closure should have unwound from panics's panic");

    let returns_span = trace.spans.iter().find(|span| span.name == "returns").expect("returns' span");
    assert!(returns_span.outcome.is_some(), "returns should have recorded lid.outcome");

    let panics_span = trace.spans.iter().find(|span| span.name == "panics").expect("panics' span");
    assert!(panics_span.outcome.is_none(), "panics should have recorded no lid.outcome");
}
