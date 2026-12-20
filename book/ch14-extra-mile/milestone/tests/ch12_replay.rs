//! Chapter 12 acceptance tests: dumps, generated galaxies and replay.
//!
//! **Behavioral spec.** Rewrite the `adapter` bodies to call your code.
//!
//! The tests compare worlds through their *dumps*: stable text that's the
//! same for two worlds exactly when they're the same game. The format is
//! yours. The tests only compare dumps with each other, never with
//! fixed text.

mod adapter {
    use drift::app::{Action, App};
    use drift::domain::{ShipId, SystemId, World};
    use drift::journal::{self, Journal};
    use drift::scenario;
    use drift::store::Store;

    /// Stable text for everything that makes a world *this* world.
    pub fn dump(world: &World) -> String {
        world.dump()
    }

    /// The built-in galaxy with the given seed (Chapter 7).
    pub fn starter(seed: u64) -> World {
        scenario::starter_world(seed)
    }

    /// A random, connected galaxy: the same for the same arguments.
    pub fn generate(seed: u64, systems: usize, ships: usize) -> World {
        scenario::generate(seed, systems, ships)
    }

    pub fn system_count(world: &World) -> usize {
        world.systems().count()
    }

    pub fn ship_count(world: &World) -> usize {
        world.ships().count()
    }

    /// Whether some route along lanes joins the two systems.
    pub fn connected(world: &World, a: SystemId, b: SystemId) -> bool {
        world.route(a, b).is_some()
    }

    /// Play a local game: type each command at the prompt, starting with
    /// `ship` selected. Commands may fail; that's part of the game.
    /// Return the final world and the game's journal as text.
    pub fn record(world: World, ship: ShipId, commands: &[&str]) -> (World, String) {
        let mut app = App::new(world, ship);
        for command in commands {
            for c in command.chars() {
                app.update(Action::Input(c));
            }
            app.update(Action::Submit);
        }
        (app.world().clone(), app.journal().to_text())
    }

    /// Replay a journal's text on `world`. The error text is only shown
    /// in failure messages.
    pub fn replay(world: World, journal: &str) -> Result<World, String> {
        let journal = Journal::parse(journal).map_err(|e| e.to_string())?;
        journal::replay(world, &journal).map_err(|e| e.to_string())
    }

    /// Save `world` to a fresh database and load it back.
    pub fn save_and_load(world: &World) -> World {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        runtime.block_on(async {
            let store = Store::in_memory().await.unwrap();
            store.save(world, &[]).await.unwrap();
            store.load().await.unwrap().expect("a saved game")
        })
    }
}

use adapter::*;
use drift::domain::{ShipId, SystemId};
use proptest::prelude::*;

const KESTREL: ShipId = ShipId(1);

mod dumps {
    use super::*;

    #[test]
    fn identical_worlds_have_identical_dumps() {
        // Built twice, separately. Anything stored in a HashMap iterates
        // in a different order in each, so an unsorted dump fails here.
        let (_, journal) = record(starter(3), KESTREL, &["buy 3 water", "wait 6"]);
        let a = replay(starter(3), &journal).unwrap();
        let b = replay(starter(3), &journal).unwrap();
        assert_eq!(dump(&a), dump(&b));
    }

    #[test]
    fn a_dump_sees_every_change() {
        let start = dump(&starter(3));
        for command in ["buy 1 water", "go vega", "wait", "ship 2"] {
            let (world, _) = record(starter(3), KESTREL, &[command, "wait"]);
            assert_ne!(dump(&world), start, "{command} then wait");
        }
        let (world, _) = record(starter(3), KESTREL, &["buy 1 water"]);
        assert_ne!(dump(&world), start, "a trade alone");
    }

    #[test]
    fn different_seeds_make_different_worlds() {
        assert_ne!(dump(&starter(1)), dump(&starter(2)));
    }

    #[test]
    fn saving_and_loading_keeps_the_dump() {
        let (world, _) = record(starter(9), KESTREL, &["buy 4 water", "go vega", "wait 2"]);
        assert_eq!(dump(&save_and_load(&world)), dump(&world));
    }
}

mod generated {
    use super::*;

    #[test]
    fn the_requested_size() {
        let world = generate(1, 30, 12);
        assert_eq!(system_count(&world), 30);
        assert_eq!(ship_count(&world), 12);
        let big = generate(1, 500, 2_000);
        assert_eq!((system_count(&big), ship_count(&big)), (500, 2_000));
    }

    #[test]
    fn the_same_seed_is_the_same_galaxy() {
        assert_eq!(dump(&generate(42, 25, 10)), dump(&generate(42, 25, 10)));
        assert_ne!(dump(&generate(42, 25, 10)), dump(&generate(43, 25, 10)));
    }

