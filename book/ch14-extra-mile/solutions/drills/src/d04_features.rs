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

/// `"km"` with the `metric` feature, `"ly"` without. One expression,
/// both branches compiled.
pub fn distance_unit() -> &'static str {
    if cfg!(feature = "metric") { "km" } else { "ly" }
}

/// A distance in light years, written in the build's unit:
/// `"4.2 ly"` without `metric`, `"3.973e13 km"` with it.
///
/// Two versions, and only one exists in any build. `cfg!` couldn't do
/// this: the metric branch names `KM_PER_LY`, which a non-metric build
/// doesn't have.
#[cfg(feature = "metric")]
pub fn format_distance(ly: f64) -> String {
    format!("{:.3e} km", ly * KM_PER_LY)
}

#[cfg(not(feature = "metric"))]
pub fn format_distance(ly: f64) -> String {
    format!("{ly:.1} ly")
}

/// What this binary was built from, for `--version` output and bug
/// reports.
#[derive(Debug, Clone, PartialEq)]
pub struct BuildInfo {
    /// From Cargo.toml, at compile time.
    pub version: &'static str,
    /// Whether debug assertions are on: true in `cargo build`, false in
    /// `cargo build --release` (unless a profile says otherwise).
    pub debug: bool,
    /// The features turned on, in a fixed order.
    pub features: Vec<&'static str>,
}

pub fn build_info() -> BuildInfo {
    let mut features = Vec::new();
    if cfg!(feature = "metric") {
        features.push("metric");
    }
    BuildInfo {
        // `env!` reads an environment variable *at compile time*. Cargo
        // sets CARGO_PKG_VERSION (and others) for every crate it builds.
        version: env!("CARGO_PKG_VERSION"),
        debug: cfg!(debug_assertions),
        features,
    }
}

/// `"freight 0.1.0 (debug, features: metric)"`, or
/// `"freight 0.1.0 (release, no features)"`.
pub fn version_line(name: &str, info: &BuildInfo) -> String {
    let profile = if info.debug { "debug" } else { "release" };
    let features = if info.features.is_empty() {
        "no features".to_string()
    } else {
        format!("features: {}", info.features.join(", "))
    };
    format!("{name} {} ({profile}, {features})", info.version)
}
