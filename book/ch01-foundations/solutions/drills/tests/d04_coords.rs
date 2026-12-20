// Copy of book/ch01-foundations/drills/tests/d04_coords.rs, run against the solution crate.
use ch01_drills_solution::d04_coords::{Coord, count_unique};

#[test]
fn construct_and_compare() {
    let a = Coord::new(3, -2);
    assert_eq!(a.x, 3);
    assert_eq!(a.y, -2);
    assert_eq!(a, Coord { x: 3, y: -2 });
    assert_ne!(a, Coord::ORIGIN);
}

#[test]
fn default_is_origin() {
    assert_eq!(Coord::default(), Coord::ORIGIN);
}

#[test]
fn is_copy() {
    let a = Coord::new(1, 1);
    let b = a; // with Copy this duplicates; without it, `a` would be moved
    let _ = a.manhattan(b); // `self` by value: still fine because Copy
    assert_eq!(a, b);
}

#[test]
fn counts_unique_coords() {
    let coords = [
        Coord::new(0, 0),
        Coord::new(1, 0),
        Coord::new(0, 0),
        Coord::new(0, 1),
        Coord::new(1, 0),
    ];
    assert_eq!(count_unique(&coords), 3);
    assert_eq!(count_unique(&[]), 0);
}

#[test]
fn debug_and_display() {
    let c = Coord::new(3, -2);
    assert_eq!(format!("{c:?}"), "Coord { x: 3, y: -2 }");
    assert_eq!(c.to_string(), "(3, -2)");
    assert_eq!(format!("at {c}"), "at (3, -2)");
}

#[test]
fn manhattan_distance() {
    assert_eq!(Coord::new(1, 1).manhattan(Coord::new(4, 5)), 7);
    assert_eq!(Coord::new(4, 5).manhattan(Coord::new(1, 1)), 7);
    assert_eq!(Coord::ORIGIN.manhattan(Coord::ORIGIN), 0);
}

#[test]
fn manhattan_at_the_extremes() {
    let a = Coord::new(i32::MIN, i32::MIN);
    let b = Coord::new(i32::MAX, i32::MAX);
    assert_eq!(a.manhattan(b), 2 * u64::from(u32::MAX));
}

#[test]
fn euclidean_distance() {
    let d = Coord::new(0, 0).distance(Coord::new(3, 4));
    assert!((d - 5.0).abs() < 1e-9, "expected 5.0, got {d}");
}

#[test]
fn neighbors_in_compass_order() {
    let n = Coord::new(5, 5).neighbors();
    assert_eq!(
        n,
        [
            Coord::new(5, 6),
            Coord::new(6, 5),
            Coord::new(5, 4),
            Coord::new(4, 5)
        ]
    );
}
