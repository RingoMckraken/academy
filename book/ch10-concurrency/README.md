# Chapter 10: Concurrency

> **You'll learn** threads and scoped threads, how `Send` and `Sync` make
> thread-safety a compile-time property, shared state (`Arc`, `Mutex`,
> `RwLock`, atomics) versus message passing (std and tokio channels), the
> actor pattern, `select!` and cancellation, and fixed-timestep loops.
> **You'll build** a Drift whose simulation runs on its own task in real
> time, with pause, 1× and 4× speeds, while the UI stays responsive and a
> background task saves the game.
> **Time:** about 10 hours.

---

## 1. What Rust checks, and what it doesn't

In Java, thread-safety is a property you document (`@ThreadSafe`) and
hope people respect. In Go, the race detector finds some races at
runtime. In Rust, **data races are compile errors**, through two marker
traits the compiler implements for you:

- **`Send`**: a value of this type can be *moved* to another thread.
- **`Sync`**: a `&T` can be *shared* with another thread (`T: Sync` ⇔
  `&T: Send`).

A struct is `Send`/`Sync` when all its fields are. `Rc`, `Cell` and
`RefCell` are neither, so a type holding one can't cross threads, and
`thread::spawn` and `tokio::spawn` say so at compile time. You met this
in Chapter 8 (`PricingModel: Send + Sync`) and Chapter 9 (`OnceLock`
instead of `RefCell`).

What Rust **does not** prevent:

- **Deadlocks.** Two threads holding locks the other one wants. (Drill 2.)
- **Logic races.** Read a balance, decide, write it back, while someone
  else did the same. Each step was safe; the sequence wasn't. Hold the
  lock for the whole decision.
- **Leaks and starvation.** A forgotten `Sender` keeps a receiver waiting
  forever. (Drill 3.)

## 2. Threads

```rust
let handle = std::thread::spawn(move || expensive(data));   // data moved in
let result = handle.join().unwrap();                          // Err if it panicked
```

The closure must be `'static`: the thread might outlive the caller, so
it can't borrow the caller's locals. `std::thread::scope` lifts that
rule by guaranteeing every thread is joined before the scope ends:

```rust
std::thread::scope(|s| {
    for chunk in data.chunks(1000) {
        s.spawn(move || process(chunk));   // borrows `data`: fine
    }
}); // all joined here
```

A panic in a thread ends that thread only; `join` returns `Err`. Drill 1.

## 3. Shared state: `Arc` plus a lock

`Arc<T>` is `Rc` with an atomic counter, so it is `Send + Sync` when `T`
is. It gives shared, read-only access, so mutation needs a lock inside:

| Type | When |
|------|------|
| `Arc<Mutex<T>>` | Several threads change the data. One at a time. |
| `Arc<RwLock<T>>` | Many readers, occasional writers. |
| `AtomicU64`, `AtomicBool`, ... | A counter or flag. No lock at all. |

