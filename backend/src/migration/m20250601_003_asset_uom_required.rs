/// Migration that adds NOT NULL constraint to `assets.unit_of_measure_id`
/// and backfills NULL rows with sensible defaults.
///
/// This migration:
/// 1. Backfills NULL rows: assets with weight get KG, others get EA (looked up by code)
/// 2. Makes the column NOT NULL
/// 3. Skips FK constraint — that is added in the seed data migration,
///    which runs after this one and guarantees the referenced IDs exist.
///
/// Because this is a schema migration, it runs BEFORE seed data.
/// We use code-based lookups (SELECT by code) instead of hardcoded IDs
/// so the backfill works regardless of the actual IDs assigned by auto_increment.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Step 1: Backfill — assets with a weight get KG (looked up by code)
        exec_raw_sql(
            manager,
            r#"UPDATE assets SET unit_of_measure_id = (
                    SELECT id FROM unit_of_measures WHERE code = 'KG'
                )
                WHERE unit_of_measure_id IS NULL AND weight IS NOT NULL"#,
        )
        .await?;

        // Step 2: Backfill remaining NULL rows with EA (looked up by code; fallback to 1)
        exec_raw_sql(
            manager,
            r#"UPDATE assets SET unit_of_measure_id = COALESCE(
                    (SELECT id FROM unit_of_measures WHERE code = 'EA'), 1
                )
                WHERE unit_of_measure_id IS NULL"#,
        )
        .await?;

        // Step 3: Make column NOT NULL
        exec_raw_sql(
            manager,
            "ALTER TABLE assets ALTER COLUMN unit_of_measure_id SET NOT NULL",
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE assets ALTER COLUMN unit_of_measure_id DROP NOT NULL",
        )
        .await?;

        Ok(())
    }
}
