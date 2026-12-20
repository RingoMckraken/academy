//! # Drill 3: async puzzles
//!
//! Five small mistakes that are typical of async Rust. Like the earlier
//! puzzles, each one's code is **commented out**, so this file compiles as
//! delivered. For each puzzle:
//!
//! 1. Uncomment its code (select the lines, Cmd+/) and delete the `todo!()`.
//! 2. **Predict** the problem. Four don't compile; one compiles and fails.
//!    Run `cargo test -p ch08-drills --test d03_send_puzzles` and read the
//!    *whole* message: async errors are long, and the useful line is often
//!    a "note" near the bottom, pointing at the `.await`.
//! 3. Fix it.
//!
//! Rules: keep every assert checking the same value. Don't remove the
//! `.await`s inside the spawned tasks: they're the point.

#![allow(dead_code)] // the helpers are unused until you uncomment

use std::time::Duration;

async fn pause() {
    tokio::time::sleep(Duration::from_millis(1)).await;
}

async fn add_one(counter: &mut u32) {
    *counter += 1;
}

// ---------------------------------------------------------------------------
// Puzzle 1: a shared name in a spawned task.
// ---------------------------------------------------------------------------
#[tokio::test]
async fn puzzle_1_rc_across_await() {
    // use std::rc::Rc;
    // let name = Rc::new(String::from("Kestrel"));
    // let handle = tokio::spawn(async move {
    //     pause().await;
    //     name.len()
    // });
    // assert_eq!(handle.await.unwrap(), 7);
    todo!("puzzle 1: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 2: a lock held while waiting.
// ---------------------------------------------------------------------------
#[tokio::test]
async fn puzzle_2_guard_across_await() {
    // use std::sync::{Arc, Mutex};
    // let fuel = Arc::new(Mutex::new(10u32));
    // let task_fuel = Arc::clone(&fuel);
    // let handle = tokio::spawn(async move {
    //     let mut guard = task_fuel.lock().unwrap();
    //     *guard -= 3;
    //     pause().await;
    //     *guard
    // });
    // assert_eq!(handle.await.unwrap(), 7);
    // assert_eq!(*fuel.lock().unwrap(), 7);
    todo!("puzzle 2: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 3: a spawned task that borrows.
// ---------------------------------------------------------------------------
#[tokio::test]
async fn puzzle_3_spawn_needs_static() {
    // let systems = vec!["Sol", "Vega"];
    // let handle = tokio::spawn(async {
    //     pause().await;
    //     systems.len()
    // });
    // assert_eq!(handle.await.unwrap(), 2);
    // assert_eq!(systems.len(), 2, "still usable here afterwards");
    todo!("puzzle 3: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 4: this one compiles. Why does it fail?
// ---------------------------------------------------------------------------
#[tokio::test]
async fn puzzle_4_the_missing_await() {
    // let mut counter = 0;
    // let _ = add_one(&mut counter);
    // let _ = add_one(&mut counter);
    // assert_eq!(counter, 2);
    todo!("puzzle 4: uncomment the code above and make it pass");
}

// ---------------------------------------------------------------------------
// Puzzle 5: counting down, recursively.
// ---------------------------------------------------------------------------
#[tokio::test]
async fn puzzle_5_recursive_async() {
    // async fn countdown(n: u32) -> u32 {
    //     if n == 0 {
    //         return 0;
    //     }
    //     pause().await;
    //     1 + countdown(n - 1).await
    // }
    // assert_eq!(countdown(5).await, 5);
    todo!("puzzle 5: uncomment the code above and make it compile");
}
