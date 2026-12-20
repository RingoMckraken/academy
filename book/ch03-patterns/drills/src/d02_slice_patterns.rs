//! # Drill 2: slice patterns
//!
//! Slice patterns match on a slice's *shape*: `[]`, `[x]`, `[a, b]`,
//! `[first, .., last]`, `[first, rest @ ..]`. They're how Drift's command
//! parser reads `load 10 ore` without any index arithmetic or bounds checks.
//!
//! Run: `cargo test -p ch03-drills --test d02_slice_patterns`

/// Exactly two tokens that both parse as `i32` -> `Some((x, y))`.
/// Any other shape, or a parse failure -> `None`.
///
/// `"7".parse::<i32>()` returns a `Result`, and `.ok()` turns it into an `Option`.
/// Inside a function returning `Option`, `?` works on Options too.
pub fn parse_coords(tokens: &[&str]) -> Option<(i32, i32)> {
    todo!()
}

/// Describe a route:
/// - `[]` -> `"nowhere"`
/// - `["Sol"]` -> `"stay at Sol"`
/// - `["Sol", "Vega"]` -> `"Sol to Vega"`
/// - `["Sol", "Kepler", "Vega"]` -> `"Sol to Vega via 1 stop"`
/// - `["Sol", "A", "B", "Vega"]` -> `"Sol to Vega via 2 stops"`
///
/// `[first, middle @ .., last]` binds the middle as a sub-slice.
pub fn route_summary(stops: &[&str]) -> String {
    todo!()
}

/// Does the price history end in a spike? True if the last three prices
/// `[.., a, b, c]` have `b > a` and `b > c`. Fewer than three prices -> false.
pub fn ends_in_spike(prices: &[u32]) -> bool {
    todo!()
}

/// Sum all values **recursively**, using `[first, rest @ ..]` and `[]`.
/// (Not how you'd write it in practice, since `.iter().sum()` exists, but it
/// shows how a slice pattern decomposes a list the way Lisp and Haskell do.)
/// Return `u64` so large inputs can't overflow.
pub fn sum_recursive(values: &[u32]) -> u64 {
    todo!()
}

/// Interpret a scanner command, matching on the slice of words:
/// - `["ping"]` -> `"pong"`
/// - `["scan"]` -> `"scanning all sectors"`
/// - `["scan", sector]` -> `"scanning sector <sector>"`
/// - `["scan", ..]` with more than one argument -> `"scan takes at most one sector"`
/// - `[]` -> `"no command"`
/// - anything else -> `"unknown: <first word>"`
pub fn scanner(words: &[&str]) -> String {
    todo!()
}
