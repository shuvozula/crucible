/// Seeds one inventory row per asset, with on-hand counts derived from the
/// rocket-factory BOM tree planted by `d20261208_015_seed_rocket_factory`.
///
/// Inventory:Assets is 1:1 (`uq_inventory_asset_id`), so every asset gets a row.
/// Most read 0 — the counts below are the exception, and they exist so the seed
/// tells a coherent story rather than an arbitrary one:
///
/// **The rule.** On-hand covers the material requirement to build *one Rocket
/// Upper Stage and one Factory Floor Control Station*, with margin on
/// fasteners/consumables and none on big-ticket one-offs (a $6.5k server is not
/// bought "in case"). Derived by exploding `BOM_ITEMS` in d015:
///
/// * 2024-T6 sheet: 2 per Fairing Assembly + 2 per Interstage Stringer × 8
///   stringers = 18 → stocked 24.
/// * Hex Bolt M6: 12 packs per Fairing Hinge Bracket × 4 brackets = 48 → 60.
/// * Counterscrew M4: 24 packs × 8 stringers = 192 → 240.
/// * Stage Separation Nut: 16 (ring) + 24 (upper stage, direct) = 40 → 48.
/// * STM32F4 PCBA: 5 per Compute Node × 2 nodes = 10 → 12.
///
/// **Unpriced ⇒ 0 on hand.** The five assets whose `unit_cost` is NULL in d015
/// ("purchase not yet finalized") get zero, because you cannot have received a
/// purchase that was never finalized. That is derivable from the existing seed,
/// not invented — and it means the shop can fulfil the two sub-assemblies whose
/// parts are all priced (Fairing Hinge Bracket, Fairing Assembly) and shows a
/// material shortage on the rest. A future Work Order gets to exercise both
/// paths. Change the `ELSE 0` arm to stock them if you'd rather everything were
/// buildable.
///
/// **Exactly one make asset carries stock: ASSET-050 Fairing Hinge Bracket = 6.**
/// It is the shallowest sub-assembly in the tree (3 purchased children, nothing
/// beneath it) and the Fairing Assembly demands 4, so 6 covers one fairing plus
/// spares. The other nine make assets read 0: built to order, not stocked.
///
/// **Every stocked asset is lot-controlled.** `inventory_items` is seeded for
/// all 25 assets in `STOCKED` — 28 lots — and per asset the lots sum exactly to
/// the aggregate quantity above, so the two tables never disagree about the
/// shelf. The zero-stock assets get no lots: there is nothing to account for.
///
/// `quantity_allocated` seeds to 0 everywhere — nothing writes reservations
/// until a Work Order exists, and a seeded commitment would be a fake one. No
/// lot carries `expiration_date`, because the only shelf-life material in d015
/// (structural epoxy adhesive film) is unpriced and therefore at zero stock;
/// nor `parent_work_order_id`, because d015 seeds no work orders to point at.
///
/// Runs after d015, which is what inserts the assets these rows count.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// The 39 assets d015 inserts. Enumerated, not range-scoped, for the same reason
/// d015 enumerates them: a hand-entered asset must never fall inside a rollback.
const SEEDED_ASSET_CODES: &str = "'ASSET-019', 'ASSET-020', 'ASSET-021', 'ASSET-022', 'ASSET-023', \
     'ASSET-024', 'ASSET-025', 'ASSET-026', 'ASSET-027', 'ASSET-028', 'ASSET-029', 'ASSET-030', \
     'ASSET-031', 'ASSET-032', 'ASSET-033', 'ASSET-034', 'ASSET-035', 'ASSET-036', 'ASSET-037', \
     'ASSET-038', 'ASSET-039', 'ASSET-040', 'ASSET-041', 'ASSET-042', 'ASSET-043', 'ASSET-044', \
     'ASSET-045', 'ASSET-046', 'ASSET-047', 'ASSET-048', 'ASSET-049', 'ASSET-050', 'ASSET-051', \
     'ASSET-052', 'ASSET-053', 'ASSET-054', 'ASSET-055', 'ASSET-056', 'ASSET-057'";

