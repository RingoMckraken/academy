# Chapter 3 milestone: commands, `Result`s, and the first screen

**Goal:** Drift becomes interactive. You type `load 10 food` or `go vega`,
and the screen shows what happened. Along the way, the Chapter 1 APIs that
returned `bool` grow real error types.

The spec is still **exact** for the testable parts (domain, parser, app
core). The screen layout is yours to design.

## Step 0: Dependencies and the updated test suite

```sh
cargo add ratatui@0.30
cp book/ch03-patterns/milestone/tests/*.rs tests/   # overwrites ch01/ch02 tests with updated versions
```

The updated `ch01_domain.rs` and `ch02_world.rs` expect `depart` to return a
`Result`, so they won't compile until you've done Step 1. That's how an API
change ripples through a real codebase: the compiler shows you every caller.

(To see what passing looks like first: `cargo test -p ch03-milestone` runs
the same tests against the reference.)

## Step 1: Domain changes

### `Ship::depart` returns a `Result`

```rust
pub enum DepartError { NotDocked, AlreadyThere, ZeroTicks }   // Debug, Clone, Copy, PartialEq, Eq

pub fn depart(&mut self, to: SystemId, ticks: u32) -> Result<(), DepartError>
```

Checks run **in this order**: not docked → `NotDocked`, then `to` is the
current system → `AlreadyThere`, then `ticks == 0` → `ZeroTicks`. Use
let-else for the first one.

Then fix every caller, including your `main.rs`. Don't silence the
`unused Result` warning with `let _ =` unless ignoring the error is really
what you mean.

### `Commodity::from_name`

`fn from_name(name: &str) -> Option<Commodity>`: case-insensitive, ignores
surrounding whitespace. Reuse `ALL` and `name()`.

### `World`: name lookup and travel

```rust
pub enum TravelError {                 // Debug, Clone, Copy, PartialEq, Eq
    UnknownShip(ShipId),
    UnknownSystem(SystemId),
    Depart(DepartError),
}

pub fn system_by_name(&self, name: &str) -> Option<&StarSystem>          // case-insensitive, trimmed
pub fn send_ship(&mut self, ship: ShipId, to: SystemId) -> Result<u32, TravelError>
```

`send_ship` works out the trip length, departs, and returns the number of ticks:

- ticks = `ceil(distance / speed)`, using `Coord::distance_to` and
  `ShipClass::speed`, **minimum 1**
- check order: ship exists → `UnknownShip`; destination exists →
  `UnknownSystem(to)`; ship in transit → `Depart(NotDocked)`; the system the
  ship is docked at exists → `UnknownSystem(that id)`; then `depart`'s own
  errors, wrapped in `TravelError::Depart`

Borrowing hint: do all the *immutable* lookups first (copying out the few
`Copy` values you need, such as speed, positions and location), and take
the `&mut Ship` last.

## Step 2: The command parser (`src/command.rs`, module `drift::command`)

```rust
pub enum Quantity { Exactly(u32), All }                       // Debug, Clone, Copy, PartialEq, Eq

pub enum Command {                                            // Debug, Clone, PartialEq, Eq
    Load { quantity: Quantity, commodity: Commodity },
    Unload { quantity: Quantity, commodity: Commodity },
    Go { destination: String },
    Wait { ticks: u32 },
    SelectShip(ShipId),
    Help,
    Quit,
}

pub enum ParseError {                                         // Debug, Clone, PartialEq, Eq
    Empty,
    UnknownCommand(String),                                   // the word as typed
    MissingArgument { command: &'static str, expected: &'static str },
    UnexpectedArgument { command: &'static str, found: String }, // the first extra word
    InvalidNumber(String),                                    // the text as typed
    UnknownCommodity(String),
}

pub fn parse_command(input: &str) -> Result<Command, ParseError>
```

The grammar (keywords case-insensitive, any whitespace between words):

| Input | Result |
|-------|--------|
| `load <qty> <commodity>`, `unload <qty> <commodity>` | `qty` is a positive number or `all`; commodity via `from_name` |
| `go <name...>` | the rest of the line, re-joined with single spaces (`go New   Terra` → `"New Terra"`). Case preserved. |
| `wait` / `wait <n>` | default 1; `n` must be ≥ 1 |
| `ship <id>` | any `u32` (0 is fine) |
| `help`, `quit`, `exit` | no arguments allowed |

The `expected` strings in `MissingArgument`: `"quantity"` and `"commodity"`
for load/unload, `"system name"` for go, and `"ship id"` for ship. For extra
arguments to `quit`/`exit`, `command` is `"quit"`. Zero and negative
numbers are `InvalidNumber` with the text as typed. The test file covers
every case, so read it.

**Use slice patterns.** Split into words, peel off the keyword with
`let [keyword, rest @ ..] = words.as_slice() else { ... }`, lowercase it, then
`match (keyword.as_str(), rest)` with one arm per shape: `("wait", [])`,
`("wait", [n])`, `("wait", [_, extra, ..])`, and so on. Pull the shared
`<qty> <commodity>` logic into a helper.

## Step 3: The app core (`src/app.rs`, module `drift::app`)

