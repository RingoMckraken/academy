//! # Drill 1: an error type by hand
//!
//! Before using `thiserror`, write what it generates, once. An error type is
//! three things:
//!
//! 1. `Debug` (derived): for developers, in logs and `unwrap` panics
//! 2. `Display`: the message for *users*. Lowercase, no trailing period,
//!    and **without** the underlying cause's text (see `source`)
//! 3. `std::error::Error`: marks it as an error, and optionally exposes the
//!    underlying cause through `source()`
//!
//! Fill in the `todo!()`s. The tests pin the exact messages.
//!
//! Run: `cargo test -p ch04-drills --test d01_by_hand`

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// A fault reported by a ship's sensor array.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorError {
    /// Message: `sensor <id> is offline`
    Offline { id: u32 },
    /// Message: `reading <value> is out of range (max <max>)`
    OutOfRange { value: i64, max: i64 },
}

impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("match on self, then write!(f, ...)")
    }
}

/// No methods needed: `source()` has a default that returns `None`, which is
/// right for an error with no underlying cause.
impl Error for SensorError {}

/// A reading that couldn't be parsed. It *wraps* the `ParseIntError` that
/// caused it, and adds which line it was on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingError {
    pub line: usize,
    pub cause: ParseIntError,
}

impl fmt::Display for ReadingError {
    /// Message: `bad reading on line <line>`. Note what's *not* in it: the
    /// cause's text. That's `source()`'s job. Printing it here too means a
    /// full error report says it twice.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl Error for ReadingError {
    /// Return the cause. The return type is `Option<&(dyn Error + 'static)>`.
    /// `Some(&self.cause)` coerces to it.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!()
    }
}

/// Parse one reading per line. Blank lines are skipped. The first line that
/// fails to parse becomes a `ReadingError` with its **1-based** line number.
pub fn parse_readings(text: &str) -> Result<Vec<i64>, ReadingError> {
    todo!()
}

/// Validate a reading against `max`: values above `max` or below `-max` are
/// `OutOfRange`.
pub fn check_reading(value: i64, max: i64) -> Result<i64, SensorError> {
    todo!()
}
