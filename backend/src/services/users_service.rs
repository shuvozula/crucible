use crate::models::{User, CreateUser, UpdateUser};
use sqlx::{PgPool, Row};

/// Retrieves all users from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<User>>` - Vector of all users or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_users(pool: &PgPool) -> Result<Vec<User>, sqlx::Error> {
    let users = sqlx::query_as!(
        User,
        r#"
        SELECT id, username, email, created_at, updated_at
        FROM users
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(users)
}

/// Retrieves a user by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - User ID to retrieve
///
/// # Returns
/// * `Result<Option<User>>` - User if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_user_by_id(pool: &PgPool, id: i32) -> Result<Option<User>, sqlx::Error> {
    let user = sqlx::query_as!(
        User,
        r#"
        SELECT id, username, email, created_at, updated_at
        FROM users
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

/// Creates a new user in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `user_data` - Data for creating a new user
///
/// # Returns
/// * `Result<User>` - The created user or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_user(pool: &PgPool, user_data: &CreateUser) -> Result<User, sqlx::Error> {
    let user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (username, email)
        VALUES ($1, $2)
        RETURNING id, username, email, created_at, updated_at
        "#,
        user_data.username,
        user_data.email
    )
    .fetch_one(pool)
    .await?;

    Ok(user)
}

/// Updates an existing user in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - User ID to update
/// * `user_data` - Data for updating the user
///
/// # Returns
/// * `Result<Option<User>>` - Updated user if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_user(pool: &PgPool, id: i32, user_data: &UpdateUser) -> Result<Option<User>, sqlx::Error> {
    let user = sqlx::query_as!(
        User,
        r#"
        UPDATE users
        SET username = COALESCE($1, username),
            email = COALESCE($2, email),
            updated_at = NOW()
        WHERE id = $3
        RETURNING id, username, email, created_at, updated_at
        "#,
        user_data.username,
        user_data.email,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

/// Deletes a user from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - User ID to delete
///
/// # Returns
/// * `Result<bool>` - True if user was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_user(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM users WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}