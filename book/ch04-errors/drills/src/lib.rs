//! # Chapter 4 drills: error handling
//!
//! Each `dNN_*.rs` module pairs with `tests/dNN_*.rs`. Run one drill at a time:
//!
//! ```text
//! cargo test -p ch04-drills --test d01_by_hand
//! ```
//!
//! Everything compiles as delivered. Tests fail at runtime on `todo!()`
//! until you implement them.

#![allow(unused_variables, unused_imports, dead_code)]

pub mod d01_by_hand;
pub mod d02_report;
pub mod d03_from;
pub mod d04_thiserror;
pub mod d05_anyhow;
