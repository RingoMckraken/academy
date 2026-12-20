# Chapter 4: Error handling

> **You'll learn** to design error types that callers can act on, to turn
> them into messages people can read, to decide where an error stops being a
> value and becomes a report, and to log what happened without touching the screen.
> **You'll build** typed errors across Drift's domain, a wallet, buying and
> selling at base prices, readable error messages in the UI, and a log file.
> **Time:** about 5–7 hours.

---

## 1. Where we are

Chapter 3 gave you `Result` and `?`. Drift already returns
`Result<_, CargoError>` and friends, but the UI prints them with `{:?}`:

```text
Error: Cargo(NotEnoughSpace { required: 48, available: 7 })
```

That's a developer's view of the error. By the end of this chapter, it reads:

```text
Error: could not buy 48 Ore: not enough hold space: need 96t, 7t free
```

This message has three layers: what we were doing, which step failed, and
the detail. Each layer comes from a different part of the code, and none of
them knows about the others. This chapter covers how that works.

| | Java | Go | Rust |
|-|------|----|------|
| an error is | an exception object | a value implementing `error` | a value of any type, usually an enum |
| the message | `getMessage()` | `Error() string` | `Display` |
| the cause | `getCause()` | `errors.Unwrap` / `%w` | `Error::source()` |
| "is it this kind?" | `catch (FooException e)` | `errors.Is` / `errors.As` | `match` on the enum, or `downcast_ref` |
| propagate | implicit (unchecked) or `throws` | `if err != nil { return err }` | `?` |
| add context | wrap in a new exception | `fmt.Errorf("doing x: %w", err)` | a wrapping variant, or anyhow's `.context()` |

## 2. Anatomy of an error type

A proper error type has three parts:

```rust
#[derive(Debug)]                       // 1. for developers: logs, unwrap panics
pub enum CargoError { NotEnoughSpace { required: u32, available: u32 }, /* ... */ }

impl fmt::Display for CargoError {     // 2. for users: the message
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CargoError::NotEnoughSpace { required, available } =>
                write!(f, "not enough hold space: need {required}t, {available}t free"),
            /* ... */
        }
    }
}

impl std::error::Error for CargoError {}   // 3. "I am an error", with an optional cause via source()
```

`Error` requires `Debug + Display`, and has one method worth knowing:

```rust
fn source(&self) -> Option<&(dyn Error + 'static)>   // the underlying cause, if any
```

Three message conventions (they're the standard library's, too):

1. **Lowercase, no trailing period.** Messages get joined: `could not buy 48 Ore: not enough hold space`.
2. **Say what went wrong, with the numbers.** "not enough space" helps less than "need 96t, 7t free".
3. **Don't include your `source`'s message in your own.** A report walks
   the chain and prints each layer. If a layer repeats its cause, the
   report says it twice.

Drill 1 writes all of this by hand once, so you know what the derive generates.

## 3. Designing error enums

The question to ask: **what will the caller do differently?** Each variant
should be a case that someone might handle differently. Data goes in fields,
not in formatted strings.

```rust
// Good: callers can match, and the UI can choose its own wording.
pub enum TradeError {
    Transfer(TransferError),   // the goods side failed
    Wallet(WalletError),       // the money side failed
    PriceOverflow,
}

// Bad: the only thing a caller can do with this is print it.
pub struct TradeError(String);
```

Some guidelines:

- **One enum per area, not one for the whole crate.** `CargoError` can only
  say what the hold can say. A single `DriftError` with 40 variants makes
  every function look like it can fail every way.
- **Wrap, don't flatten.** `TransferError::Cargo(CargoError)` keeps the
  structure, so a caller can match `Cargo(NotEnoughSpace { .. })` deep down.
- **Derive `Clone, Copy, PartialEq, Eq` when you can.** Tests compare errors
  with `assert_eq!`. (Errors that wrap `io::Error` can't, and that's fine.)
- **Errors should be `Send + Sync + 'static`**, so they can cross threads
  (Chapter 10) and go into `anyhow::Error`. Plain data gives you this for free.
- **`#[non_exhaustive]`** on a public enum makes downstream crates add a
  wildcard arm, so you can add variants later without a breaking change.
  Drift is one crate, so you don't need it.

## 4. `?` is a conversion

`expr?` on an `Err(e)` doesn't return `Err(e)`. It returns `Err(From::from(e))`.
So once `TransferError: From<CargoError>`:

```rust
fn load_from_market(...) -> Result<(), TransferError> {
    ship.cargo.load(commodity, quantity)?;          // CargoError -> TransferError, automatically
    system.market.remove_stock(commodity, quantity)?; // StockError -> TransferError
    Ok(())
}
```

**The tradeoff:** `From` only sees the inner error, so it can't add context
("which key was being parsed?"). Drill 3 makes you feel this. Rule of thumb:

