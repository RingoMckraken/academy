# Chapter 2: Ownership, borrowing, strings and slices

> **You'll learn** the ownership model: what it prevents, how to read its
> errors, and how to design signatures so you rarely hit them.
> **You'll build** cargo holds, markets, and the `World` that owns every
> ship and system, including your first real fight with the borrow checker.
> **Time:** about 6–8 hours. This is the chapter everything else rests on.
> Don't rush it.

---

## 1. Why ownership exists

Every language decides who frees memory and who may change shared data:

- **Java:** a garbage collector frees memory. Anyone holding a reference may
  mutate. Aliasing bugs show up at runtime (`ConcurrentModificationException`,
  data races) or not at all.
- **Go:** a garbage collector frees memory. Aliasing is unchecked. You've
  probably met the `append` bug, where two slices share a backing array
  until one of them grows. `go test -race` finds data races only if a test
  happens to trigger them.
- **Rust:** **no GC, and aliasing is checked at compile time.** Each value has
  exactly one owner, which frees it deterministically. References are
  checked so that nothing is ever both *shared* and *mutated* at once.

That second rule is the one to understand, not just memorize. Almost every
memory-safety and concurrency bug needs **aliasing + mutation** at the
same moment: iterator invalidation, use-after-free, data races. Rust bans
that combination, so you get the safety of a GC language at the speed of C,
with no runtime cost. What it costs is that some correct programs get
rejected, and you learn to restructure them. This chapter teaches that.

## 2. Ownership and moves

Three rules:
1. Every value has exactly one **owner** (a variable, a field, a Vec slot...).
2. Assigning or passing by value **moves** ownership. The source becomes unusable.
3. When the owner goes out of scope, the value is **dropped** (freed).

```rust
let a = String::from("Kestrel");
let b = a;                 // move: b owns the heap buffer now
println!("{a}");           // E0382: borrow of moved value `a`
```

A move is a shallow copy of the 24-byte `String` header (pointer, length,
capacity) plus the compiler's rule that `a` is dead. The heap bytes don't
move. Java copies references and lets both point at the same object. Rust
also copies a "reference" here, but forbids using the old one, so there's
never two owners.

**`Copy` types** (integers, floats, `bool`, `char`, and your own types that
derive `Copy`, like `ShipId`) are duplicated instead of moved. Both copies
stay usable. That's why Chapter 1 never hit a move error with ids.

**`Clone`** is the explicit deep copy: `let b = a.clone();`. It shows up in
the code because it may allocate. The visibility is deliberate.

**Drop is deterministic.** Values are freed at the end of their scope, in
reverse declaration order. Think of it as try-with-resources or Go's
`defer` applied to every value automatically. Files close, locks release
and sockets shut when their owner goes away. Chapter 8 relies on this for
database connections.

Function calls follow the same rules:

```rust
fn consume(s: String) { }   // takes ownership: dropped at the end of consume
fn inspect(s: &String) { }  // borrows: the caller keeps ownership
let name = String::from("Wren");
inspect(&name);              // fine, name still valid
consume(name);               // name moved in
inspect(&name);              // E0382
```

## 3. Borrowing: shared XOR mutable

A **reference** borrows a value without taking ownership:

| | Syntax | How many at once | Can mutate? |
|-|--------|------------------|-------------|
| shared borrow | `&T` | any number | no |
| mutable borrow | `&mut T` | **exactly one**, and no `&T` alongside | yes |

The mental model that works: **`&mut` is an exclusive lock checked at
compile time.** A `&T` is a read lock. While a read lock exists, nobody
writes. While the write lock exists, nobody else reads or writes. It has
zero runtime cost, because the compiler proves it statically.

**A borrow lasts until its last use** (non-lexical lifetimes), not until
the end of the block:

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];       // shared borrow starts
println!("{first}");     // ...last use: borrow ends here
v.push(4);               // fine: no borrow is alive any more
```

Move the `println!` after the `push` and it fails, because `push` may
reallocate and leave `first` dangling. This is the exact bug Java reports
at runtime as `ConcurrentModificationException`, and that Go simply allows.

**References can never dangle.** A reference can't outlive the value it
points to. Returning `&local` from a function is a compile error (E0515).
You return the owned value instead.

## 4. Signature design: the rules of thumb

Most borrow-checker pain comes from signatures that ask for the wrong
thing. Default to the weakest access that works:

| The function needs to... | Take | Example |
|--------------------------|------|---------|
| read it | `&T` | `fn total_mass(crates: &[Crate]) -> u32` |
| modify it in place | `&mut T` | `fn add_packaging(crates: &mut [Crate], extra: u32)` |
| keep it (store it, return it, move it elsewhere) | `T` | `fn add_ship(&mut self, ship: Ship)` |

And for the borrowed forms, take the most general type:

| Instead of | Take | Because |
|------------|------|---------|
| `&String` | `&str` | accepts literals, `&String`, and substrings |
| `&Vec<T>` | `&[T]` | accepts Vecs, arrays and sub-slices |
| `&Box<T>` | `&T` | the box is an implementation detail |

This works through **deref coercion**: the compiler turns `&String` into
`&str` and `&Vec<T>` into `&[T]` automatically at call sites.

**Returning:** return **owned** values (`String`, `Vec<T>`) when you're
creating something new. Return **borrowed** values (`&str`, `&T`,
`Option<&T>`) when the answer already lives inside an input. The caller
then can't modify or drop that input while holding your answer, which is
exactly the guarantee you want. For one reference input, the compiler
infers that the output borrows from it ("lifetime elision"). With two
reference inputs it sometimes needs a hint (`'a`). Chapter 7 covers that.

