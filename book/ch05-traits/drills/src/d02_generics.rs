//! # Drill 2: generics and bounds
//!
//! Rust generics are like Java's in syntax, with two big differences:
//!
//! 1. **No type erasure.** The compiler generates a separate copy of the code
//!    for each concrete type used (*monomorphization*). `Bounded<u8>` and
//!    `Bounded<f64>` are separate types with separate machine code, so it's as
//!    fast as hand-written code. The cost is compile time and binary size.
//! 2. **Bounds are checked at the definition, not the call.** Inside
//!    `fn f<T: PartialOrd>(..)` you may use *only* what `PartialOrd` provides.
//!    C++ templates check at instantiation, and Rust doesn't.
//!
//! Go's generics (1.18+) are the closest relative: type parameters with
//! constraint interfaces.
//!
//! Run: `cargo test -p ch05-drills --test d02_generics`

use std::fmt;

/// The largest element, or `None` if empty. `T: PartialOrd + Copy`: compare
/// with `>`, and copy elements out of the slice.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    todo!()
}

/// Same, but **without** `Copy`: return a reference into the slice instead.
/// Now it works for `String`s too.
pub fn largest_ref<T: PartialOrd>(items: &[T]) -> Option<&T> {
    todo!()
}

/// A value that's always within `[min, max]`: a fuel gauge, a shield level.
///
/// The bounds are on the `impl` blocks, not the struct. That's the usual
/// style: put bounds where they're needed, so the struct itself stays usable
/// with any `T`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounded<T> {
    value: T,
    min: T,
    max: T,
}

impl<T: PartialOrd + Copy> Bounded<T> {
    /// `None` if `min > max`, or if `value` is outside `[min, max]`.
    pub fn new(value: T, min: T, max: T) -> Option<Bounded<T>> {
        todo!()
    }

    pub fn get(&self) -> T {
        todo!()
    }

    /// Set the value, clamped into range. Returns `true` if it had to clamp.
    pub fn set(&mut self, value: T) -> bool {
        todo!()
    }

    pub fn is_at_max(&self) -> bool {
        todo!()
    }
}

/// A **conditional impl**: `Bounded<T>` is `Display` only when `T` is.
/// Format: `"<value> [<min>..<max>]"`, e.g. `"40 [0..100]"`.
impl<T: fmt::Display> fmt::Display for Bounded<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// A `where` clause says the same as inline bounds, and reads better when
/// they get long. Count how many items fall inside `[low, high]` (inclusive).
pub fn count_within<T>(items: &[T], low: T, high: T) -> usize
where
    T: PartialOrd,
{
    todo!()
}
