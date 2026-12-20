//! Chapter 12 acceptance tests: properties of the whole game.
//!
//! **Behavioral spec.** Rewrite the `adapter` bodies to call your code.
//! Most tests here also use APIs fixed in Chapters 1–4 (`Command`,
//! `parse_command`, `CargoHold`, `World::buy`/`sell`) directly.
//!
//! A property test states something that must hold for *every* input,
//! then checks it against hundreds of generated ones. When one fails,
//! proptest **shrinks** the input to a minimal failing case and saves its
//! seed under `proptest-regressions/`, so the failure is replayed first
//! on every later run. Commit that directory.

mod adapter {
    use drift::command::Command;
    use drift::domain::{SystemId, World};
    use drift::{galaxy, scenario};

    /// The command as typed, in your canonical form.
    pub fn command_text(command: &Command) -> String {
        command.to_string()
    }

    /// The source of the galaxy Drift ships with (Chapter 7).
    pub fn default_galaxy() -> &'static str {
        galaxy::DEFAULT_GALAXY
    }

    /// Parse and build a galaxy from source. The error text is unused.
    pub fn load_galaxy(src: &str) -> Result<World, String> {
        galaxy::load(src).map_err(|e| e.to_string())
    }

    pub fn starter(seed: u64) -> World {
        scenario::starter_world(seed)
    }

    pub fn generate(seed: u64, systems: usize, ships: usize) -> World {
        scenario::generate(seed, systems, ships)
    }

    /// The shortest route: every stop from `from` to `to` inclusive, and
    /// its length (Chapter 9's rules).
    pub fn route(world: &World, from: SystemId, to: SystemId) -> Option<(Vec<SystemId>, u32)> {
        world.route(from, to).map(|r| (r.systems, r.distance))
    }

    pub fn has_lane(world: &World, a: SystemId, b: SystemId) -> bool {
        world.has_lane(a, b)
    }
}

use adapter::*;
use drift::command::{Command, Quantity, parse_command};
use drift::domain::{CargoHold, Commodity, Credits, ShipId, SystemId};
use drift::sim::Speed;
use proptest::prelude::*;

const KESTREL: ShipId = ShipId(1);
const SOL: SystemId = SystemId(1);

fn commodity() -> impl Strategy<Value = Commodity> {
    prop::sample::select(Commodity::ALL.to_vec())
}

fn quantity() -> impl Strategy<Value = Quantity> {
    prop_oneof![
        (1u32..=u32::MAX).prop_map(Quantity::Exactly),
        Just(Quantity::All),
    ]
}

/// A system name as a player would type it: words of letters and digits,
/// one space apart.
fn place_name() -> impl Strategy<Value = String> {
    prop::collection::vec("[A-Za-z][A-Za-z0-9]{0,8}", 1..4).prop_map(|words| words.join(" "))
}

/// Every command the parser can produce.
fn command() -> impl Strategy<Value = Command> {
    prop_oneof![
        (quantity(), commodity()).prop_map(|(quantity, commodity)| Command::Buy {
            quantity,
            commodity
        }),
        (quantity(), commodity()).prop_map(|(quantity, commodity)| Command::Sell {
            quantity,
            commodity
        }),
        place_name().prop_map(|destination| Command::Go { destination }),
        (1u32..=u32::MAX).prop_map(|ticks| Command::Wait { ticks }),
        any::<u32>().prop_map(|id| Command::SelectShip(ShipId(id))),
        Just(Command::Routes),
        prop::sample::select(vec![Speed::Paused, Speed::Normal, Speed::Fast])
            .prop_map(Command::Speed),
        Just(Command::Help),
        Just(Command::Quit),
    ]
}

mod commands {
    use super::*;

