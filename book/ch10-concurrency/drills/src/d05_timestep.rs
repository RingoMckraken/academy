//! # Drill 5: fixed timesteps, `select!` and cancellation
//!
//! `cargo test -p ch10-drills --test d05_timestep`
//!
//! A game simulation should advance in **fixed steps** (say every 250 ms),
//! however irregularly the real clock or the frame rate behaves. Then the
//! simulation is deterministic: the same inputs give the same game, at
//! any frame rate. The classic tool is an **accumulator**: add real
//! elapsed time, run as many whole steps as fit, keep the remainder.
//!
//! In async code, the timer is `tokio::time::interval`, and "stop when
//! told to" is a `select!` between the timer and a cancel signal. The
//! tests run on tokio's **paused clock**: time only moves when every task
//! is waiting, and it jumps straight to the next timer. A test that
//! "waits ten seconds" finishes instantly and exactly.

use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, MissedTickBehavior, interval_at};

/// Turns irregular elapsed time into a whole number of fixed steps.
#[derive(Debug, Clone)]
pub struct Accumulator {
    step: Duration,
    /// The most steps one `advance` may return. If the game falls far
    /// behind (a laptop wakes from sleep), catching up on every missed step
    /// would take so long that it falls further behind: the "spiral of
    /// death". So it's capped, and the excess time is dropped.
    max_steps: u32,
    pending: Duration,
}

impl Accumulator {
    pub fn new(step: Duration, max_steps: u32) -> Accumulator {
        Accumulator {
            step,
            max_steps,
            pending: Duration::ZERO,
        }
    }

    /// Add `elapsed` and return how many whole steps to run now. The
    /// remainder carries over to the next call. When capped, nothing
    /// carries over past the cap: `pending` keeps only the part of a step
    /// that was already there.
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        todo!()
    }

    /// How far into the next step we are, from 0.0 to just under 1.0.
    /// Renderers use it to draw smoothly *between* steps.
    pub fn progress(&self) -> f64 {
        todo!()
    }
}

/// Count ticks every `period` until `stop` is set to `true`, and return
/// the count. The first tick is one `period` after the start (build the
/// timer with `interval_at(Instant::now() + period, period)`; a plain
/// `interval` fires once immediately).
///
/// Loop on `tokio::select!` with two branches: `timer.tick()` adds one,
/// and `stop.changed()` checks the value and returns if it's `true`. If
/// the stop sender is dropped, `changed()` returns `Err`: stop then too.
pub async fn count_ticks(period: Duration, mut stop: watch::Receiver<bool>) -> u64 {
    todo!()
}

/// Run a "simulation" that adds `rate` to a total every `period`, where
/// `rate` can be changed at any time by sending on `rates`. A rate of 0
/// pauses it. Stop when `rates` is closed (every sender dropped), and
/// return the total.
///
/// Pausing should really pause: when the rate is 0, don't poll the timer
/// at all. `select!` branches can have a precondition:
/// `_ = timer.tick(), if rate > 0 => ..`.
///
/// When the rate changes, rebuild the timer so the next step comes one
/// full `period` later. Use `MissedTickBehavior::Delay` so that a slow step
/// pushes the next one back, rather than bursting to catch up.
pub async fn run_with_speed(period: Duration, mut rates: mpsc::Receiver<u64>) -> u64 {
    todo!()
}
