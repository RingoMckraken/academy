//! Saving and loading games, with libsql.
//!
//! One database file holds one game: a **snapshot** of the world (replaced
//! on every save) and the **trade ledger** (only ever appended to). A save
//! writes both in a single transaction, so the ledger can never record a
//! trade that the snapshot doesn't reflect, or the other way round.
//!
//! There's no repository trait. `Store` is a concrete type, and tests use
//! `Store::in_memory()`: a real database with no file, so tests exercise
//! the real SQL instead of a mock that might disagree with it. A trait
//! earns its keep when there's a second implementation to swap in.

mod migrations;

use std::path::Path;

use libsql::{Connection, Database, Row, Transaction, params};

use crate::domain::{
    Commodity, Coord, Credits, Economy, FixedPricing, Location, Player, ScarcityPricing, Ship,
    ShipClass, ShipId, Side, StarSystem, SystemId, TradeRecord, World,
};

pub use migrations::MIGRATIONS;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("database error")]
    Db(#[from] libsql::Error),
    #[error("could not apply database migration {version}")]
    Migration {
        version: u32,
        #[source]
        source: libsql::Error,
    },
    #[error(
        "the save file is from a newer version of Drift (schema {found}, this version supports {supported})"
    )]
    TooNew { found: u32, supported: u32 },
    /// The data doesn't make sense: an unknown commodity name, cargo that
    /// doesn't fit, and so on. Someone edited the file, or there's a bug.
    #[error("the save file is corrupt: {0}")]
    Corrupt(String),
}

type Result<T, E = StoreError> = std::result::Result<T, E>;

pub struct Store {
    conn: Connection,
    // The connection keeps the database open on its own. The handle is
    // kept for `sync`, which is a method on the database, not on a
    // connection. Without the `sync` feature nothing reads it, hence the
    // `allow`.
    #[cfg_attr(not(feature = "sync"), allow(dead_code))]
    db: Database,
}

impl Store {
    /// Open (or create) a database file and bring its schema up to date.
    pub async fn open(path: impl AsRef<Path>) -> Result<Store> {
        let db = libsql::Builder::new_local(path.as_ref()).build().await?;
        Store::from_database(db).await
    }

    /// A private database that lives in memory and vanishes when dropped.
    pub async fn in_memory() -> Result<Store> {
        let db = libsql::Builder::new_local(":memory:").build().await?;
        Store::from_database(db).await
    }

    async fn from_database(db: Database) -> Result<Store> {
        let conn = db.connect()?;
        // SQLite doesn't enforce REFERENCES unless asked, per connection.
        conn.execute_batch("PRAGMA foreign_keys = ON").await?;
        migrations::migrate(&conn).await?;
        Ok(Store { conn, db })
    }

    /// Whether the database holds a saved game.
    pub async fn has_game(&self) -> Result<bool> {
        Ok(self.load().await?.is_some())
    }

    pub async fn schema_version(&self) -> Result<u32> {
        migrations::schema_version(&self.conn).await
    }
}

/// Remote sync, compiled only with `--features sync`.
///
/// An **embedded replica** is a local SQLite file that libsql keeps in
/// step with a remote primary database (Turso, or a self-hosted `sqld`).
/// Reads are served from the local file, as fast as ever. Writes are
/// forwarded to the primary, and `read_your_writes` makes them visible
/// locally straight away. `sync` pulls everyone else's changes.
///
/// Everything else in `Store` works unchanged on a replica: it's still a
/// `Database` and a `Connection`.
#[cfg(feature = "sync")]
impl Store {
    /// Open (or create) `path` as a replica of the database at `url`, pull
    /// the latest state, and bring the schema up to date.
    pub async fn open_replica(path: impl AsRef<Path>, url: String, token: String) -> Result<Store> {
        let db = libsql::Builder::new_remote_replica(path.as_ref(), url, token)
            .read_your_writes(true)
            .build()
            .await?;
        db.sync().await?;
        Store::from_database(db).await
    }

