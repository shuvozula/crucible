/// Drops `inventory_items.lot_number` — redundant with the cage lot's own
/// `inventory_lots.lot_number`, now that every item references its cage lot
/// through `inventory_lot_id` (user decision 2026-12-14). The vendor's batch
/// number (`supplier_lot_number`) is a different field and stays.
///
/// **Registered LAST in the Migrator vector — after the data migrations —**
/// even though this is a schema change: the seed migrations (d017, d021)
/// INSERT this column, and `d20261214_025` matches items to cage lots through
/// it. Dropping the column before those run would break them, so the drop has
/// to come last.
///
/// `down()` re-adds the column NULLABLE and **empty** — the dropped values are
/// not recoverable (documented data loss). Lot identity for an item survives
/// only through its cage-lot assignment (`inventory_lot_id` →
/// `inventory_lots.lot_number`), and only for items that have one.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "ALTER TABLE inventory_items DROP COLUMN IF EXISTS lot_number;",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Same VARCHAR(128) m016 created; re-added empty — see the header.
        exec_raw_sql(
            manager,
            "ALTER TABLE inventory_items ADD COLUMN IF NOT EXISTS lot_number VARCHAR(128);",
        )
        .await?;
        Ok(())
    }
}