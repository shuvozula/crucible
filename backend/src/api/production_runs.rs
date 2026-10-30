use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{production_runs, Createproduction_runs, Updateproduction_runs};
use sqlx::PgPool;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/production_runss", web::get().to(get_production_runss))
        .route("/production_runss", web::post().to(create_production_runs))
        .route("/production_runss/{id}", web::get().to(get_production_runs_by_id))
        .route("/production_runss/{id}", web::put().to(update_production_runs))
        .route("/production_runss/{id}", web::delete().to(delete_production_runs));
}

/// Retrieves all production runs from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with list of production_runss or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_production_runss(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::production_runs_service::get_all_production_runss(&pool).await {
        Ok(production_runss) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": production_runss
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch production_runss: {}", e)
        })))
    }
}

/// Retrieves a production run by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Production run ID to retrieve
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with production_runs or error
///
/// # Errors
/// * Returns 404 Not Found if production_runs not found
/// * Returns 500 Internal Server Error if database query fails
async fn get_production_runs_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::production_runs_service::get_production_runs_by_id(&pool, *id).await {
        Ok(Some(production_runs)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": production_runs
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "production_runs not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch production_runs: {}", e)
        })))
    }
}

/// Creates a new production run in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `production_runs_data` - Data for creating a new production_runs
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with created production_runs or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_production_runs(
    pool: web::Data<PgPool>,
    production_runs_data: web::Json<Createproduction_runs>
) -> Result<HttpResponse> {
    match crate::services::production_runs_service::create_production_runs(&pool, &production_runs_data).await {
        Ok(production_runs) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": production_runs
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create production_runs: {}", e)
        })))
    }
}

/// Updates an existing production run in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Production run ID to update
/// * `production_runs_data` - Data for updating the production_runs
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with updated production_runs or error
///
/// # Errors
/// * Returns 404 Not Found if production_runs not found
/// * Returns 500 Internal Server Error if database query fails
async fn update_production_runs(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    production_runs_data: web::Json<Updateproduction_runs>
) -> Result<HttpResponse> {
    match crate::services::production_runs_service::update_production_runs(&pool, *id, &production_runs_data).await {
        Ok(Some(production_runs)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": production_runs
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "production_runs not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update production_runs: {}", e)
        })))
    }
}

/// Deletes a production run from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Production run ID to delete
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if production_runs not found
/// * Returns 500 Internal Server Error if database query fails
async fn delete_production_runs(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::production_runs_service::delete_production_runs(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "production_runs deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "production_runs not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete production_runs: {}", e)
        })))
    }
}