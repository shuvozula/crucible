//! Integration tests for work_instructions_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;

#[cfg(test)]
mod work_instructions_service_tests {
    use super::*;
    use crucible_backend::models::{
        assets, products, work_instruction_steps, work_instructions,
    };
    use crucible_backend::services::work_instructions_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_instructions(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = work_instructions_service::get_all_work_instructions(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_instruction_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result =
            work_instructions_service::get_work_instruction_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_work_instruction(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let now = Utc::now().naive_utc();
        let mut model = work_instructions::Model {
            id: 1,
            asset_id: None,
            product_id: None,
            version: "1.0".to_string(),
            title: "Test Work Instruction".to_string(),
            description: Some("Test description".to_string()),
            content: Some("Step 1: Do thing".to_string()),
            status: "draft".to_string(),
            created_by: None,
            approved_by: None,
            approved_at: None,
            effective_date: None,
            created_at: now,
            updated_at: now,
        };

        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let wi = work_instructions_service::create_work_instruction(db, &active_model)
            .await
            .expect("Failed to create work instruction");
        assert_eq!(wi.title, "Test Work Instruction");
        assert_eq!(wi.status, "draft");

        assert!(wi.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(wi.find_related(products::Entity).all(db).await.unwrap().is_empty());
        assert!(wi.find_related(work_instruction_steps::Entity).all(db).await.unwrap().is_empty());
        assert!(wi.find_linked(work_instructions::Entity).all(db).await.unwrap().is_empty());

        let retrieved = work_instructions_service::get_work_instruction_by_id(db, wi.id)
            .await
            .expect("Failed to retrieve work instruction");
        assert!(retrieved.is_some());

        model.id = wi.id;
        model.title = "Updated Work Instruction".to_string();
        model.status = "approved".to_string();

        let mut update_active = model.clone().into_active_model();
        update_active.title = ActiveValue::Set(model.title);
        update_active.status = ActiveValue::Set(model.status);

        let updated = work_instructions_service::update_work_instruction(
            db,
            wi.id,
            &update_active,
        )
        .await
        .expect("Failed to update work instruction");
        assert!(updated.is_some());
        let updated_wi = updated.unwrap();
        assert_eq!(updated_wi.title, "Updated Work Instruction");
        assert_eq!(updated_wi.status, "approved");

        let deleted = work_instructions_service::delete_work_instruction(db, wi.id)
            .await
            .expect("Failed to delete work instruction");
        assert!(deleted);
    }
}
