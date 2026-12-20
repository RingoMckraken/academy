# Chapter 11 milestone: the full interface

**Goal:** Drift gets a real interface. Tabbed screens (bridge, galaxy
map, market, fleet), trading from a table through a dialog, a fleet
list, a confirm-to-quit dialog, a help screen built from the live key
bindings, keys you can rebind in `keys.conf`, and a no-color theme. The
typed commands from earlier chapters all keep working.

Spec style: **behavioral**. The tests use the `adapter` module at the
top of `tests/ch11_ui.rs`; rewrite its bodies to call your code. Every
test drives the app with key presses and checks the world, the log or
the screen text, so your component design is up to you.

**One extra requirement the tests can't check:** each new component
gets its own unit tests in `src/ui/` (`#[cfg(test)] mod tests`), with
no `App` involved. That's the point of making them components.

## Step 0: Tests

```sh
cp book/ch11-tui/milestone/tests/*.rs tests/
```

Two earlier assertions changed in `tests/ch03_app.rs`, both in the
`keys::mapping` test:

- **Esc** now maps to a new `Action::Cancel` (it closes a dialog or
  clears the line). Quitting is Ctrl+C, or `q` and a confirmation.
- **F5** now shows the Fleet screen, so the "unbound key" example is F12.

`action_for_key` stays. It means "what this key does while typing, with
the default bindings". The app itself looks keys up in its own,
configurable keymap.

## The spec: default keys

| Context | Key | Does |
|---|---|---|
| everywhere | Ctrl+C | quit at once |
| everywhere | Esc | cancel: close a dialog, clear the command line, or leave a table for the command line |
| everywhere | Enter | submit / confirm / activate the highlighted row |
| everywhere | Tab, Shift+Tab | move focus between the command line and the screen |
| everywhere | F1 | toggle help |
| everywhere | F2, F3, F4, F5 | Bridge, Map, Market, Fleet |
| everywhere | PgUp, PgDn | scroll the log |
| typing | ←, →, Home, End, Backspace, Delete, ↑, ↓ | edit the line, history (as before) |
| typing | any other character | types it |
| browsing | ↑/k, ↓/j, Home, End | move the highlight |
| browsing | b, s | buy, sell the highlighted commodity (Market). Enter also buys. |
| browsing | Enter | select the highlighted ship (Fleet) |
| browsing | q | ask "Quit Drift?" (y or Enter = yes, n or Esc = no) |
| browsing | ? | toggle help |
| browsing | 1, 2, 3, 4 | Bridge, Map, Market, Fleet |

"Typing" is when the command line or the trade dialog's quantity field
has focus. "Browsing" is when a screen has focus, or the help or quit
dialog is open. An open dialog takes every key except Ctrl+C.

**Words the tests look for on screen**: each screen's name in the tab bar
(`Bridge`, `Map`, `Market`, `Fleet`); the market's columns, including
`Held`; the trade dialog's total price, formatted like `Credits` (`30 cr`);
on the map, every system's name and the selected ship's name; on the
fleet screen, ship names, classes and locations; in the help, key names
as `keys.conf` writes them (`ctrl+c`, `f10`). The header shows the tick
and the player's credits on every screen.

**`keys.conf`**, one binding per line, `#` starts a comment:

```text
# context   key       action
browsing    x         buy
browsing    b         none        # unbind
global      f10       help
```

Contexts are `global`, `typing` and `browsing`. Keys are a character, a
name (`enter esc tab backtab backspace delete up down left right home
end pageup pagedown space`) or `f1`–`f12`, optionally with `ctrl+`,
`alt+` or `shift+`. Actions are kebab-case names of your actions (the
reference uses `quit confirm-quit cancel submit help focus-next
focus-prev screen-bridge screen-map screen-market screen-fleet
select-prev select-next buy sell scroll-up scroll-down cursor-left
cursor-right home end backspace delete history-prev history-next`), plus
`none` to unbind. The tests use `buy`, `help` and `none`. A bad line is
an error that names the line number, and nothing in the file is applied.

## Step 1: Actions and a keymap

Grow `Action` into the UI's whole vocabulary: cancel, focus, help,
showing a screen, moving a highlight, buy, sell, ask-to-quit. Then
replace the `match` in `action_for_key` with a keymap: a map from
(context, normalized key) to action, with `Keymap::default()` holding the
table above. Parse and display key names with `FromStr` and `Display`,
from one table that both directions read, so they can't disagree.

Normalize as you look up: drop SHIFT from character keys (the case
already says it), and fold the case of letters with Ctrl or Alt (`ctrl+C`
is `ctrl+c`).

## Step 2: Focus and routing

Add a current screen, a focus (command line or screen) and an optional
open dialog to `App`. Then route actions in priority order: Quit, then an
open dialog, then app-wide actions, then whatever has focus. Add one
entry point for keys (`handle_key`) that picks the context and looks the
key up.

Typed commands go through the same path they always did. In particular,
`App::new` and `app.update(Action::Input(..))` must still work, because
every earlier test uses them.

## Step 3: Reusable components

Build these without any Drift types beyond `Action`, and unit-test each
one on its own:

- **A selectable table**: rows of text in, chosen row index out. Keeps
  its selection when its rows are replaced, clamped if the table shrank.
- **A confirm dialog**: a question in, yes/no out.
- **A theme**: styles by role. A colored default and a plain one with no
  colors at all.
- **Dialog helpers**: a centered `Rect`, and a frame drawn over `Clear`.

