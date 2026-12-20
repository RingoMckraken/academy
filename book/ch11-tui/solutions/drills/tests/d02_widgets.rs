// Copy of book/ch11-tui/drills/tests/d02_widgets.rs, run against the solution crate.
use ch11_drills_solution::d02_widgets::*;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::{StatefulWidget, Widget};

/// Render into a fresh buffer and return its rows as strings.
fn gauge(fuel: u32, capacity: u32, width: u16) -> Vec<String> {
    let area = Rect::new(0, 0, width, 1);
    let mut buf = Buffer::empty(area);
    FuelGauge { fuel, capacity }.render(area, &mut buf);
    rows(&buf)
}

fn rows(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height)
        .map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn percent_rounds_down_and_handles_zero() {
    assert_eq!(
        FuelGauge {
            fuel: 1,
            capacity: 3
        }
        .percent(),
        33
    );
    assert_eq!(
        FuelGauge {
            fuel: 0,
            capacity: 0
        }
        .percent(),
        0
    );
    assert_eq!(
        FuelGauge {
            fuel: 9,
            capacity: 5
        }
        .percent(),
        100,
        "never above 100"
    );
}

#[test]
fn gauge_fills_the_width() {
    // 20 wide = "[" + 13 bar + "]" + "  40%" (5).
    assert_eq!(gauge(40, 100, 20), ["[#####........]  40%"]);
    assert_eq!(gauge(100, 100, 12), ["[#####] 100%"]);
}

#[test]
fn exact_buffer_comparison() {
    // `Buffer::with_lines` builds an expected buffer from text, so a
    // whole widget can be checked in one assertion: a hand-made snapshot.
    let area = Rect::new(0, 0, 14, 1);
    let mut buf = Buffer::empty(area);
    FuelGauge {
        fuel: 50,
        capacity: 100,
    }
    .render(area, &mut buf);
    let expected = Buffer::with_lines(["[###....]  50%"]);
    // Compare symbols only: `expected` has no colors.
    assert_eq!(rows(&buf), rows(&expected));
}

#[test]
fn too_narrow_for_a_bar_shows_just_the_percentage() {
    assert_eq!(gauge(50, 100, 5), ["50%  "]);
    assert_eq!(gauge(50, 100, 2), ["50"]);
    gauge(50, 100, 0);
}

#[test]
fn low_fuel_is_red() {
    let area = Rect::new(0, 0, 20, 1);
    let mut buf = Buffer::empty(area);
    FuelGauge {
        fuel: 1,
        capacity: 10,
    }
    .render(area, &mut buf);
    assert_eq!(buf[(1, 0)].fg, Color::Red);
}

#[test]
fn draws_inside_its_area_only() {
    let area = Rect::new(0, 0, 30, 3);
    let mut buf = Buffer::empty(area);
    FuelGauge {
        fuel: 5,
        capacity: 10,
    }
    .render(Rect::new(5, 1, 20, 1), &mut buf);
    let rows = rows(&buf);
    assert_eq!(rows[0].trim(), "");
    assert_eq!(rows[2].trim(), "");
    assert!(rows[1].starts_with("     ["));
}

const ITEMS: [&str; 6] = ["Sol", "Vega", "Tau", "Kepler", "Altair", "Proxima"];

fn list(state: &mut ScrollState, height: u16) -> Vec<String> {
    let area = Rect::new(0, 0, 10, height);
    let mut buf = Buffer::empty(area);
    ScrollList { items: &ITEMS }.render(area, &mut buf, state);
    rows(&buf)
        .into_iter()
        .map(|r| r.trim_end().to_string())
        .collect()
}

#[test]
fn shows_the_top_and_marks_the_selection() {
    let mut state = ScrollState::default();
    assert_eq!(list(&mut state, 3), ["> Sol", "  Vega", "  Tau"]);
}

#[test]
fn scrolls_by_one_past_the_bottom() {
    let mut state = ScrollState::default();
    list(&mut state, 3);
    state.selected = 3;
    assert_eq!(list(&mut state, 3), ["  Vega", "  Tau", "> Kepler"]);
    assert_eq!(state.offset, 1);
}

#[test]
fn moving_inside_the_window_does_not_scroll() {
    let mut state = ScrollState {
        selected: 4,
        offset: 2,
    };
    list(&mut state, 3);
    state.selected = 3;
    assert_eq!(list(&mut state, 3), ["  Tau", "> Kepler", "  Altair"]);
    assert_eq!(state.offset, 2, "unchanged");
}

#[test]
fn scrolls_up_to_a_selection_above() {
    let mut state = ScrollState {
        selected: 5,
        offset: 3,
    };
    state.selected = 1;
    assert_eq!(list(&mut state, 3), ["> Vega", "  Tau", "  Kepler"]);
}

#[test]
fn selection_past_the_end_is_clamped() {
    let mut state = ScrollState {
        selected: 99,
        offset: 0,
    };
    list(&mut state, 2);
    assert_eq!(state.selected, 5);
    assert_eq!(state.offset, 4);
}

#[test]
fn empty_list_and_zero_height_are_harmless() {
    let mut state = ScrollState::default();
    list(&mut state, 0);
    let area = Rect::new(0, 0, 5, 2);
    let mut buf = Buffer::empty(area);
    ScrollList { items: &[] }.render(area, &mut buf, &mut state);
}
