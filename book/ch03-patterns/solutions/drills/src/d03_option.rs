//! # Drill 3: `Option` as a value (reference solution)
//!
//! Each function shows the combinator version, with the `match` it replaces
//! in a comment. Neither is "more correct". Learn to read both, and choose
//! whichever reads better in context.

use std::num::ParseIntError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pilot {
    pub name: String,
    pub callsign: Option<String>,
    pub ship: Option<u32>,
    pub fuel: Option<u32>,
}

// match &pilot.callsign { Some(c) => c, None => &pilot.name }
pub fn display_name(pilot: &Pilot) -> &str {
    pilot.callsign.as_deref().unwrap_or(&pilot.name)
}

// match text.trim().parse::<u32>() { Ok(n) if n <= 1000 => Some(n), _ => None }
pub fn parse_fuel(text: &str) -> Option<u32> {
    text.trim().parse().ok().filter(|&n| n <= 1000)
}

// for p in pilots { if let Some(s) = p.ship { return Some(s); } } None
pub fn first_assigned_ship(pilots: &[Pilot]) -> Option<u32> {
    pilots.iter().find_map(|p| p.ship)
}

// `?` on an Option: if `p.fuel` is None, the whole function returns None.
// Iterator version: `pilots.iter().map(|p| p.fuel).sum()` also works,
// because `Option<u32>` implements `Sum` with exactly these semantics.
pub fn total_fuel(pilots: &[Pilot]) -> Option<u32> {
    let mut total = 0;
    for p in pilots {
        total += p.fuel?;
    }
    Some(total)
}

// match pilot.fuel { Some(f) => f.checked_sub(cost), None => None }
pub fn fuel_after_jump(pilot: &Pilot, cost: u32) -> Option<u32> {
    pilot.fuel.and_then(|f| f.checked_sub(cost))
    // or: pilot.fuel?.checked_sub(cost)
}

// map gives Option<Result<u32, E>>; transpose flips it to Result<Option<u32>, E>.
pub fn parse_optional_ticks(arg: Option<&str>) -> Result<Option<u32>, ParseIntError> {
    arg.map(str::parse).transpose()
}
