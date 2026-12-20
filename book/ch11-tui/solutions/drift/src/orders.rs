//! The commands that change the world: buy, sell, go, wait.
//!
//! These moved out of `App` in Chapter 10, because two callers need them
//! now: the `App` itself when it owns the world (tests, and every chapter
//! before this one), and the simulation task when it owns the world (the
//! real game). A free function over `&mut World` serves both.

use crate::app::AppError;
use crate::command::{Command, Quantity};
use crate::domain::{Commodity, Credits, Ship, ShipId, Side, TradeRecord, World};

/// What an order did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    /// For the player's log.
    pub message: String,
    /// A trade to add to the ledger, if one happened.
    pub trade: Option<TradeRecord>,
}

impl Command {
    /// Does this command change the world? Only these go to the
    /// simulation; the rest (help, routes, ship selection, speed, quit) are
    /// the UI's own business.
    pub fn changes_world(&self) -> bool {
        matches!(
            self,
            Command::Buy { .. } | Command::Sell { .. } | Command::Go { .. } | Command::Wait { .. }
        )
    }
}

/// Run a world-changing command for `ship`.
pub fn apply(world: &mut World, ship_id: ShipId, command: &Command) -> Result<Applied, AppError> {
    match *command {
        Command::Buy {
            quantity,
            commodity,
        } => {
            let quantity = resolve_buy(world, ship_id, quantity, commodity)?;
            let cost = world
                .buy(ship_id, commodity, quantity)
                .map_err(|source| AppError::Buy {
                    quantity,
                    commodity,
                    source,
                })?;
            Ok(Applied {
                message: format!("Bought {quantity} {commodity} for {cost}"),
                trade: trade(world, ship_id, Side::Buy, commodity, quantity, cost),
            })
        }
        Command::Sell {
            quantity,
            commodity,
        } => {
            let quantity = match quantity {
                Quantity::Exactly(n) => n,
                Quantity::All => ship(world, ship_id)?.cargo.quantity_of(commodity),
            };
            let revenue =
                world
                    .sell(ship_id, commodity, quantity)
                    .map_err(|source| AppError::Sell {
                        quantity,
                        commodity,
                        source,
                    })?;
            Ok(Applied {
                message: format!("Sold {quantity} {commodity} for {revenue}"),
                trade: trade(world, ship_id, Side::Sell, commodity, quantity, revenue),
            })
        }
        Command::Go { ref destination } => {
            let system = world
                .system_by_name(destination)
                .ok_or_else(|| AppError::UnknownSystem(destination.clone()))?;
            let (to, name) = (system.id, system.name.clone());
            let journey = world
                .travel(ship_id, to)
                .map_err(|source| AppError::Travel {
                    destination: name.clone(),
                    source,
                })?;
            let ticks = journey.ticks;
            let message = if journey.route.hops() <= 1 {
                format!("Departing for {name}: {ticks} ticks")
            } else {
                let via: Vec<&str> = journey
                    .route
                    .systems
                    .iter()
                    .map(|&id| world.system(id).map_or("?", |s| s.name.as_str()))
                    .collect();
                format!(
                    "Departing for {name}: {} ({} jumps, {ticks} ticks)",
                    via.join(" → "),
                    journey.route.hops()
                )
            };
            Ok(Applied {
                message,
                trade: None,
            })
        }
        Command::Wait { ticks } => {
            for _ in 0..ticks {
                world.advance();
            }
            Ok(Applied {
                message: format!("Tick {}", world.current_tick()),
                trade: None,
            })
        }
        _ => Err(AppError::NotAnOrder(format!("{command:?}"))),
    }
}

fn ship(world: &World, id: ShipId) -> Result<&Ship, AppError> {
    world.ship(id).ok_or(AppError::UnknownShip(id))
}

/// A ledger line for a completed trade. Trading 0 units is allowed, but
/// isn't worth a ledger line.
fn trade(
    world: &World,
    ship_id: ShipId,
    side: Side,
    commodity: Commodity,
    quantity: u32,
    total: Credits,
) -> Option<TradeRecord> {
    let system = world.ship(ship_id).and_then(Ship::docked_at)?;
    if quantity == 0 {
        return None;
    }
    Some(TradeRecord {
        tick: world.current_tick(),
        ship: ship_id,
        system,
        commodity,
        side,
        quantity,
        // Exact: the total was computed as unit price × quantity.
        unit_price: Credits::new(total.amount() / u64::from(quantity)),
    })
}

/// `buy all X`: as much as the market has, the hold fits, and the player
/// can afford.
fn resolve_buy(
    world: &World,
    ship_id: ShipId,
    quantity: Quantity,
    commodity: Commodity,
) -> Result<u32, AppError> {
    if let Quantity::Exactly(n) = quantity {
        return Ok(n);
    }
    let ship = ship(world, ship_id)?;
    let at = ship.docked_at().ok_or(AppError::NotDocked(ship.id))?;
    let stock = world.system(at).map_or(0, |s| s.market.stock_of(commodity));
    let fits = ship.cargo.free() / commodity.mass_per_unit();
    let price = commodity.base_price().amount().max(1);
    let affordable = u32::try_from(world.player().credits().amount() / price).unwrap_or(u32::MAX);
    Ok(stock.min(fits).min(affordable))
}
