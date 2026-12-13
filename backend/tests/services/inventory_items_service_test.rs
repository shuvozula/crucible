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
    use crucible_backend::services::{assets_service, inventory_items_service};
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
            lot_number: ActiveValue::Set(Some("LOT-SVC-001".to_string())),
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
        let all = inventory_items_service::get_all_inventory_items(db).await.expect("Failed to list");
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

        let lots = inventory_items_service::get_all_inventory_items(db).await.expect("Failed to list seeded lots");
        let seeded = assets_service::get_all_assets(db).await.expect("Failed to list seeded assets");
        let stock = crucible_backend::services::inventory_service::get_all_inventory(db)
            .await
            .expect("Failed to list seeded stock");

        assert_eq!(lots.len(), 28, "25 stocked assets: 23 ×1, ASSET-019 ×2, ASSET-030 ×3");

        // Every seeded lot belongs to an asset, and to one that is stocked.
        for lot in &lots {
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
        let serialized: Vec<_> = lots.iter().filter(|l| l.serial_number.is_some()).collect();
        assert_eq!(serialized.len(), 3, "ASSET-030 is the serial-number case");
        assert!(serialized.iter().all(|l| l.quantity == 1), "a serialized unit is one item");
        assert!(lots.iter().all(|l| l.license_plate_number.is_some()), "every container has a plate");
        assert!(lots.iter().all(|l| l.lot_number.is_some()));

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
        assert!(lots.iter().all(|l| l.quantity_allocated == 0), "nothing reserves stock until work orders exist");
    }
}