# Chapter 5: Traits and generics

> **You'll learn** how Rust does polymorphism with traits instead of
> inheritance, when to choose generics (static dispatch) and when to choose
> trait objects (dynamic dispatch), and the standard traits that make an API
> feel native.
> **You'll build** a seeded random number generator, swappable pricing
> strategies, and reusable UI components with their own state.
> **Time:** about 6–8 hours.

---

## 1. Traits are not interfaces (quite)

A trait is a named set of methods. A type opts in with an explicit `impl`:

```rust
pub trait PricingModel {
    fn quote(&self, commodity: Commodity, system: &StarSystem) -> Quote; // required
    fn name(&self) -> &str { "custom" }                                  // default (provided)
}

impl PricingModel for FixedPricing {
    fn quote(&self, commodity: Commodity, _system: &StarSystem) -> Quote { /* ... */ }
}
```

| | Java interface | Go interface | Rust trait |
|-|----------------|--------------|------------|
| implementing it | `class X implements I`, written in the class | implicit: just have the methods | explicit `impl I for X`, in a separate block |
| implement for someone else's type | no | no (methods need a local type) | yes, if you own the trait (the orphan rule, below) |
| default methods | yes (Java 8+) | no | yes |
| static methods / constants | yes | no | yes: `fn new() -> Self`, `const MAX: u32` |
| generic code uses it as | a bound, `<T extends I>` (erased) | a constraint, `[T I]` | a bound, `<T: I>` (monomorphized) |
| a value of "some implementor" | every interface reference | every interface value | only when you ask: `dyn I` |
| inheritance of data | via classes | embedding | **none**. Traits have no fields. |

The last row matters most. There's no base class to put shared fields in.
Rust's answer is **composition**: a struct contains other structs, and
traits describe behavior. If you've felt the pain of deep Android `View`
hierarchies, this is the cure, though it takes a little getting used to.

### The orphan rule (coherence)

You may write `impl Trait for Type` only if your crate defines **the trait
or the type** (at least one local type must appear in the impl). That
guarantees there's never more than one impl of a trait for a type in a
program. Two crates can't both define `impl Display for Vec<u8>` and leave
the compiler to choose.

The escape hatch is the **newtype**: `struct Bytes(Vec<u8>)` is yours, so
you can implement anything for it. You've used newtypes since Chapter 1.

## 2. Generics: static dispatch

```rust
fn hottest<S: Sensor>(sensors: &mut [S]) -> Option<usize>   // inline bound
fn count_within<T>(items: &[T], low: T, high: T) -> usize where T: PartialOrd  // where clause
fn jitter(rng: &mut impl Rng, amount: u32) -> u32             // `impl Trait` in argument position
```

The three forms above mean the same thing. `impl Trait` in argument
position is shorthand for an anonymous generic parameter.

**Monomorphization.** The compiler generates a separate copy of `hottest`
for each `S` you call it with: no boxing, no vtable, fully inlinable. This
is the opposite of Java's erasure, where `List<String>` and `List<Integer>`
are one class at runtime. The costs are compile time and binary size.

**Bounds are checked where they're declared.** Inside `<T: PartialOrd>`,
`T` can do exactly what `PartialOrd` says and nothing else, even if every
type you actually pass in could do more. Error messages say "`T` doesn't
implement X" at the definition, not deep inside a template expansion.

**Put bounds on `impl` blocks and functions, not on struct definitions.**
`struct Bounded<T>` with no bounds, then `impl<T: PartialOrd + Copy> Bounded<T>`.
The struct stays usable everywhere, and each method asks only for what it needs.

**Conditional impls:** `impl<T: Display> Display for Bounded<T>`. Bounded is
printable only when its contents are. **Blanket impls:**
`impl<S: Sensor> Summary for S` gives every sensor, including future ones,
a `summary()`. The standard library's `impl<T: Display> ToString for T` is
where `.to_string()` comes from.

## 3. Trait objects: dynamic dispatch

A `Vec<T>` holds one type. To hold *different* types that share a trait,
erase the type behind a pointer:

```rust
pub struct Hull { pub modules: Vec<Box<dyn Module>> }   // shield, engine, panel...

fn describe(module: &dyn Module) -> String { ... }        // borrowed trait object
```

