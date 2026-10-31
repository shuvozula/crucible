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
    use crucible_backend::models::{CreateWorkCenter, UpdateWorkCenter};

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

        // Create a test work center
        let create_data = CreateWorkCenter {
            name: "Test Work Center".to_string(),
            description: Some("This is a test work center".to_string()),
            location: "Floor 1".to_string(),
            capacity: 100,
            status: "active".to_string(),
            notes: Some("Test work center notes".to_string()),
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
        let update_data = UpdateWorkCenter {
            name: Some("Updated Work Center".to_string()),
            description: Some("This is an updated test work center".to_string()),
            location: Some("Floor 2".to_string()),
            capacity: Some(150),
            status: Some("inactive".to_string()),
            notes: Some("Updated work center notes".to_string()),
        };

        let updated = work_centers_service::update_work_center(&pool, work_center.id, &update_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the work center
        let deleted = work_centers_service::delete_work_center(&pool, work_center.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
