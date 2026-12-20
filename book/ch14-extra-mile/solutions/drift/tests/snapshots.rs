//! The reference's own snapshot tests, from Chapter 12. These are *not* in
//! the milestone: they pin this crate's exact screens and dump format,
//! which yours will differ from.
//!
//! In Chapter 13 they're the safety net for the storage refactor. The
//! snapshot files are **unchanged** from Chapter 12: the new layout
//! produces byte-for-byte the same screens and the same golden world.
//!
//! The first run of a new snapshot writes `snapshots/*.snap.new` and
//! fails. Review it with `cargo insta review` (install it with
//! `cargo install cargo-insta`), accept it, and commit the `.snap` file.
//! From then on, any change to the output fails the test and shows a diff.

use drift_ref_ch14::app::{Action, App, Screen};
use drift_ref_ch14::domain::ShipId;
use drift_ref_ch14::journal::{Journal, replay};
use drift_ref_ch14::scenario::starter_world;
use drift_ref_ch14::ui::{self, Theme};
use ratatui::{Terminal, backend::TestBackend};

fn type_line(app: &mut App, line: &str) {
    for c in line.chars() {
        app.update(Action::Input(c));
    }
    app.update(Action::Submit);
}

/// A small, fixed game: the same world every run.
fn game() -> App {
    let mut app = App::new(starter_world(1), ShipId(1));
    app.set_theme(Theme::plain());
    for line in ["buy 10 water", "go vega", "wait 2"] {
        type_line(&mut app, line);
    }
    app
}

/// The screen as text. Trailing spaces are trimmed so the snapshot files
/// don't depend on editors that strip them.
fn screen(app: &App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| ui::render(app, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..buffer.area.height)
        .map(|y| {
            let line: String = (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect();
            line.trim_end().to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn every_screen() {
    let mut app = game();
    for screen_kind in Screen::ALL {
        app.update(Action::Show(screen_kind));
        // One snapshot per screen, named after it.
        insta::assert_snapshot!(screen_kind.title().to_lowercase(), screen(&app));
    }
}

#[test]
fn the_help_overlay() {
    let mut app = game();
    app.update(Action::ToggleHelp);
    insta::assert_snapshot!(screen(&app));
}

/// A golden master: the whole world after a scripted game. Any change to
/// the rules (prices, travel times, production) shows up here as a diff,
/// on purpose. If the change was intended, accept the new snapshot.
#[test]
fn golden_game() {
    let mut app = App::new(starter_world(7), ShipId(1));
    for line in [
        "buy 10 water",
        "go vega",
        "wait 6",
        "sell all water",
        "ship 2",
        "buy 5 food",
        "go sol",
        "wait 4",
    ] {
        type_line(&mut app, line);
    }
    let journal = app.journal();
    insta::assert_snapshot!("golden_journal", journal.to_text());
    // The journal and the world agree.
    let replayed = replay(
        starter_world(7),
        &Journal::parse(&journal.to_text()).unwrap(),
    )
    .unwrap();
    assert_eq!(replayed.dump(), app.world().dump());
    insta::assert_snapshot!("golden_world", app.world().dump());
}
