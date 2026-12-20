//! # Drill 2: tasks, shared state and blocking work
//!
//! `cargo test -p ch08-drills --test d02_tasks`
//!
//! `tokio::spawn` is the closest thing to `go f()`: it hands a future to
//! the runtime, which runs it concurrently (and on a multi-threaded runtime,
//! in parallel). Because the task may outlive the caller and may run on
//! another thread, the future must be `Send + 'static`.

use std::sync::Arc;

use tokio::sync::Mutex;
use tokio::task::JoinHandle;

/// Spawn one task per number in `0..n`, each returning its square, and
/// collect the results **in order**. Keep the `JoinHandle`s in a Vec and
/// await them one by one: the tasks still run concurrently, because they
/// all started before the first await.
pub async fn squares(n: u64) -> Vec<u64> {
    todo!()
}

/// Spawn `tasks` tasks that each add 1 to a shared counter `increments`
/// times, wait for them all, and return the total.
///
/// Use `Arc<tokio::sync::Mutex<usize>>`. `Arc` shares ownership across
/// tasks (each task's future must own what it uses: `'static`). The mutex
/// makes the updates safe.
pub async fn shared_counter(tasks: usize, increments: usize) -> usize {
    todo!()
}

/// A CPU-heavy function, given. Never call something like this directly
/// inside async code: it would block a runtime thread, and every other
/// task waiting on that thread would stall.
pub fn checksum(data: &[u8]) -> u64 {
    // FNV-1a, run a few times to make it deliberately slow.
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for _ in 0..16 {
        for &byte in data {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}

/// Run `checksum` on tokio's blocking thread pool with
/// `tokio::task::spawn_blocking`, and return its handle. The closure must
/// own `data`.
pub fn checksum_in_background(data: Vec<u8>) -> JoinHandle<u64> {
    todo!()
}

/// Kept so the imports are used before you start.
pub fn new_shared(value: usize) -> Arc<Mutex<usize>> {
    Arc::new(Mutex::new(value))
}
