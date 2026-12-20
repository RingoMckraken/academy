//! Chapter 8 acceptance tests: saving, loading and the trade ledger.
//!
//! **Behavioral spec: you design the API.** As in Chapter 7, the tests
//! reach your code only through `adapter`. Rewrite its bodies to call your
//! store. Keep the signatures, and leave the tests alone.

mod adapter {
    use std::path::Path;

    use drift::app::App;
    use drift::domain::{Commodity, Credits, ShipId, SystemId, World};

    /// Your store type: whatever owns the database connection.
    pub type Store = drift::store::Store;

    /// A trade, flattened for the tests.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Trade {
        pub tick: u64,
        pub ship: ShipId,
        pub system: SystemId,
        pub commodity: Commodity,
        /// `true` for a purchase, `false` for a sale.
        pub bought: bool,
        pub quantity: u32,
        pub unit_price: Credits,
    }

    // Conversions between the test's `Trade` and yours.
    fn to_yours(t: &Trade) -> drift::domain::TradeRecord {
        drift::domain::TradeRecord {
            tick: t.tick,
            ship: t.ship,
            system: t.system,
            commodity: t.commodity,
            side: if t.bought {
                drift::domain::Side::Buy
            } else {
                drift::domain::Side::Sell
            },
            quantity: t.quantity,
            unit_price: t.unit_price,
        }
    }

    fn from_yours(t: &drift::domain::TradeRecord) -> Trade {
        Trade {
            tick: t.tick,
            ship: t.ship,
            system: t.system,
            commodity: t.commodity,
            bought: t.side == drift::domain::Side::Buy,
            quantity: t.quantity,
            unit_price: t.unit_price,
        }
    }

    /// A fresh database with the schema applied, in memory.
    pub async fn open_in_memory() -> Store {
        Store::in_memory().await.expect("in-memory store opens")
    }

    /// Open (creating if needed) a database file, schema applied.
    pub async fn open_file(path: &Path) -> Store {
        Store::open(path).await.expect("file store opens")
    }

    /// How many migrations the database has applied.
    pub async fn schema_version(store: &Store) -> u32 {
        store.schema_version().await.expect("version is readable")
    }

    /// Save the world and append `trades` to the ledger, **atomically**:
    /// on `Err`, neither the snapshot nor the ledger may have changed. The
    /// error text is only used in failure messages.
    pub async fn save(store: &Store, world: &World, trades: &[Trade]) -> Result<(), String> {
        let trades: Vec<_> = trades.iter().map(to_yours).collect();
        store.save(world, &trades).await.map_err(|e| e.to_string())
    }

    /// The saved world, or `None` if nothing was ever saved.
    pub async fn load(store: &Store) -> Option<World> {
        store.load().await.expect("load doesn't fail")
    }

    /// The whole ledger, oldest first.
    pub async fn trades(store: &Store) -> Vec<Trade> {
        store
            .trades()
            .await
            .expect("ledger is readable")
            .iter()
            .map(from_yours)
            .collect()
    }

    /// The trades `app` has made since the last call (and forget them).
    pub fn take_app_trades(app: &mut App) -> Vec<Trade> {
        app.take_trades().iter().map(from_yours).collect()
    }
}

use adapter::{
    Trade, load, open_file, open_in_memory, save, schema_version, take_app_trades, trades,
};
use drift::app::{Action, App};
use drift::domain::{Commodity, Credits, Location, ShipId, SystemId, World};

/// The built-in galaxy, played for a while so every kind of state is
/// non-trivial: ticks passed (price history), cargo bought, money spent,
/// a ship in flight.
fn played_world() -> World {
    let mut world = drift::scenario::starter_world(3);
    for _ in 0..5 {
        world.advance();
    }
    let kestrel = ShipId(1);
    world
        .buy(kestrel, Commodity::Water, 10)
        .expect("Sol sells water");
    let target = world
        .ships()
        .find(|s| s.id == ShipId(2))
        .and_then(|s| s.docked_at())
        .expect("ship 2 is docked");
    world
        .send_ship(kestrel, target)
        .expect("the Kestrel can depart");
    world.advance();
    world
}

