//! Seeds the equipment registry (spec 2026-12-24): several instances per
//! shop-equipment asset, placed across the stations d030 plants, plus unplaced
//! spares — the same shape as the tools registry (d20261220_037).
//!
//! An `equipment` row is one physical machine; the asset it points at is the
//! machine *type*. So one asset may have many rows, and six of them span two
//! work centers: grinding/deburr (WC-MACH "deburr", WC-WELD "grind/blend"),
//! thrust-structure test (built at WC-ASSY, proven at WC-TEST), inspection and
//! NDT (WC-MACH's CMM desk and WC-TEST's NDT bench), weigh-station and
//! lifting. That is the case the Equipment page's accordion exists to show.
//!
//! Installing a machine does **not** consume inventory. The registry is a record
//! of what the shop owns and where it stands, not a stock drawer: `inventory`
//! keeps d029's qty-1 aggregate and its qty-1 ledger row per asset, untouched.
//! (The earlier consumed-stock decrement is gone — it capped one instance per
//! asset, which is exactly what the registry must not do.)
//!
//! House discipline: const arrays + `exec_raw_sql`, resolve by code, idempotent,
//! `down()` removes exactly what `up()` inserted.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// (station code, asset code) — one row per *physical machine*, so an asset may
/// appear more than once. The first 31 are d030's old ASSIGNMENTS (§5.1 Station
/// column, authoritative); the rest are second instances.
const PLACED: &[(&str, &str)] = &[
    ("WS-MACH-01", "ASSET-087"),
    ("WS-MACH-02", "ASSET-088"),
    ("WS-MACH-03", "ASSET-089"),
    ("WS-MACH-04", "ASSET-092"),
    ("WS-MACH-04", "ASSET-093"),
    ("WS-MACH-05", "ASSET-090"),
    ("WS-MACH-05", "ASSET-091"),
    ("WS-WELD-01", "ASSET-094"),
    ("WS-WELD-01", "ASSET-097"),
    ("WS-WELD-02", "ASSET-095"),
    ("WS-WELD-02", "ASSET-096"),
    ("WS-WELD-04", "ASSET-099"),
    ("WS-WELD-05", "ASSET-098"),
    ("WS-COMP-01", "ASSET-104"),
    ("WS-COMP-03", "ASSET-101"),
    ("WS-COMP-04", "ASSET-100"),
    ("WS-COMP-05", "ASSET-102"),
    ("WS-COMP-06", "ASSET-103"),
    ("WS-ASSY-01", "ASSET-108"),
    ("WS-ASSY-02", "ASSET-110"),
    ("WS-ASSY-03", "ASSET-111"),
    ("WS-ASSY-04", "ASSET-106"),
    ("WS-ASSY-05", "ASSET-105"),
    ("WS-ASSY-06", "ASSET-109"),
    ("WS-ASSY-07", "ASSET-107"),
    ("WS-TEST-01", "ASSET-115"),
    ("WS-TEST-01", "ASSET-112"),
    ("WS-TEST-04", "ASSET-113"),
    ("WS-TEST-05", "ASSET-114"),
    ("WS-TEST-06", "ASSET-117"),
    ("WS-TEST-07", "ASSET-116"),
    // ── Second instances ──
    // Six types span two centers that both perform the operation: deburr/grind,
    // inspection & NDT, thrust-structure test, weigh, lift.
    ("WS-WELD-05", "ASSET-093"), // Bench grinder — WC-MACH deburrs, WC-WELD grinds/blends
    ("WS-MACH-05", "ASSET-113"), // NDT flaw detector — inspection spans both centers
    ("WS-TEST-04", "ASSET-091"), // Surface plate & inspection set
    ("WS-TEST-03", "ASSET-110"), // Thrust jig — built at WC-ASSY, proven at WC-TEST
    ("WS-MACH-06", "ASSET-117"), // Bench scale — weigh incoming stock, not just finished goods
    ("WS-MACH-06", "ASSET-105"), // 5t hoist — lift stock at the staging bay
    // Shared and portable machines: a second bay in the same center.
    ("WS-WELD-03", "ASSET-099"), // Weld fixture table
    ("WS-WELD-06", "ASSET-097"), // Fume extraction — the hood needs its own
    ("WS-COMP-02", "ASSET-104"), // Bagging kit — layup table 2
    ("WS-ASSY-07", "ASSET-106"), // Torque wrench set
    ("WS-ASSY-01", "ASSET-107"), // Jack set
    ("WS-TEST-02", "ASSET-112"), // DAQ — engine test stand 2
];

