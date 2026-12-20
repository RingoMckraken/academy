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
use crate::domain::{Commodity, Ship, ShipId, TradeError, TravelError, World};
use crate::error::report;

/// Everything the user can *do*, independent of which key does it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Input(char),
    Backspace,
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
        (KeyCode::Char(c), KeyModifiers::NONE | KeyModifiers::SHIFT) => Some(Action::Input(c)),
        _ => None,
    }
}

pub struct App {
    world: World,
    selected: ShipId,
    input: String,
    log: Vec<String>,
    should_quit: bool,
}

impl App {
    pub fn new(world: World, selected: ShipId) -> App {
        App {
            world,
            selected,
            input: String::new(),
            log: vec!["Welcome to Drift. Type `help` for commands.".to_string()],
            should_quit: false,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn selected_ship(&self) -> ShipId {
        self.selected
    }

    pub fn input(&self) -> &str {
        &self.input
    }

    pub fn log(&self) -> &[String] {
        &self.log
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn update(&mut self, action: Action) {
        match action {
            Action::Input(c) => self.input.push(c),
            Action::Backspace => {
                self.input.pop();
            }
            Action::Quit => self.should_quit = true,
            Action::Submit => self.submit(),
        }
    }

    fn submit(&mut self) {
        // Take the input out of `self`, leaving an empty String behind.
        let line = std::mem::take(&mut self.input);
        let line = line.trim();
        if line.is_empty() {
            return;
        }
        self.log.push(format!("> {line}"));

        // `?`-free composition: parse errors convert into AppError via
        // `#[from]`, and `execute` already returns AppError.
        let outcome = parse_command(line)
            .map_err(AppError::from)
            .and_then(|command| self.execute(command));

        // This is the error *boundary*: below here, errors are values that
        // callers can match on. Here, they become a message for the player
        // and an event in the log file. Nothing above this point needs to
        // know which error it was.
        match outcome {
            Ok(message) => {
                tracing::info!(command = line, %message, "command succeeded");
                self.log.push(message);
            }
            Err(err) => {
                let message = report(&err);
                // `?err` records the Debug form, which is useful in a log file
                // and never shown to the player.
                tracing::warn!(command = line, error = ?err, "command failed");
                self.log.push(format!("Error: {message}"));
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
                Ok(format!("Sold {quantity} {commodity} for {revenue}"))
            }
            Command::Go { destination } => {
                let system = self
                    .world
                    .system_by_name(&destination)
                    .ok_or_else(|| AppError::UnknownSystem(destination.clone()))?;
                let (to, name) = (system.id, system.name.clone());
                let ticks =
                    self.world
                        .send_ship(ship_id, to)
                        .map_err(|source| AppError::Travel {
                            destination: name.clone(),
                            source,
                        })?;
                Ok(format!("Departing for {name}: {ticks} ticks"))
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
            Command::Help => Ok(HELP.to_string()),
            Command::Quit => {
                self.should_quit = true;
                Ok("Goodbye".to_string())
            }
        }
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

const HELP: &str = "Commands: buy <n|all> <commodity> · sell <n|all> <commodity> · go <system> · wait [n] · ship <id> · quit";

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
