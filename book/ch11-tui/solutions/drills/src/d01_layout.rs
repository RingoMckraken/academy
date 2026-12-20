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
    // `Length` is a fixed size and `Fill` takes what's left. When there
    // isn't room for everything, the solver gives up the *lowest priority*
    // constraints first, and `Fill` is lower than `Length`.
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(3),
    ])
    .areas(area);
    Bands {
        header,
        body,
        footer,
    }
}

/// A sidebar on the left, `width` columns wide but never more than a third
/// of the area. The main pane gets the rest.
pub fn sidebar(area: Rect, width: u16) -> [Rect; 2] {
    let cap = area.width / 3;
    Layout::horizontal([Constraint::Length(width.min(cap)), Constraint::Fill(1)]).areas(area)
}

/// A `width × height` box in the middle of `area`, shrunk to fit if
/// `area` is smaller.
pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    // `Flex::Center` puts the leftover space equally on both sides.
    let [row] = Layout::vertical([Constraint::Length(height.min(area.height))])
        .flex(Flex::Center)
        .areas(area);
    let [cell] = Layout::horizontal([Constraint::Length(width.min(area.width))])
        .flex(Flex::Center)
        .areas(row);
    cell
}

/// `cols × rows` equal cells, row by row (left to right, then down). When
/// the size doesn't divide evenly, some cells are one cell bigger.
pub fn grid(area: Rect, cols: u16, rows: u16) -> Vec<Rect> {
    if cols == 0 || rows == 0 {
        return Vec::new();
    }
    let row_areas = Layout::vertical(vec![Constraint::Fill(1); usize::from(rows)]).split(area);
    row_areas
        .iter()
        .flat_map(|row| {
            Layout::horizontal(vec![Constraint::Fill(1); usize::from(cols)])
                .split(*row)
                .to_vec()
        })
        .collect()
}

/// As many columns as fit with each at least `min_width` wide, sharing
/// the width equally. Always at least one column (if the area has any
/// width): a narrow terminal gets one squeezed column, not zero.
///
/// This is *responsive* layout: the structure, not just the sizes,
/// depends on the terminal.
pub fn responsive_columns(area: Rect, min_width: u16) -> Vec<Rect> {
    if area.width == 0 {
        return Vec::new();
    }
    let count = (area.width / min_width.max(1)).max(1);
    Layout::horizontal(vec![Constraint::Fill(1); usize::from(count)])
        .split(area)
        .to_vec()
}
