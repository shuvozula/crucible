//! Seeds tool cabinets (spec 2026-12-20 round 3c): two `is_cabinet` station
//! rows in **every** work center, so each center has somewhere to shelve the
//! tool instances d037 plants — and so a tool's `work_station_id` always names
//! a real closet. Rects are 160×44 boxes parked in bands d030's stations
//! already leave clear (never on top of one); `seed_invariant_test` proves
//! containment and non-overlap rather than trusting the arithmetic here.
//! House discipline: const array + `exec_raw_sql`, resolve by code, idempotent,
//! `down()` enumerates.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// (center_code, code, name, kind, x, y, width, height) — 160×44 closets, two
/// per center. Codes avoid the WS-CAB-01/02 the API test creates at runtime.
/// Each rect is chosen from a band d030 leaves empty; the comment says which.
const CABINETS: &[(&str, &str, &str, &str, i32, i32, i32, i32)] = &[
    // WC-MACH (L-shaped): both tucked under the floor's step edge (y=350),
    // either side of the clear lane between the machine row (ends y=190) and
    // the CMM row (starts y=430).
    ("WC-MACH", "WS-CAB-MACH-01", "Machining Tool Cabinet", "cabinet", 450, 306, 160, 44),
    ("WC-MACH", "WS-CAB-MACH-02", "Machining Tool Cabinet 2", "cabinet", 40, 306, 160, 44),
    // WC-WELD (900×550 rect): flush on the bottom wall; the bench row ends
    // y=480 and the 120px middle lane (y 200–320) is left clear for the
    // free-spot endpoint.
    ("WC-WELD", "WS-CAB-WELD-01", "Welding Tool Cabinet", "cabinet", 40, 506, 160, 44),
    ("WC-WELD", "WS-CAB-WELD-02", "Welding Tool Cabinet 2", "cabinet", 700, 506, 160, 44),
    // WC-COMP (U, opens up): top of each arm — the layup/infusion tables start
    // y=60, and the free-spot pockets live down in the crossbar (y 470–700).
    ("WC-COMP", "WS-CAB-COMP-01", "Composite Tool Cabinet", "cabinet", 40, 0, 160, 44),
    ("WC-COMP", "WS-CAB-COMP-02", "Composite Tool Cabinet 2", "cabinet", 690, 0, 160, 44),
    // WC-ASSY (T): top wall of the crossbar; the stands start y=60.
    ("WC-ASSY", "WS-CAB-ASSY-01", "Assembly Tool Cabinet", "cabinet", 40, 0, 160, 44),
    ("WC-ASSY", "WS-CAB-ASSY-02", "Assembly Tool Cabinet 2", "cabinet", 760, 0, 160, 44),
    // WC-TEST (hexagon): top wall, either side of the hex's sloped shoulders —
    // -02 sits inside the right shoulder's inset at y=44 (x ≈ 625).
    ("WC-TEST", "WS-CAB-TEST-01", "Test Tool Cabinet", "cabinet", 200, 0, 160, 44),
    ("WC-TEST", "WS-CAB-TEST-02", "Test Tool Cabinet 2", "cabinet", 420, 0, 160, 44),
];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let mut rows = String::new();
        for (i, (center_code, code, name, kind, x, y, w, h)) in CABINETS.iter().enumerate() {
            if i > 0 {
                rows.push_str(",\n                    ");
            }
            // polygon_geojson closes the ring; the wrap keeps SRID 0 (see
            // geometry.rs — bare ST_GeomFromGeoJSON output is SRID 4326).
            let ring = [[*x, *y], [x + w, *y], [x + w, y + h], [*x, y + h]];
            rows.push_str(&format!(
                "('{center_code}', '{code}', '{name}', '{kind}', '{}')",
                crate::geometry::polygon_geojson(&ring)
            ));
        }
        exec_raw_sql(
            manager,
            &format!(
                r#"
                INSERT INTO work_stations (
                    work_center_id, code, name, kind, shape, is_cabinet, is_active, created_at, updated_at
                )
                SELECT wc.id, v.code, v.name, v.kind, ST_SetSRID(ST_GeomFromGeoJSON(v.geo), 0), TRUE, TRUE, NOW(), NOW()
                FROM (VALUES
                    {rows}
                ) AS v(center_code, code, name, kind, geo)
                JOIN work_centers wc ON wc.code = v.center_code
                ON CONFLICT (code) DO NOTHING;
                "#
            ),
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // The seeded cabinets die with the seed; m038's column stays (rows
        // created later may carry it).
        exec_raw_sql(
            manager,
            r#"DELETE FROM work_stations WHERE code IN (
                'WS-CAB-MACH-01', 'WS-CAB-MACH-02',
                'WS-CAB-WELD-01', 'WS-CAB-WELD-02',
                'WS-CAB-COMP-01', 'WS-CAB-COMP-02',
                'WS-CAB-ASSY-01', 'WS-CAB-ASSY-02',
                'WS-CAB-TEST-01', 'WS-CAB-TEST-02'
            );"#,
        )
        .await?;
        Ok(())
    }
}