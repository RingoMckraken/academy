//! # Drill 4: derives, `Copy`, and implementing a trait by hand
//!
//! `Coord` starts with a few derives so the tests can compare and print it.
//! Two of the tasks below need more than that, and you'll find out what's
//! missing the way you would in real code: by writing the function and
//! reading the compiler error **in your own code**.
//!
//! - `count_unique` should use a `HashSet<Coord>`. The compiler will tell you
//!   what `Coord` is missing. Add the derives it asks for, and nothing else.
//!   Each derive is a public promise.
//! - `Display` can't be derived, because there's no single obvious
//!   human-readable format. The impl is already here with a `todo!()` body.
//!   The skeleton is in the chapter README under "Implementing Display".
//!
//! Then ask yourself *why* `Copy` and `Hash` are opt-in.
//!
//! Run: `cargo test -p ch01-drills --test d04_coords`

use std::collections::HashSet;
use std::fmt;

// Debug: `{:?}` and assert_eq! messages. Clone + Copy: pass by value and keep
// using the original. PartialEq: `==`. Default: `Coord::default()` is (0, 0).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Coord {
    pub x: i32,
    pub y: i32,
}

impl Coord {
    /// Associated constant. Note that a const can be a whole struct value.
    pub const ORIGIN: Coord = Coord { x: 0, y: 0 };

    pub fn new(x: i32, y: i32) -> Coord {
        todo!()
    }

    /// Grid distance: |dx| + |dy|.
    ///
    /// The tests use extreme coordinates (`i32::MIN` to `i32::MAX`).
    /// `(a - b).abs()` overflows there, and so does adding two `u32`s, which
    /// is why this returns `u64`. Look at `i32::abs_diff`.
    pub fn manhattan(self, other: Coord) -> u64 {
        todo!()
    }

    /// Straight-line (Euclidean) distance.
    /// Convert with `f64::from(i32)` (lossless) rather than `as`, so the
    /// intent is obvious. `f64::hypot` exists.
    pub fn distance(self, other: Coord) -> f64 {
        todo!()
    }

    /// The four orthogonal neighbors in the order north (y+1), east (x+1),
    /// south (y-1), west (x-1). You may assume you're not at the i32 edge.
    pub fn neighbors(self) -> [Coord; 4] {
        todo!()
    }
}

/// How many *distinct* coordinates are in `coords`.
///
/// Build a `HashSet<Coord>` from them and return its length. When you
/// write it, the compiler will reject it and tell you exactly what `Coord`
/// is missing. That error is the lesson. (`HashSet` is imported above.)
pub fn count_unique(coords: &[Coord]) -> usize {
    todo!()
}

/// `Coord::new(3, -2).to_string() == "(3, -2)"`.
impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}
