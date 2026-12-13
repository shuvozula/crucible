/// Adds the inventory schema: an aggregate stock count per asset, and the
/// per-lot records behind it.
///
/// Crucible tracks *what a thing is* (`assets`) but had no notion of *how many
/// we have*, or of *which physical stock* that count is made of. Those are two
/// different questions, and one table cannot answer both:
///
/// * **`inventory`** — the aggregate, 1:1 with `assets` via
///   `uq_inventory_asset_id`. "How many 2024-T6 sheets do we have?" This is what
///   a Work Order checks before it reserves anything.
/// * **`inventory_items`** — one row per lot / pallet / reel / bin, many-to-one
///   with `assets`. "Which reel is that, and when does the adhesive on it
///   expire?" A lot carries its own `quantity`, so bulk material stays one row
///   instead of exploding into N unit rows.
///
/// An aggregate row cannot hold a license plate — "24 sheets" has no barcode —
/// and a lot row cannot answer the aggregate question without a GROUP BY. Hence
/// the split. `inventory_items.asset_id` is the link: `inventory.asset_id` is
/// UNIQUE, so a lot's asset maps to exactly one aggregate row.
///
/// Column notes, each a decision rather than a default:
///
/// * **`quantity` / `quantity_allocated` INTEGER, not `rust_decimal`** —
///   `m20261208_014` made the same call for `xbom_items.quantity`: a count is a
///   count. `quantity_allocated` is the slice reserved for active work orders, so
///   `quantity - quantity_allocated` is what is still free to promise. It is
///   *stored*, not derived, because nothing writes reservations yet; when work
///   orders land, they will increment it and the derived "available" figure in
///   `api/inventory.rs` becomes the check.
/// * **No `available` column** — derivable from the two above, and storing it
///   would create a third number that can disagree with the first two.
/// * **`asset_id NOT NULL` on both tables** — unlike `xboms.asset_id`, which is
///   nullable because "unclaimed BOM" is a real state. Stock for no asset is
///   meaningless.
/// * **`serial_number` nullable, with a partial UNIQUE index** — a serial is one
///   specific physical unit; a lot of counterscrews has none. The index is
///   partial because PostgreSQL treats NULLs as distinct, so a plain UNIQUE
///   would still allow many "no serial" rows — but the index is what stops two
///   rows claiming the same serial under concurrent inserts, which an API-level
///   check cannot.
/// * **`manufacture_date` / `expiration_date` TIMESTAMP, not DATE** — the repo
///   has no `NaiveDate` column anywhere, and shelf life is compared, not
///   displayed to the minute. Storing a timestamp keeps one wire type across the
///   schema. `expiration_date` is the moment the material can no longer be
///   consumed without re-certification.
/// * **`parent_work_order_id` ON DELETE SET NULL, the only non-CASCADE FK here** —
///   every other FK in the repo cascades, and cascading would be wrong: deleting
///   a work order would destroy the lots it produced, taking the backward
///   genealogy the column exists to preserve. NULL keeps the lot and loses only
///   the link. (`work_orders.asset_id` has no FK at all — a known gap; this one
///   is deliberate.)
/// * **`inventory_items` has `created_at`, `inventory` does not** — a lot is
///   received or produced at a moment that matters; an aggregate count's birth
///   carries no information, only its last change.
/// * **`ON DELETE CASCADE` to `assets` on both** — matches every FK in the repo.
///   Cost, named: deleting an asset silently removes its count *and* its lots.
///   If that needs guarding, put a confirm in the UI, not in the FK.
///
/// `quantity INTEGER` cannot express a fractional count, so a component bought
/// by length or weight (wire, sealant, sheet) rounds down.
/// shortcut: bulk materials are stored as whole units, switch to NUMERIC
/// (the exact inverse of `m20261208_014`) when a Work Order needs to consume
/// wire or adhesive by the metre or kilo.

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
            CREATE TABLE IF NOT EXISTS inventory (
                id                 SERIAL PRIMARY KEY,
                asset_id           INTEGER NOT NULL,
                quantity           INTEGER NOT NULL DEFAULT 0,
                quantity_allocated INTEGER NOT NULL DEFAULT 0,
                updated_at         TIMESTAMP NOT NULL DEFAULT NOW()
            );

            CREATE TABLE IF NOT EXISTS inventory_items (
                id                   SERIAL PRIMARY KEY,
                asset_id             INTEGER NOT NULL,
                quantity             INTEGER NOT NULL DEFAULT 0,
                quantity_allocated   INTEGER NOT NULL DEFAULT 0,
                license_plate_number VARCHAR(128),
                lot_number           VARCHAR(128),
                serial_number        VARCHAR(128),
                supplier_lot_number  VARCHAR(128),
                manufacture_date     TIMESTAMP,
                expiration_date      TIMESTAMP,
                parent_work_order_id INTEGER,
                created_at           TIMESTAMP NOT NULL DEFAULT NOW(),
                updated_at           TIMESTAMP NOT NULL DEFAULT NOW()
            );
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
                IF NOT EXISTS (
                    SELECT 1 FROM pg_constraint WHERE conname = 'uq_inventory_asset_id'
                ) THEN
                    ALTER TABLE inventory ADD CONSTRAINT uq_inventory_asset_id UNIQUE (asset_id);
                END IF;
                IF NOT EXISTS (
                    SELECT 1 FROM pg_constraint WHERE conname = 'fk_inventory_asset_id'
                ) THEN
                    ALTER TABLE inventory ADD CONSTRAINT fk_inventory_asset_id
                        FOREIGN KEY (asset_id) REFERENCES assets(id) ON DELETE CASCADE ON UPDATE CASCADE;
                END IF;
                IF NOT EXISTS (
                    SELECT 1 FROM pg_constraint WHERE conname = 'fk_inventory_items_asset_id'
                ) THEN
                    ALTER TABLE inventory_items ADD CONSTRAINT fk_inventory_items_asset_id
                        FOREIGN KEY (asset_id) REFERENCES assets(id) ON DELETE CASCADE ON UPDATE CASCADE;
                END IF;
                IF NOT EXISTS (
                    SELECT 1 FROM pg_constraint WHERE conname = 'fk_inventory_items_parent_work_order_id'
                ) THEN
                    ALTER TABLE inventory_items ADD CONSTRAINT fk_inventory_items_parent_work_order_id
                        FOREIGN KEY (parent_work_order_id) REFERENCES work_orders(id)
                        ON DELETE SET NULL ON UPDATE CASCADE;
                END IF;
            END
            $$;
            "#,
        )
        .await?;

        // Partial, so lots without a serial are unconstrained while two rows
        // claiming one serial are not. `CREATE INDEX` does have IF NOT EXISTS.
        exec_raw_sql(
            manager,
            r#"
            CREATE UNIQUE INDEX IF NOT EXISTS uq_inventory_items_serial_number
                ON inventory_items (serial_number)
                WHERE serial_number IS NOT NULL;
            "#,
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Lots first: dropping `inventory` takes its constraints, and the index
        // goes with the table it is on.
        exec_raw_sql(manager, "DROP TABLE IF EXISTS inventory_items;").await?;
        exec_raw_sql(manager, "DROP TABLE IF EXISTS inventory;").await?;
        Ok(())
    }
}