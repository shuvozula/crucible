use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{quality_control_records, Createquality_control_records, Updatequality_control_records};
use sqlx::PgPool;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/quality_control_recordss", web::get().to(get_quality_control_recordss))
        .route("/quality_control_recordss", web::post().to(create_quality_control_records))
        .route("/quality_control_recordss/{id}", web::get().to(get_quality_control_records_by_id))
        .route("/quality_control_recordss/{id}", web::put().to(update_quality_control_records))
        .route("/quality_control_recordss/{id}", web::delete().to(delete_quality_control_records));
}

/// Retrieves all quality control records from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with list of quality_control_recordss or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_quality_control_recordss(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::quality_control_records_service::get_all_quality_control_recordss(&pool).await {
        Ok(quality_control_recordss) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": quality_control_recordss
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch quality_control_recordss: {}", e)
        })))
    }
}

/// Retrieves a quality control record by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Quality control record ID to retrieve
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with quality_control_records or error
///
/// # Errors
/// * Returns 404 Not Found if quality_control_records not found
/// * Returns 500 Internal Server Error if database query fails
async fn get_quality_control_records_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::quality_control_records_service::get_quality_control_records_by_id(&pool, *id).await {
        Ok(Some(quality_control_records)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": quality_control_records
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "quality_control_records not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch quality_control_records: {}", e)
        })))
    }
}

/// Creates a new quality control record in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `quality_control_records_data` - Data for creating a new quality_control_records
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with created quality_control_records or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_quality_control_records(
    pool: web::Data<PgPool>,
    quality_control_records_data: web::Json<Createquality_control_records>
) -> Result<HttpResponse> {
    match crate::services::quality_control_records_service::create_quality_control_records(&pool, &quality_control_records_data).await {
        Ok(quality_control_records) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": quality_control_records
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create quality_control_records: {}", e)
        })))
    }
}

/// Updates an existing quality control record in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Quality control record ID to update
/// * `quality_control_records_data` - Data for updating the quality_control_records
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with updated quality_control_records or error
///
/// # Errors
/// * Returns 404 Not Found if quality_control_records not found
/// * Returns 500 Internal Server Error if database query fails
async fn update_quality_control_records(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    quality_control_records_data: web::Json<Updatequality_control_records>
) -> Result<HttpResponse> {
    match crate::services::quality_control_records_service::update_quality_control_records(&pool, *id, &quality_control_records_data).await {
        Ok(Some(quality_control_records)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": quality_control_records
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "quality_control_records not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update quality_control_records: {}", e)
        })))
    }
}

/// Deletes a quality control record from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Quality control record ID to delete
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if quality_control_records not found
/// * Returns 500 Internal Server Error if database query fails
async fn delete_quality_control_records(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::quality_control_records_service::delete_quality_control_records(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "quality_control_records deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "quality_control_records not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete quality_control_records: {}", e)
        })))
    }
}