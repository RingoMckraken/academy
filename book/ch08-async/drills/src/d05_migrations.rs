//! # Drill 5: schema migrations
//!
//! `cargo test -p ch08-drills --test d05_migrations`
//!
//! A database outlives the program version that created it. Migrations are
//! an ordered list of SQL scripts. The database records how many it has
//! applied, and on startup the program applies the rest. No external tool
//! needed: the scripts are compiled into the binary.
//!
//! SQLite has a free integer slot in every database file for exactly this:
//! `PRAGMA user_version` reads it, `PRAGMA user_version = 3` writes it, and
//! the write is part of the current transaction like any other change.
//!
//! `PRAGMA` doesn't accept `?` parameters, so the version has to be
//! formatted into the SQL. That's safe *only* because it's an integer you
//! computed, never user input.

use libsql::Connection;

/// An example migration list. The milestone has its own.
pub const MIGRATIONS: &[&str] = &[
    // 1
    "CREATE TABLE systems (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);",
    // 2
    "CREATE TABLE ships (id INTEGER PRIMARY KEY, name TEXT NOT NULL, system_id INTEGER NOT NULL REFERENCES systems(id));
     CREATE INDEX ships_by_system ON ships (system_id);",
    // 3
    "ALTER TABLE ships ADD COLUMN fuel INTEGER NOT NULL DEFAULT 0;",
];

#[derive(Debug, thiserror::Error)]
pub enum MigrateError {
    /// The database has more migrations applied than this program knows:
    /// it was written by a newer version. Refuse to touch it.
    #[error("database schema version {found} is newer than this program supports ({supported})")]
    TooNew { found: u32, supported: u32 },
    /// Migration number `version` (1-based) failed.
    #[error("migration {version} failed")]
    Failed {
        version: u32,
        #[source]
        source: libsql::Error,
    },
    #[error(transparent)]
    Db(#[from] libsql::Error),
}

/// The value of `PRAGMA user_version`: how many migrations are applied.
/// A new database is 0.
pub async fn schema_version(conn: &Connection) -> Result<u32, libsql::Error> {
    todo!()
}

/// Apply every migration in `migrations` that isn't applied yet, in order,
/// and return how many were applied this time (0 if up to date).
///
/// Each migration runs **in its own transaction, together with its version
/// bump**. So a migration either fully happens, version included, or not
/// at all: a failure at migration 3 leaves the database at version 2,
/// with no half-created tables. Running `migrate` twice is harmless.
pub async fn migrate(conn: &Connection, migrations: &[&str]) -> Result<u32, MigrateError> {
    todo!()
}
