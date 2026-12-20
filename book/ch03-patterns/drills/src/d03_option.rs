//! # Drill 3: `Option` as a value
//!
//! Each function has a one-line answer using `Option`'s methods
//! (`map`, `and_then`, `filter`, `unwrap_or`, `as_deref`, `?`, `transpose`,
//! ...). If the combinator doesn't come to you, write the `match` version
//! first, get the test green, *then* replace it. Comparing the two is the
//! exercise. README section 5 has the cheat sheet.
//!
//! Run: `cargo test -p ch03-drills --test d03_option`

use std::num::ParseIntError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pilot {
    pub name: String,
    pub callsign: Option<String>,
    pub ship: Option<u32>,
    pub fuel: Option<u32>,
}

/// The callsign if there is one, otherwise the name. Borrow, don't clone.
/// (`Option<String>` -> `Option<&str>` is `as_deref`.)
pub fn display_name(pilot: &Pilot) -> &str {
    todo!()
}

/// Parse a fuel reading: trim whitespace, parse as `u32`, and reject
/// anything over 1000 (the tank size). Any failure -> `None`.
pub fn parse_fuel(text: &str) -> Option<u32> {
    todo!()
}

/// The ship number of the first pilot who has one.
pub fn first_assigned_ship(pilots: &[Pilot]) -> Option<u32> {
    todo!()
}

/// Total fuel across all pilots, but only if *every* pilot reported a
/// reading. If any is `None`, the total is unknown: `None`.
///
/// Try a `for` loop with `?` inside (on an `Option`!) before reaching for iterators.
pub fn total_fuel(pilots: &[Pilot]) -> Option<u32> {
    todo!()
}

/// Fuel after a jump costing `cost`: `None` if the pilot has no reading,
/// or if they don't have enough fuel (use `checked_sub`).
pub fn fuel_after_jump(pilot: &Pilot, cost: u32) -> Option<u32> {
    todo!()
}

/// An *optional* argument that, if present, must parse:
/// - `None` -> `Ok(None)`
/// - `Some("12")` -> `Ok(Some(12))`
/// - `Some("x")` -> `Err(..)`
///
/// `Option<Result<T, E>>` -> `Result<Option<T>, E>` has a name: `transpose`.
pub fn parse_optional_ticks(arg: Option<&str>) -> Result<Option<u32>, ParseIntError> {
    todo!()
}
