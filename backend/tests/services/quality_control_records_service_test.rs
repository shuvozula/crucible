//! Integration tests for quality_control_records_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;

#[cfg(test)]
mod quality_control_records_service_tests {
    use super::*;
    use crucible_backend::models::quality_control_records::ActiveModel;
    use crucible_backend::services::quality_control_records_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_quality_control_records(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;

        let result = quality_control_records_service::get_all_quality_control_records(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_quality_control_record_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;

        let result = quality_control_records_service::get_quality_control_record_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_quality_control_record(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;

        let today = chrono::NaiveDate::from_ymd_opt(2025, 1, 15).unwrap();

        let mut qc_data = ActiveModel {
            id: ActiveValue::Set(1),
            production_run_id: ActiveValue::Set(None),
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(None),
            supplier_id: ActiveValue::Set(None),
            inspection_date: ActiveValue::Set(today),
            inspector_id: ActiveValue::Set(None),
            status: ActiveValue::Set("pending".to_string()),
            findings: ActiveValue::Set(Some("All checks passed".to_string())),
            corrective_actions: ActiveValue::Set(None),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = quality_control_records_service::create_quality_control_record(db, &qc_data).await;
        assert!(created.is_ok());
        let record = created.unwrap();

        assert_eq!(record.status, "pending");

        // Retrieve by ID
        let retrieved = quality_control_records_service::get_quality_control_record_by_id(db, record.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Update
        qc_data.status = ActiveValue::Set("passed".to_string());
        qc_data.findings = ActiveValue::Set(Some("Updated findings".to_string()));

        let updated = quality_control_records_service::update_quality_control_record(db, record.id, &qc_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Delete
        let deleted = quality_control_records_service::delete_quality_control_record(db, record.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
