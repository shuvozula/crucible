use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{work_instructions, Creatework_instructions, Updatework_instructions};
use sqlx::PgPool;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/work_instructionss", web::get().to(get_work_instructionss))
        .route("/work_instructionss", web::post().to(create_work_instructions))
        .route("/work_instructionss/{id}", web::get().to(get_work_instructions_by_id))
        .route("/work_instructionss/{id}", web::put().to(update_work_instructions))
        .route("/work_instructionss/{id}", web::delete().to(delete_work_instructions));
}

/// Retrieves all work instructions from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with list of work_instructionss or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_work_instructionss(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::work_instructions_service::get_all_work_instructionss(&pool).await {
        Ok(work_instructionss) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_instructionss
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work_instructionss: {}", e)
        })))
    }
}

/// Retrieves a work instruction by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work instruction ID to retrieve
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with work_instructions or error
///
/// # Errors
/// * Returns 404 Not Found if work_instructions not found
/// * Returns 500 Internal Server Error if database query fails
async fn get_work_instructions_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::work_instructions_service::get_work_instructions_by_id(&pool, *id).await {
        Ok(Some(work_instructions)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_instructions
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "work_instructions not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work_instructions: {}", e)
        })))
    }
}

/// Creates a new work instruction in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `work_instructions_data` - Data for creating a new work_instructions
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with created work_instructions or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_work_instructions(
    pool: web::Data<PgPool>,
    work_instructions_data: web::Json<Creatework_instructions>
) -> Result<HttpResponse> {
    match crate::services::work_instructions_service::create_work_instructions(&pool, &work_instructions_data).await {
        Ok(work_instructions) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": work_instructions
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create work_instructions: {}", e)
        })))
    }
}

/// Updates an existing work instruction in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work instruction ID to update
/// * `work_instructions_data` - Data for updating the work_instructions
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with updated work_instructions or error
///
/// # Errors
/// * Returns 404 Not Found if work_instructions not found
/// * Returns 500 Internal Server Error if database query fails
async fn update_work_instructions(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    work_instructions_data: web::Json<Updatework_instructions>
) -> Result<HttpResponse> {
    match crate::services::work_instructions_service::update_work_instructions(&pool, *id, &work_instructions_data).await {
        Ok(Some(work_instructions)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_instructions
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "work_instructions not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update work_instructions: {}", e)
        })))
    }
}

/// Deletes a work instruction from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Work instruction ID to delete
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if work_instructions not found
/// * Returns 500 Internal Server Error if database query fails
async fn delete_work_instructions(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::work_instructions_service::delete_work_instructions(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "work_instructions deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "work_instructions not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete work_instructions: {}", e)
        })))
    }
}