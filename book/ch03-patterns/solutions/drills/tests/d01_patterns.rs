// Copy of book/ch03-patterns/drills/tests/d01_patterns.rs, run against the solution crate.
use ch03_drills_solution::d01_patterns::*;

fn ship(name: &str, hostile: bool, distance: u32) -> Contact {
    Contact::Ship {
        name: name.to_string(),
        hostile,
        distance,
    }
}

fn rock(mass: u32, distance: u32) -> Contact {
    Contact::Asteroid { mass, distance }
}

fn beacon(msg: &str) -> Contact {
    Contact::Beacon(msg.to_string())
}

#[test]
fn hostile_ship_threat_by_distance() {
    assert_eq!(threat(&ship("Raider", true, 0)), Threat::Critical);
    assert_eq!(threat(&ship("Raider", true, 10)), Threat::Critical);
    assert_eq!(threat(&ship("Raider", true, 11)), Threat::High);
    assert_eq!(threat(&ship("Raider", true, 50)), Threat::High);
    assert_eq!(threat(&ship("Raider", true, 51)), Threat::Low);
}

#[test]
fn friendly_ships_are_harmless() {
    assert_eq!(threat(&ship("Kestrel", false, 0)), Threat::None);
}

#[test]
fn asteroid_threat() {
    assert_eq!(threat(&rock(1000, 4)), Threat::High);
    assert_eq!(threat(&rock(999, 4)), Threat::Low);
    assert_eq!(threat(&rock(5000, 5)), Threat::None);
    assert_eq!(threat(&rock(1, 0)), Threat::Low);
}

#[test]
fn beacons_and_debris() {
    assert_eq!(threat(&beacon("MAYDAY hull breach")), Threat::Low);
    assert_eq!(threat(&beacon("mayday")), Threat::None, "case-sensitive");
    assert_eq!(threat(&beacon("Welcome to Vega")), Threat::None);
    assert_eq!(threat(&Contact::Debris), Threat::None);
}

#[test]
fn labels() {
    assert_eq!(label(&ship("Raider", true, 3)), "!Raider");
    assert_eq!(label(&ship("Kestrel", false, 3)), "Kestrel");
    assert_eq!(label(&rock(1200, 9)), "asteroid (1200t)");
    assert_eq!(label(&beacon("hello")), "beacon: hello");
    assert_eq!(label(&Contact::Debris), "debris");
}

#[test]
fn hull_readouts() {
    let cases = [
        (0, "destroyed"),
        (1, "critical"),
        (24, "critical"),
        (25, "damaged"),
        (74, "damaged"),
        (75, "scratched"),
        (99, "scratched"),
        (100, "pristine"),
        (101, "overcharged"),
        (u32::MAX, "overcharged"),
    ];
    for (hull, expected) in cases {
        assert_eq!(hull_status(hull), expected, "hull {hull}");
    }
}

#[test]
fn decks() {
    assert_eq!(deck_for_bay(1), Deck::Lower(1));
    assert_eq!(deck_for_bay(9), Deck::Lower(9));
    assert_eq!(deck_for_bay(10), Deck::Upper(10));
    assert_eq!(deck_for_bay(19), Deck::Upper(19));
    assert_eq!(deck_for_bay(0), Deck::Invalid(0));
    assert_eq!(deck_for_bay(20), Deck::Invalid(20));
}

#[test]
fn encounters() {
    let raider = ship("Raider", true, 5);
    let pirate = ship("Pirate", true, 9);
    let kestrel = ship("Kestrel", false, 5);
    let wren = ship("Wren", false, 9);
    let sos = beacon("MAYDAY");
    let rock = rock(10, 10);

    assert_eq!(encounter(&raider, &pirate), "pirate pack");
    assert_eq!(encounter(&raider, &kestrel), "ambush");
    assert_eq!(encounter(&kestrel, &raider), "ambush");
    assert_eq!(encounter(&kestrel, &wren), "convoy");
    assert_eq!(encounter(&kestrel, &sos), "signal");
    assert_eq!(encounter(&sos, &rock), "signal");
    assert_eq!(encounter(&rock, &Contact::Debris), "quiet");
    assert_eq!(encounter(&raider, &rock), "quiet");
}
