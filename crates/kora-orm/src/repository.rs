//! Unified Database Error Mapping, Repository Trait, and Real Async Unit of Work with Savepoints.

use sqlx::{Pool, Sqlite, Transaction};
use std::fmt;

/// Typed, dialect-agnostic database error categories for clean HTTP/API error mapping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatabaseError {
    NotFound(String),
    UniqueViolation(String),
    ForeignKeyViolation(String),
    ConnectionFailed(String),
    TransactionFailed(String),
    MigrationDrift(String),
    QueryFailed(String),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(m) => write!(f, "not found: {m}"),
            Self::UniqueViolation(m) => write!(f, "unique constraint violation: {m}"),
            Self::ForeignKeyViolation(m) => write!(f, "foreign key constraint violation: {m}"),
            Self::ConnectionFailed(m) => write!(f, "database connection failed: {m}"),
            Self::TransactionFailed(m) => write!(f, "transaction error: {m}"),
            Self::MigrationDrift(m) => write!(f, "migration drift: {m}"),
            Self::QueryFailed(m) => write!(f, "query failed: {m}"),
        }
    }
}

impl std::error::Error for DatabaseError {}

impl DatabaseError {
    /// Maps raw SQLx errors into stable, portable domain `DatabaseError` variants.
    pub fn from_sqlx(err: sqlx::Error) -> Self {
        match &err {
            sqlx::Error::RowNotFound => Self::NotFound("requested record was not found".to_string()),
            sqlx::Error::Database(db_err) => {
                let msg = db_err.message().to_string();
                let lower = msg.to_ascii_lowercase();
                if db_err.is_unique_violation() || lower.contains("unique constraint") {
                    Self::UniqueViolation(msg)
                } else if db_err.is_foreign_key_violation() || lower.contains("foreign key") {
                    Self::ForeignKeyViolation(msg)
                } else {
                    Self::QueryFailed(msg)
                }
            }
            sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => {
                Self::ConnectionFailed(err.to_string())
            }
            _ => Self::QueryFailed(err.to_string()),
        }
    }
}

/// Clean Architecture Repository Pattern contract decoupling services from concrete persistence.
pub trait Repository<Entity, Id>: Send + Sync {
    fn find_by_id(&self, id: &Id) -> Result<Option<Entity>, DatabaseError>;
    fn save(&self, entity: Entity) -> Result<Entity, DatabaseError>;
    fn delete_by_id(&self, id: &Id) -> Result<bool, DatabaseError>;
}

/// Real Async SQLite Unit of Work managing ACID transactions and nested SQL savepoints.
/// Automatically rolls back on drop if `commit()` is not explicitly called.
pub struct SqliteUnitOfWork {
    tx: Transaction<'static, Sqlite>,
}

impl SqliteUnitOfWork {
    pub async fn begin(pool: &Pool<Sqlite>) -> Result<Self, DatabaseError> {
        let tx = pool.begin().await.map_err(DatabaseError::from_sqlx)?;
        Ok(Self { tx })
    }

    pub async fn execute_sql(&mut self, sql: &str) -> Result<u64, DatabaseError> {
        let res = sqlx::query(sql)
            .execute(&mut *self.tx)
            .await
            .map_err(DatabaseError::from_sqlx)?;
        Ok(res.rows_affected())
    }

    /// Creates a real nested SQL savepoint (validates identifier to block SQL injection).
    pub async fn savepoint(&mut self, name: &str) -> Result<(), DatabaseError> {
        validate_savepoint_name(name)?;
        self.execute_sql(&format!("SAVEPOINT {name}")).await?;
        Ok(())
    }

    pub async fn release_savepoint(&mut self, name: &str) -> Result<(), DatabaseError> {
        validate_savepoint_name(name)?;
        self.execute_sql(&format!("RELEASE SAVEPOINT {name}"))
            .await?;
        Ok(())
    }

    pub async fn rollback_to_savepoint(&mut self, name: &str) -> Result<(), DatabaseError> {
        validate_savepoint_name(name)?;
        self.execute_sql(&format!("ROLLBACK TO SAVEPOINT {name}"))
            .await?;
        Ok(())
    }

    pub async fn commit(self) -> Result<(), DatabaseError> {
        self.tx.commit().await.map_err(DatabaseError::from_sqlx)
    }

    pub async fn rollback(self) -> Result<(), DatabaseError> {
        self.tx.rollback().await.map_err(DatabaseError::from_sqlx)
    }
}

fn validate_savepoint_name(name: &str) -> Result<(), DatabaseError> {
    if !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        Ok(())
    } else {
        Err(DatabaseError::TransactionFailed(format!(
            "invalid savepoint identifier '{name}'"
        )))
    }
}
