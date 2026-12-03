//! Integration tests for purchase_orders_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;
use rust_decimal::Decimal;

#[cfg(test)]
mod purchase_orders_service_tests {
    use super::*;
    use crucible_backend::models::{purchase_order_items, purchase_orders, purchase_orders::PurchaseOrderStatus, suppliers};
    use crucible_backend::services::purchase_orders_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_purchase_orders(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = purchase_orders_service::get_all_purchase_orders(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_purchase_order_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = purchase_orders_service::get_purchase_order_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_purchase_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let today = chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap();
        let delivery = chrono::NaiveDate::from_ymd_opt(2025, 2, 1).unwrap();
        let now = Utc::now().naive_utc();

        // 1. Construct a standard SeaORM `purchase_orders::Model`
        let mut model = purchase_orders::Model {
            id: 1,
            po_number: "PO-001".to_string(),
            supplier_name: "Test Supplier".to_string(),
            supplier_id: None,
            order_date: today,
            delivery_date: Some(delivery),
            status: PurchaseOrderStatus::Open,
            total_amount: Some(Decimal::from(1000)),
            currency: "USD".to_string(),
            notes: Some("Test purchase order".to_string()),
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let po = purchase_orders_service::create_purchase_order(db, &active_model)
            .await
            .expect("Failed to create purchase order");
        assert_eq!(po.po_number, "PO-001");
        assert_eq!(po.status, PurchaseOrderStatus::Open);
        assert_eq!(po.total_amount, Some(Decimal::from(1000)));

        // 3. Exercise both `Related` implementations in `models/purchase_orders.rs`
        assert!(po.find_related(suppliers::Entity).all(db).await.unwrap().is_empty());
        assert!(po.find_related(purchase_order_items::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = purchase_orders_service::get_purchase_order_by_id(db, po.id)
            .await
            .expect("Failed to retrieve purchase order");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = po.id;
        model.po_number = "PO-002".to_string();
        model.status = PurchaseOrderStatus::Confirmed;
        model.total_amount = Some(Decimal::from(1500));

        let mut update_active = model.clone().into_active_model();
        update_active.po_number = ActiveValue::Set(model.po_number);
        update_active.status = ActiveValue::Set(model.status);
        update_active.total_amount = ActiveValue::Set(model.total_amount);

        let updated = purchase_orders_service::update_purchase_order(db, po.id, &update_active)
            .await
            .expect("Failed to update purchase order");
        assert!(updated.is_some());
        let updated_po = updated.unwrap();
        assert_eq!(updated_po.po_number, "PO-002");
        assert_eq!(updated_po.status, PurchaseOrderStatus::Confirmed);
        assert_eq!(updated_po.total_amount, Some(Decimal::from(1500)));

        // 6. Delete the purchase order
        let deleted = purchase_orders_service::delete_purchase_order(db, po.id)
            .await
            .expect("Failed to delete purchase order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_comprehensive_boundary_conditions_purchase_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a base purchase order
        let today = chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap();
        let delivery = chrono::NaiveDate::from_ymd_opt(2025, 2, 1).unwrap();
        let now = Utc::now().naive_utc();

        let model = purchase_orders::Model {
            id: 1,
            po_number: "PO-001".to_string(),
            supplier_name: "Test Supplier".to_string(),
            supplier_id: None,
            order_date: today,
            delivery_date: Some(delivery),
            status: PurchaseOrderStatus::Open,
            total_amount: Some(Decimal::from(1000)),
            currency: "USD".to_string(),
            notes: Some("Test boundary conditions".to_string()),
            created_at: now,
            updated_at: now,
        };

        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let po = purchase_orders_service::create_purchase_order(db, &active_model)
            .await
            .expect("Failed to create purchase order");

        // Test 1: Update with all fields set to NotSet (should preserve existing values)
        let mut no_update_model = model.clone().into_active_model();
        no_update_model.po_number = ActiveValue::NotSet;
        no_update_model.supplier_name = ActiveValue::NotSet;
        no_update_model.supplier_id = ActiveValue::NotSet;
        no_update_model.order_date = ActiveValue::NotSet;
        no_update_model.delivery_date = ActiveValue::NotSet;
        no_update_model.status = ActiveValue::NotSet;
        no_update_model.total_amount = ActiveValue::NotSet;
        no_update_model.currency = ActiveValue::NotSet;
        no_update_model.notes = ActiveValue::NotSet;

        let updated_no = purchase_orders_service::update_purchase_order(db, po.id, &no_update_model)
            .await
            .expect("Failed to update with no changes");
        assert!(updated_no.is_some());
        let updated_no_po = updated_no.unwrap();
        // All fields should remain unchanged
        assert_eq!(updated_no_po.po_number, "PO-001".to_string());
        assert_eq!(updated_no_po.supplier_name, "Test Supplier".to_string());
        assert_eq!(updated_no_po.supplier_id, None);
        assert_eq!(updated_no_po.order_date, today);
        assert_eq!(updated_no_po.delivery_date, Some(delivery));
        assert_eq!(updated_no_po.status, PurchaseOrderStatus::Open);
        assert_eq!(updated_no_po.total_amount, Some(Decimal::from(1000)));
        assert_eq!(updated_no_po.currency, "USD".to_string());
        assert_eq!(updated_no_po.notes, Some("Test boundary conditions".to_string()));

        // Test 2: Update with only some fields set to NotSet (partial updates)
        let mut partial_update_model = model.clone().into_active_model();
        partial_update_model.po_number = ActiveValue::Set("PO-002".to_string()); // Should update
        partial_update_model.supplier_name = ActiveValue::NotSet; // Should remain unchanged
        partial_update_model.supplier_id = ActiveValue::Set(Some(1)); // Should update to 1
        partial_update_model.order_date = ActiveValue::NotSet; // Should remain unchanged
        partial_update_model.delivery_date = ActiveValue::Set(None); // Should update to None
        partial_update_model.status = ActiveValue::Set(PurchaseOrderStatus::Confirmed); // Should update
        partial_update_model.total_amount = ActiveValue::NotSet; // Should remain unchanged
        partial_update_model.currency = ActiveValue::Set("EUR".to_string()); // Should update
        partial_update_model.notes = ActiveValue::Set(Some("Partial update test".to_string())); // Should update

        let updated_partial = purchase_orders_service::update_purchase_order(db, po.id, &partial_update_model)
            .await
            .expect("Failed to update with partial changes");
        assert!(updated_partial.is_some());
        let updated_partial_po = updated_partial.unwrap();
        assert_eq!(updated_partial_po.po_number, "PO-002".to_string());
        assert_eq!(updated_partial_po.supplier_name, "Test Supplier".to_string()); // Should remain unchanged
        assert_eq!(updated_partial_po.supplier_id, Some(1));
        assert_eq!(updated_partial_po.order_date, today); // Should remain unchanged
        assert_eq!(updated_partial_po.delivery_date, None); // Should update to None
        assert_eq!(updated_partial_po.status, PurchaseOrderStatus::Confirmed);
        assert_eq!(updated_partial_po.total_amount, Some(Decimal::from(1000))); // Should remain unchanged
        assert_eq!(updated_partial_po.currency, "EUR".to_string());
        assert_eq!(updated_partial_po.notes, Some("Partial update test".to_string()));

        // Test 3: Update with all fields set to valid values (full update)
        let mut full_update_model = model.clone().into_active_model();
        full_update_model.po_number = ActiveValue::Set("PO-003".to_string());
        full_update_model.supplier_name = ActiveValue::Set("Updated Supplier".to_string());
        full_update_model.supplier_id = ActiveValue::Set(Some(2));
        full_update_model.order_date = ActiveValue::Set(today);
        full_update_model.delivery_date = ActiveValue::Set(Some(delivery));
        full_update_model.status = ActiveValue::Set(PurchaseOrderStatus::Received);
        full_update_model.total_amount = ActiveValue::Set(Some(Decimal::from(2000)));
        full_update_model.currency = ActiveValue::Set("GBP".to_string());
        full_update_model.notes = ActiveValue::Set(Some("Full update test".to_string()));

        let updated_full = purchase_orders_service::update_purchase_order(db, po.id, &full_update_model)
            .await
            .expect("Failed to update with full changes");
        assert!(updated_full.is_some());
        let updated_full_po = updated_full.unwrap();
        assert_eq!(updated_full_po.po_number, "PO-003".to_string());
        assert_eq!(updated_full_po.supplier_name, "Updated Supplier".to_string());
        assert_eq!(updated_full_po.supplier_id, Some(2));
        assert_eq!(updated_full_po.order_date, today);
        assert_eq!(updated_full_po.delivery_date, Some(delivery));
        assert_eq!(updated_full_po.status, PurchaseOrderStatus::Received);
        assert_eq!(updated_full_po.total_amount, Some(Decimal::from(2000)));
        assert_eq!(updated_full_po.currency, "GBP".to_string());
        assert_eq!(updated_full_po.notes, Some("Full update test".to_string()));

        // Test 4: Update with specific fields set to None
        let mut none_update_model = model.clone().into_active_model();
        none_update_model.po_number = ActiveValue::Set("PO-004".to_string());
        none_update_model.supplier_name = ActiveValue::Set("Supplier 4".to_string());
        none_update_model.supplier_id = ActiveValue::Set(None); // Should update to None
        none_update_model.order_date = ActiveValue::Set(today);
        none_update_model.delivery_date = ActiveValue::Set(None); // Should update to None
        none_update_model.status = ActiveValue::Set(PurchaseOrderStatus::Cancelled);
        none_update_model.total_amount = ActiveValue::Set(Some(Decimal::from(3000)));
        none_update_model.currency = ActiveValue::Set("CAD".to_string());
        none_update_model.notes = ActiveValue::Set(None); // Should update to None

        let updated_none = purchase_orders_service::update_purchase_order(db, po.id, &none_update_model)
            .await
            .expect("Failed to update with None values");
        assert!(updated_none.is_some());
        let updated_none_po = updated_none.unwrap();
        assert_eq!(updated_none_po.po_number, "PO-004".to_string());
        assert_eq!(updated_none_po.supplier_name, "Supplier 4".to_string());
        assert_eq!(updated_none_po.supplier_id, None); // Should update to None
        assert_eq!(updated_none_po.order_date, today);
        assert_eq!(updated_none_po.delivery_date, None); // Should update to None
        assert_eq!(updated_none_po.status, PurchaseOrderStatus::Cancelled);
        assert_eq!(updated_none_po.total_amount, Some(Decimal::from(3000)));
        assert_eq!(updated_none_po.currency, "CAD".to_string());
        assert_eq!(updated_none_po.notes, None); // Should update to None

        // Clean up
        let deleted = purchase_orders_service::delete_purchase_order(db, po.id)
            .await
            .expect("Failed to delete purchase order");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_update_nonexistent_purchase_order(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Try to update a purchase order that doesn't exist
        let today = chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap();
        let delivery = chrono::NaiveDate::from_ymd_opt(2025, 2, 1).unwrap();
        let now = Utc::now().naive_utc();

        let model = purchase_orders::Model {
            id: 999999, // Non-existent ID
            po_number: "PO-999".to_string(),
            supplier_name: "Test Supplier".to_string(),
            supplier_id: None,
            order_date: today,
            delivery_date: Some(delivery),
            status: PurchaseOrderStatus::Open,
            total_amount: Some(Decimal::from(1000)),
            currency: "USD".to_string(),
            notes: Some("Test nonexistent order".to_string()),
            created_at: now,
            updated_at: now,
        };

        let active_model = model.clone().into_active_model();

        // This should return Ok(None) for a non-existent ID, not an error
        let result = purchase_orders_service::update_purchase_order(db, 999999, &active_model)
            .await
            .expect("Failed to update nonexistent purchase order");

        assert!(result.is_none());
    }
}
