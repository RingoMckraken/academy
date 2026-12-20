// Copy of book/ch10-concurrency/drills/tests/d04_actor.rs, run against the solution crate.
use std::time::Duration;

use ch10_drills_solution::d04_actor::*;
use tokio::sync::broadcast::error::TryRecvError;
use tokio::time::timeout;

const PATIENCE: Duration = Duration::from_secs(5);

#[tokio::test]
async fn draws_reply_with_what_was_taken() {
    let depot = Depot::spawn(100);
    assert_eq!(depot.draw(30).await, 30);
    assert_eq!(depot.draw(500).await, 70, "only 70 left");
    assert_eq!(depot.draw(1).await, 0);
}

#[tokio::test]
async fn the_level_is_published() {
    let depot = Depot::spawn(10);
    assert_eq!(depot.level(), 10, "the initial value, before any message");
    depot.deliver(15);
    // A delivery has no reply, so wait for the published value.
    assert_eq!(timeout(PATIENCE, depot.wait_for_level(25)).await, Ok(25));
    depot.draw(5).await;
    assert_eq!(depot.level(), 20, "published before the reply was sent");
}

#[tokio::test]
async fn handles_share_one_depot() {
    let depot = Depot::spawn(0);
    let tasks: Vec<_> = (0..10)
        .map(|_| {
            let depot = depot.clone();
            tokio::spawn(async move { depot.deliver(10) })
        })
        .collect();
    for t in tasks {
        t.await.unwrap();
    }
    assert_eq!(timeout(PATIENCE, depot.wait_for_level(100)).await, Ok(100));
}

#[tokio::test]
async fn subscribers_see_every_event_in_order() {
    let depot = Depot::spawn(5);
    let mut first = depot.subscribe();
    let mut second = depot.subscribe();
    depot.deliver(5);
    depot.draw(10).await;
    for events in [&mut first, &mut second] {
        assert_eq!(events.recv().await, Ok(DepotEvent::Delivered(5)));
        assert_eq!(events.recv().await, Ok(DepotEvent::Drawn(10)));
        assert_eq!(events.recv().await, Ok(DepotEvent::Empty));
        assert_eq!(events.try_recv(), Err(TryRecvError::Empty));
    }
}

#[tokio::test]
async fn late_subscribers_only_see_new_events() {
    let depot = Depot::spawn(5);
    depot.draw(1).await;
    let mut late = depot.subscribe();
    depot.draw(1).await;
    assert_eq!(late.recv().await, Ok(DepotEvent::Drawn(1)));
    assert_eq!(late.try_recv(), Err(TryRecvError::Empty));
}

#[tokio::test]
async fn slow_subscribers_lag_instead_of_blocking_the_actor() {
    let depot = Depot::spawn(0);
    let mut slow = depot.subscribe();
    for _ in 0..200 {
        depot.deliver(1); // never read: more than the channel holds
    }
    timeout(PATIENCE, depot.wait_for_level(200)).await.unwrap();
    // The actor carried on. The slow receiver is told how much it missed.
    match slow.recv().await {
        Err(tokio::sync::broadcast::error::RecvError::Lagged(missed)) => assert!(missed > 0),
        other => panic!("expected Lagged, got {other:?}"),
    }
}
