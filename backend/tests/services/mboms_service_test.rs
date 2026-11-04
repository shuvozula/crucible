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
    use crucible_backend::models::{CreateMbom, UpdateMbom, mboms::{ActiveModel, Entity as Mbom}};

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

        // Create a test MBOM using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            asset_id: sea_orm::ActiveValue::Set(None),
            product_id: sea_orm::ActiveValue::Set(None),
            version: sea_orm::ActiveValue::Set("1.0".to_string()),
            description: sea_orm::ActiveValue::Set(Some("This is a test MBOM".to_string())),
            effective_date: sea_orm::ActiveValue::Set(None),
            status: sea_orm::ActiveValue::Set("active".to_string()),
            created_by: sea_orm::ActiveValue::Set(None),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the MBOM
        let created = mboms_service::create_mbom(&pool, &create_data).await;
        assert!(created.is_ok());

        let mbom = created.unwrap();

        // Verify the created MBOM has expected values
        assert_eq!(mbom.version, "1.0");
        assert_eq!(mbom.status, "active");

        // Test retrieving by ID
        let retrieved = mboms_service::get_mbom_by_id(&pool, mbom.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the MBOM
        create_data.version = sea_orm::ActiveValue::Set("2.0".to_string());
        create_data.status = sea_orm::ActiveValue::Set("inactive".to_string());

        let updated = mboms_service::update_mbom(&pool, mbom.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the MBOM
        let deleted = mboms_service::delete_mbom(&pool, mbom.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
