// Stubs leave parameters unused (and `clippy::ptr_arg` can't see that
// d02's `report_into` will push to its `&mut String`).
#![allow(
    unused_variables,
    unused_imports,
    unused_mut,
    dead_code,
    unreachable_code,
    clippy::ptr_arg
)]
//! # Chapter 13 drills: macros, performance and data-oriented design
//!
//! Each `dNN_*.rs` module pairs with `tests/dNN_*.rs`. Everything compiles
//! as delivered; the tests fail on `todo!()` until you fill the bodies in.
//!
//! - `d01_macros`: `macro_rules!` with repetition, recursion and hygiene.
//! - `d02_alloc`: everyday jobs within a budget of heap allocations.
//! - `d03_layout`: one fleet as an array of structs and as a struct of
//!   arrays (`cargo bench -p ch13-drills` compares them).
//! - `d04_ecs`: entities, components and systems, with generational ids.
//! - `d05_unsafe`: raw pointers, `MaybeUninit`, and `// SAFETY:` comments.

pub mod d01_macros;
pub mod d02_alloc;
pub mod d03_layout;
pub mod d04_ecs;
pub mod d05_unsafe;
