// Stubs leave parameters unused (and `clippy::ptr_arg` can't see that
// d03's `run` will push to its `&mut Vec`).
#![allow(
    unused_variables,
    unused_imports,
    unused_mut,
    dead_code,
    unreachable_code,
    clippy::ptr_arg
)]
//! # Chapter 11 drills: terminal UI architecture
//!
//! Each `dNN_*.rs` module pairs with `tests/dNN_*.rs`. Everything compiles
//! as delivered; the tests fail on `todo!()` until you fill the bodies in.
//!
//! - `d01_layout`: splitting areas with `Layout`, `Constraint` and `Flex`.
//! - `d02_widgets`: your own `Widget` and `StatefulWidget`.
//! - `d03_elm`: model, messages, a pure `update`, and effects as data.
//! - `d04_focus`: a component tree with a focus ring and bubbling output.
//! - `d05_event_loop`: merging sources and pacing frames (tokio, paused clock).
//!
//! Run one at a time: `cargo test -p ch11-drills --test d01_layout`.

pub mod d01_layout;
pub mod d02_widgets;
pub mod d03_elm;
pub mod d04_focus;
pub mod d05_event_loop;
