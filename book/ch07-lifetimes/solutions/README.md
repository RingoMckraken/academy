# Chapter 7 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches. From this chapter on, your design is expected to
> differ from the reference. Differences are things to discuss, not mistakes.

| Path | What |
|------|------|
| `drills/` (`ch07-drills-solution`) | Every drill solved. `tests/d01_elision.rs` has each puzzle fixed, with the error you should have seen and why. |
| `drift/` (`drift-ref-ch07`) | Reference Drift at the end of Chapter 7. `cargo test -p ch07-milestone` runs the full ch01–ch07 suite against it. |

```sh
cargo test -p ch07-drills-solution
cargo test -p ch07-milestone
cargo run -p drift-ref-ch07 -- book/ch07-lifetimes/solutions/drift/assets/default.galaxy
```

## The reference design, in brief

```text
src/galaxy.rs            load(), DEFAULT_GALAXY, re-exports
src/galaxy/lexer.rs      Lexer<'src>: Iterator<Item = Result<Token<'src>, GalaxyError>>
src/galaxy/parser.rs     Parser<'src> → Doc<'src> (syntax tree, still borrowing)
src/galaxy/build.rs      &Doc → World (validation; borrowing ends here)
src/galaxy/error.rs      Span, GalaxyError (owned), GalaxyErrorKind
src/galaxy/diagnostics.rs  line_col, suggest, snippet (drill 5)
```

## Points worth comparing

- **`TokenKind<'src>`** has `Word(&'src str)` and `Str(Cow<'src, str>)`.
  Keywords are words too, matched in the parser. A separate `Keyword`
  token kind is just as valid. Which one made errors easier to word?
- **The parser never peeks.** Every rule consumes a token, then
  `match`es on it. Inside braces, `attribute()` returns `None` at the `}`.
  If you used `Peekable`, how did you handle its borrow?
- **Enum lookups are tables**, e.g. `const ECONOMIES: [(&str, Economy); 5]`.
  One table gives both the lookup and the list of suggestions. Chapter 13
  generates tables like this with a macro.
- **`GalaxyError::new` draws the snippet immediately**, while the source
  is available, and stores it as a `String`. The alternative is to keep
  only the span and render later with `render(&self, src: &str)`. That's
  cheaper, but then every caller needs the source. Which suits Drift?
- **`build` does all the semantic checks**: names exist, no duplicates,
  required attributes are present. The parser only checks shape. Did you
  split the work the same way?
- **`scenario::from_source(src, seed)`** applies the jitter after loading,
  so a hand-written galaxy file gets the same variety as the built-in one.
