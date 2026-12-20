//! # Drill 1: an error type by hand (reference solution)
//!
//! This is everything `#[derive(thiserror::Error)]` writes for you. Drill 4
//! replaces it with attributes.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SensorError {
    Offline { id: u32 },
    OutOfRange { value: i64, max: i64 },
}

impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SensorError::Offline { id } => write!(f, "sensor {id} is offline"),
            SensorError::OutOfRange { value, max } => {
                write!(f, "reading {value} is out of range (max {max})")
            }
        }
    }
}

impl Error for SensorError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingError {
    pub line: usize,
    pub cause: ParseIntError,
}

impl fmt::Display for ReadingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad reading on line {}", self.line)
    }
}

impl Error for ReadingError {
    // `&self.cause` is `&ParseIntError`. It coerces to `&dyn Error` because
    // ParseIntError implements Error. The `'static` in the signature is about
    // the *type* (no borrowed data inside it), not about how long the
    // reference lives. Chapter 7 covers this.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

pub fn parse_readings(text: &str) -> Result<Vec<i64>, ReadingError> {
    let mut readings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let value = line.parse().map_err(|cause| ReadingError {
            line: index + 1,
            cause,
        })?;
        readings.push(value);
    }
    Ok(readings)
}

pub fn check_reading(value: i64, max: i64) -> Result<i64, SensorError> {
    if value > max || value < -max {
        return Err(SensorError::OutOfRange { value, max });
    }
    Ok(value)
}
