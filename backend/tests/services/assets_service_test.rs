/*!
Integration tests for assets_service module

This module contains comprehensive integration tests for the assets service,
ensuring that all CRUD operations work correctly with the database.
*/

use rstest::*;
use common::db_fixture;

#[cfg(test)]
mod assets_service_tests {
    use super::*;
    use crucible_backend::services::assets_service;
    use crucible_backend::models::assets::ActiveModel;

    #[rstest]
    async fn test_get_all_assets(#[future] db_fixture::db_pool: &'static sea_orm::DatabaseConnection) {
        let pool = db_pool.await;

        // Test that we can retrieve all assets
        let result = assets_service::get_all_assets(pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    async fn test_get_asset_by_id(#[future] db_fixture::db_pool: &'static sea_orm::DatabaseConnection) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = assets_service::get_asset_by_id(pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    async fn test_create_and_delete_asset(#[future] db_fixture::db_pool: &'static sea_orm::DatabaseConnection) {
        let pool = db_pool.await;

        // Create a test asset using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            id: sea_orm::ActiveValue::Set(0),
            asset_code: sea_orm::ActiveValue::Set("ASSET-001".to_string()),
            name: sea_orm::ActiveValue::Set("Test Asset".to_string()),
            product_id: sea_orm::ActiveValue::Set(None),
            description: sea_orm::ActiveValue::Set(Some("This is a test asset".to_string())),
            category: sea_orm::ActiveValue::Set(Some("Category A".to_string())),
            unit_of_measure: sea_orm::ActiveValue::Set(Some("units".to_string())),
            weight: sea_orm::ActiveValue::Set(None),
            dimensions: sea_orm::ActiveValue::Set(None),
            status: sea_orm::ActiveValue::Set("active".to_string()),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the asset
        let created = assets_service::create_asset(pool, &create_data).await;
        assert!(created.is_ok());

        let asset = created.unwrap();

        // Verify the created asset has expected values
        assert_eq!(asset.asset_code, "ASSET-001");
        assert_eq!(asset.name, "Test Asset");
        assert_eq!(asset.status, "active");

        // Test retrieving by ID
        let retrieved = assets_service::get_asset_by_id(pool, asset.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the asset
        create_data.name = sea_orm::ActiveValue::Set("Updated Asset".to_string());
        create_data.description = sea_orm::ActiveValue::Set(Some("This is an updated test asset".to_string()));
        create_data.status = sea_orm::ActiveValue::Set("inactive".to_string());

        let updated = assets_service::update_asset(pool, asset.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the asset
        let deleted = assets_service::delete_asset(pool, asset.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
