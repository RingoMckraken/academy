use std::borrow::Cow;

use super::error::{GalaxyError, GalaxyErrorKind, Span};

/// A token, borrowing from the source text: `'src`.
///
/// A word is a slice of the source. A string is a slice too, unless it had
/// escapes to resolve, which is what `Cow` is for. Lexing a whole file
/// allocates nothing unless a string literal contains `\`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind<'src> {
    /// A bare word: `system`, `Sol`, `HighTech`.
    Word(&'src str),
    /// A quoted string, without its quotes, escapes resolved.
    Str(Cow<'src, str>),
    Int(i64),
    LBrace,
    RBrace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'src> {
    pub kind: TokenKind<'src>,
    pub span: Span,
}

/// Splits source text into tokens. An `Iterator`, so it's lazy: the parser
/// pulls one token at a time and nothing is buffered.
pub struct Lexer<'src> {
    src: &'src str,
    /// Byte offset of the next character to look at.
    pos: usize,
}

impl<'src> Lexer<'src> {
    pub fn new(src: &'src str) -> Lexer<'src> {
        Lexer { src, pos: 0 }
    }

    /// Everything not yet lexed. Returns `&'src str`, not a borrow of
    /// `self`: the text belongs to the source, not to the lexer.
    fn rest(&self) -> &'src str {
        &self.src[self.pos..]
    }

    fn peek_char(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn error(&self, start: usize, end: usize, kind: GalaxyErrorKind) -> GalaxyError {
        GalaxyError::new(self.src, Span::new(start, end), kind)
    }

    /// Skip whitespace and `#` comments.
    fn skip_trivia(&mut self) {
        loop {
            let rest = self.rest();
            let trimmed = rest.trim_start();
            self.pos += rest.len() - trimmed.len();
            if trimmed.starts_with('#') {
                self.pos += trimmed.find('\n').unwrap_or(trimmed.len());
            } else {
                return;
            }
        }
    }

    /// Advance while `keep` holds. Returns the slice skipped over.
    fn take_while(&mut self, keep: impl Fn(char) -> bool) -> &'src str {
        let rest = self.rest();
        let len = rest.find(|c| !keep(c)).unwrap_or(rest.len());
        self.pos += len;
        &rest[..len]
    }

    fn word(&mut self) -> TokenKind<'src> {
        TokenKind::Word(self.take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '\'')))
    }

    fn number(&mut self, start: usize) -> Result<TokenKind<'src>, GalaxyError> {
        if self.peek_char() == Some('-') {
            self.pos += 1;
        }
        self.take_while(|c| c.is_ascii_digit());
        let text = &self.src[start..self.pos];
        text.parse().map(TokenKind::Int).map_err(|_| {
            self.error(
                start,
                self.pos,
                GalaxyErrorKind::NumberTooLarge(text.into()),
            )
        })
    }

    /// A `"..."` string. The scan only checks escapes; the slice between
    /// the quotes is borrowed as-is unless it contains a `\`.
    fn string(&mut self, start: usize) -> Result<TokenKind<'src>, GalaxyError> {
        self.pos += 1; // opening quote
        let body_start = self.pos;
        let mut escaped = false;
        loop {
            let Some(c) = self.peek_char() else {
                return Err(self.error(start, start + 1, GalaxyErrorKind::UnterminatedString));
            };
            let at = self.pos;
            self.pos += c.len_utf8();
            match c {
                '"' => break,
                '\\' => {
                    escaped = true;
                    match self.peek_char() {
                        Some(next @ ('"' | '\\' | 'n')) => self.pos += next.len_utf8(),
                        Some(other) => {
                            let end = self.pos + other.len_utf8();
                            return Err(self.error(at, end, GalaxyErrorKind::BadEscape(other)));
                        }
                        None => {
                            return Err(self.error(
                                start,
                                start + 1,
                                GalaxyErrorKind::UnterminatedString,
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        let body = &self.src[body_start..self.pos - 1];
        if !escaped {
            return Ok(TokenKind::Str(Cow::Borrowed(body)));
        }
        let mut out = String::with_capacity(body.len());
        let mut chars = body.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                // Already validated above, so `next` is one of the three.
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some(other) => out.push(other),
                    None => {}
                }
            } else {
                out.push(c);
            }
        }
        Ok(TokenKind::Str(Cow::Owned(out)))
    }
}

impl<'src> Iterator for Lexer<'src> {
    /// `Token<'src>`, tied to the *source*, not to `&mut self`, so the
    /// parser can keep tokens around while it pulls more.
    type Item = Result<Token<'src>, GalaxyError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.skip_trivia();
        let start = self.pos;
        let c = self.peek_char()?;
        let kind = match c {
            '{' => {
                self.pos += 1;
                Ok(TokenKind::LBrace)
            }
            '}' => {
                self.pos += 1;
                Ok(TokenKind::RBrace)
            }
            '"' => self.string(start),
            '-' if self.rest()[1..].starts_with(|d: char| d.is_ascii_digit()) => self.number(start),
            c if c.is_ascii_digit() => self.number(start),
            c if c.is_alphabetic() || c == '_' => Ok(self.word()),
            other => {
                // Skip the bad character so a caller that keeps going
                // doesn't see it forever.
                self.pos += other.len_utf8();
                Err(self.error(start, self.pos, GalaxyErrorKind::UnexpectedChar(other)))
            }
        };
        Some(kind.map(|kind| Token {
            kind,
            span: Span::new(start, self.pos),
        }))
    }
}
