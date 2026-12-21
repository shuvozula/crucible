//! Seed-invariant test for the work-centers dataset (spec §5.4).
//!
//! `test_db` runs the whole migration chain — including d029/d030 — so this
//! test reads the seeded shop floor and asserts the invariants the spec requires:
//! 5 centers with non-empty floor shapes; >=5 stations each, every station's
//! shape inside its center's floor; each equipment asset has
//! an inventory row whose ledger quantity sums to 1, unreserved and unbinned;
//! serials set, unique and `EQP-<digits>-S1`-shaped. Routes are out of scope —
//! they come with Work-Orders (decision 2026-12-18).

use rstest::*;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod seed_invariant_tests {
    use super::*;
    use crucible_backend::models::{inventory, inventory_items};
    use crucible_backend::services::{assets_service, work_centers_service, work_stations_service};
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

        // ── 34 stations (32 + d039's two cabinets), >=5 per center ─────────────────────────────────────
        let stations = work_stations_service::get_all_work_stations(db)
            .await
            .expect("fetch stations");
        assert_eq!(stations.len(), 34, "34 seeded work stations (incl. 2 cabinets)");
        let mut per_center: HashMap<i32, usize> = HashMap::new();
        for s in &stations {
            *per_center.entry(s.work_center_id).or_default() += 1;
        }
        for c in &centers {
            let count = per_center.get(&c.id).copied().unwrap_or(0);
            assert!(count >= 5, "center {} has only {count} stations", c.code);
        }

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
            // d030 consumes the aggregate for installed equipment (note
            // 2026-12-18): every seeded unit sits at a station, so stock is 0.
            assert_eq!(
                inv_qty.get(id).copied(),
                Some(0),
                "equipment asset {id} is installed at a seeded station — consumed stock is 0"
            );
            assert_eq!(
                ledger_sum.get(id).copied(),
                Some(1),
                "equipment asset {id} ledger quantities must sum to 1"
            );
        }

        // §5.4: nothing reserves equipment, and equipment is installed at a
        // station rather than binned (decision 10 — the cage-lot link lives on
        // the ledger row, not on the `inventory` aggregate).
        for row in inv_rows.iter().filter(|r| equipment_ids.contains(&r.asset_id)) {
            assert_eq!(row.quantity_allocated, 0, "equipment asset {} carries a reservation", row.asset_id);
        }
        let equipment_items: Vec<_> = item_rows
            .iter()
            .filter(|r| equipment_ids.contains(&r.asset_id))
            .collect();
        assert_eq!(equipment_items.len(), 31, "one ledger row per equipment asset");
        for row in &equipment_items {
            assert_eq!(row.quantity_allocated, 0, "equipment ledger row {} carries a reservation", row.id);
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
    }
}