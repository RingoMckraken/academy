use std::borrow::Cow;

use super::diagnostics::suggest;
use super::error::{GalaxyError, GalaxyErrorKind, Span};
use super::lexer::{Lexer, Token, TokenKind};
use crate::domain::{Commodity, Coord, Economy, ShipClass};

/// A name as written in the file, with where it was written (for errors
/// found later, in `build`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name<'src> {
    pub text: Cow<'src, str>,
    pub span: Span,
}

/// The parsed file: a syntax tree that still borrows from the source.
/// Building the `World` from it is a separate step (see `build.rs`), so
/// lanes and ships can mention systems defined later in the file.
#[derive(Debug, Default)]
pub struct Doc<'src> {
    pub systems: Vec<SystemDecl<'src>>,
    pub lanes: Vec<LaneDecl<'src>>,
    pub ships: Vec<ShipDecl<'src>>,
    pub player: Option<PlayerDecl<'src>>,
}

#[derive(Debug)]
pub struct SystemDecl<'src> {
    pub name: Name<'src>,
    pub position: Option<Coord>,
    pub economy: Option<Economy>,
    pub stock: Vec<(Commodity, u32)>,
}

#[derive(Debug)]
pub struct LaneDecl<'src> {
    /// The `lane` keyword, for errors about the lane as a whole.
    pub span: Span,
    pub a: Name<'src>,
    pub b: Name<'src>,
}

#[derive(Debug)]
pub struct ShipDecl<'src> {
    pub name: Name<'src>,
    pub class: Option<ShipClass>,
    pub docked: Option<Name<'src>>,
}

#[derive(Debug)]
pub struct PlayerDecl<'src> {
    pub span: Span,
    pub name: Name<'src>,
    pub credits: u64,
}

const ECONOMIES: [(&str, Economy); 5] = [
    ("Agricultural", Economy::Agricultural),
    ("Mining", Economy::Mining),
    ("Industrial", Economy::Industrial),
    ("HighTech", Economy::HighTech),
    ("Frontier", Economy::Frontier),
];

const CLASSES: [(&str, ShipClass); 3] = [
    ("Shuttle", ShipClass::Shuttle),
    ("Freighter", ShipClass::Freighter),
    ("Hauler", ShipClass::Hauler),
];

/// A recursive-descent parser: one method per grammar rule.
///
/// ```text
/// file    = item*
/// item    = "system" name "{" ( "at" INT INT | "economy" WORD | "stock" WORD INT )* "}"
///         | "lane" name name
///         | "ship" name "{" ( "class" WORD | "docked" name )* "}"
///         | "player" name "credits" INT
/// name    = WORD | STRING
/// ```
pub struct Parser<'src> {
    src: &'src str,
    tokens: Lexer<'src>,
}

impl<'src> Parser<'src> {
    pub fn new(src: &'src str) -> Parser<'src> {
        Parser {
            src,
            tokens: Lexer::new(src),
        }
    }

    pub fn parse(mut self) -> Result<Doc<'src>, GalaxyError> {
        let mut doc = Doc::default();
        while let Some(token) = self.next()? {
            match token.kind {
                TokenKind::Word(word) if word.eq_ignore_ascii_case("system") => {
                    doc.systems.push(self.system()?)
                }
                TokenKind::Word(word) if word.eq_ignore_ascii_case("lane") => {
                    let a = self.name("a system name")?;
                    let b = self.name("a system name")?;
                    doc.lanes.push(LaneDecl {
                        span: token.span,
                        a,
                        b,
                    });
                }
                TokenKind::Word(word) if word.eq_ignore_ascii_case("ship") => {
                    doc.ships.push(self.ship()?)
                }
                TokenKind::Word(word) if word.eq_ignore_ascii_case("player") => {
                    if doc.player.is_some() {
                        return Err(
                            self.error(token.span, GalaxyErrorKind::DuplicateAttribute("player"))
                        );
                    }
                    doc.player = Some(self.player(token.span)?);
                }
                TokenKind::Word(word) => {
                    return Err(self.unknown(
                        token.span,
                        "item",
                        word,
                        &["system", "lane", "ship", "player"],
                    ));
                }
                _ => {
                    return Err(
                        self.expected("\"system\", \"lane\", \"ship\" or \"player\"", Some(&token))
                    );
                }
            }
        }
        Ok(doc)
    }

