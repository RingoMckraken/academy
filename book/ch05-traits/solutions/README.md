# Chapter 5 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch05-drills-solution`) | Every drill solved, with comments on why. |
| `drift/` (`drift-ref-ch05`) | Reference Drift at the end of Chapter 5. `cargo test -p ch05-milestone` runs the full ch01–ch05 suite against it. |

```sh
cargo test -p ch05-drills-solution
cargo test -p ch05-milestone
DRIFT_SEED=42 cargo run -p drift-ref-ch05
```

## The reference scarcity formula

```text
ratio = (reference_stock + 50) / (stock + 50), clamped to [0.5, 3.0]
mid   = base_price × ratio
buy   = round(mid × (1 + spread)),  sell = round(mid × (1 − spread)),  both at least 1
```

with `reference_stock = 100` and `spread = 0.05`. Chapter 6 makes stock
levels change every tick, so these prices start to move on their own.

## Points worth comparing

- **`World::buy` now looks up the ship's market *first*,** because the
  price depends on it. In Chapter 4, an unknown ship with no money got
  "not enough credits". Now it gets "no ship". Did your check order change
  too?
- **`Rng`'s default methods** use `% n`, which is very slightly biased.
  Did you do anything cleverer (rejection sampling, Lemire's method)? For a
  game, is it worth it?
- **`InputLine` stores `browsing: Option<usize>` and a `draft`.** Some
  solutions keep a single `history_index` with `len()` meaning "the
  draft". Which version makes the invalid states harder to reach?
- **`App::update` is now a router** of about ten lines. Compare it with your
  Chapter 3 `update`. Where did the editing logic go, and what can now be
  tested without an `App`?
