use std::future::Future;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

pub async fn fetch_price(system: &str) -> u32 {
    tokio::time::sleep(Duration::from_millis(100)).await;
    system.len() as u32 * 10
}

// Each `.await` finishes before the next call starts.
pub async fn sequential_total(systems: &[&str]) -> u32 {
    let mut total = 0;
    for system in systems {
        total += fetch_price(system).await;
    }
    total
}

// `map` only *creates* the futures. `join_all` polls them all, so their
// sleeps overlap. One thread, no spawning: this is concurrency without
// parallelism.
pub async fn concurrent_total(systems: &[&str]) -> u32 {
    let futures = systems.iter().map(|system| fetch_price(system));
    futures::future::join_all(futures).await.into_iter().sum()
}

pub async fn with_deadline<F: Future>(future: F, limit: Duration) -> Option<F::Output> {
    tokio::time::timeout(limit, future).await.ok()
}

// `select!` polls both; the first branch to complete wins and the other
// future is dropped. Dropping a future is how async Rust cancels.
pub async fn first_of(a: impl Future<Output = u32>, b: impl Future<Output = u32>) -> u32 {
    tokio::select! {
        value = a => value,
        value = b => value,
    }
}

// Equivalent to `fn .. -> impl Future<Output = ()> + '_ { async move { .. } }`.
// Nothing here runs until the returned future is polled.
pub async fn increment_later(counter: &AtomicU32) {
    counter.fetch_add(1, Ordering::SeqCst);
}

pub fn read(counter: &AtomicU32) -> u32 {
    counter.load(Ordering::SeqCst)
}
