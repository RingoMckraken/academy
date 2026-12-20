//! Drill 5: an event loop that merges sources and paces its frames.
//!
//! Two sources (keys on an `mpsc`, a sensor reading on a `watch`) are
//! merged into one stream of `Event`s. The loop applies events as they
//! come, but draws at most once per frame, and only if something changed.
//!
//! The tests run on tokio's paused clock, so "60 events over one second"
//! takes no real time and the frame count is exact.

use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Key(char),
    /// A new sensor reading.
    Reading(u32),
    /// The key source closed: time to stop.
    Quit,
}

/// What the loop draws.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Screen {
    pub typed: String,
    pub reading: u32,
}

/// Merge the two sources into one channel, using one forwarding task per
/// source. Keys arrive as `Event::Key`, and when the key channel closes,
/// send `Event::Quit` once. Each new sensor value arrives as
/// `Event::Reading` (a `watch` keeps only the latest, so fast readings may
/// be skipped: that's fine, only the newest matters). Must be called
/// inside a runtime.
pub fn merge(
    mut keys: mpsc::Receiver<char>,
    mut sensor: watch::Receiver<u32>,
) -> mpsc::Receiver<Event> {
    todo!()
}

/// Apply one event. Returns `false` for `Quit`.
pub fn apply(screen: &mut Screen, event: Event) -> bool {
    todo!()
}

/// Run until `Quit` (or until every sender is gone), and return the final
/// screen.
///
/// - Draw once at the start.
/// - After that, draw only when something changed since the last draw,
///   and never twice within one `frame`: a burst of events between two
///   frames becomes a single draw.
/// - When nothing happens, don't draw (and don't wake up).
/// - Before returning, draw any change that hasn't been drawn yet.
pub async fn run(
    mut events: mpsc::Receiver<Event>,
    frame: Duration,
    mut draw: impl FnMut(&Screen),
) -> Screen {
    todo!()
}
