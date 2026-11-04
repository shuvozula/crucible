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
    use crucible_backend::models::{CreateMbomItem, UpdateMbomItem, mbom_items::{ActiveModel, Entity as MbomItem}};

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

        // Create a test MBOM item using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            mbom_id: sea_orm::ActiveValue::Set(None),
            product_id: sea_orm::ActiveValue::Set(None),
            quantity: sea_orm::ActiveValue::Set(10),
            unit: sea_orm::ActiveValue::Set("units".to_string()),
            notes: sea_orm::ActiveValue::Set(Some("Test MBOM item".to_string())),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the MBOM item
        let created = mbom_items_service::create_mbom_item(&pool, &create_data).await;
        assert!(created.is_ok());

        let item = created.unwrap();

        // Verify the created MBOM item has expected values
        assert_eq!(item.mbom_id, None);
        assert_eq!(item.product_id, None);
        assert_eq!(item.quantity, 10);

        // Test retrieving by ID
        let retrieved = mbom_items_service::get_mbom_item_by_id(&pool, item.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the MBOM item
        create_data.quantity = sea_orm::ActiveValue::Set(15);
        create_data.unit = sea_orm::ActiveValue::Set("pieces".to_string());

        let updated = mbom_items_service::update_mbom_item(&pool, item.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the MBOM item
        let deleted = mbom_items_service::delete_mbom_item(&pool, item.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
