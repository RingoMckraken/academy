use libsql::Connection;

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
    #[error("database schema version {found} is newer than this program supports ({supported})")]
    TooNew { found: u32, supported: u32 },
    #[error("migration {version} failed")]
    Failed {
        version: u32,
        #[source]
        source: libsql::Error,
    },
    #[error(transparent)]
    Db(#[from] libsql::Error),
}

pub async fn schema_version(conn: &Connection) -> Result<u32, libsql::Error> {
    let mut rows = conn.query("PRAGMA user_version", ()).await?;
    // The PRAGMA always returns exactly one row.
    let row = rows
        .next()
        .await?
        .expect("PRAGMA user_version returns a row");
    row.get(0)
}

pub async fn migrate(conn: &Connection, migrations: &[&str]) -> Result<u32, MigrateError> {
    let current = schema_version(conn).await?;
    let supported = migrations.len() as u32;
    if current > supported {
        return Err(MigrateError::TooNew {
            found: current,
            supported,
        });
    }
    // `skip(current)`: the first `current` are already applied.
    for (index, sql) in migrations.iter().enumerate().skip(current as usize) {
        let version = index as u32 + 1;
        let failed = |source| MigrateError::Failed { version, source };
        let tx = conn.transaction().await?;
        tx.execute_batch(sql).await.map_err(failed)?;
        // Integer formatting, never user input: see the module docs.
        tx.execute_batch(&format!("PRAGMA user_version = {version}"))
            .await
            .map_err(failed)?;
        tx.commit().await.map_err(failed)?;
    }
    Ok(supported - current)
}
