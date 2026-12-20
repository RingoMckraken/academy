use thiserror::Error;

use super::diagnostics::{line_col, snippet};

/// A byte range in the source text: `src[start..end]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Span {
        Span { start, end }
    }
}

/// A problem in a galaxy file, with where it is.
///
/// Note what this type **doesn't** have: a lifetime. It owns everything it
/// needs (line, column, message, the snippet), so it can outlive the
/// source text: it can go into `anyhow::Error`, be returned from `main`, or
/// be logged after the file's `String` is dropped. A `GalaxyError<'src>`
/// holding `&'src str`s would be zero-copy too, and useless after parsing.
/// Errors are rare, so copying a few strings into them costs nothing.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("line {line}, col {col}: {kind}")]
pub struct GalaxyError {
    pub line: usize,
    pub col: usize,
    pub kind: GalaxyErrorKind,
    snippet: String,
}

impl GalaxyError {
    /// Locate `span` in `src`, and draw the snippet now, while we still
    /// have the source.
    pub(crate) fn new(src: &str, span: Span, kind: GalaxyErrorKind) -> GalaxyError {
        let (line, col) = line_col(src, span.start);
        let width = src[span.start..span.end].chars().count();
        GalaxyError {
            line,
            col,
            kind,
            snippet: snippet(src, span.start, width),
        }
    }

    /// The offending line with carets under the problem, rustc-style.
    pub fn snippet(&self) -> &str {
        &self.snippet
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum GalaxyErrorKind {
    #[error("unexpected character {0:?}")]
    UnexpectedChar(char),
    #[error("unterminated string: no closing '\"'")]
    UnterminatedString,
    #[error("unknown escape \"\\{0}\" in a string (use \\\", \\\\ or \\n)")]
    BadEscape(char),
    #[error("number {0} is too large")]
    NumberTooLarge(String),
    #[error("{value} is out of range for {what}")]
    OutOfRange { value: i64, what: &'static str },
    #[error("expected {expected}, found {found}")]
    Expected {
        expected: &'static str,
        found: String,
    },
    /// An unknown keyword, economy, commodity, ship class or system name.
    #[error("unknown {what} \"{found}\"{}", did_you_mean(.suggestion))]
    Unknown {
        what: &'static str,
        found: String,
        suggestion: Option<String>,
    },
    #[error("{what} \"{name}\" is defined twice")]
    Duplicate { what: &'static str, name: String },
    #[error("\"{0}\" is set twice")]
    DuplicateAttribute(&'static str),
    #[error("{item} \"{name}\" has no {what}")]
    Missing {
        item: &'static str,
        name: String,
        what: &'static str,
    },
    #[error("a lane can't connect \"{0}\" to itself")]
    SelfLane(String),
    #[error("the lane {0} – {1} is defined twice")]
    DuplicateLane(String, String),
}

fn did_you_mean(suggestion: &Option<String>) -> String {
    match suggestion {
        Some(s) => format!(" — did you mean \"{s}\"?"),
        None => String::new(),
    }
}
