//! # Drill 1: pattern syntax (reference solution)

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

// Literal fields (`hostile: true`), ranges (`0..=10`), and `..` for "the
// rest of the fields" all mix freely in one pattern. A guard (`if ...`)
// covers what a pattern can't express, like `starts_with`.
pub fn threat(contact: &Contact) -> Threat {
    match contact {
        Contact::Ship {
            hostile: true,
            distance: 0..=10,
            ..
        } => Threat::Critical,
        Contact::Ship {
            hostile: true,
            distance: 11..=50,
            ..
        } => Threat::High,
        Contact::Ship { hostile: true, .. } => Threat::Low,
        Contact::Ship { hostile: false, .. } => Threat::None,
        Contact::Asteroid {
            mass: 1000..,
            distance: 0..5,
        } => Threat::High,
        Contact::Asteroid { distance: 0..5, .. } => Threat::Low,
        Contact::Asteroid { .. } => Threat::None,
        Contact::Beacon(message) if message.starts_with("MAYDAY") => Threat::Low,
        Contact::Beacon(_) | Contact::Debris => Threat::None,
    }
}

// `contact` is `&Contact`, so `name` binds as `&String` and `hostile` as `&bool`.
// For Copy fields you can write `&hostile` in the pattern to get a plain
// bool, or just dereference (`*hostile`).
pub fn label(contact: &Contact) -> String {
    match contact {
        Contact::Ship {
            name,
            hostile: true,
            ..
        } => format!("!{name}"),
        Contact::Ship { name, .. } => name.clone(),
        Contact::Asteroid { mass, .. } => format!("asteroid ({mass}t)"),
        Contact::Beacon(message) => format!("beacon: {message}"),
        Contact::Debris => "debris".to_string(),
    }
}

// The compiler checks these ranges for gaps: delete the `75..=99` arm and
// you get a non-exhaustive match error listing exactly the missing values.
pub fn hull_status(hull: u32) -> &'static str {
    match hull {
        0 => "destroyed",
        1..=24 => "critical",
        25..=74 => "damaged",
        75..=99 => "scratched",
        100 => "pristine",
        101.. => "overcharged",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deck {
    Lower(u32),
    Upper(u32),
    Invalid(u32),
}

// `n @ 1..=9`: test against the range, and also bind the value to `n`.
pub fn deck_for_bay(bay: u32) -> Deck {
    match bay {
        n @ 1..=9 => Deck::Lower(n),
        n @ 10..=19 => Deck::Upper(n),
        n => Deck::Invalid(n),
    }
}

// A tuple of references, matched with nested patterns. Order matters: the
// ambush arm also matches two hostile ships, so "pirate pack" must come first,
// and "convoy" (any two ships) must come after both. Try moving the convoy
// arm to the top: the compiler warns that the next two arms are unreachable.
pub fn encounter(a: &Contact, b: &Contact) -> &'static str {
    use Contact::{Beacon, Ship};
    match (a, b) {
        (Ship { hostile: true, .. }, Ship { hostile: true, .. }) => "pirate pack",
        (Ship { hostile: true, .. }, Ship { .. }) | (Ship { .. }, Ship { hostile: true, .. }) => {
            "ambush"
        }
        (Ship { .. }, Ship { .. }) => "convoy",
        (Beacon(_), _) | (_, Beacon(_)) => "signal",
        _ => "quiet",
    }
}
