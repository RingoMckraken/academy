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
    let mut out = format!("MANIFEST: {ship}\n");
    if items.is_empty() {
        out.push_str("(empty hold)\n");
        return out;
    }
    let total_qty: u64 = items.iter().map(|i| u64::from(i.quantity)).sum();
    let total: u64 = items
        .iter()
        .map(|i| u64::from(i.quantity) * i.unit_price)
        .sum();
    let width = |header: &str, values: &mut dyn Iterator<Item = String>| {
        values.map(|v| v.len()).max().unwrap_or(0).max(header.len())
    };
    let name_w = width("Item", &mut items.iter().map(|i| i.name.clone())).max("TOTAL".len());
    let qty_w = width(
        "Qty",
        &mut items
            .iter()
            .map(|i| i.quantity.to_string())
            .chain([total_qty.to_string()]),
    );
    let price_w = width("Price", &mut items.iter().map(|i| i.unit_price.to_string()));
    let total_w = width(
        "Total",
        &mut items
            .iter()
            .map(|i| (u64::from(i.quantity) * i.unit_price).to_string())
            .chain([total.to_string()]),
    );
    let header = format!(
        "{:<name_w$}  {:>qty_w$}  {:>price_w$}  {:>total_w$}",
        "Item", "Qty", "Price", "Total"
    );
    let _ = writeln!(out, "{header}");
    for item in items {
        let _ = writeln!(
            out,
            "{:<name_w$}  {:>qty_w$}  {:>price_w$}  {:>total_w$}",
            item.name,
            item.quantity,
            item.unit_price,
            u64::from(item.quantity) * item.unit_price
        );
    }
    let _ = writeln!(out, "{}", "-".repeat(header.len()));
    let _ = writeln!(
        out,
        "{:<name_w$}  {:>qty_w$}  {:>price_w$}  {:>total_w$}",
        "TOTAL", total_qty, "", total
    );
    out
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
    let percent = |c: &PriceChange| -> Option<f64> {
        (c.before > 0).then(|| (c.after as f64 - c.before as f64) / c.before as f64 * 100.0)
    };
    let mut rows: Vec<&PriceChange> = changes.iter().collect();
    // `sort_by` is stable: equal keys keep their input order.
    rows.sort_by(|a, b| {
        let key = |c: &PriceChange| percent(c).map_or(f64::INFINITY, f64::abs);
        key(b).total_cmp(&key(a))
    });
    let mut out = String::new();
    for c in rows {
        let change = match percent(c) {
            Some(p) => format!("{p:+.1}%"),
            None => "new".to_string(),
        };
        let _ = writeln!(
            out,
            "{}: {} -> {} ({change})",
            c.commodity, c.before, c.after
        );
    }
    out
}
