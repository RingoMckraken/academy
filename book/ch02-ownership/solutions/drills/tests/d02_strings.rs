// Copy of book/ch02-ownership/drills/tests/d02_strings.rs, run against the solution crate.
use ch02_drills_solution::d02_strings::*;

#[test]
fn initials_basic() {
    assert_eq!(initials("Kepler Freight Lines"), "KFL");
    assert_eq!(initials("  the   long haul "), "TLH");
    assert_eq!(initials(""), "");
}

#[test]
fn initials_unicode() {
    assert_eq!(initials("élan vital"), "ÉV");
    // One char, two uppercase chars. This is why to_uppercase is an iterator.
    assert_eq!(initials("ßeta"), "SS");
}

#[test]
fn first_word_slices() {
    assert_eq!(first_word("Vega Station"), "Vega");
    assert_eq!(first_word("   Lyra"), "Lyra");
    assert_eq!(first_word("   "), "");
    assert_eq!(first_word(""), "");

    // Proof it's a slice of the input, not a copy: same address in memory.
    let s = String::from("Orion Reach");
    let w = first_word(&s);
    assert!(std::ptr::eq(w.as_ptr(), s.as_ptr()));
}

#[test]
fn truncate_counts_chars_not_bytes() {
    assert_eq!(truncate_chars("Ærøskøbing", 3), "Ærø");
    assert_eq!("Ærø".len(), 5, "3 chars, 5 bytes");
    assert_eq!(truncate_chars("abc", 10), "abc");
    assert_eq!(truncate_chars("abc", 3), "abc");
    assert_eq!(truncate_chars("abc", 0), "");
    assert_eq!(truncate_chars("", 5), "");
    assert_eq!(truncate_chars("🚀🚀🚀", 2), "🚀🚀");
}

#[test]
fn normalize_names() {
    assert_eq!(normalize_name("  new   TERRA  "), "New Terra");
    assert_eq!(normalize_name("vega"), "Vega");
    assert_eq!(normalize_name("ÆRØ station"), "Ærø Station");
    assert_eq!(normalize_name("   "), "");
}

#[test]
fn tags() {
    assert_eq!(tag("ship", 42), "SHIP-0042");
    assert_eq!(tag("Sys", 7), "SYS-0007");
    assert_eq!(
        tag("x", 123_456),
        "X-123456",
        "width is a minimum, not a max"
    );
}

#[test]
fn routes() {
    assert_eq!(
        split_route("Sol -> Vega -> Lyra"),
        vec!["Sol", "Vega", "Lyra"]
    );
    assert_eq!(
        split_route("  Sol->Vega ->  -> Lyra  "),
        vec!["Sol", "Vega", "Lyra"]
    );
    assert_eq!(split_route("Sol"), vec!["Sol"]);
    assert!(split_route("").is_empty());
    assert!(split_route(" -> ").is_empty());
}
