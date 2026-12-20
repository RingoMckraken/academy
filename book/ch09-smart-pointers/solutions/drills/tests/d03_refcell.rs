// Copy of book/ch09-smart-pointers/drills/tests/d03_refcell.rs, run against the solution crate.
use std::cell::RefCell;

use ch09_drills_solution::d03_refcell::*;

#[test]
fn prices_are_computed_once() {
    let pricer = Pricer::new();
    let shared: &Pricer = &pricer; // only a shared reference
    assert_eq!(shared.price(99), 100);
    assert_eq!(shared.price(99), 100);
    assert_eq!(shared.price(0), 10_000);
    assert_eq!(shared.computed(), 2, "the second 99 came from the cache");
}

#[test]
fn clearing_recomputes() {
    let pricer = Pricer::new();
    pricer.price(4);
    pricer.clear();
    pricer.price(4);
    assert_eq!(pricer.computed(), 2);
}

#[test]
fn try_borrow_mut_reports_instead_of_panicking() {
    let cell = RefCell::new(String::from("Sol"));
    assert_eq!(try_replace(&cell, "Vega").as_deref(), Some("Sol"));
    assert_eq!(*cell.borrow(), "Vega");

    let reader = cell.borrow(); // a live shared borrow
    assert_eq!(try_replace(&cell, "Wolf"), None, "can't write while read");
    drop(reader);
    assert_eq!(try_replace(&cell, "Wolf").as_deref(), Some("Vega"));
}

#[test]
#[should_panic(expected = "already borrowed")]
fn breaking_the_rules_at_runtime_panics() {
    // This compiles: RefCell moves the check from compile time to run time.
    let cell = RefCell::new(5);
    let _reading = cell.borrow();
    let _writing = cell.borrow_mut(); // panics here
}
