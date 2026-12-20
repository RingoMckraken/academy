# Chapter 4 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch04-drills-solution`) | Every drill solved, with comments on why. |
| `drift/` (`drift-ref-ch04`) | Reference Drift at the end of Chapter 4. `cargo test -p ch04-milestone` runs the full ch01–ch04 suite against it. |

```sh
cargo test -p ch04-drills-solution
cargo test -p ch04-milestone
cargo run  -p drift-ref-ch04        # writes drift.log in the current directory
```

## Points worth comparing

- **Transparent vs context.** The reference uses `#[error(transparent)]`
  for every domain wrapper (`TransferError::Cargo`, `TradeError::Wallet`,
  ...) and puts context only in `AppError`. Did you add context messages at
  the domain level? Read a full report from yours and from the reference:
  which reads better?
- **The wallet check.** The reference splits `Player` into
  `check_can_spend`/`check_can_earn` (validate) and `spend`/`earn`
  (mutate, re-validating). Another option is having `World::buy` compare
  `credits()` itself. Which keeps the rules in one place?
- **`buy`'s check order.** The reference checks price overflow, then funds,
  then the transfer. So a broke player buying from an unknown ship hears
  "not enough credits" rather than "no ship". Is that the right message?
  What order did you choose?
- **`AppError`.** It has a variant per command family, plus a few lookups.
  Could `Command::Go`'s "unknown system" live in `TravelError` instead? What
  would that change?
- **The `d02_report` lifetime error.** If you hit "lifetime may not live
  long enough" inside the `successors` closure, read the comment in the
  solution. It's a preview of Chapter 7.
