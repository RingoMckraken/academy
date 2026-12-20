use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

// `Relaxed` is enough for a counter: we only need each increment to be
// atomic, not to order other memory around it. `join` then guarantees we
// see every increment.
pub fn count_with_atomic(threads: usize, per_thread: u64) -> u64 {
    let counter = Arc::new(AtomicU64::new(0));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    counter.load(Ordering::Relaxed)
}

pub fn count_with_mutex(threads: usize, per_thread: u64) -> u64 {
    let counter = Arc::new(Mutex::new(0u64));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    *counter.lock().unwrap() += 1; // the guard drops at `;`
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    // Edition 2024 drops the guard (a temporary in the tail expression)
    // before `counter`. In 2021 this needed a `let` first.
    *counter.lock().unwrap()
}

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

    // Always lock min(from, to) first. Two transfers in opposite directions
    // then lock in the same order, so neither can hold one lock while
    // waiting for the other's.
    pub fn transfer(&self, from: usize, to: usize, amount: u64) -> bool {
        if from == to {
            return false;
        }
        let (first, second) = (from.min(to), from.max(to));
        let mut a = self.accounts[first].lock().unwrap();
        let mut b = self.accounts[second].lock().unwrap();
        let (source, target) = if from == first {
            (&mut *a, &mut *b)
        } else {
            (&mut *b, &mut *a)
        };
        if *source < amount {
            return false;
        }
        *source -= amount;
        *target += amount;
        true
    }
}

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

    pub fn cheapest(&self) -> Option<u64> {
        self.prices.read().unwrap().iter().copied().min()
    }

    pub fn adjust(&self, percent: u64) {
        for price in self.prices.write().unwrap().iter_mut() {
            *price = *price * percent / 100;
        }
    }
}

pub fn read_despite_poison(counter: &Mutex<u64>) -> u64 {
    match counter.lock() {
        Ok(guard) => *guard,
        Err(poisoned) => *poisoned.into_inner(),
    }
}
