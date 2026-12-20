# Chapter 1 milestone: Drift's domain types

**Goal:** turn the repo's hello-world into a library plus binary, and write
the core types every later chapter builds on. You write all of it in `src/`.

In this chapter the API is **specified exactly**, so the acceptance tests can
check your work. In later chapters the specs loosen, and you'll design more
yourself.

## Step 0: Make it Drift

1. In the root `Cargo.toml`, rename the package from `academy` to `drift`.
   (Leave the `[workspace]` section alone.) The library crate is then
   `drift`, and the binary is `drift` too. A lib and a bin may share a name.
2. Create `src/lib.rs` with `pub mod domain;`.
3. Run `cargo check`. It fails because `domain` doesn't exist yet. That's
   expected. Read the error anyway: it tells you which file paths it tried.

## Step 1: Layout

Create this structure. Each submodule is **private** (`mod x;`), and
`src/domain.rs` re-exports the public types with `pub use`, so callers write
`drift::domain::Credits` without knowing which file it lives in.

```
src/
  lib.rs            pub mod domain;
  main.rs           thin binary: `use drift::domain::...`
  domain.rs         mod declarations + pub use re-exports
  domain/
    money.rs        Credits
    ids.rs          ShipId, SystemId
    commodity.rs    Commodity, Category
    coord.rs        Coord
    system.rs       StarSystem, Economy
    ship.rs         Ship, ShipClass, Location
```

Modules can refer to each other through the parent's re-exports:
`use super::{Credits, SystemId};`.

## Step 2: The spec

Derives are listed as *required* (the tests depend on them). Add more if
you can justify them, but section 7 of the README explains why not to
derive everything.

### `Credits` (money.rs)

A newtype over `u64` with a **private** field. Money never goes negative and
never overflows silently.

| Item | Behavior |
|------|----------|
| derives | `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default` |
| `const ZERO: Credits` | |
| `fn new(amount: u64) -> Credits` | |
| `fn amount(self) -> u64` | |
| `fn checked_add(self, other: Credits) -> Option<Credits>` | `None` on overflow |
| `fn checked_sub(self, other: Credits) -> Option<Credits>` | `None` if it would go below zero |
| `fn checked_mul(self, quantity: u32) -> Option<Credits>` | price × quantity, `None` on overflow |
| `Display` | thousands separators plus unit: `1234567` -> `"1,234,567 cr"`, `0` -> `"0 cr"` |

The `Display` impl is the only fiddly part. Format the number, then insert
commas while walking the digits.

### `ShipId`, `SystemId` (ids.rs)

| Item | Behavior |
|------|----------|
| `pub struct ShipId(pub u32);` `pub struct SystemId(pub u32);` | public field: every u32 is a valid id |
| derives | `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash` |
| `Display` | `ShipId(7)` -> `"SHIP-0007"`, `SystemId(42)` -> `"SYS-0042"`. Zero-pad to 4, never truncate (`SHIP-123456`). |

### `Commodity`, `Category` (commodity.rs)

`Commodity` variants **in this order**: `Food, Water, Ore, Fuel, Machinery,
Electronics, Medicine, Luxuries`.
`Category` variants: `Essential, Raw, Manufactured, Luxury`.

| Item | Behavior |
|------|----------|
| derives (both) | `Debug, Clone, Copy, PartialEq, Eq, Hash` (Commodity: add `PartialOrd, Ord` too) |
| `const ALL: [Commodity; 8]` | declaration order |
| `fn name(self) -> &'static str` | `"Food"`, `"Water"`, ... |
| `fn category(self) -> Category` | Food, Water, Medicine -> Essential. Ore, Fuel -> Raw. Machinery, Electronics -> Manufactured. Luxuries -> Luxury |
| `fn base_price(self) -> Credits` | 20, 10, 35, 40, 120, 180, 90, 250 (in `ALL` order) |
| `fn mass_per_unit(self) -> u32` | tonnes. Ore 2, Machinery 3, everything else 1 |
| `Display` | same as `name()` |

### `Coord` (coord.rs)

| Item | Behavior |
|------|----------|
| `pub struct Coord { pub x: i32, pub y: i32 }` | |
| derives | `Debug, Clone, Copy, PartialEq, Eq, Hash, Default` |
| `fn new(x: i32, y: i32) -> Coord` | |
| `fn distance_to(self, other: Coord) -> f64` | Euclidean |
| `Display` | `"(3, 4)"` |

### `StarSystem`, `Economy` (system.rs)

`Economy` variants: `Agricultural, Mining, Industrial, HighTech, Frontier`,
deriving `Debug, Clone, Copy, PartialEq, Eq, Hash`.

