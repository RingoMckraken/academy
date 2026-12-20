// Copy of book/ch05-traits/drills/tests/d02_generics.rs, run against the solution crate.
use ch05_drills_solution::d02_generics::*;

#[test]
fn largest_of_copy_types() {
    assert_eq!(largest(&[3, 9, 2, 9]), Some(9));
    assert_eq!(largest(&[1.5, -2.0]), Some(1.5));
    assert_eq!(largest(&['a', 'z', 'q']), Some('z'));
    assert_eq!(largest::<u8>(&[]), None);
}

#[test]
fn largest_by_reference() {
    let names = vec!["Vega".to_string(), "Sol".to_string(), "Wolf".to_string()];
    assert_eq!(largest_ref(&names), Some(&"Wolf".to_string()));
    assert_eq!(largest_ref::<String>(&[]), None);
}

#[test]
fn bounded_construction() {
    assert!(Bounded::new(5, 0, 10).is_some());
    assert!(Bounded::new(0, 0, 0).is_some());
    assert!(Bounded::new(11, 0, 10).is_none());
    assert!(Bounded::new(5, 10, 0).is_none(), "min > max");
    assert!(Bounded::new(f64::NAN, 0.0, 1.0).is_none());
}

#[test]
fn bounded_set_clamps() {
    let mut fuel = Bounded::new(50u32, 0, 100).unwrap();
    assert!(!fuel.set(80));
    assert_eq!(fuel.get(), 80);
    assert!(fuel.set(500));
    assert_eq!(fuel.get(), 100);
    assert!(fuel.is_at_max());
    assert!(!fuel.set(0));
    assert_eq!(fuel.get(), 0);

    let mut shield = Bounded::new(0.5, 0.0, 1.0).unwrap();
    assert!(shield.set(-0.25));
    assert_eq!(shield.get(), 0.0);
}

#[test]
fn bounded_display() {
    assert_eq!(Bounded::new(40, 0, 100).unwrap().to_string(), "40 [0..100]");
    assert_eq!(
        Bounded::new(0.5, 0.0, 1.0).unwrap().to_string(),
        "0.5 [0..1]"
    );
}

#[test]
fn counting() {
    assert_eq!(count_within(&[1, 5, 10, 15], 5, 10), 2);
    assert_eq!(count_within(&["ore", "fuel", "water"], "f", "p"), 2);
    assert_eq!(count_within::<i32>(&[], 0, 1), 0);
}
