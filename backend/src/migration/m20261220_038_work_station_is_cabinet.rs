//! Adds `work_stations.is_cabinet` (spec 2026-12-20 round 3c): the tool-cabinet
//! discriminator. Cabinets are ordinary `work_stations` rows — they inherit
//! CRUD, drag-to-move and spatial collision for free, and the station-specific
//! pickers exclude them via this flag.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE work_stations ADD COLUMN IF NOT EXISTS is_cabinet BOOLEAN NOT NULL DEFAULT FALSE",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(manager, "ALTER TABLE work_stations DROP COLUMN IF EXISTS is_cabinet")
            .await?;
        Ok(())
    }
}