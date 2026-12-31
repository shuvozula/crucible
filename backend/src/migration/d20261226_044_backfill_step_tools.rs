//! Backfills the step-authoring data (spec 2026-12-26) once d037 has derived
//! the tools registry: every seeded step's `required_tools` phrases become
//! `step_tools` rows (d037's exact-trimmed-phrase rule, center-matched), and
//! seeded steps get a stored deliver-to — the next top-level step's work
//! center, or "Complete" for a terminal step; children inherit their parent's.
//!
//! Registers after d037 so the tool rows exist; `down()` empties the backfill
//! before m043 drops the column and table.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1) step_tools from the steps' own required_tools text.
        exec_raw_sql(
            manager,
            r#"INSERT INTO step_tools (step_id, tool_id)
               SELECT s.id, t.id
               FROM work_instruction_steps s
               CROSS JOIN LATERAL unnest(string_to_array(s.required_tools, ',')) AS phrase(raw)
               JOIN assets a ON a.name = btrim(phrase.raw)
               JOIN tools t ON t.asset_id = a.id AND t.work_center_id = s.work_center_id
               WHERE s.required_tools IS NOT NULL AND btrim(phrase.raw) <> ''
               ON CONFLICT DO NOTHING"#,
        )
        .await?;

        // 2) Top-level steps: deliver to the next top-level step's center.
        exec_raw_sql(
            manager,
            r#"UPDATE work_instruction_steps s
               SET deliver_to_location = COALESCE((
                   SELECT wc.name
                   FROM work_instruction_steps t
                   JOIN work_centers wc ON wc.id = t.work_center_id
                   WHERE t.work_instruction_id = s.work_instruction_id
                     AND t.parent_step_id IS NULL
                     AND (t.step_number, t.sub_number, t.id) > (s.step_number, s.sub_number, s.id)
                     ORDER BY t.step_number, t.sub_number, t.id
                     LIMIT 1
               ), 'Complete')
               WHERE s.parent_step_id IS NULL AND s.deliver_to_location IS NULL"#,
        )
        .await?;

        // 3) Children inherit their parent's deliver-to (parents already set).
        exec_raw_sql(
            manager,
            r#"UPDATE work_instruction_steps c
               SET deliver_to_location = p.deliver_to_location
               FROM work_instruction_steps p
               WHERE c.parent_step_id = p.id AND c.deliver_to_location IS NULL"#,
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(manager, r#"DELETE FROM step_tools"#).await?;
        exec_raw_sql(
            manager,
            r#"UPDATE work_instruction_steps SET deliver_to_location = NULL"#,
        )
        .await?;
        Ok(())
    }
}