//! Seeds the 5 work centers, 32 work stations and 31 equipment assignments (spec §5.2).
//!
//! Centers are inserted `WHERE NOT EXISTS` by code (the table has no unique
//! constraint); stations `ON CONFLICT (code) DO NOTHING` (code is UNIQUE from m028);
//! assignments via a `(station code, asset code)` VALUES-join `ON CONFLICT DO NOTHING`
//! (UNIQUE pair). Station footprints are seeded as polygon shapes on aligned
//! grids (round-3 fix 2026-12-18: ≥40px wall margins, clear of the polygon
//! notches; round-4.5: `work_stations.shape` geometry — WC-WELD rows tightened
//! to reopen a 160×100 free-spot lane), and the seeded assignments consume the
//! equipment's aggregate inventory quantity (note 2026-12-18: installed
//! equipment is off the shelf).
//!
//! Note: §5.2's Equipment column shows "—" for WS-COMP-05 and WS-ASSY-07, but §5.1
//! assigns ASSET-102 → WS-COMP-05 and ASSET-107 → WS-ASSY-07 (and §8/§5.4 require 31
//! assignments). §5.1's Station column is treated as authoritative here — 31 rows.
//!
//! House discipline: const arrays + `exec_raw_sql`, resolve by code, idempotent,
//! `down()` enumerates exactly what was inserted.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// (code, name, description, location, capacity, shape ring `[[x,y],…]`) — the
/// §5.2 centers. Descriptions are one line each; WC-MACH's is the spec's example,
/// the rest follow. The ring literals are wrapped in closed GeoJSON for
/// `ST_GeomFromGeoJSON` — the column is `work_centers.shape geometry(Polygon, 0)`
/// (round 4; renamed from `polygon` in round 4.5).
const CENTERS: &[(&str, &str, &str, &str, i32, &str)] = &[
    (
        "WC-MACH",
        "Machining & Structures",
        "CNC milling, turning, CMM inspection and deburr for structural parts",
        "Building 1 — South Shop",
        10,
        "[[0,0],[1000,0],[1000,350],[450,350],[450,700],[0,700]]",
    ),
    (
        "WC-WELD",
        "Welding & Metal Fab",
        "TIG and MIG welding, fixture work, and grind/blend for metal structures",
        "Building 1 — North Shop",
        8,
        "[[0,0],[900,0],[900,550],[0,550]]",
    ),
    (
        "WC-COMP",
        "Composite Layup & Cure",
        "Composite layup, vacuum infusion and autoclave cure for stringers and skins",
        "Building 2 — East Wing",
        6,
        "[[0,0],[250,0],[250,400],[650,400],[650,0],[900,0],[900,700],[0,700]]",
    ),
    (
        "WC-ASSY",
        "Engine & Stage Assembly",
        "Engine, thrust-structure and stage assembly in the clean bay",
        "Building 2 — Clean Bay",
        12,
        "[[0,0],[1000,0],[1000,300],[650,300],[650,750],[350,750],[350,300],[0,300]]",
    ),
    (
        "WC-TEST",
        "Test & QA",
        "Engine, structural and environmental test plus NDT and weigh-station QA",
        "Building 3 — Test Cell",
        9,
        "[[200,0],[600,0],[800,350],[600,700],[200,700],[0,350]]",
    ),
];

