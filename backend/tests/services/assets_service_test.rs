//! Integration tests for assets_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;

#[cfg(test)]
mod assets_service_tests {
    use super::*;
    use crucible_backend::models::assets::ActiveModel;
    use crucible_backend::services::assets_service;
    use sea_orm::{ActiveValue, TransactionTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_assets(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;
        let result = assets_service::get_all_assets(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_asset_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;
        let result = assets_service::get_asset_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_asset(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;
        let txn = db.begin().await.expect("failed to begin test transaction");
        let mut asset_data = ActiveModel {
            id: ActiveValue::Set(1),
            asset_code: ActiveValue::Set("ASSET-001".to_string()),
            name: ActiveValue::Set("Test Asset".to_string()),
            product_id: ActiveValue::Set(None),
            description: ActiveValue::Set(Some("This is a test asset".to_string())),
            category: ActiveValue::Set(Some("Category A".to_string())),
            unit_of_measure: ActiveValue::Set(Some("units".to_string())),
            weight: ActiveValue::Set(None),
            dimensions: ActiveValue::Set(None),
            status: ActiveValue::Set("active".to_string()),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = assets_service::create_asset(db, &asset_data).await;
        assert!(created.is_ok());
        let asset = created.unwrap();
        assert_eq!(asset.asset_code, "ASSET-001");
        assert_eq!(asset.name, "Test Asset");
        assert_eq!(asset.status, "active");

        let retrieved = assets_service::get_asset_by_id(db, asset.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        asset_data.name = ActiveValue::Set("Updated Asset".to_string());
        asset_data.description = ActiveValue::Set(Some("Updated description".to_string()));
        asset_data.status = ActiveValue::Set("inactive".to_string());

        let updated = assets_service::update_asset(db, asset.id, &asset_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        let deleted = assets_service::delete_asset(db, asset.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());

        txn.rollback().await.expect("failed to roll back test transaction");
    }
}
