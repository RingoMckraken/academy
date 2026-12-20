// Copy of book/ch08-async/drills/tests/d04_sql.rs, run against the solution crate.
use ch08_drills_solution::d04_sql::*;
use libsql::Connection;

async fn db() -> Connection {
    let conn = open_memory().await.unwrap();
    create_schema(&conn).await.unwrap();
    conn
}

async fn fuel_of(conn: &Connection, name: &str) -> u32 {
    find_by_name(conn, name).await.unwrap().unwrap().fuel
}

#[tokio::test]
async fn insert_and_query() {
    let conn = db().await;
    let kestrel = insert_ship(&conn, "Kestrel", 3).await.unwrap();
    let wren = insert_ship(&conn, "Wren", 40).await.unwrap();
    let osprey = insert_ship(&conn, "Osprey", 3).await.unwrap();
    assert_ne!(kestrel, wren);

    let low = ships_low_on_fuel(&conn, 10).await.unwrap();
    let expected = [
        ShipRow {
            id: kestrel,
            name: "Kestrel".into(),
            fuel: 3,
        },
        ShipRow {
            id: osprey,
            name: "Osprey".into(),
            fuel: 3,
        },
    ];
    assert_eq!(low, expected, "ordered by fuel, then id");
    assert!(ships_low_on_fuel(&conn, 0).await.unwrap().is_empty());
}

#[tokio::test]
async fn find_and_rename() {
    let conn = db().await;
    let id = insert_ship(&conn, "Kestrel", 5).await.unwrap();
    assert_eq!(find_by_name(&conn, "Nobody").await.unwrap(), None);
    assert!(rename(&conn, id, "Kestrel II").await.unwrap());
    assert!(!rename(&conn, id + 100, "Ghost").await.unwrap());
    assert_eq!(fuel_of(&conn, "Kestrel II").await, 5);
}

#[tokio::test]
async fn parameters_stop_sql_injection() {
    let conn = db().await;
    insert_ship(&conn, "Kestrel", 5).await.unwrap();
    // With format!, this would match every row.
    assert_eq!(find_by_name(&conn, "x' OR '1'='1").await.unwrap(), None);
    // And this would drop the table.
    let evil = "Robert'); DROP TABLE ships; --";
    insert_ship(&conn, evil, 1).await.unwrap();
    assert_eq!(fuel_of(&conn, evil).await, 1, "stored as plain text");
}

#[tokio::test]
async fn the_check_constraint_guards_the_data() {
    let conn = db().await;
    let id = insert_ship(&conn, "Kestrel", 5).await.unwrap();
    let result = conn
        .execute("UPDATE ships SET fuel = -1 WHERE id = ?1", [id])
        .await;
    assert!(result.is_err(), "negative fuel is rejected by the database");
}

#[tokio::test]
async fn transfers_are_all_or_nothing() {
    let conn = db().await;
    let kestrel = insert_ship(&conn, "Kestrel", 10).await.unwrap();
    let wren = insert_ship(&conn, "Wren", 0).await.unwrap();

    transfer_fuel(&conn, kestrel, wren, 4).await.unwrap();
    assert_eq!(
        (
            fuel_of(&conn, "Kestrel").await,
            fuel_of(&conn, "Wren").await
        ),
        (6, 4)
    );

    // Not enough fuel: the CHECK fails, nothing changes.
    assert!(matches!(
        transfer_fuel(&conn, kestrel, wren, 7).await,
        Err(TransferError::Db(_))
    ));
    // Unknown receiver: step 1 succeeded, then must be undone.
    assert!(matches!(
        transfer_fuel(&conn, kestrel, 999, 2).await,
        Err(TransferError::UnknownShip(999))
    ));
    assert!(matches!(
        transfer_fuel(&conn, 999, kestrel, 2).await,
        Err(TransferError::UnknownShip(999))
    ));
    assert_eq!(
        (
            fuel_of(&conn, "Kestrel").await,
            fuel_of(&conn, "Wren").await
        ),
        (6, 4),
        "failed transfers changed nothing"
    );
}
