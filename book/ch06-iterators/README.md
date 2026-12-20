# Chapter 6: Iterators, closures and collections

> **You'll learn** to write data processing as iterator chains, how
> closures capture their environment (and why there are three `Fn` traits),
> which collection to reach for, and how to write your own iterators and
> collections.
> **You'll build** a living economy: markets that produce and consume each
> tick, prices with history, trade-route suggestions, and a market table
> with sparklines.
> **Time:** about 6–8 hours.

---

## 1. The `Iterator` trait

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // ...and about 75 provided methods: map, filter, zip, sum, collect, ...
}
```

One required method, `next`, returns `Some(item)` until the sequence ends,
then `None`. Everything else is a default method built on `next`, so any
type that implements `next` gets all of them. Drill 4 does this.

### Three ways to iterate a collection

| Call | Yields | The collection afterwards |
|------|--------|---------------------------|
| `v.iter()` / `for x in &v` | `&T` | unchanged |
| `v.iter_mut()` / `for x in &mut v` | `&mut T` | modified in place |
| `v.into_iter()` / `for x in v` | `T` | **consumed** (moved) |

`for x in collection` calls `IntoIterator::into_iter(collection)`. Whether
you get references or values depends on whether you wrote `&v`, `&mut v`
or `v`. That's the ownership rules from Chapter 2 applied to loops.

### Laziness

```rust
let squares = (1u64..).map(|x| x * x).filter(|sq| sq % 3 == 0);  // nothing has run yet
let first_five: Vec<u64> = squares.take(5).collect();            // now it runs, 15 items in
```

Adapters (`map`, `filter`, `take`, ...) build a new iterator wrapping the
old one, and do no work. **Consumers** (`collect`, `sum`, `count`,
`for`, `find`, ...) pull items through. That's why `(1..)`, an *infinite*
range, is fine. Java Streams behave the same way. Go, until `iter.Seq`
(1.23), had nothing like it.

Forgetting to consume is a classic bug, and the compiler warns about it:
`iter.map(|x| println!("{x}"));` does nothing (`unused_must_use`).
Use a `for` loop when you want side effects.

## 2. Adapters cheat sheet

| Want | Use |
|------|-----|
| transform each | `map` |
| keep some | `filter`, `filter_map` (map + drop `None`s) |
| flatten nested | `flat_map`, `flatten` |
| first n / skip n / while | `take`, `skip`, `take_while`, `skip_while` |
| with index | `enumerate` |
| pair up two sequences | `zip` |
| sliding pairs (slices) | `slice.windows(2)`, `slice.chunks(n)` |
| running state | `scan` |
| backwards | `rev` (needs `DoubleEndedIterator`) |
| every nth | `step_by` |
| join two sequences | `chain` |
| peek ahead | `peekable` |
| copy out of `&T` | `copied` (for Copy types), `cloned` |
| **consume:** total | `sum`, `product`, `count` |
| **consume:** best | `min`, `max`, `min_by_key`, `max_by`, ... |
| **consume:** search | `find`, `find_map`, `position`, `any`, `all` |
| **consume:** fold into anything | `fold`, `reduce` |
| **consume:** into a collection | `collect`, `partition`, `unzip` |

**Loop or chain?** Both are idiomatic. Chains suit pipelines (filter, map,
sum). Loops suit complicated control flow, early returns with side
effects, or several mutable accumulators. If a chain needs comments to
follow, it probably wants to be a loop.

### Zero-cost

Iterator chains compile to the same machine code as hand-written loops,
and sometimes better, because `iter()` over a slice lets the compiler drop
bounds checks that `v[i]` would need. There's no allocation per stage and
no boxing. Each adapter is a concrete generic type (`Filter<Map<Iter<..>>>`),
monomorphized (Chapter 5) and inlined.

## 3. `collect` builds anything

`collect` creates whatever type implements `FromIterator` for the item
type. You choose the type with an annotation or the turbofish:

```rust
let names: Vec<&str> = systems.iter().map(|s| s.name.as_str()).collect();
let by_id: HashMap<SystemId, &StarSystem> = systems.iter().map(|s| (s.id, s)).collect();
let parsed: Result<Vec<u32>, _> = tokens.iter().map(|t| t.parse::<u32>()).collect();
let joined = words.iter().copied().collect::<Vec<_>>().join(" ");
```

`Result<Vec<T>, E>` and `Option<Vec<T>>` are the important ones: they
stop at the **first** failure. That's how you `?` a whole sequence:
`let values: Vec<u32> = tokens.iter().map(|t| t.parse()).collect::<Result<_, _>>()?;`

Drill 5 implements `FromIterator` for your own type, and Drift's
`RingBuffer` does too.

## 4. Closures

```rust
let threshold = 10;
let above = |r: i32| r > threshold;         // captures `threshold` by reference
let mut seen = Vec::new();
let mut record = |x| seen.push(x);          // captures `seen` by mutable reference
let owned = move || name;                   // takes ownership of `name`
```

A closure is an anonymous struct holding its captures, plus a call method.
The compiler picks the trait from what the body *does*:

| Trait | Body | Called | Example |
|-------|------|--------|---------|
| `Fn` | only reads captures | any number of times, even from several threads | `\|r\| r > threshold` |
| `FnMut` | mutates captures | any number of times, one call at a time | `\|x\| seen.push(x)` |
| `FnOnce` | moves a capture out | once | `move \|\| name` (returns `name`) |

`Fn` ⊂ `FnMut` ⊂ `FnOnce`: every `Fn` closure can be used where an
`FnMut` is wanted, and so on. **When accepting a closure, ask for the
weakest trait you can**: `FnOnce` if you call it once, `FnMut` if you call
it repeatedly, and `Fn` only if you need shared or concurrent calls.

**`move`** makes the closure own its captures instead of borrowing them.
It's needed whenever the closure **outlives the scope** it was made in:
returned from a function, stored in a struct, or sent to a thread
(Chapter 10). Without it you get E0373, "closure may outlive the current
function".

**Returning closures.** Each closure has its own unnamable type, so return
`impl Fn(u32) -> u32` (one concrete closure) or `Box<dyn Fn(u32) -> u32>`
(any closure, chosen at runtime). Collections of different closures need
the `Box<dyn Fn>`. That's Chapter 5's static-vs-dynamic choice again.

Compared with Java lambdas: Java captures only effectively-final locals,
and lambdas can't mutate them. Rust closures can mutate (`FnMut`), and the
borrow checker makes sure nothing else touches the variable meanwhile.
Compared with Go: Go closures capture by reference, always, with no
checking, which is the source of the classic loop-variable bug (fixed in
Go 1.22). Rust's capture rules make that bug a compile error.

## 5. Collections

| Need | Rust | Notes |
|------|------|-------|
| a list | `Vec<T>` | the default for almost everything |
| a queue / deque | `VecDeque<T>` | O(1) at both ends |
| lookup by key | `HashMap<K, V>` | O(1) average. **Iteration order is random**, a different order every run. |
| sorted keys, ranges, stable order | `BTreeMap<K, V>` | O(log n), and iterates in key order |
| membership | `HashSet<T>` / `BTreeSet<T>` | sets, with `union`, `intersection`, `difference` |
| priority queue | `BinaryHeap<T>` | **max**-heap. Wrap in `Reverse` for min-first. |

**HashMap's random order is deliberate.** Hashing is seeded per process to
resist hash-flooding attacks. If order is visible anywhere (UI, saves,
tests, logs you diff), use `BTreeMap` or sort.

### The entry API

One lookup to "get or insert, then modify":

```rust
*counts.entry(word).or_insert(0) += 1;              // count
groups.entry(home).or_default().push(ship);          // group (or_default needs V: Default)
cache.entry(key).or_insert_with(|| expensive());     // insert lazily
```

Compare Java's `map.merge(k, 1, Integer::sum)` or `computeIfAbsent`, and
Go's `m[k]++` (which works because missing keys read as zero).

### Keys

A `HashMap` key must be `Hash + Eq`, and a `BTreeMap` key must be `Ord`.
Derive them on your id newtypes. **Tuples** of key types are keys too:
Drift keys price history by `(SystemId, Commodity)`. Don't mutate a key
after inserting it (you can't, through the map, which helps).

## 6. Writing your own iterator

```rust
pub struct Iter<'a, T, const N: usize> { ring: &'a RingBuffer<T, N>, front: usize, back: usize }

