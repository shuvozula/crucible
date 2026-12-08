/// Adds `name` to `xboms` so a BOM can be identified by a short title and not
/// only by its free-text `description`. The Edit-Asset BOM panel and the shared
/// search-select both match on `name`.
///
/// `NOT NULL` is safe here because this is a *schema* migration: it runs before
/// every data migration, so `xboms` is still empty when the column lands. The
/// seed in `d20250602_005_bom_seed_data` supplies a name for every row.
///
/// No backfill migration is needed — the development database is rebuilt from
/// migrations, so there are no rows predating this column.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE xboms ADD COLUMN IF NOT EXISTS name VARCHAR(200) NOT NULL;",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE xboms DROP COLUMN IF EXISTS name;",
        )
        .await?;
        Ok(())
    }
}