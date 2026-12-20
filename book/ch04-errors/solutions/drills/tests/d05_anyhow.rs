// Copy of book/ch04-errors/drills/tests/d05_anyhow.rs, run against the solution crate.
use std::collections::HashMap;
use std::num::ParseIntError;

use ch04_drills_solution::d05_anyhow::*;

const GOOD: &str = "\
name: Ada
credits: 1500

ship:  Kestrel
";

#[test]
fn parses() {
    assert_eq!(
        parse_profile(GOOD).unwrap(),
        Profile {
            name: "Ada".into(),
            credits: 1500,
            ship: "Kestrel".into()
        }
    );
}

/// The whole chain, one line: what a user sees.
fn report(text: &str) -> String {
    format!("{:#}", parse_profile(text).unwrap_err())
}

#[test]
fn messages() {
    assert_eq!(report("name: Ada\noops"), "line 2 has no ':'");
    assert_eq!(report("credits: 5\nship: x"), "missing 'name'");
    assert_eq!(report("name: Ada\nship: x"), "missing 'credits'");
    assert_eq!(report("name: Ada\ncredits: 5"), "missing 'ship'");
    assert_eq!(
        report("name:\ncredits: 5\nship: x"),
        "name must not be empty"
    );
}

#[test]
fn context_wraps_the_parse_error() {
    let err = parse_profile("name: Ada\ncredits: lots\nship: x").unwrap_err();
    assert_eq!(
        format!("{err:#}"),
        "credits must be a whole number, got 'lots': invalid digit found in string"
    );
    assert_eq!(
        err.to_string(),
        "credits must be a whole number, got 'lots'",
        "plain Display shows only the outermost message"
    );
    assert!(
        err.downcast_ref::<ParseIntError>().is_some(),
        "the original ParseIntError is still inside"
    );
}

#[test]
fn loading() {
    let files = HashMap::from([
        ("ada.profile", GOOD),
        ("bad.profile", "name: Bo\ncredits: -1\nship: x"),
    ]);
    assert_eq!(load_profile(&files, "ada.profile").unwrap().name, "Ada");
    assert_eq!(
        format!("{:#}", load_profile(&files, "nope").unwrap_err()),
        "no such file: nope"
    );

    let err = load_profile(&files, "bad.profile").unwrap_err();
    assert_eq!(
        format!("{err:#}"),
        "could not load profile from bad.profile: \
         credits must be a whole number, got '-1': invalid digit found in string"
    );
    // `chain()` walks the layers, like drill 2's `chain`.
    assert_eq!(err.chain().count(), 3);
}
