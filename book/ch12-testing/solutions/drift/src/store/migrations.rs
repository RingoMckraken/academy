//! The schema, as an append-only list of migrations. **Never edit one
//! that has shipped**: databases in the wild have already run it. Add a
//! new one instead.

use libsql::Connection;

use super::StoreError;

pub const MIGRATIONS: &[&str] = &[
    // 1: the world snapshot.
    "CREATE TABLE game (
        id          INTEGER PRIMARY KEY CHECK (id = 1),  -- one saved game per file
        tick        INTEGER NOT NULL CHECK (tick >= 0),
        player_name TEXT    NOT NULL,
        credits     INTEGER NOT NULL CHECK (credits >= 0),
        pricing     TEXT    NOT NULL
    );
    CREATE TABLE systems (
        id      INTEGER PRIMARY KEY,
        name    TEXT    NOT NULL,
        x       INTEGER NOT NULL,
        y       INTEGER NOT NULL,
        economy TEXT    NOT NULL
    );
    CREATE TABLE market_stock (
        system_id INTEGER NOT NULL REFERENCES systems (id),
        commodity TEXT    NOT NULL,
        quantity  INTEGER NOT NULL CHECK (quantity > 0),
        PRIMARY KEY (system_id, commodity)
    );
    CREATE TABLE lanes (
        a INTEGER NOT NULL REFERENCES systems (id),
        b INTEGER NOT NULL REFERENCES systems (id),
        PRIMARY KEY (a, b),
        CHECK (a < b)
    );
    CREATE TABLE ships (
        id              INTEGER PRIMARY KEY,
        name            TEXT    NOT NULL,
        class           TEXT    NOT NULL,
        -- Exactly one of: docked_at, or (from_system, to_system, ticks_remaining).
        docked_at       INTEGER REFERENCES systems (id),
        from_system     INTEGER REFERENCES systems (id),
        to_system       INTEGER REFERENCES systems (id),
        ticks_remaining INTEGER,
        CHECK ((docked_at IS NULL) <> (to_system IS NULL))
    );
    CREATE TABLE cargo (
        ship_id   INTEGER NOT NULL REFERENCES ships (id),
        commodity TEXT    NOT NULL,
        quantity  INTEGER NOT NULL CHECK (quantity > 0),
        PRIMARY KEY (ship_id, commodity)
    );",
    // 2: the trade ledger. Append-only: saves never delete from it.
    "CREATE TABLE trades (
        id         INTEGER PRIMARY KEY,
        tick       INTEGER NOT NULL,
        ship_id    INTEGER NOT NULL,
        system_id  INTEGER NOT NULL,
        commodity  TEXT    NOT NULL,
        side       TEXT    NOT NULL CHECK (side IN ('buy', 'sell')),
        quantity   INTEGER NOT NULL CHECK (quantity > 0),
        unit_price INTEGER NOT NULL CHECK (unit_price > 0)
    );",
    // 3: price history, added after the first release (pretend).
    "CREATE TABLE price_history (
        system_id INTEGER NOT NULL REFERENCES systems (id),
        commodity TEXT    NOT NULL,
        seq       INTEGER NOT NULL,  -- 0 = oldest
        price     INTEGER NOT NULL,
        PRIMARY KEY (system_id, commodity, seq)
    );",
    // 4 (Chapter 9): the rest of each ship's multi-hop route.
    "CREATE TABLE ship_routes (
        ship_id   INTEGER NOT NULL REFERENCES ships (id),
        seq       INTEGER NOT NULL,  -- 0 = the next stop after the current hop
        system_id INTEGER NOT NULL REFERENCES systems (id),
        PRIMARY KEY (ship_id, seq)
    );",
];

pub async fn schema_version(conn: &Connection) -> Result<u32, StoreError> {
    let mut rows = conn.query("PRAGMA user_version", ()).await?;
    let row = rows
        .next()
        .await?
        .expect("PRAGMA user_version returns a row");
    Ok(row.get(0)?)
}

/// Bring the schema up to date. Each migration and its version bump share
/// a transaction (drill 5).
pub async fn migrate(conn: &Connection) -> Result<(), StoreError> {
    let current = schema_version(conn).await?;
    let supported = MIGRATIONS.len() as u32;
    if current > supported {
        return Err(StoreError::TooNew {
            found: current,
            supported,
        });
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let version = index as u32 + 1;
        let failed = |source| StoreError::Migration { version, source };
        let tx = conn.transaction().await?;
        tx.execute_batch(sql).await.map_err(failed)?;
        tx.execute_batch(&format!("PRAGMA user_version = {version}"))
            .await
            .map_err(failed)?;
        tx.commit().await.map_err(failed)?;
        tracing::info!(version, "applied migration");
    }
    Ok(())
}
