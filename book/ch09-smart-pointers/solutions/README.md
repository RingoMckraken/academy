# Chapter 9 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch09-drills-solution`) | Every drill solved, with comments. |
| `drift/` (`drift-ref-ch09`) | Reference Drift at the end of Chapter 9. `cargo test -p ch09-milestone` runs the full ch01–ch09 suite against it. |

```sh
cargo test -p ch09-drills-solution
cargo test -p ch09-milestone
cargo run -p drift-ref-ch09 -- book/ch09-smart-pointers/solutions/drift/assets/default.galaxy
```

## The reference design, in brief

```text
src/routing.rs               Route, lane_length()
src/routing/rc_graph.rs      RcGraph: Rc<Node> + Weak lanes + RefCell (kept for comparison)
src/routing/index_graph.rs   IndexGraph: Vecs and indices (used by World)
src/domain/world.rs          lane_graph: OnceLock<IndexGraph>; route(); travel() -> Journey
src/domain/ship.rs           Ship::route: VecDeque<SystemId>
src/store/migrations.rs      migration 4: ship_routes
assets/default.galaxy        7 systems, 10 lanes
```

## Points worth comparing

- **`IndexGraph` is kept**, and the comment at its top says why: it's
  `Send + Sync`, Dijkstra wants indices anyway, and there are no
  upgrades or runtime borrow checks. `RcGraph` can't even be stored in
  `World`.
- **The cache is a `OnceLock`**, reset by assigning a fresh one in every
  `&mut` method that could change systems or lanes. Simple, but it
  over-invalidates (`system_mut` for a trade resets it). Did you track
  "dirty" more precisely?
- **`hop_ticks` is a free function** over `&BTreeMap<SystemId, StarSystem>`,
  so `advance` can call it while iterating `self.ships.values_mut()`.
- **`travel` vs `send_ship`.** `send_ship` stays as the single-hop
  primitive (Chapter 3's tests use it directly). `travel` plans a route
  and uses `send_ship` for the first hop.
- **The ship stores the stops still to come**, not the whole route, so
  `advance` just pops the front. The ships panel shows the last one.
