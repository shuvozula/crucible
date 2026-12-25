//! Seed-invariant test for the work-centers dataset (spec §5.4).
//!
//! `test_db` runs the whole migration chain — including d029/d030 — so this
//! test reads the seeded shop floor and asserts the invariants the spec requires:
//! 5 centers with non-empty floor shapes; >=5 stations each, every station's
//! shape inside its center's floor; each equipment asset has
//! an inventory row whose ledger quantity sums to 1, committed to the station it
//! stands at and unbinned;
//! serials set, unique and `EQP-<digits>-S1`-shaped. Routes are out of scope —
//! they come with Work-Orders (decision 2026-12-18).

use rstest::*;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod seed_invariant_tests {
    use super::*;
    use crucible_backend::models::{inventory, inventory_items};
    use crucible_backend::services::{assets_service, equipment_service, work_centers_service, work_stations_service};
    use sea_orm::*;
    use std::collections::{HashMap, HashSet};

    /// The 31 equipment assets d029 seeds, identified by their code range
    /// (ASSET-087..=ASSET-117 — lexicographic, since every code is `ASSET-` +
    /// three digits and nothing else lives in that band).
    fn is_equipment(code: &str) -> bool {
        code >= "ASSET-087" && code <= "ASSET-117"
    }

    #[rstest]
    #[tokio::test]
    async fn test_work_centers_seed_invariants(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // ── 5 centers, each with a non-empty polygon ────────────────────────
        let centers = work_centers_service::get_all_work_centers(db)
            .await
            .expect("fetch centers");
        assert_eq!(centers.len(), 5, "exactly 5 seeded work centers");
        for c in &centers {
            let empty = c
                .shape
                .as_array()
                .map(|a| a.is_empty())
                .unwrap_or(true);
            assert!(!empty, "center {} has an empty floor shape", c.code);
        }

        // ── 42 stations (32 + d039's ten cabinets), >=5 per center ──────────
        let stations = work_stations_service::get_all_work_stations(db)
            .await
            .expect("fetch stations");
        assert_eq!(stations.len(), 42, "42 seeded work stations (incl. 10 cabinets)");
        let mut per_center: HashMap<i32, usize> = HashMap::new();
        for s in &stations {
            *per_center.entry(s.work_center_id).or_default() += 1;
        }
        for c in &centers {
            let count = per_center.get(&c.id).copied().unwrap_or(0);
            assert!(count >= 5, "center {} has only {count} stations", c.code);
        }

        // ── every center has somewhere to shelve tools ──────────────────────
        // The bug this guards: d039 once seeded cabinets into only two centers,
        // so three of five had no cabinet to focus when arriving from Tools.
        let mut cabinets_per_center: HashMap<i32, usize> = HashMap::new();
        for s in stations.iter().filter(|s| s.is_cabinet) {
            *cabinets_per_center.entry(s.work_center_id).or_default() += 1;
        }
        for c in &centers {
            let count = cabinets_per_center.get(&c.id).copied().unwrap_or(0);
            assert!(count >= 1, "center {} has no tool cabinet", c.code);
        }

        // ── every center actually holds tools ───────────────────────────────
        // The other half of the same bug: d037 once derived instances only from
        // the steps' `required_tools`, so WC-COMP — which routes no steps — got
        // a cabinet and an empty shelf.
        #[derive(FromQueryResult)]
        struct ToollessCenters {
            toolless: i64,
        }
        let stmt = Statement::from_string(
            DbBackend::Postgres,
            "SELECT count(*) AS toolless FROM work_centers wc
             WHERE NOT EXISTS (SELECT 1 FROM tools t WHERE t.work_center_id = wc.id)",
        );
        let rows: Vec<ToollessCenters> = ToollessCenters::find_by_statement(stmt)
            .all(db)
            .await
            .expect("count toolless centers");
        assert_eq!(
            rows.first().map(|r| r.toolless),
            Some(0),
            "every work center holds at least one tool instance"
        );

        // ── every station's shape lies inside its center's floor shape ──────
        // (ST_Covers: flush against a wall is fine; only spilling outside fails.)
        #[derive(FromQueryResult)]
        struct ShapeViolations {
            violations: i64,
        }
        let stmt = Statement::from_string(
            DbBackend::Postgres,
            "SELECT count(*) AS violations FROM work_stations ws
             JOIN work_centers wc ON wc.id = ws.work_center_id
             WHERE ws.shape IS NULL OR NOT ST_Covers(wc.shape, ws.shape)",
        );
        let rows: Vec<ShapeViolations> = ShapeViolations::find_by_statement(stmt)
            .all(db)
            .await
            .expect("count shape violations");
        assert_eq!(
            rows.first().map(|r| r.violations),
            Some(0),
            "every seeded station lies inside its work-center floor shape"
        );

        // ── no two footprints in one center overlap ─────────────────────────
        // The cabinet rects are hand-placed into bands d030 leaves clear; this
        // is what proves the arithmetic rather than trusting it. Area of the
        // intersection > 0 catches a real pile-up while still allowing two
        // boxes to share an edge.
        #[derive(FromQueryResult)]
        struct Overlaps {
            overlaps: i64,
        }
        let stmt = Statement::from_string(
            DbBackend::Postgres,
            "SELECT count(*) AS overlaps FROM work_stations a
             JOIN work_stations b
               ON a.work_center_id = b.work_center_id AND a.id < b.id
             WHERE ST_Area(ST_Intersection(a.shape, b.shape)) > 0",
        );
        let rows: Vec<Overlaps> = Overlaps::find_by_statement(stmt)
            .all(db)
            .await
            .expect("count footprint overlaps");
        assert_eq!(
            rows.first().map(|r| r.overlaps),
            Some(0),
            "no two seeded footprints in a work center overlap"
        );

        // ── every tool instance is shelved in a cabinet of its own center ───
        // d037 pins each instance via `work_station_id`; the Tools page focuses
        // that closet, so a NULL or a foreign/non-cabinet station is a bug.
        #[derive(FromQueryResult)]
        struct Unshelved {
            violations: i64,
        }
        let stmt = Statement::from_string(
            DbBackend::Postgres,
            "SELECT count(*) AS violations FROM tools t
             LEFT JOIN work_stations ws ON ws.id = t.work_station_id
             WHERE t.work_station_id IS NULL
                OR NOT ws.is_cabinet
                OR ws.work_center_id <> t.work_center_id",
        );
        let rows: Vec<Unshelved> = Unshelved::find_by_statement(stmt)
            .all(db)
            .await
            .expect("count unshelved tools");
        assert_eq!(
            rows.first().map(|r| r.violations),
            Some(0),
            "every seeded tool is shelved in a cabinet belonging to its own work center"
        );

        // ── equipment assets: inventory row exists, ledger quantity sums to 1 ─
        let assets = assets_service::get_all_assets(db)
            .await
            .expect("fetch assets");
        let equipment_ids: HashSet<i32> = assets
            .iter()
            .filter(|a| is_equipment(&a.asset_code))
            .map(|a| a.id)
            .collect();
        assert_eq!(equipment_ids.len(), 31, "31 seeded equipment assets");
        // Equipment is a tag now, not a category (fix 2026-12-18): the flag marks
        // exactly the code-range assets, which live in the production category.
        assert_eq!(
            assets.iter().filter(|a| a.is_equipment).count(),
            31,
            "is_equipment tag marks exactly the 31 seeded assets"
        );
        assert!(
            assets
                .iter()
                .filter(|a| is_equipment(&a.asset_code))
                .all(|a| a.category.as_deref() == Some("production")),
            "equipment assets carry the production lifecycle category"
        );

        let inv_rows = inventory::Entity::find().all(db).await.expect("fetch inventory");
        let item_rows = inventory_items::Entity::find().all(db).await.expect("fetch inventory_items");

        let mut inv_qty: HashMap<i32, i32> = HashMap::new();
        for row in &inv_rows {
            if equipment_ids.contains(&row.asset_id) {
                *inv_qty.entry(row.asset_id).or_default() += row.quantity;
            }
        }
        let mut ledger_sum: HashMap<i32, i32> = HashMap::new();
        for row in &item_rows {
            if equipment_ids.contains(&row.asset_id) {
                *ledger_sum.entry(row.asset_id).or_default() += row.quantity;
            }
        }
        for id in &equipment_ids {
            // d029 seeds each equipment asset at qty 1, and the registry never
            // touches inventory — standing a machine at a station is not a stock
            // movement, so the aggregate is whatever d029 left.
            assert_eq!(
                inv_qty.get(id).copied(),
                Some(1),
                "equipment asset {id} keeps d029's qty-1 aggregate"
            );
            assert_eq!(
                ledger_sum.get(id).copied(),
                Some(1),
                "equipment asset {id} ledger quantities must sum to 1"
            );
        }

        // ── equipment registry (spec 2026-12-24) ─────────────────────────────
        // d041 plants 43 placed instances — twelve machine types carry a second
        // one — plus six unplaced spares for the WorkCenters picker to offer.
        // One asset maps to many rows, exactly as `tools` does.
        let equipment = equipment_service::get_all_equipment(db)
            .await
            .expect("fetch equipment");
        assert_eq!(equipment.len(), 49, "43 placed instances + 6 unplaced spares");
        let placed: Vec<_> = equipment
            .iter()
            .filter(|e| e.equipment.work_station_id.is_some())
            .collect();
        assert_eq!(placed.len(), 43, "every placed instance names a station");
        for e in &placed {
            let station = stations
                .iter()
                .find(|s| Some(s.id) == e.equipment.work_station_id)
                .expect("a placed instance names an unknown station");
            assert_eq!(
                Some(station.work_center_id),
                e.equipment.work_center_id,
                "instance {} records a center its station is not in",
                e.equipment.serial_number
            );
        }
        let spares: Vec<_> = equipment
            .iter()
            .filter(|e| e.equipment.work_station_id.is_none())
            .collect();
        assert_eq!(spares.len(), 6, "the unplaced spares d041 adds");
        for e in &spares {
            assert_eq!(
                e.equipment.work_center_id,
                None,
                "spare {} must not record a center it is not at",
                e.equipment.serial_number
            );
            // Unplaced means *binned*, not missing: d041 parks every spare in
            // CAGE-D1 / LOT-EQP-01 (m20261224_042). An unplaced instance with no
            // cage lot has no location at all.
            assert_eq!(
                e.lot_number.as_deref(),
                Some("LOT-EQP-01"),
                "spare {} is unplaced but not binned",
                e.equipment.serial_number
            );
        }

        // The case the registry exists for: one machine type standing in two
        // different work centers, so both shops that run the operation own one.
        let mut centers_by_asset: HashMap<i32, HashSet<i32>> = HashMap::new();
        for e in &placed {
            if let Some(c) = e.equipment.work_center_id {
                centers_by_asset.entry(e.equipment.asset_id).or_default().insert(c);
            }
        }
        assert!(
            centers_by_asset.values().filter(|c| c.len() > 1).count() >= 6,
            "at least six machine types should stand in two different work centers"
        );

        // §5.4: d041 stands one machine per asset at a work-center station, so
        // the unit is committed there — allocated 1 on the aggregate and on the
        // ledger row alike — and equipment is installed rather than binned
        // (decision 10: the cage-lot link lives on the ledger row, not on the
        // `inventory` aggregate).
        for row in inv_rows.iter().filter(|r| equipment_ids.contains(&r.asset_id)) {
            assert_eq!(row.quantity_allocated, 1, "equipment asset {} is not committed to its station", row.asset_id);
        }
        let equipment_items: Vec<_> = item_rows
            .iter()
            .filter(|r| equipment_ids.contains(&r.asset_id))
            .collect();
        assert_eq!(equipment_items.len(), 31, "one ledger row per equipment asset");
        for row in &equipment_items {
            assert_eq!(row.quantity_allocated, 1, "equipment ledger row {} is not committed to its station", row.id);
            assert!(row.inventory_lot_id.is_none(), "equipment asset {} must not be binned (decision 10)", row.asset_id);
        }

        // §5.4: the serials are the seed's uniqueness guard — set, table-wide
        // unique, and in the `EQP-<digits>-S1` shape d029 documents.
        let serials: Vec<&String> = equipment_items.iter().filter_map(|r| r.serial_number.as_ref()).collect();
        assert_eq!(serials.len(), 31, "every equipment ledger row carries a serial");
        let unique: HashSet<&&String> = serials.iter().collect();
        assert_eq!(unique.len(), 31, "equipment serials are unique across the table");
        for s in &serials {
            let digits = s.strip_prefix("EQP-").and_then(|r| r.strip_suffix("-S1"));
            assert!(
                matches!(digits, Some(d) if !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())),
                "{s} is not the EQP-<digits>-S1 shape"
            );
        }

        // d037's tooling rows are the tools twin of everything above: one ledger
        // row per tooling asset, committed to the cabinet it stands in, unbinned.
        let tooling_ids: HashSet<i32> = assets
            .iter()
            .filter(|a| a.category.as_deref() == Some("Tooling"))
            .map(|a| a.id)
            .collect();
        assert_eq!(tooling_ids.len(), 46, "d037 mints one asset per tool phrase");
        let tooling_items: Vec<_> = item_rows
            .iter()
            .filter(|r| tooling_ids.contains(&r.asset_id))
            .collect();
        assert_eq!(tooling_items.len(), 46, "one ledger row per tooling asset");
        for row in &tooling_items {
            assert_eq!(row.quantity_allocated, 1, "tooling ledger row {} is not committed to its station", row.id);
            assert!(row.inventory_lot_id.is_none(), "tooling asset {} must not be binned", row.asset_id);
        }
    }
}