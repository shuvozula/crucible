//! Integration tests for manufacturing_orders_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use chrono::{Utc, SubsecRound};
use crate::common::{test_db, TestDb};
use rust_decimal::Decimal;

#[cfg(test)]
mod manufacturing_orders_service_tests {
    use super::*;
    use crucible_backend::models::{manufacturing_orders, manufacturing_orders::ManufacturingOrderStatus, assets, work_orders, products, work_centers, users, production_runs};
    use crucible_backend::services::manufacturing_orders_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_manufacturing_orders(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = manufacturing_orders_service::get_all_manufacturing_orders(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_manufacturing_order_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = manufacturing_orders_service::get_manufacturing_order_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_manufacturing_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_local();
        let mut model = manufacturing_orders::Model {
            id: 1,
            mo_number: "MO-001".to_string(),
            work_order_id: None,
            product_id: None,
            asset_id: None,
            quantity: Decimal::from(100),
            status: ManufacturingOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            work_center_id: None,
            assigned_to: None,
            notes: Some("Test manufacturing order".to_string()),
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let mo = manufacturing_orders_service::create_manufacturing_order(db, &active_model)
            .await
            .expect("Failed to create manufacturing order");
        assert_eq!(mo.mo_number, "MO-001");
        assert_eq!(mo.status, ManufacturingOrderStatus::Pending);
        assert_eq!(mo.quantity, Decimal::from(100));

        // 3. Exercise all 6 `Related` implementations in `models/manufacturing_orders.rs`
        assert!(mo.find_related(work_orders::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(products::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(work_centers::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(users::Entity).all(db).await.unwrap().is_empty());
        assert!(mo.find_related(production_runs::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = manufacturing_orders_service::get_manufacturing_order_by_id(db, mo.id)
            .await
            .expect("Failed to retrieve manufacturing order");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = mo.id;
        model.mo_number = "MO-002".to_string();
        model.status = ManufacturingOrderStatus::Completed;
        model.quantity = Decimal::from(150);

        let mut update_active = model.clone().into_active_model();
        update_active.mo_number = ActiveValue::Set(model.mo_number);
        update_active.status = ActiveValue::Set(model.status);
        update_active.quantity = ActiveValue::Set(model.quantity);

        let updated = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &update_active)
            .await
            .expect("Failed to update manufacturing order");
        assert!(updated.is_some());
        let updated_mo = updated.unwrap();
        assert_eq!(updated_mo.mo_number, "MO-002");
        assert_eq!(updated_mo.status, ManufacturingOrderStatus::Completed);
        assert_eq!(updated_mo.quantity, Decimal::from(150));

        // 6. Test edge case: update with empty strings
        model.mo_number = "".to_string();
        model.notes = Some("".to_string());
        // Status is now an enum and cannot be empty string

        let mut update_active_empty = model.clone().into_active_model();
        update_active_empty.mo_number = ActiveValue::Set(model.mo_number);
        update_active_empty.notes = ActiveValue::Set(model.notes);

        let updated_empty = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &update_active_empty)
            .await
            .expect("Failed to update with empty strings");
        assert!(updated_empty.is_some());
        let updated_empty_mo = updated_empty.unwrap();
        assert_eq!(updated_empty_mo.mo_number, "");
        assert_eq!(updated_empty_mo.notes, Some("".to_string()));

        // 7. Test update on non-existent ID returns Ok(None)
        let missing_update = manufacturing_orders_service::update_manufacturing_order(db, 999999, &update_active)
            .await
            .expect("Failed on non-existent update");
        assert!(missing_update.is_none());

        // 8. Delete the manufacturing order
        let deleted = manufacturing_orders_service::delete_manufacturing_order(db, mo.id)
            .await
            .expect("Failed to delete manufacturing order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_partial_field_updates_manufacturing_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_local();
        let model = manufacturing_orders::Model {
            id: 1,
            mo_number: "MO-003".to_string(),
            work_order_id: None,
            product_id: None,
            asset_id: None,
            quantity: Decimal::from(200),
            status: ManufacturingOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            work_center_id: None,
            assigned_to: None,
            notes: Some("Test partial updates".to_string()),
            created_at: now,
            updated_at: now,
        };

        // Create manufacturing order
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let mo = manufacturing_orders_service::create_manufacturing_order(db, &active_model)
            .await
            .expect("Failed to create manufacturing order");

        // Test 1: Update only some fields (partial update)
        let mut partial_update_model = model.clone().into_active_model();
        partial_update_model.mo_number = ActiveValue::Set("MO-003-PARTIAL".to_string());
        partial_update_model.status = ActiveValue::NotSet; // This field should remain unchanged
        partial_update_model.quantity = ActiveValue::Set(Decimal::from(250)); // Update quantity

        let updated = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &partial_update_model)
            .await
            .expect("Failed to update with partial fields");
        assert!(updated.is_some());
        let updated_mo = updated.unwrap();
        assert_eq!(updated_mo.mo_number, "MO-003-PARTIAL");
        assert_eq!(updated_mo.quantity, Decimal::from(250));
        // Status should remain the same as originally set
        assert_eq!(updated_mo.status, ManufacturingOrderStatus::Pending);

        // Test 2: Update with all fields set to None/NotSet (should preserve existing values)
        let mut no_update_model = model.clone().into_active_model();
        no_update_model.mo_number = ActiveValue::NotSet;
        no_update_model.quantity = ActiveValue::NotSet;
        no_update_model.status = ActiveValue::NotSet;

        let updated_no = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &no_update_model)
            .await
            .expect("Failed to update with no changes");
        assert!(updated_no.is_some());
        let updated_no_mo = updated_no.unwrap();
        // All fields should remain unchanged
        assert_eq!(updated_no_mo.mo_number, "MO-003-PARTIAL");
        assert_eq!(updated_no_mo.quantity, Decimal::from(250));
        assert_eq!(updated_no_mo.status, ManufacturingOrderStatus::Pending);

        // Clean up
        let deleted = manufacturing_orders_service::delete_manufacturing_order(db, mo.id)
            .await
            .expect("Failed to delete manufacturing order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_boundary_conditions_manufacturing_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_local();
        let model = manufacturing_orders::Model {
            id: 1,
            mo_number: "MO-004".to_string(),
            work_order_id: None,
            product_id: None,
            asset_id: None,
            quantity: Decimal::from(300),
            status: ManufacturingOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            work_center_id: None,
            assigned_to: None,
            notes: Some("Test boundary conditions".to_string()),
            created_at: now,
            updated_at: now,
        };

        // Create manufacturing order
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let mo = manufacturing_orders_service::create_manufacturing_order(db, &active_model)
            .await
            .expect("Failed to create manufacturing order");

        // Test boundary condition: zero quantity
        let mut boundary_update_model = model.clone().into_active_model();
        boundary_update_model.quantity = ActiveValue::Set(Decimal::from(0)); // Zero value

        let updated = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &boundary_update_model)
            .await
            .expect("Failed to update with zero quantity");
        assert!(updated.is_some());
        let updated_mo = updated.unwrap();
        assert_eq!(updated_mo.quantity, Decimal::from(0));

        // Test boundary condition: large quantity
        let mut large_quantity_update_model = model.clone().into_active_model();
        large_quantity_update_model.quantity = ActiveValue::Set(Decimal::from(999999)); // Large value

        let updated_large = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &large_quantity_update_model)
            .await
            .expect("Failed to update with large quantity");
        assert!(updated_large.is_some());
        let updated_large_mo = updated_large.unwrap();
        assert_eq!(updated_large_mo.quantity, Decimal::from(999999));

        // Clean up
        let deleted = manufacturing_orders_service::delete_manufacturing_order(db, mo.id)
            .await
            .expect("Failed to delete manufacturing order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_comprehensive_boundary_conditions_manufacturing_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_local().trunc_subsecs(6);
        let model = manufacturing_orders::Model {
            id: 1,
            mo_number: "MO-005".to_string(),
            work_order_id: None,
            product_id: None,
            asset_id: None,
            quantity: Decimal::from(400),
            status: ManufacturingOrderStatus::Pending,
            planned_start_date: None,
            planned_end_date: None,
            actual_start_date: None,
            actual_end_date: None,
            work_center_id: None,
            assigned_to: None,
            notes: Some("Test comprehensive boundary conditions".to_string()),
            created_at: now,
            updated_at: now,
        };

        // Create manufacturing order
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let mo = manufacturing_orders_service::create_manufacturing_order(db, &active_model)
            .await
            .expect("Failed to create manufacturing order");

        // Test 1: Update with all fields set to None/NotSet (should preserve existing values)
        let mut no_update_model = model.clone().into_active_model();
        no_update_model.mo_number = ActiveValue::NotSet;
        no_update_model.work_order_id = ActiveValue::NotSet;
        no_update_model.asset_id = ActiveValue::NotSet;
        no_update_model.quantity = ActiveValue::NotSet;
        no_update_model.status = ActiveValue::NotSet;
        no_update_model.planned_start_date = ActiveValue::NotSet;
        no_update_model.planned_end_date = ActiveValue::NotSet;
        no_update_model.actual_start_date = ActiveValue::NotSet;
        no_update_model.actual_end_date = ActiveValue::NotSet;
        no_update_model.work_center_id = ActiveValue::NotSet;
        no_update_model.assigned_to = ActiveValue::NotSet;
        no_update_model.notes = ActiveValue::NotSet;

        let updated_no = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &no_update_model)
            .await
            .expect("Failed to update with no changes");
        assert!(updated_no.is_some());
        let updated_no_mo = updated_no.unwrap();
        // All fields should remain unchanged
        assert_eq!(updated_no_mo.mo_number, "MO-005");
        assert_eq!(updated_no_mo.quantity, Decimal::from(400));
        assert_eq!(updated_no_mo.status, ManufacturingOrderStatus::Pending);

        // Test 2: Update with only some fields set to None/NotSet
        let mut partial_update_model = model.clone().into_active_model();
        partial_update_model.mo_number = ActiveValue::Set("MO-005-UPDATED".to_string());
        partial_update_model.work_order_id = ActiveValue::NotSet; // Should remain None
        partial_update_model.asset_id = ActiveValue::Set(Some(123)); // Should update to 123
        partial_update_model.quantity = ActiveValue::NotSet; // Should remain unchanged (400)
        partial_update_model.status = ActiveValue::Set(ManufacturingOrderStatus::InProgress); // Should update
        partial_update_model.planned_start_date = ActiveValue::NotSet; // Should remain None
        partial_update_model.planned_end_date = ActiveValue::Set(Some(now.date())); // Should update to current date
        partial_update_model.actual_start_date = ActiveValue::NotSet; // Should remain None
        partial_update_model.actual_end_date = ActiveValue::Set(Some(now)); // Should update to current time
        partial_update_model.work_center_id = ActiveValue::NotSet; // Should remain None
        partial_update_model.assigned_to = ActiveValue::Set(Some(123)); // Should update
        partial_update_model.notes = ActiveValue::NotSet; // Should remain unchanged

        let updated_partial = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &partial_update_model)
            .await
            .expect("Failed to update with partial changes");
        assert!(updated_partial.is_some());
        let updated_partial_mo = updated_partial.unwrap();
        assert_eq!(updated_partial_mo.mo_number, "MO-005-UPDATED");
        assert_eq!(updated_partial_mo.work_order_id, None);
        assert_eq!(updated_partial_mo.asset_id, Some(123));
        assert_eq!(updated_partial_mo.quantity, Decimal::from(400)); // Should remain unchanged
        assert_eq!(updated_partial_mo.status, ManufacturingOrderStatus::InProgress);
        assert_eq!(updated_partial_mo.planned_start_date, None);
        assert_eq!(updated_partial_mo.planned_end_date, Some(now.date()));
        assert_eq!(updated_partial_mo.actual_start_date, None);
        assert_eq!(updated_partial_mo.actual_end_date, Some(now));
        assert_eq!(updated_partial_mo.work_center_id, None);
        assert_eq!(updated_partial_mo.assigned_to, Some(123));
        assert_eq!(updated_partial_mo.notes, Some("Test comprehensive boundary conditions".to_string()));

        // Test 3: Update with all fields set to valid values
        let mut full_update_model = model.clone().into_active_model();
        full_update_model.mo_number = ActiveValue::Set("MO-005-FULL".to_string());
        full_update_model.work_order_id = ActiveValue::Set(Some(456));
        full_update_model.asset_id = ActiveValue::Set(Some(789));
        full_update_model.quantity = ActiveValue::Set(Decimal::from(500));
        full_update_model.status = ActiveValue::Set(ManufacturingOrderStatus::Completed);
        full_update_model.planned_start_date = ActiveValue::Set(Some(now.date()));
        full_update_model.planned_end_date = ActiveValue::Set(Some(now.date()));
        full_update_model.actual_start_date = ActiveValue::Set(Some(now));
        full_update_model.actual_end_date = ActiveValue::Set(Some(now));
        full_update_model.work_center_id = ActiveValue::Set(Some(321));
        full_update_model.assigned_to = ActiveValue::Set(Some(456));
        full_update_model.notes = ActiveValue::Set(Some("Full update test".to_string()));

        let updated_full = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &full_update_model)
            .await
            .expect("Failed to update with full changes");
        assert!(updated_full.is_some());
        let updated_full_mo = updated_full.unwrap();
        assert_eq!(updated_full_mo.mo_number, "MO-005-FULL");
        assert_eq!(updated_full_mo.work_order_id, Some(456));
        assert_eq!(updated_full_mo.asset_id, Some(789));
        assert_eq!(updated_full_mo.quantity, Decimal::from(500));
        assert_eq!(updated_full_mo.status, ManufacturingOrderStatus::Completed);
        assert_eq!(updated_full_mo.planned_start_date, Some(now.date()));
        assert_eq!(updated_full_mo.planned_end_date, Some(now.date()));
        assert_eq!(updated_full_mo.actual_start_date, Some(now));
        assert_eq!(updated_full_mo.actual_end_date, Some(now));
        assert_eq!(updated_full_mo.work_center_id, Some(321));
        assert_eq!(updated_full_mo.assigned_to, Some(456));
        assert_eq!(updated_full_mo.notes, Some("Full update test".to_string()));

        // Test 4: Update with date fields set to None
        let mut date_none_update_model = model.clone().into_active_model();
        date_none_update_model.planned_start_date = ActiveValue::Set(None);
        date_none_update_model.planned_end_date = ActiveValue::Set(None);
        date_none_update_model.actual_start_date = ActiveValue::Set(None);
        date_none_update_model.actual_end_date = ActiveValue::Set(None);

        let updated_dates = manufacturing_orders_service::update_manufacturing_order(db, mo.id, &date_none_update_model)
            .await
            .expect("Failed to update with None dates");
        assert!(updated_dates.is_some());
        let updated_dates_mo = updated_dates.unwrap();
        assert_eq!(updated_dates_mo.planned_start_date, None);
        assert_eq!(updated_dates_mo.planned_end_date, None);
        assert_eq!(updated_dates_mo.actual_start_date, None);
        assert_eq!(updated_dates_mo.actual_end_date, None);

        // Clean up
        let deleted = manufacturing_orders_service::delete_manufacturing_order(db, mo.id)
            .await
            .expect("Failed to delete manufacturing order");
        assert!(deleted);
    }
}
