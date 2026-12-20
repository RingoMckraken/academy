use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct Pricer {
    cache: RefCell<HashMap<u32, u64>>,
    computed: Cell<u32>,
}

impl Pricer {
    pub fn new() -> Pricer {
        Pricer::default()
    }

    // The `if let` borrow ends at the end of its condition expression
    // because `copied()` produces an owned value. Only then is the cache
    // borrowed mutably. (`entry().or_insert_with` under one `borrow_mut`
    // would also work.)
    pub fn price(&self, stock: u32) -> u64 {
        if let Some(price) = self.cache.borrow().get(&stock).copied() {
            return price;
        }
        let price = 10_000 / (u64::from(stock) + 1);
        self.computed.set(self.computed.get() + 1);
        self.cache.borrow_mut().insert(stock, price);
        price
    }

    pub fn computed(&self) -> u32 {
        self.computed.get()
    }

    pub fn clear(&self) {
        self.cache.borrow_mut().clear();
    }
}

// `try_borrow_mut` returns `Err(BorrowMutError)` instead of panicking.
// `mem::replace` swaps the new value in and hands back the old one.
pub fn try_replace(cell: &RefCell<String>, new: &str) -> Option<String> {
    let mut value = cell.try_borrow_mut().ok()?;
    Some(std::mem::replace(&mut *value, new.to_string()))
}
