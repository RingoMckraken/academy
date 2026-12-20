//! Drawing. `render` reads an `&App` and draws one frame. It never changes
//! state; that's `App::update`'s job.
//!
//! ratatui is *immediate mode*: every frame, you describe the whole screen
//! from the current state, and ratatui diffs it against the last frame and
//! writes only what changed. There are no widget objects to keep in sync.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, List, ListItem, Paragraph},
};

use crate::app::App;
use crate::domain::{Commodity, Location};

pub fn render(app: &App, frame: &mut Frame) {
    let [main, log_area, input_area] = Layout::vertical([
        Constraint::Min(8),
        Constraint::Length(8),
        Constraint::Length(3),
    ])
    .areas(frame.area());
    let [systems_area, ships_area] =
        Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)]).areas(main);

    render_systems(app, frame, systems_area);
    render_ships(app, frame, ships_area);
    render_log(app, frame, log_area);
    render_input(app, frame, input_area);
}

fn render_systems(app: &App, frame: &mut Frame, area: Rect) {
    let world = app.world();
    let items: Vec<ListItem> = world
        .systems()
        .iter()
        .map(|system| {
            let mut stock = String::new();
            for c in Commodity::ALL {
                let n = system.market.stock_of(c);
                if n > 0 {
                    stock.push_str(&format!(" {c}:{n}"));
                }
            }
            ListItem::new(vec![
                Line::from(vec![
                    Span::raw(system.name.clone()).bold(),
                    Span::raw(format!("  {} {:?}", system.position, system.economy)).dark_gray(),
                ]),
                Line::from(format!("  stock:{stock}")),
            ])
        })
        .collect();
    let title = format!(" Systems · tick {} ", world.current_tick());
    frame.render_widget(List::new(items).block(Block::bordered().title(title)), area);
}

fn render_ships(app: &App, frame: &mut Frame, area: Rect) {
    let world = app.world();
    let items: Vec<ListItem> = world
        .ships()
        .iter()
        .map(|ship| {
            let marker = if ship.id == app.selected_ship() {
                "▶ "
            } else {
                "  "
            };
            let where_ = match ship.location {
                Location::Docked(at) => {
                    let name = world.system(at).map_or("?", |s| s.name.as_str());
                    format!("docked at {name}")
                }
                Location::InTransit {
                    to,
                    ticks_remaining,
                    ..
                } => {
                    let name = world.system(to).map_or("?", |s| s.name.as_str());
                    format!("→ {name} ({ticks_remaining}t)")
                }
            };
            let style = if ship.id == app.selected_ship() {
                Style::new().yellow()
            } else {
                Style::new()
            };
            ListItem::new(vec![
                Line::from(format!("{marker}{} {}", ship.id, ship.name)).style(style),
                Line::from(format!(
                    "    {where_} · hold {}/{}t",
                    ship.cargo.used(),
                    ship.cargo.capacity()
                )),
            ])
        })
        .collect();
    let player = app.world().player();
    let title = format!(" Ships · {} · {} ", player.name(), player.credits());
    frame.render_widget(List::new(items).block(Block::bordered().title(title)), area);
}

fn render_log(app: &App, frame: &mut Frame, area: Rect) {
    // Show the most recent lines that fit (2 rows go to the border).
    let visible = usize::from(area.height.saturating_sub(2));
    let log = app.log();
    let start = log.len().saturating_sub(visible);
    let lines: Vec<Line> = log[start..]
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
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(" Log ")),
        area,
    );
}

fn render_input(app: &App, frame: &mut Frame, area: Rect) {
    let text = format!("> {}", app.input());
    frame.render_widget(
        Paragraph::new(text).block(Block::bordered().title(" Command (Esc to quit) ")),
        area,
    );
    // Put the terminal cursor after the typed text (+1 for the border, +2 for "> ").
    let x = area.x + 1 + 2 + app.input().chars().count() as u16;
    frame.set_cursor_position((x.min(area.right().saturating_sub(2)), area.y + 1));
}
