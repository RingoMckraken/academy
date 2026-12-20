//! # Drill 4: an actor with tokio channels
//!
//! `cargo test -p ch10-drills --test d04_actor`
//!
//! An **actor** is a task that owns some state outright and changes it
//! only in response to messages. Nobody else can touch the state, so
//! there are no locks. Callers hold a cheap, cloneable **handle** with
//! methods that send messages. This is how the milestone's simulation
//! works, at a smaller scale.
//!
//! Tokio has a channel for each job:
//!
//! | Channel | Shape | Used here for |
//! |---------|-------|---------------|
//! | `mpsc` | many senders → one receiver, queued | commands to the actor |
//! | `oneshot` | one value, once | a reply to one command |
//! | `watch` | one value, receivers see the **latest** | the current state, for anyone who looks |
//! | `broadcast` | every receiver gets **every** message (until it lags) | events |
//!
//! Every method here is either sync (sending on an unbounded `mpsc` or
//! a `broadcast` never waits) or `async` (waiting for a reply).

use tokio::sync::{broadcast, mpsc, oneshot, watch};

/// What the station's fuel depot can be asked to do.
#[derive(Debug)]
enum Message {
    /// Add fuel. No reply.
    Deliver(u32),
    /// Take up to `wanted`; reply with how much was actually taken.
    Draw {
        wanted: u32,
        reply: oneshot::Sender<u32>,
    },
}

/// Something that happened at the depot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DepotEvent {
    Delivered(u32),
    Drawn(u32),
    /// The tank hit zero.
    Empty,
}

/// The handle. `Clone`: every clone talks to the same depot.
#[derive(Debug, Clone)]
pub struct Depot {
    messages: mpsc::UnboundedSender<Message>,
    level: watch::Receiver<u32>,
    events: broadcast::Sender<DepotEvent>,
}

impl Depot {
    /// Spawn the actor task with `initial` fuel and return a handle to it.
    /// Must be called inside a tokio runtime (`tokio::spawn` needs one).
    ///
    /// The task loops on `messages.recv()`: on `Deliver` and `Draw` it
    /// updates its own `u32`, sends events (`Empty` after a draw that
    /// leaves 0, as well as the `Drawn`), publishes the new level on the
    /// `watch` channel, and only *then* replies, so whoever gets a reply
    /// also sees the new level. It ends when `recv()` returns `None`, which
    /// happens once every handle has been dropped.
    ///
    /// Give the `broadcast` channel a capacity of 64.
    ///
    /// A `broadcast::Sender::send` with no receivers returns `Err`.
    /// That's fine: nobody's listening. Ignore it.
    pub fn spawn(initial: u32) -> Depot {
        todo!()
    }

    pub fn deliver(&self, amount: u32) {
        todo!()
    }

    /// Ask for `wanted`; wait for the answer.
    pub async fn draw(&self, wanted: u32) -> u32 {
        todo!()
    }

    /// The latest published level. No waiting, no message: just read the
    /// `watch` channel.
    pub fn level(&self) -> u32 {
        todo!()
    }

    /// Wait until the level is at least `amount`, then return it. Use
    /// `watch::Receiver::wait_for` on a clone of the receiver.
    pub async fn wait_for_level(&self, amount: u32) -> u32 {
        todo!()
    }

    /// A new receiver for events from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<DepotEvent> {
        todo!()
    }
}
