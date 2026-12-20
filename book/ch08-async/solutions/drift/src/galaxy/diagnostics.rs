//! Positions, suggestions and snippets for error messages. The same
//! functions as Chapter 7's drill 5.

/// 1-based `(line, column)` of a byte offset. Columns count characters.
pub fn line_col(src: &str, offset: usize) -> (usize, usize) {
    let before = &src[..offset];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let col = before[line_start..].chars().count() + 1;
    (line, col)
}

fn line_text(src: &str, line: usize) -> Option<&str> {
    src.split('\n').nth(line.checked_sub(1)?)
}

/// Levenshtein distance, in characters.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let substitute = diagonal + usize::from(ca != cb);
            diagonal = row[j + 1];
            row[j + 1] = substitute.min(row[j + 1] + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// The closest candidate, ignoring case, within a third of `word`'s length.
pub fn suggest<'c>(word: &str, candidates: &[&'c str]) -> Option<&'c str> {
    let lower = word.to_lowercase();
    let limit = lower.chars().count().div_ceil(3); // a third, rounded up
    candidates
        .iter()
        .copied()
        .map(|c| (c, edit_distance(&lower, &c.to_lowercase())))
        .min_by_key(|&(_, distance)| distance)
        .filter(|&(_, distance)| distance <= limit)
        .map(|(c, _)| c)
}

/// The offending line with carets under `len` characters from `offset`.
pub fn snippet(src: &str, offset: usize, len: usize) -> String {
    let (line, col) = line_col(src, offset);
    let text = line_text(src, line).unwrap_or("");
    let number = line.to_string();
    let gutter = " ".repeat(number.len());
    let padding = " ".repeat(col - 1);
    let carets = "^".repeat(len.max(1));
    format!("{number} | {text}\n{gutter} | {padding}{carets}")
}
