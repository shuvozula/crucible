//! Integration tests for purchase_order_items_service module
//!
//! This module contains comprehensive integration tests for the purchase order items service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sea_orm::DatabaseConnection;
use common::db_fixture;

#[cfg(test)]
mod purchase_order_items_service_tests {
    use super::*;
    use crucible_backend::services::purchase_order_items_service;
    use crucible_backend::models::{CreatePurchaseOrderItem, UpdatePurchaseOrderItem};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_purchase_order_items(#[future] db_fixture::db_pool: &'static DatabaseConnection) {
        let pool = db_pool.await;

        // Test that we can retrieve all purchase order items
        let result = purchase_order_items_service::get_all_purchase_order_items(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_purchase_order_item_by_id(#[future] db_fixture::db_pool: &'static DatabaseConnection) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = purchase_order_items_service::get_purchase_order_item_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_purchase_order_item(#[future] db_fixture::db_pool: &'static DatabaseConnection) {
        let pool = db_pool.await;

        // Create a test purchase order item
        let create_data = CreatePurchaseOrderItem {
            purchase_order_id: 1,
            product_id: 1,
            quantity: 10,
            unit_price: 50.00,
            total_price: 500.00,
            notes: Some("Test purchase order item".to_string()),
        };

        // Create the purchase order item
        let created = purchase_order_items_service::create_purchase_order_item(&pool, &create_data).await;
        assert!(created.is_ok());

        let item = created.unwrap();

        // Verify the created item has expected values
        assert_eq!(item.purchase_order_id, 1);
        assert_eq!(item.product_id, 1);
        assert_eq!(item.quantity, 10);

        // Test retrieving by ID
        let retrieved = purchase_order_items_service::get_purchase_order_item_by_id(&pool, item.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the purchase order item
        let update_data = UpdatePurchaseOrderItem {
            purchase_order_id: Some(2),
            product_id: Some(2),
            quantity: Some(15),
            unit_price: Some(60.00),
            total_price: Some(900.00),
            notes: Some("Updated test item".to_string()),
        };

        let updated = purchase_order_items_service::update_purchase_order_item(&pool, item.id, &update_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the purchase order item
        let deleted = purchase_order_items_service::delete_purchase_order_item(&pool, item.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
