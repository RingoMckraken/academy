// Copy of book/ch12-testing/drills/tests/d05_bench.rs, run against the solution crate.
use ch12_drills_solution::d05_bench::*;
use proptest::prelude::*;

fn station(name: &str, fuel_price: u32) -> Station {
    Station {
        name: name.to_string(),
        fuel_price,
    }
}

#[test]
fn linear_finds_the_first_match() {
    let list = [station("Sol", 1), station("Vega", 2), station("Sol", 3)];
    assert_eq!(find_linear(&list, "Sol").unwrap().fuel_price, 1);
    assert_eq!(find_linear(&list, "Vega").unwrap().fuel_price, 2);
    assert_eq!(find_linear(&list, "Tau"), None);
}

#[test]
fn the_index_agrees_on_duplicates() {
    let list = [station("Sol", 1), station("Vega", 2), station("Sol", 3)];
    let index = StationIndex::new(&list);
    assert_eq!(index.len(), 2);
    assert_eq!(index.find("Sol").unwrap().fuel_price, 1);
    assert_eq!(index.find("Tau"), None);
    assert!(StationIndex::new(&[]).is_empty());
}

#[test]
fn generated_stations_are_distinct_and_scrambled() {
    for count in [0, 1, 2, 7919, 10_000] {
        let list = stations(count);
        assert_eq!(list.len(), count);
        let mut names: Vec<&str> = list.iter().map(|s| s.name.as_str()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), count, "{count}: names repeat");
    }
    let list = stations(1_000);
    assert!(
        !list.windows(2).all(|w| w[0].name <= w[1].name),
        "already sorted: the benchmark would flatter the linear scan"
    );
}

/// Names from a small set, so lists have duplicates and lookups often hit.
fn small_name() -> impl Strategy<Value = String> {
    prop::sample::select(vec!["Sol", "Vega", "Tau", "Altair", "Kepler", "Ixion"])
        .prop_map(String::from)
}

proptest! {
    /// The two lookups are interchangeable: same answer for every list and
    /// every name, including duplicates and misses.
    #[test]
    fn the_index_and_the_scan_agree(
        list in prop::collection::vec((small_name(), 0u32..100), 0..30),
        name in small_name(),
    ) {
        let list: Vec<Station> = list.into_iter().map(|(n, p)| station(&n, p)).collect();
        let index = StationIndex::new(&list);
        prop_assert_eq!(index.find(&name), find_linear(&list, &name));
    }
}
