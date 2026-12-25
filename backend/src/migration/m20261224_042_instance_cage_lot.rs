//! Bins an unplaced instance.
//!
//! `equipment` and `tools` gain a nullable `inventory_lot_id` → `inventory_lots`.
//! `inventory_items.inventory_lot_id` says "this part number has stock in this
//! bin"; this column says "serial EQ-0044 *stands* in this bin". Both are
//! nullable and neither touches a quantity — an unplaced machine is one physical
//! unit, not aggregate stock of a type.
//!
//! Registered after `m20261224_040` and before the data migrations, so `d041`
//! can assign the unplaced spares' lot in the same run.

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
            ALTER TABLE equipment ADD COLUMN IF NOT EXISTS inventory_lot_id INTEGER REFERENCES inventory_lots(id) ON DELETE SET NULL;
            ALTER TABLE tools ADD COLUMN IF NOT EXISTS inventory_lot_id INTEGER REFERENCES inventory_lots(id) ON DELETE SET NULL;
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            r#"
            ALTER TABLE equipment DROP COLUMN IF EXISTS inventory_lot_id;
            ALTER TABLE tools DROP COLUMN IF EXISTS inventory_lot_id;
            "#,
        )
        .await?;
        Ok(())
    }
}