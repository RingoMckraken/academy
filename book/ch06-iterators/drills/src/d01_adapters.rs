//! # Drill 1: iterator adapters
//!
//! **Rule for this drill: no `for` or `while` loops.** Every function is
//! one iterator chain. If you're stuck, write the loop first, get it green,
//! then rewrite it, and compare.
//!
//! Java Streams users will feel at home, with three differences:
//! - adapters are **lazy**: nothing runs until something consumes the
//!   chain (`sum`, `collect`, `count`, a `for` loop...)
//! - there's no separate "stream" type: any `Iterator` has every adapter
//! - it compiles to the same machine code as the hand-written loop, with no
//!   allocation per step and no boxing
//!
//! Run: `cargo test -p ch06-drills --test d01_adapters`

/// One lot of goods in a trade manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lot {
    pub commodity: &'static str,
    pub quantity: u32,
    pub unit_price: u32,
    pub origin: &'static str,
}

impl Lot {
    pub fn value(&self) -> u64 {
        u64::from(self.quantity) * u64::from(self.unit_price)
    }
}

/// Sum of every lot's `value()`. (`map` + `sum`)
pub fn total_value(lots: &[Lot]) -> u64 {
    todo!()
}

/// Commodity names of lots worth more than `min_value`, in order.
/// (`filter` + `map` + `collect`)
pub fn valuable(lots: &[Lot], min_value: u64) -> Vec<&'static str> {
    todo!()
}

/// The lot with the lowest unit price. Ties: the first one. (`min_by_key`)
pub fn cheapest(lots: &[Lot]) -> Option<&Lot> {
    todo!()
}

/// Do all lots come from `origin`? An empty manifest: yes. (`all`)
pub fn all_from(lots: &[Lot], origin: &str) -> bool {
    todo!()
}

/// Index of the first lot priced at or above `price`. (`position`)
pub fn first_at_least(lots: &[Lot], price: u32) -> Option<usize> {
    todo!()
}

/// Tick-to-tick price changes: `[10, 12, 9]` -> `[2, -3]`.
/// (`windows(2)` on the slice, then `map`)
pub fn changes(prices: &[u32]) -> Vec<i64> {
    todo!()
}

/// Running total: `[3, 1, 4]` -> `[3, 4, 8]`. (`scan`)
pub fn running_total(values: &[u32]) -> Vec<u32> {
    todo!()
}

/// `["Sol", "Vega"]` and `[3, 7]` -> `["Sol: 3", "Vega: 7"]`. Stops at the
/// shorter input. (`zip`)
pub fn label(names: &[&str], values: &[u32]) -> Vec<String> {
    todo!()
}

/// Elements 0, 2, 4, ... (`step_by`)
pub fn every_other(values: &[u32]) -> Vec<u32> {
    todo!()
}

/// How many leading entries are non-zero: `[5, 2, 0, 7]` -> 2. (`take_while` + `count`)
pub fn leading_nonzero(stock: &[u32]) -> usize {
    todo!()
}

/// The first `n` perfect squares greater than `above`, in increasing order.
///
/// Start from the *infinite* range `1u64..`. Because adapters are lazy,
/// `map`, `filter` and `take(n)` only compute as many squares as needed.
pub fn squares_above(above: u64, n: usize) -> Vec<u64> {
    todo!()
}

/// Every origin's name, one per lot, reversed and joined with `" <- "`:
/// lots from Sol, Vega, Wolf -> `"Wolf <- Vega <- Sol"`. (`rev`, then
/// `collect::<Vec<_>>()` and `join`)
pub fn route_back(lots: &[Lot]) -> String {
    todo!()
}
