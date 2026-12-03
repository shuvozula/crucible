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
        assets, production_runs, products, quality_control_records, quality_control_records::QualityControlStatus, suppliers, users,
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
            status: QualityControlStatus::Pending,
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
        assert_eq!(record.status, QualityControlStatus::Pending);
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
        model.status = QualityControlStatus::Passed;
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
        assert_eq!(updated_record.status, QualityControlStatus::Passed);
        assert_eq!(updated_record.findings, Some("Updated findings".to_string()));

        // 6. Delete the quality control record
        let deleted =
            quality_control_records_service::delete_quality_control_record(db, record.id)
                .await
                .expect("Failed to delete quality control record");
        assert!(deleted);
    }

    #[rstest]
    #[tokio::test]
    async fn test_comprehensive_boundary_conditions_quality_control_record(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let today = chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap();
        let now = Utc::now().naive_utc();

        // Create a base quality control record
        let model = quality_control_records::Model {
            id: 1,
            production_run_id: None,
            asset_id: None,
            product_id: None,
            supplier_id: None,
            inspection_date: today,
            inspector_id: None,
            status: QualityControlStatus::Pending,
            findings: Some("Initial findings".to_string()),
            corrective_actions: None,
            created_at: now,
            updated_at: now,
        };

        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let record = quality_control_records_service::create_quality_control_record(db, &active_model)
            .await
            .expect("Failed to create quality control record");

        // Test 1: Update with all fields set to NotSet (should preserve existing values)
        let mut no_update_model = model.clone().into_active_model();
        no_update_model.production_run_id = ActiveValue::NotSet;
        no_update_model.asset_id = ActiveValue::NotSet;
        no_update_model.product_id = ActiveValue::NotSet;
        no_update_model.supplier_id = ActiveValue::NotSet;
        no_update_model.inspection_date = ActiveValue::NotSet;
        no_update_model.inspector_id = ActiveValue::NotSet;
        no_update_model.status = ActiveValue::NotSet;
        no_update_model.findings = ActiveValue::NotSet;
        no_update_model.corrective_actions = ActiveValue::NotSet;

        let updated_no = quality_control_records_service::update_quality_control_record(
            db,
            record.id,
            &no_update_model,
        )
        .await
        .expect("Failed to update with no changes");
        assert!(updated_no.is_some());
        let updated_no_record = updated_no.unwrap();
        // All fields should remain unchanged
        assert_eq!(updated_no_record.status, QualityControlStatus::Pending);
        assert_eq!(updated_no_record.findings, Some("Initial findings".to_string()));

        // Test 2: Update with default status
        let mut default_status_model = model.clone().into_active_model();
        default_status_model.status = ActiveValue::Set(QualityControlStatus::Pending);

        let updated_default = quality_control_records_service::update_quality_control_record(
            db,
            record.id,
            &default_status_model,
        )
        .await
        .expect("Failed to update with default status");
        assert!(updated_default.is_some());
        let updated_default_record = updated_default.unwrap();
        assert_eq!(updated_default_record.status, QualityControlStatus::Pending);

        // Test 3: Update with null values for optional fields
        let mut null_fields_model = model.clone().into_active_model();
        null_fields_model.production_run_id = ActiveValue::Set(None);
        null_fields_model.asset_id = ActiveValue::Set(None);
        null_fields_model.product_id = ActiveValue::Set(None);
        null_fields_model.supplier_id = ActiveValue::Set(None);
        null_fields_model.inspector_id = ActiveValue::Set(None);

        let updated_nulls = quality_control_records_service::update_quality_control_record(
            db,
            record.id,
            &null_fields_model,
        )
        .await
        .expect("Failed to update with null fields");
        assert!(updated_nulls.is_some());
        let updated_nulls_record = updated_nulls.unwrap();
        assert_eq!(updated_nulls_record.production_run_id, None);
        assert_eq!(updated_nulls_record.asset_id, None);
        assert_eq!(updated_nulls_record.product_id, None);
        assert_eq!(updated_nulls_record.supplier_id, None);
        assert_eq!(updated_nulls_record.inspector_id, None);

        // Test 4: Update with valid status enum values
        for (_status_label, status_val) in [("Passed", QualityControlStatus::Passed), ("Failed", QualityControlStatus::Failed), ("Pending", QualityControlStatus::Pending)] {
            let mut status_model = model.clone().into_active_model();
            status_model.status = ActiveValue::Set(status_val);

            let updated_status = quality_control_records_service::update_quality_control_record(
                db,
                record.id,
                &status_model,
            )
            .await
            .expect("Failed to update with valid status");
            assert!(updated_status.is_some());
            let updated_status_record = updated_status.unwrap();
            assert_eq!(updated_status_record.status, status_val);
        }

        // Test 5: Update with long findings text (boundary condition)
        let long_findings = "A".repeat(1000); // 1000 character string
        let mut long_findings_model = model.clone().into_active_model();
        long_findings_model.findings = ActiveValue::Set(Some(long_findings));

        let updated_long = quality_control_records_service::update_quality_control_record(
            db,
            record.id,
            &long_findings_model,
        )
        .await
        .expect("Failed to update with long findings");
        assert!(updated_long.is_some());
        let updated_long_record = updated_long.unwrap();
        assert_eq!(updated_long_record.findings, Some("A".repeat(1000)));

        // Test 6: Update with null findings (should be valid)
        let mut null_findings_model = model.clone().into_active_model();
        null_findings_model.findings = ActiveValue::Set(None);

        let updated_null_findings = quality_control_records_service::update_quality_control_record(
            db,
            record.id,
            &null_findings_model,
        )
        .await
        .expect("Failed to update with null findings");
        assert!(updated_null_findings.is_some());
        let updated_null_findings_record = updated_null_findings.unwrap();
        assert_eq!(updated_null_findings_record.findings, None);

        // Test 7: Update with valid inspection date
        let future_date = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let mut date_model = model.clone().into_active_model();
        date_model.inspection_date = ActiveValue::Set(future_date);

        let updated_date = quality_control_records_service::update_quality_control_record(
            db,
            record.id,
            &date_model,
        )
        .await
        .expect("Failed to update with future date");
        assert!(updated_date.is_some());
        let updated_date_record = updated_date.unwrap();
        assert_eq!(updated_date_record.inspection_date, future_date);

        // Clean up
        let deleted = quality_control_records_service::delete_quality_control_record(db, record.id)
            .await
            .expect("Failed to delete quality control record");
        assert!(deleted);
    }
}