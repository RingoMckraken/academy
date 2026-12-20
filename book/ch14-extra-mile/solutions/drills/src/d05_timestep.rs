//! # Drill 5: the fixed timestep
//!
//! Drift ticks once per second whatever the frame rate. A real-time game
//! does the same thing much faster: the simulation advances in fixed
//! steps (say 1/60 s), and rendering happens whenever it can. This is the
//! loop every game engine has, Bevy's `FixedUpdate` included.
//!
//! ```text
//! frame:     |---16ms---|-----25ms-----|--9ms--|
//! steps:     |  1  |      2      |  1  |  0  ...   (step = 1/60 s)
//! leftover:          accumulates until it's worth a step
//! ```
//!
//! Why fixed steps? Physics integrated with a varying `dt` gives
//! different answers on different machines (or on the same machine
//! under load). With a fixed `dt`, the same inputs give the same result,
//! bit for bit. That's what makes replays, lockstep multiplayer and
//! Chapter 12's golden master possible.

use std::time::Duration;

/// Turns uneven frame times into a whole number of fixed steps.
#[derive(Debug, Clone)]
pub struct FixedStep {
    step: Duration,
    accumulator: Duration,
    max_steps: u32,
}

impl FixedStep {
    /// `max_steps`: the most steps one frame may run. See `update`.
    pub fn new(step: Duration, max_steps: u32) -> FixedStep {
        assert!(!step.is_zero(), "a zero step would never advance");
        FixedStep {
            step,
            accumulator: Duration::ZERO,
            max_steps,
        }
    }

    /// Add a frame's real elapsed time and return how many steps to run.
    /// What's left over carries to the next frame.
    ///
    /// If more than `max_steps` are due (the game was suspended, or the
    /// machine can't keep up), run `max_steps` and **drop** the rest of
    /// the backlog. Otherwise a slow frame causes more steps, which make
    /// the next frame slower, which causes more steps: the "spiral of
    /// death". The game slows down instead of freezing.
    pub fn update(&mut self, elapsed: Duration) -> u32 {
        self.accumulator += elapsed;
        let mut steps = 0;
        while self.accumulator >= self.step {
            if steps == self.max_steps {
                // Keep only the part of a step that's left, as if we'd
                // caught up exactly.
                self.accumulator = Duration::from_nanos(
                    (self.accumulator.as_nanos() % self.step.as_nanos()) as u64,
                );
                break;
            }
            self.accumulator -= self.step;
            steps += 1;
        }
        steps
    }

    /// How far into the next step we are, from 0.0 up to (not including)
    /// 1.0. The renderer draws `lerp(previous, current, alpha)` so motion
    /// stays smooth between steps.
    pub fn alpha(&self) -> f64 {
        self.accumulator.as_secs_f64() / self.step.as_secs_f64()
    }
}

/// Linear interpolation: `a` at `t = 0`, `b` at `t = 1`.
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// A ship coasting to a stop under drag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub position: f64,
    pub velocity: f64,
}

/// Drag: the ship loses this fraction of its speed per second.
pub const DRAG: f64 = 0.5;

/// One integration step of `dt` seconds.
pub fn integrate(body: Body, dt: f64) -> Body {
    let velocity = body.velocity * (1.0 - DRAG * dt);
    Body {
        position: body.position + velocity * dt,
        velocity,
    }
}

/// Given: integrate with each frame's own `dt`. The result depends on how
/// the time was split into frames.
pub fn simulate_variable(start: Body, frames: &[Duration]) -> Body {
    frames
        .iter()
        .fold(start, |body, frame| integrate(body, frame.as_secs_f64()))
}

/// Integrate in fixed steps of `step`, however the time was split into
/// frames. Run with a generous `max_steps` (1,000), so nothing is dropped.
pub fn simulate_fixed(start: Body, frames: &[Duration], step: Duration) -> Body {
    let mut clock = FixedStep::new(step, 1_000);
    let dt = step.as_secs_f64();
    let mut body = start;
    for &frame in frames {
        for _ in 0..clock.update(frame) {
            body = integrate(body, dt);
        }
    }
    body
}
