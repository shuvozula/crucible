use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{ManufacturingOrder, CreateManufacturingOrder, UpdateManufacturingOrder};
use sqlx::PgPool;

/// Configures the manufacturing order API routes
///
/// # Args
/// * `cfg` - A mutable reference to the ServiceConfig to register routes
///
/// # Returns
/// * `()` - Void return type, modifies cfg in place
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/manufacturing-orders", web::get().to(get_manufacturing_orders))
        .route("/manufacturing-orders", web::post().to(create_manufacturing_order))
        .route("/manufacturing-orders/{id}", web::get().to(get_manufacturing_order_by_id))
        .route("/manufacturing-orders/{id}", web::put().to(update_manufacturing_order))
        .route("/manufacturing-orders/{id}", web::delete().to(delete_manufacturing_order));
}

/// Retrieves all manufacturing orders from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with list of manufacturing orders or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_manufacturing_orders(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::manufacturing_orders_service::get_all_manufacturing_orders(&pool).await {
        Ok(manufacturing_orders) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": manufacturing_orders
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch manufacturing orders: {}", e)
        })))
    }
}

/// Retrieves a manufacturing order by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the manufacturing order ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with manufacturing order data or error
///
/// # Errors
/// * Returns 404 Not Found if manufacturing order doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn get_manufacturing_order_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::manufacturing_orders_service::get_manufacturing_order_by_id(&pool, *id).await {
        Ok(Some(manufacturing_order)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": manufacturing_order
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Manufacturing order not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch manufacturing order: {}", e)
        })))
    }
}

/// Creates a new manufacturing order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `manufacturing_order_data` - JSON payload containing manufacturing order creation data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with created manufacturing order or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_manufacturing_order(
    pool: web::Data<PgPool>,
    manufacturing_order_data: web::Json<CreateManufacturingOrder>
) -> Result<HttpResponse> {
    match crate::services::manufacturing_orders_service::create_manufacturing_order(&pool, &manufacturing_order_data).await {
        Ok(manufacturing_order) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": manufacturing_order
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create manufacturing order: {}", e)
        })))
    }
}

/// Updates an existing manufacturing order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the manufacturing order ID
/// * `manufacturing_order_data` - JSON payload containing manufacturing order update data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with updated manufacturing order or error
///
/// # Errors
/// * Returns 404 Not Found if manufacturing order doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn update_manufacturing_order(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    manufacturing_order_data: web::Json<UpdateManufacturingOrder>
) -> Result<HttpResponse> {
    match crate::services::manufacturing_orders_service::update_manufacturing_order(&pool, *id, &manufacturing_order_data).await {
        Ok(Some(manufacturing_order)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": manufacturing_order
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Manufacturing order not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update manufacturing order: {}", e)
        })))
    }
}

/// Deletes a manufacturing order from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the manufacturing order ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if manufacturing order doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn delete_manufacturing_order(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::manufacturing_orders_service::delete_manufacturing_order(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "Manufacturing order deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Manufacturing order not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete manufacturing order: {}", e)
        })))
    }
}