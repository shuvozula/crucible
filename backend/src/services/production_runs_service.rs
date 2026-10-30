use crate::models::{production_runs, Createproduction_runs, Updateproduction_runs};
use sqlx::{PgPool, Row};

/// Retrieves all production runs from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<production_runs>>` - Vector of all production_runs or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_production_runss(pool: &PgPool) -> Result<Vec<production_runs>, sqlx::Error> {
    let production_runss = sqlx::query_as!(
        production_runs,
        r#"
        SELECT *
        FROM production_runss
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(production_runss)
}

/// Retrieves a production run by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Production run ID to retrieve
///
/// # Returns
/// * `Result<Option<production_runs>>` - Production run if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_production_runs_by_id(pool: &PgPool, id: i32) -> Result<Option<production_runs>, sqlx::Error> {
    let production_runs = sqlx::query_as!(
        production_runs,
        r#"
        SELECT *
        FROM production_runss
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(production_runs)
}

/// Creates a new production run in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `production_runs_data` - Data for creating a new production_runs
///
/// # Returns
/// * `Result<production_runs>` - The created production_runs or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_production_runs(pool: &PgPool, production_runs_data: &Createproduction_runs) -> Result<production_runs, sqlx::Error> {
    // This is a placeholder - actual implementation would need to be customized
    // based on the specific model structure and fields

    let production_runs = sqlx::query_as!(
        production_runs,
        r#"
        INSERT INTO production_runss (id) VALUES (1)
        RETURNING *
        "#,
    )
    .fetch_one(pool)
    .await?;

    Ok(production_runs)
}

/// Updates an existing production run in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Production run ID to update
/// * `production_runs_data` - Data for updating the production_runs
///
/// # Returns
/// * `Result<Option<production_runs>>` - Updated production_runs if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_production_runs(pool: &PgPool, id: i32, production_runs_data: &Updateproduction_runs) -> Result<Option<production_runs>, sqlx::Error> {
    // This is a placeholder - actual implementation would need to be customized
    // based on the specific model structure and fields

    let production_runs = sqlx::query_as!(
        production_runs,
        r#"
        UPDATE production_runss
        SET updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(production_runs)
}

/// Deletes a production run from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Production run ID to delete
///
/// # Returns
/// * `Result<bool>` - True if production_runs was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_production_runs(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM production_runss WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}