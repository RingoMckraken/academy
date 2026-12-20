use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at};

#[derive(Debug, Clone)]
pub struct Accumulator {
    step: Duration,
    max_steps: u32,
    pending: Duration,
}

impl Accumulator {
    pub fn new(step: Duration, max_steps: u32) -> Accumulator {
        Accumulator {
            step,
            max_steps,
            pending: Duration::ZERO,
        }
    }

    // `Duration` has no `%`, so divide in nanoseconds. `u128` because
    // `as_nanos` returns one (a u64 of nanoseconds only covers 584 years,
    // which is plenty, but the API is u128).
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        let pending = self.pending + elapsed;
        let step = self.step.as_nanos().max(1);
        let whole = pending.as_nanos() / step;
        let remainder = Duration::from_nanos((pending.as_nanos() % step) as u64);
        if whole > u128::from(self.max_steps) {
            // Capped: drop the excess, keep only the partial step.
            self.pending = remainder;
            return self.max_steps;
        }
        self.pending = remainder;
        whole as u32
    }

    pub fn progress(&self) -> f64 {
        self.pending.as_secs_f64() / self.step.as_secs_f64()
    }
}

pub async fn count_ticks(period: Duration, mut stop: watch::Receiver<bool>) -> u64 {
    let mut timer = interval_at(Instant::now() + period, period);
    let mut ticks = 0;
    loop {
        tokio::select! {
            _ = timer.tick() => ticks += 1,
            changed = stop.changed() => {
                if changed.is_err() || *stop.borrow() {
                    return ticks;
                }
            }
        }
    }
}

fn timer(period: Duration) -> Interval {
    let mut timer = interval_at(Instant::now() + period, period);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    timer
}

pub async fn run_with_speed(period: Duration, mut rates: mpsc::Receiver<u64>) -> u64 {
    let mut timer = timer(period);
    let mut rate = 0;
    let mut total = 0;
    loop {
        tokio::select! {
            // When `rate == 0` this branch is disabled: the timer isn't
            // polled at all, so a paused simulation costs nothing.
            _ = timer.tick(), if rate > 0 => total += rate,
            message = rates.recv() => match message {
                Some(new_rate) => {
                    rate = new_rate;
                    timer = self::timer(period);
                }
                None => return total,
            },
        }
    }
}
