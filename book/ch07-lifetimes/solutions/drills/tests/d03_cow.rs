// Copy of book/ch07-lifetimes/drills/tests/d03_cow.rs, run against the solution crate.
use std::borrow::Cow;

use ch07_drills_solution::d03_cow::*;

// Clippy suggests taking `&str` instead, but then we couldn't see which
// variant it is, which is the whole point here.
#[allow(clippy::ptr_arg)]
fn is_borrowed(c: &Cow<'_, str>) -> bool {
    matches!(c, Cow::Borrowed(_))
}

#[test]
fn normalize_borrows_when_it_can() {
    let n = normalize("  Sol ");
    assert_eq!(n, "Sol");
    assert!(is_borrowed(&n), "trimming is just a narrower slice");
    assert!(is_borrowed(&normalize("Barnard's Star")));
}

#[test]
fn normalize_owns_when_it_must() {
    let n = normalize(" Barnard's   Star ");
    assert_eq!(n, "Barnard's Star");
    assert!(!is_borrowed(&n));
    assert_eq!(normalize("New\tVega"), "New Vega");
    assert!(!is_borrowed(&normalize("New\tVega")), "a tab isn't a space");
}

#[test]
fn unescape_without_escapes_is_free() {
    let body = "Barnard's Star";
    let out = unescape(body).unwrap();
    assert!(is_borrowed(&out));
    assert_eq!(
        out.as_ptr(),
        body.as_ptr(),
        "a slice of the input, not a copy"
    );
}

#[test]
fn unescape_resolves_escapes() {
    let out = unescape(r#"the \"Rim\" \\ edge\nline 2"#).unwrap();
    assert!(!is_borrowed(&out));
    assert_eq!(out, "the \"Rim\" \\ edge\nline 2");
}

#[test]
fn unescape_errors() {
    assert_eq!(unescape(r"bad \t"), Err(UnescapeError::UnknownEscape('t')));
    assert_eq!(
        unescape("ends with \\"),
        Err(UnescapeError::TrailingBackslash)
    );
}

#[test]
fn labels_own_lazily() {
    let src = String::from("Sol");
    let mut label = Label::borrowed(&src);
    assert!(is_borrowed(&label.text));
    label.push_suffix(" (home)");
    assert!(!is_borrowed(&label.text), "writing forces a copy");
    assert_eq!(label.text, "Sol (home)");
}

#[test]
fn into_owned_detaches_from_the_source() {
    let kept: Label<'static> = {
        let src = String::from("Vega");
        Label::borrowed(&src).into_owned()
    }; // `src` is gone; `kept` doesn't care
    assert_eq!(kept.text, "Vega");
}
