# Chapter 11 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch11-drills-solution`) | Every drill solved, with comments. |
| `drift/` (`drift-ref-ch11`) | Reference Drift at the end of Chapter 11. `cargo test -p ch11-milestone` runs the full ch01–ch11 suite against it, and `cargo test -p drift-ref-ch11` runs its component unit tests. |

```sh
cargo test -p ch11-drills-solution
cargo test -p ch11-milestone
cargo test -p drift-ref-ch11
cargo run -p drift-ref-ch11
```

## The reference design, in brief

```text
src/keymap.rs          KeyContext, KeyChord (normalized, FromStr + Display), Keymap (HashMap, lookup, apply_config, bindings)
src/app.rs             Action (+ Cancel, Show, SelectPrev/Next, Buy/Sell, …), Screen, Focus, Overlay, AppEvent;
                       update() routing, refresh(), open_trade(), perform() shared by prompt, dialog and table
src/ui.rs              render: header (tabs + status), screen, hint line, log, command, overlay
src/ui/theme.rs        Theme by role; color() and plain()
src/ui/table.rs        SelectTable: rows of text in, row index out
src/ui/dialog.rs       centered(), draw_frame(), Outcome<T>, ConfirmDialog, TradeDialog (+ TradeTerms, TradeOrder)
src/ui/screens.rs      MarketScreen and FleetScreen: a SelectTable each, plus sync() from the world
src/ui/map.rs          GalaxyMap: a Canvas in galaxy coordinates
src/ui/help.rs         HelpOverlay: generated from the Keymap
src/domain/world.rs    position_of(ship): where a ship is, partway along its hop
src/main.rs            NO_COLOR, keys.conf, merge_events() (input thread + two forwarders), drain-then-draw loop
```

## Points worth comparing

- **One path for commands.** A typed `buy 5 water`, the trade dialog and
  Enter on the fleet table all end in `App::perform(Command)`. That's why
  remote mode needed no extra work for the dialog.
- **`refresh` after every `update`.** It's cheap here (8 market rows, a
  few ships). Did you track a dirty flag instead? What would make that
  worth the bookkeeping?
- **The market keeps every commodity, always in `Commodity::ALL` order**,
  so a row index means the same commodity in every snapshot. A filtered
  list would make the highlight jump whenever stock ran out.
- **The fleet's highlight isn't the selected ship.** Snapshots arrive
  every tick, so syncing the highlight to the selection would yank it
  away while the player browses. The selected ship gets a `★` instead.
- **`Overlay::Trade(Box<TradeDialog>)`**, because of clippy's
  `large_enum_variant`.
- **`LazyLock<Keymap>`** backs the old `action_for_key`, so the default
  table is built once rather than on every call.
- **The help overlay is a `Widget`, not a `Component`.** It has no state
  of its own: it's a view of the keymap.
