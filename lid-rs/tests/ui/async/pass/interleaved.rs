//! Two `#[implements]`-cited async fns, A and B, and a `Yield` future that
//! returns `Pending` exactly once — waking itself first — then `Ready(())`.
//! `main` polls A once (suspending it at its yield), then polls B to
//! completion before resuming A; B's own body opens a further instrumented
//! call (`c`) while A is still suspended.
//!
//! This is a parentage assertion, not an ordering one: `c`'s recorded parent
//! is B's span, never A's — the distinguishing fact a guard held across
//! `.await` would falsify, since under such a guard A's span would stay
//! entered while A is suspended, so `c`'s span would nest under A's instead
//! of B's own (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct AClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct BClaim;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct CClaim;
}

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A future that returns `Pending` exactly once, waking itself first, then
/// `Ready(())`.
struct Yield {
    /// Whether this future has already returned `Pending` once.
    yielded: bool,
}

impl Future for Yield {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            Poll::Ready(())
        } else {
            self.yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[lid_rs::implements(spec::CClaim)]
async fn c() {}

#[lid_rs::implements(spec::AClaim)]
async fn a() {
    Yield { yielded: false }.await;
}

#[lid_rs::implements(spec::BClaim)]
async fn b() {
    c().await;
}

/// A no-op waker: nothing here drives an executor's own wake queue, since
/// `main` polls each future by hand.
fn noop_waker() -> std::task::Waker {
    use std::task::{RawWaker, RawWakerVTable, Waker};

    fn no_op(_: *const ()) {}
    fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, no_op, no_op, no_op);
    unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
}

fn main() {
    let (trace, done) = lid_rs::validate::captured(|| {
        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);

        let mut a_fut = std::pin::pin!(a());
        let mut b_fut = std::pin::pin!(b());

        // Poll A once: suspends at its yield point.
        match a_fut.as_mut().poll(&mut cx) {
            Poll::Pending => {}
            Poll::Ready(()) => panic!("a should have suspended at its yield"),
        }

        // Poll B to completion while A is still suspended.
        loop {
            if let Poll::Ready(()) = b_fut.as_mut().poll(&mut cx) {
                break;
            }
        }

        // Resume A to completion.
        loop {
            if let Poll::Ready(()) = a_fut.as_mut().poll(&mut cx) {
                break;
            }
        }
    });
    assert!(done.is_ok(), "the closure should not have unwound");

    let index_of = |name: &str| {
        trace
            .spans
            .iter()
            .position(|span| span.name == name)
            .unwrap_or_else(|| panic!("no span named {name}"))
    };
    let a_index = index_of("a");
    let b_index = index_of("b");
    let c_index = index_of("c");

    let a_span = &trace.spans[a_index];
    let b_span = &trace.spans[b_index];
    let c_span = &trace.spans[c_index];

    assert!(a_span.claims.iter().any(|claim| claim.ends_with("::AClaim")));
    assert!(b_span.claims.iter().any(|claim| claim.ends_with("::BClaim")));
    assert!(c_span.claims.iter().any(|claim| claim.ends_with("::CClaim")));

    // A's own span's parent is not B's, and B's own span's parent is not A's:
    // each was opened with nothing entered.
    assert_eq!(a_span.parent, None, "a's span must have no parent");
    assert_eq!(b_span.parent, None, "b's span must have no parent");

    // The span B's own body opened has B's span as its parent, never A's —
    // exactly what a guard held across `.await` would falsify.
    assert_eq!(c_span.parent, Some(b_index), "c's span must nest under b, not a");
    assert_ne!(c_span.parent, Some(a_index), "c's span must not nest under a");
}
