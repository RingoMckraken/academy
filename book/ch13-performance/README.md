# Chapter 13: Macros, performance and data-oriented design

> **You'll learn** `macro_rules!` (matchers, repetition, recursion,
> hygiene) and when *not* to write a macro; what derive and procedural
> macros are; how to profile instead of guess; where a modern CPU spends
> its time (caches, not instructions); allocation awareness; arrays of
> structs versus structs of arrays; entity-component systems; and a
> guided tour of `unsafe`: what it permits, what it doesn't, and how to
> read and justify it.
> **You'll build** an `enum_all!` macro that ends the hand-kept variant
> lists from Chapter 1, a storage refactor of Drift's world, guided by a
> profile and checked by Chapter 12's golden master, a tick that
> allocates nothing, and a measured speedup against your Chapter 12
> baseline.
> **Time:** about 10 hours.

This is the chapter where Drift starts to look like a game engine on the
inside. Everything here is driven by one rule: **measure, change one
thing, measure again.** Chapter 12 gave you the tools to do that safely.

---

## 1. `macro_rules!`: pattern matching on code

A `macro_rules!` macro is a `match` whose arms match **tokens** instead
of values, and whose bodies produce more tokens:

```rust
macro_rules! square {
    ($x:expr) => { $x * $x };
}
let n = square!(3 + 1);   // 16, not 7: `$x` is one expression, not text
```

That last line is the big difference from C's `#define`. A C macro
pastes text, so `3 + 1 * 3 + 1` would give 7. A Rust macro passes
*parsed* fragments, and `$x` stays a single expression.

### Fragment specifiers

| Specifier | Matches | Example |
|-----------|---------|---------|
| `expr` | an expression | `a + 1`, `f(x)`, `"s"` |
| `ident` | an identifier | `Water`, `my_var` |
| `ty` | a type | `Vec<u32>`, `&str` |
| `literal` | a literal | `"PRB"`, `42`, `'x'` |
| `pat` | a pattern | `Some(_)`, `1..=5` |
| `tt` | one token tree: a single token, or anything in `()`, `[]` or `{}` | `x`, `(a b c)` |
| `meta` | the inside of an attribute | `derive(Debug)` |
| `vis` | a visibility, possibly empty | `pub`, `pub(crate)`, nothing |

### Repetition

`$( ... ),*` matches zero or more comma-separated repetitions, `$( ... ),+`
one or more, and `$( ... )?` zero or one. The same syntax in the body
repeats the output once per match:

```rust
macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = ::std::collections::HashMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}
```

`$(,)?` allows a trailing comma. The double braces make the expansion a
block expression, so `let m = hashmap! {...};` works.

### Recursion, and the order of rules

A macro can call itself, and that's how you write "one or more"
algorithms:

```rust
macro_rules! max_of {
    ($only:expr) => { $only };
    ($first:expr, $($rest:expr),+) => {{
        let first = $first;
        let rest = max_of!($($rest),+);
        if first >= rest { first } else { rest }
    }};
}
```

Rules are tried **top to bottom, and the first match wins**. In the
reference solution for drill 1, an internal helper rule (`@unit`) came
*after* a catch-all rule `($($tree:tt)*)`, which also matched the helper
calls. The macro recursed until the compiler gave up with "recursion
limit reached". Put specific rules first.

### Hygiene, `$crate`, and exporting

- **Hygiene:** a variable a macro declares (like `first` above) can't
  clash with the caller's variables, even if they have the same name.
  The macro's `first` and a caller's `first` are different identifiers
  to the compiler.
- **Evaluate each argument once.** `if $a > $b { $a } else { $b }`
  evaluates the larger argument twice. That's wrong when an argument is
  `next()` or `counter += 1`. Bind each one to a variable first.
- **`$crate`** expands to the crate the macro was defined in, so a
  macro can call its own helpers from any other crate.
- **Visibility:** `#[macro_export]` puts a macro at the crate root for
  other crates. Inside one crate, follow the definition with
  `pub(crate) use my_macro;` and import it by path like any item.

### When not to write a macro

A macro is code that writes code. That's powerful, but compiler errors
inside a macro are harder to read, IDE support is weaker, and readers
have to run the expansion in their heads. Reach for, in order:

1. **A function.** Most "I need a macro" moments are a function you
   haven't written yet.
2. **Generics and traits.** If the duplication is "the same code for
   several types", that's what they're for.
3. **A derive from a crate.** `strum` derives `EnumIter`, `EnumCount`,
   `Display` and `FromStr` for enums: most of what this chapter's
   `enum_all!` does. Using it would be a perfectly good choice.
4. **A `macro_rules!` macro**, when the duplication is *syntactic*:
   lists that must agree, boilerplate impls on many types, a literal
   syntax like `hashmap!`.

