//! Adds work-center routing, station pins and child-step nesting to
//! work-instruction steps (specs:
//! `docs/specs/2026-12-20-work-instruction-step-routing-design.md` and
//! `docs/specs/2026-12-20-work-instruction-station-queues-design.md`).
//!
//! Four columns on `work_instruction_steps`:
//! * `work_center_id` — the center a step is performed in, so one instruction
//!   can route across several.
//! * `work_station_id` — the exact bench a step is pinned to where the
//!   center's machinery is the constraint; `NULL` = the whole center runs it.
//! * `parent_step_id` — child steps (labelled `1.1`, `1.2`) that a station
//!   runs as a sequence before handing off the parent.
//! * `sub_number` — 0 for the step itself, 1+ for its children. Children share
//!   the parent's `step_number`; a TEXT sort key would order "10" before "2".
//!
//! Registered in the schema block, before the data migrations, so the columns
//! exist when d034 seeds and tags steps.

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
            ALTER TABLE work_instruction_steps ADD COLUMN IF NOT EXISTS
              work_center_id INTEGER REFERENCES work_centers(id) ON DELETE SET NULL;
            ALTER TABLE work_instruction_steps ADD COLUMN IF NOT EXISTS
              work_station_id INTEGER REFERENCES work_stations(id) ON DELETE SET NULL;
            ALTER TABLE work_instruction_steps ADD COLUMN IF NOT EXISTS
              parent_step_id INTEGER REFERENCES work_instruction_steps(id) ON DELETE CASCADE;
            ALTER TABLE work_instruction_steps ADD COLUMN IF NOT EXISTS
              sub_number INTEGER NOT NULL DEFAULT 0;
            CREATE INDEX IF NOT EXISTS work_instruction_steps_center_idx
              ON work_instruction_steps (work_center_id);
            CREATE INDEX IF NOT EXISTS work_instruction_steps_station_idx
              ON work_instruction_steps (work_station_id);
            CREATE INDEX IF NOT EXISTS work_instruction_steps_parent_idx
              ON work_instruction_steps (parent_step_id);
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            r#"
            DROP INDEX IF EXISTS work_instruction_steps_center_idx;
            DROP INDEX IF EXISTS work_instruction_steps_station_idx;
            DROP INDEX IF EXISTS work_instruction_steps_parent_idx;
            ALTER TABLE work_instruction_steps DROP COLUMN IF EXISTS work_center_id;
            ALTER TABLE work_instruction_steps DROP COLUMN IF EXISTS work_station_id;
            ALTER TABLE work_instruction_steps DROP COLUMN IF EXISTS parent_step_id;
            ALTER TABLE work_instruction_steps DROP COLUMN IF EXISTS sub_number;
            "#,
        )
        .await?;
        Ok(())
    }
}