/// Everything observable about a world, as plain data, so two worlds can
/// be compared with one `assert_eq!` and a readable diff.
fn snapshot(world: &World) -> String {
    let mut out = format!(
        "tick {} | player {} {} | pricing {}\n",
        world.current_tick(),
        world.player().name(),
        world.player().credits(),
        world.pricing().name()
    );
    for s in world.systems() {
        out += &format!(
            "system {} {:?} {} {:?}:",
            s.id.0, s.name, s.position, s.economy
        );
        for c in Commodity::ALL {
            out += &format!(" {}", s.market.stock_of(c));
        }
        out += "\n";
        for c in Commodity::ALL {
            if let Some(history) = world.price_history(s.id, c) {
                let prices: Vec<u64> = history.iter().map(|p| p.amount()).collect();
                out += &format!("  history {c}: {prices:?}\n");
            }
        }
    }
    let mut lanes: Vec<_> = world.lanes().collect();
    lanes.sort();
    out += &format!("lanes {lanes:?}\n");
    for ship in world.ships() {
        out += &format!(
            "ship {} {:?} {:?} {:?}:",
            ship.id.0, ship.name, ship.class, ship.location
        );
        for c in Commodity::ALL {
            out += &format!(" {}", ship.cargo.quantity_of(c));
        }
        out += "\n";
    }
    out
}

fn trade(tick: u64, quantity: u32) -> Trade {
    Trade {
        tick,
        ship: ShipId(1),
        system: SystemId(1),
        commodity: Commodity::Water,
        bought: true,
        quantity,
        unit_price: Credits::new(12),
    }
}

/// A unique temporary file for this test, removed when dropped.
struct TempDb(std::path::PathBuf);

