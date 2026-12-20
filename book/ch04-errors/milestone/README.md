# Chapter 4 milestone: real errors, a wallet, and trading

**Goal:** Drift becomes a trading game. The player has money, `buy` and
`sell` replace `load` and `unload`, and every failure reaches the player as
a readable message, with the details going to a log file.

The spec is **mixed** from here on:
- **Exact** where tests pin it: type names, `From` conversions, `buy`/`sell`
  semantics, `Player`'s API, `error::report`'s format.
- **Yours to choose**: error *messages* (the tests only check they carry
  the important numbers and aren't `Debug` output), whether a wrapping
  variant is `transparent` or has its own context message, the shape of
  your app-level error type, and what you log.

## Step 0: Dependencies and the updated test suite

```sh
cargo add thiserror@2 anyhow@1 tracing@0.1 tracing-subscriber@0.3
cp book/ch04-errors/milestone/tests/*.rs tests/
echo "drift.log" >> .gitignore
```

`ch03_commands.rs` and `ch03_app.rs` are updated: `load`/`unload` became
`buy`/`sell`, and `Command::Load`/`Unload` became `Buy`/`Sell`. Rename them
in your code first. The compiler lists every place, and RustRover's
**Refactor → Rename** on the variant does most of it.

`cargo test -p ch04-milestone` runs the same suite against the reference.

## Step 1: Every error becomes a real error

Derive `thiserror::Error` on `CargoError`, `StockError`, `DepartError`,
`TransferError`, `TravelError` and `ParseError`. The tests require:

- each implements `std::error::Error + Send + Sync + 'static`
- `From` conversions, so `?` converts:
  - `TransferError: From<CargoError> + From<StockError>`
  - `TravelError: From<DepartError>`
  - (and `TradeError`'s, below)
- messages that carry the numbers: a `NotEnoughSpace { required: 48, available: 7 }`
  message contains `48` and `7`. Money is formatted with `Credits`'
  `Display` (`1,500 cr`).
- no `Debug` in messages: no `{`, and no variant names

Then go back through `World` and delete the `.map_err(TransferError::Cargo)`
calls. Plain `?` does it now.

`ParseError`'s messages replace whatever Chapter 3 code turned parse
errors into text (the reference had a `describe_parse_error` function).
Delete it when you're done, because the error now describes itself.

## Step 2: `drift::error::report`

```rust
// src/error.rs
pub fn report(err: &(dyn std::error::Error + 'static)) -> String
```

The error's message followed by each `source()`, joined with `": "`. Drill 2
is exactly this.

## Step 3: The player and their wallet

```rust
// in drift::domain
pub enum WalletError {                     // Debug, Clone, Copy, PartialEq, Eq, Error
    InsufficientFunds { needed: Credits, available: Credits },
    Overflow,
}

pub struct Player { /* private: name, credits */ }

impl Player {
    pub fn new(name: &str, credits: Credits) -> Player
    pub fn name(&self) -> &str
    pub fn credits(&self) -> Credits
    pub fn spend(&mut self, amount: Credits) -> Result<(), WalletError>  // fails: InsufficientFunds
    pub fn earn(&mut self, amount: Credits) -> Result<(), WalletError>   // fails: Overflow
}
```

A failed `spend` or `earn` changes nothing.

`World` owns one `Player`:
- `player(&self) -> &Player` and `player_mut(&mut self) -> &mut Player`
- `World::new()`'s player has `Credits::ZERO` (name it whatever you like)
- your `starter_world()` should give the player some money (the reference uses 1,000 cr)

## Step 4: Buying and selling

```rust
pub enum TradeError {                      // Debug, Clone, Copy, PartialEq, Eq, Error
    Transfer(TransferError),               // with From<TransferError>
    Wallet(WalletError),                   // with From<WalletError>
    PriceOverflow,                         // price × quantity doesn't fit in u64
}

impl World {
    /// Returns the total cost.
    pub fn buy(&mut self, ship: ShipId, commodity: Commodity, quantity: u32) -> Result<Credits, TradeError>
    /// Returns the revenue.
    pub fn sell(&mut self, ship: ShipId, commodity: Commodity, quantity: u32) -> Result<Credits, TradeError>
}
```

- The price is `commodity.base_price()` per unit. (Prices start moving in Chapter 6.)
- **All or nothing.** If either call returns `Err`, the wallet, the
  market and the hold are all exactly as before. The tests take a snapshot
  and compare.
- The errors come through unchanged: not enough stock is
  `Transfer(Stock(..))`, no space is `Transfer(Cargo(NotEnoughSpace ..))`,
  can't pay is `Wallet(InsufficientFunds ..)`, and a full wallet on `sell`
  is `Wallet(Overflow)`.
- Which check runs first when *several* would fail is up to you. The tests
  never trigger two at once.

You'll find you need to check the wallet *without* changing it, before the
goods move. How you expose that is a design choice: a
`can_spend(&self, ..) -> bool`, a `check_..` returning `Result`, or
something else.

## Step 5: The app reports errors properly

1. Replace `execute`'s `Result<String, String>` with an error type of your
   own design (the reference calls it `AppError`), using `thiserror`.
2. Commands: `buy <n|all> <commodity>` and `sell <n|all> <commodity>` call
   `World::buy`/`sell` on the selected ship.
   - `buy all` buys as much as the stock, the free space **and the
     player's money** allow.
   - `sell all` sells everything of that commodity aboard.
   - The success message includes the amount paid or received (`Bought 10 Food for 200 cr`).
3. Failed commands log **one line** starting with `Error`, built with
   `report`, so it includes the cause's details. No `{:?}` anywhere in
   player-facing text.
4. Show the player's money somewhere on screen, formatted with `Credits`'
   `Display`.

The test for "explain yourself" checks that, for example, buying 500 Food
when the market has 100 produces an error line containing both `500` and `100`.

## Step 6: Logging and `main`

- `main` returns `anyhow::Result<()>`, and uses `.context(..)` on setup steps that can fail.
- Install a `tracing_subscriber` that writes to `drift.log` (never stdout,
  because the TUI owns it).
- Emit at least: one event per command (success at `info`, failure at
  `warn` with the error's `Debug` form as a field), and startup/shutdown.

```sh
cargo run              # in one terminal
tail -f drift.log      # in another
```

## Acceptance

```sh
cargo test                                  # ch01–ch04, all green
cargo clippy --all-targets -- -D warnings
cargo run                                   # buy, sell, try to break it, watch drift.log
```

## Hints (read only if stuck)

<details><summary>"the trait bound `TransferError: From<CargoError>` is not satisfied"</summary>

`?` needs a `From` impl. Put `#[from]` on the field of the variant that
wraps `CargoError`: `Cargo(#[from] CargoError)`.
</details>

<details><summary>`#[from]` complains "not allowed with other fields"</summary>

A `#[from]` variant may hold only the source. For a variant with context
fields (`Buy { quantity, commodity, source }`), use `#[source]` and build
it with `.map_err(|source| AppError::Buy { quantity, commodity, source })`.
</details>

<details><summary>My error report says the cause twice</summary>

Your wrapper's `#[error("...")]` includes `{0}` or `{source}`, *and* the
field is a `#[source]`/`#[from]`, so `report` prints it again. Pick one:
`transparent`, or a message without the cause.
</details>

<details><summary>Where does `buy all`'s money limit go?</summary>

`credits.amount() / base_price.amount()` is how many units you can afford.
It's a `u64`, and `u32::try_from(..).unwrap_or(u32::MAX)` brings it down to
size. Then take the `min` of the three limits.
</details>

## Discussion questions for our session

1. `TradeError` has `Transfer` and `Wallet`, not a flat list of every
   failure. What does a caller gain from the nesting? What does it cost?
2. Your `AppError::Buy` holds `quantity` and `commodity`. `TradeError`
   doesn't. Why does the context belong at the app layer?
3. `World::buy` checks the wallet, moves goods, then charges with
   `expect`. What would make that `expect` fire? How does Chapter 8's
   database transaction change this design?
4. The player sees `report(&err)` and the log gets `{err:?}`. What
   information is in the log that you'd never show a player?
5. When is `anyhow` the *wrong* choice, even in a binary?
