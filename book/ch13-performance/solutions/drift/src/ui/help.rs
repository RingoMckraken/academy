use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, Clear, Paragraph, Widget},
};

use super::Theme;
use super::dialog::centered;
use crate::app::Action;
use crate::keymap::{KeyContext, Keymap};

/// The help screen, built from the live keymap: rebind a key in
/// `keys.conf` and the help changes with it. Help text that's written by
/// hand goes stale. Help text generated from the bindings can't.
pub struct HelpOverlay<'a> {
    pub keymap: &'a Keymap,
    pub theme: &'a Theme,
}

impl HelpOverlay<'_> {
    /// One line per action, with every key bound to it: `help  f1, ?`.
    fn lines(&self, context: KeyContext) -> Vec<Line<'static>> {
        let mut entries: Vec<(Action, Vec<String>)> = Vec::new();
        for (c, chord, action) in self.keymap.bindings() {
            if c != context {
                continue;
            }
            match entries.iter_mut().find(|(a, _)| *a == action) {
                Some((_, keys)) => keys.push(chord.to_string()),
                None => entries.push((action, vec![chord.to_string()])),
            }
        }
        let mut lines = vec![Line::styled(
            format!("{} keys", context.name()),
            self.theme.title,
        )];
        lines.extend(entries.into_iter().map(|(action, keys)| {
            let name = action.name().unwrap_or("?");
            Line::from(format!("{:<14}{}", name, keys.join(", ")))
        }));
        lines
    }
}

impl Widget for HelpOverlay<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = centered(area, 96, 18);
        Clear.render(area, buf);
        let block = Block::bordered()
            .border_style(self.theme.focused)
            .title(Line::styled(
                " Help · F1 or Esc to close ",
                self.theme.title,
            ));
        let inner = block.inner(area);
        block.render(area, buf);
        let [body, footer] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);
        let columns: [Rect; 3] = Layout::horizontal([Constraint::Ratio(1, 3); 3])
            .spacing(1)
            .areas(body);
        for (context, column) in KeyContext::ALL.into_iter().zip(columns) {
            Paragraph::new(self.lines(context)).render(column, buf);
        }
        Line::styled(
            "Rebind keys in keys.conf: `<context> <key> <action>`, one per line.",
            self.theme.muted,
        )
        .render(footer, buf);
    }
}
