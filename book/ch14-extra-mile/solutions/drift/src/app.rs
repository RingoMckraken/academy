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

use std::sync::{Arc, LazyLock};

use ratatui::crossterm::event::KeyEvent;

use crate::command::{Command, ParseError, Quantity, parse_command};
use crate::domain::{
    Commodity, Location, Ship, ShipId, Side, TradeError, TradeRecord, TravelError, World,
};
use crate::error::report;
use crate::journal::Journal;
use crate::keymap::{KeyContext, Keymap};
use crate::orders;
use crate::sim::{Request, SimEvent, Speed};
use crate::ui::{
    Component, ConfirmDialog, FleetScreen, InputLine, LogView, MarketScreen, Outcome, Theme,
    TradeDialog, TradeIntent, TradeOrder, TradeTerms,
};

/// Everything the user can *do*, independent of which key does it.
///
/// Since Chapter 11 the keys live in a [`Keymap`], so this enum is the
/// whole vocabulary of the UI: anything not listed here can't be bound to
/// a key, and anything listed can.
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
    /// Leave at once. Ctrl+C.
    Quit,
    /// Ask first. `q` while browsing.
    RequestQuit,
    /// Close a dialog, clear the command line, or leave a table.
    Cancel,
    FocusNext,
    FocusPrev,
    ToggleHelp,
    Show(Screen),
    SelectPrev,
    SelectNext,
    Buy,
    Sell,
    /// Bound to a key to *unbind* it (`none` in keys.conf). Never reaches
    /// `App::update`: the keymap swallows it.
    Ignore,
}

/// The screens, in tab order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Screen {
    /// Systems, ships and the local market at a glance: the Chapter 3–10 view.
    #[default]
    Bridge,
    Map,
    Market,
    Fleet,
}

impl Screen {
    pub const ALL: [Screen; 4] = [Screen::Bridge, Screen::Map, Screen::Market, Screen::Fleet];

    pub fn title(self) -> &'static str {
        match self {
            Screen::Bridge => "Bridge",
            Screen::Map => "Map",
            Screen::Market => "Market",
            Screen::Fleet => "Fleet",
        }
    }
}

/// Which part of the screen gets keys when no dialog is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Focus {
    #[default]
    Command,
    Screen,
}

/// A box on top of the screen that takes every key until it closes.
///
/// The trade dialog is `Box`ed because it's much bigger than the other
/// variants (it holds a whole `InputLine`), and an enum is as big as its
/// biggest variant. Boxing it keeps `Option<Overlay>` small for the
/// common case, no dialog at all. Clippy's `large_enum_variant` lint
/// points this out.
#[derive(Debug, Clone)]
pub enum Overlay {
    Help,
    Confirm(ConfirmDialog),
    Trade(Box<TradeDialog>),
}

/// Everything that can happen to the app, from any source, as one type.
///
/// `main` merges the keyboard, the simulation's snapshots and its events
/// into one channel of these. The app handles them one at a time, in
/// order, and never needs to know where they came from.
#[derive(Debug, Clone)]
pub enum AppEvent {
    Key(KeyEvent),
    Snapshot(Arc<World>),
    Sim(SimEvent),
    /// The terminal changed size. Nothing to update: the next draw uses
    /// the new size. It's an event so that a redraw happens at all.
    Resize,
}

/// The default bindings, built once. `LazyLock` runs the closure on first
/// use and hands every later caller the same value.
static DEFAULT_KEYMAP: LazyLock<Keymap> = LazyLock::new(Keymap::default);

