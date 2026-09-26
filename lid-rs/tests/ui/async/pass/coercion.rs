//! An early `return Box::new(std::fmt::Error)` and a tail
//! `Box::new(std::io::Error::other("x"))`, both in a fn declared
//! `-> Box<dyn std::error::Error>`. Without the fake return edge this shape
//! fails `E0308` ("expected `std::fmt::Error`, found `std::io::Error`"),
//! because the wrapped `async move` block infers its output from the first
//! `return` it sees; with the edge present, it compiles clean
//! (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
async fn coerces(early: bool) -> Box<dyn std::error::Error> {
    if early {
        return Box::new(std::fmt::Error);
    }
    Box::new(std::io::Error::other("x"))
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
    let early = block_on(coerces(true));
    assert_eq!(early.to_string(), std::fmt::Error.to_string());

    let tail = block_on(coerces(false));
    assert_eq!(tail.to_string(), "x");
}
