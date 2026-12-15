/// Assigns every seeded lot record to its cage lot — while
/// `inventory_items.lot_number` still exists. This **must run before**
/// `m20261214_026` drops that column: the match joins items to cage lots by
/// number, and the column is the only bridge between the two. (mod.rs runs
/// all schema migrations before all data migrations, so m026 is registered
/// after this one even though it is a schema change.)
///
/// Many items may share one cage lot — `m20261214_024` dropped the unique
/// index — so ASSET-030's three `LOT-STM32H7-331` trays all land on the one
/// CAGE-A2 lot carrying that number. `MIN(lot.id)` is the deterministic
/// tie-break for the case where two cage lots share a number across cages,
/// which is legal because `uq_inventory_lots_cage_lot` is per-cage.
///
/// Items whose number matches no cage lot stay unassigned, and cage lots with
/// no matching items stay empty — neither is an error. Idempotent: a re-run
/// converges on the same assignments. Quantities are untouched, so the
/// per-asset "lots sum to on-hand" seed floor is unaffected.
///
/// Reach: the seed lot numbers planted by d017/d021 (e.g. `LOT-24T6-2401` →
/// ASSET-019, `LOT-M6-1188` → ASSET-022, `LOT-STM32H7-331` → ASSET-030 ×3,
/// `LOT-2219-0815` → ASSET-083, `LOT-TIG-0817` → ASSET-085) against the cage
/// lots d022 plants. On an already-migrated dev DB the seeds do not re-run,
/// but this new migration does, so both fresh and migrated databases end up
/// assigned.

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
            UPDATE inventory_items ii
            SET inventory_lot_id = sub.lot_id
            FROM (
                SELECT item.id AS item_id, MIN(lot.id) AS lot_id
                FROM inventory_items item
                JOIN inventory_lots lot ON lot.lot_number = item.lot_number
                GROUP BY item.id
            ) sub
            WHERE ii.id = sub.item_id;
            "#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Inverse of `up()`: unassign exactly the rows whose number matches a
        // cage lot. Two honest limits: an item manually assigned to a matching
        // lot *after* this migration is indistinguishable and gets unassigned
        // too; and if m026's `down()` already ran, the re-added `lot_number`
        // column is empty, so this matches nothing and the assignments
        // survive the rollback.
        exec_raw_sql(
            manager,
            r#"
            UPDATE inventory_items ii
            SET inventory_lot_id = NULL
            FROM (
                SELECT item.id AS item_id
                FROM inventory_items item
                JOIN inventory_lots lot ON lot.lot_number = item.lot_number
            ) sub
            WHERE ii.id = sub.item_id;
            "#,
        )
        .await?;
        Ok(())
    }
}