//! Integration tests for assets_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use chrono::Utc;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod assets_service_tests {
    use super::*;
    use crucible_backend::models::{assets, mboms, products, work_orders};
    use crucible_backend::services::assets_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_assets(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = assets_service::get_all_assets(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_asset_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = assets_service::get_asset_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_asset(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let mut model = assets::Model {
            id: 1,
            asset_code: "ASSET-001".to_string(),
            name: "Test Asset".to_string(),
            product_id: None,
            description: Some("This is a test asset".to_string()),
            category: Some("Category A".to_string()),
            unit_of_measure: Some("units".to_string()),
            weight: None,
            dimensions: None,
            status: "active".to_string(),
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` using `IntoActiveModel`
        let mut active_model = model.clone().into_active_model();
        // Let Postgres assign the primary key / timestamps if auto-generated:
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let asset = assets_service::create_asset(db, &active_model)
            .await
            .expect("Failed to create Asset");
        assert_eq!(asset.asset_code, "ASSET-001");
        assert_eq!(asset.name, "Test Asset");
        assert_eq!(asset.status, "active");

        // 3. Exercise all 3 `Model` relations (covers `Related::to()` inside `models/assets.rs`)
        assert!(asset.find_related(mboms::Entity).all(db).await.unwrap().is_empty());
        assert!(asset.find_related(work_orders::Entity).all(db).await.unwrap().is_empty());
        assert!(asset.find_related(products::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve `assets::Model` by ID
        let retrieved = assets_service::get_asset_by_id(db, asset.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // 5. Mutate the `assets::Model` and convert to `ActiveModel` for update
        model.id = asset.id;
        model.name = "Updated Asset".to_string();
        model.description = Some("Updated description".to_string());
        model.status = "inactive".to_string();

        let mut update_active = model.clone().into_active_model();
        update_active.name = ActiveValue::Set(model.name);
        update_active.description = ActiveValue::Set(model.description);
        update_active.status = ActiveValue::Set(model.status);

        let updated = assets_service::update_asset(db, asset.id, &update_active).await;
        assert!(updated.is_ok());
        let updated_asset = updated.unwrap().unwrap();
        assert_eq!(updated_asset.name, "Updated Asset");
        assert_eq!(updated_asset.status, "inactive");

        // 6. Test edge case: update with empty strings
        model.name = "".to_string();
        model.description = Some("".to_string());
        model.status = "".to_string();

        let mut update_active_empty = model.clone().into_active_model();
        update_active_empty.name = ActiveValue::Set(model.name);
        update_active_empty.description = ActiveValue::Set(model.description);

        let updated_empty = assets_service::update_asset(db, asset.id, &update_active_empty).await;
        assert!(updated_empty.is_ok());
        let updated_empty_asset = updated_empty.unwrap().unwrap();
        assert_eq!(updated_empty_asset.name, "");
        assert_eq!(updated_empty_asset.description, Some("".to_string()));

        // 7. Test update on non-existent ID returns Ok(None)
        let missing_update = assets_service::update_asset(db, 999999, &update_active).await;
        assert!(missing_update.is_ok());
        assert!(missing_update.unwrap().is_none());

        // 8. Delete the asset
        let deleted = assets_service::delete_asset(db, asset.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
