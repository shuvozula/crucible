//! Seeds the tools registry from the work-instruction steps' own text.
//!
//! Every distinct comma-separated phrase in `work_instruction_steps.required_tools`
//! becomes one tool *type* — an `assets` row (reusing any existing asset with
//! the exact name, e.g. a machine already carrying the phrase, else a new one
//! categorized `Tooling` with a generated `TOOL-NNN` code) — and one tool
//! *instance* per center whose steps mention the phrase, each with a
//! generated serial number (`SN-…` drawn by the m036 column DEFAULT from
//! `tool_serial_seq`). Exact trimmed-phrase equality, since substring matching
//! would cross-wire near-twin seed names ("Calibrated torque driver" vs
//! "Calibrated torque wrench"). This is what makes the instruction page's tool
//! bubbles resolve to the instance assigned to the step's own center.
//! Deriving the seed from the steps' text — rather than a hand-kept const
//! list — is what guarantees the two never drift. Idempotent: the NOT EXISTS
//! guards make a re-run a no-op. Runs after d034 in the Migrator vector, so
//! the steps exist.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Pass 1: one tool-type asset per missing phrase. An existing asset
        // with the exact name wins (its page is the right link target);
        // shortcut: TOOL-NNN codes are numbered over the phrases missing this
        // run, so a re-run after a manual delete could reuse a code —
        // harmless, asset_code carries no UNIQUE.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO assets (asset_code, name, category, unit_of_measure_id, created_at, updated_at)
            SELECT 'TOOL-' || lpad(rn::text, 3, '0'),
                   phrase,
                   'Tooling',
                   (SELECT id FROM unit_of_measures WHERE code = 'EA'),
                   NOW(), NOW()
            FROM (
                SELECT phrase, row_number() OVER (ORDER BY phrase) AS rn
                FROM (
                    SELECT DISTINCT btrim(piece) AS phrase
                    FROM work_instruction_steps s,
                         unnest(string_to_array(s.required_tools, ',')) AS piece
                    WHERE s.required_tools IS NOT NULL
                      AND btrim(piece) <> ''
                      AND NOT EXISTS (SELECT 1 FROM assets a WHERE a.name = btrim(piece))
                ) missing
            ) numbered;
            "#,
        )
        .await?;

        // Pass 2: one instance per (phrase, mentioning center). The lateral
        // join pins each phrase to the same asset pass 1 resolved to — the
        // lowest-id existing one — so reused and created types agree. The SN
        // column DEFAULT draws each instance's serial number.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO tools (asset_id, work_center_id)
            SELECT a.id, m.work_center_id
            FROM (
                SELECT DISTINCT btrim(piece) AS phrase, s.work_center_id
                FROM work_instruction_steps s,
                     unnest(string_to_array(s.required_tools, ',')) AS piece
                WHERE s.required_tools IS NOT NULL
                  AND btrim(piece) <> ''
                  AND s.work_center_id IS NOT NULL
            ) m
            JOIN LATERAL (
                SELECT assets.id
                FROM assets
                WHERE assets.name = m.phrase
                ORDER BY assets.id
                LIMIT 1
            ) a ON TRUE
            WHERE NOT EXISTS (
                SELECT 1 FROM tools x
                WHERE x.asset_id = a.id AND x.work_center_id = m.work_center_id
            );
            "#,
        )
        .await?;

        // Pass 3: one qty-0 inventory aggregate per Tooling asset — installed
        // at a center like d029's equipment, the physical unit lives in tools.
        // Keeps the "every asset has exactly one stock row" seed invariant.
        exec_raw_sql(
            manager,
            r#"
            INSERT INTO inventory (asset_id, quantity, updated_at)
            SELECT a.id, 0, NOW()
            FROM assets a
            WHERE a.category = 'Tooling'
              AND NOT EXISTS (SELECT 1 FROM inventory i WHERE i.asset_id = a.id);
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Every tools row is derived from the steps' text — nothing else
        // lives here. The Tooling-category assets die with the registry.
        exec_raw_sql(manager, r#"DELETE FROM tools;"#).await?;
        exec_raw_sql(
            manager,
            r#"DELETE FROM assets WHERE category = 'Tooling';"#,
        )
        .await?;
        Ok(())
    }
}