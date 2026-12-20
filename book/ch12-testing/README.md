# Chapter 12: Testing in depth

> **You'll learn** what each kind of Rust test is for (unit, integration,
> doc), fakes built on traits and why they usually beat mocks, property
> testing with `proptest` (strategies, shrinking, regression files),
> snapshot testing with `insta`, deterministic replay as a test tool,
> testing against a real database, measuring with `criterion`, and
> coverage with `cargo-llvm-cov`.
> **You'll build** a journal that records every order and replays a whole
> game exactly, a stable text dump of the world, a seeded galaxy
> generator, property tests over the economy, cargo, routes and saving,
> snapshot tests for your screens, and a benchmark baseline for
> `World::advance` that Chapter 13 will try to beat.
> **Time:** about 10 hours.

You've written tests in every chapter, but each one checked an example
you thought of. This chapter is about tests that think of examples *for*
you, tests that check output too big to write by hand, and tests that
turn a bug you saw once into one you can run a thousand times. Expect at
least one of the new tests to find a real bug in code you wrote chapters
ago. It did in the reference.

---

## 1. Three places a test can live

| Kind | Where | Sees | Good for |
|------|-------|------|----------|
| Unit | `#[cfg(test)] mod tests` inside the file | private items too | one module's internals: a parser's helper, a ring buffer's wraparound |
| Integration | `tests/*.rs`, each file its own crate | the public API only | behavior through the front door: the milestone tests |
| Doc | ```` ``` ```` blocks in `///` comments | the public API only | examples that must stay true: the reader's first contact with an item |

Coming from Java, the surprise is unit tests living *in the same file* as
the code. `#[cfg(test)]` compiles the module only for `cargo test`, so it
costs nothing in a release build, and it can test private functions
without making them `pub` or package-private. Go puts `_test.go` files
next to the code for the same reason.

Integration tests are each compiled as a separate crate that depends on
yours. That's why they can only use what's `pub`, and why the milestone
tests have always been a check on your *API*, not just your logic.

Useful commands:

```sh
cargo test                       # everything
cargo test -p drift market       # only tests whose path contains "market"
cargo test --test ch12_replay    # one integration test file
cargo test --doc                 # only doc tests
cargo test -- --nocapture        # show println! output from passing tests
cargo test -- --test-threads=1   # run serially (rarely the right fix)
```

## 2. Doc tests

Every ```` ``` ```` block in a doc comment is compiled and run by
`cargo test --doc`, as if it were a tiny integration test. Documentation
that's checked like this can't rot.

````rust
/// Parses a percentage like `"45%"`.
///
/// ```
/// # use mycrate::Percent;          // a `# ` line runs but isn't shown in docs
/// assert_eq!("45%".parse::<Percent>().unwrap().value(), 45);
/// ```
````

The fence can take an attribute:

| Fence | Meaning |
|-------|---------|
| ```` ```text ```` | not Rust: don't compile it |
| ```` ```no_run ```` | compile it, don't run it (it opens a terminal, say) |
| ```` ```should_panic ```` | must panic |
| ```` ```compile_fail ```` | must **not** compile |
| ```` ```ignore ```` | skip it (a smell: prefer `no_run` or `text`) |

`compile_fail` is the interesting one. It's how you test that the type
system *forbids* something, like constructing a `Percent(150)` past a
private field. It has a weakness: it passes if compilation fails for
*any* reason, including a typo. Keep these examples tiny.

`should_panic` has the same weakness: it passes on *any* panic. In drill
1 it even passes before you've written the function, because `todo!()`
panics. In a `#[test]` you can write
`#[should_panic(expected = "non-zero")]` to check the message; doc tests
can't.

## 3. Fakes, not mocks

A test needs to control what a piece of code depends on: the time, the
network, the random number generator. In Rust the seam is a **trait**,
as it has been since Chapter 5 (`Rng`, `PricingModel`). The test passes
its own implementation.

There are two kinds of stand-in:

