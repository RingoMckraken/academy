pub struct Words<'a> {
    rest: &'a str,
}

impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Words<'a> {
        Words { rest: text }
    }
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    // Slicing `self.rest` (a `&'a str`, which is Copy) gives `&'a str`s.
    // They borrow the original text, not `self`, so returning them is fine
    // even though we only have `&mut self`.
    fn next(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            self.rest = trimmed;
            return None;
        }
        // `find` returns a *byte* index, which is what slicing needs.
        // Whitespace chars can be several bytes, but `split_at` at a char
        // boundary is always valid, and `find` only returns boundaries.
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

// `max_by_key` returns the *last* maximum, so compare lengths by hand to
// keep the first.
pub fn longest_word(text: &str) -> Option<&str> {
    Words::new(text).fold(None, |best: Option<&str>, word| match best {
        Some(b) if b.len() >= word.len() => Some(b),
        _ => Some(word),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

pub fn parse_setting(line: &str) -> Option<Setting<'_>> {
    let (key, value) = line.split_once('=')?;
    let key = key.trim();
    if key.is_empty() {
        return None;
    }
    Some(Setting {
        key,
        value: value.trim(),
    })
}

pub fn parse_settings(text: &str) -> Vec<Setting<'_>> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(parse_setting)
        .collect()
}

// `rev().find` gives the last match. `s.value` is `&'a str` and Copy, so
// `map` copies it out of the borrowed slice.
pub fn lookup<'a>(settings: &[Setting<'a>], key: &str) -> Option<&'a str> {
    settings
        .iter()
        .rev()
        .find(|s| s.key == key)
        .map(|s| s.value)
}