Make the existing `InputLine` and `LogView` theme-aware, and position the
cursor by display width rather than character count (`Span::width`).

## Step 4: The screens

- **Header**: tabs, plus the tick, speed and credits.
- **Bridge**: the Chapter 3–10 layout, unchanged (earlier tests read it).
- **Map**: a `Canvas` in galaxy coordinates, with lanes, systems (and how
  many ships are docked), ships in flight, the selected ship's remaining
  route highlighted, and a legend saying where the selected ship is.
  Ships in flight need a position partway along their hop. Add
  `World::position_of(ship)` rather than working out hop lengths in the
  UI.
- **Market**: every commodity at the selected ship's system (or
  destination), with stock, buy and sell prices, how many you hold, and
  the trend sparkline.
- **Fleet**: every ship with its class, location and hold. The selected
  ship is marked.
- **Hints**: one line naming the keys that matter right now, read from
  the keymap so rebinding shows up there too.

The market and fleet screens rebuild their rows from the world whenever
it changes. Do that in one place, called after every change, so that no
screen can show a stale world.

## Step 5: Trading through a dialog

`b`/`s` (or Enter) on the market opens a trade dialog showing the unit
price and the most the player could trade, with a quantity field (your
`InputLine` again) and a live total. Enter submits a number above 0 or
`all`; anything else shows an error and keeps the dialog open. Esc
cancels. The ship must be docked; if it isn't, log an error instead of
opening the dialog.

A submitted dialog becomes the same `Command::Buy`/`Command::Sell` a typed
`buy 5 water` produces, and goes through the same code path. In remote
mode that path queues a request for the simulation, so dialog trades
work with Chapter 10's sim for free (a test checks this). Log it like a
typed command (`> buy 5 Water`).

## Step 6: Help, `keys.conf` and `NO_COLOR`

- **Help** (F1 or `?`): every binding, grouped by context, generated
  from the keymap.
- **`keys.conf`**: if the file exists next to where Drift runs, apply it
  on top of the defaults. A bad file isn't fatal: start with the defaults
  and log the error.
- **`NO_COLOR`**: if it's set and not empty, use the plain theme.

## Step 7: One event loop

Replace Chapter 10's polling loop. Merge three sources into one
`mpsc` channel of app events:

- a **thread** that blocks on `crossterm::event::read` and forwards keys
  and resizes with `blocking_send`;
- a **task** forwarding each new snapshot from the `watch`;
- a **task** forwarding sim events from the `broadcast` (log lag, carry
  on).

The loop then waits on the channel, handles everything queued, sends the
app's requests, and draws once. No timeouts and no polling.

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run
```

In the game: F4, Tab, pick a commodity, `b`, a quantity, Enter. F3 for
the map while a ship flies. F5, pick the other ship, Enter. F1 for help.
Put `browsing x buy` in `keys.conf`, restart, and check that `x` buys and
the help says so. `NO_COLOR=1 cargo run` shows no colors. `q`, `y` quits.

## Hints (read only if stuck)

<details><summary>The dialog needs <code>&mut self</code> while it's inside <code>self</code></summary>

Take it out first: `if let Some(overlay) = self.overlay.take() { ... }`.
Now it's a local variable, and `self` is free to borrow mutably. Put it
back only if it's still open: have the handler return `Option<Overlay>`.
</details>

<details><summary>Rendering a <code>Table</code> needs <code>&mut TableState</code>, but <code>render</code> has <code>&self</code></summary>

The simplest fix: build a `TableState` from your selection inside
`render` and pass that. You lose the remembered scroll offset (a
discussion question). Don't reach for `RefCell` until you've decided you
need the offset.
</details>

<details><summary>Clippy: <code>large_enum_variant</code> on the overlay enum</summary>

An enum is as big as its biggest variant, so one big dialog makes every
`Option<Overlay>` big, even `None`. `Box` the big variant.
</details>

<details><summary><code>blocking_recv</code> panics: "Cannot block the current thread from within a runtime"</summary>

The UI loop runs on `main`'s own thread, outside the runtime. Spawn the
forwarders inside `runtime.enter()`, but let the guard drop before the
loop starts.
</details>

<details><summary>The plain-theme test finds a colored cell</summary>

Look for hard-coded colors left from earlier chapters: `.dark_gray()`,
`.yellow()`, `.red()` in panels and the log. Every style should come from
the theme.
</details>

## Discussion questions for our session

1. The reference table draws with a fresh `TableState` every frame, so
   the scroll offset isn't remembered. When would a player notice? What
   are the options for keeping it (`render(&mut self)`, a `Cell`, state
   kept by the owner), and what does each cost?
2. The dialog checks "a number above 0", and the domain checks "you can
   afford it". Should the dialog also refuse quantities above the max it
   shows? Where does validation belong, and what happens when two layers
   disagree?
3. The bridge panels borrow the world at render time, while the market
   and fleet screens keep view models rebuilt by `refresh`. Which would
   you pick for a new screen, and why?
4. Every component keeps its own copy of the theme. What are the
   alternatives (a `&Theme` argument to `render`, a context struct, a
   global), and what does each make easier or harder?
5. The keyboard thread is blocked in `event::read` when the game quits,
   so it never ends cleanly. Does it matter? How would crossterm's async
   `EventStream` change the design?
6. Esc used to quit and now cancels, so a Chapter 3 test changed. As an
   app evolves, when should an old test be updated, when deleted, and
   when is a failing old test telling you the change is wrong?
