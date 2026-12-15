//! Unified Multi-Engine Database Suite & ORM for Kora.
//! Supports Relational SQL (MySQL, PostgreSQL, SQLite), NoSQL DocumentStore, and Redis KeyValue Cache.
//! Zero SQL injection via 100% prepared query builder, schema migrations, transactions & caching.

pub mod dialect;
pub mod kv;
pub mod migration;
pub mod nosql;
pub mod query;
pub mod repository;
pub mod transaction;

pub use dialect::SqlDialect;
pub use kv::KeyValueStore;
pub use migration::{ColumnDef, ColumnType, TableBlueprint};
pub use nosql::{Collection, Document, DocumentStore};
pub use query::{FilterClause, FilterOp, JoinClause, JoinType, LogicalOp, QueryBuilder, SqlValue};
pub use repository::{DatabaseError, Repository, SqliteUnitOfWork};
pub use transaction::{IsolationLevel, TransactionContext};

use sha2::{Digest, Sha256};
use sqlx::mysql::MySqlPoolOptions;
use sqlx::postgres::PgPoolOptions;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{MySql, MySqlPool, PgPool, Pool, Postgres, Sqlite, SqlitePool};

/// Cursor-based pagination envelope for constant-time deep paging.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CursorPage<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

/// Persistent SQL Migration Specification verified via SHA-256 checksums.
#[derive(Debug, Clone)]
pub struct SqlMigration {
    pub version: i64,
    pub name: String,
    pub up_sql: String,
}

impl SqlMigration {
    pub fn new(version: i64, name: impl Into<String>, up_sql: impl Into<String>) -> Self {
        Self {
            version,
            name: name.into(),
            up_sql: up_sql.into(),
        }
    }

    pub fn checksum_sha256(&self) -> String {
        let mut h = Sha256::new();
        h.update(self.up_sql.as_bytes());
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }
}

/// Unified Multi-Engine Database Connection Pool Wrapper (PostgreSQL, MySQL, SQLite, NoSQL, Redis-KV).
#[derive(Clone)]
pub struct Database {
    sqlite_pool: Option<Pool<Sqlite>>,
    postgres_pool: Option<Pool<Postgres>>,
    mysql_pool: Option<Pool<MySql>>,
    dialect: SqlDialect,
    document_store: DocumentStore,
    cache_store: KeyValueStore,
}

impl Database {
    pub async fn connect_sqlite_memory() -> Result<Self, String> {
        let pool = SqlitePool::connect("sqlite::memory:")
            .await
            .map_err(|e| format!("sqlite connection failed: {e}"))?;
        Ok(Self {
            sqlite_pool: Some(pool),
            postgres_pool: None,
            mysql_pool: None,
            dialect: SqlDialect::Sqlite,
            document_store: DocumentStore::new(),
            cache_store: KeyValueStore::new(),
        })
    }

    /// Connects to a real file-backed SQLite database with WAL journal mode and foreign keys enabled.
    pub async fn connect_sqlite_file(url: &str, max_connections: u32) -> Result<Self, String> {
        let pool = SqlitePoolOptions::new()
            .max_connections(max_connections.max(1))
            .connect(url)
            .await
            .map_err(|e| format!("sqlite file connection failed: {e}"))?;
        sqlx::query("PRAGMA journal_mode = WAL;")
            .execute(&pool)
            .await
            .map_err(|e| format!("failed enabling WAL mode: {e}"))?;
        sqlx::query("PRAGMA foreign_keys = ON;")
            .execute(&pool)
            .await
            .map_err(|e| format!("failed enabling foreign keys: {e}"))?;
        Ok(Self {
            sqlite_pool: Some(pool),
            postgres_pool: None,
            mysql_pool: None,
            dialect: SqlDialect::Sqlite,
            document_store: DocumentStore::new(),
            cache_store: KeyValueStore::new(),
        })
    }

    /// Connects to a real PostgreSQL cluster using SQLx + Rustls connection pooling.
    pub async fn connect_postgres(url: &str, max_connections: u32) -> Result<Self, String> {
        let pool: PgPool = PgPoolOptions::new()
            .max_connections(max_connections.max(1))
            .connect(url)
            .await
            .map_err(|e| format!("postgres connection failed: {e}"))?;
        Ok(Self {
            sqlite_pool: None,
            postgres_pool: Some(pool),
            mysql_pool: None,
            dialect: SqlDialect::Postgres,
            document_store: DocumentStore::new(),
            cache_store: KeyValueStore::new(),
        })
    }