/// What a key means with the default bindings while typing. Kept from
/// Chapter 3, so the early tests still describe the command line's keys.
/// The app itself looks keys up in its own (configurable) [`Keymap`].
pub fn action_for_key(key: KeyEvent) -> Option<Action> {
    DEFAULT_KEYMAP.lookup(KeyContext::Typing, key)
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
    screen: Screen,
    focus: Focus,
    overlay: Option<Overlay>,
    keymap: Keymap,
    theme: Theme,
    input: InputLine,
    log: LogView,
    market: MarketScreen,
    fleet: FleetScreen,
    should_quit: bool,
    /// Trades made since the last `take_trades`, waiting to be saved.
    /// The app doesn't know about the database: it only reports what
    /// happened, and `main` decides what to do with it.
    unsaved_trades: Vec<TradeRecord>,
    /// Orders that changed the world in local mode, for replay.
    journal: Journal,
}

impl App {
    pub fn new(world: World, selected: ShipId) -> App {
        let mut log = LogView::new();
        log.push("Welcome to Drift. Type `help` for commands.");
        let mut app = App {
            world: Arc::new(world),
            mode: Mode::Local,
            outbox: Vec::new(),
            speed: Speed::Paused,
            selected,
            screen: Screen::default(),
            focus: Focus::default(),
            overlay: None,
            keymap: Keymap::default(),
            theme: Theme::default(),
            input: InputLine::new(),
            log,
            market: MarketScreen::new(),
            fleet: FleetScreen::new(),
            should_quit: false,
            unsaved_trades: Vec::new(),
            journal: Journal::new(),
        };
        app.set_theme(Theme::default());
        app.refresh();
        app
    }

