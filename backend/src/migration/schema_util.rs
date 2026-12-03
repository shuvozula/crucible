/// Shared plumbing for SeaORM migration 2.x.
///
/// SeaORM 2.x provides no public API for raw SQL (INSERT/DELETE/ALTER) in migrations.
/// This module encapsulates the two things migrations need:
///  1. A macro that generates `MigrationTrait` boilerplate.
///  2. A helper that executes raw SQL through the SchemaManager's own connection
///     (so ENUMs created here are visible to builder-API tables in the same transaction).

use sea_orm_migration::prelude::*;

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

/// Execute a raw SQL string inside a migration through the SchemaManager's
/// own connection, and optionally print the FULL SQL when
/// `MIGRATION_DEBUG=1` is set.
pub async fn exec_raw_sql(
    _manager: &SchemaManager<'_>,
    sql: &str,
) -> Result<(), DbErr> {
    if std::env::var("DEBUG").is_ok() {
        eprintln!("[exec_raw_sql] FULL: {sql}");
    }
    _manager
        .get_connection()
        .execute_unprepared(sql)
        .await
        .map(|_| ())
}