    /// Connects to a real MySQL 8.x / MariaDB cluster using SQLx connection pooling.
    pub async fn connect_mysql(url: &str, max_connections: u32) -> Result<Self, String> {
        let pool: MySqlPool = MySqlPoolOptions::new()
            .max_connections(max_connections.max(1))
            .connect(url)
            .await
            .map_err(|e| format!("mysql connection failed: {e}"))?;
        Ok(Self {
            sqlite_pool: None,
            postgres_pool: None,
            mysql_pool: Some(pool),
            dialect: SqlDialect::MySql,
            document_store: DocumentStore::new(),
            cache_store: KeyValueStore::new(),
        })
    }

    pub fn new_with_dialect(dialect: SqlDialect) -> Self {
        Self {
            sqlite_pool: None,
            postgres_pool: None,
            mysql_pool: None,
            dialect,
            document_store: DocumentStore::new(),
            cache_store: KeyValueStore::new(),
        }
    }

    pub fn dialect(&self) -> SqlDialect {
        self.dialect
    }

    pub fn sqlite(&self) -> Option<&Pool<Sqlite>> {
        self.sqlite_pool.as_ref()
    }

    pub fn postgres(&self) -> Option<&Pool<Postgres>> {
        self.postgres_pool.as_ref()
    }

    pub fn mysql(&self) -> Option<&Pool<MySql>> {
        self.mysql_pool.as_ref()
    }

    /// Runs ordered, idempotent, SHA-256 checksum-verified migrations against SQLite using `_kora_migrations`.
    pub async fn run_sqlite_migrations(
        &self,
        migrations: &[SqlMigration],
    ) -> Result<usize, String> {
        let pool = self
            .sqlite_pool
            .as_ref()
            .ok_or_else(|| "sqlite pool is not connected".to_string())?;
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS _kora_migrations (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                checksum TEXT NOT NULL,
                applied_at INTEGER NOT NULL
            )",
        )
        .execute(pool)
        .await
        .map_err(|e| format!("failed creating _kora_migrations: {e}"))?;

