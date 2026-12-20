use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    widgets::{Block, Row, Table, TableState},
};

use super::{Component, Theme};
use crate::app::Action;

/// A table with a movable highlighted row. It knows nothing about Drift:
/// the owner hands it rows of text, and it hands back the index of the
/// row the player chose.
///
/// This is the **view model** pattern (an Android `UiState`, if that's
/// your background). The owner turns domain data into display rows when
/// the data changes (`set_rows`), and rendering just draws what's there.
/// The table never borrows the `World`, so it has no lifetime parameter and
/// can live inside `App`.
#[derive(Debug, Clone, Default)]
pub struct SelectTable {
    title: String,
    header: Vec<String>,
    widths: Vec<Constraint>,
    rows: Vec<Vec<String>>,
    /// Always a valid row index when there are rows. See `set_rows`.
    selected: usize,
    focused: bool,
    theme: Theme,
}

impl SelectTable {
    pub fn new(header: &[&str], widths: &[Constraint]) -> SelectTable {
        SelectTable {
            header: header.iter().map(|h| h.to_string()).collect(),
            widths: widths.to_vec(),
            ..SelectTable::default()
        }
    }

    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// Replace the rows, keeping the selection where it was if that row
    /// still exists. If the table shrank, the selection moves to the last
    /// row rather than pointing at nothing.
    pub fn set_rows(&mut self, rows: Vec<Vec<String>>) {
        self.rows = rows;
        self.selected = self.selected.min(self.rows.len().saturating_sub(1));
    }

    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }

    /// The highlighted row, or `None` for an empty table.
    pub fn selected(&self) -> Option<usize> {
        (!self.rows.is_empty()).then_some(self.selected)
    }

    /// Move the highlight to `index`, clamped to the table.
    pub fn select(&mut self, index: usize) {
        self.selected = index.min(self.rows.len().saturating_sub(1));
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }
}

impl Component for SelectTable {
    /// The row chosen with `Submit`.
    type Output = usize;

    fn handle(&mut self, action: Action) -> Option<usize> {
        let last = self.rows.len().saturating_sub(1);
        match action {
            Action::SelectPrev => self.selected = self.selected.saturating_sub(1),
            Action::SelectNext => self.selected = (self.selected + 1).min(last),
            Action::Home => self.selected = 0,
            Action::End => self.selected = last,
            Action::Submit => return self.selected(),
            _ => {}
        }
        None
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let header = Row::new(self.header.iter().map(String::as_str)).style(self.theme.title);
        let rows = self
            .rows
            .iter()
            .map(|cells| Row::new(cells.iter().map(String::as_str)));
        let highlight = if self.focused {
            self.theme.selected
        } else {
            self.theme.accent
        };
        let table = Table::new(rows, self.widths.iter().copied())
            .header(header)
            .row_highlight_style(highlight)
            .highlight_symbol("▶ ")
            .block(
                Block::bordered()
                    .border_style(self.theme.border(self.focused))
                    .title(self.title.as_str()),
            );
        // `Table` is a `StatefulWidget`: its `TableState` holds the
        // selection *and* the scroll offset, and rendering updates the
        // offset so the selected row stays visible. Rendering needs
        // `&mut TableState`, but `render` only has `&self`, so this draws
        // with a fresh state each frame. The cost: the offset isn't
        // remembered, so a long table scrolls by "just enough to show the
        // selection" every frame. See this chapter's discussion questions.
        let mut state = TableState::new().with_selected(self.selected());
        frame.render_stateful_widget(table, area, &mut state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn table(rows: usize) -> SelectTable {
        let mut table = SelectTable::new(&["Name"], &[Constraint::Fill(1)]);
        table.set_rows((0..rows).map(|i| vec![format!("row {i}")]).collect());
        table
    }

    #[test]
    fn selection_moves_and_stays_in_bounds() {
        let mut t = table(3);
        assert_eq!(t.selected(), Some(0));
        t.handle(Action::SelectPrev);
        assert_eq!(t.selected(), Some(0));
        t.handle(Action::SelectNext);
        t.handle(Action::SelectNext);
        t.handle(Action::SelectNext);
        assert_eq!(t.selected(), Some(2));
        t.handle(Action::Home);
        assert_eq!(t.selected(), Some(0));
        t.handle(Action::End);
        assert_eq!(t.selected(), Some(2));
    }

    #[test]
    fn submit_reports_the_row() {
        let mut t = table(3);
        t.handle(Action::SelectNext);
        assert_eq!(t.handle(Action::Submit), Some(1));
        assert_eq!(table(0).handle(Action::Submit), None);
    }

    #[test]
    fn shrinking_moves_the_selection_onto_a_row() {
        let mut t = table(5);
        t.handle(Action::End);
        t.set_rows(vec![vec!["only".into()]]);
        assert_eq!(t.selected(), Some(0));
        t.set_rows(Vec::new());
        assert_eq!(t.selected(), None);
    }

    #[test]
    fn renders_the_rows_and_marks_the_selection() {
        let mut t = table(3);
        t.handle(Action::SelectNext);
        let mut terminal = Terminal::new(TestBackend::new(20, 6)).unwrap();
        terminal
            .draw(|frame| t.render(frame, frame.area()))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let line = |y: u16| -> String { (0..20).map(|x| buffer[(x, y)].symbol()).collect() };
        assert!(line(1).contains("Name"));
        assert!(line(2).contains("  row 0"));
        assert!(line(3).contains("▶ row 1"));
    }
}
