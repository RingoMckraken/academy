//! Chapter 1 milestone acceptance tests.
//!
//! Copy this file into Drift's `tests/` directory (at the repo root):
//!     mkdir -p tests && cp book/ch01-foundations/milestone/tests/ch01_domain.rs tests/
//! then run:
//!     cargo test --test ch01_domain
//!
//! Keep it there afterwards. Every chapter adds a file, and they all must
//! keep passing: this is Drift's regression suite.

use drift::domain::{
    Category, Commodity, Coord, Credits, Economy, Location, Ship, ShipClass, ShipId, StarSystem,
    SystemId,
};
use std::collections::{HashMap, HashSet};

mod credits {
    use super::*;

    #[test]
    fn construct_and_read() {
        assert_eq!(Credits::new(42).amount(), 42);
        assert_eq!(Credits::ZERO.amount(), 0);
        assert_eq!(Credits::default(), Credits::ZERO);
    }

    #[test]
    fn checked_arithmetic() {
        let a = Credits::new(100);
        let b = Credits::new(30);
        assert_eq!(a.checked_add(b), Some(Credits::new(130)));
        assert_eq!(a.checked_sub(b), Some(Credits::new(70)));
        assert_eq!(b.checked_sub(a), None, "balances never go negative");
        assert_eq!(Credits::new(u64::MAX).checked_add(Credits::new(1)), None);
    }

    #[test]
    fn checked_mul_by_quantity() {
        assert_eq!(Credits::new(25).checked_mul(4), Some(Credits::new(100)));
        assert_eq!(Credits::new(25).checked_mul(0), Some(Credits::ZERO));
        assert_eq!(Credits::new(u64::MAX).checked_mul(2), None);
    }

    #[test]
    fn ordering() {
        assert!(Credits::new(5) < Credits::new(6));
        assert_eq!(Credits::new(5).max(Credits::new(6)), Credits::new(6));
    }

    #[test]
    fn display_groups_thousands() {
        assert_eq!(Credits::new(0).to_string(), "0 cr");
        assert_eq!(Credits::new(999).to_string(), "999 cr");
        assert_eq!(Credits::new(1_000).to_string(), "1,000 cr");
        assert_eq!(Credits::new(1_234_567).to_string(), "1,234,567 cr");
        assert_eq!(
            Credits::new(u64::MAX).to_string(),
            "18,446,744,073,709,551,615 cr"
        );
    }
}

mod ids {
    use super::*;

    #[test]
    fn display_is_zero_padded() {
        assert_eq!(ShipId(7).to_string(), "SHIP-0007");
        assert_eq!(SystemId(42).to_string(), "SYS-0042");
        assert_eq!(ShipId(123_456).to_string(), "SHIP-123456", "never truncate");
    }

    #[test]
    fn usable_as_map_keys_and_copyable() {
        let id = ShipId(1);
        let mut owners: HashMap<ShipId, &str> = HashMap::new();
        owners.insert(id, "player");
        owners.insert(id, "player"); // `id` still usable: Copy
        assert_eq!(owners.len(), 1);

        let mut systems: Vec<SystemId> = vec![SystemId(3), SystemId(1), SystemId(2)];
        systems.sort();
        assert_eq!(systems, vec![SystemId(1), SystemId(2), SystemId(3)]);
    }
}

mod commodities {
    use super::*;

    #[test]
    fn all_is_complete_and_ordered() {
        assert_eq!(Commodity::ALL.len(), 8);
        let unique: HashSet<Commodity> = Commodity::ALL.into_iter().collect();
        assert_eq!(unique.len(), 8);
        assert_eq!(Commodity::ALL.first(), Some(&Commodity::Food));
        assert_eq!(Commodity::ALL.last(), Some(&Commodity::Luxuries));
    }

    #[test]
    fn names_and_display() {
        let names: Vec<&str> = Commodity::ALL.iter().map(|c| c.name()).collect();
        assert_eq!(
            names,
            [
                "Food",
                "Water",
                "Ore",
                "Fuel",
                "Machinery",
                "Electronics",
                "Medicine",
                "Luxuries"
            ]
        );
        assert_eq!(Commodity::Ore.to_string(), "Ore");
    }

