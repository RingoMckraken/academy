//! Chapter 6 acceptance tests: the `routes` command, the market panel and
//! sparklines.

use drift::app::{Action, App};
use drift::command::{Command, parse_command};
use drift::domain::{
    Commodity, Coord, Credits, Economy, Player, ScarcityPricing, Ship, ShipClass, ShipId,
    StarSystem, SystemId, World,
};
use drift::ui::{self, sparkline};
use ratatui::Terminal;
use ratatui::backend::TestBackend;

fn app() -> App {
    let mut w = World::new();
    let mut sol = StarSystem::new(SystemId(1), "Sol", Coord::new(0, 0), Economy::Industrial);
    sol.market.add_stock(Commodity::Food, 100);
    w.add_system(sol);
    w.add_system(StarSystem::new(
        SystemId(2),
        "Vega",
        Coord::new(6, 8),
        Economy::HighTech,
    ));
    w.add_ship(Ship::new(
        ShipId(1),
        "Kestrel",
        ShipClass::Freighter,
        SystemId(1),
    ));
    w.set_pricing(ScarcityPricing::default());
    *w.player_mut() = Player::new("Ada", Credits::new(1_000));
    App::new(w, ShipId(1))
}

fn submit(app: &mut App, line: &str) {
    for c in line.chars() {
        app.update(Action::Input(c));
    }
    app.update(Action::Submit);
}

fn last_log(app: &App) -> &str {
    app.log().last().map(String::as_str).unwrap_or("")
}

fn screen(app: &App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| ui::render(app, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    text
}

#[test]
fn routes_parses() {
    assert_eq!(parse_command("routes"), Ok(Command::Routes));
    assert_eq!(parse_command(" ROUTES "), Ok(Command::Routes));
    assert!(parse_command("routes now").is_err());
}

#[test]
fn routes_lists_profitable_trades() {
    let mut app = app();
    submit(&mut app, "routes");
    let line = last_log(&app);
    assert!(!line.starts_with("Error"), "{line}");
    assert!(line.contains("Food") && line.contains("Vega"), "{line}");
}

#[test]
fn routes_needs_a_docked_ship() {
    let mut app = app();
    submit(&mut app, "go vega");
    submit(&mut app, "routes");
    assert!(last_log(&app).starts_with("Error"), "{}", last_log(&app));
}

#[test]
fn the_market_panel_shows_local_prices() {
    let mut app = app();
    submit(&mut app, "wait 3");
    let text = screen(&app);
    assert!(text.contains("Market"), "{text}");
    for c in Commodity::ALL {
        assert!(
            text.contains(c.name()),
            "{c} missing from the market:\n{text}"
        );
    }
}

mod sparklines {
    use super::*;

    #[test]
    fn empty_and_width() {
        assert_eq!(sparkline(&[], 10), "");
        assert_eq!(sparkline(&[1, 2, 3], 0), "");
        assert_eq!(sparkline(&[1, 2, 3, 4, 5], 3).chars().count(), 3);
        assert_eq!(sparkline(&[1, 2], 10).chars().count(), 2);
    }

    #[test]
    fn lowest_and_highest_bars() {
        let line: Vec<char> = sparkline(&[10, 12, 15, 11], 8).chars().collect();
        assert_eq!(line[0], '▁');
        assert_eq!(line[2], '█');
    }

    #[test]
    fn uses_the_most_recent_values() {
        // The old 1000 is outside the window, so it can't flatten the rest.
        let line: Vec<char> = sparkline(&[1000, 1, 2], 2).chars().collect();
        assert_eq!(line, ['▁', '█']);
    }

    #[test]
    fn higher_values_never_get_lower_bars() {
        let values: Vec<u64> = (0..40).map(|x| x * x).collect();
        let line: Vec<char> = sparkline(&values, 40).chars().collect();
        assert!(line.windows(2).all(|w| w[0] <= w[1]), "{line:?}");
    }

    #[test]
    fn flat_is_flat() {
        let line = sparkline(&[7, 7, 7], 8);
        let first = line.chars().next().unwrap();
        assert!(line.chars().all(|c| c == first));
    }
}
