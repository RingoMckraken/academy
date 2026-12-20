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

use crate::command::{Command, ParseError, Quantity, parse_command};
use crate::domain::{
    Commodity, Credits, Ship, ShipId, Side, TradeError, TradeRecord, TravelError, World,
};
use crate::error::report;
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

pub struct App {
    world: World,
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
            world,
            selected,
            input: InputLine::new(),
            log,
            should_quit: false,
            unsaved_trades: Vec::new(),
        }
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

        // Parse errors convert into AppError via `#[from]`, and `execute`
        // already returns AppError.
        let outcome = parse_command(line)
            .map_err(AppError::from)
            .and_then(|command| self.execute(command));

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
        let ship_id = self.selected;
        match command {
            Command::Buy {
                quantity,
                commodity,
            } => {
                let quantity = self.resolve_buy(quantity, commodity)?;
                let cost = self
                    .world
                    .buy(ship_id, commodity, quantity)
                    .map_err(|source| AppError::Buy {
                        quantity,
                        commodity,
                        source,
                    })?;
                self.record_trade(Side::Buy, commodity, quantity, cost);
                Ok(format!("Bought {quantity} {commodity} for {cost}"))
            }
            Command::Sell {
                quantity,
                commodity,
            } => {
                let quantity = match quantity {
                    Quantity::Exactly(n) => n,
                    Quantity::All => self.selected_ship_ref()?.cargo.quantity_of(commodity),
                };
                let revenue = self
                    .world
                    .sell(ship_id, commodity, quantity)
                    .map_err(|source| AppError::Sell {
                        quantity,
                        commodity,
                        source,
                    })?;
                self.record_trade(Side::Sell, commodity, quantity, revenue);
                Ok(format!("Sold {quantity} {commodity} for {revenue}"))
            }
            Command::Go { destination } => {
                let system = self
                    .world
                    .system_by_name(&destination)
                    .ok_or_else(|| AppError::UnknownSystem(destination.clone()))?;
                let (to, name) = (system.id, system.name.clone());
                let journey =
                    self.world
                        .travel(ship_id, to)
                        .map_err(|source| AppError::Travel {
                            destination: name.clone(),
                            source,
                        })?;
                let ticks = journey.ticks;
                if journey.route.hops() <= 1 {
                    return Ok(format!("Departing for {name}: {ticks} ticks"));
                }
                let via: Vec<&str> = journey
                    .route
                    .systems
                    .iter()
                    .map(|&id| self.world.system(id).map_or("?", |s| s.name.as_str()))
                    .collect();
                Ok(format!(
                    "Departing for {name}: {} ({} jumps, {ticks} ticks)",
                    via.join(" → "),
                    journey.route.hops()
                ))
            }
            Command::Wait { ticks } => {
                for _ in 0..ticks {
                    self.world.advance();
                }
                Ok(format!("Tick {}", self.world.current_tick()))
            }
            Command::SelectShip(id) => {
                let ship = self.world.ship(id).ok_or(AppError::UnknownShip(id))?;
                let message = format!("Selected {} ({id})", ship.name);
                self.selected = id;
                Ok(message)
            }
            Command::Routes => self.routes(),
            Command::Help => Ok(HELP.to_string()),
            Command::Quit => {
                self.should_quit = true;
                Ok("Goodbye".to_string())
            }
        }
    }

    /// Note a completed trade for the ledger. Trading 0 units is allowed,
    /// but isn't worth a ledger line.
    fn record_trade(&mut self, side: Side, commodity: Commodity, quantity: u32, total: Credits) {
        let Some(system) = self.world.ship(self.selected).and_then(Ship::docked_at) else {
            return; // can't happen: trading requires being docked
        };
        if quantity == 0 {
            return;
        }
        self.unsaved_trades.push(TradeRecord {
            tick: self.world.current_tick(),
            ship: self.selected,
            system,
            commodity,
            side,
            quantity,
            // Exact: the total was computed as unit price × quantity.
            unit_price: Credits::new(total.amount() / u64::from(quantity)),
        });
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

    /// `buy all X`: as much as the market has, the hold fits, and the
    /// player can afford.
    fn resolve_buy(&self, quantity: Quantity, commodity: Commodity) -> Result<u32, AppError> {
        if let Quantity::Exactly(n) = quantity {
            return Ok(n);
        }
        let ship = self.selected_ship_ref()?;
        let at = ship.docked_at().ok_or(AppError::NotDocked(ship.id))?;
        let stock = self
            .world
            .system(at)
            .map_or(0, |s| s.market.stock_of(commodity));
        let fits = ship.cargo.free() / commodity.mass_per_unit();
        let price = commodity.base_price().amount().max(1);
        let affordable =
            u32::try_from(self.world.player().credits().amount() / price).unwrap_or(u32::MAX);
        Ok(stock.min(fits).min(affordable))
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
}

const HELP: &str = "Commands: buy <n|all> <commodity> · sell <n|all> <commodity> · go <system> · wait [n] · ship <id> · routes · quit";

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
