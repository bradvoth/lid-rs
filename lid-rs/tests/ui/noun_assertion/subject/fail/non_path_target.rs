//! A claim whose subject is a bracketed prose link with no target: its
//! asserted target is the link's text, `the store`, which is not a Rust path.
//!
//! A target that does not parse as a path cannot be asked whether it is a
//! `Noun`, so the expansion refuses the claim with the derive's own error,
//! spanned on the claim struct's identifier, naming the target and stating
//! that a claim's subject is a Rust path — not with one of rustc's own
//! diagnostic codes. An expansion that carried no bound for this subject, or
//! skipped a target it could not parse, compiles this fixture.
//!
//! The claim is alone in its file: an error raised while one item expands can
//! quiet rustc's later diagnostics for other items of the same crate, so a
//! sibling claim's subject here could go unreported, and the file would no
//! longer show which claim failed and why.

use lid_rs::Spec;

/// When [the store] closes, the run shall stop.
#[derive(Spec)]
struct AProseSubjectWithNoPathTarget;

fn main() {}
