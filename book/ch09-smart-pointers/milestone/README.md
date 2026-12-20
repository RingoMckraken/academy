# Chapter 9 milestone: lanes and routes

**Goal:** ships travel only along jump lanes. `go Altair` from Kepler
plans the shortest route and the ship flies it hop by hop. You'll build
the lane graph twice and keep the one you can defend.

Spec style: **behavioral**. The tests use the `adapter` module at the
top of `tests/ch09_routes.rs`; rewrite its bodies to call your code.

## Step 0: Tests

```sh
cp book/ch09-smart-pointers/milestone/tests/*.rs tests/
```

No earlier test changed.

## Step 1: A bigger galaxy

Add at least three systems to `assets/default.galaxy`, and enough lanes
that some trips need several jumps and some have a choice of routes. A
test checks that every system can reach every other one.

**Lane length** is the distance between the two systems, rounded **up**
to a whole number (README section 7 explains why whole numbers).

## Step 2: The lane graph, with pointers

Build the graph as objects that point at each other: `Rc` nodes, `Weak`
links between them (lanes go both ways, so strong links would be
cycles), and `RefCell` where you need to add links after creating
nodes. Then run Dijkstra over it.

Expect it to feel awkward. Notice exactly where, because you'll need
that for Step 4.

## Step 3: The lane graph, with indices

Build it again as plain data: systems numbered `0..n`, an adjacency list
`Vec<Vec<(usize, u32)>>`, and a map from `SystemId` to index. Run the same
Dijkstra (drill 5).

Both versions are tested against the same cases and must agree.

## Step 4: Keep one

Pick the graph `World` will use for routing, and write a comment at the
top of it saying why. The other stays in the code for the tests and for
our review.

Then add the routing API to `World`. A route is the list of systems,
start and end included, plus its total distance. Asking for a route
from a system to itself gives that one system and distance 0. Unknown
or unreachable gives nothing.

If you cache the graph inside `World`:

- the cache must be rebuilt when systems or lanes change (a test checks), and
- `World` must stay `Send + Sync` (a test checks this too).

## Step 5: Multi-hop travel

- Travelling to a system plans a route and starts the first hop
  immediately. The ship remembers the stops still to come.
- When a ship arrives at an intermediate stop, `advance` sends it on to
  the next one in the same tick.
- No route means no departure, and the ship stays docked.
- **Open space:** a world with no lanes at all (like the hand-built test
  worlds in Chapters 1–8) keeps flying direct. That's what keeps the
  earlier tests passing. It's a deliberate compromise; we'll talk about it.
- The remaining stops must survive save and load. That's a new migration
  (Chapter 8): add one, don't edit the old ones.

## Step 6: The game

- `go <system>` uses the route planner. Its message shows the route.
- The ships panel shows where a ship on a multi-hop route is finally going.

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run -- assets/default.galaxy    # new game with the new galaxy
```

In the game, `go` somewhere three jumps away, then `wait` and watch the
ship hop.

## Hints (read only if stuck)

<details><summary>Dijkstra over the Rc graph: what do `best` and `previous` look like?</summary>

You can't index a `Vec` by node any more. Key them by `SystemId` in
`HashMap`s, and put `(cost, SystemId)` in the heap. Each step looks the
node up, borrows its lanes, and upgrades each `Weak`.
</details>

<details><summary>"cannot borrow `self.ships` as mutable because it is also borrowed as immutable" in `advance`</summary>

To start the next hop you need the ship (mutably) and two system
positions (read-only). Don't call `self.system(..)` inside the
`self.ships.values_mut()` loop: that borrows all of `self`. Read
`self.systems` (the field) directly, or pass it to a free function.
That's Chapter 2's disjoint-fields trick again.
</details>

<details><summary>Adding a cache made `World` stop being `Sync`</summary>

`RefCell` and `OnceCell` aren't `Sync`. `std::sync::OnceLock` is.
README section 6.
</details>

## Discussion questions for our session

1. Which graph did you keep, and what's the strongest argument against
   the one you dropped? Did the pointer version have *any* advantage?
2. Where did the pointer version need `upgrade()`, and what did you do
   with the `None` that "can't happen"?
3. Is "open space flies direct" the right compromise, or should those
   old test worlds get lanes? What would each choice cost?
4. Your cache is invalidated on every `system_mut`, even for a trade that
   doesn't move anything. Is that a problem? How would you measure it?
5. A ship's remaining route is stored on the ship. What happens if a
   lane is removed while a ship is on its way? (Drift can't remove lanes
   yet. What *should* happen?)
6. Routes minimise distance. A fast and a slow ship take the same route.
   When would that be wrong, and what would you weigh instead?
