use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{Asset, CreateAsset, UpdateAsset};
use sqlx::PgPool;

/// Configures the asset API routes
///
/// # Args
/// * `cfg` - A mutable reference to the ServiceConfig to register routes
///
/// # Returns
/// * `()` - Void return type, modifies cfg in place
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/assets", web::get().to(get_assets))
        .route("/assets", web::post().to(create_asset))
        .route("/assets/{id}", web::get().to(get_asset_by_id))
        .route("/assets/{id}", web::put().to(update_asset))
        .route("/assets/{id}", web::delete().to(delete_asset));
}

/// Retrieves all assets from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with list of assets or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_assets(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::assets_service::get_all_assets(&pool).await {
        Ok(assets) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": assets
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch assets: {}", e)
        })))
    }
}

/// Retrieves an asset by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the asset ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with asset data or error
///
/// # Errors
/// * Returns 404 Not Found if asset doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn get_asset_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::assets_service::get_asset_by_id(&pool, *id).await {
        Ok(Some(asset)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": asset
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Asset not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch asset: {}", e)
        })))
    }
}

/// Creates a new asset in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `asset_data` - JSON payload containing asset creation data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with created asset or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_asset(
    pool: web::Data<PgPool>,
    asset_data: web::Json<CreateAsset>
) -> Result<HttpResponse> {
    match crate::services::assets_service::create_asset(&pool, &asset_data).await {
        Ok(asset) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": asset
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create asset: {}", e)
        })))
    }
}

/// Updates an existing asset in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the asset ID
/// * `asset_data` - JSON payload containing asset update data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with updated asset or error
///
/// # Errors
/// * Returns 404 Not Found if asset doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn update_asset(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    asset_data: web::Json<UpdateAsset>
) -> Result<HttpResponse> {
    match crate::services::assets_service::update_asset(&pool, *id, &asset_data).await {
        Ok(Some(asset)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": asset
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Asset not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update asset: {}", e)
        })))
    }
}

/// Deletes an asset from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the asset ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if asset doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn delete_asset(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::assets_service::delete_asset(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "Asset deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Asset not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete asset: {}", e)
        })))
    }
}