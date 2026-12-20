//! # Drill 1: numbers, casts and newtypes
//!
//! Rust has no implicit numeric conversions and it panics on overflow in
//! debug builds. Every function here has an edge case that would be a silent
//! bug in Java or Go. The tests cover the edges, so read them.
//!
//! Before you start, skim the inherent methods on `u32` in the std docs
//! (`checked_add`, `saturating_sub`, `div_ceil`, `midpoint`, ...). Most of
//! this drill is "find the right method", which is the real skill.
//!
//! Run: `cargo test -p ch01-drills --test d01_units`

/// Mass in whole tonnes.
///
/// This is a *newtype*: a one-field tuple struct that wraps a primitive. It costs
/// nothing at runtime, but `Tonnes` and a plain `u32` (or a `Credits`) can't be
/// mixed up any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tonnes(pub u32);

impl Tonnes {
    /// Add two masses. Return `None` if the sum overflows `u32`.
    pub fn checked_add(self, other: Tonnes) -> Option<Tonnes> {
        todo!()
    }

    /// Subtract `other`, clamping at zero instead of underflowing.
    pub fn saturating_sub(self, other: Tonnes) -> Tonnes {
        todo!()
    }
}

/// Convert kilograms to whole tonnes, **rounding up** (a 1 kg parcel still
/// takes a 1 t slot).
///
/// Return `None` if the result doesn't fit in a `u32`.
/// Don't use `as` to narrow the integer. Find out what it does to
/// out-of-range values and why that's wrong here.
pub fn kg_to_tonnes(kg: u64) -> Option<Tonnes> {
    todo!()
}

/// Fuel needed for a jump: `distance_ly * burn_rate`, rounded **up** to a
/// whole unit.
///
/// Bad input must not panic: negative or NaN gives 0, and anything too big
/// for `u32` gives `u32::MAX`.
/// Hint: look up exactly what `as` does when casting a float to an int. The
/// answer may surprise you (pleasantly).
pub fn fuel_for_jump(distance_ly: f64, burn_rate: f64) -> u32 {
    todo!()
}

/// The price halfway between `a` and `b`, rounded down.
/// Must not overflow even when both are near `u32::MAX`.
pub fn midpoint_price(a: u32, b: u32) -> u32 {
    todo!()
}

/// How many whole ticks a ship moving `speed` units per tick needs to cover
/// `distance` (rounded up: a partial tick still costs a tick).
/// `speed == 0` means the ship can't move: return `None`.
pub fn ticks_to_arrive(distance: u32, speed: u32) -> Option<u32> {
    todo!()
}