`enum_all!` qualifies because the thing being repeated is a list of
variant names, in four places that the compiler can't keep in sync for
you. That's a syntactic problem, and a function can't solve it.

## 2. Derive and procedural macros

`#[derive(Debug)]` is a macro too, of a different kind. A **procedural
macro** is a Rust function, compiled first, that takes the item's tokens
(`TokenStream`) and returns new tokens. The three kinds are:

- **derive** macros: `#[derive(Serialize)]` adds an impl;
- **attribute** macros: `#[tokio::main]` rewrites the item it's on;
- **function-like** macros: `sqlx::query!(...)`, which can even check
  SQL against a database at compile time.

They live in their own crate type (`proc-macro = true`) and are usually
written with the `syn` (parse) and `quote` (generate) crates. You've used
several: `thiserror::Error`, `tokio::main`, `tokio::test`. This book
doesn't have you write one: you'll rarely need to, and when you do, the
`syn` documentation is the place to start.

To see what any macro expands to, `cargo expand` (install with
`cargo install cargo-expand`; it needs a nightly toolchain installed,
though not as your default) prints the expanded source. RustRover can
show a macro call's expansion too.

## 3. Measure first: benchmarks and profilers

A benchmark answers "how long?". A **profiler** answers "where?". It
samples the program thousands of times a second, records the call stack
each time, and shows which functions the samples landed in. A *flame
graph* draws those stacks: the wider a box, the more time was spent in
that function and everything it called.

```sh
cargo install samply                     # macOS and Linux
cargo bench --bench advance --no-run     # prints the path of the bench executable
samply record target/release/deps/advance-<hash> --bench --profile-time 10
```

`--profile-time 10` is a criterion option: run the benchmark for 10
seconds without analysis, which is exactly what a profiler wants.
`samply` opens the result in the Firefox Profiler in your browser.
Alternatives are `cargo flamegraph` (it needs `sudo` on macOS, because
it uses `dtrace`) and Xcode's Instruments.

Two settings make profiles readable. Add them to `Cargo.toml`:

```toml
[profile.bench]
debug = true     # function names and line numbers in an optimized build
```

and profile a release or bench build, never a debug one. Debug builds
spend their time in code the optimizer would have deleted.

**Write down your guess before you profile.** The point isn't to be
right; it's to learn how wrong your intuition is. In the reference,
almost the entire Chapter 12 tick turned out to be bookkeeping that
nobody would have called the "real work".

## 4. Where a modern CPU spends its time

Arithmetic is cheap. A CPU core does several additions per nanosecond.
Waiting for memory is expensive:

| Where the data is | Roughly |
|-------------------|---------|
| a register | free |
| L1 cache (tens of KB per core) | ~1 ns |
| L2 cache (around a MB) | ~3–5 ns |
| L3 / system cache (several MB to tens of MB) | ~10–40 ns |
| main memory | ~80–120 ns |

(Approximate, and varying a lot between chips. The ratios are what
matter: a trip to main memory costs as much as hundreds of additions.)

Memory moves in **cache lines**: 64 bytes on most x86 CPUs, 128 on Apple
silicon. Reading one byte brings in its whole line. The CPU's
**prefetcher** watches the addresses you read and fetches ahead when it
sees a pattern, so walking an array front to back is about as fast as
memory gets. Following pointers (a linked list, a tree of heap nodes, a
`Vec<Box<T>>`) defeats it: the next address isn't known until the
current load finishes.

Two consequences shape this chapter:

