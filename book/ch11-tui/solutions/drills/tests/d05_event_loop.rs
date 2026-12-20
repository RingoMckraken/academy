// Copy of book/ch11-tui/drills/tests/d05_event_loop.rs, run against the solution crate.
use std::time::Duration;

use ch11_drills_solution::d05_event_loop::*;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep};

const FRAME: Duration = Duration::from_millis(16);

#[test]
fn apply_changes_the_screen() {
    let mut screen = Screen::default();
    assert!(apply(&mut screen, Event::Key('h')));
    assert!(apply(&mut screen, Event::Reading(7)));
    assert!(!apply(&mut screen, Event::Quit));
    assert_eq!(
        screen,
        Screen {
            typed: "h".to_string(),
            reading: 7
        }
    );
}

#[tokio::test(start_paused = true)]
async fn merge_forwards_both_sources_and_quits_when_keys_close() {
    let (key_tx, keys) = mpsc::channel(8);
    let (sensor_tx, sensor) = watch::channel(0);
    let mut events = merge(keys, sensor);
    key_tx.send('a').await.unwrap();
    assert_eq!(events.recv().await, Some(Event::Key('a')));
    sensor_tx.send(5).unwrap();
    assert_eq!(events.recv().await, Some(Event::Reading(5)));
    drop(key_tx);
    assert_eq!(events.recv().await, Some(Event::Quit));
}

/// Run the loop on `events`, counting draws and remembering the last
/// screen drawn.
async fn count_draws(events: mpsc::Receiver<Event>) -> (Screen, usize, Screen) {
    let mut draws = 0;
    let mut last = Screen::default();
    let screen = run(events, FRAME, |s| {
        draws += 1;
        last = s.clone();
    })
    .await;
    (screen, draws, last)
}

#[tokio::test(start_paused = true)]
async fn a_burst_is_one_frame() {
    let (tx, rx) = mpsc::channel(256);
    for c in "a long burst of typing, all at once".chars() {
        tx.send(Event::Key(c)).await.unwrap();
    }
    tokio::spawn(async move {
        sleep(Duration::from_millis(100)).await;
        tx.send(Event::Quit).await.unwrap();
    });
    let (screen, draws, last) = count_draws(rx).await;
    assert_eq!(screen.typed, "a long burst of typing, all at once");
    assert_eq!(draws, 2, "the first draw, then one for the whole burst");
    assert_eq!(last, screen, "the last draw showed everything");
}

#[tokio::test(start_paused = true)]
async fn a_steady_stream_is_capped_at_the_frame_rate() {
    let (tx, rx) = mpsc::channel(256);
    tokio::spawn(async move {
        // One event per millisecond for a second: 1000 events.
        for i in 0..1000 {
            tx.send(Event::Reading(i)).await.unwrap();
            sleep(Duration::from_millis(1)).await;
        }
    });
    let start = Instant::now();
    let (screen, draws, last) = count_draws(rx).await;
    assert_eq!(screen.reading, 999);
    assert_eq!(last.reading, 999, "the final change was drawn");
    let frames = start.elapsed().as_millis() / FRAME.as_millis() + 2;
    assert!(
        draws as u128 <= frames,
        "{draws} draws in {:?}",
        start.elapsed()
    );
    assert!(draws >= 30, "but it kept drawing: only {draws}");
}

#[tokio::test(start_paused = true)]
async fn idle_means_no_draws() {
    let (tx, rx) = mpsc::channel(8);
    tokio::spawn(async move {
        tx.send(Event::Key('x')).await.unwrap();
        sleep(Duration::from_secs(10)).await; // ten quiet seconds
        tx.send(Event::Quit).await.unwrap();
    });
    let (_, draws, _) = count_draws(rx).await;
    assert_eq!(draws, 2, "start + 'x': nothing for the quiet ten seconds");
}

#[tokio::test(start_paused = true)]
async fn the_loop_ends_when_every_sender_is_gone() {
    let (tx, rx) = mpsc::channel(8);
    tx.send(Event::Key('z')).await.unwrap();
    drop(tx);
    let (screen, _, last) = count_draws(rx).await;
    assert_eq!(screen.typed, "z");
    assert_eq!(
        last.typed, "z",
        "the pending change was drawn before returning"
    );
}

#[tokio::test(start_paused = true)]
async fn merged_sources_drive_the_loop() {
    let (key_tx, keys) = mpsc::channel(8);
    let (sensor_tx, sensor) = watch::channel(0);
    let events = merge(keys, sensor);
    tokio::spawn(async move {
        key_tx.send('o').await.unwrap();
        sensor_tx.send(42).unwrap();
        sleep(Duration::from_millis(50)).await;
        key_tx.send('k').await.unwrap();
        // Dropping key_tx ends the loop (Quit); the sensor's sender drops too.
    });
    let (screen, _, _) = count_draws(events).await;
    assert_eq!(screen.typed, "ok");
    assert_eq!(screen.reading, 42);
}
