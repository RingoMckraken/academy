# Chapter 3: Pattern matching, `Option`, `Result`, and the first screen

> **You'll learn** to make patterns do the work that `if`/`else` chains and
> null checks do elsewhere, to treat absence and failure as ordinary values,
> and how a terminal UI is structured so it stays testable.
> **You'll build** Drift's command parser, `Result`-based ship APIs, and
> Drift's first interactive screen.
> **Time:** about 6–8 hours.

---

## 1. Patterns are everywhere

In Java, patterns live in `switch` and `instanceof`. In Go, they barely exist.
In Rust, *every* binding is a pattern match:

```rust
let (x, y) = (3, 4);                         // let: destructure a tuple
let Coord { x, y } = position;               // let: destructure a struct
fn area(&Rect { w, h }: &Rect) -> u32 { w * h } // function parameters
for (i, ship) in fleet.iter().enumerate() {} // for loops
if let Some(at) = ship.docked_at() {}        // one-armed match
while let Some(job) = queue.pop() {}         // loop until the pattern fails
let Some(at) = ship.docked_at() else { return; }; // let-else (section 7)
match command { ... }                        // the full thing
```

Patterns come in two kinds:

- **Irrefutable** patterns always match, e.g. `(x, y)` against a tuple.
  `let`, function parameters and `for` only accept these.
- **Refutable** patterns might not match, e.g. `Some(x)`. They need
  `if let`, `while let`, `let ... else`, or `match`.

`let Some(x) = opt;` fails to compile for exactly this reason (E0005): the
compiler won't let you forget the `None` case.

## 2. Pattern syntax tour

| Pattern | Matches | Example |
|---------|---------|---------|
| literal | that value | `0`, `'q'`, `"help"`, `true` |
| range | inclusive or half-open range | `1..=9`, `0..5`, `101..` |
| `_` | anything, binds nothing | `Some(_)` |
| `name` | anything, binds it | `Some(n)` |
| `a \| b` | either | `"quit" \| "exit"` |
| tuple | element-wise | `(0, y)`, `(_, _, z)` |
| struct | field-wise. `..` ignores the rest | `Ship { hostile: true, .. }` |
| enum variant | that variant, then its fields | `Location::InTransit { to, .. }` |
| `name @ pat` | `pat`, and also bind the whole value | `n @ 1..=9` |
| slice | by shape | `[]`, `[x]`, `[first, .., last]`, `[head, rest @ ..]` |
| reference | through a `&` | `&(a, b)`, `&Some(x)` |
| guard | pattern, then a boolean | `Some(n) if n > 10` |

Patterns **nest** to any depth, and that's where the power is:

```rust
match (a, b) {
    (Contact::Ship { hostile: true, distance: 0..=10, .. }, _) => alarm(),
    (Contact::Beacon(msg), _) | (_, Contact::Beacon(msg)) if msg.starts_with("MAYDAY") => respond(msg),
    _ => {}
}
```

Arms are tried **top to bottom**, and the first match wins. Put specific arms
before general ones. The compiler warns about arms that can never be reached
(`unreachable_patterns`), and the warning is usually right.

**Guards vs patterns.** Prefer encoding conditions in the pattern
(ranges, literals) over guards. The compiler checks patterns for
exhaustiveness, but it can't see inside a guard, so `Some(n) if n > 0` plus
`Some(n) if n <= 0` still needs a catch-all.

## 3. Matching on references: binding modes

You'll usually match on a *borrowed* value, such as `&Contact` or `&self.location`.
Rust's **default binding modes** make this ergonomic: when you match a
non-reference pattern against a reference, the bindings become references
too.

```rust
fn label(c: &Contact) -> String {
    match c {                                   // c: &Contact
        Contact::Ship { name, .. } => name.clone(), // name: &String (borrowed, not moved)
        Contact::Beacon(msg) => msg.to_string(),    // msg: &String
        _ => String::new(),
    }
}
```