    /// Pull changes from the remote. Returns how many frames (pages of
    /// changes) arrived.
    pub async fn sync(&self) -> Result<usize> {
        Ok(self.db.sync().await?.frames_synced())
    }
}

impl Store {
    /// Replace the saved snapshot with `world`, and append `trades` to the
    /// ledger, all in one transaction.
    pub async fn save(&self, world: &World, trades: &[TradeRecord]) -> Result<()> {
        let tx = self.conn.transaction().await?;
        // Children first, because of the foreign keys.
        tx.execute_batch(
            "DELETE FROM ship_routes; DELETE FROM cargo; DELETE FROM ships; DELETE FROM lanes;
             DELETE FROM price_history; DELETE FROM market_stock;
             DELETE FROM systems; DELETE FROM game;",
        )
        .await?;
        tx.execute(
            "INSERT INTO game (id, tick, player_name, credits, pricing) VALUES (1, ?1, ?2, ?3, ?4)",
            params![
                world.current_tick(),
                world.player().name(),
                world.player().credits().amount(),
                world.pricing().name()
            ],
        )
        .await?;
        for system in world.systems() {
            save_system(&tx, world, system).await?;
        }
        for (a, b) in world.lanes() {
            tx.execute(
                "INSERT INTO lanes (a, b) VALUES (?1, ?2)",
                params![a.0, b.0],
            )
            .await?;
        }
        for ship in world.ships() {
            save_ship(&tx, ship).await?;
        }
        for trade in trades {
            tx.execute(
                "INSERT INTO trades (tick, ship_id, system_id, commodity, side, quantity, unit_price)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    trade.tick,
                    trade.ship.0,
                    trade.system.0,
                    trade.commodity.name(),
                    trade.side.name(),
                    trade.quantity,
                    trade.unit_price.amount()
                ],
            )
            .await?;
        }
        // Every `?` above drops `tx`, which rolls everything back.
        tx.commit().await?;
        Ok(())
    }

    /// The saved game, or `None` if nothing has been saved yet.
    pub async fn load(&self) -> Result<Option<World>> {
        let Some((tick, player, pricing)) = self
            .query_one(
                "SELECT tick, player_name, credits, pricing FROM game",
                |row| {
                    let player = Player::new(row.get::<String>(1)?, Credits::new(row.get(2)?));
                    Ok((row.get::<u64>(0)?, player, row.get::<String>(3)?))
                },
            )
            .await?
        else {
            return Ok(None);
        };

        let mut world = World::new();
        world.set_tick(tick);
        *world.player_mut() = player;
        match pricing.as_str() {
            "scarcity" => world.set_pricing(ScarcityPricing::default()),
            "fixed" => world.set_pricing(FixedPricing),
            other => return Err(corrupt(format!("unknown pricing model {other:?}"))),
        }

        let systems = self
            .query_all(
                "SELECT id, name, x, y, economy FROM systems ORDER BY id",
                |row| {
                    Ok((
                        row.get::<u32>(0)?,
                        row.get::<String>(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get::<String>(4)?,
                    ))
                },
            )
            .await?;
        for (id, name, x, y, economy) in systems {
            let economy = Economy::from_name(&economy)
                .ok_or_else(|| corrupt(format!("unknown economy {economy:?}")))?;
            world.add_system(StarSystem::new(
                SystemId(id),
                name,
                Coord::new(x, y),
                economy,
            ));
        }

        let stock = self
            .query_all(
                "SELECT system_id, commodity, quantity FROM market_stock",
                |row| {
                    Ok((
                        row.get::<u32>(0)?,
                        row.get::<String>(1)?,
                        row.get::<u32>(2)?,
                    ))
                },
            )
            .await?;
        for (system, commodity, quantity) in stock {
            let commodity = commodity_named(&commodity)?;
            world
                .system_mut(SystemId(system))
                .ok_or_else(|| corrupt(format!("stock for unknown system {system}")))?
                .market
                .add_stock(commodity, quantity);
        }

        let lanes = self
            .query_all("SELECT a, b FROM lanes", |row| {
                Ok((row.get::<u32>(0)?, row.get::<u32>(1)?))
            })
            .await?;
        for (a, b) in lanes {
            if !world.add_lane(SystemId(a), SystemId(b)) {
                return Err(corrupt(format!("invalid lane {a}–{b}")));
            }
        }

        let ships = self
            .query_all(
                "SELECT id, name, class, docked_at, from_system, to_system, ticks_remaining FROM ships ORDER BY id",
                |row| {
                    let location = match row.get::<Option<u32>>(3)? {
                        Some(at) => Location::Docked(SystemId(at)),
                        None => Location::InTransit {
                            from: SystemId(row.get(4)?),
                            to: SystemId(row.get(5)?),
                            ticks_remaining: row.get(6)?,
                        },
                    };
                    Ok((row.get::<u32>(0)?, row.get::<String>(1)?, row.get::<String>(2)?, location))
                },
            )
            .await?;
        for (id, name, class, location) in ships {
            let class = ShipClass::from_name(&class)
                .ok_or_else(|| corrupt(format!("unknown ship class {class:?}")))?;
            let home = match location {
                Location::Docked(at) => at,
                Location::InTransit { from, .. } => from,
            };
            let mut ship = Ship::new(ShipId(id), name, class, home);
            ship.location = location;
            world.add_ship(ship);
        }

        let cargo = self
            .query_all("SELECT ship_id, commodity, quantity FROM cargo", |row| {
                Ok((
                    row.get::<u32>(0)?,
                    row.get::<String>(1)?,
                    row.get::<u32>(2)?,
                ))
            })
            .await?;
        for (ship, commodity, quantity) in cargo {
            let commodity = commodity_named(&commodity)?;
            world
                .ship_mut(ShipId(ship))
                .ok_or_else(|| corrupt(format!("cargo for unknown ship {ship}")))?
                .cargo
                .load(commodity, quantity)
                .map_err(|e| corrupt(format!("ship {ship}'s cargo: {e}")))?;
        }

        let routes = self
            .query_all(
                "SELECT ship_id, system_id FROM ship_routes ORDER BY ship_id, seq",
                |row| Ok((row.get::<u32>(0)?, row.get::<u32>(1)?)),
            )
            .await?;
        for (ship, stop) in routes {
            world
                .ship_mut(ShipId(ship))
                .ok_or_else(|| corrupt(format!("route for unknown ship {ship}")))?
                .route
                .push_back(SystemId(stop));
        }

        let history = self
            .query_all(
                "SELECT system_id, commodity, price FROM price_history ORDER BY system_id, commodity, seq",
                |row| Ok((row.get::<u32>(0)?, row.get::<String>(1)?, row.get::<u64>(2)?)),
            )
            .await?;
        for (system, commodity, price) in history {
            world.record_price(
                SystemId(system),
                commodity_named(&commodity)?,
                Credits::new(price),
            );
        }

        Ok(Some(world))
    }

    /// The whole ledger, oldest first.
    pub async fn trades(&self) -> Result<Vec<TradeRecord>> {
        let rows = self
            .query_all(
                "SELECT tick, ship_id, system_id, commodity, side, quantity, unit_price FROM trades ORDER BY id",
                |row| {
                    Ok((
                        row.get::<u64>(0)?,
                        row.get::<u32>(1)?,
                        row.get::<u32>(2)?,
                        row.get::<String>(3)?,
                        row.get::<String>(4)?,
                        row.get::<u32>(5)?,
                        row.get::<u64>(6)?,
                    ))
                },
            )
            .await?;
        rows.into_iter()
            .map(
                |(tick, ship, system, commodity, side, quantity, unit_price)| {
                    Ok(TradeRecord {
                        tick,
                        ship: ShipId(ship),
                        system: SystemId(system),
                        commodity: commodity_named(&commodity)?,
                        side: Side::from_name(&side)
                            .ok_or_else(|| corrupt(format!("unknown trade side {side:?}")))?,
                        quantity,
                        unit_price: Credits::new(unit_price),
                    })
                },
            )
            .collect()
    }

    /// Run a query and map every row. `map` takes a `&Row` and must not
    /// await, so mapping is plain code and `?` on `row.get` just works.
    async fn query_all<T>(
        &self,
        sql: &str,
        map: impl Fn(&Row) -> std::result::Result<T, libsql::Error>,
    ) -> Result<Vec<T>> {
        let mut rows = self.conn.query(sql, ()).await?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await? {
            out.push(map(&row)?);
        }
        Ok(out)
    }

    async fn query_one<T>(
        &self,
        sql: &str,
        map: impl Fn(&Row) -> std::result::Result<T, libsql::Error>,
    ) -> Result<Option<T>> {
        let mut rows = self.conn.query(sql, ()).await?;
        match rows.next().await? {
            Some(row) => Ok(Some(map(&row)?)),
            None => Ok(None),
        }
    }
}

