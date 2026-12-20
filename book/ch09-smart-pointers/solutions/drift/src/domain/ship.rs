use std::collections::VecDeque;

use super::{CargoHold, ShipId, SystemId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShipClass {
    Shuttle,
    Freighter,
    Hauler,
}

impl ShipClass {
    pub const ALL: [ShipClass; 3] = [ShipClass::Shuttle, ShipClass::Freighter, ShipClass::Hauler];

    /// A stable name, used in saved games.
    pub fn name(self) -> &'static str {
        match self {
            ShipClass::Shuttle => "Shuttle",
            ShipClass::Freighter => "Freighter",
            ShipClass::Hauler => "Hauler",
        }
    }

    /// The class called `name`, ignoring case.
    pub fn from_name(name: &str) -> Option<ShipClass> {
        ShipClass::ALL
            .into_iter()
            .find(|c| c.name().eq_ignore_ascii_case(name))
    }

    /// Hold size in tonnes.
    pub fn cargo_capacity(self) -> u32 {
        match self {
            ShipClass::Shuttle => 10,
            ShipClass::Freighter => 40,
            ShipClass::Hauler => 100,
        }
    }

    /// Map units covered per tick.
    pub fn speed(self) -> u32 {
        match self {
            ShipClass::Shuttle => 3,
            ShipClass::Freighter => 2,
            ShipClass::Hauler => 1,
        }
    }
}

/// Where a ship is. A ship can't be both docked and in transit, and a docked
/// ship has no "destination", so the type makes those states impossible to
/// write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Location {
    Docked(SystemId),
    InTransit {
        from: SystemId,
        to: SystemId,
        ticks_remaining: u32,
    },
}

/// Why a ship can't depart. Chapter 1's `depart` returned `false` for all
/// three: now the caller can tell them apart (and the compiler makes them
/// handle the `Result`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DepartError {
    #[error("ship is not docked")]
    NotDocked,
    #[error("ship is already there")]
    AlreadyThere,
    #[error("a trip must take at least one tick")]
    ZeroTicks,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ship {
    pub id: ShipId,
    pub name: String,
    pub class: ShipClass,
    pub location: Location,
    pub cargo: CargoHold,
    /// Stops still to come after the current destination, in order. Empty
    /// for a direct trip. `World::advance` starts the next hop on arrival.
    pub route: VecDeque<SystemId>,
}

impl Ship {
    pub fn new(id: ShipId, name: impl Into<String>, class: ShipClass, docked_at: SystemId) -> Ship {
        Ship {
            id,
            name: name.into(),
            class,
            location: Location::Docked(docked_at),
            cargo: CargoHold::new(class.cargo_capacity()),
            route: VecDeque::new(),
        }
    }

    pub fn docked_at(&self) -> Option<SystemId> {
        match self.location {
            Location::Docked(system) => Some(system),
            Location::InTransit { .. } => None,
        }
    }

    pub fn is_docked(&self) -> bool {
        self.docked_at().is_some()
    }

    /// Checks run in a fixed order (not docked, then same system, then zero
    /// ticks), so callers and tests get a predictable error.
    pub fn depart(&mut self, to: SystemId, ticks: u32) -> Result<(), DepartError> {
        // let-else: bind `from` or leave early. The happy path stays unindented.
        let Location::Docked(from) = self.location else {
            return Err(DepartError::NotDocked);
        };
        if from == to {
            return Err(DepartError::AlreadyThere);
        }
        if ticks == 0 {
            return Err(DepartError::ZeroTicks);
        }
        self.location = Location::InTransit {
            from,
            to,
            ticks_remaining: ticks,
        };
        Ok(())
    }

    pub fn tick(&mut self) {
        if let Location::InTransit {
            from,
            to,
            ticks_remaining,
        } = self.location
        {
            self.location = if ticks_remaining <= 1 {
                Location::Docked(to)
            } else {
                Location::InTransit {
                    from,
                    to,
                    ticks_remaining: ticks_remaining - 1,
                }
            };
        }
    }
}
