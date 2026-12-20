// Stubs leave parameters unused until you fill them in.
#![allow(
    unused_variables,
    unused_imports,
    unused_mut,
    dead_code,
    unreachable_code
)]
//! # Chapter 14 drills: going the extra mile
//!
//! Each `dNN_*.rs` module pairs with `tests/dNN_*.rs`. Everything compiles
//! as delivered; the tests fail (on `todo!()`, or on a format that isn't
//! right yet) until you finish the drill.
//!
//! - `d01_serde`: bending a derived format with `#[serde(...)]`.
//! - `d02_layers`: layered configuration, by hand.
//! - `d03_clap`: a command line from types and attributes.
//! - `d04_features`: cargo features, `cfg!` and `#[cfg]`.
//! - `d05_timestep`: the fixed-timestep game loop.

pub mod d01_serde;
pub mod d02_layers;
pub mod d03_clap;
pub mod d04_features;
pub mod d05_timestep;
