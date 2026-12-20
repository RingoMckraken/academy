// Copy of book/ch06-iterators/drills/tests/d01_adapters.rs, run against the solution crate.
use ch06_drills_solution::d01_adapters::*;

const fn lot(commodity: &'static str, quantity: u32, unit_price: u32, origin: &'static str) -> Lot {
    Lot {
        commodity,
        quantity,
        unit_price,
        origin,
    }
}

const MANIFEST: [Lot; 4] = [
    lot("Food", 10, 20, "Kepler"),
    lot("Ore", 50, 35, "Barnard"),
    lot("Water", 30, 10, "Kepler"),
    lot("Medicine", 5, 90, "Vega"),
];

#[test]
fn totals() {
    assert_eq!(total_value(&MANIFEST), 200 + 1750 + 300 + 450);
    assert_eq!(total_value(&[]), 0);
}

#[test]
fn filtering() {
    assert_eq!(valuable(&MANIFEST, 300), ["Ore", "Medicine"]);
    assert!(valuable(&MANIFEST, 10_000).is_empty());
}

#[test]
fn minimum() {
    assert_eq!(cheapest(&MANIFEST).map(|l| l.commodity), Some("Water"));
    let tied = [lot("A", 1, 5, "x"), lot("B", 1, 5, "y")];
    assert_eq!(cheapest(&tied).map(|l| l.commodity), Some("A"));
    assert_eq!(cheapest(&[]), None);
}

#[test]
fn predicates() {
    assert!(!all_from(&MANIFEST, "Kepler"));
    assert!(all_from(&MANIFEST[..1], "Kepler"));
    assert!(all_from(&[], "anywhere"));
    assert_eq!(first_at_least(&MANIFEST, 35), Some(1));
    assert_eq!(first_at_least(&MANIFEST, 91), None);
}

#[test]
fn windows_and_scan() {
    assert_eq!(changes(&[10, 12, 9, 9]), [2, -3, 0]);
    assert!(changes(&[5]).is_empty());
    assert_eq!(running_total(&[3, 1, 4]), [3, 4, 8]);
    assert!(running_total(&[]).is_empty());
}

#[test]
fn zip_and_step() {
    assert_eq!(
        label(&["Sol", "Vega", "Wolf"], &[3, 7]),
        ["Sol: 3", "Vega: 7"]
    );
    assert_eq!(every_other(&[1, 2, 3, 4, 5]), [1, 3, 5]);
    assert_eq!(leading_nonzero(&[5, 2, 0, 7]), 2);
    assert_eq!(leading_nonzero(&[]), 0);
}

#[test]
fn laziness_makes_infinite_ranges_usable() {
    assert_eq!(squares_above(10, 3), [16, 25, 36]);
    assert!(squares_above(10, 0).is_empty());
}

#[test]
fn reversing() {
    assert_eq!(route_back(&MANIFEST[..2]), "Barnard <- Kepler");
    assert_eq!(route_back(&MANIFEST), "Vega <- Kepler <- Barnard <- Kepler");
    assert_eq!(route_back(&[]), "");
}
