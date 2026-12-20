//! # Drill 3: the standard collections
//!
//! | Rust | Java | Go | Use for |
//! |------|------|----|---------|
//! | `Vec<T>` | `ArrayList` | slice | the default. Reach for it first. |
//! | `VecDeque<T>` | `ArrayDeque` | (none) | queues: push and pop at both ends in O(1) |
//! | `HashMap<K, V>` | `HashMap` | `map` | lookup by key, no order |
//! | `BTreeMap<K, V>` | `TreeMap` | (none) | lookup by key, **sorted** iteration, ranges |
//! | `HashSet<T>` / `BTreeSet<T>` | `HashSet` / `TreeSet` | `map[T]struct{}` | membership, set algebra |
//! | `BinaryHeap<T>` | `PriorityQueue` (but max-first!) | `container/heap` | "what's next?" by priority |
//!
//! `HashMap`'s iteration order is **random per process**, deliberately. If
//! output order matters (UI, tests, saves), use a `BTreeMap`, or sort.
//!
//! Run: `cargo test -p ch06-drills --test d03_collections`

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};

/// Count how often each commodity appears in a list of sightings.
///
/// Use the **entry API**: `*counts.entry(name).or_insert(0) += 1;` looks up
/// once and inserts if missing. Compare Java's `merge` or Go's `m[k]++`.
pub fn tally<'a>(sightings: &[&'a str]) -> HashMap<&'a str, u32> {
    todo!()
}

/// Group ship names by their home system, with systems **sorted by name**
/// and ships in input order. A `BTreeMap` sorts its keys for you.
/// `entry(..).or_default()` creates the empty Vec on first sight.
pub fn by_home<'a>(ships: &[(&'a str, &'a str)]) -> BTreeMap<&'a str, Vec<&'a str>> {
    todo!()
}

/// Systems both pilots have visited, sorted. (`HashSet::intersection`)
pub fn visited_by_both(a: &[&str], b: &[&str]) -> Vec<String> {
    todo!()
}

/// A docking queue: ships wait in arrival order.
#[derive(Debug, Default)]
pub struct DockQueue {
    waiting: VecDeque<String>,
}

impl DockQueue {
    /// Join the back of the queue.
    pub fn arrive(&mut self, ship: &str) {
        todo!()
    }

    /// An emergency jumps to the *front*.
    pub fn emergency(&mut self, ship: &str) {
        todo!()
    }

    /// The next ship to dock, from the front.
    pub fn dock_next(&mut self) -> Option<String> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Scheduled events, returned **earliest tick first**. Events on the same
/// tick come out in alphabetical order.
///
/// `BinaryHeap` is a *max*-heap: it pops the largest first. Wrap each
/// entry in `std::cmp::Reverse` to flip the order: `Reverse((tick, name))`.
/// Tuples compare element by element, so this orders by tick, then name.
pub fn schedule(events: &[(u64, &str)]) -> Vec<(u64, String)> {
    todo!()
}

/// The `k` most common words in a log, most frequent first. Ties go to
/// the alphabetically earlier word. Combine a `HashMap` tally, a `Vec`, and
/// `sort_by` with a two-level comparison.
pub fn top_words(text: &str, k: usize) -> Vec<(String, u32)> {
    todo!()
}
