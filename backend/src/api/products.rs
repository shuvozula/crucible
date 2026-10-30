use actix_web::{web, HttpResponse, Result};
use serde_json::json;
use crate::models::{Product, CreateProduct, UpdateProduct};
use sqlx::PgPool;

/// Configures the product API routes
///
/// # Args
/// * `cfg` - A mutable reference to the ServiceConfig to register routes
///
/// # Returns
/// * `()` - Void return type, modifies cfg in place
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/products", web::get().to(get_products))
        .route("/products", web::post().to(create_product))
        .route("/products/{id}", web::get().to(get_product_by_id))
        .route("/products/{id}", web::put().to(update_product))
        .route("/products/{id}", web::delete().to(delete_product));
}

/// Retrieves all products from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with list of products or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_products(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::products_service::get_all_products(&pool).await {
        Ok(products) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": products
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch products: {}", e)
        })))
    }
}

/// Retrieves a product by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the product ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with product data or error
///
/// # Errors
/// * Returns 404 Not Found if product doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn get_product_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::products_service::get_product_by_id(&pool, *id).await {
        Ok(Some(product)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": product
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Product not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch product: {}", e)
        })))
    }
}

/// Creates a new product in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `product_data` - JSON payload containing product creation data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with created product or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_product(
    pool: web::Data<PgPool>,
    product_data: web::Json<CreateProduct>
) -> Result<HttpResponse> {
    match crate::services::products_service::create_product(&pool, &product_data).await {
        Ok(product) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": product
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create product: {}", e)
        })))
    }
}

/// Updates an existing product in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the product ID
/// * `product_data` - JSON payload containing product update data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with updated product or error
///
/// # Errors
/// * Returns 404 Not Found if product doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn update_product(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    product_data: web::Json<UpdateProduct>
) -> Result<HttpResponse> {
    match crate::services::products_service::update_product(&pool, *id, &product_data).await {
        Ok(Some(product)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": product
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Product not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update product: {}", e)
        })))
    }
}

/// Deletes a product from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the product ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if product doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn delete_product(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::products_service::delete_product(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "Product deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Product not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete product: {}", e)
        })))
    }
}