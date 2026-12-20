# Chapter 9: Smart pointers and interior mutability

> **You'll learn** what `Box`, `Rc`, `Weak`, `Cell`, `RefCell`,
> `OnceLock` and friends are for, which one to reach for, and why
> experienced Rust game developers mostly reach for **indices** instead.
> **You'll build** the lane graph two ways, a route planner using
> Dijkstra's algorithm, and ships that follow multi-hop routes.
> **Time:** about 8 hours.

---

## 1. The map

Ownership (Chapter 2) gives every value exactly one owner and checks
borrows at compile time. Smart pointers relax one rule each, at a cost:

| Type | Relaxes | Cost | Thread-safe version |
|------|---------|------|---------------------|
| `Box<T>` | "values live on the stack": puts one on the heap | one allocation | is already `Send`/`Sync` if `T` is |
| `Rc<T>` | "one owner": shared ownership, freed when the last owner goes | a counter, increments on clone | `Arc<T>` |
| `Weak<T>` | "references keep things alive": a pointer that doesn't own | `upgrade()` may return `None` | `sync::Weak<T>` |
| `Cell<T>` | "`&` means read-only", for `Copy` values: `get`/`set` | none, but no references inside | atomics (`AtomicU32`...) |
| `RefCell<T>` | "borrows are checked at compile time": checked at **runtime** instead | a flag per access; **panics** on a violation | `Mutex<T>`, `RwLock<T>` |
| `OnceCell<T>` | "`&` means read-only", just once: lazy initialisation | a check per access | `OnceLock<T>` |
| `Cow<'a, T>` | borrow or own, decided at runtime | an enum tag | (Chapter 7) |

**The thread-safety column matters.** `Rc`, `Cell`, `RefCell` and
`OnceCell` are **not** `Send` or `Sync`. One inside a struct makes the whole
struct single-threaded, and since Chapter 8 `World` must cross threads.

## 2. `Box`: heap allocation with one owner

Three reasons to box:

1. **Recursive types.** `enum Formula { Add(Formula, Formula) }` has
   infinite size, so the compiler rejects it (E0072). `Add(Box<Formula>,
   Box<Formula>)` is two pointers. Drill 1.
2. **Trait objects.** `Box<dyn PricingModel>` (Chapter 5): the concrete
   type's size isn't known, so it lives behind a pointer.
3. **Large values** you want to move cheaply (a move copies the pointer,
   not the contents), or to keep off a deep stack.

`Box<T>` is the only owner. Moving out of it is `*boxed`. There is no
reference counting and no runtime cost beyond the allocation.

## 3. `Rc` and `Weak`: shared ownership

```rust
let sol = Rc::new(StarSystem::new(..));
let a = Rc::clone(&sol);    // count = 2. Clones the *pointer*, not the system.
drop(sol);                  // count = 1
drop(a);                    // count = 0: the system is freed here
```

`Rc` gives shared ownership with **read-only** access (`&T`). That's
the price of sharing: if two owners could both get `&mut`, the aliasing
rules would be broken.

**Cycles leak.** If A owns B and B owns A, neither count reaches zero.
Rust is memory-safe but **not** leak-proof. The fix is a `Weak` in one
direction: it doesn't count as an owner, and `upgrade()` returns `None`
once the target is gone. The common shape is **strong pointers down,
weak pointers up** (parents own children; children can find their
parent). Drill 2.

Write `Rc::clone(&x)` rather than `x.clone()`. It's the same call, but it
tells the reader "cheap pointer copy", not "deep copy".

## 4. `Cell` and `RefCell`: interior mutability

Sometimes a method that is *logically* read-only needs to change
something inside: a cache, a counter, statistics. Interior mutability
allows mutation through `&self`:

```rust
struct Pricer {
    cache: RefCell<HashMap<u32, u64>>,
    computed: Cell<u32>,
}
impl Pricer {
    fn price(&self, stock: u32) -> u64 {
        // borrow() / borrow_mut() check the rules at runtime
    }
}
```

`RefCell` moves the borrow check to runtime. The rules don't change
(many readers *or* one writer), but breaking them is a **panic**
("already borrowed: BorrowMutError"), not a compile error. Keep each
`borrow()` as short as possible, and never call out to unknown code while
holding one. `try_borrow_mut` reports instead of panicking.

`Rc<RefCell<T>>` is the "shared, mutable object" combination: the
closest thing to an ordinary Java reference. It works. It also gives you
runtime panics, reference-counting overhead, and a type that can't cross
threads.

## 5. Why game code prefers indices

The Java instinct for a graph, a scene, or entities that refer to each
other is objects holding references to objects. In Rust that becomes
`Rc<RefCell<Node>>` with `Weak` back-edges, and it's painful: borrow
panics, `upgrade()` everywhere, nothing `Send`.

