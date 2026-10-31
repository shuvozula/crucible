//! Integration tests for assets_service module
//!
//! This module contains comprehensive integration tests for the assets service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod assets_service_tests {
    use super::*;
    use crucible_backend::services::assets_service;
    use crucible_backend::models::{CreateAsset, UpdateAsset};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_assets(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all assets
        let result = assets_service::get_all_assets(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_asset_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = assets_service::get_asset_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_asset(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test asset
        let create_data = CreateAsset {
            name: "Test Asset".to_string(),
            description: Some("This is a test asset".to_string()),
            serial_number: Some("SN-001".to_string()),
            model: Some("Model A".to_string()),
            manufacturer: Some("Manufacturer A".to_string()),
            purchase_date: chrono::Utc::now().date_naive(),
            status: "active".to_string(),
            location: Some("Factory Floor".to_string()),
            notes: Some("Test asset notes".to_string()),
        };

        // Create the asset
        let created = assets_service::create_asset(&pool, &create_data).await;
        assert!(created.is_ok());

        let asset = created.unwrap();

        // Verify the created asset has expected values
        assert_eq!(asset.name, "Test Asset");
        assert_eq!(asset.status, "active");

        // Test retrieving by ID
        let retrieved = assets_service::get_asset_by_id(&pool, asset.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the asset
        let update_data = UpdateAsset {
            name: Some("Updated Asset".to_string()),
            description: Some("This is an updated test asset".to_string()),
            serial_number: Some("SN-002".to_string()),
            model: Some("Model B".to_string()),
            manufacturer: Some("Manufacturer B".to_string()),
            purchase_date: None,
            status: Some("inactive".to_string()),
            location: Some("Warehouse".to_string()),
            notes: Some("Updated asset notes".to_string()),
        };

        let updated = assets_service::update_asset(&pool, asset.id, &update_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the asset
        let deleted = assets_service::delete_asset(&pool, asset.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