A `&dyn Module` is a **fat pointer**: one pointer to the data and one to a
**vtable** (the table of that type's method addresses). A call through it
is an indirect call, which is cheap but can't be inlined. This is how every
Java interface call and every Go interface value works. Rust just makes you
ask for it.

| Choose | When |
|--------|------|
| generics / `impl Trait` | the type is known at compile time; hot paths; most function parameters |
| `dyn Trait` | a collection of mixed types; the type is chosen at runtime (config, a scenario, a test); avoiding generic parameters that spread everywhere |

### Dyn compatibility (formerly "object safety")

Not every trait can be a `dyn Trait`. The vtable needs a fixed list of
methods, so a trait that is going to be used as `dyn` can't have:

- **generic methods**, e.g. `fn shuffle<T>(&mut self, items: &mut [T])`.
  There would be one vtable entry per `T`, and infinitely many `T`s.
- methods returning `Self`, or taking `Self` by value. The size of `Self` is unknown behind `dyn`.

The fix is to opt individual methods out with `where Self: Sized`. They
become unavailable on `dyn Rng`, and everything else still works. Drift's
`Rng::shuffle` does exactly this.

### Supertraits

`pub trait PricingModel: fmt::Debug` says "every pricing model is also
`Debug`". Inside the trait and through `dyn PricingModel` you can use
`Debug`'s methods. This is how `World` keeps `#[derive(Debug)]` while
holding a `Box<dyn PricingModel>`: the derive needs to debug-print the box,
and the supertrait guarantees it can.

### `'static` in `Box<dyn Trait>`

`Box<dyn PricingModel>` really means `Box<dyn PricingModel + 'static>`:
the boxed value must not borrow anything short-lived, because the box can
live as long as the world does. That's why `set_pricing` takes
`impl PricingModel + 'static`. **`'static` here doesn't mean "lives
forever".** It means "holds no borrowed data that could expire". Every owned
type (a struct of `u32`s and `String`s) satisfies it. Chapter 7 goes deeper.

## 4. Associated types vs generic parameters

```rust
pub trait Component {
    type Output;                                          // associated type
    fn handle(&mut self, action: Action) -> Option<Self::Output>;
}

impl Component for InputLine { type Output = String; /* ... */ }
impl Component for LogView   { type Output = Infallible; /* ... */ }
```

| | `trait Component { type Output; }` | `trait Component<Output>` |
|-|-------------------------------------|----------------------------|
| impls per type | one: each type picks its Output | many: a type can implement `Component<String>` *and* `Component<u32>` |
| at the use site | `C::Output`, inferred | must be named or inferred from context |
| use when | the output is *determined by* the implementor | the implementor genuinely supports several |

`Iterator::Item`, `Add::Output`, `FromStr::Err` and `TryFrom::Error` are
all associated types. `From<T>` is generic, because `String` really does
convert from `&str`, `char`, `Box<str>` and more.

`std::convert::Infallible` is a type with **no values**. An
`Option<Infallible>` can only be `None`, and `match never {}` with zero
arms is exhaustive. It's how you say "this can't happen" in the type system.

## 5. The standard traits worth knowing

| Trait | You implement it to... | Gets you |
|-------|------------------------|----------|
| `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`, `Default` | (usually derive) | `{:?}`, `.clone()`, `==`, map keys, sorting, `..Default::default()` |
| `Display` | be printed for users | `{}`, `.to_string()` |
| `From<T>` | infallible conversion | `T::into()`, and `?` error conversion |
| `TryFrom<T>` | fallible conversion, with `type Error` | `try_into()` |
| `FromStr` | parse from text, with `type Err` | `"..".parse::<X>()` |
| `AsRef<T>` | cheap borrow as `&T` | accept `&str`, `String`, `&String`... in one signature |
| `Add`, `Sub`, `Mul`, `Neg`, `AddAssign`, ... | operators | `a + b`, `-a`, `a += b` |
| `Sum`, `Product` | fold an iterator | `.sum::<X>()` |
| `Iterator` | produce a sequence | 70+ adapter methods (Chapter 6) |
| `Drop` | cleanup when a value dies | RAII (Chapter 9) |

**Implement `From`, never `Into`.** The standard library's blanket impl
`impl<T, U: From<T>> Into<U> for T` gives you `Into` for free.

**`impl Into<String>` in constructors.** `Ship::new(id, name: impl Into<String>, ..)`
accepts both `"Kestrel"` and a `String` you already own. An owned
`String` moves in without a copy, and a `&str` is copied once, which it
would have been anyway.

**`AsRef<str>` vs `Into<String>`:** use `AsRef` when you only need to
*read* the string, and `Into<String>` when you're going to *store* it.

### Should `Credits` implement `Add`?

Operators can't return errors. `credits + price` would have to panic or
wrap on overflow, and for money both are bugs waiting to happen. Drift's
`checked_add` returning `Option` is the honest API. Implement operators
when the operation can't fail (vectors, matrices, durations), or when
failure really is a programmer error.

## 6. Design: generic `World<P>` or `Box<dyn PricingModel>`?

This is the main design decision in the milestone, and both are defensible.

```rust
struct World<P: PricingModel> { pricing: P, .. }      // static
struct World { pricing: Box<dyn PricingModel>, .. }   // dynamic
```

The generic version is zero-cost, but the `P` spreads: `App<P>`,
`fn render<P: PricingModel>(app: &App<P>)`, every test helper, and the
save/load code in Chapter 8. Choosing a model at runtime (from a scenario
file) needs an enum or a `dyn` anyway. The `dyn` version costs one indirect
call per quote, which is a few nanoseconds against a terminal redraw.

Drift picks `dyn`. A useful rule: **use generics for algorithms and dyn
for configuration.** Something chosen once at startup and called a few
times per frame belongs behind `dyn`.

## 7. Components: the UI gets reusable parts

Chapter 3's `ui.rs` was four functions reading one big `App`. It worked,
but the input line's editing logic lived in `App`, and nothing could be
reused or tested alone. Chapter 5 splits the screen into two kinds of parts:

```text
              owns UI state?   reacts to actions?   trait
InputLine     text, cursor,    yes                  Component (ours)
              history
LogView       lines, scroll    yes                  Component (ours)
SystemsPanel  no: borrows      no                   Widget (ratatui's)
ShipsPanel    the World
```

**Components** implement Drift's own trait:

```rust
pub trait Component {
    type Output;
    fn handle(&mut self, action: Action) -> Option<Self::Output>;
    fn render(&self, frame: &mut Frame, area: Rect);
}
```

Each is a small TEA loop of its own: `handle` is its `update`, `render` is
its `view`, and `Output` is how it reports upward. `App::update` becomes a
router: `Quit` is the app's, scrolling goes to the log, and everything else
goes to the input line. When the input line hands back a `String`, the app
runs it.

**Panels** are stateless, so they don't need `handle`. They implement
ratatui's `Widget` trait, the same one `Paragraph` and `List` implement:

```rust
pub struct SystemsPanel<'a> { pub world: &'a World }

impl Widget for SystemsPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) { /* build a List, render it */ }
}

frame.render_widget(SystemsPanel { world: app.world() }, area);
```

This is implementing a *foreign* trait for a *local* type, so the orphan
rule is satisfied. The `<'a>` says the panel borrows the world. Chapter 7
covers lifetimes on structs. Here the compiler only needs the annotation.

Why `Action`, not raw `KeyEvent`s, for components? Because the key bindings
then live in one place (`action_for_key`). Rebinding Up to Ctrl+P touches
one line, and every component keeps working. The cost is that `InputLine`
depends on Drift's `Action` type, so it's reusable within Drift but not
outside it. The discussion questions return to this.

## 8. Testing with traits

A trait is a seam. `Rng` has one required method, so a test can write

```rust
struct Scripted { values: Vec<u64>, next: usize }
impl Rng for Scripted { fn next_u64(&mut self) -> u64 { /* replay */ } }
```

and every default method (`below`, `between`, `chance`, `shuffle`) works
on it unchanged, so the edge cases (`0`, `u64::MAX`) are tested
deliberately rather than hoped for. The same goes for `PricingModel`: the
acceptance tests plug in a `HalfPrice` model defined in the test file.

No mocking framework, no reflection, no DI container. Java devs reaching
for Mockito: in Rust, you write a five-line struct (Chapter 12 has more).

## 9. Pitfalls for Java and Go developers

- **Reaching for inheritance.** There's none. Share behavior with traits
  (default methods), and share data by composition (a struct field).
- **`Box<dyn Trait>` by default.** That's the Java habit. Start with
  generics or `impl Trait`, and use `dyn` when you need mixed types or
  runtime choice.
- **A "god trait"** with 15 methods. Small traits compose: `Sensor`, then
  `Summary` on top.
- **Bounds on the struct definition** (`struct Bounded<T: PartialOrd>`)
  force every user of the type to repeat them. Put them on impls.
- **Implementing `Into`** instead of `From`.
- **Forgetting dyn compatibility** until you need `dyn`. A generic method
  added later breaks every `dyn` use. Mark it `where Self: Sized`.
- **Operator overloading for fallible operations** (see Credits, above).

## 10. Drills

```sh
cargo test -p ch05-drills --test d01_traits
cargo test -p ch05-drills --test d02_generics
cargo test -p ch05-drills --test d03_dyn
cargo test -p ch05-drills --test d04_conversions
cargo test -p ch05-drills --test d05_operators
```

| Drill | Practices |
|-------|-----------|
| d01 traits | required and default methods, overriding, blanket impls, a generic function with a bound, the orphan rule |
| d02 generics | bounds, `where`, generic structs with bounds on impls, conditional `Display`, references vs `Copy` |
| d03 dyn | `Box<dyn Trait>` collections, `&dyn`, `impl Trait + 'static`, generic vs dyn side by side |
| d04 conversions | `TryFrom`, `From`/`Into`, `FromStr`, `impl Into<String>`, `AsRef<str>`, a trait with an associated type |
| d05 operators | `Add`, `Sub`, `Neg`, `Mul<f64>` both ways, `AddAssign`, `Sum`, and when *not* to overload |

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The Book, chapters 10 (generics and traits), 18 (trait objects) and 20.2
  (advanced traits): <https://doc.rust-lang.org/book/>
- The Rust API Guidelines on interoperability (which standard traits to
  implement): <https://rust-lang.github.io/api-guidelines/interoperability.html>
- ratatui's widget concepts, including writing your own `Widget`:
  <https://ratatui.rs/concepts/widgets/>
