# Chapter 7 milestone: the galaxy file

**Goal:** Drift loads its galaxy (systems, stock, lanes, ships and the
player) from a text file, parsed by a lexer and parser that borrow from
the source instead of copying it. Mistakes in the file produce messages
like this:

```text
Error: my.galaxy: line 3, col 13: unknown economy "Agricultral" — did you mean "Agricultural"?
3 |     economy Agricultral
  |             ^^^^^^^^^^^
```

## This chapter's spec is behavioral

From here on, **you design the API.** This README describes what Drift
must do. The acceptance tests reach your code only through the
`adapter` module at the top of `tests/ch07_galaxy.rs`:

```rust
mod adapter {
    pub struct Diagnostic { pub line: usize, pub col: usize, pub display: String }
    pub fn load(src: &str) -> Result<World, Diagnostic> { /* call your code */ }
    pub fn default_world() -> World { /* ... */ }
    pub fn token_texts(src: &str) -> Vec<&str> { /* ... */ }
    pub fn lanes(world: &World) -> Vec<(String, String)> { /* ... */ }
}
```

The bodies call the reference solution. **Rewrite them to call your
API.** Keep the signatures, and leave the tests below the adapter alone.
An adapter function that's hard to write is a useful design signal: bring
it to the review.

## Step 0: The updated test suite

```sh
cp book/ch07-lifetimes/milestone/tests/*.rs tests/
```

No earlier test changed. `ch07_galaxy.rs` won't compile until you've
rewritten its adapter, which is the first thing to do. Stub your functions
with `todo!()` so the file compiles, then work through the tests.

## The format

```text
# A comment runs to the end of the line.
system Sol {
    at 0 0                  # x y: integers, may be negative
    economy Industrial      # Agricultural | Mining | Industrial | HighTech | Frontier
    stock Machinery 60      # any number of these; repeats add up
    stock Water 200
}

system "Barnard's Star" {   # names are words, or "quoted strings"
    at 9 -5
    economy Mining
}

lane Sol "Barnard's Star"   # a two-way jump lane

ship Kestrel {
    class Freighter         # Shuttle | Freighter | Hauler
    docked Sol
}

player "Captain" credits 1000
```

Rules:

- **Layout is free.** Whitespace and newlines are interchangeable:
  `ship Wren { class Shuttle docked Sol }` on one line is valid.
- **Order is free.** A lane or ship may mention a system defined later in
  the file.
- **Words** start with a letter or `_` and continue with letters, digits,
  `_`, `-` and `'`. **Strings** are in double quotes, with the escapes
  `\"`, `\\` and `\n`.
- **Keywords and enum names ignore case** (`economy hightech` is fine).
  So do system names when they're referred to (`docked sol`).
- **Required:** a system needs `at` and `economy`; a ship needs `class`
  and `docked`. Setting either twice is an error. `player` is optional.
- **Ids** are assigned in file order from 1, separately for systems and ships.
- **Errors:** report the **first** problem only, with a 1-based line and
  a column **counted in characters**. Where a misspelling is close to a
  valid name, suggest it. The exact wording is yours; the tests check the
  position and that key words appear (see `ch07_galaxy.rs` for the full list).

## Step 1: The lexer

Turn source text into tokens that **borrow** from it. Use your drill 2
`Words` iterator and drill 3 `unescape` as starting points.

- Tokens must not own copies of the text, except string literals that
  contained escapes (that's what `Cow` is for).
- `token_texts` in the adapter must return slices of the source.
- Implementing `Iterator` is the idiomatic shape. Think about what its
  `Item` should be, and about which lifetime it carries (drill 1, puzzle 4).

## Step 2: The parser

Pull tokens and build a syntax tree that still borrows. Recursive
descent, one method per grammar rule, is enough.

The grammar, informally:

```text
file    = item*
item    = "system" name "{" system-attribute* "}"
        | "lane" name name
        | "ship" name "{" ship-attribute* "}"
        | "player" name "credits" INT
name    = WORD | STRING
```

## Step 3: Build the world

Validate the tree and create the owned `World`. Every name is copied into
a `String` here. This is the boundary where borrowing stops.

`World` gains lanes. Your design, but you'll need at least: add a lane
between two systems, list lanes, check whether two systems are connected.
Chapter 9 builds route-finding on top of them.

## Step 4: Errors

Give your error type the line, column and a message. The message's
`Display` must start with `line L, col C`. Use your drill 5 functions for
positions, suggestions and snippets.

**Give the error no lifetime parameter.** It has to outlive the source
text (Step 5 returns it from `main`). README section 9 explains why.

## Step 5: Drift loads the galaxy

- Move the starting galaxy into `assets/default.galaxy` and embed it with
  `include_str!("../assets/default.galaxy")`.
- `scenario::starter_world(seed)` (Chapter 5's tests still call it) loads
  that file, then applies the stock jitter.
- `cargo run -- path/to/my.galaxy` loads a file instead. A broken file
  prints the error and snippet and exits before the TUI starts.

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run -- assets/default.galaxy
```

Then break a copy of the galaxy file in every way you can think of, and
read what Drift tells you.

## Hints (read only if stuck)

<details><summary>My lexer's tokens borrow the lexer ("cannot borrow `*self` as mutable more than once")</summary>

The token's `&str` must come from the source's lifetime, not from
`&mut self`. Keep the source as `src: &'src str` in the lexer, and slice
*that*: a helper like `fn rest(&self) -> &'src str { &self.src[self.pos..] }`
returns a borrow of the source, not of the lexer.
</details>

<details><summary>Peeking at the next token causes borrow errors</summary>

A `peek(&mut self) -> Option<&Token>` keeps `self` borrowed while you
look at the token. Two ways out: design the parser to *consume* a token
and then `match` on it (most rules can work this way), or store the
peeked token and return a clone.
</details>

<details><summary>Columns are wrong after a non-ASCII character</summary>

You're counting bytes. Count `chars()` from the start of the line up to
the byte offset.
</details>

<details><summary>Where does "unexpected end of file" point?</summary>

At `src.len()`: one past the last character. Your line/column function
should accept that offset.
</details>

## Discussion questions for our session

1. Show your `Token` type. Which parts borrow, which own, and why?
2. Your error type has no lifetime. What would break if it held a
   `&'src str` for the bad word?
3. Where does borrowing end in your design, and why there?
4. What did writing the adapter tell you about your API? Was any adapter
   function hard to write?
5. The parser stops at the first error. What would it take to report all
   of them? What's hard about continuing after an error?
6. How many allocations does lexing `default.galaxy` cost in your design?
   How could you count them?
