// Stubs leave parameters unused, and the fakes in d02 have no fields yet.
#![allow(
    unused_variables,
    unused_imports,
    unused_mut,
    dead_code,
    unreachable_code
)]
//! # Chapter 12 drills: testing in depth
//!
//! Each `dNN_*.rs` module pairs with `tests/dNN_*.rs`. Everything compiles
//! as delivered; the tests fail on `todo!()` until you fill the bodies in.
//!
//! - `d01_doc_tests`: examples in documentation that run as tests
//!   (`cargo test -p ch12-drills --doc`).
//! - `d02_fakes`: hand-written fakes for a service's dependencies.
//! - `d03_properties`: proptest: properties, strategies, shrinking.
//! - `d04_snapshots`: insta snapshots, and reviewing a new one.
//! - `d05_bench`: two implementations, one property, one benchmark
//!   (`cargo bench -p ch12-drills`).

pub mod d01_doc_tests;
pub mod d02_fakes;
pub mod d03_properties;
pub mod d04_snapshots;
pub mod d05_bench;
