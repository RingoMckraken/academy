//! Chapter 2 milestone acceptance tests.
//!
//!     cp book/ch02-ownership/milestone/tests/*.rs tests/
//!     cargo test
//!
//! Each chapter's milestone/tests/ holds the *full* suite as of that chapter,
//! so copying all of it keeps earlier tests up to date when an API evolves.

use drift::domain::{
    CargoError, CargoHold, CargoStack, Commodity, Coord, Economy, Market, Ship, ShipClass, ShipId,
    StarSystem, StockError, SystemId, TransferError, World,
};

mod commodity_index {
    use super::*;

    #[test]
    fn index_matches_position_in_all() {
        assert_eq!(Commodity::COUNT, 8);
        for (i, c) in Commodity::ALL.into_iter().enumerate() {
            assert_eq!(c.index(), i, "{c:?}");
        }
    }
}

mod cargo_hold {
    use super::*;
    use Commodity::*;

    #[test]
    fn new_hold_is_empty() {
        let hold = CargoHold::new(40);
        assert_eq!(hold.capacity(), 40);
        assert_eq!(hold.used(), 0);
        assert_eq!(hold.free(), 40);
        assert!(hold.is_empty());
        assert!(hold.stacks().is_empty());
    }

    #[test]
    fn load_accounts_for_mass() {
        let mut hold = CargoHold::new(40);
        hold.load(Ore, 5).unwrap(); // 2t each
        hold.load(Machinery, 2).unwrap(); // 3t each
        assert_eq!(hold.used(), 16);
        assert_eq!(hold.free(), 24);
        assert_eq!(hold.quantity_of(Ore), 5);
        assert_eq!(hold.quantity_of(Food), 0);
    }

    #[test]
    fn loading_same_commodity_merges_stacks_in_first_loaded_order() {
        let mut hold = CargoHold::new(100);
        hold.load(Water, 3).unwrap();
        hold.load(Food, 1).unwrap();
        hold.load(Water, 4).unwrap();
        assert_eq!(
            hold.stacks(),
            &[
                CargoStack {
                    commodity: Water,
                    quantity: 7
                },
                CargoStack {
                    commodity: Food,
                    quantity: 1
                },
            ]
        );
    }

    #[test]
    fn load_rejects_overflow_and_changes_nothing() {
        let mut hold = CargoHold::new(10);
        hold.load(Ore, 3).unwrap(); // 6t
        assert_eq!(
            hold.load(Machinery, 2), // needs 6t, 4 free
            Err(CargoError::NotEnoughSpace {
                required: 6,
                available: 4
            })
        );
        assert_eq!(hold.used(), 6);
        assert_eq!(hold.stacks().len(), 1);
    }

    #[test]
    fn absurd_quantities_do_not_wrap() {
        let mut hold = CargoHold::new(10);
        assert_eq!(
            hold.load(Ore, u32::MAX),
            Err(CargoError::NotEnoughSpace {
                required: u32::MAX,
                available: 10
            })
        );
    }

    #[test]
    fn exact_fit_and_zero_quantity() {
        let mut hold = CargoHold::new(9);
        hold.load(Machinery, 3).unwrap();
        assert_eq!(hold.free(), 0);
        assert_eq!(hold.load(Food, 0), Ok(()), "loading nothing always fits");
        assert_eq!(hold.stacks().len(), 1, "no empty stack was added");
    }

    #[test]
    fn unload_removes_empty_stacks() {
        let mut hold = CargoHold::new(100);
        hold.load(Food, 5).unwrap();
        hold.load(Water, 5).unwrap();
        hold.unload(Food, 2).unwrap();
        assert_eq!(hold.quantity_of(Food), 3);
        hold.unload(Food, 3).unwrap();
        assert_eq!(hold.quantity_of(Food), 0);
        assert_eq!(
            hold.stacks(),
            &[CargoStack {
                commodity: Water,
                quantity: 5
            }]
        );
    }

    #[test]
    fn unload_rejects_more_than_aboard() {
        let mut hold = CargoHold::new(100);
        hold.load(Food, 5).unwrap();
        assert_eq!(
            hold.unload(Food, 6),
            Err(CargoError::NotEnoughCargo {
                requested: 6,
                available: 5
            })
        );
        assert_eq!(
            hold.unload(Ore, 1),
            Err(CargoError::NotEnoughCargo {
                requested: 1,
                available: 0
            })
        );
        assert_eq!(hold.quantity_of(Food), 5);
    }

    #[test]
    fn clear_hands_over_everything() {
        let mut hold = CargoHold::new(100);
        hold.load(Food, 1).unwrap();
        hold.load(Ore, 2).unwrap();
        let taken = hold.clear();
        assert_eq!(taken.len(), 2);
        assert!(hold.is_empty());
        assert_eq!(hold.free(), 100);
    }
}

