//! `#[trace(redact)]` on a tuple struct (README §3.6's own shape) and on an
//! enum: `record` is overridden to the literal text `[redacted]`, never the
//! value, for both — the claim and Design cover any target
//! `derive(Traceable)` admits, not only a struct.

/// A tuple struct whose one field is never recorded.
#[derive(lid_rs::Traceable)]
#[trace(redact)]
pub struct Secret(String);

/// An enum whose every variant is never recorded.
#[derive(lid_rs::Traceable)]
#[trace(redact)]
pub enum Level {
    /// A variant.
    Info,
}

fn main() {
    assert_eq!(lid_rs::vocab::recorded(&Secret(String::from("hunter2"))), "[redacted]");
    assert_eq!(lid_rs::vocab::recorded(&Level::Info), "[redacted]");
}
