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
    use crucible_backend::models::{purchase_order_items, purchase_orders, suppliers};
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
            status: "pending".to_string(),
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
        assert_eq!(po.status, "pending");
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
        model.status = "completed".to_string();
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
        assert_eq!(updated_po.status, "completed");
        assert_eq!(updated_po.total_amount, Some(Decimal::from(1500)));

        // 6. Delete the purchase order
        let deleted = purchase_orders_service::delete_purchase_order(db, po.id)
            .await
            .expect("Failed to delete purchase order");
        assert!(deleted);
    }
}
