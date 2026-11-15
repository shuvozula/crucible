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
        let mut model = work_instruction_steps::Model {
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

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let step = work_instruction_steps_service::create_work_instruction_step(db, &active_model)
            .await
            .expect("Failed to create work instruction step");
        assert_eq!(step.step_number, 1);
        assert_eq!(step.description, "Test step");

        // 3. Exercise the `Related` implementation in `models/work_instruction_steps.rs`
        assert!(step.find_related(work_instructions::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved =
            work_instruction_steps_service::get_work_instruction_step_by_id(db, step.id)
                .await
                .expect("Failed to retrieve work instruction step");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = step.id;
        model.step_number = 2;
        model.description = "Updated test step".to_string();

        let mut update_active = model.clone().into_active_model();
        update_active.step_number = ActiveValue::Set(model.step_number);
        update_active.description = ActiveValue::Set(model.description);

        let updated = work_instruction_steps_service::update_work_instruction_step(
            db,
            step.id,
            &update_active,
        )
        .await
        .expect("Failed to update work instruction step");
        assert!(updated.is_some());
        let updated_step = updated.unwrap();
        assert_eq!(updated_step.step_number, 2);
        assert_eq!(updated_step.description, "Updated test step");

        // 6. Delete the work instruction step
        let deleted =
            work_instruction_steps_service::delete_work_instruction_step(db, step.id)
                .await
                .expect("Failed to delete work instruction step");
        assert!(deleted);
    }
}
