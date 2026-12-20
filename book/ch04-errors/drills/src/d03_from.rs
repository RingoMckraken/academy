//! # Drill 3: `From` and `?`
//!
//! `?` does more than return early. On `Err(e)` it returns
//! `Err(From::from(e))`. So if your error type implements
//! `From<ParseIntError>`, every `.parse::<u32>()?` in a function returning
//! `Result<_, YourError>` converts automatically, with no `map_err`.
//!
//! The catch: `From` sees only the inner error. It can't know *which key* was
//! being parsed. You'll feel that tradeoff in `parse_config`.
//!
//! Run: `cargo test -p ch04-drills --test d03_from`

use std::error::Error;
use std::fmt;
use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigError {
    /// A required key never appeared.
    MissingKey(&'static str),
    /// A non-blank line with no `=`. Holds the line, trimmed.
    BadLine(String),
    Int(ParseIntError),
    Float(ParseFloatError),
}

// Display and Error are written for you. This drill is about From.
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

impl From<ParseIntError> for ConfigError {
    fn from(err: ParseIntError) -> ConfigError {
        todo!()
    }
}

impl From<ParseFloatError> for ConfigError {
    fn from(err: ParseFloatError) -> ConfigError {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EngineConfig {
    pub name: String,
    pub fuel: u32,
    pub burn_rate: f64,
}

/// Parse lines of `key = value`. Keys: `name` (text), `fuel` (u32),
/// `burn_rate` (f64). All three are required, and a missing one is
/// `MissingKey("fuel")` and so on, checked in the order name, fuel,
/// burn_rate. Blank lines and lines starting with `#` are skipped. Unknown
/// keys are ignored. If a key repeats, the last value wins. Keys and values
/// are trimmed.
///
/// Use `?` directly on `.parse()`, with no `map_err`. If it doesn't compile,
/// your `From` impls aren't right yet.
pub fn parse_config(text: &str) -> Result<EngineConfig, ConfigError> {
    todo!()
}

/// How many ticks the fuel lasts: `fuel / burn_rate`, rounded down.
///
/// Returns `Box<dyn Error>`, the "any error" type. `?` works on *any*
/// error here, because the standard library has
/// `impl<E: Error> From<E> for Box<dyn Error>`. And a `&str` converts too:
/// `return Err("burn_rate must be positive".into());`
///
/// Errors: whatever `parse_config` returns, or the message
/// `"burn_rate must be positive"` if `burn_rate <= 0.0`.
pub fn endurance(text: &str) -> Result<u32, Box<dyn Error>> {
    todo!()
}
