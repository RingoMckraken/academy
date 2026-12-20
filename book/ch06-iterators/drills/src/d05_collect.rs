//! # Drill 5: `collect`, `fold`, and `FromIterator`
//!
//! `collect` builds *any* type that implements `FromIterator`. The target
//! type picks the behavior:
//!
//! | Collect into | Gets you |
//! |--------------|----------|
//! | `Vec<T>`, `VecDeque<T>`, `String` (from `char`s or `&str`s) | the obvious |
//! | `HashMap<K, V>` / `BTreeMap<K, V>` from `(K, V)` pairs | a map (later duplicates win) |
//! | `HashSet<T>` / `BTreeSet<T>` | dedup |
//! | `Result<Vec<T>, E>` from `Result<T, E>`s | all the Oks, or **the first Err** (and it stops there) |
//! | `Option<Vec<T>>` from `Option<T>`s | all the values, or `None` if any is `None` |
//! | your own type | whatever your `FromIterator` impl says |
//!
//! Tell `collect` the target with a type annotation (`let v: Vec<_> = ...`)
//! or the turbofish (`.collect::<Vec<_>>()`).
//!
//! Run: `cargo test -p ch06-drills --test d05_collect`

use std::collections::BTreeMap;
use std::num::ParseIntError;

/// Parse every token, failing on the first bad one. One `collect`.
pub fn parse_all(tokens: &[&str]) -> Result<Vec<u32>, ParseIntError> {
    todo!()
}

/// `"Sol=3,Vega=7"` -> map. Any malformed pair -> `None`. One `collect`
/// into `Option<BTreeMap<..>>`, with `?` inside the closure.
pub fn parse_pairs(text: &str) -> Option<BTreeMap<String, u32>> {
    todo!()
}

/// Split readings into (passing, failing) by `limit`: `r <= limit` passes.
/// (`partition`)
pub fn split_by_limit(readings: &[u32], limit: u32) -> (Vec<u32>, Vec<u32>) {
    todo!()
}

/// `[("Food", 3), ("Ore", 9)]` -> `(["Food", "Ore"], [3, 9])`. (`unzip`)
pub fn columns<'a>(rows: &[(&'a str, u32)]) -> (Vec<&'a str>, Vec<u32>) {
    todo!()
}

/// The minimum and maximum in one pass, or `None` when empty. Use `fold`,
/// with an `Option<(u32, u32)>` accumulator.
pub fn min_max(values: &[u32]) -> Option<(u32, u32)> {
    todo!()
}

/// Initials: `"Drift Space Trading"` -> `"DST"`. Collect `char`s into a `String`.
pub fn initials(text: &str) -> String {
    todo!()
}

/// A cargo manifest that merges duplicate commodities as it's built.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    /// Commodity name -> total quantity, sorted by name.
    pub totals: BTreeMap<String, u32>,
}

/// Implement this, and `.collect::<Manifest>()` works on any iterator of
/// `(&str, u32)`. Quantities for the same commodity add up.
impl<'a> FromIterator<(&'a str, u32)> for Manifest {
    fn from_iter<I: IntoIterator<Item = (&'a str, u32)>>(iter: I) -> Manifest {
        todo!()
    }
}
