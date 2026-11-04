//! Integration tests for production_runs_service module
//!
//! This module contains comprehensive integration tests for the production runs service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod production_runs_service_tests {
    use super::*;
    use crucible_backend::services::production_runs_service;
    use crucible_backend::models::{CreateProductionRun, UpdateProductionRun, production_runs::{ActiveModel, Entity as ProductionRun}};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_production_runs(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all production runs
        let result = production_runs_service::get_all_production_runs(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_production_run_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = production_runs_service::get_production_run_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_production_run(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test production run using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            manufacturing_order_id: sea_orm::ActiveValue::Set(None),
            work_center_id: sea_orm::ActiveValue::Set(None),
            operator_id: sea_orm::ActiveValue::Set(None),
            start_time: sea_orm::ActiveValue::Set(None),
            end_time: sea_orm::ActiveValue::Set(None),
            actual_quantity: sea_orm::ActiveValue::Set(dec!(100)),
            status: sea_orm::ActiveValue::Set("completed".to_string()),
            notes: sea_orm::ActiveValue::Set(Some("Test production run".to_string())),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the production run
        let created = production_runs_service::create_production_run(&pool, &create_data).await;
        assert!(created.is_ok());

        let run = created.unwrap();

        // Verify the created production run has expected values
        assert_eq!(run.manufacturing_order_id, None);
        assert_eq!(run.status, "completed");

        // Test retrieving by ID
        let retrieved = production_runs_service::get_production_run_by_id(&pool, run.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the production run
        create_data.status = sea_orm::ActiveValue::Set("pending".to_string());
        create_data.actual_quantity = sea_orm::ActiveValue::Set(dec!(150));

        let updated = production_runs_service::update_production_run(&pool, run.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the production run
        let deleted = production_runs_service::delete_production_run(&pool, run.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
