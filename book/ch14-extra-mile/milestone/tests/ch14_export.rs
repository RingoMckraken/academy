//! Chapter 14 acceptance tests: exporting and importing a game as JSON.
//!
//! **Behavioral spec.** Rewrite the `adapter` bodies to call your code.
//! The JSON's shape is yours to design. Only two things about it are
//! fixed: it's a JSON object, and it has a top-level `"version"` number.
//! Everything else is checked by round trips and by what `World::dump`
//! (Chapter 12) shows.

mod adapter {
    use drift::domain::{ShipId, SystemId, World};
    use drift::{export, scenario};

    pub fn export(world: &World) -> String {
        export::export(world)
    }

    /// Rebuild a world from an export. The error text is checked only for
    /// a mention of the version, when that's the problem.
    pub fn import(text: &str) -> Result<World, String> {
        export::import(text).map_err(|e| e.to_string())
    }

    pub fn dump(world: &World) -> String {
        world.dump()
    }

    pub fn starter(seed: u64) -> World {
        scenario::starter_world(seed)
    }

    pub fn generate(seed: u64, systems: usize, ships: usize) -> World {
        scenario::generate(seed, systems, ships)
    }

    /// Send a ship towards a system along lanes. Failure is fine: some
    /// ships are already there.
    pub fn send(world: &mut World, ship: ShipId, to: SystemId) {
        let _ = world.travel(ship, to);
    }
}

use adapter::{dump, export, generate, import, send, starter};
use drift::domain::{Commodity, Location, ShipId, SystemId, World};
use proptest::prelude::*;
use serde_json::Value;

const KESTREL: ShipId = ShipId(1);

fn round_trip(world: &World) -> World {
    let text = export(world);
    import(&text).unwrap_or_else(|e| panic!("importing our own export failed: {e}\n{text}"))
}

/// A starter world with some history: trades, ships in flight, price
/// history.
fn played(seed: u64) -> World {
    let mut world = starter(seed);
    world.buy(KESTREL, Commodity::Water, 5).unwrap();
    for _ in 0..30 {
        world.advance();
    }
    let far: Vec<SystemId> = world.systems().map(|s| s.id).collect();
    for ship in world.ships().map(|s| s.id).collect::<Vec<_>>() {
        send(&mut world, ship, *far.last().unwrap());
    }
    for _ in 0..3 {
        world.advance();
    }
    world
}

#[test]
fn an_export_is_a_json_object_with_a_version() {
    let value: Value = serde_json::from_str(&export(&starter(1))).expect("an export is JSON");
    assert!(value.is_object(), "the top level is an object");
    assert!(
        value["version"].is_u64(),
        "a top-level \"version\" number lets a later Drift recognize an older format"
    );
}

#[test]
fn a_new_game_survives_a_round_trip() {
    let world = starter(42);
    assert_eq!(dump(&round_trip(&world)), dump(&world));
}

#[test]
fn a_game_in_progress_survives_a_round_trip() {
    let world = played(7);
    assert!(
        world
            .ships()
            .any(|s| matches!(s.location, Location::InTransit { .. })),
        "the test needs a ship in flight"
    );
    assert!(
        world.ships().any(|s| !s.cargo.is_empty()),
        "and one with cargo"
    );
    assert_eq!(dump(&round_trip(&world)), dump(&world));
}

#[test]
fn an_imported_game_plays_on_exactly_like_the_original() {
    let mut original = played(3);
    let mut copy = round_trip(&original);
    for _ in 0..50 {
        original.advance();
        copy.advance();
    }
    assert_eq!(dump(&copy), dump(&original));
}

#[test]
fn exporting_is_deterministic() {
    // Same world, same bytes: exports can be diffed and committed.
    let world = played(11);
    assert_eq!(export(&world), export(&world));
    assert_eq!(export(&round_trip(&world)), export(&world));
}

#[test]
fn a_newer_format_version_is_refused_by_saying_so() {
    let mut value: Value = serde_json::from_str(&export(&starter(1))).unwrap();
    let version = value["version"].as_u64().unwrap();
    value["version"] = Value::from(version + 1);
    let e = match import(&value.to_string()) {
        Ok(_) => panic!("an export from a newer Drift should be refused"),
        Err(e) => e,
    };
    assert!(
        e.contains("version"),
        "say it's the version, not some field:\n{e}"
    );
}

