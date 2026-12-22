//! Creates the `tools` registry (Settings → Tools, spec 2026-12-20 round 3c).
//!
//! The registry lists physical tool *instances*: the same tool type lives in
//! several work centers, each instance a row tracked by a generated serial
//! number. The type itself is an `assets` row — one asset per tool type
//! (e.g. "Calibrated torque driver") — and `tools.asset_id` points at it, so
//! the instance inherits its name and the asset page links for free. Rows are
//! derived from the steps' `required_tools` by d20261220_037, which also
//! find-or-creates the tooling assets; serial numbers come from
//! `tool_serial_seq` via the column DEFAULT (`SN-0001`…), so they are unique
//! by construction and never client-supplied.
//!
//! Placement is set at creation time only — no tool editor or mover yet. Each
//! instance also names the cabinet it is shelved in (`work_station_id`, a
//! `work_stations` row carrying `is_cabinet`), so the Tools page can deep-link
//! to the exact closet rather than to "the first cabinet in the center".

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
            CREATE SEQUENCE IF NOT EXISTS tool_serial_seq;
            CREATE TABLE IF NOT EXISTS tools (
              id SERIAL PRIMARY KEY,
              asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE RESTRICT,
              serial_number VARCHAR(64) NOT NULL UNIQUE
                DEFAULT ('SN-' || lpad(nextval('tool_serial_seq')::text, 4, '0')),
              description TEXT,
              work_center_id INTEGER REFERENCES work_centers(id) ON DELETE SET NULL,
              work_station_id INTEGER REFERENCES work_stations(id) ON DELETE SET NULL,
              created_at TIMESTAMP NOT NULL DEFAULT NOW(),
              updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            );
            CREATE INDEX IF NOT EXISTS tools_center_idx ON tools(work_center_id);
            CREATE INDEX IF NOT EXISTS tools_station_idx ON tools(work_station_id);
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Every row is derived from the steps' text — nothing else lives here.
        exec_raw_sql(
            manager,
            r#"DROP TABLE IF EXISTS tools; DROP SEQUENCE IF EXISTS tool_serial_seq;"#,
        )
        .await?;
        Ok(())
    }
}