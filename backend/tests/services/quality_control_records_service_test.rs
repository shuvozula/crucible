//! Integration tests for quality_control_records_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;

#[cfg(test)]
mod quality_control_records_service_tests {
    use super::*;
    use crucible_backend::models::{
        assets, production_runs, products, quality_control_records, suppliers, users,
    };
    use crucible_backend::services::quality_control_records_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_quality_control_records(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = quality_control_records_service::get_all_quality_control_records(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_quality_control_record_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result =
            quality_control_records_service::get_quality_control_record_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_quality_control_record(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let today = chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap();
        let now = Utc::now().naive_utc();

        // 1. Construct a standard SeaORM `quality_control_records::Model`
        let mut model = quality_control_records::Model {
            id: 1,
            production_run_id: None,
            asset_id: None,
            product_id: None,
            supplier_id: None,
            inspection_date: today,
            inspector_id: None,
            status: "pending".to_string(),
            findings: Some("All checks passed".to_string()),
            corrective_actions: None,
            created_at: now,
            updated_at: now,
        };

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let record = quality_control_records_service::create_quality_control_record(db, &active_model)
            .await
            .expect("Failed to create quality control record");
        assert_eq!(record.status, "pending");
        assert_eq!(record.findings, Some("All checks passed".to_string()));

        // 3. Exercise all 5 `Related` implementations in `models/quality_control_records.rs`
        assert!(record.find_related(production_runs::Entity).all(db).await.unwrap().is_empty());
        assert!(record.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(record.find_related(products::Entity).all(db).await.unwrap().is_empty());
        assert!(record.find_related(suppliers::Entity).all(db).await.unwrap().is_empty());
        assert!(record.find_related(users::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved =
            quality_control_records_service::get_quality_control_record_by_id(db, record.id)
                .await
                .expect("Failed to retrieve quality control record");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = record.id;
        model.status = "passed".to_string();
        model.findings = Some("Updated findings".to_string());

        let mut update_active = model.clone().into_active_model();
        update_active.status = ActiveValue::Set(model.status);
        update_active.findings = ActiveValue::Set(model.findings);

        let updated = quality_control_records_service::update_quality_control_record(
            db,
            record.id,
            &update_active,
        )
        .await
        .expect("Failed to update quality control record");
        assert!(updated.is_some());
        let updated_record = updated.unwrap();
        assert_eq!(updated_record.status, "passed");
        assert_eq!(updated_record.findings, Some("Updated findings".to_string()));

        // 6. Delete the quality control record
        let deleted =
            quality_control_records_service::delete_quality_control_record(db, record.id)
                .await
                .expect("Failed to delete quality control record");
        assert!(deleted);
    }
}