    proptest! {
        #[test]
        fn every_command_survives_its_own_text(command in command()) {
            let text = command_text(&command);
            prop_assert_eq!(parse_command(&text), Ok(command), "text: {:?}", text);
        }

        /// Whatever the player typed, if it parsed, its canonical text
        /// parses to the same command.
        #[test]
        fn accepted_input_has_a_canonical_form(
            text in "(buy|sell|go|wait|ship|speed|pause|resume|routes|help|quit) ?[a-zA-Z0-9 ]{0,16}"
        ) {
            if let Ok(command) = parse_command(&text) {
                let canonical = command_text(&command);
                prop_assert_eq!(parse_command(&canonical), Ok(command));
            }
        }

        #[test]
        fn the_parser_never_panics(text in any::<String>()) {
            let _ = parse_command(&text);
        }
    }
}

mod galaxy_files {
    use super::*;

    /// The default galaxy with one random edit: a deletion, an insertion
    /// or a repeated line. Most edits make it invalid in some new way.
    fn near_miss() -> impl Strategy<Value = String> {
        let src = default_galaxy();
        let len = src.len();
        let lines = src.lines().count();
        prop_oneof![
            (0..len, 1..12usize).prop_map(move |(at, n)| {
                let mut s = src.to_string();
                let start = floor_char(&s, at);
                let end = floor_char(&s, (start + n).min(s.len()));
                s.replace_range(start..end, "");
                s
            }),
            (0..len, any::<char>()).prop_map(move |(at, c)| {
                let mut s = src.to_string();
                s.insert(floor_char(&s, at), c);
                s
            }),
            (0..lines).prop_map(move |n| {
                let mut out: Vec<&str> = src.lines().collect();
                out.insert(n, src.lines().nth(n).unwrap_or(""));
                out.join("\n")
            }),
        ]
    }

    fn floor_char(s: &str, mut at: usize) -> usize {
        while !s.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    proptest! {
        #[test]
        fn garbage_never_panics(src in any::<String>()) {
            let _ = load_galaxy(&src);
        }

        #[test]
        fn near_misses_never_panic(src in near_miss()) {
            let _ = load_galaxy(&src);
        }
    }

    #[test]
    fn the_default_galaxy_loads() {
        load_galaxy(default_galaxy()).unwrap();
    }
}

mod cargo {
    use super::*;

    #[derive(Debug, Clone)]
    enum Op {
        Load(Commodity, u32),
        Unload(Commodity, u32),
    }

    fn op() -> impl Strategy<Value = Op> {
        prop_oneof![
            (commodity(), 0u32..60).prop_map(|(c, n)| Op::Load(c, n)),
            (commodity(), 0u32..60).prop_map(|(c, n)| Op::Unload(c, n)),
        ]
    }

    proptest! {
        #[test]
        fn a_hold_never_overflows_and_failures_change_nothing(
            capacity in 0u32..200,
            ops in prop::collection::vec(op(), 0..60),
        ) {
            let mut hold = CargoHold::new(capacity);
            for op in ops {
                let before = hold.clone();
                let ok = match op {
                    Op::Load(c, n) => hold.load(c, n).is_ok(),
                    Op::Unload(c, n) => hold.unload(c, n).is_ok(),
                };
                if !ok {
                    prop_assert_eq!(&hold, &before, "a failed {:?} changed the hold", op);
                }
                prop_assert!(hold.used() <= hold.capacity());
                // `used` is tonnes, not units (Chapter 1's masses).
                let tonnes: u32 = Commodity::ALL
                    .iter()
                    .map(|&c| hold.quantity_of(c) * c.mass_per_unit())
                    .sum();
                prop_assert_eq!(tonnes, hold.used());
                prop_assert_eq!(hold.free(), hold.capacity() - hold.used());
            }
        }

        #[test]
        fn loading_then_unloading_is_a_no_op(
            capacity in 0u32..200,
            c in commodity(),
            n in 0u32..200,
        ) {
            let mut hold = CargoHold::new(capacity);
            let before = hold.clone();
            if hold.load(c, n).is_ok() {
                hold.unload(c, n).unwrap();
            }
            prop_assert_eq!(hold.used(), before.used());
            prop_assert_eq!(hold.quantity_of(c), 0);
        }
    }
}

mod trading {
    use super::*;

    #[derive(Debug, Clone)]
    enum Trade {
        Buy(Commodity, u32),
        Sell(Commodity, u32),
    }

