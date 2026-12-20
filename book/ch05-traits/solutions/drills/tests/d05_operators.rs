// Copy of book/ch05-traits/drills/tests/d05_operators.rs, run against the solution crate.
use ch05_drills_solution::d05_operators::*;

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

#[test]
fn arithmetic() {
    assert_eq!(v(1.0, 2.0) + v(3.0, -1.0), v(4.0, 1.0));
    assert_eq!(v(1.0, 2.0) - v(3.0, -1.0), v(-2.0, 3.0));
    assert_eq!(-v(1.0, -2.0), v(-1.0, 2.0));
}

#[test]
fn scaling_both_ways() {
    assert_eq!(v(1.5, -2.0) * 2.0, v(3.0, -4.0));
    assert_eq!(2.0 * v(1.5, -2.0), v(3.0, -4.0));
}

#[test]
fn add_assign() {
    let mut position = Vec2::ZERO;
    position += v(1.0, 1.0);
    position += v(2.0, 0.5);
    assert_eq!(position, v(3.0, 1.5));
}

#[test]
fn length() {
    assert_eq!(v(3.0, 4.0).length(), 5.0);
    assert_eq!(Vec2::ZERO.length(), 0.0);
}

#[test]
fn sum_of_displacements() {
    let legs = [v(1.0, 0.0), v(0.0, 2.0), v(-3.0, 1.0)];
    let total: Vec2 = legs.iter().copied().sum();
    assert_eq!(total, v(-2.0, 3.0));
    assert_eq!(Vec::<Vec2>::new().into_iter().sum::<Vec2>(), Vec2::ZERO);
}

#[test]
fn movement() {
    assert_eq!(position_after(v(1.0, 1.0), v(2.0, -1.0), 3), v(7.0, -2.0));
    assert_eq!(position_after(v(1.0, 1.0), v(2.0, -1.0), 0), v(1.0, 1.0));
}
