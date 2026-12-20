# Chapter 8 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches. Your store's design is expected to differ.

| Path | What |
|------|------|
| `drills/` (`ch08-drills-solution`) | Every drill solved. `tests/d03_send_puzzles.rs` has each puzzle fixed, with the message you should have seen and why. |
| `drift/` (`drift-ref-ch08`) | Reference Drift at the end of Chapter 8. `cargo test -p ch08-milestone` runs the full ch01–ch08 suite against it. |

```sh
cargo test -p ch08-drills-solution
cargo test -p ch08-milestone
cargo run -p drift-ref-ch08      # creates drift.db in the current directory
```

## The reference design, in brief

```text
src/store.rs              Store { conn, _db }: open, in_memory, save, load, trades
src/store/migrations.rs   MIGRATIONS (3 of them), migrate(), schema_version()
src/domain/trade.rs       TradeRecord, Side
src/app.rs                App records trades; take_trades(), notify()
src/main.rs               owns a current-thread runtime; autosave after each command
```

## Points worth comparing

- **`PricingModel: Debug + Send + Sync`.** One line in Chapter 5's
  trait made `World` `Send`. The alternative, `Box<dyn PricingModel +
  Send + Sync>` at the use site, works too. Which reads better, and which
  would a library author choose?
- **No repository trait.** `Store` is concrete and tested with
  `Store::in_memory()`. If you wrote a trait, how did you handle the
  `async fn` in it?
- **Save is delete-all, insert-all**, in one transaction: simple and
  obviously correct. The ledger is never deleted from.
- **`query_all(sql, |row| ..)`** keeps the async loop in one place, and
  every mapper is a plain closure using `?` on `row.get`. Did you find a
  different way to cut down the row-mapping boilerplate?
- **Corrupt data is an error, not a panic**: an unknown commodity name,
  cargo that doesn't fit the hold, a lane to an unknown system. The save
  file is input, and input can be wrong.
- **The app doesn't know about the database.** It collects `TradeRecord`s,
  and `main` decides when to persist them. The UI tests from Chapters 3–6
  didn't have to change at all.
