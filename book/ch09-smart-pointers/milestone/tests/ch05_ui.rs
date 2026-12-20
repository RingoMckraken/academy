//! Chapter 5 acceptance tests: reusable UI components.
//!
//! `InputLine` and `LogView` are tested on their own, with no `App` and no
//! `World`. That's the payoff of making them components.

use drift::app::{Action, App, action_for_key};
use drift::domain::{Coord, Economy, Ship, ShipClass, ShipId, StarSystem, SystemId, World};
use drift::ui::{Component, InputLine, LogView};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Works for *any* component: proves the trait and its associated type.
fn feed<C: Component>(component: &mut C, actions: &[Action]) -> Vec<C::Output> {
    let mut outputs = Vec::new();
    for &action in actions {
        if let Some(output) = component.handle(action) {
            outputs.push(output);
        }
    }
    outputs
}

fn typing(text: &str) -> Vec<Action> {
    text.chars().map(Action::Input).collect()
}

mod keys {
    use super::*;

    #[test]
    fn editing_and_navigation_keys() {
        let cases = [
            (KeyCode::Left, Action::CursorLeft),
            (KeyCode::Right, Action::CursorRight),
            (KeyCode::Home, Action::Home),
            (KeyCode::End, Action::End),
            (KeyCode::Delete, Action::Delete),
            (KeyCode::Up, Action::HistoryPrev),
            (KeyCode::Down, Action::HistoryNext),
            (KeyCode::PageUp, Action::ScrollUp),
            (KeyCode::PageDown, Action::ScrollDown),
        ];
        for (code, action) in cases {
            assert_eq!(
                action_for_key(KeyEvent::new(code, KeyModifiers::NONE)),
                Some(action),
                "{code:?}"
            );
        }
    }
}

mod input_line {
    use super::*;

    #[test]
    fn typing_appends_and_moves_the_cursor() {
        let mut input = InputLine::new();
        feed(&mut input, &typing("go vega"));
        assert_eq!(input.text(), "go vega");
        assert_eq!(input.cursor(), 7);
    }

    #[test]
    fn inserting_in_the_middle() {
        let mut input = InputLine::new();
        feed(&mut input, &typing("by 5"));
        feed(
            &mut input,
            &[Action::Home, Action::CursorRight, Action::Input('u')],
        );
        assert_eq!(input.text(), "buy 5");
        assert_eq!(input.cursor(), 2);
        feed(&mut input, &[Action::End, Action::Input('0')]);
        assert_eq!(input.text(), "buy 50");
    }

    #[test]
    fn cursor_stays_in_bounds() {
        let mut input = InputLine::new();
        feed(
            &mut input,
            &[Action::CursorLeft, Action::Backspace, Action::Delete],
        );
        assert_eq!((input.text(), input.cursor()), ("", 0));
        feed(&mut input, &typing("ab"));
        feed(&mut input, &[Action::CursorRight, Action::CursorRight]);
        assert_eq!(input.cursor(), 2);
        feed(&mut input, &[Action::Delete]);
        assert_eq!(input.text(), "ab", "delete at the end does nothing");
    }

    #[test]
    fn backspace_and_delete_around_the_cursor() {
        let mut input = InputLine::new();
        feed(&mut input, &typing("wait 15"));
        feed(&mut input, &[Action::CursorLeft, Action::Backspace]);
        assert_eq!(input.text(), "wait 5");
        assert_eq!(input.cursor(), 5);
        feed(&mut input, &[Action::Home, Action::Delete]);
        assert_eq!(input.text(), "ait 5");
        assert_eq!(input.cursor(), 0);
    }

    #[test]
    fn multibyte_characters() {
        // 'é' is 2 bytes in UTF-8. The cursor counts characters.
        let mut input = InputLine::new();
        feed(&mut input, &typing("café"));
        assert_eq!(input.cursor(), 4);
        feed(&mut input, &[Action::CursorLeft, Action::Input('x')]);
        assert_eq!(input.text(), "cafxé");
        feed(&mut input, &[Action::End, Action::Backspace]);
        assert_eq!(input.text(), "cafx");
        feed(&mut input, &typing("🚀"));
        feed(&mut input, &[Action::CursorLeft, Action::Delete]);
        assert_eq!(input.text(), "cafx");
    }

    #[test]
    fn submit_returns_the_trimmed_line_and_clears() {
        let mut input = InputLine::new();
        let out = feed(
            &mut input,
            &[typing("  wait 3 "), vec![Action::Submit]].concat(),
        );
        assert_eq!(out, vec!["wait 3".to_string()]);
        assert_eq!((input.text(), input.cursor()), ("", 0));
    }

    #[test]
    fn blank_submit_returns_nothing() {
        let mut input = InputLine::new();
        let out = feed(
            &mut input,
            &[Action::Submit, Action::Input(' '), Action::Submit],
        );
        assert!(out.is_empty());
    }

    #[test]
    fn other_actions_are_ignored() {
        let mut input = InputLine::new();
        feed(&mut input, &typing("x"));
        let out = feed(&mut input, &[Action::ScrollUp, Action::Quit]);
        assert!(out.is_empty());
        assert_eq!(input.text(), "x");
    }

