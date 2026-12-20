// Copy of book/ch03-patterns/drills/tests/d02_slice_patterns.rs, run against the solution crate.
use ch03_drills_solution::d02_slice_patterns::*;

#[test]
fn coords() {
    assert_eq!(parse_coords(&["3", "-7"]), Some((3, -7)));
    assert_eq!(parse_coords(&["3"]), None);
    assert_eq!(parse_coords(&["3", "4", "5"]), None);
    assert_eq!(parse_coords(&["x", "4"]), None);
    assert_eq!(parse_coords(&["3", "4.5"]), None);
    assert_eq!(parse_coords(&[]), None);
}

#[test]
fn routes() {
    assert_eq!(route_summary(&[]), "nowhere");
    assert_eq!(route_summary(&["Sol"]), "stay at Sol");
    assert_eq!(route_summary(&["Sol", "Vega"]), "Sol to Vega");
    assert_eq!(
        route_summary(&["Sol", "Kepler", "Vega"]),
        "Sol to Vega via 1 stop"
    );
    assert_eq!(
        route_summary(&["Sol", "A", "B", "Vega"]),
        "Sol to Vega via 2 stops"
    );
}

#[test]
fn spikes() {
    assert!(ends_in_spike(&[1, 5, 2]));
    assert!(ends_in_spike(&[9, 9, 1, 5, 2]));
    assert!(!ends_in_spike(&[1, 5, 5]));
    assert!(!ends_in_spike(&[5, 5, 2]));
    assert!(!ends_in_spike(&[1, 2, 3]));
    assert!(!ends_in_spike(&[1, 9]));
    assert!(!ends_in_spike(&[]));
}

#[test]
fn recursive_sum() {
    assert_eq!(sum_recursive(&[]), 0);
    assert_eq!(sum_recursive(&[7]), 7);
    assert_eq!(sum_recursive(&[1, 2, 3, 4]), 10);
    assert_eq!(
        sum_recursive(&[u32::MAX, u32::MAX]),
        2 * u64::from(u32::MAX)
    );
}

#[test]
fn scanner_commands() {
    assert_eq!(scanner(&[]), "no command");
    assert_eq!(scanner(&["ping"]), "pong");
    assert_eq!(scanner(&["scan"]), "scanning all sectors");
    assert_eq!(scanner(&["scan", "7G"]), "scanning sector 7G");
    assert_eq!(
        scanner(&["scan", "7G", "8H"]),
        "scan takes at most one sector"
    );
    assert_eq!(scanner(&["ping", "extra"]), "unknown: ping");
    assert_eq!(scanner(&["warp", "9"]), "unknown: warp");
}
