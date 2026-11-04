//! Integration tests for work_centers_service module
//!
//! This module contains comprehensive integration tests for the work centers service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod work_centers_service_tests {
    use super::*;
    use crucible_backend::services::work_centers_service;
    use crucible_backend::models::{CreateWorkCenter, UpdateWorkCenter, work_centers::{ActiveModel, Entity as WorkCenter}};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_centers(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all work centers
        let result = work_centers_service::get_all_work_centers(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_center_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = work_centers_service::get_work_center_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_work_center(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test work center using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            name: sea_orm::ActiveValue::Set("Test Work Center".to_string()),
            description: sea_orm::ActiveValue::Set(Some("This is a test work center".to_string())),
            location: sea_orm::ActiveValue::Set("Floor 1".to_string()),
            capacity: sea_orm::ActiveValue::Set(100),
            status: sea_orm::ActiveValue::Set("active".to_string()),
            notes: sea_orm::ActiveValue::Set(Some("Test work center notes".to_string())),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the work center
        let created = work_centers_service::create_work_center(&pool, &create_data).await;
        assert!(created.is_ok());

        let work_center = created.unwrap();

        // Verify the created work center has expected values
        assert_eq!(work_center.name, "Test Work Center");
        assert_eq!(work_center.status, "active");

        // Test retrieving by ID
        let retrieved = work_centers_service::get_work_center_by_id(&pool, work_center.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the work center
        create_data.name = sea_orm::ActiveValue::Set("Updated Work Center".to_string());
        create_data.status = sea_orm::ActiveValue::Set("inactive".to_string());

        let updated = work_centers_service::update_work_center(&pool, work_center.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the work center
        let deleted = work_centers_service::delete_work_center(&pool, work_center.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
