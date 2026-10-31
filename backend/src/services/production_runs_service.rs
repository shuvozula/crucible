use crate::models::{ProductionRun, CreateProductionRun, UpdateProductionRun};
use sqlx::{PgPool, Row};

/// Retrieves all production runs from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<ProductionRun>>` - Vector of all production_runs or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_production_runs(pool: &PgPool) -> Result<Vec<ProductionRun>, sqlx::Error> {
    let production_runs = sqlx::query_as!(
        ProductionRun,
        r#"
        SELECT *
        FROM production_runs
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(production_runs)
}

/// Retrieves a production run by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Production run ID to retrieve
///
/// # Returns
/// * `Result<Option<ProductionRun>>` - Production run if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_production_run_by_id(pool: &PgPool, id: i32) -> Result<Option<ProductionRun>, sqlx::Error> {
    let production_run = sqlx::query_as!(
        ProductionRun,
        r#"
        SELECT *
        FROM production_runs
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(production_run)
}

/// Creates a new production run in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `production_run_data` - Data for creating a new production run
///
/// # Returns
/// * `Result<ProductionRun>` - The created production run or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_production_run(pool: &PgPool, production_run_data: &CreateProductionRun) -> Result<ProductionRun, sqlx::Error> {
    // This is a placeholder - actual implementation would need to be customized
    // based on the specific model structure and fields

    let production_run = sqlx::query_as!(
        ProductionRun,
        r#"
        INSERT INTO production_runs (id) VALUES (1)
        RETURNING *
        "#,
    )
    .fetch_one(pool)
    .await?;

    Ok(production_run)
}

/// Updates an existing production run in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Production run ID to update
/// * `production_run_data` - Data for updating the production run
///
/// # Returns
/// * `Result<Option<ProductionRun>>` - Updated production run if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_production_run(pool: &PgPool, id: i32, production_run_data: &UpdateProductionRun) -> Result<Option<ProductionRun>, sqlx::Error> {
    // This is a placeholder - actual implementation would need to be customized
    // based on the specific model structure and fields

    let production_run = sqlx::query_as!(
        ProductionRun,
        r#"
        UPDATE production_runs
        SET updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(production_run)
}

/// Deletes a production run from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Production run ID to delete
///
/// # Returns
/// * `Result<bool>` - True if the production run was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_production_run(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM production_runs WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}
