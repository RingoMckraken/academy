# Chapter 13 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch13-drills-solution`) | Every drill solved, with comments, plus drill 3's benchmark. |
| `drift/` (`drift-ref-ch13`) | Reference Drift at the end of Chapter 13. `cargo test -p ch13-milestone` runs the full ch01–ch13 suite against it. `cargo test -p drift-ref-ch13` runs its unit tests and the Chapter 12 snapshot tests, whose snapshot files are unchanged. |

```sh
cargo test -p ch13-drills-solution
cargo test -p ch13-milestone
cargo test -p drift-ref-ch13
cargo bench -p drift-ref-ch13 -- --quick
cargo bench -p ch13-drills-solution
```

## The reference design, in brief

```text
src/macros.rs          enum_all!: enum + ALL, COUNT, index(), name(), from_name(), Display; internal @unit/@label rules
src/domain/table.rs    Table<K, T>: keys column + rows column, sorted by key; binary-search lookup, append fast path
src/domain/world.rs    systems and ships in Tables; price_history as a Vec<[PriceHistory; Commodity::COUNT]>
                       parallel to the systems table; advance() in three passes; dump() keeps the Chapter 12 format
src/lib.rs             #![forbid(unsafe_code)]
benches/advance.rs     `advance` unchanged from Chapter 12; new `advance_scarcity` group with the game's pricing
```

## What the measurements showed

On the reference machine (numbers vary between machines; the ratios are
what matter):

| Benchmark | Chapter 12 | Chapter 13 |
|-----------|-----------:|-----------:|
| `advance/10` (fixed pricing) | 76 µs | 1.8 µs |
| `advance/10000` (fixed pricing) | 107 µs | 14 µs |
| `advance_scarcity/10` | 78 µs | 2.7 µs |
| `advance_scarcity/10000` | 108 µs | 15 µs |

To check where the Chapter 12 time went, the price-recording pass was
switched off in a scratch copy: the 10-ship tick fell from 78 µs to
0.49 µs. Recording prices was over 99% of the tick at small fleet
sizes. At 10,000 ships, moving ships cost about 29 µs walking a
`BTreeMap` and about 12 µs walking the sorted `Vec`.

Drill 3's movement step over a million ships: about 1.7 ms with AoS and
0.68 ms with SoA, consistently across runs.

## Points worth comparing

- **Two changes were made at once** (history storage and the tables),
  against this chapter's own advice. The "switch the pass off"
  experiment above is how the reference recovered which change mattered.
  Doing them one at a time would have told us directly.
- **The dump's history order is by commodity name**, as in Chapter 12,
  so the golden master passes untouched. A column in declaration order
  would have been simpler, and changing the format deliberately would
  have been fine too. Silently re-accepting the snapshot would not.
- **`price_history()` returns `None` for an empty history**, matching the
  map's "no entry yet", because Chapter 6's tests depend on it.
- **A replaced system keeps its history**, as the map version did. A new
  system inserted between existing ids gets a new history row at the
  same position: that's what `Inserted::New(row)` is for.
- **Ships stay one struct.** The remaining cost at 10,000 ships is
  loading whole `Ship` rows to read a location. Discussion question 1.
- **Drill 3's first benchmark was wrong.** It stepped with a real `dt`,
  so ships ran out of fuel over criterion's many repetitions and the
  results drifted between runs. The fixed version steps with a
  `black_box`ed zero, so every iteration does the same work.
- **In drill 1, the first `count!` recursed forever:** its `@unit`
  helper rule came after the catch-all rule that also matched it. The
  solution's comment explains the ordering rule.
