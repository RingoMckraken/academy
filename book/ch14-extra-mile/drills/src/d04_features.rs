//! # Drill 4: cargo features and conditional compilation
//!
//! This crate has one feature, `metric` (see its Cargo.toml). Run the
//! tests both ways:
//!
//! ```text
//! cargo test -p ch14-drills --test d04_features
//! cargo test -p ch14-drills --test d04_features --features metric
//! ```
//!
//! Two tools, and they're not interchangeable:
//!
//! - `cfg!(...)` is an *expression*, `true` or `false`. Both branches
//!   are compiled (and must type-check); the optimizer drops the dead one.
//! - `#[cfg(...)]` on an *item* removes it from the program entirely, as
//!   if it were never written. Code that names it only compiles when the
//!   condition holds too.

/// Kilometres in one light year. Only exists with the `metric` feature:
/// without it, the name isn't defined at all.
#[cfg(feature = "metric")]
pub const KM_PER_LY: f64 = 9.4607e12;

/// `"km"` with the `metric` feature, `"ly"` without. One expression.
pub fn distance_unit() -> &'static str {
    todo!()
}

/// A distance in light years, written in the build's unit, with
/// `{:.1}` or `{:.3e}`: `"4.2 ly"` without `metric`, `"3.973e13 km"` with
/// it.
///
/// Try writing it with `cfg!` first, using `KM_PER_LY`, and build
/// *without* the feature. Then see why it needs two `#[cfg]` versions.
pub fn format_distance(ly: f64) -> String {
    todo!()
}

/// What this binary was built from, for `--version` output and bug
/// reports.
#[derive(Debug, Clone, PartialEq)]
pub struct BuildInfo {
    /// From Cargo.toml, read at compile time (look at `env!` and the
    /// variables Cargo sets for every crate it builds).
    pub version: &'static str,
    /// Whether debug assertions are on: true in `cargo build`, false in
    /// `cargo build --release`. There's a `cfg` for it.
    pub debug: bool,
    /// The features turned on, in a fixed order.
    pub features: Vec<&'static str>,
}

pub fn build_info() -> BuildInfo {
    todo!()
}

/// `"freight 0.1.0 (debug, features: metric)"`, or
/// `"freight 0.1.0 (release, no features)"`.
pub fn version_line(name: &str, info: &BuildInfo) -> String {
    todo!()
}
