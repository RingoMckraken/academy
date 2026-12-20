//! Chapter 6 acceptance tests: production, consumption, price history,
//! map-backed storage, and trade ideas.
//!
//! Production and consumption rates are yours to choose. These tests read
//! your tables and check that `advance` applies them.

use drift::domain::{
    Commodity, Coord, Economy, FixedPricing, PRICE_HISTORY_LEN, ScarcityPricing, Ship, ShipClass,
    ShipId, StarSystem, SystemId, World,
};

const ECONOMIES: [Economy; 5] = [
    Economy::Agricultural,
    Economy::Mining,
    Economy::Industrial,
    Economy::HighTech,
    Economy::Frontier,
];

fn rate(table: &[(Commodity, u32)], c: Commodity) -> u32 {
    table.iter().filter(|(t, _)| *t == c).map(|(_, n)| n).sum()
}

#[test]
fn every_economy_does_something() {
    for e in ECONOMIES {
        assert!(
            !e.produces().is_empty() || !e.consumes().is_empty(),
            "{e:?} neither produces nor consumes"
        );
    }
    assert!(rate(Economy::Agricultural.produces(), Commodity::Food) > 0);
    assert!(rate(Economy::Mining.produces(), Commodity::Ore) > 0);
    assert!(rate(Economy::Frontier.consumes(), Commodity::Food) > 0);
}

/// One system per economy, ids 1..=5, each starting with `stock` of everything.
fn economy_world(stock: u32) -> World {
    let mut w = World::new();
    for (i, e) in ECONOMIES.into_iter().enumerate() {
        let mut s = StarSystem::new(
            SystemId(i as u32 + 1),
            format!("S{i}"),
            Coord::new(i as i32, 0),
            e,
        );
        for c in Commodity::ALL {
            s.market.add_stock(c, stock);
        }
        w.add_system(s);
    }
    w
}

#[test]
fn advance_produces_then_consumes() {
    for start in [0, 3, 50] {
        let mut w = economy_world(start);
        w.advance();
        for (i, e) in ECONOMIES.into_iter().enumerate() {
            let system = w.system(SystemId(i as u32 + 1)).unwrap();
            for c in Commodity::ALL {
                let produced = start + rate(e.produces(), c);
                let expected = produced - rate(e.consumes(), c).min(produced);
                assert_eq!(
                    system.market.stock_of(c),
                    expected,
                    "{e:?} {c} starting from {start}"
                );
            }
        }
    }
}

#[test]
fn price_history_records_every_tick() {
    let mut w = economy_world(100);
    w.set_pricing(ScarcityPricing::default());
    let sol = SystemId(1);
    assert!(
        w.price_history(sol, Commodity::Food).is_none(),
        "nothing yet"
    );

    for _ in 0..3 {
        w.advance();
    }
    let history = w.price_history(sol, Commodity::Food).unwrap();
    assert_eq!(history.len(), 3);
    assert_eq!(
        history.latest().copied(),
        Some(w.quote(sol, Commodity::Food).unwrap().buy),
        "the latest entry is the current buy price"
    );

    for _ in 0..PRICE_HISTORY_LEN + 5 {
        w.advance();
    }
    assert_eq!(
        w.price_history(sol, Commodity::Food).unwrap().len(),
        PRICE_HISTORY_LEN
    );
    assert!(w.price_history(SystemId(99), Commodity::Food).is_none());
}

#[test]
fn storage_is_keyed_by_id() {
    let mut w = World::new();
    w.add_system(StarSystem::new(
        SystemId(2),
        "Vega",
        Coord::new(6, 8),
        Economy::HighTech,
    ));
    w.add_system(StarSystem::new(
        SystemId(1),
        "Sol",
        Coord::new(0, 0),
        Economy::Industrial,
    ));
    let names: Vec<&str> = w.systems().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Sol", "Vega"], "id order, not insertion order");

    w.add_system(StarSystem::new(
        SystemId(2),
        "New Vega",
        Coord::new(6, 8),
        Economy::HighTech,
    ));
    assert_eq!(w.systems().len(), 2, "same id replaces");
    assert_eq!(w.system(SystemId(2)).unwrap().name, "New Vega");

    w.add_ship(Ship::new(
        ShipId(9),
        "Wren",
        ShipClass::Shuttle,
        SystemId(1),
    ));
    w.add_ship(Ship::new(
        ShipId(3),
        "Kestrel",
        ShipClass::Freighter,
        SystemId(1),
    ));
    let ships: Vec<ShipId> = w.ships().map(|s| s.id).collect();
    assert_eq!(ships, [ShipId(3), ShipId(9)]);
}

/// Sol has 100 Food and 100 Ore. Vega has none of either. Wolf has lots of Ore.
fn trading_world() -> World {
    let mut w = World::new();
    let mut sol = StarSystem::new(SystemId(1), "Sol", Coord::new(0, 0), Economy::Industrial);
    sol.market.add_stock(Commodity::Food, 100);
    sol.market.add_stock(Commodity::Ore, 100);
    w.add_system(sol);
    w.add_system(StarSystem::new(
        SystemId(2),
        "Vega",
        Coord::new(6, 8),
        Economy::HighTech,
    ));
    let mut wolf = StarSystem::new(SystemId(3), "Wolf", Coord::new(9, 0), Economy::Mining);
    wolf.market.add_stock(Commodity::Ore, 5_000);
    w.add_system(wolf);
    w
}

#[test]
fn fixed_prices_mean_no_trade_ideas() {
    let mut w = trading_world();
    w.set_pricing(FixedPricing);
    assert!(w.trade_ideas(SystemId(1)).is_empty());
}

#[test]
fn trade_ideas_find_profit() {
    let mut w = trading_world();
    w.set_pricing(ScarcityPricing::default());
    let sol = SystemId(1);
    let ideas = w.trade_ideas(sol);
    assert!(!ideas.is_empty());

    for idea in &ideas {
        assert_ne!(idea.to, sol, "never 'sell where you bought'");
        assert!(w.system(sol).unwrap().market.stock_of(idea.commodity) > 0);
        assert_eq!(idea.buy, w.quote(sol, idea.commodity).unwrap().buy);
        assert_eq!(idea.sell, w.quote(idea.to, idea.commodity).unwrap().sell);
        assert!(idea.sell > idea.buy);
        assert_eq!(idea.sell.checked_sub(idea.buy), Some(idea.profit_per_unit));
    }
    // Best first.
    let profits: Vec<_> = ideas.iter().map(|i| i.profit_per_unit).collect();
    let mut sorted = profits.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    assert_eq!(profits, sorted);

    // Food sells well at Vega (none there). Ore at Wolf is a glut: no profit.
    assert!(
        ideas
            .iter()
            .any(|i| i.commodity == Commodity::Food && i.to == SystemId(2))
    );
    assert!(
        !ideas
            .iter()
            .any(|i| i.commodity == Commodity::Ore && i.to == SystemId(3))
    );
}

#[test]
fn trade_ideas_for_unknown_or_empty_systems() {
    let mut w = trading_world();
    w.set_pricing(ScarcityPricing::default());
    assert!(w.trade_ideas(SystemId(99)).is_empty());
    assert!(
        w.trade_ideas(SystemId(2)).is_empty(),
        "Vega has nothing to sell"
    );
}
