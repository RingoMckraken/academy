//! # Drill 2: `String`, `&str` and UTF-8 (reference solution)
//!
//! These are written with loops on purpose, so each step is visible. Where
//! the iterator version is the idiom you'll see in the wild, it's noted.
//! Chapter 6 covers iterators properly.

pub fn initials(name: &str) -> String {
    let mut out = String::new();
    for word in name.split_whitespace() {
        if let Some(first) = word.chars().next() {
            // to_uppercase() yields 1+ chars, and String implements Extend<char>.
            out.extend(first.to_uppercase());
        }
    }
    out
    // Iterator idiom:
    // name.split_whitespace()
    //     .filter_map(|w| w.chars().next())
    //     .flat_map(char::to_uppercase)
    //     .collect()
}

// `split_whitespace` yields slices of `s`. `next()` takes the first one.
// `unwrap_or("")` works because a `&'static str` literal can stand in for any
// shorter-lived `&str`.
pub fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

// char_indices yields (byte_offset, char). The byte offset of the
// (max_chars)-th char is exactly where to cut, and it's guaranteed to be a
// char boundary, so the slice can't panic.
pub fn truncate_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => &s[..byte_idx],
        None => s, // fewer than max_chars + 1 chars: keep it all
    }
}

pub fn normalize_name(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for word in raw.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            for c in chars {
                out.extend(c.to_lowercase());
            }
        }
    }
    out
}

// `{n:04}`: width 4, zero-filled. Widths are minimums and never truncate.
pub fn tag(prefix: &str, n: u32) -> String {
    format!("{}-{n:04}", prefix.to_uppercase())
}

pub fn split_route(route: &str) -> Vec<&str> {
    let mut stops = Vec::new();
    for part in route.split("->") {
        let stop = part.trim(); // trim returns a sub-slice, so no allocation
        if !stop.is_empty() {
            stops.push(stop);
        }
    }
    stops
    // Iterator idiom:
    // route.split("->").map(str::trim).filter(|s| !s.is_empty()).collect()
}
