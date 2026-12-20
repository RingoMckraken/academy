//! Drawing. `render` reads an `&App` and draws one frame. It never changes
//! state; that's `App::update`'s job.
//!
//! The screen is built from three kinds of parts:
//!
//! - **Components** (`InputLine`, `LogView`, `SelectTable`, the dialogs and
//!   the Market and Fleet screens) own UI state and react to actions. They
//!   implement this module's `Component` trait.
//! - **Views** (`SystemsPanel`, `ShipsPanel`, `MarketPanel`, `GalaxyMap`,
//!   `HelpOverlay`) are stateless: built each frame from borrowed data,
//!   drawn, dropped. They implement ratatui's `Widget` trait.
//! - **Layout**, here: which part goes where.
//!
//! ```text
//! ┌ tabs ─────────────────────────────── status ┐  header: 1 row
//! │ the current screen                          │  body
//! │ hints for the current screen                │  1 row
//! ├ log ────────────────────────────────────────┤  7 rows
//! ├ command ────────────────────────────────────┤  3 rows
//! └─────────────────────────────────────────────┘
//!   + an overlay (help, a dialog) on top, if one is open
//! ```

mod component;
mod dialog;
mod help;
mod input_line;
mod log_view;
mod map;
mod market;
mod panels;
mod screens;
mod table;
mod theme;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::Tabs,
};

pub use component::Component;
pub use dialog::{
    ConfirmDialog, Outcome, TradeDialog, TradeOrder, TradeTerms, centered, draw_frame,
};
pub use help::HelpOverlay;
pub use input_line::InputLine;
pub use log_view::LogView;
pub use map::GalaxyMap;
pub use market::{MarketPanel, sparkline};
pub use panels::{ShipsPanel, SystemsPanel};
pub use screens::{FleetScreen, MarketScreen, TradeIntent};
pub use table::SelectTable;
pub use theme::Theme;

use crate::app::{Action, App, Focus, Overlay, Screen};
use crate::domain::Location;
use crate::keymap::KeyContext;

pub fn render(app: &App, frame: &mut Frame) {
    let [header, body, hints, log_area, input_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(6),
        Constraint::Length(1),
        Constraint::Length(7),
        Constraint::Length(3),
    ])
    .areas(frame.area());

    render_header(app, frame, header);
    match app.screen() {
        Screen::Bridge => render_bridge(app, frame, body),
        Screen::Map => frame.render_widget(
            GalaxyMap {
                world: app.world(),
                selected: app.selected_ship(),
                theme: app.theme(),
                focused: app.focus() == Focus::Screen,
            },
            body,
        ),
        Screen::Market => app.market_screen().render(frame, body),
        Screen::Fleet => app.fleet_screen().render(frame, body),
    }
    frame.render_widget(hint_line(app), hints);
    app.log_view().render(frame, log_area);
    app.input_line().render(frame, input_area);

    // Overlays last, so they're drawn on top.
    match app.overlay() {
        None => {}
        Some(Overlay::Help) => frame.render_widget(
            HelpOverlay {
                keymap: app.keymap(),
                theme: app.theme(),
            },
            frame.area(),
        ),
        Some(Overlay::Confirm(dialog)) => dialog.render(frame, frame.area()),
        Some(Overlay::Trade(dialog)) => dialog.render(frame, frame.area()),
    }
}

/// Tabs on the left, the game's vital signs on the right.
fn render_header(app: &App, frame: &mut Frame, area: Rect) {
    let world = app.world();
    let status = format!(
        " tick {} · {} · {} ",
        world.current_tick(),
        app.speed().name(),
        world.player().credits()
    );
    let width = u16::try_from(status.chars().count()).unwrap_or(u16::MAX);
    let [tabs_area, status_area] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(width)]).areas(area);
    let theme = app.theme();
    let titles = Screen::ALL
        .iter()
        .enumerate()
        .map(|(i, screen)| format!("F{} {}", i + 2, screen.title()));
    let selected = Screen::ALL.iter().position(|s| *s == app.screen());
    frame.render_widget(
        Tabs::new(titles)
            .select(selected)
            .style(theme.muted)
            .highlight_style(theme.accent)
            .divider("│"),
        tabs_area,
    );
    frame.render_widget(Line::styled(status, theme.title), status_area);
}

/// The Chapter 3–10 layout: systems on the left, ships and market on the
/// right.
fn render_bridge(app: &App, frame: &mut Frame, area: Rect) {
    let [systems_area, right] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
    let [ships_area, market_area] =
        Layout::vertical([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(right);

    let world = app.world();
    let theme = app.theme();
    frame.render_widget(SystemsPanel { world, theme }, systems_area);
    frame.render_widget(
        ShipsPanel {
            world,
            selected: app.selected_ship(),
            theme,
        },
        ships_area,
    );
    // The market where the selected ship is, or where it's heading.
    if let Some(ship) = world.ship(app.selected_ship()) {
        let system = match ship.location {
            Location::Docked(at) => at,
            Location::InTransit { to, .. } => to,
        };
        frame.render_widget(
            MarketPanel {
                world,
                system,
                theme,
            },
            market_area,
        );
    }
}

/// "b buy · s sell · …" for whatever has focus, read from the keymap so a
/// rebound key shows up here too.
fn hint_line(app: &App) -> Line<'static> {
    let keymap = app.keymap();
    let context = app.key_context();
    // Every key for the action: "k/up previous". `None` if it's unbound,
    // so an unbound action simply has no hint.
    let hint = |action: Action, what: &str| {
        let keys: Vec<String> = keymap
            .keys_for(context, action)
            .iter()
            .map(ToString::to_string)
            .collect();
        (!keys.is_empty()).then(|| format!("{} {what}", keys.join("/")))
    };
    let mut hints: Vec<Option<String>> = match (app.overlay(), app.focus(), app.screen()) {
        (Some(_), _, _) => vec![
            hint(Action::Submit, "confirm"),
            hint(Action::Cancel, "cancel"),
        ],
        (None, Focus::Command, _) => vec![
            hint(Action::Submit, "run command"),
            hint(Action::FocusNext, "use the screen"),
            hint(Action::HistoryPrev, "history"),
        ],
        (None, Focus::Screen, Screen::Market) => vec![
            hint(Action::SelectPrev, "previous"),
            hint(Action::SelectNext, "next"),
            hint(Action::Buy, "buy"),
            hint(Action::Sell, "sell"),
        ],
        (None, Focus::Screen, Screen::Fleet) => vec![
            hint(Action::SelectPrev, "previous"),
            hint(Action::SelectNext, "next"),
            hint(Action::Submit, "select ship"),
        ],
        (None, Focus::Screen, Screen::Bridge | Screen::Map) => vec![],
    };
    if context == KeyContext::Browsing && app.overlay().is_none() {
        hints.push(hint(Action::RequestQuit, "quit"));
        hints.push(hint(Action::FocusNext, "type a command"));
    }
    hints.push(hint(Action::ToggleHelp, "all keys"));
    let text = hints.into_iter().flatten().collect::<Vec<_>>().join(" · ");
    Line::from(Span::styled(format!(" {text}"), app.theme().muted))
}
