//! The application core: state + actions + update. No terminal, no drawing.
//!
//! This is the Elm architecture (TEA) in miniature:
//!
//! ```text
//!   key press ──action_for_key──▶ Action ──App::update──▶ new App state ──ui::render──▶ screen
//! ```
//!
//! Everything here is plain data and plain functions, so it's unit-testable
//! without a terminal. `ui.rs` only *reads* an `&App`; `main.rs` only wires
//! events to actions.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use std::sync::Arc;

use crate::command::{Command, ParseError, parse_command};
use crate::domain::{Commodity, Ship, ShipId, TradeError, TradeRecord, TravelError, World};
use crate::error::report;
use crate::orders;
use crate::sim::{Request, SimEvent, Speed};
use crate::ui::{Component, InputLine, LogView};

/// Everything the user can *do*, independent of which key does it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Input(char),
    Backspace,
    Delete,
    CursorLeft,
    CursorRight,
    Home,
    End,
    HistoryPrev,
    HistoryNext,
    ScrollUp,
    ScrollDown,
    Submit,
    Quit,
}

/// Map a raw key event to an action. Pure, so it's trivially testable.
pub fn action_for_key(key: KeyEvent) -> Option<Action> {
    // Windows reports both press and release, so only act on presses.
    if key.kind != KeyEventKind::Press {
        return None;
    }
    match (key.code, key.modifiers) {
        (KeyCode::Char('c'), KeyModifiers::CONTROL) | (KeyCode::Esc, _) => Some(Action::Quit),
        (KeyCode::Enter, _) => Some(Action::Submit),
        (KeyCode::Backspace, _) => Some(Action::Backspace),
        (KeyCode::Delete, _) => Some(Action::Delete),
        (KeyCode::Left, _) => Some(Action::CursorLeft),
        (KeyCode::Right, _) => Some(Action::CursorRight),
        (KeyCode::Home, _) => Some(Action::Home),
        (KeyCode::End, _) => Some(Action::End),
        (KeyCode::Up, _) => Some(Action::HistoryPrev),
        (KeyCode::Down, _) => Some(Action::HistoryNext),
        (KeyCode::PageUp, _) => Some(Action::ScrollUp),
        (KeyCode::PageDown, _) => Some(Action::ScrollDown),
        (KeyCode::Char(c), KeyModifiers::NONE | KeyModifiers::SHIFT) => Some(Action::Input(c)),
        _ => None,
    }
}

/// Who owns the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// The app does: commands run here, at once. Tests, and Chapters 1–9.
    Local,
    /// The simulation task does: world-changing commands become
    /// [`Request`]s, and the world is a snapshot the sim sent us.
    Remote,
}

pub struct App {
    /// An `Arc` since Chapter 10. In remote mode it's the sim's latest
    /// snapshot, shared, never changed here. In local mode the app is its
    /// only owner, so `Arc::make_mut` hands out `&mut World` without
    /// copying anything (it copies only if the `Arc` is shared).
    world: Arc<World>,
    mode: Mode,
    /// Requests for the simulation, waiting for `main` to send them.
    outbox: Vec<Request>,
    speed: Speed,
    selected: ShipId,
    input: InputLine,
    log: LogView,
    should_quit: bool,
    /// Trades made since the last `take_trades`, waiting to be saved.
    /// The app doesn't know about the database: it only reports what
    /// happened, and `main` decides what to do with it.
    unsaved_trades: Vec<TradeRecord>,
}

impl App {
    pub fn new(world: World, selected: ShipId) -> App {
        let mut log = LogView::new();
        log.push("Welcome to Drift. Type `help` for commands.");
        App {
            world: Arc::new(world),
            mode: Mode::Local,
            outbox: Vec::new(),
            speed: Speed::Paused,
            selected,
            input: InputLine::new(),
            log,
            should_quit: false,
            unsaved_trades: Vec::new(),
        }
    }

