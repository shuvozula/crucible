//! Integration tests for work_centers_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;

#[cfg(test)]
mod work_centers_service_tests {
    use super::*;
    use crucible_backend::models::{work_centers, work_orders};
    use crucible_backend::services::work_centers_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_centers(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = work_centers_service::get_all_work_centers(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_center_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = work_centers_service::get_work_center_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_work_center(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `work_centers::Model`
        let now = Utc::now().naive_utc();
        let mut model = work_centers::Model {
            id: 1,
            code: "WC-001".to_string(),
            name: "Test Work Center".to_string(),
            description: Some("This is a test work center".to_string()),
            location: Some("Floor 1".to_string()),
            capacity: Some(100),
            shape: serde_json::json!([]),
            is_active: true,
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let wc = work_centers_service::create_work_center(db, &active_model)
            .await
            .expect("Failed to create work center");
        assert_eq!(wc.name, "Test Work Center");
        assert!(wc.is_active);

        // 3. Exercise the `Related` implementation in `models/work_centers.rs`
        assert!(wc.find_related(work_orders::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = work_centers_service::get_work_center_by_id(db, wc.id)
            .await
            .expect("Failed to retrieve work center");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = wc.id;
        model.name = "Updated Work Center".to_string();
        model.is_active = false;

        let mut update_active = model.clone().into_active_model();
        update_active.name = ActiveValue::Set(model.name);
        update_active.is_active = ActiveValue::Set(model.is_active);

        let updated = work_centers_service::update_work_center(db, wc.id, &update_active)
            .await
            .expect("Failed to update work center");
        assert!(updated.is_some());
        let updated_wc = updated.unwrap();
        assert_eq!(updated_wc.name, "Updated Work Center");
        assert!(!updated_wc.is_active);

        // 6. Delete the work center
        let deleted = work_centers_service::delete_work_center(db, wc.id)
            .await
            .expect("Failed to delete work center");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_shape_round_trip(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Store a floor shape and read it back: the ring must survive
        // ST_GeomFromGeoJSON's ring closure + ST_AsGeoJSON's closing-point
        // strip unchanged (catches the geometry round-trip bugs of rounds 4/4.5).
        let now = Utc::now().naive_utc();
        let wc = work_centers_service::create_work_center(
            db,
            &work_centers::ActiveModel {
                id: ActiveValue::NotSet,
                code: ActiveValue::Set("WC-SVC-SHAPE-01".to_string()),
                name: ActiveValue::Set("Shape Round Trip".to_string()),
                description: ActiveValue::NotSet,
                location: ActiveValue::NotSet,
                capacity: ActiveValue::NotSet,
                is_active: ActiveValue::Set(true),
                created_at: ActiveValue::Set(now),
                updated_at: ActiveValue::Set(now),
            },
        )
        .await
        .expect("create work center");

        let ring = serde_json::json!([[10, 10], [210, 10], [210, 160], [10, 160]]);
        work_centers_service::set_work_center_shape(db, wc.id, &ring)
            .await
            .expect("set shape");
        let fetched = work_centers_service::get_work_center_by_id(db, wc.id)
            .await
            .expect("get by id")
            .expect("center found");
        assert_eq!(fetched.shape, ring);
    }
}
