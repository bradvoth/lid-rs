//! The selection names `name` before `age`; the struct declares `age` before
//! `name`; the render follows the struct's own declaration order, not the
//! selection's own writing order.

/// A struct whose declared field order differs from its selection's own
/// writing order.
#[derive(lid_rs::Traceable)]
#[trace(fields(name, age))]
pub struct Account {
    age: u32,
    name: String,
}

fn main() {
    let account = Account { age: 40, name: String::from("brad") };
    assert_eq!(lid_rs::vocab::recorded(&account), "{ age: 40, name: \"brad\" }");
}
