// In your project these imports are `drift::`. The reference crate's library
// is named `drift_ref_ch04` so it can't clash with yours.
use std::fs::File;
use std::sync::Mutex;

use anyhow::{Context, Result};
use drift_ref_ch04::app::{App, action_for_key};
use drift_ref_ch04::domain::ShipId;
use drift_ref_ch04::{scenario, ui};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};

/// `main` is the outermost error boundary, so it uses `anyhow`: every error
/// type converts into `anyhow::Error` with `?`, and `.context` explains what
/// we were doing. If `main` returns `Err`, Rust prints it with `{:?}`, which
/// for anyhow shows the whole chain.
fn main() -> Result<()> {
    init_logging().context("could not set up logging to drift.log")?;
    tracing::info!("drift starting");

    let mut app = App::new(scenario::starter_world(), ShipId(1));
    // init: raw mode + alternate screen, and a panic hook that restores the
    // terminal if we crash. Always pair it with restore().
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();

    tracing::info!("drift exiting");
    result.context("the terminal stopped responding")
}

/// The TUI owns stdout, so anything printed there would corrupt the screen.
/// Logs go to a file instead: `tail -f drift.log` in a second terminal.
fn init_logging() -> Result<()> {
    let file = File::create("drift.log")?;
    tracing_subscriber::fmt()
        // A File isn't safe to share between threads by itself, so the
        // subscriber needs it wrapped in a Mutex. Chapter 10 explains why.
        .with_writer(Mutex::new(file))
        .with_ansi(false)
        .init();
    Ok(())
}

/// The event loop: draw, wait for a key, update. `?` sends any I/O error
/// straight back to main, which restores the terminal before returning it.
fn run(terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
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
