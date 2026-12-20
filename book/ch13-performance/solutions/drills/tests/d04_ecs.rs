// Copy of book/ch13-performance/drills/tests/d04_ecs.rs, run against the solution crate.
use ch13_drills_solution::d04_ecs::*;

fn at(x: f32, y: f32) -> Position {
    Position { x, y }
}

fn going(x: f32, y: f32) -> Velocity {
    Velocity { x, y }
}

#[test]
fn spawned_entities_are_distinct_and_alive() {
    let mut world = World::new();
    let a = world.spawn();
    let b = world.spawn();
    assert_ne!(a, b);
    assert!(world.is_alive(a) && world.is_alive(b));
    assert_eq!(world.len(), 2);
    assert!(World::new().is_empty());
}

#[test]
fn components_attach_to_one_entity() {
    let mut world = World::new();
    let a = world.spawn();
    let b = world.spawn();
    assert!(world.set_position(a, at(1.0, 2.0)));
    assert_eq!(world.position(a), Some(at(1.0, 2.0)));
    assert_eq!(world.position(b), None);
    assert_eq!(world.velocity(a), None);
}

#[test]
fn despawn_removes_everything() {
    let mut world = World::new();
    let a = world.spawn();
    world.set_position(a, at(0.0, 0.0));
    world.set_fuel(a, Fuel(5.0));
    assert!(world.despawn(a));
    assert!(!world.is_alive(a));
    assert!(!world.despawn(a), "only once");
    assert_eq!(world.position(a), None);
    assert!(
        !world.set_position(a, at(1.0, 1.0)),
        "dead entities take nothing"
    );
    assert_eq!(world.len(), 0);
}

#[test]
fn a_stale_handle_cannot_reach_the_new_occupant() {
    let mut world = World::new();
    let old = world.spawn();
    world.despawn(old);
    let new = world.spawn(); // reuses the slot
    world.set_position(new, at(9.0, 9.0));
    assert_ne!(old, new);
    assert!(!world.is_alive(old));
    assert_eq!(world.position(old), None, "the old handle sees nothing");
    assert!(!world.set_position(old, at(0.0, 0.0)));
    assert!(!world.despawn(old));
    assert_eq!(world.position(new), Some(at(9.0, 9.0)));
}

#[test]
fn slots_are_reused() {
    let mut world = World::new();
    let entities: Vec<Entity> = (0..10).map(|_| world.spawn()).collect();
    for &e in &entities {
        world.despawn(e);
    }
    let again: Vec<Entity> = (0..10).map(|_| world.spawn()).collect();
    assert_eq!(world.len(), 10);
    for e in again {
        assert!(!entities.contains(&e), "new generation, new handle");
    }
}

#[test]
fn the_movers_query_finds_only_full_matches() {
    let mut world = World::new();
    let ship = world.spawn();
    world.set_position(ship, at(0.0, 0.0));
    world.set_velocity(ship, going(1.0, 0.0));
    let station = world.spawn();
    world.set_position(station, at(5.0, 5.0)); // no velocity
    let ghost = world.spawn();
    world.set_velocity(ghost, going(1.0, 1.0)); // no position
    let gone = world.spawn();
    world.set_position(gone, at(0.0, 0.0));
    world.set_velocity(gone, going(1.0, 1.0));
    world.despawn(gone);

    let found: Vec<Entity> = world.movers().map(|(e, _, _)| e).collect();
    assert_eq!(found, [ship]);
}

#[test]
fn movement_moves_movers() {
    let mut world = World::new();
    let ship = world.spawn();
    world.set_position(ship, at(1.0, 1.0));
    world.set_velocity(ship, going(2.0, -4.0));
    let station = world.spawn();
    world.set_position(station, at(5.0, 5.0));
    movement(&mut world, 0.5);
    assert_eq!(world.position(ship), Some(at(2.0, -1.0)));
    assert_eq!(world.position(station), Some(at(5.0, 5.0)));
}

#[test]
fn ships_burn_fuel_and_stop_when_empty() {
    let mut world = World::new();
    let ship = world.spawn();
    world.set_position(ship, at(0.0, 0.0));
    world.set_velocity(ship, going(3.0, 1.0));
    world.set_fuel(ship, Fuel(6.0));
    let rock = world.spawn();
    world.set_position(rock, at(0.0, 0.0));
    world.set_velocity(rock, going(1.0, 0.0)); // no fuel: unpowered

    assert_eq!(burn_fuel(&mut world, 1.0), []);
    assert_eq!(world.fuel(ship), Some(Fuel(2.0)));
    assert_eq!(burn_fuel(&mut world, 1.0), [ship]);
    assert_eq!(world.fuel(ship), Some(Fuel(0.0)));
    assert_eq!(world.velocity(ship), None, "out of fuel, no thrust");
    assert_eq!(burn_fuel(&mut world, 1.0), [], "reported once");
    assert_eq!(world.velocity(rock), Some(going(1.0, 0.0)));

    movement(&mut world, 1.0);
    assert_eq!(world.position(ship), Some(at(0.0, 0.0)), "stopped");
    assert_eq!(world.position(rock), Some(at(1.0, 0.0)), "still drifting");
}

#[test]
fn many_entities() {
    let mut world = World::new();
    let ships: Vec<Entity> = (0..10_000)
        .map(|i| {
            let e = world.spawn();
            world.set_position(e, at(0.0, 0.0));
            world.set_velocity(e, going(1.0, 0.0));
            world.set_fuel(e, Fuel((i % 10) as f32));
            e
        })
        .collect();
    let mut stranded = 0;
    for _ in 0..10 {
        stranded += burn_fuel(&mut world, 1.0).len();
        movement(&mut world, 1.0);
    }
    assert_eq!(stranded, 10_000, "everyone runs dry within 10 ticks");
    // Each tick burns, then moves. A ship with fuel f burns its last unit
    // on tick f, loses its velocity, and doesn't move that tick: f - 1
    // moves in all (0 for the ones that started empty).
    for (i, &e) in ships.iter().enumerate() {
        let moves = (i % 10).saturating_sub(1);
        assert_eq!(world.position(e).unwrap().x, moves as f32, "ship {i}");
    }
}
