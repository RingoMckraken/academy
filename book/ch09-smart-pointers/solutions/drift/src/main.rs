// In your project these imports are `drift::`. The reference crate's library
// is named `drift_ref_ch09` so it can't clash with yours.
use std::fs::File;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow};
use drift_ref_ch09::app::{Action, App, action_for_key};
use drift_ref_ch09::error::report;
use drift_ref_ch09::store::Store;
use drift_ref_ch09::{scenario, ui};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};
use tokio::runtime::Runtime;

/// The save file, next to wherever Drift is run from.
const SAVE_FILE: &str = "drift.db";

/// `main` is the outermost error boundary, so it uses `anyhow`: every error
/// type converts into `anyhow::Error` with `?`, and `.context` explains what
/// we were doing. If `main` returns `Err`, Rust prints it with `{:?}`, which
/// for anyhow shows the whole chain.
fn main() -> Result<()> {
    init_logging().context("could not set up logging to drift.log")?;
    tracing::info!("drift starting");

    // Drift's event loop is synchronous: it blocks waiting for a key. So
    // instead of making all of main async, it owns a runtime and uses
    // `block_on` at the few points where it talks to the database. A
    // current-thread runtime is enough: nothing runs in the background yet.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("could not start the async runtime")?;
    let store = runtime
        .block_on(Store::open(SAVE_FILE))
        .with_context(|| format!("could not open the save file {SAVE_FILE}"))?;

    let seed = seed();
    // `cargo run -- my.galaxy` starts a new game from a galaxy file. With no
    // argument, Drift resumes the saved game, or starts the built-in galaxy.
    let world = match std::env::args().nth(1) {
        Some(path) => {
            let src = std::fs::read_to_string(&path)
                .with_context(|| format!("could not read galaxy file {path}"))?;
            tracing::info!(path, seed, "new game from file");
            scenario::from_source(&src, seed)
                .map_err(|e| anyhow!("{path}: {e}\n{}", e.snippet()))?
        }
        None => match runtime
            .block_on(store.load())
            .context("could not load the saved game")?
        {
            Some(world) => {
                tracing::info!(tick = world.current_tick(), "resumed saved game");
                world
            }
            None => {
                tracing::info!(seed, "new game");
                scenario::starter_world(seed)
            }
        },
    };
    // Save straight away, so a new game exists on disk from the start.
    runtime
        .block_on(store.save(&world, &[]))
        .context("could not save the new game")?;

    let first_ship = world
        .ships()
        .next()
        .map(|ship| ship.id)
        .context("the galaxy has no ships")?;
    let mut app = App::new(world, first_ship);
    // init: raw mode + alternate screen, and a panic hook that restores the
    // terminal if we crash. Always pair it with restore().
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app, &runtime, &store);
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
fn run(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    runtime: &Runtime,
    store: &Store,
) -> std::io::Result<()> {
    while !app.should_quit() {
        terminal.draw(|frame| ui::render(app, frame))?;
        if let Event::Key(key) = event::read()?
            && let Some(action) = action_for_key(key)
        {
            app.update(action);
            // Every command may have changed the world: save after each.
            if action == Action::Submit {
                autosave(app, runtime, store);
            }
        }
    }
    // Quitting with Esc skips the Submit above, so save once more.
    autosave(app, runtime, store);
    Ok(())
}

/// Save the world and any new trades. A failed save doesn't end the game:
/// the player sees the error and can keep playing (and the next save may
/// succeed).
fn autosave(app: &mut App, runtime: &Runtime, store: &Store) {
    let trades = app.take_trades();
    if let Err(err) = runtime.block_on(store.save(app.world(), &trades)) {
        tracing::error!(error = ?err, lost_trades = trades.len(), "save failed");
        app.notify(format!("Error: could not save: {}", report(&err)));
    }
}
