/// Task 4 of the full-rocket reseed — the **inventory + lots alignment** (spec:
/// `docs/specs/2026-12-13-full-rocket-dataset-spec.md` §Inventory / §Lots).
///
/// d017 seeded one inventory row per asset and d019/d020 added the new assets'
/// rows at zero. This migration re-derives the on-hands for **one complete
/// rocket** (vehicle 058 = first stage 078 + upper stage 048) and plants the
/// lots that account for them, so the two tables never disagree about the shelf:
///
/// * **Raises ten new stocked leaves** (engine hardware 067–070/075/076 and
///   first-stage 083–086) from zero to their BOM-derived counts.
/// * **Grows three shared d015 assets** the new trees also draw on — 022 Hex Bolt
///   M6 60→64 (engine frame), 024 Stage Separation Nut 48→72 (first stage), 028
///   Servo Motor 2→10 (grid-fin hinges). On a fresh flash this supersedes d017's
///   upper-stage-only counts; d017 itself is left applied-and-untouched.
/// * **Plants thirteen lots** (ten new, one per new stocked leaf; three companion
///   second-receipts for the grown shared assets) so per-asset the lots sum
///   exactly to on-hand. The make assets and the four unpriced engine leaves stay
///   at zero and get no lots (nothing to account for).
///
/// d017 conventions kept: serial-case units at qty 1; vendor batch
/// (`supplier_lot_number`) on received stock (every lot here is received);
/// `manufacture_date` set, no `expiration_date`; `quantity_allocated` 0; no
/// `parent_work_order_id` (no work orders are seeded).
///
/// `down()` removes exactly the thirteen lots it planted — **by lot number**, so
/// d017's first receipt for the shared assets survives — and restores the
/// on-hand counts it raised (d017's values for the three shared assets, zero for
/// the ten new leaves, which d019/d020 planted at zero).

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // ── 1. Raise the on-hand counts (resolve by code, never by id) ──────
        for (code, qty) in STOCKED {
            exec_raw_sql(
                manager,
                &format!(
                    "UPDATE inventory SET quantity = {qty}, updated_at = NOW() \
                     WHERE asset_id = (SELECT id FROM assets WHERE asset_code = '{code}');"
                ),
            )
            .await?;
        }

        // ── 2. Plant the lots, resolved by asset code (d017's discipline) ────
        let lot_rows = NEW_LOTS
            .iter()
            .map(|l| {
                format!(
                    "('{code}', {qty}, '{lpn}', '{lot}', '{sup}', NOW() - INTERVAL '{days} days')",
                    code = l.asset_code,
                    qty = l.quantity,
                    lpn = l.license_plate,
                    lot = l.lot_number,
                    sup = l.supplier_lot_number,
                    days = l.age_days,
                )
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory_items (
                    asset_id, quantity, license_plate_number, lot_number, serial_number,
                    supplier_lot_number, manufacture_date, created_at, updated_at
                )
                SELECT a.id, v.qty, v.lpn, v.lot_no, NULL, v.sup_lot, v.mfg_at, v.mfg_at, v.mfg_at
                FROM (VALUES
                    {lot_rows}
                ) AS v(asset_code, qty, lpn, lot_no, sup_lot, mfg_at)
                JOIN assets a ON a.asset_code = v.asset_code
                ON CONFLICT DO NOTHING;
                "#,
            ),
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Delete exactly the thirteen lots this migration planted — by lot
        // number, so d017's first receipt for 022/024/028 is untouched — then
        // restore the on-hand counts it raised.
        let lot_numbers = NEW_LOTS
            .iter()
            .map(|l| format!("'{}'", l.lot_number))
            .collect::<Vec<_>>()
            .join(", ");
        exec_raw_sql(
            manager,
            &format!("DELETE FROM inventory_items WHERE lot_number IN ({lot_numbers});"),
        )
        .await?;

        for (code, qty) in RESTORE {
            exec_raw_sql(
                manager,
                &format!(
                    "UPDATE inventory SET quantity = {qty}, updated_at = NOW() \
                     WHERE asset_id = (SELECT id FROM assets WHERE asset_code = '{code}');"
                ),
            )
            .await?;
        }

        Ok(())
    }
}

/// (asset code, on-hand) — the counts this migration raises. The ten new leaves
/// were planted at zero by d019/d020; the three shared assets carry d017's
/// upper-stage-only counts until now.
const STOCKED: &[(&str, i32)] = &[
    // Engine hardware (new stocked leaves).
    ("ASSET-067", 1),   // Gimbal Actuator — big-ticket one-off
    ("ASSET-068", 1),   // Main Fuel Valve — big-ticket one-off
    ("ASSET-069", 1),   // Main Oxidizer Valve — big-ticket one-off
    ("ASSET-070", 1),   // Ignition System — big-ticket one-off
    ("ASSET-075", 24),  // Plumbing Fittings — 20 PK needed, +margin
    ("ASSET-076", 110), // Regen Cooling Tubing — 90 FT needed, +margin
    // First-stage hardware (new stocked leaves).
    ("ASSET-083", 10),  // 2219 Aluminium Sheet — 8 needed, +margin
    ("ASSET-084", 2),   // Cryogenic Insulation — 2 needed, per-tank exact
    ("ASSET-085", 10),  // Titanium Grid Fin Stock — 8 needed, +margin
    ("ASSET-086", 1),   // Engine Mount Ring — big-ticket one-off
    // Shared d015 assets that grow for the first-stage/engine draw.
    ("ASSET-022", 64),  // Hex Bolt M6 — 60 + 4 (engine frame)
    ("ASSET-024", 72),  // Stage Separation Nut — 48 + 24 (first stage)
    ("ASSET-028", 10),  // Servo Motor SM-220 — 2 + 8 (grid-fin hinges)
];