The data lives *inside* the `Mutex`: you can't reach it without
`lock()`, and the lock is released when the guard drops. Forgetting to
lock is impossible. Forgetting to *unlock* is too, unless you hold the
guard longer than you meant (keep guard scopes small, and never hold a
`std::sync::Mutex` guard across an `.await`, which is Chapter 8's puzzle 2).

**Poisoning.** If a thread panics while holding a `Mutex`, the data may
be half-updated, so later `lock()` calls return `Err`. Most code just
`.unwrap()`s (propagating the panic). `into_inner()` recovers it.

## 4. Message passing

Channels move values between threads. A sent value is **moved**, so the
sender can't touch it afterwards and nothing needs a lock.

| Channel | Shape | Typical use |
|---------|-------|-------------|
| `std::sync::mpsc::channel` | many → one, unbounded | work queues between threads |
| `std::sync::mpsc::sync_channel(n)` | many → one, bounded | backpressure |
| `tokio::sync::mpsc` | many → one, async (bounded or unbounded) | commands to a task |
| `tokio::sync::oneshot` | one value, once | a reply to one request |
| `tokio::sync::watch` | latest value only | current state, config |
| `tokio::sync::broadcast` | every receiver gets every message | events |

Two rules cover most bugs:

1. **A receiver's loop ends when every sender is dropped.** Drop the
   original after handing out clones.
2. **Unbounded means unbounded.** If the consumer can fall behind
   forever, use a bounded channel (the producer waits) or coalesce
   (Drift's persist task keeps only the newest world).

`broadcast` never blocks the sender. A receiver that falls more than its
capacity behind gets `Err(Lagged(n))`, saying how many it missed, and
then carries on from the oldest message still held. Decide what lagging
means for you: for Drift's UI, a missed tick event is harmless.

## 5. Shared state or messages?

| | `Arc<Mutex<T>>` | An actor (a task + channels) |
|-|-----------------|------------------------------|
| Who changes the data | anyone holding the `Arc` | only the actor |
| Consistency across several steps | hold the lock for all of them | each message is handled whole |
| Waiting | callers block on the lock | callers queue messages; replies via `oneshot` |
| Deadlocks | possible (lock order) | possible only through request cycles |
| Best for | small, short critical sections | state with rules and a life of its own |

Drift's world is the second kind: it ticks on its own, and commands must
apply between ticks, never during one. So the milestone makes the
simulation an **actor** (drill 4): one task owns the `World`, the UI
sends requests and receives snapshots and events.

## 6. `select!`, cancellation and timers

`tokio::select!` waits on several futures and runs the branch of the
first to finish. The others are **dropped**, which cancels them. That
makes `select!` the tool for "do this, unless that happens first":

```rust
loop {
    tokio::select! {
        _ = timer.tick(), if speed != Speed::Paused => self.tick(),
        message = inbox.recv() => match message {
            Some(m) => self.handle(m),
            None => break,   // every handle dropped
        },
    }
}
```

- **`if` preconditions** disable a branch: the paused sim doesn't even
  poll its timer.
- **Cancellation safety.** A branch's future may be dropped half-way, so
  it must not lose data when it is. `mpsc::Receiver::recv` and
  `Interval::tick` are cancel-safe; tokio's docs mark each method.
- **`interval` fires once immediately.** Use `interval_at(now + period,
  period)` when the first tick should come after one period.
- **Missed ticks.** If a tick runs late, `MissedTickBehavior` decides:
  `Burst` (catch up), `Delay` (shift the schedule), `Skip` (drop them).

## 7. Fixed timesteps

A game's simulation should advance in fixed steps, independent of frame
rate, so it behaves the same on every machine and in every test. The
**accumulator** pattern (drill 5) turns irregular real time into whole
steps, and caps the catch-up so a long stall can't spiral. Drift uses
the simpler async version: an `Interval` per speed with `Delay`. A
rendering loop running at 60 FPS uses the accumulator, and
`progress()` lets it draw *between* steps.

## 8. The milestone's shape

```text
                Request (mpsc)                    SaveJob (mpsc)
  UI thread ──────────────────▶  sim task  ──────────────────▶  persist task ──▶ Store
      ▲  ▲                         │    │                              │
      │  └──── Arc<World> (watch) ─┘    │                              │
      └─────── SimEvent (broadcast) ────┴──────────────────────────────┘
```

- The UI thread is still synchronous: each pass it takes the newest
  snapshot (`watch::Receiver::has_changed`), drains events
  (`broadcast::Receiver::try_recv`), draws, and waits up to one frame
  for a key (`crossterm::event::poll`). It never awaits.
- Snapshots are `Arc<World>`: the sim clones the world once per change
  and the UI shares it. That needed `World: Clone`, and *that* needed
  `Box<dyn PricingModel>` to become `Arc<dyn PricingModel>` (a boxed
  trait object can't be cloned, but a shared one can).
- The `App` keeps working on its own world when it's given one
  (`App::new`, used by every earlier test). In *remote* mode, it queues
  world-changing commands for `main` to send, the same way it already
  queues trades for `main` to save.

## 9. Pitfalls for Java and Go developers

- **Locking around the wrong scope.** The guard lives until the end of
  the block: `let x = m.lock().unwrap().value;` releases at once, while
  `let g = m.lock().unwrap();` holds it until `g` drops.
- **`std::sync::Mutex` across `.await`.** Use `tokio::sync::Mutex`, or
  better, restructure so no lock is held over an await.
- **Spawning without joining.** A `JoinHandle` dropped is a task you'll
  never hear from, including its panic. Keep handles you care about.
- **Blocking inside async.** A long CPU loop or a blocking file read in
  a task stalls every other task on that worker. Use
  `spawn_blocking` or a thread.
- **Expecting Go's unbuffered channels.** `tokio::mpsc::channel(n)` needs
  `n ≥ 1`. `oneshot` and `sync_channel(0)` are the rendezvous options.

## 10. Drills

```sh
cargo test -p ch10-drills --test d01_threads
cargo test -p ch10-drills --test d02_shared_state
cargo test -p ch10-drills --test d03_channels
cargo test -p ch10-drills --test d04_actor
cargo test -p ch10-drills --test d05_timestep
```

| Drill | Practices |
|-------|-----------|
| d01 threads | `spawn` with `move`, scoped threads over borrowed slices, panics as `Err`, ordered results |
| d02 shared state | atomics vs `Mutex` counters, a bank whose transfers deadlock until you fix the lock order, `RwLock`, poisoning |
| d03 channels | fan-in, a three-stage pipeline that shuts itself down, bounded backpressure, request/reply |
| d04 actor | a fuel depot task with `mpsc`, `oneshot`, `watch` and `broadcast`, including lag |
| d05 timestep | the accumulator with a spiral-of-death cap, a `select!` loop with cancellation, pause and speed |

The deadlock test in d02 has a timeout, so a deadlocking solution fails
after 10 seconds instead of hanging.

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The Book, chapter 16 (fearless concurrency):
  <https://doc.rust-lang.org/book/ch16-00-concurrency.html>
- Mara Bos, *Rust Atomics and Locks* (free online), for what's under
  `Mutex` and atomics: <https://marabos.nl/atomics/>
- Alice Ryhl, "Actors with Tokio", the pattern used in the milestone:
  <https://ryhl.io/blog/actors-with-tokio/>
- Glenn Fiedler, "Fix Your Timestep!":
  <https://gafferongames.com/post/fix_your_timestep/>
