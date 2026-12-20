use super::{CargoHold, ShipId, SystemId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShipClass {
    Shuttle,
    Freighter,
    Hauler,
}

impl ShipClass {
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

#[derive(Debug, Clone, PartialEq)]
pub struct Ship {
    pub id: ShipId,
    pub name: String,
    pub class: ShipClass,
    pub location: Location,
    pub cargo: CargoHold,
}

impl Ship {
    pub fn new(id: ShipId, name: &str, class: ShipClass, docked_at: SystemId) -> Ship {
        Ship {
            id,
            name: name.to_string(),
            class,
            location: Location::Docked(docked_at),
            cargo: CargoHold::new(class.cargo_capacity()),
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

    pub fn depart(&mut self, to: SystemId, ticks: u32) -> bool {
        match self.location {
            Location::Docked(from) if from != to && ticks > 0 => {
                self.location = Location::InTransit {
                    from,
                    to,
                    ticks_remaining: ticks,
                };
                true
            }
            _ => false,
        }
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
