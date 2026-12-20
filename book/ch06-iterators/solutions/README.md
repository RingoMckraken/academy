# Chapter 6 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch06-drills-solution`) | Every drill solved, with comments on why. |
| `drift/` (`drift-ref-ch06`) | Reference Drift at the end of Chapter 6. `cargo test -p ch06-milestone` runs the full ch01–ch06 suite against it. |

```sh
cargo test -p ch06-drills-solution
cargo test -p ch06-milestone
DRIFT_SEED=42 cargo run -p drift-ref-ch06
```

## Points worth comparing

- **`RingBuffer`'s storage** is `[Option<T>; N]` with a `start` and `len`.
  Another common design keeps `head` (the next write slot) and derives the
  start. Which one made `push` and `get` simpler for you?
- **`World::record_prices`** reads `self.systems` and `self.pricing`
  while writing `self.price_history`, as three disjoint fields. Did you hit
  the borrow error from calling `self.quote(..)` there? How did you solve it?
- **`trade_ideas`** is one `flat_map` chain plus a `sort_by_key` with a
  `(Reverse(profit), commodity, to)` key. Compare it with a nested `for`
  loop pushing into a Vec. Which would you rather debug?
- **`sparkline`** scales with integer maths:
  `(v - low) * 7 / (high - low)`. Floating point works too. Did you
  handle `high == low` (division by zero) before or after it bit you?
- **The market panel** uses ratatui's `Table`. A cell can only hold
  text, so the sparkline is text too. ratatui also has a `Sparkline`
  widget that needs its own area. Which suits a table better?
