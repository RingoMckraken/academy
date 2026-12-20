use std::mem;

use ratatui::{
    Frame,
    layout::Rect,
    text::Span,
    widgets::{Block, Paragraph},
};

use super::{Component, Theme};
use crate::app::Action;

/// A one-line text input with a cursor and command history: a shell prompt
/// in miniature.
///
/// The cursor counts **characters**, not bytes. A `String` is UTF-8, so `é`
/// is 2 bytes and `🚀` is 4. Inserting at byte offset 1 of `"é"` would split
/// a character, and Rust panics rather than produce invalid UTF-8.
/// `byte_offset` converts from the cursor to the byte offset.
#[derive(Debug, Clone, Default)]
pub struct InputLine {
    text: String,
    /// Characters before the cursor: `0..=text.chars().count()`.
    cursor: usize,
    history: Vec<String>,
    /// While browsing history: which entry is shown.
    browsing: Option<usize>,
    /// What was typed before browsing started, restored when you come back down.
    draft: String,
    /// The border title. Owners set it: the command line and a dialog's
    /// quantity field are the same component with different titles.
    title: String,
    focused: bool,
    theme: Theme,
}

impl InputLine {
    pub fn new() -> InputLine {
        InputLine::default()
    }

    /// Builder-style: `InputLine::new().with_title(" Quantity ")`.
    pub fn with_title(mut self, title: impl Into<String>) -> InputLine {
        self.title = title.into();
        self
    }

    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// Only the focused input shows the terminal cursor and a bright border.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// Clear the text (not the history).
    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.browsing = None;
        self.draft.clear();
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Submitted lines, oldest first.
    pub fn history(&self) -> &[String] {
        &self.history
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    /// The byte offset of the `char_index`-th character (or the end).
    fn byte_offset(&self, char_index: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_index)
            .map_or(self.text.len(), |(offset, _)| offset)
    }

    fn show(&mut self, text: String) {
        self.text = text;
        self.cursor = self.len();
    }

    fn history_prev(&mut self) {
        let index = match self.browsing {
            None if self.history.is_empty() => return,
            None => {
                self.draft = mem::take(&mut self.text);
                self.history.len() - 1
            }
            Some(index) => index.saturating_sub(1),
        };
        self.browsing = Some(index);
        self.show(self.history[index].clone());
    }

    fn history_next(&mut self) {
        let Some(index) = self.browsing else {
            return;
        };
        if index + 1 < self.history.len() {
            self.browsing = Some(index + 1);
            self.show(self.history[index + 1].clone());
        } else {
            self.browsing = None;
            let draft = mem::take(&mut self.draft);
            self.show(draft);
        }
    }

    fn submit(&mut self) -> Option<String> {
        let line = mem::take(&mut self.text).trim().to_string();
        self.cursor = 0;
        self.browsing = None;
        self.draft.clear();
        if line.is_empty() {
            return None;
        }
        // Don't fill history with repeats of the same command.
        if self.history.last() != Some(&line) {
            self.history.push(line.clone());
        }
        Some(line)
    }
}

impl Component for InputLine {
    /// The submitted line, trimmed. Blank submissions produce nothing.
    type Output = String;

    fn handle(&mut self, action: Action) -> Option<String> {
        match action {
            Action::Input(c) => {
                let at = self.byte_offset(self.cursor);
                self.text.insert(at, c);
                self.cursor += 1;
                self.browsing = None; // editing a recalled line makes it a new draft
            }
            Action::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                let at = self.byte_offset(self.cursor);
                self.text.remove(at);
                self.browsing = None;
            }
            Action::Delete if self.cursor < self.len() => {
                let at = self.byte_offset(self.cursor);
                self.text.remove(at);
                self.browsing = None;
            }
            Action::CursorLeft => self.cursor = self.cursor.saturating_sub(1),
            Action::CursorRight => self.cursor = (self.cursor + 1).min(self.len()),
            Action::Home => self.cursor = 0,
            Action::End => self.cursor = self.len(),
            Action::HistoryPrev => self.history_prev(),
            Action::HistoryNext => self.history_next(),
            Action::Submit => return self.submit(),
            Action::Cancel => self.clear(),
            // Not ours (or a Backspace/Delete with nothing to delete).
            _ => {}
        }
        None
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let text = format!("> {}", self.text);
        frame.render_widget(
            Paragraph::new(text).block(
                Block::bordered()
                    .border_style(self.theme.border(self.focused))
                    .title(self.title.as_str()),
            ),
            area,
        );
        if !self.focused {
            return;
        }
        // The cursor goes after the text before it, measured in terminal
        // *cells*, not characters: `🚀` and `星` are one char but two cells
        // wide. `Span::width` asks the `unicode-width` tables, which ratatui
        // already uses for its own layout.
        let before = &self.text[..self.byte_offset(self.cursor)];
        let width = u16::try_from(Span::raw(before).width()).unwrap_or(u16::MAX);
        // +1 for the border, +2 for "> ".
        let x = area.x.saturating_add(3).saturating_add(width);
        frame.set_cursor_position((x.min(area.right().saturating_sub(2)), area.y + 1));
    }
}
