//! # Drill 1: numbers, casts and newtypes
//!
//! Reference solution. Read the notes on each function: knowing *why* the
//! std method fits matters more than the code.

/// Mass in whole tonnes. A *newtype*: a one-field tuple struct that wraps a
/// primitive so the compiler can't confuse it with other `u32`s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tonnes(pub u32);

impl Tonnes {
    /// Every primitive integer has `checked_*`, `saturating_*`,
    /// `wrapping_*` and `overflowing_*`. `Option::map` with the tuple-struct
    /// constructor (`Tonnes` is also a function `u32 -> Tonnes`) wraps the
    /// result back up.
    pub fn checked_add(self, other: Tonnes) -> Option<Tonnes> {
        self.0.checked_add(other.0).map(Tonnes)
    }

    pub fn saturating_sub(self, other: Tonnes) -> Tonnes {
        Tonnes(self.0.saturating_sub(other.0))
    }
}

/// `div_ceil` exists on unsigned integers. Do the arithmetic in the wide type
/// (u64) and only narrow at the end with `TryFrom`, which can fail, unlike
/// `as`, which would silently truncate.
pub fn kg_to_tonnes(kg: u64) -> Option<Tonnes> {
    let tonnes = kg.div_ceil(1000);
    u32::try_from(tonnes).ok().map(Tonnes)
}

/// The whole trick: float -> int `as` casts *saturate* (and NaN becomes 0).
/// Negative -> 0, +inf or huge -> u32::MAX. That's exactly the spec, so one
/// line does it. The int -> int casts are the dangerous ones (they truncate).
pub fn fuel_for_jump(distance_ly: f64, burn_rate: f64) -> u32 {
    (distance_ly * burn_rate).ceil() as u32
}

/// `(a + b) / 2` overflows when both are large. `u32::midpoint` is the std
/// answer. Alternatives: widen to u64, or `a / 2 + b / 2 + (a % 2 + b % 2) / 2`.
pub fn midpoint_price(a: u32, b: u32) -> u32 {
    a.midpoint(b)
}

/// Integer division by zero *panics* in Rust (there is no ArithmeticException
/// to catch, and no Go-style runtime error value). `checked_div` would also
/// work, but we need ceiling division, so guard explicitly.
pub fn ticks_to_arrive(distance: u32, speed: u32) -> Option<u32> {
    if speed == 0 {
        None
    } else {
        Some(distance.div_ceil(speed))
    }
}
