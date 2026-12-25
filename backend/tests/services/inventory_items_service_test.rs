//! Integration tests for the inventory_items (lot record) service.
//!
//! `test_db` boots a fresh migrated Postgres per test, data migrations
//! included, so the seeded lots are present alongside each test's own fixtures.

use rstest::*;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod inventory_items_service_tests {
    use super::*;
    use chrono::{NaiveDate, Utc};
    use crucible_backend::models::{assets, assets::AssetStatus, inventory_items};
    use crucible_backend::services::{assets_service, cage_service, inventory_items_service, inventory_lot_service};
    use sea_orm::ActiveValue;

    /// Minimal asset fixture — mirrors inventory_service_test.rs's helper.
    fn fixture_asset(asset_code: &str, name: &str) -> assets::ActiveModel {
        let now = Utc::now().naive_utc();
        assets::ActiveModel {
            id: ActiveValue::NotSet,
            asset_code: ActiveValue::Set(asset_code.to_string()),
            name: ActiveValue::Set(name.to_string()),
            product_id: ActiveValue::NotSet,
            description: ActiveValue::NotSet,
            category: ActiveValue::NotSet,
            unit_of_measure_id: ActiveValue::Set(1),
            weight: ActiveValue::NotSet,
            dimensions: ActiveValue::NotSet,
            status: ActiveValue::Set(AssetStatus::DesignDraft),
            procurement_type: Default::default(),
            vendor_id: ActiveValue::NotSet,
            version_id: ActiveValue::NotSet,
            cad_drawing: ActiveValue::NotSet,
            cad_drawing_filename: ActiveValue::NotSet,
            unit_cost: ActiveValue::NotSet,
            product_url: ActiveValue::NotSet,
            is_equipment: ActiveValue::NotSet,
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        }
    }

    /// A lot with every nullable field empty, so a test that cares about one of
    /// them sets it explicitly rather than fighting a populated fixture.
    fn fixture_lot(asset_id: i32, quantity: i32) -> inventory_items::ActiveModel {
        let now = Utc::now().naive_utc();
        inventory_items::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(asset_id),
            quantity: ActiveValue::Set(quantity),
            quantity_allocated: ActiveValue::Set(0),
            license_plate_number: ActiveValue::Set(Some("PLT-SVC-001".to_string())),
            serial_number: ActiveValue::Set(None),
            supplier_lot_number: ActiveValue::Set(None),
            manufacture_date: ActiveValue::Set(None),
            expiration_date: ActiveValue::Set(None),
            parent_work_order_id: ActiveValue::Set(None),
            inventory_lot_id: ActiveValue::Set(None),
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        }
    }

    fn midnight(day: &str) -> chrono::NaiveDateTime {
        NaiveDate::parse_from_str(day, "%Y-%m-%d")
            .expect("a literal date")
            .and_hms_opt(0, 0, 0)
            .expect("midnight")
    }

    /// CRUD, the many-lots-per-asset relationship the split exists for, and the
    /// cascade that takes a lot's stock record with its asset.
    #[rstest]
    #[tokio::test]
    async fn test_lot_crud_and_many_per_asset(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let asset = assets_service::create_asset(db, &fixture_asset("INV-ITEM-001", "Lot Widget"))
            .await
            .expect("Failed to create asset fixture");

        // ── create ────────────────────────────────────────────────────────
        let mut first = fixture_lot(asset.id, 12);
        first.serial_number = ActiveValue::Set(Some("SN-SVC-0001".to_string()));
        first.manufacture_date = ActiveValue::Set(Some(midnight("2026-06-01")));
        first.expiration_date = ActiveValue::Set(Some(midnight("2027-06-01")));
        let row = inventory_items_service::create_inventory_item(db, &first)
            .await
            .expect("Failed to create lot record");
        assert_eq!(row.asset_id, asset.id);
        assert_eq!(row.quantity, 12);
        assert_eq!(row.quantity_allocated, 0);

        // ── read ──────────────────────────────────────────────────────────
        assert!(inventory_items_service::get_inventory_item_by_id(db, row.id).await.unwrap().is_some());

        // A second lot on the *same* asset is allowed — this is the whole reason
        // the table is many-to-one where `inventory` is 1:1.
        let second = inventory_items_service::create_inventory_item(db, &fixture_lot(asset.id, 6))
            .await
            .expect("Failed to create a second lot on the same asset");
        let for_asset = inventory_items_service::find_inventory_items_for_asset(db, asset.id)
            .await
            .expect("Failed to list lots for asset");
        assert_eq!(for_asset.len(), 2, "one asset may hold many lots");
        assert!(for_asset.iter().any(|r| r.id == row.id && r.quantity == 12));
        assert!(for_asset.iter().any(|r| r.id == second.id && r.quantity == 6));

        // ── serial numbers are unique across the table ────────────────────
        let claimed = inventory_items_service::find_inventory_item_by_serial(db, "SN-SVC-0001")
            .await
            .expect("Failed to look up by serial");
        assert_eq!(claimed.map(|r| r.id), Some(row.id));
        assert!(inventory_items_service::find_inventory_item_by_serial(db, "SN-NOPE").await.unwrap().is_none());

        // ── update: untouched columns survive, `asset_id` does not move ───
        let mut active: inventory_items::ActiveModel = row.clone().into();
        active.quantity = ActiveValue::Set(20);
        active.quantity_allocated = ActiveValue::Set(5);
        active.expiration_date = ActiveValue::Set(Some(midnight("2028-06-01")));
        let updated = inventory_items_service::update_inventory_item(db, &active)
            .await
            .expect("Failed to update lot record");
        assert_eq!(updated.quantity, 20);
        assert_eq!(updated.quantity_allocated, 5);
        assert_eq!(updated.asset_id, asset.id, "asset_id must survive an update untouched");
        assert_eq!(updated.license_plate_number.as_deref(), Some("PLT-SVC-001"), "an unset column keeps its value");
        assert_eq!(updated.manufacture_date, Some(midnight("2026-06-01")));
        assert_eq!(updated.expiration_date, Some(midnight("2028-06-01")));

        // ── list ──────────────────────────────────────────────────────────
        // The service joins the asset in so the API can label a row in one
        // round trip; this test asserts on the lot rows only, so the joined
        // half is dropped here rather than at each of the assertions below.
        let all: Vec<_> = inventory_items_service::get_all_inventory_items(db)
            .await
            .expect("Failed to list")
            .into_iter()
            .map(|(lot, _)| lot)
            .collect();
        assert!(all.iter().any(|r| r.id == row.id));

        // ── delete ────────────────────────────────────────────────────────
        assert!(inventory_items_service::delete_inventory_item(db, row.id).await.expect("Failed to delete"));
        assert!(!inventory_items_service::delete_inventory_item(db, row.id).await.expect("Second delete should report false"));

        // ── cascade: dropping the asset takes its lots with it ────────────
        assets_service::delete_asset(db, asset.id).await.expect("Failed to delete asset");
        assert!(
            inventory_items_service::get_inventory_item_by_id(db, second.id).await.expect("Failed to read after cascade").is_none(),
            "fk_inventory_items_asset_id is ON DELETE CASCADE — the lot should be gone with its asset"
        );
    }

    /// The seeded shop floor's lots. `d20261212_017` documents that every
    /// stocked asset has lots summing exactly to its aggregate
    /// `inventory.quantity`; this is the check on that claim, and on the seeded
    /// attributes actually landing rather than a mistyped `sql_str` arm
    /// silently dropping a column to NULL.
    #[rstest]
    #[tokio::test]
    async fn test_seeded_lots_sum_to_the_aggregate(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Asset half dropped — see the comment in the CRUD test above.
        let lots: Vec<_> = inventory_items_service::get_all_inventory_items(db)
            .await
            .expect("Failed to list seeded lots")
            .into_iter()
            .map(|(lot, _)| lot)
            .collect();
        let seeded = assets_service::get_all_assets(db).await.expect("Failed to list seeded assets");
        let stock = crucible_backend::services::inventory_service::get_all_inventory(db)
            .await
            .expect("Failed to list seeded stock");

        // spec §2 decision 10: d20261217_029 appends 31 equipment ledger rows
        // with a NULL plate and a NULL cage lot — equipment is installed at a
        // work-station, never binned. This test is about *bin-controlled* stock,
        // so its counts and attribute claims are scoped to the non-equipment
        // assets d015/d019/d020/d021 plant. The equipment half of the invariant
        // is asserted in tests/services/seed_invariant_test.rs.
        let equipment_ids: std::collections::HashSet<i32> = seeded
            .iter()
            .filter(|a| a.asset_code.as_str() >= "ASSET-087" && a.asset_code.as_str() <= "ASSET-117")
            .map(|a| a.id)
            .collect();
        // d037's tooling types join the exclusion for the same reason: a tool is
        // a registered instance shelved in a work-center cabinet, not
        // bin-controlled shelf stock.
        let tooling_ids: std::collections::HashSet<i32> = seeded
            .iter()
            .filter(|a| a.category.as_deref() == Some("Tooling"))
            .map(|a| a.id)
            .collect();
        let binned: Vec<_> = lots
            .iter()
            .filter(|l| !equipment_ids.contains(&l.asset_id) && !tooling_ids.contains(&l.asset_id))
            .collect();

        assert_eq!(binned.len(), 41, "35 stocked assets: 30 ×1, ASSET-019/022/024/028 ×2, ASSET-030 ×3");

        // Every bin-controlled lot belongs to an asset, and to one that is
        // stocked. Equipment ledger rows are deliberately unbinned — a machine
        // is a registered instance, not shelf stock — but their aggregate still
        // stands at d029's qty 1, so they satisfy the loop below regardless.
        for lot in &binned {
            assert!(seeded.iter().any(|a| a.id == lot.asset_id), "lot {} names an unknown asset", lot.id);
            assert!(
                stock.iter().any(|s| s.asset_id == lot.asset_id && s.quantity > 0),
                "lot {} is on an asset with no stock to account for",
                lot.id
            );
        }

        // The invariant the migration's doc comment claims: per asset, the lots
        // add up to the aggregate count — for every stocked asset, not just the
        // curated few.
        for row in stock.iter().filter(|s| s.quantity > 0) {
            let code = seeded
                .iter()
                .find(|a| a.id == row.asset_id)
                .map(|a| a.asset_code.as_str())
                .unwrap_or("<unknown asset>");
            let lot_total: i32 = lots.iter().filter(|l| l.asset_id == row.asset_id).map(|l| l.quantity).sum();
            assert_eq!(lot_total, row.quantity, "{code}: lots ({lot_total}) must sum to on-hand ({})", row.quantity);
        }

        // The attributes the seed exists to demonstrate.
        let serialized: Vec<_> = binned.iter().filter(|l| l.serial_number.is_some()).collect();
        assert_eq!(serialized.len(), 3, "ASSET-030 is the serial-number case");
        assert!(serialized.iter().all(|l| l.quantity == 1), "a serialized unit is one item");
        assert!(binned.iter().all(|l| l.license_plate_number.is_some()), "every container has a plate");

        // The make item has no *supplier* lot — the shop built it.
        let bracket = seeded.iter().find(|a| a.asset_code == "ASSET-050").unwrap();
        let built = lots.iter().find(|l| l.asset_id == bracket.id).unwrap();
        assert_eq!(built.supplier_lot_number, None, "a manufactured lot has no vendor batch");

        // Received stock does carry the vendor's batch number.
        assert!(lots.iter().any(|l| l.supplier_lot_number.is_some()));

        // Dates landed, and no seeded lot claims a shelf life — the only
        // shelf-life material in d015 is unpriced and therefore at zero stock.
        assert!(lots.iter().all(|l| l.manufacture_date.is_some()));
        assert!(lots.iter().all(|l| l.expiration_date.is_none()));
        assert!(lots.iter().all(|l| l.parent_work_order_id.is_none()), "d015 seeds no work orders to point at");
        // Shelf stock reserves nothing — nothing writes a work-order reservation
        // yet. The placed registries are the exception: d029 and d037 commit each
        // equipment/tooling unit to the station it stands at, and no row of
        // either is binned.
        assert!(
            lots.iter()
                .filter(|l| l.quantity_allocated != 0)
                .all(|l| l.inventory_lot_id.is_none()),
            "only an unbinned, placed instance carries a reservation"
        );

        // d022 seeds the cage catalog: 4 cages + 12 bins. A bin holds several
        // part numbers — `inventory_lots` carries no `asset_id` and
        // `m20261214_024` dropped the unique index — so d025 maps by **asset
        // code**, not by the item's own lot number.
        let cages = cage_service::get_all_cages(db).await.expect("Failed to list seeded cages");
        let cage_lots = inventory_lot_service::get_all_inventory_lots(db).await.expect("Failed to list seeded cage lots");
        assert_eq!(cages.len(), 5, "CAGE-A1 structures, CAGE-A2 avionics, CAGE-B1 engine, CAGE-C1 compute, CAGE-D1 staging");
        assert_eq!(cage_lots.len(), 13, "bins, not one tray per part");
        for cl in &cage_lots {
            assert!(cages.iter().any(|c| c.id == cl.cage_id), "cage lot {} names an unknown cage", cl.id);
        }

        // The d025 bridge landed: ASSET-030's three serialized units all sit in
        // the one bin their part is mapped to — the many-items-per-lot case the
        // v2 cut used to skip.
        let tray_asset = seeded.iter().find(|a| a.asset_code == "ASSET-030").expect("ASSET-030 is seeded").id;
        let trays: Vec<_> = lots.iter().filter(|l| l.asset_id == tray_asset).collect();
        assert_eq!(trays.len(), 3, "ASSET-030 is the three-tray serialized case");
        assert!(trays.iter().all(|l| l.inventory_lot_id.is_some()), "d025 assigns the trays to their cage lot");
        assert!(
            trays.windows(2).all(|w| w[0].inventory_lot_id == w[1].inventory_lot_id),
            "the three trays share one cage lot"
        );
        // Seed assignments only ever point at the catalog — nothing else moved.
        assert!(
            lots.iter()
                .filter(|l| l.inventory_lot_id.is_some())
                .all(|l| cage_lots.iter().any(|cl| cl.id == l.inventory_lot_id.unwrap())),
            "every seeded assignment points at a seeded cage lot"
        );

        // Completeness, which the assert above does not check: it proves
        // assignments point *into* the catalog, not that everything got *in*.
        // A part with no cage lot has no location at all. ASSET-050 (the make
        // item) carries no vendor batch but is mapped like the rest, so the
        // stronger form holds — every record placed, and every bin earns its
        // place rather than sitting empty.
        assert!(
            binned.iter().all(|l| l.inventory_lot_id.is_some()),
            "every bin-controlled lot record sits in a cage lot (equipment is the deliberate exception — decision 10)"
        );

        // The point of the 2026-12-14 reshape: bins are shared across part
        // numbers, not one tray per part. 41 records over the 12 stock bins, and
        // each holds stock from more than one asset — a bin of M6 bolts alone
        // would mean the reshape did not happen.
        //
        // LOT-EQP-01 is exempt: it bins unplaced *machines* (d041's six spares,
        // via equipment.inventory_lot_id — m20261224_042), so no ledger row
        // points at it and the multi-asset test cannot apply.
        for cl in cage_lots.iter().filter(|cl| cl.lot_number != "LOT-EQP-01") {
            let in_bin: Vec<_> = lots.iter().filter(|l| l.inventory_lot_id == Some(cl.id)).collect();
            assert!(
                in_bin.iter().map(|l| l.asset_id).collect::<std::collections::HashSet<_>>().len() > 1,
                "bin {} holds stock from more than one asset",
                cl.lot_number
            );
        }
    }
}