use crate::models::{Mbom, CreateMbom, UpdateMbom};
use sqlx::{PgPool, Row};

/// Retrieves all MBOMs from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<Mbom>>` - Vector of all MBOMs or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_mboms(pool: &PgPool) -> Result<Vec<Mbom>, sqlx::Error> {
    let mboms = sqlx::query_as!(
        Mbom,
        r#"
        SELECT id, name, description, version, product_id, status, created_by, modified_by, created_at, updated_at
        FROM mboms
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(mboms)
}

/// Retrieves an MBOM by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - MBOM ID to retrieve
///
/// # Returns
/// * `Result<Option<Mbom>>` - MBOM if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_mbom_by_id(pool: &PgPool, id: i32) -> Result<Option<Mbom>, sqlx::Error> {
    let mbom = sqlx::query_as!(
        Mbom,
        r#"
        SELECT id, name, description, version, product_id, status, created_by, modified_by, created_at, updated_at
        FROM mboms
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(mbom)
}

/// Creates a new MBOM in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `mbom_data` - Data for creating a new MBOM
///
/// # Returns
/// * `Result<Mbom>` - The created MBOM or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_mbom(pool: &PgPool, mbom_data: &CreateMbom) -> Result<Mbom, sqlx::Error> {
    let mbom = sqlx::query_as!(
        Mbom,
        r#"
        INSERT INTO mboms (name, description, version, product_id, status, created_by, modified_by)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, name, description, version, product_id, status, created_by, modified_by, created_at, updated_at
        "#,
        mbom_data.name,
        mbom_data.description,
        mbom_data.version,
        mbom_data.product_id,
        mbom_data.status,
        mbom_data.created_by,
        mbom_data.modified_by
    )
    .fetch_one(pool)
    .await?;

    Ok(mbom)
}

/// Updates an existing MBOM in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - MBOM ID to update
/// * `mbom_data` - Data for updating the MBOM
///
/// # Returns
/// * `Result<Option<Mbom>>` - Updated MBOM if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_mbom(pool: &PgPool, id: i32, mbom_data: &UpdateMbom) -> Result<Option<Mbom>, sqlx::Error> {
    let mbom = sqlx::query_as!(
        Mbom,
        r#"
        UPDATE mboms
        SET name = COALESCE($1, name),
            description = COALESCE($2, description),
            version = COALESCE($3, version),
            product_id = COALESCE($4, product_id),
            status = COALESCE($5, status),
            created_by = COALESCE($6, created_by),
            modified_by = COALESCE($7, modified_by),
            updated_at = NOW()
        WHERE id = $8
        RETURNING id, name, description, version, product_id, status, created_by, modified_by, created_at, updated_at
        "#,
        mbom_data.name,
        mbom_data.description,
        mbom_data.version,
        mbom_data.product_id,
        mbom_data.status,
        mbom_data.created_by,
        mbom_data.modified_by,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(mbom)
}

/// Deletes an MBOM from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - MBOM ID to delete
///
/// # Returns
/// * `Result<bool>` - True if MBOM was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_mbom(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM mboms WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}
