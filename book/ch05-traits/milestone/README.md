# Chapter 5 milestone: randomness, pricing strategies, and UI components

**Goal:** each game starts from a seed and can be replayed exactly; prices
respond to supply through a pluggable pricing model; and the screen is
built from reusable components, with a proper input line (cursor, history)
and a scrollable log.

Strictness is **mixed**. Trait signatures, type names and `Action`
variants are exact, because the tests call them. Pricing formulas and the
default methods' maths are yours: the tests check properties (a price rises
as stock falls, `below(n) < n`), not exact numbers.

## Step 0: The updated test suite

```sh
cp book/ch05-traits/milestone/tests/*.rs tests/
```

No earlier test file changed this time. Every existing test should still
pass once the new code compiles. Keep it that way as you refactor: run
`cargo test` after each step.

## Step 1: Small conversions

- `StarSystem::new`, `Ship::new` and `Player::new` take `name: impl Into<String>`.
  Existing calls with `&str` keep working, and `String`s now work too.
- `impl FromStr for Commodity`. The `Err` type is your choice, but it must
  be `Debug + PartialEq`, and its `Display` must mention the text that
  failed. The reference uses `pub struct UnknownCommodity(pub String)`.
  Then use it in your command parser.

## Step 2: `drift::rng`

```rust
pub trait Rng {
    fn next_u64(&mut self) -> u64;                         // required
    fn next_f64(&mut self) -> f64                          // default: in [0, 1)
    fn below(&mut self, n: u32) -> u32                     // default: in 0..n, panics if n == 0
    fn between(&mut self, low: u32, high: u32) -> u32      // default: in low..=high
    fn chance(&mut self, p: f64) -> bool                   // default: chance(0.0) is never true, chance(1.0) always is
    fn shuffle<T>(&mut self, items: &mut [T]) where Self: Sized;  // default: Fisher–Yates
}

pub struct SplitMix64 { /* private */ }
impl SplitMix64 { pub fn new(seed: u64) -> SplitMix64 }
impl Rng for SplitMix64 { ... }
```

`SplitMix64::next_u64` is the published algorithm, so its output is
pinned exactly by the tests:

```text
state = state + 0x9E3779B97F4A7C15          (wrapping)
z = state
z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9    (wrapping)
z = (z ^ (z >> 27)) * 0x94D049BB133111EB    (wrapping)
return z ^ (z >> 31)
```

The tests implement `Rng` with a scripted sequence of edge values (`0`,
`u64::MAX`, ...), so every default method must be correct for *any*
`next_u64` output, not only for nice random ones. Watch for overflow in
`between(0, u32::MAX)`.

`&mut dyn Rng` must compile. That's what `where Self: Sized` on `shuffle` is for.

## Step 3: A seeded starting world

`scenario::starter_world(seed: u64) -> World`. Use the seed to vary the
starting stock (the reference scales each amount by a random 80–120%). The
same seed must give the same world, and different seeds a different one.

In `main`, pick the seed from the `DRIFT_SEED` environment variable if it's
set, otherwise from the clock, and **log it**, so any game can be replayed.

## Step 4: Pricing models

```rust
pub struct Quote { pub buy: Credits, pub sell: Credits }   // Debug, Clone, Copy, PartialEq, Eq

pub trait PricingModel: std::fmt::Debug {
    fn quote(&self, commodity: Commodity, system: &StarSystem) -> Quote;
    // anything else you want: a name() for the UI, say
}

pub struct FixedPricing;              // buy = sell = base price
pub struct ScarcityPricing { .. }     // your design, with a Default impl
```

All four types live in `drift::domain`. `ScarcityPricing::default()` must
satisfy, for every commodity and any stock level:

- `sell <= buy` and `sell >= 1 cr`
- `buy` never *falls* as stock falls
- an empty market's `buy` is above base price, and a glutted one (100,000 units) is below it

The reference formula is in the README of the solutions folder if you want
a starting point. Inventing your own is more fun.

`World` gets a model:

```rust
pub fn set_pricing(&mut self, pricing: impl PricingModel + 'static)
pub fn pricing(&self) -> &dyn PricingModel
pub fn quote(&self, system: SystemId, commodity: Commodity) -> Option<Quote>   // None: unknown system
```

- `World::new()` uses `FixedPricing`, so every Chapter 4 test keeps passing.
- `buy` charges `quote.buy × quantity`, and `sell` pays `quote.sell × quantity`,
  using the quote from **before** the trade.
- Your `starter_world` should use your scarcity model.
- Show prices somewhere on screen.

