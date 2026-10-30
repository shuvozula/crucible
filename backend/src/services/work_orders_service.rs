use crate::models::{WorkOrder, CreateWorkOrder, UpdateWorkOrder};
use sqlx::{PgPool, Row};

/// Retrieves all work orders from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<WorkOrder>>` - Vector of all work orders or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_work_orders(pool: &PgPool) -> Result<Vec<WorkOrder>, sqlx::Error> {
    let work_orders = sqlx::query_as!(
        WorkOrder,
        r#"
        SELECT id, work_order_number, asset_id, status, priority, planned_start_date,
               planned_end_date, actual_start_date, actual_end_date, assigned_to, notes, created_at, updated_at
        FROM work_orders
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(work_orders)
}

/// Retrieves a work order by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work order ID to retrieve
///
/// # Returns
/// * `Result<Option<WorkOrder>>` - Work order if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_work_order_by_id(pool: &PgPool, id: i32) -> Result<Option<WorkOrder>, sqlx::Error> {
    let work_order = sqlx::query_as!(
        WorkOrder,
        r#"
        SELECT id, work_order_number, asset_id, status, priority, planned_start_date,
               planned_end_date, actual_start_date, actual_end_date, assigned_to, notes, created_at, updated_at
        FROM work_orders
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(work_order)
}

/// Creates a new work order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `work_order_data` - Data for creating a new work order
///
/// # Returns
/// * `Result<WorkOrder>` - The created work order or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_work_order(pool: &PgPool, work_order_data: &CreateWorkOrder) -> Result<WorkOrder, sqlx::Error> {
    let work_order = sqlx::query_as!(
        WorkOrder,
        r#"
        INSERT INTO work_orders (work_order_number, asset_id, status, priority, planned_start_date,
                                planned_end_date, assigned_to, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id, work_order_number, asset_id, status, priority, planned_start_date,
                  planned_end_date, actual_start_date, actual_end_date, assigned_to, notes, created_at, updated_at
        "#,
        work_order_data.work_order_number,
        work_order_data.asset_id,
        work_order_data.status,
        work_order_data.priority,
        work_order_data.planned_start_date,
        work_order_data.planned_end_date,
        work_order_data.assigned_to,
        work_order_data.notes
    )
    .fetch_one(pool)
    .await?;

    Ok(work_order)
}

/// Updates an existing work order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work order ID to update
/// * `work_order_data` - Data for updating the work order
///
/// # Returns
/// * `Result<Option<WorkOrder>>` - Updated work order if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_work_order(pool: &PgPool, id: i32, work_order_data: &UpdateWorkOrder) -> Result<Option<WorkOrder>, sqlx::Error> {
    let work_order = sqlx::query_as!(
        WorkOrder,
        r#"
        UPDATE work_orders
        SET work_order_number = COALESCE($1, work_order_number),
            asset_id = COALESCE($2, asset_id),
            status = COALESCE($3, status),
            priority = COALESCE($4, priority),
            planned_start_date = COALESCE($5, planned_start_date),
            planned_end_date = COALESCE($6, planned_end_date),
            actual_start_date = COALESCE($7, actual_start_date),
            actual_end_date = COALESCE($8, actual_end_date),
            assigned_to = COALESCE($9, assigned_to),
            notes = COALESCE($10, notes),
            updated_at = NOW()
        WHERE id = $11
        RETURNING id, work_order_number, asset_id, status, priority, planned_start_date,
                  planned_end_date, actual_start_date, actual_end_date, assigned_to, notes, created_at, updated_at
        "#,
        work_order_data.work_order_number,
        work_order_data.asset_id,
        work_order_data.status,
        work_order_data.priority,
        work_order_data.planned_start_date,
        work_order_data.planned_end_date,
        work_order_data.actual_start_date,
        work_order_data.actual_end_date,
        work_order_data.assigned_to,
        work_order_data.notes,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(work_order)
}

/// Deletes a work order from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work order ID to delete
///
/// # Returns
/// * `Result<bool>` - True if work order was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_work_order(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM work_orders WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}