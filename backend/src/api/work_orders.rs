use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{WorkOrder, CreateWorkOrder, UpdateWorkOrder};
use sqlx::PgPool;

/// Configures the work order API routes
///
/// # Args
/// * `cfg` - A mutable reference to the ServiceConfig to register routes
///
/// # Returns
/// * `()` - Void return type, modifies cfg in place
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/work-orders", web::get().to(get_work_orders))
        .route("/work-orders", web::post().to(create_work_order))
        .route("/work-orders/{id}", web::get().to(get_work_order_by_id))
        .route("/work-orders/{id}", web::put().to(update_work_order))
        .route("/work-orders/{id}", web::delete().to(delete_work_order));
}

/// Retrieves all work orders from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with list of work orders or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_work_orders(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::work_orders_service::get_all_work_orders(&pool).await {
        Ok(work_orders) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_orders
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work orders: {}", e)
        })))
    }
}

/// Retrieves a work order by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the work order ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with work order data or error
///
/// # Errors
/// * Returns 404 Not Found if work order doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn get_work_order_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::work_orders_service::get_work_order_by_id(&pool, *id).await {
        Ok(Some(work_order)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_order
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Work order not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch work order: {}", e)
        })))
    }
}

/// Creates a new work order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `work_order_data` - JSON payload containing work order creation data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with created work order or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_work_order(
    pool: web::Data<PgPool>,
    work_order_data: web::Json<CreateWorkOrder>
) -> Result<HttpResponse> {
    match crate::services::work_orders_service::create_work_order(&pool, &work_order_data).await {
        Ok(work_order) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": work_order
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create work order: {}", e)
        })))
    }
}

/// Updates an existing work order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the work order ID
/// * `work_order_data` - JSON payload containing work order update data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with updated work order or error
///
/// # Errors
/// * Returns 404 Not Found if work order doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn update_work_order(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    work_order_data: web::Json<UpdateWorkOrder>
) -> Result<HttpResponse> {
    match crate::services::work_orders_service::update_work_order(&pool, *id, &work_order_data).await {
        Ok(Some(work_order)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": work_order
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Work order not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update work order: {}", e)
        })))
    }
}

/// Deletes a work order from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the work order ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if work order doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn delete_work_order(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::work_orders_service::delete_work_order(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "Work order deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Work order not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete work order: {}", e)
        })))
    }
}