/// (asset code, on-hand) — the pre-d021 counts `down()` restores: d017's values
/// for the three shared assets, zero for the ten new leaves (as d019/d020 left
/// them). Same thirteen assets as `STOCKED`, in the same order.
const RESTORE: &[(&str, i32)] = &[
    ("ASSET-067", 0), ("ASSET-068", 0), ("ASSET-069", 0), ("ASSET-070", 0),
    ("ASSET-075", 0), ("ASSET-076", 0),
    ("ASSET-083", 0), ("ASSET-084", 0), ("ASSET-085", 0), ("ASSET-086", 0),
    ("ASSET-022", 60), ("ASSET-024", 48), ("ASSET-028", 2),
];

/// One lot this migration plants. Mirrors d017's `SeededLot`, minus the optional
/// `serial_number` (none of these are serial-tracked — only d015's ASSET-030 is)
/// — every lot here is received stock, so `supplier_lot_number` is always set.
struct SeededLot {
    asset_code: &'static str,
    quantity: i32,
    license_plate: &'static str,
    lot_number: &'static str,
    supplier_lot_number: &'static str,
    age_days: i32,
}

/// The thirteen lots: ten new (one per new stocked leaf) + three companion
/// second-receipts for the grown shared assets, so each shared asset's lots still
/// sum to its raised on-hand. Lot numbers / plates / supplier batches per the
/// spec §Lots; the companion batches continue d017's `LOT-<abbrev>-<num>` scheme.
const NEW_LOTS: &[SeededLot] = &[
    // ── Ten new lots (engine + first-stage hardware) ──
    SeededLot { asset_code: "ASSET-067", quantity: 1,   license_plate: "PLT-GMB-0031",  lot_number: "LOT-GMB-0811",  supplier_lot_number: "HW-GMB-1201", age_days: 12 },
    SeededLot { asset_code: "ASSET-068", quantity: 1,   license_plate: "PLT-FVX-0032",  lot_number: "LOT-FVX-0812",  supplier_lot_number: "HW-FVX-1202", age_days: 11 },
    SeededLot { asset_code: "ASSET-069", quantity: 1,   license_plate: "PLT-OVX-0033",  lot_number: "LOT-OVX-0813",  supplier_lot_number: "HW-OVX-1203", age_days: 11 },
    SeededLot { asset_code: "ASSET-070", quantity: 1,   license_plate: "PLT-IGN-0034",  lot_number: "LOT-IGN-0814",  supplier_lot_number: "HW-IGN-1204", age_days: 10 },
    SeededLot { asset_code: "ASSET-075", quantity: 24,  license_plate: "BIN-FIT-0039",  lot_number: "LOT-FIT-0819",  supplier_lot_number: "HW-FIT-1206", age_days: 15 },
    SeededLot { asset_code: "ASSET-076", quantity: 110, license_plate: "REEL-COO-0040", lot_number: "LOT-COO-0820",  supplier_lot_number: "RM-COO-3304", age_days: 14 },
    SeededLot { asset_code: "ASSET-083", quantity: 10,  license_plate: "PLT-2219-0035", lot_number: "LOT-2219-0815", supplier_lot_number: "RM-2219-3301", age_days: 18 },
    SeededLot { asset_code: "ASSET-084", quantity: 2,   license_plate: "PLT-INS-0036",  lot_number: "LOT-INS-0816",  supplier_lot_number: "RM-INS-3302", age_days: 17 },
    SeededLot { asset_code: "ASSET-085", quantity: 10,  license_plate: "PLT-TIG-0037",  lot_number: "LOT-TIG-0817",  supplier_lot_number: "RM-TIG-3303", age_days: 17 },
    SeededLot { asset_code: "ASSET-086", quantity: 1,   license_plate: "PLT-EMR-0038",  lot_number: "LOT-EMR-0818",  supplier_lot_number: "HW-EMR-1205", age_days: 16 },
    // ── Three companion lots (a second receipt for each grown shared asset) ──
    SeededLot { asset_code: "ASSET-022", quantity: 4,  license_plate: "BIN-M6-0129",   lot_number: "LOT-M6-1290",   supplier_lot_number: "HW-M6-6612", age_days: 8 },
    SeededLot { asset_code: "ASSET-024", quantity: 24, license_plate: "BIN-SSN-0044",  lot_number: "LOT-SSN-0922",  supplier_lot_number: "HW-SSN-5513", age_days: 7 },
    SeededLot { asset_code: "ASSET-028", quantity: 8,  license_plate: "PLT-SM2-0044",  lot_number: "LOT-SM2-0234",  supplier_lot_number: "EL-SM2-7715", age_days: 7 },
];