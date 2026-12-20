//! Drill 2: allocation awareness. Each function does an everyday job with
//! a budget of heap allocations. The tests count them with a counting
//! global allocator, so "it's probably fine" becomes a number.
//!
//! An allocation isn't slow in itself (tens of nanoseconds). But it's
//! a call into a shared allocator, it scatters data across the heap, and
//! in a loop that runs every frame it adds up. The habits here cost
//! nothing in clarity, and they're the difference between a tick that
//! allocates zero times and one that allocates ten thousand times.

use std::collections::HashMap;
use std::fmt::Write;

/// A report, one line per entry: `"{name}: {value}\n"`.
///
/// **Budget: one allocation.** Work out the exact length first, then
/// `String::with_capacity` it, so the string never has to grow.
pub fn report(entries: &[(&str, u64)]) -> String {
    let len: usize = entries
        .iter()
        .map(|(name, value)| name.len() + 2 + digits(*value) + 1)
        .sum();
    let mut out = String::with_capacity(len);
    for (name, value) in entries {
        // `write!` into a String appends in place: no temporary strings.
        let _ = writeln!(out, "{name}: {value}");
    }
    out
}

/// Decimal digits in `n`: `0` → 1, `42` → 2.
fn digits(n: u64) -> usize {
    n.checked_ilog10().map_or(1, |d| d as usize + 1)
}

/// Write the same report into a buffer the caller owns, replacing what
/// was there.
///
/// **Budget: zero allocations once the buffer is big enough.** `clear`
/// empties a `String` but keeps its capacity, so a buffer reused every
/// frame allocates only while it's still growing.
pub fn report_into(buffer: &mut String, entries: &[(&str, u64)]) {
    buffer.clear();
    for (name, value) in entries {
        let _ = writeln!(buffer, "{name}: {value}");
    }
}

/// The words of `text` that start with an uppercase letter.
///
/// **Budget: zero allocations.** Return borrowed slices of `text`, lazily,
/// instead of collecting `String`s into a `Vec`. The caller can still
/// `collect` if they need to keep them.
pub fn capitalized_words(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace()
        .filter(|word| word.chars().next().is_some_and(char::is_uppercase))
}

/// The `n` highest prices, highest first. Reorders `prices`.
///
/// **Budget: zero allocations.** Sort in place and hand back a slice of
/// the input, rather than copying into a new `Vec`. (For huge inputs,
/// `select_nth_unstable` would avoid sorting everything; for this drill,
/// `sort_unstable` is fine. Unstable sorts don't allocate; `sort` may.)
pub fn top_prices(prices: &mut [u32], n: usize) -> &[u32] {
    prices.sort_unstable_by(|a, b| b.cmp(a));
    &prices[..n.min(prices.len())]
}

/// A small integer standing for an interned string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Symbol(pub u32);

/// Stores each distinct string once and hands out `Symbol`s for them.
/// Games intern names (systems, items, sounds) so that comparing and
/// hashing them is comparing integers.
#[derive(Debug, Default)]
pub struct Interner {
    ids: HashMap<String, Symbol>,
    names: Vec<String>,
}

impl Interner {
    pub fn new() -> Interner {
        Interner::default()
    }

    /// The symbol for `name`, creating it the first time.
    ///
    /// **Budget: zero allocations for a name already seen.** Look up with
    /// the `&str` (a `HashMap<String, _>` can be queried with `&str`,
    /// thanks to `Borrow`). Only build a `String` when the name is new.
    pub fn intern(&mut self, name: &str) -> Symbol {
        if let Some(&symbol) = self.ids.get(name) {
            return symbol;
        }
        let symbol = Symbol(self.names.len() as u32);
        self.names.push(name.to_string());
        self.ids.insert(name.to_string(), symbol);
        symbol
    }

    /// The string for a symbol this interner made.
    pub fn resolve(&self, symbol: Symbol) -> &str {
        &self.names[symbol.0 as usize]
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}
