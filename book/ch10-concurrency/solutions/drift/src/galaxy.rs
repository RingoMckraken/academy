//! Loading the galaxy from a `.galaxy` text file.
//!
//! Three stages, each with a different relationship to the source text:
//!
//! 1. [`Lexer`]: text → `Token<'src>`s that *borrow* the text.
//! 2. [`Parser`]: tokens → a `Doc<'src>` syntax tree, still borrowing.
//! 3. [`build`](build::build): `Doc` → an owned `World`. Borrowing ends here.
//!
//! Errors ([`GalaxyError`]) own their data at every stage, so they can
//! outlive the source.

mod build;
pub mod diagnostics;
mod error;
mod lexer;
mod parser;

pub use error::{GalaxyError, GalaxyErrorKind, Span};
pub use lexer::{Lexer, Token, TokenKind};
pub use parser::{Doc, Parser};

use crate::domain::World;

/// The galaxy Drift starts in, compiled into the binary.
///
/// `include_str!` reads the file at *compile time* and gives a
/// `&'static str`: the text lives in the executable, so it's valid for the
/// whole program.
pub const DEFAULT_GALAXY: &str = include_str!("../assets/default.galaxy");

/// Parse and build a world from galaxy source text.
pub fn load(src: &str) -> Result<World, GalaxyError> {
    let doc = Parser::new(src).parse()?;
    build::build(&doc, src)
}
