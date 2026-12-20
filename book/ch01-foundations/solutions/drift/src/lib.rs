//! Drift: a terminal space-trading sim.
//!
//! `lib.rs` is the root of the library crate. `main.rs` is a thin binary
//! that depends on it (`use drift::...`), exactly like any external user.
//! Keeping logic in the library is what makes it testable from `tests/`.

pub mod domain;
