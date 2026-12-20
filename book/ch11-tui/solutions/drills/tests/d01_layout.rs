// Copy of book/ch11-tui/drills/tests/d01_layout.rs, run against the solution crate.
use ch11_drills_solution::d01_layout::*;
use ratatui::layout::Rect;

const SCREEN: Rect = Rect::new(0, 0, 80, 24);

#[test]
fn bands_on_a_normal_screen() {
    let b = bands(SCREEN);
    assert_eq!(b.header, Rect::new(0, 0, 80, 1));
    assert_eq!(b.body, Rect::new(0, 1, 80, 20));
    assert_eq!(b.footer, Rect::new(0, 21, 80, 3));
}

#[test]
fn bands_respect_an_offset_area() {
    // Layouts work inside any area, not just the whole screen.
    let b = bands(Rect::new(10, 5, 30, 10));
    assert_eq!(b.header, Rect::new(10, 5, 30, 1));
    assert_eq!(b.body, Rect::new(10, 6, 30, 6));
    assert_eq!(b.footer, Rect::new(10, 12, 30, 3));
}

#[test]
fn the_body_gives_way_first() {
    let b = bands(Rect::new(0, 0, 80, 4));
    assert_eq!(b.header.height, 1);
    assert_eq!(b.body.height, 0);
    assert_eq!(b.footer.height, 3);
}

#[test]
fn sidebar_is_fixed_until_it_would_take_over() {
    assert_eq!(
        sidebar(SCREEN, 20),
        [Rect::new(0, 0, 20, 24), Rect::new(20, 0, 60, 24)]
    );
    // 50 > 80 / 3, so the sidebar is capped at 26.
    assert_eq!(
        sidebar(SCREEN, 50),
        [Rect::new(0, 0, 26, 24), Rect::new(26, 0, 54, 24)]
    );
}

#[test]
fn centered_box() {
    assert_eq!(centered(SCREEN, 40, 10), Rect::new(20, 7, 40, 10));
    assert_eq!(
        centered(Rect::new(0, 0, 10, 4), 40, 10),
        Rect::new(0, 0, 10, 4),
        "too big: shrinks to the area"
    );
}

#[test]
fn grid_cells_in_reading_order() {
    let cells = grid(Rect::new(0, 0, 20, 10), 2, 2);
    assert_eq!(
        cells,
        [
            Rect::new(0, 0, 10, 5),
            Rect::new(10, 0, 10, 5),
            Rect::new(0, 5, 10, 5),
            Rect::new(10, 5, 10, 5),
        ]
    );
}

#[test]
fn uneven_grid_covers_everything_without_overlap() {
    let area = Rect::new(0, 0, 23, 7);
    let cells = grid(area, 3, 2);
    assert_eq!(cells.len(), 6);
    let total: u32 = cells.iter().map(|c| c.area()).sum();
    assert_eq!(total, area.area());
    for (i, a) in cells.iter().enumerate() {
        for b in &cells[i + 1..] {
            assert!(!a.intersects(*b), "{a:?} overlaps {b:?}");
        }
    }
}

#[test]
fn empty_grid() {
    assert!(grid(SCREEN, 0, 3).is_empty());
}

#[test]
fn responsive_columns_fit_the_width() {
    assert_eq!(responsive_columns(SCREEN, 25).len(), 3);
    assert_eq!(responsive_columns(SCREEN, 20).len(), 4);
    let squeezed = responsive_columns(Rect::new(0, 0, 10, 5), 25);
    assert_eq!(squeezed, [Rect::new(0, 0, 10, 5)], "always one column");
    assert!(responsive_columns(Rect::new(0, 0, 0, 5), 25).is_empty());
}
