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
        let mut model = users::Model {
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

        // 2. Convert `Model` -> `ActiveModel` and let Postgres assign `id` and timestamps
        let mut active_model = model.clone().into_active_model();
        active_model.id = ActiveValue::NotSet;
        active_model.created_at = ActiveValue::NotSet;
        active_model.updated_at = ActiveValue::NotSet;

        let user = users_service::create_user(db, &active_model)
            .await
            .expect("Failed to create user");
        assert_eq!(user.username, "testuser");
        assert_eq!(user.email, "test@example.com");

        // 3. Exercise the `Related` implementation in `models/users.rs`
        assert!(user.find_related(work_orders::Entity).all(db).await.unwrap().is_empty());

        // 4. Retrieve by ID
        let retrieved = users_service::get_user_by_id(db, user.id)
            .await
            .expect("Failed to retrieve user");
        assert!(retrieved.is_some());

        // 5. Mutate `model`, convert to `ActiveModel`, and mark updated fields as `ActiveValue::Set`
        model.id = user.id;
        model.username = "updateduser".to_string();
        model.email = "updated@example.com".to_string();
        model.role = "supervisor".to_string();

        let mut update_active = model.clone().into_active_model();
        update_active.username = ActiveValue::Set(model.username);
        update_active.email = ActiveValue::Set(model.email);
        update_active.role = ActiveValue::Set(model.role);

        let updated = users_service::update_user(db, user.id, &update_active)
            .await
            .expect("Failed to update user");
        assert!(updated.is_some());
        let updated_user = updated.unwrap();
        assert_eq!(updated_user.username, "updateduser");
        assert_eq!(updated_user.email, "updated@example.com");
        assert_eq!(updated_user.role, "supervisor");

        // 6. Delete the user
        let deleted = users_service::delete_user(db, user.id)
            .await
            .expect("Failed to delete user");
        assert!(deleted);
    }
}
