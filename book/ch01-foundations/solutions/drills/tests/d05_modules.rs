// Copy of book/ch01-foundations/drills/tests/d05_modules.rs, run against the solution crate.
use ch01_drills_solution::d05_modules::Registry;

#[test]
fn starts_empty() {
    let r = Registry::new();
    assert_eq!(r.len(), 0);
    assert_eq!(r.get(0), None);
}

#[test]
fn registers_generated_names() {
    let mut r = Registry::new();
    let a = r.register(0);
    let b = r.register(5);
    assert_eq!((a, b), (0, 1));
    assert_eq!(r.get(a), Some("Nova Prime"));
    assert_eq!(r.get(b), Some("Vega Station"));
    assert_eq!(r.len(), 2);
    assert_eq!(r.get(2), None);
}

#[test]
fn duplicate_names_are_numbered() {
    let mut r = Registry::new();
    let ids: Vec<usize> = [0, 12, 24]
        .into_iter()
        .map(|seed| r.register(seed))
        .collect();
    let names: Vec<&str> = ids.iter().map(|&i| r.get(i).unwrap()).collect();
    assert_eq!(names, vec!["Nova Prime", "Nova Prime #2", "Nova Prime #3"]);
}
