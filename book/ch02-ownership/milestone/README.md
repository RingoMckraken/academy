# Chapter 2 milestone: cargo, markets, and a `World` that owns everything

**Goal:** give ships holds and systems markets, and build `World`, the
single owner of all game state. Then move goods between the two, which
needs two mutable borrows at once. That's the lesson.

The spec is still exact. Where it says *private*, that's part of the spec:
the acceptance tests can't check privacy, but our review will.

## New files

```
src/domain/
  cargo.rs     CargoHold, CargoStack, CargoError
  market.rs    Market, StockError
  world.rs     World, TransferError
```

Re-export everything from `domain.rs`, as before.

## Changes to Chapter 1 types

| Type | Change |
|------|--------|
| `Commodity` | add `const COUNT: usize` (= `ALL.len()`) and `fn index(self) -> usize` (position in `ALL`) |
| `StarSystem` | add `pub market: Market`. `new` starts it empty. |
| `Ship` | add `pub cargo: CargoHold`. `new` sizes it by `class.cargo_capacity()`. |

Chapter 1's tests must still pass. They only construct these types through
`new`, so adding fields doesn't break them. That's one practical payoff of
constructors.

## `CargoHold` (cargo.rs)

```rust
pub struct CargoStack { pub commodity: Commodity, pub quantity: u32 }  // Debug, Clone, Copy, PartialEq, Eq

pub enum CargoError {                                                  // Debug, Clone, Copy, PartialEq, Eq
    NotEnoughSpace { required: u32, available: u32 },   // tonnes
    NotEnoughCargo { requested: u32, available: u32 },  // units
}

pub struct CargoHold { /* private */ }                                 // Debug, Clone, PartialEq, Eq
```

Invariants (private fields protect them):
- tonnes used ≤ capacity, always
- at most one stack per commodity, and never an empty stack
- stacks keep the order in which each commodity was *first* loaded

| Method | Behavior |
|--------|----------|
| `new(capacity_tonnes: u32) -> CargoHold` | empty |
| `capacity(&self) -> u32` | |
| `used(&self) -> u32` | Σ quantity × `mass_per_unit` |
| `free(&self) -> u32` | capacity − used |
| `is_empty(&self) -> bool` | |
| `quantity_of(&self, c: Commodity) -> u32` | 0 if absent |
| `stacks(&self) -> &[CargoStack]` | read-only view |
| `load(&mut self, c, qty: u32) -> Result<(), CargoError>` | merge into the existing stack or append. Error `NotEnoughSpace` if it doesn't fit, with `required` = qty × mass (**saturating**, so `u32::MAX` units don't wrap). Loading 0 is always `Ok` and adds no stack. |
| `unload(&mut self, c, qty: u32) -> Result<(), CargoError>` | `NotEnoughCargo` if fewer aboard. Remove the stack when it reaches 0. Unloading 0 is `Ok`. |
| `clear(&mut self) -> Vec<CargoStack>` | hand over all stacks, leaving the hold empty |

On error, **nothing changes**.

`Result` and `?` are formally Chapter 3 and 4. For now: return
`Err(CargoError::...)` for failure and `Ok(())` for success, and
`.unwrap()` is fine in your own tests.

## `Market` (market.rs)

```rust
pub struct StockError { pub requested: u32, pub available: u32 }   // Debug, Clone, Copy, PartialEq, Eq
pub struct Market { /* private */ }                                // Debug, Clone, PartialEq, Eq, Default
```

| Method | Behavior |
|--------|----------|
| `new() -> Market` | all stock zero |
| `stock_of(&self, c) -> u32` | |
| `add_stock(&mut self, c, qty)` | saturating |
| `remove_stock(&mut self, c, qty) -> Result<(), StockError>` | error (changing nothing) if insufficient |

Storage is up to you. Suggested: `[u32; Commodity::COUNT]` indexed by
`c.index()`. It can't miss, doesn't allocate, and `Default` works.

## `World` (world.rs)

```rust
pub enum TransferError {            // Debug, Clone, Copy, PartialEq, Eq
    UnknownShip(ShipId),
    NotDocked(ShipId),
    UnknownSystem(SystemId),
    Cargo(CargoError),
    Stock(StockError),
}

pub struct World { /* private: systems, ships, current tick */ }   // Debug, Default
```

| Method | Behavior |
|--------|----------|
| `new() -> World` | empty, tick 0 |
| `add_system(&mut self, system: StarSystem)` | takes ownership |
| `add_ship(&mut self, ship: Ship)` | takes ownership |
| `systems(&self) -> &[StarSystem]` / `ships(&self) -> &[Ship]` | in insertion order |
| `system(&self, id) -> Option<&StarSystem>` / `system_mut(&mut self, id) -> Option<&mut StarSystem>` | |
| `ship(&self, id) -> Option<&Ship>` / `ship_mut(&mut self, id) -> Option<&mut Ship>` | |
| `ships_docked_at(&self, system: SystemId) -> Vec<&Ship>` | borrows, in insertion order |
| `current_tick(&self) -> u64` | |
| `advance(&mut self)` | `tick()` every ship, then increment the tick counter |
| `load_from_market(&mut self, ship, c, qty) -> Result<(), TransferError>` | market of the ship's current system → ship's hold |
| `unload_to_market(&mut self, ship, c, qty) -> Result<(), TransferError>` | ship's hold → market |

