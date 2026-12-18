//! Integration tests for work_orders_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use chrono::Utc;
use crate::common::{test_db, TestDb};
use rust_decimal::Decimal;

#[cfg(test)]
mod work_orders_service_tests {
    use super::*;
    use crucible_backend::models::{
        assets, assets::AssetStatus, products, users, work_centers, work_orders, work_orders::WorkOrderStatus,
    };
    use crucible_backend::services::{assets_service, work_orders_service};
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    /// Minimal asset fixture — mirrors assets_api_test.rs's helper. Needed
    /// because `find_related(assets)` joins on the row, not just the id.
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

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_orders(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = work_orders_service::get_all_work_orders(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_order_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = work_orders_service::get_work_order_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_work_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // work_orders.asset_id has no FK: Some(1) always inserted, and only
        // "resolved" while seed ASSET-001 (id=1) existed. Own the row instead.
        let asset = assets_service::create_asset(db, &fixture_asset("WO-FIX-001", "Work Order Fixture"))
            .await
            .expect("Failed to create fixture asset");

        let now = Utc::now().naive_local();
        let mut model = work_orders::Model {
            id: 1,
            work_order_number: "WO-001".to_string(),
            work_instruction_id: None,
            // No center: d20261217_030 seeds five, and a hardcoded id would now
            // resolve to one of them instead of proving the link is optional.
            work_center_id: None,
            product_id: Some(1),
            asset_id: Some(asset.id),
            quantity: Decimal::from(100),
            priority: "medium".to_string(),
            status: WorkOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            assigned_to: Some(1),
            notes: Some("Test work order".to_string()),
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let wo = work_orders_service::create_work_order(db, &active_model)
            .await
            .expect("Failed to create work order");
        assert_eq!(wo.work_order_number, "WO-001");
        assert_eq!(wo.status, WorkOrderStatus::Pending);
        assert_eq!(wo.quantity, Decimal::from(100));

        // 3. Exercise all `Related` implementations in `models/work_orders.rs`
        assert!(wo.find_related(products::Entity).all(db).await.unwrap().is_empty());
        // The work order points at the fixture asset created above — exactly 1.
        assert!(wo.find_related(assets::Entity).all(db).await.unwrap().len() == 1);
        assert!(wo.find_related(work_centers::Entity).all(db).await.unwrap().is_empty());
        assert!(wo.find_related(users::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = work_orders_service::get_work_order_by_id(db, wo.id)
            .await
            .expect("Failed to retrieve work order");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = wo.id;
        model.work_order_number = "WO-002".to_string();
        model.status = WorkOrderStatus::Completed;
        model.quantity = Decimal::from(150);

        let mut update_active = model.clone().into_active_model();
        update_active.work_order_number = ActiveValue::Set(model.work_order_number);
        update_active.status = ActiveValue::Set(model.status);
        update_active.quantity = ActiveValue::Set(model.quantity);

        let updated = work_orders_service::update_work_order(db, wo.id, &update_active)
            .await
            .expect("Failed to update work order");
        assert!(updated.is_some());
        let updated_wo = updated.unwrap();
        assert_eq!(updated_wo.work_order_number, "WO-002");
        assert_eq!(updated_wo.status, WorkOrderStatus::Completed);
        assert_eq!(updated_wo.quantity, Decimal::from(150));

        // 6. Test edge case: update with empty strings
        model.work_order_number = "".to_string();
        model.notes = Some("".to_string());
        model.status = WorkOrderStatus::Pending;

        let mut update_active_empty = model.clone().into_active_model();
        update_active_empty.work_order_number = ActiveValue::Set(model.work_order_number);
        update_active_empty.notes = ActiveValue::Set(model.notes);

        let updated_empty = work_orders_service::update_work_order(db, wo.id, &update_active_empty)
            .await
            .expect("Failed to update with empty strings");
        assert!(updated_empty.is_some());
        let updated_empty_wo = updated_empty.unwrap();
        assert_eq!(updated_empty_wo.work_order_number, "");
        assert_eq!(updated_empty_wo.notes, Some("".to_string()));

        // 7. Test update on non-existent ID returns Ok(None)
        let missing_update = work_orders_service::update_work_order(db, 999999, &update_active)
            .await
            .expect("Failed on non-existent update");
        assert!(missing_update.is_none());

        // 8. Delete the work order
        let deleted = work_orders_service::delete_work_order(db, wo.id)
            .await
            .expect("Failed to delete work order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_partial_field_updates_work_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_local();
        let model = work_orders::Model {
            id: 1,
            work_order_number: "WO-003".to_string(),
            work_instruction_id: None,
            priority: "medium".to_string(),
            product_id: Some(2),
            asset_id: Some(2),
            quantity: Decimal::from(200),
            status: WorkOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            work_center_id: Some(2),
            assigned_to: Some(2),
            notes: Some("Test partial updates".to_string()),
            created_at: now,
            updated_at: now,
        };

        // Create work order
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let wo = work_orders_service::create_work_order(db, &active_model)
            .await
            .expect("Failed to create work order");

        // Test 1: Update only some fields (partial update)
        let mut partial_update_model = model.clone().into_active_model();
        partial_update_model.work_order_number = ActiveValue::Set("WO-003-PARTIAL".to_string());
        partial_update_model.status = ActiveValue::NotSet; // This field should remain unchanged
        partial_update_model.quantity = ActiveValue::Set(Decimal::from(250)); // Update quantity

        let updated = work_orders_service::update_work_order(db, wo.id, &partial_update_model)
            .await
            .expect("Failed to update with partial fields");
        assert!(updated.is_some());
        let updated_wo = updated.unwrap();
        assert_eq!(updated_wo.work_order_number, "WO-003-PARTIAL");
        assert_eq!(updated_wo.quantity, Decimal::from(250));
        // Status should remain the same as originally set
        assert_eq!(updated_wo.status, WorkOrderStatus::Pending);

        // Test 2: Update with all fields set to None/NotSet (should preserve existing values)
        let mut no_update_model = model.clone().into_active_model();
        no_update_model.work_order_number = ActiveValue::NotSet;
        no_update_model.quantity = ActiveValue::NotSet;
        no_update_model.status = ActiveValue::NotSet;

        let updated_no = work_orders_service::update_work_order(db, wo.id, &no_update_model)
            .await
            .expect("Failed to update with no changes");
        assert!(updated_no.is_some());
        let updated_no_wo = updated_no.unwrap();
        // All fields should remain unchanged
        assert_eq!(updated_no_wo.work_order_number, "WO-003-PARTIAL");
        assert_eq!(updated_no_wo.quantity, Decimal::from(250));
        assert_eq!(updated_no_wo.status, WorkOrderStatus::Pending);

        // Clean up
        let deleted = work_orders_service::delete_work_order(db, wo.id)
            .await
            .expect("Failed to delete work order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_boundary_conditions_work_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_local();
        let model = work_orders::Model {
            id: 1,
            work_order_number: "WO-004".to_string(),
            work_instruction_id: None,
            priority: "medium".to_string(),
            product_id: Some(3),
            asset_id: Some(3),
            quantity: Decimal::from(300),
            status: WorkOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            work_center_id: Some(3),
            assigned_to: Some(3),
            notes: Some("Test boundary conditions".to_string()),
            created_at: now,
            updated_at: now,
        };

        // Create work order
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let wo = work_orders_service::create_work_order(db, &active_model)
            .await
            .expect("Failed to create work order");

        // Test boundary condition: zero quantity
        let mut boundary_update_model = model.clone().into_active_model();
        boundary_update_model.quantity = ActiveValue::Set(Decimal::from(0)); // Zero value

        let updated = work_orders_service::update_work_order(db, wo.id, &boundary_update_model)
            .await
            .expect("Failed to update with zero quantity");
        assert!(updated.is_some());
        let updated_wo = updated.unwrap();
        assert_eq!(updated_wo.quantity, Decimal::from(0));

        // Test boundary condition: large quantity
        let mut large_quantity_update_model = model.clone().into_active_model();
        large_quantity_update_model.quantity = ActiveValue::Set(Decimal::from(999999)); // Large value

        let updated_large = work_orders_service::update_work_order(db, wo.id, &large_quantity_update_model)
            .await
            .expect("Failed to update with large quantity");
        assert!(updated_large.is_some());
        let updated_large_wo = updated_large.unwrap();
        assert_eq!(updated_large_wo.quantity, Decimal::from(999999));

        // Clean up
        let deleted = work_orders_service::delete_work_order(db, wo.id)
            .await
            .expect("Failed to delete work order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_work_order_with_null_fields(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_local();
        let model = work_orders::Model {
            id: 1,
            work_order_number: "WO-005".to_string(),
            work_instruction_id: None,
            work_center_id: None, // Test null field
            product_id: None,    // Test null field
            asset_id: None,      // Test null field
            quantity: Decimal::from(100),
            priority: "high".to_string(),
            status: WorkOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            assigned_to: None,   // Test null field
            notes: None,         // Test null field
            created_at: now,
            updated_at: now,
        };

        // Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let wo = work_orders_service::create_work_order(db, &active_model)
            .await
            .expect("Failed to create work order with null fields");

        assert_eq!(wo.work_order_number, "WO-005");
        assert_eq!(wo.work_center_id, None);
        assert_eq!(wo.product_id, None);
        assert_eq!(wo.asset_id, None);
        assert_eq!(wo.assigned_to, None);
        assert_eq!(wo.notes, None);

        // Clean up
        let deleted = work_orders_service::delete_work_order(db, wo.id)
            .await
            .expect("Failed to delete work order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_update_nonexistent_work_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Try to update a work order that doesn't exist
        let model = work_orders::Model {
            id: 1,
            work_order_number: "WO-006".to_string(),
            work_instruction_id: None,
            work_center_id: Some(1),
            product_id: Some(1),
            asset_id: Some(1),
            quantity: Decimal::from(100),
            priority: "medium".to_string(),
            status: WorkOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            assigned_to: Some(1),
            notes: Some("Test update non-existent".to_string()),
            created_at: Utc::now().naive_local(),
            updated_at: Utc::now().naive_local(),
        };

        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        // This should return Ok(None) for non-existent work order
        let result = work_orders_service::update_work_order(db, 999999, &active_model).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_delete_nonexistent_work_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Try to delete a work order that doesn't exist
        let result = work_orders_service::delete_work_order(db, 999999).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), false); // Should return false for non-existent work order
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_orders_with_multiple_entries(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create multiple work orders to test get_all
        let now = Utc::now().naive_local();

        // First work order
        let model1 = work_orders::Model {
            id: 1,
            work_order_number: "WO-007".to_string(),
            work_instruction_id: None,
            work_center_id: Some(1),
            product_id: Some(1),
            asset_id: Some(1),
            quantity: Decimal::from(100),
            priority: "medium".to_string(),
            status: WorkOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            assigned_to: Some(1),
            notes: Some("First work order".to_string()),
            created_at: now,
            updated_at: now,
        };

        let mut active_model1 = model1.clone().into_active_model();
        active_model1.id = ActiveValue::NotSet;
        active_model1.created_at = ActiveValue::NotSet;
        active_model1.updated_at = ActiveValue::NotSet;

        let wo1 = work_orders_service::create_work_order(db, &active_model1)
            .await
            .expect("Failed to create first work order");

        // Second work order
        let model2 = work_orders::Model {
            id: 2,
            work_order_number: "WO-008".to_string(),
            work_instruction_id: None,
            work_center_id: Some(2),
            product_id: Some(2),
            asset_id: Some(2),
            quantity: Decimal::from(200),
            priority: "high".to_string(),
            status: WorkOrderStatus::InProgress,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            assigned_to: Some(2),
            notes: Some("Second work order".to_string()),
            created_at: now,
            updated_at: now,
        };

        let mut active_model2 = model2.clone().into_active_model();
        active_model2.id = ActiveValue::NotSet;
        active_model2.created_at = ActiveValue::NotSet;
        active_model2.updated_at = ActiveValue::NotSet;

        let wo2 = work_orders_service::create_work_order(db, &active_model2)
            .await
            .expect("Failed to create second work order");

        // Get all work orders
        let all_work_orders = work_orders_service::get_all_work_orders(db).await;
        assert!(all_work_orders.is_ok());
        let work_orders = all_work_orders.unwrap();

        // Should have at least 2 work orders (the ones we created plus potentially others)
        assert!(!work_orders.is_empty());

        // Clean up
        let deleted1 = work_orders_service::delete_work_order(db, wo1.id).await.expect("Failed to delete first work order");
        let deleted2 = work_orders_service::delete_work_order(db, wo2.id).await.expect("Failed to delete second work order");
        assert!(deleted1);
        assert!(deleted2);
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_work_order_with_invalid_data(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a work order with invalid data (empty work order number)
        let now = Utc::now().naive_local();
        let model = work_orders::Model {
            id: 1,
            work_order_number: "".to_string(), // Invalid empty string
            work_instruction_id: None,
            work_center_id: Some(1),
            product_id: Some(1),
            asset_id: Some(1),
            quantity: Decimal::from(100),
            priority: "medium".to_string(),
            status: WorkOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            assigned_to: Some(1),
            notes: Some("Test invalid data".to_string()),
            created_at: now,
            updated_at: now,
        };

        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        // This should succeed (database constraints handle validation)
        let wo = work_orders_service::create_work_order(db, &active_model)
            .await
            .expect("Failed to create work order with empty string");

        assert_eq!(wo.work_order_number, "");

        // Clean up
        let deleted = work_orders_service::delete_work_order(db, wo.id)
            .await
            .expect("Failed to delete work order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_update_work_order_with_invalid_data(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // First create a valid work order
        let now = Utc::now().naive_local();
        let model = work_orders::Model {
            id: 1,
            work_order_number: "WO-009".to_string(),
            work_instruction_id: None,
            work_center_id: Some(1),
            product_id: Some(1),
            asset_id: Some(1),
            quantity: Decimal::from(100),
            priority: "medium".to_string(),
            status: WorkOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            assigned_to: Some(1),
            notes: Some("Test update with invalid data".to_string()),
            created_at: now,
            updated_at: now,
        };

        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let wo = work_orders_service::create_work_order(db, &active_model)
            .await
            .expect("Failed to create work order");

        // Update with invalid data (empty string for work order number)
        let mut update_model = model.clone().into_active_model();
        update_model.work_order_number = ActiveValue::Set("".to_string());

        let updated = work_orders_service::update_work_order(db, wo.id, &update_model)
            .await
            .expect("Failed to update with empty string");
        assert!(updated.is_some());
        let updated_wo = updated.unwrap();
        assert_eq!(updated_wo.work_order_number, "");

        // Clean up
        let deleted = work_orders_service::delete_work_order(db, wo.id)
            .await
            .expect("Failed to delete work order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_delete_work_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a work order first
        let now = Utc::now().naive_local();
        let model = work_orders::Model {
            id: 1,
            work_order_number: "WO-009".to_string(),
            work_instruction_id: None,
            work_center_id: Some(1),
            product_id: Some(1),
            asset_id: Some(1),
            quantity: Decimal::from(100),
            priority: "medium".to_string(),
            status: WorkOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            assigned_to: Some(1),
            notes: Some("Test update with invalid data".to_string()),
            created_at: now,
            updated_at: now,
        };

        let active_model = model.into_active_model();
        let created_work_order = work_orders_service::create_work_order(db, &active_model)
            .await
            .expect("Failed to create work order");

        // Delete the work order
        let result = work_orders_service::delete_work_order(db, created_work_order.id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), true); // Should return true when successfully deleted

        // Verify it's actually deleted by trying to get it
        let retrieved = work_orders_service::get_work_order_by_id(db, created_work_order.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_none());
    }
}
