use std::convert::Infallible;

use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, Paragraph},
};

use super::Component;
use crate::app::Action;

/// The message log: newest at the bottom, scrollable back through history.
#[derive(Debug, Clone, Default)]
pub struct LogView {
    lines: Vec<String>,
    /// How many lines up from the bottom the view is scrolled. 0 = following.
    scroll: usize,
}

impl LogView {
    /// Lines moved per `ScrollUp`/`ScrollDown`.
    pub const SCROLL_STEP: usize = 5;

    pub fn new() -> LogView {
        LogView::default()
    }

    /// Add a line and jump back to the bottom.
    pub fn push(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
        self.scroll = 0;
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn scroll(&self) -> usize {
        self.scroll
    }
}

impl Component for LogView {
    /// The log never reports anything to its owner.
    type Output = Infallible;

    fn handle(&mut self, action: Action) -> Option<Infallible> {
        match action {
            // At most len - 1: the oldest line stays visible.
            Action::ScrollUp => {
                self.scroll =
                    (self.scroll + Self::SCROLL_STEP).min(self.lines.len().saturating_sub(1));
            }
            Action::ScrollDown => self.scroll = self.scroll.saturating_sub(Self::SCROLL_STEP),
            _ => {}
        }
        None
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        // The window of lines that fits (2 rows go to the border), ending
        // `scroll` lines above the newest.
        let visible = usize::from(area.height.saturating_sub(2));
        let end = self.lines.len() - self.scroll;
        let start = end.saturating_sub(visible);
        let lines: Vec<Line> = self.lines[start..end]
            .iter()
            .map(|entry| {
                if entry.starts_with("Error") {
                    Line::from(entry.as_str()).red()
                } else if entry.starts_with('>') {
                    Line::from(entry.as_str()).dark_gray()
                } else {
                    Line::from(entry.as_str())
                }
            })
            .collect();
        let title = if self.scroll == 0 {
            " Log (PgUp/PgDn to scroll) ".to_string()
        } else {
            format!(" Log · {} lines up ", self.scroll)
        };
        frame.render_widget(
            Paragraph::new(lines).block(Block::bordered().title(title)),
            area,
        );
    }
}
