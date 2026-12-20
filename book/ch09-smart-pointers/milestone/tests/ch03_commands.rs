//! Chapter 3 acceptance tests, **updated in Chapter 4**: `load`/`unload`
//! became `buy`/`sell` (`Command::Buy`/`Command::Sell`).
//!
//! The domain changes and the command parser.
//!
//!     cp book/ch09-smart-pointers/milestone/tests/*.rs tests/
//!     cargo test

use drift::command::{Command, ParseError, Quantity, parse_command};
use drift::domain::{
    Commodity, Coord, DepartError, Economy, Location, Ship, ShipClass, ShipId, StarSystem,
    SystemId, TravelError, World,
};

mod domain_changes {
    use super::*;

    #[test]
    fn commodity_from_name() {
        assert_eq!(Commodity::from_name("Food"), Some(Commodity::Food));
        assert_eq!(
            Commodity::from_name("  eLeCtRoNiCs "),
            Some(Commodity::Electronics)
        );
        assert_eq!(Commodity::from_name("gold"), None);
        assert_eq!(Commodity::from_name(""), None);
        for c in Commodity::ALL {
            assert_eq!(Commodity::from_name(c.name()), Some(c));
        }
    }

    #[test]
    fn depart_errors_are_checked_in_order() {
        let mut ship = Ship::new(ShipId(1), "Kestrel", ShipClass::Freighter, SystemId(1));
        // Same system AND zero ticks: AlreadyThere is checked first.
        assert_eq!(ship.depart(SystemId(1), 0), Err(DepartError::AlreadyThere));
        ship.depart(SystemId(2), 3).unwrap();
        // In transit AND same-as-destination AND zero ticks: NotDocked wins.
        assert_eq!(ship.depart(SystemId(2), 0), Err(DepartError::NotDocked));
    }

    fn world() -> World {
        let mut w = World::new();
        w.add_system(StarSystem::new(
            SystemId(1),
            "Sol",
            Coord::new(0, 0),
            Economy::Industrial,
        ));
        w.add_system(StarSystem::new(
            SystemId(2),
            "New Terra",
            Coord::new(6, 8),
            Economy::HighTech,
        ));
        w.add_ship(Ship::new(
            ShipId(1),
            "Kestrel",
            ShipClass::Freighter,
            SystemId(1),
        )); // speed 2
        w.add_ship(Ship::new(ShipId(2), "Mule", ShipClass::Hauler, SystemId(1))); // speed 1
        w
    }

    #[test]
    fn system_by_name_ignores_case_and_whitespace() {
        let w = world();
        assert_eq!(w.system_by_name("sol").map(|s| s.id), Some(SystemId(1)));
        assert_eq!(
            w.system_by_name(" NEW TERRA ").map(|s| s.id),
            Some(SystemId(2))
        );
        assert!(w.system_by_name("Vega").is_none());
    }

    #[test]
    fn send_ship_computes_ticks_from_distance_and_speed() {
        let mut w = world();
        // distance 10: Freighter (speed 2) takes 5 ticks, Hauler (speed 1) takes 10.
        assert_eq!(w.send_ship(ShipId(1), SystemId(2)), Ok(5));
        assert_eq!(w.send_ship(ShipId(2), SystemId(2)), Ok(10));
        assert_eq!(
            w.ship(ShipId(1)).unwrap().location,
            Location::InTransit {
                from: SystemId(1),
                to: SystemId(2),
                ticks_remaining: 5
            }
        );
    }

    #[test]
    fn send_ship_rounds_up_and_takes_at_least_one_tick() {
        let mut w = World::new();
        w.add_system(StarSystem::new(
            SystemId(1),
            "A",
            Coord::new(0, 0),
            Economy::Frontier,
        ));
        w.add_system(StarSystem::new(
            SystemId(2),
            "B",
            Coord::new(1, 0),
            Economy::Frontier,
        ));
        w.add_system(StarSystem::new(
            SystemId(3),
            "C",
            Coord::new(0, 0),
            Economy::Frontier,
        ));
        w.add_ship(Ship::new(
            ShipId(1),
            "Dart",
            ShipClass::Shuttle,
            SystemId(1),
        )); // speed 3
        assert_eq!(
            w.send_ship(ShipId(1), SystemId(2)),
            Ok(1),
            "1/3 rounds up to 1"
        );

        // A system at the same coordinates still takes a tick.
        let mut w2 = World::new();
        w2.add_system(StarSystem::new(
            SystemId(1),
            "A",
            Coord::new(0, 0),
            Economy::Frontier,
        ));
        w2.add_system(StarSystem::new(
            SystemId(3),
            "C",
            Coord::new(0, 0),
            Economy::Frontier,
        ));
        w2.add_ship(Ship::new(
            ShipId(1),
            "Dart",
            ShipClass::Shuttle,
            SystemId(1),
        ));
        assert_eq!(w2.send_ship(ShipId(1), SystemId(3)), Ok(1));
    }

