# Chapter 11: Ratatui architecture

> **You'll learn** how immediate-mode rendering works, layout with
> constraints, writing your own `Widget` and `StatefulWidget`, the Elm
> architecture (model, actions, a pure update, effects as data), components
> that own state and report upward, focus and modal routing, keymaps as
> data, an event loop that merges every source into one channel, theming by
> role, and testing a TUI without a terminal.
> **You'll build** Drift's full interface: tabbed screens (bridge, galaxy
> map, market, fleet), a trade dialog, a confirm-to-quit dialog, a help
> screen generated from the live key bindings, rebindable keys from
> `keys.conf`, and a no-color theme.
> **Time:** about 12 hours.

---

## 1. Immediate mode: draw everything, every frame

Android's classic View system is *retained*: you build a tree of view
objects once, then mutate them (`textView.setText(...)`), and the
framework redraws what changed. Ratatui is *immediate*: every frame you
describe the whole screen from scratch, and nothing you drew survives
to the next frame.

```text
state ──render──▶ Buffer (this frame) ──diff with last frame──▶ terminal escape codes
```

Ratatui keeps the previous frame's `Buffer` and sends the terminal only
the cells that changed, so "redraw everything" is cheap. Jetpack Compose
and React work the same way: the UI is a function of state.

Two consequences shape this whole chapter:

- **All UI state lives in your structs**: the cursor, the selected row,
  which dialog is open. Widgets are throwaway values built each frame.
- **Rendering must not change state.** `ui::render(&App, ..)` takes a
  shared reference, so the compiler enforces it. If drawing could change
  things, what you see would depend on how often you drew.

## 2. Layout

Everything on screen is a `Rect` (x, y, width, height in cells).
`Layout` splits one `Rect` into several using **constraints**:

| Constraint | Means |
|---|---|
| `Length(n)` | exactly `n` cells |
| `Min(n)` / `Max(n)` | at least / at most `n` |
| `Percentage(p)`, `Ratio(a, b)` | a share of the space |
| `Fill(weight)` | whatever's left, shared by weight |

```rust
let [header, body, footer] = Layout::vertical([
    Constraint::Length(1),
    Constraint::Fill(1),
    Constraint::Length(3),
])
.areas(frame.area());
```

`areas` returns a fixed-size array, so you destructure it into named
areas. Ask for three areas with two constraints and it panics on the
first frame (`split` returns a `Vec` if you need a count known only at
runtime). When there isn't room for everything, the solver gives up the
lowest-priority constraints first, and `Fill` is lower than `Length`: the
body shrinks before the header or footer. `Flex` decides where leftover
space goes (`Flex::Center` centers a box). Layout is pure arithmetic on
`Rect`s, so you test it with `assert_eq!`, no drawing needed. (Drill 1.)

## 3. Widgets

A widget is anything that can draw itself into a `Buffer`:

```rust
pub trait Widget {
    fn render(self, area: Rect, buf: &mut Buffer);
}
```

`self` by value: a widget is consumed by drawing it. That's why Drift's
panels are tiny structs that *borrow* what they show
(`SystemsPanel<'a> { world: &'a World, .. }`). Building one costs nothing,
and it's gone after the frame.

Some widgets need state that outlives the frame. A scrolling list must
remember how far it's scrolled, or moving the selection past the bottom
would jump a whole page instead of one row. That's a `StatefulWidget`:

```rust
pub trait StatefulWidget {
    type State;
    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State);
}
```

Rendering may update the state (the scroll offset), but *your* code owns
it between frames. Ratatui's `Table` and `List` work this way with
`TableState` and `ListState`. (Drill 2 builds both kinds.)

Inside a widget, `buf.set_string(x, y, text, style)` writes cells, and
`Text` ⊃ `Line` ⊃ `Span` build styled text. A `Span` is a run of one
style, a `Line` is a row of spans, and a `Text` is several lines.

## 4. The Elm architecture

You've been using this since Chapter 3. Here it is by name:

```text
           ┌──────────── view(&Model) ◀─────────┐
           ▼                                    │
  screen ──key──▶ Action ──update(&mut Model)───┘
                                 │
                                 └──▶ effects (as data) ──▶ runtime ──▶ more Actions
```

