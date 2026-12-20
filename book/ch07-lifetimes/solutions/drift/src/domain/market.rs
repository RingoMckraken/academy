use super::Commodity;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not enough in stock: asked for {requested}, {available} available")]
pub struct StockError {
    pub requested: u32,
    pub available: u32,
}

/// A system's commodity stockpile. Prices come in Chapter 6.
///
/// Stored as a fixed array indexed by `Commodity::index()`. There are exactly
/// `COUNT` commodities, so there's no hashing and no allocation, and lookup
/// can't miss. Chapter 6 compares this with `HashMap`/`BTreeMap`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Market {
    stock: [u32; Commodity::COUNT],
}

impl Market {
    pub fn new() -> Market {
        Market::default()
    }

    pub fn stock_of(&self, commodity: Commodity) -> u32 {
        self.stock[commodity.index()]
    }

    pub fn add_stock(&mut self, commodity: Commodity, quantity: u32) {
        let slot = &mut self.stock[commodity.index()];
        *slot = slot.saturating_add(quantity);
    }

    pub fn remove_stock(&mut self, commodity: Commodity, quantity: u32) -> Result<(), StockError> {
        let slot = &mut self.stock[commodity.index()];
        if quantity > *slot {
            return Err(StockError {
                requested: quantity,
                available: *slot,
            });
        }
        *slot -= quantity;
        Ok(())
    }
}
