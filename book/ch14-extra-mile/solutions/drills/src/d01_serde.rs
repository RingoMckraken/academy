//! # Drill 1: serde attributes
//!
//! Derive gets you a format that mirrors the Rust types exactly. The
//! attributes bend it to the format you actually want, without writing
//! any serialization code.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// A cargo manifest, as another program writes it: camelCase keys,
/// optional fields left out, and a list that may be missing.
//
// `rename_all`: field `ship_name` is the key `shipName`.
// `deny_unknown_fields`: a key we don't know is an error, not ignored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    pub ship_name: String,
    pub max_tonnes: u32,
    /// Left out of the output when `None`, and allowed to be missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captain: Option<String>,
    /// Missing means empty.
    #[serde(default)]
    pub items: Vec<Item>,
    /// Written `"priority"` whatever the Rust name.
    #[serde(rename = "priority")]
    pub is_priority: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub name: String,
    pub qty: u32,
}

/// `{"type": "docked", "at": 3}` rather than serde's default
/// `{"Docked": {"at": 3}}`. The tag lives *inside* the object, which is
/// what most JSON APIs do.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ShipEvent {
    Docked { at: u32 },
    Departed { from: u32, to: u32 },
    Destroyed,
}

/// A wrapper that's just a number in the file: `120`, not
/// `{"amount": 120}`. (A tuple newtype like `struct Credits(u64)` is
/// already written as its inner value; a struct with a named field needs
/// `transparent`.)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Credits {
    pub amount: u64,
}

/// A timer with a `Duration` written as whole milliseconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Timer {
    pub name: String,
    #[serde(with = "duration_ms")]
    pub every: Duration,
}

/// `#[serde(with = "duration_ms")]` calls these two functions instead of
/// `Duration`'s own (de)serialization, which writes
/// `{"secs": 1, "nanos": 500000000}`.
pub mod duration_ms {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
        // A Duration can hold more milliseconds than a u64. Refuse rather
        // than write a wrong number.
        let ms = u64::try_from(duration.as_millis())
            .map_err(|_| serde::ser::Error::custom("duration too long"))?;
        serializer.serialize_u64(ms)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
        // Deserialize the plain number, then convert: the usual shape of a
        // `with` module. Any format's number works, JSON's or TOML's.
        let ms = u64::deserialize(deserializer)?;
        Ok(Duration::from_millis(ms))
    }
}

/// Parse a manifest from JSON, with serde_json's message on failure.
pub fn manifest_from_json(text: &str) -> Result<Manifest, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}

/// The same `Manifest` type, from TOML. Serde's derive is
/// format-independent: one set of attributes, every format.
pub fn manifest_from_toml(text: &str) -> Result<Manifest, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}
