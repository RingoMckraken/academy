//! # Drill 1: futures are lazy, and concurrency is not parallelism
//!
//! `cargo test -p ch08-drills --test d01_futures`
//!
//! The tests run with tokio's clock **paused**: `sleep` doesn't really
//! wait, time jumps forward whenever every task is idle. That makes timing
//! exact and the tests instant. "Took 100ms" means 100ms of *virtual* time.

use std::future::Future;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// A slow "network call", given. Takes 100ms, returns a price.
pub async fn fetch_price(system: &str) -> u32 {
    tokio::time::sleep(Duration::from_millis(100)).await;
    system.len() as u32 * 10
}

/// Fetch every price **one after another** and add them up. Three systems
/// take 300ms.
pub async fn sequential_total(systems: &[&str]) -> u32 {
    todo!()
}

/// Fetch every price **concurrently** and add them up. Three systems take
/// 100ms, on a single thread: while one future waits, the others run.
///
/// Make all the futures first (nothing runs yet, they're lazy), then await
/// them together with `futures::future::join_all`.
pub async fn concurrent_total(systems: &[&str]) -> u32 {
    todo!()
}

/// Run `future`, but give up after `limit`. `None` if it took too long.
/// `tokio::time::timeout` does the work: it returns `Err(Elapsed)` on
/// timeout, and drops (cancels) the future.
pub async fn with_deadline<F: Future>(future: F, limit: Duration) -> Option<F::Output> {
    todo!()
}

/// Whichever finishes first wins; the other is dropped mid-flight.
/// `tokio::select!` waits on several futures at once.
pub async fn first_of(a: impl Future<Output = u32>, b: impl Future<Output = u32>) -> u32 {
    todo!()
}

/// Add 1 to `counter`, **when awaited**. The test checks nothing happens
/// before that.
///
/// `async fn` is sugar. This signature means exactly
/// `fn increment_later(counter: &AtomicU32) -> impl Future<Output = ()> + '_`:
/// calling it builds a future that borrows `counter`, and the body runs
/// only when that future is polled.
pub async fn increment_later(counter: &AtomicU32) {
    todo!()
}

/// Used by the tests: keeps `Ordering` imported for your solution.
pub fn read(counter: &AtomicU32) -> u32 {
    counter.load(Ordering::SeqCst)
}
