// Copy of book/ch06-iterators/drills/tests/d03_collections.rs, run against the solution crate.
use std::collections::HashMap;

use ch06_drills_solution::d03_collections::*;

#[test]
fn tallying() {
    let counts = tally(&["ore", "food", "ore", "ore"]);
    assert_eq!(counts, HashMap::from([("ore", 3), ("food", 1)]));
    assert!(tally(&[]).is_empty());
}

#[test]
fn grouping_sorted() {
    let homes = by_home(&[("Wren", "Vega"), ("Kestrel", "Sol"), ("Ibis", "Vega")]);
    let keys: Vec<&str> = homes.keys().copied().collect();
    assert_eq!(keys, ["Sol", "Vega"], "BTreeMap keys come out sorted");
    assert_eq!(homes["Vega"], ["Wren", "Ibis"]);
}

#[test]
fn set_intersection() {
    assert_eq!(
        visited_by_both(&["Sol", "Vega", "Wolf", "Sol"], &["Wolf", "Kepler", "Sol"]),
        ["Sol", "Wolf"]
    );
    assert!(visited_by_both(&["Sol"], &[]).is_empty());
}

#[test]
fn dock_queue() {
    let mut q = DockQueue::default();
    q.arrive("Kestrel");
    q.arrive("Wren");
    q.emergency("Medevac");
    assert_eq!(q.len(), 3);
    assert_eq!(q.dock_next().as_deref(), Some("Medevac"));
    assert_eq!(q.dock_next().as_deref(), Some("Kestrel"));
    assert_eq!(q.dock_next().as_deref(), Some("Wren"));
    assert_eq!(q.dock_next(), None);
    assert!(q.is_empty());
}

#[test]
fn priority_schedule() {
    let events = [(5, "refuel"), (2, "depart"), (5, "arrive"), (9, "trade")];
    assert_eq!(
        schedule(&events),
        [
            (2, "depart".to_string()),
            (5, "arrive".to_string()),
            (5, "refuel".to_string()),
            (9, "trade".to_string()),
        ]
    );
    assert!(schedule(&[]).is_empty());
}

#[test]
fn ranking() {
    let log = "dock trade dock depart trade dock wait";
    assert_eq!(
        top_words(log, 2),
        [("dock".to_string(), 3), ("trade".to_string(), 2)]
    );
    assert_eq!(
        top_words("b a c", 5),
        [
            ("a".to_string(), 1),
            ("b".to_string(), 1),
            ("c".to_string(), 1)
        ]
    );
}
