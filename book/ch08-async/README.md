# Chapter 8: Async and persistence with libsql

> **You'll learn** what `async`/`await` really compiles to, how it
> compares with goroutines and `CompletableFuture`, tokio's runtime and
> tasks, why `Send` bounds show up in async code, how not to block, and
> how to use an embedded SQL database: parameters, row mapping,
> transactions and migrations.
> **You'll build** save and load for the whole game, plus a trade ledger
> written in the same transaction as the snapshot it explains.
> **Time:** about 8–10 hours.

---

## 1. Why async, and why it's different here

You've written concurrent code three ways already:

| | Java | Go | Rust async |
|---|---|---|---|
| unit of work | thread (or virtual thread) / `CompletableFuture` | goroutine | **future**, run as a **task** |
| who schedules | the OS / the JVM | the Go runtime, built into every program | **a library** you choose: tokio |
| starts running | when submitted | when `go` runs | **only when polled** (awaited or spawned) |
| blocking call inside | fine (virtual threads) or wasteful | fine: the runtime parks the goroutine | **stalls every task on that thread** |
| cost per unit | KBs–MBs of stack | ~2 KB growable stack | exactly the size of its state machine, often bytes |

Rust has no built-in runtime. The language provides `async`/`await` and
the `Future` trait. A library provides the executor that runs futures.
Nearly everyone uses **tokio**.

## 2. What `async fn` compiles to

```rust
async fn fetch_price(system: &str) -> u32 {
    sleep(Duration::from_millis(100)).await;
    system.len() as u32 * 10
}
```

That function **does nothing when called**. It returns a value that
implements `Future<Output = u32>`: a state machine, roughly this enum:

```rust
enum FetchPrice<'a> {
    Start { system: &'a str },
    Sleeping { system: &'a str, sleep: Sleep },  // waiting at the .await
    Done,
}
```

An executor drives it by calling `poll`. Each `poll` runs until the next
`.await` that isn't ready, saves the local variables into the enum, and
returns `Pending`. When the timer fires, the executor polls again and the
function continues from where it stopped.

Three consequences you'll feel in this chapter:

1. **Futures are lazy.** Creating one runs nothing. Dropping one before
   it completes **cancels** it: its code just never runs again. That's how
   `timeout` and `select!` work.
2. **Locals that live across an `.await` become fields** of the state
   machine. If the future is sent to another thread, those fields must be
   `Send` (section 4).
3. **Recursion needs a box.** A future that contains itself would be
   infinitely large, so the recursive call goes through `Box::pin(..)`.

## 3. tokio: runtime, tasks, time

```rust
#[tokio::main]                      // builds a runtime and block_on's your main
async fn main() { .. }

#[tokio::test]                      // the same for a test (single-threaded)
async fn it_works() { .. }

let handle = tokio::spawn(async move { work().await });   // like `go work()`
let value = handle.await?;                                 // like a channel receive / join

futures::future::join_all(futures).await;   // await many, concurrently, no spawning
tokio::select! { a = f1 => .., b = f2 => .. }   // the first to finish wins
tokio::time::timeout(dur, f).await;         // Err(Elapsed) if too slow
```

**Concurrency without parallelism.** `join_all` on one thread runs three
100ms requests in 100ms total: while one waits, the others make
progress. No threads, no locks. `spawn` on a multi-threaded runtime adds
parallelism, and with it the `Send` requirements.

**Bridging from sync code.** A synchronous program can own a runtime and
call into async code with `block_on`:

```rust
let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
let world = runtime.block_on(store.load())?;
```

Drift does this. Its event loop blocks on `crossterm::event::read()`, so
making the whole loop async would only hide a blocking call inside the
runtime. Chapter 10 revisits this when the simulation gets its own thread.
(`block_on` panics if called from *inside* async code. Use `.await` there.)

## 4. `Send`, `'static`, and why spawned tasks are picky

```rust
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
```

- **`'static`**: the task may outlive the caller, so it can't borrow
  the caller's locals. Move owned data in with `async move`, or share it
  with `Arc`. This is Chapter 7's `thread::spawn` rule again.
- **`Send`**: the runtime may move the task to another thread at any
  `.await`. Every local alive across an `.await` must be `Send`.

The errors are long. Look for the note that says **which value** isn't
`Send` and **which `.await`** it's held across (abridged):

```text
error: future cannot be sent between threads safely
note: future is not `Send` as this value is used across an await
   |     let mut guard = fuel.lock().unwrap();
   |         --------- has type `MutexGuard<'_, u32>` which is not `Send`
   |     pause().await;
   |             ^^^^^ await occurs here, with `mut guard` maybe used later
