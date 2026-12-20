//! # Chapter 3 drills: patterns, Option, Result
//!
//! Each `dNN_*.rs` module pairs with `tests/dNN_*.rs`. Run one drill at a time:
//!
//! ```text
//! cargo test -p ch03-drills --test d01_patterns
//! ```
//!
//! Everything compiles as delivered. Tests fail at runtime on `todo!()`
//! until you implement them.

#![allow(unused_variables, dead_code)]

pub mod d01_patterns;
pub mod d02_slice_patterns;
pub mod d03_option;
pub mod d04_result;
pub mod d05_docking;
