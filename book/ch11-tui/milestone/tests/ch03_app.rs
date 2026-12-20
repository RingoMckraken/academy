//! Chapter 3 acceptance tests, **updated in Chapter 4**: `load`/`unload`
//! became `buy`/`sell`, so the sample world's player now starts with money.
//!
//! The app core (state + update) and the view. None of these need a real
//! terminal.

use drift::app::{Action, App, action_for_key};
use drift::domain::{
    Commodity, Coord, Credits, Economy, Player, Ship, ShipClass, ShipId, StarSystem, SystemId,
    World,
};
use drift::ui;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

const SOL: SystemId = SystemId(1);
const VEGA: SystemId = SystemId(2);

/// Sol (100 Food) and Vega, 10 units apart. Kestrel (Freighter) and Wren
/// (Shuttle) at Sol. The player has 10,000 cr.
fn sample_world() -> World {
    let mut w = World::new();
    *w.player_mut() = Player::new("Tester", Credits::new(10_000));
    let mut sol = StarSystem::new(SOL, "Sol", Coord::new(0, 0), Economy::Industrial);
    sol.market.add_stock(Commodity::Food, 100);
    w.add_system(sol);
    w.add_system(StarSystem::new(
        VEGA,
        "Vega",
        Coord::new(6, 8),
        Economy::HighTech,
    ));
    w.add_ship(Ship::new(ShipId(1), "Kestrel", ShipClass::Freighter, SOL));
    w.add_ship(Ship::new(ShipId(2), "Wren", ShipClass::Shuttle, SOL));
    w
}

fn app() -> App {
    App::new(sample_world(), ShipId(1))
}

/// Type a line and press Enter.
fn submit(app: &mut App, line: &str) {
    for c in line.chars() {
        app.update(Action::Input(c));
    }
    app.update(Action::Submit);
}

fn last_log(app: &App) -> &str {
    app.log().last().map(String::as_str).unwrap_or("")
}

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

mod keys {
    use super::*;

