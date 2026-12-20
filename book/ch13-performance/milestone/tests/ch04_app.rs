//! Chapter 4 acceptance tests: trading from the command line, and errors
//! that read like messages rather than `Debug` dumps.

use drift::app::{Action, App};
use drift::domain::{
    Commodity, Coord, Credits, Economy, Player, Ship, ShipClass, ShipId, StarSystem, SystemId,
    World,
};
use drift::ui;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

const SOL: SystemId = SystemId(1);

/// Sol has 100 Food (20 cr each). Kestrel (Freighter, 40t) and Wren
/// (Shuttle, 10t) docked there.
fn app_with(credits: u64) -> App {
    let mut w = World::new();
    let mut sol = StarSystem::new(SOL, "Sol", Coord::new(0, 0), Economy::Industrial);
    sol.market.add_stock(Commodity::Food, 100);
    w.add_system(sol);
    w.add_system(StarSystem::new(
        SystemId(2),
        "Vega",
        Coord::new(6, 8),
        Economy::HighTech,
    ));
    w.add_ship(Ship::new(ShipId(1), "Kestrel", ShipClass::Freighter, SOL));
    w.add_ship(Ship::new(ShipId(2), "Wren", ShipClass::Shuttle, SOL));
    *w.player_mut() = Player::new("Ada", Credits::new(credits));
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

fn credits(app: &App) -> u64 {
    app.world().player().credits().amount()
}

fn food_aboard(app: &App, ship: u32) -> u32 {
    app.world()
        .ship(ShipId(ship))
        .unwrap()
        .cargo
        .quantity_of(Commodity::Food)
}

#[test]
fn buy_and_sell_move_money() {
    let mut app = app_with(1_000);
    submit(&mut app, "buy 10 food");
    assert!(!last_log(&app).starts_with("Error"), "{}", last_log(&app));
    assert_eq!(credits(&app), 800);
    assert_eq!(food_aboard(&app, 1), 10);

    submit(&mut app, "sell 4 food");
    assert!(!last_log(&app).starts_with("Error"), "{}", last_log(&app));
    assert_eq!(credits(&app), 880);
    assert_eq!(food_aboard(&app, 1), 6);
}

#[test]
fn success_messages_mention_the_amount_paid() {
    let mut app = app_with(1_000);
    submit(&mut app, "buy 10 food");
    assert!(
        last_log(&app).contains("200 cr"),
        "tell the player what it cost: {}",
        last_log(&app)
    );
}

#[test]
fn buy_all_is_limited_by_money() {
    let mut app = app_with(150); // 7 Food at 20 cr
    submit(&mut app, "buy all food");
    assert_eq!(food_aboard(&app, 1), 7);
    assert_eq!(credits(&app), 10);
}

#[test]
fn buy_all_is_limited_by_space_and_stock() {
    let mut app = app_with(1_000_000);
    submit(&mut app, "ship 2");
    submit(&mut app, "buy all food"); // Wren holds 10
    assert_eq!(food_aboard(&app, 2), 10);
    submit(&mut app, "ship 1");
    submit(&mut app, "buy all food"); // 90 left, Kestrel holds 40
    assert_eq!(food_aboard(&app, 1), 40);
}

#[test]
fn sell_all() {
    let mut app = app_with(1_000);
    submit(&mut app, "buy 10 food");
    submit(&mut app, "sell all food");
    assert_eq!(food_aboard(&app, 1), 0);
    assert_eq!(credits(&app), 1_000);
}

/// Error lines are for players: they start with "Error", contain no Debug
/// output, and include the detail that explains the failure.
fn assert_error_line(app: &App, must_contain: &[&str]) {
    let line = last_log(app);
    assert!(line.starts_with("Error"), "expected an error line: {line}");
    assert!(
        !line.contains('{') && !line.contains("Transfer(") && !line.contains("Wallet("),
        "looks like Debug output: {line}"
    );
    for needle in must_contain {
        assert!(line.contains(needle), "{line:?} should mention {needle:?}");
    }
}

#[test]
fn trade_errors_explain_themselves() {
    let mut app = app_with(1_000_000);
    submit(&mut app, "buy 500 food");
    assert_error_line(&app, &["500", "100"]); // asked for, available

    let mut app = app_with(50);
    submit(&mut app, "buy 10 food");
    assert_error_line(&app, &["200 cr", "50 cr"]); // needed, have

    let mut app = app_with(1_000);
    submit(&mut app, "sell 3 food");
    assert_error_line(&app, &["3"]);
}

#[test]
fn other_errors_explain_themselves() {
    let mut app = app_with(1_000);
    submit(&mut app, "fly away");
    assert_error_line(&app, &["fly"]);
    submit(&mut app, "go nowhere");
    assert_error_line(&app, &["nowhere"]);
    submit(&mut app, "go vega");
    submit(&mut app, "go vega");
    assert_error_line(&app, &[]); // already in transit
}

#[test]
fn failed_commands_change_nothing() {
    let mut app = app_with(50);
    for bad in ["buy 10 food", "buy 500 food", "sell 1 food", "buy 5 gold"] {
        submit(&mut app, bad);
    }
    assert_eq!(credits(&app), 50);
    assert_eq!(food_aboard(&app, 1), 0);
}

#[test]
fn screen_shows_the_players_money() {
    let app = app_with(12_345);
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| ui::render(&app, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    assert!(text.contains("12,345 cr"), "credits not on screen:\n{text}");
}
