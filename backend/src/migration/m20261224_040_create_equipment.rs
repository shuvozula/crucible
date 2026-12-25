//! Creates the `equipment` registry (spec 2026-12-24).
//!
//! The registry lists physical machine *instances*: the same machine type lives
//! in several work centers, each instance a row tracked by a generated serial
//! number. The type itself is an `assets` row carrying `is_equipment` (e.g.
//! "CNC Vertical Milling Center") and `equipment.asset_id` points at it, so the
//! instance inherits its name and the asset page links for free. This is the
//! shape `tools` already uses — one asset per type, N instances — applied to big
//! fixed machinery rather than hand tools.
//!
//! Serial numbers come from `equipment_serial_seq` via the column DEFAULT
//! (`EQ-0001`…), unique by construction and never client-supplied.
//!
//! Placement is two nullable columns (`work_center_id`, `work_station_id`), both
//! `ON DELETE SET NULL` — the tools shape. Deleting a station unplaces its
//! equipment rather than deleting the machines.
//!
//! This migration also **drops `work_station_assets`**, the table the WorkCenters
//! station drawer used before. Every writer and reader of that table was in the
//! equipment-assignment path (verified 2026-12-24: `api/work_stations.rs`,
//! `services/work_stations_service.rs`, `d030`, the work-stations tests, and the
//! two frontend consumers), and decision 3 of the spec repoints the drawer's
//! picker here, so nothing is left reading it.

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
            CREATE SEQUENCE IF NOT EXISTS equipment_serial_seq;

            CREATE TABLE IF NOT EXISTS equipment (
              id SERIAL PRIMARY KEY,
              asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE RESTRICT,
              serial_number VARCHAR(64) NOT NULL UNIQUE
                DEFAULT ('EQ-' || lpad(nextval('equipment_serial_seq')::text, 4, '0')),
              description TEXT,
              work_center_id INTEGER REFERENCES work_centers(id) ON DELETE SET NULL,
              work_station_id INTEGER REFERENCES work_stations(id) ON DELETE SET NULL,
              -- Offset inside the station, carried over from work_station_assets
              -- so the floor map keeps rendering it.
              pos_x DOUBLE PRECISION,
              pos_y DOUBLE PRECISION,
              created_at TIMESTAMP NOT NULL DEFAULT NOW(),
              updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            );

            CREATE INDEX IF NOT EXISTS equipment_center_idx ON equipment(work_center_id);
            CREATE INDEX IF NOT EXISTS equipment_station_idx ON equipment(work_station_id);

            DROP TABLE IF EXISTS work_station_assets;
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // `work_station_assets` is not rebuilt: its rows came from d030, which no
        // longer plants them, and the table it replaced is gone by design.
        exec_raw_sql(
            manager,
            r#"DROP TABLE IF EXISTS equipment; DROP SEQUENCE IF EXISTS equipment_serial_seq;"#,
        )
        .await?;
        Ok(())
    }
}
