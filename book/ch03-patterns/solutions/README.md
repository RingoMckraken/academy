# Chapter 3 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch03-drills-solution`) | Every drill solved. d03 shows each combinator answer next to the `match` it replaces. |
| `drift/` (`drift-ref-ch03`) | Reference Drift at the end of Chapter 3. `cargo test -p ch03-milestone` runs the full ch01–ch03 suite against it. |

```sh
cargo test -p ch03-drills-solution
cargo test -p ch03-milestone
cargo run  -p drift-ref-ch03        # the playable reference
```

## Points worth comparing

- **`parse_command`**: the reference matches on `(keyword.as_str(), rest)` with
  one arm per argument shape. Did you write separate functions per command
  instead? Which version makes it easier to see the whole grammar at once?
- **`send_ship`**: the reference copies `speed`, `location` and both positions
  out of immutable borrows *before* taking `&mut Ship`. If you hit a borrow
  error here, what was alive at the moment you asked for `&mut`?
- **`App::execute` returns `Result<String, String>`**. It works, but notice
  `format!("{e:?}")` everywhere. That's the smell Chapter 4 fixes.
- **`ui.rs`**: each panel is a separate function taking `(&App, &mut Frame, Rect)`.
  Chapter 5 asks: what do these functions have in common, and what trait
  would capture it?