    #[test]
    fn mapping() {
        assert_eq!(
            action_for_key(key(KeyCode::Char('a'), KeyModifiers::NONE)),
            Some(Action::Input('a'))
        );
        assert_eq!(
            action_for_key(key(KeyCode::Char('A'), KeyModifiers::SHIFT)),
            Some(Action::Input('A'))
        );
        assert_eq!(
            action_for_key(key(KeyCode::Enter, KeyModifiers::NONE)),
            Some(Action::Submit)
        );
        assert_eq!(
            action_for_key(key(KeyCode::Backspace, KeyModifiers::NONE)),
            Some(Action::Backspace)
        );
        // Changed in Chapter 11: Esc cancels (closes a dialog, clears the
        // line). Quitting is Ctrl+C, or `q` and a confirmation.
        assert_eq!(
            action_for_key(key(KeyCode::Esc, KeyModifiers::NONE)),
            Some(Action::Cancel)
        );
        assert_eq!(
            action_for_key(key(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            Some(Action::Quit)
        );
        // F12 is unbound. (Until Chapter 11 this checked F5, which now
        // shows the Fleet screen.)
        assert_eq!(
            action_for_key(key(KeyCode::F(12), KeyModifiers::NONE)),
            None
        );
    }

    #[test]
    fn only_presses_count() {
        let mut release = key(KeyCode::Enter, KeyModifiers::NONE);
        release.kind = KeyEventKind::Release;
        assert_eq!(action_for_key(release), None);
    }
}

mod update {
    use super::*;

    #[test]
    fn starts_clean() {
        let app = app();
        assert_eq!(app.selected_ship(), ShipId(1));
        assert_eq!(app.input(), "");
        assert!(!app.should_quit());
        assert_eq!(app.world().ships().len(), 2);
    }

    #[test]
    fn typing_and_backspace_edit_the_input() {
        let mut app = app();
        for c in "wiat".chars() {
            app.update(Action::Input(c));
        }
        // Fix the typo: delete "iat", retype "ait".
        for _ in 0..3 {
            app.update(Action::Backspace);
        }
        for c in "ait".chars() {
            app.update(Action::Input(c));
        }
        assert_eq!(app.input(), "wait");
        for _ in 0..5 {
            app.update(Action::Backspace); // past empty: no panic
        }
        assert_eq!(app.input(), "");
    }

    #[test]
    fn submit_clears_input_and_echoes_the_command() {
        let mut app = app();
        submit(&mut app, "wait");
        assert_eq!(app.input(), "");
        assert!(
            app.log().iter().any(|l| l.contains("wait")),
            "the command is echoed to the log"
        );
    }

    #[test]
    fn submitting_blank_input_does_nothing() {
        let mut app = app();
        let before = app.log().len();
        submit(&mut app, "   ");
        assert_eq!(app.log().len(), before);
    }

    #[test]
    fn quit_action_and_quit_command() {
        let mut a = app();
        a.update(Action::Quit);
        assert!(a.should_quit());

        let mut b = app();
        submit(&mut b, "quit");
        assert!(b.should_quit());
    }

    #[test]
    fn buy_and_sell_change_the_world() {
        let mut app = app();
        submit(&mut app, "buy 30 food");
        let kestrel = app.world().ship(ShipId(1)).unwrap();
        assert_eq!(kestrel.cargo.quantity_of(Commodity::Food), 30);
        assert_eq!(
            app.world()
                .system(SOL)
                .unwrap()
                .market
                .stock_of(Commodity::Food),
            70
        );

        submit(&mut app, "sell 10 food");
        assert_eq!(
            app.world()
                .ship(ShipId(1))
                .unwrap()
                .cargo
                .quantity_of(Commodity::Food),
            20
        );
    }

    #[test]
    fn buy_all_takes_as_much_as_fits() {
        let mut app = app();
        submit(&mut app, "ship 2"); // Wren: 10t hold
        submit(&mut app, "buy all food"); // 100 in stock, 10 fit
        assert_eq!(
            app.world()
                .ship(ShipId(2))
                .unwrap()
                .cargo
                .quantity_of(Commodity::Food),
            10
        );
        submit(&mut app, "sell all food");
        assert!(app.world().ship(ShipId(2)).unwrap().cargo.is_empty());
    }

    #[test]
    fn go_and_wait_move_the_selected_ship() {
        let mut app = app();
        submit(&mut app, "go vega"); // distance 10, Freighter speed 2: 5 ticks
        assert!(!app.world().ship(ShipId(1)).unwrap().is_docked());
        submit(&mut app, "wait 5");
        assert_eq!(app.world().current_tick(), 5);
        assert_eq!(app.world().ship(ShipId(1)).unwrap().docked_at(), Some(VEGA));
    }

    #[test]
    fn select_ship() {
        let mut app = app();
        submit(&mut app, "ship 2");
        assert_eq!(app.selected_ship(), ShipId(2));
        submit(&mut app, "ship 99");
        assert_eq!(
            app.selected_ship(),
            ShipId(2),
            "unknown ship: selection unchanged"
        );
        assert!(last_log(&app).starts_with("Error"));
    }

    #[test]
    fn errors_are_logged_not_panicked() {
        let mut app = app();
        for bad in [
            "fly away",
            "buy 5 gold",
            "buy 500 food",
            "go nowhere",
            "wait 0",
        ] {
            submit(&mut app, bad);
            assert!(
                last_log(&app).starts_with("Error"),
                "{bad:?} should log an error line, got {:?}",
                last_log(&app)
            );
        }
        // And nothing changed.
        assert_eq!(app.world().current_tick(), 0);
        assert!(app.world().ship(ShipId(1)).unwrap().cargo.is_empty());
    }
}

mod view {
    use super::*;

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
    fn shows_systems_ships_and_input() {
        let mut app = app();
        for c in "buy 5".chars() {
            app.update(Action::Input(c));
        }
        let text = screen(&app);
        for expected in ["Sol", "Vega", "Kestrel", "Wren", "buy 5"] {
            assert!(
                text.contains(expected),
                "screen should show {expected:?}:\n{text}"
            );
        }
    }

    #[test]
    fn shows_the_latest_log_line() {
        let mut app = app();
        submit(&mut app, "fly away");
        let last = last_log(&app).to_string();
        assert!(
            screen(&app).contains(&last),
            "latest log line {last:?} not on screen"
        );
    }

    #[test]
    fn renders_on_a_tiny_terminal_without_panicking() {
        let app = app();
        let mut terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
        terminal.draw(|frame| ui::render(&app, frame)).unwrap();
    }
}