Transfer rules, checked **in this order**:
1. Ship doesn't exist → `UnknownShip`
2. Ship is in transit → `NotDocked`
3. The system it's docked at doesn't exist → `UnknownSystem`
4. *(load only)* Market has too little → `Stock(StockError { .. })`
5. Hold refuses → `Cargo(CargoError { .. })`

**All or nothing:** after any error, *neither* the market *nor* the hold has
changed. Think about the order of your mutations. This is the same problem a
database transaction solves in Chapter 8.

## The wall you're going to hit

Write `load_from_market` the obvious way first:

```rust
let ship = self.ship_mut(ship_id)...;
let system = self.system_mut(at)...;   // 💥 E0499
```

When you hit **E0499**, stop and read the whole error. Then reread
[README section 7](../README.md#7-methods-and-the-whole-struct-borrow). Pick
one of the approaches there **on purpose**, and be ready to explain why
you chose it over the others.

You'll also want `?`-style early returns to stay readable. Until Chapter 4,
`match` and `let ... else` work fine:

```rust
let Some(ship) = self.ships.iter_mut().find(|s| s.id == ship_id) else {
    return Err(TransferError::UnknownShip(ship_id));
};
```

(`find` with a closure is a small Chapter 6 preview. A `for` loop works too.)

## `main.rs`

Build a world with two systems, stock one market, load a ship, fly it over
(`depart` + `advance`), and unload. Print the world state before and after,
with a `fn print_world(world: &World)`. Show at least one transfer that
fails and print the error with `{:?}`.

## Your own tests

Add a unit test module to `cargo.rs` that checks the invariants directly:
for example, after a mix of loads and unloads, no stack has quantity 0 and
`used() <= capacity()`.

## Acceptance

To see what passing looks like first, `cargo test -p ch02-milestone` runs these
same tests against the reference Drift. To run them against **your** Drift:

```sh
cp book/ch02-ownership/milestone/tests/*.rs tests/   # the full suite as of this chapter
cargo test                                  # ch01 + ch02 + your unit tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run
```

## Hints (read only if stuck)

<details><summary>CargoHold::load: "cannot borrow self.stacks as mutable more than once"</summary>

You probably wrote a "get or insert" helper like this:

```rust
fn stack_mut(&mut self, c: Commodity) -> &mut CargoStack {
    if let Some(s) = self.stacks.iter_mut().find(|s| s.commodity == c) {
        return s;                       // conditionally return the borrow...
    }
    self.stacks.push(CargoStack { commodity: c, quantity: 0 }); // ...E0499 here
    self.stacks.last_mut().unwrap()
}
```

This is a **known limitation** of today's borrow checker ("NLL problem case
#3"). The code is sound, and the next-generation checker (Polonius) accepts
it. Because the borrow *might* be returned, the compiler extends it over the
rest of the function. Don't return the borrow. Do the work in place:

```rust
match self.stacks.iter_mut().find(|s| s.commodity == c) {
    Some(s) => s.quantity += qty,
    None => self.stacks.push(CargoStack { commodity: c, quantity: qty }),
}
```

In the `None` arm nothing is borrowed, so the push is allowed. (An index
from `position()` also works.)
</details>

<details><summary>Atomic load: which order?</summary>

There are three things that can fail: stock, space, and then the actual
removal. Check the stock *without* mutating. Then call `cargo.load` (it
validates and mutates in one go: if it fails, nothing has changed yet).
Then `remove_stock`, which can't fail any more because you checked.
</details>

<details><summary>Getting both &mut at once</summary>

Inside `impl World` you can borrow `self.ships` and `self.systems`
separately. The cleanest version is a private associated function that
takes `&mut [Ship]` and `&mut [StarSystem]` and returns
`Result<(&mut Ship, &mut StarSystem), TransferError>`. It needs a lifetime
annotation `<'a>` on both inputs and both outputs. Copy that from the
reference if you need to: Chapter 7 explains it.
</details>

## Discussion questions for our session

1. `World` owns everything, and everyone else borrows. What would change if
   `Ship` held a `&StarSystem` for its location instead of a `SystemId`?
   Try it in a scratch file and watch what happens.
2. `ships_docked_at` returns `Vec<&Ship>`. While you hold that Vec, what can't
   you do to the world? Why is that a *good* thing?
3. `TransferError` has `Cargo(CargoError)` and `Stock(StockError)`
   wrapping lower-level errors. What's awkward about converting them at each
   call site? (Chapter 4 fixes it with `From` and `?`.)
4. Which `.clone()` calls did you write, if any? Justify each, or remove it.
