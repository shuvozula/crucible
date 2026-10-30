use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{MBOM, CreateMBOM, UpdateMBOM};
use sqlx::PgPool;

/// Configures the MBOM API routes
///
/// # Args
/// * `cfg` - A mutable reference to the ServiceConfig to register routes
///
/// # Returns
/// * `()` - Void return type, modifies cfg in place
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/mboms", web::get().to(get_mboms))
        .route("/mboms", web::post().to(create_mbom))
        .route("/mboms/{id}", web::get().to(get_mbom_by_id))
        .route("/mboms/{id}", web::put().to(update_mbom))
        .route("/mboms/{id}", web::delete().to(delete_mbom));
}

/// Retrieves all MBOMs from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with list of MBOMs or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_mboms(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::mboms_service::get_all_mboms(&pool).await {
        Ok(mboms) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": mboms
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch MBOMs: {}", e)
        })))
    }
}

/// Retrieves an MBOM by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the MBOM ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with MBOM data or error
///
/// # Errors
/// * Returns 404 Not Found if MBOM doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn get_mbom_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::mboms_service::get_mbom_by_id(&pool, *id).await {
        Ok(Some(mbom)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": mbom
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "MBOM not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch MBOM: {}", e)
        })))
    }
}

/// Creates a new MBOM in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `mbom_data` - JSON payload containing MBOM creation data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with created MBOM or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_mbom(
    pool: web::Data<PgPool>,
    mbom_data: web::Json<CreateMBOM>
) -> Result<HttpResponse> {
    match crate::services::mboms_service::create_mbom(&pool, &mbom_data).await {
        Ok(mbom) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": mbom
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create MBOM: {}", e)
        })))
    }
}

/// Updates an existing MBOM in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the MBOM ID
/// * `mbom_data` - JSON payload containing MBOM update data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with updated MBOM or error
///
/// # Errors
/// * Returns 404 Not Found if MBOM doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn update_mbom(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    mbom_data: web::Json<UpdateMBOM>
) -> Result<HttpResponse> {
    match crate::services::mboms_service::update_mbom(&pool, *id, &mbom_data).await {
        Ok(Some(mbom)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": mbom
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "MBOM not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update MBOM: {}", e)
        })))
    }
}

/// Deletes an MBOM from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the MBOM ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if MBOM doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn delete_mbom(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::mboms_service::delete_mbom(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "MBOM deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "MBOM not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete MBOM: {}", e)
        })))
    }
}