//! Drill 4: snapshot tests with insta.
//!
//! The functions here produce text that's tedious to assert line by line:
//! a ship's manifest and a market report. Snapshot tests save the output
//! once, you review it by eye, and from then on any change shows as a
//! diff.
//!
//! Some snapshots are already committed in `tests/snapshots/`. Your output
//! must match them exactly. One test has no snapshot yet: you create it
//! and review it with `cargo insta review`.

use std::fmt::Write;

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub quantity: u32,
    pub unit_price: u64,
}

impl Item {
    pub fn new(name: &str, quantity: u32, unit_price: u64) -> Item {
        Item {
            name: name.to_string(),
            quantity,
            unit_price,
        }
    }
}

/// A fixed-width manifest. The name column is as wide as the longest
/// name (at least 4, for the "Item" header); numbers are right-aligned in
/// columns as wide as their header or largest value, whichever is wider.
/// Columns are separated by two spaces, and lines have no trailing spaces.
///
/// ```text
/// MANIFEST: Kestrel
/// Item       Qty  Price  Total
/// Water       40     12    480
/// Machinery    3    310    930
/// ----------------------------
/// TOTAL       43          1410
/// ```
///
/// The rule under the items is as wide as the header line. The total row
/// leaves the price column blank. With no items, the body says
/// `(empty hold)` and there's no rule and no total.
pub fn manifest(ship: &str, items: &[Item]) -> String {
    todo!()
}

/// One row of a market report.
#[derive(Debug, Clone)]
pub struct PriceChange {
    pub commodity: String,
    pub before: u64,
    pub after: u64,
}

/// A report of price moves, biggest percentage move first (ties in input
/// order). Each line: the commodity, the old and new prices, and the move
/// with a sign and one decimal place, e.g.
///
/// ```text
/// Fuel: 120 -> 150 (+25.0%)
/// Food: 60 -> 54 (-10.0%)
/// Water: 30 -> 30 (+0.0%)
/// ```
///
/// A price that was 0 has no percentage: `Ore: 0 -> 10 (new)`, and sorts
/// first.
pub fn market_report(changes: &[PriceChange]) -> String {
    todo!()
}