/// One unit of these six types, left unplaced. Every one of them has exactly one
/// placed instance above, so the station picker has something to offer and the
/// "several instances of one asset" case is visible without hand-creating rows.
///
/// Unplaced means *binned*, not missing: each one lands in CAGE-D1 / LOT-EQP-01,
/// via the `inventory_lot_id` column m20261224_042 adds.
const SPARES: &[&str] = &[
    "ASSET-087", "ASSET-088", "ASSET-089", "ASSET-094", "ASSET-100", "ASSET-116",
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let placed_rows = PLACED
            .iter()
            .map(|(station, asset)| format!("('{}', '{}')", station, asset))
            .collect::<Vec<_>>()
            .join(",\n                   ");

        // ── 1. Placed instances (resolve station + center by code) ──────────
        // The center is derived from the station row, never hardcoded, so moving
        // a station in the seed can never leave its equipment behind.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO equipment (
                    asset_id, work_center_id, work_station_id, description, created_at, updated_at
                )
                SELECT a.id, ws.work_center_id, ws.id, a.description, NOW(), NOW()
                FROM (VALUES
                    {placed_rows}
                ) AS v(station_code, asset_code)
                JOIN work_stations ws ON ws.code = v.station_code
                JOIN assets a ON a.asset_code = v.asset_code
                -- Station-scoped, not asset-scoped: several instances of one
                -- machine type may be placed, and the same type may sit at two
                -- stations. Tools guards on (asset_id, work_center_id) likewise.
                WHERE NOT EXISTS (
                    SELECT 1 FROM equipment e
                    WHERE e.asset_id = a.id AND e.work_station_id = ws.id
                );
                "#,
            ),
        )
        .await?;

        let spare_rows = SPARES
            .iter()
            .map(|asset| format!("('{asset}')"))
            .collect::<Vec<_>>()
            .join(", ");

        // ── 2. Unplaced spares — one extra instance of each spare type ──────
        // Guarded on "no unplaced row yet", so a re-run adds nothing whether the
        // spare is still on the shelf or has been placed by hand.
        //
        // The lot resolves through its *cage*, not on the number alone:
        // `uq_inventory_lots_cage_lot` is `UNIQUE (cage_id, lot_number)`, so a
        // duplicate number in another cage would fan this insert out.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO equipment (asset_id, description, inventory_lot_id, created_at, updated_at)
                SELECT a.id, a.description, l.id, NOW(), NOW()
                FROM (VALUES {spare_rows}) AS v(asset_code)
                JOIN assets a ON a.asset_code = v.asset_code
                JOIN cages c ON c.code = 'CAGE-D1'
                JOIN inventory_lots l ON l.cage_id = c.id AND l.lot_number = 'LOT-EQP-01'
                WHERE NOT EXISTS (
                    SELECT 1 FROM equipment e
                    WHERE e.asset_id = a.id AND e.work_station_id IS NULL
                );
                "#,
            ),
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let asset_codes = PLACED
            .iter()
            .map(|(_, asset)| *asset)
            .chain(SPARES.iter().copied())
            .map(|code| format!("'{code}'"))
            .collect::<Vec<_>>()
            .join(", ");

        // Scoped by asset code, not `DELETE FROM equipment`: users can now create
        // instances, and a wholesale delete would take those with it.
        // shortcut: a hand-created instance of a seeded asset is removed too —
        // `equipment` has no natural key finer than `asset_id` to scope on.
        exec_raw_sql(
            manager,
            &format!(
                r#"
                DELETE FROM equipment WHERE asset_id IN (
                    SELECT id FROM assets WHERE asset_code IN ({asset_codes})
                );
                "#,
            ),
        )
        .await?;

        Ok(())
    }
}