/// (asset code, on-hand quantity) — only the non-zero rows. Everything else
/// falls through to `ELSE 0`, which is where the five unpriced parts land.
const STOCKED: &[(&str, i32)] = &[
    ("ASSET-019", 24),  // 2024-T6 Aluminium Sheet — 18 needed, sheet stock
    ("ASSET-020", 6),   // 6061 Aluminium Block — 4 needed
    ("ASSET-021", 6),   // 304 Stainless Sheet — 4 KG needed, bulk
    ("ASSET-022", 60),  // Hex Bolt M6 — 48 packs needed
    ("ASSET-023", 240), // Counterscrew M4 — 192 packs needed
    ("ASSET-024", 48),  // Stage Separation Nut — 40 needed
    ("ASSET-025", 12),  // Linear Bushing 8mm — 8 needed
    ("ASSET-026", 8),   // Fairing Hinge Pin — 8 needed, exact
    ("ASSET-027", 2),   // Titanium Fastener Kit — 2 needed, exact
    ("ASSET-028", 2),   // Servo Motor SM-220 — 2 needed, exact
    ("ASSET-030", 3),   // STM32H743 Avionics Board — 2 needed + 1 spare
    ("ASSET-031", 4),   // Proximity Sensor PZ-88 — 4 needed, exact
    ("ASSET-032", 1),   // Ruggedized Avionics Enclosure — 1 needed, exact
    ("ASSET-034", 8),   // D-Sub Connector Pack — 6 needed
    ("ASSET-035", 300), // Shielded Wire 22AWG — 250 FT needed, bulk
    ("ASSET-037", 8),   // STM32H7 Nucleo Board — 6 needed
    ("ASSET-038", 12),  // STM32F4 PCBA Bare Board — 10 needed
    ("ASSET-039", 1),   // 24-Port Network Switch — 1 needed, exact
    ("ASSET-040", 2),   // Industrial Floor PC (HMI) — 2 needed, exact
    ("ASSET-041", 1),   // Industrial PLC Controller — 1 needed, exact
    ("ASSET-042", 2),   // Linear Rail Set LR-450 — 2 needed, exact
    ("ASSET-043", 5),   // E-Stop Button Module — 4 needed
    ("ASSET-045", 2),   // Rack Server 2U — 2 needed, exact
    ("ASSET-047", 1),   // Mainframe Z1 — stand-alone, no BOM, on the floor
    ("ASSET-050", 6),   // Fairing Hinge Bracket — the one stocked MAKE sub-assembly
];

/// One seeded lot. Mirrors `SeedAsset` in `m20240101_001`: a named struct
/// rather than a seven-field tuple, because four of the fields are optional and
/// a tuple position tells a reader nothing.
struct SeededLot {
    asset_code: &'static str,
    quantity: i32,
    license_plate: Option<&'static str>,
    lot_number: Option<&'static str>,
    serial_number: Option<&'static str>,
    supplier_lot_number: Option<&'static str>,
    /// How long ago the lot was produced or received. Drives `manufacture_date`
    /// and, being untouched since, `created_at`/`updated_at` too.
    age_days: i32,
}

