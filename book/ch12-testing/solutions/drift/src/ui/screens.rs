//! The Market and Fleet screens: a `SelectTable` each, plus the knowledge
//! of what their rows mean.
//!
//! Each screen has a `sync` that rebuilds its rows from the world. `App`
//! calls it whenever the world or the selected ship changes, in one place
//! (`App::refresh`). Rendering never looks at the world.

use ratatui::{Frame, layout::Constraint, layout::Rect};

use super::{Component, SelectTable, Theme, sparkline};
use crate::app::Action;
use crate::domain::{Commodity, Location, ShipId, Side, World};

/// What the player asked for on the market screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradeIntent {
    pub side: Side,
    pub commodity: Commodity,
}

/// Prices where the selected ship is docked (or where it's heading).
#[derive(Debug, Clone)]
pub struct MarketScreen {
    table: SelectTable,
}

impl Default for MarketScreen {
    fn default() -> MarketScreen {
        MarketScreen::new()
    }
}

impl MarketScreen {
    pub fn new() -> MarketScreen {
        let table = SelectTable::new(
            &["Commodity", "Stock", "Buy", "Sell", "Held", "Trend"],
            &[
                Constraint::Length(11),
                Constraint::Length(6),
                Constraint::Length(6),
                Constraint::Length(6),
                Constraint::Length(5),
                Constraint::Fill(1),
            ],
        );
        MarketScreen { table }
    }

    /// Every commodity, always in `Commodity::ALL` order, so a row index
    /// means the same commodity from one snapshot to the next and the
    /// highlight doesn't jump when prices change.
    pub fn sync(&mut self, world: &World, ship: ShipId) {
        let Some(ship) = world.ship(ship) else {
            self.table.set_title(" Market ");
            self.table.set_rows(Vec::new());
            return;
        };
        let (system, note) = match ship.location {
            Location::Docked(at) => (at, ""),
            Location::InTransit { to, .. } => (to, " (arriving)"),
        };
        let name = world.system(system).map_or("?", |s| s.name.as_str());
        self.table.set_title(format!(" Market · {name}{note} "));
        let stock = |c| world.system(system).map_or(0, |s| s.market.stock_of(c));
        let rows = Commodity::ALL
            .into_iter()
            .map(|c| {
                let quote = world.quote(system, c);
                let price = |p: Option<u64>| p.map_or("-".to_string(), |p| p.to_string());
                let history: Vec<u64> = world
                    .price_history(system, c)
                    .map(|h| h.iter().map(|p| p.amount()).collect())
                    .unwrap_or_default();
                vec![
                    c.to_string(),
                    stock(c).to_string(),
                    price(quote.map(|q| q.buy.amount())),
                    price(quote.map(|q| q.sell.amount())),
                    ship.cargo.quantity_of(c).to_string(),
                    sparkline(&history, 16),
                ]
            })
            .collect();
        self.table.set_rows(rows);
    }

    pub fn selected(&self) -> Option<Commodity> {
        self.table.selected().map(|i| Commodity::ALL[i])
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.table.set_focused(focused);
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.table.set_theme(theme);
    }
}

impl Component for MarketScreen {
    type Output = TradeIntent;

    fn handle(&mut self, action: Action) -> Option<TradeIntent> {
        let side = match action {
            Action::Buy | Action::Submit => Side::Buy,
            Action::Sell => Side::Sell,
            other => {
                self.table.handle(other);
                return None;
            }
        };
        Some(TradeIntent {
            side,
            commodity: self.selected()?,
        })
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        self.table.render(frame, area);
    }
}

/// Every ship. Enter makes the highlighted one the selected ship.
#[derive(Debug, Clone)]
pub struct FleetScreen {
    table: SelectTable,
    ids: Vec<ShipId>,
}

impl Default for FleetScreen {
    fn default() -> FleetScreen {
        FleetScreen::new()
    }
}

impl FleetScreen {
    pub fn new() -> FleetScreen {
        let mut table = SelectTable::new(
            &["", "Ship", "Class", "Where", "Hold"],
            &[
                Constraint::Length(2),
                Constraint::Length(20),
                Constraint::Length(10),
                Constraint::Fill(1),
                Constraint::Length(9),
            ],
        );
        table.set_title(" Fleet · Enter selects a ship ");
        FleetScreen {
            table,
            ids: Vec::new(),
        }
    }

    /// The highlight is the player's *browsing* position, so syncing never
    /// moves it (a snapshot arrives every tick). The selected ship is
    /// marked with `★` instead.
    pub fn sync(&mut self, world: &World, selected: ShipId) {
        let name = |id| world.system(id).map_or("?", |s| s.name.as_str());
        self.ids = world.ships().map(|ship| ship.id).collect();
        let rows = world
            .ships()
            .map(|ship| {
                let place = match ship.location {
                    Location::Docked(at) => format!("docked at {}", name(at)),
                    Location::InTransit {
                        to,
                        ticks_remaining,
                        ..
                    } => format!("→ {} ({ticks_remaining}t)", name(to)),
                };
                vec![
                    if ship.id == selected { "★" } else { "" }.to_string(),
                    format!("{} {}", ship.id, ship.name),
                    format!("{:?}", ship.class),
                    place,
                    format!("{}/{}t", ship.cargo.used(), ship.cargo.capacity()),
                ]
            })
            .collect();
        self.table.set_rows(rows);
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.table.set_focused(focused);
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.table.set_theme(theme);
    }
}

impl Component for FleetScreen {
    /// The ship chosen with Enter.
    type Output = ShipId;

    fn handle(&mut self, action: Action) -> Option<ShipId> {
        let row = self.table.handle(action)?;
        self.ids.get(row).copied()
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        self.table.render(frame, area);
    }
}
