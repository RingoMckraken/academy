// In your project these imports are `drift::`. The reference crate's library
// is named `drift_ref_ch07` so it can't clash with yours.
use std::fs::File;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow};
use drift_ref_ch07::app::{App, action_for_key};
use drift_ref_ch07::{scenario, ui};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};

/// `main` is the outermost error boundary, so it uses `anyhow`: every error
/// type converts into `anyhow::Error` with `?`, and `.context` explains what
/// we were doing. If `main` returns `Err`, Rust prints it with `{:?}`, which
/// for anyhow shows the whole chain.
fn main() -> Result<()> {
    init_logging().context("could not set up logging to drift.log")?;
    tracing::info!("drift starting");

    let seed = seed();
    // `cargo run -- my.galaxy` loads a galaxy file; no argument means the
    // built-in one.
    let world = match std::env::args().nth(1) {
        Some(path) => {
            let src = std::fs::read_to_string(&path)
                .with_context(|| format!("could not read galaxy file {path}"))?;
            // The error owns its message and snippet, so it can outlive `src`.
            scenario::from_source(&src, seed)
                .map_err(|e| anyhow!("{path}: {e}\n{}", e.snippet()))?
        }
        None => scenario::starter_world(seed),
    };
    tracing::info!(seed, systems = world.systems().len(), "starting world");
    let first_ship = world
        .ships()
        .next()
        .map(|ship| ship.id)
        .context("the galaxy has no ships")?;
    let mut app = App::new(world, first_ship);
    // init: raw mode + alternate screen, and a panic hook that restores the
    // terminal if we crash. Always pair it with restore().
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();

    tracing::info!("drift exiting");
    result.context("the terminal stopped responding")
}

/// `DRIFT_SEED=42 cargo run` replays a specific game. Otherwise the clock
/// picks a seed, and it's written to drift.log so you can replay it later.
fn seed() -> u64 {
    std::env::var("DRIFT_SEED")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs())
        })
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
