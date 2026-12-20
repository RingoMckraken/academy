# Chapter 13 milestone: a faster core, with nothing visible changed

**Goal:** Drift's enums stop repeating themselves, its world changes
how it stores things, and a tick gets several times faster, while every
screen, save file, journal and dump stays exactly the same. You find
what to change with a profiler, prove the change with the Chapter 12
benchmark, and prove that nothing else changed with the Chapter 12
golden master.

Spec style: **mixed**. The enum tests in `tests/ch13_core.rs` use the
names the macro exists to generate (`ALL`, `COUNT`, `index`, `name`,
`from_name`, `Display`) directly. Everything else goes through the
`adapter` module at the top of the file.

**Three requirements the tests can't check:** the profile (Step 2), the
benchmark comparison (Step 5) and your golden master passing unchanged
(Step 6).

## Step 0: Tests

```sh
cp book/ch13-performance/milestone/tests/*.rs tests/
```

One new file, `ch13_core.rs`, and no earlier test changed. It installs a
counting global allocator for its own test binary (read it: it's the
`unsafe` from section 8 of the README). There are no new dependencies.

## Step 1: `enum_all!`

Write a `macro_rules!` macro that takes an enum definition, attributes
and doc comments included, and generates the enum plus:

- `ALL`: every variant, in declaration order, as an **array**
  (`[Commodity; N]`, so `for c in Commodity::ALL` still yields values);
- `COUNT`: the number of variants, as a constant usable as an array
  length;
- `index()`: the position in `ALL`;
- `name()` and `from_name()` (ignoring case and surrounding whitespace);
- `Display`, printing the name and respecting width and alignment.

Use it for `Commodity`, `Economy` and `ShipClass`, and delete the
hand-written lists. Every name must stay exactly as it was: they're in
players' save files.

Inside your own crate, make it importable by path: define it in a
module, then `pub(crate) use enum_all;` and `use crate::macros::enum_all;`
where it's needed.

## Step 2: Profile before you change anything

Write down where you think a tick spends its time. Then profile the
Chapter 12 benchmark with `samply` (README section 3), at 10 ships and
at 10,000:

```sh
cargo bench --bench advance --no-run
samply record target/release/deps/advance-<hash> --bench --profile-time 10 advance/10
```

Save a screenshot of the flame graph, or note the top few functions and
their share. Was your guess right? Bring both to our session.

## Step 3: Storage that fits the work

Change how `World` stores its systems, ships and anything else the
profile pointed at. The tests require that:

- **ids can be any `u32`**, in any order, with gaps. They come from
  galaxy files and saved games. (A `Vec` indexed directly by id is out:
  a ship with id 4,000,000,000 would need a four-billion-slot array.)
- **iteration is in id order**, whatever order things were added in,
  and two worlds built in different orders have the same dump;
- **a system added later, between existing ids, keeps its own price
  history**, and so do the others. If you store some data in a separate
  column next to a table, keeping the columns aligned is your job.
- a 500-system, 50,000-ship galaxy runs.

Keep the public API (`system()`, `ships()`, `ship_mut()`, and so on):
every earlier test uses it.

Split `advance` into separate passes (ships, markets, prices), each
touching only the data it needs. It makes the next profile easier to
read, too.

## Step 4: A tick that doesn't allocate

`a_steady_state_tick_does_not_allocate` runs 10 ticks of a 10,000-ship
world and expects **zero** heap allocations. Your Chapter 12 code may
already pass; then this step is about keeping it that way through the
refactor. If it fails, the count tells you how many to find. Common
culprits: a `Vec` built and thrown away every tick, a `format!` for a
log message, a `.collect()` to loop over again, a `HashMap` entry
created on first use.

## Step 5: Measure against Chapter 12

You saved a baseline in Chapter 12 (`--save-baseline ch12`). Don't edit
the `advance` benchmark: a baseline only means something if the
benchmark stays the same while the code changes. Add new benchmark
groups if you want new measurements.

```sh
cargo bench --bench advance -- --baseline ch12
```

Record the before and after at each fleet size. The reference went from
about 76 µs to 1.8 µs per tick at 10 ships, and from about 107 µs to
14 µs at 10,000 ships, on one machine. Your numbers will differ, and so
will your Chapter 12 starting point. What matters is that you can
explain yours from your profile.

Then profile again. What's on top now?

