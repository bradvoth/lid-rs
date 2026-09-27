//! `#[trace(fields(name, age,))]`, a trailing comma inside `fields(...)`, on a
//! struct declaring a third field, `note`, that the selection does not name:
//! the constructor carries `name` and `age`, in the struct's own declaration
//! order, and nothing of `note` at all — no key and no value for it.

/// A struct selecting two of its three fields.
#[derive(lid_rs::Traceable)]
#[trace(fields(name, age,))]
pub struct Account {
    name: String,
    age: u32,
    note: String,
}

fn main() {
    let account = Account { name: String::from("brad"), age: 40, note: String::from("unused") };
    assert_eq!(lid_rs::vocab::recorded(&account), "{ name: \"brad\", age: 40 }");
}
