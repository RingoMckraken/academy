// In your project these imports are `drift::`. The reference crate's library
// is named `drift_ref_ch10` so it can't clash with yours.
use std::fs::File;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow};
use drift_ref_ch10::app::{App, action_for_key};
use drift_ref_ch10::domain::World;
use drift_ref_ch10::sim::{SimConfig, SimHandle};
use drift_ref_ch10::store::Store;
use drift_ref_ch10::{scenario, ui};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};
use tokio::sync::broadcast::error::TryRecvError;

/// The save file, next to wherever Drift is run from.
const SAVE_FILE: &str = "drift.db";

/// How long the UI waits for a key before checking the simulation again.
/// About 30 frames a second: smooth enough, and idle most of the time.
const FRAME: Duration = Duration::from_millis(33);

fn main() -> Result<()> {
    init_logging().context("could not set up logging to drift.log")?;
    tracing::info!("drift starting");

    // Since Chapter 10 the runtime is multi-threaded: the simulation and
    // the persist task run on its worker threads, in the background, while
    // this thread runs the UI. The UI never awaits anything except at
    // startup and shutdown, so it stays a plain synchronous loop.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .context("could not start the async runtime")?;
    let store = runtime
        .block_on(Store::open(SAVE_FILE))
        .with_context(|| format!("could not open the save file {SAVE_FILE}"))?;
    let world = runtime.block_on(starting_world(&store))?;

    let first_ship = world
        .ships()
        .next()
        .map(|ship| ship.id)
        .context("the galaxy has no ships")?;

    // `spawn` calls `tokio::spawn`, which needs to know which runtime to
    // use. `enter` makes this runtime the current one until the guard drops.
    let config = SimConfig::default();
    let sim = {
        let _guard = runtime.enter();
        SimHandle::spawn(world, config, Some(store))
    };

    let mut app = App::remote(sim.snapshot(), first_ship, config.speed);
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app, &sim);
    ratatui::restore();

    // Stop the simulation and wait for its final save.
    let final_tick = runtime
        .block_on(sim.shutdown())
        .map(|world| world.current_tick());
    tracing::info!(?final_tick, "drift exiting");
    result.context("the terminal stopped responding")
}

/// A galaxy file from the command line, or the saved game, or a new one.
async fn starting_world(store: &Store) -> Result<World> {
    let seed = seed();
    if let Some(path) = std::env::args().nth(1) {
        let src = std::fs::read_to_string(&path)
            .with_context(|| format!("could not read galaxy file {path}"))?;
        tracing::info!(path, seed, "new game from file");
        return scenario::from_source(&src, seed)
            .map_err(|e| anyhow!("{path}: {e}\n{}", e.snippet()));
    }
    match store
        .load()
        .await
        .context("could not load the saved game")?
    {
        Some(world) => {
            tracing::info!(tick = world.current_tick(), "resumed saved game");
            Ok(world)
        }
        None => {
            tracing::info!(seed, "new game");
            Ok(scenario::starter_world(seed))
        }
    }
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
        // Several threads log now (UI, sim, persist), and they all write
        // to one file. The Mutex makes each line one uninterrupted write.
        .with_writer(Mutex::new(file))
        .with_ansi(false)
        .init();
    Ok(())
}

/// The event loop. Each pass: take in whatever the simulation sent, draw,
/// then wait up to one frame for a key.
///
/// Nothing here blocks on the simulation. `has_changed` and `try_recv`
/// return at once, and `event::poll` returns after `FRAME` even if no key
/// was pressed, so new ticks reach the screen while the player is idle.
fn run(terminal: &mut DefaultTerminal, app: &mut App, sim: &SimHandle) -> std::io::Result<()> {
    let mut snapshots = sim.snapshots();
    let mut events = sim.subscribe();
    while !app.should_quit() {
        if snapshots.has_changed().unwrap_or(false) {
            app.set_world(snapshots.borrow_and_update().clone());
        }
        loop {
            match events.try_recv() {
                Ok(event) => app.on_event(&event),
                Err(TryRecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "the UI fell behind the simulation's events");
                }
                Err(TryRecvError::Empty | TryRecvError::Closed) => break,
            }
        }

        terminal.draw(|frame| ui::render(app, frame))?;

        if event::poll(FRAME)?
            && let Event::Key(key) = event::read()?
            && let Some(action) = action_for_key(key)
        {
            app.update(action);
            for request in app.take_requests() {
                sim.send(request);
            }
        }
    }
    Ok(())
}
