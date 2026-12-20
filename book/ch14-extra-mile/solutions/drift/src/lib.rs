//! Drift: a terminal space-trading sim.
//!
//! `forbid(unsafe_code)` since Chapter 13: Drift has no `unsafe` and never
//! needed any. Unlike `deny`, `forbid` can't be overridden further down
//! with an `allow`, so the promise holds for the whole crate.
#![forbid(unsafe_code)]

pub mod app;
pub mod cli;
pub mod command;
pub mod config;
pub mod domain;
pub mod error;
pub mod export;
pub mod galaxy;
pub mod journal;
pub mod keymap;
mod macros;
pub mod orders;
pub mod ring_buffer;
pub mod rng;
pub mod routing;
pub mod scenario;
pub mod sim;
pub mod store;
pub mod ui;
