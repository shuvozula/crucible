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
        assets, products, products::ProductStatus, work_instruction_steps, work_instructions, work_instructions::WorkInstructionStatus,
    };
    use crucible_backend::services::{products_service, work_instructions_service};
    use sea_orm::{ActiveValue, EntityTrait, IntoActiveModel, ModelTrait};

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
    async fn test_get_work_instruction_by_id_with_valid_data(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a product first
        let product = products::ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set("Test Product".to_string()),
            description: ActiveValue::Set(Some("Test product for work instruction test".to_string())),
            product_code: ActiveValue::Set("PROD-TEST-001".to_string()),
            category: ActiveValue::Set(Some("Electronics".to_string())),
            status: ActiveValue::Set(ProductStatus::Active),
            created_by: ActiveValue::Set(None),
            modified_by: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let product = products_service::create_product(db, &product).await.expect("Failed to create product");

        // Create a work instruction
        let work_instruction = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.0".to_string()),
            title: ActiveValue::Set("Test Work Instruction CRUD".to_string()),
            description: ActiveValue::Set(Some("Test work instruction for CRUD operations".to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_model = work_instruction.clone().into_active_model();
        let work_instruction = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");

        assert_eq!(work_instruction.title, "Test Work Instruction CRUD");
        assert_eq!(work_instruction.product_id, Some(product.id));

        // Verify relationships
        assert!(work_instruction.find_related(assets::Entity).all(db).await.unwrap().is_empty());
        assert!(work_instruction.find_related(products::Entity).all(db).await.unwrap().len() == 1);
        assert!(work_instruction.find_related(work_instruction_steps::Entity).all(db).await.unwrap().is_empty());
        assert!(work_instruction.find_linked(work_instructions::Entity).all(db).await.unwrap().is_empty());

        // Retrieve the work instruction by ID
        let retrieved = work_instructions_service::get_work_instruction_by_id(db, work_instruction.id)
            .await
            .expect("Failed to retrieve work instruction");
        assert!(retrieved.is_some());

        // Clean up - delete the work instruction
        let delete_result = work_instructions::Entity::delete_by_id(work_instruction.id)
            .exec(db)
            .await;
        assert!(delete_result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_work_instruction_by_id_with_invalid_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Try to retrieve a non-existent work instruction
        let result = work_instructions_service::get_work_instruction_by_id(db, 999999)
            .await
            .expect("Failed to retrieve work instruction");
        assert!(result.is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_work_instruction_with_valid_data(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a product first
        let product = products::ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set("Test Product for Create".to_string()),
            description: ActiveValue::Set(Some("Test product for create test".to_string())),
            product_code: ActiveValue::Set("PROD-CREATE-001".to_string()),
            category: ActiveValue::Set(Some("Electronics".to_string())),
            status: ActiveValue::Set(ProductStatus::Active),
            created_by: ActiveValue::Set(None),
            modified_by: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let product = products_service::create_product(db, &product).await.expect("Failed to create product");

        // Create a work instruction
        let work_instruction = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.0".to_string()),
            title: ActiveValue::Set("Test Work Instruction Create".to_string()),
            description: ActiveValue::Set(Some("Test work instruction for create operation".to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_model = work_instruction.clone().into_active_model();
        let created_work_instruction = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");

        assert_eq!(created_work_instruction.title, "Test Work Instruction Create");
        assert_eq!(created_work_instruction.product_id, Some(product.id));

        // Clean up - delete the work instruction
        let delete_result = work_instructions::Entity::delete_by_id(created_work_instruction.id)
            .exec(db)
            .await;
        assert!(delete_result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_work_instruction_with_null_fields(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a product first
        let product = products::ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set("Test Product for Null Fields".to_string()),
            description: ActiveValue::Set(Some("Test product for null fields test".to_string())),
            product_code: ActiveValue::Set("PROD-NULL-001".to_string()),
            category: ActiveValue::Set(Some("Electronics".to_string())),
            status: ActiveValue::Set(ProductStatus::Active),
            created_by: ActiveValue::Set(None),
            modified_by: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let product = products_service::create_product(db, &product).await.expect("Failed to create product");

        // Create a work instruction with null fields
        let work_instruction = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.0".to_string()),
            title: ActiveValue::Set("Work Instruction with Null Fields".to_string()),
            description: ActiveValue::Set(None), // This is null
            content: ActiveValue::Set(None), // This is null
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_model = work_instruction.clone().into_active_model();
        let created_work_instruction = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");

        assert_eq!(created_work_instruction.title, "Work Instruction with Null Fields");
        assert_eq!(created_work_instruction.description, None);

        // Clean up - delete the work instruction
        let delete_result = work_instructions::Entity::delete_by_id(created_work_instruction.id)
            .exec(db)
            .await;
        assert!(delete_result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_work_instruction_with_special_characters(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a product first
        let product = products::ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set("Test Product for Special Chars".to_string()),
            description: ActiveValue::Set(Some("Test product for special characters test".to_string())),
            product_code: ActiveValue::Set("PROD-SPECIAL-001".to_string()),
            category: ActiveValue::Set(Some("Electronics".to_string())),
            status: ActiveValue::Set(ProductStatus::Active),
            created_by: ActiveValue::Set(None),
            modified_by: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let product = products_service::create_product(db, &product).await.expect("Failed to create product");

        // Create a work instruction with special characters
        let work_instruction = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.0".to_string()),
            title: ActiveValue::Set("Work Instruction with Special Chars!@#$%^&*()".to_string()),
            description: ActiveValue::Set(Some("Test work instruction with special characters".to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_model = work_instruction.clone().into_active_model();
        let work_instruction = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");

        // Verify the special characters were handled correctly
        assert_eq!(work_instruction.title, "Work Instruction with Special Chars!@#$%^&*()");

        // Clean up
        let delete_result = work_instructions::Entity::delete_by_id(work_instruction.id)
            .exec(db)
            .await;
        assert!(delete_result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_work_instruction_with_long_description(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a product first
        let product = products::ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set("Test Product for Long Description".to_string()),
            description: ActiveValue::Set(Some("Test product for long description test".to_string())),
            product_code: ActiveValue::Set("PROD-LONG-001".to_string()),
            category: ActiveValue::Set(Some("Electronics".to_string())),
            status: ActiveValue::Set(ProductStatus::Active),
            created_by: ActiveValue::Set(None),
            modified_by: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let product = products_service::create_product(db, &product).await.expect("Failed to create product");

        // Create a work instruction with long description
        let long_description = "This is a very long description that tests the handling of large text data in work instructions. It should be able to handle extensive content without issues and properly store it in the database for later retrieval. This test verifies that our implementation correctly handles text fields with significant content.";

        let work_instruction = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.0".to_string()),
            title: ActiveValue::Set("Work Instruction with Long Description".to_string()),
            description: ActiveValue::Set(Some(long_description.to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_model = work_instruction.clone().into_active_model();
        let work_instruction = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");

        // Verify the long description was handled correctly
        assert_eq!(work_instruction.title, "Work Instruction with Long Description");
        assert_eq!(work_instruction.description, Some(long_description.to_string()));

        // Clean up
        let delete_result = work_instructions::Entity::delete_by_id(work_instruction.id)
            .exec(db)
            .await;
        assert!(delete_result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_update_work_instruction(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a product first
        let product = products::ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set("Test Product for Update".to_string()),
            description: ActiveValue::Set(Some("Test product for update test".to_string())),
            product_code: ActiveValue::Set("PROD-UPDATE-001".to_string()),
            category: ActiveValue::Set(Some("Electronics".to_string())),
            status: ActiveValue::Set(ProductStatus::Active),
            created_by: ActiveValue::Set(None),
            modified_by: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let product = products_service::create_product(db, &product).await.expect("Failed to create product");

        // Create a work instruction first
        let work_instruction = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.0".to_string()),
            title: ActiveValue::Set("Original Title".to_string()),
            description: ActiveValue::Set(Some("Original description".to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_model = work_instruction.clone().into_active_model();
        let created_work_instruction = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");

        // Test updating the work instruction
        let mut update_data = created_work_instruction.clone().into_active_model();
        update_data.version = ActiveValue::Set("1.0.1".to_string());
        update_data.title = ActiveValue::Set("Updated Title".to_string());
        update_data.description = ActiveValue::Set(Some("Updated description".to_string()));
        update_data.status = ActiveValue::Set(WorkInstructionStatus::Active);

        let result = work_instructions_service::update_work_instruction(db, created_work_instruction.id, &update_data).await;
        assert!(result.is_ok());

        // Verify the update worked
        let updated_work_instruction = result.unwrap().expect("Should have returned updated work instruction");
        assert_eq!(updated_work_instruction.title, "Updated Title");
        assert_eq!(updated_work_instruction.version, "1.0.1");
        assert_eq!(updated_work_instruction.description, Some("Updated description".to_string()));

        // Clean up - delete the work instruction
        let delete_result = work_instructions::Entity::delete_by_id(created_work_instruction.id)
            .exec(db)
            .await;
        assert!(delete_result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_update_work_instruction_not_found(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Try to update a non-existent work instruction
        let update_data = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(None),
            version: ActiveValue::Set("1.0.1".to_string()),
            title: ActiveValue::Set("Updated Title".to_string()),
            description: ActiveValue::Set(Some("Updated description".to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Active),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let result = work_instructions_service::update_work_instruction(db, 999999, &update_data).await;
        assert!(result.is_ok());

        // Should return None when updating non-existent record
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_delete_work_instruction(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a product first
        let product = products::ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set("Test Product for Delete".to_string()),
            description: ActiveValue::Set(Some("Test product for delete test".to_string())),
            product_code: ActiveValue::Set("PROD-DELETE-001".to_string()),
            category: ActiveValue::Set(Some("Electronics".to_string())),
            status: ActiveValue::Set(ProductStatus::Active),
            created_by: ActiveValue::Set(None),
            modified_by: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let product = products_service::create_product(db, &product).await.expect("Failed to create product");

        // Create a work instruction first
        let work_instruction = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.0".to_string()),
            title: ActiveValue::Set("Test Work Instruction for Delete".to_string()),
            description: ActiveValue::Set(Some("Test work instruction for delete operation".to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_model = work_instruction.clone().into_active_model();
        let created_work_instruction = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");

        // Delete the work instruction
        let result = work_instructions_service::delete_work_instruction(db, created_work_instruction.id).await;
        assert!(result.is_ok());
        assert!(result.unwrap());

        // Verify it's deleted by trying to retrieve it
        let retrieved = work_instructions_service::get_work_instruction_by_id(db, created_work_instruction.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_delete_work_instruction_not_found(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Try to delete a non-existent work instruction
        let result = work_instructions_service::delete_work_instruction(db, 999999).await;
        assert!(result.is_ok());
        assert!(!result.unwrap()); // Should return false for non-existent record
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_all_work_instructions_with_multiple_records(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a product first
        let product = products::ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set("Test Product for Multiple Records".to_string()),
            description: ActiveValue::Set(Some("Test product for multiple records test".to_string())),
            product_code: ActiveValue::Set("PROD-MULTI-001".to_string()),
            category: ActiveValue::Set(Some("Electronics".to_string())),
            status: ActiveValue::Set(ProductStatus::Active),
            created_by: ActiveValue::Set(None),
            modified_by: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let product = products_service::create_product(db, &product).await.expect("Failed to create product");

        // Create two work instructions
        let work_instruction_1 = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.0".to_string()),
            title: ActiveValue::Set("Work Instruction 1".to_string()),
            description: ActiveValue::Set(Some("First test instruction".to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_2 = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.1".to_string()),
            title: ActiveValue::Set("Work Instruction 2".to_string()),
            description: ActiveValue::Set(Some("Second test instruction".to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_model = work_instruction_1.clone().into_active_model();
        let _work_instruction_1 = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");
        let work_instruction_model = work_instruction_2.clone().into_active_model();
        let _work_instruction_2 = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");

        // Retrieve all work instructions
        let result = work_instructions_service::get_all_work_instructions(db).await;
        assert!(result.is_ok());

        let work_instructions = result.unwrap();
        assert!(!work_instructions.is_empty());
        assert!(work_instructions.len() >= 2);
    }

    #[rstest]
    #[tokio::test]
    async fn test_work_instruction_data_validation(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Create a product first
        let product = products::ActiveModel {
            id: ActiveValue::NotSet,
            name: ActiveValue::Set("Test Product for Validation".to_string()),
            description: ActiveValue::Set(Some("Test product for validation test".to_string())),
            product_code: ActiveValue::Set("PROD-VALIDATE-001".to_string()),
            category: ActiveValue::Set(Some("Electronics".to_string())),
            status: ActiveValue::Set(ProductStatus::Active),
            created_by: ActiveValue::Set(None),
            modified_by: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let product = products_service::create_product(db, &product).await.expect("Failed to create product");

        // Create a work instruction with valid data
        let work_instruction = work_instructions::ActiveModel {
            id: ActiveValue::NotSet,
            asset_id: ActiveValue::Set(None),
            product_id: ActiveValue::Set(Some(product.id)),
            version: ActiveValue::Set("1.0.0".to_string()),
            title: ActiveValue::Set("Valid Work Instruction Title".to_string()),
            description: ActiveValue::Set(Some("Valid description".to_string())),
            content: ActiveValue::Set(None),
            status: ActiveValue::Set(WorkInstructionStatus::Draft),
            created_by: ActiveValue::Set(None),
            approved_by: ActiveValue::Set(None),
            approved_at: ActiveValue::Set(None),
            effective_date: ActiveValue::Set(None),
            created_at: ActiveValue::Set(Utc::now().naive_utc()),
            updated_at: ActiveValue::Set(Utc::now().naive_utc()),
        };

        let work_instruction_model = work_instruction.clone().into_active_model();
        let created_work_instruction = work_instructions_service::create_work_instruction(db, &work_instruction_model)
            .await
            .expect("Failed to create work-instruction");

        assert_eq!(created_work_instruction.title, "Valid Work Instruction Title");
        assert_eq!(created_work_instruction.version, "1.0.0");
        assert_eq!(created_work_instruction.status, WorkInstructionStatus::Draft);

        // Clean up - delete the work instruction
        let delete_result = work_instructions::Entity::delete_by_id(created_work_instruction.id)
            .exec(db)
            .await;
        assert!(delete_result.is_ok());
    }
}