/// (center_code, code, name, kind, x, y, width, height) — the §5.2 stations,
/// seeded as rectangular footprint rings into `work_stations.shape` (round 4.5:
/// stations are polygons, not pos/size columns). Round-3 fix (2026-12-18):
/// regridded into aligned rows per center with ≥40px wall margins and clear of
/// the polygon notches (screenshot: stations sat on corners and walls).
/// Round-4.5 fix: WC-WELD rows tightened to 160px tall (y 40 / 320) — the old
/// 170px rows left no 160×100 free spot anywhere on the floor.
const STATIONS: &[(&str, &str, &str, &str, i32, i32, i32, i32)] = &[
    ("WC-MACH", "WS-MACH-01", "CNC Mill Bay", "machine", 40, 40, 200, 150),
    ("WC-MACH", "WS-MACH-02", "CNC Lathe Bay", "machine", 280, 40, 200, 150),
    ("WC-MACH", "WS-MACH-03", "Manual Mill Station", "machine", 520, 40, 200, 150),
    ("WC-MACH", "WS-MACH-04", "Deburr & Wash Bench", "bench", 760, 40, 200, 150),
    ("WC-MACH", "WS-MACH-05", "CMM Inspection Desk", "desk", 40, 430, 160, 150),
    ("WC-MACH", "WS-MACH-06", "Stock Staging", "table", 240, 430, 160, 150),
    ("WC-WELD", "WS-WELD-01", "Weld Cell 1", "machine", 40, 40, 240, 160),
    ("WC-WELD", "WS-WELD-02", "Weld Cell 2", "machine", 330, 40, 240, 160),
    ("WC-WELD", "WS-WELD-03", "Weld Table", "table", 620, 40, 240, 160),
    ("WC-WELD", "WS-WELD-04", "Fixture Bench", "bench", 40, 320, 240, 160),
    ("WC-WELD", "WS-WELD-05", "Grinding Bay", "bench", 330, 320, 240, 160),
    ("WC-WELD", "WS-WELD-06", "Fume Hood Station", "hood", 620, 320, 240, 160),
    ("WC-COMP", "WS-COMP-01", "Layup Table 1", "table", 40, 60, 170, 170),
    ("WC-COMP", "WS-COMP-02", "Layup Table 2", "table", 40, 300, 170, 170),
    ("WC-COMP", "WS-COMP-03", "Vacuum Infusion Bench", "bench", 690, 60, 170, 170),
    ("WC-COMP", "WS-COMP-04", "Autoclave Area", "machine", 690, 300, 170, 170),
    ("WC-COMP", "WS-COMP-05", "Cure Oven", "machine", 290, 470, 140, 160),
    ("WC-COMP", "WS-COMP-06", "Trim Bay", "bench", 470, 470, 140, 160),
    ("WC-ASSY", "WS-ASSY-01", "Engine Assembly Stand", "stand", 40, 60, 200, 170),
    ("WC-ASSY", "WS-ASSY-02", "Thrust Structure Jig", "stand", 280, 60, 200, 170),
    ("WC-ASSY", "WS-ASSY-03", "Gimbal Test Position", "stand", 520, 60, 200, 170),
    ("WC-ASSY", "WS-ASSY-04", "Torque Station", "bench", 760, 60, 200, 170),
    ("WC-ASSY", "WS-ASSY-05", "Hoist/Crane Bay", "machine", 390, 345, 220, 100),
    ("WC-ASSY", "WS-ASSY-06", "Clean Bench", "bench", 390, 475, 220, 100),
    ("WC-ASSY", "WS-ASSY-07", "Stage Mate Table", "table", 390, 605, 220, 100),
    ("WC-TEST", "WS-TEST-01", "Engine Test Stand 1", "stand", 180, 60, 200, 120),
    ("WC-TEST", "WS-TEST-02", "Engine Test Stand 2", "stand", 420, 60, 200, 120),
    ("WC-TEST", "WS-TEST-03", "Structural Test Rig", "stand", 60, 260, 200, 120),
    ("WC-TEST", "WS-TEST-04", "NDT Bench", "bench", 300, 260, 200, 120),
    ("WC-TEST", "WS-TEST-05", "Avionics Test Bench", "bench", 540, 260, 200, 120),
    ("WC-TEST", "WS-TEST-06", "Weigh Station", "desk", 180, 460, 200, 120),
    ("WC-TEST", "WS-TEST-07", "Environmental Soak Bay", "machine", 420, 460, 200, 120),
];

