# Academy: learn Rust by building a terminal game

A hands-on Rust curriculum in 14 chapters. You learn the language by
writing one real program from an empty `main.rs`: **Drift**, a tick-based
space-trading game that runs in the terminal, with a
[ratatui](https://ratatui.rs) user interface and a local
[libsql](https://github.com/tursodatabase/libsql) (SQLite) database.

```text
 F2 Bridge │ F3 Map │ F4 Market │ F5 Fleet                     tick 85 · 4× · 1,000 cr
┌ Systems · tick 85 · scarcity pricing ──────┐┌ Ships · Captain · 1,000 cr ────────────┐
│Sol  (0, 0) Industrial                      ││▶ SHIP-0001 Kestrel                     │
│  stock: Water:64@14 Fuel:85@47 Machinery:… ││    docked at Sol · hold 0/40t          │
│Kepler  (-4, 3) Agricultural                ││  SHIP-0002 Wren                        │
│  stock: Food:750@11 Water:279@5            ││    docked at Kepler · hold 0/10t       │
```

By the end, Drift has an economy with supply and demand, a galaxy loaded
from its own file format, route planning across jump lanes, saved games
with migrations, a simulation running on its own task while the UI stays
responsive, a component-based UI with configurable keys, property and
snapshot tests, a measured performance pass, a command line, a config
file and optional remote sync.

## Who it's for

Programmers who already know another language well and want to become
productive in Rust: not "what is a loop", but "why won't the borrow
checker let me do this, and what's the Rust way instead". The
explanations compare Rust with Java and Go throughout, but they make
sense coming from any garbage-collected language. Most chapters
have a section on the pitfalls for people coming from those languages.

It's also a path towards game development. The later chapters cover
entity-component systems, data-oriented design, determinism and replay,
and the fixed-timestep loop, and the last chapter maps what you've built
onto the [Bevy](https://bevyengine.org) game engine.

## What's in the repository

```text
academy/
├── book/              the curriculum: start at book/README.md
│   └── chNN-topic/
│       ├── README.md      1. read: the concepts, with the reasons behind them
│       ├── drills/        2. practice: small exercises whose tests fail until solved
│       ├── milestone/     3. build: the next feature of Drift, with acceptance tests
│       └── solutions/     4. only if stuck: solved drills and a reference Drift
├── src/               your game: you write all of it
├── tests/             your copies of each chapter's acceptance tests
├── Cargo.toml         the game's package, and the workspace for everything in book/
└── LICENSE
```

The chapters:

| # | Chapter | Drift gains |
|---|---------|-------------|
| 1 | Foundations | domain types: money, ids, commodities, star systems, ships |
| 2 | Ownership | cargo holds, markets, a `World` with all-or-nothing transfers |
| 3 | Patterns, `Option`, `Result` | a command parser and the first ratatui screen |
| 4 | Error handling | an error hierarchy, buying and selling, logging to a file |
| 5 | Traits and generics | a seeded RNG, pricing strategies, the UI `Component` trait |
| 6 | Iterators, closures, collections | supply and demand, price history, a market screen with sparklines |
| 7 | Lifetimes | a zero-copy galaxy file parser with error messages that point at the mistake |
| 8 | Async and persistence | saved games in libsql, migrations, a trade ledger |
| 9 | Smart pointers | a jump-lane graph and route planning |
| 10 | Concurrency | the simulation on its own task, the UI talking to it through channels |
| 11 | Ratatui architecture | the full UI: screens, focus, dialogs, key bindings from a file |
| 12 | Testing in depth | property tests, snapshot tests, deterministic replay, benchmarks |
| 13 | Performance | macros, profiling, data-oriented storage, a tick that doesn't allocate |
| 14 | Going the extra mile | config files, a command line, JSON export, remote sync, release builds, Bevy |

Plan on roughly 5–12 hours per chapter; the estimate is at the top of each
chapter README.

## How to use it

### 1. Set up

You need:

- **Rust**, stable, installed with [rustup](https://rustup.rs). The
  project uses edition 2024, so Rust 1.85 or newer; it was built and
  tested on 1.100.
- **A C compiler**, because libsql compiles SQLite from source: Xcode's
  command-line tools on macOS (`xcode-select --install`), or
  `build-essential` (or your distribution's equivalent) on Linux.
- **An editor with rust-analyzer**, or RustRover. Every crate in `book/`
  is a workspace member, so the editor understands every file.

```sh
git clone <this repository's URL>
cd academy
cargo test -p ch01-drills --test d01_units    # builds, then most tests fail on todo!()
```

The first build takes a few minutes, because it builds every dependency.
After that, builds are incremental.

### 2. Start from an empty game

`src/` is where *your* Drift lives. If the copy you cloned already has
someone's game in `src/` or `tests/` (the author's, for example),
start fresh:

```sh
rm -rf src tests
mkdir src
printf 'fn main() {\n    println!("Hello, world!");\n}\n' > src/main.rs
```

Chapter 1's milestone renames the package in `Cargo.toml` from `academy`
to `drift`, because the tests import `drift::...`. If it's already
called `drift`, skip that step.

### 3. Work through each chapter

1. **Read** the chapter's `README.md`.
2. **Do the drills**, one at a time:
   ```sh
   cargo test -p ch01-drills --test d01_units
   ```
   Each drill is a file of `todo!()`s in `book/chNN-*/drills/src/`, with
   tests that fail until you fill them in. Everything compiles as
   delivered: if you see a compile error, it's in code you wrote.
3. **Build the milestone.** The milestone README describes the next
   feature of Drift. Copy the chapter's acceptance tests into your game
   and make them pass:
   ```sh
   cp book/ch01-foundations/milestone/tests/*.rs tests/
   cargo test
   cargo clippy --all-targets -- -D warnings
   ```
   The tests stay in `tests/` forever, so every earlier feature stays
   working as Drift grows.
4. **Review.** Each milestone ends with discussion questions, and each
   `solutions/README.md` lists design points worth comparing.

The specs get looser as you go. In chapters 1–3, every public signature
is given. In chapters 4–6, the core types are given and you design the
rest. From chapter 7 on, the spec describes what Drift must *do*, and
you design the API. The tests reach your code through a small `adapter`
module at the top of each test file, which you rewrite to call your
code.

### 4. When you're stuck

In this order:

1. Reread the relevant README section.
2. Open the hints at the end of the milestone README (they're collapsed,
   so you only see what you ask for).
3. Ask someone. The book talks about "sessions": it was written to be
   worked through with a reviewer, and a mentor, a study group or an AI
   assistant acting as a tutor all work. Ask for explanations and
   reviews of your code, not for the code itself, or you'll lose most
   of what the book can teach.
4. Only then, the solutions:
   ```sh
   cargo test -p ch01-drills-solution     # the solved drills
   cargo run  -p drift-ref-ch01           # the reference Drift as of that chapter
   ```

The reference Drift is one way to meet the spec, not the answer. From
chapter 7 on, your design will differ, and that's the point.

### Useful commands

```sh
cargo run                                    # your Drift
cargo test                                   # your Drift's tests
cargo test -p ch02-drills --test d03_slices  # one drill
cargo test -p ch02-milestone                 # a chapter's acceptance tests, against the reference
cargo run  -p drift-ref-ch02                 # the reference Drift at the end of chapter 2
```

Plain `cargo` commands at the root only build your game. Everything in
`book/` builds only when you name it with `-p`.

## Contributing

Found a mistake, an unclear explanation, or a drill that's busywork or
a wall? Issues and pull requests are welcome. One rule for changes to
`book/`: nothing may show an error in an editor at checkout. Every file
must compile as delivered (drill tests fail at runtime, not compile
time), all solutions must pass, and the workspace must be clean under
`cargo clippy --workspace --all-targets`.

## License

Copyright (C) 2026 Patrick Parkins

This program is free software: you can redistribute it and/or modify it
under the terms of the GNU General Public License as published by the
Free Software Foundation, either version 3 of the License, or (at your
option) any later version.

This program is distributed in the hope that it will be useful, but
WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General
Public License for more details.

You should have received a copy of the GNU General Public License along
with this program. If not, see <https://www.gnu.org/licenses/>. The full
text is in [LICENSE](LICENSE).