- **Model**: all the state (`App`).
- **Action** (Elm calls it a message): everything that can happen, as an
  enum. Keys are translated to actions *before* `update` sees them, so
  `update` never knows which key was pressed.
- **update**: the only place state changes.
- **view**: draws the model, changes nothing.

The part that's easy to miss is **effects as data**. `update` doesn't
save files or send network requests. It returns or queues a description
of what it wants (`Effect::Save(queue)`, Drift's `Request::Order`), and
the runtime performs it and feeds the result back in as another action.
That keeps `update` deterministic: the same actions always produce the
same state, which is what makes it testable and, in Chapter 12,
replayable. Android developers will recognise this as unidirectional
data flow (MVI), and web developers as Redux. (Drill 3.)

## 5. Components: state down, outputs up

One `update` for a whole app gets unwieldy, so Drift splits the UI into
**components** (Chapter 5's trait):

```rust
pub trait Component {
    type Output;
    fn handle(&mut self, action: Action) -> Option<Self::Output>;
    fn render(&self, frame: &mut Frame, area: Rect);
}
```

A component owns its own UI state and changes only that. Anything its
owner must act on comes back as `Output`: the input line returns a
submitted command, a table returns the chosen row, and a dialog returns
`Outcome::Done(order)` or `Outcome::Cancelled`. Children never reach up
into their parent. The parent decides what an output means.

This chapter adds a second idea: the **view model**. A component like
`SelectTable` can't borrow the `World` (it lives inside `App`, beside
the world). Instead, the owner turns domain data into display rows when
the data changes (`market.sync(&world, ship)`), and the table just draws
its rows. In Drift, one method (`App::refresh`) rebuilds every view
model after any change, so none can go stale. The bridge's panels show
the other approach, borrowing the world at render time. Both are fine,
and a discussion question asks when you'd pick which.

**Focus** is state in the parent: which child gets keys. `App::update`
routes every action in a fixed priority order:

1. `Quit` always quits.
2. An open dialog takes *everything else*. That's what makes it modal.
3. App-wide actions: switching screens, moving focus, help, scrolling.
4. Whatever has focus: the command line or the current screen.

Drill 4 builds the same shape in miniature: a form whose fields sit in a
`FocusRing`, with Enter in a field bubbling its value up to the form.

## 6. Keys are data

Chapter 3's `action_for_key` was a `match`. A `match` can't be edited by
a config file or listed on a help screen, but a `HashMap` can:

```text
(KeyContext, KeyChord) ──HashMap──▶ Action
```

- A **context** says what printable keys mean right now. While
  **Typing** (the command line, the quantity field), `j` types a "j".
  While **Browsing** (a table has focus), `j` moves down. **Global**
  bindings (Ctrl+C, F-keys, Tab, Esc) apply in both unless a context
  overrides them.
- A **chord** is a key plus modifiers, *normalized*: terminals report
  Shift+a as `Char('A')` with the SHIFT flag set, so the flag is dropped
  for characters (the case already says it). Without normalizing, a
  binding for `A` would never match.
- The same table drives lookup, `keys.conf`, the hint line and the help
  screen. Help that's generated from the bindings can't go stale. Help
  written by hand always does.

## 7. Dialogs and overlays

A dialog is drawn last, on top of the screen, inside a centered `Rect`.
Draw ratatui's `Clear` widget there first. Widgets only write the cells
they use, so without it the screen underneath would show through any
cell the dialog leaves blank.

`App` holds `overlay: Option<Overlay>`. To handle an action, it *takes*
the dialog out (`self.overlay.take()`), gives it the action, and puts it
back only if it's still open. Taking it out is what lets the dialog's
outcome call other `&mut self` methods, like running the trade, while
the dialog itself is a local variable. It's Chapter 2's `mem::take`
again.

## 8. One event loop, one channel

Chapter 10's UI loop polled: every 33 ms it checked the keyboard, the
snapshots and the events. Chapter 11 merges the three sources into one
channel, so the loop has only one thing to wait for:

```text
 keyboard thread (blocking read) ──┐
 snapshot forwarder (watch)  ──────┼──▶ mpsc<AppEvent> ──▶ handle all queued ──▶ draw once
 event forwarder (broadcast) ──────┘
```

- The keyboard gets a **thread**, not a task. `crossterm::event::read`
  blocks, and a blocking call inside a task stalls a runtime worker.
  `blocking_send` lets a plain thread send into tokio's channel.
- **Drain, then draw.** After waking, the loop handles everything
  already queued (`try_recv`), then draws once. A paste of 50
  characters is one frame, not 50.
- **No polling.** With nothing happening, the loop sleeps in
  `blocking_recv` and uses no CPU at all.

Drill 5 builds this loop with a frame-rate cap, which matters when
events arrive faster than you want to draw. Drift doesn't need the cap
(the simulation ticks once a second), but a game will.

## 9. Theming by role

Widgets never say `Color::Red`. They say `theme.error`. `Theme` is a
small `Copy` struct of `Style`s named by role (`border`, `focused`,
`muted`, `accent`, `selected`, `error`), so a second theme is one more
constructor. Drift ships `Theme::plain()`, with no colors at all, only
bold, dim and reversed text. It's used when `NO_COLOR` is set
(<https://no-color.org>), and a test checks that every cell on every
screen is uncolored. That test is how you find the one `Color::Yellow`
someone hard-coded.

## 10. Testing a TUI

`TestBackend` is a terminal that draws into memory. Three levels of test
cover most needs:

- **Behavior through keys** (the milestone's tests): press keys, then
  check the world, the log, or that some text is on screen. These tests
  survive any redesign of the screen.
- **Exact buffers** for small widgets: `Buffer::with_lines([...])` is a
  hand-written snapshot. It's precise, but it breaks on any cosmetic
  change, so keep it to small things like a dialog or a gauge.
- **Invariants**: renders at 1×1 without panicking, no colors in the
  plain theme, a dialog fits a tiny screen.

Asserting the whole screen exactly is tempting and almost always a
mistake: every padding tweak breaks it. Chapter 12 adds `insta`, which
makes whole-screen snapshots practical by showing a diff you approve.

## 11. Pitfalls for Android and Java developers

- **Keeping widget objects between frames.** There's no `findViewById`.
  Keep *state*, and rebuild widgets from it every frame.
- **Mutating state while rendering.** It won't compile with `&App`. If
  you're tempted to reach for `RefCell` to get around it, stop and move
  the change into `update`.
- **Callbacks from children to parents.** Closures that capture `&mut
  parent` fight the borrow checker, and the fight is telling you
  something. Return an `Output` and let the parent act on it.
- **Counting characters as cells.** `星` and `🚀` are one `char` each but
  two cells wide. Use `Span::width()` (Unicode width), not `.chars().count()`,
  for anything that positions the cursor or pads columns.
- **Forgetting `Clear` under dialogs**, and seeing the screen through
  them.

## 12. Drills

```sh
cargo test -p ch11-drills --test d01_layout
cargo test -p ch11-drills --test d02_widgets
cargo test -p ch11-drills --test d03_elm
cargo test -p ch11-drills --test d04_focus
cargo test -p ch11-drills --test d05_event_loop
```

| Drill | Practices |
|-------|-----------|
| d01 layout | header/body/footer bands, a capped sidebar, a centered box, grids, columns that adapt to the width |
| d02 widgets | a `Widget` fuel gauge that stretches to fit; a `StatefulWidget` list that scrolls by as little as possible; exact `Buffer` assertions |
| d03 elm | a docking queue: a pure `update` returning effects, a text `view`, a runtime that performs effects with a fake storage and feeds results back |
| d04 focus | text and stepper fields as trait objects in a `FocusRing`; a form that routes keys to the focused field and completes when the last one submits |
| d05 event loop | merging an `mpsc` and a `watch` into one channel; a loop that draws only when something changed, at most once per frame |

d05 runs on tokio's paused clock, like Chapter 10's drills: "a thousand
events over one second" takes no real time.

Then the [milestone](milestone/README.md).

## Further reading (optional)

- The ratatui website, especially "Concepts" (rendering, layout,
  widgets) and the component-architecture template:
  <https://ratatui.rs>
- The Elm guide's architecture chapter, where this pattern comes from:
  <https://guide.elm-lang.org/architecture/>
- Android's guide to UI state and unidirectional data flow, the same
  ideas in a world you know:
  <https://developer.android.com/topic/architecture/ui-layer>
- `NO_COLOR`: <https://no-color.org>
