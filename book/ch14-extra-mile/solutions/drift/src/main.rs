// In your project these imports are `drift::`. The reference crate's library
// is named `drift_ref_ch14` so it can't clash with yours.
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use clap::Parser;
use drift_ref_ch14::app::{App, AppEvent};
use drift_ref_ch14::cli::{Cli, CliCommand};
use drift_ref_ch14::config::{ConfigFile, DEFAULT_CONFIG_FILE, Settings};
use drift_ref_ch14::domain::World;
use drift_ref_ch14::journal::{self, Journal};
use drift_ref_ch14::keymap::Keymap;
use drift_ref_ch14::sim::SimHandle;
use drift_ref_ch14::store::Store;
use drift_ref_ch14::ui::Theme;
use drift_ref_ch14::{export, scenario, ui};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use tokio::runtime::Runtime;
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::mpsc;

/// Events waiting for the UI. Plenty for bursts of typing; if it ever
/// fills, the senders wait (backpressure) rather than drop keys.
const EVENT_QUEUE: usize = 256;

fn main() -> Result<()> {
    // `parse` prints help, `--version`, or a usage error and exits by
    // itself. Anything after this line has valid arguments.
    let cli = Cli::parse();
    let settings = load_settings(&cli)?;
    init_logging().context("could not set up logging to drift.log")?;
    tracing::info!(?settings.save, "drift starting");

    // Since Chapter 12 the runtime is multi-threaded: the simulation and
    // the persist task run on its worker threads, in the background, while
    // this thread runs the UI.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .context("could not start the async runtime")?;

    match &cli.command {
        None | Some(CliCommand::Play { .. }) => play(&runtime, &settings),
        Some(CliCommand::Export { out }) => runtime.block_on(export_game(&settings, out)),
        Some(CliCommand::Import { file, force }) => {
            runtime.block_on(import_game(&settings, file, *force))
        }
        Some(CliCommand::Replay { journal, .. }) => replay(&settings, journal),
        #[cfg(feature = "sync")]
        Some(CliCommand::Sync) => runtime.block_on(sync_now(&settings)),
    }
}

/// The config file named by `--config` (which must exist), or
/// `drift.toml` if there is one, layered with the environment and `cli`.
fn load_settings(cli: &Cli) -> Result<Settings> {
    let file = match &cli.config {
        Some(path) => ConfigFile::load(path, true)?,
        None => ConfigFile::load(Path::new(DEFAULT_CONFIG_FILE), false)?,
    };
    Ok(Settings::resolve(
        &file,
        |name| std::env::var(name).ok(),
        cli,
    )?)
}

/// Open the save file: a replica of the remote database if sync is set
/// up and compiled in, otherwise a local file.
async fn open_store(settings: &Settings) -> Result<Store> {
    let save = settings.save.display().to_string();
    #[cfg(feature = "sync")]
    if let Some(url) = &settings.sync_url {
        let token = settings
            .sync_token
            .clone()
            .context("sync.url is set but DRIFT_SYNC_TOKEN isn't")?;
        tracing::info!(url, "opening an embedded replica");
        return Store::open_replica(&settings.save, url.clone(), token)
            .await
            .with_context(|| format!("could not sync {save} with {url}"));
    }
    #[cfg(not(feature = "sync"))]
    if settings.sync_url.is_some() {
        // Not an error: the game still works, locally.
        eprintln!(
            "note: sync.url is set, but this build of Drift has no sync support \
             (build with `--features sync`). Using the local save file only."
        );
    }
    Store::open(&settings.save)
        .await
        .with_context(|| format!("could not open the save file {save}"))
}

