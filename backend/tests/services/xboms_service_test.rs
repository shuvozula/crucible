//! Integration tests for xboms_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use chrono::Utc;
use rust_decimal::Decimal;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod xboms_service_tests {
    use super::*;
    use crucible_backend::models::{assets, assets::AssetStatus, xbom_items, xbom_items::BOMLevel, xboms, products};
    use crucible_backend::models::xboms::XbomStatus;
    use crucible_backend::services::{assets_service, xbom_items_service, xboms_service};
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    /// Minimal asset fixture — mirrors assets_api_test.rs's helper, with the
    /// rolled-up-cost tests' priced/unpriced distinction.
    fn fixture_asset(asset_code: &str, name: &str, unit_cost: Option<Decimal>) -> assets::ActiveModel {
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
            unit_cost: ActiveValue::Set(unit_cost),
            product_url: ActiveValue::NotSet,
            is_equipment: ActiveValue::NotSet,
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
        }
    }

    /// BOM fixture — claiming() style, claimed or unclaimed.
    fn fixture_bom(name: &str, asset_id: Option<i32>) -> xboms::ActiveModel {
        let now = Utc::now().naive_utc();
        let model = xboms::Model {
            id: 0,
            asset_id,
            product_id: None,
            version: "1.0".to_string(),
            name: name.to_string(),
            description: None,
            effective_date: None,
            status: XbomStatus::Draft,
            created_by: None,
            created_at: now,
            updated_at: now,
        };
        let mut active = model.into_active_model();
        active.id = ActiveValue::NotSet;
        active.created_at = ActiveValue::NotSet;
        active.updated_at = ActiveValue::NotSet;
        active
    }

    /// BOM-line fixture: integer quantity, UOM 1 (stable seed row).
    fn fixture_item(xbom_id: i32, component_asset_id: Option<i32>, quantity: i32, bom_level: BOMLevel) -> xbom_items::ActiveModel {
        let model = xbom_items::Model {
            id: 0,
            xbom_id,
            component_asset_id,
            quantity,
            unit_of_measure_id: Some(1),
            bom_level,
            sequence_number: Some(1),
            notes: None,
            reference_designator_id: None,
        };
        let mut active = model.into_active_model();
        active.id = ActiveValue::NotSet;
        active
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_all_xboms(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = xboms_service::get_all_xboms(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_xbom_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = xboms_service::get_xbom_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_xbom(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `xboms::Model`
        let now = Utc::now().naive_utc();
        let mut model = xboms::Model {
            id: 1,
            asset_id: None,
            product_id: None,
            version: "1.0".to_string(),
            name: "Test XBOM".to_string(),
            description: Some("Test XBOM".to_string()),
            effective_date: None,
            status: XbomStatus::Active,
            created_by: None,
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let xbom = xboms_service::create_xbom(db, &active_model)
            .await
            .expect("Failed to create XBOM");
        assert_eq!(xbom.version, "1.0");
        assert_eq!(xbom.status, XbomStatus::Active);

        // 3. Exercise all 3 `Related` implementations in `models/xboms.rs`
        assert!(xbom.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(xbom.find_related(products::Entity).all(db).await.unwrap().is_empty());
        assert!(xbom.find_related(xbom_items::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = xboms_service::get_xbom_by_id(db, xbom.id)
            .await
            .expect("Failed to retrieve XBOM");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = xbom.id;
        model.version = "2.0".to_string();
        model.status = XbomStatus::Draft;

        let mut update_active = model.clone().into_active_model();
        update_active.version = ActiveValue::Set(model.version);
        update_active.status = ActiveValue::Set(model.status);

        let updated = xboms_service::update_xbom(db, xbom.id, &update_active)
            .await
            .expect("Failed to update XBOM");
        assert!(updated.is_some());
        let updated_xbom = updated.unwrap();
        assert_eq!(updated_xbom.version, "2.0");
        assert_eq!(updated_xbom.status, XbomStatus::Draft);

        // 6. Test edge case: update with empty strings
        model.version = "".to_string();
        model.description = Some("".to_string());
        model.status = XbomStatus::Draft;

        let mut update_active_empty = model.clone().into_active_model();
        update_active_empty.version = ActiveValue::Set(model.version);
        update_active_empty.description = ActiveValue::Set(model.description);

        let updated_empty = xboms_service::update_xbom(db, xbom.id, &update_active_empty)
            .await
            .expect("Failed to update with empty strings");
        assert!(updated_empty.is_some());
        let updated_empty_xbom = updated_empty.unwrap();
        assert_eq!(updated_empty_xbom.version, "");
        assert_eq!(updated_empty_xbom.description, Some("".to_string()));

        // 7. Test update on non-existent ID returns Ok(None)
        let missing_update = xboms_service::update_xbom(db, 999999, &update_active)
            .await
            .expect("Failed on non-existent update");
        assert!(missing_update.is_none());

        // 8. Delete the XBOM
        let deleted = xboms_service::delete_xbom(db, xbom.id)
            .await
            .expect("Failed to delete XBOM");
        assert!(deleted);
    }

    /**
    An asset owns at most one BOM. `uq_xboms_asset_id` is the enforcement;
    this covers the constraint and the two service reads that back the
    pickers built on top of it.
    */
    #[rstest]
    #[tokio::test]
    async fn test_one_bom_per_asset(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let now = Utc::now().naive_utc();

        // An asset the seed BOMs have not claimed, so the first insert below is
        // free to take it.
        let claimed: Vec<i32> = xboms_service::get_all_xboms(db)
            .await
            .expect("Failed to read XBOMs")
            .into_iter()
            .filter_map(|b| b.asset_id)
            .collect();
        let asset = assets_service::get_all_assets(db)
            .await
            .expect("Failed to read assets")
            .into_iter()
            .find(|a| !claimed.contains(&a.id))
            .expect("Seed data should leave at least one unclaimed asset");

        let claiming = |name: &str| {
            let model = xboms::Model {
                id: 0,
                asset_id: Some(asset.id),
                product_id: None,
                version: "1.0".to_string(),
                name: name.to_string(),
                description: None,
                effective_date: None,
                status: XbomStatus::Draft,
                created_by: None,
                created_at: now,
                updated_at: now,
            };
            let mut active = model.into_active_model();
            active.id = ActiveValue::NotSet;
            active.created_at = ActiveValue::NotSet;
            active.updated_at = ActiveValue::NotSet;
            active
        };

        xboms_service::create_xbom(db, &claiming("First claim"))
            .await
            .expect("First claim on a free asset should succeed");

        // The second claim is the theft this constraint exists to prevent.
        assert!(
            xboms_service::create_xbom(db, &claiming("Second claim")).await.is_err(),
            "uq_xboms_asset_id should reject a second BOM on the same asset"
        );

        assert!(
            xboms_service::find_xbom_for_asset(db, asset.id).await.expect("Failed to look up owner").is_some(),
            "The owning BOM should be findable by asset"
        );

        // The seed claims every BOM it plants, so the pool needs an unclaimed
        // row of our own for the assertion below to mean anything.
        xboms_service::create_xbom(db, &fixture_bom("Unclaimed pool entry", None))
            .await
            .expect("Failed to create unclaimed BOM");

        // The available pool is exactly the unclaimed rows.
        let available = xboms_service::get_available_xboms(db).await.expect("Failed to read available XBOMs");
        assert!(!available.is_empty(), "Unclaimed BOMs should remain in the pool");
        assert!(available.iter().all(|b| b.asset_id.is_none()));
    }

    /**
    Recursive roll-up: Σ child unit_cost × qty through nested BOMs. The
    unpriced rule under test — a priced leaf contributes cost; an unpriced
    leaf counts one; an unpriced child WITH a BOM recurses and adds the
    child's unpriced count once per line (not × qty). subS's BOM carries two
    unpriced leaves so the top's count (3) can only come from accumulation —
    collapsing a child's count to 1 would yield 2 here.
    */
    #[rstest]
    #[tokio::test]
    async fn test_rolled_up_costs(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let leaf_a = assets_service::create_asset(db, &fixture_asset("ROLLUP-A", "Priced Leaf A", Some(Decimal::from(10))))
            .await
            .expect("Failed to create leaf A");
        let leaf_b = assets_service::create_asset(db, &fixture_asset("ROLLUP-B", "Unpriced Leaf B", None))
            .await
            .expect("Failed to create leaf B");
        let leaf_c = assets_service::create_asset(db, &fixture_asset("ROLLUP-C", "Priced Leaf C", Some(Decimal::from(5))))
            .await
            .expect("Failed to create leaf C");
        let leaf_d = assets_service::create_asset(db, &fixture_asset("ROLLUP-D", "Unpriced Leaf D", None))
            .await
            .expect("Failed to create leaf D");
        let leaf_e = assets_service::create_asset(db, &fixture_asset("ROLLUP-E", "Unpriced Leaf E", None))
            .await
            .expect("Failed to create leaf E");
        let sub_s = assets_service::create_asset(db, &fixture_asset("ROLLUP-SUB", "Sub Assembly", None))
            .await
            .expect("Failed to create sub assembly");
        let top_s = assets_service::create_asset(db, &fixture_asset("ROLLUP-TOP", "Top Assembly", None))
            .await
            .expect("Failed to create top assembly");

        // subS's BOM: leafC ×3 priced, leafD + leafE unpriced → (15, 2).
        let sub_bom = xboms_service::create_xbom(db, &fixture_bom("Sub BOM", Some(sub_s.id)))
            .await
            .expect("Failed to create sub BOM");
        xbom_items_service::create_xbom_item(db, &fixture_item(sub_bom.id, Some(leaf_c.id), 3, BOMLevel::Part))
            .await
            .expect("Failed to create sub item");
        xbom_items_service::create_xbom_item(db, &fixture_item(sub_bom.id, Some(leaf_d.id), 1, BOMLevel::Part))
            .await
            .expect("Failed to create sub item");
        xbom_items_service::create_xbom_item(db, &fixture_item(sub_bom.id, Some(leaf_e.id), 1, BOMLevel::Part))
            .await
            .expect("Failed to create sub item");

        // topS's BOM: leafA ×2 priced, leafB ×1 unpriced leaf, subS ×1 sub-assembly.
        let top_bom = xboms_service::create_xbom(db, &fixture_bom("Top BOM", Some(top_s.id)))
            .await
            .expect("Failed to create top BOM");
        xbom_items_service::create_xbom_item(db, &fixture_item(top_bom.id, Some(leaf_a.id), 2, BOMLevel::Part))
            .await
            .expect("Failed to create top item");
        xbom_items_service::create_xbom_item(db, &fixture_item(top_bom.id, Some(leaf_b.id), 1, BOMLevel::Part))
            .await
            .expect("Failed to create top item");
        xbom_items_service::create_xbom_item(db, &fixture_item(top_bom.id, Some(sub_s.id), 1, BOMLevel::SubAssembly))
            .await
            .expect("Failed to create top item");

        // A claimed BOM whose only row is unpriced: zero total, one unpriced row.
        let empty_s = assets_service::create_asset(db, &fixture_asset("ROLLUP-EMPTY", "Empty Assembly", None))
            .await
            .expect("Failed to create empty assembly");
        let empty_bom = xboms_service::create_xbom(db, &fixture_bom("Empty BOM", Some(empty_s.id)))
            .await
            .expect("Failed to create empty BOM");
        xbom_items_service::create_xbom_item(db, &fixture_item(empty_bom.id, Some(leaf_b.id), 1, BOMLevel::Part))
            .await
            .expect("Failed to create empty item");

        let costs = xboms_service::rolled_up_costs(db).await.expect("Failed to roll up costs");

        // 10×2 + 0×1 + (5×3)×1 = 35
        let top = costs.get(&top_bom.id).expect("Top BOM should be keyed by its id");
        assert_eq!(top.total, Decimal::from(35));
        // leafB (1) + subS's subtree (leafD + leafE = 2), counted once per line.
        assert_eq!(top.unpriced_count, 3);

        // Each BOM shows its own subtree total.
        let sub = costs.get(&sub_bom.id).expect("Sub BOM should be keyed by its id");
        assert_eq!(sub.total, Decimal::from(15));
        assert_eq!(sub.unpriced_count, 2);

        // Direct-sum fields (the Edit-BOM card's metric): priced direct rows only.
        assert_eq!(top.direct_cost, Decimal::from(20)); // leafA 10×2
        assert_eq!(top.direct_unpriced, 2); // leafB + subS lines
        assert_eq!(sub.direct_cost, Decimal::from(15)); // leafC 5×3
        assert_eq!(sub.direct_unpriced, 2); // leafD + leafE

        // No-priced-rows BOM: zero total, one unpriced direct row.
        let empty = costs.get(&empty_bom.id).expect("Empty BOM should be keyed by its id");
        assert_eq!(empty.total, Decimal::ZERO);
        assert_eq!(empty.direct_cost, Decimal::ZERO);
        assert_eq!(empty.direct_unpriced, 1);
    }

    /**
    Asset value: a BOM-owning asset takes its BOM's rolled-up entry; a
    purchased asset without a BOM takes its unit cost; an asset with neither
    has no key at all (the UI renders "—").
    */
    #[rstest]
    #[tokio::test]
    async fn test_asset_values(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let leaf_a = assets_service::create_asset(db, &fixture_asset("AV-A", "Priced Leaf A", Some(Decimal::from(10))))
            .await
            .expect("Failed to create leaf A");
        let leaf_b = assets_service::create_asset(db, &fixture_asset("AV-B", "Unpriced Leaf B", None))
            .await
            .expect("Failed to create leaf B");
        let leaf_c = assets_service::create_asset(db, &fixture_asset("AV-C", "Priced Leaf C", Some(Decimal::from(5))))
            .await
            .expect("Failed to create leaf C");
        let leaf_d = assets_service::create_asset(db, &fixture_asset("AV-D", "Unpriced Leaf D", None))
            .await
            .expect("Failed to create leaf D");
        let leaf_e = assets_service::create_asset(db, &fixture_asset("AV-E", "Unpriced Leaf E", None))
            .await
            .expect("Failed to create leaf E");
        let sub_s = assets_service::create_asset(db, &fixture_asset("AV-SUB", "Sub Assembly", None))
            .await
            .expect("Failed to create sub assembly");
        let top_s = assets_service::create_asset(db, &fixture_asset("AV-TOP", "Top Assembly", None))
            .await
            .expect("Failed to create top assembly");
        let buy = assets_service::create_asset(db, &fixture_asset("AV-BUY", "Purchased Part", Some(Decimal::from(7))))
            .await
            .expect("Failed to create purchased asset");
        let ghost = assets_service::create_asset(db, &fixture_asset("AV-GHOST", "Unpriced No BOM", None))
            .await
            .expect("Failed to create ghost asset");

        let sub_bom = xboms_service::create_xbom(db, &fixture_bom("AV Sub BOM", Some(sub_s.id)))
            .await
            .expect("Failed to create sub BOM");
        xbom_items_service::create_xbom_item(db, &fixture_item(sub_bom.id, Some(leaf_c.id), 3, BOMLevel::Part))
            .await
            .expect("Failed to create sub item");
        xbom_items_service::create_xbom_item(db, &fixture_item(sub_bom.id, Some(leaf_d.id), 1, BOMLevel::Part))
            .await
            .expect("Failed to create sub item");
        xbom_items_service::create_xbom_item(db, &fixture_item(sub_bom.id, Some(leaf_e.id), 1, BOMLevel::Part))
            .await
            .expect("Failed to create sub item");

        let top_bom = xboms_service::create_xbom(db, &fixture_bom("AV Top BOM", Some(top_s.id)))
            .await
            .expect("Failed to create top BOM");
        xbom_items_service::create_xbom_item(db, &fixture_item(top_bom.id, Some(leaf_a.id), 2, BOMLevel::Part))
            .await
            .expect("Failed to create top item");
        xbom_items_service::create_xbom_item(db, &fixture_item(top_bom.id, Some(leaf_b.id), 1, BOMLevel::Part))
            .await
            .expect("Failed to create top item");
        xbom_items_service::create_xbom_item(db, &fixture_item(top_bom.id, Some(sub_s.id), 1, BOMLevel::SubAssembly))
            .await
            .expect("Failed to create top item");

        let values = xboms_service::asset_values(db).await.expect("Failed to compute asset values");

        assert_eq!(values[&top_s.id].total, Decimal::from(35));
        assert_eq!(values[&top_s.id].unpriced_count, 3);
        assert_eq!(values[&sub_s.id].total, Decimal::from(15));
        assert_eq!(values[&buy.id].total, Decimal::from(7));
        assert_eq!(values[&buy.id].unpriced_count, 0);
        assert!(values.get(&ghost.id).is_none());
    }

    /**
    Two claimed BOMs referencing each other's assets (A→B→A) are creatable
    through the UI — uq_xboms_asset_id stops two BOMs per asset, not cycles
    across assets. The walk must terminate and neutralise the cycle at (0, 0)
    rather than stack-overflowing the list endpoint.
    */
    #[rstest]
    #[tokio::test]
    async fn test_rolled_up_costs_cycle_terminates(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let asset_a = assets_service::create_asset(db, &fixture_asset("CYCLE-A", "Cycle A", None))
            .await
            .expect("Failed to create cycle asset A");
        let asset_b = assets_service::create_asset(db, &fixture_asset("CYCLE-B", "Cycle B", None))
            .await
            .expect("Failed to create cycle asset B");

        let bom_a = xboms_service::create_xbom(db, &fixture_bom("Cycle BOM A", Some(asset_a.id)))
            .await
            .expect("Failed to create cycle BOM A");
        let bom_b = xboms_service::create_xbom(db, &fixture_bom("Cycle BOM B", Some(asset_b.id)))
            .await
            .expect("Failed to create cycle BOM B");

        // BOM A consumes B; BOM B consumes A.
        xbom_items_service::create_xbom_item(db, &fixture_item(bom_a.id, Some(asset_b.id), 1, BOMLevel::SubAssembly))
            .await
            .expect("Failed to create cycle item");
        xbom_items_service::create_xbom_item(db, &fixture_item(bom_b.id, Some(asset_a.id), 1, BOMLevel::SubAssembly))
            .await
            .expect("Failed to create cycle item");

        // Returns Ok with neutralised totals instead of hanging or overflowing.
        let costs = xboms_service::rolled_up_costs(db).await.expect("Cycle should terminate, not error");
        for bom_id in [bom_a.id, bom_b.id] {
            let cost = costs.get(&bom_id).expect("Both BOMs should be keyed");
            assert_eq!(cost.total, Decimal::ZERO);
            assert_eq!(cost.unpriced_count, 0);
        }
    }
}
