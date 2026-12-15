/// Lifts the one-lot-record-per-cage-lot invariant: a cage lot may now hold
/// **many** lot records (user decision 2026-12-14), so the partial UNIQUE
/// index m018 created — the database-level backstop of the old
/// single-assignment rule — is dropped.
///
/// The assignment FK itself (`fk_inventory_items_inventory_lot_id`,
/// `ON DELETE SET NULL`) is untouched: the link and its delete semantics
/// stay, only the cardinality changes. `inventory_items.lot_number`, the
/// string column the index mirrored per row, is dropped afterwards by
/// `m20261214_026` — after `d20261214_025` has used it to assign seeded
/// items to their cage lots.
///
/// Every statement is guarded, so this is a no-op on a database rebuilt after
/// the change (the index never existed).

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            "DROP INDEX IF EXISTS uq_inventory_items_inventory_lot_id;",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Restores m018's single-assignment invariant. Fails honestly with a
        // unique violation if any cage lot has accumulated more than one lot
        // record since — rolling back must not silently pick a winner.
        exec_raw_sql(
            manager,
            r#"
            CREATE UNIQUE INDEX IF NOT EXISTS uq_inventory_items_inventory_lot_id
                ON inventory_items (inventory_lot_id)
                WHERE inventory_lot_id IS NOT NULL;
            "#,
        )
        .await?;
        Ok(())
    }
}