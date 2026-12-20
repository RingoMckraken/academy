//! Chapter 5 acceptance tests: the `Rng` trait, `SplitMix64`, and a seeded
//! starting world.

use drift::domain::{Commodity, SystemId};
use drift::rng::{Rng, SplitMix64};
use drift::scenario::starter_world;

/// A test double: replays a fixed list of values, cycling. Implementing only
/// `next_u64` must be enough, because every other method has a default.
struct Scripted {
    values: Vec<u64>,
    next: usize,
}

impl Scripted {
    fn new(values: &[u64]) -> Scripted {
        Scripted {
            values: values.to_vec(),
            next: 0,
        }
    }
}

impl Rng for Scripted {
    fn next_u64(&mut self) -> u64 {
        let value = self.values[self.next % self.values.len()];
        self.next += 1;
        value
    }
}

const AWKWARD: [u64; 6] = [0, 1, 7, 1 << 32, u64::MAX - 1, u64::MAX];

#[test]
fn splitmix64_matches_the_reference_algorithm() {
    let mut rng = SplitMix64::new(0);
    assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
    assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
    assert_eq!(rng.next_u64(), 0x06C4_5D18_8009_454F);
}

#[test]
fn same_seed_same_sequence() {
    let mut a = SplitMix64::new(42);
    let mut b = SplitMix64::new(42);
    for _ in 0..100 {
        assert_eq!(a.next_u64(), b.next_u64());
    }
    let mut c = SplitMix64::new(43);
    assert_ne!(SplitMix64::new(42).next_u64(), c.next_u64());
}

#[test]
fn next_f64_is_in_the_unit_interval() {
    let mut rng = Scripted::new(&AWKWARD);
    for _ in 0..AWKWARD.len() {
        let x = rng.next_f64();
        assert!((0.0..1.0).contains(&x), "{x} outside [0, 1)");
    }
}

#[test]
fn below_stays_below() {
    let mut rng = Scripted::new(&AWKWARD);
    for n in [1, 2, 3, 10, 1000, u32::MAX] {
        for _ in 0..AWKWARD.len() {
            let x = rng.below(n);
            assert!(x < n, "below({n}) gave {x}");
        }
    }
}

#[test]
#[should_panic]
fn below_zero_is_a_bug() {
    SplitMix64::new(1).below(0);
}

#[test]
fn between_is_inclusive() {
    let mut rng = Scripted::new(&AWKWARD);
    for (low, high) in [
        (5, 5),
        (0, 1),
        (80, 120),
        (0, u32::MAX),
        (u32::MAX - 1, u32::MAX),
    ] {
        for _ in 0..AWKWARD.len() {
            let x = rng.between(low, high);
            assert!((low..=high).contains(&x), "between({low}, {high}) gave {x}");
        }
    }
    // Both ends are reachable.
    let mut rng = SplitMix64::new(9);
    let rolls: Vec<u32> = (0..200).map(|_| rng.between(1, 3)).collect();
    assert!(rolls.contains(&1) && rolls.contains(&3));
}

#[test]
fn chance_extremes() {
    let mut rng = Scripted::new(&AWKWARD);
    for _ in 0..AWKWARD.len() {
        assert!(!rng.chance(0.0));
        assert!(rng.chance(1.0));
    }
}

#[test]
fn shuffle_is_a_deterministic_permutation() {
    let mut items: Vec<u32> = (0..20).collect();
    SplitMix64::new(7).shuffle(&mut items);
    let mut again: Vec<u32> = (0..20).collect();
    SplitMix64::new(7).shuffle(&mut again);
    assert_eq!(items, again, "same seed, same shuffle");
    assert_ne!(items, (0..20).collect::<Vec<_>>(), "it actually shuffled");
    let mut sorted = items.clone();
    sorted.sort();
    assert_eq!(
        sorted,
        (0..20).collect::<Vec<_>>(),
        "nothing lost or duplicated"
    );

    let mut empty: [u8; 0] = [];
    SplitMix64::new(1).shuffle(&mut empty);
}

#[test]
fn usable_as_a_trait_object() {
    // `Rng` must be dyn-compatible: no generic methods without `where Self: Sized`.
    let mut concrete = SplitMix64::new(3);
    let rng: &mut dyn Rng = &mut concrete;
    assert!(rng.below(6) < 6);
}

fn all_stock(seed: u64) -> Vec<u32> {
    let world = starter_world(seed);
    let mut stock = Vec::new();
    for system in world.systems() {
        for c in Commodity::ALL {
            stock.push(system.market.stock_of(c));
        }
    }
    stock
}

#[test]
fn starter_world_is_seeded() {
    assert_eq!(all_stock(1), all_stock(1), "same seed, same world");
    assert_ne!(all_stock(1), all_stock(2), "different seeds differ");
    assert!(starter_world(5).system(SystemId(1)).is_some());
}