    /// An app whose world lives in the simulation task: `world` is its
    /// first snapshot. World-changing commands are queued for
    /// [`take_requests`](App::take_requests) instead of run here.
    pub fn remote(world: Arc<World>, selected: ShipId, speed: Speed) -> App {
        let mut app = App::new(World::new(), selected);
        app.world = world;
        app.mode = Mode::Remote;
        app.speed = speed;
        app
    }

    /// Hand over the requests queued since the last call. Like
    /// `take_trades`: the app says what it wants, and `main` (which knows
    /// about channels) sends it. The app stays testable without a runtime.
    pub fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.outbox)
    }

    /// Show a newer snapshot from the simulation.
    pub fn set_world(&mut self, world: Arc<World>) {
        self.world = world;
    }

    /// React to something that happened in the simulation.
    pub fn on_event(&mut self, event: &SimEvent) {
        match event {
            SimEvent::Replied { outcome, .. } => match outcome {
                Ok(message) => self.log.push(message.clone()),
                Err(error) => self.log.push(format!("Error: {error}")),
            },
            SimEvent::Arrived { ship, system } => {
                let ship = self.world.ship(*ship).map_or("A ship", |s| s.name.as_str());
                let system = self.world.system(*system).map_or("?", |s| s.name.as_str());
                self.log.push(format!("{ship} arrived at {system}"));
            }
            SimEvent::SpeedChanged(speed) => {
                self.speed = *speed;
                self.log.push(format!("Speed: {}", speed.name()));
            }
            SimEvent::SaveFailed(error) => self.log.push(format!("Error: could not save: {error}")),
            SimEvent::Ticked(_) | SimEvent::Saved { .. } => {}
        }
    }

    /// The simulation's speed, as last reported.
    pub fn speed(&self) -> Speed {
        self.speed
    }

    /// Hand over (and forget) the trades made since the last call.
    /// `mem::take` swaps in an empty Vec and returns the old one.
    pub fn take_trades(&mut self) -> Vec<TradeRecord> {
        std::mem::take(&mut self.unsaved_trades)
    }

    /// Show a message from outside the app, e.g. a save error.
    pub fn notify(&mut self, message: impl Into<String>) {
        self.log.push(message.into());
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn selected_ship(&self) -> ShipId {
        self.selected
    }

    pub fn input(&self) -> &str {
        self.input.text()
    }

    pub fn log(&self) -> &[String] {
        self.log.lines()
    }

    /// The components themselves, for `ui::render`.
    pub fn input_line(&self) -> &InputLine {
        &self.input
    }

    pub fn log_view(&self) -> &LogView {
        &self.log
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    /// Route each action to whoever owns it. Quitting is the app's.
    /// Scrolling is the log's. Everything else goes to the input line, and
    /// a submitted line comes back as its `Output`.
    pub fn update(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
            Action::ScrollUp | Action::ScrollDown => {
                // The log's Output is `Infallible`: a type with no values. A
                // match on it needs no arms, and the compiler accepts that as
                // exhaustive, which proves this branch can never run.
                if let Some(never) = self.log.handle(action) {
                    match never {}
                }
            }
            _ => {
                if let Some(line) = self.input.handle(action) {
                    self.run(&line);
                }
            }
        }
    }

    fn run(&mut self, line: &str) {
        self.log.push(format!("> {line}"));

        let command = match parse_command(line) {
            Ok(command) => command,
            Err(err) => {
                tracing::warn!(command = line, error = ?err, "could not parse");
                self.log.push(format!("Error: {}", report(&err)));
                return;
            }
        };
        // In remote mode, world-changing commands go to the simulation.
        // The reply arrives later, as a `SimEvent::Replied`.
        if self.mode == Mode::Remote && command.changes_world() {
            self.outbox.push(Request::Order {
                ship: self.selected,
                command,
            });
            return;
        }
        let outcome = self.execute(command);

        // This is the error *boundary*: below here, errors are values that
        // callers can match on. Here, they become a message for the player
        // and an event in the log file.
        match outcome {
            Ok(message) => {
                tracing::info!(command = line, %message, "command succeeded");
                self.log.push(message);
            }
            Err(err) => {
                // `?err` records the Debug form: useful in a log file, never
                // shown to the player.
                tracing::warn!(command = line, error = ?err, "command failed");
                self.log.push(format!("Error: {}", report(&err)));
            }
        }
    }

    /// Run a command against the selected ship. `Ok` carries the message
    /// for the log.
    fn execute(&mut self, command: Command) -> Result<String, AppError> {
        if command.changes_world() {
            // Local mode: we own the world. `make_mut` gives `&mut World`.
            let world = Arc::make_mut(&mut self.world);
            let applied = orders::apply(world, self.selected, &command)?;
            self.unsaved_trades.extend(applied.trade);
            return Ok(applied.message);
        }
        match command {
            Command::SelectShip(id) => {
                let ship = self.world.ship(id).ok_or(AppError::UnknownShip(id))?;
                let message = format!("Selected {} ({id})", ship.name);
                self.selected = id;
                Ok(message)
            }
            Command::Routes => self.routes(),
            Command::Speed(speed) => match self.mode {
                Mode::Remote => {
                    self.outbox.push(Request::SetSpeed(speed));
                    Ok(format!("Setting speed: {}", speed.name()))
                }
                Mode::Local => Err(AppError::NoSimulation),
            },
            // Handled above.
            Command::Buy { .. }
            | Command::Sell { .. }
            | Command::Go { .. }
            | Command::Wait { .. } => {
                unreachable!("world-changing commands go through orders::apply")
            }
            Command::Help => Ok(HELP.to_string()),
            Command::Quit => {
                self.should_quit = true;
                Ok("Goodbye".to_string())
            }
        }
    }

    /// The three most profitable trades from the selected ship's system.
    fn routes(&self) -> Result<String, AppError> {
        let ship = self.selected_ship_ref()?;
        let at = ship.docked_at().ok_or(AppError::NotDocked(ship.id))?;
        let here = self.world.system(at).map_or("?", |s| s.name.as_str());
        let ideas: Vec<String> = self
            .world
            .trade_ideas(at)
            .iter()
            .take(3)
            .map(|idea| {
                let to = self.world.system(idea.to).map_or("?", |s| s.name.as_str());
                format!("{} → {to} +{}/unit", idea.commodity, idea.profit_per_unit)
            })
            .collect();
        if ideas.is_empty() {
            return Ok(format!("No profitable trades from {here}"));
        }
        Ok(format!("Best from {here}: {}", ideas.join(" · ")))
    }

    fn selected_ship_ref(&self) -> Result<&Ship, AppError> {
        self.world
            .ship(self.selected)
            .ok_or(AppError::UnknownShip(self.selected))
    }
}

