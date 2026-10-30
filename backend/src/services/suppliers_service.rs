use crate::models::{Supplier, CreateSupplier, UpdateSupplier};
use sqlx::{PgPool, Row};

/// Retrieves all suppliers from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<Supplier>>` - Vector of all suppliers or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_suppliers(pool: &PgPool) -> Result<Vec<Supplier>, sqlx::Error> {
    let suppliers = sqlx::query_as!(
        Supplier,
        r#"
        SELECT id, name, contact_person, email, phone, address, city, state, zip_code, country, status, created_at, updated_at
        FROM suppliers
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(suppliers)
}

/// Retrieves a supplier by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Supplier ID to retrieve
///
/// # Returns
/// * `Result<Option<Supplier>>` - Supplier if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_supplier_by_id(pool: &PgPool, id: i32) -> Result<Option<Supplier>, sqlx::Error> {
    let supplier = sqlx::query_as!(
        Supplier,
        r#"
        SELECT id, name, contact_person, email, phone, address, city, state, zip_code, country, status, created_at, updated_at
        FROM suppliers
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(supplier)
}

/// Creates a new supplier in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `supplier_data` - Data for creating a new supplier
///
/// # Returns
/// * `Result<Supplier>` - The created supplier or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_supplier(pool: &PgPool, supplier_data: &CreateSupplier) -> Result<Supplier, sqlx::Error> {
    let supplier = sqlx::query_as!(
        Supplier,
        r#"
        INSERT INTO suppliers (name, contact_person, email, phone, address, city, state, zip_code, country, status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING id, name, contact_person, email, phone, address, city, state, zip_code, country, status, created_at, updated_at
        "#,
        supplier_data.name,
        supplier_data.contact_person,
        supplier_data.email,
        supplier_data.phone,
        supplier_data.address,
        supplier_data.city,
        supplier_data.state,
        supplier_data.zip_code,
        supplier_data.country,
        supplier_data.status
    )
    .fetch_one(pool)
    .await?;

    Ok(supplier)
}

/// Updates an existing supplier in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Supplier ID to update
/// * `supplier_data` - Data for updating the supplier
///
/// # Returns
/// * `Result<Option<Supplier>>` - Updated supplier if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_supplier(pool: &PgPool, id: i32, supplier_data: &UpdateSupplier) -> Result<Option<Supplier>, sqlx::Error> {
    let supplier = sqlx::query_as!(
        Supplier,
        r#"
        UPDATE suppliers
        SET name = COALESCE($1, name),
            contact_person = COALESCE($2, contact_person),
            email = COALESCE($3, email),
            phone = COALESCE($4, phone),
            address = COALESCE($5, address),
            city = COALESCE($6, city),
            state = COALESCE($7, state),
            zip_code = COALESCE($8, zip_code),
            country = COALESCE($9, country),
            status = COALESCE($10, status),
            updated_at = NOW()
        WHERE id = $11
        RETURNING id, name, contact_person, email, phone, address, city, state, zip_code, country, status, created_at, updated_at
        "#,
        supplier_data.name,
        supplier_data.contact_person,
        supplier_data.email,
        supplier_data.phone,
        supplier_data.address,
        supplier_data.city,
        supplier_data.state,
        supplier_data.zip_code,
        supplier_data.country,
        supplier_data.status,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(supplier)
}

/// Deletes a supplier from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Supplier ID to delete
///
/// # Returns
/// * `Result<bool>` - True if supplier was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_supplier(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM suppliers WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}