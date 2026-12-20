//! # Chapter 1 drills
//!
//! Each `dNN_*.rs` module is one drill, paired with `tests/dNN_*.rs`.
//! Read the module docs, replace every `todo!()`, and run that drill's tests:
//!
//! ```text
//! cargo test -p ch01-drills --test d01_units
//! ```
//!
//! Everything compiles as delivered. Tests fail at runtime on `todo!()`
//! until you implement them.

// Stubs have unused parameters until you implement them. Delete these
// allows once you've finished the chapter and see what clippy says.
#![allow(unused_variables, unused_imports, dead_code)]

pub mod d01_units;
pub mod d02_commodity;
pub mod d03_probe;
pub mod d04_coords;
pub mod d05_modules;