```rust
pub enum Action { Input(char), Backspace, Submit, Quit }      // Debug, Clone, Copy, PartialEq, Eq

pub fn action_for_key(key: KeyEvent) -> Option<Action>

pub struct App { /* private: world, selected ship, input line, log, should_quit */ }

impl App {
    pub fn new(world: World, selected: ShipId) -> App
    pub fn world(&self) -> &World
    pub fn selected_ship(&self) -> ShipId
    pub fn input(&self) -> &str
    pub fn log(&self) -> &[String]
    pub fn should_quit(&self) -> bool
    pub fn update(&mut self, action: Action)
}
```

`action_for_key` (key types from `ratatui::crossterm::event`): **presses
only**. Esc or Ctrl+C → `Quit`, Enter → `Submit`, Backspace → `Backspace`, a
character with no modifier or with Shift → `Input(c)`, anything else → `None`.

`update`:
- `Input`/`Backspace` edit the input line. Backspace on empty input does nothing.
- `Quit` sets `should_quit`.
- `Submit` takes the input (leaving it empty). If it's blank after trimming,
  do nothing. Otherwise push an echo of the command to the log, parse it,
  execute it, and push one result line.
  **Error lines must start with `"Error"`**. Otherwise the message is up to you.

Executing commands, always on the *selected* ship:

| Command | Effect |
|---------|--------|
| `Load { Exactly(n), c }` | `world.load_from_market` |
| `Load { All, c }` | as much as both the market stock and the free hold space allow |
| `Unload { Exactly(n), c }` / `{ All, c }` | `world.unload_to_market`, with All = everything aboard |
| `Go { destination }` | `system_by_name`, then `send_ship`. Unknown name is an error. |
| `Wait { ticks }` | `world.advance()` that many times |
| `SelectShip(id)` | change selection if the ship exists, otherwise error and keep the old one |
| `Help` | a line listing the commands |
| `Quit` | sets `should_quit` |

A neat shape for `submit`: `parse_command(line).map_err(..).and_then(|cmd| self.execute(cmd))`,
where `execute` returns `Result<String, String>`. Both sides are log
messages. Chapter 4 replaces the `String` error with a proper type and
`{:?}` with real messages. For now, `format!("{e:?}")` for domain errors is fine.

## Step 4: The view (`src/ui.rs`, module `drift::ui`)

```rust
pub fn render(app: &App, frame: &mut Frame)
```

Must show (the tests check these strings appear somewhere): every system
name, every ship name, the current input text, and the latest log line. It
must not panic on a tiny terminal (20×5).

Beyond that, design it yourself. Suggested layout:

```
┌ Systems · tick 4 ──────────────────┐┌ Ships ───────────────────────┐
│Sol  (0, 0) Industrial               ││▶ SHIP-0001 Kestrel            │
│  stock: Machinery:60 Water:200      ││    docked at Sol · hold 0/40t │
│Kepler (-4, 3) Agricultural          ││  SHIP-0002 Wren               │
│  ...                                ││    → Vega (3t) · hold 10/10t  │
└─────────────────────────────────────┘└───────────────────────────────┘
┌ Log ───────────────────────────────────────────────────────────────┐
│> load 10 machinery                                                  │
│Loaded 10 Machinery                                                  │
│Error: unknown command 'fly' (try `help`)                            │
└─────────────────────────────────────────────────────────────────────┘
┌ Command (Esc to quit) ─────────────────────────────────────────────┐
│> go vega_                                                           │
└─────────────────────────────────────────────────────────────────────┘
```

Keep each panel in its own small function (`render_systems`,
`render_ships`, ...). Chapter 5 turns them into reusable components, which
is much easier when they're already separate.

## Step 5: `main.rs` and a starter world

Move your hand-built galaxy into `src/scenario.rs` (`pub fn starter_world() -> World`).
Then `main` is just:

```rust
fn main() -> std::io::Result<()> {
    let mut app = App::new(scenario::starter_world(), ShipId(1));
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();             // before returning, even on error
    result
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
    // loop until app.should_quit(): draw, read an event, map it, update
}
```

## Acceptance

```sh
cargo test                                  # ch01–ch03, all green
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run                                   # play: load, go, wait, unload, select the other ship
```

## Hints (read only if stuck)

<details><summary>Lowercasing the keyword but reporting it "as typed"</summary>

`keyword.to_ascii_lowercase()` makes a new `String` for matching. Keep the
original `&str` for the `UnknownCommand` error.
</details>

<details><summary>"cannot borrow `*self` as mutable because it is also borrowed as immutable" in execute</summary>

You probably held a `&StarSystem` (from `system_by_name`) while calling
`send_ship(&mut self ...)`. Copy out what you need (`let to = system.id;`,
and the name as a `String` if you want it for the message), and let the
borrow end before the mutable call.
</details>

<details><summary>Where does the cursor go?</summary>

`frame.set_cursor_position((x, y))` with `x = area.x + 1 (border) + 2 ("> ") + input length`.
Clamp it inside the box so a very long input doesn't put it off-screen.
</details>

## Discussion questions for our session

1. `depart` changed from `bool` to `Result`, and the compiler found every
   call site. What would the same change have cost in Java (unchecked
   exception?) or Go (a new error return)?
2. `ParseError::MissingArgument` uses `&'static str` fields, but
   `UnknownCommand` uses `String`. Why can one be static and not the other?
3. `render` takes `&App`. What design would the borrow checker *stop* you
   from writing if you tried to mutate inside `render`, and is that a good thing?
4. `execute` returns `Result<String, String>`. What's lost by making the
   error a `String`? Who can no longer react to specific errors?
5. Where would you add a "command history" (Up arrow recalls the previous
   command)? Which of Action / update / render changes?