The idiomatic alternative is to **store everything in a `Vec` and refer
to it by index**:

```rust
struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Vec<(usize, u32)>>,   // edges[i] = neighbours of node i
}
```

- A handle is a number: `Copy`, no lifetimes, no borrow conflicts.
- Data is contiguous, which suits the CPU cache and is fast to iterate.
- The whole structure is `Send + Sync` if the data is.
- Serialising it is trivial, because indices are just numbers.

The risk is **stale indices**: remove item 3, reuse the slot, and an old
"3" points at the wrong thing. A **generational arena** stores a
generation per slot and in each handle, so stale handles are detected
(drill 4). Bevy's `Entity`, `slotmap`, `thunderdome` and most ECS crates
are this idea. Chapter 13 builds on it.

## 6. `OnceLock`: a cache behind `&self`, thread-safe

The milestone caches the lane graph inside `World`: build it the first
time a route is asked for, rebuild after lanes change. Building happens
inside `fn route(&self)`, so it needs interior mutability, and `World`
must stay `Sync`:

```rust
lane_graph: OnceLock<IndexGraph>,

pub fn route(&self, from: SystemId, to: SystemId) -> Option<Route> {
    self.lane_graph.get_or_init(|| IndexGraph::from_world(self)).route(from, to)
}
pub fn add_lane(&mut self, ..) {
    self.lane_graph = OnceLock::new();   // invalidate: we have &mut, no tricks needed
    ..
}
```

`RefCell<Option<IndexGraph>>` would do the same job and make `World`
`!Sync`. The compiler would tell you, at the first `tokio::spawn`.

## 7. Dijkstra in Rust

```rust
let mut queue = BinaryHeap::new();              // a max-heap
queue.push(Reverse((0u32, start)));             // Reverse makes it min-first
while let Some(Reverse((cost, node))) = queue.pop() {
    if cost > best[node] { continue; }          // an outdated entry
    for &(next, length) in &edges[node] { /* relax */ }
}
```

- Costs must be `Ord` to go in a heap. `f64` isn't (NaN), so Drift rounds
  lane lengths up to whole numbers. The alternative is a wrapper with a
  `total_cmp`-based `Ord`.
- Tuples compare element by element, so `(cost, node)` also breaks ties
  by node index: deterministic routes for free.
- Instead of decreasing keys in place (which `BinaryHeap` can't do), push
  duplicates and skip the stale ones when popped.

## 8. Pitfalls for Java and Go developers

- **Reaching for `Rc<RefCell<_>>` first.** It's the last resort, not the
  default. Ask: can one thing own this, and the others use an index or
  an id?
- **Holding a `borrow()` across a call** that might `borrow_mut()` the
  same cell: a runtime panic far from the cause.
- **Assuming `Rc` cycles get collected.** They don't. There's no
  collector.
- **Caching with `RefCell` in a type that must be `Sync`.** Use
  `OnceLock`, `Mutex` or atomics.
- **`.clone()` on an `Rc` "to make the borrow checker happy"** when a
  reference would do. Cheap isn't free: every clone is an atomic or
  non-atomic increment, and it hides who owns what.

## 9. Drills

```sh
cargo test -p ch09-drills --test d01_box
cargo test -p ch09-drills --test d02_rc_weak
cargo test -p ch09-drills --test d03_refcell
cargo test -p ch09-drills --test d04_arena
cargo test -p ch09-drills --test d05_dijkstra
```

| Drill | Practices |
|-------|-----------|
| d01 box | a recursive `Formula` enum: eval, size, Display, and a `simplify` that moves out of boxes |
| d02 rc weak | a chain of command with strong-down, weak-up links, counts, and freeing a tree |
| d03 refcell | a cache behind `&self` with `RefCell` + `Cell`, `try_borrow_mut`, the runtime panic |
| d04 arena | a generational arena with a free list: stale handles can't see reused slots |
| d05 dijkstra | shortest paths with `BinaryHeap<Reverse<_>>` on an index graph, a 10,000-node grid |

(One test in d03 passes before you start: it demonstrates the
`RefCell` panic, and it's meant to.)

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The Book, chapter 15 (smart pointers):
  <https://doc.rust-lang.org/book/ch15-00-smart-pointers.html>
- "Learn Rust With Entirely Too Many Linked Lists", the classic tour of
  why pointer-based structures are hard in Rust: <https://rust-unofficial.github.io/too-many-lists/>
- Catherine West's RustConf 2018 talk on game architecture and ECS, the
  origin of "use indices": <https://kyren.github.io/2018/09/14/rustconf-talk.html>
