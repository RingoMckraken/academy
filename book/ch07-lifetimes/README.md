# Chapter 7: Lifetimes

> **You'll learn** what a lifetime actually is, how to read and write
> lifetime annotations, the elision rules, what `'static` means (two
> different things), `Cow`, and when to stop fighting the borrow checker
> and own the data.
> **You'll build** a zero-copy lexer and parser for `.galaxy` files, with
> rustc-style error messages, and Drift loads its galaxy from a file.
> **Time:** about 8–10 hours. This is the chapter where Rust is most
> different from anything you've used.

---

## 1. What a lifetime is

A lifetime is **a region of code during which a reference is valid**. It's
not a duration in time, and it's not something you control at runtime.
It's a name the compiler uses to check one thing: **no reference outlives
the value it points to**.

```rust
let r;
{
    let x = 5;
    r = &x;      // r borrows x
}                // x is dropped here
println!("{r}"); // E0597: `x` does not live long enough
```

Java and Go never ask about this because a garbage collector keeps `x`
alive as long as anything points to it. Rust has no GC, so the compiler
proves it statically instead. Chapter 2 did this inside one function.
Lifetimes are how the proof crosses function and struct boundaries.

**Annotations don't change how long anything lives.** `'a` doesn't
extend, shorten or allocate anything. It *describes* a relationship
("this output borrows from that input") so the compiler can check both
sides: the function body, and every caller.

## 2. Reading `'a`

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str
```

Read it as: *"for some region `'a` in which both `a` and `b` are valid,
the result is valid for `'a` too."* In practice, the result can be used
for as long as the **shorter-lived** of `a` and `b`.

The signature is a contract between the function and its callers:

- **The body** may only return something that lives at least `'a`: one
  of its inputs, or a slice of one. Not a local.
- **The caller** may use the result only while both inputs are still alive.

The important skill is deciding **which inputs the output is tied to**.
Tie it only to what it actually borrows (drill 1, puzzle 2):

```rust
fn first_word<'t>(text: &'t str, separators: &[char]) -> &'t str
//            ^^ the result borrows text, never separators
```

## 3. Elision: when you don't have to write them

Most functions need no annotations, because three rules fill them in:

1. **Each reference input gets its own lifetime.**
   `fn f(a: &str, b: &str)` → `fn f<'a, 'b>(a: &'a str, b: &'b str)`
2. **If there's exactly one input lifetime, every output gets it.**
   `fn trim(s: &str) -> &str` → the result borrows `s`.
3. **If there's `&self` or `&mut self`, outputs get `self`'s lifetime.**
   `fn name(&self) -> &str` → the result borrows `self`.

If the rules don't settle the output, you get **E0106, "missing lifetime
specifier"**, and you write it yourself.

Rule 3 is the one that bites. In a struct that *holds* a reference,
`fn rest(&self) -> &str` ties the result to **the struct**, not to the
text the struct borrows. That's usually wrong for parsers (drill 1,
puzzle 4):

```rust
impl<'src> Cursor<'src> {
    fn rest(&self) -> &str { .. }        // borrows the cursor: dies with it
    fn rest(&self) -> &'src str { .. }   // borrows the source: outlives the cursor
}
```

`'_` is the "elided, but visible" lifetime: `fn parse(line: &str) ->
Setting<'_>` makes it obvious the result borrows something.

## 4. Structs that borrow

```rust
struct Token<'src> {
    text: &'src str,
}
```

`Token<'src>` reads "a token that borrows something for `'src`". The
struct **can't outlive** what it borrows, and every struct containing a
`Token<'src>` needs the parameter too. Lifetimes are contagious.

That's the cost. The benefit is that a lexer can produce a million tokens
with **zero allocations**: each one is a pointer and a length into the
source text.

**When should a struct borrow?** When it's short-lived and its owner
clearly outlives it: iterators, parsers, views, a builder used in one
function. **When should it own?** When it's stored, sent to another
thread, returned from a long chain of calls, or kept "for later". In
Drift, tokens and the syntax tree borrow; `World` owns. The boundary is
the `build` step that converts one to the other.

## 5. `'static`: two different things

| Written | Means | Examples |
|---------|-------|----------|
| `&'static T` | a reference valid until the program ends | string literals, `static` items, `include_str!`, `Box::leak` |
| `T: 'static` | `T` contains no non-`'static` references | `String`, `Vec<u32>`, `World`, `i32`, `&'static str` |

The second one is the surprise. `T: 'static` **doesn't mean the value
lives forever**. A `String` is `'static` and is dropped like any other
value. It means **the type borrows nothing that could expire**, so it's
safe to keep for as long as you like.

You'll meet `T: 'static` in:

- `std::thread::spawn(f)` needs `F: 'static`: the thread may outlive the
  caller, so it can't borrow the caller's locals. Use `move` to hand over
  ownership, or `std::thread::scope` (drill 4) to borrow safely.
- `Box<dyn Trait>` in a struct means `Box<dyn Trait + 'static>`: the
  stored object can't borrow anything temporary.

The compiler often suggests `'static` to fix an error. It's rarely the
right fix: it usually means "own this data instead".

