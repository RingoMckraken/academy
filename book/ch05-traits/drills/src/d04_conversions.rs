//! # Drill 4: associated types and the conversion traits
//!
//! The standard library's conversion traits are how Rust APIs say "I accept
//! anything that can become X":
//!
//! | Trait | Means | You get for free |
//! |-------|-------|------------------|
//! | `From<T> for U` | `U::from(t)` can't fail | `Into<U> for T`, so `t.into()` works too |
//! | `TryFrom<T> for U` | `U::try_from(t)` may fail, with `type Error` | `TryInto<U> for T` |
//! | `FromStr for U` | `U::from_str(s)`, with `type Err` | `s.parse::<U>()` |
//! | `AsRef<T>` | cheap borrow as `&T` | e.g. `String`, `&str` and `Box<str>` are all `AsRef<str>` |
//!
//! Implement `From`/`TryFrom`, never `Into`/`TryInto` directly: the blanket
//! impls give you the other direction.
//!
//! `type Error` in `TryFrom` is an **associated type**: the implementor picks
//! it, once. The last part of this drill defines a trait with one.
//!
//! Run: `cargo test -p ch05-drills --test d04_conversions`

use std::str::FromStr;

/// Fuel units: always within `0..=1000`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fuel(u32);

pub const TANK_SIZE: u32 = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FuelError {
    Negative(i64),
    OverCapacity(i64),
    /// `from_str` only: the text as given (untrimmed).
    NotANumber(String),
}

impl Fuel {
    pub fn units(self) -> u32 {
        self.0
    }
}

/// Fails with `Negative` below 0, `OverCapacity` above `TANK_SIZE`.
impl TryFrom<i64> for Fuel {
    type Error = FuelError;

    fn try_from(value: i64) -> Result<Fuel, FuelError> {
        todo!()
    }
}

/// Leaving the type is always safe.
impl From<Fuel> for u32 {
    fn from(fuel: Fuel) -> u32 {
        todo!()
    }
}

/// Trim, parse as `i64` (failure -> `NotANumber`), then reuse `try_from`.
impl FromStr for Fuel {
    type Err = FuelError;

    fn from_str(s: &str) -> Result<Fuel, FuelError> {
        todo!()
    }
}

/// A navigation beacon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beacon {
    pub name: String,
}

impl Beacon {
    /// `impl Into<String>`: callers can pass a `&str` *or* a `String`. A
    /// `String` is moved in without copying, and a `&str` is copied once.
    pub fn new(name: impl Into<String>) -> Beacon {
        todo!()
    }
}

/// Upper-cases anything string-like: `&str`, `String`, `&String`, `Box<str>`.
/// `AsRef<str>` borrows. Unlike `Into<String>`, it never takes ownership.
pub fn shout<S: AsRef<str>>(text: S) -> String {
    todo!()
}

/// A trait with an associated type. Each scanner decides what its readings
/// are. Compare with a generic `trait Scanner<R>`: with a generic parameter,
/// one type could implement `Scanner<u32>` *and* `Scanner<String>`, and
/// callers would have to say which. An associated type means one answer
/// per implementor, so it never needs spelling out. `Iterator` works the
/// same way: `type Item`.
pub trait Scanner {
    type Reading;
    fn scan(&mut self) -> Option<Self::Reading>;
}

/// Yields `from`, `from - 1`, ..., `1`, then `None` forever.
pub struct Countdown {
    pub from: u32,
}

/// Yields each `pings` entry, front to back, as `"PING <entry>"`, then `None`.
pub struct Sonar {
    pub pings: Vec<String>,
}

impl Scanner for Countdown {
    type Reading = u32;
    fn scan(&mut self) -> Option<u32> {
        todo!()
    }
}

impl Scanner for Sonar {
    type Reading = String;
    fn scan(&mut self) -> Option<String> {
        todo!()
    }
}

/// Drain a scanner. `S::Reading` names the associated type in generic code.
pub fn scan_all<S: Scanner>(scanner: &mut S) -> Vec<S::Reading> {
    todo!()
}
