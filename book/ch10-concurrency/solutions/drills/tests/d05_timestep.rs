// Copy of book/ch10-concurrency/drills/tests/d05_timestep.rs, run against the solution crate.
use std::time::Duration;

use ch10_drills_solution::d05_timestep::*;
use tokio::sync::{mpsc, watch};
use tokio::time::sleep;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn whole_steps_and_a_remainder() {
    let mut acc = Accumulator::new(ms(100), 10);
    assert_eq!(acc.advance(ms(250)), 2);
    assert!(
        (acc.progress() - 0.5).abs() < 1e-9,
        "50 ms into the next step"
    );
    assert_eq!(acc.advance(ms(40)), 0);
    assert_eq!(acc.advance(ms(10)), 1, "the 50 ms remainder carried over");
    assert_eq!(acc.progress(), 0.0);
}

#[test]
fn irregular_frames_give_the_same_steps() {
    let mut steady = Accumulator::new(ms(100), 100);
    let mut jittery = Accumulator::new(ms(100), 100);
    let steady_steps: u32 = (0..60).map(|_| steady.advance(ms(50))).sum();
    let jitter = [10, 90, 33, 17, 50, 100, 0, 200];
    let mut elapsed = 0;
    let mut jittery_steps = 0;
    for &frame in jitter.iter().cycle() {
        if elapsed + frame > 3000 {
            break;
        }
        elapsed += frame;
        jittery_steps += jittery.advance(ms(frame));
    }
    jittery_steps += jittery.advance(ms(3000 - elapsed));
    assert_eq!(steady_steps, 30);
    assert_eq!(jittery_steps, 30, "3 s is 30 steps, however it's sliced");
}

#[test]
fn falling_far_behind_is_capped() {
    let mut acc = Accumulator::new(ms(100), 5);
    assert_eq!(acc.advance(ms(60_030)), 5, "at most 5 steps at once");
    assert_eq!(acc.advance(ms(70)), 1, "the 30 ms partial step was kept");
}

#[tokio::test(start_paused = true)]
async fn ticks_until_told_to_stop() {
    let (stop_tx, stop_rx) = watch::channel(false);
    let counter = tokio::spawn(count_ticks(ms(250), stop_rx));
    sleep(ms(1_100)).await; // ticks at 250, 500, 750, 1000
    stop_tx.send(true).unwrap();
    assert_eq!(counter.await.unwrap(), 4);
}

#[tokio::test(start_paused = true)]
async fn stops_when_the_sender_is_dropped() {
    let (stop_tx, stop_rx) = watch::channel(false);
    let counter = tokio::spawn(count_ticks(ms(100), stop_rx));
    sleep(ms(350)).await;
    drop(stop_tx);
    assert_eq!(counter.await.unwrap(), 3);
}

#[tokio::test(start_paused = true)]
async fn a_false_alarm_doesnt_stop_it() {
    let (stop_tx, stop_rx) = watch::channel(false);
    let counter = tokio::spawn(count_ticks(ms(100), stop_rx));
    sleep(ms(150)).await;
    stop_tx.send(false).unwrap(); // changed, but not to `true`
    sleep(ms(100)).await;
    stop_tx.send(true).unwrap();
    assert_eq!(counter.await.unwrap(), 2);
}

#[tokio::test(start_paused = true)]
async fn speed_changes_and_pauses() {
    let (rates, rx) = mpsc::channel(8);
    let sim = tokio::spawn(run_with_speed(ms(100), rx));
    sleep(ms(1_000)).await; // starts paused: nothing
    rates.send(1).await.unwrap();
    sleep(ms(350)).await; // 3 steps at 1
    rates.send(4).await.unwrap();
    sleep(ms(250)).await; // 2 steps at 4
    rates.send(0).await.unwrap();
    sleep(ms(5_000)).await; // paused again
    drop(rates);
    assert_eq!(sim.await.unwrap(), 3 + 8);
}