## 6. `Cow`: borrow if you can, own if you must

```rust
use std::borrow::Cow;

fn unescape(body: &str) -> Cow<'_, str> {
    if !body.contains('\\') {
        return Cow::Borrowed(body);        // the common case: free
    }
    Cow::Owned(/* build a new String */)   // the rare case: allocate
}
```

`Cow<'a, str>` is an enum: `Borrowed(&'a str)` or `Owned(String)`. It
derefs to `&str`, so callers mostly don't care which one they got. A
string literal in a `.galaxy` file with no escapes stays a slice of the
source; one with `\"` gets its own `String`.

`into_owned()` turns any `Cow<'a, str>` into a `String`, and so detaches
it from the source (drill 3's `Label::into_owned` returns
`Label<'static>`).

## 7. A taste of variance

Why can you pass a `&'static str` where a `&'a str` is expected? Because
`&'static str` is a **subtype** of `&'a str`: a longer-lived reference can
always stand in for a shorter-lived one. That's **covariance**, and most
types are covariant in their lifetimes.

The exception that matters: `&'a mut T` is **invariant** in `T`. You can't
put a `&'short str` into a `Vec<&'long str>` through a `&mut`, because
the Vec would then hold a reference that dies too soon. That's the error
in drill 1, puzzle 6. You don't need more theory than that until you write
unsafe code. The Rustonomicon has the full story.

## 8. Reading lifetime errors

| Error | Usually means | Usual fix |
|-------|---------------|-----------|
| E0106 missing lifetime specifier | elision can't decide what the output borrows | name the lifetime, and tie the output to the input it really borrows |
| E0597 `x` does not live long enough | something borrowed from `x` is used after `x` is dropped | move `x` to an outer scope, return owned data, or fix a signature that ties the output to the wrong input |
| E0515 cannot return reference to local | the function made the data | return the owned value |
| "lifetime may not live long enough" | a value with a shorter lifetime flows somewhere that needs a longer one | make the two lifetimes the same, or add a bound `'a: 'b` |
| E0373 closure may outlive the current function | a `'static` closure (thread, stored callback) borrows a local | `move` |
| E0716 temporary value dropped while borrowed | borrowing from something that's never stored, e.g. `&String::from(..)` | `let` it first |

**When to stop fighting.** If you've added a third lifetime parameter
and it still won't compile, step back. Can the data be owned (`String`,
`clone()` once at a boundary, an index instead of a reference)? Owning is
not a failure. The parser in this chapter borrows because it's a
textbook case for it. `World` owns because it lives for the whole game.

## 9. Zero-copy parsing

A parser that borrows from its input:

```text
"system Sol { at 0 0 }"
 └─────┘└─┘ └┘└┘ └┘└┘   Token<'src> { kind: Word(&'src str), span: 0..6 }, ...
```

- The **lexer** walks the source and yields `Token<'src>`s, slices plus
  byte spans. Implement `Iterator` and it's lazy for free.
- The **parser** pulls tokens and builds a syntax tree, `Doc<'src>`, that
  still holds slices.
- A **build** step validates the tree (names exist, nothing is defined
  twice) and creates owned domain objects.

**Byte offsets, not characters.** Slicing (`&src[a..b]`) uses byte offsets,
and `str::find`, `char_indices` and `len_utf8` all speak bytes. Humans
read columns in characters, so convert only when reporting an error
(drill 5). `"Café"` is 4 characters and 5 bytes, and the tests check you
got it right.

**Errors should own their data.** An error type with a lifetime
(`GalaxyError<'src>`) can't outlive the source text, so it can't be
returned from `main` or put into `anyhow::Error`. Copy the few strings an
error needs. Errors are rare, so the cost is nothing.

## 10. Drills

```sh
cargo test -p ch07-drills --test d01_elision
cargo test -p ch07-drills --test d02_struct_lifetimes
cargo test -p ch07-drills --test d03_cow
cargo test -p ch07-drills --test d04_static
cargo test -p ch07-drills --test d05_diagnostics
```

| Drill | Practices |
|-------|-----------|
| d01 elision | seven lifetime puzzles, uncommented one at a time, like Chapter 2's borrow puzzles |
| d02 struct lifetimes | an iterator whose items outlive it, a borrowed `Setting<'a>`, returning the right lifetime from a lookup |
| d03 Cow | returning `Borrowed` when possible, `to_mut`, `into_owned` to `'static` |
| d04 static | `T: 'static` vs `&'static`, stored closures, `move` threads, scoped threads, `Box::leak` |
| d05 diagnostics | byte offset to line and column, edit distance, "did you mean", caret snippets (the milestone uses all of these) |

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The Book, chapter 10.3:
  <https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html>
- "Common Rust Lifetime Misconceptions", by pretzelhammer. Read this after
  the drills; it'll make more sense:
  <https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md>
- `std::borrow::Cow`: <https://doc.rust-lang.org/std/borrow/enum.Cow.html>
- Crafting Interpreters, chapters 4–6, for lexing and recursive descent
  (the examples are in Java, which you'll find familiar):
  <https://craftinginterpreters.com/scanning.html>
