//! A hand-built starting galaxy. (Chapter 7 loads this from a file instead.)

use crate::domain::{
    Commodity, Coord, Credits, Economy, Player, ScarcityPricing, Ship, ShipClass, ShipId,
    StarSystem, SystemId, World,
};
use crate::rng::{Rng, SplitMix64};

/// The starting world. Stock levels vary by ±20% with the seed, so each
/// game starts a little differently, and the same seed always gives the
/// same game.
pub fn starter_world(seed: u64) -> World {
    let mut rng = SplitMix64::new(seed);
    let mut world = World::new();
    *world.player_mut() = Player::new("Captain", Credits::new(1_000));
    world.set_pricing(ScarcityPricing::default());

    let systems = [
        (
            1,
            "Sol",
            (0, 0),
            Economy::Industrial,
            &[
                (Commodity::Machinery, 60),
                (Commodity::Electronics, 25),
                (Commodity::Water, 200),
            ][..],
        ),
        (
            2,
            "Kepler",
            (-4, 3),
            Economy::Agricultural,
            &[(Commodity::Food, 300), (Commodity::Water, 120)][..],
        ),
        (
            3,
            "Vega",
            (6, 8),
            Economy::HighTech,
            &[(Commodity::Electronics, 80), (Commodity::Medicine, 40)][..],
        ),
        (
            4,
            "Barnard",
            (9, -5),
            Economy::Mining,
            &[(Commodity::Ore, 400), (Commodity::Fuel, 150)][..],
        ),
    ];
    for (id, name, (x, y), economy, stock) in systems {
        let mut system = StarSystem::new(SystemId(id), name, Coord::new(x, y), economy);
        for &(commodity, amount) in stock {
            system.market.add_stock(commodity, jitter(&mut rng, amount));
        }
        world.add_system(system);
    }

    world.add_ship(Ship::new(
        ShipId(1),
        "Kestrel",
        ShipClass::Freighter,
        SystemId(1),
    ));
    world.add_ship(Ship::new(
        ShipId(2),
        "Wren",
        ShipClass::Shuttle,
        SystemId(2),
    ));
    world
}

/// `amount` scaled by a random 80–120%. Takes `&mut impl Rng`, so it
/// works with any generator, including a scripted one in a test.
fn jitter(rng: &mut impl Rng, amount: u32) -> u32 {
    let percent = rng.between(80, 120);
    // Widen to u64 so the multiplication can't overflow.
    (u64::from(amount) * u64::from(percent) / 100) as u32
}
