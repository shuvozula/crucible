//! Integration tests for work_instruction_steps_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;
use rust_decimal::Decimal;

#[cfg(test)]
mod work_instruction_steps_service_tests {
    use super::*;
    use crucible_backend::models::{work_instruction_steps, work_instructions};
    use crucible_backend::services::work_instruction_steps_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_instruction_steps(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = work_instruction_steps_service::get_all_work_instruction_steps(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_instruction_step_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result =
            work_instruction_steps_service::get_work_instruction_step_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_work_instruction_step(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `work_instruction_steps::Model`
        let now = Utc::now().naive_utc();
        let model = work_instruction_steps::Model {
            id: 1,
            work_instruction_id: 1,
            step_number: 1,
            description: "Test step".to_string(),
            required_tools: Some("Tool A, Tool B".to_string()),
            safety_precautions: None,
            quality_checkpoints: None,
            estimated_time: Some(Decimal::from(30)),
            sequence_number: Some(1),
            created_at: now,
            updated_at: now,
        };

        // 2. Exercise the `Related` implementation in `models/work_instruction_steps.rs`
        assert!(model.find_related(work_instructions::Entity).all(db).await.unwrap().is_empty());


        // 3. Create the work instruction step
        let created_step = work_instruction_steps_service::create_work_instruction_step(db, &model.into_active_model()).await;
        assert!(created_step.is_ok());

        // 4. Retrieve and verify the step was created
        let retrieved_step = work_instruction_steps_service::get_work_instruction_step_by_id(db, 1).await;
        assert!(retrieved_step.is_ok());
        assert!(retrieved_step.unwrap().is_some());

        // 5. Update the work instruction step
        let update_model = work_instruction_steps::ActiveModel {
            id: ActiveValue::Set(1),
            work_instruction_id: ActiveValue::Set(1),
            step_number: ActiveValue::Set(2), // Change step number
            description: ActiveValue::Set("Updated test step".to_string()),
            required_tools: ActiveValue::Set(Some("Tool A, Tool B, Tool C".to_string())),
            safety_precautions: ActiveValue::Set(Some("Wear safety glasses".to_string())),
            quality_checkpoints: ActiveValue::Set(Some("Check dimensions".to_string())),
            estimated_time: ActiveValue::Set(Some(Decimal::from(45))),
            sequence_number: ActiveValue::Set(Some(2)),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let updated_step = work_instruction_steps_service::update_work_instruction_step(db, 1, &update_model).await;
        assert!(updated_step.is_ok());
        assert!(updated_step.unwrap().is_some());

        // 6. Delete the work instruction step
        let deleted = work_instruction_steps_service::delete_work_instruction_step(db, 1).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());

        // 7. Verify the step was deleted
        let result = work_instruction_steps_service::get_work_instruction_step_by_id(db, 1).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_boundary_conditions_work_instruction_step(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Test with maximum length strings for description (typically 255 chars)
        let long_description = "a".repeat(255); // Max length for most DB varchar fields
        let long_tools = "b".repeat(255);
        let long_safety = "c".repeat(255);
        let long_checkpoints = "d".repeat(255);

        let model_with_long_strings = work_instruction_steps::ActiveModel {
            id: ActiveValue::NotSet,
            work_instruction_id: ActiveValue::Set(1),
            step_number: ActiveValue::Set(1),
            description: ActiveValue::Set(long_description.clone()),
            required_tools: ActiveValue::Set(Some(long_tools.clone())),
            safety_precautions: ActiveValue::Set(Some(long_safety.clone())),
            quality_checkpoints: ActiveValue::Set(Some(long_checkpoints.clone())),
            estimated_time: ActiveValue::Set(Some(Decimal::from(30))),
            sequence_number: ActiveValue::Set(Some(1)),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let result = work_instruction_steps_service::create_work_instruction_step(db, &model_with_long_strings).await;
        assert!(result.is_ok());

        // Test with minimum valid values for numeric fields
        let model_with_min_values = work_instruction_steps::ActiveModel {
            id: ActiveValue::NotSet,
            work_instruction_id: ActiveValue::Set(2),
            step_number: ActiveValue::Set(i32::MIN), // Minimum i32 value
            description: ActiveValue::Set("Min number test".to_string()),
            required_tools: ActiveValue::Set(None),
            safety_precautions: ActiveValue::Set(None),
            quality_checkpoints: ActiveValue::Set(None),
            estimated_time: ActiveValue::Set(Some(Decimal::from(0))), // Zero time
            sequence_number: ActiveValue::Set(Some(0)), // Zero sequence
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let result = work_instruction_steps_service::create_work_instruction_step(db, &model_with_min_values).await;
        assert!(result.is_ok());

        // Test with valid combinations of optional fields (None vs empty strings)
        let model_with_none_fields = work_instruction_steps::ActiveModel {
            id: ActiveValue::NotSet,
            work_instruction_id: ActiveValue::Set(3),
            step_number: ActiveValue::Set(1),
            description: ActiveValue::Set("Test with None fields".to_string()),
            required_tools: ActiveValue::Set(None), // Explicitly None
            safety_precautions: ActiveValue::Set(None), // Explicitly None
            quality_checkpoints: ActiveValue::Set(None), // Explicitly None
            estimated_time: ActiveValue::Set(Some(Decimal::from(15))),
            sequence_number: ActiveValue::Set(None), // Explicitly None
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created_step = work_instruction_steps_service::create_work_instruction_step(db, &model_with_none_fields).await.expect("Failed to create step");
        let created_id = created_step.id;

        // Test updating with boundary values (partial update with NotSet fields)
        let update_model = work_instruction_steps::ActiveModel {
            id: ActiveValue::Set(created_id),
            work_instruction_id: ActiveValue::NotSet, // Should remain unchanged
            step_number: ActiveValue::Set(3), // Should update to 3
            description: ActiveValue::Set("Updated with boundary values".to_string()),
            required_tools: ActiveValue::Set(Some("Tool A, Tool B, Tool C".to_string())),
            safety_precautions: ActiveValue::Set(None), // Should update to None
            quality_checkpoints: ActiveValue::Set(Some("Check dimensions and measurements".to_string())),
            estimated_time: ActiveValue::Set(Some(Decimal::from(60))),
            sequence_number: ActiveValue::Set(Some(3)),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let update_result = work_instruction_steps_service::update_work_instruction_step(db, created_id, &update_model).await;
        assert!(update_result.is_ok());
        let updated = update_result.unwrap().unwrap();
        assert_eq!(updated.step_number, 3);
        assert_eq!(updated.safety_precautions, None);
        assert_eq!(updated.sequence_number, Some(3));

        // Test edge case with empty description (should be allowed if DB allows it)
        let model_with_empty_description = work_instruction_steps::ActiveModel {
            id: ActiveValue::NotSet,
            work_instruction_id: ActiveValue::Set(4),
            step_number: ActiveValue::Set(1),
            description: ActiveValue::Set("".to_string()), // Empty string
            required_tools: ActiveValue::Set(Some("Tool A".to_string())),
            safety_precautions: ActiveValue::Set(None),
            quality_checkpoints: ActiveValue::Set(None),
            estimated_time: ActiveValue::Set(Some(Decimal::from(10))),
            sequence_number: ActiveValue::Set(Some(1)),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let result = work_instruction_steps_service::create_work_instruction_step(db, &model_with_empty_description).await;
        assert!(result.is_ok());
    }
}
