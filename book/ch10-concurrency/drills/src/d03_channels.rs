//! # Drill 3: message passing with `std::sync::mpsc`
//!
//! `cargo test -p ch10-drills --test d03_channels`
//!
//! "Don't communicate by sharing memory; share memory by communicating."
//! That's Go's proverb, and Rust's channels work the same way, with one
//! addition: sending a value **moves** it. Once sent, the sender can't
//! touch it, so there's nothing to lock.
//!
//! - `mpsc::channel()`: unbounded. `send` never blocks.
//! - `mpsc::sync_channel(n)`: bounded. `send` blocks when `n` are waiting:
//!   **backpressure**, so a fast producer can't outrun a slow consumer.
//! - The receiver's loop ends when **every** `Sender` has been dropped.
//!   That's how a channel says "no more", and the most common bug is a
//!   forgotten sender that keeps the loop waiting forever.

use std::sync::mpsc;
use std::thread;

/// A cargo manifest line, passed through the pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    pub label: String,
    pub mass: u32,
}

/// Fan-in: start one producer thread per manifest. Each sends its crates,
/// in order, down a shared channel (clone the `Sender` for each thread).
/// Return the total mass, received on this thread.
///
/// Drop the original `Sender` once the threads have their clones, or the
/// receiving loop never ends.
pub fn total_mass(manifests: Vec<Vec<Crate>>) -> u32 {
    todo!()
}

/// A three-stage pipeline, each stage on its own thread, joined by channels:
///
/// ```text
/// labels ──▶ [weigh: label → Crate, mass = label length] ──▶ [keep crates heavier than `min`] ──▶ collect
/// ```
///
/// Return the surviving crates in the original order. Every stage ends
/// when its input channel closes, which closes its output channel in turn.
pub fn pipeline(labels: Vec<String>, min: u32) -> Vec<Crate> {
    todo!()
}

/// Send `items` through a `sync_channel(capacity)` to a consumer thread and
/// return the **largest number of items that were ever waiting** in the
/// channel at once. With a bounded channel it can never exceed `capacity`.
///
/// To measure it, the producer increments a shared
/// `Arc<AtomicUsize>` before each `send`, and the consumer decrements it
/// after each `recv`; track the maximum with `fetch_max`. (The count also
/// includes an item blocked in `send` and one just received, so it can
/// read up to two more than the channel holds. The test allows for that:
/// the point is that it stays near `capacity`, not near `items`.)
pub fn max_backlog(items: usize, capacity: usize) -> usize {
    todo!()
}

/// Ask a worker thread to do something and wait for its answer: send a
/// request that carries **its own reply channel**. This request/reply
/// pattern is how the milestone's UI talks to the simulation.
pub enum Request {
    /// Reply with `n * n`.
    Square(u64, mpsc::Sender<u64>),
    /// Stop the worker.
    Stop,
}

/// Start a worker thread that answers `Request`s until it gets `Stop` or
/// every sender is dropped. Returns the sender and the worker's handle.
pub fn start_worker() -> (mpsc::Sender<Request>, thread::JoinHandle<()>) {
    todo!()
}
