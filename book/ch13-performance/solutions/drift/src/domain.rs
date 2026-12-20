//! Core game types. No I/O, no UI, no database: pure data and rules.
//!
//! The submodules are private (`mod`, not `pub mod`). Callers use the
//! re-exports below, so `drift::domain::Credits` works no matter which file
//! `Credits` lives in.

mod cargo;
mod commodity;
mod coord;
mod ids;
mod market;
mod money;
mod player;
mod pricing;
mod ship;
mod system;
mod table;
mod trade;
mod world;

pub use cargo::{CargoError, CargoHold, CargoStack};
pub use commodity::{Category, Commodity, UnknownCommodity};
pub use coord::Coord;
pub use ids::{ShipId, SystemId};
pub use market::{Market, StockError};
pub use money::Credits;
pub use player::{Player, WalletError};
pub use pricing::{FixedPricing, PricingModel, Quote, ScarcityPricing};
pub use ship::{DepartError, Location, Ship, ShipClass};
pub use system::{Economy, StarSystem};
pub use table::{Inserted, Table};
pub use trade::{Side, TradeRecord};
pub use world::{
    Journey, PRICE_HISTORY_LEN, PriceHistory, TradeError, TradeIdea, TransferError, TravelError,
    World,
};
