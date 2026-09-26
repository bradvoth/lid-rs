//! `async fn ... -> !`, defined but never called — the never type promises
//! the fn does not return, so nothing can drive it to completion. Naming it
//! in the edge's own turbofish (`never::<!>()`) is `E0658` ("the `!` type is
//! experimental" in that position), so `unascribable` must omit the edge
//! here (`lid-rs-macros/src/lld.md`, "Amendment 2026-09-25 (async)").

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
async fn never_returns() -> ! {
    loop {
        std::future::pending::<()>().await;
    }
}

fn main() {}
