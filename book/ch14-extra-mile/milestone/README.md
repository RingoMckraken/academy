# Chapter 14 milestone: Drift, ready for other people

**Goal:** Drift gets a config file, a real command line, an export
format you'd be happy for other tools to read, and optional remote sync
that costs nothing unless it's switched on. Then you build it small,
and decide how it reaches players.

Spec style: **behavioral**. Each new test file starts with an `adapter`
module: rewrite its function bodies to call your code. What's fixed is
what a *player* sees: the `drift.toml` keys, the environment variable
names, the command-line syntax, and that an export is a JSON object with
a `"version"` number. The types and module layout are yours.

**Requirements the tests can't check:** the `sync` feature (Step 5),
the release profile (Step 6), and trying everything by hand (Step 7).

## Step 0: Dependencies and tests

Add to `[dependencies]` in your Cargo.toml:

```toml
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "1"
clap = { version = "4", features = ["derive", "env"] }
```

```sh
cp book/ch14-extra-mile/milestone/tests/*.rs tests/
```

Three new files: `ch14_config.rs`, `ch14_cli.rs` and `ch14_export.rs`.
No earlier test changed. The new files won't compile until their
adapters call your code: stub the bodies with `todo!()` until then, so
everything else keeps building.

## Step 1: The command line

Replace Chapter 7's "first argument is a galaxy file" with a `clap`
declaration:

```text
drift [OPTIONS] [COMMAND]

Commands:
  play     Play: resume the saved game, or start a new one from GALAXY
  export   Write the saved game as JSON          (--out/-o PATH, default "-": stdout)
  import   Replace the saved game with an export (FILE, --force)
  replay   Replay a journal on a new game and print the final world
           (JOURNAL, --galaxy PATH)

Options (allowed before or after the command):
  --config PATH   --save PATH   --seed N   --speed paused|normal|fast   --no-color
```

No command means `play`. `replay` prints Chapter 12's `World::dump`, so
`drift replay game.journal --seed 42 > out.txt` is a golden master on
the command line. Keep `main.rs` thin: parse, resolve settings
(Step 2), then call one function per command.

## Step 2: `drift.toml` and the settings layers

```toml
[game]
save = "drift.db"          # the save file
galaxy = "my.galaxy"       # start a new game from this file
seed = 42

[sim]
speed = "normal"           # paused | normal | fast
tick_ms = 1000             # real time per tick at normal speed; at least 1
autosave_every = 10        # ticks

[ui]
color = true
keys = "keys.conf"         # Chapter 11's key bindings

[sync]
url = "libsql://..."       # Step 5. There is no token key, on purpose.
```

Every key and every section is optional. A key or section Drift doesn't
know is an error that names it and its line. The file is `drift.toml`
in the current directory if it exists, or whatever `--config` names (and
then it must exist).

Environment variables override the file: `DRIFT_SAVE`, `DRIFT_SEED`,
`NO_COLOR` (any non-empty value turns color off), `DRIFT_SYNC_URL`, and
`DRIFT_SYNC_TOKEN` (the only place a token can come from). An empty
variable counts as unset. Command-line flags override everything.

Replace the scattered constants and `std::env::var` calls in `main.rs`
(`SAVE_FILE`, `KEYS_FILE`, `DRIFT_SEED`, `NO_COLOR`) with the resolved
settings. Your `SimConfig` from Chapter 10 is what `[sim]` fills in.

## Step 3: Export and import

`drift export` writes the saved game as pretty-printed JSON, and `drift
import FILE` reads one back into the save file. Import refuses to
overwrite an existing game unless given `--force`.

Design the format yourself (section 2 of the README argues for separate
file types). The tests check that:

- it's a JSON object with a top-level `"version"` number, and a
  version your code doesn't know is refused with a message that says so;
- any world, at any point in its life, comes back with an identical
  `dump()`, and then plays on identically;
- exporting is deterministic (same world, same bytes);
- truncated or unrelated JSON is refused;
- changing **any single** number or string in an export (to 0, 99,
  `u32::MAX`, -1 or `"Nonsense"`) is either refused or still gives a
  valid world: ships at systems that exist, routes through systems that
  exist, cargo that fits, lanes between real systems. Import must never
  panic.

## Step 4: Errors a player can act on

Run each of these and read the output as if you'd never seen the code:

```sh
cargo run -- exprot                          # a typo: clap should suggest `export`
printf '[ui]\ncolour = false\n' > drift.toml && cargo run
DRIFT_SEED=lucky cargo run
cargo run -- import nonsense.json            # a file that doesn't exist
cargo run -- --save fresh.db export          # no saved game
```

Each should be one clear message, with no `Debug` output and no
backtrace. Chapter 4's rule still applies: put the cause in the message
or make it the `source`, never both, or `anyhow` prints it twice.
(The reference broke that rule twice in this chapter and only noticed
by running it.)

## Step 5: The `sync` feature

```toml
[features]
sync = ["libsql/replication", "libsql/tls"]
```

With `--features sync` and a `[sync] url`:

