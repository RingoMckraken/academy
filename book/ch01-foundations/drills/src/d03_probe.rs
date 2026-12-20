//! # Drill 3: data-carrying enums and state machines
//!
//! This is where Rust enums stop looking like Java enums. Each variant can
//! carry its own fields, so a value is *either* docked (with a port) *or*
//! travelling (with a destination and a countdown) *or* derelict. There's no
//! need for a nullable `destination` field that's only meaningful sometimes.
//! In Java you'd reach for a sealed interface plus records. In Go you'd
//! use an interface and a type switch that the compiler won't check for you.
//!
//! The methods take `&mut self` because they change the probe in place.
//! Chapter 2 explains why that matters. For now, `&mut self` means "I may
//! modify this" and `&self` means "read-only".
//!
//! Run: `cargo test -p ch01-drills --test d03_probe`

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Docked { port: u32 },
    Travelling { destination: u32, ticks_left: u32 },
    Derelict,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub name: String,
    pub status: Status,
    pub hull: u8,
}

impl Probe {
    /// An *associated constant*, like a `static final` field in Java.
    pub const MAX_HULL: u8 = 100;

    /// A new probe, docked at `port`, at full hull.
    ///
    /// Rust has no constructors. `new` is just a convention for an
    /// associated function that returns `Self`. `name` arrives borrowed
    /// (`&str`) and the struct needs to own it (`String`), so convert it.
    pub fn new(name: &str, port: u32) -> Probe {
        todo!()
    }

    /// Start travelling. Only succeeds if the probe is docked, `ticks > 0`,
    /// and `destination` is not the port it's already at. On success, switch
    /// to `Travelling` and return `true`. Otherwise change nothing and
    /// return `false`.
    ///
    /// (Returning `bool` for "it failed" is weak. Chapter 3 replaces it with
    /// `Result` and an error enum. For now, notice that it's weak.)
    ///
    /// Hint: match guards (`Status::Docked { port } if port != destination => ...`).
    pub fn launch(&mut self, destination: u32, ticks: u32) -> bool {
        todo!()
    }

    /// Advance one tick of time:
    /// - Travelling with more than 1 tick left: decrement `ticks_left`.
    /// - Travelling with 1 tick left: arrive, becoming `Docked` at the destination.
    /// - Docked or Derelict: nothing happens.
    pub fn tick(&mut self) {
        todo!()
    }

    /// Reduce hull by `amount` without underflowing. If the hull reaches 0,
    /// the probe becomes `Derelict`, wherever it was.
    pub fn take_damage(&mut self, amount: u8) {
        todo!()
    }

    /// Repair by `amount`, capped at `MAX_HULL`. Repairs only happen while
    /// docked. A travelling or derelict probe is unchanged.
    pub fn repair(&mut self, amount: u8) {
        todo!()
    }

    /// Human-readable status:
    /// - `"Kepler is docked at port 3"`
    /// - `"Kepler is en route to port 7 (2 ticks left)"`, or `(1 tick left)` when singular
    /// - `"Kepler is derelict"`
    ///
    /// Use `format!`. It works like `String.format`, with `{}` placeholders,
    /// and can capture variables directly: `format!("{name} has {n}")`.
    pub fn describe(&self) -> String {
        todo!()
    }
}