```rust
pub struct StarSystem {
    pub id: SystemId,
    pub name: String,
    pub position: Coord,
    pub economy: Economy,
}
```

| Item | Behavior |
|------|----------|
| derives | `Debug, Clone, PartialEq` |
| `fn new(id: SystemId, name: &str, position: Coord, economy: Economy) -> StarSystem` | |

### `Ship`, `ShipClass`, `Location` (ship.rs)

`ShipClass` variants: `Shuttle, Freighter, Hauler`, deriving `Debug, Clone, Copy, PartialEq, Eq, Hash`.

```rust
pub enum Location {
    Docked(SystemId),
    InTransit { from: SystemId, to: SystemId, ticks_remaining: u32 },
}

pub struct Ship {
    pub id: ShipId,
    pub name: String,
    pub class: ShipClass,
    pub location: Location,
}
```

| Item | Behavior |
|------|----------|
| `Location` derives | `Debug, Clone, Copy, PartialEq, Eq` |
| `Ship` derives | `Debug, Clone, PartialEq` |
| `ShipClass::cargo_capacity(self) -> u32` | tonnes. Shuttle 10, Freighter 40, Hauler 100 |
| `ShipClass::speed(self) -> u32` | map units per tick. Shuttle 3, Freighter 2, Hauler 1 |
| `Ship::new(id: ShipId, name: &str, class: ShipClass, docked_at: SystemId) -> Ship` | starts `Docked(docked_at)` |
| `Ship::docked_at(&self) -> Option<SystemId>` | `None` while in transit |
| `Ship::is_docked(&self) -> bool` | |
| `Ship::depart(&mut self, to: SystemId, ticks: u32) -> bool` | Only if docked, `to` differs from the current system, and `ticks > 0`. Otherwise return `false` and change nothing. |
| `Ship::tick(&mut self)` | in transit: count down, and dock at `to` when the last tick elapses. Docked: no-op. |

`depart` returning `bool` is deliberately weak (the caller can't tell *why*
it failed). Chapter 3 replaces it with `Result`. Notice the weakness while
you write it.

### `main.rs`

Use the library from the binary: build three systems and a ship, print the
systems, print a commodity price table, then depart and tick the ship to
its destination, printing its location each tick. The format is up to you.
This is your playground until the UI arrives in Chapter 3.

## Step 3: Your own unit tests

Add a `#[cfg(test)] mod tests` to **at least `money.rs`**, testing something
the acceptance tests can't see. For example, a test that reaches the private
field, or an edge of your comma-grouping logic (exactly 3, 4, 6 and 7 digits).

## Acceptance

To see what passing looks like first, `cargo test -p ch01-milestone` runs these
same tests against the reference Drift. To run them against **your** Drift:

```sh
mkdir -p tests
cp book/ch01-foundations/milestone/tests/ch01_domain.rs tests/
cargo test                                  # acceptance + your unit tests
cargo clippy --all-targets -- -D warnings   # zero warnings
cargo fmt --check
cargo run
```

Done when all of these pass. Keep `tests/ch01_domain.rs` permanently:
every chapter adds a file, and the whole suite must stay green.

## Hints (read only if stuck)

<details><summary>"file not included in module tree" / my module isn't found</summary>

Every file needs a `mod name;` in its parent. `src/domain/money.rs` needs
`mod money;` inside `src/domain.rs`, and `src/domain.rs` needs `pub mod domain;`
in `src/lib.rs`.
</details>

<details><summary>The test can't see my type ("no `Credits` in `domain`")</summary>

The submodule is private, which is correct. Add `pub use money::Credits;`
to `domain.rs`.
</details>

<details><summary>Comma grouping in Display</summary>

`self.0.to_string()` gives you the digits. Walk them with
`.chars().enumerate()`. A comma goes *before* digit `i` when `i > 0` and the
number of digits remaining (`len - i`) is a multiple of 3.
</details>

<details><summary>`depart` match</summary>

Match on `self.location`. It's `Copy`, so matching moves nothing. Use a guard:
`Location::Docked(from) if from != to && ticks > 0 => { ... true }`,
`_ => false`.
</details>

## Discussion questions for our session

1. `Credits` has a private field, but `ShipId` has a public one. What rule
   decides that? Could `Coord` reasonably go either way?
2. `Commodity` methods take `self`, and `Ship` methods take `&self`. Why the
   difference? What would break if `Ship` derived `Copy`?
3. You wrote `const ALL`. What keeps it in sync with the enum? How would you
   make forgetting a variant a *compile* error rather than a test failure?
4. What's the weakest point of the `depart -> bool` API? Write down the
   enum of reasons it can fail. You'll need it in Chapter 3.