mod market {
    use super::*;
    use Commodity::*;

    #[test]
    fn stock_round_trip() {
        let mut m = Market::new();
        assert_eq!(m.stock_of(Food), 0);
        m.add_stock(Food, 10);
        m.add_stock(Food, 5);
        assert_eq!(m.stock_of(Food), 15);
        assert_eq!(m.remove_stock(Food, 4), Ok(()));
        assert_eq!(m.stock_of(Food), 11);
        assert_eq!(m.stock_of(Water), 0, "other commodities untouched");
    }

    #[test]
    fn remove_more_than_stocked_fails_cleanly() {
        let mut m = Market::new();
        m.add_stock(Ore, 3);
        assert_eq!(
            m.remove_stock(Ore, 4),
            Err(StockError {
                requested: 4,
                available: 3
            })
        );
        assert_eq!(m.stock_of(Ore), 3);
    }

    #[test]
    fn add_saturates() {
        let mut m = Market::new();
        m.add_stock(Fuel, u32::MAX);
        m.add_stock(Fuel, 1);
        assert_eq!(m.stock_of(Fuel), u32::MAX);
    }
}

mod entities {
    use super::*;

    #[test]
    fn new_ship_has_hold_sized_by_class() {
        let ship = Ship::new(ShipId(1), "Mote", ShipClass::Shuttle, SystemId(1));
        assert_eq!(ship.cargo.capacity(), 10);
        assert!(ship.cargo.is_empty());
        let ship = Ship::new(ShipId(2), "Mule", ShipClass::Hauler, SystemId(1));
        assert_eq!(ship.cargo.capacity(), 100);
    }

    #[test]
    fn new_system_has_empty_market() {
        let s = StarSystem::new(SystemId(1), "Sol", Coord::new(0, 0), Economy::Industrial);
        assert_eq!(s.market, Market::new());
    }
}

mod world {
    use super::*;
    use Commodity::*;

    const SOL: SystemId = SystemId(1);
    const VEGA: SystemId = SystemId(2);
    const KESTREL: ShipId = ShipId(7);
    const WREN: ShipId = ShipId(8);

    /// Sol has 100 Food and 50 Ore. Kestrel (Freighter, 40t) and Wren
    /// (Shuttle, 10t) are docked at Sol.
    fn sample_world() -> World {
        let mut world = World::new();
        let mut sol = StarSystem::new(SOL, "Sol", Coord::new(0, 0), Economy::Industrial);
        sol.market.add_stock(Food, 100);
        sol.market.add_stock(Ore, 50);
        world.add_system(sol);
        world.add_system(StarSystem::new(
            VEGA,
            "Vega",
            Coord::new(6, 8),
            Economy::HighTech,
        ));
        world.add_ship(Ship::new(KESTREL, "Kestrel", ShipClass::Freighter, SOL));
        world.add_ship(Ship::new(WREN, "Wren", ShipClass::Shuttle, SOL));
        world
    }

    fn sol_stock(world: &World, c: Commodity) -> u32 {
        world.system(SOL).unwrap().market.stock_of(c)
    }

    fn aboard(world: &World, ship: ShipId, c: Commodity) -> u32 {
        world.ship(ship).unwrap().cargo.quantity_of(c)
    }

    #[test]
    fn lookups() {
        let world = sample_world();
        assert_eq!(world.systems().len(), 2);
        assert_eq!(world.ships().len(), 2);
        assert_eq!(world.system(VEGA).map(|s| s.name.as_str()), Some("Vega"));
        assert_eq!(world.ship(WREN).map(|s| s.name.as_str()), Some("Wren"));
        assert!(world.system(SystemId(99)).is_none());
        assert!(world.ship(ShipId(99)).is_none());
    }

    #[test]
    fn mutable_lookups() {
        let mut world = sample_world();
        world.system_mut(VEGA).unwrap().market.add_stock(Water, 7);
        assert_eq!(world.system(VEGA).unwrap().market.stock_of(Water), 7);
        world.ship_mut(WREN).unwrap().name = "Wren II".to_string();
        assert_eq!(world.ship(WREN).unwrap().name, "Wren II");
    }

    #[test]
    fn ships_docked_at_borrows_in_order() {
        let mut world = sample_world();
        let names: Vec<&str> = world
            .ships_docked_at(SOL)
            .iter()
            .map(|s| s.name.as_str())
            .collect();
        assert_eq!(names, ["Kestrel", "Wren"]);
        assert!(world.ships_docked_at(VEGA).is_empty());

        world.ship_mut(KESTREL).unwrap().depart(VEGA, 1);
        assert_eq!(world.ships_docked_at(SOL).len(), 1);
    }

