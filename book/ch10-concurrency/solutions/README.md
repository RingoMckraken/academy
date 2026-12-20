# Chapter 10 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch10-drills-solution`) | Every drill solved, with comments. |
| `drift/` (`drift-ref-ch10`) | Reference Drift at the end of Chapter 10. `cargo test -p ch10-milestone` runs the full ch01–ch10 suite against it. |

```sh
cargo test -p ch10-drills-solution
cargo test -p ch10-milestone
cargo run -p drift-ref-ch10
```

## The reference design, in brief

```text
src/orders.rs          apply(&mut World, ShipId, &Command) -> Applied; Command::changes_world()
src/sim.rs             Speed, SimConfig, Request, SimEvent, SimHandle (the actor's handle), Sim (the actor)
src/sim/persist.rs     the persist task: coalesces SaveJobs, retries trades after a failure
src/app.rs             Mode::{Local, Remote}; world: Arc<World>; take_requests(), on_event(), set_world()
src/domain/world.rs    #[derive(Clone)]; pricing: Arc<dyn PricingModel>
src/main.rs            multi-thread runtime, runtime.enter(), the polling UI loop, shutdown
```

## Points worth comparing

- **`Arc::make_mut` in local mode.** `App` holds an `Arc<World>` in both
  modes. Locally it's the only owner, so `make_mut` hands out `&mut World`
  without copying. Did you use an enum of `World`/`Arc<World>` instead?
- **Events carry text, not `AppError`.** `broadcast` needs `Clone`.
- **Arrivals are detected by comparing** "was travelling" before the
  tick with "is docked" after it. Intermediate stops on a multi-hop route
  don't count, because the ship departs again within the same tick.
- **`wait` in the sim** runs `self.tick()` in a loop rather than
  `orders::apply`, so arrivals during a wait are announced.
- **The UI loop never awaits.** `has_changed`, `try_recv` and
  `event::poll(FRAME)` all return promptly.
