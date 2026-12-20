//! # Drill 3: interior mutability with `Cell` and `RefCell`
//!
//! `cargo test -p ch09-drills --test d03_refcell`
//!
//! Normally `&T` means "nobody changes this". Interior mutability lets a
//! type change its own insides through `&self`, for things that are
//! *logically* read-only: caches, counters, statistics.
//!
//! - `Cell<T>` (for `Copy` values): `get` and `set`, no references handed out.
//! - `RefCell<T>`: `borrow()` and `borrow_mut()` hand out references, and the
//!   borrow rules are checked **at runtime**. Break them and it **panics**.
//!
//! Neither is thread-safe (`!Sync`). The threaded versions are `Mutex`,
//! `RwLock` and the atomics, in Chapter 10.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// Prices are expensive to compute (pretend), so they're cached. `price`
/// takes `&self`: callers holding a shared reference can still use it, and
/// the cache is an implementation detail.
#[derive(Debug, Default)]
pub struct Pricer {
    cache: RefCell<HashMap<u32, u64>>,
    computed: Cell<u32>,
}

impl Pricer {
    pub fn new() -> Pricer {
        Pricer::default()
    }

    /// The price for `stock`: `10_000 / (stock + 1)`. Compute it only the
    /// first time each `stock` is asked for, counting each computation.
    ///
    /// Careful: don't hold a `borrow()` of the cache while calling
    /// `borrow_mut()`. That panics with "already borrowed".
    pub fn price(&self, stock: u32) -> u64 {
        todo!()
    }

    /// How many prices were actually computed (cache misses).
    pub fn computed(&self) -> u32 {
        todo!()
    }

    /// Forget everything cached. Still only `&self`.
    pub fn clear(&self) {
        todo!()
    }
}

/// Try to get a mutable borrow while `cell` might already be borrowed.
/// `Some(old value)` after setting it to `new`, or `None` if the cell is
/// currently borrowed. Uses `try_borrow_mut`, the non-panicking version.
pub fn try_replace(cell: &RefCell<String>, new: &str) -> Option<String> {
    todo!()
}
