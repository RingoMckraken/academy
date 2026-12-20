//! Drill 2: your own widgets. A `Widget` draws itself into a `Buffer`; a
//! `StatefulWidget` also reads and updates some state that outlives the
//! frame.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{StatefulWidget, Widget},
};

/// A one-line fuel gauge: `[####......] 40%`.
///
/// The bar stretches to the width it's given: the brackets and the
/// percentage are fixed, and the bar gets every column in between. If
/// there's no room for any bar, only the percentage is drawn.
pub struct FuelGauge {
    pub fuel: u32,
    pub capacity: u32,
}

impl FuelGauge {
    /// 0..=100, rounded down. An empty tank of capacity 0 is 0%.
    pub fn percent(&self) -> u32 {
        todo!()
    }
}

impl Widget for FuelGauge {
    fn render(self, area: Rect, buf: &mut Buffer) {
        todo!()
    }
}

/// What `ScrollList` remembers between frames.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScrollState {
    /// The highlighted item.
    pub selected: usize,
    /// The first item shown. Rendering adjusts it.
    pub offset: usize,
}

/// A list that scrolls to keep the selected item in view, moving as
/// *little* as possible: selecting the next item past the bottom scrolls
/// by one, not by a page, and moving within the visible window doesn't
/// scroll at all. That's why the offset must be state: it depends on
/// where the list was scrolled *last* frame.
///
/// The selected item is drawn as `> item`, the rest as `  item`.
pub struct ScrollList<'a> {
    pub items: &'a [&'a str],
}

impl StatefulWidget for ScrollList<'_> {
    type State = ScrollState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut ScrollState) {
        todo!()
    }
}
