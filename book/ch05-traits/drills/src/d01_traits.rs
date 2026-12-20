//! # Drill 1: defining and implementing traits
//!
//! A trait is a set of methods a type promises to have. Compared with what
//! you know:
//!
//! - **Java interfaces:** similar, but the implementation lives in a
//!   separate `impl Trait for Type` block. That block can be written *after*
//!   the type exists, even for types you didn't write (within the orphan
//!   rule below).
//! - **Go interfaces:** Go satisfies interfaces implicitly by method set.
//!   Rust requires the explicit `impl`, so a type never accidentally
//!   satisfies a trait it wasn't designed for.
//!
//! Run: `cargo test -p ch05-drills --test d01_traits`
//!
//! ## The orphan rule
//!
//! You may write `impl Trait for Type` only if *your crate* defines the
//! trait, or the type, or both. Implementing a foreign trait for a foreign
//! type is refused, so two crates can never provide conflicting impls:
//!
//! ```compile_fail
//! // std's trait, std's type: E0117
//! impl std::fmt::Display for Vec<u8> {
//!     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { Ok(()) }
//! }
//! ```
//!
//! The workaround is a newtype: `struct Bytes(Vec<u8>)` is yours, so you can
//! implement `Display` for it.

/// Anything that can be read like an instrument.
pub trait Sensor {
    /// Required: what to call this sensor.
    fn name(&self) -> String;

    /// Required: take one reading. `&mut self` because some sensors change
    /// state when read.
    fn read(&mut self) -> f64;

    /// Provided (a *default method*): the mean of `n` readings, or `None`
    /// for `n == 0`. Implementors get this for free, and may override it.
    /// Write it using only `read`.
    fn average(&mut self, n: u32) -> Option<f64> {
        todo!()
    }
}

/// Always reads `celsius`. Its name is `"thermometer"`.
pub struct Thermometer {
    pub celsius: f64,
}

/// Each read adds one to `count`, then returns the new count. So the first
/// read of a fresh counter returns `1.0`. Its name is `"counter"`.
pub struct Counter {
    pub count: u32,
}

/// A broken sensor: `read` returns `f64::NAN` and the name is
/// `"faulty <id>"`. It **overrides** `average` to always return `None`,
/// because averaging garbage gives garbage.
pub struct Faulty {
    pub id: u32,
}

impl Sensor for Thermometer {
    fn name(&self) -> String {
        todo!()
    }
    fn read(&mut self) -> f64 {
        todo!()
    }
}

impl Sensor for Counter {
    fn name(&self) -> String {
        todo!()
    }
    fn read(&mut self) -> f64 {
        todo!()
    }
}

impl Sensor for Faulty {
    fn name(&self) -> String {
        todo!()
    }
    fn read(&mut self) -> f64 {
        todo!()
    }
    // Override `average` here.
}

/// A one-line status report.
pub trait Summary {
    fn summary(&mut self) -> String;
}

/// A **blanket impl**: every type that implements `Sensor` gets `Summary`
/// automatically, including sensor types written after this line, in
/// other crates. The standard library does this a lot: for example, every
/// `T: Display` gets `ToString`, which is where `.to_string()` comes from.
///
/// Format: `"<name>: <reading to 1 decimal place>"`, e.g. `"thermometer: 21.5"`.
impl<S: Sensor> Summary for S {
    fn summary(&mut self) -> String {
        todo!()
    }
}

/// A generic function: works for a slice of *any one* sensor type. Returns
/// the index of the sensor with the highest single reading (read each once,
/// in order). Ties go to the earliest. NaN readings never win. Empty -> `None`.
///
/// `S: Sensor` is a *trait bound*: inside, you can call only `Sensor` methods
/// on the elements.
pub fn hottest<S: Sensor>(sensors: &mut [S]) -> Option<usize> {
    todo!()
}
