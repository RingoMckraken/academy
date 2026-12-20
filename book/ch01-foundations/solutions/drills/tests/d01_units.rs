// Copy of book/ch01-foundations/drills/tests/d01_units.rs, run against the solution crate.
use ch01_drills_solution::d01_units::*;

#[test]
fn tonnes_checked_add() {
    assert_eq!(Tonnes(2).checked_add(Tonnes(3)), Some(Tonnes(5)));
    assert_eq!(
        Tonnes(u32::MAX).checked_add(Tonnes(0)),
        Some(Tonnes(u32::MAX))
    );
    assert_eq!(Tonnes(u32::MAX).checked_add(Tonnes(1)), None);
}

#[test]
fn tonnes_saturating_sub() {
    assert_eq!(Tonnes(10).saturating_sub(Tonnes(4)), Tonnes(6));
    assert_eq!(Tonnes(4).saturating_sub(Tonnes(10)), Tonnes(0));
}

#[test]
fn tonnes_are_ordered() {
    // Derived Ord on a tuple struct compares the inner value.
    assert!(Tonnes(3) < Tonnes(7));
    assert_eq!(Tonnes(3).max(Tonnes(7)), Tonnes(7));
}

#[test]
fn kg_rounds_up() {
    assert_eq!(kg_to_tonnes(0), Some(Tonnes(0)));
    assert_eq!(kg_to_tonnes(1), Some(Tonnes(1)));
    assert_eq!(kg_to_tonnes(1000), Some(Tonnes(1)));
    assert_eq!(kg_to_tonnes(1001), Some(Tonnes(2)));
    assert_eq!(kg_to_tonnes(999_999), Some(Tonnes(1000)));
}

#[test]
fn kg_out_of_range() {
    let max_kg = u64::from(u32::MAX) * 1000;
    assert_eq!(kg_to_tonnes(max_kg), Some(Tonnes(u32::MAX)));
    assert_eq!(kg_to_tonnes(max_kg + 1), None);
    assert_eq!(kg_to_tonnes(u64::MAX), None);
}

#[test]
fn fuel_rounds_up() {
    assert_eq!(fuel_for_jump(10.0, 1.5), 15);
    assert_eq!(fuel_for_jump(10.1, 1.0), 11);
    assert_eq!(fuel_for_jump(0.0, 3.0), 0);
}

#[test]
fn fuel_handles_garbage_input() {
    assert_eq!(fuel_for_jump(-5.0, 2.0), 0);
    assert_eq!(fuel_for_jump(f64::NAN, 2.0), 0);
    assert_eq!(fuel_for_jump(f64::INFINITY, 1.0), u32::MAX);
    assert_eq!(fuel_for_jump(1e12, 1e3), u32::MAX);
}

#[test]
fn midpoint_does_not_overflow() {
    assert_eq!(midpoint_price(3, 4), 3);
    assert_eq!(midpoint_price(10, 20), 15);
    assert_eq!(midpoint_price(u32::MAX, u32::MAX), u32::MAX);
    assert_eq!(midpoint_price(0, u32::MAX), u32::MAX / 2);
}

#[test]
fn ticks_round_up_and_guard_zero_speed() {
    assert_eq!(ticks_to_arrive(10, 3), Some(4));
    assert_eq!(ticks_to_arrive(9, 3), Some(3));
    assert_eq!(ticks_to_arrive(0, 5), Some(0));
    assert_eq!(ticks_to_arrive(5, 0), None);
}
