//! A noun in the ‹system› slot, with no link in the clause: it holds a link,
//! but the link is neither an operation in the head nor an unmarked link in
//! the clause, so the claim names neither an actor nor a subject.
//!
//! This is what tells a subject sought in the clause alone from one sought
//! anywhere in the sentence: an implementation reading the whole sentence for
//! either role would compile this claim and record `Store` as its subject.

fn main() {}

/// When the run ends, the [`Store`] shall stop.
#[derive(lid_rs::Spec)]
struct AStoreInTheSlotWithNoClauseLink;
