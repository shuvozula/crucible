/// Seeds the cage catalog — the "d019" the cage-lots design doc's §9 reserved,
/// folded into the full-rocket dataset effort so the cage-lot numbers stay
/// coherent with the planted ledger.
///
/// Five cages + thirteen bins — **bins, not per-part trays**. A cage lot is a
/// physical container with no `asset_id` of its own (`inventory_lots` carries
/// only `cage_id` + `lot_number`), and `m20261214_024` dropped the unique index
/// on `inventory_items.inventory_lot_id`, so any number of lot records — for
/// *different part numbers* — may sit in one bin. The first cut of this seed
/// planted one tray per lot number the ledger carries (39 of them), which is
/// schema-legal but wasteful: a bin holding a single box of M6 bolts. The
/// 2026-12-14 "scale down the lots, several assets per lot" request supersedes
/// it, and `d20261214_025` now maps by **asset code** instead of joining on the
/// item's own lot number.
///
/// Lot numbers are unique across the **whole** catalog, not merely per cage.
/// `uq_inventory_lots_cage_lot` is `UNIQUE (cage_id, lot_number)`, so one number
/// in two cages is legal — but `d025`'s `MIN(lot.id)` tie-break would then
/// silently funnel every item to whichever cage got the lower id.
///
/// Idempotent: `ON CONFLICT DO NOTHING` on both tables, cages resolved by
/// code, lots by `(cage_id, lot_number)` — never hardcoded ids. `down()`
/// enumerates exactly the codes and pairs inserted; both helpers read the same
/// two consts, so the rollback grows with the catalog.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// `(code, name)` — five cages, grouped so everything in a cage belongs
/// together: A1 takes all structural stock (fasteners, sheet, bar), A2 the
/// ESD-controlled electronics, B1 the in-house engine's hardware plus the
/// big-ticket buys, C1 the compute and panel gear, D1 the machines that are not
/// standing at a station.
const CAGES: &[(&str, &str)] = &[
    ("CAGE-A1", "Structures — fasteners, sheet & bar stock"),
    ("CAGE-A2", "Avionics & electro-mechanical — ESD-controlled"),
    ("CAGE-B1", "Engine hardware & heavy structures"),
    ("CAGE-C1", "Compute, networking & panel control"),
    ("CAGE-D1", "Equipment staging — unplaced machines & tools"),
];

/// `(cage code, bin number)` — the thirteen bins. Each holds several part
/// numbers; the trailing comment lists the assets that land in it, which is
/// exactly what `d20261214_025`'s `BIN_MAP` mirrors (35 assets across the 12
/// stock bins — LOT-EQP-01 is not in that map, it holds machines, not ledger
/// rows). Grouped by cage: A1 ×4, A2 ×3, B1 ×3, C1 ×2, D1 ×1.
const CAGE_LOTS: &[(&str, &str)] = &[
    // ── CAGE-A1 — structures: fasteners, sheet & bar stock ──
    ("CAGE-A1", "LOT-FAST-01"),  // 022 Hex Bolt M6 · 023 Counterscrew M4 · 024 Stage Separation Nut · 026 Fairing Hinge Pin
    ("CAGE-A1", "LOT-FAST-02"),  // 025 Linear Bushing 8mm · 027 Titanium Fastener Kit
    ("CAGE-A1", "LOT-SHEET-01"), // 019 2024-T6 sheet · 021 304 Stainless Sheet · 083 2219 aluminium
    ("CAGE-A1", "LOT-BAR-01"),   // 020 6061 Aluminium Block · 085 Ti Grid Fin Stock · 084 Cryogenic Insulation

    // ── CAGE-A2 — avionics & electro-mechanical, ESD-controlled ──
    ("CAGE-A2", "LOT-ESD-01"),   // 030 STM32H7 boards ×3 · 037 Nucleo Board · 038 PCBA Bare Board
    ("CAGE-A2", "LOT-ESD-02"),   // 031 Proximity Sensor PZ-88 · 034 D-Sub Connector Pack · 035 Shielded Wire 22AWG
    ("CAGE-A2", "LOT-MECH-01"),  // 028 Servo Motor SM-220 · 032 Ruggedized Avionics Enclosure

    // ── CAGE-B1 — engine hardware & heavy structures ──
    ("CAGE-B1", "LOT-ENG-01"),   // 067 Gimbal Actuator · 068 Main Fuel Valve · 069 Main Oxidizer Valve · 070 Ignition System
    ("CAGE-B1", "LOT-ENG-02"),   // 086 Engine Mount Ring · 075 Plumbing Fittings · 076 Regen Cooling Tubing
    ("CAGE-B1", "LOT-HVY-01"),   // 047 Mainframe Z1 · 042 Linear Rail Set LR-450 · 050 Fairing Hinge Bracket (the make item)

    // ── CAGE-C1 — compute, networking & panel control ──
    ("CAGE-C1", "LOT-IT-01"),    // 045 Rack Server 2U · 039 24-Port Network Switch
    ("CAGE-C1", "LOT-PANEL-01"), // 040 Industrial Floor PC (HMI) · 041 Industrial PLC · 043 E-Stop Button Module

    // ── CAGE-D1 — staging: what is not standing at a station ──
    // Equipment/tool *instances*, binned by `equipment.inventory_lot_id` /
    // `tools.inventory_lot_id` (m20261224_042). No `inventory_items` row points
    // here: d041's six unplaced spares do.
    ("CAGE-D1", "LOT-EQP-01"),   // d041's unplaced spares — 087 · 088 · 089 · 094 · 100 · 116
];

fn cage_values() -> String {
    CAGES
        .iter()
        .map(|(code, name)| format!("('{}', '{}')", code, name))
        .collect::<Vec<_>>()
        .join(", ")
}

fn lot_values() -> String {
    CAGE_LOTS
        .iter()
        .map(|(code, lot)| format!("('{}', '{}')", code, lot))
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
                INSERT INTO cages (code, name)
                VALUES {cages}
                ON CONFLICT (code) DO NOTHING;

                INSERT INTO inventory_lots (cage_id, lot_number, created_at, updated_at)
                SELECT c.id, v.lot_number, NOW(), NOW()
                FROM (VALUES {lots}) AS v(cage_code, lot_number)
                JOIN cages c ON c.code = v.cage_code
                ON CONFLICT (cage_id, lot_number) DO NOTHING;
                "#,
                cages = cage_values(),
                lots = lot_values(),
            ),
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Lots first, then the cages — the FK cascades, but the seed
        // discipline is to enumerate exactly what `up()` inserted.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                DELETE FROM inventory_lots il
                USING cages c
                WHERE il.cage_id = c.id
                  AND (c.code, il.lot_number) IN (VALUES {lots});

                DELETE FROM cages WHERE code IN ({codes});
                "#,
                lots = lot_values(),
                codes = CAGES
                    .iter()
                    .map(|(code, _)| format!("'{}'", code))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        )
        .await?;

        Ok(())
    }
}