/// (station_code, asset_code) — the 31 assignments (§5.1 Station column, authoritative).
const ASSIGNMENTS: &[(&str, &str)] = &[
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
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // ── 1. Centers ─────────────────────────────────────────────────────
        let center_rows = CENTERS
            .iter()
            .map(|(code, name, desc, loc, cap, poly)| {
                let ring: Vec<[i32; 2]> = serde_json::from_str(poly).expect("polygon ring literal");
                let geo = crate::geometry::polygon_geojson(&ring);
                format!("('{}', '{}', '{}', '{}', {cap}, '{geo}')", code, name, desc, loc)
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                -- ST_SetSRID(..., 0): ST_GeomFromGeoJSON assumes WGS84; the shape columns are SRID 0 (canvas px).
                INSERT INTO work_centers (
                    code, name, description, location, capacity, is_active, shape, created_at, updated_at
                )
                SELECT v.code, v.name, v.description, v.location, v.capacity, TRUE, ST_SetSRID(ST_GeomFromGeoJSON(v.geo), 0), NOW(), NOW()
                FROM (VALUES
                    {center_rows}
                ) AS v(code, name, description, location, capacity, geo)
                WHERE NOT EXISTS (
                    SELECT 1 FROM work_centers wc WHERE wc.code = v.code
                );
                "#,
            ),
        )
        .await?;

        // ── 2. Stations (resolve the center by code) ───────────────────────
        let station_rows = STATIONS
            .iter()
            .map(|(center, code, name, kind, x, y, w, h)| {
                let ring = [[*x, *y], [*x + *w, *y], [*x + *w, *y + *h], [*x, *y + *h]];
                let geo = crate::geometry::polygon_geojson(&ring);
                format!("('{}', '{}', '{}', '{}', '{geo}')", center, code, name, kind)
            })
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO work_stations (
                    work_center_id, code, name, kind, shape, is_active, created_at, updated_at
                )
                SELECT wc.id, v.code, v.name, v.kind, ST_SetSRID(ST_GeomFromGeoJSON(v.geo), 0), TRUE, NOW(), NOW()
                FROM (VALUES
                    {station_rows}
                ) AS v(center_code, code, name, kind, geo)
                JOIN work_centers wc ON wc.code = v.center_code
                ON CONFLICT (code) DO NOTHING;
                "#,
            ),
        )
        .await?;

        // ── 3. Equipment assignments (station code × asset code) ───────────
        let assign_rows = ASSIGNMENTS
            .iter()
            .map(|(station, asset)| format!("('{}', '{}')", station, asset))
            .collect::<Vec<_>>()
            .join(",\n                   ");

        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO work_station_assets (work_station_id, asset_id, created_at, updated_at)
                SELECT ws.id, a.id, NOW(), NOW()
                FROM (VALUES
                    {assign_rows}
                ) AS v(station_code, asset_code)
                JOIN work_stations ws ON ws.code = v.station_code
                JOIN assets a ON a.asset_code = v.asset_code
                ON CONFLICT DO NOTHING;
                "#,
            ),
        )
        .await?;

        // ── 4. Consumed stock: equipment installed at a seeded station is off
        // the shelf (note 2026-12-18) — the aggregate inventory quantity drops
        // by one per assignment. The ledger keeps its serial row: the unit
        // exists, it is just installed.
        exec_raw_sql(
            manager,
            r#"
            UPDATE inventory i
            SET quantity = GREATEST(i.quantity - 1, 0)
            FROM work_station_assets wsa
            JOIN assets a ON a.id = wsa.asset_id
            WHERE i.asset_id = a.id AND a.is_equipment = TRUE;
            "#,
        )
        .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let station_codes = STATIONS
            .iter()
            .map(|(_, code, ..)| format!("'{code}'"))
            .collect::<Vec<_>>()
            .join(", ");
        let center_codes = CENTERS
            .iter()
            .map(|(code, ..)| format!("'{code}'"))
            .collect::<Vec<_>>()
            .join(", ");
        let asset_codes = ASSIGNMENTS
            .iter()
            .map(|(_, asset)| format!("'{asset}'"))
            .collect::<Vec<_>>()
            .join(", ");

        // Hand consumed stock back before the assignments go (mirror of up §4).
        exec_raw_sql(
            manager,
            r#"
            UPDATE inventory i
            SET quantity = i.quantity + 1
            FROM work_station_assets wsa
            JOIN assets a ON a.id = wsa.asset_id
            WHERE i.asset_id = a.id AND a.is_equipment = TRUE;
            "#,
        )
        .await?;

        // Assignments → stations → centers. (Stations/centers cascade too, but we
        // enumerate explicitly so down() mirrors exactly what up() inserted.)
        exec_raw_sql(
            manager,
            &format!(
                r#"
                DELETE FROM work_station_assets WHERE asset_id IN (
                    SELECT id FROM assets WHERE asset_code IN ({asset_codes})
                );
                DELETE FROM work_stations WHERE code IN ({station_codes});
                DELETE FROM work_centers WHERE code IN ({center_codes});
                "#,
            ),
        )
        .await?;

        Ok(())
    }
}