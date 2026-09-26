//! `async fn ... -> impl std::fmt::Display`, whose body needs no coercion —
//! an opaque return admits only one concrete type across every path, with or
//! without the edge. Naming it in the edge's own turbofish would be
//! `E0562` ("`impl Trait` not allowed outside of function and inherent
//! method return types"), so `unascribable` must omit the edge here
//! (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
async fn displayable() -> impl std::fmt::Display {
    42u8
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
    let value = block_on(displayable());
    assert_eq!(value.to_string(), "42");
}
