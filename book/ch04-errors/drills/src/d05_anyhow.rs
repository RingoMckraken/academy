//! # Drill 5: `anyhow` at the application boundary
//!
//! `thiserror` is for errors that callers *match on*: library and domain
//! code. `anyhow` is for the top of the program, where errors are only
//! reported. `anyhow::Error` wraps any error, and `.context("...")` adds a
//! layer of "what were we doing" on top.
//!
//! | Tool | Use |
//! |------|-----|
//! | `anyhow::Result<T>` | alias for `Result<T, anyhow::Error>` |
//! | `.context("msg")` / `.with_context(\|\| format!(..))` | wrap an error (or a `None`!) with a message |
//! | `bail!("msg {x}")` | `return Err(anyhow!("msg {x}"))` |
//! | `ensure!(cond, "msg")` | `if !cond { bail!("msg") }` |
//! | `format!("{err:#}")` | the whole chain on one line: `outer: middle: root` |
//! | `err.downcast_ref::<T>()` | get the concrete error back |
//!
//! Run: `cargo test -p ch04-drills --test d05_anyhow`

use std::collections::HashMap;

use anyhow::{Context, Result};

/// A saved pilot profile: `name`, `credits` and `ship` lines, each `key: value`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub credits: u64,
    pub ship: String,
}

/// Parse a profile from `key: value` lines (blank lines skipped, keys and
/// values trimmed). Errors, with these **exact** messages:
///
/// - a non-blank line without `:` → `bail!` with `line <n> has no ':'` (1-based)
/// - missing key → `missing '<key>'` (use `.with_context` on the `Option`
///   from `HashMap::get`, because `Context` works on `Option` too)
/// - `credits` doesn't parse → the `ParseIntError`, with the context
///   `credits must be a whole number, got '<value>'`
/// - `name` is empty → `ensure!` with `name must not be empty`
///
/// Check keys in the order name, credits, ship.
pub fn parse_profile(text: &str) -> Result<Profile> {
    todo!()
}

/// Load a profile from a "file". Here, a map from path to contents stands in
/// for the filesystem, so the test needs no real files.
///
/// - a missing path → `no such file: <path>`
/// - a parse failure → keep the parse error, with the context
///   `could not load profile from <path>`
pub fn load_profile(files: &HashMap<&str, &str>, path: &str) -> Result<Profile> {
    todo!()
}
