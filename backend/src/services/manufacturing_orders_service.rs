use crate::models::{ManufacturingOrder, CreateManufacturingOrder, UpdateManufacturingOrder};
use sqlx::{PgPool, Row};

/// Retrieves all manufacturing orders from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<ManufacturingOrder>>` - Vector of all manufacturing orders or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_manufacturing_orders(pool: &PgPool) -> Result<Vec<ManufacturingOrder>, sqlx::Error> {
    let manufacturing_orders = sqlx::query_as!(
        ManufacturingOrder,
        r#"
        SELECT id, mo_number, work_order_id, asset_id, quantity, status, planned_start_date,
               planned_end_date, actual_start_date, actual_end_date, work_center_id, assigned_to, notes, created_at, updated_at
        FROM manufacturing_orders
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(manufacturing_orders)
}

/// Retrieves a manufacturing order by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Manufacturing order ID to retrieve
///
/// # Returns
/// * `Result<Option<ManufacturingOrder>>` - Manufacturing order if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_manufacturing_order_by_id(pool: &PgPool, id: i32) -> Result<Option<ManufacturingOrder>, sqlx::Error> {
    let manufacturing_order = sqlx::query_as!(
        ManufacturingOrder,
        r#"
        SELECT id, mo_number, work_order_id, asset_id, quantity, status, planned_start_date,
               planned_end_date, actual_start_date, actual_end_date, work_center_id, assigned_to, notes, created_at, updated_at
        FROM manufacturing_orders
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(manufacturing_order)
}

/// Creates a new manufacturing order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `manufacturing_order_data` - Data for creating a new manufacturing order
///
/// # Returns
/// * `Result<ManufacturingOrder>` - The created manufacturing order or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_manufacturing_order(pool: &PgPool, manufacturing_order_data: &CreateManufacturingOrder) -> Result<ManufacturingOrder, sqlx::Error> {
    let manufacturing_order = sqlx::query_as!(
        ManufacturingOrder,
        r#"
        INSERT INTO manufacturing_orders (mo_number, work_order_id, asset_id, quantity, status, planned_start_date,
                                          planned_end_date, work_center_id, assigned_to, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING id, mo_number, work_order_id, asset_id, quantity, status, planned_start_date,
                  planned_end_date, actual_start_date, actual_end_date, work_center_id, assigned_to, notes, created_at, updated_at
        "#,
        manufacturing_order_data.mo_number,
        manufacturing_order_data.work_order_id,
        manufacturing_order_data.asset_id,
        manufacturing_order_data.quantity,
        manufacturing_order_data.status,
        manufacturing_order_data.planned_start_date,
        manufacturing_order_data.planned_end_date,
        manufacturing_order_data.work_center_id,
        manufacturing_order_data.assigned_to,
        manufacturing_order_data.notes
    )
    .fetch_one(pool)
    .await?;

    Ok(manufacturing_order)
}

/// Updates an existing manufacturing order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Manufacturing order ID to update
/// * `manufacturing_order_data` - Data for updating the manufacturing order
///
/// # Returns
/// * `Result<Option<ManufacturingOrder>>` - Updated manufacturing order if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_manufacturing_order(pool: &PgPool, id: i32, manufacturing_order_data: &UpdateManufacturingOrder) -> Result<Option<ManufacturingOrder>, sqlx::Error> {
    let manufacturing_order = sqlx::query_as!(
        ManufacturingOrder,
        r#"
        UPDATE manufacturing_orders
        SET mo_number = COALESCE($1, mo_number),
            work_order_id = COALESCE($2, work_order_id),
            asset_id = COALESCE($3, asset_id),
            quantity = COALESCE($4, quantity),
            status = COALESCE($5, status),
            planned_start_date = COALESCE($6, planned_start_date),
            planned_end_date = COALESCE($7, planned_end_date),
            actual_start_date = COALESCE($8, actual_start_date),
            actual_end_date = COALESCE($9, actual_end_date),
            work_center_id = COALESCE($10, work_center_id),
            assigned_to = COALESCE($11, assigned_to),
            notes = COALESCE($12, notes),
            updated_at = NOW()
        WHERE id = $13
        RETURNING id, mo_number, work_order_id, asset_id, quantity, status, planned_start_date,
                  planned_end_date, actual_start_date, actual_end_date, work_center_id, assigned_to, notes, created_at, updated_at
        "#,
        manufacturing_order_data.mo_number,
        manufacturing_order_data.work_order_id,
        manufacturing_order_data.asset_id,
        manufacturing_order_data.quantity,
        manufacturing_order_data.status,
        manufacturing_order_data.planned_start_date,
        manufacturing_order_data.planned_end_date,
        manufacturing_order_data.actual_start_date,
        manufacturing_order_data.actual_end_date,
        manufacturing_order_data.work_center_id,
        manufacturing_order_data.assigned_to,
        manufacturing_order_data.notes,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(manufacturing_order)
}

/// Deletes a manufacturing order from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Manufacturing order ID to delete
///
/// # Returns
/// * `Result<bool>` - True if manufacturing order was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_manufacturing_order(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM manufacturing_orders WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}