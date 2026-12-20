//! # Chapter 5 drills: traits and generics
//!
//! Each `dNN_*.rs` module pairs with `tests/dNN_*.rs`. Run one drill at a time:
//!
//! ```text
//! cargo test -p ch05-drills --test d01_traits
//! ```
//!
//! Everything compiles as delivered. Tests fail at runtime on `todo!()`
//! until you implement them.

#![allow(unused_variables, unused_imports, dead_code)]

pub mod d01_traits;
pub mod d02_generics;
pub mod d03_dyn;
pub mod d04_conversions;
pub mod d05_operators;