**Constructors** usually take `&str` and call `.to_string()` (as in Chapter
1). That always allocates, even if the caller had a `String` they were
going to throw away. Chapter 5 shows `impl Into<String>`, which avoids the
waste. Don't worry about it yet.

## 5. Strings

| | `String` | `&str` |
|-|----------|--------|
| what | owned, growable, heap buffer | borrowed view: pointer + length |
| like | `StringBuilder` that's also the string | a read-only window into someone's string |
| literals | — | `"abc"` is `&'static str`, living in the binary for the whole program |

Both are **always valid UTF-8**. That has consequences:

- **No integer indexing.** `s[3]` doesn't compile. With UTF-8, the "3rd
  character" isn't at byte 3 in general, and Rust won't pretend it is
  (Java hides this behind UTF-16 surrogate pairs, and Go's `s[3]` silently
  gives you a byte).
- **`s.len()` is bytes**, not characters. `"Ærø".len() == 5`.
- **Byte-range slicing works, but panics** if a range end falls inside a
  multi-byte char: `&"Ærø"[..1]` panics at runtime. Get boundaries from
  `char_indices()`, `find()`, `split*()` and similar. Never compute them
  by hand.
- **Three views:** `.bytes()` (u8), `.chars()` (Unicode scalar values), and
  grapheme clusters (what a human calls a character: needs the
  `unicode-segmentation` crate). For a game UI you mostly care about
  `chars()` and display width, which comes up in Chapter 11.
- **Case conversion can change length.** `'ß'.to_uppercase()` is `"SS"`. That's
  why `char::to_uppercase` returns an iterator.

Building strings:

```rust
let mut s = String::with_capacity(32);   // pre-size when you know roughly
s.push('K');                             // a char
s.push_str("estrel");                    // a &str
s.extend('ß'.to_uppercase());            // an iterator of chars
let t = format!("{s}-{:04}", 7);         // formatting allocates a new String
```

Most `&str` methods return **sub-slices of the input**, not new strings:
`trim`, `split`, `split_whitespace`, `strip_prefix`, `lines`. That's why
`first_word(&str) -> &str` can be zero-allocation. Drill 2 proves it.

## 6. Slices

`&[T]` is a borrowed view of a contiguous run of `T`: a pointer and a
length (a "fat pointer"). `&mut [T]` can change elements but not the
length. **A slice can never grow.** The thing Go programmers know as the
`append` aliasing bug can't happen.

```rust
let v = vec![10, 20, 30, 40];
let all: &[i32] = &v;          // &Vec<i32> coerces to &[i32]
let mid = &v[1..3];            // [20, 30]: out-of-range bounds panic
let (head, tail) = v.split_at(1);
if let Some((first, rest)) = v.split_first() { /* ... */ }
for w in v.windows(2) { /* [10,20], [20,30], [30,40] */ }
for c in v.chunks(3) { /* [10,20,30], [40] */ }
```

Methods to know exist: `iter`, `iter_mut`, `first`, `last`, `get` (returns
`Option`, no panic), `contains`, `binary_search`, `sort`/`sort_unstable`,
`reverse`, `rotate_left`/`rotate_right`, `swap`, `split_at_mut`,
`split_first_mut`, `get_disjoint_mut`. All of them are on slices, so `Vec`
and arrays get them for free.

**Prefer `.get(i)` (→ `Option`) to `[i]` (→ panic)** whenever the index
comes from outside your control.

## 7. Methods and the "whole struct" borrow

This is the borrow-checker problem you'll hit most in real code, and the
centerpiece of this chapter's milestone.

The compiler tracks borrows **per field** within a function body:

```rust
let a = &mut world.ships;      // borrows only world.ships
let b = &mut world.systems;    // borrows only world.systems: fine, disjoint
```

But it **doesn't look inside function bodies** when checking a call. A
`&mut self` method borrows *all* of `self`:

```rust
let ship = world.ship_mut(id)?;        // &mut world (all of it)
let system = world.system_mut(at)?;    // E0499: world is already mutably borrowed
ship.cargo.load(...);
```

The method signature is a contract: it says "I may touch anything in
`self`". The compiler holds you to the contract, not to what the body
happens to do. That's what makes it possible to change a method body
later without breaking callers.

Standard ways out, from most to least common:

1. **Access the fields directly** inside the type's own `impl`. Most of the time this is enough.
2. **A helper that takes the fields separately**, such as
   `fn pair(ships: &mut [Ship], systems: &mut [StarSystem], ...)`. Each
   borrow is disjoint by construction.
3. **One method that returns several borrows at once:**
   `fn parts_mut(&mut self) -> (&mut A, &mut B)`.