```

Usual fixes: `Rc` → `Arc`; drop a `std::sync::MutexGuard` (in a block
scope) before awaiting; for trait objects, add `+ Send` (or make `Send` a
supertrait). The milestone hits the last one: Chapter 5's
`Box<dyn PricingModel>` makes `World` not `Send`.

**`std::sync::Mutex` or `tokio::sync::Mutex`?** Use std's (it's faster)
unless you must hold the lock across an `.await`. Then use tokio's, which
waits asynchronously instead of blocking the thread.

## 5. Don't block the runtime

An async runtime runs many tasks on a few threads. A task that blocks,
with `std::thread::sleep`, a CPU-heavy loop, or a synchronous file read,
blocks every other task scheduled on that thread. Go hides this from you;
Rust doesn't.

- CPU-heavy or blocking work goes to `tokio::task::spawn_blocking(|| ..)`,
  a separate thread pool for exactly this.
- Use the async versions: `tokio::time::sleep`, `tokio::fs`, an async
  database client.
- libsql's local database is async on the outside and does its SQLite work
  in short calls. That's fine for Drift's sizes.

## 6. libsql: SQLite, with an async API

libsql is a fork of SQLite. Locally it's an ordinary embedded database: a
single file, no server, no setup. (The same crate can talk to remote
Turso databases. Drift doesn't, so the workspace enables only the `core`
feature.)

```rust
let db = libsql::Builder::new_local("drift.db").build().await?;    // or ":memory:"
let conn = db.connect()?;
conn.execute("INSERT INTO ships (name, fuel) VALUES (?1, ?2)", libsql::params![name, fuel]).await?;
let mut rows = conn.query("SELECT id, name FROM ships WHERE fuel < ?1", [10]).await?;
while let Some(row) = rows.next().await? {
    let id: i64 = row.get(0)?;          // converts from the SQLite value; errors if it can't
    let name: String = row.get(1)?;
}
```

- **Parameters, always.** `?1`, `?2` and `params![..]`. Never `format!`
  values into SQL. Drill 4 tries an injection on you.
- **Types.** SQLite stores integers as `i64`. `u32` and `u64` convert on
  the way in and out, and a `u64` above `i64::MAX` is an error, not
  silent truncation. `Option<T>` maps to `NULL`. Enums are best stored as
  stable text names (`"HighTech"`), not as Debug output or ordinals.
- **Constraints are your second line of defence.** `NOT NULL`, `CHECK`,
  `UNIQUE` and `REFERENCES` make bad data impossible even if the Rust code
  has a bug. Foreign keys need `PRAGMA foreign_keys = ON` per connection
  (a SQLite quirk).
- **In-memory databases for tests.** `":memory:"` is a full SQLite
  database that vanishes when dropped. Every test gets its own: fast,
  isolated, nothing to clean up.

## 7. Transactions

```rust
let tx = conn.transaction().await?;   // BEGIN
tx.execute(..).await?;                // derefs to Connection: same methods
tx.execute(..).await?;
tx.commit().await?;                   // COMMIT
```

**If the transaction is dropped without `commit`, it rolls back.** So
every `?` between `transaction()` and `commit()` is an automatic,
all-or-nothing undo. That's Chapter 2's careful "check everything first,
then mutate" `transfer`, except the database does the bookkeeping, and
it survives a crash halfway through.

Outside a transaction, each statement commits on its own. A
multi-statement `execute_batch` that fails halfway leaves the first
half applied. Drill 5 shows exactly that.

## 8. Migrations

A save file outlives the version of Drift that wrote it. The schema is a
list of SQL scripts, compiled into the binary and **append-only**:

```rust
const MIGRATIONS: &[&str] = &[
    "CREATE TABLE ...;",          // 1
    "ALTER TABLE ... ADD ...;",   // 2
];
```

SQLite's `PRAGMA user_version` stores how many have run. On startup:
read it, run the rest, each in its own transaction together with its
version bump. Refuse a database whose version is *higher* than the list:
it was written by a newer Drift.

## 9. Repository trait or plain functions?

In Java you'd write a `GameRepository` interface and a JDBC implementation,
mostly so tests can mock it. In Go you might write plain functions taking
a `*sql.DB`. In Rust, either works, but consider:

- An **in-memory SQLite** is a better test double than a mock: it runs the
  real SQL, so a test can't pass against a mock that disagrees with the
  database.
- **Async functions in traits** work (`async fn` in traits is stable), but
  they can't be used as `dyn Trait`, and a public one triggers a lint
  because callers can't require its future to be `Send`. The fix,
  `fn save(..) -> impl Future<Output = ..> + Send`, is more ceremony.
- A trait earns its keep when there's a **second real implementation**
  (a remote store, a JSON export) or a caller that must not know about
  SQL at all.

The reference uses a concrete `Store` struct. Designing it is your call,
and it's the main topic for our review.

## 10. Drills

```sh
cargo test -p ch08-drills --test d01_futures
cargo test -p ch08-drills --test d02_tasks
cargo test -p ch08-drills --test d03_send_puzzles
cargo test -p ch08-drills --test d04_sql
cargo test -p ch08-drills --test d05_migrations
```

| Drill | Practices |
|-------|-----------|
| d01 futures | sequential vs `join_all`, `timeout`, `select!`, laziness, all on tokio's paused clock |
| d02 tasks | `spawn` and `JoinHandle`, `Arc<Mutex<_>>` across tasks, `spawn_blocking` |
| d03 send puzzles | `Rc` and `MutexGuard` across `.await`, borrowing in `spawn`, the missing `.await`, recursive async |
| d04 sql | schema, parameters, row mapping, injection, CHECK constraints, a transaction that undoes itself |
| d05 migrations | a `user_version` migration runner: idempotent, atomic per step, refuses newer databases |

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The tokio tutorial. Read "Spawning", "Shared state" and "Async in
  depth": <https://tokio.rs/tokio/tutorial>
- Async Book, "Under the hood": <https://rust-lang.github.io/async-book/>
- libsql crate docs: <https://docs.rs/libsql>
- SQLite's "Quirks" page (type affinity, foreign keys off by default):
  <https://www.sqlite.org/quirks.html>
