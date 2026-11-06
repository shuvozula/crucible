//! Integration tests for work_instruction_steps_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;
use rust_decimal::Decimal;

#[cfg(test)]
mod work_instruction_steps_service_tests {
    use super::*;
    use crucible_backend::models::work_instruction_steps::ActiveModel;
    use crucible_backend::services::work_instruction_steps_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_instruction_steps(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;

        let result = work_instruction_steps_service::get_all_work_instruction_steps(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_instruction_step_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;

        let result = work_instruction_steps_service::get_work_instruction_step_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_work_instruction_step(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;

        let mut step_data = ActiveModel {
            id: ActiveValue::Set(1),
            work_instruction_id: ActiveValue::Set(1),
            step_number: ActiveValue::Set(1),
            description: ActiveValue::Set("Test step".to_string()),
            required_tools: ActiveValue::Set(Some("Tool A, Tool B".to_string())),
            safety_precautions: ActiveValue::Set(None),
            quality_checkpoints: ActiveValue::Set(None),
            estimated_time: ActiveValue::Set(Some(Decimal::from(30))),
            sequence_number: ActiveValue::Set(Some(1)),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = work_instruction_steps_service::create_work_instruction_step(db, &step_data).await;
        assert!(created.is_ok());
        let step = created.unwrap();

        assert_eq!(step.step_number, 1);
        assert_eq!(step.description, "Test step");

        // Retrieve by ID
        let retrieved = work_instruction_steps_service::get_work_instruction_step_by_id(db, step.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Update
        step_data.step_number = ActiveValue::Set(2);
        step_data.description = ActiveValue::Set("Updated test step".to_string());

        let updated = work_instruction_steps_service::update_work_instruction_step(db, step.id, &step_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Delete
        let deleted = work_instruction_steps_service::delete_work_instruction_step(db, step.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
