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
    let mut runs: Vec<(char, u32)> = Vec::new();
    for c in text.chars() {
        match runs.last_mut() {
            Some((last, count)) if *last == c => *count += 1,
            _ => runs.push((c, 1)),
        }
    }
    runs
}

/// The inverse of `encode`.
pub fn decode(runs: &[(char, u32)]) -> String {
    runs.iter()
        .flat_map(|&(c, n)| std::iter::repeat_n(c, n as usize))
        .collect()
}

// --- Part B: word wrapping -------------------------------------------------

/// Break `text` into lines of at most `width` characters (`chars`, not
/// bytes), breaking only at spaces. Words are separated by single spaces
/// in the output. A word longer than `width` gets a line to itself.
/// Empty or all-space text gives no lines.
///
/// `width` is at least 1.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut line_len = 0;
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        let len = word.chars().count();
        if line_len > 0 && line_len + 1 + len > width {
            lines.push(std::mem::take(&mut line));
            line_len = 0;
        }
        if line_len > 0 {
            line.push(' ');
            line_len += 1;
        }
        line.push_str(word);
        line_len += len;
    }
    if line_len > 0 {
        lines.push(line);
    }
    lines
}

// --- Part C: strategies ----------------------------------------------------

/// Text made of short runs of a few letters, so runs actually repeat.
/// (Fully random strings almost never have two equal neighbours, and the
/// encoder's interesting case would go untested.)
pub fn runny_text() -> impl Strategy<Value = String> {
    prop::collection::vec(
        (prop::sample::select(vec!['a', 'b', 'c']), 1usize..6),
        0..12,
    )
    .prop_map(|runs| {
        runs.into_iter()
            .map(|(c, n)| c.to_string().repeat(n))
            .collect()
    })
}

/// Sentences: 0 to 20 words of 1 to 12 lowercase letters, joined by one
/// to three spaces, with optional spaces at either end.
pub fn sentence() -> impl Strategy<Value = String> {
    let word = "[a-z]{1,12}";
    let gap = "[ ]{1,3}";
    (
        "[ ]{0,2}",
        prop::collection::vec((word, gap), 0..20),
        "[ ]{0,2}",
    )
        .prop_map(|(start, words, end)| {
            let mut s = start;
            for (word, gap) in words {
                s.push_str(&word);
                s.push_str(&gap);
            }
            s.push_str(&end);
            s
        })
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
    ("[A-Z][a-z]{1,10}( [A-Z][a-z]{1,10})?", any::<u32>()).prop_map(|(commodity, quantity)| {
        ManifestLine {
            commodity,
            quantity,
        }
    })
}

// --- Part D: find the bug --------------------------------------------------

/// The average of some prices, rounded down. `None` for no prices.
///
/// Fixed: the original summed into a `u32`, which overflows once the
/// total passes `u32::MAX` (about 4.29 billion). Proptest shrank the
/// failure to two prices, e.g. `[3173797283, 1121170013]`: each fits a
/// `u32`, their sum doesn't. Summing into a `u64` can't overflow for any
/// `Vec<u32>` that fits in memory.
pub fn average_price(prices: &[u32]) -> Option<u32> {
    if prices.is_empty() {
        return None;
    }
    let total: u64 = prices.iter().map(|&p| u64::from(p)).sum();
    // The average of u32s is at most u32::MAX, so this can't truncate.
    Some((total / prices.len() as u64) as u32)
}
