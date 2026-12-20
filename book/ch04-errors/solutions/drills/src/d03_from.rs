//! # Drill 3: `From` and `?` (reference solution)

use std::error::Error;
use std::fmt;
use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigError {
    MissingKey(&'static str),
    BadLine(String),
    Int(ParseIntError),
    Float(ParseFloatError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingKey(key) => write!(f, "missing key `{key}`"),
            ConfigError::BadLine(line) => write!(f, "expected `key = value`, got `{line}`"),
            ConfigError::Int(_) => write!(f, "invalid integer"),
            ConfigError::Float(_) => write!(f, "invalid number"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Int(e) => Some(e),
            ConfigError::Float(e) => Some(e),
            _ => None,
        }
    }
}

// A tuple variant is a function, so `ConfigError::Int` alone would do in a
// `map_err`. In a `From` impl, call it.
impl From<ParseIntError> for ConfigError {
    fn from(err: ParseIntError) -> ConfigError {
        ConfigError::Int(err)
    }
}

impl From<ParseFloatError> for ConfigError {
    fn from(err: ParseFloatError) -> ConfigError {
        ConfigError::Float(err)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EngineConfig {
    pub name: String,
    pub fuel: u32,
    pub burn_rate: f64,
}

// Collect into Options first, then turn each missing one into an error with
// `ok_or`. Notice the From tradeoff: a bad `fuel` reports "invalid integer",
// and nothing says it was `fuel`. To fix that you'd add a variant with the
// key (`BadValue { key, source }`) and use map_err, giving up the
// automatic conversion. Chapter 4's README discusses which to choose.
pub fn parse_config(text: &str) -> Result<EngineConfig, ConfigError> {
    let mut name = None;
    let mut fuel = None;
    let mut burn_rate = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(ConfigError::BadLine(line.to_string()));
        };
        let value = value.trim();
        match key.trim() {
            "name" => name = Some(value.to_string()),
            "fuel" => fuel = Some(value.parse()?), // ParseIntError -> ConfigError
            "burn_rate" => burn_rate = Some(value.parse()?), // ParseFloatError -> ConfigError
            _ => {}
        }
    }
    Ok(EngineConfig {
        name: name.ok_or(ConfigError::MissingKey("name"))?,
        fuel: fuel.ok_or(ConfigError::MissingKey("fuel"))?,
        burn_rate: burn_rate.ok_or(ConfigError::MissingKey("burn_rate"))?,
    })
}

pub fn endurance(text: &str) -> Result<u32, Box<dyn Error>> {
    let config = parse_config(text)?; // ConfigError -> Box<dyn Error>
    if config.burn_rate <= 0.0 {
        return Err("burn_rate must be positive".into()); // &str -> Box<dyn Error>
    }
    // `as` from f64 to u32 saturates (and NaN becomes 0), so this can't wrap.
    Ok((f64::from(config.fuel) / config.burn_rate).floor() as u32)
}
