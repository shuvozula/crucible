use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{work_instruction_steps, Creatework_instruction_steps, Updatework_instruction_steps};
use sqlx::PgPool;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/work_instruction_stepss", web::get().to(get_work_instruction_stepss))
        .route("/work_instruction_stepss", web::post().to(create_work_instruction_steps))
        .route("/work_instruction_stepss/{id}", web::get().to(get_work_instruction_steps_by_id))
        .route("/work_instruction_stepss/{id}", web::put().to(update_work_instruction_steps))
        .route("/work_instruction_stepss/{id}", web::delete().to(delete_work_instruction_steps));
}

/// Retrieves all work instruction steps from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with list of work_instruction_stepss or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_work_instruction_stepss(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::work_instruction_steps_service::get_all_work_instruction_stepss(&pool).await {
        Ok(work_instruction_stepss) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_instruction_stepss
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work_instruction_stepss: {}", e)
        })))
    }
}

/// Retrieves a work instruction step by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work instruction step ID to retrieve
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with work_instruction_steps or error
///
/// # Errors
/// * Returns 404 Not Found if work_instruction_steps not found
/// * Returns 500 Internal Server Error if database query fails
async fn get_work_instruction_steps_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::work_instruction_steps_service::get_work_instruction_steps_by_id(&pool, *id).await {
        Ok(Some(work_instruction_steps)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_instruction_steps
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "work_instruction_steps not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work_instruction_steps: {}", e)
        })))
    }
}

/// Creates a new work instruction step in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `work_instruction_steps_data` - Data for creating a new work_instruction_steps
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with created work_instruction_steps or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_work_instruction_steps(
    pool: web::Data<PgPool>,
    work_instruction_steps_data: web::Json<Creatework_instruction_steps>
) -> Result<HttpResponse> {
    match crate::services::work_instruction_steps_service::create_work_instruction_steps(&pool, &work_instruction_steps_data).await {
        Ok(work_instruction_steps) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": work_instruction_steps
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create work_instruction_steps: {}", e)
        })))
    }
}

/// Updates an existing work instruction step in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work instruction step ID to update
/// * `work_instruction_steps_data` - Data for updating the work_instruction_steps
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with updated work_instruction_steps or error
///
/// # Errors
/// * Returns 404 Not Found if work_instruction_steps not found
/// * Returns 500 Internal Server Error if database query fails
async fn update_work_instruction_steps(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    work_instruction_steps_data: web::Json<Updatework_instruction_steps>
) -> Result<HttpResponse> {
    match crate::services::work_instruction_steps_service::update_work_instruction_steps(&pool, *id, &work_instruction_steps_data).await {
        Ok(Some(work_instruction_steps)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_instruction_steps
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "work_instruction_steps not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update work_instruction_steps: {}", e)
        })))
    }
}

/// Deletes a work instruction step from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work instruction step ID to delete
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if work_instruction_steps not found
/// * Returns 500 Internal Server Error if database query fails
async fn delete_work_instruction_steps(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::work_instruction_steps_service::delete_work_instruction_steps(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "work_instruction_steps deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "work_instruction_steps not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete work_instruction_steps: {}", e)
        })))
    }
}