//! Integration tests for work_instruction_steps_service module
//!
//! This module contains comprehensive integration tests for the work instruction steps service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod work_instruction_steps_service_tests {
    use super::*;
    use crucible_backend::services::work_instruction_steps_service;
    use crucible_backend::models::{CreateWorkInstructionStep, UpdateWorkInstructionStep, work_instruction_steps::{ActiveModel, Entity as WorkInstructionStep}};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_instruction_steps(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all work instruction steps
        let result = work_instruction_steps_service::get_all_work_instruction_steps(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_instruction_step_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = work_instruction_steps_service::get_work_instruction_step_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_work_instruction_step(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test work instruction step using ActiveModel (correct approach)
        let mut create_data = ActiveModel {
            work_instruction_id: sea_orm::ActiveValue::Set(None),
            step_number: sea_orm::ActiveValue::Set(1),
            description: sea_orm::ActiveValue::Set("Test work instruction step".to_string()),
            duration_minutes: sea_orm::ActiveValue::Set(30),
            required_tools: sea_orm::ActiveValue::Set(Some("Tool A, Tool B".to_string())),
            notes: sea_orm::ActiveValue::Set(Some("This is a test work instruction step".to_string())),
            created_at: sea_orm::ActiveValue::NotSet,
            updated_at: sea_orm::ActiveValue::NotSet,
        };

        // Create the work instruction step
        let created = work_instruction_steps_service::create_work_instruction_step(&pool, &create_data).await;
        assert!(created.is_ok());

        let step = created.unwrap();

        // Verify the created step has expected values
        assert_eq!(step.step_number, 1);
        assert_eq!(step.work_instruction_id, None);
        assert_eq!(step.description, "Test work instruction step");

        // Test retrieving by ID
        let retrieved = work_instruction_steps_service::get_work_instruction_step_by_id(&pool, step.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the work instruction step
        create_data.step_number = sea_orm::ActiveValue::Set(2);
        create_data.description = sea_orm::ActiveValue::Set("Updated test work instruction step".to_string());

        let updated = work_instruction_steps_service::update_work_instruction_step(&pool, step.id, &create_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the work instruction step
        let deleted = work_instruction_steps_service::delete_work_instruction_step(&pool, step.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
