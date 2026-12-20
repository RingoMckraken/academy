//! # Drill 2: generics and bounds (reference solution)

use std::fmt;

pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter();
    let mut best = *iter.next()?;
    for &item in iter {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

// The same shape with references. `&T` is always Copy, whatever T is, so
// this needs no Copy bound on T.
pub fn largest_ref<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut iter = items.iter();
    let mut best = iter.next()?;
    for item in iter {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounded<T> {
    value: T,
    min: T,
    max: T,
}

impl<T: PartialOrd + Copy> Bounded<T> {
    pub fn new(value: T, min: T, max: T) -> Option<Bounded<T>> {
        // Test for the *valid* case. Every comparison with NaN is false,
        // so a NaN anywhere fails this check and is rejected. Testing
        // `value < min || value > max` instead would let NaN through.
        if min <= value && value <= max {
            Some(Bounded { value, min, max })
        } else {
            None
        }
    }

    pub fn get(&self) -> T {
        self.value
    }

    pub fn set(&mut self, value: T) -> bool {
        if value < self.min {
            self.value = self.min;
            true
        } else if value > self.max {
            self.value = self.max;
            true
        } else {
            self.value = value;
            false
        }
    }

    pub fn is_at_max(&self) -> bool {
        self.value >= self.max
    }
}

impl<T: fmt::Display> fmt::Display for Bounded<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} [{}..{}]", self.value, self.min, self.max)
    }
}

pub fn count_within<T>(items: &[T], low: T, high: T) -> usize
where
    T: PartialOrd,
{
    let mut count = 0;
    for item in items {
        if *item >= low && *item <= high {
            count += 1;
        }
    }
    count
}
