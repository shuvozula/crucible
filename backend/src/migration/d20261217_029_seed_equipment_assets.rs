//! Seeds the 31 shop-equipment assets (spec §5.1).
//!
//! Tuple shape mirrors d020's `PURCHASED_ASSETS`. All rows: `category='production'`
//! + `is_equipment=TRUE` (equipment is a tag, not a category — fix 2026-12-18),
//! `procurement_type='buy'`, UOM `EA`, status `completed` (a real production-lane
//! status so the swimlane board shows them in a lane), `unit_cost` set. Vendors
//! resolved by name (COALESCE — `Atlas Industrial` d001, `McMaster-Carr` d008).
//! Each asset gets one `inventory` aggregate row (qty 1) and one
//! `inventory_items` ledger row with a serial + vendor batch, `inventory_lot_id NULL`
//! (decision 10 — equipment is installed at a station, not stored in a cage bin).
//!
//! House discipline: const array + `exec_raw_sql`, resolve by code, idempotent,
//! `down()` enumerates exactly the codes inserted. Registered in the data block of
//! `mod.rs` before m026 (m026 drops `inventory_items.lot_number`; we never use it).

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// (code, name, vendor, unit_cost) — the §5.1 table, transcribed exactly.
const EQUIPMENT_ASSETS: &[(&str, &str, &str, &str)] = &[
    ("ASSET-087", "CNC Vertical Milling Center", "Atlas Industrial", "145000.00"),
    ("ASSET-088", "CNC Turning Center", "Atlas Industrial", "168000.00"),
    ("ASSET-089", "Manual Knee Mill", "Atlas Industrial", "22500.00"),
    ("ASSET-090", "Coordinate Measuring Machine", "Atlas Industrial", "96000.00"),
    ("ASSET-091", "Surface Plate & Inspection Set", "McMaster-Carr", "3800.00"),
    ("ASSET-092", "Parts Wash Station", "McMaster-Carr", "5200.00"),
    ("ASSET-093", "Bench Grinder (Deburr)", "McMaster-Carr", "1450.00"),
    ("ASSET-094", "TIG Welder 250A", "McMaster-Carr", "8500.00"),
    ("ASSET-095", "MIG Welder 350A", "McMaster-Carr", "6900.00"),
    ("ASSET-096", "Welding Positioner", "Atlas Industrial", "18400.00"),
    ("ASSET-097", "Fume Extraction Unit", "McMaster-Carr", "4300.00"),
    ("ASSET-098", "Belt Sander / Finish Grinder", "McMaster-Carr", "3600.00"),
    ("ASSET-099", "Weld Fixture Table", "Atlas Industrial", "7800.00"),
    ("ASSET-100", "Autoclave Cure Vessel", "Atlas Industrial", "210000.00"),
    ("ASSET-101", "Vacuum Infusion Pump Set", "McMaster-Carr", "12500.00"),
    ("ASSET-102", "Cure Oven", "Atlas Industrial", "38000.00"),
    ("ASSET-103", "Trim Router Bench", "McMaster-Carr", "5600.00"),
    ("ASSET-104", "Vacuum Bagging Kit", "McMaster-Carr", "2800.00"),
    ("ASSET-105", "5t Hoist Crane", "Atlas Industrial", "32000.00"),
    ("ASSET-106", "Digital Torque Wrench Set", "McMaster-Carr", "4700.00"),
    ("ASSET-107", "Hydraulic Jack Set 20t", "Atlas Industrial", "11500.00"),
    ("ASSET-108", "Engine Assembly Rotating Stand", "Atlas Industrial", "26500.00"),
    ("ASSET-109", "Clean Bench Workcell", "McMaster-Carr", "8800.00"),
    ("ASSET-110", "Thrust Structure Test Jig", "Atlas Industrial", "15300.00"),
    ("ASSET-111", "Gimbal Actuator Test Set", "Atlas Industrial", "19800.00"),
    ("ASSET-112", "DAQ Acquisition System", "McMaster-Carr", "24000.00"),
    ("ASSET-113", "Ultrasonic NDT Flaw Detector", "McMaster-Carr", "17600.00"),
    ("ASSET-114", "Avionics Tester", "McMaster-Carr", "21500.00"),
    ("ASSET-115", "Load Cell Test Rig 5k lbf", "Atlas Industrial", "34000.00"),
    ("ASSET-116", "Environmental Test Chamber", "Atlas Industrial", "88000.00"),
    ("ASSET-117", "Precision Bench Scale", "McMaster-Carr", "6400.00"),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // ── 1. The 31 equipment assets ─────────────────────────────────────
        // asset_code has no unique constraint, so idempotency is a WHERE NOT
        // EXISTS rather than ON CONFLICT.
        let asset_rows = EQUIPMENT_ASSETS
            .iter()
            .map(|(code, name, vendor, cost)| {
                format!("('{}', '{}', '{}', {})", code, name, vendor, cost)
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO assets (
                    asset_code, name, product_id, description, category,
                    is_equipment, unit_of_measure_id, weight, dimensions, status,
                    procurement_type, vendor_id, version_id, unit_cost, created_at, updated_at
                )
                SELECT
                    v.code, v.name, NULL, NULL, 'production',
                    TRUE, (SELECT id FROM unit_of_measures WHERE code = 'EA'), NULL, NULL,
                    'completed'::asset_status_type,
                    'buy'::procurement_type_enum,
                    COALESCE(
                        (SELECT id FROM vendors WHERE vendor_name = v.vendor ORDER BY id LIMIT 1),
                        (SELECT id FROM vendors WHERE approved_vendor = TRUE ORDER BY id LIMIT 1)
                    ),
                    NULL, v.cost::NUMERIC(20,10), NOW(), NOW()
                FROM (VALUES
                    {asset_rows}
                ) AS v(code, name, vendor, cost)
                WHERE NOT EXISTS (
                    SELECT 1 FROM assets a WHERE a.asset_code = v.code
                );
                "#,
            ),
        )
        .await?;

        // ── 2. One inventory aggregate row per asset (qty 1, allocated 1) ──
        // d041 installs one machine per asset at a work-center station, so the
        // unit is committed to that station rather than free to promise.
        let codes = EQUIPMENT_ASSETS
            .iter()
            .map(|(code, ..)| format!("'{code}'"))
            .collect::<Vec<_>>()
            .join(", ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory (asset_id, quantity, quantity_allocated, updated_at)
                SELECT a.id, 1, 1, NOW()
                FROM assets a
                WHERE a.asset_code IN ({codes})
                ON CONFLICT (asset_id) DO NOTHING;
                "#,
            ),
        )
        .await?;

        // ── 3. One ledger row per asset: serial + vendor batch, no lot ──────
        // Serials are EQP-<digits>-S1; the partial unique index on serial is the
        // re-run guard (belt-and-braces with the WHERE NOT EXISTS below). Vendor
        // batches run sequentially per vendor: ATL-EQP-22xx / MC-EQP-33xx.
        let mut atl = 2200;
        let mut mc = 3300;
        let ledger_rows = EQUIPMENT_ASSETS
            .iter()
            .enumerate()
            .map(|(i, (code, _, vendor, _))| {
                let digits = &code[6..]; // "ASSET-087" -> "087"
                let serial = format!("EQP-{digits}-S1");
                let sup_lot = if vendor.starts_with("Atlas") {
                    atl += 1;
                    format!("ATL-EQP-{atl}")
                } else {
                    mc += 1;
                    format!("MC-EQP-{mc}")
                };
                let days = 30 + (i as i32) * 7; // staggered ages
                format!("('{}', '{}', '{}', {days})", code, serial, sup_lot)
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory_items (
                    asset_id, quantity, quantity_allocated, serial_number,
                    supplier_lot_number, manufacture_date, created_at, updated_at
                )
                SELECT
                    a.id, 1, 1, v.serial, v.sup_lot,
                    NOW() - (v.days * INTERVAL '1 day'), NOW(), NOW()
                FROM (VALUES
                    {ledger_rows}
                ) AS v(asset_code, serial, sup_lot, days)
                JOIN assets a ON a.asset_code = v.asset_code
                WHERE NOT EXISTS (
                    SELECT 1 FROM inventory_items ii WHERE ii.serial_number = v.serial
                )
                ON CONFLICT DO NOTHING;
                "#,
            ),
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let codes = EQUIPMENT_ASSETS
            .iter()
            .map(|(code, ..)| format!("'{code}'"))
            .collect::<Vec<_>>()
            .join(", ");

        // Ledger rows first (FK to assets), then the aggregate, then the assets.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                DELETE FROM inventory_items WHERE asset_id IN (
                    SELECT id FROM assets WHERE asset_code IN ({codes})
                );
                DELETE FROM inventory WHERE asset_id IN (
                    SELECT id FROM assets WHERE asset_code IN ({codes})
                );
                DELETE FROM assets WHERE asset_code IN ({codes});
                "#,
            ),
        )
        .await?;

        Ok(())
    }
}