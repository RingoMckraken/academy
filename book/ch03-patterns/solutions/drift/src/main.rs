// In your project these imports are `drift::`. The reference crate's library
// is named `drift_ref_ch03` so it can't clash with yours.
use std::io;

use drift_ref_ch03::app::{App, action_for_key};
use drift_ref_ch03::domain::ShipId;
use drift_ref_ch03::{scenario, ui};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};

fn main() -> io::Result<()> {
    let mut app = App::new(scenario::starter_world(), ShipId(1));
    // init: raw mode + alternate screen, and a panic hook that restores the
    // terminal if we crash. Always pair it with restore().
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();
    result
}

/// The event loop: draw, wait for a key, update. `?` sends any I/O error
/// straight back to main, which restores the terminal before returning it.
fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    while !app.should_quit() {
        terminal.draw(|frame| ui::render(app, frame))?;
        if let Event::Key(key) = event::read()?
            && let Some(action) = action_for_key(key)
        {
            app.update(action);
        }
    }
    Ok(())
}
