# Chapter 12 milestone: a test suite you can lean on

**Goal:** Drift becomes something you can change without fear. Commands
print as text that parses back. A world can dump itself as stable text,
and two worlds are the same game exactly when their dumps match. A
seeded generator makes galaxies of any size for tests and benchmarks. A
journal records every order, and replaying it reproduces a game exactly.
Property tests check the economy, cargo, routes, parsers and saving
against thousands of generated cases. Snapshot tests pin your screens,
and a benchmark records how fast a tick is today, so Chapter 13 has a
number to beat.

Spec style: **behavioral**. The tests use the `adapter` modules at the
top of `tests/ch12_replay.rs` and `tests/ch12_properties.rs`; rewrite
their bodies to call your code. The tests compare dumps only with each
other, never with fixed text, so the dump format is yours.

**Two requirements the tests can't check:** your own snapshot tests
(Step 6) and a saved benchmark baseline (Step 7).

## Step 0: Tests and tools

```sh
cp book/ch12-testing/milestone/tests/*.rs tests/
```

New dev-dependencies, in `Cargo.toml`:

```toml
[dev-dependencies]
tokio = { version = "1", features = ["test-util"] }
proptest = "1"
insta = "1"
criterion = "0.8"
```

and the snapshot reviewer, once:

```sh
cargo install cargo-insta
```

**One earlier test changed.** `tests/ch05_pricing.rs`,
`trades_use_the_worlds_model`, now compares a trade's cost with the
quote *after* the trade instead of before. Step 4 explains why: it's the
fix for a bug a property test finds.

Expect `ch12_*.rs` not to compile until you've rewritten the adapters
(`todo!()` bodies are fine to start with), and then expect a lot of red.
Work through the steps in order.

## Step 1: Commands as text

Implement `Display` for `Command` so that for every command,

```text
parse_command(&command.to_string()) == Ok(command)
```

This is the property `every_command_survives_its_own_text`. Its
strategy generates every variant, including `Quantity::All`, the full
`u32` range, and destinations of several words with mixed case and
digits. The printed form is the journal's format in Step 5, so make it
the one a player would type.

## Step 2: A world dump

A method that returns a `String` describing everything that makes a
world *this* world: the tick, the player, the pricing model, every
system and its stock, every lane, every ship with its location, route
and cargo, and the price history.

Rules:

- **Equal games, equal dumps.** Two worlds built separately in the same
  way must dump identically. Anything in a `HashMap` iterates in a
  different order in each, so sort it.
- **Different games, different dumps.** Any trade, departure, tick or
  ship selection that changed the world must change the dump.
- **Readable.** One line per thing, so a failing `assert_eq!` on two
  dumps shows a diff you can read.

## Step 3: Generated galaxies

`generate(seed, systems, ships)` builds a random world:

- exactly `systems` systems and `ships` ships;
- **the same world for the same arguments**, and a different one for a
  different seed;
- **connected**: a route exists between every pair of systems;
- something a game could use: unique names, varied economies, stock to
  trade, and a player who can afford something.

Use your `Rng` from Chapter 5 for every random choice, seeded from
`seed`. Never use the system clock or `HashMap` ordering.

Connectivity is the interesting requirement. One simple approach: give
each new system a lane to some system that's already placed, so it can't
be cut off. Then add a few extra lanes so there are loops and route
choices.

This is the world the route properties run on, so lanes, routes and
`has_lane` all get tested against hundreds of galaxy shapes here. If
your Chapter 9 pathfinding has a bug in some shape you never drew by
hand, this is where it shows.

## Step 4: Fix what the properties find

Run the property tests:

```sh
cargo test --test ch12_properties
```

Then read each failure's **minimal failing input**, and fix your code,
not the test.

In the reference, two things failed. The first was a test mistake (it
counted units where the hold counts tonnes). The second was a real bug
in Chapter 5's economy, found by `there_is_no_free_money`:

```text
minimal failing input: seed = 89, c = Water, n = 38
```

Buying 38 water made water scarce, so its price rose; selling the same
38 straight back then paid *more* than they'd cost. With enough cargo
space you could print money without leaving the station. The cause:
every unit of a trade was priced at the stock level *before* the trade.

The fix, which the changed `ch05_pricing.rs` test now pins down: **price
a trade at the stock level it leaves behind.** A buy of 38 pays the
(higher) price of the market with 38 fewer; selling them back pays the
(lower) price of the market with 38 more. Since prices never rise with
stock, a round trip can't make money.

Your own code may fail other properties too. Common ones:

- a parser that slices a `&str` at a byte index and panics on `é` or
  `🚀` (`the_parser_never_panics`, `garbage_never_panics`);
- `Display` that doesn't round-trip for some variant;
- a route that isn't symmetric, or a lane missing from a route.

Each is a bug a player could have hit. Proptest keeps the failing seeds
in `tests/*.proptest-regressions`; commit those files.

## Step 5: A journal and replay

In local mode (the `App` without a simulation thread, which is what the
tests use), record every order that **succeeded and changed the world**,
with the tick it happened at and the ship it was for. Then:

- `App` hands out its journal, as text in a format you design.
  Something like `at 6 ship 1: sell all water`, one order per line.