impl<'a, T, const N: usize> Iterator for Iter<'a, T, N> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> { ... }
}
```

Then, optionally:

- `size_hint` that's exact, plus `impl ExactSizeIterator`, gives you `.len()` and lets `collect` allocate once.
- `impl DoubleEndedIterator` (`next_back`) gives you `.rev()`.
- `impl IntoIterator for &MyCollection` makes `for x in &collection` work.
- `impl FromIterator<T> for MyCollection` makes `.collect()` work.
- `impl Extend<T>` makes `.extend(iter)` work.

The `'a` on `Iter` says "this iterator borrows a ring buffer". Each
yielded `&'a T` points into that buffer, so the buffer can't change while
the iterator exists. Chapter 7 is entirely about lifetimes like this one.

**Extension traits** add adapters to every iterator: define
`trait PairsExt: Iterator { fn pairs(self) -> Pairs<Self> {..} }` and
`impl<I: Iterator> PairsExt for I {}`. That's how the `itertools` crate works.

### Const generics

`RingBuffer<T, const N: usize>` makes the capacity part of the type, like
`[T; N]`. The storage is an inline array with no heap allocation, and
`RingBuffer<Credits, 32>` and `RingBuffer<Credits, 64>` are different types.
Use const generics when a size is fixed at compile time and you want it
checked by the type system.

