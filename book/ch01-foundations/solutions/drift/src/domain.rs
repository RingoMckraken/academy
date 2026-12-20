//! Core game types. No I/O, no UI, no database: pure data and rules.
//!
//! The submodules are private (`mod`, not `pub mod`). Callers use the
//! re-exports below, so `drift::domain::Credits` works no matter which file
//! `Credits` lives in.

mod commodity;
mod coord;
mod ids;
mod money;
mod ship;
mod system;

pub use commodity::{Category, Commodity};
pub use coord::Coord;
pub use ids::{ShipId, SystemId};
pub use money::Credits;
pub use ship::{Location, Ship, ShipClass};
pub use system::{Economy, StarSystem};
