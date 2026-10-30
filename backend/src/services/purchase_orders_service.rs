use crate::models::{PurchaseOrder, CreatePurchaseOrder, UpdatePurchaseOrder};
use sqlx::{PgPool, Row};

/// Retrieves all purchase orders from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<PurchaseOrder>>` - Vector of all purchase orders or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_purchase_orders(pool: &PgPool) -> Result<Vec<PurchaseOrder>, sqlx::Error> {
    let purchase_orders = sqlx::query_as!(
        PurchaseOrder,
        r#"
        SELECT id, po_number, supplier_id, status, order_date, delivery_date, total_amount, notes, created_at, updated_at
        FROM purchase_orders
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(purchase_orders)
}

/// Retrieves a purchase order by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Purchase order ID to retrieve
///
/// # Returns
/// * `Result<Option<PurchaseOrder>>` - Purchase order if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_purchase_order_by_id(pool: &PgPool, id: i32) -> Result<Option<PurchaseOrder>, sqlx::Error> {
    let purchase_order = sqlx::query_as!(
        PurchaseOrder,
        r#"
        SELECT id, po_number, supplier_id, status, order_date, delivery_date, total_amount, notes, created_at, updated_at
        FROM purchase_orders
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(purchase_order)
}

/// Creates a new purchase order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `purchase_order_data` - Data for creating a new purchase order
///
/// # Returns
/// * `Result<PurchaseOrder>` - The created purchase order or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_purchase_order(pool: &PgPool, purchase_order_data: &CreatePurchaseOrder) -> Result<PurchaseOrder, sqlx::Error> {
    let purchase_order = sqlx::query_as!(
        PurchaseOrder,
        r#"
        INSERT INTO purchase_orders (po_number, supplier_id, status, order_date, delivery_date, total_amount, notes)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, po_number, supplier_id, status, order_date, delivery_date, total_amount, notes, created_at, updated_at
        "#,
        purchase_order_data.po_number,
        purchase_order_data.supplier_id,
        purchase_order_data.status,
        purchase_order_data.order_date,
        purchase_order_data.delivery_date,
        purchase_order_data.total_amount,
        purchase_order_data.notes
    )
    .fetch_one(pool)
    .await?;

    Ok(purchase_order)
}

/// Updates an existing purchase order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Purchase order ID to update
/// * `purchase_order_data` - Data for updating the purchase order
///
/// # Returns
/// * `Result<Option<PurchaseOrder>>` - Updated purchase order if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_purchase_order(pool: &PgPool, id: i32, purchase_order_data: &UpdatePurchaseOrder) -> Result<Option<PurchaseOrder>, sqlx::Error> {
    let purchase_order = sqlx::query_as!(
        PurchaseOrder,
        r#"
        UPDATE purchase_orders
        SET po_number = COALESCE($1, po_number),
            supplier_id = COALESCE($2, supplier_id),
            status = COALESCE($3, status),
            order_date = COALESCE($4, order_date),
            delivery_date = COALESCE($5, delivery_date),
            total_amount = COALESCE($6, total_amount),
            notes = COALESCE($7, notes),
            updated_at = NOW()
        WHERE id = $8
        RETURNING id, po_number, supplier_id, status, order_date, delivery_date, total_amount, notes, created_at, updated_at
        "#,
        purchase_order_data.po_number,
        purchase_order_data.supplier_id,
        purchase_order_data.status,
        purchase_order_data.order_date,
        purchase_order_data.delivery_date,
        purchase_order_data.total_amount,
        purchase_order_data.notes,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(purchase_order)
}

/// Deletes a purchase order from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Purchase order ID to delete
///
/// # Returns
/// * `Result<bool>` - True if purchase order was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_purchase_order(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM purchase_orders WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}