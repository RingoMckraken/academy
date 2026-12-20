// Copy of book/ch04-errors/drills/tests/d01_by_hand.rs, run against the solution crate.
use std::error::Error;

use ch04_drills_solution::d01_by_hand::*;

#[test]
fn sensor_messages() {
    assert_eq!(
        SensorError::Offline { id: 7 }.to_string(),
        "sensor 7 is offline"
    );
    assert_eq!(
        SensorError::OutOfRange {
            value: -500,
            max: 100
        }
        .to_string(),
        "reading -500 is out of range (max 100)"
    );
    // No underlying cause, so the default source() (None) is right.
    assert!(SensorError::Offline { id: 1 }.source().is_none());
}

#[test]
fn reading_error_message_and_source() {
    let err = parse_readings("12\nabc").unwrap_err();
    assert_eq!(err.line, 2);
    assert_eq!(err.to_string(), "bad reading on line 2");
    let source = err.source().expect("ReadingError should expose its cause");
    assert_eq!(source.to_string(), "invalid digit found in string");
    assert!(
        !err.to_string().contains("invalid digit"),
        "Display must not repeat the cause: that's what source() is for"
    );
}

#[test]
fn readings_parse() {
    assert_eq!(parse_readings("1\n\n  -2 \n3"), Ok(vec![1, -2, 3]));
    assert_eq!(parse_readings(""), Ok(vec![]));
    assert_eq!(parse_readings("1\n2\n\nx").unwrap_err().line, 4);
}

#[test]
fn checking() {
    assert_eq!(check_reading(100, 100), Ok(100));
    assert_eq!(check_reading(-100, 100), Ok(-100));
    assert_eq!(
        check_reading(101, 100),
        Err(SensorError::OutOfRange {
            value: 101,
            max: 100
        })
    );
    assert!(check_reading(-101, 100).is_err());
}

#[test]
fn usable_as_dyn_error() {
    // Anything implementing Error can be boxed into the "any error" type.
    let errors: Vec<Box<dyn Error>> = vec![
        Box::new(SensorError::Offline { id: 1 }),
        Box::new(parse_readings("x").unwrap_err()),
    ];
    let messages: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
    assert_eq!(messages, ["sensor 1 is offline", "bad reading on line 1"]);
}
