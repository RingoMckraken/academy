// Copy of book/ch14-extra-mile/drills/tests/d03_clap.rs, run against the solution crate.
use ch14_drills_solution::d03_clap::{
    Freight, Job, Priority, Window, describe, parse, parse_window,
};
use clap::CommandFactory;

fn ok(args: &[&str]) -> Freight {
    parse(args).unwrap_or_else(|e| panic!("{args:?} should parse:\n{e}"))
}

fn err(args: &[&str]) -> String {
    match parse(args) {
        Ok(cli) => panic!("{args:?} should be refused, got {cli:?}"),
        Err(e) => e,
    }
}

#[test]
fn the_declaration_is_consistent() {
    Freight::command().debug_assert();
}

#[test]
fn book_with_defaults() {
    assert_eq!(
        ok(&["book", "Water"]).job,
        Job::Book {
            commodity: "Water".to_string(),
            qty: 1,
            priority: Priority::Normal,
            window: None,
        }
    );
}

#[test]
fn book_with_everything() {
    assert_eq!(
        ok(&[
            "book",
            "Fuel",
            "-q",
            "5",
            "--priority",
            "urgent",
            "--window",
            "3..7"
        ])
        .job,
        Job::Book {
            commodity: "Fuel".to_string(),
            qty: 5,
            priority: Priority::Urgent,
            window: Some(Window { start: 3, end: 7 }),
        }
    );
    // The long form of -q too.
    assert!(matches!(
        ok(&["book", "Fuel", "--qty", "2"]).job,
        Job::Book { qty: 2, .. }
    ));
}

#[test]
fn an_unknown_priority_lists_the_real_ones() {
    let e = err(&["book", "Water", "--priority", "asap"]);
    for name in ["low", "normal", "urgent"] {
        assert!(e.contains(name), "should list {name}:\n{e}");
    }
}

#[test]
fn windows() {
    assert_eq!(parse_window("3..7"), Ok(Window { start: 3, end: 7 }));
    assert_eq!(parse_window(" 0 .. 10 "), Ok(Window { start: 0, end: 10 }));
    for bad in ["3-7", "..7", "a..b", "7..3", "4..4"] {
        assert!(parse_window(bad).is_err(), "{bad:?}");
    }
    let e = parse_window("7..3").unwrap_err();
    assert!(e.contains("7..3"), "say which window: {e}");
}

#[test]
fn a_bad_window_on_the_command_line_shows_our_message() {
    let e = err(&["book", "Water", "--window", "7..3"]);
    assert!(e.contains("--window"), "{e}");
    assert!(e.contains("START must be below END"), "{e}");
}

#[test]
fn list_flags_conflict() {
    assert!(matches!(
        ok(&["list", "--mine"]).job,
        Job::List {
            mine: true,
            all: false
        }
    ));
    assert!(matches!(
        ok(&["list"]).job,
        Job::List {
            mine: false,
            all: false
        }
    ));
    let e = err(&["list", "--mine", "--all"]);
    assert!(e.contains("cannot be used with"), "{e}");
}

#[test]
fn cancel_needs_at_least_one_id() {
    assert_eq!(
        ok(&["cancel", "3", "4", "9"]).job,
        Job::Cancel { ids: vec![3, 4, 9] }
    );
    assert!(err(&["cancel"]).contains("required"));
    assert!(err(&["cancel", "three"]).contains("three"));
}

#[test]
fn verbose_counts_and_works_anywhere() {
    assert_eq!(ok(&["list"]).verbose, 0);
    assert_eq!(ok(&["-v", "list"]).verbose, 1);
    assert_eq!(ok(&["-vv", "list"]).verbose, 2);
    assert_eq!(ok(&["list", "-v", "--verbose"]).verbose, 2);
}

#[test]
fn a_command_is_required() {
    assert!(parse(&[]).is_err());
}

#[test]
fn help_comes_from_the_doc_comments() {
    let help = Freight::command().render_long_help().to_string();
    assert!(help.contains("Book freight between star systems"), "{help}");
    assert!(help.contains("Cancel shipments by id"), "{help}");
}

#[test]
fn describing_commands() {
    let cases: [(&[&str], &str); 7] = [
        (&["book", "Water"], "book 1 Water (normal)"),
        (
            &[
                "book",
                "Fuel",
                "-q",
                "5",
                "--priority",
                "urgent",
                "--window",
                "3..7",
            ],
            "book 5 Fuel (urgent, ticks 3..7)",
        ),
        (&["list"], "list"),
        (&["list", "--all"], "list all"),
        (&["list", "--mine"], "list mine"),
        (&["cancel", "8"], "cancel 1 shipment"),
        (
            &["-vv", "cancel", "1", "2"],
            "cancel 2 shipments [verbose 2]",
        ),
    ];
    for (args, expected) in cases {
        assert_eq!(describe(&ok(args)), expected, "{args:?}");
    }
}
