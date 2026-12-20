use super::{
    CargoError, Commodity, DepartError, Location, Ship, ShipId, StarSystem, StockError, SystemId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferError {
    UnknownShip(ShipId),
    NotDocked(ShipId),
    UnknownSystem(SystemId),
    Cargo(CargoError),
    Stock(StockError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TravelError {
    UnknownShip(ShipId),
    UnknownSystem(SystemId),
    Depart(DepartError),
}

/// The whole game state. `World` *owns* every system and ship. Everyone
/// else borrows from it.
///
/// Vecs plus linear search is fine for a handful of entities. Chapter 6
/// revisits this (maps keyed by id) when we have numbers to justify it.
#[derive(Debug, Default)]
pub struct World {
    systems: Vec<StarSystem>,
    ships: Vec<Ship>,
    tick: u64,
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
            Location::InTransit { .. } => return Err(TravelError::Depart(DepartError::NotDocked)),
        };
        let origin = self
            .system(from)
            .ok_or(TravelError::UnknownSystem(from))?
            .position;

        let ticks = ((origin.distance_to(destination) / f64::from(speed)).ceil() as u32).max(1);
        self.ship_mut(ship_id)
            .expect("looked up above")
            .depart(to, ticks)
            .map_err(TravelError::Depart)?;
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
            return Err(TransferError::Stock(StockError {
                requested: quantity,
                available,
            }));
        }
        ship.cargo
            .load(commodity, quantity)
            .map_err(TransferError::Cargo)?;
        system
            .market
            .remove_stock(commodity, quantity)
            .map_err(TransferError::Stock)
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
        ship.cargo
            .unload(commodity, quantity)
            .map_err(TransferError::Cargo)?;
        system.market.add_stock(commodity, quantity);
        Ok(())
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
