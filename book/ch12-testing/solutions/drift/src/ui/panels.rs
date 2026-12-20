//! Read-only views of the world, as ratatui `Widget`s.
//!
//! These panels have no state of their own, so they aren't `Component`s.
//! Each is a small struct that *borrows* what it shows and implements
//! ratatui's `Widget` trait. You build one per frame, render it, and it's
//! gone. This is ratatui's own pattern: `Paragraph`, `List` and friends
//! work the same way.
//!
//! The `<'a>` says "this struct holds a borrow". The panel can't outlive
//! the `World` it points into. Chapter 7 covers lifetimes on structs. Here,
//! the compiler only needs the annotation.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, List, ListItem, Widget},
};

use super::Theme;
use crate::domain::{Commodity, Location, ShipId, World};

/// Every system: position, economy, and what's for sale at what price.
pub struct SystemsPanel<'a> {
    pub world: &'a World,
    pub theme: &'a Theme,
}

// `Widget::render` takes `self` by value. The panel is just a borrow, so
// consuming it costs nothing.
impl Widget for SystemsPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let world = self.world;
        let items: Vec<ListItem> = world
            .systems()
            .map(|system| {
                let mut stock = String::new();
                for c in Commodity::ALL {
                    let n = system.market.stock_of(c);
                    if n == 0 {
                        continue;
                    }
                    let price = world
                        .quote(system.id, c)
                        .map_or(String::new(), |q| format!("@{}", q.buy.amount()));
                    stock.push_str(&format!(" {c}:{n}{price}"));
                }
                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(system.name.clone(), self.theme.title),
                        Span::styled(
                            format!("  {} {:?}", system.position, system.economy),
                            self.theme.muted,
                        ),
                    ]),
                    Line::from(format!("  stock:{stock}")),
                ])
            })
            .collect();
        let title = format!(
            " Systems · tick {} · {} pricing ",
            world.current_tick(),
            world.pricing().name()
        );
        List::new(items)
            .block(
                Block::bordered()
                    .border_style(self.theme.border)
                    .title(title),
            )
            .render(area, buf);
    }
}

/// Every ship, where it is, and how full it is. The selected one is marked.
pub struct ShipsPanel<'a> {
    pub world: &'a World,
    pub selected: ShipId,
    pub theme: &'a Theme,
}

impl Widget for ShipsPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let world = self.world;
        let items: Vec<ListItem> = world
            .ships()
            .map(|ship| {
                let is_selected = ship.id == self.selected;
                let marker = if is_selected { "▶ " } else { "  " };
                let where_ = match ship.location {
                    Location::Docked(at) => {
                        let name = world.system(at).map_or("?", |s| s.name.as_str());
                        format!("docked at {name}")
                    }
                    Location::InTransit {
                        to,
                        ticks_remaining,
                        ..
                    } => {
                        let name = world.system(to).map_or("?", |s| s.name.as_str());
                        // On a multi-hop route, show the final stop too.
                        match ship.route.back() {
                            Some(&last) => {
                                let last = world.system(last).map_or("?", |s| s.name.as_str());
                                let more = ship.route.len();
                                format!("→ {name} ({ticks_remaining}t), then {more} more to {last}")
                            }
                            None => format!("→ {name} ({ticks_remaining}t)"),
                        }
                    }
                };
                let style = if is_selected {
                    self.theme.accent
                } else {
                    Style::new()
                };
                ListItem::new(vec![
                    Line::from(format!("{marker}{} {}", ship.id, ship.name)).style(style),
                    Line::from(format!(
                        "    {where_} · hold {}/{}t",
                        ship.cargo.used(),
                        ship.cargo.capacity()
                    )),
                ])
            })
            .collect();
        let player = world.player();
        let title = format!(" Ships · {} · {} ", player.name(), player.credits());
        List::new(items)
            .block(
                Block::bordered()
                    .border_style(self.theme.border)
                    .title(title),
            )
            .render(area, buf);
    }
}
