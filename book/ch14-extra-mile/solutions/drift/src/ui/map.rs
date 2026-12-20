use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::Style,
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        Block, Widget,
        canvas::{Canvas, Context, Line as Segment},
    },
};

use super::Theme;
use crate::domain::{Location, ShipId, World};

/// The galaxy drawn to scale: lanes, systems, ships in flight, and the
/// selected ship's route.
///
/// A `Canvas` draws in *its own* coordinates (here, galaxy coordinates)
/// and scales them to whatever cells it's given. So the map fits any
/// terminal size with no layout code at all. Lines are drawn with braille
/// dots, which gives 2×4 "pixels" per terminal cell.
pub struct GalaxyMap<'a> {
    pub world: &'a World,
    pub selected: ShipId,
    pub theme: &'a Theme,
    pub focused: bool,
}

impl GalaxyMap<'_> {
    /// The smallest box holding every system, with a margin so labels
    /// near the edge stay readable. `None` for an empty galaxy.
    fn bounds(&self) -> Option<([f64; 2], [f64; 2])> {
        let positions = self.world.systems().map(|s| s.position);
        let (mut x0, mut x1, mut y0, mut y1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        for p in positions {
            (x0, x1, y0, y1) = (x0.min(p.x), x1.max(p.x), y0.min(p.y), y1.max(p.y));
        }
        if x0 > x1 {
            return None;
        }
        let pad = |lo: i32, hi: i32| {
            let margin = (f64::from(hi - lo) * 0.1).max(2.0);
            [f64::from(lo) - margin, f64::from(hi) + margin * 3.0]
        };
        Some((pad(x0, x1), pad(y0, y1)))
    }

    fn at(&self, id: crate::domain::SystemId) -> Option<(f64, f64)> {
        let p = self.world.system(id)?.position;
        Some((f64::from(p.x), f64::from(p.y)))
    }

    fn segment(&self, ctx: &mut Context, a: (f64, f64), b: (f64, f64), style: Style) {
        let color = style.fg.unwrap_or_default();
        ctx.draw(&Segment::new(a.0, a.1, b.0, b.1, color));
    }

    fn draw(&self, ctx: &mut Context) {
        let world = self.world;
        for (a, b) in world.lanes() {
            if let (Some(a), Some(b)) = (self.at(a), self.at(b)) {
                self.segment(ctx, a, b, self.theme.muted);
            }
        }
        // `layer` finishes the dots drawn so far, so the next shapes draw
        // on top of them instead of merging into the same braille cells.
        ctx.layer();
        if let Some(ship) = world.ship(self.selected)
            && let (Some(mut from), Location::InTransit { to, .. }) =
                (world.position_of(ship.id), ship.location)
        {
            for stop in std::iter::once(to).chain(ship.route.iter().copied()) {
                let Some(next) = self.at(stop) else { break };
                self.segment(ctx, from, next, self.theme.accent);
                from = next;
            }
            ctx.layer();
        }
        for system in world.systems() {
            let (x, y) = (f64::from(system.position.x), f64::from(system.position.y));
            let docked = world.ships_docked_at(system.id).len();
            let mut label = vec![Span::styled("●", self.theme.accent), Span::raw(" ")];
            label.push(Span::styled(system.name.clone(), self.theme.title));
            if docked > 0 {
                label.push(Span::styled(format!(" ⚓{docked}"), self.theme.muted));
            }
            ctx.print(x, y, Line::from(label));
        }
        for ship in world.ships() {
            if ship.docked_at().is_some() {
                continue;
            }
            if let Some((x, y)) = world.position_of(ship.id) {
                let style = if ship.id == self.selected {
                    self.theme.accent
                } else {
                    Style::new()
                };
                ctx.print(x, y, Span::styled("◆", style));
            }
        }
    }

    /// Where the selected ship is, in words, for under the map.
    fn legend(&self) -> Line<'static> {
        let world = self.world;
        let name = |id| world.system(id).map_or("?".to_string(), |s| s.name.clone());
        let Some(ship) = world.ship(self.selected) else {
            return Line::default();
        };
        let status = match ship.location {
            Location::Docked(at) => format!("docked at {}", name(at)),
            Location::InTransit {
                to,
                ticks_remaining,
                ..
            } => {
                let last = ship.route.back().copied().unwrap_or(to);
                format!(
                    "→ {} in {ticks_remaining}t, bound for {}",
                    name(to),
                    name(last)
                )
            }
        };
        Line::from(vec![
            Span::styled(format!("◆ {} ", ship.name), self.theme.accent),
            Span::raw(status),
            Span::styled(
                "   ● system  ⚓ ships docked  ◆ ship in flight",
                self.theme.muted,
            ),
        ])
    }
}

impl Widget for GalaxyMap<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .border_style(self.theme.border(self.focused))
            .title(Line::styled(" Galaxy map ", self.theme.title));
        let inner = block.inner(area);
        block.render(area, buf);
        let [map, legend] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);
        if let Some((x_bounds, y_bounds)) = self.bounds() {
            Canvas::default()
                .marker(Marker::Braille)
                .x_bounds(x_bounds)
                .y_bounds(y_bounds)
                .paint(|ctx| self.draw(ctx))
                .render(map, buf);
        }
        self.legend().render(legend, buf);
    }
}
