// Copy of book/ch08-async/drills/tests/d05_migrations.rs, run against the solution crate.
use ch08_drills_solution::d04_sql::open_memory;
use ch08_drills_solution::d05_migrations::*;
use libsql::Connection;

async fn tables(conn: &Connection) -> Vec<String> {
    let mut rows = conn
        .query(
            "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name",
            (),
        )
        .await
        .unwrap();
    let mut names = Vec::new();
    while let Some(row) = rows.next().await.unwrap() {
        names.push(row.get(0).unwrap());
    }
    names
}

#[tokio::test]
async fn a_new_database_is_version_zero() {
    let conn = open_memory().await.unwrap();
    assert_eq!(schema_version(&conn).await.unwrap(), 0);
}

#[tokio::test]
async fn migrates_to_the_latest() {
    let conn = open_memory().await.unwrap();
    assert_eq!(migrate(&conn, MIGRATIONS).await.unwrap(), 3);
    assert_eq!(schema_version(&conn).await.unwrap(), 3);
    assert_eq!(tables(&conn).await, ["ships", "systems"]);
    // The ALTER from migration 3 really ran.
    conn.execute("INSERT INTO systems (id, name) VALUES (1, 'Sol')", ())
        .await
        .unwrap();
    conn.execute(
        "INSERT INTO ships (name, system_id, fuel) VALUES ('Wren', 1, 9)",
        (),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn migrating_twice_does_nothing_the_second_time() {
    let conn = open_memory().await.unwrap();
    migrate(&conn, MIGRATIONS).await.unwrap();
    assert_eq!(migrate(&conn, MIGRATIONS).await.unwrap(), 0);
    assert_eq!(schema_version(&conn).await.unwrap(), 3);
}

#[tokio::test]
async fn an_upgrade_applies_only_the_new_ones() {
    let conn = open_memory().await.unwrap();
    assert_eq!(
        migrate(&conn, &MIGRATIONS[..1]).await.unwrap(),
        1,
        "an old program"
    );
    assert_eq!(
        migrate(&conn, MIGRATIONS).await.unwrap(),
        2,
        "the new program"
    );
    assert_eq!(schema_version(&conn).await.unwrap(), 3);
}

#[tokio::test]
async fn a_failing_migration_changes_nothing() {
    let conn = open_memory().await.unwrap();
    let broken = [
        MIGRATIONS[0],
        // The first statement is fine; the second is a syntax error.
        "CREATE TABLE half_done (x INTEGER); CREATE TABLE oops (",
        MIGRATIONS[2],
    ];
    let err = migrate(&conn, &broken).await.unwrap_err();
    assert!(
        matches!(err, MigrateError::Failed { version: 2, .. }),
        "{err:?}"
    );
    assert_eq!(
        schema_version(&conn).await.unwrap(),
        1,
        "migration 1 stayed"
    );
    assert_eq!(
        tables(&conn).await,
        ["systems"],
        "half_done was rolled back with the rest of migration 2"
    );
}

#[tokio::test]
async fn refuses_a_database_from_the_future() {
    let conn = open_memory().await.unwrap();
    migrate(&conn, MIGRATIONS).await.unwrap();
    let err = migrate(&conn, &MIGRATIONS[..2]).await.unwrap_err();
    assert!(
        matches!(
            err,
            MigrateError::TooNew {
                found: 3,
                supported: 2
            }
        ),
        "{err:?}"
    );
}
