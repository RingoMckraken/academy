//! # Drill 3: the standard collections (reference solution)

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};

pub fn tally<'a>(sightings: &[&'a str]) -> HashMap<&'a str, u32> {
    let mut counts = HashMap::new();
    for &name in sightings {
        *counts.entry(name).or_insert(0) += 1;
    }
    counts
}

pub fn by_home<'a>(ships: &[(&'a str, &'a str)]) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut homes: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for &(ship, home) in ships {
        homes.entry(home).or_default().push(ship);
    }
    homes
}

pub fn visited_by_both(a: &[&str], b: &[&str]) -> Vec<String> {
    let a: HashSet<&str> = a.iter().copied().collect();
    let b: HashSet<&str> = b.iter().copied().collect();
    let mut both: Vec<String> = a.intersection(&b).map(|s| s.to_string()).collect();
    both.sort(); // HashSet order is random: sort before anyone sees it
    both
}

#[derive(Debug, Default)]
pub struct DockQueue {
    waiting: VecDeque<String>,
}

impl DockQueue {
    pub fn arrive(&mut self, ship: &str) {
        self.waiting.push_back(ship.to_string());
    }

    pub fn emergency(&mut self, ship: &str) {
        self.waiting.push_front(ship.to_string());
    }

    pub fn dock_next(&mut self) -> Option<String> {
        self.waiting.pop_front()
    }

    pub fn len(&self) -> usize {
        self.waiting.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

// Collecting into a BinaryHeap is O(n). Then pop the smallest (thanks to
// Reverse) until it's empty. `into_sorted_vec` would also work, but it
// returns ascending order of the *Reverse* values, i.e. latest first.
pub fn schedule(events: &[(u64, &str)]) -> Vec<(u64, String)> {
    let mut heap: BinaryHeap<Reverse<(u64, &str)>> = events.iter().map(|&e| Reverse(e)).collect();
    let mut ordered = Vec::with_capacity(heap.len());
    while let Some(Reverse((tick, name))) = heap.pop() {
        ordered.push((tick, name.to_string()));
    }
    ordered
}

// `b.1.cmp(&a.1)` sorts counts descending; `.then_with` breaks ties by
// word ascending. Comparisons compose with `Ordering::then`/`then_with`.
pub fn top_words(text: &str, k: usize) -> Vec<(String, u32)> {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut ranked: Vec<(&str, u32)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    ranked
        .into_iter()
        .take(k)
        .map(|(word, count)| (word.to_string(), count))
        .collect()
}
