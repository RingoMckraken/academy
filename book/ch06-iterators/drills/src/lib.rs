//! # Chapter 6 drills: iterators, closures and collections
//!
//! Each `dNN_*.rs` module pairs with `tests/dNN_*.rs`. Run one drill at a time:
//!
//! ```text
//! cargo test -p ch06-drills --test d01_adapters
//! ```
//!
//! Everything compiles as delivered. Tests fail at runtime on `todo!()`
//! until you implement them.

#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub mod d01_adapters;
pub mod d02_closures;
pub mod d03_collections;
pub mod d04_custom_iterators;
pub mod d05_collect;