        let mut applied = 0usize;
        for m in migrations {
            let expected_sum = m.checksum_sha256();
            let existing: Option<(String,)> =
                sqlx::query_as("SELECT checksum FROM _kora_migrations WHERE version = ?1")
                    .bind(m.version)
                    .fetch_optional(pool)
                    .await
                    .map_err(|e| format!("failed checking migration {}: {e}", m.version))?;

            if let Some((stored_sum,)) = existing {
                if stored_sum != expected_sum {
                    return Err(format!(
                        "migration checksum drift on version {} ({}): stored={} vs current={}",
                        m.version, m.name, stored_sum, expected_sum
                    ));
                }
                continue;
            }

            let mut tx = pool
                .begin()
                .await
                .map_err(|e| format!("migration transaction start failed: {e}"))?;
            sqlx::query(&m.up_sql)
                .execute(&mut *tx)
                .await
                .map_err(|e| format!("migration {} failed: {e}", m.name))?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as i64;
            sqlx::query(
                "INSERT INTO _kora_migrations (version, name, checksum, applied_at) VALUES (?1, ?2, ?3, ?4)",
            )
            .bind(m.version)
            .bind(&m.name)
            .bind(&expected_sum)
            .bind(now)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("failed recording migration {}: {e}", m.version))?;
            tx.commit()
                .await
                .map_err(|e| format!("migration commit failed: {e}"))?;
            applied += 1;
        }
        Ok(applied)
    }

    /// Access NoSQL Document Collections (MongoDB-style).
    pub fn collection(&self, name: impl Into<String>) -> Collection {
        self.document_store.collection(name)
    }

    /// Access Redis-compatible Key-Value Store & Cache.
    pub fn cache(&self) -> KeyValueStore {
        self.cache_store.clone()
    }

    /// Spawn a query builder targeting the configured dialect.
    pub fn query_builder(&self, table: impl Into<String>) -> QueryBuilder {
        QueryBuilder::table(table)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn runs_in_memory_sqlite_query_builder() {
        let db = Database::connect_sqlite_memory()
            .await
            .expect("connect sqlite");
        let pool = db.sqlite().unwrap();

        sqlx::query(
            "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT, email TEXT, active BOOLEAN)",
        )
        .execute(pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO users (id, name, email, active) VALUES (1, 'Ahmet', 'ahmet@kora.dev', 1)",
        )
        .execute(pool)
        .await
        .unwrap();

        let (sql, binds) = QueryBuilder::table("users")
            .select(&["id", "name", "email"])
            .where_eq("active", SqlValue::Bool(true))
            .limit(1)
            .to_sql(SqlDialect::Sqlite);

        assert_eq!(
            sql,
            "SELECT \"id\", \"name\", \"email\" FROM \"users\" WHERE \"active\" = ?1 LIMIT 1"
        );
        assert_eq!(binds.len(), 1);
    }

    #[test]
    fn verifies_mysql_and_postgres_dialects_and_joins() {
        let (mysql_sql, mysql_binds) = QueryBuilder::table("orders")
            .select(&["orders.id", "customers.name", "orders.total"])
            .join("customers", "orders.customer_id", "customers.id")
            .where_gt("orders.total", SqlValue::Int(100))
            .order_by_desc("orders.id")
            .limit(10)
            .offset(20)
            .to_sql(SqlDialect::MySql);

        assert_eq!(
            mysql_sql,
            "SELECT `orders.id`, `customers.name`, `orders.total` FROM `orders` INNER JOIN `customers` ON orders.customer_id = customers.id WHERE `orders.total` > ? ORDER BY `orders.id` DESC LIMIT 20, 10"
        );
        assert_eq!(mysql_binds.len(), 1);

        let (pg_sql, pg_binds) = QueryBuilder::table("orders")
            .select(&["id", "total"])
            .where_in(
                "status",
                vec![
                    SqlValue::String("paid".into()),
                    SqlValue::String("shipped".into()),
                ],
            )
            .limit(5)
            .offset(10)
            .to_sql(SqlDialect::Postgres);

        assert_eq!(
            pg_sql,
            "SELECT \"id\", \"total\" FROM \"orders\" WHERE \"status\" IN ($1, $2) LIMIT 5 OFFSET 10"
        );
        assert_eq!(pg_binds.len(), 2);
    }

    #[test]
    fn verifies_nosql_document_store_operations() {
        let db = Database::new_with_dialect(SqlDialect::MySql);
        let col = db.collection("audit_logs");
        col.create_index("event_type", false);

        let mut doc1 = Document::new();
        doc1.insert("event_type", "user_login");
        doc1.insert("user_id", 42);
        doc1.insert(
            "metadata",
            json!({ "ip": "127.0.0.1", "device": "MacBook" }),
        );

        let id = col.insert_one(doc1).expect("insert doc");
        assert!(!id.is_empty());

        let found = col
            .find_one("event_type", &json!("user_login"))
            .expect("found doc");
        assert_eq!(found.get("user_id"), Some(&json!(42)));
        assert_eq!(found.get("metadata.ip"), Some(&json!("127.0.0.1")));

        let updated = col
            .update_one("_id", &json!(id), &[("status", json!("archived"))])
            .unwrap();
        assert!(updated);

        let count = col.count_documents();
        assert_eq!(count, 1);
    }

    #[test]
    fn verifies_redis_key_value_cache_store() {
        let db = Database::new_with_dialect(SqlDialect::Postgres);
        let cache = db.cache();

        cache.set("session_token_123", "user_id_99");
        assert_eq!(
            cache.get("session_token_123"),
            Some("user_id_99".to_string())
        );

        let counter = cache.incr("api_rate_hits");
        assert_eq!(counter, 1);
        let counter2 = cache.incr("api_rate_hits");
        assert_eq!(counter2, 2);

        cache.hset("user:99", "name", "Ahmet");
        cache.hset("user:99", "role", "admin");
        assert_eq!(cache.hget("user:99", "name"), Some("Ahmet".to_string()));
        assert_eq!(cache.hgetall("user:99").len(), 2);

        cache.lpush("tasks", "task_1");
        cache.lpush("tasks", "task_2");
        assert_eq!(cache.llen("tasks"), 2);
        assert_eq!(cache.rpop("tasks"), Some("task_1".to_string()));
    }

    #[test]
    fn verifies_schema_migration_ddl_generation() {
        let mut table = TableBlueprint::new("customers");
        table
            .id("id")
            .string("email", Some(191))
            .integer("credit_balance")
            .boolean("active")
            .json("metadata");

        let mysql_ddl = table.to_create_sql(SqlDialect::MySql);
        assert!(mysql_ddl.contains("`id` BIGINT AUTO_INCREMENT PRIMARY KEY"));
        assert!(mysql_ddl.contains("`email` VARCHAR(191)"));

        let pg_ddl = table.to_create_sql(SqlDialect::Postgres);
        assert!(pg_ddl.contains("\"id\" BIGSERIAL PRIMARY KEY"));
        assert!(pg_ddl.contains("\"metadata\" JSONB"));
    }

    #[test]
    fn security_verifies_sql_injection_immunity_with_malicious_payloads() {
        let malicious_payloads = [
            "' OR '1'='1' --",
            "admin'; DROP TABLE users; --",
            "' UNION SELECT * FROM sqlite_master --",
            "1; UPDATE users SET role='admin' WHERE id=1; --",
            "'); EXEC xp_cmdshell('dir'); --",
        ];

        for payload in malicious_payloads {
            let (sql, binds) = QueryBuilder::table("users")
                .where_eq("name", SqlValue::String(payload.to_string()))
                .to_sql(SqlDialect::MySql);

            assert!(
                sql.contains("WHERE `name` = ?"),
                "Generated SQL must parameterize the value placeholder"
            );
            assert!(
                !sql.contains(payload),
                "Raw malicious payload leaked directly into SQL query string!"
            );
            assert_eq!(binds.len(), 1);
            assert_eq!(binds[0], SqlValue::String(payload.to_string()));
        }
    }

    #[tokio::test]
    async fn verifies_sqlite_migrations_idempotency_and_drift_detection() {
        let db = Database::connect_sqlite_memory().await.unwrap();
        let migrations = vec![
            SqlMigration {
                version: 1,
                name: "create_accounts".to_string(),
                up_sql: "CREATE TABLE accounts (id INTEGER PRIMARY KEY, balance INTEGER NOT NULL)"
                    .to_string(),
            },
            SqlMigration {
                version: 2,
                name: "add_currency".to_string(),
                up_sql: "ALTER TABLE accounts ADD COLUMN currency TEXT NOT NULL DEFAULT 'USD'"
                    .to_string(),
            },
        ];

        let applied_first = db.run_sqlite_migrations(&migrations).await.unwrap();
        assert_eq!(applied_first, 2);

        let applied_second = db.run_sqlite_migrations(&migrations).await.unwrap();
        assert_eq!(applied_second, 0);

        let tampered = vec![SqlMigration {
            version: 1,
            name: "create_accounts".to_string(),
            up_sql: "CREATE TABLE accounts (id INTEGER PRIMARY KEY)".to_string(),
        }];
        let err = db.run_sqlite_migrations(&tampered).await.unwrap_err();
        assert!(err.contains("checksum drift"));
    }

    #[tokio::test]
    async fn unit_of_work_supports_real_savepoints_and_unique_error_mapping() {
        let db = Database::connect_sqlite_memory().await.unwrap();
        let pool = db.sqlite().unwrap();

        sqlx::query("CREATE TABLE ledger (id INTEGER PRIMARY KEY, code TEXT UNIQUE NOT NULL)")
            .execute(pool)
            .await
            .unwrap();

        let mut uow = SqliteUnitOfWork::begin(pool).await.unwrap();
        uow.execute_sql("INSERT INTO ledger (id, code) VALUES (1, 'TX-001')")
            .await
            .unwrap();
        uow.savepoint("sp_second").await.unwrap();
        uow.execute_sql("INSERT INTO ledger (id, code) VALUES (2, 'TX-002')")
            .await
            .unwrap();
        uow.rollback_to_savepoint("sp_second").await.unwrap();
        uow.release_savepoint("sp_second").await.unwrap();

        // Duplicate unique key maps cleanly to DatabaseError::UniqueViolation
        let dup_err = uow
            .execute_sql("INSERT INTO ledger (id, code) VALUES (3, 'TX-001')")
            .await
            .unwrap_err();
        assert!(matches!(dup_err, DatabaseError::UniqueViolation(_)));

        uow.commit().await.unwrap();

        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM ledger")
            .fetch_one(pool)
            .await
            .unwrap();
        assert_eq!(count, 1);
    }
}
