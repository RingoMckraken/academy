use libsql::{Connection, Result, Row, params};

pub async fn open_memory() -> Result<Connection> {
    let db = libsql::Builder::new_local(":memory:").build().await?;
    db.connect()
}

pub async fn create_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE ships (
            id   INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            fuel INTEGER NOT NULL CHECK (fuel >= 0)
        );",
    )
    .await?; // returns the batch's rows, which a CREATE doesn't have
    Ok(())
}

pub async fn insert_ship(conn: &Connection, name: &str, fuel: u32) -> Result<i64> {
    conn.execute(
        "INSERT INTO ships (name, fuel) VALUES (?1, ?2)",
        params![name, fuel],
    )
    .await?;
    Ok(conn.last_insert_rowid())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipRow {
    pub id: i64,
    pub name: String,
    pub fuel: u32,
}

// One place that knows the column order. Every query selects
// `id, name, fuel` so they can all share it.
fn ship_row(row: &Row) -> Result<ShipRow> {
    Ok(ShipRow {
        id: row.get(0)?,
        name: row.get(1)?,
        fuel: row.get(2)?,
    })
}

pub async fn ships_low_on_fuel(conn: &Connection, limit: u32) -> Result<Vec<ShipRow>> {
    let mut rows = conn
        .query(
            "SELECT id, name, fuel FROM ships WHERE fuel < ?1 ORDER BY fuel, id",
            [limit],
        )
        .await?;
    let mut ships = Vec::new();
    while let Some(row) = rows.next().await? {
        ships.push(ship_row(&row)?);
    }
    Ok(ships)
}

pub async fn find_by_name(conn: &Connection, name: &str) -> Result<Option<ShipRow>> {
    let mut rows = conn
        .query("SELECT id, name, fuel FROM ships WHERE name = ?1", [name])
        .await?;
    // `transpose`: Option<Result<_>> → Result<Option<_>>, so `?` applies.
    rows.next().await?.as_ref().map(ship_row).transpose()
}

pub async fn rename(conn: &Connection, id: i64, name: &str) -> Result<bool> {
    let changed = conn
        .execute(
            "UPDATE ships SET name = ?1 WHERE id = ?2",
            params![name, id],
        )
        .await?;
    Ok(changed == 1)
}

#[derive(Debug, thiserror::Error)]
pub enum TransferError {
    #[error("no ship with id {0}")]
    UnknownShip(i64),
    #[error(transparent)]
    Db(#[from] libsql::Error),
}

// No explicit rollback anywhere: every `?` and early `return` drops `tx`,
// and a dropped transaction rolls back. Only the last line commits.
pub async fn transfer_fuel(
    conn: &Connection,
    from: i64,
    to: i64,
    amount: u32,
) -> std::result::Result<(), TransferError> {
    let tx = conn.transaction().await?;
    let taken = tx
        .execute(
            "UPDATE ships SET fuel = fuel - ?1 WHERE id = ?2",
            params![amount, from],
        )
        .await?; // the CHECK constraint fails here if fuel would go negative
    if taken == 0 {
        return Err(TransferError::UnknownShip(from));
    }
    let given = tx
        .execute(
            "UPDATE ships SET fuel = fuel + ?1 WHERE id = ?2",
            params![amount, to],
        )
        .await?;
    if given == 0 {
        return Err(TransferError::UnknownShip(to));
    }
    tx.commit().await?;
    Ok(())
}
