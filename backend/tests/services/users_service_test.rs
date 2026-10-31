//! Integration tests for users_service module
//!
//! This module contains comprehensive integration tests for the users service,
//! ensuring that all CRUD operations work correctly with the database.

use rstest::*;
use sqlx::PgPool;
use common::db_fixture;

#[cfg(test)]
mod users_service_tests {
    use super::*;
    use crucible_backend::services::users_service;
    use crucible_backend::models::{CreateUser, UpdateUser};

    #[rstest]
    #[tokio::test]
    async fn test_get_all_users(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test that we can retrieve all users
        let result = users_service::get_all_users(&pool).await;

        assert!(result.is_ok());
        // We don't assert on specific count since database might be empty or have data
    }

    #[rstest]
    #[tokio::test]
    async fn test_get_user_by_id(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Test with non-existent ID
        let result = users_service::get_user_by_id(&pool, 999999).await;

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[rstest]
    #[tokio::test]
    async fn test_create_and_delete_user(#[future] db_fixture::db_pool: PgPool) {
        let pool = db_pool.await;

        // Create a test user
        let create_data = CreateUser {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            first_name: "Test".to_string(),
            last_name: "User".to_string(),
            role: "operator".to_string(),
            status: "active".to_string(),
            notes: Some("Test user".to_string()),
        };

        // Create the user
        let created = users_service::create_user(&pool, &create_data).await;
        assert!(created.is_ok());

        let user = created.unwrap();

        // Verify the created user has expected values
        assert_eq!(user.username, "testuser");
        assert_eq!(user.email, "test@example.com");
        assert_eq!(user.status, "active");

        // Test retrieving by ID
        let retrieved = users_service::get_user_by_id(&pool, user.id).await;
        assert!(retrieved.is_ok());
        assert!(retrieved.unwrap().is_some());

        // Test updating the user
        let update_data = UpdateUser {
            username: Some("updateduser".to_string()),
            email: Some("updated@example.com".to_string()),
            first_name: Some("Updated".to_string()),
            last_name: Some("User".to_string()),
            role: Some("supervisor".to_string()),
            status: Some("inactive".to_string()),
            notes: Some("Updated test user".to_string()),
        };

        let updated = users_service::update_user(&pool, user.id, &update_data).await;
        assert!(updated.is_ok());
        assert!(updated.unwrap().is_some());

        // Test deleting the user
        let deleted = users_service::delete_user(&pool, user.id).await;
        assert!(deleted.is_ok());
        assert!(deleted.unwrap());
    }
}
