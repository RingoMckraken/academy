//! Drill 5: benchmarking. Two ways to find a system's price table by
//! name: a linear scan and a sorted index with binary search. Write both,
//! prove they agree with a property test, then *measure* which is faster
//! and where the crossover is:
//!
//! ```sh
//! cargo bench -p ch12-drills
//! ```
//!
//! The benchmark is in `benches/d05_lookup.rs`.

/// A price table: the name and the prices are all the benchmark needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Station {
    pub name: String,
    pub fuel_price: u32,
}

/// Find `name` by checking every station in order. The first match wins.
pub fn find_linear<'a>(stations: &'a [Station], name: &str) -> Option<&'a Station> {
    stations.iter().find(|s| s.name == name)
}

/// The stations, sorted by name for binary search.
#[derive(Debug, Clone)]
pub struct StationIndex {
    stations: Vec<Station>,
}

impl StationIndex {
    /// Sort by name. When names repeat, keep the one that came **first**
    /// in `stations`, so the index agrees with `find_linear`.
    pub fn new(stations: &[Station]) -> StationIndex {
        let mut sorted = stations.to_vec();
        // Stable sort: equal names keep their input order, so the first
        // of each run is the one `find_linear` would return.
        sorted.sort_by(|a, b| a.name.cmp(&b.name));
        sorted.dedup_by(|later, earlier| later.name == earlier.name);
        StationIndex { stations: sorted }
    }

    pub fn len(&self) -> usize {
        self.stations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stations.is_empty()
    }

    pub fn find(&self, name: &str) -> Option<&Station> {
        self.stations
            .binary_search_by(|s| s.name.as_str().cmp(name))
            .ok()
            .map(|i| &self.stations[i])
    }
}

/// `count` stations with distinct, unsorted names: `"Station 0"`,
/// `"Station 7"`, … in a scrambled order. For tests and the benchmark.
pub fn stations(count: usize) -> Vec<Station> {
    // Multiplying by a number coprime to `count` visits every index once,
    // in a scrambled order. 7919 is prime, so it's coprime unless `count`
    // is a multiple of it; step past those.
    let mut step = 7919;
    while count > 0 && gcd(step, count) != 1 {
        step += 2;
    }
    (0..count)
        .map(|i| {
            let n = i * step % count.max(1);
            Station {
                name: format!("Station {n}"),
                fuel_price: (n as u32 % 97) + 3,
            }
        })
        .collect()
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}
