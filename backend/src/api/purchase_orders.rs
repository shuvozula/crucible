use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{PurchaseOrder, CreatePurchaseOrder, UpdatePurchaseOrder};
use sqlx::PgPool;

/// Configures the purchase order API routes
///
/// # Args
/// * `cfg` - A mutable reference to the ServiceConfig to register routes
///
/// # Returns
/// * `()` - Void return type, modifies cfg in place
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/purchase-orders", web::get().to(get_purchase_orders))
        .route("/purchase-orders", web::post().to(create_purchase_order))
        .route("/purchase-orders/{id}", web::get().to(get_purchase_order_by_id))
        .route("/purchase-orders/{id}", web::put().to(update_purchase_order))
        .route("/purchase-orders/{id}", web::delete().to(delete_purchase_order));
}

/// Retrieves all purchase orders from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with list of purchase orders or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_purchase_orders(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::purchase_orders_service::get_all_purchase_orders(&pool).await {
        Ok(purchase_orders) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": purchase_orders
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch purchase orders: {}", e)
        })))
    }
}

/// Retrieves a purchase order by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the purchase order ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with purchase order data or error
///
/// # Errors
/// * Returns 404 Not Found if purchase order doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn get_purchase_order_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::purchase_orders_service::get_purchase_order_by_id(&pool, *id).await {
        Ok(Some(purchase_order)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": purchase_order
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Purchase order not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch purchase order: {}", e)
        })))
    }
}

/// Creates a new purchase order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `purchase_order_data` - JSON payload containing purchase order creation data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with created purchase order or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_purchase_order(
    pool: web::Data<PgPool>,
    purchase_order_data: web::Json<CreatePurchaseOrder>
) -> Result<HttpResponse> {
    match crate::services::purchase_orders_service::create_purchase_order(&pool, &purchase_order_data).await {
        Ok(purchase_order) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": purchase_order
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create purchase order: {}", e)
        })))
    }
}

/// Updates an existing purchase order in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the purchase order ID
/// * `purchase_order_data` - JSON payload containing purchase order update data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with updated purchase order or error
///
/// # Errors
/// * Returns 404 Not Found if purchase order doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn update_purchase_order(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    purchase_order_data: web::Json<UpdatePurchaseOrder>
) -> Result<HttpResponse> {
    match crate::services::purchase_orders_service::update_purchase_order(&pool, *id, &purchase_order_data).await {
        Ok(Some(purchase_order)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": purchase_order
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Purchase order not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update purchase order: {}", e)
        })))
    }
}

/// Deletes a purchase order from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the purchase order ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if purchase order doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn delete_purchase_order(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::purchase_orders_service::delete_purchase_order(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "Purchase order deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Purchase order not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete purchase order: {}", e)
        })))
    }
}