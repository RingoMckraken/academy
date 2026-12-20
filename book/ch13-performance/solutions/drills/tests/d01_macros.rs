// Copy of book/ch13-performance/drills/tests/d01_macros.rs, run against the solution crate.
use std::cell::Cell;
use std::collections::HashMap;

use ch13_drills_solution::{assert_between, count, hashmap, id_type, max_of};

// --- hashmap! -------------------------------------------------------------

#[test]
fn hashmap_literal() {
    let prices: HashMap<&str, i32> = hashmap! { "water" => 10, "ore" => 35 };
    assert_eq!(prices.len(), 2);
    assert_eq!(prices["ore"], 35);
}

#[test]
fn hashmap_allows_a_trailing_comma_and_nothing_at_all() {
    let one: HashMap<i32, char> = hashmap! {
        1 => 'a',
    };
    assert_eq!(one[&1], 'a');
    let none: HashMap<u8, u8> = hashmap! {};
    assert!(none.is_empty());
}

#[test]
fn hashmap_reserves_exactly_enough() {
    let map: HashMap<i32, i32> = hashmap! { 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 5 };
    // `with_capacity(5)` may round up, but it never needs to grow, so
    // the capacity is the smallest the map would choose for 5 entries.
    assert_eq!(
        map.capacity(),
        HashMap::<i32, i32>::with_capacity(5).capacity()
    );
}

#[test]
fn hashmap_keys_and_values_are_expressions() {
    let base = 10;
    let map: HashMap<String, i32> =
        hashmap! { format!("k{}", 1) => base * 2, "k2".to_string() => base + 1 };
    assert_eq!(map["k1"], 20);
    assert_eq!(map["k2"], 11);
}

// --- count! ---------------------------------------------------------------

#[test]
fn count_counts_token_trees() {
    assert_eq!(count!(), 0);
    assert_eq!(count!(a), 1);
    assert_eq!(count!(a b c), 3);
    assert_eq!(count!(1 "two" (three four) [5]), 4, "brackets are one tree");
}

// --- max_of! --------------------------------------------------------------

#[test]
fn max_of_one_or_many() {
    // The types are written out so the tests compile against the stub.
    let one: i32 = max_of!(7);
    let many: i32 = max_of!(3, 9, 4);
    let floats: f64 = max_of!(2.5, -1.0);
    let words: &str = max_of!("pear", "apple", "zucchini",);
    assert_eq!((one, many, floats, words), (7, 9, 2.5, "zucchini"));
}

#[test]
fn max_of_evaluates_each_argument_once() {
    let calls = Cell::new(0);
    let next = |v: i32| {
        calls.set(calls.get() + 1);
        v
    };
    let biggest: i32 = max_of!(next(1), next(5), next(3));
    assert_eq!(biggest, 5);
    assert_eq!(calls.get(), 3, "three arguments, three calls");
}

// --- assert_between! --------------------------------------------------------

#[test]
fn assert_between_passes_inside_the_range() {
    assert_between!(5, 1, 10);
    assert_between!(1, 1, 1);
    let price = 42u64;
    assert_between!(price, 1, 100, "a sane price");
}

#[test]
#[should_panic(expected = "price * 3 = 126, expected between 1 and 100")]
fn assert_between_names_the_expression() {
    let price = 42;
    assert_between!(price * 3, 1, 100);
}

#[test]
#[should_panic(expected = "fuel for Wren")]
fn assert_between_adds_a_formatted_message() {
    let ship = "Wren";
    assert_between!(-1, 0, 100, "fuel for {}", ship);
}

#[test]
fn assert_between_evaluates_the_value_once() {
    let calls = Cell::new(0);
    let read = || {
        calls.set(calls.get() + 1);
        50
    };
    assert_between!(read(), 0, 100);
    assert_eq!(calls.get(), 1);
}

// --- id_type! ---------------------------------------------------------------

id_type!(ProbeId, "PRB");
id_type!(DockId, "DOCK");

#[test]
fn ids_display_with_their_prefix() {
    assert_eq!(ProbeId(7).to_string(), "PRB-0007");
    assert_eq!(DockId(12345).to_string(), "DOCK-12345");
}

#[test]
fn ids_parse_back() {
    assert_eq!("PRB-0007".parse::<ProbeId>(), Ok(ProbeId(7)));
    assert_eq!("DOCK-0042".parse::<DockId>(), Ok(DockId(42)));
    assert!("DOCK-0042".parse::<ProbeId>().is_err(), "wrong prefix");
    assert!("PRB-".parse::<ProbeId>().is_err());
    assert!("PRB-x1".parse::<ProbeId>().is_err());
}

#[test]
fn ids_are_ordinary_types() {
    let mut ids = vec![ProbeId(3), ProbeId(1), ProbeId(2)];
    ids.sort();
    assert_eq!(ids, [ProbeId(1), ProbeId(2), ProbeId(3)]);
    let set: std::collections::HashSet<DockId> = [DockId(1), DockId(1)].into();
    assert_eq!(set.len(), 1);
}
