//! # Drill 2: `String`, `&str` and UTF-8
//!
//! The signatures are fixed this time. Each one tells you something:
//! - `-> String`: you have to build new text (allocate).
//! - `-> &str`: the answer is a slice of the input, so don't allocate.
//! - `-> Vec<&str>`: several slices of the input.
//!
//! The tests include non-ASCII names. Rust strings are UTF-8, and
//! `s.len()` is a byte count. Byte-indexing in the middle of a character
//! panics. Read README section 5 first.
//!
//! Useful std methods: `split_whitespace`, `chars`, `char_indices`, `trim`,
//! `split`, `to_uppercase`, `to_lowercase`, `push`, `push_str`, `extend`,
//! `String::with_capacity`, `format!`.
//!
//! Run: `cargo test -p ch02-drills --test d02_strings`

/// Uppercase initials of each word: `"Kepler Freight Lines"` -> `"KFL"`.
/// Extra whitespace is ignored. Watch out: one lowercase `char` can
/// uppercase to *several* chars (`'ß'` -> `"SS"`), so `to_uppercase()`
/// returns an iterator, not a char.
pub fn initials(name: &str) -> String {
    todo!()
}

/// The first whitespace-separated word, or `""` if there are none.
/// Must not allocate: return a slice of `s`.
pub fn first_word(s: &str) -> &str {
    todo!()
}

/// At most `max_chars` *characters* (not bytes) from the start of `s`, as a
/// slice of `s`. `truncate_chars("Ærøskøbing", 3) == "Ærø"`, which is 5 bytes.
pub fn truncate_chars(s: &str, max_chars: usize) -> &str {
    todo!()
}

/// Tidy a user-typed station name: trim, collapse runs of whitespace to
/// single spaces, and title-case every word (first char upper, rest lower).
/// `"  new   TERRA  "` -> `"New Terra"`.
pub fn normalize_name(raw: &str) -> String {
    todo!()
}

/// Uppercase `prefix`, a dash, and `n` zero-padded to at least 4 digits.
/// `tag("ship", 42) == "SHIP-0042"`. Look up format width/fill in `std::fmt`.
pub fn tag(prefix: &str, n: u32) -> String {
    todo!()
}

/// Split a route like `"Sol -> Vega -> Lyra"` into its stops, trimmed, with
/// empty segments skipped. The returned `&str`s point into `route`.
pub fn split_route(route: &str) -> Vec<&str> {
    todo!()
}
