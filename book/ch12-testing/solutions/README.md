# Chapter 12 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch12-drills-solution`) | Every drill solved, with comments, plus its committed snapshots and benchmark. |
| `drift/` (`drift-ref-ch12`) | Reference Drift at the end of Chapter 12. `cargo test -p ch12-milestone` runs the full ch01–ch12 suite against it. `cargo test -p drift-ref-ch12` runs its unit tests and its own snapshot tests (`tests/snapshots.rs`). |

```sh
cargo test -p ch12-drills-solution
cargo test -p ch12-milestone
cargo test -p drift-ref-ch12
cargo bench -p drift-ref-ch12 -- --quick
cargo bench -p ch12-drills-solution -- --quick
```

## The reference design, in brief

```text
src/command.rs         Display for Command and Quantity: the canonical text parse_command reads back
src/domain/world.rs    dump(): one line per fact, HashMap keys sorted;
                       trade_quote() prices a trade at the stock it leaves behind
src/scenario.rs        generate(seed, systems, ships): grid positions, a lane to the nearest earlier
                       system (so it's connected) plus a second one about a third of the time
src/journal.rs         Entry, Journal (record, set_end, to_text, parse), JournalError, ReplayError, replay()
src/app.rs             local mode records successful world-changing orders (not `wait`); journal() sets the end tick
tests/snapshots.rs     every screen and the help overlay with the plain theme; a golden journal and world dump
benches/advance.rs     advance() at 10 to 10,000 ships on a 200-system galaxy, and generate()
```

## Points worth comparing

- **`wait` isn't journaled.** Replay advances to each order's tick and
  then to `end`, so time is already in the record. That also means a
  journal from the live simulation would replay correctly even though
  its ticks come from a timer, not from `wait`.
- **`end <tick>` marks the end.** A journal cut short has no `end` line
  and fails to parse, rather than replaying a shorter game without
  complaint. (It doesn't catch a damaged line in the middle; a line that
  no longer parses does that.)
- **Divergence is an error.** Every recorded order succeeded when it was
  recorded, so one that fails on replay means the starting world or the
  rules are different. Skipping it would hide exactly the bug replay is
  for.
- **The pricing fix copies the system** (a name and a few arrays) to
  quote the after-trade price through the existing `PricingModel` trait.
  No pricing model had to change.
- **The trade dialog's preview is now an estimate** for large orders: it
  still shows `n × the current unit price`. The reference leaves it;
  it's discussion question 2.
- **The benchmark result:** on the reference machine a tick took about
  82 µs at 10, 100 and 1,000 ships, and about 110 µs at 10,000. Ships
  are nearly free; the cost is the 200 systems' markets and price
  history. Chapter 13 starts from there.
- **Snapshots trim trailing spaces** from each rendered line, so an
  editor that strips whitespace can't break them.
