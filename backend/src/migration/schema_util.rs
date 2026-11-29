/// Shared plumbing for SeaORM migration 2.x.
///
/// SeaORM 2.x provides no public API for raw SQL (INSERT/DELETE) in migrations.
/// This module encapsulates the two things migrations need:
///  1. A macro that generates `MigrationTrait` boilerplate.
///  2. A helper that uses sqlx directly to execute raw SQL.

use sea_orm::RuntimeErr;
use sea_orm_migration::prelude::*;

use sea_orm::sqlx::Pool;
use sea_orm::sqlx::postgres::Postgres;

// ── Macro: generates standard MigrationTrait boilerplate ────────────

/// Generates the standard `MigrationTrait` implementation with
/// `up()`/`down()` stubs that delegate to user-defined helper methods.
#[macro_export]
macro_rules! migration_trait {
    ($name:ty) => {
        #[async_trait::async_trait]
        impl MigrationTrait for $name {
            async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
                self.do_up(manager).await
            }

            async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
                self.do_down(manager).await
            }
        }
    };
}

/// Resolve the database connection URL from the environment.
fn resolve_database_url() -> String {
    if let Ok(url) = std::env::var("DATABASE_URL") {
        return url;
    }
    let host = std::env::var("POSTGRES_HOST").unwrap_or_else(|_| "crucible-postgresql-svc".to_string());
    let port = std::env::var("POSTGRES_PORT").unwrap_or_else(|_| "5432".to_string());
    let user = std::env::var("POSTGRES_USER").unwrap_or_else(|_| "crucible_user".to_string());
    let password = std::env::var("POSTGRES_PASSWORD").unwrap_or_else(|_| "crucible-password".to_string());
    let name = std::env::var("POSTGRES_DB").unwrap_or_else(|_| "crucible".to_string());
    format!("postgresql://{user}:{password}@{host}:{port}/{name}")
}

/// Execute a raw SQL string inside a migration via sqlx directly.
///
/// Since SeaORM 2.x provides no public API for raw SQL in migrations,
/// we connect directly with sqlx to a fresh pool and execute the SQL.
pub async fn exec_raw_sql(
    _schema_manager: &SchemaManager<'_>,
    sql: &str,
) -> Result<(), DbErr> {
    let db_url = resolve_database_url();

    // Use sqlx's lazy pool (no background tasks) — perfect for short-lived migrations.
    let pool: Pool<Postgres> = Pool::connect_lazy(&db_url)
        .map_err(|e| DbErr::Query(RuntimeErr::Internal(e.to_string())))?;

    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| DbErr::Query(RuntimeErr::Internal(e.to_string())))?;

    // Execute raw SQL through sqlx's Executor trait.
    // We leak the string to satisfy sqlx's 'static lifetime requirement.
    // This is safe for migrations since they run briefly and exit.
    let leaked: &'static str = Box::leak(sql.to_owned().into_boxed_str());
    use sea_orm::sqlx::Executor;
    conn.execute(leaked)
        .await
        .map_err(|e| DbErr::Query(RuntimeErr::Internal(e.to_string())))?;

    Ok(())
}
