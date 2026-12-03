//! Integration tests for users_service module
//!
//! Tests all CRUD operations and model relationships against an isolated Postgres container.

use crate::common::{test_db, TestDb};
use chrono::Utc;
use rstest::*;

#[cfg(test)]
mod users_service_tests {
    use super::*;
    use crucible_backend::models::{users, work_orders};
    use crucible_backend::services::users_service;
    use sea_orm::{ActiveValue, IntoActiveModel, ModelTrait};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_users(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = users_service::get_all_users(db).await;
        assert!(result.is_ok());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_user_by_id(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        let result = users_service::get_user_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_user(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // 1. Construct a standard SeaORM `users::Model`
        let now = Utc::now().naive_utc();
        let model = users::Model {
            id: 1,
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password_hash: "hashed_password".to_string(),
            first_name: Some("Test".to_string()),
            last_name: Some("User".to_string()),
            role: "operator".to_string(),
            department: Some("Engineering".to_string()),
            is_active: true,
            created_at: now,
            updated_at: now,
        };

        // 2. Create the user
        let created_user = users_service::create_user(db, &model.into_active_model()).await;
        assert!(created_user.is_ok());

        // 3. Retrieve and verify the user was created
        let retrieved_user = users_service::get_user_by_id(db, 1).await;
        assert!(retrieved_user.is_ok());
        assert!(retrieved_user.as_ref().unwrap().is_some());
        let retrieved_user = retrieved_user.unwrap().expect("created user should exist");
        // Exercise the `Related` implementation in `models/users.rs`
        assert!(retrieved_user.find_related(work_orders::Entity).all(db).await.unwrap().is_empty());


        // 4. Update the user
        let update_model = users::ActiveModel {
            id: ActiveValue::Set(1),
            username: ActiveValue::Set("updateduser".to_string()),
            email: ActiveValue::Set("updated@example.com".to_string()),
            password_hash: ActiveValue::Set("new_hashed_password".to_string()),
            first_name: ActiveValue::Set(Some("Updated".to_string())),
            last_name: ActiveValue::Set(Some("User".to_string())),
            role: ActiveValue::Set("manager".to_string()),
            department: ActiveValue::Set(Some("Management".to_string())),
            is_active: ActiveValue::Set(true),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let updated_user = users_service::update_user(db, 1, &update_model).await;
        assert!(updated_user.is_ok());
        assert!(updated_user.unwrap().is_some());

        // 5. Delete the user
        let deleted = users_service::delete_user(db, 1).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());

        // 6. Verify the user was deleted
        let result = users_service::get_user_by_id(db, 1).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_boundary_conditions_user(
        #[future]
        #[from(test_db)]
        test_db: TestDb,
    ) {
        let test_db = test_db.await;
        let db = &test_db.db;

        // Test with valid boundary values for string fields (max length)
        let long_password = "a".repeat(255); // Max length for password_hash (VARCHAR 255)
        let long_dept = "a".repeat(100); // Max length for department (VARCHAR 100)
        let model_with_long_strings = users::ActiveModel {
            id: ActiveValue::NotSet,
            username: ActiveValue::Set("validuser".to_string()),
            email: ActiveValue::Set("test@example.com".to_string()),
            password_hash: ActiveValue::Set(long_password), // Long password hash
            first_name: ActiveValue::Set(Some("Test".to_string())),
            last_name: ActiveValue::Set(Some("User".to_string())),
            role: ActiveValue::Set("operator".to_string()),
            department: ActiveValue::Set(Some(long_dept)), // Long department name (100 chars)
            is_active: ActiveValue::Set(true),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let result = users_service::create_user(db, &model_with_long_strings).await;
        assert!(result.is_ok());

        // Test valid values with various combinations
        let model_valid = users::ActiveModel {
            id: ActiveValue::NotSet,
            username: ActiveValue::Set("validuser".to_string()),
            email: ActiveValue::Set("test@example.com".to_string()),
            password_hash: ActiveValue::Set("hashed_password".to_string()),
            first_name: ActiveValue::Set(Some("Test".to_string())),
            last_name: ActiveValue::Set(Some("User".to_string())),
            role: ActiveValue::Set("manager".to_string()),
            department: ActiveValue::Set(Some("Engineering".to_string())),
            is_active: ActiveValue::Set(false),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let result = users_service::create_user(db, &model_valid).await;
        assert!(result.is_ok());

        // Test boundary conditions for optional fields (None vs empty)
        let model_with_none_fields = users::ActiveModel {
            id: ActiveValue::NotSet,
            username: ActiveValue::Set("userwithnone".to_string()),
            email: ActiveValue::Set("test2@example.com".to_string()),
            password_hash: ActiveValue::Set("hashed_password2".to_string()),
            first_name: ActiveValue::Set(None), // Explicitly None
            last_name: ActiveValue::Set(None),  // Explicitly None
            role: ActiveValue::Set("operator".to_string()),
            department: ActiveValue::Set(None), // Explicitly None
            is_active: ActiveValue::Set(true),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let result = users_service::create_user(db, &model_with_none_fields).await;
        assert!(result.is_ok());

        // Test updating with boundary values
        let update_model = users::ActiveModel {
            id: ActiveValue::Set(1), // Assuming ID 1 exists from previous test
            username: ActiveValue::NotSet, // No change to username
            email: ActiveValue::Set("updated@example.com".to_string()),
            password_hash: ActiveValue::Set("new_hashed_password".to_string()),
            first_name: ActiveValue::Set(Some("Updated".to_string())),
            last_name: ActiveValue::Set(None), // Update to None
            role: ActiveValue::Set("admin".to_string()),
            department: ActiveValue::Set(Some("IT".to_string())),
            is_active: ActiveValue::Set(true),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let result = users_service::update_user(db, 1, &update_model).await;
        assert!(result.is_ok());
    }
}
