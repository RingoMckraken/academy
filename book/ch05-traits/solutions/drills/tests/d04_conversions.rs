// Copy of book/ch05-traits/drills/tests/d04_conversions.rs, run against the solution crate.
use ch05_drills_solution::d04_conversions::*;

#[test]
fn try_from_checks_the_range() {
    assert_eq!(Fuel::try_from(0).map(Fuel::units), Ok(0));
    assert_eq!(Fuel::try_from(1000).map(Fuel::units), Ok(1000));
    assert_eq!(Fuel::try_from(-1), Err(FuelError::Negative(-1)));
    assert_eq!(Fuel::try_from(1001), Err(FuelError::OverCapacity(1001)));
}

#[test]
fn try_into_comes_for_free() {
    let fuel: Result<Fuel, _> = 250i64.try_into();
    assert_eq!(fuel.map(Fuel::units), Ok(250));
}

#[test]
fn from_and_into() {
    let fuel = Fuel::try_from(42).unwrap();
    assert_eq!(u32::from(fuel), 42);
    let units: u32 = fuel.into(); // Into<u32> for Fuel, from the From impl
    assert_eq!(units, 42);
}

#[test]
fn parse_via_from_str() {
    assert_eq!(" 300 ".parse::<Fuel>().map(Fuel::units), Ok(300));
    assert_eq!("-5".parse::<Fuel>(), Err(FuelError::Negative(-5)));
    assert_eq!("9000".parse::<Fuel>(), Err(FuelError::OverCapacity(9000)));
    assert_eq!(
        "lots".parse::<Fuel>(),
        Err(FuelError::NotANumber("lots".into()))
    );
}

#[test]
fn into_string_constructor() {
    let from_str = Beacon::new("Sol Relay");
    let from_string = Beacon::new(String::from("Sol Relay"));
    assert_eq!(from_str, from_string);
}

#[test]
fn as_ref_accepts_all_string_kinds() {
    let owned = String::from("mayday");
    assert_eq!(shout("mayday"), "MAYDAY");
    assert_eq!(shout(&owned), "MAYDAY");
    assert_eq!(shout(owned.clone()), "MAYDAY");
    assert_eq!(shout(Box::<str>::from("mayday")), "MAYDAY");
    assert_eq!(owned, "mayday", "shout(&owned) didn't consume it");
}

#[test]
fn scanners_with_associated_types() {
    let mut countdown = Countdown { from: 3 };
    assert_eq!(scan_all(&mut countdown), vec![3, 2, 1]);
    assert_eq!(countdown.scan(), None);

    let mut sonar = Sonar {
        pings: vec!["alpha".into(), "beta".into()],
    };
    assert_eq!(scan_all(&mut sonar), vec!["PING alpha", "PING beta"]);
    assert_eq!(scan_all(&mut sonar), Vec::<String>::new());
}