    fn system(&mut self) -> Result<SystemDecl<'src>, GalaxyError> {
        let name = self.name("a system name")?;
        self.open_brace()?;
        let mut system = SystemDecl {
            name,
            position: None,
            economy: None,
            stock: Vec::new(),
        };
        // `attribute` returns `None` at the closing brace.
        while let Some((word, span)) = self.attribute()? {
            match word.to_ascii_lowercase().as_str() {
                "at" => {
                    let x = self.int("an x coordinate")?;
                    let y = self.int("a y coordinate")?;
                    let position = Coord::new(
                        self.convert(x, "a coordinate")?,
                        self.convert(y, "a coordinate")?,
                    );
                    self.set_once(&mut system.position, position, span, "at")?;
                }
                "economy" => {
                    let economy = self.lookup("economy", &ECONOMIES)?;
                    self.set_once(&mut system.economy, economy, span, "economy")?;
                }
                "stock" => {
                    let commodity = self.commodity()?;
                    let amount = self.int("a stock amount")?;
                    system
                        .stock
                        .push((commodity, self.convert(amount, "a stock amount")?));
                }
                _ => {
                    return Err(self.unknown(
                        span,
                        "system attribute",
                        word,
                        &["at", "economy", "stock"],
                    ));
                }
            }
        }
        Ok(system)
    }

    fn ship(&mut self) -> Result<ShipDecl<'src>, GalaxyError> {
        let name = self.name("a ship name")?;
        self.open_brace()?;
        let mut ship = ShipDecl {
            name,
            class: None,
            docked: None,
        };
        while let Some((word, span)) = self.attribute()? {
            match word.to_ascii_lowercase().as_str() {
                "class" => {
                    let class = self.lookup("ship class", &CLASSES)?;
                    self.set_once(&mut ship.class, class, span, "class")?;
                }
                "docked" => {
                    let at = self.name("a system name")?;
                    self.set_once(&mut ship.docked, at, span, "docked")?;
                }
                _ => return Err(self.unknown(span, "ship attribute", word, &["class", "docked"])),
            }
        }
        Ok(ship)
    }

    fn player(&mut self, span: Span) -> Result<PlayerDecl<'src>, GalaxyError> {
        let name = self.name("the player's name")?;
        let (word, word_span) = self.word("\"credits\"")?;
        if !word.eq_ignore_ascii_case("credits") {
            return Err(self.unknown(word_span, "player attribute", word, &["credits"]));
        }
        let credits = self.int("an amount of credits")?;
        Ok(PlayerDecl {
            span,
            name,
            credits: self.convert(credits, "credits")?,
        })
    }

    // ---- small helpers, one per kind of token ----

    fn next(&mut self) -> Result<Option<Token<'src>>, GalaxyError> {
        // `Option<Result<..>>` → `Result<Option<..>>`, so `?` works.
        self.tokens.next().transpose()
    }

    /// The next token, which must exist.
    fn expect_token(&mut self, expected: &'static str) -> Result<Token<'src>, GalaxyError> {
        self.next()?.ok_or_else(|| self.expected(expected, None))
    }

    fn open_brace(&mut self) -> Result<(), GalaxyError> {
        let token = self.expect_token("\"{\"")?;
        match token.kind {
            TokenKind::LBrace => Ok(()),
            _ => Err(self.expected("\"{\"", Some(&token))),
        }
    }

    /// Inside braces: the next attribute word, or `None` at `}`.
    fn attribute(&mut self) -> Result<Option<(&'src str, Span)>, GalaxyError> {
        let token = self.expect_token("an attribute or \"}\"")?;
        match token.kind {
            TokenKind::RBrace => Ok(None),
            TokenKind::Word(word) => Ok(Some((word, token.span))),
            _ => Err(self.expected("an attribute or \"}\"", Some(&token))),
        }
    }

    fn word(&mut self, expected: &'static str) -> Result<(&'src str, Span), GalaxyError> {
        let token = self.expect_token(expected)?;
        match token.kind {
            TokenKind::Word(word) => Ok((word, token.span)),
            _ => Err(self.expected(expected, Some(&token))),
        }
    }

    fn name(&mut self, expected: &'static str) -> Result<Name<'src>, GalaxyError> {
        let token = self.expect_token(expected)?;
        let text = match token.kind {
            TokenKind::Word(word) => Cow::Borrowed(word),
            TokenKind::Str(text) => text,
            _ => return Err(self.expected(expected, Some(&token))),
        };
        Ok(Name {
            text,
            span: token.span,
        })
    }

    fn int(&mut self, expected: &'static str) -> Result<(i64, Span), GalaxyError> {
        let token = self.expect_token(expected)?;
        match token.kind {
            TokenKind::Int(value) => Ok((value, token.span)),
            _ => Err(self.expected(expected, Some(&token))),
        }
    }

    /// Narrow an `i64` to the type the field needs, e.g. `u32` for stock.
    fn convert<T: TryFrom<i64>>(
        &self,
        (value, span): (i64, Span),
        what: &'static str,
    ) -> Result<T, GalaxyError> {
        T::try_from(value)
            .map_err(|_| self.error(span, GalaxyErrorKind::OutOfRange { value, what }))
    }

    /// A word that must be one of `table`'s names (any case).
    fn lookup<T: Copy>(
        &mut self,
        what: &'static str,
        table: &[(&'static str, T)],
    ) -> Result<T, GalaxyError> {
        let (word, span) = self.word(what)?;
        if let Some(&(_, value)) = table
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(word))
        {
            return Ok(value);
        }
        let names: Vec<&str> = table.iter().map(|(name, _)| *name).collect();
        Err(self.unknown(span, what, word, &names))
    }

    fn commodity(&mut self) -> Result<Commodity, GalaxyError> {
        let (word, span) = self.word("a commodity")?;
        Commodity::from_name(word).ok_or_else(|| {
            let names = Commodity::ALL.map(Commodity::name);
            self.unknown(span, "commodity", word, &names)
        })
    }

    fn set_once<T>(
        &self,
        slot: &mut Option<T>,
        value: T,
        span: Span,
        what: &'static str,
    ) -> Result<(), GalaxyError> {
        if slot.is_some() {
            return Err(self.error(span, GalaxyErrorKind::DuplicateAttribute(what)));
        }
        *slot = Some(value);
        Ok(())
    }

    // ---- errors ----

    fn error(&self, span: Span, kind: GalaxyErrorKind) -> GalaxyError {
        GalaxyError::new(self.src, span, kind)
    }

    /// "expected X, found Y". `None` means end of file, which is reported
    /// at the very end of the source.
    fn expected(&self, expected: &'static str, found: Option<&Token<'src>>) -> GalaxyError {
        let (span, found) = match found {
            Some(token) => (
                token.span,
                format!("\"{}\"", &self.src[token.span.start..token.span.end]),
            ),
            None => (
                Span::new(self.src.len(), self.src.len()),
                "end of file".to_string(),
            ),
        };
        self.error(span, GalaxyErrorKind::Expected { expected, found })
    }

    fn unknown(
        &self,
        span: Span,
        what: &'static str,
        found: &str,
        candidates: &[&str],
    ) -> GalaxyError {
        let suggestion = suggest(found, candidates).map(str::to_string);
        self.error(
            span,
            GalaxyErrorKind::Unknown {
                what,
                found: found.to_string(),
                suggestion,
            },
        )
    }
}
