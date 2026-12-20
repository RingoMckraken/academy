//! # Drill 1: iterator adapters (reference solution)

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

pub fn total_value(lots: &[Lot]) -> u64 {
    lots.iter().map(Lot::value).sum()
}

// `filter` gets `&&Lot` (a reference to the iterator's `&Lot` item), and
// auto-deref makes `lot.value()` work anyway.
pub fn valuable(lots: &[Lot], min_value: u64) -> Vec<&'static str> {
    lots.iter()
        .filter(|lot| lot.value() > min_value)
        .map(|lot| lot.commodity)
        .collect()
}

// min_by_key returns the *first* minimum, which is what the spec wants.
// (max_by_key returns the *last* maximum. Read the docs when ties matter.)
pub fn cheapest(lots: &[Lot]) -> Option<&Lot> {
    lots.iter().min_by_key(|lot| lot.unit_price)
}

pub fn all_from(lots: &[Lot], origin: &str) -> bool {
    lots.iter().all(|lot| lot.origin == origin)
}

pub fn first_at_least(lots: &[Lot], price: u32) -> Option<usize> {
    lots.iter().position(|lot| lot.unit_price >= price)
}

// `windows(2)` yields overlapping sub-slices: [a, b], [b, c], ... A slice
// pattern pulls the pair apart. The `else` can't happen, because windows(2)
// always yields length-2 slices, but the compiler doesn't know that.
pub fn changes(prices: &[u32]) -> Vec<i64> {
    prices
        .windows(2)
        .map(|pair| {
            let [a, b] = pair else {
                unreachable!("windows(2)")
            };
            i64::from(*b) - i64::from(*a)
        })
        .collect()
}

// `scan` threads state through the iteration and yields a value per step.
pub fn running_total(values: &[u32]) -> Vec<u32> {
    values
        .iter()
        .scan(0, |total, &v| {
            *total += v;
            Some(*total)
        })
        .collect()
}

pub fn label(names: &[&str], values: &[u32]) -> Vec<String> {
    names
        .iter()
        .zip(values)
        .map(|(name, value)| format!("{name}: {value}"))
        .collect()
}

pub fn every_other(values: &[u32]) -> Vec<u32> {
    values.iter().step_by(2).copied().collect()
}

pub fn leading_nonzero(stock: &[u32]) -> usize {
    stock.iter().take_while(|&&n| n != 0).count()
}

// Infinite, yet it finishes: `take(n)` stops pulling after n items.
pub fn squares_above(above: u64, n: usize) -> Vec<u64> {
    (1u64..)
        .map(|x| x * x)
        .filter(|&sq| sq > above)
        .take(n)
        .collect()
}

pub fn route_back(lots: &[Lot]) -> String {
    lots.iter()
        .rev()
        .map(|lot| lot.origin)
        .collect::<Vec<_>>()
        .join(" <- ")
}
