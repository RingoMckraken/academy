# Chapter 10 milestone: the simulation runs on its own

**Goal:** game time passes by itself. The simulation runs on its own
task at a fixed tick rate, the UI sends it commands and draws the
snapshots it publishes, a background task saves the game, and the
player can pause or run at 1× or 4×.

Spec style: **behavioral**. The tests use the `adapter` module at the
top of `tests/ch10_sim.rs`; rewrite its bodies to call your code.

## Step 0: Tests and dependencies

```sh
cp book/ch10-concurrency/milestone/tests/*.rs tests/
```

The new tests run on tokio's paused clock, which needs the `test-util`
feature, but only for tests. In `Cargo.toml`:

```toml
[dev-dependencies]
tokio = { version = "1", features = ["test-util"] }
```

Cargo merges these features into your existing `tokio` dependency when
building tests. No earlier test changed.

## Step 1: A world you can copy

The simulation will publish a copy of the world after every change. Make
`World: Clone`. The compiler will point at the one field that can't be
cloned. The README (section 8) explains the fix, but try first: what
would a clone of that field *mean*?

## Step 2: Separate "change the world" from "talk to the player"

Buy, sell, go and wait change the world. Help, routes, selecting a ship,
speed and quit don't. Pull the world-changing ones out of `App` into a
function the simulation can call too (something like
`apply(&mut World, ShipId, &Command)`). `App::new` must keep working
exactly as before, because every earlier test uses it.

## Step 3: The simulation actor

A task that owns the `World`, and a cloneable handle to talk to it.

- **Requests:** an order (a world-changing command for a ship) or a
  speed change. Orders apply between ticks, in the order sent.
- **Snapshots:** after every tick and every successful order, the latest
  world is published for anyone to read.
- **Events:** every tick, every arrival (a ship docking at the end of its
  trip), every order's outcome (the log message, or the error as text),
  speed changes, and saves.
- **Speed:** paused (no ticks at all), normal (one tick per period), fast
  (four per period). A speed change takes effect at once.
- **`wait n`** still works: it runs `n` ticks immediately, even when
  paused, and reports arrivals along the way.
- **Shutdown:** returns the final world, after the last save is written.
  If every handle is dropped instead, the task stops by itself, also
  saving first.

Drill 4 is this pattern in miniature.

## Step 4: Saving in the background

A second task owns the `Store`. The simulation hands it work and never
waits for the database.

- Save at least every 10 ticks of game time, and after every successful
  order.
- If several saves are waiting, write only the newest world, with all
  their trades.
- A failed save must not lose trades: keep them for the next attempt.
- Report saves (and failures) as events.

## Step 5: The UI loop

`main` starts a multi-threaded runtime, spawns the simulation, and runs
the UI loop on the main thread:

1. take the newest snapshot, if there is one
2. handle every waiting event (log replies, arrivals, save errors)
3. draw
4. wait up to one frame (~33 ms) for a key; handle it; send any requests

Nothing in the loop may wait on the simulation. A busy simulation must
never freeze the keyboard.

In remote mode, `App` doesn't hold a channel. It queues requests, and
`main` takes them and sends them, the same way `main` takes trades to
save in Chapter 8. That keeps `App` testable without a runtime.

Show the current speed somewhere on screen.

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run
```

In the game: `go` somewhere and watch the ship arrive with no `wait`.
`speed 4`, `pause`, `resume`. Quit, run again, and you're where you left
off.

## Hints (read only if stuck)

<details><summary>Which channel for what?</summary>

Requests: `mpsc` (many handles, one sim). Snapshots: `watch` (the UI only
ever wants the newest). Events: `broadcast` (`Clone` events, and a slow
listener must not block the sim). Shutdown reply: `oneshot`.
</details>

<details><summary>How does the paused sim avoid ticking?</summary>

A `select!` branch with a precondition: `_ = timer.tick(), if speed !=
Speed::Paused => ...`. Rebuild the timer when the speed changes, so the
first tick at the new speed is a full period away. Drill 5.
</details>

<details><summary>`tokio::spawn` panics: "must be called from the context of a Tokio runtime"</summary>

`main` isn't async, so there's no current runtime. `let _guard =
runtime.enter();` makes one current until the guard drops.
</details>

<details><summary>The shutdown test can't see my saves</summary>

Shutdown must make the final save *and wait for the persist task to
finish it*. Dropping the save channel's sender ends the persist task's
loop; then `await` its `JoinHandle`.
</details>

## Discussion questions for our session

1. Snapshots clone the whole world on every tick and order. At what
   galaxy size would that matter, and what would you do then? (Chapter
   13 measures.)
2. Events carry errors as `String`. What did that cost? What would it
   take to send the real `AppError`?
3. The persist task coalesces. What's the worst case for lost progress
   if Drift is killed (not quit)? Is that acceptable?
4. One test can't catch an implementation that forgets to *await* the
   persist task at shutdown. On a single-threaded runtime, the save
   always gets to run anyway. Why? What does that tell you about testing
   concurrent code, and what would catch it?
5. An order and a tick can't interleave, because the actor handles one
   message at a time. What bugs would `Arc<Mutex<World>>` have made
   possible here?
6. `broadcast` lets the UI miss events if it lags. Which events would
   you hate to miss? Would you move those to a different channel?
