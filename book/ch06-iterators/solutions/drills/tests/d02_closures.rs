// Copy of book/ch06-iterators/drills/tests/d02_closures.rs, run against the solution crate.
use ch06_drills_solution::d02_closures::*;

#[test]
fn fn_mut_closures_can_update_captures() {
    let mut log = Vec::new();
    repeat(3, || log.push("ping"));
    assert_eq!(log, ["ping", "ping", "ping"]);
    repeat(0, || panic!("never called"));
}

#[test]
fn fn_once_accepts_a_consuming_closure() {
    let name = String::from("Kestrel");
    // This closure moves `name` out when called, so it's only FnOnce.
    let result = run_once(move || name);
    assert_eq!(result, "Kestrel");
}

#[test]
fn returned_closures() {
    let add5 = adder(5);
    assert_eq!(add5(1), 6);
    assert_eq!(add5(10), 15);

    let mut next = counter();
    assert_eq!((next(), next(), next()), (1, 2, 3));
    let mut other = counter();
    assert_eq!(other(), 1, "each counter has its own state");
}

#[test]
fn composition() {
    let double_then_inc = compose(|x| x * 2, |x| x + 1);
    assert_eq!(double_then_inc(5), 11);
    let inc_then_double = compose(adder(1), |x| x * 2);
    assert_eq!(inc_then_double(5), 12);
}

#[test]
fn pipelines() {
    let stages = parse_pipeline(&["add 3", "mul 2", "cap 10"]).unwrap();
    assert_eq!(run_pipeline(&stages, 4), 10);
    assert_eq!(run_pipeline(&stages, 0), 6);
    assert_eq!(run_pipeline(&[], 7), 7);
    assert!(parse_pipeline(&["add 3", "div 2"]).is_none());
    assert!(parse_pipeline(&["add x"]).is_none());
    assert!(parse_pipeline(&["add"]).is_none());
}

#[test]
fn sorting_with_a_key_closure() {
    let mut names = ["Wren", "Kestrel", "Ibis", "Albatross", "Auk"];
    sort_names(&mut names);
    assert_eq!(names, ["Auk", "Ibis", "Wren", "Kestrel", "Albatross"]);
}

#[test]
fn predicates() {
    assert_eq!(count_above(&[1, 5, 10, -3], 2), 2);
    assert_eq!(count_where(&[1, 2, 3, 4], |r| r % 2 == 0), 2);
}
