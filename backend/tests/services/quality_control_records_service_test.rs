//! Integration tests for quality_control_records_service module
//!
//! This module contains comprehensive integration tests for the quality control records service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod quality_control_records_service_tests {
    use super::*;
    use crucible_backend::services::quality_control_records_service;
    use crucible_backend::models::{CreateQualityControlRecord, UpdateQualityControlRecord, quality_control_records::{ActiveModel, Entity as QualityControlRecord}};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_quality_control_records(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all quality control records
        let result = quality_control_records_service::get_all_quality_control_records(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_quality_control_record_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = quality_control_records_service::get_quality_control_record_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_quality_control_record(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test quality control record using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            work_order_id: sea_orm::ActiveValue::Set(None),
            product_id: sea_orm::ActiveValue::Set(None),
            inspection_date: sea_orm::ActiveValue::Set(chrono::Utc::now().date_naive()),
            inspector_id: sea_orm::ActiveValue::Set(1),
            status: sea_orm::ActiveValue::Set("pending".to_string()),
            result: sea_orm::ActiveValue::Set("pass".to_string()),
            notes: sea_orm::ActiveValue::Set(Some("Test quality control record".to_string())),
            next_inspection_date: sea_orm::ActiveValue::Set(None),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the quality control record
        let created = quality_control_records_service::create_quality_control_record(&pool, &create_data).await;
        assert!(created.is_ok());

        let record = created.unwrap();

        // Verify the created record has expected values
        assert_eq!(record.work_order_id, None);
        assert_eq!(record.product_id, None);
        assert_eq!(record.status, "pending");

        // Test retrieving by ID
        let retrieved = quality_control_records_service::get_quality_control_record_by_id(&pool, record.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the quality control record
        create_data.status = sea_orm::ActiveValue::Set("completed".to_string());
        create_data.result = sea_orm::ActiveValue::Set("fail".to_string());

        let updated = quality_control_records_service::update_quality_control_record(&pool, record.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the quality control record
        let deleted = quality_control_records_service::delete_quality_control_record(&pool, record.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
