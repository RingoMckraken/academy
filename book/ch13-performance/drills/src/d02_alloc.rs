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
    todo!()
}

/// Write the same report into a buffer the caller owns, replacing what
/// was there.
///
/// **Budget: zero allocations once the buffer is big enough.** `clear`
/// empties a `String` but keeps its capacity, so a buffer reused every
/// frame allocates only while it's still growing.
pub fn report_into(buffer: &mut String, entries: &[(&str, u64)]) {
    todo!()
}

/// The words of `text` that start with an uppercase letter.
///
/// **Budget: zero allocations.** Return borrowed slices of `text`, lazily,
/// instead of collecting `String`s into a `Vec`. The caller can still
/// `collect` if they need to keep them.
pub fn capitalized_words(text: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(|| todo!())
}

/// The `n` highest prices, highest first. Reorders `prices`.
///
/// **Budget: zero allocations.** Sort in place and hand back a slice of
/// the input, rather than copying into a new `Vec`.
pub fn top_prices(prices: &mut [u32], n: usize) -> &[u32] {
    todo!()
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
    /// **Budget: zero allocations for a name already seen.**
    pub fn intern(&mut self, name: &str) -> Symbol {
        todo!()
    }

    /// The string for a symbol this interner made.
    pub fn resolve(&self, symbol: Symbol) -> &str {
        todo!()
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}