| Situation | Use |
|-----------|-----|
| the inner error says everything, or the wrapper is "this came from the hold" | `#[from]` + `?` |
| the caller needs to know *what you were doing* (which file, which key, which trade) | a variant with fields + `#[source]`, built with `.map_err(\|source\| ...)` |

Drift uses both. `TransferError::Cargo` is a `#[from]`. `AppError::Buy { quantity, commodity, source }` is built with `map_err`.

`Box<dyn Error>` is the "any error" type, and `?` converts any error into
it (`impl<E: Error> From<E> for Box<dyn Error>`). A `&str` or `String`
converts too: `return Err("must be positive".into())`. It's fine for
small programs and tests, but you can't `match` on it.

## 5. `thiserror`: the derive for library errors

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TransferError {
    #[error("no ship {0}")]                 // Display, with {0} / {field} interpolation
    UnknownShip(ShipId),
    #[error(transparent)]                   // Display AND source() forwarded to the inner error
    Cargo(#[from] CargoError),              // #[from] = #[source] + impl From<CargoError>
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("could not buy {quantity} {commodity}")]   // context message...
    Buy {
        quantity: u32,
        commodity: Commodity,
        #[source] source: TradeError,                  // ...and the cause, as source()
    },
}
```

| Attribute | Means |
|-----------|-------|
| `#[error("...")]` | the `Display` message. Fields by name (`{required}`) or position (`{0}`). Format specs work: `{0:?}`, `{x:.2}`. |
| `#[source]` on a field | `source()` returns it |
| `#[from]` on a field | `#[source]`, plus a `From` impl. The variant must hold only that field (plus an optional backtrace). |
| `#[error(transparent)]` | forward `Display` and `source()` to the single field. This is for pure pass-through variants. |

**Transparent or context?** If the wrapper's message would add nothing
("transfer failed"), use `transparent`. If it adds something the inner
error can't know ("could not buy 48 Ore"), write the message and use
`#[source]`. Never do both: no `#[error("transfer failed: {0}")]` on a
`#[source]` field, because a report would print the cause twice.

thiserror only generates impls. It never shows up in your public API, so
switching it for hand-written impls later changes nothing for callers.

## 6. `anyhow`: the type for application errors

`thiserror` is for errors that callers match on. At the **top** of a
program, nobody matches: errors only get reported. That's anyhow's job.

```rust
use anyhow::{Context, Result, bail, ensure};

fn main() -> Result<()> {                                   // anyhow::Result<T> = Result<T, anyhow::Error>
    init_logging().context("could not set up logging")?;    // any error converts, with a message on top
    let save = fs::read_to_string(&path)
        .with_context(|| format!("could not read {path}"))?; // lazily built message
    ensure!(!save.is_empty(), "save file {path} is empty");  // early return with a message
    if version > 3 { bail!("unsupported save version {version}"); }
    Ok(())
}
```

- `anyhow::Error` holds *any* `Error + Send + Sync + 'static`. It's a
  smarter `Box<dyn Error>`: one pointer wide, with optional backtraces.
- `.context(..)` works on `Result` **and** `Option`.
- `{}` prints the outermost message. `{:#}` prints the whole chain on one
  line, and `{:?}` (what `main` uses on error) prints it on several lines,
  plus a backtrace if `RUST_BACKTRACE=1`.
- `err.downcast_ref::<ParseIntError>()` gets the original back when you
  really need it.

**Why the split?** A library that returns `anyhow::Error` forces every
caller to downcast to find out what happened, which is `catch (Exception e)`
all over again. A binary that defines a precise enum for every failure in
`main` is wasted ceremony. The common rule is: **thiserror in libraries
and domain code, anyhow in binaries and at the top.**

## 7. Error boundaries

An error boundary is where an error stops being a value you match on and
becomes a report: a log line, a message, an HTTP 500. Drift has two:

```text
 domain (thiserror enums)          app (AppError)                    boundary
 ─────────────────────────         ──────────────────────            ─────────────────────────────
 CargoError ──#[from]──▶           AppError::Buy {                   App::submit:
 StockError ──#[from]──▶ Transfer  ─▶ quantity, commodity,           log.push("Error: " + report(&e))
 WalletError ─#[from]──▶ Trade ──map_err──▶ source: TradeError }    tracing::warn!(error = ?e)
                                                                    main: anyhow, for I/O and setup
```

- **Below a boundary**, keep errors typed, because somebody might handle them.
- **At a boundary**, turn them into text **once**, using the whole chain.
  `drift::error::report` walks `source()` (drill 2 builds it).
- **Never at a boundary**: `unwrap`. In a TUI a panic leaves the terminal in
  raw mode. `ratatui::init()`'s panic hook rescues it, but the player still
  loses their game.

## 8. `panic!` vs `Result`

| | `Result` | `panic!` |
|-|----------|----------|
| for | expected failures: bad input, missing files, insufficient funds | **bugs**: a broken invariant, "can't happen" |
| caller can | handle it, retry, report it | nothing (it unwinds the thread) |
| Java analogy | checked exception | `AssertionError` / `IllegalStateException` |
| Go analogy | `error` return | `panic` |

