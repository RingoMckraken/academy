# Chapter 8 milestone: saving the game

**Goal:** Drift keeps its game in `drift.db`. It saves after every
command, resumes where you left off, and keeps a ledger of every trade,
written in the same transaction as the snapshot.

Spec style: **behavioral**, as in Chapter 7. You design the store's API.
The tests reach it through the `adapter` module at the top of
`tests/ch08_persistence.rs`. Rewrite the adapter's bodies to call your
code, and leave the tests alone.

## Step 0: Dependencies and tests

Add to your `Cargo.toml`:

```toml
[dependencies]
libsql = { version = "0.10", default-features = false, features = ["core"] }
tokio = { version = "1", features = ["rt", "rt-multi-thread", "macros", "time", "sync"] }
```

The first build compiles SQLite from C source, so it takes a minute.

```sh
cp book/ch08-async/milestone/tests/*.rs tests/
```

No earlier test changed. Also add `drift.db` to your `.gitignore`.

## Step 1: Make `World` `Send`

The test `the_store_works_from_a_spawned_task` moves a `World` into a
`tokio::spawn`ed task. Try it before changing anything, and read the
error: something from Chapter 5 is in the way. README section 4 has the
fix. It's one line, and it's worth understanding why it's needed.

## Step 2: The schema and migrations

Write your schema as migrations (drill 5). It must hold everything a
`World` contains:

- tick, player name and credits, which pricing model is in use
- systems (id, name, position, economy) and their market stock
- lanes
- ships (id, name, class, location: docked *or* in transit with its
  progress) and their cargo
- price history, in order
- the trade ledger

Use constraints: `NOT NULL`, `CHECK` and foreign keys. At least one
test depends on the database refusing bad data.

Make it at least two migrations (say, the ledger added in a second one),
so your runner is exercised for real.

## Step 3: Save and load

- **Save** writes the whole world, replacing the previous save, and
  appends new trades to the ledger, **in one transaction**. If anything
  fails, nothing changes: not the snapshot, not the ledger (the test
  `a_failed_save_changes_nothing` checks this).
- **Load** returns the saved world, or nothing if there's no save yet.
- A loaded world must behave exactly like the original: the test advances
  both for ten ticks and compares them.

You'll need some new `World` API to restore state that's currently
private (the tick, price history). Keep it minimal.

## Step 4: The ledger

A trade record has: the tick, ship, system, commodity, buy or sell,
quantity and unit price. `App` records each successful trade. It doesn't
know about the database; it hands its trades over when asked (see
`take_app_trades` in the adapter).

## Step 5: Drift saves and resumes

- On startup: open `drift.db` (creating and migrating as needed). With a
  galaxy file argument, start a new game from it. Otherwise resume the
  saved game, or start the built-in galaxy if there isn't one. Save
  straight away.
- After every command: save the world and the new trades.
- On quit: save once more.
- A failed save shows an error in the log and the game continues.

`main` stays synchronous. Own a tokio runtime and `block_on` the store
calls (README section 3).

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run            # buy something, wait a few ticks, quit
cargo run            # it's all still there
sqlite3 drift.db "SELECT * FROM trades"   # if you have the sqlite3 CLI
```

## Hints (read only if stuck)

<details><summary>Restoring a ship in transit</summary>

`Ship::new` always creates a docked ship. Create it docked at the
`from` system, then overwrite `location`. In your table, store the two
shapes of `Location` as nullable columns, with a `CHECK` that exactly one
shape is present.
</details>

<details><summary>Restoring the pricing model</summary>

A trait object can't be saved directly. Save `pricing().name()` and map
it back to a model on load. An unknown name means the file is corrupt.
</details>

<details><summary>"cannot return value referencing local variable `rows`" when mapping rows</summary>

Map each `Row` into an owned value (`String`, not `&str`) inside the
loop. A `Row` borrows from the query's result set.
</details>

<details><summary>The 0-quantity trade is saved anyway</summary>

The database decides: a `CHECK (quantity > 0)` on the ledger makes the
insert fail, and because it's inside the save's transaction, the
snapshot written earlier in the same transaction rolls back too.
</details>

## Discussion questions for our session

1. Did you write a repository trait? What would a second implementation
   be? What would a test double gain you over `:memory:`?
2. Save rewrites the whole snapshot every command. Time it with
   `tracing` on `default.galaxy`. When would you switch to incremental
   updates, and what would make those harder to keep correct?
3. A save fails after the app handed over its trades. Those trades are
   now in neither the app nor the database. How would you fix that?
4. Starting a new game from a galaxy file keeps the old ledger. Should
   it? How would you model several saved games?
5. Which data does the schema protect with constraints that the Rust
   types don't already guarantee, and the other way round?
6. Where would `spawn_blocking` matter if the save got slow?
