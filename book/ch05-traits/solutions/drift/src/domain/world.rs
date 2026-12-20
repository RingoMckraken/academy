use super::{
    CargoError, Commodity, Credits, DepartError, FixedPricing, Location, Player, PricingModel,
    Quote, Ship, ShipId, StarSystem, StockError, SystemId, WalletError,
};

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
/// Vecs plus linear search is fine for a handful of entities. Chapter 6
/// revisits this (maps keyed by id) when we have numbers to justify it.
///
/// `pricing` is a trait object: `World` doesn't know or care which strategy
/// it holds. The alternative, `World<P: PricingModel>`, would make the type
/// parameter spread to `App<P>` and every function that touches a world,
/// all to save a vtable call per trade. See the chapter README, section 6.
#[derive(Debug)]
pub struct World {
    systems: Vec<StarSystem>,
    ships: Vec<Ship>,
    player: Player,
    pricing: Box<dyn PricingModel>,
    tick: u64,
}

// `#[derive(Default)]` no longer works: `Box<dyn PricingModel>` has no
// default (which model would it pick?). So we say.
impl Default for World {
    fn default() -> World {
        World {
            systems: Vec::new(),
            ships: Vec::new(),
            player: Player::default(),
            pricing: Box::new(FixedPricing),
            tick: 0,
        }
    }
}

impl World {
    pub fn new() -> World {
        World::default()
    }

    // Takes ownership: the caller hands the system over to the world.
    pub fn add_system(&mut self, system: StarSystem) {
        self.systems.push(system);
    }

    pub fn add_ship(&mut self, ship: Ship) {
        self.ships.push(ship);
    }

    pub fn systems(&self) -> &[StarSystem] {
        &self.systems
    }

    pub fn ships(&self) -> &[Ship] {
        &self.ships
    }

    pub fn system(&self, id: SystemId) -> Option<&StarSystem> {
        self.systems.iter().find(|s| s.id == id)
    }

    pub fn system_mut(&mut self, id: SystemId) -> Option<&mut StarSystem> {
        self.systems.iter_mut().find(|s| s.id == id)
    }

    /// Case-insensitive, whitespace-trimmed name lookup.
    pub fn system_by_name(&self, name: &str) -> Option<&StarSystem> {
        let name = name.trim();
        self.systems
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(name))
    }

    pub fn ship(&self, id: ShipId) -> Option<&Ship> {
        self.ships.iter().find(|s| s.id == id)
    }

    pub fn ship_mut(&mut self, id: ShipId) -> Option<&mut Ship> {
        self.ships.iter_mut().find(|s| s.id == id)
    }

    /// A Vec of *borrows*: no ship is copied. The returned references keep
    /// `self` borrowed until the caller is done with them.
    pub fn ships_docked_at(&self, system: SystemId) -> Vec<&Ship> {
        let mut out = Vec::new();
        for ship in &self.ships {
            if ship.docked_at() == Some(system) {
                out.push(ship);
            }
        }
        out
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
        self.pricing = Box::new(pricing);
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

    pub fn current_tick(&self) -> u64 {
        self.tick
    }

    pub fn advance(&mut self) {
        for ship in &mut self.ships {
            ship.tick();
        }
        self.tick += 1;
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
            .trade_quote(ship_id, commodity)?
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
            .trade_quote(ship_id, commodity)?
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
    fn trade_quote(&self, ship_id: ShipId, commodity: Commodity) -> Result<Quote, TransferError> {
        let ship = self
            .ship(ship_id)
            .ok_or(TransferError::UnknownShip(ship_id))?;
        let at = ship.docked_at().ok_or(TransferError::NotDocked(ship_id))?;
        let system = self.system(at).ok_or(TransferError::UnknownSystem(at))?;
        Ok(self.pricing.quote(commodity, system))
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
        ships: &'a mut [Ship],
        systems: &'a mut [StarSystem],
        ship_id: ShipId,
    ) -> Result<(&'a mut Ship, &'a mut StarSystem), TransferError> {
        let ship = ships
            .iter_mut()
            .find(|s| s.id == ship_id)
            .ok_or(TransferError::UnknownShip(ship_id))?;
        let at = ship.docked_at().ok_or(TransferError::NotDocked(ship_id))?;
        let system = systems
            .iter_mut()
            .find(|s| s.id == at)
            .ok_or(TransferError::UnknownSystem(at))?;
        Ok((ship, system))
    }
}
