// In your project this import is `drift::`. The reference crate's library
// is named `drift_ref_ch02` so it can't clash with yours.
use drift_ref_ch02::domain::{
    Commodity, Coord, Economy, Ship, ShipClass, ShipId, StarSystem, SystemId, World,
};

fn main() {
    let mut world = World::new();

    // Build values, then *move* them into the world. After `add_system(sol)`
    // the local `sol` is gone: the world owns it.
    let mut sol = StarSystem::new(SystemId(1), "Sol", Coord::new(0, 0), Economy::Industrial);
    sol.market.add_stock(Commodity::Machinery, 50);
    sol.market.add_stock(Commodity::Ore, 200);
    world.add_system(sol);
    world.add_system(StarSystem::new(
        SystemId(2),
        "Vega",
        Coord::new(6, 8),
        Economy::HighTech,
    ));
    world.add_ship(Ship::new(
        ShipId(7),
        "Kestrel",
        ShipClass::Freighter,
        SystemId(1),
    ));

    let kestrel = ShipId(7);
    println!(
        "Loading 10 Machinery: {:?}",
        world.load_from_market(kestrel, Commodity::Machinery, 10)
    );
    println!(
        "Loading 20 Ore:       {:?}",
        world.load_from_market(kestrel, Commodity::Ore, 20)
    );
    print_world(&world);

    if let Some(ship) = world.ship_mut(kestrel) {
        ship.depart(SystemId(2), 2);
    }
    println!(
        "\nTrying to unload in transit: {:?}",
        world.unload_to_market(kestrel, Commodity::Ore, 1)
    );
    world.advance();
    world.advance();
    println!(
        "Unloading 10 Machinery at Vega: {:?}",
        world.unload_to_market(kestrel, Commodity::Machinery, 10)
    );
    print_world(&world);
}

// Takes `&World`: printing only needs to look.
fn print_world(world: &World) {
    println!("\n== Tick {} ==", world.current_tick());
    for system in world.systems() {
        print!("{} {:<6} stock:", system.id, system.name);
        for c in Commodity::ALL {
            let n = system.market.stock_of(c);
            if n > 0 {
                print!(" {c}={n}");
            }
        }
        println!();
        for ship in world.ships_docked_at(system.id) {
            println!(
                "    {} {} hold {}/{}t {:?}",
                ship.id,
                ship.name,
                ship.cargo.used(),
                ship.cargo.capacity(),
                ship.cargo.stacks()
            );
        }
    }
}
