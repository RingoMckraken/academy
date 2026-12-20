//! # Drill 1: pattern syntax
//!
//! Every function here is one `match`. The point is to make the *pattern*
//! do the work: ranges, `|`, guards, `@` bindings, nested destructuring,
//! tuples. You shouldn't need a single `if` inside a match arm.
//!
//! Note that the functions take `&Contact`. Matching on a reference makes
//! the bindings references too (`name: &String`), so nothing gets moved out.
//! README section 3 explains this.
//!
//! Run: `cargo test -p ch03-drills --test d01_patterns`

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Contact {
    Ship {
        name: String,
        hostile: bool,
        distance: u32,
    },
    Asteroid {
        mass: u32,
        distance: u32,
    },
    Beacon(String),
    Debris,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Threat {
    None,
    Low,
    High,
    Critical,
}

/// - hostile ship at distance 0..=10 -> Critical, 11..=50 -> High, farther -> Low
/// - friendly ship -> None
/// - asteroid closer than 5 with mass >= 1000 -> High; any other asteroid
///   closer than 5 -> Low; asteroids at 5 or beyond -> None
/// - beacon whose message starts with "MAYDAY" -> Low; other beacons -> None
/// - debris -> None
///
/// Hint: arms are tried top to bottom, so order the specific cases first.
/// `Contact::Ship { hostile: true, distance: 0..=10, .. }` is a valid pattern.
pub fn threat(contact: &Contact) -> Threat {
    todo!()
}

/// Short label for the scanner list:
/// - ship -> its name, with a `!` prefix if hostile: `"!Raider"`, `"Kestrel"`
/// - asteroid -> `"asteroid (1200t)"`
/// - beacon -> `"beacon: <message>"`
/// - debris -> `"debris"`
pub fn label(contact: &Contact) -> String {
    todo!()
}

/// Hull integrity readout, using range patterns only:
/// 0 -> "destroyed", 1..=24 -> "critical", 25..=74 -> "damaged",
/// 75..=99 -> "scratched", 100 -> "pristine", above 100 -> "overcharged".
pub fn hull_status(hull: u32) -> &'static str {
    todo!()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deck {
    Lower(u32),
    Upper(u32),
    Invalid(u32),
}

/// Which deck a docking bay is on: bays 1..=9 -> `Lower(bay)`,
/// 10..=19 -> `Upper(bay)`, anything else -> `Invalid(bay)`.
///
/// Use `@` to bind the value while testing the range: `n @ 1..=9 => ...`
pub fn deck_for_bay(bay: u32) -> Deck {
    todo!()
}

/// Two contacts on the scanner at once. Match on the *tuple* `(a, b)`:
/// - two hostile ships -> "pirate pack"
/// - one hostile ship and one friendly ship (either order) -> "ambush"
/// - two friendly ships -> "convoy"
/// - otherwise, if either is a beacon -> "signal"
/// - otherwise -> "quiet"
///
/// The patterns can nest: `(Contact::Ship { hostile: true, .. }, Contact::Ship { hostile: true, .. })`.
pub fn encounter(a: &Contact, b: &Contact) -> &'static str {
    todo!()
}
