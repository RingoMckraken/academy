//! # Drill 1: threads, `move`, and scoped threads
//!
//! `cargo test -p ch10-drills --test d01_threads`
//!
//! `std::thread::spawn` is Java's `new Thread(..).start()` or Go's `go`,
//! with one difference the compiler enforces: the closure must be
//! `Send + 'static`. It may outlive the function that spawned it, so it
//! can't borrow that function's locals. You `move` data in, and get a
//! result back from `join()`.
//!
//! `std::thread::scope` lifts the `'static` rule: every thread spawned in
//! the scope is joined before `scope` returns, so borrowing locals is safe.

use std::thread;

/// Sum each chunk on its own thread, then add up the partial sums.
/// `numbers` is owned: move one chunk (a `Vec`) into each thread with
/// `thread::spawn`, and `join` them all. Don't use `scope` here.
pub fn parallel_sum_owned(numbers: Vec<u64>, chunks: usize) -> u64 {
    todo!()
}

/// The same, but borrowing: `numbers` is a slice. Use `thread::scope`, and
/// pass each thread a sub-slice from `numbers.chunks(..)`. No copying.
/// `chunks` is the number of threads; split as evenly as `chunks()` does
/// with a chunk size of `len.div_ceil(chunks)`. An empty slice sums to 0.
pub fn parallel_sum_scoped(numbers: &[u64], chunks: usize) -> u64 {
    todo!()
}

/// Run `job` on a thread. `Ok` with its result, or `Err` with the panic
/// message if it panicked. A panic in a spawned thread doesn't crash the
/// program: it ends that thread, and `join()` returns `Err(payload)`.
///
/// The payload is a `Box<dyn Any + Send>`. A `panic!("literal")` carries a
/// `&'static str`; a formatted `panic!("{x}")` carries a `String`. Use
/// `downcast_ref` to try each; anything else becomes `"unknown panic"`.
pub fn run_isolated<T: Send + 'static>(
    job: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    todo!()
}

/// Spawn `count` threads, each producing `name-i` (for `i` in `0..count`),
/// and collect the strings in `i` order, whatever order the threads
/// finish in. Each thread gets its own copy of `name` (clone *before*
/// `move`).
pub fn labels(name: &str, count: usize) -> Vec<String> {
    todo!()
}
