//! Starting worlds: a galaxy file plus a seed.

use crate::domain::World;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_galaxy_is_valid() {
        if let Err(e) = galaxy::load(DEFAULT_GALAXY) {
            panic!("{e}\n{}", e.snippet());
        }
    }
}
