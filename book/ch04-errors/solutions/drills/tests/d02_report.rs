// Copy of book/ch04-errors/drills/tests/d02_report.rs, run against the solution crate.
use std::error::Error;
use std::fmt;

use ch04_drills_solution::d02_report::*;

// A hand-built three-level chain: SaveError -> LineError -> ParseIntError.

#[derive(Debug)]
struct LineError {
    line: usize,
    cause: std::num::ParseIntError,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad reading on line {}", self.line)
    }
}

impl Error for LineError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

#[derive(Debug)]
struct SaveError(LineError);

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "could not load save")
    }
}

impl Error for SaveError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

fn three_levels() -> SaveError {
    SaveError(LineError {
        line: 2,
        cause: "x".parse::<u32>().unwrap_err(),
    })
}

#[test]
fn chain_lists_every_level() {
    let err = three_levels();
    let messages: Vec<String> = chain(&err).iter().map(|e| e.to_string()).collect();
    assert_eq!(
        messages,
        [
            "could not load save",
            "bad reading on line 2",
            "invalid digit found in string"
        ]
    );
}

#[test]
fn report_joins_the_chain() {
    assert_eq!(
        report(&three_levels()),
        "could not load save: bad reading on line 2: invalid digit found in string"
    );
}

#[test]
fn single_error() {
    let err = "x".parse::<u32>().unwrap_err();
    assert_eq!(chain(&err).len(), 1);
    assert_eq!(report(&err), "invalid digit found in string");
    assert_eq!(
        root_cause(&err).to_string(),
        "invalid digit found in string"
    );
}

#[test]
fn root_is_the_innermost() {
    let err = three_levels();
    let root = root_cause(&err);
    assert_eq!(root.to_string(), "invalid digit found in string");
    // A `&dyn Error` can be checked for its concrete type at runtime.
    assert!(root.downcast_ref::<std::num::ParseIntError>().is_some());
}
