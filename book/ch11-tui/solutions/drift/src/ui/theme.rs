use ratatui::style::{Color, Modifier, Style};

/// Every style the UI uses, by *role* rather than by color.
///
/// Widgets ask for `theme.error`, never `Color::Red`. That one level of
/// naming is what makes a second theme possible, and it keeps a widget's
/// code about what something *is*, not how it looks.
///
/// `Copy`: a theme is a handful of small `Style` values, so components
/// keep their own copy instead of borrowing one (and growing a lifetime).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// Panel borders, when the panel doesn't have focus.
    pub border: Style,
    /// The border of the panel that has keyboard focus.
    pub focused: Style,
    /// Titles and headings.
    pub title: Style,
    /// Secondary text: coordinates, hints, echoed commands.
    pub muted: Style,
    /// What the player is pointing at: the selected ship, the active tab.
    pub accent: Style,
    /// The highlighted row of a table.
    pub selected: Style,
    pub error: Style,
    /// Good news: a profit, an arrival.
    pub good: Style,
}

impl Default for Theme {
    fn default() -> Theme {
        Theme::color()
    }
}

impl Theme {
    pub fn color() -> Theme {
        Theme {
            border: Style::new().fg(Color::DarkGray),
            focused: Style::new().fg(Color::Cyan),
            title: Style::new().add_modifier(Modifier::BOLD),
            muted: Style::new().fg(Color::DarkGray),
            accent: Style::new().fg(Color::Yellow),
            selected: Style::new().fg(Color::Black).bg(Color::Cyan),
            error: Style::new().fg(Color::Red),
            good: Style::new().fg(Color::Green),
        }
    }

    /// No colors at all, only bold, dim and reversed text. For terminals
    /// without color, and for anyone who sets `NO_COLOR`
    /// (<https://no-color.org>).
    pub fn plain() -> Theme {
        Theme {
            border: Style::new(),
            focused: Style::new().add_modifier(Modifier::BOLD),
            title: Style::new().add_modifier(Modifier::BOLD),
            muted: Style::new().add_modifier(Modifier::DIM),
            accent: Style::new().add_modifier(Modifier::BOLD),
            selected: Style::new().add_modifier(Modifier::REVERSED),
            error: Style::new().add_modifier(Modifier::BOLD),
            good: Style::new(),
        }
    }

    /// The border style for a panel that may or may not have focus.
    pub fn border(&self, focused: bool) -> Style {
        if focused { self.focused } else { self.border }
    }

    /// How a log line looks, from what kind of line it is.
    pub fn log_line(&self, line: &str) -> Style {
        if line.starts_with("Error") {
            self.error
        } else if line.starts_with('>') {
            self.muted
        } else {
            Style::new()
        }
    }
}
