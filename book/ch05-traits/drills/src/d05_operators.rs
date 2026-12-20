//! # Drill 5: operator overloading
//!
//! Every operator is a trait in `std::ops`: `a + b` is `Add::add(a, b)`,
//! `-a` is `Neg::neg(a)`, and `a += b` is `AddAssign::add_assign(&mut a, b)`.
//! Implement the trait and the operator works for your type. (Java can't do
//! this at all, and Go doesn't allow it.)
//!
//! A velocity or position type is the classic case, and your future game
//! will have one. But not every type deserves operators. **Should `Credits`
//! implement `Add`?** `+` can't return an error, so it would have to panic or
//! wrap on overflow. That's why Drift's `Credits` has `checked_add`
//! instead. Use operators when the operation can't fail, or when failure
//! really is a bug.
//!
//! Run: `cargo test -p ch05-drills --test d05_operators`

use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    pub fn new(x: f64, y: f64) -> Vec2 {
        Vec2 { x, y }
    }

    pub fn length(self) -> f64 {
        todo!()
    }
}

/// `type Output` is an associated type: what `a + b` evaluates to. It
/// doesn't have to be `Self`. A `Point - Point` could give a `Vec2`.
impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        todo!()
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, other: Vec2) -> Vec2 {
        todo!()
    }
}

impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        todo!()
    }
}

/// `velocity * 2.0`: the right-hand side is a different type. `Mul<f64>`
/// says "Vec2 can be multiplied by an f64".
impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, scale: f64) -> Vec2 {
        todo!()
    }
}

/// `2.0 * velocity`: implementing a std trait for a std type (`f64`)?
/// It's allowed, because the trait has a local type in it (`Mul<Vec2>`).
/// The orphan rule needs *one* local type in the impl, not necessarily
/// the `Self` type.
impl Mul<Vec2> for f64 {
    type Output = Vec2;
    fn mul(self, v: Vec2) -> Vec2 {
        todo!()
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, other: Vec2) {
        todo!()
    }
}

/// Lets `iter.sum::<Vec2>()` work: the total of a list of displacements.
impl Sum for Vec2 {
    fn sum<I: Iterator<Item = Vec2>>(iter: I) -> Vec2 {
        todo!()
    }
}

/// Where a ship is after `ticks` steps, starting at `position` and moving
/// by `velocity` each step. Use the operators you just wrote.
pub fn position_after(position: Vec2, velocity: Vec2, ticks: u32) -> Vec2 {
    todo!()
}
