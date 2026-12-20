// Copy of book/ch12-testing/drills/tests/d04_snapshots.rs, run against the solution crate.
//! The snapshots for these tests live in `tests/snapshots/`. A test whose
//! output differs from its snapshot fails with a diff. A test with no
//! snapshot fails too, and writes a `.snap.new` file for you to review:
//!
//! ```sh
//! cargo install cargo-insta          # once
//! cargo insta test -p ch12-drills --review
//! ```
//!
//! Accepting turns `.snap.new` into `.snap`. Commit `.snap` files; they
//! are the expected output.

use ch12_drills_solution::d04_snapshots::*;

fn cargo() -> Vec<Item> {
    vec![Item::new("Water", 40, 12), Item::new("Machinery", 3, 310)]
}

#[test]
fn a_simple_manifest() {
    insta::assert_snapshot!(manifest("Kestrel", &cargo()));
}

#[test]
fn an_empty_manifest() {
    insta::assert_snapshot!(manifest("Wren", &[]));
}

#[test]
fn columns_grow_with_their_contents() {
    let items = vec![
        Item::new("Rare Earth Magnets", 2, 12_500),
        Item::new("Ice", 100_000, 1),
    ];
    insta::assert_snapshot!(manifest("Heron", &items));
}

#[test]
fn a_market_report() {
    let changes = vec![
        PriceChange {
            commodity: "Water".into(),
            before: 30,
            after: 30,
        },
        PriceChange {
            commodity: "Food".into(),
            before: 60,
            after: 54,
        },
        PriceChange {
            commodity: "Fuel".into(),
            before: 120,
            after: 150,
        },
        PriceChange {
            commodity: "Ore".into(),
            before: 0,
            after: 10,
        },
    ];
    insta::assert_snapshot!(market_report(&changes));
}

/// Debug snapshots work for any `Debug` type. Handy for nested data,
/// where an `assert_eq!` against a literal would be long and brittle.
#[test]
fn the_cargo_list_itself() {
    insta::assert_debug_snapshot!(cargo());
}

/// No snapshot is committed for this one: run it, review the `.snap.new`
/// it writes, and accept it if it's right. (Is it? Check the column
/// widths and the total by hand before you accept. That review is the
/// whole point.)
#[test]
fn your_own_snapshot() {
    let items = vec![
        Item::new("Medicine", 12, 95),
        Item::new("Luxuries", 1, 780),
        Item::new("Food", 250, 6),
    ];
    insta::assert_snapshot!(manifest("Osprey", &items));
}
