//! Chapter 5 acceptance tests: pricing models behind a trait.

use drift::domain::{
    Commodity, Coord, Credits, Economy, FixedPricing, Player, PricingModel, Quote, ScarcityPricing,
    Ship, ShipClass, ShipId, StarSystem, SystemId, World,
};

const SOL: SystemId = SystemId(1);
const KESTREL: ShipId = ShipId(1);

fn system_with(commodity: Commodity, stock: u32) -> StarSystem {
    let mut s = StarSystem::new(SOL, "Sol", Coord::new(0, 0), Economy::Industrial);
    s.market.add_stock(commodity, stock);
    s
}

/// Sol with 100 of every commodity, Kestrel docked, 1,000,000 cr.
fn world() -> World {
    let mut w = World::new();
    let mut sol = StarSystem::new(
        SOL,
        String::from("Sol"),
        Coord::new(0, 0),
        Economy::Industrial,
    );
    for c in Commodity::ALL {
        sol.market.add_stock(c, 100);
    }
    w.add_system(sol);
    w.add_ship(Ship::new(
        KESTREL,
        String::from("Kestrel"),
        ShipClass::Freighter,
        SOL,
    ));
    *w.player_mut() = Player::new(String::from("Ada"), Credits::new(1_000_000));
    w
}

#[test]
fn fixed_pricing_is_base_price() {
    let sol = system_with(Commodity::Food, 3);
    for c in Commodity::ALL {
        assert_eq!(
            FixedPricing.quote(c, &sol),
            Quote {
                buy: c.base_price(),
                sell: c.base_price()
            }
        );
    }
}

#[test]
fn a_new_world_uses_fixed_pricing() {
    let w = world();
    assert_eq!(
        w.quote(SOL, Commodity::Ore).unwrap().buy,
        Commodity::Ore.base_price()
    );
    assert_eq!(w.quote(SystemId(99), Commodity::Ore), None);
}

#[test]
fn scarcity_sells_below_buy_and_never_free() {
    let model = ScarcityPricing::default();
    for c in Commodity::ALL {
        for stock in [0, 1, 50, 100, 1_000, 100_000] {
            let q = model.quote(c, &system_with(c, stock));
            assert!(q.sell <= q.buy, "{c} at {stock}: {q:?}");
            assert!(q.sell >= Credits::new(1), "{c} at {stock}: {q:?}");
        }
    }
}

#[test]
fn scarcity_raises_prices_as_stock_falls() {
    let model = ScarcityPricing::default();
    for c in Commodity::ALL {
        let mut previous = None;
        for stock in [100_000, 1_000, 200, 100, 50, 10, 0] {
            let buy = model.quote(c, &system_with(c, stock)).buy;
            if let Some(prev) = previous {
                assert!(buy >= prev, "{c}: price fell as stock fell to {stock}");
            }
            previous = Some(buy);
        }
        let empty = model.quote(c, &system_with(c, 0)).buy;
        let glut = model.quote(c, &system_with(c, 100_000)).buy;
        assert!(
            empty > c.base_price(),
            "{c}: scarce goods cost more than base"
        );
        assert!(
            glut < c.base_price(),
            "{c}: plentiful goods cost less than base"
        );
    }
}

#[test]
fn trades_use_the_worlds_model() {
    let mut w = world();
    w.set_pricing(ScarcityPricing::default());
    // Changed in Chapter 12: a trade is priced at the stock level it
    // leaves behind, so the quote to compare with is the one *after* the
    // trade. (Quoting before it let a big buy-then-sell make money; the
    // Chapter 12 property `there_is_no_free_money` found that.)
    let cost = w.buy(KESTREL, Commodity::Food, 10).unwrap();
    let after = w.quote(SOL, Commodity::Food).unwrap();
    assert_eq!(cost, after.buy.checked_mul(10).unwrap());

    let revenue = w.sell(KESTREL, Commodity::Food, 4).unwrap();
    let after = w.quote(SOL, Commodity::Food).unwrap();
    assert_eq!(revenue, after.sell.checked_mul(4).unwrap());
}

#[test]
fn buying_moves_the_price() {
    let mut w = world();
    w.set_pricing(ScarcityPricing::default());
    let before = w.quote(SOL, Commodity::Food).unwrap().buy;
    w.buy(KESTREL, Commodity::Food, 40).unwrap();
    let after = w.quote(SOL, Commodity::Food).unwrap().buy;
    assert!(
        after > before,
        "stock fell from 100 to 60, so the price rose"
    );
}

/// A model defined *outside* your crate: the trait must be implementable
/// by anyone.
#[derive(Debug)]
struct HalfPrice;

impl PricingModel for HalfPrice {
    fn quote(&self, commodity: Commodity, _system: &StarSystem) -> Quote {
        let half = Credits::new(commodity.base_price().amount() / 2);
        Quote {
            buy: half,
            sell: half,
        }
    }
}

#[test]
fn custom_models_plug_in() {
    let mut w = world();
    w.set_pricing(HalfPrice);
    let cost = w.buy(KESTREL, Commodity::Food, 10).unwrap();
    assert_eq!(cost, Credits::new(100), "Food is 20 base, 10 at half price");
}

#[test]
fn commodities_parse() {
    assert_eq!("food".parse::<Commodity>(), Ok(Commodity::Food));
    assert_eq!(
        " ELECTRONICS ".parse::<Commodity>(),
        Ok(Commodity::Electronics)
    );
    let err = "gold".parse::<Commodity>().unwrap_err();
    assert!(err.to_string().contains("gold"), "{err}");
}

#[test]
fn constructors_take_string_or_str() {
    let a = Ship::new(KESTREL, "Kestrel", ShipClass::Freighter, SOL);
    let b = Ship::new(KESTREL, String::from("Kestrel"), ShipClass::Freighter, SOL);
    assert_eq!(a, b);
}
