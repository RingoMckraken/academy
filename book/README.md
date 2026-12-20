# The Drift Book

A hands-on Rust curriculum for an experienced engineer. You learn Rust by
building **Drift**, a terminal space-trading sim with a
[ratatui](https://ratatui.rs) UI and a local [libsql](https://github.com/tursodatabase/libsql)
database, from an empty `main.rs` to a concurrent, persistent, tested
application.

**You write all of the code in `src/`.** This book provides explanations,
drills with tests, milestone specs with acceptance tests, and reference
solutions for when you're truly stuck.

---

## How each chapter works

```
book/chNN-topic/
  README.md            1. Read: concepts, compared with Java/Go, with pitfalls
  drills/              2. Practice: small exercises with tests that fail until solved
  milestone/
    README.md          3. Build: the feature to add to Drift in src/
    tests/*.rs            acceptance tests you copy into Drift's tests/
  solutions/           4. Only if stuck: solved drills + a reference Drift snapshot
```

The loop:

1. **Read** the chapter README. Explanations focus on where Rust differs
   from what you know, not on what a `for` loop is.
2. **Drill.** Each drill is a module with `todo!()`s and a test file. Run
   one drill at a time:
   ```sh
   cargo test -p ch01-drills --test d01_units
   ```
3. **Build the milestone** in `src/`. Copy the chapter's acceptance tests
   into `tests/` and make them pass. They stay there forever as Drift's
   regression suite.
4. **Review.** Bring your code to a session. Each milestone ends with
   discussion questions, and the solutions READMEs list points worth
   comparing.

### How strict the specs are

| Chapters | Milestone spec style |
|----------|----------------------|
| 1–3 | **Exact**: every public signature is given, and the tests check them directly. You focus on *how*, not *what*. |
| 4–6 | **Mixed**: the core types are given, and you design the rest. Tests cover the given parts. |
| 7–14 | **Behavioral**: the spec describes what Drift must do, and you design the API. The tests reach your code only through a small `adapter` module at the top of each test file. You rewrite the adapter's function bodies to call your API, and the tests stay unchanged. We review the design together. |

### Ground rules

- Run `cargo clippy --all-targets -- -D warnings` and `cargo fmt` before
  calling anything done. Clippy is a second teacher.
- Every acceptance test from every earlier chapter must keep passing.
- Solutions are a last resort. If you're stuck, first reread the README
  section, then the hints in the milestone, then ask in a session, and only
  then open the solution.
- Treat `.clone()` as a decision, not a reflex (Chapter 2, section 9).

### Running things

```sh
cargo run                                   # Drift
cargo test                                  # Drift's tests (yours + acceptance)
cargo test -p ch02-drills --test d03_slices # one drill
cargo test -p ch02-milestone                # a chapter's acceptance tests, run against the reference Drift
cargo test -p ch02-drills-solution          # solved drills (only when stuck!)
cargo run  -p drift-ref-ch02                # the reference Drift at the end of a chapter
```

Every crate in `book/` is a workspace member, so the IDE understands every
file. Plain `cargo` commands at the root only touch Drift. Everything in
`book/` is opt-in with `-p`.

**Nothing in `book/` should show an error when you open it.** Every file
compiles as delivered, and drill tests fail at *runtime* (on `todo!()`)
until you solve them. Compile errors only appear in code you've written
or uncommented. If you ever see red you didn't cause, that's a bug in the
book. Tell me, and if RustRover seems out of date, try
*File → Invalidate Caches → Invalidate and Restart* first.

---

## Roadmap

| # | Chapter | Rust topics | Drift gains | Status |
|---|---------|-------------|-------------|--------|
| 1 | [Foundations](ch01-foundations/README.md) | Cargo, modules, visibility, numbers, structs, enums, derives, tests | Domain types: money, ids, commodities, systems, ships | ✅ written |
| 2 | [Ownership](ch02-ownership/README.md) | Moves, borrows, `String`/`&str`, slices, disjoint borrows, `mem::take` | Cargo holds, markets, `World`, atomic transfers | ✅ written |
| 3 | [Patterns, Option, Result & first screen](ch03-patterns/README.md) | Pattern matching in depth, `Option`/`Result` combinators, `?`, let-else | Command parser; `Result`-based APIs; **first ratatui screen** | ✅ written |
| 4 | [Error handling](ch04-errors/README.md) | Error design, `thiserror`/`anyhow`, `From` + `?`, error boundaries, `tracing` | Error hierarchy, player wallet and buying/selling, log to file | ✅ written |
| 5 | [Traits & generics](ch05-traits/README.md) | Traits, generics vs `dyn`, associated types, conversion traits, `impl Trait`, blanket impls | Seeded RNG trait, pricing strategies, **UI `Component` trait** | ✅ written |
| 6 | [Iterators, closures & collections](ch06-iterators/README.md) | `Iterator`, adapters, `Fn`/`FnMut`/`FnOnce`, `HashMap`/`BTreeMap`/`VecDeque`, entry API | Supply and demand economy, price history, market screen + sparklines | ✅ written |
| 7 | [Lifetimes](ch07-lifetimes/README.md) | Explicit lifetimes, elision, structs holding references, `'static`, zero-copy parsing | Galaxy definition file: tokenizer + parser with spanned errors | ✅ written |
| 8 | [Async & persistence](ch08-async/README.md) | `async`/`await`, tokio, `Send` futures, libsql, migrations, transactions, repositories | Save/load, trade ledger, persisted price history | ✅ written |
| 9 | [Smart pointers](ch09-smart-pointers/README.md) | `Box`, `Rc`/`Weak`, `RefCell`/`Cell`, why indices often win | Jump-lane graph, Dijkstra route planning, multi-hop voyages | ✅ written |
| 10 | [Concurrency](ch10-concurrency/README.md) | Threads, channels, `Send`/`Sync`, `Arc<Mutex>`, `tokio::select!`, shared state vs messages | Simulation runs on its own task, UI sends commands/receives snapshots, pause/speed | ✅ written |
| 11 | [Ratatui architecture](ch11-tui/README.md) | Layout, `Widget`/`StatefulWidget`, the Elm architecture, components and focus, keymaps as data, a merged event loop, theming, `TestBackend` | Full UI: tabs, galaxy map, market and fleet screens, trade dialog, help, `keys.conf`, `NO_COLOR` | ✅ written |
| 12 | [Testing in depth](ch12-testing/README.md) | Doc tests, fakes via traits, `proptest` and shrinking, `insta` snapshots, DB round-trip properties, deterministic replay, `criterion` | Command round-trip, world dumps, a seeded galaxy generator, a journal with exact replay, property tests, UI snapshots, a benchmark baseline | ✅ written |
| 13 | [Macros, performance & data-oriented design](ch13-performance/README.md) | `macro_rules!`, profiling, allocation, cache locality, AoS vs SoA, ECS, a tour of `unsafe` | `enum_all!` macro, dense id-sorted tables and a history column, a zero-allocation tick, a measured speedup with the golden master unchanged | ✅ written |
| 14 | [Going the extra mile](ch14-extra-mile/README.md) | `serde` and file types, layered config, `clap`, cargo features and `cfg`, libsql embedded replicas, release profiles, packaging, the fixed timestep and Bevy | `drift.toml`, a `clap` command line, a validated JSON export/import, optional remote sync behind a `sync` feature, a measured release profile | ✅ written |

---

## Chapter outlines

The plan for the chapters not yet written, open to revision. Written
chapters keep their outline here as a summary.

### 3. Pattern matching, `Option`, `Result`, and the first screen
- **Concepts:** patterns everywhere (`let`, function params, `match`,
  `if let`, `while let`, `let-else`); destructuring nested enums and
  structs; `@` bindings, guards, ranges, slice patterns (`[first, .., last]`,
  `["buy", qty, item]`); binding modes and `ref`; `Option`/`Result` as
  values (`map`, `and_then`, `ok_or`, `unwrap_or_else`, `filter`,
  `transpose`); `?` on `Option` and `Result`; when `unwrap`/`expect` are
  correct.
- **Drills:** slice-pattern tokenizer, combinator chains rewritten from
  nested `match` (and back), exhaustiveness puzzles, a small state machine.
- **Milestone (exact):** a `Command` enum and `parse_command(&str) ->
  Result<Command, ParseError>` (`buy 10 ore`, `sell all food`, `go vega`,
  `wait 3`, `help`); `Ship::depart` returns `Result<(), DepartError>`.
  **First ratatui screen:** an `App` state struct, pure
  `update(&mut App, Action)`, `view(&App, &mut Frame)`, systems/ships
  panels, a command line, `q` to quit. Built in the shape that Chapter 11
  grows into, and testable without a terminal.

### 4. Error handling
- **Concepts:** errors as values versus exceptions and `if err != nil`;
  designing error enums (what callers can act on); `std::error::Error`,
  `Display`, `source()` chains; `thiserror` for libraries and `anyhow` for
  binaries, and why that split exists; `From` + `?` for conversions; error
  boundaries; `panic!` versus `Result`; `#[must_use]`; `tracing` for
  observability (a TUI owns stdout, so logs go to a file).
- **Milestone (mixed):** refactor `TransferError`/`CargoError`/`StockError`
  with `thiserror` and `From`; add `Player` with a `Credits` wallet; `buy`
  and `sell` at base prices with all-or-nothing semantics; errors surface
  as user-facing messages in the UI log; `tracing` to `drift.log`.

### 5. Traits and generics
- **Concepts:** traits versus Java interfaces and Go interfaces (explicit
  impls, coherence, the orphan rule); generics and monomorphization versus
  `dyn Trait` and vtables, and when each fits; associated types versus
  generic parameters; default methods; supertraits; blanket impls;
  `From`/`Into`/`AsRef`/`TryFrom`; operator traits (`Add` for `Credits`?
  Should it be?); `impl Trait` in argument and return position; object
  safety.
- **Milestone (mixed):** an `Rng` trait with a deterministic, seedable
  implementation (reproducible games and tests); a `PricingModel` trait
  with two strategies; `impl Into<String>` constructors. **UI:** the
  `Component` trait (`handle_event -> Option<Action>`, `render`), with the
  Chapter 3 panels refactored into components.

### 6. Iterators, closures and collections
- **Concepts:** the `Iterator` trait and laziness; adapters versus Java
  streams; `collect` into anything (`FromIterator`); `Fn`/`FnMut`/`FnOnce`
  and captures; `move` closures; `HashMap`/`BTreeMap`/`HashSet`/`VecDeque`/
  `BinaryHeap`; the entry API; writing your own iterator; iterator
  performance (zero-cost, bounds-check elision).
- **Milestone (mixed):** the economy: each `Economy` produces and consumes
  commodities per tick; prices respond to supply and demand; price history
  in a ring buffer; `World` storage moves to maps keyed by id (with a
  measured justification). **UI:** a market table with sparklines.

### 7. Lifetimes
- **Concepts:** what a lifetime *is* (a region of code, not a duration);
  the elision rules made explicit; `'a` in functions, structs and impls;
  `'static` (and why `T: 'static` doesn't mean "lives forever"); lifetime
  bounds; a taste of variance; reading lifetime errors; when to stop
  fighting and own the data.
- **Milestone (behavioral):** a `.galaxy` definition format (systems,
  positions, economies, starting stock, lanes) parsed by a zero-copy
  `Lexer<'src>` and `Parser<'src>` producing `Token<'src>`s, with spanned,
  human-friendly errors (`line 12, col 8: unknown economy "Agricultral" —
  did you mean "Agricultural"?`). Drift loads its galaxy from a file.

### 8. Async and persistence with libsql
- **Concepts:** `async`/`await` versus goroutines and `CompletableFuture`;
  futures are lazy state machines; executors and tokio; `Send` bounds and
  why they bite; blocking in async; libsql (local file): connections,
  parameters, row mapping, **transactions**; embedded migrations with a
  schema-version table; the repository pattern versus Go-style plain
  functions; in-memory databases for tests.
- **Milestone (behavioral):** save/load the full game; every trade in a
  `trades` ledger; price history persisted; buy/sell as a DB transaction
  (compare with Chapter 2's hand-rolled atomicity). You design the
  repository trait.

### 9. Smart pointers and interior mutability
- **Concepts:** `Box` (recursive types, trait objects, large values);
  `Rc`/`Weak` (shared ownership, cycles); `Cell`/`RefCell` (runtime-checked
  borrowing, and its panics); `Arc`/`Mutex`/`RwLock` preview; `Cow`; why
  game code prefers indices and arenas.
- **Milestone (behavioral):** jump lanes between systems; build the lane
  graph **twice**, once with `Rc<RefCell<Node>>` and once index-based, and
  keep the one you can defend; Dijkstra route planning with `BinaryHeap`;
  ships follow multi-hop routes.

### 10. Concurrency
- **Concepts:** threads and scoped threads; `Send`/`Sync` as compiler-checked
  thread-safety; channels (std, tokio `mpsc`/`broadcast`/`watch`); shared
  state with `Arc<Mutex<T>>` versus message passing; deadlocks Rust *can't*
  prevent; `tokio::select!`; cancellation; fixed-timestep loops.
- **Milestone (behavioral):** the simulation runs on its own task at a fixed
  tick rate. The UI sends commands and receives world snapshots and events.
  A persistence task writes batches. Pause/1×/4× speed controls.

### 11. Ratatui architecture
- **Concepts:** immediate-mode rendering; a component tree with **actions**
  (unidirectional data flow, like the Elm architecture or Redux); an
  event loop that merges terminal input, ticks and sim events; focus
  management; `StatefulWidget`; layout and constraints; theming; reusable
  widgets (selectable table, modal, text input with history, confirmation
  dialog); testing with `TestBackend` and snapshots.
- **Milestone (behavioral):** the full Drift UI: galaxy map (`Canvas`),
  market screen, fleet screen, trade dialog, event log, help overlay,
  configurable keybindings. Every component is unit-tested without a real
  terminal.

### 12. Testing in depth
- **Concepts:** unit/integration/doc test strategy; fakes via traits versus
  mocking crates; `proptest` (property-based tests and shrinking); `insta`
  snapshot tests; libsql integration tests; deterministic replay via the
  seeded RNG; `criterion` benchmarks; coverage with `cargo-llvm-cov`.
- **Milestone (behavioral):** property tests for economy and cargo
  invariants; a full-game deterministic replay test; UI snapshots; a
  benchmark baseline for `World::advance`.

### 13. Macros, performance and data-oriented design
- **Concepts:** `macro_rules!` (and when *not* to write a macro); how derive
  macros work (using, not writing, proc macros); profiling with
  `cargo flamegraph`; allocation awareness; cache locality and AoS versus
  SoA; ECS concepts (entities, components, systems); a guided tour of
  `unsafe`: what it permits, what it doesn't, and how to read it.
- **Milestone (behavioral):** an `enum_all!` macro that generates
  `ALL`/`COUNT`, answering a Chapter 1 discussion question; move the sim
  core to an ECS-style layout; profile and optimize a 10,000-ship tick
  against the Chapter 12 benchmark.

### 14. Going the extra mile
- `serde` and config files; `clap` CLI; libsql/Turso **embedded replicas**
  for remote sync; cargo features; release profiles and packaging
  (`cargo-dist`); a look at Bevy and what carries over from Drift (ECS,
  fixed timestep, determinism) into the game you want to build next.