4. **Split the struct** so the fields that change together live together.
   Often this is the *real* fix: the borrow checker was pointing at a
   design smell.
5. **Indices instead of references.** Find positions first (`usize`),
   then borrow briefly. Game engines lean on this heavily (Chapter 13's
   ECS does).

## 8. Moving out of borrowed places

With only `&mut T`, you can't move a field out, because that leaves a hole
someone else might observe. You can **swap something in** and take the
old value:

```rust
use std::mem;
let old = mem::replace(&mut ship.name, String::from("Kestrel II")); // put new, get old
let log = mem::take(&mut station.log);   // put Default (empty Vec), get old: no allocation
mem::swap(&mut a, &mut b);               // exchange
let cargo = ship.cargo.take();           // Option::take: mem::take for Option, leaves None
```

And for two `&mut` into **one slice**, use the APIs that prove they don't
overlap:

```rust
let (left, right) = v.split_at_mut(3);               // [0..3) and [3..)
let (first, rest) = v.split_first_mut().unwrap();
let [a, b] = v.get_disjoint_mut([i, j])?;           // Err if i == j or out of range
```

## 9. About `.clone()`

`.clone()` makes most borrow errors go away, and it's not a sin. It's often
the right call for small values, cold paths and ids. The rule:

- **Clone deliberately**, when you actually want a second copy.
- **Don't clone to silence the borrow checker** in a hot path or on large
  data without first asking *why* it's complaining. The answer is often
  section 7 or 8.
- When learning: "clone to make it work, then come back and remove it" is a
  legitimate workflow. Leave a `// TODO(clone)` so you do come back.

`Rc`/`Arc` (shared ownership) are a different tool for a different
problem: Chapter 9.

## 10. Reading borrow-checker errors

The errors are good. Read the whole message, including the notes that
point at *where the earlier borrow started* and *where it's used later*.
`rustc --explain E0499` gives a full write-up of any code.

| Code | Means | Usual fix |
|------|-------|-----------|
| E0382 | use of moved value | borrow instead of move (`&x`); use the new owner; clone if you really need two |
| E0499 | two `&mut` at once | access fields directly; split borrows (sections 7 and 8); shorten the first borrow |
| E0502 | `&mut` while `&` is alive (or the reverse) | copy the small value out first; reorder; end the borrow earlier |
| E0505 | move while borrowed | finish using the borrow before moving |
| E0507 | move out of a borrow | `mem::take` / `replace` / `Option::take`; or borrow (`&self.x`) |
| E0515 | return a reference to a local | return the owned value |
| E0594/E0596 | mutate through `&` / non-`mut` binding | `let mut`, `&mut` |
| E0716 | temporary dropped while borrowed | bind the temporary to a `let` first |

Ask two questions of any borrow error: **who owns this value?** and
**what other borrow is alive right now, and why?** The fix nearly always
follows from the answers.

## 11. Pitfalls for Java and Go developers

- **Assignment moves.** `let b = a;` is not two references to one object.
- **`for x in vec` consumes the Vec.** Use `for x in &vec` (yields `&T`) or
  `for x in &mut vec` (yields `&mut T`) unless you mean to consume it.
- **Getters that return `&mut` lock the whole struct.** Rust code exposes
  `pub` fields or purpose-built methods more often than Java does (section 7).
- **Don't store references in structs yet.** `struct View { ship: &Ship }`
  needs lifetime annotations (Chapter 7), and it's usually the wrong design
  for long-lived state. Store owned data or ids.
- **Strings: `len()` is bytes, and byte slicing can panic.**
- **`&String`/`&Vec<T>` parameters** work but are unidiomatic, and clippy
  will tell you so.

## 12. Drills

```sh
cargo test -p ch02-drills --test d01_signatures
cargo test -p ch02-drills --test d02_strings
cargo test -p ch02-drills --test d03_slices
cargo test -p ch02-drills --test d04_borrow_puzzles  # uncomment one puzzle at a time
cargo test -p ch02-drills --test d05_mem
```

| Drill | Practices |
|-------|-----------|
| d01 signatures | choosing `T` / `&T` / `&mut T` (decide before you read each signature); `&[T]`, `&str`; returning borrows; what an owning API costs its callers |
| d02 strings | `String` vs `&str`, UTF-8, zero-copy slicing, building strings |
| d03 slices | the slice API, in-place mutation, returning sub-slices |
| d04 borrow puzzles | seven classic errors (E0382, E0499 ×2, E0502, E0507, E0515, E0594) |
| d05 mem | `mem::take`/`replace`, `Option::take`, `get_disjoint_mut`, enum state with owned data |

For d04: each puzzle's code is commented out so the file compiles as
delivered. Uncomment one puzzle at a time (Cmd+/), **predict** the error
code from the table in section 10, then compile and check whether you were right.

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The Book, chapter 4 (ownership) and 8 (collections and strings):
  <https://doc.rust-lang.org/book/>
- *Rust for Rustaceans* (Jon Gjengset), chapter 1. Excellent once this
  chapter has sunk in.
- `std::mem` docs: <https://doc.rust-lang.org/std/mem/>
