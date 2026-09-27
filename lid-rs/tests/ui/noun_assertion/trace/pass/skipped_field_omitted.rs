//! The first and last selected fields' types are `#[trace(skip)]`-marked:
//! both are absent, and the surviving middle field carries no leading
//! separator and no trailing one either — the constructor opens and closes
//! straight on the one field it does write.

/// A type whose own record is skipped entirely.
#[derive(lid_rs::Traceable)]
#[trace(skip)]
pub struct Hidden(u32);

/// A struct whose first and last selected fields' types are skip-marked.
#[derive(lid_rs::Traceable)]
#[trace(fields(hidden, shown, trailing))]
pub struct Combined {
    hidden: Hidden,
    shown: u32,
    trailing: Hidden,
}

fn main() {
    let combined = Combined { hidden: Hidden(1), shown: 2, trailing: Hidden(3) };
    assert_eq!(lid_rs::vocab::recorded(&combined), "{ shown: 2 }");
}
