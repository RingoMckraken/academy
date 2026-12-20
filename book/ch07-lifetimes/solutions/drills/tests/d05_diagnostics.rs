// Copy of book/ch07-lifetimes/drills/tests/d05_diagnostics.rs, run against the solution crate.
use ch07_drills_solution::d05_diagnostics::*;

#[test]
fn line_and_column() {
    let src = "system Sol\n  at 0 0\n}";
    assert_eq!(line_col(src, 0), (1, 1));
    assert_eq!(line_col(src, 7), (1, 8)); // "Sol"
    assert_eq!(line_col(src, 10), (1, 11)); // the '\n' itself
    assert_eq!(line_col(src, 11), (2, 1));
    assert_eq!(line_col(src, 13), (2, 3)); // "at"
    assert_eq!(
        line_col(src, src.len()),
        (3, 2),
        "end of file is a valid position"
    );
}

#[test]
fn columns_count_characters_not_bytes() {
    let src = "lane \"Café\" Vgea";
    let offset = src.find("Vgea").unwrap();
    assert_eq!(offset, 13, "é is two bytes");
    assert_eq!(line_col(src, offset), (1, 13));
}

#[test]
fn line_texts() {
    let src = "one\ntwo\n\nfour";
    assert_eq!(line_text(src, 1), Some("one"));
    assert_eq!(line_text(src, 3), Some(""));
    assert_eq!(line_text(src, 4), Some("four"));
    assert_eq!(line_text(src, 5), None);
    assert_eq!(line_text(src, 0), None);
}

#[test]
fn edit_distances() {
    assert_eq!(edit_distance("", ""), 0);
    assert_eq!(edit_distance("abc", ""), 3);
    assert_eq!(edit_distance("", "abc"), 3);
    assert_eq!(edit_distance("kitten", "sitting"), 3);
    assert_eq!(edit_distance("Agricultral", "Agricultural"), 1);
    assert_eq!(edit_distance("Vgea", "Vega"), 2, "a swap is two edits");
    assert_eq!(edit_distance("Café", "Cafe"), 1, "characters, not bytes");
}

#[test]
fn suggestions() {
    let economies = [
        "Agricultural",
        "Mining",
        "Industrial",
        "HighTech",
        "Frontier",
    ];
    assert_eq!(suggest("Agricultral", &economies), Some("Agricultural"));
    assert_eq!(
        suggest("hightech", &economies),
        Some("HighTech"),
        "case is ignored"
    );
    assert_eq!(suggest("Minnig", &economies), Some("Mining"));
    assert_eq!(
        suggest("Banana", &economies),
        None,
        "too far from everything"
    );
    assert_eq!(suggest("x", &[]), None);
    // 2.div_ceil(3) = 1 edit allowed for a two-letter word
    assert_eq!(suggest("Ox", &["Ore", "Or"]), Some("Or"));
    assert_eq!(
        suggest("Oz", &["Oa", "Ob"]),
        Some("Oa"),
        "ties go to the first"
    );
}

#[test]
fn suggestions_outlive_the_misspelling() {
    let candidates = ["Sol", "Vega"];
    let found = {
        let typo = String::from("Vgea");
        suggest(&typo, &candidates)
    }; // `typo` is gone; the suggestion borrows `candidates`
    assert_eq!(found, Some("Vega"));
}

#[test]
fn snippets() {
    let src = "system Kepler {\n    economy Agricultral\n}";
    let offset = src.find("Agricultral").unwrap();
    assert_eq!(
        snippet(src, offset, 11),
        "2 |     economy Agricultral\n  |             ^^^^^^^^^^^"
    );
    assert_eq!(
        snippet("{", 1, 0),
        "1 | {\n  |  ^",
        "end of file, at least one caret"
    );

    let long: String = (1..=12).map(|i| format!("line {i}\n")).collect();
    let offset = long.find("line 10").unwrap();
    assert_eq!(snippet(&long, offset, 4), "10 | line 10\n   | ^^^^");
}
