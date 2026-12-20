use super::{Commodity, Credits, ShipId, SystemId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Buy,
    Sell,
}

impl Side {
    pub fn name(self) -> &'static str {
        match self {
            Side::Buy => "buy",
            Side::Sell => "sell",
        }
    }

    pub fn from_name(name: &str) -> Option<Side> {
        match name {
            "buy" => Some(Side::Buy),
            "sell" => Some(Side::Sell),
            _ => None,
        }
    }
}

/// One completed trade, as written to the ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradeRecord {
    /// The game tick it happened on.
    pub tick: u64,
    pub ship: ShipId,
    pub system: SystemId,
    pub commodity: Commodity,
    pub side: Side,
    pub quantity: u32,
    pub unit_price: Credits,
}

impl TradeRecord {
    /// `unit_price × quantity`. Can't overflow: the trade already happened
    /// with this total.
    pub fn total(&self) -> Credits {
        self.unit_price
            .checked_mul(self.quantity)
            .expect("a completed trade's total fits")
    }
}
