# Chapter 14: Going the extra mile

> **You'll learn** serde's data model and the attributes that shape a
> format; why a file format deserves its own types; layered
> configuration (defaults, file, environment, flags) and where secrets
> belong; a command line from `clap`'s derive API; cargo features and
> conditional compilation; libsql **embedded replicas** for syncing a
> local database with a remote one; release profiles and what each knob
> buys; packaging and distribution; and what carries over from Drift to
> a real-time game in Bevy.
> **You'll build** a `drift.toml` config file, a proper command line
> (`drift export`, `drift import`, `drift replay`), a versioned JSON
> export that refuses impossible worlds, and optional remote sync behind
> a `sync` feature.
> **Time:** about 8 hours, plus as long as you like on section 8.

Drift is finished as a game. This chapter is about everything around
the game that makes it a program other people can run: configuring it,
scripting it, moving its data around, building it small and fast, and
shipping it. The last section looks forward, to the game you said you
want to build next.

---

## 1. serde: one data model, many formats

`serde` doesn't know about JSON or TOML. It defines a **data model** (bool,
integers, strings, sequences, maps, structs, enums...) and two traits:

- `Serialize`: "here is how to describe me in the data model".
- `Deserialize`: "here is how to build me from the data model".

A format crate (`serde_json`, `toml`, `bincode`, `ron`...) implements a
`Serializer` and `Deserializer` that translate between the data model and
bytes. So one `#[derive(Serialize, Deserialize)]` works with every format,
and drill 1 reads the same `Manifest` type from JSON and TOML.

```rust
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Manifest {
    ship_name: String,                      // "shipName"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    captain: Option<String>,                // left out when None
}
```

The derive generates code at compile time: no reflection, no runtime
type inspection. If you know Jackson, attributes play the role of
annotations, but a mistake is usually a compile error rather than a
runtime surprise.

The attributes you'll use most:

| Attribute | Effect |
|-----------|--------|
| `rename_all = "camelCase"` (on a type) | every field or variant renamed |
| `rename = "x"` (on a field) | one field renamed |
| `default` | missing means `Default::default()` (on a type: for every field) |
| `skip_serializing_if = "Option::is_none"` | leave the field out of the output |
| `deny_unknown_fields` | an unknown key is an error, not ignored |
| `tag = "type"` (on an enum) | `{"type": "docked", "at": 3}`, the tag inside the object |
| `transparent` (on a one-field struct) | serialized as just that field |
| `with = "module"` (on a field) | your own `serialize` and `deserialize` functions |
| `flatten` | inline a nested struct's fields into this one |

Two things to know:

- **`deny_unknown_fields` doesn't work together with `flatten`.** serde
  documents this. Pick one per struct.
- **Enum representation is a format decision, not a detail.** serde's
  default (externally tagged, `{"Docked": {"at": 3}}`) is the most
  general; `tag = "type"` (internally tagged) is what most JSON APIs
  use but doesn't work for tuple variants. Decide on purpose, because
  changing it later breaks every file already written.

## 2. Domain types and file types

It's tempting to put `#[derive(Serialize, Deserialize)]` on `World`,
`Ship` and the rest and call `serde_json::to_string(&world)`. Drift's
reference doesn't, for the same reason Chapter 8's save file has its own
tables rather than a blob:

