//! Chapter 11 acceptance tests: the full terminal UI, driven by keys.
//!
//! **Behavioral spec.** Rewrite the `adapter` bodies to call your code.
//!
//! Every test here works the way a player does: it presses keys and reads
//! the screen. None of them call a component directly, so you're free to
//! structure your components however you like. (Your own component unit
//! tests go next to the components, in `src/ui/`.)
//!
//! What the tests rely on, besides the adapter:
//! - **The default keys** in the milestone README: F2–F5 switch screens,
//!   Tab moves focus, Esc cancels, F1 toggles help, Ctrl+C quits, and while
//!   browsing a table: j/k or arrows move, b/s buy/sell, Enter activates,
//!   q asks to quit, 1–4 switch screens.
//! - **Some words on screen**: each screen's name in the tab bar, the
//!   market's columns including `Held`, the trade dialog's total price,
//!   and key names in the help (`ctrl+c`, `f10`).
//! - **keys.conf syntax**: `<context> <key> <action>`, as in the README.

mod adapter {
    use std::sync::Arc;

    use drift::app::App;
    use drift::command::Command;
    use drift::domain::{ShipId, World};
    use drift::keymap::Keymap;
    use drift::sim::{Request, Speed};
    use drift::ui::{self, Theme};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::KeyEvent;

    /// An app that owns its world: commands change it at once.
    pub fn local(world: World, ship: ShipId) -> App {
        App::new(world, ship)
    }

    /// An app whose world lives in the simulation (Chapter 10): commands
    /// that change the world are queued as requests instead.
    pub fn remote(world: World, ship: ShipId) -> App {
        App::remote(Arc::new(world), ship, Speed::Paused)
    }

    /// One key press, exactly as if it came from the terminal: through
    /// the app's current key bindings.
    pub fn press(app: &mut App, key: KeyEvent) {
        app.handle_key(key);
    }

    /// The default bindings, changed by a keys.conf file's text. On a bad
    /// file, return its error message and leave the bindings as they were.
    pub fn configure_keys(app: &mut App, config: &str) -> Result<(), String> {
        let mut keymap = Keymap::default();
        keymap.apply_config(config).map_err(|e| e.to_string())?;
        app.set_keymap(keymap);
        Ok(())
    }

    /// Switch to the no-color theme (what `NO_COLOR` selects).
    pub fn use_plain_theme(app: &mut App) {
        app.set_theme(Theme::plain());
    }

    /// Draw one frame.
    pub fn draw(app: &App, width: u16, height: u16) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| ui::render(app, frame)).unwrap();
        terminal.backend().buffer().clone()
    }

    /// A newer world arrives from the simulation.
    pub fn snapshot(app: &mut App, world: World) {
        app.set_world(Arc::new(world));
    }

    pub fn world(app: &App) -> &World {
        app.world()
    }

    pub fn selected_ship(app: &App) -> ShipId {
        app.selected_ship()
    }

    pub fn should_quit(app: &App) -> bool {
        app.should_quit()
    }

    pub fn log(app: &App) -> Vec<String> {
        app.log().to_vec()
    }

    /// The commands queued for the simulation since the last call, in
    /// order. Ignore anything that isn't an order for a ship.
    pub fn sent_orders(app: &mut App) -> Vec<Command> {
        app.take_requests()
            .into_iter()
            .filter_map(|request| match request {
                Request::Order { command, .. } => Some(command),
                _ => None,
            })
            .collect()
    }
}

use adapter::*;
use drift::command::{Command, Quantity};
use drift::domain::{
    Commodity, Coord, Credits, Economy, Player, Ship, ShipClass, ShipId, StarSystem, SystemId,
    World,
};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::Color;

const KESTREL: ShipId = ShipId(1);
const WREN: ShipId = ShipId(2);
const SOL: SystemId = SystemId(1);

