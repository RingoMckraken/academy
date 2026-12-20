// Copy of book/ch07-lifetimes/drills/tests/d04_static.rs, run against the solution crate.
use ch07_drills_solution::d04_static::*;

#[test]
fn owned_values_are_static() {
    let name = String::from("Vega"); // dropped at the end of this test
    let b = boxed(name);
    assert_eq!(format!("{b:?}"), "\"Vega\"");
    assert_eq!(format!("{:?}", boxed(vec![1, 2])), "[1, 2]");
    // Uncomment to see the bound reject a short-lived borrow (E0597):
    // let local = String::from("Sol");
    // let _ = boxed(&local[..]);
}

#[test]
fn registry_stores_static_closures() {
    let mut registry = Registry::new();
    let greeting = String::from("Welcome to");
    // `move`: the closure owns `greeting`, so it's 'static.
    registry.register("greet", move |input| format!("{greeting} {input}"));
    registry.register("shout", |input| input.to_uppercase());
    registry.register("greet", |input| format!("Hello, {input}"));

    assert_eq!(registry.call("shout", "sol"), Some("SOL".to_string()));
    assert_eq!(
        registry.call("greet", "Vega"),
        Some("Hello, Vega".to_string()),
        "the latest registration wins"
    );
    assert_eq!(registry.call("missing", "x"), None);
    assert_eq!(registry.names(), ["greet", "shout", "greet"]);
}

#[test]
fn background_threads_own_their_data() {
    let handle = count_in_background(String::from("Barnard's Star"));
    assert_eq!(handle.join().unwrap(), 14);
    assert_eq!(count_in_background(String::from("Café")).join().unwrap(), 4);
}

#[test]
fn scoped_threads_borrow() {
    let words = vec![
        String::from("Sol"),
        String::from("Barnard"),
        String::from("Kepler"),
    ];
    assert_eq!(parallel_lengths(&words), [3, 7, 6]);
    assert_eq!(words.len(), 3, "still ours afterwards");
    assert!(parallel_lengths(&[]).is_empty());
}

#[test]
fn leaked_strings_are_static() {
    let name: &'static str = leak_name(format!("System-{}", 7));
    let mut registry = Registry::new();
    registry.register(name, |_| "ok".to_string()); // needs &'static str
    assert_eq!(registry.call("System-7", ""), Some("ok".to_string()));
}
