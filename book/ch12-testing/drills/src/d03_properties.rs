//! Drill 3: property tests with proptest.
//!
//! Parts A and B are functions to write, each with properties in the test
//! file. Part C is strategies: the generators that feed property tests.
//! Part D is a function that's already written and has a bug: run its
//! property test, read the minimal failing input proptest shrinks it to,
//! and fix the function.

use proptest::prelude::*;

// --- Part A: run-length encoding -------------------------------------------

/// Run-length encode: consecutive equal characters become `(char, count)`.
/// `"aaab"` → `[('a', 3), ('b', 1)]`. Counts are never 0, and two
/// neighbouring runs never have the same character.
pub fn encode(text: &str) -> Vec<(char, u32)> {
    todo!()
}

/// The inverse of `encode`.
pub fn decode(runs: &[(char, u32)]) -> String {
    todo!()
}

// --- Part B: word wrapping -------------------------------------------------

/// Break `text` into lines of at most `width` characters (`chars`, not
/// bytes), breaking only at spaces. Words are separated by single spaces
/// in the output. A word longer than `width` gets a line to itself.
/// Empty or all-space text gives no lines.
///
/// `width` is at least 1.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    todo!()
}

// --- Part C: strategies ----------------------------------------------------

/// Text made of short runs of a few letters, so runs actually repeat.
/// (Fully random strings almost never have two equal neighbours, and the
/// encoder's interesting case would go untested.)
pub fn runny_text() -> impl Strategy<Value = String> {
    Just(()).prop_map(|()| -> String { todo!() })
}

/// Sentences: 0 to 20 words of 1 to 12 lowercase letters, joined by one
/// to three spaces, with optional spaces at either end.
pub fn sentence() -> impl Strategy<Value = String> {
    Just(()).prop_map(|()| -> String { todo!() })
}

/// A cargo manifest line as Drift might export it: a commodity name, a
/// space, and a quantity. `"Water 40"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestLine {
    pub commodity: String,
    pub quantity: u32,
}

impl ManifestLine {
    pub fn to_text(&self) -> String {
        format!("{} {}", self.commodity, self.quantity)
    }

    pub fn parse(text: &str) -> Option<ManifestLine> {
        let (commodity, quantity) = text.rsplit_once(' ')?;
        Some(ManifestLine {
            commodity: commodity.to_string(),
            quantity: quantity.parse().ok()?,
        })
    }
}

/// Any manifest line `parse` should accept: a capitalized name of letters
/// (possibly two words, like `"Rare Earths"`) and any `u32`.
pub fn manifest_line() -> impl Strategy<Value = ManifestLine> {
    Just(()).prop_map(|()| -> ManifestLine { todo!() })
}

// --- Part D: find the bug --------------------------------------------------

/// The average of some prices, rounded down. `None` for no prices.
///
/// This one is written, and its examples pass. Its property test doesn't.
/// Run it, read the minimal failing input, fix the function, and write a
/// comment here saying what the bug was.
pub fn average_price(prices: &[u32]) -> Option<u32> {
    if prices.is_empty() {
        return None;
    }
    let total: u32 = prices.iter().sum();
    Some(total / prices.len() as u32)
}