/// One lot per stocked asset, except where the story needs more: 019 → 12+12 =
/// 24 (two sheet deliveries), 030 → 1+1+1 = 3 (three serialized boards sharing
/// one lot). Every asset's lots sum to its `STOCKED` quantity.
///
/// ASSET-030 is the serial-number case — three boards sharing one lot, each
/// with its own serial and ESD tray. ASSET-050 is the make case: it has a lot
/// and a plate but no *supplier* lot, because the shop built it.
const SEEDED_LOTS: &[SeededLot] = &[
    SeededLot { asset_code: "ASSET-019", quantity: 12, license_plate: Some("PLT-24T6-A113"), lot_number: Some("LOT-24T6-2401"), serial_number: None, supplier_lot_number: Some("RM-24T6-8842"), age_days: 60 },
    SeededLot { asset_code: "ASSET-019", quantity: 12, license_plate: Some("PLT-24T6-A114"), lot_number: Some("LOT-24T6-2402"), serial_number: None, supplier_lot_number: Some("RM-24T6-8907"), age_days: 45 },
    SeededLot { asset_code: "ASSET-020", quantity: 6, license_plate: Some("PLT-6061-0031"), lot_number: Some("LOT-6061-3101"), serial_number: None, supplier_lot_number: Some("RM-6061-7714"), age_days: 75 },
    SeededLot { asset_code: "ASSET-021", quantity: 6, license_plate: Some("PLT-304S-0018"), lot_number: Some("LOT-304S-2802"), serial_number: None, supplier_lot_number: Some("RM-304S-8890"), age_days: 70 },
    SeededLot { asset_code: "ASSET-022", quantity: 60, license_plate: Some("BIN-M6-0042"), lot_number: Some("LOT-M6-1188"), serial_number: None, supplier_lot_number: Some("HW-M6-55310"), age_days: 90 },
    SeededLot { asset_code: "ASSET-023", quantity: 240, license_plate: Some("BIN-M4-0043"), lot_number: Some("LOT-M4-1189"), serial_number: None, supplier_lot_number: Some("HW-M4-55311"), age_days: 88 },
    SeededLot { asset_code: "ASSET-024", quantity: 48, license_plate: Some("BIN-SSN-0012"), lot_number: Some("LOT-SSN-0921"), serial_number: None, supplier_lot_number: Some("HW-SSN-4102"), age_days: 85 },
    SeededLot { asset_code: "ASSET-025", quantity: 12, license_plate: Some("BIN-LB8-0007"), lot_number: Some("LOT-LB8-0455"), serial_number: None, supplier_lot_number: Some("HW-LB8-2210"), age_days: 65 },
    SeededLot { asset_code: "ASSET-026", quantity: 8, license_plate: Some("BIN-FHP-0004"), lot_number: Some("LOT-FHP-0117"), serial_number: None, supplier_lot_number: Some("HW-FHP-3308"), age_days: 55 },
    SeededLot { asset_code: "ASSET-027", quantity: 2, license_plate: Some("PLT-TFK-0009"), lot_number: Some("LOT-TFK-0072"), serial_number: None, supplier_lot_number: Some("HW-TFK-6641"), age_days: 50 },
    SeededLot { asset_code: "ASSET-028", quantity: 2, license_plate: Some("PLT-SM2-0015"), lot_number: Some("LOT-SM2-0233"), serial_number: None, supplier_lot_number: Some("EL-SM2-9014"), age_days: 40 },
    SeededLot { asset_code: "ASSET-030", quantity: 1, license_plate: Some("ESD-TRAY-007"), lot_number: Some("LOT-STM32H7-331"), serial_number: Some("SN-STM32H7-0001"), supplier_lot_number: Some("EL-STM32H7-2291"), age_days: 30 },
    SeededLot { asset_code: "ASSET-030", quantity: 1, license_plate: Some("ESD-TRAY-008"), lot_number: Some("LOT-STM32H7-331"), serial_number: Some("SN-STM32H7-0002"), supplier_lot_number: Some("EL-STM32H7-2291"), age_days: 30 },
    SeededLot { asset_code: "ASSET-030", quantity: 1, license_plate: Some("ESD-TRAY-009"), lot_number: Some("LOT-STM32H7-331"), serial_number: Some("SN-STM32H7-0003"), supplier_lot_number: Some("EL-STM32H7-2291"), age_days: 30 },
    SeededLot { asset_code: "ASSET-031", quantity: 4, license_plate: Some("BIN-PZ8-0022"), lot_number: Some("LOT-PZ8-0518"), serial_number: None, supplier_lot_number: Some("EL-PZ8-7723"), age_days: 42 },
    SeededLot { asset_code: "ASSET-032", quantity: 1, license_plate: Some("PLT-RAE-0003"), lot_number: Some("LOT-RAE-0044"), serial_number: None, supplier_lot_number: Some("HW-RAE-5150"), age_days: 35 },
    SeededLot { asset_code: "ASSET-034", quantity: 8, license_plate: Some("BIN-DSUB-0011"), lot_number: Some("LOT-DSUB-0629"), serial_number: None, supplier_lot_number: Some("EL-DSUB-8834"), age_days: 38 },
    SeededLot { asset_code: "ASSET-035", quantity: 300, license_plate: Some("REEL-W22-0006"), lot_number: Some("LOT-W22-1408"), serial_number: None, supplier_lot_number: Some("RM-W22-2261"), age_days: 58 },
    SeededLot { asset_code: "ASSET-037", quantity: 8, license_plate: Some("ESD-TRAY-010"), lot_number: Some("LOT-NUC-0342"), serial_number: None, supplier_lot_number: Some("EL-NUC-6675"), age_days: 28 },
    SeededLot { asset_code: "ASSET-038", quantity: 12, license_plate: Some("ESD-TRAY-011"), lot_number: Some("LOT-PCBA-0517"), serial_number: None, supplier_lot_number: Some("EL-PCBA-4409"), age_days: 25 },
    SeededLot { asset_code: "ASSET-039", quantity: 1, license_plate: Some("PLT-NET-0002"), lot_number: Some("LOT-NET-0088"), serial_number: None, supplier_lot_number: Some("EL-NET-1194"), age_days: 20 },
    SeededLot { asset_code: "ASSET-040", quantity: 2, license_plate: Some("PLT-HMI-0005"), lot_number: Some("LOT-HMI-0121"), serial_number: None, supplier_lot_number: Some("EL-HMI-3327"), age_days: 22 },
    SeededLot { asset_code: "ASSET-041", quantity: 1, license_plate: Some("PLT-PLC-0007"), lot_number: Some("LOT-PLC-0093"), serial_number: None, supplier_lot_number: Some("EL-PLC-5518"), age_days: 24 },
    SeededLot { asset_code: "ASSET-042", quantity: 2, license_plate: Some("PLT-LR4-0013"), lot_number: Some("LOT-LR4-0276"), serial_number: None, supplier_lot_number: Some("HW-LR4-7742"), age_days: 60 },
    SeededLot { asset_code: "ASSET-043", quantity: 5, license_plate: Some("BIN-ESTP-0019"), lot_number: Some("LOT-ESTP-0334"), serial_number: None, supplier_lot_number: Some("EL-ESTP-9926"), age_days: 44 },
    SeededLot { asset_code: "ASSET-045", quantity: 2, license_plate: Some("PLT-SRV-0004"), lot_number: Some("LOT-SRV-0057"), serial_number: None, supplier_lot_number: Some("EL-SRV-8163"), age_days: 18 },
    SeededLot { asset_code: "ASSET-047", quantity: 1, license_plate: Some("PLT-MZ1-0001"), lot_number: Some("LOT-MZ1-0002"), serial_number: None, supplier_lot_number: Some("EL-MZ1-0003"), age_days: 120 },
    SeededLot { asset_code: "ASSET-050", quantity: 6, license_plate: Some("PLT-FHB-0021"), lot_number: Some("LOT-FHB-0007"), serial_number: None, supplier_lot_number: None, age_days: 14 },
];

