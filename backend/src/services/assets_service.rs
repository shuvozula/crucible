use crate::models::{Asset, CreateAsset, UpdateAsset};
use sqlx::{PgPool, Row};

/// Retrieves all assets from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<Vec<Asset>>` - Vector of all assets or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_all_assets(pool: &PgPool) -> Result<Vec<Asset>, sqlx::Error> {
    let assets = sqlx::query_as!(
        Asset,
        r#"
        SELECT id, name, description, serial_number, asset_type, status, location,
               purchase_date, warranty_expiration, created_at, updated_at
        FROM assets
        ORDER BY id
        "#
    )
    .fetch_all(pool)
    .await?;

    Ok(assets)
}

/// Retrieves an asset by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Asset ID to retrieve
///
/// # Returns
/// * `Result<Option<Asset>>` - Asset if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn get_asset_by_id(pool: &PgPool, id: i32) -> Result<Option<Asset>, sqlx::Error> {
    let asset = sqlx::query_as!(
        Asset,
        r#"
        SELECT id, name, description, serial_number, asset_type, status, location,
               purchase_date, warranty_expiration, created_at, updated_at
        FROM assets
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(asset)
}

/// Creates a new asset in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `asset_data` - Data for creating a new asset
///
/// # Returns
/// * `Result<Asset>` - The created asset or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn create_asset(pool: &PgPool, asset_data: &CreateAsset) -> Result<Asset, sqlx::Error> {
    let asset = sqlx::query_as!(
        Asset,
        r#"
        INSERT INTO assets (name, description, serial_number, asset_type, status, location,
                           purchase_date, warranty_expiration)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id, name, description, serial_number, asset_type, status, location,
                  purchase_date, warranty_expiration, created_at, updated_at
        "#,
        asset_data.name,
        asset_data.description,
        asset_data.serial_number,
        asset_data.asset_type,
        asset_data.status,
        asset_data.location,
        asset_data.purchase_date,
        asset_data.warranty_expiration
    )
    .fetch_one(pool)
    .await?;

    Ok(asset)
}

/// Updates an existing asset in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Asset ID to update
/// * `asset_data` - Data for updating the asset
///
/// # Returns
/// * `Result<Option<Asset>>` - Updated asset if found, None if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn update_asset(pool: &PgPool, id: i32, asset_data: &UpdateAsset) -> Result<Option<Asset>, sqlx::Error> {
    let asset = sqlx::query_as!(
        Asset,
        r#"
        UPDATE assets
        SET name = COALESCE($1, name),
            description = COALESCE($2, description),
            serial_number = COALESCE($3, serial_number),
            asset_type = COALESCE($4, asset_type),
            status = COALESCE($5, status),
            location = COALESCE($6, location),
            purchase_date = COALESCE($7, purchase_date),
            warranty_expiration = COALESCE($8, warranty_expiration),
            updated_at = NOW()
        WHERE id = $9
        RETURNING id, name, description, serial_number, asset_type, status, location,
                  purchase_date, warranty_expiration, created_at, updated_at
        "#,
        asset_data.name,
        asset_data.description,
        asset_data.serial_number,
        asset_data.asset_type,
        asset_data.status,
        asset_data.location,
        asset_data.purchase_date,
        asset_data.warranty_expiration,
        id
    )
    .fetch_optional(pool)
    .await?;

    Ok(asset)
}

/// Deletes an asset from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Asset ID to delete
///
/// # Returns
/// * `Result<bool>` - True if asset was deleted, false if not found, or database error
///
/// # Errors
/// * Returns sqlx::Error if database query fails
pub async fn delete_asset(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "DELETE FROM assets WHERE id = $1",
        id
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}
