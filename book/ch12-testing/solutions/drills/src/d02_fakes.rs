//! Drill 2: fakes. `FuelMonitor` depends on a clock and a way to send
//! messages. In production those would be the system clock and a radio.
//! In tests they're **fakes**: small, real implementations of the same
//! traits that the test controls and can inspect.
//!
//! A fake differs from a *mock* (Java's Mockito, Rust's `mockall`). A mock
//! is told what calls to expect and checks them. A fake just works, in a
//! simple way, and the test checks the *outcome*. Fakes survive refactors
//! that mocks don't, because they don't care how often or in what order
//! they're called.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// Seconds since some start. Only differences matter.
pub trait Clock {
    fn now(&self) -> u64;
}

/// Something that can send a message to a ship.
///
/// `send` takes `&self`, like a real network client would: sending
/// doesn't change the sender in any way callers care about. A fake that
/// *records* messages must therefore change itself through `&self`:
/// interior mutability (Chapter 9).
pub trait Notifier {
    fn send(&self, to: &str, message: &str) -> Result<(), String>;
}

// Blanket impls: a reference to a clock is a clock. With these, a test can
// hand `&fake` to the monitor and keep using `fake` itself afterwards,
// instead of giving the fake away.
impl<T: Clock + ?Sized> Clock for &T {
    fn now(&self) -> u64 {
        (**self).now()
    }
}

impl<T: Notifier + ?Sized> Notifier for &T {
    fn send(&self, to: &str, message: &str) -> Result<(), String> {
        (**self).send(to, message)
    }
}

/// What `report` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Alert {
    /// Fuel is fine.
    None,
    Sent,
    /// Low, but this ship was alerted less than `cooldown` seconds ago.
    Suppressed,
    /// Sending failed; it will be tried again on the next report.
    Failed(String),
}

pub struct FuelMonitor<C, N> {
    clock: C,
    notifier: N,
    threshold: u32,
    cooldown: u64,
    /// When each ship was last alerted successfully.
    last_alert: HashMap<String, u64>,
}

impl<C: Clock, N: Notifier> FuelMonitor<C, N> {
    pub fn new(clock: C, notifier: N, threshold: u32, cooldown: u64) -> FuelMonitor<C, N> {
        FuelMonitor {
            clock,
            notifier,
            threshold,
            cooldown,
            last_alert: HashMap::new(),
        }
    }

    /// A ship reports its fuel.
    ///
    /// - `fuel >= threshold`: `Alert::None`, and the ship's cooldown is
    ///   forgotten, so a later drop alerts at once.
    /// - Otherwise, if the ship was alerted less than `cooldown` seconds
    ///   ago: `Suppressed`.
    /// - Otherwise send `"{ship}: fuel low ({fuel})"` to the ship. On
    ///   success, remember the time and return `Sent`. On failure, return
    ///   `Failed(error)` and *don't* remember the time.
    pub fn report(&mut self, ship: &str, fuel: u32) -> Alert {
        if fuel >= self.threshold {
            self.last_alert.remove(ship);
            return Alert::None;
        }
        let now = self.clock.now();
        if let Some(&last) = self.last_alert.get(ship)
            && now - last < self.cooldown
        {
            return Alert::Suppressed;
        }
        match self
            .notifier
            .send(ship, &format!("{ship}: fuel low ({fuel})"))
        {
            Ok(()) => {
                self.last_alert.insert(ship.to_string(), now);
                Alert::Sent
            }
            Err(error) => Alert::Failed(error),
        }
    }
}

/// A clock that only moves when told to. Starts at 0.
#[derive(Debug, Default)]
pub struct FakeClock {
    now: Cell<u64>,
}

impl FakeClock {
    pub fn new() -> FakeClock {
        FakeClock::default()
    }

    pub fn advance(&self, seconds: u64) {
        self.now.set(self.now.get() + seconds);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> u64 {
        self.now.get()
    }
}

/// Records every message instead of sending it, and can be told to fail.
#[derive(Debug, Default)]
pub struct RecordingNotifier {
    sent: RefCell<Vec<(String, String)>>,
    failure: RefCell<Option<String>>,
}

impl RecordingNotifier {
    pub fn new() -> RecordingNotifier {
        RecordingNotifier::default()
    }

    /// Every message sent so far, as `(to, message)`, oldest first. A
    /// copy, so the caller can't hold a `RefCell` borrow open.
    pub fn sent(&self) -> Vec<(String, String)> {
        self.sent.borrow().clone()
    }

    /// From now on, every `send` fails with `error` (and records nothing).
    pub fn fail_with(&self, error: &str) {
        *self.failure.borrow_mut() = Some(error.to_string());
    }

    /// Back to working.
    pub fn recover(&self) {
        *self.failure.borrow_mut() = None;
    }
}

impl Notifier for RecordingNotifier {
    fn send(&self, to: &str, message: &str) -> Result<(), String> {
        if let Some(error) = self.failure.borrow().clone() {
            return Err(error);
        }
        self.sent
            .borrow_mut()
            .push((to.to_string(), message.to_string()));
        Ok(())
    }
}