/// Quotes a nullable seed string as SQL, or `NULL`.
fn sql_str(v: Option<&'static str>) -> String {
    match v {
        Some(s) => format!("'{s}'"),
        None => "NULL".to_string(),
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // One statement: a row for every asset, with the stocked counts inlined.
        // Idempotent on re-run via the UNIQUE constraint being *not* violated —
        // ON CONFLICT DO NOTHING keeps a second pass a no-op.
        let cases = STOCKED
            .iter()
            .map(|(code, qty)| format!("WHEN '{code}' THEN {qty}"))
            .collect::<Vec<_>>()
            .join("\n                    ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO inventory (asset_id, quantity, updated_at)
                SELECT id,
                    CASE asset_code
                    {cases}
                    ELSE 0
                    END,
                    NOW()
                FROM assets
                ON CONFLICT (asset_id) DO NOTHING;
                "#,
            ),
        )
        .await?;

        // Lots, resolved by asset code rather than by hardcoded id — the same
        // discipline d015 and d20250602_005 use, so the seed does not depend on
        // what autoincrement happened to hand out.
        let lot_rows = SEEDED_LOTS
            .iter()
            .map(|l| {
                format!(
                    "('{code}', {qty}, {lpn}, {lot}, {ser}, {sup}, NOW() - INTERVAL '{days} days')",
                    code = l.asset_code,
                    qty = l.quantity,
                    lpn = sql_str(l.license_plate),
                    lot = sql_str(l.lot_number),
                    ser = sql_str(l.serial_number),
                    sup = sql_str(l.supplier_lot_number),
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
                SELECT a.id, v.qty, v.lpn, v.lot_no, v.ser_no, v.sup_lot, v.mfg_at, v.mfg_at, v.mfg_at
                FROM (VALUES
                    {lot_rows}
                ) AS v(asset_code, qty, lpn, lot_no, ser_no, sup_lot, mfg_at)
                JOIN assets a ON a.asset_code = v.asset_code
                ON CONFLICT DO NOTHING;
                "#,
            ),
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Lots before the aggregate. Both are scoped to the same enumerated
        // codes, for the reason d015 gives: a hand-entered asset must never
        // fall inside a rollback.
        exec_raw_sql(
            manager,
            &format!(
                "DELETE FROM inventory_items WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ({SEEDED_ASSET_CODES}));"
            ),
        )
        .await?;
        exec_raw_sql(
            manager,
            &format!(
                "DELETE FROM inventory WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ({SEEDED_ASSET_CODES}));"
            ),
        )
        .await?;

        Ok(())
    }
}