The same goes for `&mut`: matching on `&mut self.state` gives `&mut` bindings
you can assign through (Chapter 2's `Leg::advance`).

If you match an **owned** value, bindings **move** out of it, which is what
you want when consuming a value (drill 5's `match (self, event)`). Moving
part of a value out is a *partial move*: the remaining fields stay usable,
but the whole value doesn't.

Two older spellings you'll see in existing code: `ref name` (bind by
reference) and `ref mut name`. Default binding modes made them mostly
unnecessary. And `&x` in a pattern *removes* a reference layer, which is
handy for Copy values: `for &price in prices` gives you a `u32` instead of
a `&u32`.

## 4. Exhaustiveness is the feature

`match` must cover every possible value, and the compiler checks it,
including integer ranges and nested enums. When you add a variant to an
enum, every `match` that doesn't handle it stops compiling. You get a
precise to-do list, at compile time, for the whole codebase.

That's why the book keeps saying **avoid `_ =>` on your own enums**. A
wildcard says "and anything anyone adds later, too", which turns a future
compile error into a future bug. Wildcards are fine for open-ended types
(integers, strings) and for external enums you don't control.

(Library authors can mark an enum `#[non_exhaustive]` to *force*
downstream wildcards, so they can add variants without a breaking change.
`std::io::ErrorKind` is one. You'll meet it in Chapter 4.)

## 5. `Option`: absence as a value

There's no null. A value that might be absent is an `Option<T>`, and the
type system makes you handle `None` before you can use the `T`. Coming from
Java's `Optional` or Go's `if x != nil`, the main shift is: **chain
operations on the `Option`, then decide at the end.**

| You want | Write |
|----------|-------|
| transform the value if present | `opt.map(\|x\| ...)` |
| a step that may itself fail (returns Option) | `opt.and_then(\|x\| ...)` |
| keep only if a condition holds | `opt.filter(\|x\| ...)` |
| a default | `opt.unwrap_or(d)`, `opt.unwrap_or_else(\|\| ...)`, `opt.unwrap_or_default()` |
| turn into a `Result` | `opt.ok_or(err)`, `opt.ok_or_else(\|\| err)` |
| borrow the inside | `opt.as_ref()` (`&Option<T>` → `Option<&T>`), `opt.as_deref()` (`Option<String>` → `Option<&str>`) |
| mutate the inside | `opt.as_mut()`, `if let Some(x) = &mut opt` |
| move it out, leaving `None` | `opt.take()` |
| first `Some` from a list | `iter.find_map(\|x\| ...)` |
| test without unwrapping | `opt.is_some()`, `opt.is_some_and(\|x\| ...)`, `opt.is_none_or(\|x\| ...)` |
| bail out of a fn returning `Option` | `let x = opt?;` |

`?` works on `Option` inside a function that returns `Option`: `None`
returns early, and `Some(x)` unwraps to `x`. It's the same operator as for
`Result`.

**Combinator or `match`?** Both are idiomatic. A short chain (`map`,
`unwrap_or`) usually reads better than a match. A long chain of closures
often reads worse. Drill 3 has you write both and compare.

## 6. `Result`: failure as a value

| Java | Go | Rust |
|------|----|------|
| `throws IOException`, try/catch | `(T, error)`, `if err != nil` | `Result<T, E>` + `?` |
| unchecked exceptions | `panic` | `panic!` (bugs only) |

`Result<T, E>` is an enum, `Ok(T)` or `Err(E)`. Like Go, errors are
values you return. Unlike Go, you **can't ignore them by accident**:
`Result` is `#[must_use]`, so an unused one is a warning, and you can't get
the `T` without dealing with the `E`. And unlike checked exceptions, there's
no separate channel: the error is in the return type, and composes like any
other value.

**`?` is the workhorse.** On `Err(e)` it returns early from the function
(converting `e` via `From`, which is Chapter 4). On `Ok(v)` it unwraps to `v`.

```rust
fn parse_coord(text: &str) -> Result<(i32, i32), CoordError> {
    let (x, y) = text.split_once(',').ok_or(CoordError::WrongShape)?;  // Option -> Result -> ?
    let x = x.trim().parse().map_err(|_| CoordError::NotANumber)?;     // change the error type
    let y = y.trim().parse().map_err(|_| CoordError::NotANumber)?;
    Ok((x, y))
}
```

`Result`'s methods mirror `Option`'s: `map`, `map_err`, `and_then`,
`unwrap_or_else`, `ok()` (→ `Option`, discarding the error), and `is_ok_and`.
Two conversions worth memorizing:

- `Option<Result<T, E>>` ↔ `Result<Option<T>, E>`: `.transpose()`
- An iterator of `Result`s can `collect()` into `Result<Vec<T>, E>`. It
  stops at the first error (Chapter 6).

**When `unwrap`/`expect` are fine:**
- in tests (a panic *is* the failure report)
- when failure would be a bug, with `expect` explaining the invariant:
  `.expect("range-checked above")`
- in quick prototypes, marked so you'll come back

**When they're not:** anything that depends on user input, files, the
network or the database. Those are expected failures, not bugs.

## 7. let-else, let chains, and keeping the happy path flat

**let-else** binds on success, and otherwise runs a block that must
diverge (`return`, `break`, `continue`, `panic!`):

```rust
let Location::Docked(from) = self.location else {
    return Err(DepartError::NotDocked);
};
// `from` is in scope here, and the happy path isn't indented.
```

This is Go's `if err != nil { return }` shape: early exits up top and the
main logic flat underneath.

**let chains** (Rust 2024) combine `if let` with `&&`:

```rust
if let Event::Key(key) = event::read()?
    && let Some(action) = action_for_key(key)
{
    app.update(action);
}
```

## 8. State machines with enums

A state machine is an enum of states plus a transition function. Two
designs, and both are common:

- **In place** (`&mut self`): Chapter 1's `Ship::tick`. It's convenient when
  the state lives inside a bigger struct.
- **Consuming** (`self -> Result<Self, ...>`): drill 5. The old state is
  moved in and can't be reused by mistake. On failure you hand it back
  inside the error, so nothing is lost.

Either way, the transition table is one `match` on `(state, event)`. Every
valid transition is an arm, and everything else falls through to a single
error arm.

## 9. Your first TUI

### Immediate mode

ratatui is **immediate mode**. Each frame you describe the *whole* screen
from your current state, and ratatui diffs it against the previous frame
and writes only the changed cells. There are no long-lived widget objects
holding copies of your data, so there's nothing to keep in sync. If you've
used Jetpack Compose or React, that model will feel familiar. If you've
used Android Views or Swing, it's the opposite.

### The shape: Model / Update / View

Drift's UI follows the **Elm architecture** (TEA). It's the structure
Chapter 11 grows into, so it's worth getting right now:

```text
  terminal event ──(map)──▶ Action ──(update)──▶ App state ──(view)──▶ Frame
        ▲                                                                │
        └──────────────────────── loop ──────────────────────────────────┘
```

| Piece | What it is | Why |
|-------|------------|-----|
| `App` | all UI state: the world, the input line, the log | one place to look |
| `Action` | enum of things the user can *do* (`Input(c)`, `Submit`, `Quit`) | decouples keys from behavior. Rebinding keys later touches one function. |
| `action_for_key(KeyEvent) -> Option<Action>` | pure mapping | trivially testable |
| `App::update(&mut self, Action)` | **the only place state changes** | testable without a terminal |
| `ui::render(&App, &mut Frame)` | reads state, draws. **Never mutates.** | testable with `TestBackend` |
| `main` | the loop: draw → read event → map → update | the only untestable part, and it's tiny |

The rule that makes this work: **`render` takes `&App`, not `&mut App`.** The
borrow checker enforces the architecture for you.

### ratatui essentials

```rust
let mut terminal = ratatui::init();   // raw mode + alternate screen + panic hook that restores
terminal.draw(|frame| ui::render(&app, frame))?;
ratatui::restore();                   // always pair with init
```

- **Layout** splits a `Rect` into smaller `Rect`s:
  `let [top, bottom] = Layout::vertical([Constraint::Min(5), Constraint::Length(3)]).areas(frame.area());`
  This is an irrefutable array pattern from section 1.
- **Widgets** are cheap values you build every frame and hand to
  `frame.render_widget(widget, area)`: `Paragraph`, `List`, `Table`,
  `Block` (borders and titles), `Gauge`, `Sparkline`, `Chart`, `Canvas`.
- **Text** is `Span` (styled run) → `Line` (spans) → `Text` (lines). The
  `Stylize` trait adds `.bold()`, `.red()`, `.dark_gray()` to strings and spans.
- **Input** comes from crossterm, re-exported as `ratatui::crossterm`.
  `event::read()` blocks until an event arrives. Check `key.kind == KeyEventKind::Press`:
  Windows also reports key releases.

**Raw mode** means the terminal stops echoing and line-buffering, and Ctrl+C
no longer kills the process: you get it as a key event. If your program
exits without `restore()`, the shell is left in a broken state (type `reset`
to recover). `ratatui::init()` installs a panic hook that restores for you,
but on the normal path you must call `restore()` yourself, and do it before
returning any error from `main`.

### Testing a TUI

```rust
let mut terminal = Terminal::new(TestBackend::new(100, 30))?;
terminal.draw(|f| ui::render(&app, f))?;
let buffer = terminal.backend().buffer();   // a grid of cells you can inspect
```

Most of your tests should target `update`, which is plain Rust. Use
`TestBackend` for "does the screen show X" checks. Chapter 12 adds snapshot tests.

### Unicode, briefly

A terminal cell isn't a `char`. Some characters (CJK, many emoji) are two
cells wide. ratatui handles this when *drawing*, but if you compute
positions yourself (e.g. the cursor), `chars().count()` is only right for
narrow characters. The `unicode-width` crate gives display width. Drift's
names are ASCII for now, and Chapter 11 handles the rest.

## 10. Pitfalls for Java and Go developers

- **`match` arms are expressions.** Every arm must produce the same type,
  and `match` can sit on the right of a `let`.
- **A wildcard on your own enum** turns future compile errors into bugs.
- **`if let ... else if let ... else`** chains are often clearer as a single `match`.
- **Don't `unwrap()` user input.** In a TUI a panic is especially bad:
  the terminal is in raw mode. Return a `Result` and log it.
- **`Option<&T>` vs `&Option<T>`.** APIs should return the former
  (`.as_ref()` converts). Callers can't do much with the latter.
- **Don't draw from `update` or mutate in `render`.** The `&App` /
  `&mut App` split is the architecture, so keep it.

## 11. Drills

```sh
cargo test -p ch03-drills --test d01_patterns
cargo test -p ch03-drills --test d02_slice_patterns
cargo test -p ch03-drills --test d03_option
cargo test -p ch03-drills --test d04_result
cargo test -p ch03-drills --test d05_docking
```

| Drill | Practices |
|-------|-----------|
| d01 patterns | ranges, guards, `@`, nested struct/enum patterns, tuple matches, arm order |
| d02 slice patterns | `[]`, `[x]`, `[first, .., last]`, `rest @ ..`, let-else on slices |
| d03 option | combinators vs `match`, `as_deref`, `find_map`, `?` on Option, `transpose` |
| d04 result | error enums, `?`, `map_err`, `ok_or`, wrapping errors with context (line numbers) |
| d05 docking | consuming state machine, `match (self, event)`, moving owned data through arms |

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The Book, chapters 6 (enums and match), 9 (error handling) and 19 (patterns):
  <https://doc.rust-lang.org/book/>
- ratatui's concepts pages, especially "Application Patterns → The Elm Architecture":
  <https://ratatui.rs/concepts/>
- `Option` and `Result` docs. Scan the method lists once:
  <https://doc.rust-lang.org/std/option/enum.Option.html>
