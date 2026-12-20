//! Chapter 4 acceptance tests: the player's wallet and trading at base prices.

use drift::domain::{
    CargoError, Commodity, Coord, Credits, Economy, Player, Ship, ShipClass, ShipId, StarSystem,
    StockError, SystemId, TradeError, TransferError, WalletError, World,
};

const SOL: SystemId = SystemId(1);
const VEGA: SystemId = SystemId(2);
const KESTREL: ShipId = ShipId(1); // Freighter, 40t hold
const WREN: ShipId = ShipId(2); // Shuttle, 10t hold

/// Sol has 100 Food and 50 Ore. Both ships docked at Sol. The player has `credits`.
fn world(credits: u64) -> World {
    let mut w = World::new();
    let mut sol = StarSystem::new(SOL, "Sol", Coord::new(0, 0), Economy::Industrial);
    sol.market.add_stock(Commodity::Food, 100);
    sol.market.add_stock(Commodity::Ore, 50);
    w.add_system(sol);
    w.add_system(StarSystem::new(
        VEGA,
        "Vega",
        Coord::new(6, 8),
        Economy::HighTech,
    ));
    w.add_ship(Ship::new(KESTREL, "Kestrel", ShipClass::Freighter, SOL));
    w.add_ship(Ship::new(WREN, "Wren", ShipClass::Shuttle, SOL));
    *w.player_mut() = Player::new("Ada", Credits::new(credits));
    w
}

fn price(commodity: Commodity, quantity: u32) -> Credits {
    commodity.base_price().checked_mul(quantity).unwrap()
}

/// Everything a failed trade must leave untouched.
fn snapshot(w: &World) -> (Credits, u32, u32, u32) {
    (
        w.player().credits(),
        w.system(SOL).unwrap().market.stock_of(Commodity::Food),
        w.ship(KESTREL).unwrap().cargo.quantity_of(Commodity::Food),
        w.ship(WREN).unwrap().cargo.quantity_of(Commodity::Food),
    )
}

mod wallet {
    use super::*;

    #[test]
    fn new_player() {
        let p = Player::new("Ada", Credits::new(250));
        assert_eq!(p.name(), "Ada");
        assert_eq!(p.credits(), Credits::new(250));
    }

    #[test]
    fn a_new_world_has_a_broke_player() {
        assert_eq!(World::new().player().credits(), Credits::ZERO);
    }

    #[test]
    fn spend_and_earn() {
        let mut p = Player::new("Ada", Credits::new(100));
        p.spend(Credits::new(30)).unwrap();
        p.earn(Credits::new(5)).unwrap();
        assert_eq!(p.credits(), Credits::new(75));
        p.spend(Credits::new(75)).unwrap();
        assert_eq!(p.credits(), Credits::ZERO);
    }

    #[test]
    fn overspending_fails_and_changes_nothing() {
        let mut p = Player::new("Ada", Credits::new(100));
        assert_eq!(
            p.spend(Credits::new(101)),
            Err(WalletError::InsufficientFunds {
                needed: Credits::new(101),
                available: Credits::new(100)
            })
        );
        assert_eq!(p.credits(), Credits::new(100));
    }

    #[test]
    fn overflow_fails_and_changes_nothing() {
        let mut p = Player::new("Ada", Credits::new(u64::MAX - 1));
        assert_eq!(p.earn(Credits::new(2)), Err(WalletError::Overflow));
        assert_eq!(p.credits(), Credits::new(u64::MAX - 1));
    }
}

mod buying {
    use super::*;

    #[test]
    fn buy_pays_base_price_and_moves_goods() {
        let mut w = world(1_000);
        let cost = w.buy(KESTREL, Commodity::Food, 10).unwrap();
        assert_eq!(cost, price(Commodity::Food, 10));
        assert_eq!(
            w.player().credits(),
            Credits::new(1_000).checked_sub(cost).unwrap()
        );
        assert_eq!(w.system(SOL).unwrap().market.stock_of(Commodity::Food), 90);
        assert_eq!(
            w.ship(KESTREL).unwrap().cargo.quantity_of(Commodity::Food),
            10
        );
    }

    #[test]
    fn spending_everything_is_fine() {
        let exact = price(Commodity::Food, 5).amount();
        let mut w = world(exact);
        w.buy(KESTREL, Commodity::Food, 5).unwrap();
        assert_eq!(w.player().credits(), Credits::ZERO);
    }

