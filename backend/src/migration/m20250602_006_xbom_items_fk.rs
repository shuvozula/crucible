/// Adds the missing FK from `xbom_items.xbom_id` to `xboms(id)` with
/// ON DELETE CASCADE, matching the other xbom_items FKs. Fresh databases never
/// had this constraint (the consolidated schema creates `mbom_id` bare), so
/// deleting a BOM would orphan its items. The legacy auto-named constraint on
/// pre-consolidation databases is replaced here.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            r#"
            DO $$
            BEGIN
                -- Replace the legacy auto-named constraint from pre-rename databases.
                IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'xbom_items_xbom_id_fkey') THEN
                    ALTER TABLE xbom_items DROP CONSTRAINT xbom_items_xbom_id_fkey;
                END IF;
                -- Only add when no orphaned items would violate it; deleting such
                -- rows is a data decision, not a migration's to make.
                IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_xbom_items_xbom_id')
                   AND NOT EXISTS (SELECT 1 FROM xbom_items i LEFT JOIN xboms b ON i.xbom_id = b.id WHERE b.id IS NULL) THEN
                    ALTER TABLE xbom_items ADD CONSTRAINT fk_xbom_items_xbom_id
                        FOREIGN KEY (xbom_id) REFERENCES xboms(id) ON DELETE CASCADE;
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
            "ALTER TABLE xbom_items DROP CONSTRAINT IF EXISTS fk_xbom_items_xbom_id",
        )
        .await?;

        Ok(())
    }
}