// Copy of book/ch08-async/drills/tests/d01_futures.rs, run against the solution crate.
use std::sync::atomic::AtomicU32;
use std::time::Duration;

use ch08_drills_solution::d01_futures::*;
use tokio::time::{Instant, sleep};

const SYSTEMS: [&str; 3] = ["Sol", "Vega", "Barnard"];

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

// `start_paused = true`: virtual time. Sleeps complete instantly, in order.
#[tokio::test(start_paused = true)]
async fn sequential_awaits_add_up() {
    let start = Instant::now();
    assert_eq!(sequential_total(&SYSTEMS).await, 140);
    assert_eq!(start.elapsed(), ms(300));
}

#[tokio::test(start_paused = true)]
async fn concurrent_awaits_overlap() {
    let start = Instant::now();
    assert_eq!(concurrent_total(&SYSTEMS).await, 140);
    assert_eq!(
        start.elapsed(),
        ms(100),
        "all three waited at the same time"
    );
    assert_eq!(concurrent_total(&[]).await, 0);
}

#[tokio::test(start_paused = true)]
async fn deadlines() {
    assert_eq!(with_deadline(fetch_price("Sol"), ms(150)).await, Some(30));
    let start = Instant::now();
    assert_eq!(with_deadline(fetch_price("Sol"), ms(50)).await, None);
    assert_eq!(start.elapsed(), ms(50), "gave up at the deadline");
}

#[tokio::test(start_paused = true)]
async fn the_first_to_finish_wins() {
    let slow = async {
        sleep(ms(200)).await;
        1
    };
    let fast = async {
        sleep(ms(50)).await;
        2
    };
    let start = Instant::now();
    assert_eq!(first_of(slow, fast).await, 2);
    assert_eq!(start.elapsed(), ms(50), "didn't wait for the loser");
}

#[tokio::test]
async fn futures_are_lazy() {
    let counter = AtomicU32::new(0);
    let future = increment_later(&counter);
    assert_eq!(read(&counter), 0, "creating a future runs nothing");
    future.await;
    assert_eq!(read(&counter), 1);

    let dropped = increment_later(&counter);
    drop(dropped);
    assert_eq!(
        read(&counter),
        1,
        "a future that's never awaited never runs"
    );
}