## Step 6: Nothing visible changed

Run your Chapter 12 snapshot tests. **They must pass without accepting
any new snapshot.** The golden master's world dump, every screen and
the golden journal are the proof that the refactor changed how things
are stored and nothing about what the game does.

If one fails, the diff tells you what changed. The usual suspect is
ordering: a dump that used to list things in some order now lists them
in another.

## Step 7: Forbid unsafe code

Add `#![forbid(unsafe_code)]` at the top of `src/lib.rs`. Drift has no
`unsafe`, and now the compiler guarantees it stays that way. (The
counting allocator lives in a test file, which is a separate crate, so
it's unaffected.)

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo bench --bench advance -- --baseline ch12
cargo run
```

The game plays exactly as before.

## Hints (read only if stuck)

<details><summary>The macro: an optional <code>= "Label"</code> after a variant</summary>

Match it with `$variant:ident $(= $label:literal)?`. You can't write
"the label, or else the variant name" directly in the expansion, so
call an internal rule that has one arm for each case:

```rust
(@label $variant:ident) => { stringify!($variant) };
(@label $variant:ident $label:literal) => { $label };
```

and call it as `enum_all!(@label $variant $($label)?)`. Drift's current
names all match their variants, so you only need this if you want it.
</details>

<details><summary>The macro: <code>COUNT</code> as a constant</summary>

Build an array with one `()` per variant and take its length:
`[$( enum_all!(@unit $variant) ),+].len()`, with
`(@unit $v:ident) => { () }`. That's a `const` expression, so `ALL`
can be declared as `[Self; Self::COUNT]`. Put internal rules **before**
the main rule if the main rule could match them.
</details>

<details><summary>The macro: doc comments don't attach to the enum</summary>

A `///` comment *before* the macro call documents the call, not the
enum (rustc warns about it). Put it inside, where
`$(#[$meta:meta])*` captures it: doc comments are `#[doc = "..."]`
attributes.
</details>

<details><summary>What the reference's profile showed</summary>

At 10 ships, almost the whole tick was recording price history: hashing
a `(SystemId, Commodity)` key into a `HashMap` 1,600 times (200 systems
times 8 commodities). With history in a column of fixed arrays, one per
system, indexed by `Commodity::index()`, that's just arithmetic.
At 10,000 ships, walking the ships in a `BTreeMap` was the next cost: a
sorted `Vec` is walked front to back instead of node to node.
</details>

<details><summary>Lookups by any id, without a map</summary>

Keep the ids in a sorted `Vec` and the rows in another `Vec` in the same
order. Lookup is a binary search over the ids column; iteration walks
the rows. Inserting in the middle shifts everything after it, but ids
mostly arrive in increasing order, so check for "bigger than the last
id" first and append.
</details>

<details><summary>The golden master fails: history lines in a different order</summary>

The Chapter 12 dump sorted history by commodity *name* (because the key
came out of a `HashMap`). A column indexed by `Commodity::index()` comes
out in declaration order. Either sort by name in the dump, or decide the
order should change, accept the new snapshot deliberately, and say why
in the commit message. Don't accept it just to make the test pass.
</details>

## Discussion questions for our session

1. Drift's `Ship` is still one struct with hot fields (location, route)
   and cold ones (name, cargo) together. Splitting it into columns would
   change what `world.ship(id)` can return. What would a `ShipRef<'_>`
   view type look like, which earlier tests would break, and is the
   remaining time at 10,000 ships worth it?
2. `Table::insert` is O(n) for an id in the middle. When would that
   matter for Drift, and what would you use instead (a sparse set: a
   dense `Vec` plus a `HashMap<Id, usize>` index)?
3. `enum_all!` versus `#[derive(EnumIter, EnumCount, Display)]` from the
   `strum` crate: what does each cost in compile time, error messages,
   and for the next person reading the code?
4. Try `get_unchecked` (it needs `unsafe`, so remove the `forbid` on a
   branch) in the price pass. Does the benchmark move? Why or why not?
5. The ECS world in drill 4 stores `Vec<Option<Position>>`. Bevy groups
   entities with the same set of components into *archetype* tables
   instead. What does each make fast, and what does each make slow?
6. The reference's benchmark used fixed pricing, which made the old
   `HashMap` cost look even bigger relative to the rest. How do you
   choose benchmark inputs that represent the real game, and how would
   you know if they don't?
