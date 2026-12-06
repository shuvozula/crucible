//! Integration tests for xboms_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use chrono::Utc;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod xboms_service_tests {
    use super::*;
    use crucible_backend::models::{assets, xbom_items, xboms, products};
    use crucible_backend::models::xboms::XbomStatus;
    use crucible_backend::services::xboms_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_xboms(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = xboms_service::get_all_xboms(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_xbom_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = xboms_service::get_xbom_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_xbom(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `xboms::Model`
        let now = Utc::now().naive_utc();
        let mut model = xboms::Model {
            id: 1,
            asset_id: None,
            product_id: None,
            version: "1.0".to_string(),
            description: Some("Test XBOM".to_string()),
            effective_date: None,
            status: XbomStatus::Active,
            created_by: None,
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let xbom = xboms_service::create_xbom(db, &active_model)
            .await
            .expect("Failed to create XBOM");
        assert_eq!(xbom.version, "1.0");
        assert_eq!(xbom.status, XbomStatus::Active);

        // 3. Exercise all 3 `Related` implementations in `models/xboms.rs`
        assert!(xbom.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(xbom.find_related(products::Entity).all(db).await.unwrap().is_empty());
        assert!(xbom.find_related(xbom_items::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = xboms_service::get_xbom_by_id(db, xbom.id)
            .await
            .expect("Failed to retrieve XBOM");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = xbom.id;
        model.version = "2.0".to_string();
        model.status = XbomStatus::Draft;

        let mut update_active = model.clone().into_active_model();
        update_active.version = ActiveValue::Set(model.version);
        update_active.status = ActiveValue::Set(model.status);

        let updated = xboms_service::update_xbom(db, xbom.id, &update_active)
            .await
            .expect("Failed to update XBOM");
        assert!(updated.is_some());
        let updated_xbom = updated.unwrap();
        assert_eq!(updated_xbom.version, "2.0");
        assert_eq!(updated_xbom.status, XbomStatus::Draft);

        // 6. Test edge case: update with empty strings
        model.version = "".to_string();
        model.description = Some("".to_string());
        model.status = XbomStatus::Draft;

        let mut update_active_empty = model.clone().into_active_model();
        update_active_empty.version = ActiveValue::Set(model.version);
        update_active_empty.description = ActiveValue::Set(model.description);

        let updated_empty = xboms_service::update_xbom(db, xbom.id, &update_active_empty)
            .await
            .expect("Failed to update with empty strings");
        assert!(updated_empty.is_some());
        let updated_empty_xbom = updated_empty.unwrap();
        assert_eq!(updated_empty_xbom.version, "");
        assert_eq!(updated_empty_xbom.description, Some("".to_string()));

        // 7. Test update on non-existent ID returns Ok(None)
        let missing_update = xboms_service::update_xbom(db, 999999, &update_active)
            .await
            .expect("Failed on non-existent update");
        assert!(missing_update.is_none());

        // 8. Delete the XBOM
        let deleted = xboms_service::delete_xbom(db, xbom.id)
            .await
            .expect("Failed to delete XBOM");
        assert!(deleted);
    }
}