    fn trade() -> impl Strategy<Value = Trade> {
        prop_oneof![
            (commodity(), 1u32..80).prop_map(|(c, n)| Trade::Buy(c, n)),
            (commodity(), 1u32..80).prop_map(|(c, n)| Trade::Sell(c, n)),
        ]
    }

    fn goods(world: &drift::domain::World, c: Commodity) -> u32 {
        let stock = world.system(SOL).unwrap().market.stock_of(c);
        let held = world.ship(KESTREL).unwrap().cargo.quantity_of(c);
        stock + held
    }

    proptest! {
        /// Goods only move between the market and the hold, and money only
        /// moves by exactly what each trade reports.
        #[test]
        fn trades_conserve_goods_and_account_for_money(
            seed in 0u64..1_000,
            trades in prop::collection::vec(trade(), 0..40),
        ) {
            let mut world = starter(seed);
            let totals: Vec<u32> = Commodity::ALL.iter().map(|&c| goods(&world, c)).collect();
            for t in trades {
                let credits = world.player().credits();
                match t {
                    Trade::Buy(c, n) => {
                        if let Ok(cost) = world.buy(KESTREL, c, n) {
                            prop_assert_eq!(credits.checked_sub(cost), Some(world.player().credits()));
                        } else {
                            prop_assert_eq!(world.player().credits(), credits);
                        }
                    }
                    Trade::Sell(c, n) => {
                        if let Ok(revenue) = world.sell(KESTREL, c, n) {
                            prop_assert_eq!(credits.checked_add(revenue), Some(world.player().credits()));
                        } else {
                            prop_assert_eq!(world.player().credits(), credits);
                        }
                    }
                }
                let now: Vec<u32> = Commodity::ALL.iter().map(|&c| goods(&world, c)).collect();
                prop_assert_eq!(&now, &totals, "after {:?}", t);
            }
        }

        /// Buying and selling straight back never makes money.
        #[test]
        fn there_is_no_free_money(seed in 0u64..1_000, c in commodity(), n in 1u32..40) {
            let mut world = starter(seed);
            let before = world.player().credits();
            if world.buy(KESTREL, c, n).is_ok() {
                world.sell(KESTREL, c, n).unwrap();
            }
            prop_assert!(world.player().credits() <= before);
        }

        /// However long the economy runs, prices stay positive and the
        /// sell price never exceeds the buy price.
        #[test]
        fn prices_stay_sane(seed in 0u64..1_000, ticks in 0u32..400) {
            let mut world = starter(seed);
            for _ in 0..ticks {
                world.advance();
            }
            for system in world.systems() {
                for c in Commodity::ALL {
                    if let Some(q) = world.quote(system.id, c) {
                        prop_assert!(q.sell >= Credits::new(1), "{} {c}: {q:?}", system.name);
                        prop_assert!(q.sell <= q.buy, "{} {c}: {q:?}", system.name);
                    }
                }
            }
        }
    }
}

mod routes {
    use super::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        #[test]
        fn routes_are_consistent(
            seed in 0u64..10_000,
            size in 2usize..30,
            picks in (0usize..1000, 0usize..1000, 0usize..1000),
        ) {
            let world = generate(seed, size, 0);
            let id = |pick: usize| SystemId((pick % size) as u32 + 1);
            let (a, b, c) = (id(picks.0), id(picks.1), id(picks.2));

            let (stops, ab) = route(&world, a, b).expect("generated galaxies are connected");
            prop_assert_eq!(stops.first(), Some(&a));
            prop_assert_eq!(stops.last(), Some(&b));
            for pair in stops.windows(2) {
                prop_assert!(has_lane(&world, pair[0], pair[1]), "no lane {:?}", pair);
            }
            let (_, ba) = route(&world, b, a).unwrap();
            prop_assert_eq!(ab, ba, "the way back is as long");
            let (_, bc) = route(&world, b, c).unwrap();
            let (_, ac) = route(&world, a, c).unwrap();
            prop_assert!(ac <= ab + bc, "a detour through b can't be shorter");
        }
    }
}