/// Sol (Water and Food for sale) and Vega, joined by a lane. Kestrel (a
/// Freighter) at Sol, Wren (a Shuttle) at Vega. 1,000 cr.
fn sample_world() -> World {
    let mut w = World::new();
    let mut sol = StarSystem::new(SOL, "Sol", Coord::new(0, 0), Economy::Industrial);
    sol.market.add_stock(Commodity::Water, 100);
    sol.market.add_stock(Commodity::Food, 50);
    w.add_system(sol);
    w.add_system(StarSystem::new(
        SystemId(2),
        "Vega",
        Coord::new(6, 8),
        Economy::HighTech,
    ));
    w.add_lane(SOL, SystemId(2));
    w.add_ship(Ship::new(KESTREL, "Kestrel", ShipClass::Freighter, SOL));
    w.add_ship(Ship::new(WREN, "Wren", ShipClass::Shuttle, SystemId(2)));
    *w.player_mut() = Player::new("Ada", Credits::new(1_000));
    w
}

fn app() -> drift::app::App {
    local(sample_world(), KESTREL)
}

fn key(app: &mut drift::app::App, code: KeyCode) {
    press(app, KeyEvent::new(code, KeyModifiers::NONE));
}

fn ctrl(app: &mut drift::app::App, c: char) {
    press(app, KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
}

fn type_text(app: &mut drift::app::App, text: &str) {
    for c in text.chars() {
        key(app, KeyCode::Char(c));
    }
}

/// Type a command at the prompt and press Enter.
fn command(app: &mut drift::app::App, line: &str) {
    type_text(app, line);
    key(app, KeyCode::Enter);
}

fn text(buffer: &Buffer) -> String {
    let area = buffer.area;
    let mut out = String::new();
    for y in 0..area.height {
        for x in 0..area.width {
            out.push_str(buffer[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

fn screen(app: &drift::app::App) -> String {
    text(&draw(app, 100, 30))
}

fn held(app: &drift::app::App, commodity: Commodity) -> u32 {
    world(app)
        .ship(KESTREL)
        .unwrap()
        .cargo
        .quantity_of(commodity)
}

/// From the market table's first row, move the highlight down to
/// `commodity`. Assumes the table has focus and lists `Commodity::ALL`
/// in order.
fn highlight(app: &mut drift::app::App, commodity: Commodity) {
    let row = Commodity::ALL.iter().position(|c| *c == commodity).unwrap();
    for _ in 0..row {
        key(app, KeyCode::Char('j'));
    }
}

/// F4, Tab: the market screen with its table focused, first row highlighted.
fn browse_market(app: &mut drift::app::App) {
    key(app, KeyCode::F(4));
    key(app, KeyCode::Tab);
}

mod screens {
    use super::*;

    #[test]
    fn the_tab_bar_names_every_screen() {
        let text = screen(&app());
        for name in ["Bridge", "Map", "Market", "Fleet"] {
            assert!(text.contains(name), "{name} missing:\n{text}");
        }
    }

    #[test]
    fn the_header_shows_tick_and_credits_on_every_screen() {
        let mut app = app();
        command(&mut app, "wait 3");
        for f in 2..=5 {
            key(&mut app, KeyCode::F(f));
            let text = screen(&app);
            assert!(text.contains("1,000 cr"), "F{f}:\n{text}");
            assert!(text.contains('3'), "F{f}: no tick:\n{text}");
        }
    }

    #[test]
    fn the_map_shows_every_system_and_the_selected_ship() {
        let mut app = app();
        key(&mut app, KeyCode::F(3));
        let text = screen(&app);
        for name in ["Sol", "Vega", "Kestrel"] {
            assert!(text.contains(name), "{name} missing from the map:\n{text}");
        }
        assert!(
            !text.contains("Industrial"),
            "the map shouldn't be the bridge:\n{text}"
        );
    }

    #[test]
    fn the_market_screen_lists_every_commodity_with_what_you_hold() {
        let mut app = app();
        key(&mut app, KeyCode::F(4));
        let text = screen(&app);
        assert!(text.contains("Held"), "{text}");
        for c in Commodity::ALL {
            assert!(text.contains(c.name()), "{c} missing:\n{text}");
        }
    }

    #[test]
    fn the_fleet_screen_lists_every_ship() {
        let mut app = app();
        key(&mut app, KeyCode::F(5));
        let text = screen(&app);
        for expected in ["Kestrel", "Wren", "Freighter", "Shuttle", "Vega"] {
            assert!(text.contains(expected), "{expected} missing:\n{text}");
        }
    }

    #[test]
    fn f2_comes_back_to_the_bridge() {
        let mut app = app();
        key(&mut app, KeyCode::F(5));
        key(&mut app, KeyCode::F(2));
        assert!(screen(&app).contains("Industrial"));
    }
}

mod focus {
    use super::*;

    #[test]
    fn number_keys_switch_screens_only_while_browsing() {
        let mut app = app();
        type_text(&mut app, "3");
        assert!(screen(&app).contains("Industrial"), "typing 3 types");
        key(&mut app, KeyCode::Esc); // clear the line
        key(&mut app, KeyCode::Tab);
        type_text(&mut app, "3");
        assert!(screen(&app).contains("Held"), "browsing, 3 is the market");
    }

    #[test]
    fn the_same_key_types_or_moves_depending_on_focus() {
        let mut app = app();
        type_text(&mut app, "j");
        browse_market(&mut app);
        key(&mut app, KeyCode::Char('j')); // Water → second row
        key(&mut app, KeyCode::Char('b'));
        command(&mut app, "1");
        assert_eq!(held(&app, Commodity::ALL[1]), 1);
        // The 'j' typed first is still in the command line.
        key(&mut app, KeyCode::Tab);
        key(&mut app, KeyCode::Enter);
        assert!(
            log(&app).iter().any(|line| line.contains("> j")),
            "{:?}",
            log(&app)
        );
    }

    #[test]
    fn esc_leaves_the_table_and_clears_the_line() {
        let mut app = app();
        browse_market(&mut app);
        key(&mut app, KeyCode::Esc);
        type_text(&mut app, "wait 2");
        key(&mut app, KeyCode::Esc);
        type_text(&mut app, "wait 1");
        key(&mut app, KeyCode::Enter);
        assert_eq!(world(&app).current_tick(), 1);
    }
}

mod market {
    use super::*;

    #[test]
    fn buy_through_the_dialog() {
        let mut app = app();
        browse_market(&mut app);
        highlight(&mut app, Commodity::Water);
        key(&mut app, KeyCode::Char('b'));
        type_text(&mut app, "5");

        let price = world(&app).quote(SOL, Commodity::Water).unwrap().buy;
        let total = price.checked_mul(5).unwrap().to_string();
        let text = screen(&app);
        assert!(text.contains(&total), "no total {total}:\n{text}");

        key(&mut app, KeyCode::Enter);
        assert_eq!(held(&app, Commodity::Water), 5);
        // The dialog closed, so `b` opens a new one.
        key(&mut app, KeyCode::Char('b'));
        command(&mut app, "1");
        assert_eq!(held(&app, Commodity::Water), 6);
    }

    #[test]
    fn sell_everything_through_the_dialog() {
        let mut world = sample_world();
        world
            .ship_mut(KESTREL)
            .unwrap()
            .cargo
            .load(Commodity::Food, 10)
            .unwrap();
        let mut app = local(world, KESTREL);
        browse_market(&mut app);
        highlight(&mut app, Commodity::Food);
        key(&mut app, KeyCode::Char('s'));
        command(&mut app, "all");
        assert_eq!(held(&app, Commodity::Food), 0);
        assert!(app.world().player().credits() > Credits::new(1_000));
    }

    #[test]
    fn a_bad_quantity_keeps_the_dialog_open() {
        let mut app = app();
        browse_market(&mut app);
        key(&mut app, KeyCode::Char('b'));
        command(&mut app, "0");
        assert_eq!(held(&app, Commodity::ALL[0]), 0);
        // Still open: fix the number and try again.
        key(&mut app, KeyCode::Backspace);
        command(&mut app, "3");
        assert_eq!(held(&app, Commodity::ALL[0]), 3);
    }

    #[test]
    fn esc_cancels_a_trade_and_returns_to_the_table() {
        let mut app = app();
        browse_market(&mut app);
        key(&mut app, KeyCode::Char('b'));
        type_text(&mut app, "5");
        key(&mut app, KeyCode::Esc);
        assert!(world(&app).ship(KESTREL).unwrap().cargo.is_empty());
        // Back on the table: j moves, b opens a new dialog.
        key(&mut app, KeyCode::Char('j'));
        key(&mut app, KeyCode::Char('b'));
        command(&mut app, "2");
        assert_eq!(held(&app, Commodity::ALL[1]), 2);
    }

    #[test]
    fn an_open_dialog_takes_every_key() {
        let mut app = app();
        browse_market(&mut app);
        key(&mut app, KeyCode::Char('b'));
        // In the table, q asks to quit and 5 switches screens. In the
        // dialog they're just text (and not a valid quantity).
        type_text(&mut app, "q");
        key(&mut app, KeyCode::F(5));
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Char('y'));
        assert!(!should_quit(&app));
        key(&mut app, KeyCode::Esc);
        assert!(screen(&app).contains("Held"), "still on the market");
    }

    #[test]
    fn trading_needs_a_docked_ship() {
        let mut app = app();
        command(&mut app, "go vega");
        browse_market(&mut app);
        key(&mut app, KeyCode::Char('b'));
        let last = log(&app).last().cloned().unwrap_or_default();
        assert!(last.starts_with("Error"), "{last}");
    }

    #[test]
    fn in_remote_mode_a_dialog_trade_becomes_an_order() {
        let mut app = remote(sample_world(), KESTREL);
        browse_market(&mut app);
        highlight(&mut app, Commodity::Water);
        key(&mut app, KeyCode::Char('b'));
        command(&mut app, "5");
        assert_eq!(
            sent_orders(&mut app),
            [Command::Buy {
                quantity: Quantity::Exactly(5),
                commodity: Commodity::Water,
            }]
        );
        assert!(world(&app).ship(KESTREL).unwrap().cargo.is_empty());
    }

    #[test]
    fn a_new_snapshot_reaches_the_market_screen() {
        let mut app = remote(sample_world(), KESTREL);
        key(&mut app, KeyCode::F(4));
        let mut newer = sample_world();
        newer
            .system_mut(SOL)
            .unwrap()
            .market
            .add_stock(Commodity::Ore, 777);
        snapshot(&mut app, newer);
        assert!(screen(&app).contains("777"), "{}", screen(&app));
    }

    #[test]
    fn a_new_snapshot_keeps_the_highlighted_row() {
        let mut app = remote(sample_world(), KESTREL);
        browse_market(&mut app);
        highlight(&mut app, Commodity::Ore);
        let mut newer = sample_world();
        newer.advance();
        snapshot(&mut app, newer);
        key(&mut app, KeyCode::Char('b'));
        command(&mut app, "1");
        assert_eq!(
            sent_orders(&mut app),
            [Command::Buy {
                quantity: Quantity::Exactly(1),
                commodity: Commodity::Ore,
            }]
        );
    }
}

mod fleet {
    use super::*;

    #[test]
    fn enter_selects_the_highlighted_ship() {
        let mut app = app();
        key(&mut app, KeyCode::F(5));
        key(&mut app, KeyCode::Tab);
        key(&mut app, KeyCode::Down);
        key(&mut app, KeyCode::Enter);
        assert_eq!(selected_ship(&app), WREN);
        key(&mut app, KeyCode::Up);
        assert_eq!(selected_ship(&app), WREN, "moving alone doesn't select");
    }
}

mod overlays {
    use super::*;

    #[test]
    fn f1_toggles_help_listing_the_keys() {
        let mut app = app();
        key(&mut app, KeyCode::F(1));
        let text = screen(&app);
        assert!(text.contains("ctrl+c"), "{text}");
        key(&mut app, KeyCode::F(1));
        assert!(!screen(&app).contains("ctrl+c"));
    }

    #[test]
    fn q_asks_before_quitting() {
        let mut app = app();
        key(&mut app, KeyCode::Tab);
        key(&mut app, KeyCode::Char('q'));
        assert!(!should_quit(&app));
        key(&mut app, KeyCode::Char('n'));
        assert!(!should_quit(&app));
        key(&mut app, KeyCode::Char('q'));
        key(&mut app, KeyCode::Char('y'));
        assert!(should_quit(&app));
    }

    #[test]
    fn ctrl_c_quits_from_anywhere() {
        let mut app = app();
        browse_market(&mut app);
        key(&mut app, KeyCode::Char('b'));
        ctrl(&mut app, 'c');
        assert!(should_quit(&app));
    }
}

mod key_config {
    use super::*;

    #[test]
    fn a_key_can_be_rebound() {
        let mut app = app();
        configure_keys(&mut app, "browsing x buy\n").unwrap();
        browse_market(&mut app);
        key(&mut app, KeyCode::Char('x'));
        command(&mut app, "2");
        assert_eq!(held(&app, Commodity::ALL[0]), 2);
    }

    #[test]
    fn none_unbinds_a_key() {
        let mut app = app();
        configure_keys(&mut app, "# no accidental purchases\nbrowsing b none\n").unwrap();
        browse_market(&mut app);
        key(&mut app, KeyCode::Char('b'));
        type_text(&mut app, "2");
        assert!(world(&app).ship(KESTREL).unwrap().cargo.is_empty());
    }

    #[test]
    fn help_shows_the_bindings_in_use() {
        let mut app = app();
        configure_keys(&mut app, "global f10 help").unwrap();
        key(&mut app, KeyCode::F(10));
        assert!(screen(&app).contains("f10"));
    }

    #[test]
    fn a_bad_file_names_the_line_and_changes_nothing() {
        let mut app = app();
        let err = configure_keys(&mut app, "browsing x buy\nbrowsing ctrl+ buy\n").unwrap_err();
        assert!(err.contains("line 2"), "{err}");
        browse_market(&mut app);
        key(&mut app, KeyCode::Char('x'));
        type_text(&mut app, "2");
        key(&mut app, KeyCode::Enter); // Enter on a table row opens a buy dialog
        assert!(world(&app).ship(KESTREL).unwrap().cargo.is_empty());
    }
}

mod drawing {
    use super::*;

    /// Every screen, the help, a dialog and the quit question.
    fn every_view(app: &mut drift::app::App, mut check: impl FnMut(&drift::app::App, &str)) {
        for f in 2..=5 {
            key(app, KeyCode::F(f));
            check(app, &format!("F{f}"));
        }
        key(app, KeyCode::F(1));
        check(app, "help");
        key(app, KeyCode::F(1));
        browse_market(app);
        key(app, KeyCode::Char('b'));
        type_text(app, "x");
        key(app, KeyCode::Enter); // an error message, too
        check(app, "trade dialog");
        key(app, KeyCode::Esc);
        key(app, KeyCode::Char('q'));
        check(app, "quit dialog");
    }

    #[test]
    fn the_plain_theme_uses_no_color() {
        let mut app = app();
        command(&mut app, "go nowhere"); // an error in the log
        use_plain_theme(&mut app);
        every_view(&mut app, |app, view| {
            let buffer = draw(app, 100, 30);
            for cell in buffer.content() {
                assert_eq!(
                    (cell.fg, cell.bg),
                    (Color::Reset, Color::Reset),
                    "{view}: {:?} is colored",
                    cell.symbol()
                );
            }
        });
    }

    #[test]
    fn every_view_survives_a_tiny_terminal() {
        let mut app = app();
        every_view(&mut app, |app, _| {
            for (w, h) in [(1, 1), (20, 5), (40, 12)] {
                draw(app, w, h);
            }
        });
    }
}
