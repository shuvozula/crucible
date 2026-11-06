//! Integration tests for work_instructions_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;

#[cfg(test)]
mod work_instructions_service_tests {
    use super::*;
    use crucible_backend::models::work_instructions::ActiveModel;
    use crucible_backend::services::work_instructions_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_instructions(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let result = work_instructions_service::get_all_work_instructions(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_instruction_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let result = work_instructions_service::get_work_instruction_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_work_instruction(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection
    ) {
        let db = db.await;

        let mut wi_data = ActiveModel {
            id: ActiveValue::Set(1),
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(None),
            version: ActiveValue::Set("1.0".to_string()),
            title: ActiveValue::Set("Test Work Instruction".to_string()),
            description: ActiveValue::Set(Some("Test description".to_string())),
            content: ActiveValue::Set(Some("Step 1: Do thing".to_string())),
            status: ActiveValue::Set("draft".to_string()),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = work_instructions_service::create_work_instruction(db, &wi_data).await;
        assert!(created.is_ok());
        let wi = created.unwrap();

        assert_eq!(wi.title, "Test Work Instruction");
        assert_eq!(wi.status, "draft");

        // Retrieve by ID
        let retrieved = work_instructions_service::get_work_instruction_by_id(db, wi.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Update
        wi_data.title = ActiveValue::Set("Updated Work Instruction".to_string());
        wi_data.status = ActiveValue::Set("approved".to_string());

        let updated = work_instructions_service::update_work_instruction(db, wi.id, &wi_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Delete
        let deleted = work_instructions_service::delete_work_instruction(db, wi.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
