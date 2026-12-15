/// Assigns every seeded lot record to its cage lot.
///
/// **Mapped by asset code, not by lot number.** A cage lot is a physical bin
/// with no `asset_id` of its own (`inventory_lots` carries only `cage_id` +
/// `lot_number`), and `m20261214_024` dropped the unique index on
/// `inventory_items.inventory_lot_id`, so one bin holds several part numbers —
/// twelve bins across four cages for the 35 stocked assets. The item's own
/// `lot_number` is the *vendor's* batch number, one per receipt, so it cannot be
/// the join key for a shared bin; `BIN_MAP` below is the asset → bin table that
/// mirrors `d20261213_022`'s `CAGE_LOTS`.
///
/// An asset's several receipts all land in the one bin its part belongs to:
/// ASSET-019/022/024/028 ×2 each and ASSET-030 ×3 (the serialized boards) share
/// a bin. `MIN(lot.id)` stays as the deterministic tie-break for a number that
/// exists in two cages — legal, because `uq_inventory_lots_cage_lot` is per-cage.
///
/// Nothing here reads `inventory_items.lot_number`, so the "must run before
/// `m20261214_026` drops that column" constraint the first cut carried is gone;
/// the `Migrator` order is unchanged anyway. Idempotent: a re-run converges on
/// the same assignments. Quantities are untouched, so the per-asset "lots sum to
/// on-hand" seed floor is unaffected.
///
/// ASSET-050 (the shop-built Fairing Hinge Bracket) carries no
/// `supplier_lot_number` but is mapped like the rest — this seed places stock,
/// not procurement type.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// `(asset code, bin number)` — every stocked asset lands in one bin, matching
/// `d20261213_022`'s `CAGE_LOTS` one-for-one (35 assets, 12 bins). Keyed by
/// asset rather than by the item's lot number because a bin holds several part
/// numbers; the seeded-floor test asserts the two stay in sync.
const BIN_MAP: &[(&str, &str)] = &[
    // ── CAGE-A1 — structures: fasteners, sheet & bar stock ──
    ("ASSET-019", "LOT-SHEET-01"), // 2024-T6 sheet (×2 receipts)
    ("ASSET-021", "LOT-SHEET-01"), // 304 Stainless Sheet
    ("ASSET-083", "LOT-SHEET-01"), // 2219 aluminium — tank dome & barrel
    ("ASSET-020", "LOT-BAR-01"),   // 6061 Aluminium Block
    ("ASSET-084", "LOT-BAR-01"),   // Cryogenic Insulation
    ("ASSET-085", "LOT-BAR-01"),   // Titanium Grid Fin Stock
    ("ASSET-022", "LOT-FAST-01"),  // Hex Bolt M6 (×2 receipts)
    ("ASSET-023", "LOT-FAST-01"),  // Counterscrew M4
    ("ASSET-024", "LOT-FAST-01"),  // Stage Separation Nut (×2 receipts)
    ("ASSET-026", "LOT-FAST-01"),  // Fairing Hinge Pin
    ("ASSET-025", "LOT-FAST-02"),  // Linear Bushing 8mm
    ("ASSET-027", "LOT-FAST-02"),  // Titanium Fastener Kit

    // ── CAGE-A2 — avionics & electro-mechanical, ESD-controlled ──
    ("ASSET-030", "LOT-ESD-01"),   // STM32H7 boards (×3 serialized units)
    ("ASSET-037", "LOT-ESD-01"),   // STM32H7 Nucleo Board
    ("ASSET-038", "LOT-ESD-01"),   // STM32F4 PCBA Bare Board
    ("ASSET-031", "LOT-ESD-02"),   // Proximity Sensor PZ-88
    ("ASSET-034", "LOT-ESD-02"),   // D-Sub Connector Pack
    ("ASSET-035", "LOT-ESD-02"),   // Shielded Wire 22AWG
    ("ASSET-028", "LOT-MECH-01"),  // Servo Motor SM-220 (×2 receipts)
    ("ASSET-032", "LOT-MECH-01"),  // Ruggedized Avionics Enclosure

    // ── CAGE-B1 — engine hardware & heavy structures ──
    ("ASSET-067", "LOT-ENG-01"),   // Gimbal Actuator
    ("ASSET-068", "LOT-ENG-01"),   // Main Fuel Valve
    ("ASSET-069", "LOT-ENG-01"),   // Main Oxidizer Valve
    ("ASSET-070", "LOT-ENG-01"),   // Ignition System
    ("ASSET-075", "LOT-ENG-02"),   // Plumbing Fittings
    ("ASSET-076", "LOT-ENG-02"),   // Regen Cooling Tubing
    ("ASSET-086", "LOT-ENG-02"),   // Engine Mount Ring
    ("ASSET-042", "LOT-HVY-01"),   // Linear Rail Set LR-450
    ("ASSET-047", "LOT-HVY-01"),   // Mainframe Z1
    ("ASSET-050", "LOT-HVY-01"),   // Fairing Hinge Bracket — the make item

    // ── CAGE-C1 — compute, networking & panel control ──
    ("ASSET-039", "LOT-IT-01"),    // 24-Port Network Switch
    ("ASSET-045", "LOT-IT-01"),    // Rack Server 2U
    ("ASSET-040", "LOT-PANEL-01"), // Industrial Floor PC (HMI)
    ("ASSET-041", "LOT-PANEL-01"), // Industrial PLC Controller
    ("ASSET-043", "LOT-PANEL-01"), // E-Stop Button Module
];

/// The `BIN_MAP` rows as a SQL `VALUES` list, aliased `(asset_code, lot_number)`.
fn bin_map_values() -> String {
    BIN_MAP
        .iter()
        .map(|(asset, lot)| format!("('{}', '{}')", asset, lot))
        .collect::<Vec<_>>()
        .join(", ")
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        exec_raw_sql(
            manager,
            &format!(
                r#"
                UPDATE inventory_items ii
                SET inventory_lot_id = sub.lot_id
                FROM (
                    SELECT item.id AS item_id, MIN(lot.id) AS lot_id
                    FROM inventory_items item
                    JOIN assets a ON a.id = item.asset_id
                    JOIN (VALUES {map}) AS m(asset_code, lot_number)
                      ON m.asset_code = a.asset_code
                    JOIN inventory_lots lot ON lot.lot_number = m.lot_number
                    GROUP BY item.id
                ) sub
                WHERE ii.id = sub.item_id;
                "#,
                map = bin_map_values(),
            ),
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Inverse of `up()`: unassign exactly the rows this migration placed —
        // the asset is in the map *and* currently points at the mapped bin, so a
        // record the user moved to a different bin by hand survives the
        // rollback.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                UPDATE inventory_items ii
                SET inventory_lot_id = NULL
                FROM (
                    SELECT item.id AS item_id
                    FROM inventory_items item
                    JOIN assets a ON a.id = item.asset_id
                    JOIN (VALUES {map}) AS m(asset_code, lot_number)
                      ON m.asset_code = a.asset_code
                    JOIN inventory_lots lot
                      ON lot.id = item.inventory_lot_id
                     AND lot.lot_number = m.lot_number
                ) sub
                WHERE ii.id = sub.item_id;
                "#,
                map = bin_map_values(),
            ),
        )
        .await?;
        Ok(())
    }
}