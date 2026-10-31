//! Integration tests for mboms_service module
//!
//! This module contains comprehensive integration tests for the MBOMs service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod mboms_service_tests {
    use super::*;
    use crucible_backend::services::mboms_service;
    use crucible_backend::models::{CreateMbom, UpdateMbom};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_mboms(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all MBOMs
        let result = mboms_service::get_all_mboms(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_mbom_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = mboms_service::get_mbom_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_mbom(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test MBOM
        let create_data = CreateMbom {
            name: "Test MBOM".to_string(),
            description: Some("This is a test MBOM".to_string()),
            product_id: 1,
            version: "1.0".to_string(),
            status: "active".to_string(),
            notes: Some("Test MBOM notes".to_string()),
        };

        // Create the MBOM
        let created = mboms_service::create_mbom(&pool, &create_data).await;
        assert!(created.is_ok());

        let mbom = created.unwrap();

        // Verify the created MBOM has expected values
        assert_eq!(mbom.name, "Test MBOM");
        assert_eq!(mbom.status, "active");

        // Test retrieving by ID
        let retrieved = mboms_service::get_mbom_by_id(&pool, mbom.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the MBOM
        let update_data = UpdateMbom {
            name: Some("Updated MBOM".to_string()),
            description: Some("This is an updated test MBOM".to_string()),
            product_id: Some(2),
            version: Some("2.0".to_string()),
            status: Some("inactive".to_string()),
            notes: Some("Updated MBOM notes".to_string()),
        };

        let updated = mboms_service::update_mbom(&pool, mbom.id, &update_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the MBOM
        let deleted = mboms_service::delete_mbom(&pool, mbom.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
