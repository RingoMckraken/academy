//! Modal dialogs: boxes drawn on top of the screen that take every key
//! until they close.
//!
//! A dialog is a `Component` like any other. What makes it modal is the
//! *owner*: while `App` has a dialog open, it routes every action there
//! first (see `App::update`). The dialog itself only reports how it ended.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, Clear, Paragraph},
};

use super::{Component, InputLine, Theme};
use crate::app::Action;
use crate::command::Quantity;
use crate::domain::{Commodity, Credits, Side};

/// A `width × height` box centered in `area`, shrunk to fit if `area` is
/// smaller. Shared by every dialog.
pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    area.centered(
        Constraint::Length(width.min(area.width)),
        Constraint::Length(height.min(area.height)),
    )
}

/// Draw an empty bordered box over whatever is underneath, and return the
/// area inside its border.
///
/// `Clear` resets the cells first. Without it, the screen behind would
/// show through wherever the dialog draws nothing (ratatui widgets only
/// write the cells they use).
pub fn draw_frame(frame: &mut Frame, area: Rect, title: &str, theme: &Theme) -> Rect {
    let block = Block::bordered()
        .border_style(theme.focused)
        .title(Line::styled(title, theme.title));
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    inner
}

/// How a dialog that produces a value ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T> {
    Done(T),
    Cancelled,
}

/// "Are you sure?" `y` or Enter says yes, `n` or Esc says no.
#[derive(Debug, Clone)]
pub struct ConfirmDialog {
    question: String,
    theme: Theme,
}

impl ConfirmDialog {
    pub fn new(question: impl Into<String>, theme: Theme) -> ConfirmDialog {
        ConfirmDialog {
            question: question.into(),
            theme,
        }
    }

    pub fn question(&self) -> &str {
        &self.question
    }
}

impl Component for ConfirmDialog {
    /// `true` for yes.
    type Output = bool;

    fn handle(&mut self, action: Action) -> Option<bool> {
        match action {
            Action::Submit | Action::Input('y' | 'Y') => Some(true),
            Action::Cancel | Action::Input('n' | 'N') => Some(false),
            _ => None,
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let width = u16::try_from(self.question.chars().count()).unwrap_or(u16::MAX);
        let area = centered(area, width.saturating_add(6).max(24), 4);
        let inner = draw_frame(frame, area, " Confirm ", &self.theme);
        let text = vec![
            Line::from(self.question.as_str()).centered(),
            Line::styled("y / n", self.theme.muted).centered(),
        ];
        frame.render_widget(Paragraph::new(text), inner);
    }
}

/// What a submitted trade dialog asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradeOrder {
    pub side: Side,
    pub commodity: Commodity,
    pub quantity: Quantity,
}

/// What the dialog shows besides the input: given to it when it opens.
///
/// The dialog doesn't look anything up in the `World`. Its owner works
/// these out and passes them in, so the dialog can be built and tested
/// with made-up numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradeTerms {
    pub side: Side,
    pub commodity: Commodity,
    pub unit_price: Credits,
    /// The most the player could trade right now. Shown as a hint, and
    /// used for `all`. The domain still checks the real limits.
    pub max: u32,
}

/// Buy or sell one commodity: a quantity field and a price preview.
#[derive(Debug, Clone)]
pub struct TradeDialog {
    terms: TradeTerms,
    title: String,
    quantity: InputLine,
    error: Option<String>,
    theme: Theme,
}

impl TradeDialog {
    pub fn new(terms: TradeTerms, place: &str, theme: Theme) -> TradeDialog {
        let verb = match terms.side {
            Side::Buy => "Buy",
            Side::Sell => "Sell",
        };
        let mut quantity = InputLine::new().with_title(" Quantity (a number or all) ");
        quantity.set_focused(true);
        quantity.set_theme(theme);
        TradeDialog {
            terms,
            title: format!(" {verb} {} at {place} ", terms.commodity),
            quantity,
            error: None,
            theme,
        }
    }

    pub fn terms(&self) -> TradeTerms {
        self.terms
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    fn parse(&self) -> Option<Quantity> {
        let text = self.quantity.text().trim();
        if text.eq_ignore_ascii_case("all") {
            return Some(Quantity::All);
        }
        match text.parse::<u32>() {
            Ok(n) if n > 0 => Some(Quantity::Exactly(n)),
            _ => None,
        }
    }

    /// "5 × 23 cr = 115 cr", or nothing while the input isn't a quantity.
    fn preview(&self) -> Option<String> {
        let n = match self.parse()? {
            Quantity::Exactly(n) => n,
            Quantity::All => self.terms.max,
        };
        let total = self.terms.unit_price.checked_mul(n)?;
        Some(format!("{n} × {} = {total}", self.terms.unit_price))
    }
}

impl Component for TradeDialog {
    type Output = Outcome<TradeOrder>;