    fn submitted(commands: &[&str]) -> InputLine {
        let mut input = InputLine::new();
        for command in commands {
            feed(&mut input, &typing(command));
            feed(&mut input, &[Action::Submit]);
        }
        input
    }

    #[test]
    fn history_walks_back_and_forward() {
        let mut input = submitted(&["wait", "go vega", "help"]);
        feed(&mut input, &[Action::HistoryPrev]);
        assert_eq!(input.text(), "help");
        assert_eq!(input.cursor(), 4, "cursor at the end of the recalled line");
        feed(&mut input, &[Action::HistoryPrev, Action::HistoryPrev]);
        assert_eq!(input.text(), "wait");
        feed(&mut input, &[Action::HistoryPrev]);
        assert_eq!(input.text(), "wait", "stops at the oldest");
        feed(&mut input, &[Action::HistoryNext]);
        assert_eq!(input.text(), "go vega");
    }

    #[test]
    fn history_restores_the_draft() {
        let mut input = submitted(&["wait"]);
        feed(&mut input, &typing("buy 5"));
        feed(&mut input, &[Action::HistoryPrev]);
        assert_eq!(input.text(), "wait");
        feed(&mut input, &[Action::HistoryNext]);
        assert_eq!(input.text(), "buy 5", "back to what you were typing");
        feed(&mut input, &[Action::HistoryNext]);
        assert_eq!(input.text(), "buy 5", "already at the bottom");
    }

    #[test]
    fn history_skips_repeats_and_empty_history_is_harmless() {
        let input = submitted(&["wait", "wait", "help", "wait"]);
        assert_eq!(input.history(), ["wait", "help", "wait"]);

        let mut fresh = InputLine::new();
        feed(&mut fresh, &[Action::HistoryPrev, Action::HistoryNext]);
        assert_eq!(fresh.text(), "");
    }
}

mod log_view {
    use super::*;

    fn log_of(n: usize) -> LogView {
        let mut log = LogView::new();
        for i in 0..n {
            log.push(format!("line {i}"));
        }
        log
    }

    fn screen(log: &LogView, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(40, height)).unwrap();
        terminal
            .draw(|frame| log.render(frame, frame.area()))
            .unwrap();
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
    fn push_accepts_str_and_string() {
        let mut log = LogView::new();
        log.push("a");
        log.push(String::from("b"));
        assert_eq!(log.lines(), ["a", "b"]);
    }

    #[test]
    fn scrolling_is_clamped() {
        let mut log = log_of(12);
        assert_eq!(log.scroll(), 0);
        feed(&mut log, &[Action::ScrollUp]);
        assert_eq!(log.scroll(), LogView::SCROLL_STEP);
        feed(&mut log, &[Action::ScrollUp; 10]);
        assert_eq!(log.scroll(), 11, "the oldest line stays on screen");
        feed(&mut log, &[Action::ScrollDown; 10]);
        assert_eq!(log.scroll(), 0);
    }

    #[test]
    fn new_lines_jump_back_to_the_bottom() {
        let mut log = log_of(20);
        feed(&mut log, &[Action::ScrollUp]);
        log.push("fresh");
        assert_eq!(log.scroll(), 0);
    }

    #[test]
    fn renders_the_window_it_is_scrolled_to() {
        let mut log = log_of(10);
        // Height 5 = 3 lines inside the border.
        let bottom = screen(&log, 5);
        assert!(bottom.contains("line 9") && bottom.contains("line 7"));
        assert!(!bottom.contains("line 6"));

        feed(&mut log, &[Action::ScrollUp]); // up 5: lines 2..=4
        let scrolled = screen(&log, 5);
        assert!(
            scrolled.contains("line 4") && scrolled.contains("line 2"),
            "{scrolled}"
        );
        assert!(!scrolled.contains("line 9"));
    }

    #[test]
    fn empty_log_renders() {
        screen(&LogView::new(), 5);
        screen(&log_of(3), 2);
    }
}

mod app_wiring {
    use super::*;

    fn app() -> App {
        let mut w = World::new();
        w.add_system(StarSystem::new(
            SystemId(1),
            "Sol",
            Coord::new(0, 0),
            Economy::Industrial,
        ));
        w.add_ship(Ship::new(
            ShipId(1),
            "Kestrel",
            ShipClass::Freighter,
            SystemId(1),
        ));
        App::new(w, ShipId(1))
    }

    fn submit(app: &mut App, line: &str) {
        for c in line.chars() {
            app.update(Action::Input(c));
        }
        app.update(Action::Submit);
    }

    #[test]
    fn up_recalls_the_last_command() {
        let mut app = app();
        submit(&mut app, "wait 2");
        app.update(Action::HistoryPrev);
        assert_eq!(app.input(), "wait 2");
        app.update(Action::Submit);
        assert_eq!(app.world().current_tick(), 4);
    }

    #[test]
    fn page_up_scrolls_the_log_not_the_input() {
        let mut app = app();
        for _ in 0..10 {
            submit(&mut app, "wait");
        }
        app.update(Action::Input('x'));
        app.update(Action::ScrollUp);
        assert!(app.log_view().scroll() > 0);
        assert_eq!(app.input(), "x");
    }
}
