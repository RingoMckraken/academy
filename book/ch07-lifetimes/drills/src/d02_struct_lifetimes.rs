//! # Drill 2: structs and iterators that borrow
//!
//! `cargo test -p ch07-drills --test d02_struct_lifetimes`
//!
//! Every type here *borrows* from a text it doesn't own. The signatures are
//! given, and they're the lesson: before you implement each one, work out
//! which lifetime every `&` in it refers to, and why. Several tests only
//! compile because the signatures say `'a` instead of eliding.

/// Iterates over the whitespace-separated words of a text, **without**
/// allocating. Each word is a slice of the original text.
///
/// `'a` is the text's lifetime. `Item = &'a str` means the words live as
/// long as the *text*, not as long as the `Words` iterator. You can
/// collect them and throw the iterator away.
///
/// Don't use `split_whitespace` inside. Write the scanning yourself: it's
/// the same job a lexer does (Chapter 7's milestone).
pub struct Words<'a> {
    /// What's left to scan.
    rest: &'a str,
}

impl<'a> Words<'a> {
    pub fn new(text: &'a str) -> Words<'a> {
        todo!()
    }
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    /// Note the return type: `&'a str`, not `&str`. Elided, it would be tied
    /// to `&mut self`, and you couldn't hold two words at once.
    fn next(&mut self) -> Option<&'a str> {
        todo!()
    }
}

/// The first of the longest words, using `Words`. `None` for blank text.
pub fn longest_word(text: &str) -> Option<&str> {
    todo!()
}

/// A `key = value` line, both sides trimmed, both borrowed from the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

/// Parse `key = value`. `None` if there's no `=` or the key is empty.
/// `'_` says "this `Setting` borrows from `line`", elided but visible.
pub fn parse_setting(line: &str) -> Option<Setting<'_>> {
    todo!()
}

/// Every valid setting, one per line. Blank lines and lines starting with
/// `#` are skipped. Invalid lines are skipped too.
pub fn parse_settings(text: &str) -> Vec<Setting<'_>> {
    todo!()
}

/// The value for `key`, from the **last** setting with that key.
///
/// Three references come in: the slice, its settings' text (`'a`), and
/// `key`. The answer comes from the text, so the return is `&'a str`. The
/// test drops the Vec and still uses the value. Elided, this signature
/// wouldn't compile at all: there are two input references, so rule 2 can't
/// pick one.
pub fn lookup<'a>(settings: &[Setting<'a>], key: &str) -> Option<&'a str> {
    todo!()
}
