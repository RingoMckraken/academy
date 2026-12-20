//! # Drill 2: shared state with `Arc`, `Mutex`, `RwLock` and atomics
//!
//! `cargo test -p ch10-drills --test d02_shared_state`
//!
//! `Arc<T>` is the thread-safe `Rc` (Chapter 9): shared ownership, with
//! an atomic counter. It still only gives `&T`, so mutation needs a lock
//! or an atomic inside:
//!
//! - `Mutex<T>`: one at a time. `lock()` returns a guard; the lock is
//!   released when the guard is dropped. Unlike Java's `synchronized`, the
//!   data is *inside* the mutex: you can't touch it without locking.
//! - `RwLock<T>`: many readers or one writer.
//! - `AtomicU64` and friends: lock-free counters and flags.
//!
//! What Rust **can't** prevent: deadlocks. Two threads that lock A then B,
//! and B then A, can wait on each other forever. `transfer` below is the
//! classic case, and the classic fix is a **global lock order**.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

/// Spawn `threads` threads that each add 1 to a shared counter `per_thread`
/// times, using an `Arc<AtomicU64>`. Return the final count.
pub fn count_with_atomic(threads: usize, per_thread: u64) -> u64 {
    todo!()
}

/// The same with an `Arc<Mutex<u64>>`.
pub fn count_with_mutex(threads: usize, per_thread: u64) -> u64 {
    todo!()
}

/// A bank of accounts, each behind its own lock, so transfers between
/// unrelated accounts don't wait for each other.
#[derive(Debug)]
pub struct Bank {
    accounts: Vec<Mutex<u64>>,
}

impl Bank {
    pub fn new(balances: &[u64]) -> Bank {
        Bank {
            accounts: balances.iter().map(|&b| Mutex::new(b)).collect(),
        }
    }

    pub fn balance(&self, account: usize) -> u64 {
        *self.accounts[account].lock().unwrap()
    }

    pub fn total(&self) -> u64 {
        (0..self.accounts.len()).map(|a| self.balance(a)).sum()
    }

    /// Move `amount` from `from` to `to`, holding **both** locks so no one
    /// sees the money in neither (or both) accounts. `false` (and nothing
    /// changes) if `from` can't afford it or `from == to`.
    ///
    /// Lock the **lower-numbered account first**, whichever direction the
    /// money goes. If you lock `from` then `to`, the test that runs
    /// transfers both ways at once will hang: that's the deadlock. (The
    /// test has a timeout, so it fails rather than hanging forever.)
    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> bool {
        todo!()
    }
}

/// Market prices that many readers check and one writer updates.
#[derive(Debug, Default)]
pub struct PriceBoard {
    prices: RwLock<Vec<u64>>,
}

impl PriceBoard {
    pub fn new(prices: Vec<u64>) -> PriceBoard {
        PriceBoard {
            prices: RwLock::new(prices),
        }
    }

    /// The cheapest price, under a read lock.
    pub fn cheapest(&self) -> Option<u64> {
        todo!()
    }

    /// Multiply every price by `percent / 100`, under a write lock.
    pub fn adjust(&self, percent: u64) {
        todo!()
    }
}

/// A thread panicked while holding a `Mutex`: the mutex is now
/// **poisoned**, and `lock()` returns `Err`. The data may be half-updated,
/// so Rust makes you decide. Return the value anyway with
/// `PoisonError::into_inner`.
pub fn read_despite_poison(counter: &Mutex<u64>) -> u64 {
    todo!()
}