- the save file opens as an embedded replica
  (`Builder::new_remote_replica`), syncing once at startup;
- a `drift sync` command exists, syncs now, and says how many frames
  arrived;
- a URL without `DRIFT_SYNC_TOKEN` is an error that names the variable.

Without the feature, none of that is compiled: `drift sync` is an
unknown command, and a `[sync] url` gets a one-line note that this build
can't sync (a note, not an error: the game still works locally).

Check that both builds stay clean:

```sh
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features sync -- -D warnings
```

The second build compiles libsql's networking stack, so it's slow the
first time. You don't need a server to finish this step. If you want to
try it for real, section 6 of the README has pointers.

## Step 6: A release profile

Add a `[profile.release]` to your Cargo.toml (it's the workspace root,
so it applies to everything). Then measure:

```sh
cargo build --release && ls -l target/release/drift
```

Try `strip`, `lto` and `codegen-units` one at a time, and keep what you
can justify. Run your Chapter 12 benchmark (`cargo bench --bench
advance`) before and after LTO: did it change anything you can measure?

## Step 7: Try it by hand

```sh
cargo run -- --speed fast                    # play a bit, buy something, quit
cargo run -- export -o save.json
cargo run -- --save copy.db import save.json
cargo run -- --save copy.db export | diff - save.json && echo identical
```

## Acceptance

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features sync -- -D warnings
cargo build --release
```

Plus Steps 4 and 7 by hand.

## Hints (read only if stuck)

<details><summary>"Not set" versus "set to the default"</summary>

Parse the file into a struct where every field is an `Option`, with
`#[serde(default, deny_unknown_fields)]` on every section. Then layer:
start from the defaults, and for each layer in order, overwrite a value
only where the layer has `Some`. `--no-color` is a `bool` flag, so
"not given" is `false`: only act on `true`, or a missing flag would
turn color back on.
</details>

<details><summary>Testing settings without touching the real environment</summary>

Have your resolve function take the environment as
`impl Fn(&str) -> Option<String>`. `main` passes
`|name| std::env::var(name).ok()`. The test adapter passes a closure
over a list. Take the command line as your parsed `clap` struct, which
tests build with `try_parse_from`.
</details>

<details><summary>The same speed names in TOML and on the command line</summary>

One enum can derive both `serde::Deserialize` (with
`#[serde(rename_all = "lowercase")]`) and `clap::ValueEnum` (which
lowercases by default). Convert it into Chapter 10's `Speed` with a
`From` impl, so `sim` doesn't need to know about either crate.
</details>

<details><summary>A newer format version should fail as "newer version"</summary>

If you deserialize straight into your full file type, a newer file
fails on whatever field it added or renamed. Deserialize twice: first
into a local `struct VersionOnly { version: u32 }` (serde ignores the
other keys, as long as that struct doesn't deny unknown fields), check
the number, then deserialize the whole thing.
</details>

<details><summary>Import that can't produce an impossible world</summary>

Don't assign fields directly from the file. Build each system and ship
with the constructors from Chapters 1–2, check every id against the
systems you've already added, and load cargo with `CargoHold::load`, so
a hold that can't fit it is an error. Collect ids in a `HashSet` as you
go: two ships with the same id is also an impossible world.
</details>

<details><summary>Code that only exists with the feature</summary>

`#[cfg(feature = "sync")]` works on an `impl` block, a function, a
match arm and an enum variant. For a field that only sync code reads,
`#[cfg_attr(not(feature = "sync"), allow(dead_code))]` keeps the
non-sync build free of warnings. In `main`, you can have one
`#[cfg(feature = "sync")]` block and one `#[cfg(not(feature = "sync"))]`
block next to each other.
</details>

<details><summary>clap's error comes out with "Error: " and a backtrace hint</summary>

In `main`, use `Cli::parse()`, not `try_parse()` with `?`. `parse`
prints clap's own formatted message (with colors and the usage line)
and exits with the right status code, 2 for a usage error. Use
`try_parse_from` only in tests.
</details>

## Discussion questions for our session

1. Your export has its own file types. When would you derive serde on
   the domain types instead? What does Chapter 8's save file do, and
   should it use the export format instead of its own tables?
2. `Settings` holds the sync token and derives `Debug`. One
   `tracing::info!(?settings)` and the token is in `drift.log`. What are
   the options: a `Secret<String>` newtype whose `Debug` prints `***`,
   keeping the token out of `Settings` entirely, or something else?
3. With sync, two machines playing the same save at once means the
   last save wins. What would it take to detect that and refuse, rather
   than lose a game silently? (Think about Chapter 8's schema and a
   version column.)
4. The export format is version 1. Write down what you'd do for version
   2 if `Ship` gained a `fuel` field. Can version-2 Drift read version-1
   files? Can version-1 Drift read version-2 files? Should it?
5. Should `sync` be a default feature? Who pays for each answer: in
   build time, in binary size, and in what a player has to know?
6. You want to build a real-time game next. Sketch which parts of Drift
   you'd keep as plain Rust (no engine types) and which become Bevy
   systems. Where does the fixed timestep from drill 5 go?