`expect("why this can't fail")` documents an invariant:

```rust
self.player.spend(cost).expect("funds were checked before the transfer");
```

If that ever fires, the message points straight at the broken assumption.
A bare `unwrap()` in non-test code is a smell: it's either a bug waiting
for input, or an invariant missing its explanation.

**`#[must_use]`.** `Result` is `#[must_use]`, so ignoring one is a warning.
You can put the attribute on your own functions and types: for example a
`fn checked_add(...) -> Option<Credits>`, where ignoring the result is
almost certainly a bug. (`Option` itself isn't `#[must_use]`.)

## 9. Money and all-or-nothing

Chapter 2's transfers validated before they mutated. Money adds a second
resource, so `World::buy` has to check *both* before touching *either*:

```text
price = base_price × qty   (checked: overflow is an error)
wallet can pay?            (check only)
transfer goods             (already all-or-nothing)
take payment               (can't fail now: expect)
```

The trick is splitting "can I?" from "do it": `Player::check_can_spend`
validates and `spend` mutates. A database transaction gives you this for
free (Chapter 8). In memory, you build it yourself.

## 10. Logging with `tracing`

A TUI owns the terminal, so anything written to stdout breaks the screen.
Logs go to a file instead.

`tracing` is the standard for Rust logging and diagnostics. It's similar
to SLF4J (Java) and `slog` (Go): **libraries emit events**, and **the binary
decides where they go** by installing a *subscriber*.

```rust
// Anywhere in the library: emit events with structured fields.
tracing::info!(command = line, %message, "command succeeded");
tracing::warn!(command = line, error = ?err, "command failed");
//                              ^ % = record with Display   ? = record with Debug

// Once, in main: install a subscriber that writes to a file.
let file = File::create("drift.log")?;
tracing_subscriber::fmt().with_writer(Mutex::new(file)).with_ansi(false).init();
```

Then, in a second terminal: `tail -f drift.log`.

- Levels: `error!`, `warn!`, `info!`, `debug!`, `trace!`.
- Fields are structured key-value pairs, not formatted into the message, so
  tools can filter on them.
- *Spans* (`#[tracing::instrument]`, `info_span!`) give events context:
  "inside tick 42, processing ship 3". They're most useful with async
  (Chapter 8) and threads (Chapter 10).
- Filtering by `RUST_LOG=drift=debug` needs `tracing-subscriber`'s
  `env-filter` feature and `.with_env_filter(EnvFilter::from_default_env())`.
  It's optional.

Note the logging split in Drift: the **player** sees `report(&err)` (the
Display chain), while the **log file** gets `?err` (Debug: every field and
variant). The two have different audiences.

## 11. Pitfalls for Java and Go developers

- **Stringly-typed errors** (`Result<T, String>`) are Go's
  `errors.New("...")` habit. They're fine for a prototype, but callers can't
  match on them. Chapter 3's `execute` did this on purpose, and this chapter removes it.
- **One error enum for the whole crate** recreates `throws Exception`.
- **Printing the cause in your own message**, then also returning it as
  `source()`, makes reports repeat themselves.
- **`.map_err(|e| e.to_string())`** loses the type and the chain. Do it
  only at a boundary, and use `report` when you do.
- **`anyhow` in domain code** means callers can't handle specific cases.
- **`unwrap()` "because it can't fail"**: use `expect` and say why it can't.
- **Logging to stdout in a TUI.** Even one `println!` corrupts the screen.

## 12. Drills

```sh
cargo test -p ch04-drills --test d01_by_hand
cargo test -p ch04-drills --test d02_report
cargo test -p ch04-drills --test d03_from
cargo test -p ch04-drills --test d04_thiserror
cargo test -p ch04-drills --test d05_anyhow
```

| Drill | Practices |
|-------|-----------|
| d01 by hand | `Display`, `Error`, `source()` written by hand, and why Display leaves the cause out |
| d02 report | walking the `source()` chain with `successors` / `while let`, `downcast_ref` |
| d03 from | `From` impls, `?` converting automatically, `Box<dyn Error>`, the context tradeoff |
| d04 thiserror | `#[error]`, `#[source]`, `#[from]`, `transparent`. The compiler tells you where `#[from]` is missing. |
| d05 anyhow | `context` / `with_context` (on `Option` too), `bail!`, `ensure!`, `{:#}`, `chain()`, `downcast_ref` |

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The Book, chapter 9: <https://doc.rust-lang.org/book/ch09-00-error-handling.html>
- thiserror: <https://docs.rs/thiserror>, anyhow: <https://docs.rs/anyhow>
- tracing: <https://docs.rs/tracing>, and the subscriber docs at
  <https://docs.rs/tracing-subscriber>
- "Error Handling in Rust" by Andrew Gallant (BurntSushi), long but the
  classic: <https://blog.burntsushi.net/rust-error-handling/>
