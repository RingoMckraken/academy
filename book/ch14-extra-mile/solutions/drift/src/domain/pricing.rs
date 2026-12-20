use std::fmt;

use super::{Commodity, Credits, StarSystem};

/// What a market charges and pays for one unit of a commodity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    /// What the player pays per unit when buying.
    pub buy: Credits,
    /// What the player receives per unit when selling. Never more than `buy`.
    pub sell: Credits,
}

/// A pricing strategy.
///
/// `World` holds one as an `Arc<dyn PricingModel>` (a `Box` until Chapter
/// 10), so the strategy can be
/// picked at runtime (from a scenario, a difficulty setting, a test)
/// without making `World` generic.
///
/// `fmt::Debug` is a **supertrait**: every pricing model must also be
/// `Debug`. That's what lets `World` keep `#[derive(Debug)]` while holding
/// a `Box<dyn PricingModel>`. Without it, the compiler can't know the boxed
/// value is printable.
///
/// `Send + Sync` were added in Chapter 8. A `dyn Trait` is only `Send` if
/// the trait says so, so without them `World` (which holds a
/// `Box<dyn PricingModel>`) couldn't move into a spawned task, or be
/// shared with one. Any model with ordinary fields meets both bounds
/// automatically.
pub trait PricingModel: fmt::Debug + Send + Sync {
    /// Prices for one unit of `commodity` at `system`'s market.
    fn quote(&self, commodity: Commodity, system: &StarSystem) -> Quote;

    /// A short name for the UI. A default method: implementors may override it.
    fn name(&self) -> &str {
        "custom"
    }
}

/// Every commodity at its base price, buying and selling. This is Chapter
/// 4's behavior and `World::new()`'s default.
#[derive(Debug, Clone, Copy, Default)]
pub struct FixedPricing;

impl PricingModel for FixedPricing {
    fn quote(&self, commodity: Commodity, _system: &StarSystem) -> Quote {
        let price = commodity.base_price();
        Quote {
            buy: price,
            sell: price,
        }
    }

    fn name(&self) -> &str {
        "fixed"
    }
}

/// Prices rise as stock runs low and fall when it piles up, with a spread
/// between buying and selling.
///
/// ```text
/// ratio = (reference + 50) / (stock + 50), clamped to [0.5, 3.0]
/// mid   = base × ratio
/// buy   = round(mid × (1 + spread)),  sell = round(mid × (1 - spread)),  both ≥ 1
/// ```
///
/// At `stock == reference` the mid price is the base price. The `+ 50`
/// keeps an empty market from dividing by zero and softens the curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScarcityPricing {
    /// The stock level at which the mid price equals the base price.
    pub reference_stock: u32,
    /// Half the gap between buy and sell, as a fraction: 0.05 = ±5%.
    pub spread: f64,
}

impl Default for ScarcityPricing {
    fn default() -> ScarcityPricing {
        ScarcityPricing {
            reference_stock: 100,
            spread: 0.05,
        }
    }
}

impl PricingModel for ScarcityPricing {
    fn quote(&self, commodity: Commodity, system: &StarSystem) -> Quote {
        let stock = f64::from(system.market.stock_of(commodity));
        let reference = f64::from(self.reference_stock);
        let ratio = ((reference + 50.0) / (stock + 50.0)).clamp(0.5, 3.0);
        let mid = commodity.base_price().amount() as f64 * ratio;
        // `as u64` on a float saturates (and NaN becomes 0), so this can't
        // wrap. `.max(1)` keeps every price positive.
        let to_credits = |x: f64| Credits::new((x.round() as u64).max(1));
        Quote {
            buy: to_credits(mid * (1.0 + self.spread)),
            sell: to_credits(mid * (1.0 - self.spread)),
        }
    }

    fn name(&self) -> &str {
        "scarcity"
    }
}
