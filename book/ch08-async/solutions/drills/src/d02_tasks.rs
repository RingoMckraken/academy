use std::sync::Arc;

use tokio::sync::Mutex;
use tokio::task::JoinHandle;

// Spawning in the `map` starts every task before we await any of them.
// `collect` matters: a lazy iterator would spawn one, await it, then spawn
// the next.
pub async fn squares(n: u64) -> Vec<u64> {
    let handles: Vec<JoinHandle<u64>> =
        (0..n).map(|i| tokio::spawn(async move { i * i })).collect();
    let mut out = Vec::with_capacity(handles.len());
    for handle in handles {
        // `JoinError` means the task panicked or was cancelled.
        out.push(handle.await.expect("squaring can't panic"));
    }
    out
}

// Each task gets its own clone of the Arc (a new pointer to the same
// mutex). The `.lock().await` waits without blocking the thread.
//
// A `std::sync::Mutex` would work here too, because the guard is never
// held across an `.await`. Tokio's docs recommend the std one when that's
// true: it's faster. The tokio one is for locks held across awaits.
pub async fn shared_counter(tasks: usize, increments: usize) -> usize {
    let counter = new_shared(0);
    let handles: Vec<_> = (0..tasks)
        .map(|_| {
            let counter = Arc::clone(&counter);
            tokio::spawn(async move {
                for _ in 0..increments {
                    *counter.lock().await += 1;
                }
            })
        })
        .collect();
    for handle in handles {
        handle.await.expect("counting can't panic");
    }
    *counter.lock().await
}

pub fn checksum(data: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for _ in 0..16 {
        for &byte in data {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}

pub fn checksum_in_background(data: Vec<u8>) -> JoinHandle<u64> {
    tokio::task::spawn_blocking(move || checksum(&data))
}

pub fn new_shared(value: usize) -> Arc<Mutex<usize>> {
    Arc::new(Mutex::new(value))
}
