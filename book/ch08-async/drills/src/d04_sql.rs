//! # Drill 4: libsql basics
//!
//! `cargo test -p ch08-drills --test d04_sql`
//!
//! Every test opens a fresh **in-memory** database, so tests are fast,
//! isolated and leave no files behind. The API, in one screen:
//!
//! ```ignore
//! let db = libsql::Builder::new_local(":memory:").build().await?;   // or a file path
//! let conn = db.connect()?;
//! conn.execute_batch("CREATE TABLE ...; CREATE INDEX ...;").await?;   // several statements, no params
//! let changed: u64 = conn.execute("UPDATE t SET a = ?1 WHERE id = ?2", libsql::params![a, id]).await?;
//! let mut rows = conn.query("SELECT a, b FROM t WHERE c > ?1", [5]).await?;
//! while let Some(row) = rows.next().await? {
//!     let a: String = row.get(0)?;      // column index, type chosen by annotation
//! }
//! let tx = conn.transaction().await?;   // derefs to Connection: same methods
//! tx.commit().await?;                   // or rollback(); dropping it rolls back
//! ```

use libsql::{Connection, Result};

/// Given: a fresh, empty, private database.
pub async fn open_memory() -> Result<Connection> {
    let db = libsql::Builder::new_local(":memory:").build().await?;
    db.connect()
}

/// Create a `ships` table: `id INTEGER PRIMARY KEY`, `name TEXT NOT NULL`,
/// and `fuel INTEGER NOT NULL` with a `CHECK (fuel >= 0)`.
///
/// The CHECK is the database's own guard. Even buggy Rust code can't store
/// negative fuel.
pub async fn create_schema(conn: &Connection) -> Result<()> {
    todo!()
}

/// Insert a ship and return its new id (`conn.last_insert_rowid()`).
///
/// **Always use parameters** (`?1`, `?2`) for values. Never `format!` them
/// into the SQL: that's how SQL injection happens (the tests try it).
pub async fn insert_ship(conn: &Connection, name: &str, fuel: u32) -> Result<i64> {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipRow {
    pub id: i64,
    pub name: String,
    pub fuel: u32,
}

/// Every ship with less than `limit` fuel, ordered by fuel, then id.
pub async fn ships_low_on_fuel(conn: &Connection, limit: u32) -> Result<Vec<ShipRow>> {
    todo!()
}

/// The ship called exactly `name`, if any.
pub async fn find_by_name(conn: &Connection, name: &str) -> Result<Option<ShipRow>> {
    todo!()
}

/// Rename a ship. `true` if a row changed, `false` for an unknown id.
pub async fn rename(conn: &Connection, id: i64, name: &str) -> Result<bool> {
    todo!()
}

#[derive(Debug, thiserror::Error)]
pub enum TransferError {
    #[error("no ship with id {0}")]
    UnknownShip(i64),
    #[error(transparent)]
    Db(#[from] libsql::Error),
}

/// Move `amount` fuel from one ship to another, **all or nothing**, in one
/// transaction:
///
/// 1. Subtract from `from`. If that would go negative, the CHECK
///    constraint fails, the statement returns an error, and so do you.
/// 2. Add to `to`. If no row changed, `to` doesn't exist: return
///    `UnknownShip(to)`, and make sure step 1 is undone.
///
/// Check `from` exists too (no row changed in step 1). Commit only when
/// both steps succeeded. On any early return the transaction is dropped,
/// which rolls it back. Compare that with Chapter 2's hand-written
/// all-or-nothing `transfer`.
pub async fn transfer_fuel(
    conn: &Connection,
    from: i64,
    to: i64,
    amount: u32,
) -> std::result::Result<(), TransferError> {
    todo!()
}