- Replaying a journal on a copy of the starting world produces a world
  with **the same dump** as the game's.
- Replaying it on a different world is an **error**, not a silently
  different result. So is a damaged journal: a half-written file, or an
  empty one.
- Time passing is part of the record. `wait 5` with no other orders
  must replay to the same tick.

Failed commands don't belong in the journal, and neither do commands
that don't change the world (`routes`, `help`).

The test that matters most is `every_game_replays_exactly`. It plays
random games of buys, sells, departures, waits and ship switches, then
replays each one. If any code path changes the world without recording
it, this test finds the game where that matters.

## Step 6: Your own snapshot tests

Write snapshot tests for your interface in `tests/snapshots.rs` (or in
your `ui` modules). At least:

- each screen, rendered to text with your no-color theme on a fixed size
  `TestBackend`, after a short scripted game;
- the help overlay;
- a **golden master**: a scripted game's final world dump.

Run them, then review with `cargo insta review`. **Read every snapshot
before you accept it.** Check the numbers on the market screen against
what you'd expect from the trades. Commit the `snapshots/` directory.

From now on, any change to a screen or to the rules shows up as a diff.
That's exactly what Chapter 13 needs, because it changes how the world
is stored while promising that nothing visible changes.

## Step 7: A benchmark baseline

Create `benches/advance.rs` measuring `World::advance` on generated
worlds of 10, 100, 1,000 and 10,000 ships (with most of them flying, so
a tick has work to do), plus how long `generate` takes. Declare it in
`Cargo.toml`:

```toml
[[bench]]
name = "advance"
harness = false
```

Use `iter_batched` with a fresh clone of the world as the setup, so only
`advance` is timed. Then:

```sh
cargo bench --bench advance -- --save-baseline ch12
```

Write the numbers down; Chapter 13 starts from them. (For a quick check
while you're writing the bench, add `--quick`.)

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo bench --bench advance -- --quick
cargo run
```

In the game: everything works as in Chapter 11. A large buy now costs
more per unit than a small one, and selling it straight back loses
money.

## Hints (read only if stuck)

<details><summary>Two identical worlds dump differently, but only sometimes</summary>

A `HashMap` iterates in an order that's randomized per map. Collect
the entries, sort them, then print. If a key type doesn't implement
`Ord` (`Commodity` might not), sort by something that does: its name or
its index in `Commodity::ALL`.
</details>

<details><summary>The round-trip property fails for <code>Go</code></summary>

Look at the shrunk destination. If your parser lowercases or trims the
name, or collapses spaces, `to_string` and `parse_command` disagree
about what the canonical form is. Decide which is right, and make the
other match. The destination is matched case-insensitively against
system names later, so the parser doesn't need to normalize it.
</details>

<details><summary>Replay diverges after a <code>wait</code></summary>

Either record `wait` as an order, or don't record it and let replay
advance to each order's tick (and to the journal's end) by itself. Not
both: then replay waits twice.
</details>

<details><summary>Replay of a damaged journal succeeds</summary>

A journal cut in half is still a valid prefix of orders. Make the format
say where it ends: a header line and a closing line (the reference uses
`end <tick>`), and treat a missing closing line as an error.
</details>

<details><summary>A property is slow</summary>

Lower its case count with `#![proptest_config(ProptestConfig::with_cases(32))]`
inside the `proptest!` block, and keep the generated sizes small. A
property that finds a bug in 32 cases usually finds it in the first 10.
</details>

<details><summary><code>cargo bench</code> says "running 0 tests" and measures nothing</summary>

`harness = false` is missing from the `[[bench]]` entry. Without it,
cargo builds the file with the built-in test harness, which supplies its
own `main` and ignores `criterion_main!`'s. It finds no `#[bench]`
functions, runs nothing, and reports success. A silent pass like this is
the worst kind of failure, which is why the acceptance step runs the
bench and expects to see timings.
</details>

## Discussion questions for our session

1. The journal is only recorded in local mode. In the real game, orders
   go to the simulation thread and ticks come from a timer. What would
   recording there take? Is the journal's "at tick T" enough when ticks
   are driven by wall-clock time, or does something else need recording?
2. The fix prices a trade at the stock it leaves behind, so the trade
   dialog's `n × unit price` preview is now only an estimate for large
   orders. What are the ways to show the real total (a domain function
   that prices a quantity, a price per possible quantity, a closure
   passed to the dialog)? Which keeps the dialog a plain component?
3. Post-trade pricing is one fix. Pricing each unit along the curve
   (unit 1 at the price for stock − 1, unit 2 at stock − 2, …) is
   another. What does each feel like to a player, and which would you
   rather test?
4. The dump compares whole worlds as text. When is that better than
   `#[derive(PartialEq)]` on `World`, and when worse? What would it take
   to make `World: PartialEq` (hint: `Arc<dyn PricingModel>`)?
5. Which of your properties would you have written as example tests if
   you hadn't had proptest? Which bug would those examples have missed?
6. A golden master fails whenever a rule changes, even on purpose. How
   do you keep it useful instead of something everyone re-accepts without
   reading?
7. Look at your benchmark numbers across fleet sizes. Is `advance`
   linear in ships? If 10 and 1,000 ships take nearly the same time,
   what's the tick actually spending its time on?
