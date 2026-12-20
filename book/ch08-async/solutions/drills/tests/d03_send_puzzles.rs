//! # Drill 3: async puzzles (reference solution)
//!
//! Each fix comes with the message you should have seen and the rule.

use std::time::Duration;

async fn pause() {
    tokio::time::sleep(Duration::from_millis(1)).await;
}

async fn add_one(counter: &mut u32) {
    *counter += 1;
}

// Puzzle 1: "future cannot be sent between threads safely", with a note
// that `Rc<String>` is not `Send` and is "held across an await".
// An async fn compiles to a state machine (a struct), and every variable
// alive across an `.await` becomes a field of it. `tokio::spawn` may move
// the task to another thread at any `.await`, so every such field must be
// `Send`. `Rc`'s counter isn't atomic, so it isn't. `Arc` is the thread-safe
// version. (Holding an `Rc` *between* awaits, never across one, is fine.)
#[tokio::test]
async fn puzzle_1_rc_across_await() {
    use std::sync::Arc;
    let name = Arc::new(String::from("Kestrel"));
    let handle = tokio::spawn(async move {
        pause().await;
        name.len()
    });
    assert_eq!(handle.await.unwrap(), 7);
}

// Puzzle 2: the same error, for `std::sync::MutexGuard`. A std guard must
// be released on the thread that took it, so it isn't `Send`. And holding a
// blocking lock while suspended is a bug anyway: anyone else who wants the
// lock blocks a whole runtime thread until this task resumes.
// Fix: finish with the lock *before* awaiting. A block scope drops the
// guard at its `}`. (`tokio::sync::Mutex` can be held across awaits, but
// only use it when you truly need to.)
#[tokio::test]
async fn puzzle_2_guard_across_await() {
    use std::sync::{Arc, Mutex};
    let fuel = Arc::new(Mutex::new(10u32));
    let task_fuel = Arc::clone(&fuel);
    let handle = tokio::spawn(async move {
        let remaining = {
            let mut guard = task_fuel.lock().unwrap();
            *guard -= 3;
            *guard
        }; // guard dropped here, before the await
        pause().await;
        remaining
    });
    assert_eq!(handle.await.unwrap(), 7);
    assert_eq!(*fuel.lock().unwrap(), 7);
}

// Puzzle 3: E0373, "async block may outlive the current function". Same
// rule as Chapter 7's threads: a spawned task is `'static`, so it can't
// borrow `systems`. `async move` alone would move `systems` into the
// task, and the second assert would fail (E0382). Give the task its own
// copy. For big data, share an `Arc<Vec<_>>` instead of cloning.
#[tokio::test]
async fn puzzle_3_spawn_needs_static() {
    let systems = vec!["Sol", "Vega"];
    let task_systems = systems.clone();
    let handle = tokio::spawn(async move {
        pause().await;
        task_systems.len()
    });
    assert_eq!(handle.await.unwrap(), 2);
    assert_eq!(systems.len(), 2, "still usable here afterwards");
}

// Puzzle 4: compiles, then `left: 0, right: 2`. `add_one(&mut counter)`
// only *creates* a future, and `let _ =` drops it unpolled, so the body
// never runs. Normally rustc warns "unused implementer of `Future` that
// must be used"; `let _ =` silences exactly that warning. Never write
// `let _ =` in front of an async call.
#[tokio::test]
async fn puzzle_4_the_missing_await() {
    let mut counter = 0;
    add_one(&mut counter).await;
    add_one(&mut counter).await;
    assert_eq!(counter, 2);
}

// Puzzle 5: E0733, "recursion in an async fn requires boxing". The future
// for `countdown(5)` would contain the future for `countdown(4)`, which
// contains `countdown(3)`... an infinitely large type. `Box::pin` puts the
// inner future on the heap, so the outer one holds only a pointer.
// (Pinning: a future may hold pointers into itself, so once polled it must
// not move. `Pin<Box<_>>` guarantees that.)
#[tokio::test]
async fn puzzle_5_recursive_async() {
    async fn countdown(n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        pause().await;
        1 + Box::pin(countdown(n - 1)).await
    }
    assert_eq!(countdown(5).await, 5);
}
