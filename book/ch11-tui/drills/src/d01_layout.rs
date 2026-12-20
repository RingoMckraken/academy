//! Drill 1: layout. Every function here turns an area into smaller areas.
//! No drawing at all: layout is plain math on `Rect`s, so it's tested with
//! `assert_eq!` on rectangles.

use ratatui::layout::{Constraint, Flex, Layout, Rect};

/// The three bands of a classic TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bands {
    pub header: Rect,
    pub body: Rect,
    pub footer: Rect,
}

/// A 1-row header, a 3-row footer, and the body gets the rest. On a
/// terminal too short for all three, the body shrinks first (to nothing),
/// then the footer.
pub fn bands(area: Rect) -> Bands {
    todo!()
}

/// A sidebar on the left, `width` columns wide but never more than a third
/// of the area. The main pane gets the rest.
pub fn sidebar(area: Rect, width: u16) -> [Rect; 2] {
    todo!()
}

/// A `width × height` box in the middle of `area`, shrunk to fit if
/// `area` is smaller.
pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    todo!()
}

/// `cols × rows` equal cells, row by row (left to right, then down). When
/// the size doesn't divide evenly, some cells are one cell bigger.
pub fn grid(area: Rect, cols: u16, rows: u16) -> Vec<Rect> {
    todo!()
}

/// As many columns as fit with each at least `min_width` wide, sharing
/// the width equally. Always at least one column (if the area has any
/// width): a narrow terminal gets one squeezed column, not zero.
///
/// This is *responsive* layout: the structure, not just the sizes,
/// depends on the terminal.
pub fn responsive_columns(area: Rect, min_width: u16) -> Vec<Rect> {
    todo!()
}