    #[test]
    fn cannot_afford() {
        let mut w = world(10);
        let before = snapshot(&w);
        let err = w.buy(KESTREL, Commodity::Food, 10).unwrap_err();
        assert_eq!(
            err,
            TradeError::Wallet(WalletError::InsufficientFunds {
                needed: price(Commodity::Food, 10),
                available: Credits::new(10)
            })
        );
        assert_eq!(snapshot(&w), before, "a failed buy changes nothing");
    }

    #[test]
    fn not_enough_stock() {
        let mut w = world(1_000_000);
        let before = snapshot(&w);
        let err = w.buy(KESTREL, Commodity::Food, 101).unwrap_err();
        assert_eq!(
            err,
            TradeError::Transfer(TransferError::Stock(StockError {
                requested: 101,
                available: 100
            }))
        );
        assert_eq!(snapshot(&w), before);
    }

    #[test]
    fn not_enough_space() {
        let mut w = world(1_000_000);
        let before = snapshot(&w);
        let err = w.buy(WREN, Commodity::Food, 11).unwrap_err();
        assert_eq!(
            err,
            TradeError::Transfer(TransferError::Cargo(CargoError::NotEnoughSpace {
                required: 11,
                available: 10
            }))
        );
        assert_eq!(snapshot(&w), before);
    }

    #[test]
    fn ship_must_exist_and_be_docked() {
        let mut w = world(1_000_000);
        assert_eq!(
            w.buy(ShipId(99), Commodity::Food, 1),
            Err(TradeError::Transfer(TransferError::UnknownShip(ShipId(99))))
        );
        w.send_ship(KESTREL, VEGA).unwrap();
        let before = snapshot(&w);
        assert_eq!(
            w.buy(KESTREL, Commodity::Food, 1),
            Err(TradeError::Transfer(TransferError::NotDocked(KESTREL)))
        );
        assert_eq!(snapshot(&w), before);
    }

    #[test]
    fn absurd_quantities_do_not_overflow() {
        // Luxuries cost 250 each. u32::MAX of them is still well inside a u64,
        // so this one is about funds, not overflow. It must not panic either way.
        let mut w = world(1_000);
        assert!(w.buy(KESTREL, Commodity::Luxuries, u32::MAX).is_err());
        assert_eq!(w.player().credits(), Credits::new(1_000));
    }
}

mod selling {
    use super::*;

    #[test]
    fn sell_earns_base_price_and_moves_goods() {
        let mut w = world(1_000);
        w.buy(KESTREL, Commodity::Food, 10).unwrap();
        let after_buy = w.player().credits();
        let revenue = w.sell(KESTREL, Commodity::Food, 4).unwrap();
        assert_eq!(revenue, price(Commodity::Food, 4));
        assert_eq!(
            w.player().credits(),
            after_buy.checked_add(revenue).unwrap()
        );
        assert_eq!(
            w.ship(KESTREL).unwrap().cargo.quantity_of(Commodity::Food),
            6
        );
        assert_eq!(w.system(SOL).unwrap().market.stock_of(Commodity::Food), 94);
    }

    #[test]
    fn cannot_sell_what_you_do_not_have() {
        let mut w = world(1_000);
        w.buy(KESTREL, Commodity::Food, 3).unwrap();
        let before = snapshot(&w);
        assert_eq!(
            w.sell(KESTREL, Commodity::Food, 4),
            Err(TradeError::Transfer(TransferError::Cargo(
                CargoError::NotEnoughCargo {
                    requested: 4,
                    available: 3
                }
            )))
        );
        assert_eq!(snapshot(&w), before);
    }

    #[test]
    fn a_full_wallet_refuses_more_money() {
        let mut w = world(1_000);
        w.buy(KESTREL, Commodity::Food, 10).unwrap();
        // Fill the wallet to the brim.
        let top_up = u64::MAX - w.player().credits().amount();
        w.player_mut().earn(Credits::new(top_up)).unwrap();
        let before = snapshot(&w);
        assert_eq!(
            w.sell(KESTREL, Commodity::Food, 1),
            Err(TradeError::Wallet(WalletError::Overflow))
        );
        assert_eq!(snapshot(&w), before, "cargo stays aboard if payment fails");
    }
}
