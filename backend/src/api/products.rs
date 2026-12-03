use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use sea_orm::{ActiveValue, DatabaseConnection};
use serde_json::json;
use std::str::FromStr;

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
    body: web::Json<serde_json::Value>
) -> Result<HttpResponse> {
    use crate::models::products::{ActiveModel, ProductStatus};
    let data = body.into_inner();
    let now = Utc::now().naive_utc();

    let name: ActiveValue<String> = data.get("name").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let product_code: ActiveValue<String> = data.get("product_code").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let category: ActiveValue<Option<String>> = data.get("category").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<ProductStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| ProductStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);
    let created_by: ActiveValue<Option<i32>> = data.get("created_by").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let modified_by: ActiveValue<Option<i32>> = data.get("modified_by").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        name,
        description,
        product_code,
        category,
        status,
        created_by,
        modified_by,
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::products_service::create_product(&pool, &active_model).await {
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
    body: web::Json<serde_json::Value>
) -> Result<HttpResponse> {
    use crate::models::products::{ActiveModel, ProductStatus};
    let data = body.into_inner();
    let now = Utc::now().naive_utc();

    let name: ActiveValue<String> = data.get("name").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let product_code: ActiveValue<String> = data.get("product_code").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let category: ActiveValue<Option<String>> = data.get("category").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<ProductStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| ProductStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);
    let created_by: ActiveValue<Option<i32>> = data.get("created_by").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let modified_by: ActiveValue<Option<i32>> = data.get("modified_by").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        name,
        description,
        product_code,
        category,
        status,
        created_by,
        modified_by,
        created_at: ActiveValue::NotSet,
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::products_service::update_product(&pool, *id, &active_model).await {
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
