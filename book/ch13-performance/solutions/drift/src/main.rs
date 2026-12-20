// In your project these imports are `drift::`. The reference crate's library
// is named `drift_ref_ch13` so it can't clash with yours.
use std::fs::File;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow};
use drift_ref_ch13::app::{App, AppEvent};
use drift_ref_ch13::domain::World;
use drift_ref_ch13::keymap::Keymap;
use drift_ref_ch13::sim::{SimConfig, SimHandle};
use drift_ref_ch13::store::Store;
use drift_ref_ch13::ui::Theme;
use drift_ref_ch13::{scenario, ui};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::mpsc;

/// The save file, next to wherever Drift is run from.
const SAVE_FILE: &str = "drift.db";

/// Optional key bindings, next to wherever Drift is run from.
const KEYS_FILE: &str = "keys.conf";

/// Events waiting for the UI. Plenty for bursts of typing; if it ever
/// fills, the senders wait (backpressure) rather than drop keys.
const EVENT_QUEUE: usize = 256;

fn main() -> Result<()> {
    init_logging().context("could not set up logging to drift.log")?;
    tracing::info!("drift starting");

    // Since Chapter 12 the runtime is multi-threaded: the simulation and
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
    // https://no-color.org: if NO_COLOR is set (to anything but ""), no colors.
    if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        app.set_theme(Theme::plain());
    }
    load_keys(&mut app);

    let events = {
        let _guard = runtime.enter();
        merge_events(&sim)
    };
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app, &sim, events);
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

/// Apply keys.conf, if there is one. A broken file isn't fatal: the game
/// starts with the default keys and says what was wrong.
fn load_keys(app: &mut App) {
    let Ok(text) = std::fs::read_to_string(KEYS_FILE) else {
        return; // no file: the defaults
    };
    let mut keymap = Keymap::default();
    match keymap.apply_config(&text) {
        Ok(()) => {
            tracing::info!(file = KEYS_FILE, "loaded key bindings");
            app.set_keymap(keymap);
        }
        Err(err) => {
            tracing::warn!(file = KEYS_FILE, error = %err, "ignoring key bindings");
            app.notify(format!(
                "Error: {KEYS_FILE}: {err} (using the default keys)"
            ));
        }
    }
}

/// Merge every source of events into one channel:
///
/// ```text
///  keyboard thread ──┐
///  sim snapshots ────┼──▶ mpsc ──▶ UI loop
///  sim events ───────┘
/// ```
///
/// After this, the UI loop has one thing to wait on. Each source gets a
/// small forwarder, and each forwarder ends by itself when the UI drops
/// the receiver (its `send` fails) or its source closes.
fn merge_events(sim: &SimHandle) -> mpsc::Receiver<AppEvent> {
    let (tx, rx) = mpsc::channel(EVENT_QUEUE);

    // The keyboard. `event::read` blocks, so it gets a plain thread rather
    // than a task: a blocking call inside a task would stall a runtime
    // worker. `blocking_send` is the thread-side way into an async channel.
    let keys = tx.clone();
    std::thread::spawn(move || {
        loop {
            let event = match event::read() {
                Ok(Event::Key(key)) if key.kind != KeyEventKind::Release => AppEvent::Key(key),
                Ok(Event::Resize(..)) => AppEvent::Resize,
                Ok(_) => continue,
                Err(err) => {
                    tracing::error!(%err, "could not read the terminal");
                    return;
                }
            };
            if keys.blocking_send(event).is_err() {
                return; // the UI is gone
            }
        }
    });

    // Snapshots: a `watch` keeps only the newest, so a slow UI skips
    // straight to the latest world instead of drawing every one.
    let mut snapshots = sim.snapshots();
    let worlds = tx.clone();
    tokio::spawn(async move {
        while snapshots.changed().await.is_ok() {
            let world = snapshots.borrow_and_update().clone();
            if worlds.send(AppEvent::Snapshot(world)).await.is_err() {
                return;
            }
        }
    });

    // Events: a `broadcast` keeps every one. If the UI falls far behind,
    // the oldest are dropped and we hear how many.
    let mut events = sim.subscribe();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => {
                    if tx.send(AppEvent::Sim(event)).await.is_err() {
                        return;
                    }
                }
                Err(RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "the UI fell behind the simulation's events");
                }
                Err(RecvError::Closed) => return,
            }
        }
    });
    rx
}

/// The event loop: wait for something to happen, handle *everything*
/// that's queued, then draw once.
///
/// Draining before drawing matters. A paste or a burst of sim events can
/// queue dozens of events, and drawing after each one would fall behind.
/// Draining means one frame per batch, however big the batch.
///
/// Nothing here polls. When nothing happens, the loop sleeps in
/// `blocking_recv`, using no CPU at all. (Chapter 10's loop woke up 30
/// times a second to check.)
fn run(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    sim: &SimHandle,
    mut events: mpsc::Receiver<AppEvent>,
) -> std::io::Result<()> {
    terminal.draw(|frame| ui::render(app, frame))?;
    while let Some(event) = events.blocking_recv() {
        app.handle_event(event);
        while let Ok(event) = events.try_recv() {
            app.handle_event(event);
        }
        for request in app.take_requests() {
            sim.send(request);
        }
        if app.should_quit() {
            break;
        }
        terminal.draw(|frame| ui::render(app, frame))?;
    }
    Ok(())
}
