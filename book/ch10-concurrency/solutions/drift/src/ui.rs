//! Drawing. `render` reads an `&App` and draws one frame. It never changes
//! state; that's `App::update`'s job.
//!
//! The screen is built from two kinds of parts:
//!
//! - **Components** (`InputLine`, `LogView`) own UI state and react to
//!   actions. They implement this module's `Component` trait.
//! - **Panels** (`SystemsPanel`, `ShipsPanel`) are stateless views of the
//!   world. They implement ratatui's `Widget` trait.

mod component;
mod input_line;
mod log_view;
mod market;
mod panels;

use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    text::Line,
    widgets::Block,
};

pub use component::Component;
pub use input_line::InputLine;
pub use log_view::LogView;
pub use market::{MarketPanel, sparkline};
pub use panels::{ShipsPanel, SystemsPanel};

use crate::app::App;
use crate::domain::Location;

pub fn render(app: &App, frame: &mut Frame) {
    let [main, log_area, input_area] = Layout::vertical([
        Constraint::Min(8),
        Constraint::Length(8),
        Constraint::Length(3),
    ])
    .areas(frame.area());
    let [systems_area, right] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(main);
    let [ships_area, market_area] =
        Layout::vertical([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(right);

    let world = app.world();
    frame.render_widget(SystemsPanel { world }, systems_area);
    // The speed, right-aligned on the systems panel's top border. A Block
    // with no borders draws only its title, on its area's first row.
    let speed = Line::from(format!(" {} ", app.speed().name())).right_aligned();
    frame.render_widget(Block::new().title(speed), systems_area);
    frame.render_widget(
        ShipsPanel {
            world,
            selected: app.selected_ship(),
        },
        ships_area,
    );
    // The market where the selected ship is, or where it's heading.
    if let Some(ship) = world.ship(app.selected_ship()) {
        let system = match ship.location {
            Location::Docked(at) => at,
            Location::InTransit { to, .. } => to,
        };
        frame.render_widget(MarketPanel { world, system }, market_area);
    }
    app.log_view().render(frame, log_area);
    app.input_line().render(frame, input_area);
}