    #[test]
    fn advance_moves_ships_and_counts_ticks() {
        let mut world = sample_world();
        assert_eq!(world.current_tick(), 0);
        world.ship_mut(KESTREL).unwrap().depart(VEGA, 2);
        world.advance();
        assert_eq!(world.current_tick(), 1);
        assert!(world.ships_docked_at(VEGA).is_empty());
        world.advance();
        assert_eq!(world.current_tick(), 2);
        assert_eq!(world.ship(KESTREL).unwrap().docked_at(), Some(VEGA));
    }

    #[test]
    fn load_moves_goods_from_market_to_hold() {
        let mut world = sample_world();
        assert_eq!(world.load_from_market(KESTREL, Food, 30), Ok(()));
        assert_eq!(sol_stock(&world, Food), 70);
        assert_eq!(aboard(&world, KESTREL, Food), 30);
    }

    #[test]
    fn unload_moves_goods_from_hold_to_market() {
        let mut world = sample_world();
        world.load_from_market(KESTREL, Ore, 10).unwrap();
        assert_eq!(world.unload_to_market(KESTREL, Ore, 4), Ok(()));
        assert_eq!(aboard(&world, KESTREL, Ore), 6);
        assert_eq!(sol_stock(&world, Ore), 44);
    }

    #[test]
    fn goods_travel_between_systems() {
        let mut world = sample_world();
        world.load_from_market(KESTREL, Food, 20).unwrap();
        world.ship_mut(KESTREL).unwrap().depart(VEGA, 1);
        world.advance();
        world.unload_to_market(KESTREL, Food, 20).unwrap();
        assert_eq!(world.system(VEGA).unwrap().market.stock_of(Food), 20);
        assert_eq!(sol_stock(&world, Food), 80);
    }

    #[test]
    fn unknown_ship() {
        let mut world = sample_world();
        assert_eq!(
            world.load_from_market(ShipId(99), Food, 1),
            Err(TransferError::UnknownShip(ShipId(99)))
        );
        assert_eq!(
            world.unload_to_market(ShipId(99), Food, 1),
            Err(TransferError::UnknownShip(ShipId(99)))
        );
    }

    #[test]
    fn ship_in_transit_cannot_trade() {
        let mut world = sample_world();
        world.ship_mut(KESTREL).unwrap().depart(VEGA, 3);
        assert_eq!(
            world.load_from_market(KESTREL, Food, 1),
            Err(TransferError::NotDocked(KESTREL))
        );
        assert_eq!(
            world.unload_to_market(KESTREL, Food, 1),
            Err(TransferError::NotDocked(KESTREL))
        );
    }

    #[test]
    fn ship_docked_at_unknown_system() {
        let mut world = sample_world();
        world.add_ship(Ship::new(
            ShipId(9),
            "Lost",
            ShipClass::Shuttle,
            SystemId(404),
        ));
        assert_eq!(
            world.load_from_market(ShipId(9), Food, 1),
            Err(TransferError::UnknownSystem(SystemId(404)))
        );
    }

    #[test]
    fn not_enough_stock_changes_nothing() {
        let mut world = sample_world();
        assert_eq!(
            world.load_from_market(KESTREL, Ore, 51),
            Err(TransferError::Stock(StockError {
                requested: 51,
                available: 50
            }))
        );
        assert_eq!(sol_stock(&world, Ore), 50);
        assert_eq!(aboard(&world, KESTREL, Ore), 0);
    }

    #[test]
    fn not_enough_space_changes_nothing() {
        // Wren holds 10t. 6 Ore = 12t.
        let mut world = sample_world();
        assert_eq!(
            world.load_from_market(WREN, Ore, 6),
            Err(TransferError::Cargo(CargoError::NotEnoughSpace {
                required: 12,
                available: 10
            }))
        );
        assert_eq!(sol_stock(&world, Ore), 50, "market untouched");
        assert_eq!(aboard(&world, WREN, Ore), 0, "hold untouched");
    }

    #[test]
    fn stock_is_checked_before_space() {
        // Both would fail. The spec says the stock error wins.
        let mut world = sample_world();
        assert_eq!(
            world.load_from_market(WREN, Ore, 500),
            Err(TransferError::Stock(StockError {
                requested: 500,
                available: 50
            }))
        );
    }

    #[test]
    fn unloading_more_than_aboard_changes_nothing() {
        let mut world = sample_world();
        world.load_from_market(KESTREL, Food, 5).unwrap();
        assert_eq!(
            world.unload_to_market(KESTREL, Food, 6),
            Err(TransferError::Cargo(CargoError::NotEnoughCargo {
                requested: 6,
                available: 5
            }))
        );
        assert_eq!(aboard(&world, KESTREL, Food), 5);
        assert_eq!(sol_stock(&world, Food), 95);
    }
}
