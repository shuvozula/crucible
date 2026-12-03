//! Integration tests for mboms_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use chrono::Utc;
use crate::common::{test_db, TestDb};

#[cfg(test)]
mod mboms_service_tests {
    use super::*;
    use crucible_backend::models::{assets, mbom_items, mboms, products};
    use crucible_backend::models::mboms::MbomStatus;
    use crucible_backend::services::mboms_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_mboms(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = mboms_service::get_all_mboms(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_mbom_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;
        let result = mboms_service::get_mbom_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_mbom(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `mboms::Model`
        let now = Utc::now().naive_utc();
        let mut model = mboms::Model {
            id: 1,
            asset_id: None,
            product_id: None,
            version: "1.0".to_string(),
            description: Some("Test MBOM".to_string()),
            effective_date: None,
            status: MbomStatus::Active,
            created_by: None,
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let mbom = mboms_service::create_mbom(db, &active_model)
            .await
            .expect("Failed to create MBOM");
        assert_eq!(mbom.version, "1.0");
        assert_eq!(mbom.status, MbomStatus::Active);

        // 3. Exercise all 3 `Related` implementations in `models/mboms.rs`
        assert!(mbom.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(mbom.find_related(products::Entity).all(db).await.unwrap().is_empty());
        assert!(mbom.find_related(mbom_items::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = mboms_service::get_mbom_by_id(db, mbom.id)
            .await
            .expect("Failed to retrieve MBOM");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = mbom.id;
        model.version = "2.0".to_string();
        model.status = MbomStatus::Draft;

        let mut update_active = model.clone().into_active_model();
        update_active.version = ActiveValue::Set(model.version);
        update_active.status = ActiveValue::Set(model.status);

        let updated = mboms_service::update_mbom(db, mbom.id, &update_active)
            .await
            .expect("Failed to update MBOM");
        assert!(updated.is_some());
        let updated_mbom = updated.unwrap();
        assert_eq!(updated_mbom.version, "2.0");
        assert_eq!(updated_mbom.status, MbomStatus::Draft);

        // 6. Test edge case: update with empty strings
        model.version = "".to_string();
        model.description = Some("".to_string());
        model.status = MbomStatus::Draft;

        let mut update_active_empty = model.clone().into_active_model();
        update_active_empty.version = ActiveValue::Set(model.version);
        update_active_empty.description = ActiveValue::Set(model.description);

        let updated_empty = mboms_service::update_mbom(db, mbom.id, &update_active_empty)
            .await
            .expect("Failed to update with empty strings");
        assert!(updated_empty.is_some());
        let updated_empty_mbom = updated_empty.unwrap();
        assert_eq!(updated_empty_mbom.version, "");
        assert_eq!(updated_empty_mbom.description, Some("".to_string()));

        // 7. Test update on non-existent ID returns Ok(None)
        let missing_update = mboms_service::update_mbom(db, 999999, &update_active)
            .await
            .expect("Failed on non-existent update");
        assert!(missing_update.is_none());

        // 8. Delete the MBOM
        let deleted = mboms_service::delete_mbom(db, mbom.id)
            .await
            .expect("Failed to delete MBOM");
        assert!(deleted);
    }
}
