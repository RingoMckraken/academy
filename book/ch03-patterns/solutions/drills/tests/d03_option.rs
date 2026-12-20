// Copy of book/ch03-patterns/drills/tests/d03_option.rs, run against the solution crate.
use ch03_drills_solution::d03_option::*;

fn pilot(name: &str, callsign: Option<&str>, ship: Option<u32>, fuel: Option<u32>) -> Pilot {
    Pilot {
        name: name.to_string(),
        callsign: callsign.map(str::to_string),
        ship,
        fuel,
    }
}

#[test]
fn display_names() {
    assert_eq!(
        display_name(&pilot("Ada", Some("Ghost"), None, None)),
        "Ghost"
    );
    assert_eq!(display_name(&pilot("Ada", None, None, None)), "Ada");
}

#[test]
fn fuel_parsing() {
    assert_eq!(parse_fuel("250"), Some(250));
    assert_eq!(parse_fuel("  1000\n"), Some(1000));
    assert_eq!(parse_fuel("1001"), None);
    assert_eq!(parse_fuel("-5"), None);
    assert_eq!(parse_fuel("lots"), None);
    assert_eq!(parse_fuel(""), None);
}

#[test]
fn first_ship() {
    let crew = [
        pilot("A", None, None, None),
        pilot("B", None, Some(7), None),
        pilot("C", None, Some(9), None),
    ];
    assert_eq!(first_assigned_ship(&crew), Some(7));
    assert_eq!(first_assigned_ship(&crew[..1]), None);
    assert_eq!(first_assigned_ship(&[]), None);
}

#[test]
fn totals() {
    let all = [
        pilot("A", None, None, Some(10)),
        pilot("B", None, None, Some(5)),
    ];
    assert_eq!(total_fuel(&all), Some(15));
    let one_missing = [
        pilot("A", None, None, Some(10)),
        pilot("B", None, None, None),
    ];
    assert_eq!(total_fuel(&one_missing), None);
    assert_eq!(total_fuel(&[]), Some(0), "nobody missing: total is 0");
}

#[test]
fn jumps() {
    assert_eq!(
        fuel_after_jump(&pilot("A", None, None, Some(10)), 4),
        Some(6)
    );
    assert_eq!(
        fuel_after_jump(&pilot("A", None, None, Some(10)), 10),
        Some(0)
    );
    assert_eq!(fuel_after_jump(&pilot("A", None, None, Some(3)), 4), None);
    assert_eq!(fuel_after_jump(&pilot("A", None, None, None), 0), None);
}

#[test]
fn optional_args() {
    assert_eq!(parse_optional_ticks(None), Ok(None));
    assert_eq!(parse_optional_ticks(Some("12")), Ok(Some(12)));
    assert!(parse_optional_ticks(Some("x")).is_err());
}
