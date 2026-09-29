//! `?` through a hand-written `From<std::io::Error>` impl, in a fn declared
//! `-> Result<u8, MyError>`. This shape compiles with no edge at all: the
//! wrapped block's own output type is inferred from the enclosing `async
//! fn`'s declared return type either way, so no coercion is lost. Kept as a
//! plain pass case demonstrating the change does not regress ordinary
//! `?`-based error conversion (`lid-rs-macros/src/lld.md`, "Amendment
//! 2026-09-25 (async)").

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[derive(Debug)]
struct MyError;

impl std::fmt::Display for MyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MyError")
    }
}

impl std::error::Error for MyError {}

impl From<std::io::Error> for MyError {
    fn from(_: std::io::Error) -> Self {
        MyError
    }
}

impl lid_rs::Outcome for MyError {
    const NAME: &'static str = concat!(module_path!(), "::", stringify!(MyError));

    fn variant(&self) -> &'static str {
        "MyError"
    }
}

fn io_step(fail: bool) -> std::io::Result<u8> {
    if fail { Err(std::io::Error::other("boom")) } else { Ok(9) }
}

#[lid_rs::implements(spec::FixtureClaim)]
async fn coerces_via_question_mark(fail: bool) -> Result<u8, MyError> {
    let value = io_step(fail)?;
    Ok(value)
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
    assert_eq!(block_on(coerces_via_question_mark(false)).unwrap(), 9);
    assert!(block_on(coerces_via_question_mark(true)).is_err());
}
