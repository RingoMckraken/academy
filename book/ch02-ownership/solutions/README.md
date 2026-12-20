# Chapter 2 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch02-drills-solution`) | Every drill solved, with comments on *why*. Its `tests/` are copies of the exercise tests, pointed at this crate. `tests/d04_borrow_puzzles.rs` is the fixed puzzle file, with each fix annotated with its error code and the rule behind it. |
| `drift/` (`drift-ref-ch02`) | A reference Drift as of the end of Chapter 2. `cargo test -p ch02-milestone` runs the acceptance tests against it. |

```sh
cargo test -p ch02-drills-solution
cargo test -p ch02-milestone
cargo run  -p drift-ref-ch02
```

## Points worth comparing

- **`World::load_from_market`**: the reference solves the "two `&mut` at
  once" problem with a private associated function, `docked_pair`, that takes
  the two Vec fields separately. Other valid approaches: index-based (find
  both positions first, then borrow), or splitting the borrows inline. Which
  did you choose, and how does each one read?
- **Atomicity**: the reference validates the stock, then lets
  `CargoHold::load` validate and mutate in one call, then removes the stock,
  which by then can't fail. Did you get "nothing changes on error" another
  way? Chapter 8 does the same thing with a database transaction.
  Compare the two.
- **`CargoHold::load`** matches on `iter_mut().find(...)` and pushes in the
  `None` arm. Before Rust 2018's non-lexical lifetimes, that didn't compile.
  Can you explain why it's safe?
- **`Market`** uses `[u32; Commodity::COUNT]` and `Commodity::index()`. What
  would a `HashMap<Commodity, u32>` cost or gain here? (Chapter 6 measures it.)