## 7. Vec or map? A measured decision

The milestone moves `World`'s systems and ships from `Vec`s to `BTreeMap`s
keyed by id. Is that faster? Measure it, don't guess:

```sh
cargo test --release --test ch06_measure -- --ignored --nocapture                  # your Drift
cargo test -p ch06-milestone --release --test ch06_measure -- --ignored --nocapture # the reference
```

On the machine this book was written on:

```text
    4 systems: World::system      1.8 ns/lookup, Vec scan      0.9 ns/lookup
   16 systems: World::system      4.0 ns/lookup, Vec scan      1.8 ns/lookup
   64 systems: World::system      5.6 ns/lookup, Vec scan      5.1 ns/lookup
  256 systems: World::system      7.4 ns/lookup, Vec scan     20.2 ns/lookup
 1024 systems: World::system      8.4 ns/lookup, Vec scan     67.7 ns/lookup
```

At Drift's current four systems, **the Vec is faster**. A linear scan
through a few cache-friendly elements beats walking a tree. The map
overtakes it at around 64 systems. So the case for the map isn't
speed today. It's:

1. **Correctness.** Keys are unique by construction. With a `Vec`, two
   systems with the same id was a possible, silent bug.
2. **Determinism.** Iteration is in id order, whatever order things were
   added in.
3. **Scale later.** Chapter 7 loads galaxies from files, and nothing stops
   those from having hundreds of systems.
4. **Encapsulation.** `systems()` now returns `impl Iterator`, so the next
   change of storage won't touch any caller.

That's the habit to build: **measure, then decide, and write down why**.
"Maps are O(1)" is true in the limit, and wrong at n = 4.

## 8. Pitfalls for Java and Go developers

- **`.iter()` vs `.into_iter()`.** `into_iter()` on a `Vec` consumes it.
  On a `&Vec` it yields references. When in doubt, `iter()`.
- **`filter`'s double reference.** `v.iter().filter(|x| ..)` gives `x: &&T`.
  Patterns help: `|&&n| n > 0` for Copy types, or just let auto-deref work.
- **Collecting just to iterate again.** `v.iter().map(..).collect::<Vec<_>>().iter().filter(..)`
  allocates for nothing. Keep chaining.
- **`max_by_key` returns the *last* maximum, and `min_by_key` the *first*
  minimum.** When ties matter, read the docs, or break ties explicitly in the key.
- **Floats aren't `Ord`.** `max()` doesn't work on `f64`. Use
  `max_by(|a, b| a.total_cmp(b))`.
- **Relying on HashMap order.** It differs between runs. Your tests will
  pass on Tuesday and fail on Wednesday.
- **`impl Trait` return with a `todo!()` body** doesn't compile, because
  `!` isn't an iterator or a closure. Stub with a concrete type or a
  placeholder closure.

## 9. Drills

```sh
cargo test -p ch06-drills --test d01_adapters
cargo test -p ch06-drills --test d02_closures
cargo test -p ch06-drills --test d03_collections
cargo test -p ch06-drills --test d04_custom_iterators
cargo test -p ch06-drills --test d05_collect
```

| Drill | Practices |
|-------|-----------|
| d01 adapters | one chain per function, no loops: map, filter, min_by_key, position, windows, scan, zip, step_by, take_while, infinite ranges, rev |
| d02 closures | `Fn`/`FnMut`/`FnOnce` bounds, returning closures, `move`, composing, `Box<dyn Fn>` pipelines, key closures |
| d03 collections | entry API, `BTreeMap` grouping, set intersection, `VecDeque`, `BinaryHeap` + `Reverse`, multi-key sorting |
| d04 custom iterators | `impl Iterator`, `IntoIterator` for `&T` and `T`, an adapter with an extension trait |
| d05 collect | into `Result`/`Option`/maps/`String`, `partition`, `unzip`, `fold`, your own `FromIterator` |

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The Book, chapter 13 (closures and iterators):
  <https://doc.rust-lang.org/book/ch13-00-functional-features.html>
- The `Iterator` docs. Skim the method list once:
  <https://doc.rust-lang.org/std/iter/trait.Iterator.html>
- `std::collections`, including the "when should you use which collection"
  guide at the top of the module page:
  <https://doc.rust-lang.org/std/collections/>
