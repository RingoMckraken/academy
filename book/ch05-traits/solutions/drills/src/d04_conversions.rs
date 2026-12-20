//! # Drill 4: associated types and the conversion traits (reference solution)

use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel(u32);

pub const TANK_SIZE: u32 = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FuelError {
    Negative(i64),
    OverCapacity(i64),
    NotANumber(String),
}

impl Fuel {
    pub fn units(self) -> u32 {
        self.0
    }
}

impl TryFrom<i64> for Fuel {
    type Error = FuelError;

    fn try_from(value: i64) -> Result<Fuel, FuelError> {
        if value < 0 {
            return Err(FuelError::Negative(value));
        }
        if value > i64::from(TANK_SIZE) {
            return Err(FuelError::OverCapacity(value));
        }
        // 0..=1000 always fits in u32, so the inner try_from can't fail.
        Ok(Fuel(u32::try_from(value).expect("range-checked")))
    }
}

impl From<Fuel> for u32 {
    fn from(fuel: Fuel) -> u32 {
        fuel.0
    }
}

impl FromStr for Fuel {
    type Err = FuelError;

    fn from_str(s: &str) -> Result<Fuel, FuelError> {
        let value: i64 = s
            .trim()
            .parse()
            .map_err(|_| FuelError::NotANumber(s.to_string()))?;
        Fuel::try_from(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beacon {
    pub name: String,
}

impl Beacon {
    pub fn new(name: impl Into<String>) -> Beacon {
        Beacon { name: name.into() }
    }
}

pub fn shout<S: AsRef<str>>(text: S) -> String {
    text.as_ref().to_uppercase()
}

pub trait Scanner {
    type Reading;
    fn scan(&mut self) -> Option<Self::Reading>;
}

pub struct Countdown {
    pub from: u32,
}

pub struct Sonar {
    pub pings: Vec<String>,
}

impl Scanner for Countdown {
    type Reading = u32;
    fn scan(&mut self) -> Option<u32> {
        if self.from == 0 {
            return None;
        }
        let current = self.from;
        self.from -= 1;
        Some(current)
    }
}

impl Scanner for Sonar {
    type Reading = String;
    fn scan(&mut self) -> Option<String> {
        // `remove(0)` shifts every later element: O(n). That's fine for a
        // drill. A VecDeque (Chapter 6) pops from the front in O(1).
        if self.pings.is_empty() {
            return None;
        }
        Some(format!("PING {}", self.pings.remove(0)))
    }
}

pub fn scan_all<S: Scanner>(scanner: &mut S) -> Vec<S::Reading> {
    let mut readings = Vec::new();
    while let Some(reading) = scanner.scan() {
        readings.push(reading);
    }
    readings
}
