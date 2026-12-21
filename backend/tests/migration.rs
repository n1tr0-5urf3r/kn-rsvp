use std::str::FromStr;

use rsvp::db;
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

async fn memory_pool() -> SqlitePool {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")
        .unwrap()
        .foreign_keys(true);
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap()
}

#[tokio::test]
async fn fresh_database_has_schema_without_deployment_inventory() {
    let pool = memory_pool().await;
    db::MIGRATOR.run(&pool).await.unwrap();

    for (table, query) in [
        ("servers", "SELECT count(*) FROM servers"),
        ("tofinos", "SELECT count(*) FROM tofinos"),
        (
            "management_switches",
            "SELECT count(*) FROM management_switches",
        ),
        ("vlans", "SELECT count(*) FROM vlans"),
    ] {
        let count: (i64,) = sqlx::query_as(query).fetch_one(&pool).await.unwrap();
        assert_eq!(count.0, 0, "{table} must not contain deployment data");
    }
}

#[tokio::test]
async fn legacy_migration_records_are_accepted() {
    let pool = memory_pool().await;
    db::MIGRATOR.run(&pool).await.unwrap();

    sqlx::query(
        "INSERT INTO _sqlx_migrations (
             version, description, success, checksum, execution_time
         ) VALUES (?, 'private legacy migration', 1, x'00', 0)",
    )
    .bind(202607250001_i64)
    .execute(&pool)
    .await
    .unwrap();

    db::MIGRATOR.run(&pool).await.unwrap();
}

#[tokio::test]
async fn switch_chip_migration_keeps_tofinos_and_their_references() {
    let pool = memory_pool().await;
    // Schema as it stood before the chip migration. Those migrations are all
    // idempotent, so the full run below may replay them unrecorded.
    for migration in db::MIGRATOR
        .iter()
        .filter(|migration| migration.version < 202612210001)
    {
        sqlx::raw_sql(migration.sql.clone())
            .execute(&pool)
            .await
            .unwrap();
    }

    for statement in [
        "INSERT INTO users (id, oidc_sub, username, display_name, created_at, updated_at)
         VALUES ('u1', 'sub', 'alice', 'Alice', 0, 0)",
        "INSERT INTO tofinos (id, name, version, created_at, updated_at)
         VALUES ('t1', 'donnie', 2, 0, 0)",
        "INSERT INTO tofino_ports (id, tofino_id, fp_port, dev_port, created_at, updated_at)
         VALUES ('p1', 't1', '1/0', 132, 0, 0)",
        "INSERT INTO bookings (id, tofino_id, user_id, start_ts, end_ts, ics_uid,
                               created_at, updated_at)
         VALUES ('b1', 't1', 'u1', 0, 3600, 'uid-1', 0, 0)",
    ] {
        sqlx::query(statement).execute(&pool).await.unwrap();
    }

    db::MIGRATOR.run(&pool).await.unwrap();

    let (chip, version): (String, Option<i64>) =
        sqlx::query_as("SELECT chip, version FROM tofinos WHERE id = 't1'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((chip.as_str(), version), ("tofino", Some(2)));
    let (ports, bookings): (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM tofino_ports), (SELECT count(*) FROM bookings)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((ports, bookings), (1, 1), "the rebuild must not cascade");

    let (foreign_keys,): (i64,) = sqlx::query_as("PRAGMA foreign_keys")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(foreign_keys, 1, "foreign keys are switched back on");

    // The new CHECKs hold: an X2 has no Tofino generation, a Tofino needs one.
    for invalid in [
        "INSERT INTO tofinos (id, name, chip, version, created_at, updated_at)
         VALUES ('x', 'bad-x2', 'x2', 1, 0, 0)",
        "INSERT INTO tofinos (id, name, chip, created_at, updated_at)
         VALUES ('y', 'bad-tofino', 'tofino', 0, 0)",
    ] {
        assert!(sqlx::query(invalid).execute(&pool).await.is_err());
    }

    // Children still reference the rebuilt table, so cascades keep working.
    sqlx::query("DELETE FROM tofinos WHERE id = 't1'")
        .execute(&pool)
        .await
        .unwrap();
    let (ports, bookings): (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM tofino_ports), (SELECT count(*) FROM bookings)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((ports, bookings), (0, 0));
}
