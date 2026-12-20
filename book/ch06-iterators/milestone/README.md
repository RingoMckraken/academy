# Chapter 6 milestone: a living economy

**Goal:** markets come alive. Every tick, each system's economy produces
some goods and consumes others, prices drift with supply, the last 32
prices are kept for charting, and the game can suggest profitable routes.

Strictness is **mixed**. The `RingBuffer` API, method names and the
`routes` command are exact. Production and consumption rates are yours:
the tests read your tables back.

## Step 0: The updated test suite

```sh
cp book/ch06-iterators/milestone/tests/*.rs tests/
```

No earlier test changed. `ch06_measure.rs` is an optional experiment
marked `#[ignore]`, so plain `cargo test` skips it.

## Step 1: `drift::ring_buffer::RingBuffer<T, const N: usize>`

A fixed-capacity buffer of the last `N` values pushed. Write it from
scratch, including its iterator. No `VecDeque` underneath: the point is
writing a collection yourself.

```rust
impl<T, const N: usize> RingBuffer<T, N> {
    pub fn new() -> Self
    pub fn capacity(&self) -> usize           // N
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn is_full(&self) -> bool
    pub fn push(&mut self, value: T) -> Option<T>   // when full: evicts and returns the oldest
    pub fn oldest(&self) -> Option<&T>
    pub fn latest(&self) -> Option<&T>
    pub fn iter(&self) -> /* your iterator type */  // oldest first
}
```

Requirements the tests check:

- `iter()` yields `&T` oldest to newest, supports `.rev()`, `.next_back()`
  and `.len()` (that's `DoubleEndedIterator` + `ExactSizeIterator`)
- `for x in &ring` works (`IntoIterator for &RingBuffer`)
- `.collect::<RingBuffer<T, N>>()` works and keeps the **last** N (`FromIterator`)
- it works for non-`Copy` types such as `String`

Hint for the storage: `[Option<T>; N]` plus a start index and a length.
`std::array::from_fn(|_| None)` builds the array for any `T`.

## Step 2: Economies produce and consume

```rust
impl Economy {
    pub fn produces(self) -> &'static [(Commodity, u32)]   // added to the market each tick
    pub fn consumes(self) -> &'static [(Commodity, u32)]   // removed each tick, as much as is in stock
}
```

Choose your own rates. The rules:

- every economy produces or consumes *something*
- Agricultural produces Food, Mining produces Ore, Frontier consumes Food
- `World::advance` applies them to every system: **produce first, then
  consume**, and never consume more than is in stock

## Step 3: `World` storage becomes maps

- Systems and ships live in maps keyed by id. The tests require
  **iteration in id order**, so use a `BTreeMap` (or sort).
- `systems()` and `ships()` return iterators instead of slices. The
  existing tests use `.len()` and `for`, so return
  `impl ExactSizeIterator<Item = &StarSystem>`.
- `add_system`/`add_ship` with an existing id **replace** the old one.
- `docked_pair` (Chapter 2's two-mutable-borrows helper) needs updating
  for maps. The disjoint-fields trick still works.

Before you change it, run the timing experiment (README section 7), and
decide whether you agree with the change.

## Step 4: Price history

```rust
pub const PRICE_HISTORY_LEN: usize = 32;                    // in drift::domain
impl World {
    pub fn price_history(&self, system: SystemId, commodity: Commodity)
        -> Option<&RingBuffer<Credits, PRICE_HISTORY_LEN>>
}
```

- At the end of every `advance`, record the current **buy** price of
  every commodity at every system.
- `None` before the first `advance`, and for unknown systems.

Recording needs `self.pricing` and `self.systems` (reads) while writing
`self.price_history`. If `self.quote(..)` inside the loop gives you a
borrow error, README section 5 and Chapter 2's disjoint fields have the answer.

## Step 5: Trade ideas and the `routes` command

```rust
pub struct TradeIdea {                 // Debug, Clone, Copy, PartialEq, Eq; in drift::domain
    pub commodity: Commodity,
    pub to: SystemId,
    pub buy: Credits,                  // quote(from).buy
    pub sell: Credits,                 // quote(to).sell
    pub profit_per_unit: Credits,      // sell - buy, always > 0
}

impl World {
    pub fn trade_ideas(&self, from: SystemId) -> Vec<TradeIdea>
}
```

- Only commodities **in stock** at `from`, only to **other** systems, only
  **profitable** ones.
- Best profit first. Break ties however you like, but deterministically.
- An unknown `from` gives an empty Vec.

This is the chapter's showcase for iterator chains: commodities ×
destinations is a nested loop, which becomes `flat_map` + `filter_map` +
`collect` + a sort.

Then add a `routes` command (`Command::Routes`, no arguments) that logs
the top few ideas from the selected ship's system. It's an error if the
ship isn't docked.

## Step 6: The market panel

Add a market table for the selected ship's system (or its destination,
in transit): commodity, stock, buy, sell, and a price trend.

```rust
pub fn sparkline(values: &[u64], width: usize) -> String     // in drift::ui
```

- uses the **last** `width` values, one character each, from `▁▂▃▄▅▆▇█`
- the lowest gets `▁` and the highest `█`; a higher value never gets a lower bar
- all-equal values give all-equal bars; an empty input gives `""`

The test checks every commodity name appears on screen (100×30), so make
sure your layout leaves room.

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run      # `wait 10`, watch the trends, try `routes`, follow one
```

## Hints (read only if stuck)

<details><summary>My ring buffer's iterator can't return references ("lifetime may not live long enough")</summary>

The iterator struct must *hold a reference* to the buffer:
`struct Iter<'a, T, const N: usize> { ring: &'a RingBuffer<T, N>, .. }` with
`type Item = &'a T`. Then `next` returns `self.ring.get(i)`, which borrows
from `'a`, not from `&mut self`.
</details>

<details><summary>`[None; N]` says `T` must be `Copy`</summary>

Array repeat syntax copies one value N times. Use
`std::array::from_fn(|_| None)`, which builds each slot separately.
</details>

<details><summary>`flat_map` closure: "borrowed value does not live long enough" / "captured variable cannot escape"</summary>

The inner iterator outlives the closure call that created it, so it can't
borrow the closure's locals. Make the inner closures `move` so they own
their copies of `commodity` and `buy` (both `Copy`).
</details>

## Discussion questions for our session

1. The timing showed the `Vec` was faster at Drift's size. Did you keep
   the map? What would make you switch back?
2. `systems()` returns `impl ExactSizeIterator`. What can a caller no
   longer do that they could with `&[StarSystem]`? Was anything lost that mattered?
3. Price history lives in a `HashMap<(SystemId, Commodity), _>` on
   `World`. What about inside `StarSystem` or `Market` instead? What
   changes for borrowing, and for Chapter 8's saving?
4. Your `RingBuffer::iter` is a hand-written struct. Could it have been
   `slots[start..].iter().chain(slots[..start].iter()).flatten()`? What
   would `.len()` and `.rev()` need then?
5. Which of your `trade_ideas` steps would you test separately if it
   grew? How would you split it?
