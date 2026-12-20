//! # Drill 5: error-reporting helpers for a parser
//!
//! `cargo test -p ch07-drills --test d05_diagnostics`
//!
//! The building blocks of friendly parse errors, which the milestone
//! needs: turning a byte offset into a line and column, suggesting the
//! word the user probably meant, and drawing a caret under the mistake.
//!
//! Byte offsets vs characters matter here. Rust strings are UTF-8, so
//! `"Café"` is 4 characters but 5 bytes. Slicing uses byte offsets. Humans
//! count characters.

/// 1-based `(line, column)` of a **byte** offset. The column counts
/// characters, not bytes. An offset at the end of the text is valid (it's
/// where "unexpected end of file" points).
///
/// Lines are separated by `\n`. Assume `offset <= src.len()` and that it's
/// on a char boundary.
pub fn line_col(src: &str, offset: usize) -> (usize, usize) {
    todo!()
}

/// The text of 1-based line `line`, without its `\n`. `None` past the end.
pub fn line_text(src: &str, line: usize) -> Option<&str> {
    todo!()
}

/// Levenshtein distance: the fewest single-character insertions, deletions
/// and substitutions that turn `a` into `b`. Count characters, not bytes.
///
/// The classic dynamic-programming version keeps one row of the table:
/// `row[j]` is the distance between the first `i` chars of `a` and the
/// first `j` of `b`.
pub fn edit_distance(a: &str, b: &str) -> usize {
    todo!()
}

/// The candidate closest to `word`, ignoring case, if it's close enough:
/// a distance of at most a third of `word`'s length in characters, rounded
/// up (`len.div_ceil(3)`). Ties go to the earliest candidate. An exact match
/// (ignoring case) is distance 0.
///
/// Look at the lifetimes: the result comes from `candidates`, never from
/// `word`, so only the candidates' lifetime `'c` appears in the output.
pub fn suggest<'c>(word: &str, candidates: &[&'c str]) -> Option<&'c str> {
    todo!()
}

/// Two lines pointing at a span of `len` characters starting at byte
/// `offset`, like rustc does:
///
/// ```text
/// 3 | economy Agricultral
///   |         ^^^^^^^^^^^
/// ```
///
/// The gutter is as wide as the line number. Always at least one `^`, and
/// no newline at the end.
pub fn snippet(src: &str, offset: usize, len: usize) -> String {
    todo!()
}
