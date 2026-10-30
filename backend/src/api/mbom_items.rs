use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{mbom_items, Creatembom_items, Updatembom_items};
use sqlx::PgPool;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/mbom_itemss", web::get().to(get_mbom_itemss))
        .route("/mbom_itemss", web::post().to(create_mbom_items))
        .route("/mbom_itemss/{id}", web::get().to(get_mbom_items_by_id))
        .route("/mbom_itemss/{id}", web::put().to(update_mbom_items))
        .route("/mbom_itemss/{id}", web::delete().to(delete_mbom_items));
}

/// Retrieves all MBOM items from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with list of mbom_itemss or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_mbom_itemss(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::mbom_items_service::get_all_mbom_itemss(&pool).await {
        Ok(mbom_itemss) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": mbom_itemss
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch mbom_itemss: {}", e)
        })))
    }
}

/// Retrieves an MBOM item by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - MBOM item ID to retrieve
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with mbom_items or error
///
/// # Errors
/// * Returns 404 Not Found if mbom_items not found
/// * Returns 500 Internal Server Error if database query fails
async fn get_mbom_items_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::mbom_items_service::get_mbom_items_by_id(&pool, *id).await {
        Ok(Some(mbom_items)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": mbom_items
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "mbom_items not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch mbom_items: {}", e)
        })))
    }
}

/// Creates a new MBOM item in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `mbom_items_data` - Data for creating a new mbom_items
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with created mbom_items or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_mbom_items(
    pool: web::Data<PgPool>,
    mbom_items_data: web::Json<Creatembom_items>
) -> Result<HttpResponse> {
    match crate::services::mbom_items_service::create_mbom_items(&pool, &mbom_items_data).await {
        Ok(mbom_items) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": mbom_items
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create mbom_items: {}", e)
        })))
    }
}

/// Updates an existing MBOM item in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - MBOM item ID to update
/// * `mbom_items_data` - Data for updating the mbom_items
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with updated mbom_items or error
///
/// # Errors
/// * Returns 404 Not Found if mbom_items not found
/// * Returns 500 Internal Server Error if database query fails
async fn update_mbom_items(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    mbom_items_data: web::Json<Updatembom_items>
) -> Result<HttpResponse> {
    match crate::services::mbom_items_service::update_mbom_items(&pool, *id, &mbom_items_data).await {
        Ok(Some(mbom_items)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": mbom_items
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "mbom_items not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update mbom_items: {}", e)
        })))
    }
}

/// Deletes an MBOM item from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - MBOM item ID to delete
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if mbom_items not found
/// * Returns 500 Internal Server Error if database query fails
async fn delete_mbom_items(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::mbom_items_service::delete_mbom_items(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "mbom_items deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "mbom_items not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete mbom_items: {}", e)
        })))
    }
}