    fn handle(&mut self, action: Action) -> Option<Outcome<TradeOrder>> {
        match action {
            Action::Cancel => Some(Outcome::Cancelled),
            // Submit is handled here, not passed to the input line: the
            // input would clear itself and add the text to its history.
            Action::Submit => match self.parse() {
                Some(quantity) => Some(Outcome::Done(TradeOrder {
                    side: self.terms.side,
                    commodity: self.terms.commodity,
                    quantity,
                })),
                None => {
                    self.error = Some("enter a number above 0, or `all`".to_string());
                    None
                }
            },
            // History makes no sense in a quantity field.
            Action::HistoryPrev | Action::HistoryNext => None,
            other => {
                self.error = None;
                self.quantity.handle(other);
                None
            }
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let area = centered(area, 46, 8);
        let inner = draw_frame(frame, area, &self.title, &self.theme);
        let [terms, input, status] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .areas(inner);
        let what = match self.terms.side {
            Side::Buy => "can afford and carry",
            Side::Sell => "have",
        };
        frame.render_widget(
            Line::from(format!(
                "{} each · you {what} {}",
                self.terms.unit_price, self.terms.max
            )),
            terms,
        );
        self.quantity.render(frame, input);
        let status_line = match (&self.error, self.preview()) {
            (Some(error), _) => Line::styled(error.as_str(), self.theme.error),
            (None, Some(preview)) => Line::from(preview),
            (None, None) => Line::styled("Enter to confirm · Esc to cancel", self.theme.muted),
        };
        frame.render_widget(status_line, status);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

    fn terms() -> TradeTerms {
        TradeTerms {
            side: Side::Buy,
            commodity: Commodity::Water,
            unit_price: Credits::new(20),
            max: 12,
        }
    }

    fn type_text(dialog: &mut TradeDialog, text: &str) {
        for c in text.chars() {
            dialog.handle(Action::Input(c));
        }
    }

    fn draw(component: &impl Component, width: u16, height: u16) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| component.render(frame, frame.area()))
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn text(buffer: &Buffer) -> String {
        buffer.content().iter().map(|cell| cell.symbol()).collect()
    }

    #[test]
    fn confirm_answers() {
        let mut dialog = ConfirmDialog::new("Quit?", Theme::plain());
        assert_eq!(dialog.handle(Action::Input('y')), Some(true));
        assert_eq!(dialog.handle(Action::Submit), Some(true));
        assert_eq!(dialog.handle(Action::Input('n')), Some(false));
        assert_eq!(dialog.handle(Action::Cancel), Some(false));
        assert_eq!(dialog.handle(Action::Input('x')), None);
    }

    #[test]
    fn confirm_renders_exactly() {
        // A hand-written snapshot. Exact comparisons like this are great
        // for small widgets and brittle for whole screens.
        let dialog = ConfirmDialog::new("Quit?", Theme::plain());
        let buffer = draw(&dialog, 28, 6);
        let expected = Buffer::with_lines([
            "                            ",
            "  ┌ Confirm ─────────────┐  ",
            "  │         Quit?        │  ",
            "  │         y / n        │  ",
            "  └──────────────────────┘  ",
            "                            ",
        ]);
        assert_eq!(text(&buffer), text(&expected));
    }

    #[test]
    fn trade_dialog_submits_a_quantity() {
        let mut dialog = TradeDialog::new(terms(), "Sol", Theme::plain());
        type_text(&mut dialog, "5");
        assert_eq!(
            dialog.handle(Action::Submit),
            Some(Outcome::Done(TradeOrder {
                side: Side::Buy,
                commodity: Commodity::Water,
                quantity: Quantity::Exactly(5),
            }))
        );
    }

    #[test]
    fn trade_dialog_accepts_all() {
        let mut dialog = TradeDialog::new(terms(), "Sol", Theme::plain());
        type_text(&mut dialog, " ALL ");
        assert!(matches!(
            dialog.handle(Action::Submit),
            Some(Outcome::Done(TradeOrder {
                quantity: Quantity::All,
                ..
            }))
        ));
    }

    #[test]
    fn bad_input_keeps_the_dialog_open_with_an_error() {
        let mut dialog = TradeDialog::new(terms(), "Sol", Theme::plain());
        type_text(&mut dialog, "0");
        assert_eq!(dialog.handle(Action::Submit), None);
        assert!(dialog.error().is_some());
        dialog.handle(Action::Backspace);
        assert_eq!(dialog.error(), None, "editing clears the error");
        assert_eq!(dialog.handle(Action::Cancel), Some(Outcome::Cancelled));
    }

    #[test]
    fn trade_dialog_previews_the_total() {
        let mut dialog = TradeDialog::new(terms(), "Sol", Theme::plain());
        type_text(&mut dialog, "5");
        assert!(text(&draw(&dialog, 50, 10)).contains("5 × 20 cr = 100 cr"));
        type_text(&mut dialog, "x");
        assert!(text(&draw(&dialog, 50, 10)).contains("Enter to confirm"));
    }

    #[test]
    fn dialogs_fit_tiny_screens() {
        let dialog = TradeDialog::new(terms(), "Sol", Theme::plain());
        draw(&dialog, 10, 3);
        draw(
            &ConfirmDialog::new("A long question?", Theme::plain()),
            5,
            2,
        );
    }
}
