// Copy of book/ch14-extra-mile/drills/tests/d05_timestep.rs, run against the solution crate.
use std::time::Duration;

use ch14_drills_solution::d05_timestep::{
    Body, FixedStep, lerp, simulate_fixed, simulate_variable,
};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn whole_steps_run_and_the_rest_carries_over() {
    let mut clock = FixedStep::new(ms(10), 100);
    assert_eq!(clock.update(ms(25)), 2);
    assert!(
        (clock.alpha() - 0.5).abs() < 1e-9,
        "5ms of a 10ms step left"
    );
    assert_eq!(clock.update(ms(5)), 1, "the leftover counts");
    assert!(clock.alpha().abs() < 1e-9);
}

#[test]
fn short_frames_accumulate() {
    let mut clock = FixedStep::new(ms(10), 100);
    let steps: Vec<u32> = (0..7).map(|_| clock.update(ms(3))).collect();
    assert_eq!(steps, [0, 0, 0, 1, 0, 0, 1]);
}

#[test]
fn an_exact_step_runs_once() {
    let mut clock = FixedStep::new(ms(16), 100);
    assert_eq!(clock.update(ms(16)), 1);
    assert_eq!(clock.update(Duration::ZERO), 0);
}

#[test]
fn a_huge_frame_is_capped_and_the_backlog_dropped() {
    let mut clock = FixedStep::new(ms(10), 5);
    // The game was suspended for a second: 100 steps are due.
    assert_eq!(clock.update(ms(1_003)), 5);
    // The rest of the backlog is gone, apart from the part-step.
    assert!(
        (clock.alpha() - 0.3).abs() < 1e-9,
        "alpha was {}",
        clock.alpha()
    );
    assert_eq!(clock.update(ms(10)), 1);
}

#[test]
fn alpha_stays_below_one() {
    let mut clock = FixedStep::new(ms(7), 1_000);
    for frame in [1, 13, 6, 7, 20, 3] {
        clock.update(ms(frame));
        assert!((0.0..1.0).contains(&clock.alpha()), "{}", clock.alpha());
    }
}

#[test]
fn lerp_goes_from_a_to_b() {
    assert_eq!(lerp(10.0, 20.0, 0.0), 10.0);
    assert_eq!(lerp(10.0, 20.0, 1.0), 20.0);
    assert_eq!(lerp(10.0, 20.0, 0.25), 12.5);
    assert_eq!(lerp(5.0, -5.0, 0.5), 0.0);
}

/// One second of play, split into frames two different ways.
fn smooth() -> Vec<Duration> {
    vec![ms(10); 100]
}

/// Uneven frames, including a zero-length one: 100ms per six frames.
fn jittery() -> Vec<Duration> {
    [3, 17, 10, 30, 0, 40]
        .into_iter()
        .cycle()
        .take(60)
        .map(ms)
        .collect()
}

const START: Body = Body {
    position: 0.0,
    velocity: 10.0,
};

#[test]
fn the_two_frame_patterns_cover_the_same_time() {
    let total = |frames: &[Duration]| frames.iter().sum::<Duration>();
    assert_eq!(total(&smooth()), ms(1_000));
    assert_eq!(total(&jittery()), ms(1_000));
}

#[test]
fn a_variable_step_gives_different_answers_for_the_same_time() {
    // This is the problem: same play time, same inputs, different result.
    let a = simulate_variable(START, &smooth());
    let b = simulate_variable(START, &jittery());
    assert_ne!(a, b);
}

#[test]
fn a_fixed_step_gives_the_same_answer_bit_for_bit() {
    let a = simulate_fixed(START, &smooth(), ms(10));
    let b = simulate_fixed(START, &jittery(), ms(10));
    assert_eq!(a, b, "exactly equal, not just close");
    assert!(a.position > 0.0 && a.velocity < START.velocity, "{a:?}");
}

#[test]
fn a_fixed_step_matches_stepping_by_hand() {
    let mut by_hand = START;
    for _ in 0..100 {
        by_hand = ch14_drills_solution::d05_timestep::integrate(by_hand, 0.01);
    }
    assert_eq!(simulate_fixed(START, &jittery(), ms(10)), by_hand);
}