    #[test]
    fn every_system_is_reachable() {
        for seed in 0..5 {
            let world = generate(seed, 40, 0);
            for id in 2..=40 {
                assert!(
                    connected(&world, SystemId(1), SystemId(id)),
                    "seed {seed}: system {id} is cut off"
                );
            }
        }
    }

    #[test]
    fn generated_worlds_survive_saving() {
        let world = generate(7, 20, 15);
        assert_eq!(dump(&save_and_load(&world)), dump(&world));
    }
}

mod replay {
    use super::*;

    const GAME: [&str; 10] = [
        "buy 10 water",
        "go vega",
        "wait 6",
        "sell all water",
        "buy 2 electronics",
        "ship 2",
        "buy 5 food",
        "go sol",
        "wait 3",
        "routes",
    ];

    #[test]
    fn replay_reproduces_a_game() {
        let (end, journal) = record(starter(7), KESTREL, &GAME);
        assert_ne!(dump(&end), dump(&starter(7)), "the game changed things");
        let replayed = replay(starter(7), &journal).unwrap();
        assert_eq!(dump(&replayed), dump(&end));
    }

    #[test]
    fn the_journal_is_readable_text() {
        let (_, journal) = record(starter(7), KESTREL, &GAME);
        let lower = journal.to_lowercase();
        for order in ["buy 10 water", "go vega", "sell all water"] {
            assert!(lower.contains(order), "{order:?} not in:\n{journal}");
        }
    }

    #[test]
    fn failed_commands_do_not_disturb_the_replay() {
        let commands = [
            "buy 99999 luxuries",
            "go nowhere",
            "fly",
            "buy 2 water",
            "wait 2",
        ];
        let (end, journal) = record(starter(7), KESTREL, &commands);
        assert_eq!(dump(&replay(starter(7), &journal).unwrap()), dump(&end));
    }

    #[test]
    fn time_passing_is_part_of_the_record() {
        let (end, journal) = record(starter(7), KESTREL, &["wait 5"]);
        let replayed = replay(starter(7), &journal).unwrap();
        assert_eq!(dump(&replayed), dump(&end));
        assert_ne!(dump(&replayed), dump(&starter(7)));
    }

    #[test]
    fn replaying_on_the_wrong_world_is_an_error() {
        let (_, journal) = record(starter(7), KESTREL, &GAME);
        assert!(replay(generate(1, 5, 2), &journal).is_err());
    }

    #[test]
    fn a_damaged_journal_is_an_error() {
        let (_, journal) = record(starter(7), KESTREL, &GAME);
        let cut = &journal[..journal.len() / 2];
        assert!(replay(starter(7), cut).is_err(), "half a journal:\n{cut}");
        assert!(replay(starter(7), "").is_err());
    }

    /// Commands a player might type in the built-in galaxy, good and bad.
    fn command() -> impl Strategy<Value = String> {
        let commodity = prop::sample::select(vec!["food", "water", "ore", "electronics", "fuel"]);
        let system = prop::sample::select(vec!["sol", "kepler", "vega", "barnard", "atlantis"]);
        prop_oneof![
            (1u32..40, commodity.clone()).prop_map(|(n, c)| format!("buy {n} {c}")),
            (1u32..40, commodity.clone()).prop_map(|(n, c)| format!("sell {n} {c}")),
            commodity.prop_map(|c| format!("sell all {c}")),
            system.prop_map(|s| format!("go {s}")),
            (1u32..8).prop_map(|n| format!("wait {n}")),
            prop::sample::select(vec!["ship 1", "ship 2"]).prop_map(String::from),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        /// Any game at all replays exactly.
        #[test]
        fn every_game_replays_exactly(
            seed in 0u64..1_000,
            commands in prop::collection::vec(command(), 0..25),
        ) {
            let commands: Vec<&str> = commands.iter().map(String::as_str).collect();
            let (end, journal) = record(starter(seed), KESTREL, &commands);
            let replayed = replay(starter(seed), &journal).map_err(TestCaseError::fail)?;
            prop_assert_eq!(dump(&replayed), dump(&end));
        }

        /// Whatever happened in the game, saving it loses nothing.
        #[test]
        fn every_game_survives_saving(
            seed in 0u64..1_000,
            commands in prop::collection::vec(command(), 0..15),
        ) {
            let commands: Vec<&str> = commands.iter().map(String::as_str).collect();
            let (end, _) = record(starter(seed), KESTREL, &commands);
            prop_assert_eq!(dump(&save_and_load(&end)), dump(&end));
        }
    }
}
