# Chapter 1 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches. Reading a solution before you've struggled with the
> problem is the fastest way to learn nothing.

Two crates. They're workspace members so the IDE can analyze them, but they
only build when you name them with `-p`:

| Path | What |
|------|------|
| `drills/` (`ch01-drills-solution`) | Every drill solved, with comments on *why*. Its `tests/` are copies of the exercise tests, pointed at this crate. |
| `drift/` (`drift-ref-ch01`) | A reference Drift as of the end of Chapter 1. `cargo test -p ch01-milestone` runs the acceptance tests against it. |

```sh
cargo test -p ch01-drills-solution
cargo test -p ch01-milestone
cargo run  -p drift-ref-ch01
```

## The reference Drift is *a* solution, not *the* solution

Your `src/` will differ from it, and that's fine as long as the acceptance
tests pass. Bring the differences to our sessions. "I did X, the reference
did Y, which is better?" is the most useful question you can ask.

Points worth comparing once you're done:

- **`Credits` Display**: walking the chars versus building the string in
  reverse versus recursion. Which allocates least? Does it matter?
- **`Commodity::mass_per_unit`** uses `_ => 1`. The README says to avoid
  catch-alls on your own enums. When is one acceptable? (Here, "most things
  weigh 1" is a real rule, not laziness. Do you agree?)
- **`ShipId` Display** uses `write!`, but `Commodity` Display uses
  `f.pad`. What's the observable difference? (Try `format!("{:>12}", id)`.)
