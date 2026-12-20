use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    widgets::{Block, Row, Table, Widget},
};

use super::Theme;
use crate::domain::{Commodity, SystemId, World};

/// Eight bar heights, lowest to highest.
const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// A one-line text chart of the **last** `width` values: the lowest value
/// gets `▁` and the highest `█`. If every value is the same, every bar is
/// mid-height.
///
/// ```text
/// sparkline(&[10, 12, 15, 11], 8) == "▁▃█▂"
/// ```
pub fn sparkline(values: &[u64], width: usize) -> String {
    let recent = &values[values.len().saturating_sub(width)..];
    let (Some(&low), Some(&high)) = (recent.iter().min(), recent.iter().max()) else {
        return String::new(); // nothing to draw
    };
    if low == high {
        return BARS[BARS.len() / 2].to_string().repeat(recent.len());
    }
    let top = (BARS.len() - 1) as u64;
    recent
        .iter()
        .map(|&v| BARS[((v - low) * top / (high - low)) as usize])
        .collect()
}

/// The market at one system: stock, prices, and recent price history.
pub struct MarketPanel<'a> {
    pub world: &'a World,
    pub system: SystemId,
    pub theme: &'a Theme,
}

impl Widget for MarketPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let Some(system) = self.world.system(self.system) else {
            Block::bordered()
                .border_style(self.theme.border)
                .title(" Market ")
                .render(area, buf);
            return;
        };
        let rows: Vec<Row> = Commodity::ALL
            .into_iter()
            .filter_map(|commodity| {
                let quote = self.world.quote(system.id, commodity)?;
                let history: Vec<u64> = self
                    .world
                    .price_history(system.id, commodity)
                    .map(|h| h.iter().map(|price| price.amount()).collect())
                    .unwrap_or_default();
                Some(Row::new([
                    commodity.to_string(),
                    system.market.stock_of(commodity).to_string(),
                    quote.buy.amount().to_string(),
                    quote.sell.amount().to_string(),
                    sparkline(&history, 16),
                ]))
            })
            .collect();
        let widths = [
            Constraint::Length(11),
            Constraint::Length(6),
            Constraint::Length(5),
            Constraint::Length(5),
            Constraint::Fill(1),
        ];
        Table::new(rows, widths)
            .header(
                Row::new(["Commodity", "Stock", "Buy", "Sell", "Trend"]).style(self.theme.title),
            )
            .block(
                Block::bordered()
                    .border_style(self.theme.border)
                    .title(format!(" Market · {} ", system.name)),
            )
            .render(area, buf);
    }
}
