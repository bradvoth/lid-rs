//! Three covered parameters on one fn: `boxed: Box<dyn Fn()>`,
//! `optional: Option<&dyn Fn(u8)>`, and `nested: Vec<Box<dyn Fn()>>`, each
//! called so the closures inside actually run. No real site anywhere in the
//! workspace exercises `is_closure_or_fn_value_path`'s own recursive
//! angle-bracketed-argument branch; this fixture is the only guard on it,
//! and on all three of its shapes at once rather than only the first one
//! found.

mod spec {
    use lid_rs::Spec;

    /// When probed, the fixture shall compile.
    #[derive(Spec)]
    #[lid(free)]
    pub struct FixtureClaim;
}

#[lid_rs::implements(spec::FixtureClaim)]
fn traced(boxed: Box<dyn Fn()>, optional: Option<&dyn Fn(u8)>, nested: Vec<Box<dyn Fn()>>) {
    boxed();
    if let Some(f) = optional {
        f(1);
    }
    for f in &nested {
        f();
    }
}

fn main() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    static BOXED: AtomicUsize = AtomicUsize::new(0);
    static OPTIONAL: AtomicUsize = AtomicUsize::new(0);
    static NESTED: AtomicUsize = AtomicUsize::new(0);

    let boxed: Box<dyn Fn()> = Box::new(|| {
        BOXED.fetch_add(1, Ordering::SeqCst);
    });
    let optional_closure = |n: u8| {
        OPTIONAL.fetch_add(usize::from(n), Ordering::SeqCst);
    };
    let nested: Vec<Box<dyn Fn()>> = vec![
        Box::new(|| {
            NESTED.fetch_add(1, Ordering::SeqCst);
        }),
        Box::new(|| {
            NESTED.fetch_add(1, Ordering::SeqCst);
        }),
    ];

    let (trace, result) = lid_rs::validate::captured(|| traced(boxed, Some(&optional_closure), nested));
    result.expect("the traced call must not panic");

    assert_eq!(BOXED.load(Ordering::SeqCst), 1);
    assert_eq!(OPTIONAL.load(Ordering::SeqCst), 1);
    assert_eq!(NESTED.load(Ordering::SeqCst), 2);

    assert_eq!(trace.spans.len(), 1, "expected exactly one span, found {:?}", trace.spans);
    let fields = &trace.spans[0].fields;
    assert!(
        !fields
            .iter()
            .any(|(name, _)| name == "lid.param.boxed" || name == "lid.param.optional" || name == "lid.param.nested"),
        "a closure/fn-value parameter must never be recorded: {fields:?}"
    );
}