You'll hit `#[derive(Default)]` failing on `World` and `#[derive(Debug)]`
needing help. Both are the lesson of README section 3.

## Step 5: UI components

```rust
// drift::ui
pub trait Component {
    type Output;
    fn handle(&mut self, action: Action) -> Option<Self::Output>;
    fn render(&self, frame: &mut Frame, area: Rect);
}
```

**New `Action` variants**, with their keys in `action_for_key`:

| Action | Key |
|--------|-----|
| `CursorLeft`, `CursorRight` | ← → |
| `Home`, `End` | Home, End |
| `Delete` | Delete |
| `HistoryPrev`, `HistoryNext` | ↑ ↓ |
| `ScrollUp`, `ScrollDown` | PgUp, PgDn |

**`InputLine`** (`Output = String`): `new()`, `text(&self) -> &str`,
`cursor(&self) -> usize`, `history(&self) -> &[String]`.

- The cursor counts **characters**, not bytes (`"café"` has cursor 4 at
  the end). Typing inserts at the cursor. Backspace deletes before it and
  Delete deletes at it. Left, Right, Home and End move it, never out of
  bounds.
- `Submit` returns the **trimmed** line and clears the input. A blank
  line returns `None`. A submitted line goes into the history, unless it's
  the same as the previous entry.
- ↑ recalls older entries, stopping at the oldest. ↓ goes newer, and past
  the newest it restores whatever you'd typed before pressing ↑ (the
  *draft*). A recalled line puts the cursor at its end.
- Every other action is ignored.

**`LogView`** (`Output` is up to you: `Infallible` says "never"):
`new()`, `push(&mut self, line: impl Into<String>)`, `lines(&self) -> &[String]`,
`scroll(&self) -> usize` (lines up from the bottom), and
`pub const SCROLL_STEP: usize = 5`.

- `ScrollUp`/`ScrollDown` move by `SCROLL_STEP`, between `0` and
  `lines.len() - 1`. The oldest line never scrolls off.
- `push` jumps back to the bottom (`scroll = 0`).
- `render` shows the lines that fit, ending `scroll` lines above the newest.

**`App`** owns one of each and routes actions: `Quit` is the app's,
scroll actions go to the log, and the rest go to the input line. The
existing `app.input()` and `app.log()` keep working, and two accessors are
added for rendering and tests: `input_line(&self) -> &InputLine` and
`log_view(&self) -> &LogView`.

**Panels.** Turn your systems and ships drawing functions into structs that
implement ratatui's `Widget` (README section 7). This isn't tested
directly. It's the pattern every later chapter's screens use.

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
DRIFT_SEED=42 cargo run     # twice: the same world both times
```

Try it: type a command, press ↑, edit it with ← and →, then PgUp through the log.

## Hints (read only if stuck)

<details><summary>"byte index 1 is not a char boundary"</summary>

You used the character cursor as a byte index. Convert it with
`text.char_indices().nth(cursor).map_or(text.len(), |(i, _)| i)`.
</details>

<details><summary>"the trait `Rng` is not dyn compatible"</summary>

A generic method (`shuffle<T>`) can't go in a vtable. Add `where Self: Sized`
to it.
</details>

<details><summary>"`dyn PricingModel` doesn't implement `Debug`"</summary>

`#[derive(Debug)]` on `World` needs to print the box. Make `Debug` a
supertrait: `pub trait PricingModel: std::fmt::Debug`.
</details>

<details><summary>`between(0, u32::MAX)` panics or overflows</summary>

`high - low + 1` is `2^32`, which doesn't fit in a `u32`. Do the span
arithmetic in `u64`.
</details>

<details><summary>Matching on the log's `Option<Infallible>`</summary>

`if let Some(never) = self.log.handle(action) { match never {} }`. An
empty match on a type with no values is exhaustive.
</details>

## Discussion questions for our session

1. You picked generic `World<P>` or `Box<dyn PricingModel>`. Sketch what
   the other choice would have changed in `App`, `ui` and the tests.
2. `Component::handle` takes `Action`, not `KeyEvent`. What does that buy,
   and what does it cost if you wanted to reuse `InputLine` in another app?
3. `LogView::Output` is `Infallible`. What would `()` have meant instead?
   Why is `Infallible` more honest?
4. The scripted `Rng` test double replaced a mocking framework. Where in
   Drift would a trait seam help testing next? (Hint: time, files.)
5. Why does `SystemsPanel` borrow the world (`&'a World`) instead of
   cloning the systems it needs? What would cloning cost per frame?