- A **mock** is programmed with expected calls ("`send` will be called
  once with these arguments, return Ok") and fails if they don't happen.
  Mockito in Java, `gomock` in Go, `mockall` in Rust.
- A **fake** is a small, real implementation that works in a simple way:
  an in-memory store, a clock that only moves when told to, a notifier
  that records messages instead of sending them. The test checks the
  *outcome*.

Prefer fakes. A mock test breaks when you refactor *how* the code calls
its dependency, even though *what* it does is unchanged; a fake test
doesn't. Mocks earn their keep when the call itself is the behavior,
such as "exactly one payment request was sent", and even then a
recording fake usually does the job.

Two Rust-specific details come up immediately:

**Interior mutability.** A notifier's `send(&self, ..)` takes `&self`,
like any real client would. A fake that records must change itself
through `&self`, which means `RefCell` (or `Cell` for `Copy` values).
This is one of the legitimate uses of Chapter 9's tools: the mutation is
invisible to the code under test.

**Keeping a handle on the fake.** If `FuelMonitor<C: Clock>` takes its
clock by value, the test gives the fake away and can't advance it. Two
fixes:

```rust
// 1. A blanket impl: a reference to a clock is a clock.
impl<T: Clock + ?Sized> Clock for &T {
    fn now(&self) -> u64 { (**self).now() }
}
let clock = FakeClock::new();
let mut monitor = FuelMonitor::new(&clock, ..);   // lends it
clock.advance(60);                                 // still ours

// 2. Shared ownership: Rc<FakeClock> in the test, Rc<dyn Clock> inside.
```

The first is zero-cost and is what the drill uses. `?Sized` lets it work
for `&dyn Clock` too.

You've already seen the async version: tokio's paused clock in Chapters
8 and 10 is a fake clock built into the runtime.

## 4. Property tests

An example test says "for *this* input, expect *that* output". A property
test says "for *every* input, *this* is true", and checks it against
hundreds of generated inputs. The library is `proptest`.

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn decode_undoes_encode(text in ".*") {          // a regex is a strategy
        prop_assert_eq!(decode(&encode(&text)), text);
    }
}
```

### Strategies

A **strategy** generates values and knows how to shrink them. They
compose:

```rust
any::<u32>()                                         // any value of the type
0u32..100                                            // a range
"[a-z]{1,12}"                                        // strings matching a regex
prop::collection::vec(any::<u8>(), 0..50)            // vectors of 0 to 49 items
prop::sample::select(vec!["Sol", "Vega"])            // one of these
(any::<u32>(), "[a-z]+")                             // tuples of strategies
s.prop_map(|n| Thing::new(n))                        // transform the values
prop_oneof![a, b, c]                                 // one of several strategies
```

A good strategy produces the *interesting* inputs often. Random strings
almost never contain a repeated character, so a run-length encoder
tested on `".*"` mostly sees runs of length 1. Drill 3 has you write a
strategy that makes runs on purpose.

### Shrinking

When a property fails, proptest doesn't report the random 40-element
vector that failed. It **shrinks** it: tries smaller and simpler inputs,
keeping each one that still fails, until nothing smaller fails. You get
the *minimal* counterexample:

```text
Test failed: attempt to add with overflow.
minimal failing input: prices = [
    3173797283,
    1121170013,
]
```

Two numbers, each a valid `u32`, whose sum isn't. The bug is obvious
from the input alone. That's the real value of property testing: not
finding a failure, but finding the *simplest* one.

### Regression files

Proptest saves the seed of every failure to a `.proptest-regressions`
file next to the test, and replays those first on every later run. A
bug it found once stays tested even after random generation moves on.
**Commit these files.**

### What properties to look for

"For every input, something is true" is hard to apply to a blank page.
These shapes cover most real properties:

| Shape | Example in Drift |
|-------|------------------|
| **Round trip**: undo gives back the original | `parse_command(&cmd.to_string()) == Ok(cmd)`; save then load |
| **Invariant**: something always holds | a hold never exceeds capacity; goods are never created or destroyed by trading |
| **Never panics** on any input | the command parser and galaxy parser on arbitrary text |
| **Oracle**: agrees with a slow, obvious version | binary search agrees with a linear scan |
| **Metamorphic**: related inputs, related outputs | the route A→B is as long as B→A; going via C is never shorter |
| **Economic**: no free lunch | buying and selling straight back never makes money |

Notice what's missing: the *exact* answer. Properties rarely say what
the right price is. They say what no correct price could violate. Keep
example tests for the exact answers.

### Cost

Each property runs 256 cases by default. For slow ones (anything that
opens a database or simulates hundreds of ticks), lower it:

```rust
proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]
    // ...
}
```

Set `PROPTEST_CASES=10000` in the environment for an occasional deep
run.

## 5. Snapshot tests

Some output is tedious to assert by hand: a rendered screen, a report, a
large `Debug` dump. A **snapshot test** saves the output to a file the
first time, you review it once by eye, and from then on any change fails
with a diff. The library is `insta`.

```rust
#[test]
fn the_market_screen() {
    insta::assert_snapshot!(render_to_text(&app));
}
```

The workflow:

```sh
cargo install cargo-insta             # once
cargo insta test --review             # run tests, then review each new or changed snapshot
```

1. The first run finds no snapshot. It writes `snapshots/<name>.snap.new`
   and fails.
2. `cargo insta review` shows each one. **Read it**, check it's right,
   and accept: it becomes `<name>.snap`. Commit it.
3. Later runs compare against the `.snap`. A change shows a diff. If the
   change was intended, review and accept again.

In CI (when the `CI` environment variable is set) insta never writes
files; a missing or different snapshot just fails.

**The danger is step 2.** A snapshot test is only as good as the review
of its snapshot. Accepting without reading records whatever the code
does today as correct, bugs included. Drill 4 has one snapshot for you
to create, and asks you to check the arithmetic before accepting.

**Snapshots need deterministic output.** Anything that varies between
runs breaks them: timestamps, random seeds, and **`HashMap` iteration
order**, which is randomized per process in Rust (to resist
denial-of-service attacks on hash tables). Sort before you print. Insta
also has *redactions* for values like timestamps, but not printing them
is simpler.

## 6. Determinism: dumps, golden masters and replay

Drift's simulation has no hidden randomness: the RNG is seeded and only
used to build the starting world, and `World::advance` is a pure
function of the world. That makes three tools possible.

**A dump.** A stable text form of everything that makes a world *this*
world: tick, credits, every market, every ship and its route, price
history. Two worlds are the same game exactly when their dumps are
equal. That's a better equality check than `PartialEq` here, because a
failure prints a readable diff. The trap is `HashMap`: price history is
keyed by `(SystemId, Commodity)` in a `HashMap`, so the dump must sort
it. One of the milestone tests builds the same world twice and compares
dumps precisely to catch this.

**A golden master.** Run a scripted game and snapshot the final dump.
Any change to the rules (prices, production, travel time) shows up as a
diff. That's a test with no assertions about *what's correct*, only
about *what changed*. It's how you refactor something you don't fully
understand without changing its behavior. Chapter 13 relies on it
heavily.

**A journal and replay.** Record every order with the tick it was given
at; replaying the orders on the same starting world reproduces the game
exactly. A player's bug report becomes a short text file:

```text
drift-journal 1
at 0 ship 1: buy 10 water
at 0 ship 1: go vega
at 6 ship 1: sell all water
end 10
```

and a test that loads it fails in a millisecond. Game studios use the
same idea for multiplayer (lockstep networking sends only inputs) and
for replays.

Replay only works if *everything* that affects the world goes through
the record. A bug where some code path changes the world without
journaling it is invisible until a replay diverges, which is exactly
what the property test `every_game_replays_exactly` looks for.

## 7. Testing against the real database

Chapter 8's tests already ran against a real libsql database in memory.
That's the right default:

- **Don't mock SQL.** A mock repository that returns canned rows tests
  that your code calls the mock, not that your SQL is right. A typo in a
  column name passes.
- **One database per test.** `Store::in_memory()` gives each test its
  own, so tests can run in parallel with no shared state and no cleanup.
- **Round-trip properties beat examples.** "Save then load gives back the
  same dump, for any game" covers every column at once, including the
  ones added in later migrations.

There's one wrinkle with property tests. `proptest!` bodies are
synchronous, so a property that saves needs its own runtime:

```rust
let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
runtime.block_on(async { /* save and load */ })
```

A current-thread runtime is cheap to build, so a fresh one per case is
fine.

## 8. Measuring: benchmarks with criterion

"Is this faster?" is a measurement, not an opinion. Chapter 6 used a
rough timing test; `criterion` does it properly. It warms up, runs the
code many times, discards outliers, reports a confidence interval, and
compares with the previous run.

```rust
use std::hint::black_box;
use criterion::{Criterion, criterion_group, criterion_main};

