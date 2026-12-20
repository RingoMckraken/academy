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
        if self.capacity == 0 {
            return 0;
        }
        let fuel = u64::from(self.fuel.min(self.capacity));
        (fuel * 100 / u64::from(self.capacity)) as u32
    }
}

impl Widget for FuelGauge {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }
        let percent = self.percent();
        let label = format!(" {percent:>3}%");
        let label_width = label.len() as u16;
        // "[" + bar + "]" + label
        let bar_width = area.width.saturating_sub(label_width + 2);
        if bar_width == 0 {
            buf.set_stringn(
                area.x,
                area.y,
                label.trim_start(),
                usize::from(area.width),
                Style::new(),
            );
            return;
        }
        let filled = (u32::from(bar_width) * percent / 100) as u16;
        let mut x = area.x;
        buf.set_string(x, area.y, "[", Style::new());
        x += 1;
        let style = if percent < 20 {
            Style::new().red()
        } else {
            Style::new()
        };
        for i in 0..bar_width {
            let symbol = if i < filled { "#" } else { "." };
            buf.set_string(x + i, area.y, symbol, style);
        }
        x += bar_width;
        buf.set_string(x, area.y, "]", Style::new());
        buf.set_string(x + 1, area.y, &label, Style::new());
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
        let height = usize::from(area.height);
        if height == 0 || self.items.is_empty() {
            return;
        }
        state.selected = state.selected.min(self.items.len() - 1);
        if state.selected < state.offset {
            state.offset = state.selected;
        } else if state.selected >= state.offset + height {
            state.offset = state.selected + 1 - height;
        }
        let visible = self
            .items
            .iter()
            .enumerate()
            .skip(state.offset)
            .take(height);
        for (row, (index, item)) in visible.enumerate() {
            let marker = if index == state.selected { "> " } else { "  " };
            buf.set_stringn(
                area.x,
                area.y + row as u16,
                format!("{marker}{item}"),
                usize::from(area.width),
                Style::new(),
            );
        }
    }
}
