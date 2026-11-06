//! Integration tests for users_service module
//!
//! Tests all CRUD operations with the database using transaction isolation.

use rstest::*;
use crate::common::db_container;

#[cfg(test)]
mod users_service_tests {
    use super::*;
    use crucible_backend::models::users::ActiveModel;
    use crucible_backend::services::users_service;
    use sea_orm::ActiveValue;

    #[rstest]
    #[tokio::test]
    async fn test_get_all_users(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;
        let result = users_service::get_all_users(db).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_user_by_id(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;
        let result = users_service::get_user_by_id(db, 999999).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_update_delete_user(
        #[future]
        #[from(db_container)]
        db: &'static sea_orm::DatabaseConnection,
    ) {
        let db = db.await;
        let mut user_data = ActiveModel {
            id: ActiveValue::Set(1),
            username: ActiveValue::Set("testuser".to_string()),
            email: ActiveValue::Set("test@example.com".to_string()),
            password_hash: ActiveValue::Set("hashed_password".to_string()),
            first_name: ActiveValue::Set(Some("Test".to_string())),
            last_name: ActiveValue::Set(Some("User".to_string())),
            role: ActiveValue::Set("operator".to_string()),
            department: ActiveValue::Set(Some("Engineering".to_string())),
            is_active: ActiveValue::Set(true),
            created_at: ActiveValue::NotSet,
            updated_at: ActiveValue::NotSet,
        };

        let created = users_service::create_user(db, &user_data).await;
        assert!(created.is_ok());
        let user = created.unwrap();
        assert_eq!(user.username, "testuser");
        assert_eq!(user.email, "test@example.com");

        let retrieved = users_service::get_user_by_id(db, user.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        user_data.username = ActiveValue::Set("updateduser".to_string());
        user_data.email = ActiveValue::Set("updated@example.com".to_string());
        user_data.role = ActiveValue::Set("supervisor".to_string());

        let updated = users_service::update_user(db, user.id, &user_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        let deleted = users_service::delete_user(db, user.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
