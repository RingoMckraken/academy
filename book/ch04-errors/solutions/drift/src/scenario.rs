//! A hand-built starting galaxy. (Chapter 7 loads this from a file instead.)

use crate::domain::{
    Commodity, Coord, Credits, Economy, Player, Ship, ShipClass, ShipId, StarSystem, SystemId,
    World,
};

pub fn starter_world() -> World {
    let mut world = World::new();
    *world.player_mut() = Player::new("Captain", Credits::new(1_000));

    let mut sol = StarSystem::new(SystemId(1), "Sol", Coord::new(0, 0), Economy::Industrial);
    sol.market.add_stock(Commodity::Machinery, 60);
    sol.market.add_stock(Commodity::Electronics, 25);
    sol.market.add_stock(Commodity::Water, 200);
    world.add_system(sol);

    let mut kepler = StarSystem::new(
        SystemId(2),
        "Kepler",
        Coord::new(-4, 3),
        Economy::Agricultural,
    );
    kepler.market.add_stock(Commodity::Food, 300);
    kepler.market.add_stock(Commodity::Water, 120);
    world.add_system(kepler);

    let mut vega = StarSystem::new(SystemId(3), "Vega", Coord::new(6, 8), Economy::HighTech);
    vega.market.add_stock(Commodity::Electronics, 80);
    vega.market.add_stock(Commodity::Medicine, 40);
    world.add_system(vega);

    let mut barnard = StarSystem::new(SystemId(4), "Barnard", Coord::new(9, -5), Economy::Mining);
    barnard.market.add_stock(Commodity::Ore, 400);
    barnard.market.add_stock(Commodity::Fuel, 150);
    world.add_system(barnard);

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
