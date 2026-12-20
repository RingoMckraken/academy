# Chapter 14 solutions

> Use these only when you're truly stuck, or *after* you've passed, to
> compare approaches.

| Path | What |
|------|------|
| `drills/` (`ch14-drills-solution`) | Every drill solved, with comments. |
| `drift/` (`drift-ref-ch14`) | Reference Drift at the end of Chapter 14. `cargo test -p ch14-milestone` runs the full ch01–ch14 suite against it. |

```sh
cargo test -p ch14-drills-solution
cargo test -p ch14-drills-solution --test d04_features --features metric
cargo test -p ch14-milestone
cargo test -p drift-ref-ch14
cargo run  -p drift-ref-ch14 -- --help
cargo run  -p drift-ref-ch14 --features sync -- --help    # slow first build
```

## The reference design, in brief

```text
src/cli.rs      Cli and CliCommand (clap derive); the Sync variant exists only with the feature;
                a unit test runs Cli::command().debug_assert()
src/config.rs   ConfigFile: every section and key an Option, deny_unknown_fields throughout;
                Settings::resolve(file, env lookup, cli) layers defaults < file < env < flags;
                SpeedSetting derives both Deserialize and ValueEnum
src/export.rs   WorldFile, ShipFile, LocationFile...: plain file types, separate from the domain;
                export() is pretty JSON; import() reads the version first, then validates every
                id, name and cargo load through the domain's own constructors
src/store.rs    a #[cfg(feature = "sync")] impl with open_replica() and sync()
src/main.rs     parse → load settings → one function per command; open_store() picks a replica
                or a local file
```

The domain, the simulation, the UI and the save format didn't change.

## What the measurements showed

Binary size of the reference built as your `drift` package (macOS, arm64):

| Build | Size |
|-------|------|
| debug | 19.5 MB |
| release, defaults | 5.8 MB |
| `strip = true` | 4.8 MB |
| `strip` + `lto = "thin"` + `codegen-units = 1` | 4.2 MB |
| `strip` + `lto = true` + `codegen-units = 1` | 4.0 MB |
| the same, with `--features sync` | 7.2 MB |

Stripping is free and gets most of the saving. LTO gets another 15–20%
at the cost of a slower release build. The `sync` feature costs more
than everything LTO saves, which is the argument for keeping it optional.

## Points worth comparing

- **Two mistakes the reference made and fixed** by running the binary,
  not the tests: two error types both displayed their cause *and* made
  it the `source`, so `anyhow` printed the cause twice. Did yours?
- **The tamper test's history.** It started as a random property test
  and passed even with location checks removed from import: random
  edits almost always hit a price, and its test world had no docked
  ship. The final test tries every value in a small export, deliberately
  built with a ship docked and a ship in flight. When a test passes,
  check that it *can* fail.
- **`--no-color` is a `bool`.** "Flag not given" is `false`, which must
  mean "no opinion", not "color on". Otherwise the flag layer would undo
  `color = false` in the file. A test checks this
  (`leaving_a_flag_out_leaves_the_lower_layers_alone`).
- **Without the feature, a `[sync] url` gets a note, not an error.**
  Refusing to start would punish someone for a config file shared with a
  sync build. Would you have chosen differently?
- **`import` requires `--force` to overwrite.** Destroying a saved game
  should take a deliberate act.
- **`replay` needs `--seed`** rather than guessing from the clock:
  replaying with the wrong seed would quietly print a different game.
