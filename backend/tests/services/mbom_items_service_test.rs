//! Integration tests for mbom_items_service module
//!
//! This module contains comprehensive integration tests for the MBOM items service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod mbom_items_service_tests {
    use super::*;
    use crucible_backend::services::mbom_items_service;
    use crucible_backend::models::{CreateMbomItem, UpdateMbomItem};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_mbom_items(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all MBOM items
        let result = mbom_items_service::get_all_mbom_items(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_mbom_item_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = mbom_items_service::get_mbom_item_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_mbom_item(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test MBOM item
        let create_data = CreateMbomItem {
            mbom_id: 1,
            product_id: 1,
            quantity: 10,
            unit: "units".to_string(),
            notes: Some("Test MBOM item".to_string()),
        };

        // Create the MBOM item
        let created = mbom_items_service::create_mbom_item(&pool, &create_data).await;
        assert!(created.is_ok());

        let item = created.unwrap();

        // Verify the created MBOM item has expected values
        assert_eq!(item.mbom_id, 1);
        assert_eq!(item.product_id, 1);
        assert_eq!(item.quantity, 10);

        // Test retrieving by ID
        let retrieved = mbom_items_service::get_mbom_item_by_id(&pool, item.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the MBOM item
        let update_data = UpdateMbomItem {
            mbom_id: Some(2),
            product_id: Some(2),
            quantity: Some(15),
            unit: Some("pieces".to_string()),
            notes: Some("Updated test MBOM item".to_string()),
        };

        let updated = mbom_items_service::update_mbom_item(&pool, item.id, &update_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the MBOM item
        let deleted = mbom_items_service::delete_mbom_item(&pool, item.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
