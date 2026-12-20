//! # Drill 4: `Result`, `?`, and error enums
//!
//! You'll parse a tiny chart file: one named waypoint per line. This is the
//! everyday shape of Rust error handling: small error enums, `?` to propagate,
//! `map_err` to add context, and `let ... else` to bail out early.
//!
//! (Chapter 4 adds `Display`, `std::error::Error` and `thiserror`. For now,
//! the errors are plain enums compared with `==` in tests.)
//!
//! Run: `cargo test -p ch03-drills --test d04_result`

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoordError {
    /// Not exactly one comma. Holds the whole input as given.
    WrongShape(String),
    /// A part isn't an integer. Holds that part, trimmed.
    NotANumber(String),
    /// Parsed, but outside -1000..=1000. Holds the value.
    OutOfRange(i64),
}

/// Parse `"x,y"` into `(i32, i32)`. Whitespace around either part is allowed:
/// `" 3 , -4 "` -> `Ok((3, -4))`.
///
/// Parse each part as `i64` first, then range-check it. Why `i64`? So that
/// `"99999999999"` is reported as `OutOfRange`, not `NotANumber`.
/// `str::split_once(',')` returns `Option<(&str, &str)>`.
pub fn parse_coord(text: &str) -> Result<(i32, i32), CoordError> {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    /// No `@` on the line.
    MissingAt,
    /// Nothing (after trimming) before the `@`.
    EmptyName,
    /// The text after `@` isn't a valid coordinate.
    Coord(CoordError),
}

/// A chart error says *where* it happened. `line` is 1-based.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartError {
    pub line: usize,
    pub error: LineError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waypoint {
    pub name: String,
    pub x: i32,
    pub y: i32,
}

/// Parse one line: `"<name> @ <x>,<y>"`, e.g. `"Kepler Station @ -4, 3"`.
/// The name is trimmed. Turn a `CoordError` into `LineError::Coord` with `map_err`.
pub fn parse_line(line: &str) -> Result<Waypoint, LineError> {
    todo!()
}

/// Parse a whole chart. Skip blank lines and lines starting with `#` (after
/// trimming). Stop at the **first** error and report its 1-based line number.
///
/// `text.lines().enumerate()` gives `(index, line)`. Use `?` with `map_err` to
/// wrap `LineError` into `ChartError { line, error }`.
pub fn parse_chart(text: &str) -> Result<Vec<Waypoint>, ChartError> {
    todo!()
}
