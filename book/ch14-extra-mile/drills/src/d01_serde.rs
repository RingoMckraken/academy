//! # Drill 1: serde attributes
//!
//! Every type below already derives `Serialize` and `Deserialize`, so it
//! compiles and serde writes *something*. The tests want a specific
//! format. Add `#[serde(...)]` attributes until they pass; write code
//! only where it says `todo!()`.
//!
//! Attributes you'll need (look them up at <https://serde.rs/attributes.html>):
//! `rename_all`, `rename`, `default`, `skip_serializing_if`,
//! `deny_unknown_fields`, `tag`, `transparent`.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// A cargo manifest, as another program writes it:
///
/// ```json
/// { "shipName": "Kestrel", "maxTonnes": 40, "items": [...], "priority": true }
/// ```
///
/// `captain` is left out when there isn't one, `items` may be missing
/// from the input (meaning none), and unknown keys are an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub ship_name: String,
    pub max_tonnes: u32,
    pub captain: Option<String>,
    pub items: Vec<Item>,
    /// Written `"priority"`.
    pub is_priority: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub qty: u32,
}

/// Written `{"type": "docked", "at": 3}`, `{"type": "destroyed"}`...
/// Serde's default is `{"Docked": {"at": 3}}` and `"Destroyed"`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ShipEvent {
    Docked { at: u32 },
    Departed { from: u32, to: u32 },
    Destroyed,
}

/// Written as just the number: `120`, not `{"amount": 120}`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Credits {
    pub amount: u64,
}

/// A timer whose `Duration` is written as whole milliseconds:
/// `{"name": "autosave", "every": 1500}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Timer {
    pub name: String,
    // `with` makes serde call `duration_ms::serialize` and
    // `duration_ms::deserialize` for this field. You write those.
    #[serde(with = "duration_ms")]
    pub every: Duration,
}

pub mod duration_ms {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serializer};

    /// Write the duration as a `u64` of milliseconds. A duration with more
    /// milliseconds than fit in a `u64` is an error
    /// (`serde::ser::Error::custom`), not a wrong number.
    pub fn serialize<S: Serializer>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
        todo!()
    }

    /// Read a `u64` of milliseconds. Hint: `u64::deserialize(deserializer)`
    /// reads the number in whatever format is being parsed.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
        todo!()
    }
}

/// Parse a manifest from JSON, with serde_json's message on failure.
pub fn manifest_from_json(text: &str) -> Result<Manifest, String> {
    todo!()
}

/// Parse a manifest from TOML, with the toml crate's message on failure.
pub fn manifest_from_toml(text: &str) -> Result<Manifest, String> {
    todo!()
}
