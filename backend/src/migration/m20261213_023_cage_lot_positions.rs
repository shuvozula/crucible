/// Adds floor-plan positions to the cage catalog: `pos_x`/`pos_y` on `cages`
/// (absolute canvas coordinates) and on `inventory_lots` (coordinates relative
/// to the parent cage). This is what lets the Cages page's block editor
/// remember where each cage and lot sits on the factory-floor plan.
///
/// Both are nullable: NULL means "never placed" — the `CageLotMap` auto-lays
/// out unpositioned rows (cages gridded, lots stacked inside their cage), so
/// rows seeded without positions (`d20261213_022`) paint cleanly and only
/// acquire saved coordinates once the user drags them. INTEGER is enough —
/// React Flow coordinates are snapped to integers when saved.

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
            ALTER TABLE cages ADD COLUMN IF NOT EXISTS pos_x INTEGER, ADD COLUMN IF NOT EXISTS pos_y INTEGER;
            ALTER TABLE inventory_lots ADD COLUMN IF NOT EXISTS pos_x INTEGER, ADD COLUMN IF NOT EXISTS pos_y INTEGER;
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            r#"
            ALTER TABLE cages DROP COLUMN IF EXISTS pos_x, DROP COLUMN IF EXISTS pos_y;
            ALTER TABLE inventory_lots DROP COLUMN IF EXISTS pos_x, DROP COLUMN IF EXISTS pos_y;
            "#,
        )
        .await?;
        Ok(())
    }
}