    #[test]
    fn send_ship_errors() {
        let mut w = world();
        assert_eq!(
            w.send_ship(ShipId(9), SystemId(2)),
            Err(TravelError::UnknownShip(ShipId(9)))
        );
        assert_eq!(
            w.send_ship(ShipId(1), SystemId(9)),
            Err(TravelError::UnknownSystem(SystemId(9)))
        );
        assert_eq!(
            w.send_ship(ShipId(1), SystemId(1)),
            Err(TravelError::Depart(DepartError::AlreadyThere))
        );
        w.send_ship(ShipId(1), SystemId(2)).unwrap();
        assert_eq!(
            w.send_ship(ShipId(1), SystemId(1)),
            Err(TravelError::Depart(DepartError::NotDocked))
        );
    }
}

mod parser {
    use super::*;

    fn ok(input: &str) -> Command {
        parse_command(input).unwrap_or_else(|e| panic!("{input:?} failed: {e:?}"))
    }

    fn err(input: &str) -> ParseError {
        match parse_command(input) {
            Ok(cmd) => panic!("{input:?} should fail, got {cmd:?}"),
            Err(e) => e,
        }
    }

    #[test]
    fn buy_and_sell() {
        assert_eq!(
            ok("buy 10 food"),
            Command::Buy {
                quantity: Quantity::Exactly(10),
                commodity: Commodity::Food
            }
        );
        assert_eq!(
            ok("  SELL   all   Ore "),
            Command::Sell {
                quantity: Quantity::All,
                commodity: Commodity::Ore
            }
        );
        assert_eq!(
            ok("Buy ALL electronics"),
            Command::Buy {
                quantity: Quantity::All,
                commodity: Commodity::Electronics
            }
        );
    }

    #[test]
    fn buy_errors() {
        assert_eq!(
            err("buy"),
            ParseError::MissingArgument {
                command: "buy",
                expected: "quantity"
            }
        );
        assert_eq!(
            err("sell 5"),
            ParseError::MissingArgument {
                command: "sell",
                expected: "commodity"
            }
        );
        assert_eq!(
            err("buy five food"),
            ParseError::InvalidNumber("five".into())
        );
        assert_eq!(err("buy 0 food"), ParseError::InvalidNumber("0".into()));
        assert_eq!(err("buy -3 food"), ParseError::InvalidNumber("-3".into()));
        assert_eq!(
            err("buy 5 gold"),
            ParseError::UnknownCommodity("gold".into())
        );
        assert_eq!(
            err("buy 5 food please"),
            ParseError::UnexpectedArgument {
                command: "buy",
                found: "please".into()
            }
        );
    }

    #[test]
    fn go_takes_the_rest_of_the_line() {
        assert_eq!(
            ok("go vega"),
            Command::Go {
                destination: "vega".into()
            }
        );
        assert_eq!(
            ok("GO   New    Terra"),
            Command::Go {
                destination: "New Terra".into()
            },
            "words re-joined with single spaces, case preserved"
        );
        assert_eq!(
            err("go"),
            ParseError::MissingArgument {
                command: "go",
                expected: "system name"
            }
        );
    }

    #[test]
    fn wait() {
        assert_eq!(ok("wait"), Command::Wait { ticks: 1 });
        assert_eq!(ok("wait 12"), Command::Wait { ticks: 12 });
        assert_eq!(err("wait 0"), ParseError::InvalidNumber("0".into()));
        assert_eq!(err("wait soon"), ParseError::InvalidNumber("soon".into()));
        assert_eq!(
            err("wait 1 2"),
            ParseError::UnexpectedArgument {
                command: "wait",
                found: "2".into()
            }
        );
    }

    #[test]
    fn select_ship() {
        assert_eq!(ok("ship 2"), Command::SelectShip(ShipId(2)));
        assert_eq!(
            ok("ship 0"),
            Command::SelectShip(ShipId(0)),
            "0 is a valid id"
        );
        assert_eq!(
            err("ship"),
            ParseError::MissingArgument {
                command: "ship",
                expected: "ship id"
            }
        );
        assert_eq!(err("ship x"), ParseError::InvalidNumber("x".into()));
    }

    #[test]
    fn help_and_quit() {
        assert_eq!(ok("help"), Command::Help);
        assert_eq!(ok("HELP"), Command::Help);
        assert_eq!(ok("quit"), Command::Quit);
        assert_eq!(ok("exit"), Command::Quit);
        assert_eq!(
            err("quit now"),
            ParseError::UnexpectedArgument {
                command: "quit",
                found: "now".into()
            }
        );
    }

    #[test]
    fn empty_and_unknown() {
        assert_eq!(err(""), ParseError::Empty);
        assert_eq!(err("   \t "), ParseError::Empty);
        assert_eq!(
            err("Fly vega"),
            ParseError::UnknownCommand("Fly".into()),
            "as typed"
        );
    }
}
