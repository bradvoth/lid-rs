//! Every selected field's type is `#[trace(skip)]`-marked: the constructor
//! carries no field at all, written as the two braces alone, `{}`, with no
//! space between them.

/// A type whose own record is skipped entirely.
#[derive(lid_rs::Traceable)]
#[trace(skip)]
pub struct Hidden(u32);

/// A struct whose every selected field's type is skip-marked.
#[derive(lid_rs::Traceable)]
#[trace(fields(first, second))]
pub struct AllHidden {
    first: Hidden,
    second: Hidden,
}

fn main() {
    let all_hidden = AllHidden { first: Hidden(1), second: Hidden(2) };
    assert_eq!(lid_rs::vocab::recorded(&all_hidden), "{}");
}
