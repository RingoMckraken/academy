// Copy of book/ch04-errors/drills/tests/d03_from.rs, run against the solution crate.
use std::error::Error;

use ch04_drills_solution::d03_from::*;

#[test]
fn from_impls() {
    let int_err = "x".parse::<u32>().unwrap_err();
    assert_eq!(
        ConfigError::from(int_err.clone()),
        ConfigError::Int(int_err)
    );
    let float_err = "x".parse::<f64>().unwrap_err();
    assert_eq!(
        ConfigError::from(float_err.clone()),
        ConfigError::Float(float_err)
    );
}

#[test]
fn parses_a_full_config() {
    let text = "\
# engine
name = Ion Drive
fuel=500
burn_rate = 2.5
color = blue
";
    assert_eq!(
        parse_config(text),
        Ok(EngineConfig {
            name: "Ion Drive".into(),
            fuel: 500,
            burn_rate: 2.5
        })
    );
}

#[test]
fn last_value_wins() {
    let config = parse_config("name=a\nfuel=1\nburn_rate=1\nfuel=2").unwrap();
    assert_eq!(config.fuel, 2);
}

#[test]
fn missing_keys_in_order() {
    assert_eq!(parse_config(""), Err(ConfigError::MissingKey("name")));
    assert_eq!(parse_config("name=x"), Err(ConfigError::MissingKey("fuel")));
    assert_eq!(
        parse_config("name=x\nfuel=1"),
        Err(ConfigError::MissingKey("burn_rate"))
    );
}

#[test]
fn bad_values_convert_through_from() {
    let err = parse_config("name=x\nfuel=lots\nburn_rate=1").unwrap_err();
    assert!(matches!(err, ConfigError::Int(_)));
    assert!(err.source().is_some(), "the ParseIntError is the source");

    let err = parse_config("name=x\nfuel=1\nburn_rate=fast").unwrap_err();
    assert!(matches!(err, ConfigError::Float(_)));
}

#[test]
fn bad_line() {
    assert_eq!(
        parse_config("name=x\n  just words  \n"),
        Err(ConfigError::BadLine("just words".into()))
    );
}

#[test]
fn endurance_happy_path() {
    assert_eq!(
        endurance("name=a\nfuel=10\nburn_rate=3").unwrap(),
        3,
        "10 / 3 rounds down"
    );
}

#[test]
fn endurance_errors_are_boxed() {
    let err = endurance("name=a\nfuel=10\nburn_rate=0").unwrap_err();
    assert_eq!(err.to_string(), "burn_rate must be positive");

    let err = endurance("name=a").unwrap_err();
    // A Box<dyn Error> remembers the concrete type: downcast to get it back.
    assert_eq!(
        err.downcast_ref::<ConfigError>(),
        Some(&ConfigError::MissingKey("fuel"))
    );
}
