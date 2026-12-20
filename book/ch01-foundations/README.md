# Chapter 1: Foundations: Cargo, modules, and modeling a domain with types

> **You'll learn** how a Rust project is organized, how its type system
> differs from Java's and Go's, and how to make illegal states impossible to
> write.
> **You'll build** Drift's core domain types: money, ids, commodities,
> star systems and ships.
> **Time:** about 4–6 hours (reading 1.5h, drills 2h, milestone 2h).

This chapter covers the basics quickly. You already know what a struct is.
What it covers in detail is where Rust's *defaults* differ from yours.
Those differences cause most early friction, and once they make sense,
most of the language follows.

---

## 1. Toolchain in ten minutes

| You know                         | Rust                                                |
|----------------------------------|-----------------------------------------------------|
| `mvn`/`gradle`, `go` tool        | `cargo` (build, test, deps, docs, run)              |
| `pom.xml` / `go.mod`             | `Cargo.toml`                                        |
| lockfile / `go.sum`              | `Cargo.lock` (commit it for apps; libraries often don't) |
| Checkstyle/SpotBugs, `go vet`    | `cargo clippy` (pedantic, and usually right)        |
| `gofmt`                          | `cargo fmt` (not configurable in practice. Accept it.) |
| JDK version manager              | `rustup` (toolchains, components, targets)          |

Commands you'll run constantly:

```sh
cargo check            # type-check only, no codegen. Fastest feedback loop.
cargo build            # debug build into target/debug
cargo run              # build + run the binary
cargo test             # unit + integration + doc tests
cargo clippy --all-targets -- -D warnings   # lint, treating warnings as errors
cargo fmt              # format everything
cargo doc --open       # your crate's docs plus all dependencies', offline
```

**Editions** (`edition = "2024"` in Cargo.toml) are opt-in language
revisions released every three years. They can change syntax and defaults,
but crates of different editions link together fine. You'll always use 2024.

**Packages, crates, targets.** These words get used loosely, so here they are precisely:

- A **package** is a `Cargo.toml` plus sources. Drift is a package.
- A **crate** is one compilation unit, which produces one library or one
  executable. A package has at most one *library* crate (`src/lib.rs`) and
  any number of *binary* crates (`src/main.rs`, `src/bin/*.rs`).
- A **target** is any buildable thing in a package: lib, bins, tests,
  examples, benches.
- A **workspace** is several packages sharing one `Cargo.lock` and one
  `target/` directory. This repo is a workspace: Drift at the root, and the
  book's drill crates as members.

**Debug vs release.** `cargo build` is unoptimized, with overflow checks
**on**. `cargo build --release` is optimized, with overflow checks **off**.
More on why that matters in section 3.

## 2. Crates, modules and visibility

This is the first place your instincts will mislead you.

**Modules are declared, not discovered.** In Java, a file's package comes from
its directory. In Go, every `.go` file in a directory is part of the
package. In Rust, a file is compiled **only if some module declares it**:

```rust
// src/lib.rs (the crate root)
pub mod domain;        // tells the compiler to load src/domain.rs (or src/domain/mod.rs)

// src/domain.rs
mod money;             // loads src/domain/money.rs
pub use money::Credits;
```

Create `src/domain/money.rs` and forget the `mod money;` line, and the file
is ignored completely. No errors, because nothing refers to it yet.
RustRover will show it as "not part of the crate".

Two file layouts exist for a module with children:

```
src/domain.rs + src/domain/money.rs        # modern (2018+), what this book uses
src/domain/mod.rs + src/domain/money.rs    # older, still common
```

**Paths:** `crate::domain::Credits` (absolute from the crate root),
`super::Credits` (parent module), `self::money` (this module). `use` brings
a path into scope, much like an import.

**Visibility is per module, not per type.** Everything is private by default,
and "private" means *visible within the current module and its descendants*.

```rust
mod outer {
    fn secret() {}                    // private to `outer`
    pub mod inner {
        pub fn f() { super::secret() } // OK: a child sees its parent's private items
    }
}
// outer::secret()  <- error: the parent of `outer` can't see inside it
```

That's close to the reverse of Java's model. There's no "private to the
class": a struct's private fields are visible to *every function in the
same module*, including free functions and other types' impls. Encapsulation
happens at the module boundary, which is why each domain type gets its own
file.

The full ladder:

| Visibility        | Visible to                                   |
|-------------------|----------------------------------------------|
| (nothing)         | this module and its children                 |
| `pub(super)`      | the parent module (and so its children)      |
| `pub(crate)`      | the whole crate, but not dependents          |
| `pub`             | everyone who can reach the path              |

**Re-exports shape your public API.** `pub use money::Credits;` in
`domain.rs` means callers write `drift::domain::Credits`, and `money` can
stay a private module. You can lay out files for your own convenience and
expose a small, deliberate surface. Do this from day one. Drill 5 practices it.

## 3. Values, types and numbers

```rust
let x = 5;           // immutable binding (the default)
let mut y = 5;       // mutable: you opt in
let x = x * 2;       // shadowing: a *new* binding named x
```

**Immutable by default.** Java's `final` and Go's lack of a keyword both
default to mutable. In Rust, `mut` is a visible marker that "this changes",
and the compiler warns when it's unnecessary.

**Shadowing is idiomatic**, not a code smell. It's how you transform a value
while keeping a good name: `let input = input.trim();`. The old binding is
just inaccessible afterwards.

**Integers are sized and explicit:** `i8..i128`, `u8..u128`, plus `isize`/
`usize` (pointer-sized, used for indexing and lengths). Defaults: integer
literals are `i32`, floats are `f64`.

**There are no implicit conversions. None.** `let a: u64 = some_u32;` is an error.

| Conversion               | How                                  | Can fail?        |
|--------------------------|--------------------------------------|------------------|
| widening (`u32 -> u64`)  | `u64::from(x)` or `x.into()`         | no               |
| narrowing (`u64 -> u32`) | `u32::try_from(x)` -> `Result`       | yes, so handle it |
| anything numeric         | `x as T`                             | **never errors. Silently lossy.** |

`as` is the trap. Integer-to-integer `as` **truncates** (`300u32 as u8 == 44`).
Float-to-int `as` **saturates** (`-5.0 as u32 == 0`, `1e20 as u32 == u32::MAX`,
`NaN as u32 == 0`). Prefer `From`/`TryFrom`, so the type system tells you
which conversions can fail. Use `as` only when you've thought it through.
(Drill 1 has a case where saturation is exactly what you want.)

**Overflow.** In a debug build, `u32::MAX + 1` **panics**. In release it
**wraps**, silently. So neither "it panicked in tests" nor "it wrapped in
prod" is what you want. Say what you mean:

```rust
a.checked_add(b)      // Option<u32>: None on overflow
a.saturating_sub(b)   // clamps at the bounds
a.wrapping_add(b)     // explicit modular arithmetic (hashes, RNGs)
a.overflowing_add(b)  // (result, did_overflow)
```

Division by zero always panics. There's no exception to catch and no error
value. Guard it, or use `checked_div`.

For **money**, use integers (smallest unit) and checked arithmetic, never
floats. This is the same advice as in Java (`BigDecimal`) and Go, except
here the compiler makes overflow handling impossible to forget.

## 4. Structs and the newtype pattern

```rust
pub struct Ship {                 // named fields
    pub name: String,
    hull: u8,                     // private: only this module can touch it
}
pub struct ShipId(pub u32);       // tuple struct
pub struct Marker;                // unit struct (zero-sized)
```

**There are no constructors.** By convention, an associated function named
`new` returns `Self`:

```rust
impl Ship {
    pub fn new(name: &str) -> Ship {
        Ship { name: name.to_string(), hull: 100 }
    }
}
```

That's an ordinary function. You can have `new`, `with_capacity`, `from_parts`,
and so on. If a struct has private fields, outside code *must* go through
such a function, which is how you enforce invariants. Two helpful syntax
bits: field-init shorthand (`Coord { x, y }`) and struct update
(`Config { verbose: true, ..Config::default() }`).

**Newtypes** wrap a primitive in a one-field tuple struct:

```rust
pub struct ShipId(pub u32);
pub struct SystemId(pub u32);
fn dock(ship: ShipId, at: SystemId) { ... }
dock(system_id, ship_id);   // compile error. With raw u32s this bug ships.
```

They cost nothing at runtime: same size, same codegen. Go's
`type ShipId uint32` is similar, but Go converts untyped constants into it
silently. In Java you'd need a wrapper object with an allocation and boxing.
Rust code uses newtypes everywhere. Drift does too.

**Public or private fields?** If any value of each field is valid (an id, a
coordinate), `pub` fields are fine and idiomatic. Rust doesn't do the
getter/setter ritual. If there's an invariant ("never negative", "always
≤ capacity"), keep the field private and expose methods. `Credits` in this
chapter's milestone is the private kind.

## 5. Enums are sum types

A Java enum is a fixed set of singleton objects. A Rust enum is a **sum
type**: a value is exactly *one* of several variants, and each variant can
carry different data.

```rust
pub enum Location {
    Docked(SystemId),
    InTransit { from: SystemId, to: SystemId, ticks_remaining: u32 },
}
```

The nearest Java equivalent is `sealed interface Location permits Docked,
InTransit` with two records. Go has nothing equivalent: you'd write an
interface plus a type switch that the compiler never checks for
completeness.

Look at what this rules out. There's no `destination` field that's `null`
when docked, and no `isDocked` boolean that can disagree with the other
fields. **Make illegal states unrepresentable**: if two fields only make
sense together, they belong in the same variant.

You get at the data with `match`, which must be **exhaustive**:

```rust
match ship.location {
    Location::Docked(at) => println!("docked at {at}"),
    Location::InTransit { to, ticks_remaining, .. } => println!("{ticks_remaining} ticks to {to}"),
}
```

Add a third variant later and every `match` without a catch-all stops
compiling until you handle it. Treat that as a feature: it's a to-do list
generated by the compiler. **So avoid `_ =>` when you match on your own
enums**, unless you mean "and anything added in future too".

Two shortcuts: `if let Location::Docked(at) = ship.location { ... }` (one
arm), and `matches!(x, Pattern)` (gives a bool). Chapter 3 covers pattern
matching fully.

`Option<T>` (`Some(T)` / `None`) and `Result<T, E>` (`Ok(T)` / `Err(E)`)
are ordinary enums from the standard library. There's no null in Rust,
and you'll use `Option` instead from this chapter on.

## 6. `impl` blocks and the three kinds of `self`

Methods live in `impl` blocks, separate from the data. You can have several
`impl` blocks for one type, even in different files of the same crate.

```rust
impl Ship {
    pub const MAX_HULL: u8 = 100;              // associated constant
    pub fn new(...) -> Ship { ... }            // associated function (no self): Ship::new()
    pub fn name(&self) -> &str { ... }         // borrows immutably: read-only
    pub fn rename(&mut self, n: &str) { ... }  // borrows mutably: may modify
    pub fn scrap(self) -> Salvage { ... }      // takes ownership: ship is consumed
}
```

Which `self` you choose is an API decision about **ownership**, which is
Chapter 2's whole subject. For now: `&self` reads, `&mut self` modifies,
`self` consumes. One special case to use today: for small `Copy` types such
as ids, coordinates and fieldless enums, take `self` by value. Copying 4
bytes is cheaper than passing a pointer, and the caller never has to think
about it.

## 7. Derives and the standard traits

Java gives every object `equals`, `hashCode` and `toString`, usually wrong
until you override them. Rust gives a type **nothing** until you opt in,
and `#[derive(...)]` generates the obvious implementation:

| Derive        | Gives you                       | Notes |
|---------------|---------------------------------|-------|
| `Debug`       | `{:?}` formatting               | Derive on nearly everything. Tests need it. |
| `Clone`       | `.clone()`: an explicit, possibly expensive copy | |
| `Copy`        | implicit bitwise copy on assignment | Only if every field is `Copy`. Never with `String`, `Vec`. Requires `Clone`. |
| `PartialEq`   | `==`                            | |
| `Eq`          | marker: equality is total       | Impossible with `f32`/`f64` fields (NaN != NaN) |
| `PartialOrd`/`Ord` | `<`, `.max()`, sorting      | Field-by-field, in declaration order. Variants compare by order. |
| `Hash`        | usable as a `HashMap`/`HashSet` key | Must agree with `Eq`. Deriving both guarantees that. |
| `Default`     | `T::default()`                  | Zero, empty, or the variant marked `#[default]` |

Each derive is a **public promise**. Deriving `Copy` and then adding a
`String` field later is a breaking change for every caller. So derive what
you need, plus the cheap, nearly universal ones (`Debug`, `Clone`,
`PartialEq`), and add more when a caller actually needs them.

### Implementing Display

`Display` (`{}` and `.to_string()`) can't be derived, because there's no
single correct human format. This is the skeleton you'll write dozens of times:

```rust
use std::fmt;

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
```

`write!` is `format!` aimed at the formatter. Implementing `Display` also
gives you `.to_string()` for free (via a blanket impl, which Chapter 5
explains). If you want your type to respect width and alignment flags
(`{:<10}`) when it's just text, use `f.pad(text)` instead of `write!`.

This is your first trait implementation. Traits are Rust's interfaces, and
Chapter 5 covers them properly.

## 8. Tests

Three kinds, all run by `cargo test`:

```rust
// 1. Unit tests: in the same file, can see private items.
#[cfg(test)]           // compiled only for `cargo test`
mod tests {
    use super::*;      // everything from the parent module, private items included

    #[test]
    fn rejects_overdraft() {
        assert_eq!(Credits::new(5).checked_sub(Credits::new(6)), None);
    }
}
```

2. **Integration tests** live in `tests/*.rs`. Each file is a separate crate
   that sees only your `pub` API, exactly like Go's external `_test`
   package. This is why Drift must be a **library plus a thin binary**:
   `tests/` can import a library, but it can't import a binary. The
   milestone acceptance tests go here.
3. **Doc tests** are code blocks in `///` comments. They're compiled and
   run, so examples in docs can't go stale.

Assertions: `assert!(cond)`, `assert_eq!(left, right)`, `assert_ne!`, each
with an optional format message: `assert_eq!(a, b, "for {ship:?}")`.
`#[should_panic]` exists, but you'll seldom need it: Rust APIs report
expected failures as values, not panics.

Run a subset: `cargo test credits` (name filter), `cargo test --test ch01_domain`
(one integration file), `cargo test -- --nocapture` (show `println!` output).

## 9. Pitfalls for Java and Go developers

- **A new file does nothing until you add `mod foo;`.** If your code
  seems ignored, check that first.
- **`String` vs `&str`.** Struct fields own (`String`), and parameters
  usually borrow (`&str`). Use `.to_string()` or `String::from` to cross
  over. Chapter 2 explains why.
- **No implicit numeric conversions,** and `as` is lossy. Reach for
  `From`/`TryFrom`.
- **No null.** `Option<T>` makes absence part of the type.
- **No exceptions.** Fallible functions return `Result`. `panic!` is for
  bugs, not for expected failures.
- **No inheritance.** Use composition, enums for closed sets of variants,
  and traits (Chapter 5) for open sets.
- **Statements vs expressions.** Almost everything is an expression. The
  last expression in a block, *without* a semicolon, is its value.
  `if`/`match` produce values. Adding a stray `;` turns a value into `()`
  and gives a confusing type error.
- **Clippy is a teacher.** Run it after every drill. Its suggestions link to
  explanations, and they're how you learn the idioms.

## 10. Drills

Open `drills/src/` and work through the drills in order. For each one,
read the module docs, replace every `todo!()`, and run its tests:

```sh
cargo test -p ch01-drills --test d01_units
cargo test -p ch01-drills --test d02_commodity
cargo test -p ch01-drills --test d03_probe
cargo test -p ch01-drills --test d04_coords
cargo test -p ch01-drills --test d05_modules
cargo test -p ch01-drills --doc                    # drill 5's privacy guards
```

| Drill | Practices |
|-------|-----------|
| d01 units | integer types, overflow methods, `TryFrom` vs `as`, newtypes |
| d02 commodity | fieldless enums, exhaustive `match`, `&'static str`, const arrays |
| d03 probe | data-carrying enums, state transitions with `&mut self`, match guards, `format!` |
| d04 coords | derives as promises (you discover `Eq` + `Hash` from a compiler error in your own code), implementing `Display`, `abs_diff` |
| d05 modules | module privacy (you hit E0603 calling a private sibling), `pub(super)`, `pub use` facades, `compile_fail` doc tests |

When every drill passes, run `cargo clippy -p ch01-drills --all-targets`
and fix what it says. Then move on to the [milestone](milestone/README.md).

## Further reading (optional)

- *The Rust Programming Language* ("the Book"), chapters 3, 5, 6 and 7:
  <https://doc.rust-lang.org/book/>
- The std docs for `u32`: skim the method list once. <https://doc.rust-lang.org/std/primitive.u32.html>
- *Rust API Guidelines*, on naming and the common traits:
  <https://rust-lang.github.io/api-guidelines/>
