// Copy of book/ch07-lifetimes/drills/tests/d02_struct_lifetimes.rs, run against the solution crate.
use ch07_drills_solution::d02_struct_lifetimes::*;

#[test]
fn words_splits_on_any_whitespace() {
    let words: Vec<&str> = Words::new("  system   Sol\n\tat 0 0  ").collect();
    assert_eq!(words, ["system", "Sol", "at", "0", "0"]);
    assert_eq!(Words::new("").count(), 0);
    assert_eq!(Words::new(" \n\t ").count(), 0);
    assert_eq!(
        Words::new("Café au\u{2003}lait").collect::<Vec<_>>(),
        ["Café", "au", "lait"]
    );
}

#[test]
fn words_are_slices_of_the_text() {
    let text = String::from("Sol Vega");
    let first = Words::new(&text).next().unwrap();
    // Same address as the start of `text`: no copy was made.
    assert_eq!(first.as_ptr(), text.as_ptr());
}

#[test]
fn words_outlive_the_iterator() {
    let text = String::from("Sol Vega Barnard");
    let (a, b) = {
        let mut words = Words::new(&text);
        let a = words.next().unwrap();
        let b = words.next().unwrap(); // `a` is still in use: only possible with Item = &'a str
        (a, b)
    }; // the iterator is gone
    assert_eq!((a, b), ("Sol", "Vega"));
}

#[test]
fn longest() {
    assert_eq!(longest_word("Sol Barnard Kepler Proxima"), Some("Barnard"));
    assert_eq!(longest_word("   "), None);
}

#[test]
fn settings() {
    assert_eq!(
        parse_setting(" name = Drift "),
        Some(Setting {
            key: "name",
            value: "Drift"
        })
    );
    assert_eq!(
        parse_setting("speed="),
        Some(Setting {
            key: "speed",
            value: ""
        })
    );
    assert_eq!(parse_setting("no equals"), None);
    assert_eq!(parse_setting(" = 3"), None);

    let text = "# config\nname = Drift\n\nbogus\nseed = 42\nname = Drift II\n";
    let all = parse_settings(text);
    assert_eq!(all.len(), 3);
    assert_eq!(lookup(&all, "seed"), Some("42"));
    assert_eq!(lookup(&all, "name"), Some("Drift II"), "the last one wins");
    assert_eq!(lookup(&all, "missing"), None);
}

#[test]
fn looked_up_values_outlive_the_vec_and_the_key() {
    let text = String::from("seed = 42");
    let value = {
        let settings = parse_settings(&text);
        let key = String::from("seed");
        lookup(&settings, &key)
    }; // `settings` and `key` are dropped; `value` borrows `text`
    assert_eq!(value, Some("42"));
}
