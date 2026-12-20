use super::{Commodity, Coord, Market, SystemId};

/// What a system's economy is built on. Chapter 6 uses this to drive what it
/// produces and consumes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Economy {
    Agricultural,
    Mining,
    Industrial,
    HighTech,
    Frontier,
}

impl Economy {
    pub const ALL: [Economy; 5] = [
        Economy::Agricultural,
        Economy::Mining,
        Economy::Industrial,
        Economy::HighTech,
        Economy::Frontier,
    ];

    /// A stable name, used in saved games. Never change one once released:
    /// old save files contain it.
    pub fn name(self) -> &'static str {
        match self {
            Economy::Agricultural => "Agricultural",
            Economy::Mining => "Mining",
            Economy::Industrial => "Industrial",
            Economy::HighTech => "HighTech",
            Economy::Frontier => "Frontier",
        }
    }

    /// The economy called `name`, ignoring case.
    pub fn from_name(name: &str) -> Option<Economy> {
        Economy::ALL
            .into_iter()
            .find(|e| e.name().eq_ignore_ascii_case(name))
    }

    /// What this economy adds to its market every tick, per commodity.
    ///
    /// `&'static [..]`: the tables are constants compiled into the binary,
    /// so handing out a reference to them costs nothing and never expires.
    pub fn produces(self) -> &'static [(Commodity, u32)] {
        use Commodity::*;
        match self {
            Economy::Agricultural => &[(Food, 6), (Water, 2)],
            Economy::Mining => &[(Ore, 8), (Fuel, 2)],
            Economy::Industrial => &[(Machinery, 3), (Fuel, 1)],
            Economy::HighTech => &[(Electronics, 2), (Medicine, 1), (Luxuries, 1)],
            Economy::Frontier => &[],
        }
    }

    /// What this economy removes from its market every tick (as much as is
    /// in stock).
    pub fn consumes(self) -> &'static [(Commodity, u32)] {
        use Commodity::*;
        match self {
            Economy::Agricultural => &[(Machinery, 1)],
            Economy::Mining => &[(Food, 2), (Machinery, 1)],
            Economy::Industrial => &[(Ore, 4), (Water, 2)],
            Economy::HighTech => &[(Ore, 1), (Machinery, 1)],
            Economy::Frontier => &[(Food, 3), (Water, 3), (Medicine, 1)],
        }
    }
}

/// No `Copy` here: `String` owns heap memory, so copying it can't be a
/// cheap bitwise copy. `Eq` and `Hash` are left out too, because nothing
/// needs them yet. Every derive is a public promise, so add them when a
/// caller needs them, not "just in case".
#[derive(Debug, Clone, PartialEq)]
pub struct StarSystem {
    pub id: SystemId,
    pub name: String,
    pub position: Coord,
    pub economy: Economy,
    pub market: Market,
}

impl StarSystem {
    /// `impl Into<String>`: pass a `&str` or a `String`. A `String` moves in
    /// without a copy.
    pub fn new(
        id: SystemId,
        name: impl Into<String>,
        position: Coord,
        economy: Economy,
    ) -> StarSystem {
        StarSystem {
            id,
            name: name.into(),
            position,
            economy,
            market: Market::new(),
        }
    }
}
