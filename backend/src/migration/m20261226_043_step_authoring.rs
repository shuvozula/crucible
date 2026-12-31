//! Work-instruction authoring (spec 2026-12-26): the step tool-picker join
//! table, the stored deliver-to column, and the asset link graduates from a
//! bare nullable INTEGER to a real FK with NOT NULL.
//!
//! ⚠ `SET NOT NULL` fails on any database holding asset-less instructions —
//! every seed row carries one (`d034`), so fresh databases are safe; a live
//! DB must be recreated (house deploy flow).

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // The tool-picker join table (registry instances, spec decision 2).
        exec_raw_sql(
            manager,
            r#"CREATE TABLE IF NOT EXISTS step_tools (
                id SERIAL PRIMARY KEY,
                step_id INTEGER NOT NULL REFERENCES work_instruction_steps(id) ON DELETE CASCADE,
                tool_id INTEGER NOT NULL REFERENCES tools(id) ON DELETE RESTRICT,
                UNIQUE (step_id, tool_id)
            )"#,
        )
        .await?;

        // Stored deliver-to (spec decision 1): free text — a bin, bench,
        // center, or shipping. Required at the API, nullable in DDL.
        exec_raw_sql(
            manager,
            r#"ALTER TABLE work_instruction_steps ADD COLUMN IF NOT EXISTS deliver_to_location TEXT"#,
        )
        .await?;

        exec_raw_sql(
            manager,
            r#"ALTER TABLE work_instructions ALTER COLUMN asset_id SET NOT NULL"#,
        )
        .await?;

        // FK idempotency follows m006's DO-block pattern.
        exec_raw_sql(
            manager,
            r#"DO $$ BEGIN
                IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_work_instructions_asset_id') THEN
                    ALTER TABLE work_instructions
                        ADD CONSTRAINT fk_work_instructions_asset_id
                        FOREIGN KEY (asset_id) REFERENCES assets(id) ON DELETE RESTRICT;
                END IF;
            END $$;"#,
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            r#"ALTER TABLE work_instructions DROP CONSTRAINT IF EXISTS fk_work_instructions_asset_id"#,
        )
        .await?;
        exec_raw_sql(
            manager,
            r#"ALTER TABLE work_instructions ALTER COLUMN asset_id DROP NOT NULL"#,
        )
        .await?;
        exec_raw_sql(
            manager,
            r#"ALTER TABLE work_instruction_steps DROP COLUMN IF EXISTS deliver_to_location"#,
        )
        .await?;
        exec_raw_sql(manager, r#"DROP TABLE IF EXISTS step_tools"#).await?;
        Ok(())
    }
}