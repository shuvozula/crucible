use crate::models::{Product, CreateProduct, UpdateProduct};
use sqlx::{PgPool, Row};

/// Retrieves all products from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<Product>>` - Vector of all products or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_products(pool: &PgPool) -> Result<Vec<Product>, sqlx::Error> {
    let products = sqlx::query_as!(
        Product,
        r#"
        SELECT id, name, description, product_code, category, status, created_by, modified_by, created_at, updated_at
        FROM products
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(products)
}

/// Retrieves a product by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Product ID to retrieve
///
/// # Returns
/// * `Result<Option<Product>>` - Product if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_product_by_id(pool: &PgPool, id: i32) -> Result<Option<Product>, sqlx::Error> {
    let product = sqlx::query_as!(
        Product,
        r#"
        SELECT id, name, description, product_code, category, status, created_by, modified_by, created_at, updated_at
        FROM products
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(product)
}

/// Creates a new product in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `product_data` - Data for creating a new product
///
/// # Returns
/// * `Result<Product>` - The created product or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_product(pool: &PgPool, product_data: &CreateProduct) -> Result<Product, sqlx::Error> {
    let product = sqlx::query_as!(
        Product,
        r#"
        INSERT INTO products (name, description, product_code, category, status, created_by, modified_by)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, name, description, product_code, category, status, created_by, modified_by, created_at, updated_at
        "#,
        product_data.name,
        product_data.description,
        product_data.product_code,
        product_data.category,
        product_data.status,
        product_data.created_by,
        product_data.modified_by
    )
    .fetch_one(pool)
    .await?;

    Ok(product)
}

/// Updates an existing product in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Product ID to update
/// * `product_data` - Data for updating the product
///
/// # Returns
/// * `Result<Option<Product>>` - Updated product if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_product(pool: &PgPool, id: i32, product_data: &UpdateProduct) -> Result<Option<Product>, sqlx::Error> {
    let product = sqlx::query_as!(
        Product,
        r#"
        UPDATE products
        SET name = COALESCE($1, name),
            description = COALESCE($2, description),
            product_code = COALESCE($3, product_code),
            category = COALESCE($4, category),
            status = COALESCE($5, status),
            created_by = COALESCE($6, created_by),
            modified_by = COALESCE($7, modified_by),
            updated_at = NOW()
        WHERE id = $8
        RETURNING id, name, description, product_code, category, status, created_by, modified_by, created_at, updated_at
        "#,
        product_data.name,
        product_data.description,
        product_data.product_code,
        product_data.category,
        product_data.status,
        product_data.created_by,
        product_data.modified_by,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(product)
}

/// Deletes a product from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Product ID to delete
///
/// # Returns
/// * `Result<bool>` - True if product was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_product(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM products WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}