use std::mem;

use super::Commodity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CargoStack {
    pub commodity: Commodity,
    pub quantity: u32,
}

// `thiserror::Error` writes the `Display` and `std::error::Error` impls from
// the `#[error(...)]` attributes. The format strings can name fields directly.
// Messages are lowercase with no trailing period, so they compose:
// "could not buy 50 Ore: not enough hold space: ..."
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CargoError {
    /// Loading needs `required` tonnes but only `available` are free.
    #[error("not enough hold space: need {required}t, {available}t free")]
    NotEnoughSpace { required: u32, available: u32 },
    /// Unloading `requested` units but only `available` are aboard.
    #[error("not enough cargo: asked for {requested}, {available} aboard")]
    NotEnoughCargo { requested: u32, available: u32 },
}

/// A ship's hold. Capacity is in tonnes, and each commodity has a mass per unit.
///
/// Invariants, protected by private fields:
/// - `used() <= capacity` at all times
/// - at most one stack per commodity, and no empty stacks
/// - stacks stay in the order commodities were first loaded
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoHold {
    capacity: u32,
    stacks: Vec<CargoStack>,
}

impl CargoHold {
    pub fn new(capacity: u32) -> CargoHold {
        CargoHold {
            capacity,
            stacks: Vec::new(),
        }
    }

    pub fn capacity(&self) -> u32 {
        self.capacity
    }

    /// Tonnes in use. Can't overflow: the invariant says it's <= capacity.
    pub fn used(&self) -> u32 {
        let mut total = 0;
        for s in &self.stacks {
            total += s.quantity * s.commodity.mass_per_unit();
        }
        total
    }

    pub fn free(&self) -> u32 {
        self.capacity - self.used()
    }

    pub fn is_empty(&self) -> bool {
        self.stacks.is_empty()
    }

    pub fn quantity_of(&self, commodity: Commodity) -> u32 {
        for s in &self.stacks {
            if s.commodity == commodity {
                return s.quantity;
            }
        }
        0
    }

    /// Read-only view of the stacks. Callers can look but can't break the
    /// invariants, because there's no `&mut` access from outside.
    pub fn stacks(&self) -> &[CargoStack] {
        &self.stacks
    }

    pub fn load(&mut self, commodity: Commodity, quantity: u32) -> Result<(), CargoError> {
        // saturating_mul: an absurd quantity becomes "needs u32::MAX tonnes",
        // which is rejected below, instead of wrapping to a small number.
        let required = quantity.saturating_mul(commodity.mass_per_unit());
        let available = self.free();
        if required > available {
            return Err(CargoError::NotEnoughSpace {
                required,
                available,
            });
        }
        if quantity == 0 {
            return Ok(());
        }
        // The `find` borrow lives only in the `Some` arm. In the `None` arm
        // nothing is borrowed, so `self.stacks.push` is allowed. (This is the
        // non-lexical-lifetimes analysis at work.)
        match self.stacks.iter_mut().find(|s| s.commodity == commodity) {
            Some(stack) => stack.quantity += quantity,
            None => self.stacks.push(CargoStack {
                commodity,
                quantity,
            }),
        }
        Ok(())
    }

    pub fn unload(&mut self, commodity: Commodity, quantity: u32) -> Result<(), CargoError> {
        let available = self.quantity_of(commodity);
        if quantity > available {
            return Err(CargoError::NotEnoughCargo {
                requested: quantity,
                available,
            });
        }
        if quantity == 0 {
            return Ok(());
        }
        // We know the stack exists (available >= quantity > 0).
        let idx = self
            .stacks
            .iter()
            .position(|s| s.commodity == commodity)
            .expect("stack exists because available > 0");
        self.stacks[idx].quantity -= quantity;
        if self.stacks[idx].quantity == 0 {
            self.stacks.remove(idx); // `remove` keeps order; `swap_remove` would not
        }
        Ok(())
    }

    /// Empty the hold, handing every stack to the caller.
    pub fn clear(&mut self) -> Vec<CargoStack> {
        mem::take(&mut self.stacks)
    }
}
