//! Work-center spatial layout schema (spec §3).
//!
//! Installs the PostGIS extension and adds a `shape` **geometry(Polygon, 0)**
//! column to `work_centers` — SRID 0 (undefined planar) because canvas pixels are
//! not geographic coordinates (round 4, 2026-12-18; renamed from `polygon`, and
//! stations got the same treatment in round 4.5: `work_stations.shape` replaces
//! `pos_x/pos_y/width/height` so a station can be any polygon, U-shaped bays
//! included). Also an `is_equipment` tag column to `assets` (equipment is a tag
//! on lifecycle categories, not a category of its own — fix 2026-12-18), and two
//! tables: `work_stations`, `work_station_assets`.
//! Routes are out of scope — they come with Work-Orders (decision 2026-12-18).
//! All columns are nullable/defaulted so nothing breaks. No new PG ENUM types —
//! `kind` is a plain VARCHAR (project memory `pg-enum-type-cast-fix`). Registered
//! in the schema block of `mod.rs` (runs before the data migrations, so d029 can
//! seed `is_equipment`).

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
            CREATE EXTENSION IF NOT EXISTS postgis;

            ALTER TABLE work_centers
              ADD COLUMN IF NOT EXISTS shape geometry(Polygon, 0);

            CREATE INDEX IF NOT EXISTS work_centers_shape_geom_idx
              ON work_centers USING GiST (shape);

            ALTER TABLE assets
              ADD COLUMN IF NOT EXISTS is_equipment BOOLEAN NOT NULL DEFAULT FALSE;

            CREATE TABLE IF NOT EXISTS work_stations (
              id SERIAL PRIMARY KEY,
              work_center_id INTEGER NOT NULL REFERENCES work_centers(id) ON DELETE CASCADE,
              code VARCHAR(50) NOT NULL UNIQUE,
              name VARCHAR(255) NOT NULL,
              description TEXT,
              kind VARCHAR(50) NOT NULL DEFAULT 'bench',
              -- Absolute canvas polygon (any shape, not just rects — round 4.5);
              -- nullable because the ORM insert precedes the geometry write.
              shape geometry(Polygon, 0),
              is_active BOOLEAN NOT NULL DEFAULT TRUE,
              created_at TIMESTAMP NOT NULL DEFAULT NOW(),
              updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            );

            CREATE INDEX IF NOT EXISTS work_stations_shape_geom_idx
              ON work_stations USING GiST (shape);

            CREATE TABLE IF NOT EXISTS work_station_assets (
              id SERIAL PRIMARY KEY,
              work_station_id INTEGER NOT NULL REFERENCES work_stations(id) ON DELETE CASCADE,
              asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
              pos_x INTEGER,
              pos_y INTEGER,
              created_at TIMESTAMP NOT NULL DEFAULT NOW(),
              updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
              UNIQUE (work_station_id, asset_id)
            );
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Drop in FK-dependency order: station assets → stations, then the
        // shape and is_equipment columns.
        exec_raw_sql(
            manager,
            r#"
            DROP TABLE IF EXISTS work_station_assets;
            DROP TABLE IF EXISTS work_stations;
            DROP INDEX IF EXISTS work_centers_shape_geom_idx;
            -- The postgis extension stays installed: dropping it in down() is
            -- heavy-handed and harmless to leave for the next migration up().
            ALTER TABLE work_centers DROP COLUMN IF EXISTS shape;
            ALTER TABLE assets DROP COLUMN IF EXISTS is_equipment;
            "#,
        )
        .await?;
        Ok(())
    }
}