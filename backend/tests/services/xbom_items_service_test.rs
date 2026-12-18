//! Integration tests for xbom_items_service module
//!
//! Tests all CRUD operations against a fresh migrated database per test.
//! Every test is self-contained: it creates its own asset and BOM fixtures and
//! uses the returned ids, so no test depends on seed rows.

use chrono::Utc;
use rstest::*;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod xbom_items_service_tests {
    use super::*;
    use crucible_backend::models::{assets, assets::AssetStatus, xbom_items, xbom_items::BOMLevel, xboms};
    use crucible_backend::models::xboms::XbomStatus;
    use crucible_backend::services::{assets_service, xbom_items_service, xboms_service};
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    /// Minimal asset fixture — mirrors assets_api_test.rs's helper.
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

    /// Unclaimed-BOM fixture — claiming() style from xboms_service_test.rs.
    fn fixture_bom(name: &str) -> xboms::ActiveModel {
        let now = Utc::now().naive_utc();
        let model = xboms::Model {
            id: 0,
            asset_id: None,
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

    #[rstest]
    #[tokio::test]
    async fn test_get_all_xbom_items(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = xbom_items_service::get_all_xbom_items(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_xbom_item_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = xbom_items_service::get_xbom_item_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_xbom_item(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Own fixtures: the item points at our BOM and our component assets.
        let component_a = assets_service::create_asset(db, &fixture_asset("XBOM-ITEM-A", "Component A"))
            .await
            .expect("Failed to create fixture asset");
        let component_b = assets_service::create_asset(db, &fixture_asset("XBOM-ITEM-B", "Component B"))
            .await
            .expect("Failed to create fixture asset");
        let bom_1 = xboms_service::create_xbom(db, &fixture_bom("Fixture BOM 1"))
            .await
            .expect("Failed to create fixture BOM");
        let bom_2 = xboms_service::create_xbom(db, &fixture_bom("Fixture BOM 2"))
            .await
            .expect("Failed to create fixture BOM");

        let mut model = xbom_items::Model {
            id: 1,
            xbom_id: bom_1.id,
            component_asset_id: Some(component_a.id),
            quantity: 100,
            unit_of_measure_id: Some(1),
            bom_level: BOMLevel::FinalProduct,
            sequence_number: Some(1),
            notes: Some("Test XBOM item".to_string()),
            reference_designator_id: None,
        };

        // Create xbom item
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;

        let item = xbom_items_service::create_xbom_item(db, &active_model)
            .await
            .expect("Failed to create xbom item");
        assert_eq!(item.xbom_id, bom_1.id);
        assert_eq!(item.quantity, 100);
        assert_eq!(item.unit_of_measure_id, Some(1));

        // Exercise both `Related` implementations in `models/xbom_items.rs`
        // The item points at the fixture BOM created above.
        assert!(item.find_related(xboms::Entity).all(db).await.unwrap().len() == 1);
        // The item's component_asset_id is the fixture asset created above.
        assert!(item.find_related(assets::Entity).all(db).await.unwrap().len() == 1);

        // Retrieve by ID
        let retrieved = xbom_items_service::get_xbom_item_by_id(db, item.id)
            .await
            .expect("Failed to retrieve xbom item");
        assert!(retrieved.is_some());

        // Update the xbom item with all fields set to valid values
        model.id = item.id;
        model.xbom_id = bom_2.id;
        model.component_asset_id = Some(component_b.id);
        model.quantity = 150;
        model.unit_of_measure_id = Some(2);
        model.bom_level = BOMLevel::SubAssembly;
        model.sequence_number = Some(2);
        model.notes = Some("Updated XBOM item".to_string());

        let mut update_active = model.clone().into_active_model();
        update_active.xbom_id = ActiveValue::Set(model.xbom_id);
        update_active.component_asset_id = ActiveValue::Set(model.component_asset_id);
        update_active.quantity = ActiveValue::Set(model.quantity);
        update_active.unit_of_measure_id = ActiveValue::Set(model.unit_of_measure_id);
        update_active.bom_level = ActiveValue::Set(model.bom_level);
        update_active.sequence_number = ActiveValue::Set(model.sequence_number);
        update_active.notes = ActiveValue::Set(model.notes);

        let updated = xbom_items_service::update_xbom_item(db, item.id, &update_active)
            .await
            .expect("Failed to update xbom item");
        assert!(updated.is_some());
        let updated_item = updated.unwrap();
        assert_eq!(updated_item.xbom_id, bom_2.id);
        assert_eq!(updated_item.component_asset_id, Some(component_b.id));
        assert_eq!(updated_item.quantity, 150);
        assert_eq!(updated_item.unit_of_measure_id, Some(2));
        assert_eq!(updated_item.bom_level, BOMLevel::SubAssembly);
        assert_eq!(updated_item.sequence_number, Some(2));
        assert_eq!(updated_item.notes, Some("Updated XBOM item".to_string()));

        // Test update on non-existent ID returns Ok(None)
        let missing_update = xbom_items_service::update_xbom_item(db, 999999, &update_active)
            .await
            .expect("Failed on non-existent update");
        assert!(missing_update.is_none());

        // Delete the xbom item
        let deleted = xbom_items_service::delete_xbom_item(db, item.id)
            .await
            .expect("Failed to delete xbom item");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_comprehensive_boundary_conditions_xbom_item(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Own fixtures: three BOMs and two component assets, so every update
        // below moves the item between rows this test created.
        let component_a = assets_service::create_asset(db, &fixture_asset("XBOM-BOUND-A", "Boundary Component A"))
            .await
            .expect("Failed to create fixture asset");
        let component_b = assets_service::create_asset(db, &fixture_asset("XBOM-BOUND-B", "Boundary Component B"))
            .await
            .expect("Failed to create fixture asset");
        let bom_1 = xboms_service::create_xbom(db, &fixture_bom("Boundary BOM 1"))
            .await
            .expect("Failed to create fixture BOM");
        let bom_2 = xboms_service::create_xbom(db, &fixture_bom("Boundary BOM 2"))
            .await
            .expect("Failed to create fixture BOM");
        let bom_3 = xboms_service::create_xbom(db, &fixture_bom("Boundary BOM 3"))
            .await
            .expect("Failed to create fixture BOM");

        let model = xbom_items::Model {
            id: 1,
            xbom_id: bom_1.id,
            component_asset_id: Some(component_a.id),
            quantity: 100,
            unit_of_measure_id: Some(1),
            bom_level: BOMLevel::FinalProduct,
            sequence_number: Some(1),
            notes: Some("Test comprehensive boundary conditions".to_string()),
            reference_designator_id: None,
        };

        // Create xbom item
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;

        let item = xbom_items_service::create_xbom_item(db, &active_model)
            .await
            .expect("Failed to create xbom item");

        // Test 1: Update with all fields set to None/NotSet (should preserve existing values)
        let mut no_update_model = model.clone().into_active_model();
        no_update_model.xbom_id = ActiveValue::NotSet;
        no_update_model.component_asset_id = ActiveValue::NotSet;
        no_update_model.quantity = ActiveValue::NotSet;
        no_update_model.unit_of_measure_id = ActiveValue::NotSet;
        no_update_model.bom_level = ActiveValue::NotSet;
        no_update_model.sequence_number = ActiveValue::NotSet;
        no_update_model.notes = ActiveValue::NotSet;

        let updated_no = xbom_items_service::update_xbom_item(db, item.id, &no_update_model)
            .await
            .expect("Failed to update with no changes");
        assert!(updated_no.is_some());
        let updated_no_item = updated_no.unwrap();
        // All fields should remain unchanged
        assert_eq!(updated_no_item.xbom_id, bom_1.id);
        assert_eq!(updated_no_item.component_asset_id, Some(component_a.id));
        assert_eq!(updated_no_item.quantity, 100);
        assert_eq!(updated_no_item.unit_of_measure_id, Some(1));
        assert_eq!(updated_no_item.bom_level, BOMLevel::FinalProduct);
        assert_eq!(updated_no_item.sequence_number, Some(1));

        // Test 2: Update with only some fields set to None/NotSet
        let mut partial_update_model = model.clone().into_active_model();
        partial_update_model.xbom_id = ActiveValue::Set(bom_2.id); // Should update
        partial_update_model.component_asset_id = ActiveValue::NotSet; // Should remain unchanged
        partial_update_model.quantity = ActiveValue::Set(200); // Should update to 200
        partial_update_model.unit_of_measure_id = ActiveValue::NotSet; // Should remain unchanged (1)
        partial_update_model.bom_level = ActiveValue::Set(BOMLevel::Part); // Should update to Part
        partial_update_model.sequence_number = ActiveValue::NotSet; // Should remain unchanged (1)
        partial_update_model.notes = ActiveValue::Set(Some("Partial update test".to_string())); // Should update

        let updated_partial = xbom_items_service::update_xbom_item(db, item.id, &partial_update_model)
            .await
            .expect("Failed to update with partial changes");
        assert!(updated_partial.is_some());
        let updated_partial_item = updated_partial.unwrap();
        assert_eq!(updated_partial_item.xbom_id, bom_2.id);
        assert_eq!(updated_partial_item.component_asset_id, Some(component_a.id)); // Should remain unchanged
        assert_eq!(updated_partial_item.quantity, 200);
        assert_eq!(updated_partial_item.unit_of_measure_id, Some(1)); // Should remain unchanged
        assert_eq!(updated_partial_item.bom_level, BOMLevel::Part);
        assert_eq!(updated_partial_item.sequence_number, Some(1)); // Should remain unchanged
        assert_eq!(updated_partial_item.notes, Some("Partial update test".to_string()));

        // Test 3: Update with all fields set to valid values
        let mut full_update_model = model.clone().into_active_model();
        full_update_model.xbom_id = ActiveValue::Set(bom_3.id);
        full_update_model.component_asset_id = ActiveValue::Set(Some(component_b.id));
        full_update_model.quantity = ActiveValue::Set(300);
        full_update_model.unit_of_measure_id = ActiveValue::Set(Some(3));
        full_update_model.bom_level = ActiveValue::Set(BOMLevel::Part);
        full_update_model.sequence_number = ActiveValue::Set(Some(4));
        full_update_model.notes = ActiveValue::Set(Some("Full update test".to_string()));

        let updated_full = xbom_items_service::update_xbom_item(db, item.id, &full_update_model)
            .await
            .expect("Failed to update with full changes");
        assert!(updated_full.is_some());
        let updated_full_item = updated_full.unwrap();
        assert_eq!(updated_full_item.xbom_id, bom_3.id);
        assert_eq!(updated_full_item.component_asset_id, Some(component_b.id));
        assert_eq!(updated_full_item.quantity, 300);
        assert_eq!(updated_full_item.unit_of_measure_id, Some(3));
        assert_eq!(updated_full_item.bom_level, BOMLevel::Part);
        assert_eq!(updated_full_item.sequence_number, Some(4));
        assert_eq!(updated_full_item.notes, Some("Full update test".to_string()));

        // Test 4: Update with component_asset_id set to None
        let mut none_update_model = model.clone().into_active_model();
        none_update_model.component_asset_id = ActiveValue::Set(None); // Should update to None

        let updated_none = xbom_items_service::update_xbom_item(db, item.id, &none_update_model)
            .await
            .expect("Failed to update with None component_asset_id");
        assert!(updated_none.is_some());
        let updated_none_item = updated_none.unwrap();
        assert_eq!(updated_none_item.component_asset_id, None);

        // Clean up
        let deleted = xbom_items_service::delete_xbom_item(db, item.id)
            .await
            .expect("Failed to delete xbom item");
        assert!(deleted);
    }
}
