//! # Drill 5: a state machine that consumes itself
//!
//! `next` takes `self` **by value** and returns the new state. The old state
//! is gone: there's no way to keep using a stale state by accident. On an
//! invalid transition it hands *both* the state and the event back inside
//! the error, so the caller loses nothing.
//!
//! Write it as one `match (self, event) { ... }` over a tuple. The `String`
//! inside `Aborted`/`Abort` must *move* through without a `.clone()`.
//!
//! Run: `cargo test -p ch03-drills --test d05_docking`

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Docking {
    Approaching { distance: u32 },
    AwaitingClearance,
    Cleared { bay: u32 },
    Docked { bay: u32 },
    Aborted { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Moved closer by this much.
    Closer(u32),
    RequestClearance,
    Granted {
        bay: u32,
    },
    Denied,
    Touchdown,
    Abort(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidTransition {
    pub state: Docking,
    pub event: Event,
}

impl Docking {
    /// The transition table. Anything not listed is invalid:
    ///
    /// | From | Event | To |
    /// |------|-------|----|
    /// | `Approaching { d }` | `Closer(n)` | `Approaching { d - n }` (saturating at 0) |
    /// | `Approaching { 0 }` | `RequestClearance` | `AwaitingClearance` |
    /// | `AwaitingClearance` | `Granted { bay }` | `Cleared { bay }` |
    /// | `AwaitingClearance` | `Denied` | `Approaching { distance: 10 }` (go around) |
    /// | `Cleared { bay }` | `Touchdown` | `Docked { bay }` |
    /// | any state *except* `Docked` or `Aborted` | `Abort(reason)` | `Aborted { reason }` |
    ///
    /// Note that `RequestClearance` while still at a distance > 0 is invalid.
    pub fn next(self, event: Event) -> Result<Docking, InvalidTransition> {
        todo!()
    }
}

/// Run a sequence of events from `Approaching { distance: start }`. Return
/// the final state, or the first invalid transition. `?` in a loop.
pub fn run(start: u32, events: Vec<Event>) -> Result<Docking, InvalidTransition> {
    todo!()
}
