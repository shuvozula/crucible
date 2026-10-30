use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{purchase_order_items, Createpurchase_order_items, Updatepurchase_order_items};
use sqlx::PgPool;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/purchase_order_itemss", web::get().to(get_purchase_order_itemss))
        .route("/purchase_order_itemss", web::post().to(create_purchase_order_items))
        .route("/purchase_order_itemss/{id}", web::get().to(get_purchase_order_items_by_id))
        .route("/purchase_order_itemss/{id}", web::put().to(update_purchase_order_items))
        .route("/purchase_order_itemss/{id}", web::delete().to(delete_purchase_order_items));
}

/// Retrieves all purchase order items from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with list of purchase_order_itemss or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_purchase_order_itemss(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::purchase_order_items_service::get_all_purchase_order_itemss(&pool).await {
        Ok(purchase_order_itemss) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": purchase_order_itemss
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch purchase_order_itemss: {}", e)
        })))
    }
}

/// Retrieves a purchase order item by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Purchase order item ID to retrieve
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with purchase_order_items or error
///
/// # Errors
/// * Returns 404 Not Found if purchase_order_items not found
/// * Returns 500 Internal Server Error if database query fails
async fn get_purchase_order_items_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::purchase_order_items_service::get_purchase_order_items_by_id(&pool, *id).await {
        Ok(Some(purchase_order_items)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": purchase_order_items
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "purchase_order_items not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch purchase_order_items: {}", e)
        })))
    }
}

/// Creates a new purchase order item in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `purchase_order_items_data` - Data for creating a new purchase_order_items
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with created purchase_order_items or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_purchase_order_items(
    pool: web::Data<PgPool>,
    purchase_order_items_data: web::Json<Createpurchase_order_items>
) -> Result<HttpResponse> {
    match crate::services::purchase_order_items_service::create_purchase_order_items(&pool, &purchase_order_items_data).await {
        Ok(purchase_order_items) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": purchase_order_items
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create purchase_order_items: {}", e)
        })))
    }
}

/// Updates an existing purchase order item in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Purchase order item ID to update
/// * `purchase_order_items_data` - Data for updating the purchase_order_items
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with updated purchase_order_items or error
///
/// # Errors
/// * Returns 404 Not Found if purchase_order_items not found
/// * Returns 500 Internal Server Error if database query fails
async fn update_purchase_order_items(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    purchase_order_items_data: web::Json<Updatepurchase_order_items>
) -> Result<HttpResponse> {
    match crate::services::purchase_order_items_service::update_purchase_order_items(&pool, *id, &purchase_order_items_data).await {
        Ok(Some(purchase_order_items)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": purchase_order_items
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "purchase_order_items not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update purchase_order_items: {}", e)
        })))
    }
}

/// Deletes a purchase order item from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Purchase order item ID to delete
///
/// # Returns
/// * `Result<HttpResponse>` - JSON response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if purchase_order_items not found
/// * Returns 500 Internal Server Error if database query fails
async fn delete_purchase_order_items(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::purchase_order_items_service::delete_purchase_order_items(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "purchase_order_items deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "purchase_order_items not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete purchase_order_items: {}", e)
        })))
    }
}