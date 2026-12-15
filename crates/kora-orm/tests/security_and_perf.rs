//! Security (SQLi Across Dialects, Savepoint Injection Guard, Migration Tampering) & Perf Tests for `kora-orm`.

use kora_orm::{Database, QueryBuilder, SqlDialect, SqlMigration, SqlValue, SqliteUnitOfWork};
use std::time::Instant;

#[tokio::test]
async fn security_blocks_sqli_savepoint_injection_and_migration_drift() {
    let sqli = "'; DROP TABLE users; --";
    for dialect in [SqlDialect::Postgres, SqlDialect::MySql, SqlDialect::Sqlite] {
        let (sql, binds) = QueryBuilder::table("users")
            .where_eq("email", SqlValue::String(sqli.into()))
            .to_sql(dialect);
        assert!(!sql.contains("DROP TABLE"));
        assert_eq!(binds.len(), 1);
    }

    let db = Database::connect_sqlite_memory().await.unwrap();
    let pool = db.sqlite().unwrap();

    // Savepoint identifier injection must be rejected
    let mut uow = SqliteUnitOfWork::begin(pool).await.unwrap();
    assert!(uow.savepoint("sp1; DROP TABLE x; --").await.is_err());
    uow.rollback().await.unwrap();

    // Migration checksum tamper must be caught
    let m1 = SqlMigration::new(
        1,
        "init",
        "CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT)",
    );
    assert_eq!(db.run_sqlite_migrations(&[m1]).await.unwrap(), 1);
    let tampered = SqlMigration::new(1, "init", "CREATE TABLE items (id INTEGER PRIMARY KEY)");
    assert!(db.run_sqlite_migrations(&[tampered]).await.is_err());
}

#[tokio::test]
async fn perf_executes_bulk_sqlite_unit_of_work_inserts_fast() {
    let db = Database::connect_sqlite_memory().await.unwrap();
    let pool = db.sqlite().unwrap();
    sqlx::query("CREATE TABLE events (id INTEGER PRIMARY KEY, label TEXT NOT NULL)")
        .execute(pool)
        .await
        .unwrap();

    let t0 = Instant::now();
    let mut uow = SqliteUnitOfWork::begin(pool).await.unwrap();
    for i in 0..1_000 {
        uow.execute_sql(&format!(
            "INSERT INTO events (id, label) VALUES ({i}, 'ev_{i}')"
        ))
        .await
        .unwrap();
    }
    uow.commit().await.unwrap();

    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM events")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(count, 1_000);
    assert!(
        t0.elapsed().as_millis() < 2000,
        "SQLite UnitOfWork bulk insert regression: {:?}",
        t0.elapsed()
    );
}
