//! The parts that must be links: an actor or a subject named by a link — an
//! actor anywhere in the head, a subject in the clause alone — and a verb
//! whose template binds a placeholder names its response object by one.
//!
//! `return` binds `{object}`, so the third claim's template promises a
//! response object the sentence then never names.
//!
//! The last claim is the one whose only link stands after the modal, where
//! it is the response object and neither the actor nor the subject. Check 13
//! asks for the actor or the subject before it asks for the object, so what
//! the message names is the head — an implementation taking the first link
//! of the whole sentence would compile this claim and record `Report` as
//! its subject.

fn main() {}

/// When the store is unreachable, the run shall stop.
#[derive(lid_rs::Spec)]
struct ATriggerClauseWithoutALink;

/// The run shall stop.
#[derive(lid_rs::Spec)]
struct AUbiquitousSubjectWithoutALink;

/// When the [`Turn`] ends, the run shall return.
#[derive(lid_rs::Spec)]
struct AShapeVerbWithoutAnObject;

/// The run shall return a [`Report`].
#[derive(lid_rs::Spec)]
struct AUbiquitousSubjectLinkedOnlyAfterTheModal;
