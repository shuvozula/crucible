//! Integration tests for purchase_orders_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;
use rust_decimal::Decimal;

#[cfg(test)]
mod purchase_orders_service_tests {
    use super::*;
    use crucible_backend::models::purchase_orders::ActiveModel;
    use crucible_backend::services::purchase_orders_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_purchase_orders(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;

        let result = purchase_orders_service::get_all_purchase_orders(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_purchase_order_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;

        let result = purchase_orders_service::get_purchase_order_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_purchase_order(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;

        let today = chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap();
        let delivery = chrono::NaiveDate::from_ymd_opt(2025, 2, 1).unwrap();

        let mut po_data = ActiveModel {
            id: ActiveValue::Set(1),
            po_number: ActiveValue::Set("PO-001".to_string()),
            supplier_name: ActiveValue::Set("Test Supplier".to_string()),
            supplier_id: ActiveValue::Set(None),
            order_date: ActiveValue::Set(today),
            delivery_date: ActiveValue::Set(Some(delivery)),
            status: ActiveValue::Set("pending".to_string()),
            total_amount: ActiveValue::Set(Some(Decimal::from(1000))),
            currency: ActiveValue::Set("USD".to_string()),
            notes: ActiveValue::Set(Some("Test purchase order".to_string())),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = purchase_orders_service::create_purchase_order(db, &po_data).await;
        assert!(created.is_ok());
        let po = created.unwrap();

        assert_eq!(po.po_number, "PO-001");
        assert_eq!(po.status, "pending");

        // Retrieve by ID
        let retrieved = purchase_orders_service::get_purchase_order_by_id(db, po.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Update
        po_data.po_number = ActiveValue::Set("PO-002".to_string());
        po_data.status = ActiveValue::Set("completed".to_string());
        po_data.total_amount = ActiveValue::Set(Some(Decimal::from(1500)));

        let updated = purchase_orders_service::update_purchase_order(db, po.id, &po_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Delete
        let deleted = purchase_orders_service::delete_purchase_order(db, po.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
