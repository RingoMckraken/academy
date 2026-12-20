// Copy of book/ch08-async/drills/tests/d02_tasks.rs, run against the solution crate.
use ch08_drills_solution::d02_tasks::*;

#[tokio::test]
async fn spawned_results_come_back_in_order() {
    assert_eq!(squares(6).await, [0, 1, 4, 9, 16, 25]);
    assert!(squares(0).await.is_empty());
}

// A multi-threaded runtime: the tasks really do run in parallel, so a
// missing lock would lose updates.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn shared_state_needs_arc_and_a_lock() {
    assert_eq!(shared_counter(8, 1_000).await, 8_000);
    assert_eq!(shared_counter(0, 5).await, 0);
}

#[tokio::test]
async fn blocking_work_goes_to_the_blocking_pool() {
    let data: Vec<u8> = (0..=255).cycle().take(100_000).collect();
    let expected = checksum(&data);
    let handle = checksum_in_background(data);
    // Meanwhile this task is free to do other things.
    tokio::task::yield_now().await;
    assert_eq!(handle.await.unwrap(), expected);
}
