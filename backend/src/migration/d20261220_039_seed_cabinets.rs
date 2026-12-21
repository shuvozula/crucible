//! Seeds wall-flush tool cabinets (spec 2026-12-20 round 3c): two
//! `is_cabinet` station rows in the most tool-heavy centers — WC-MACH and
//! WC-TEST, where d037 plants the seeded tool instances. Each ring is the
//! exact box `find_wall_spot` returns for that floor with d030's stations in
//! place, so seeded and API-created cabinets agree. House discipline: const
//! array + `exec_raw_sql`, resolve by code, idempotent, `down()` enumerates.

use sea_orm_migration::prelude::*;

use crate::migration::exec_raw_sql;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// (center_code, code, name, kind, x, y, width, height) — 160×44 wall-flush
/// closets. Codes avoid the WS-CAB-01/02 the API test creates at runtime.
const CABINETS: &[(&str, &str, &str, &str, i32, i32, i32, i32)] = &[
    // WC-MACH: tucked under the floor's step edge (y=350), right of the
    // first machining row's wall gap — where `find_wall_spot` lands one.
    ("WC-MACH", "WS-CAB-MACH-01", "Machining Tool Cabinet", "cabinet", 450, 306, 160, 44),
    // WC-TEST: flush on the hexagon's top wall, clear of the first test row.
    ("WC-TEST", "WS-CAB-TEST-01", "Test Tool Cabinet", "cabinet", 200, 0, 160, 44),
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
            r#"DELETE FROM work_stations WHERE code IN ('WS-CAB-MACH-01', 'WS-CAB-TEST-01');"#,
        )
        .await?;
        Ok(())
    }
}