1. **Contiguous beats linked.** A `Vec` scan usually beats a `BTreeMap`
   or `HashMap` iteration, and often beats a lookup for small sizes
   (you measured that in Chapter 6 and Chapter 12's drill 5).
2. **Don't load what you don't use.** If a loop reads 20 bytes of a
   120-byte struct, 100 bytes of every cache line it loads are wasted.

## 5. Allocation awareness

Rust has no garbage collector and no hidden allocation. Every heap
allocation is a call you can see in the code, if you know what
allocates:

- `Box::new`, `Vec::new` *then push*, `String::new` *then push*;
- `format!`, `.to_string()`, `.to_owned()`, `.collect()` into a `Vec`
  or `String`, `.clone()` of anything that owns heap data;
- a `Vec`, `String` or `HashMap` **growing**: each growth is a new
  allocation plus a copy.

The habits that avoid them are small:

| Instead of | Write |
|------------|-------|
| `let mut v = Vec::new();` then pushing a known count | `Vec::with_capacity(n)` |
| building a new `String` every frame | `buffer.clear()` and reuse it: `clear` keeps the capacity |
| returning `Vec<String>` of pieces of the input | `impl Iterator<Item = &str>` borrowing them |
| `.collect()` just to loop again | keep the iterator |
| `map.get(&key.to_string())` | `map.get(key)`: a `HashMap<String, _>` can be queried with `&str` |
| `sort()` | `sort_unstable()`: no allocation (`sort` may allocate a buffer) |

Java developers should unlearn one thing here. On the JVM, allocating a
short-lived object is a pointer bump in a thread-local buffer, and the
garbage collector cleans up young objects cheaply in bulk. Rust's
default allocator is a general-purpose `malloc`: still fast, but each
allocation and free is a real call. The other side: no GC pauses, ever.

**Make it testable.** A global allocator that counts calls turns
"this loop doesn't allocate" into an assertion. The milestone and drill
2 use one: it's about 30 lines, and a small, real piece of `unsafe`
(section 8).

## 6. Data layout: arrays of structs, structs of arrays

The object-oriented layout is an **array of structs** (AoS): a
`Vec<Ship>`, each `Ship` holding everything about one ship. It reads
naturally, and it's right when code usually needs a whole ship at once.

A **struct of arrays** (SoA) stores one `Vec` per field:

```rust
struct Fleet {
    x: Vec<f32>,
    y: Vec<f32>,
    fuel: Vec<f32>,
    cold: Vec<ShipCold>,   // names, logs, manifests: rarely touched
}
```

Ship `i` is index `i` in every column. A loop that moves ships reads
only the position and fuel columns, and every byte of every cache line
it loads is a byte it uses.

On the reference machine, drill 3's movement step over a million ships
took about **1.7 ms with AoS and 0.68 ms with SoA**. Both do exactly the
same arithmetic; only the layout differs. At a thousand ships, which
fit in cache either way, the difference mostly disappears. Layout
matters when data outgrows the cache.

A middle ground is **hot/cold splitting**: keep a struct, but move the
rarely used fields (names, logs) behind it or into a separate `Vec`.
The hot struct shrinks, and more of them fit per cache line.

### What a type costs

`size_of::<T>()` tells you. A few rules worth knowing:

- Rust **reorders struct fields** to reduce padding (unless you write
  `#[repr(C)]`), so you don't have to sort them by size yourself.
- `String`, `Vec<T>` and `Box<[T]>` are 24, 24 and 16 bytes on a
  64-bit machine, *plus* their heap data elsewhere.
- **Niche optimization:** `Option<&T>`, `Option<Box<T>>` and
  `Option<NonZeroU32>` are the same size as the type inside. `None` uses
  a bit pattern the type can't have (null, or zero).
- An enum is as big as its largest variant, plus a tag. Chapter 11's
  `Box<TradeDialog>` was about exactly this.

## 7. Entity-component systems

An ECS takes SoA to its conclusion, and it's how most modern game
engines (including Bevy, the main Rust one) store their worlds:

- an **entity** is just an id, with no data and no methods;
- a **component** is plain data attached to an entity (`Position`,
  `Velocity`, `Fuel`), and each component type is stored in its own
  column;
- a **system** is a function that runs over every entity having some
  set of components: "everything with a `Position` and a `Velocity`
  moves". (ECS systems have nothing to do with Drift's star systems.)

Behavior comes from *which components an entity has*, not from a class
hierarchy. A ship that runs out of fuel loses its `Velocity` component,
and the movement system simply stops seeing it. Java developers will
recognize "composition over inheritance", taken all the way.

**Generational indices.** Entities are usually a slot index plus a
generation. Despawning bumps the slot's generation, so a stale handle
to a reused slot fails its lookup instead of silently reaching the new
occupant. That's the bug that raw indices (and C pointers) are prone to:
a use-after-free that the type system can't see.

**Why Rust and ECS fit.** A system that reads `Velocity` and writes
`Position` declares exactly that in its signature: `&Velocity`,
`&mut Position`. Bevy reads those declarations and runs systems in
parallel whenever their borrows don't conflict. It's the borrow rules
from Chapter 2, applied to scheduling.

Drill 4 builds a small ECS by hand. In the milestone, Drift moves part of
the way: dense tables sorted by id, with price history as a separate
column alongside the systems. It doesn't go all the way, because every
earlier chapter's tests hand out `&Ship` and `&StarSystem`. A full ECS
would change that public API. Discussion question 1 asks when that
trade would be worth it.

## 8. A guided tour of `unsafe`

`unsafe` does **not** turn off the borrow checker, type checking, or
any other check. It unlocks exactly five extra operations:

1. dereferencing a raw pointer (`*const T`, `*mut T`);
2. calling an `unsafe fn` (including foreign functions);
3. implementing an `unsafe trait` (`Send`, `Sync`, `GlobalAlloc`);
4. accessing a `static mut`;
5. reading a field of a `union`.

Each of these can cause **undefined behavior** (UB) if misused: reading
freed memory, two `&mut` to the same value, an invalid value of a type
(a `bool` that's 3). UB isn't "crashes": the optimizer assumes it never
happens, so a program with UB can do anything, including appearing to
work until a compiler upgrade.

An `unsafe` block is a promise: *I've checked the rules the compiler
can't*. The convention is a comment saying which rules and why they
hold:

```rust
// SAFETY: both indices are in bounds (checked above), and they're
// different, so the two `&mut` never alias.
unsafe { (&mut *base.add(i), &mut *base.add(j)) }
```

The goal is a **sound** interface: a safe function wrapping unsafe code
so that *no* caller, whatever they pass, can cause UB. `two_mut` checks
its indices and panics; it never trusts the caller. `Vec`, `split_at_mut`
and `Rc` are all built this way: unsafe inside, safe outside.

Edition 2024 makes some of this stricter. Inside an `unsafe fn`, the
compiler warns unless each unsafe operation has its own `unsafe { }`
block (so you can see exactly where they are), and taking a reference
to a `static mut` is an error by default.

**Miri** runs your tests in an interpreter that detects most UB:

```sh
rustup toolchain install nightly --component miri
cargo +nightly miri test -p ch13-drills --test d05_unsafe
```

**When do you need `unsafe`?** For Drift: never. For most application
code: never. It's for building safe abstractions the standard library
doesn't have (a custom allocator, a lock-free queue), and for calling C.
The milestone adds `#![forbid(unsafe_code)]` to Drift to make that a
compiler-checked promise. You'll still *read* unsafe code, in
dependencies and the standard library, and the `// SAFETY:` comments are
where to start.

## 9. Pitfalls for Java and Go developers

- **Benchmarking a debug build.** Always `--release` (or `cargo bench`,
  which is release). Debug Rust is often ten times slower or worse.
- **Expecting a JIT to fix it later.** There's no runtime optimization
  in Rust: what the compiler produced is what runs. The good news is no
  warm-up period either.
- **Optimizing without a profile.** In the reference, ships, travel and
  pricing math were a small part of the tick; storing price history was
  most of it. Nobody guessed that.
- **Reaching for `unsafe` to go faster.** It rarely does: iterators
  already avoid bounds checks, and the layout matters far more than
  any check. Measure before and after; if `get_unchecked` doesn't move
  the benchmark, take it out.
- **Macros as a substitute for generics.** If it can be a function, make
  it one.
- **Trusting a benchmark that changes its own input.** Drill 3's
  benchmark first used a real time step, and ships ran out of fuel as
  criterion repeated it, so later iterations did less work and the
  numbers drifted from run to run. Make every iteration do the same work.

## 10. Drills

```sh
cargo test -p ch13-drills --test d01_macros
cargo test -p ch13-drills --test d02_alloc
cargo test -p ch13-drills --test d03_layout
cargo test -p ch13-drills --test d04_ecs
cargo test -p ch13-drills --test d05_unsafe
cargo bench -p ch13-drills                      # after d03 passes
```

| Drill | Practices |
|-------|-----------|
| d01 macros | `hashmap!` with repetition and a trailing comma, `count!` as a compile-time constant, a recursive `max_of!` that evaluates each argument once, `assert_between!` with `stringify!` and an optional message, and an item-generating `id_type!` |
| d02 alloc | a report built with one allocation, a reused buffer, borrowing iterators, in-place sorting, and an interner, each checked by a counting allocator |
| d03 layout | the same fleet as AoS and SoA, stepped in lockstep and compared bit for bit, then benchmarked |
| d04 ecs | entities with generational ids, component columns, a query, and two systems |
| d05 unsafe | `two_mut` with raw pointers, a zero-copy `as_bytes`, and a fixed-capacity `StackVec` built on `MaybeUninit`, with drops counted |

Two stub tests pass before you start (a derive check and a size check).
In d01, each stub macro calls a helper, `unfinished()`, so the tests
compile; replace those calls as you write each macro. In d05, the stub
`Drop` is deliberately empty rather than `todo!()`: a panic inside
`drop` while a test is already failing aborts the whole test binary.

Then the [milestone](milestone/README.md).

## Further reading (optional)

- *The Little Book of Rust Macros*: <https://veykril.github.io/tlborm/>
- *The Rust Performance Book*, by Nicholas Nethercote:
  <https://nnethercote.github.io/perf-book/>
- *The Rustonomicon*, the guide to unsafe Rust:
  <https://doc.rust-lang.org/nomicon/>
- samply: <https://github.com/mstange/samply>
- Catherine West's RustConf 2018 closing keynote on ECS in Rust games,
  written up at <https://kyren.github.io/2018/09/14/rustconf-talk.html>
- Bevy's ECS documentation: <https://bevyengine.org/learn/>