#[test]
fn text_that_is_not_an_export_is_refused() {
    for text in ["", "not json", "[]", "{}", "{\"version\": 1}"] {
        assert!(import(text).is_err(), "{text:?} should be refused");
    }
    let full = export(&starter(1));
    assert!(
        import(&full[..full.len() / 2]).is_err(),
        "a truncated export"
    );
}

/// Change one number or string somewhere in an export.
fn tamper(value: &mut Value, mut target: usize, replacement: &Value) -> bool {
    fn walk(value: &mut Value, target: &mut usize, replacement: &Value) -> bool {
        match value {
            Value::Number(_) | Value::String(_) => {
                if *target == 0 {
                    *value = replacement.clone();
                    return true;
                }
                *target -= 1;
                false
            }
            Value::Array(items) => items.iter_mut().any(|v| walk(v, target, replacement)),
            Value::Object(map) => map.values_mut().any(|v| walk(v, target, replacement)),
            _ => false,
        }
    }
    walk(value, &mut target, replacement)
}

/// What every world must satisfy, however it was made.
fn check_invariants(world: &World) -> Result<(), String> {
    let exists = |id: SystemId| world.system(id).is_some();
    for ship in world.ships() {
        let ok = match ship.location {
            Location::Docked(at) => exists(at),
            Location::InTransit { from, to, .. } => exists(from) && exists(to),
        };
        if !ok {
            return Err(format!("{} is at a system that doesn't exist", ship.id));
        }
        if let Some(stop) = ship.route.iter().find(|&&stop| !exists(stop)) {
            return Err(format!(
                "{} is routed via missing system {}",
                ship.id, stop.0
            ));
        }
        if ship.cargo.used() > ship.cargo.capacity() {
            return Err(format!("{}'s cargo doesn't fit", ship.id));
        }
    }
    for (a, b) in world.lanes() {
        if !exists(a) || !exists(b) {
            return Err(format!("lane {} - {} leads nowhere", a.0, b.0));
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Any world, at any point in its life, comes back the same.
    #[test]
    fn any_world_survives_a_round_trip(
        seed in 0u64..10_000,
        systems in 2usize..30,
        ships in 0usize..20,
        ticks in 0u32..60,
    ) {
        let mut world = generate(seed, systems, ships);
        for _ in 0..ticks {
            world.advance();
        }
        prop_assert_eq!(dump(&round_trip(&world)), dump(&world));
    }
}

/// An export is input from outside: a player can edit it. Import may
/// refuse a tampered file, but must never panic, and must never accept a
/// world that breaks the game's rules.
///
/// Not a property test: random tampering almost always hits a price (an
/// export is mostly price history) and almost never a ship's location.
/// So this tries *every* number and string in a small export, one at a
/// time, with each replacement.
#[test]
fn every_tampered_value_is_refused_or_still_valid() {
    // One ship in flight, the rest docked: both kinds of location.
    let mut world = starter(1);
    let last = world.systems().last().unwrap().id;
    send(&mut world, KESTREL, last);
    world.advance();
    assert!(
        world
            .ships()
            .any(|s| matches!(s.location, Location::Docked(_)))
            && world
                .ships()
                .any(|s| matches!(s.location, Location::InTransit { .. })),
        "the test needs a docked ship and one in flight"
    );
    let original: Value = serde_json::from_str(&export(&world)).unwrap();

    let replacements = [
        Value::from(0),
        Value::from(99),
        Value::from(u32::MAX),
        Value::from(-1),
        Value::from("Nonsense"),
    ];
    let mut tried = 0;
    for target in 0.. {
        let mut probe = original.clone();
        if !tamper(&mut probe, target, &Value::Null) {
            break; // past the last value
        }
        for replacement in &replacements {
            let mut value = original.clone();
            tamper(&mut value, target, replacement);
            // Ok(Err(..)): imported, but the world is broken.
            let checked = import(&value.to_string()).map(|world| check_invariants(&world));
            if let Ok(Err(broken)) = checked {
                panic!(
                    "accepted a broken world ({broken}) after changing value #{target} to {replacement}"
                );
            }
            tried += 1;
        }
    }
    assert!(
        tried > 100,
        "only {tried} tamperings: is the export that small?"
    );
}
