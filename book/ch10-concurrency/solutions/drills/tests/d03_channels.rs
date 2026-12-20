// Copy of book/ch10-concurrency/drills/tests/d03_channels.rs, run against the solution crate.
use std::sync::mpsc;
use std::time::Duration;

use ch10_drills_solution::d03_channels::*;

fn crate_of(label: &str, mass: u32) -> Crate {
    Crate {
        label: label.to_string(),
        mass,
    }
}

#[test]
fn fan_in_receives_everything() {
    let manifests = vec![
        vec![crate_of("ore", 30), crate_of("ore", 30)],
        vec![crate_of("food", 5)],
        vec![],
        (0..100).map(|_| crate_of("water", 1)).collect(),
    ];
    assert_eq!(total_mass(manifests), 165);
    assert_eq!(total_mass(Vec::new()), 0);
}

#[test]
fn pipeline_keeps_order_and_filters() {
    let labels = ["ore", "machinery", "fuel", "electronics", "food"]
        .map(String::from)
        .to_vec();
    assert_eq!(
        pipeline(labels, 4),
        [crate_of("machinery", 9), crate_of("electronics", 11)]
    );
    assert!(pipeline(Vec::new(), 0).is_empty());
}

#[test]
fn bounded_channels_push_back() {
    let backlog = max_backlog(500, 2);
    assert!(
        (1..=4).contains(&backlog),
        "a sync_channel(2) never holds more than 2 (+2 in flight): saw {backlog}"
    );
    assert_eq!(max_backlog(0, 4), 0);
}

#[test]
fn request_reply() {
    let (worker, handle) = start_worker();
    for n in [3u64, 12, 0] {
        let (reply_tx, reply_rx) = mpsc::channel();
        worker.send(Request::Square(n, reply_tx)).unwrap();
        assert_eq!(reply_rx.recv_timeout(Duration::from_secs(5)), Ok(n * n));
    }
    worker.send(Request::Stop).unwrap();
    handle.join().unwrap();
    assert!(
        worker.send(Request::Stop).is_err(),
        "the worker has gone, so its receiver is closed"
    );
}

#[test]
fn dropping_every_sender_stops_the_worker() {
    let (worker, handle) = start_worker();
    drop(worker);
    handle.join().unwrap(); // returns: the loop saw the channel close
}