async fn save_system(tx: &Transaction, world: &World, system: &StarSystem) -> Result<()> {
    tx.execute(
        "INSERT INTO systems (id, name, x, y, economy) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            system.id.0,
            system.name.as_str(),
            system.position.x,
            system.position.y,
            system.economy.name()
        ],
    )
    .await?;
    for commodity in Commodity::ALL {
        let quantity = system.market.stock_of(commodity);
        if quantity > 0 {
            tx.execute(
                "INSERT INTO market_stock (system_id, commodity, quantity) VALUES (?1, ?2, ?3)",
                params![system.id.0, commodity.name(), quantity],
            )
            .await?;
        }
        if let Some(history) = world.price_history(system.id, commodity) {
            for (seq, price) in history.iter().enumerate() {
                tx.execute(
                    "INSERT INTO price_history (system_id, commodity, seq, price) VALUES (?1, ?2, ?3, ?4)",
                    params![system.id.0, commodity.name(), seq as u32, price.amount()],
                )
                .await?;
            }
        }
    }
    Ok(())
}

async fn save_ship(tx: &Transaction, ship: &Ship) -> Result<()> {
    // `Option`s become NULLs.
    let (docked, from, to, remaining) = match ship.location {
        Location::Docked(at) => (Some(at.0), None, None, None),
        Location::InTransit {
            from,
            to,
            ticks_remaining,
        } => (None, Some(from.0), Some(to.0), Some(ticks_remaining)),
    };
    tx.execute(
        "INSERT INTO ships (id, name, class, docked_at, from_system, to_system, ticks_remaining)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            ship.id.0,
            ship.name.as_str(),
            ship.class.name(),
            docked,
            from,
            to,
            remaining
        ],
    )
    .await?;
    for (seq, stop) in ship.route.iter().enumerate() {
        tx.execute(
            "INSERT INTO ship_routes (ship_id, seq, system_id) VALUES (?1, ?2, ?3)",
            params![ship.id.0, seq as u32, stop.0],
        )
        .await?;
    }
    for stack in ship.cargo.stacks() {
        tx.execute(
            "INSERT INTO cargo (ship_id, commodity, quantity) VALUES (?1, ?2, ?3)",
            params![ship.id.0, stack.commodity.name(), stack.quantity],
        )
        .await?;
    }
    Ok(())
}

fn corrupt(message: String) -> StoreError {
    StoreError::Corrupt(message)
}

fn commodity_named(name: &str) -> Result<Commodity> {
    Commodity::from_name(name).ok_or_else(|| corrupt(format!("unknown commodity {name:?}")))
}