fn play(runtime: &Runtime, settings: &Settings) -> Result<()> {
    let store = runtime.block_on(open_store(settings))?;
    let world = runtime.block_on(starting_world(&store, settings))?;

    let first_ship = world
        .ships()
        .next()
        .map(|ship| ship.id)
        .context("the galaxy has no ships")?;

    // `spawn` calls `tokio::spawn`, which needs to know which runtime to
    // use. `enter` makes this runtime the current one until the guard drops.
    let config = settings.sim;
    let sim = {
        let _guard = runtime.enter();
        SimHandle::spawn(world, config, Some(store))
    };

    let mut app = App::remote(sim.snapshot(), first_ship, config.speed);
    if !settings.color {
        app.set_theme(Theme::plain());
    }
    load_keys(&mut app, &settings.keys);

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

/// A galaxy file from the settings, or the saved game, or a new one.
async fn starting_world(store: &Store, settings: &Settings) -> Result<World> {
    let seed = seed(settings);
    if let Some(path) = &settings.galaxy {
        tracing::info!(?path, seed, "new game from file");
        return world_from_galaxy(path, seed);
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

fn world_from_galaxy(path: &Path, seed: u64) -> Result<World> {
    let src = std::fs::read_to_string(path)
        .with_context(|| format!("could not read galaxy file {}", path.display()))?;
    scenario::from_source(&src, seed)
        .map_err(|e| anyhow!("{}: {e}\n{}", path.display(), e.snippet()))
}

/// The seed from the settings, or one from the clock. It's written to
/// drift.log, so any game can be replayed with `--seed`.
fn seed(settings: &Settings) -> u64 {
    settings.seed.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs())
    })
}

/// `drift export`: the saved game as JSON, to a file or standard output.
async fn export_game(settings: &Settings, out: &PathBuf) -> Result<()> {
    let store = open_store(settings).await?;
    let world = store
        .load()
        .await?
        .with_context(|| format!("{} holds no saved game", settings.save.display()))?;
    let text = export::export(&world);
    if out.as_os_str() == "-" {
        std::io::stdout().write_all(text.as_bytes())?;
    } else {
        std::fs::write(out, text).with_context(|| format!("could not write {}", out.display()))?;
        eprintln!(
            "exported tick {} to {}",
            world.current_tick(),
            out.display()
        );
    }
    Ok(())
}

/// `drift import`: replace the saved game with an export.
async fn import_game(settings: &Settings, file: &Path, force: bool) -> Result<()> {
    let text = std::fs::read_to_string(file)
        .with_context(|| format!("could not read {}", file.display()))?;
    let world = export::import(&text).with_context(|| file.display().to_string())?;
    let store = open_store(settings).await?;
    if store.has_game().await? && !force {
        bail!(
            "{} already holds a saved game; add --force to replace it",
            settings.save.display()
        );
    }
    store.save(&world, &[]).await?;
    eprintln!(
        "imported tick {} into {}",
        world.current_tick(),
        settings.save.display()
    );
    Ok(())
}

/// `drift replay`: replay a journal on a fresh game and print the world.
fn replay(settings: &Settings, path: &Path) -> Result<()> {
    let seed = settings
        .seed
        .context("replay needs the game's seed: --seed N (it's in drift.log)")?;
    let start = match &settings.galaxy {
        Some(galaxy) => world_from_galaxy(galaxy, seed)?,
        None => scenario::starter_world(seed),
    };
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("could not read {}", path.display()))?;
    let journal = Journal::parse(&text).with_context(|| path.display().to_string())?;
    let world = journal::replay(start, &journal).with_context(|| path.display().to_string())?;
    print!("{}", world.dump());
    Ok(())
}

/// `drift sync`: pull the latest changes now.
#[cfg(feature = "sync")]
async fn sync_now(settings: &Settings) -> Result<()> {
    if settings.sync_url.is_none() {
        bail!("set sync.url in drift.toml (or DRIFT_SYNC_URL) first");
    }
    let store = open_store(settings).await?;
    let frames = store.sync().await?;
    eprintln!("synced {frames} frames into {}", settings.save.display());
    Ok(())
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

/// Apply the key bindings file, if there is one. A broken file isn't
/// fatal: the game starts with the default keys and says what was wrong.
fn load_keys(app: &mut App, path: &Path) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return; // no file: the defaults
    };
    let file = path.display();
    let mut keymap = Keymap::default();
    match keymap.apply_config(&text) {
        Ok(()) => {
            tracing::info!(%file, "loaded key bindings");
            app.set_keymap(keymap);
        }
        Err(err) => {
            tracing::warn!(%file, error = %err, "ignoring key bindings");
            app.notify(format!("Error: {file}: {err} (using the default keys)"));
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
