//! # Drill 1: defining and implementing traits (reference solution)
//!
//! ```compile_fail
//! // std's trait, std's type: E0117
//! impl std::fmt::Display for Vec<u8> {
//!     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { Ok(()) }
//! }
//! ```

pub trait Sensor {
    fn name(&self) -> String;
    fn read(&mut self) -> f64;

    // A default method can call the trait's required methods. It's written
    // once here, and every implementor gets it.
    fn average(&mut self, n: u32) -> Option<f64> {
        if n == 0 {
            return None;
        }
        let mut total = 0.0;
        for _ in 0..n {
            total += self.read();
        }
        Some(total / f64::from(n))
    }
}

pub struct Thermometer {
    pub celsius: f64,
}

pub struct Counter {
    pub count: u32,
}

pub struct Faulty {
    pub id: u32,
}

impl Sensor for Thermometer {
    fn name(&self) -> String {
        "thermometer".to_string()
    }
    fn read(&mut self) -> f64 {
        self.celsius
    }
}

impl Sensor for Counter {
    fn name(&self) -> String {
        "counter".to_string()
    }
    fn read(&mut self) -> f64 {
        self.count += 1;
        f64::from(self.count)
    }
}

impl Sensor for Faulty {
    fn name(&self) -> String {
        format!("faulty {}", self.id)
    }
    fn read(&mut self) -> f64 {
        f64::NAN
    }
    // Overriding a default method: same signature, new body.
    fn average(&mut self, _n: u32) -> Option<f64> {
        None
    }
}

pub trait Summary {
    fn summary(&mut self) -> String;
}

impl<S: Sensor> Summary for S {
    fn summary(&mut self) -> String {
        let reading = self.read();
        format!("{}: {reading:.1}", self.name())
    }
}

// A strict `>` keeps the earliest of equal readings. NaN is skipped
// explicitly: f64 is only PartialOrd, because NaN compares false with everything.
pub fn hottest<S: Sensor>(sensors: &mut [S]) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (index, sensor) in sensors.iter_mut().enumerate() {
        let reading = sensor.read();
        if reading.is_nan() {
            continue;
        }
        if best.is_none_or(|(_, top)| reading > top) {
            best = Some((index, reading));
        }
    }
    best.map(|(index, _)| index)
}
