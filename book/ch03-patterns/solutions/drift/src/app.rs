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
use crate::domain::{Commodity, ShipId, World};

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
        let outcome = parse_command(line)
            .map_err(|e| describe_parse_error(&e))
            .and_then(|cmd| self.execute(cmd));
        match outcome {
            Ok(message) => self.log.push(message),
            Err(message) => self.log.push(format!("Error: {message}")),
        }
    }

    /// Run a command. `Ok` and `Err` both carry a message for the log.
    /// (Chapter 4 replaces these `String` errors with a proper error type.)
    fn execute(&mut self, command: Command) -> Result<String, String> {
        let ship_id = self.selected;
        match command {
            Command::Load {
                quantity,
                commodity,
            } => {
                let qty = self.resolve_load(quantity, commodity)?;
                self.world
                    .load_from_market(ship_id, commodity, qty)
                    .map_err(|e| format!("{e:?}"))?;
                Ok(format!("Loaded {qty} {commodity}"))
            }
            Command::Unload {
                quantity,
                commodity,
            } => {
                let qty = match quantity {
                    Quantity::Exactly(n) => n,
                    Quantity::All => self.selected_ship_ref()?.cargo.quantity_of(commodity),
                };
                self.world
                    .unload_to_market(ship_id, commodity, qty)
                    .map_err(|e| format!("{e:?}"))?;
                Ok(format!("Unloaded {qty} {commodity}"))
            }
            Command::Go { destination } => {
                let Some(system) = self.world.system_by_name(&destination) else {
                    return Err(format!("unknown system '{destination}'"));
                };
                let (to, name) = (system.id, system.name.clone());
                let ticks = self
                    .world
                    .send_ship(ship_id, to)
                    .map_err(|e| format!("{e:?}"))?;
                Ok(format!("Departing for {name}: {ticks} ticks"))
            }
            Command::Wait { ticks } => {
                for _ in 0..ticks {
                    self.world.advance();
                }
                Ok(format!("Tick {}", self.world.current_tick()))
            }
            Command::SelectShip(id) => {
                let ship = self.world.ship(id).ok_or_else(|| format!("no ship {id}"))?;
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

    fn selected_ship_ref(&self) -> Result<&crate::domain::Ship, String> {
        self.world
            .ship(self.selected)
            .ok_or_else(|| format!("no ship {}", self.selected))
    }

    /// `load all X`: as much as both the market and the hold allow.
    fn resolve_load(&self, quantity: Quantity, commodity: Commodity) -> Result<u32, String> {
        match quantity {
            Quantity::Exactly(n) => Ok(n),
            Quantity::All => {
                let ship = self.selected_ship_ref()?;
                let at = ship
                    .docked_at()
                    .ok_or_else(|| "ship is not docked".to_string())?;
                let stock = self
                    .world
                    .system(at)
                    .map_or(0, |s| s.market.stock_of(commodity));
                let fits = ship.cargo.free() / commodity.mass_per_unit();
                Ok(stock.min(fits))
            }
        }
    }
}

const HELP: &str = "Commands: load <n|all> <commodity> · unload <n|all> <commodity> · go <system> · wait [n] · ship <id> · quit";

fn describe_parse_error(error: &ParseError) -> String {
    match error {
        ParseError::Empty => "nothing to do".to_string(),
        ParseError::UnknownCommand(word) => format!("unknown command '{word}' (try `help`)"),
        ParseError::MissingArgument { command, expected } => {
            format!("`{command}` needs a {expected}")
        }
        ParseError::UnexpectedArgument { command, found } => {
            format!("`{command}` doesn't take '{found}'")
        }
        ParseError::InvalidNumber(text) => format!("'{text}' is not a positive number"),
        ParseError::UnknownCommodity(text) => format!("unknown commodity '{text}'"),
    }
}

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