    #[test]
    fn categories() {
        use Commodity::*;
        for c in [Food, Water, Medicine] {
            assert_eq!(c.category(), Category::Essential, "{c:?}");
        }
        for c in [Ore, Fuel] {
            assert_eq!(c.category(), Category::Raw, "{c:?}");
        }
        for c in [Machinery, Electronics] {
            assert_eq!(c.category(), Category::Manufactured, "{c:?}");
        }
        assert_eq!(Luxuries.category(), Category::Luxury);
    }

    #[test]
    fn base_prices() {
        let prices: Vec<u64> = Commodity::ALL
            .iter()
            .map(|c| c.base_price().amount())
            .collect();
        assert_eq!(prices, [20, 10, 35, 40, 120, 180, 90, 250]);
    }

    #[test]
    fn mass_per_unit() {
        let masses: Vec<u32> = Commodity::ALL.iter().map(|c| c.mass_per_unit()).collect();
        assert_eq!(masses, [1, 1, 2, 1, 3, 1, 1, 1]);
    }
}

mod coords {
    use super::*;

    #[test]
    fn distance_and_display() {
        let a = Coord::new(0, 0);
        let b = Coord::new(3, 4);
        assert!((a.distance_to(b) - 5.0).abs() < 1e-9);
        assert_eq!(b.to_string(), "(3, 4)");
        assert_eq!(Coord::default(), a);
    }
}

mod systems {
    use super::*;

    #[test]
    fn new_system() {
        let s = StarSystem::new(SystemId(1), "Sol", Coord::new(0, 0), Economy::Industrial);
        assert_eq!(s.id, SystemId(1));
        assert_eq!(s.name, "Sol");
        assert_eq!(s.position, Coord::new(0, 0));
        assert_eq!(s.economy, Economy::Industrial);
    }
}

mod ships {
    use super::*;

    fn kestrel() -> Ship {
        Ship::new(ShipId(7), "Kestrel", ShipClass::Freighter, SystemId(1))
    }

    #[test]
    fn class_stats() {
        assert_eq!(ShipClass::Shuttle.cargo_capacity(), 10);
        assert_eq!(ShipClass::Freighter.cargo_capacity(), 40);
        assert_eq!(ShipClass::Hauler.cargo_capacity(), 100);
        assert_eq!(ShipClass::Shuttle.speed(), 3);
        assert_eq!(ShipClass::Freighter.speed(), 2);
        assert_eq!(ShipClass::Hauler.speed(), 1);
    }

    #[test]
    fn new_ship_is_docked() {
        let ship = kestrel();
        assert_eq!(ship.id, ShipId(7));
        assert_eq!(ship.name, "Kestrel");
        assert_eq!(ship.class, ShipClass::Freighter);
        assert_eq!(ship.location, Location::Docked(SystemId(1)));
        assert!(ship.is_docked());
        assert_eq!(ship.docked_at(), Some(SystemId(1)));
    }

    #[test]
    fn depart_and_arrive() {
        let mut ship = kestrel();
        assert!(ship.depart(SystemId(2), 2));
        assert_eq!(
            ship.location,
            Location::InTransit {
                from: SystemId(1),
                to: SystemId(2),
                ticks_remaining: 2
            }
        );
        assert!(!ship.is_docked());
        assert_eq!(ship.docked_at(), None);

        ship.tick();
        assert_eq!(
            ship.location,
            Location::InTransit {
                from: SystemId(1),
                to: SystemId(2),
                ticks_remaining: 1
            }
        );
        ship.tick();
        assert_eq!(ship.location, Location::Docked(SystemId(2)));
    }

    #[test]
    fn invalid_departures_change_nothing() {
        let mut ship = kestrel();
        assert!(!ship.depart(SystemId(1), 3), "already there");
        assert!(!ship.depart(SystemId(2), 0), "zero-tick trip");
        assert_eq!(ship.location, Location::Docked(SystemId(1)));

        assert!(ship.depart(SystemId(2), 5));
        assert!(!ship.depart(SystemId(3), 5), "already in transit");
    }

    #[test]
    fn ticking_while_docked_is_a_no_op() {
        let mut ship = kestrel();
        ship.tick();
        assert_eq!(ship.location, Location::Docked(SystemId(1)));
    }
}
