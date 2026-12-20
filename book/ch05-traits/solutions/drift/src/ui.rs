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
mod panels;

use ratatui::{
    Frame,
    layout::{Constraint, Layout},
};

pub use component::Component;
pub use input_line::InputLine;
pub use log_view::LogView;
pub use panels::{ShipsPanel, SystemsPanel};

use crate::app::App;

pub fn render(app: &App, frame: &mut Frame) {
    let [main, log_area, input_area] = Layout::vertical([
        Constraint::Min(8),
        Constraint::Length(8),
        Constraint::Length(3),
    ])
    .areas(frame.area());
    let [systems_area, ships_area] =
        Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)]).areas(main);

    frame.render_widget(SystemsPanel { world: app.world() }, systems_area);
    frame.render_widget(
        ShipsPanel {
            world: app.world(),
            selected: app.selected_ship(),
        },
        ships_area,
    );
    app.log_view().render(frame, log_area);
    app.input_line().render(frame, input_area);
}