- **A file format is a promise.** Exports outlive the code that wrote
  them. If the format *is* the domain types, every internal refactor
  (like Chapter 13's `Table`) silently changes the format and breaks old
  files.
- **Deserializing isn't validating.** A derived `Deserialize` for `Ship`
  would happily build a ship docked at system 99 in a galaxy of seven.
  Your domain has rules (cargo fits in the hold; lanes join real
  systems), and the constructors from Chapters 1–2 enforce them.
  Deserialize into plain **file types**, then convert to the domain
  through those constructors.
- **The domain stays independent.** `domain/` doesn't depend on serde
  at all.

```text
   JSON ──serde──▶ WorldFile ──from_file (validates)──▶ World
   JSON ◀──serde── WorldFile ◀──────to_file────────── World
```

It costs more code (the reference's `export.rs` is about 340 lines). For
a format other people depend on, it's worth it. For a private cache
that's thrown away whenever the code changes, deriving on the domain
types is fine.

**Versioning:** put a `"version"` number at the top. To read it before
anything else, deserialize the text twice: once into a tiny struct that
only has `version` (serde ignores the other keys), then, if the version
is one you understand, into the real type. Then a file from a newer
Drift fails with "this export is format version 2", not with whatever
field it added.

## 3. Configuration in layers

Almost every program you've shipped merges settings from several places.
Drift's order, lowest to highest priority:

```text
built-in defaults  <  drift.toml  <  environment variables  <  command-line flags
```

The shape that makes this easy is a **layer type where everything is an
`Option`**: `None` means "this layer has no opinion", which is different
from "this layer says the default". Merging is then `Option::or`, field
by field (drill 2), and turning the merged layers into settings fills in
defaults and checks required values once, at the end.

Details that matter to players:

- **A misspelled key is an error.** `deny_unknown_fields` turns
  `colour = false` into "unknown field `colour`, expected `color` or
  `keys`" with the line shown, instead of a setting that does nothing.
- **Empty environment variables count as unset.** `DRIFT_SEED= drift`
  shouldn't be an error.
- **`NO_COLOR`** (see <https://no-color.org>) turns color off if it's set
  to anything except the empty string.
- **Don't read the real environment inside the logic.** Pass a lookup
  function (`impl Fn(&str) -> Option<String>`). In `main` it's
  `|name| std::env::var(name).ok()`; in a test it's a closure over a list.
  The real environment is shared by every thread in the process, so
  tests that call `std::env::set_var` interfere with each other. Since
  edition 2024, `set_var` is `unsafe` for exactly this reason.

### Secrets don't go in config files

The sync token is a password. Config files get committed, pasted into
bug reports and backed up. So `drift.toml` has no `token` key at all
(and `deny_unknown_fields` means putting one there is an error), and the
token comes only from `DRIFT_SYNC_TOKEN`. Never log it either: the
reference logs the sync URL, never the token.

## 4. A command line with `clap`

With the derive API, the type is the specification:

```rust
/// A terminal space-trading game.
#[derive(Parser)]
#[command(name = "drift", version)]
struct Cli {
    /// The save file.
    #[arg(long, global = true)]
    save: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<CliCommand>,
}

#[derive(Subcommand)]
enum CliCommand {
    /// Write the saved game as JSON.
    Export {
        #[arg(long, short, default_value = "-")]
        out: PathBuf,
    },
}
```

From that, clap generates the parser, `--help` (from the doc comments),
`--version` (from Cargo.toml), and error messages with suggestions
("tip: a similar subcommand exists: 'export'").

Things worth knowing:

- **`Cli::parse()` exits the process** on `--help` or a usage error.
  That's right for `main` and wrong for tests. Tests use
  `Cli::try_parse_from(["drift", "export", "-o", "x.json"])`. Note that
  the program name comes first.
- **`Cli::command().debug_assert()`** checks the declaration itself
  (duplicate flags, a required positional after an optional one...). Put
  it in a test, so a mistake fails in CI, not in a player's terminal.
- **`global = true`** lets a flag appear after the subcommand
  (`drift export --save other.db`).
- **`ValueEnum`** on an enum gives you `--speed paused|normal|fast` with
  the choices in `--help` and suggestions on a typo. Drift's
  `SpeedSetting` derives both `ValueEnum` and `Deserialize`, so the
  config file and the command line accept exactly the same names.
- **`value_parser = my_fn`** with `fn(&str) -> Result<T, String>` parses
  a custom type, and clap puts your `Err` text into its usage error.
- **A command line is an API.** Scripts depend on it. Renaming a flag
  breaks them just like renaming a public function.

## 5. Cargo features and conditional compilation

A feature is a named switch in Cargo.toml, off unless asked for:

```toml
[features]
sync = ["libsql/replication", "libsql/tls"]
```

Turning on `sync` turns on two features of the `libsql` dependency,
which pull in its networking code (HTTP, TLS, gRPC). In code:

```rust
#[cfg(feature = "sync")]
impl Store {
    pub async fn sync(&self) -> Result<usize> { ... }
}
```

Two tools, and they're not interchangeable (drill 4):

- **`cfg!(feature = "sync")`** is an expression, `true` or `false`.
  *Both* branches are compiled and type-checked; the optimizer removes
  the dead one. Use it for small differences in behavior.
- **`#[cfg(feature = "sync")]`** removes the item it's on, as if it
  were never written. Use it when the code names something that only
  exists with the feature (an optional dependency, a cfg'd function).
  `#[cfg(not(...))]` gives the other version.

`#[cfg]` works on items, statements, match arms, fields and enum
variants. Drift's `CliCommand::Sync` variant only exists in sync builds,
so `drift sync` is an unknown command without the feature and `--help`
doesn't list it.

The rules that keep features sane:

- **Features must be additive.** Turning one on may add things, never
  remove or change them. Cargo builds a dependency **once** per build,
  with the **union** of every feature anyone asked for (feature
  unification). If crate A needs `serde` without `std` and crate B turns
  `std` on, A gets `std` too. A feature that *removes* behavior breaks
  whoever didn't ask for it.
- **Test every combination you ship.** `cargo test` only builds the
  default set. CI should also run `--features sync` (and
  `--all-features`, and `--no-default-features` if you have defaults).
  The `cargo hack` tool runs every combination for you.
- **A feature is a public API**, like a function: renaming one breaks
  everyone's build.

Cargo also sets plenty of `cfg`s itself: `debug_assertions` (on in debug
builds), `test` (when compiling tests), `target_os = "windows"`, and so
on. And `env!("CARGO_PKG_VERSION")` reads an environment variable *at
compile time*. Cargo sets that one for every crate it builds.

## 6. Embedded replicas: libsql with a remote

Drift has been strictly local: one SQLite file. libsql can also keep that
file in step with a remote primary database. That's an **embedded
replica**:

```text
             writes ─────────────▶  remote primary (Turso, or sqld)
  Drift  ──┤                               │
             reads ◀── local file ◀── sync ─┘
```

- **Reads** come from the local file, as fast as ever, and work offline.
- **Writes** go to the primary over the network. `read_your_writes(true)`
  (the reference sets it explicitly) makes your own writes visible
  locally straight away.
- **`db.sync()`** pulls everyone else's changes into the local file.
  There's also a `sync_interval` option for syncing in the background.

In code, only *opening* the database changes:

```rust
let db = libsql::Builder::new_remote_replica(path, url, token)
    .read_your_writes(true)
    .build()
    .await?;
db.sync().await?;
// From here, `db.connect()` and everything in Store work unchanged.
```

That's the payoff from Chapter 8: `Store` talks to a `Connection`, and
doesn't care what's behind it.

Things to understand before you rely on it:

- **There's one writer: the primary.** A replica isn't a peer, and two
  replicas don't merge conflicting edits. Drift writes a whole snapshot
  per save, so if you play the same save on two machines at once, the
  last save wins. That's fine for "my game follows me between
  machines", and not a basis for multiplayer.
- **Writes need the network.** Offline, reads still work but saves
  fail. Chapter 10's persist task already handles that: the game log
  shows "Error: could not save: ...", and the game carries on.
- **The token is a credential** (section 3).
- **libsql's sync features are heavy.** Building with `--features sync`
  adds the HTTP, TLS and gRPC stacks to your build. In the reference the
  release binary goes from 4.0 MB to 7.2 MB, and the first build takes
  noticeably longer. That's what the feature flag is for: nobody pays
  for it unless they want it.

### Trying it for real (optional)

I only tested sync against nothing (an unreachable address, to check
the error handling), so these steps are from the documentation. Check
the current Turso and libsql docs before you follow them, because hosted
services change.

- **Hosted:** create a database with the Turso CLI, then get its URL and
  an auth token (`turso db show <name> --url`,
  `turso db tokens create <name>`).
- **Self-hosted:** run libsql's server, `sqld`, locally. It's published
  as a Docker image; see the libsql repository's docs.

Then:

```sh
export DRIFT_SYNC_TOKEN=...            # never in drift.toml
cargo run --features sync -- --save synced.db
```

with `url = "libsql://..."` under `[sync]` in `drift.toml`.

## 7. Release builds, profiles and packaging

`cargo build` uses the `dev` profile (fast to compile, slow to run, with
debug assertions and overflow checks). `cargo build --release` uses
`release`. You can tune both in the **workspace root's** Cargo.toml:

```toml
[profile.release]
strip = true          # drop symbol tables from the binary
lto = "thin"          # link-time optimization across crates
codegen-units = 1     # optimize the crate as one unit, not 16 in parallel
# panic = "abort"     # no unwinding: smaller, but see below
```

What each one did to the reference Drift binary (macOS, arm64):

| Build | Size |
|-------|------|
| debug | 19.5 MB |
| release, defaults | 5.8 MB |
| `strip = true` | 4.8 MB |
| `strip` + `lto = "thin"` + `codegen-units = 1` | 4.2 MB |
| `strip` + `lto = true` (fat) + `codegen-units = 1` | 4.0 MB |
| the same, with `--features sync` | 7.2 MB |

LTO and one codegen unit make the release build slower to *compile* (it
can no longer split the work across cores), which is why they're not the
default. Measure run-time speed with your Chapter 12 benchmark before
claiming they made Drift faster. For a game that's waiting on the
keyboard, size and startup matter more.

`panic = "abort"` skips unwinding, which saves more size. But then
nothing runs `Drop` on a panic, so the save task can't finish. ratatui's
panic hook still restores the terminal, because hooks run before the
abort. Decide whether losing the last few seconds of a game on a crash
is acceptable.

Other profile facts:

- **`overflow-checks`** are on in debug and **off in release**: `u32`
  arithmetic that overflows panics in tests and wraps silently in
  release. That's why Drift uses `checked_*` and `saturating_*` where
  overflow is possible, rather than relying on the panic.
- **`debug = "line-tables-only"`** in release keeps enough information
  for useful backtraces and profiles (Chapter 13's samply) without the
  full debug size.
- A custom profile (`[profile.profiling] inherits = "release"`) gives a
  third build type without touching the other two.

### Getting Drift to people

In increasing order of effort:

1. **`cargo install --path .`** builds a release binary into
   `~/.cargo/bin`. That's enough for you and anyone with a Rust
   toolchain.
2. **Publish to crates.io** (`cargo publish`), and then anyone can
   `cargo install drift-game`. That needs `description`, `license` and
   `repository` in `[package]`, and a name nobody has taken.
   `cargo publish --dry-run` checks everything without uploading.
3. **Prebuilt binaries for people without Rust.** `cargo-dist`
   (<https://opensource.axo.dev/cargo-dist/>; its command is `dist`)
   generates a CI workflow that, on each version tag, builds Drift for
   macOS, Linux and Windows, uploads the archives to a GitHub release,
   and writes shell and PowerShell installer scripts. You run
   `dist init` once and commit what it generates.

I haven't run `cargo publish` or `dist` for Drift: both act on outside
services (crates.io, your GitHub), so they're your call. Before you do,
note that `cargo publish` is permanent. You can yank a version, but you
can never delete it.

## 8. From Drift to a game: what carries over to Bevy

You said you want to build a game. Bevy is the most popular Rust game
engine, and a surprising amount of this book is already Bevy-shaped:

| In Drift | In Bevy |
|----------|---------|
| Chapter 13's ECS drill: entities, component columns, systems as functions over queries | Bevy's core: `Query<(&mut Position, &Velocity)>` in a system function |
| `World` singletons (the player, pricing model) | **Resources**: `Res<T>` / `ResMut<T>` |
| Drill 5's fixed timestep | the `FixedUpdate` schedule, with `Time<Fixed>` |
| Chapter 12's determinism, journal and replay | the same discipline: seeded RNG, fixed steps, inputs recorded as events |
| Chapter 10's channels and `SimEvent`s | **Events** (`EventWriter`/`EventReader`), or messages in newer versions |
| Chapter 11's components with `handle_key` and `render` | systems reading input resources; UI as entities |
| Chapter 3's state machine (`Docked` → `Departing`...) | **States**, with systems that run on enter and exit |
| Cargo features (this chapter) | Bevy itself is a stack of features: you turn off what you don't use |
| Chapter 2's borrow rules | the scheduler runs systems in parallel when their data access doesn't conflict; one system asking for conflicting access (`&mut T` twice) panics at startup |

What's new in Bevy is everything Drift never needed: rendering,
assets, audio, windowing and input devices. Its API also changes
between versions more than most crates do. So:

- Start from the current **Bevy quick start** (<https://bevyengine.org/learn/>)
  and match its version exactly. Blog posts for older versions often
  don't compile.
- A good first project is **Drift's galaxy map in 2D**: systems as
  circles, lanes as lines, ships moving along them in `FixedUpdate`,
  interpolated with `alpha` (drill 5) when drawn. You already know the
  rules; only the presentation is new.
- Keep the rules in plain Rust with no Bevy types (like Drift's
  `domain/`), and write thin Bevy systems around them. Then the rules
  stay testable with `cargo test` and no window, and your Chapter 12
  property tests and golden master still work.

## 9. Pitfalls for Java and Go developers

- **Expecting reflection.** serde and clap generate code at compile
  time. If a field isn't in the type, it doesn't exist; there's no
  `Map<String, Object>` escape hatch unless you ask for one
  (`serde_json::Value`).
- **Serializing domain objects directly** (the Jackson-on-entities habit).
  See section 2.
- **Ignoring unknown config keys** (the Spring/Viper default). In Rust
  it's one attribute to make them errors, and that helps the player.
- **Changing process-wide state in tests.** `std::env::set_var` in one
  test affects every other test running at the same time. Pass lookups
  in.
- **Non-additive features**, like Go build tags used as either/or
  switches. Cargo unifies features, so "either/or" becomes "both".
- **Shipping a debug build.** It's often ten times slower. And
  remember that overflow checks are off in release.
- **Secrets in config files or logs.** Environment variables or a
  secret store, and never `tracing::info!(?settings)` if settings
  contain a token. The reference's `Settings` has `sync_token` and
  derives `Debug`; discussion question 2 asks what to do about that.

## 10. Drills

```sh
cargo test -p ch14-drills --test d01_serde
cargo test -p ch14-drills --test d02_layers
cargo test -p ch14-drills --test d03_clap
cargo test -p ch14-drills --test d04_features
cargo test -p ch14-drills --test d04_features --features metric
cargo test -p ch14-drills --test d05_timestep
```

| Drill | Practices |
|-------|-----------|
| d01 serde | `rename_all`, `rename`, `default`, `skip_serializing_if`, `deny_unknown_fields`, an internally tagged enum, `transparent`, and a `with` module that writes a `Duration` as milliseconds, in JSON and TOML |
| d02 layers | config layers of `Option`s, merging with `Option::or`, defaults and required settings, a prefixed environment through a lookup function, and parsing arguments and a `key = value` file by hand |
| d03 clap | a `freight` tool with subcommands, short and long flags, defaults, a `ValueEnum`, a custom `value_parser`, conflicting flags, a counted global `-v`, and help text from doc comments |
| d04 features | `cfg!` against `#[cfg]`, an item that only exists with a feature, `env!` at compile time, and the debug/release `cfg` |
| d05 timestep | a fixed-step accumulator with a cap against the spiral of death, interpolation, and a demonstration that variable steps give different answers while fixed steps give identical ones |

Drill 1's types already derive serde's traits, so they compile and
produce *some* format: the tests fail until the attributes are right.
Drill 3 is similar, with clap's. Three stub tests pass before you start,
because they test code the drill gives you. Run drill 4 both ways: in
RustRover the module for the other configuration is greyed out, not red.

Then the [milestone](milestone/README.md).

## Further reading (optional)

- serde's guide, including every attribute: <https://serde.rs>
- clap's derive tutorial:
  <https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html>
- The Cargo Book on features:
  <https://doc.rust-lang.org/cargo/reference/features.html> and on
  profiles: <https://doc.rust-lang.org/cargo/reference/profiles.html>
- libsql embedded replicas, in Turso's documentation:
  <https://docs.turso.tech>
- *Command Line Applications in Rust*: <https://rust-cli.github.io/book/>
- "Fix Your Timestep!", by Glenn Fiedler, the classic article behind
  drill 5: <https://gafferongames.com/post/fix_your_timestep/>
- Bevy: <https://bevyengine.org/learn/>, and the unofficial Bevy Cheat
  Book (check which version it covers): <https://bevy-cheatbook.github.io/>
