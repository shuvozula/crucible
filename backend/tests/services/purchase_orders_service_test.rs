//! Integration tests for purchase_orders_service module
//!
//! This module contains comprehensive integration tests for the purchase orders service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sea_orm::DatabaseConnection;
use common::db_fixture;

#[cfg(test)]
mod purchase_orders_service_tests {
    use super::*;
    use crucible_backend::services::purchase_orders_service;
    use crucible_backend::models::{CreatePurchaseOrder, UpdatePurchaseOrder, purchase_orders::{ActiveModel, Entity as PurchaseOrder}};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_purchase_orders(#[future] db_fixture::db_pool: &'static DatabaseConnection) {
        let pool = db_pool.await;

        // Test that we can retrieve all purchase orders
        let result = purchase_orders_service::get_all_purchase_orders(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_purchase_order_by_id(#[future] db_fixture::db_pool: &'static DatabaseConnection) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = purchase_orders_service::get_purchase_order_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_purchase_order(#[future] db_fixture::db_pool: &'static DatabaseConnection) {
        let pool = db_pool.await;

        // Create a test purchase order using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            po_number: sea_orm::ActiveValue::Set("PO-TEST-001".to_string()),
            supplier_id: sea_orm::ActiveValue::Set(1),
            status: sea_orm::ActiveValue::Set("pending".to_string()),
            order_date: sea_orm::ActiveValue::Set(chrono::Utc::now().date_naive()),
            delivery_date: sea_orm::ActiveValue::Set(chrono::Utc::now().date_naive()),
            total_amount: sea_orm::ActiveValue::Set(dec!(1000.00)),
            notes: sea_orm::ActiveValue::Set(Some("Test purchase order".to_string())),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the purchase order
        let created = purchase_orders_service::create_purchase_order(&pool, &create_data).await;
        assert!(created.is_ok());

        let purchase_order = created.unwrap();

        // Verify the created purchase order has expected values
        assert_eq!(purchase_order.po_number, "PO-TEST-001");
        assert_eq!(purchase_order.supplier_id, 1);
        assert_eq!(purchase_order.status, "pending");

        // Test retrieving by ID
        let retrieved = purchase_orders_service::get_purchase_order_by_id(&pool, purchase_order.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the purchase order
        create_data.po_number = sea_orm::ActiveValue::Set("PO-TEST-002".to_string());
        create_data.supplier_id = sea_orm::ActiveValue::Set(2);
        create_data.status = sea_orm::ActiveValue::Set("completed".to_string());
        create_data.total_amount = sea_orm::ActiveValue::Set(dec!(1500.00));

        let updated = purchase_orders_service::update_purchase_order(&pool, purchase_order.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the purchase order
        let deleted = purchase_orders_service::delete_purchase_order(&pool, purchase_order.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
