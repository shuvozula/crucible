use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{WorkCenter, CreateWorkCenter, UpdateWorkCenter};
use sqlx::PgPool;

/// Configures the work center API routes
///
/// # Args
/// * `cfg` - A mutable reference to the ServiceConfig to register routes
///
/// # Returns
/// * `()` - Void return type, modifies cfg in place
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/work-centers", web::get().to(get_work_centers))
        .route("/work-centers", web::post().to(create_work_center))
        .route("/work-centers/{id}", web::get().to(get_work_center_by_id))
        .route("/work-centers/{id}", web::put().to(update_work_center))
        .route("/work-centers/{id}", web::delete().to(delete_work_center));
}

/// Retrieves all work centers from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with list of work centers or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_work_centers(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::work_centers_service::get_all_work_centers(&pool).await {
        Ok(work_centers) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_centers
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work centers: {}", e)
        })))
    }
}

/// Retrieves a work center by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the work center ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with work center data or error
///
/// # Errors
/// * Returns 404 Not Found if work center doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn get_work_center_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::work_centers_service::get_work_center_by_id(&pool, *id).await {
        Ok(Some(work_center)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_center
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Work center not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work center: {}", e)
        })))
    }
}

/// Creates a new work center in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `work_center_data` - JSON payload containing work center creation data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with created work center or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_work_center(
    pool: web::Data<PgPool>,
    work_center_data: web::Json<CreateWorkCenter>
) -> Result<HttpResponse> {
    match crate::services::work_centers_service::create_work_center(&pool, &work_center_data).await {
        Ok(work_center) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": work_center
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create work center: {}", e)
        })))
    }
}

/// Updates an existing work center in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the work center ID
/// * `work_center_data` - JSON payload containing work center update data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with updated work center or error
///
/// # Errors
/// * Returns 404 Not Found if work center doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn update_work_center(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    work_center_data: web::Json<UpdateWorkCenter>
) -> Result<HttpResponse> {
    match crate::services::work_centers_service::update_work_center(&pool, *id, &work_center_data).await {
        Ok(Some(work_center)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_center
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Work center not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update work center: {}", e)
        })))
    }
}

/// Deletes a work center from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the work center ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if work center doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn delete_work_center(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::work_centers_service::delete_work_center(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "Work center deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Work center not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete work center: {}", e)
        })))
    }
}