use super::{Coord, Market, SystemId};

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
