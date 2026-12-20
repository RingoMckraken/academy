use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

use super::{
    CargoError, Commodity, Credits, DepartError, FixedPricing, Inserted, Location, Player,
    PricingModel, Quote, Ship, ShipId, Side, StarSystem, StockError, SystemId, Table, WalletError,
};
use crate::ring_buffer::RingBuffer;
use crate::routing::{IndexGraph, Route};

/// How many ticks of price history each market keeps.
pub const PRICE_HISTORY_LEN: usize = 32;

/// Recent buy prices for one commodity at one market, oldest first.
pub type PriceHistory = RingBuffer<Credits, PRICE_HISTORY_LEN>;

/// A profitable trade: buy here, sell at `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradeIdea {
    pub commodity: Commodity,
    pub to: SystemId,
    /// What one unit costs here.
    pub buy: Credits,
    /// What one unit sells for at `to`.
    pub sell: Credits,
    /// `sell - buy`, always positive.
    pub profit_per_unit: Credits,
}

// `#[from]` generates `impl From<CargoError> for TransferError`, so `?` on a
// `Result<_, CargoError>` converts automatically inside a function returning
// `Result<_, TransferError>`.
//
// `#[error(transparent)]` forwards both `Display` and `source()` to the inner
// error. Use it when the wrapper adds no information of its own. Here the
// variant only says "this came from the hold", and the inner message already
// makes that clear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TransferError {
    #[error("no ship {0}")]
    UnknownShip(ShipId),
    #[error("{0} is not docked")]
    NotDocked(ShipId),
    #[error("no system {0}")]
    UnknownSystem(SystemId),
    #[error(transparent)]
    Cargo(#[from] CargoError),
    #[error(transparent)]
    Stock(#[from] StockError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TravelError {
    #[error("no ship {0}")]
    UnknownShip(ShipId),
    #[error("no system {0}")]
    UnknownSystem(SystemId),
    #[error(transparent)]
    Depart(#[from] DepartError),
    #[error("no lanes lead from {from} to {to}")]
    NoRoute { from: SystemId, to: SystemId },
}

/// A trip that has started: the planned route and how long it will take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journey {
    pub route: Route,
    /// Total travel time over every hop, in ticks.
    pub ticks: u32,
}

/// Why a buy or sell failed. Callers can match on the two halves of a trade:
/// the goods (`Transfer`) and the money (`Wallet`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TradeError {
    #[error(transparent)]
    Transfer(#[from] TransferError),
    #[error(transparent)]
    Wallet(#[from] WalletError),
    /// Price times quantity doesn't fit in a `u64`.
    #[error("that trade is too large to price")]
    PriceOverflow,
}

/// The whole game state. `World` *owns* every system and ship. Everyone
/// else borrows from it.
///
/// Systems and ships live in `BTreeMap`s keyed by id. Lookup by id is the
/// operation everything else is built on, and a map makes it O(log n)
/// instead of a linear scan. It also makes duplicate ids impossible, and
/// iteration comes out in id order, which keeps the UI and tests
/// deterministic. (A `HashMap` would be O(1) on average, but iterates in a
/// random order.) The chapter README weighs this against the Vec it replaces.
///
/// `pricing` is a trait object, chosen in Chapter 5.
///
/// `Clone` since Chapter 10: the simulation publishes a copy of the world
/// after every tick, for the UI to draw while the next tick runs.
#[derive(Debug, Clone)]
pub struct World {
    /// Since Chapter 13, dense tables sorted by id instead of `BTreeMap`s:
    /// see `Table`. Iteration is still in id order.
    systems: Table<SystemId, StarSystem>,
    ships: Table<ShipId, Ship>,
    player: Player,
    /// An `Arc`, not a `Box`, since Chapter 10. A `Box<dyn Trait>` can't be
    /// cloned (the compiler doesn't know the concrete type to copy), but an
    /// `Arc` can: cloning it shares the same model. Models are read-only
    /// (`quote` takes `&self`), so sharing one between world copies is safe.
    pricing: Arc<dyn PricingModel>,
    /// One row per system, **parallel to `systems`**: row `i` here is the
    /// history of the system in row `i` there, one ring per commodity in
    /// `Commodity::ALL` order.
    ///
    /// Until Chapter 13 this was a `HashMap<(SystemId, Commodity), _>`,
    /// and recording prices hashed a key 1,600 times a tick for 200
    /// systems. A column indexed by row and `Commodity::index()` is just
    /// arithmetic. It's kept out of `StarSystem` because only the price
    /// pass needs it: the market pass doesn't have to load it.
    price_history: Vec<[PriceHistory; Commodity::COUNT]>,
    /// Two-way jump lanes, each stored once as `(lower id, higher id)`.
    lanes: BTreeSet<(SystemId, SystemId)>,
    /// The lane graph, built the first time a route is asked for and
    /// thrown away whenever systems or lanes change.
    ///
    /// A cache behind `&self` needs interior mutability. `OnceLock` rather
    /// than `OnceCell` or `RefCell`, because those aren't `Sync`, and
    /// `World` must be (Chapter 8).
    lane_graph: OnceLock<IndexGraph>,
    tick: u64,
}

// `#[derive(Default)]` doesn't work: `Arc<dyn PricingModel>` has no
// default (which model would it pick?). So we say.
impl Default for World {
    fn default() -> World {
        World {
            systems: Table::default(),
            ships: Table::default(),
            player: Player::default(),
            pricing: Arc::new(FixedPricing),
            price_history: Vec::new(),
            lanes: BTreeSet::new(),
            lane_graph: OnceLock::new(),
            tick: 0,
        }
    }
}

impl World {
    pub fn new() -> World {
        World::default()
    }

    /// Takes ownership: the caller hands the system over to the world. A
    /// system with the same id *replaces* the old one.
    pub fn add_system(&mut self, system: StarSystem) {
        self.lane_graph = OnceLock::new();
        // Keep the history column in step with the systems table. A
        // replaced system keeps its history, as it did in the map.
        if let Inserted::New(row) = self.systems.insert(system.id, system) {
            self.price_history
                .insert(row, std::array::from_fn(|_| PriceHistory::new()));
        }
    }

    pub fn add_ship(&mut self, ship: Ship) {
        self.ships.insert(ship.id, ship);
    }

    /// Every system, in id order. Returning `impl Iterator` instead of
    /// `&BTreeMap` hides the storage: callers can loop, count and collect,
    /// but they can't depend on it being a map. When the storage changed
    /// from a Vec to a map, code that only looped over `systems()` or
    /// called `.len()` didn't change at all.
    pub fn systems(&self) -> impl ExactSizeIterator<Item = &StarSystem> {
        self.systems.rows().iter()
    }

    pub fn ships(&self) -> impl ExactSizeIterator<Item = &Ship> {
        self.ships.rows().iter()
    }

    pub fn system(&self, id: SystemId) -> Option<&StarSystem> {
        self.systems.get(id)
    }

    pub fn system_mut(&mut self, id: SystemId) -> Option<&mut StarSystem> {
        // The caller could move the system, changing lane lengths.
        self.lane_graph = OnceLock::new();
        self.systems.get_mut(id)
    }

    /// Case-insensitive, whitespace-trimmed name lookup. Still a linear
    /// search: the map is keyed by id, not name. (A second index,
    /// `HashMap<String, SystemId>`, would fix that if it ever mattered.)
    pub fn system_by_name(&self, name: &str) -> Option<&StarSystem> {
        let name = name.trim();
        self.systems().find(|s| s.name.eq_ignore_ascii_case(name))
    }

    /// Mutable access to every system, e.g. to adjust starting stock.
    pub fn systems_mut(&mut self) -> impl ExactSizeIterator<Item = &mut StarSystem> {
        self.lane_graph = OnceLock::new();
        self.systems.rows_mut().iter_mut()
    }

    /// Connect two systems with a two-way lane. Returns `false`, and
    /// changes nothing, if either system is unknown, they're the same
    /// system, or the lane already exists.
    pub fn add_lane(&mut self, a: SystemId, b: SystemId) -> bool {
        if a == b || !self.systems.contains(a) || !self.systems.contains(b) {
            return false;
        }
        self.lane_graph = OnceLock::new();
        self.lanes.insert((a.min(b), a.max(b)))
    }

    /// The shortest route along lanes from `from` to `to`, by total lane
    /// length. `None` for unknown systems or when nothing connects them.
    pub fn route(&self, from: SystemId, to: SystemId) -> Option<Route> {
        self.lane_graph
            .get_or_init(|| IndexGraph::from_world(self))
            .route(from, to)
    }

    /// Every lane once, as `(lower id, higher id)`, in order.
    pub fn lanes(&self) -> impl ExactSizeIterator<Item = (SystemId, SystemId)> {
        self.lanes.iter().copied()
    }

    pub fn has_lane(&self, a: SystemId, b: SystemId) -> bool {
        self.lanes.contains(&(a.min(b), a.max(b)))
    }

    pub fn ship(&self, id: ShipId) -> Option<&Ship> {
        self.ships.get(id)
    }

    pub fn ship_mut(&mut self, id: ShipId) -> Option<&mut Ship> {
        self.ships.get_mut(id)
    }

    /// Where a ship is on the map, in galaxy coordinates. Docked ships are
    /// at their system. A ship in transit is partway along its hop: the
    /// fraction of the hop's ticks already flown.
    ///
    /// This lives here, not in the UI, because "how long is this hop" is
    /// a rule of the simulation (`hop_ticks`). If the map worked it out
    /// itself, the two could quietly disagree.
    pub fn position_of(&self, ship: ShipId) -> Option<(f64, f64)> {
        let ship = self.ships.get(ship)?;
        match ship.location {
            Location::Docked(at) => {
                let p = self.systems.get(at)?.position;
                Some((f64::from(p.x), f64::from(p.y)))
            }
            Location::InTransit {
                from,
                to,
                ticks_remaining,
            } => {
                let (a, b) = (
                    self.systems.get(from)?.position,
                    self.systems.get(to)?.position,
                );
                let total = hop_ticks(&self.systems, from, to, ship.class.speed())?;
                let done = 1.0 - f64::from(ticks_remaining.min(total)) / f64::from(total);
                let lerp = |a: i32, b: i32| f64::from(a) + (f64::from(b) - f64::from(a)) * done;
                Some((lerp(a.x, b.x), lerp(a.y, b.y)))
            }
        }
    }

    /// A Vec of *borrows*: no ship is copied. The returned references keep
    /// `self` borrowed until the caller is done with them.
    pub fn ships_docked_at(&self, system: SystemId) -> Vec<&Ship> {
        self.ships()
            .filter(|ship| ship.docked_at() == Some(system))
            .collect()
    }

    pub fn player(&self) -> &Player {
        &self.player
    }

    pub fn player_mut(&mut self) -> &mut Player {
        &mut self.player
    }

    /// Replace the pricing model. `impl PricingModel + 'static`: any model
    /// type, as long as it doesn't borrow anything short-lived, because the
    /// world will keep it for as long as the world lives.
    pub fn set_pricing(&mut self, pricing: impl PricingModel + 'static) {
        self.pricing = Arc::new(pricing);
    }

    /// The current model, as a borrowed trait object.
    pub fn pricing(&self) -> &dyn PricingModel {
        self.pricing.as_ref()
    }

    /// Prices for `commodity` at `system`, or `None` for an unknown system.
    pub fn quote(&self, system: SystemId, commodity: Commodity) -> Option<Quote> {
        let system = self.system(system)?;
        Some(self.pricing.quote(commodity, system))
    }

    /// Everything that makes this world *this* world, as stable text: one
    /// line per fact, in a fixed order.
    ///
    /// Two worlds with the same dump are the same game. That makes the
    /// dump the tool for comparing worlds in tests (save/load, replay,
    /// refactoring) without `World: PartialEq`, which a trait object and a
    /// cache would make awkward. Diffs of dumps are readable, too.
    ///
    /// **Stable** is the hard part. Until Chapter 13 `price_history` was a
    /// `HashMap`, whose iteration order is randomized *per map*, so its
    /// keys were sorted first: by system, then commodity *name*. The
    /// storage changed, but the format didn't: the Chapter 12 golden
    /// master holds it to exactly this output. Histories are still listed
    /// by commodity name, and empty ones are still left out.
    pub fn dump(&self) -> String {
        use std::fmt::Write;
        // `write!` into a `String` can't fail, so the `Result`s are ignored.
        let mut out = String::new();
        let name = |id: SystemId| self.systems.get(id).map_or("?", |s| s.name.as_str());
        let _ = writeln!(out, "tick {}", self.tick);
        let _ = writeln!(
            out,
            "player {} {}",
            self.player.name(),
            self.player.credits()
        );
        let _ = writeln!(out, "pricing {}", self.pricing.name());
        for system in self.systems() {
            let _ = write!(
                out,
                "system {} {} {} {} stock",
                system.id.0,
                system.name,
                system.position,
                system.economy.name()
            );
            for commodity in Commodity::ALL {
                let n = system.market.stock_of(commodity);
                if n > 0 {
                    let _ = write!(out, " {commodity}={n}");
                }
            }
            out.push('\n');
        }
        for (a, b) in &self.lanes {
            let _ = writeln!(out, "lane {} {}", name(*a), name(*b));
        }
        for ship in self.ships() {
            let place = match ship.location {
                Location::Docked(at) => format!("docked {}", name(at)),
                Location::InTransit {
                    from,
                    to,
                    ticks_remaining,
                } => format!("flying {} -> {} {ticks_remaining}t", name(from), name(to)),
            };
            let route: Vec<&str> = ship.route.iter().map(|id| name(*id)).collect();
            let _ = write!(
                out,
                "ship {} {} {} {place} route [{}] cargo",
                ship.id.0,
                ship.name,
                ship.class.name(),
                route.join(", ")
            );
            for stack in ship.cargo.stacks() {
                let _ = write!(out, " {}={}", stack.commodity, stack.quantity);
            }
            out.push('\n');
        }
        let mut by_name = Commodity::ALL;
        by_name.sort_by_key(|c| c.name());
        for (system, histories) in self.systems().zip(&self.price_history) {
            for commodity in by_name {
                let history = &histories[commodity.index()];
                if history.is_empty() {
                    continue;
                }
                let prices: Vec<String> = history.iter().map(|p| p.amount().to_string()).collect();
                let _ = writeln!(
                    out,
                    "history {} {} {}",
                    system.name,
                    commodity,
                    prices.join(" ")
                );
            }
        }
        out
    }

    pub fn current_tick(&self) -> u64 {
        self.tick
    }

    /// Set the clock, e.g. when restoring a saved game.
    pub fn set_tick(&mut self, tick: u64) {
        self.tick = tick;
    }

    /// One tick of game time: ships move (and a ship that reached a stop on
    /// a multi-hop route sets off on the next hop), every economy produces
    /// and then consumes, and every market's prices are recorded.
    pub fn advance(&mut self) {
        for ship in self.ships.rows_mut() {
            ship.tick();
            // `self.systems` is a different field from `self.ships`, so
            // reading it here doesn't conflict with `ship`'s borrow.
            if let Some(at) = ship.docked_at()
                && let Some(next) = ship.route.pop_front()
            {
                let ticks = hop_ticks(&self.systems, at, next, ship.class.speed());
                if ticks.and_then(|t| ship.depart(next, t).ok()).is_none() {
                    ship.route.clear(); // the route is no longer valid
                }
            }
        }
        for system in self.systems.rows_mut() {
            let market = &mut system.market;
            for &(commodity, amount) in system.economy.produces() {
                market.add_stock(commodity, amount);
            }
            for &(commodity, amount) in system.economy.consumes() {
                // Consume what's there, up to the rate. `min` makes the
                // removal infallible, so `expect` documents why.
                let taken = amount.min(market.stock_of(commodity));
                market
                    .remove_stock(commodity, taken)
                    .expect("never more than the stock");
            }
        }
        self.record_prices();
        self.tick += 1;
    }

    /// Push the current buy price of everything, everywhere, into history.
    ///
    /// Two fields are used at once here: `self.systems` and `self.pricing`
    /// are read while `self.price_history` is written. That's fine because
    /// they're disjoint fields (Chapter 2). A `self.quote(..)` call inside
    /// the loop would borrow all of `self` and conflict with the `entry`.
    fn record_prices(&mut self) {
        // Rows line up, so a zip pairs each system with its histories:
        // no lookups at all.
        for (system, histories) in self.systems.rows().iter().zip(&mut self.price_history) {
            for commodity in Commodity::ALL {
                let price = self.pricing.quote(commodity, system).buy;
                histories[commodity.index()].push(price);
            }
        }
    }

    /// Append one price to a history, e.g. when restoring a saved game.
    /// Ignored for unknown systems, so history can't exist without its system.
    pub fn record_price(&mut self, system: SystemId, commodity: Commodity, price: Credits) {
        if let Some(row) = self.systems.row_of(system) {
            self.price_history[row][commodity.index()].push(price);
        }
    }

    /// Recorded buy prices for `commodity` at `system`, oldest first.
    /// `None` until the first `advance`, or for an unknown system.
    pub fn price_history(&self, system: SystemId, commodity: Commodity) -> Option<&PriceHistory> {
        // An empty history reads as `None`, as it did when the map had no
        // entry yet.
        let row = self.systems.row_of(system)?;
        Some(&self.price_history[row][commodity.index()]).filter(|h| !h.is_empty())
    }

    /// Profitable trades from `from`: everything in stock there that sells
    /// for more somewhere else. Best profit first. Ties go to commodity
    /// order, then destination id. Empty for an unknown system.
    pub fn trade_ideas(&self, from: SystemId) -> Vec<TradeIdea> {
        let Some(here) = self.system(from) else {
            return Vec::new();
        };
        let mut ideas: Vec<TradeIdea> = Commodity::ALL
            .into_iter()
            .filter(|&c| here.market.stock_of(c) > 0)
            // For each commodity, every *other* system: a nested loop, flattened.
            .flat_map(|commodity| {
                let buy = self.pricing.quote(commodity, here).buy;
                self.systems()
                    .filter(move |there| there.id != from)
                    .filter_map(move |there| {
                        let sell = self.pricing.quote(commodity, there).sell;
                        // checked_sub is None when sell <= buy: no profit, no idea.
                        let profit = sell.checked_sub(buy).filter(|p| *p > Credits::ZERO)?;
                        Some(TradeIdea {
                            commodity,
                            to: there.id,
                            buy,
                            sell,
                            profit_per_unit: profit,
                        })
                    })
            })
            .collect();
        // sort_by_key with a tuple: profit descending (Reverse), then the
        // tie-breakers ascending. The sort is stable, so equal keys keep their order.
        ideas.sort_by_key(|idea| {
            (
                std::cmp::Reverse(idea.profit_per_unit),
                idea.commodity,
                idea.to,
            )
        });
        ideas
    }

    /// Send a docked ship to `to`. In a galaxy with lanes, it follows the
    /// shortest route, one hop at a time (`advance` starts each hop). In
    /// open space (a world without any lanes, like most hand-built test
    /// worlds) it flies direct, exactly as `send_ship` does.
    pub fn travel(&mut self, ship_id: ShipId, to: SystemId) -> Result<Journey, TravelError> {
        let ship = self
            .ship(ship_id)
            .ok_or(TravelError::UnknownShip(ship_id))?;
        let speed = ship.class.speed();
        let from = ship
            .docked_at()
            .ok_or(TravelError::Depart(DepartError::NotDocked))?;
        self.system(to).ok_or(TravelError::UnknownSystem(to))?;
        if from == to {
            return Err(DepartError::AlreadyThere.into());
        }

        if self.lanes.is_empty() {
            let ticks = self.send_ship(ship_id, to)?;
            // Both were looked up above, so neither can be missing.
            let position = |id| self.systems.get(id).expect("checked above").position;
            let (a, b) = (position(from), position(to));
            let route = Route {
                systems: vec![from, to],
                distance: crate::routing::lane_length(a, b),
            };
            return Ok(Journey { route, ticks });
        }

        let route = self
            .route(from, to)
            .ok_or(TravelError::NoRoute { from, to })?;
        let ticks = route
            .systems
            .windows(2)
            .map(|hop| hop_ticks(&self.systems, hop[0], hop[1], speed).unwrap_or(0))
            .sum();
        let first_hop = route.systems[1];
        self.send_ship(ship_id, first_hop)?;
        let ship = self.ship_mut(ship_id).expect("looked up above");
        ship.route = route.systems[2..].iter().copied().collect();
        Ok(Journey { route, ticks })
    }

    /// Send a docked ship to another system. The trip takes
    /// `ceil(distance / speed)` ticks (at least 1). Returns the tick count.
    ///
    /// Check order: the ship exists, the destination exists, the ship's current
    /// system exists, and then `Ship::depart`'s own rules apply.
    pub fn send_ship(&mut self, ship_id: ShipId, to: SystemId) -> Result<u32, TravelError> {
        // Immutable lookups first. They end before the mutable borrow below.
        let ship = self
            .ship(ship_id)
            .ok_or(TravelError::UnknownShip(ship_id))?;
        let speed = ship.class.speed();
        let location = ship.location;
        let destination = self
            .system(to)
            .ok_or(TravelError::UnknownSystem(to))?
            .position;

        let from = match location {
            Location::Docked(at) => at,
            Location::InTransit { .. } => return Err(DepartError::NotDocked.into()),
        };
        let origin = self
            .system(from)
            .ok_or(TravelError::UnknownSystem(from))?
            .position;

        let ticks = ((origin.distance_to(destination) / f64::from(speed)).ceil() as u32).max(1);
        self.ship_mut(ship_id)
            .expect("looked up above")
            .depart(to, ticks)?; // DepartError -> TravelError via From
        Ok(ticks)
    }

    /// Move goods from the market of the system the ship is docked at into
    /// its hold. All or nothing: on error, neither side has changed.
    pub fn load_from_market(
        &mut self,
        ship_id: ShipId,
        commodity: Commodity,
        quantity: u32,
    ) -> Result<(), TransferError> {
        // THE lesson of this milestone: we need `&mut Ship` and
        // `&mut StarSystem` at the same time. `self.ship_mut(..)` followed by
        // `self.system_mut(..)` is E0499, because each method borrows all of
        // `self`. Reaching into the two *fields* directly gives two disjoint
        // borrows, which the compiler accepts.
        let (ship, system) = Self::docked_pair(&mut self.ships, &mut self.systems, ship_id)?;

        // Validate everything that can fail *before* mutating anything.
        // Order: stock check (can't fail later), then the hold (validates and
        // mutates in one call: if it fails, nothing changed), then the market
        // (can no longer fail).
        let available = system.market.stock_of(commodity);
        if quantity > available {
            return Err(StockError {
                requested: quantity,
                available,
            }
            .into());
        }
        // `?` converts CargoError and StockError into TransferError via the
        // `#[from]` impls. Compare with Chapter 2's `.map_err(TransferError::Cargo)`.
        ship.cargo.load(commodity, quantity)?;
        system.market.remove_stock(commodity, quantity)?;
        Ok(())
    }

    /// The reverse: hold -> market. Markets have no capacity limit, so only
    /// the hold can refuse.
    pub fn unload_to_market(
        &mut self,
        ship_id: ShipId,
        commodity: Commodity,
        quantity: u32,
    ) -> Result<(), TransferError> {
        let (ship, system) = Self::docked_pair(&mut self.ships, &mut self.systems, ship_id)?;
        ship.cargo.unload(commodity, quantity)?;
        system.market.add_stock(commodity, quantity);
        Ok(())
    }

    /// Buy goods at the current quote: the market's stock goes into the
    /// ship's hold, and the player pays. Returns the total cost.
    ///
    /// All or nothing. Every check that can fail runs before anything changes:
    /// the ship and its market, the price, the funds, then the transfer (which
    /// is itself all or nothing), and finally the payment, which can no longer fail.
    pub fn buy(
        &mut self,
        ship_id: ShipId,
        commodity: Commodity,
        quantity: u32,
    ) -> Result<Credits, TradeError> {
        let cost = self
            .trade_quote(ship_id, commodity, Side::Buy, quantity)?
            .buy
            .checked_mul(quantity)
            .ok_or(TradeError::PriceOverflow)?;
        self.player.check_can_spend(cost)?;
        self.load_from_market(ship_id, commodity, quantity)?;
        self.player
            .spend(cost)
            .expect("funds were checked before the transfer");
        Ok(cost)
    }

    /// Sell goods at the current quote: hold -> market, and the player is
    /// paid. Returns the revenue. All or nothing, like `buy`.
    pub fn sell(
        &mut self,
        ship_id: ShipId,
        commodity: Commodity,
        quantity: u32,
    ) -> Result<Credits, TradeError> {
        let revenue = self
            .trade_quote(ship_id, commodity, Side::Sell, quantity)?
            .sell
            .checked_mul(quantity)
            .ok_or(TradeError::PriceOverflow)?;
        self.player.check_can_earn(revenue)?;
        self.unload_to_market(ship_id, commodity, quantity)?;
        self.player
            .earn(revenue)
            .expect("balance was checked before the transfer");
        Ok(revenue)
    }

    /// The quote at the market where `ship_id` is docked. Read-only, so it
    /// runs before any mutation.
    /// The unit price for trading `quantity` of `commodity`, quoted at the
    /// stock level the trade **leaves behind**.
    ///
    /// Chapter 12's `there_is_no_free_money` property found why. Quoting
    /// at the stock *before* the trade let a player buy a lot cheaply,
    /// which made the commodity scarce and raised its price, then sell it
    /// straight back for more than they paid. Pricing at the far end of
    /// the trade closes that loop: a buy pays the (higher) price of the
    /// scarcer market it creates, and selling back pays the (lower) price
    /// of the fuller market *that* creates. Prices never rise with stock,
    /// so the round trip can't make money.
    fn trade_quote(
        &self,
        ship_id: ShipId,
        commodity: Commodity,
        side: Side,
        quantity: u32,
    ) -> Result<Quote, TransferError> {
        let ship = self
            .ship(ship_id)
            .ok_or(TransferError::UnknownShip(ship_id))?;
        let at = ship.docked_at().ok_or(TransferError::NotDocked(ship_id))?;
        let system = self.system(at).ok_or(TransferError::UnknownSystem(at))?;
        // A copy of the system with the trade applied to its stock. Cheap:
        // a name and an array of counts.
        let mut after = system.clone();
        match side {
            Side::Buy => {
                // Buying more than the stock fails later, with a clear
                // error. Quote as if the market were emptied.
                let taken = quantity.min(after.market.stock_of(commodity));
                after
                    .market
                    .remove_stock(commodity, taken)
                    .expect("never more than the stock");
            }
            Side::Sell => after.market.add_stock(commodity, quantity),
        }
        Ok(self.pricing.quote(commodity, &after))
    }

    /// Find a ship and the system it's docked at, mutably, at the same time.
    ///
    /// An associated function (no `self`) that takes the two fields
    /// separately, so the borrows are disjoint by construction. This is one
    /// of the standard ways around "methods borrow all of self".
    ///
    /// The lifetime `'a` says both returned references borrow from the
    /// inputs. Lifetimes are Chapter 7: here the compiler needs it spelled
    /// out because there are two reference inputs.
    fn docked_pair<'a>(
        ships: &'a mut Table<ShipId, Ship>,
        systems: &'a mut Table<SystemId, StarSystem>,
        ship_id: ShipId,
    ) -> Result<(&'a mut Ship, &'a mut StarSystem), TransferError> {
        let ship = ships
            .get_mut(ship_id)
            .ok_or(TransferError::UnknownShip(ship_id))?;
        let at = ship.docked_at().ok_or(TransferError::NotDocked(ship_id))?;
        let system = systems
            .get_mut(at)
            .ok_or(TransferError::UnknownSystem(at))?;
        Ok((ship, system))
    }
}

/// Ticks for one hop: `ceil(distance / speed)`, at least 1. `None` if
/// either system is unknown. A free function over the `systems` map (not
/// a `&self` method) so `advance` can call it while ships are borrowed.
fn hop_ticks(
    systems: &Table<SystemId, StarSystem>,
    from: SystemId,
    to: SystemId,
    speed: u32,
) -> Option<u32> {
    let (a, b) = (systems.get(from)?.position, systems.get(to)?.position);
    Some(((a.distance_to(b) / f64::from(speed)).ceil() as u32).max(1))
}
