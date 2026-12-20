// Copy of book/ch12-testing/drills/tests/d01_doc_tests.rs, run against the solution crate.
//! Drill 1's real tests are the doc examples in `src/d01_doc_tests.rs`:
//!
//! ```sh
//! cargo test -p ch12-drills --doc d01
//! ```
//!
//! The integration tests below check things doc examples are awkward for,
//! and that the examples the drill asks for exist.

use ch12_drills_solution::d01_doc_tests::Percent;

/// The drill's source, to check its documentation.
const SOURCE: &str = include_str!("../src/d01_doc_tests.rs");

/// The `///` lines right above `fn {name}`, and any attributes between.
fn docs_of(name: &str) -> String {
    let at = SOURCE
        .find(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("no fn {name}"));
    let mut docs: Vec<&str> = SOURCE[..at]
        .lines()
        .rev()
        .skip(1) // the start of the signature line itself
        .map(str::trim)
        .take_while(|line| line.starts_with("///") || line.starts_with("#["))
        .collect();
    docs.reverse();
    docs.join("\n")
}

#[test]
fn every_public_function_has_a_runnable_example() {
    for name in ["new", "from_ratio", "of", "complement", "from_str"] {
        let docs = docs_of(name);
        assert!(
            docs.contains("/// ```\n") || docs.ends_with("/// ```"),
            "fn {name} has no runnable doc example:\n{docs}"
        );
    }
}

#[test]
fn the_panic_is_documented_by_an_example() {
    assert!(
        docs_of("from_ratio").contains("```should_panic"),
        "from_ratio needs a should_panic example"
    );
}

#[test]
fn every_valid_percentage_round_trips_through_text() {
    for value in 0..=100 {
        let p = Percent::new(value).unwrap();
        assert_eq!(p.to_string().parse(), Ok(p));
    }
}

#[test]
fn complement_twice_is_the_identity() {
    for value in 0..=100 {
        let p = Percent::new(value).unwrap();
        assert_eq!(p.complement().complement(), p);
        assert_eq!(p.of(100) + p.complement().of(100), 100);
    }
}

#[test]
fn from_ratio_handles_huge_numbers() {
    assert_eq!(Percent::from_ratio(u64::MAX, u64::MAX).value(), 100);
    assert_eq!(Percent::from_ratio(u64::MAX / 2, u64::MAX).value(), 49);
}
