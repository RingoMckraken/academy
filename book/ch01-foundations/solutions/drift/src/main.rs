// In your project this import is `drift::`. The reference crate's library
// is named `drift_ref_ch01` so it can't clash with yours.
// The binary is a client of the library, the same as the tests.
use drift_ref_ch01::domain::{
    Commodity, Coord, Economy, Location, Ship, ShipClass, ShipId, StarSystem, SystemId,
};

fn main() {
    let systems = [
        StarSystem::new(SystemId(1), "Sol", Coord::new(0, 0), Economy::Industrial),
        StarSystem::new(SystemId(2), "Vega", Coord::new(6, 8), Economy::HighTech),
        StarSystem::new(
            SystemId(3),
            "Kepler",
            Coord::new(-4, 3),
            Economy::Agricultural,
        ),
    ];

    println!("== Systems ==");
    for s in &systems {
        let from_sol = s.position.distance_to(systems[0].position);
        println!(
            "{:<9} {:<8} at {:<8} {:?}, {from_sol:.1} from Sol",
            s.id,
            s.name,
            s.position.to_string(),
            s.economy
        );
    }

    println!("\n== Commodities ==");
    for c in Commodity::ALL {
        println!(
            "{c:<12} {:>7}  {}t/unit  {:?}",
            c.base_price().to_string(),
            c.mass_per_unit(),
            c.category()
        );
    }

    println!("\n== Voyage ==");
    let mut ship = Ship::new(ShipId(7), "Kestrel", ShipClass::Freighter, SystemId(1));
    ship.depart(SystemId(2), 3);
    for tick in 0..4 {
        let status = match ship.location {
            Location::Docked(at) => format!("docked at {at}"),
            Location::InTransit {
                from,
                to,
                ticks_remaining,
            } => {
                format!("{from} -> {to}, {ticks_remaining} ticks remaining")
            }
        };
        println!("tick {tick}: {} ({}) {status}", ship.name, ship.id);
        ship.tick();
    }
}