    /// An app whose world lives in the simulation task: `world` is its
    /// first snapshot. World-changing commands are queued for
    /// [`take_requests`](App::take_requests) instead of run here.
    pub fn remote(world: Arc<World>, selected: ShipId, speed: Speed) -> App {
        let mut app = App::new(World::new(), selected);
        app.world = world;
        app.mode = Mode::Remote;
        app.speed = speed;
        app.refresh();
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
        self.refresh();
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

    /// The single entry point for everything from outside: `main` calls
    /// this and nothing else.
    pub fn handle_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::Key(key) => self.handle_key(key),
            AppEvent::Snapshot(world) => self.set_world(world),
            AppEvent::Sim(event) => self.on_event(&event),
            AppEvent::Resize => {}
        }
    }

    /// A key press, looked up in this app's keymap for wherever focus is.
    pub fn handle_key(&mut self, key: KeyEvent) {
        if let Some(action) = self.keymap.lookup(self.key_context(), key) {
            self.update(action);
        }
    }

    /// Which bindings apply right now. A dialog with a text field types;
    /// other dialogs, and focused screens, browse.
    pub fn key_context(&self) -> KeyContext {
        match (&self.overlay, self.focus) {
            (Some(Overlay::Trade(_)), _) | (None, Focus::Command) => KeyContext::Typing,
            (Some(_), _) | (None, Focus::Screen) => KeyContext::Browsing,
        }
    }

    pub fn keymap(&self) -> &Keymap {
        &self.keymap
    }

    pub fn set_keymap(&mut self, keymap: Keymap) {
        self.keymap = keymap;
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Every component keeps its own copy of the theme, so changing it
    /// means telling each of them.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.input.set_theme(theme);
        self.log.set_theme(theme);
        self.market.set_theme(theme);
        self.fleet.set_theme(theme);
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn focus(&self) -> Focus {
        self.focus
    }

    pub fn overlay(&self) -> Option<&Overlay> {
        self.overlay.as_ref()
    }

    pub fn market_screen(&self) -> &MarketScreen {
        &self.market
    }

    pub fn fleet_screen(&self) -> &FleetScreen {
        &self.fleet
    }

    /// The simulation's speed, as last reported.
    pub fn speed(&self) -> Speed {
        self.speed
    }

    /// Hand over (and forget) the trades made since the last call.
    /// `mem::take` swaps in an empty Vec and returns the old one.
    /// The orders this app has applied, up to the current tick. Replaying
    /// it on a copy of the starting world reproduces `self.world()`.
    ///
    /// Local mode only: in remote mode the simulation applies orders, and
    /// this journal stays empty.
    pub fn journal(&self) -> Journal {
        let mut journal = self.journal.clone();
        journal.set_end(self.world.current_tick());
        journal
    }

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

    /// Route each action to whoever owns it, in priority order:
    ///
    /// 1. `Quit` always quits.
    /// 2. An open dialog gets everything else.
    /// 3. App-wide actions: screens, focus, help, scrolling the log.
    /// 4. Whatever has focus: the command line or the current screen.
    ///
    /// Components report back through their `Output`, and only this
    /// method acts on it. Data flows down (`refresh`), actions flow up.
    pub fn update(&mut self, action: Action) {
        if action == Action::Quit {
            self.should_quit = true;
            return;
        }
        // `take` moves the dialog out of `self`, so we can call `&mut self`
        // methods while handling it. It goes back only if it stays open.
        if let Some(overlay) = self.overlay.take() {
            self.overlay = self.update_overlay(overlay, action);
        } else {
            match action {
                Action::Show(screen) => self.screen = screen,
                Action::ToggleHelp => self.overlay = Some(Overlay::Help),
                Action::RequestQuit => {
                    self.overlay = Some(Overlay::Confirm(ConfirmDialog::new(
                        "Quit Drift?",
                        self.theme,
                    )));
                }
                Action::FocusNext | Action::FocusPrev => {
                    self.focus = match self.focus {
                        Focus::Command => Focus::Screen,
                        Focus::Screen => Focus::Command,
                    };
                }
                Action::ScrollUp | Action::ScrollDown => {
                    // The log's Output is `Infallible`: a type with no
                    // values. A match on it needs no arms, and the compiler
                    // accepts that as exhaustive, which proves this branch
                    // can never run.
                    if let Some(never) = self.log.handle(action) {
                        match never {}
                    }
                }
                _ => match self.focus {
                    Focus::Command => {
                        if let Some(line) = self.input.handle(action) {
                            self.run(&line);
                        }
                    }
                    Focus::Screen => self.update_screen(action),
                },
            }
        }
        self.refresh();
    }

    /// Give `action` to the open dialog. Returns the dialog if it's still
    /// open, or `None` if it closed.
    fn update_overlay(&mut self, overlay: Overlay, action: Action) -> Option<Overlay> {
        match overlay {
            Overlay::Help => match action {
                Action::Cancel | Action::ToggleHelp | Action::Submit => None,
                _ => Some(Overlay::Help),
            },
            Overlay::Confirm(mut dialog) => match dialog.handle(action) {
                Some(yes) => {
                    self.should_quit = yes;
                    None
                }
                None => Some(Overlay::Confirm(dialog)),
            },
            Overlay::Trade(mut dialog) => match dialog.handle(action) {
                Some(Outcome::Done(order)) => {
                    self.trade(order);
                    None
                }
                Some(Outcome::Cancelled) => None,
                None => Some(Overlay::Trade(dialog)),
            },
        }
    }

    fn update_screen(&mut self, action: Action) {
        if action == Action::Cancel {
            self.focus = Focus::Command;
            return;
        }
        match self.screen {
            Screen::Market => {
                if let Some(intent) = self.market.handle(action) {
                    self.open_trade(intent);
                }
            }
            Screen::Fleet => {
                if let Some(ship) = self.fleet.handle(action) {
                    self.log.push(format!("> ship {}", ship.0));
                    self.perform(Command::SelectShip(ship), "ship");
                }
            }
            Screen::Bridge | Screen::Map => {}
        }
    }

    /// Rebuild everything derived from the world and the focus. Called
    /// after every change, from one place, so no view can go stale.
    fn refresh(&mut self) {
        self.market.sync(&self.world, self.selected);
        self.fleet.sync(&self.world, self.selected);
        let no_dialog = self.overlay.is_none();
        let on_screen = |screen| no_dialog && self.focus == Focus::Screen && self.screen == screen;
        self.market.set_focused(on_screen(Screen::Market));
        self.fleet.set_focused(on_screen(Screen::Fleet));
        self.input
            .set_focused(no_dialog && self.focus == Focus::Command);
        self.input.set_title(match self.focus {
            Focus::Command => " Command · Tab: screen · F1: help ",
            Focus::Screen => " Command · Tab to type here ",
        });
    }

    /// Open the trade dialog, or say why not.
    fn open_trade(&mut self, intent: TradeIntent) {
        match self.trade_terms(intent) {
            Ok((terms, place)) => {
                self.overlay = Some(Overlay::Trade(Box::new(TradeDialog::new(
                    terms, &place, self.theme,
                ))));
            }
            Err(err) => self.log.push(format!("Error: {}", report(&err))),
        }
    }

    /// The price and the most the player could trade, for the dialog.
    fn trade_terms(&self, intent: TradeIntent) -> Result<(TradeTerms, String), AppError> {
        let ship = self.selected_ship_ref()?;
        let Location::Docked(at) = ship.location else {
            return Err(AppError::NotDocked(ship.id));
        };
        let system = self
            .world
            .system(at)
            .ok_or_else(|| AppError::UnknownSystem(at.to_string()))?;
        let quote = self
            .world
            .quote(at, intent.commodity)
            .ok_or_else(|| AppError::UnknownSystem(system.name.clone()))?;
        let (unit_price, max) = match intent.side {
            Side::Buy => {
                let affordable = self.world.player().credits().amount() / quote.buy.amount().max(1);
                let max = u64::from(system.market.stock_of(intent.commodity))
                    .min(u64::from(ship.cargo.free()))
                    .min(affordable);
                (quote.buy, u32::try_from(max).unwrap_or(u32::MAX))
            }
            Side::Sell => (quote.sell, ship.cargo.quantity_of(intent.commodity)),
        };
        let terms = TradeTerms {
            side: intent.side,
            commodity: intent.commodity,
            unit_price,
            max,
        };
        Ok((terms, system.name.clone()))
    }

    /// A trade from the dialog runs exactly like the same trade typed at
    /// the prompt: it becomes a `Command`, and goes through `perform`.
    fn trade(&mut self, order: TradeOrder) {
        let quantity = match order.quantity {
            Quantity::Exactly(n) => n.to_string(),
            Quantity::All => "all".to_string(),
        };
        let text = format!("{} {quantity} {}", order.side.name(), order.commodity);
        self.log.push(format!("> {text}"));
        let command = match order.side {
            Side::Buy => Command::Buy {
                quantity: order.quantity,
                commodity: order.commodity,
            },
            Side::Sell => Command::Sell {
                quantity: order.quantity,
                commodity: order.commodity,
            },
        };
        self.perform(command, &text);
    }

    fn run(&mut self, line: &str) {
        self.log.push(format!("> {line}"));
        match parse_command(line) {
            Ok(command) => self.perform(command, line),
            Err(err) => {
                tracing::warn!(command = line, error = ?err, "could not parse");
                self.log.push(format!("Error: {}", report(&err)));
            }
        }
    }

    /// Carry out a command, wherever it came from: the prompt, a dialog or
    /// a table. `line` is only for the log file.
    fn perform(&mut self, command: Command, line: &str) {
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
            let tick = world.current_tick();
            let applied = orders::apply(world, self.selected, &command)?;
            self.unsaved_trades.extend(applied.trade);
            // `wait` isn't recorded: replay advances to each order's tick
            // (and to the journal's end) by itself, so time is in the record
            // already.
            if !matches!(command, Command::Wait { .. }) {
                self.journal.record(tick, self.selected, command);
            }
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

const HELP: &str = "Commands: buy <n|all> <commodity> · sell <n|all> <commodity> · go <system> · wait [n] · ship <id> · routes · pause · resume · speed <0|1|4> · quit. Keys: F1";
