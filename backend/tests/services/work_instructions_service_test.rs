//! Integration tests for work_instructions_service module
//!
//! This module contains comprehensive integration tests for the work instructions service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod work_instructions_service_tests {
    use super::*;
    use crucible_backend::services::work_instructions_service;
    use crucible_backend::models::{CreateWorkInstruction, UpdateWorkInstruction};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_instructions(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all work instructions
        let result = work_instructions_service::get_all_work_instructions(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_instruction_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = work_instructions_service::get_work_instruction_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_work_instruction(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test work instruction
        let create_data = CreateWorkInstruction {
            work_order_id: 1,
            title: "Test Work Instruction".to_string(),
            description: Some("This is a test work instruction".to_string()),
            status: "pending".to_string(),
            priority: "medium".to_string(),
            created_by: 1,
            updated_by: 1,
        };

        // Create the work instruction
        let created = work_instructions_service::create_work_instruction(&pool, &create_data).await;
        assert!(created.is_ok());

        let instruction = created.unwrap();

        // Verify the created instruction has expected values
        assert_eq!(instruction.title, "Test Work Instruction");
        assert_eq!(instruction.work_order_id, 1);
        assert_eq!(instruction.status, "pending");

        // Test retrieving by ID
        let retrieved = work_instructions_service::get_work_instruction_by_id(&pool, instruction.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the work instruction
        let update_data = UpdateWorkInstruction {
            work_order_id: Some(2),
            title: Some("Updated Work Instruction".to_string()),
            description: Some("This is an updated test work instruction".to_string()),
            status: Some("completed".to_string()),
            priority: Some("high".to_string()),
            created_by: Some(2),
            updated_by: Some(2),
        };

        let updated = work_instructions_service::update_work_instruction(&pool, instruction.id, &update_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the work instruction
        let deleted = work_instructions_service::delete_work_instruction(&pool, instruction.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
