// Everything before `offset`: the line is one more than the number of
// newlines, and the column is the characters since the last one.
pub fn line_col(src: &str, offset: usize) -> (usize, usize) {
    let before = &src[..offset];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let col = before[line_start..].chars().count() + 1;
    (line, col)
}

// `split('\n')` rather than `lines()`: `lines()` also strips a trailing
// '\r', which would make columns disagree with `line_col`.
pub fn line_text(src: &str, line: usize) -> Option<&str> {
    src.split('\n').nth(line.checked_sub(1)?)
}

pub fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    // Row 0: turning "" into the first j chars of b takes j insertions.
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        // `diagonal` is the previous row's value at j - 1.
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let substitute = diagonal + usize::from(ca != cb);
            let delete = row[j + 1] + 1;
            let insert = row[j] + 1;
            diagonal = row[j + 1];
            row[j + 1] = substitute.min(delete).min(insert);
        }
    }
    row[b.len()]
}

// `min_by_key` returns the *first* minimum, which is the tie rule we want.
// `copied` turns `&&'c str` into `&'c str`.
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

pub fn snippet(src: &str, offset: usize, len: usize) -> String {
    let (line, col) = line_col(src, offset);
    let text = line_text(src, line).unwrap_or("");
    let number = line.to_string();
    let gutter = " ".repeat(number.len());
    let padding = " ".repeat(col - 1);
    let carets = "^".repeat(len.max(1));
    format!("{number} | {text}\n{gutter} | {padding}{carets}")
}