/// Everything that can go wrong running a command.
///
/// The `Buy`/`Sell`/`Travel` variants add *context* (what we were trying
/// to do) and keep the domain error as their `source`. Their messages don't
/// repeat the source's text, so `report` prints each layer once:
/// `could not buy 500 Food: not enough in stock: asked for 500, 100 available`.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error("could not buy {quantity} {commodity}")]
    Buy {
        quantity: u32,
        commodity: Commodity,
        #[source]
        source: TradeError,
    },
    #[error("could not sell {quantity} {commodity}")]
    Sell {
        quantity: u32,
        commodity: Commodity,
        #[source]
        source: TradeError,
    },
    #[error("could not depart for {destination}")]
    Travel {
        destination: String,
        #[source]
        source: TravelError,
    },
    #[error("unknown system '{0}'")]
    UnknownSystem(String),
    #[error("no ship {0}")]
    UnknownShip(ShipId),
    #[error("{0} is not docked")]
    NotDocked(ShipId),
    #[error("speed controls need the live simulation")]
    NoSimulation,
    /// A programming error: `orders::apply` was given a command that
    /// doesn't change the world.
    #[error("not an order: {0}")]
    NotAnOrder(String),
}

const HELP: &str = "Commands: buy <n|all> <commodity> · sell <n|all> <commodity> · go <system> · wait [n] · ship <id> · routes · pause · resume · speed <0|1|4> · quit";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releases_are_ignored() {
        let mut key = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
        key.kind = KeyEventKind::Release;
        assert_eq!(action_for_key(key), None);
    }
}
