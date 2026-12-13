/// Adds the cage catalog: physical storage cages, the lot numbers that exist
/// inside them, and the link from a lot record to its cage lot.
///
/// `inventory_items` (added by `m20261212_016`) answers *which physical stock*
/// is behind the aggregate count, but had no notion of *where it sits* or of a
/// **cage lot** — a named tray/bin that exists in the shop before any part is
/// assigned to it. This migration adds that identity layer:
///
/// * **`cages`** — a physical location (`code` unique, e.g. `CAGE-A1`).
/// * **`inventory_lots`** — a lot number that exists inside one cage, unique
///   per cage (`uq_inventory_lots_cage_lot`). Identity only: **no quantity,
///   no dates** — counts and shelf life live solely in `inventory_items`, so
///   the two tables can never disagree about how much stock a cage lot holds.
/// * **`inventory_items.inventory_lot_id`** — the nullable assignment.
///   `ON DELETE SET NULL`: deleting a cage lot clears the assignment but keeps
///   the ledger row, because the stock survives the tray it was named after.
///   (`parent_work_order_id` made the same SET NULL argument in m016.)
///
/// Single-assignment invariant: one cage lot belongs to at most one lot
/// record. The API answers a readable 422, and the partial UNIQUE index
/// below — not the API check — is what stops two rows claiming one cage lot
/// under concurrent writes (the same argument m016 makes for `serial_number`).
///
/// No seed migration: the catalog starts empty and the Cages page is its
/// creation path. Seeding folds into the full-rocket dataset effort
/// (spec §9), so cage-lot numbers stay coherent with that dataset.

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
            CREATE TABLE IF NOT EXISTS cages (
                id         SERIAL PRIMARY KEY,
                code       VARCHAR(64) NOT NULL,
                name       VARCHAR(255) NOT NULL,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            );

            CREATE TABLE IF NOT EXISTS inventory_lots (
                id         SERIAL PRIMARY KEY,
                cage_id    INTEGER NOT NULL,
                lot_number VARCHAR(128) NOT NULL,
                created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at TIMESTAMP NOT NULL DEFAULT NOW()
            );

            ALTER TABLE inventory_items ADD COLUMN IF NOT EXISTS inventory_lot_id INTEGER;
            "#,
        )
        .await?;

        // `ADD CONSTRAINT` has no `IF NOT EXISTS`, and the tables above are
        // `IF NOT EXISTS` — so pg_constraint is the guard on re-runs.
        exec_raw_sql(
            manager,
            r#"
            DO $$
            BEGIN
                IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'uq_cages_code') THEN
                    ALTER TABLE cages ADD CONSTRAINT uq_cages_code UNIQUE (code);
                END IF;
                IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'uq_inventory_lots_cage_lot') THEN
                    ALTER TABLE inventory_lots ADD CONSTRAINT uq_inventory_lots_cage_lot
                        UNIQUE (cage_id, lot_number);
                END IF;
                IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_inventory_lots_cage_id') THEN
                    ALTER TABLE inventory_lots ADD CONSTRAINT fk_inventory_lots_cage_id
                        FOREIGN KEY (cage_id) REFERENCES cages(id) ON DELETE CASCADE;
                END IF;
                IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_inventory_items_inventory_lot_id') THEN
                    ALTER TABLE inventory_items ADD CONSTRAINT fk_inventory_items_inventory_lot_id
                        FOREIGN KEY (inventory_lot_id) REFERENCES inventory_lots(id)
                        ON DELETE SET NULL;
                END IF;
            END
            $$;
            "#,
        )
        .await?;

        // Partial, so every unassigned lot record coexists while two records
        // claiming one cage lot are not. `CREATE INDEX` does have IF NOT EXISTS.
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

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // The column first: dropping `inventory_lots` takes its FK, but an
        // explicit drop keeps `down` independent of what else references it.
        exec_raw_sql(
            manager,
            "ALTER TABLE inventory_items DROP COLUMN IF EXISTS inventory_lot_id;",
        )
        .await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS inventory_lots;").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS cages;").await?;
        Ok(())
    }
}
