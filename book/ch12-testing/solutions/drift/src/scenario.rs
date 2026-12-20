//! Starting worlds: a galaxy file plus a seed.

use std::collections::HashSet;

use crate::domain::{
    Commodity, Coord, Credits, Economy, Player, Ship, ShipClass, ShipId, StarSystem, SystemId,
    World,
};
use crate::galaxy::{self, DEFAULT_GALAXY, GalaxyError};
use crate::rng::{Rng, SplitMix64};

/// The built-in galaxy (`assets/default.galaxy`), with stock levels varied
/// by the seed.
pub fn starter_world(seed: u64) -> World {
    // `expect` is justified: the file is part of the program, and
    // `the_default_galaxy_is_valid` (a test) proves it parses.
    from_source(DEFAULT_GALAXY, seed).expect("the built-in galaxy is valid")
}

/// Load a galaxy, then vary every system's stock by ±20% with the seed.
/// The same source and seed always give the same world.
pub fn from_source(src: &str, seed: u64) -> Result<World, GalaxyError> {
    let mut world = galaxy::load(src)?;
    let mut rng = SplitMix64::new(seed);
    for system in world.systems_mut() {
        for commodity in crate::domain::Commodity::ALL {
            let amount = system.market.stock_of(commodity);
            if amount > 0 {
                let target = jitter(&mut rng, amount);
                // Adjust by the difference: Market has add and remove, not set.
                if target > amount {
                    system.market.add_stock(commodity, target - amount);
                } else {
                    system
                        .market
                        .remove_stock(commodity, amount - target)
                        .expect("removing less than the stock");
                }
            }
        }
    }
    Ok(world)
}

/// `amount` scaled by a random 80–120%.
fn jitter(rng: &mut impl Rng, amount: u32) -> u32 {
    let percent = rng.between(80, 120);
    (u64::from(amount) * u64::from(percent) / 100) as u32
}

/// First and last halves of generated system names.
const PREFIXES: [&str; 16] = [
    "Al", "Bel", "Cor", "Dra", "El", "Fen", "Gal", "Hyr", "Ix", "Jor", "Kal", "Lum", "Mor", "Nex",
    "Or", "Pra",
];
const SUFFIXES: [&str; 8] = ["a", "is", "on", "us", "ar", "ia", "eth", "ox"];

/// A random galaxy of `systems` systems and `ships` ships, the same for
/// the same arguments. For benchmarks and property tests, which need
/// worlds bigger and more varied than the built-in one.
///
/// - Systems sit on distinct grid points in a square that grows with
///   their number, so density stays about the same.
/// - Every system after the first gets a lane to its nearest earlier
///   system, so the galaxy is **connected**: there's a route between any
///   two systems. About a third also get a second lane, so there are
///   loops and route choices.
/// - Names are unique: a random prefix and suffix, then the system's
///   number.
///
/// # Panics
/// If `systems` is 0 and `ships` isn't: ships need somewhere to dock.
pub fn generate(seed: u64, systems: usize, ships: usize) -> World {
    assert!(systems > 0 || ships == 0, "ships need at least one system");
    let mut rng = SplitMix64::new(seed);
    let mut world = World::new();
    // Side of the square: about 12 units per system along each axis.
    let side = ((systems as f64).sqrt() * 12.0).ceil().max(10.0) as u32;
    let mut taken = HashSet::new();
    let mut positions: Vec<Coord> = Vec::with_capacity(systems);
    for index in 0..systems {
        let position = loop {
            let p = Coord::new(rng.below(side) as i32, rng.below(side) as i32);
            if taken.insert(p) {
                break p;
            }
        };
        positions.push(position);
        let id = SystemId(index as u32 + 1);
        let name = format!(
            "{}{} {}",
            PREFIXES[rng.below(PREFIXES.len() as u32) as usize],
            SUFFIXES[rng.below(SUFFIXES.len() as u32) as usize],
            index + 1
        );
        let economy = Economy::ALL[rng.below(Economy::ALL.len() as u32) as usize];
        let mut system = StarSystem::new(id, &name, position, economy);
        for &(commodity, _) in economy.produces() {
            system.market.add_stock(commodity, rng.between(50, 300));
        }
        // A little of everything else, so most markets have something.
        for commodity in Commodity::ALL {
            if rng.chance(0.3) {
                system.market.add_stock(commodity, rng.between(1, 40));
            }
        }
        world.add_system(system);

        // Lanes to the nearest (and maybe second-nearest) earlier system.
        let mut earlier: Vec<(f64, usize)> = positions[..index]
            .iter()
            .enumerate()
            .map(|(j, p)| (position.distance_to(*p), j))
            .collect();
        earlier.sort_by(|a, b| a.0.total_cmp(&b.0));
        let lanes = if rng.chance(0.35) { 2 } else { 1 };
        for &(_, j) in earlier.iter().take(lanes) {
            world.add_lane(id, SystemId(j as u32 + 1));
        }
    }
    for index in 0..ships {
        let class = ShipClass::ALL[rng.below(ShipClass::ALL.len() as u32) as usize];
        let at = SystemId(rng.below(systems as u32) + 1);
        world.add_ship(Ship::new(
            ShipId(index as u32 + 1),
            format!("Ship {}", index + 1),
            class,
            at,
        ));
    }
    *world.player_mut() = Player::new("Captain", Credits::new(10_000));
    world
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_galaxies_are_connected_and_repeatable() {
        let world = generate(3, 40, 25);
        assert_eq!(world.systems().count(), 40);
        assert_eq!(world.ships().count(), 25);
        let first = SystemId(1);
        for system in world.systems() {
            assert!(
                world.route(first, system.id).is_some(),
                "{} unreachable",
                system.name
            );
        }
        assert_eq!(world.dump(), generate(3, 40, 25).dump());
        assert_ne!(world.dump(), generate(4, 40, 25).dump());
    }

    #[test]
    fn the_default_galaxy_is_valid() {
        if let Err(e) = galaxy::load(DEFAULT_GALAXY) {
            panic!("{e}\n{}", e.snippet());
        }
    }
}
