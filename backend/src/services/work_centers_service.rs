use crate::models::{WorkCenter, CreateWorkCenter, UpdateWorkCenter};
use sqlx::{PgPool, Row};

/// Retrieves all work centers from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<WorkCenter>>` - Vector of all work centers or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_work_centers(pool: &PgPool) -> Result<Vec<WorkCenter>, sqlx::Error> {
    let work_centers = sqlx::query_as!(
        WorkCenter,
        r#"
        SELECT id, name, description, code, status, capacity, location, manager_id, created_at, updated_at
        FROM work_centers
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(work_centers)
}

/// Retrieves a work center by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work center ID to retrieve
///
/// # Returns
/// * `Result<Option<WorkCenter>>` - Work center if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_work_center_by_id(pool: &PgPool, id: i32) -> Result<Option<WorkCenter>, sqlx::Error> {
    let work_center = sqlx::query_as!(
        WorkCenter,
        r#"
        SELECT id, name, description, code, status, capacity, location, manager_id, created_at, updated_at
        FROM work_centers
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(work_center)
}

/// Creates a new work center in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `work_center_data` - Data for creating a new work center
///
/// # Returns
/// * `Result<WorkCenter>` - The created work center or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_work_center(pool: &PgPool, work_center_data: &CreateWorkCenter) -> Result<WorkCenter, sqlx::Error> {
    let work_center = sqlx::query_as!(
        WorkCenter,
        r#"
        INSERT INTO work_centers (name, description, code, status, capacity, location, manager_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, name, description, code, status, capacity, location, manager_id, created_at, updated_at
        "#,
        work_center_data.name,
        work_center_data.description,
        work_center_data.code,
        work_center_data.status,
        work_center_data.capacity,
        work_center_data.location,
        work_center_data.manager_id
    )
    .fetch_one(pool)
    .await?;

    Ok(work_center)
}

/// Updates an existing work center in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work center ID to update
/// * `work_center_data` - Data for updating the work center
///
/// # Returns
/// * `Result<Option<WorkCenter>>` - Updated work center if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_work_center(pool: &PgPool, id: i32, work_center_data: &UpdateWorkCenter) -> Result<Option<WorkCenter>, sqlx::Error> {
    let work_center = sqlx::query_as!(
        WorkCenter,
        r#"
        UPDATE work_centers
        SET name = COALESCE($1, name),
            description = COALESCE($2, description),
            code = COALESCE($3, code),
            status = COALESCE($4, status),
            capacity = COALESCE($5, capacity),
            location = COALESCE($6, location),
            manager_id = COALESCE($7, manager_id),
            updated_at = NOW()
        WHERE id = $8
        RETURNING id, name, description, code, status, capacity, location, manager_id, created_at, updated_at
        "#,
        work_center_data.name,
        work_center_data.description,
        work_center_data.code,
        work_center_data.status,
        work_center_data.capacity,
        work_center_data.location,
        work_center_data.manager_id,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(work_center)
}

/// Deletes a work center from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work center ID to delete
///
/// # Returns
/// * `Result<bool>` - True if work center was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_work_center(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM work_centers WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}