fn lookup(c: &mut Criterion) {
    let list = stations(1000);
    c.bench_function("linear 1000", |b| {
        b.iter(|| find_linear(black_box(&list), black_box("Station 7")))
    });
}

criterion_group!(benches, lookup);
criterion_main!(benches);
```

with this in `Cargo.toml`, because criterion replaces the built-in
benchmark harness (which is still unstable). Forget `harness = false`
and `cargo bench` silently runs nothing: "running 0 tests".

```toml
[[bench]]
name = "lookup"      # benches/lookup.rs
harness = false
```

Things that matter:

- **`black_box`** hides a value from the optimizer. Without it, the
  compiler may see that the inputs never change, compute the answer once,
  and you'll benchmark an empty loop.
- **Setup outside the timing.** `b.iter_batched(setup, routine, size)`
  runs `setup` untimed. Use it when the routine consumes or changes its
  input, like `World::advance` on a fresh clone.
- **Baselines.** `cargo bench -- --save-baseline before`, make your
  change, then `cargo bench -- --baseline before` shows the difference
  with a verdict (improved, regressed, no change).
- **Benchmarks always build in release mode.** Never time a debug build.
- **Noise is real.** Close other programs; distrust a 3% "improvement".
  Criterion's confidence interval tells you when a difference is noise.

Measure *across sizes*, not at one size. Drill 5 compares a linear scan
with binary search at 4, 16, 64, 256 and 4096 items. The interesting
answer is where the lines cross, not which one wins at 4096.

## 9. Coverage

```sh
cargo install cargo-llvm-cov
cargo llvm-cov --html          # report in target/llvm-cov/html/index.html
```

Coverage tells you what your tests *never ran*. That's useful: an
uncovered error branch is an untested error branch. It doesn't tell you
what they *checked*. A test that calls everything and asserts nothing
scores 100%. Use it to find gaps, not as a target.

The mutation checks this book has done after every chapter (break the
code on purpose and see if a test fails) are the stronger check.
`cargo-mutants` automates them, if you're curious.

## 10. Pitfalls for Java and Go developers

- **Reaching for a mocking framework first.** Write the trait and a
  ten-line fake. You'll need fewer of either than you expect.
- **Testing private functions from `tests/`.** You can't, by design. If
  it needs testing, test it in the file's own `mod tests`, or ask whether
  it should be public.
- **Global state in tests.** Tests run in parallel threads. A test that
  writes a fixed file name or sets an environment variable races with
  the others. Use temp directories, in-memory databases and parameters.
- **Snapshotting `HashMap` output**, then wondering why the test fails
  one run in three.
- **Properties that restate the implementation.** "The price is
  `base * ratio`" is the code again, so a bug in the code is a bug in the
  test. A property should be something you'd believe *without* knowing
  the code.
- **Benchmarking without `black_box`**, and celebrating a 1000x speedup
  that's the optimizer deleting your loop.

## 11. Drills

```sh
cargo test -p ch12-drills --doc                 # drill 1's doc tests
cargo test -p ch12-drills --test d01_doc_tests
cargo test -p ch12-drills --test d02_fakes
cargo test -p ch12-drills --test d03_properties
cargo test -p ch12-drills --test d04_snapshots  # then: cargo insta review
cargo test -p ch12-drills --test d05_bench
cargo bench -p ch12-drills                      # after d05 passes
```

| Drill | Practices |
|-------|-----------|
| d01 doc tests | a validated `Percent` type documented by runnable examples; `compile_fail` for a private field; writing the missing examples yourself, including a `should_panic` one |
| d02 fakes | a provided `FuelMonitor` with a clock and a notifier; you write `FakeClock` and `RecordingNotifier` behind `&self` |
| d03 properties | run-length encoding and word wrapping checked by properties; writing strategies that hit the interesting cases; a provided function with a bug to find from the shrunk input |
| d04 snapshots | a fixed-width manifest and a sorted market report against committed snapshots, then one snapshot you create and review |
| d05 bench | a linear scan and a sorted index, an oracle property that they agree, and a criterion benchmark to find the crossover |

Some stub tests pass before you start: drill 3's `average_examples` (the
function is written; its *property* fails), drill 4's Debug snapshot of
the test data, drill 5's test-data check, and drill 1's `compile_fail`
example. That's expected.

Failing property tests will write `.proptest-regressions` files next to
the drill tests, and failing snapshots will write `.snap.new` files.
Both are normal. Regressions files are worth keeping; `.snap.new` files
disappear when you accept or reject them.

Then the [milestone](milestone/README.md).

## Further reading (optional)

- *The Rust Book*, chapter 11, for the basics of test organization:
  <https://doc.rust-lang.org/book/ch11-00-testing.html>
- *rustdoc book*, "Documentation tests":
  <https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html>
- The proptest book, especially "Shrinking" and "Strategy basics":
  <https://proptest-rs.github.io/proptest/>
- Insta's documentation: <https://insta.rs>
- The criterion user guide: <https://bheisler.github.io/criterion.rs/book/>
- Martin Fowler, "Mocks Aren't Stubs", the classic on fakes versus mocks:
  <https://martinfowler.com/articles/mocksArentStubs.html>
