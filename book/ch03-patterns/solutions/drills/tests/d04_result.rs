// Copy of book/ch03-patterns/drills/tests/d04_result.rs, run against the solution crate.
use ch03_drills_solution::d04_result::*;

#[test]
fn coords_parse() {
    assert_eq!(parse_coord("3,4"), Ok((3, 4)));
    assert_eq!(parse_coord(" 3 , -4 "), Ok((3, -4)));
    assert_eq!(parse_coord("-1000,1000"), Ok((-1000, 1000)));
}

#[test]
fn coord_shape_errors() {
    assert_eq!(
        parse_coord("3 4"),
        Err(CoordError::WrongShape("3 4".into()))
    );
    assert_eq!(
        parse_coord("1,2,3"),
        Err(CoordError::WrongShape("1,2,3".into()))
    );
    assert_eq!(parse_coord(""), Err(CoordError::WrongShape("".into())));
}

#[test]
fn coord_number_errors() {
    assert_eq!(parse_coord("x, 4"), Err(CoordError::NotANumber("x".into())));
    assert_eq!(
        parse_coord("3, 4.5"),
        Err(CoordError::NotANumber("4.5".into()))
    );
    assert_eq!(parse_coord("3,"), Err(CoordError::NotANumber("".into())));
}

#[test]
fn coord_range_errors() {
    assert_eq!(parse_coord("1001,0"), Err(CoordError::OutOfRange(1001)));
    assert_eq!(parse_coord("0,-1001"), Err(CoordError::OutOfRange(-1001)));
    assert_eq!(
        parse_coord("99999999999,0"),
        Err(CoordError::OutOfRange(99_999_999_999)),
        "too big for i32, but still reported as out of range"
    );
}

#[test]
fn lines() {
    assert_eq!(
        parse_line("Kepler Station @ -4, 3"),
        Ok(Waypoint {
            name: "Kepler Station".into(),
            x: -4,
            y: 3
        })
    );
    assert_eq!(parse_line("Kepler -4,3"), Err(LineError::MissingAt));
    assert_eq!(parse_line("   @ 1,2"), Err(LineError::EmptyName));
    assert_eq!(
        parse_line("Vega @ 1;2"),
        Err(LineError::Coord(CoordError::WrongShape(" 1;2".into())))
    );
}

#[test]
fn chart_skips_comments_and_blanks() {
    let chart = "\
# Inner systems
Sol @ 0,0

   # indented comment
Vega @ 6, 8
";
    let waypoints = parse_chart(chart).unwrap();
    let names: Vec<&str> = waypoints.iter().map(|w| w.name.as_str()).collect();
    assert_eq!(names, ["Sol", "Vega"]);
    assert_eq!(parse_chart(""), Ok(vec![]));
}

#[test]
fn chart_reports_first_error_with_line_number() {
    let chart = "\
Sol @ 0,0
# fine
Vega 6,8
Lyra @ x,1
";
    assert_eq!(
        parse_chart(chart),
        Err(ChartError {
            line: 3,
            error: LineError::MissingAt
        })
    );
}

#[test]
fn chart_wraps_coord_errors() {
    assert_eq!(
        parse_chart("Sol @ 0,0\nFar @ 5000,0"),
        Err(ChartError {
            line: 2,
            error: LineError::Coord(CoordError::OutOfRange(5000))
        })
    );
}
