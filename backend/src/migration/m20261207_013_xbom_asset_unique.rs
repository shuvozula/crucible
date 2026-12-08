/// Makes "a BOM belongs to at most one asset" a schema fact.
///
/// `xboms.asset_id` is a single nullable FK, so attaching an already-owned BOM
/// to a second asset silently stole it from the first. UNIQUE closes that: the
/// second claim is now rejected by the database rather than by a convention in
/// the UI. Postgres UNIQUE permits many NULLs, so unclaimed BOMs are unaffected.
///
/// This is a *schema* migration, so it runs before every `d*` data migration and
/// `xboms` is still empty when the constraint lands. The seed in
/// `d20250602_005_bom_seed_data` assigns 7 BOMs to 7 distinct assets, so it
/// satisfies the constraint as written.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // `ADD CONSTRAINT` has no `IF NOT EXISTS`; pg_constraint is the guard.
        exec_raw_sql(
            manager,
            r#"
            DO $$
            BEGIN
                IF NOT EXISTS (
                    SELECT 1 FROM pg_constraint WHERE conname = 'uq_xboms_asset_id'
                ) THEN
                    ALTER TABLE xboms ADD CONSTRAINT uq_xboms_asset_id UNIQUE (asset_id);
                END IF;
            END
            $$;
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE xboms DROP CONSTRAINT IF EXISTS uq_xboms_asset_id;",
        )
        .await?;
        Ok(())
    }
}