impl TempDb {
    fn new(name: &str) -> TempDb {
        let path = std::env::temp_dir().join(format!("drift-{name}-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        TempDb(path)
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

mod schema {
    use super::*;

    #[tokio::test]
    async fn a_new_store_is_migrated() {
        let store = open_in_memory().await;
        assert!(schema_version(&store).await > 0);
    }

    #[tokio::test]
    async fn reopening_a_file_keeps_its_version_and_data() {
        let file = TempDb::new("reopen");
        let world = played_world();
        let version = {
            let store = open_file(&file.0).await;
            save(&store, &world, &[]).await.unwrap();
            schema_version(&store).await
        }; // store dropped: the connection is closed
        let store = open_file(&file.0).await;
        assert_eq!(
            schema_version(&store).await,
            version,
            "no migration ran twice"
        );
        let loaded = load(&store).await.expect("the save survived");
        assert_eq!(snapshot(&loaded), snapshot(&world));
    }
}

mod save_and_load {
    use super::*;

    #[tokio::test]
    async fn nothing_saved_loads_as_none() {
        let store = open_in_memory().await;
        assert!(load(&store).await.is_none());
    }

    #[tokio::test]
    async fn a_round_trip_preserves_everything() {
        let store = open_in_memory().await;
        let world = played_world();
        // Make sure the test world really exercises the tricky parts.
        assert!(
            world
                .ships()
                .any(|s| matches!(s.location, Location::InTransit { .. }))
        );
        assert!(world.ships().any(|s| !s.cargo.is_empty()));
        assert!(world.price_history(SystemId(1), Commodity::Food).is_some());

        save(&store, &world, &[]).await.unwrap();
        let loaded = load(&store).await.unwrap();
        assert_eq!(snapshot(&loaded), snapshot(&world));
    }

    #[tokio::test]
    async fn the_loaded_world_keeps_working() {
        let store = open_in_memory().await;
        let mut world = played_world();
        save(&store, &world, &[]).await.unwrap();
        let mut loaded = load(&store).await.unwrap();
        for _ in 0..10 {
            world.advance();
            loaded.advance();
        }
        assert_eq!(
            snapshot(&loaded),
            snapshot(&world),
            "same state in, same state out: ships arrive, history rolls on"
        );
    }

    #[tokio::test]
    async fn saving_again_replaces_the_snapshot() {
        let store = open_in_memory().await;
        let mut world = played_world();
        save(&store, &world, &[]).await.unwrap();
        world.advance();
        save(&store, &world, &[]).await.unwrap();
        assert_eq!(snapshot(&load(&store).await.unwrap()), snapshot(&world));
    }

    #[tokio::test]
    async fn an_empty_world_round_trips() {
        let store = open_in_memory().await;
        let world = World::new();
        save(&store, &world, &[]).await.unwrap();
        assert_eq!(snapshot(&load(&store).await.unwrap()), snapshot(&world));
    }
}

mod ledger {
    use super::*;

    #[tokio::test]
    async fn trades_are_appended_in_order() {
        let store = open_in_memory().await;
        let world = played_world();
        assert!(trades(&store).await.is_empty());

        let first = [trade(1, 5), trade(1, 7)];
        save(&store, &world, &first).await.unwrap();
        let mut sold = trade(2, 3);
        sold.bought = false;
        sold.commodity = Commodity::Ore;
        sold.system = SystemId(2);
        save(&store, &world, &[sold]).await.unwrap();
        save(&store, &world, &[]).await.unwrap();

        assert_eq!(trades(&store).await, [first[0], first[1], sold]);
    }

    #[tokio::test]
    async fn a_failed_save_changes_nothing() {
        let store = open_in_memory().await;
        let mut world = played_world();
        save(&store, &world, &[trade(1, 5)]).await.unwrap();
        let before = snapshot(&load(&store).await.unwrap());

        world.advance();
        // A trade of 0 units is invalid. The whole save must be refused:
        // not the snapshot without the trades, not some of the trades.
        let result = save(&store, &world, &[trade(9, 4), trade(9, 0)]).await;
        assert!(result.is_err(), "a 0-unit trade must be rejected");

        assert_eq!(snapshot(&load(&store).await.unwrap()), before);
        assert_eq!(trades(&store).await, [trade(1, 5)]);
    }
}

mod app_trades {
    use super::*;

    fn submit(app: &mut App, line: &str) {
        for c in line.chars() {
            app.update(Action::Input(c));
        }
        app.update(Action::Submit);
    }

    #[test]
    fn buying_and_selling_are_recorded() {
        let world = drift::scenario::starter_world(3);
        let kestrel = world.ship(ShipId(1)).unwrap();
        let sol = kestrel.docked_at().unwrap();
        let price = world.quote(sol, Commodity::Water).unwrap();
        let tick = world.current_tick();
        let mut app = App::new(world, ShipId(1));

        submit(&mut app, "buy 5 water");
        submit(&mut app, "sell 2 water");
        let recorded = take_app_trades(&mut app);
        assert_eq!(recorded.len(), 2, "{recorded:?}");
        assert_eq!(
            recorded[0],
            Trade {
                tick,
                ship: ShipId(1),
                system: sol,
                commodity: Commodity::Water,
                bought: true,
                quantity: 5,
                unit_price: price.buy,
            }
        );
        assert!(!recorded[1].bought);
        assert_eq!(recorded[1].quantity, 2);

        assert!(take_app_trades(&mut app).is_empty(), "taken means taken");
    }

    #[test]
    fn failed_trades_and_other_commands_record_nothing() {
        let mut app = App::new(drift::scenario::starter_world(3), ShipId(1));
        submit(&mut app, "buy 99999 water");
        submit(&mut app, "sell 5 luxuries");
        submit(&mut app, "wait 2");
        submit(&mut app, "routes");
        assert!(take_app_trades(&mut app).is_empty());
    }
}

mod async_bounds {
    use super::*;

    /// Saving from a spawned task requires the store and its futures to be
    /// `Send` (and the task to own what it uses). Chapter 10 runs the
    /// simulation in the background, so this will matter.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn the_store_works_from_a_spawned_task() {
        let world = played_world();
        let handle = tokio::spawn(async move {
            let store = open_in_memory().await;
            save(&store, &world, &[trade(1, 1)]).await.unwrap();
            trades(&store).await.len()
        });
        assert_eq!(handle.await.unwrap(), 1);
    }
}
