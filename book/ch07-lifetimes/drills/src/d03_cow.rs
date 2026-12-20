//! # Drill 3: `Cow`, borrowing when you can and owning when you must
//!
//! `cargo test -p ch07-drills --test d03_cow`
//!
//! `Cow<'a, str>` ("clone on write") is either `Borrowed(&'a str)` or
//! `Owned(String)`. A function that *usually* returns its input unchanged,
//! but *sometimes* has to build a new string, returns `Cow` and allocates
//! only in the second case. Lexers use this for string literals: most have
//! no escapes and can be a slice of the source.
//!
//! The tests check *which* variant you return, not just the text, so an
//! answer that always allocates fails.

use std::borrow::Cow;

/// Trim, and collapse each run of internal whitespace to one space.
/// Borrowed when the input is already normal.
///
/// `"  Sol "` → `Borrowed("Sol")` (trimming is just a narrower slice),
/// `"Barnard's   Star"` → `Owned("Barnard's Star")`.
pub fn normalize(name: &str) -> Cow<'_, str> {
    todo!()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnescapeError {
    /// The text ends with a lone `\`.
    TrailingBackslash,
    /// `\` followed by something other than `"`, `\` or `n`.
    UnknownEscape(char),
}

/// Resolve the escapes `\"`, `\\` and `\n` in the body of a string
/// literal (the part between the quotes). Borrowed when there's no `\`.
pub fn unescape(body: &str) -> Result<Cow<'_, str>, UnescapeError> {
    todo!()
}

/// A label that may or may not own its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label<'a> {
    pub text: Cow<'a, str>,
}

impl<'a> Label<'a> {
    pub fn borrowed(text: &'a str) -> Label<'a> {
        todo!()
    }

    /// Append a suffix. This forces the text to be owned: `Cow::to_mut`
    /// clones a borrowed string the first time and returns `&mut String`.
    pub fn push_suffix(&mut self, suffix: &str) {
        todo!()
    }

    /// Detach the label from whatever it borrowed. `Label<'static>` can be
    /// stored anywhere and outlive the source text.
    ///
    /// Why is the result `'static` when it isn't a `&'static`? Because an
    /// owned Cow borrows nothing, and `'static` here means exactly that.
    pub fn into_owned(self) -> Label<'static> {
        todo!()
    }
}
