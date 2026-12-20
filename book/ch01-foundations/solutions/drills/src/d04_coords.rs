//! # Drill 4: derives, `Copy`, and implementing a trait by hand (reference solution)

use std::collections::HashSet;
use std::fmt;

// Added for count_unique: `Eq` (equality is total, with no NaN-like values)
// and `Hash`. HashSet needs both, and they must agree, which deriving both
// guarantees.
//
// Note what's *not* here: PartialOrd/Ord. There's no natural ordering of 2D
// points, so we don't promise one. (If you solved count_unique with
// sort + dedup, you needed Ord. Was that a promise you wanted to make?)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Coord {
    pub x: i32,
    pub y: i32,
}

impl Coord {
    pub const ORIGIN: Coord = Coord { x: 0, y: 0 };

    // Field-init shorthand: `Coord { x, y }` instead of `Coord { x: x, y: y }`.
    pub fn new(x: i32, y: i32) -> Coord {
        Coord { x, y }
    }

    // abs_diff returns u32 (the difference of two i32s always fits).
    // u64::from(u32) is a lossless widening. Prefer it to `as u64`, so a
    // later change of types can't silently become a truncation.
    pub fn manhattan(self, other: Coord) -> u64 {
        u64::from(self.x.abs_diff(other.x)) + u64::from(self.y.abs_diff(other.y))
    }

    pub fn distance(self, other: Coord) -> f64 {
        let dx = f64::from(self.x) - f64::from(other.x);
        let dy = f64::from(self.y) - f64::from(other.y);
        dx.hypot(dy)
    }

    pub fn neighbors(self) -> [Coord; 4] {
        let Coord { x, y } = self; // destructuring a struct in a let
        [
            Coord::new(x, y + 1),
            Coord::new(x + 1, y),
            Coord::new(x, y - 1),
            Coord::new(x - 1, y),
        ]
    }
}

// Loop version. Iterator version (Chapter 6):
// `coords.iter().copied().collect::<HashSet<_>>().len()`
pub fn count_unique(coords: &[Coord]) -> usize {
    let mut seen = HashSet::new();
    for &c in coords {
        // `&c` pattern: copy the Coord out of the reference (it's Copy)
        seen.insert(c);
    }
    seen.len()
}

// `write!` returns fmt::Result, and since that's the last expression we return it.
// Using `f` (not `format!`) matters: it respects width and fill flags and
// doesn't allocate.
impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
