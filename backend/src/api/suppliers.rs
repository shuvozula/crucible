use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use sea_orm::{ActiveValue, DatabaseConnection};
use serde_json::json;
use std::str::FromStr;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/suppliers", web::get().to(get_suppliers))
        .route("/suppliers", web::post().to(create_supplier))
        .route("/suppliers/{id}", web::get().to(get_supplier_by_id))
        .route("/suppliers/{id}", web::put().to(update_supplier))
        .route("/suppliers/{id}", web::delete().to(delete_supplier));
}

/// Retrieves all suppliers from the database
///
/// # Args
/// * `pool` - Database connection pool
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with list of suppliers or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn get_suppliers(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match crate::services::suppliers_service::get_all_suppliers(&pool).await {
        Ok(suppliers) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": suppliers
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch suppliers: {}", e)
        })))
    }
}

/// Retrieves a supplier by ID from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the supplier ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with supplier data or error
///
/// # Errors
/// * Returns 404 Not Found if supplier doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn get_supplier_by_id(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::suppliers_service::get_supplier_by_id(&pool, *id).await {
        Ok(Some(supplier)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": supplier
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Supplier not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to fetch supplier: {}", e)
        })))
    }
}

/// Creates a new supplier in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `supplier_data` - JSON payload containing supplier creation data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with created supplier or error
///
/// # Errors
/// * Returns 500 Internal Server Error if database query fails
async fn create_supplier(
    pool: web::Data<PgPool>,
    body: web::Json<serde_json::Value>
) -> Result<HttpResponse> {
    use crate::models::suppliers::{ActiveModel, SupplierStatus};
    let data = body.into_inner();
    let now = Utc::now().naive_utc();

    let name: ActiveValue<String> = data.get("name").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let contact_person: ActiveValue<Option<String>> = data.get("contact_person").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let email: ActiveValue<Option<String>> = data.get("email").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let phone: ActiveValue<Option<String>> = data.get("phone").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let address: ActiveValue<Option<String>> = data.get("address").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let city: ActiveValue<Option<String>> = data.get("city").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let state: ActiveValue<Option<String>> = data.get("state").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let zip_code: ActiveValue<Option<String>> = data.get("zip_code").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let country: ActiveValue<Option<String>> = data.get("country").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<SupplierStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| SupplierStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        name,
        contact_person,
        email,
        phone,
        address,
        city,
        state,
        zip_code,
        country,
        status,
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::suppliers_service::create_supplier(&pool, &active_model).await {
        Ok(supplier) => Ok(HttpResponse::Created().json(json!({
            "status": "success",
            "data": supplier
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to create supplier: {}", e)
        })))
    }
}

/// Updates an existing supplier in the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the supplier ID
/// * `supplier_data` - JSON payload containing supplier update data
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with updated supplier or error
///
/// # Errors
/// * Returns 404 Not Found if supplier doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn update_supplier(
    pool: web::Data<PgPool>,
    id: web::Path<i32>,
    body: web::Json<serde_json::Value>
) -> Result<HttpResponse> {
    use crate::models::suppliers::{ActiveModel, SupplierStatus};
    let data = body.into_inner();
    let now = Utc::now().naive_utc();

    let name: ActiveValue<String> = data.get("name").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let contact_person: ActiveValue<Option<String>> = data.get("contact_person").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let email: ActiveValue<Option<String>> = data.get("email").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let phone: ActiveValue<Option<String>> = data.get("phone").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let address: ActiveValue<Option<String>> = data.get("address").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let city: ActiveValue<Option<String>> = data.get("city").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let state: ActiveValue<Option<String>> = data.get("state").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let zip_code: ActiveValue<Option<String>> = data.get("zip_code").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let country: ActiveValue<Option<String>> = data.get("country").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<SupplierStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| SupplierStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        name,
        contact_person,
        email,
        phone,
        address,
        city,
        state,
        zip_code,
        country,
        status,
        created_at: ActiveValue::NotSet,
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::suppliers_service::update_supplier(&pool, *id, &active_model).await {
        Ok(Some(supplier)) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "data": supplier
        }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Supplier not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to update supplier: {}", e)
        })))
    }
}

/// Deletes a supplier from the database
///
/// # Args
/// * `pool` - Database connection pool
/// * `id` - Path parameter containing the supplier ID
///
/// # Returns
/// * `Result<HttpResponse>` - HTTP response with success message or error
///
/// # Errors
/// * Returns 404 Not Found if supplier doesn't exist
/// * Returns 500 Internal Server Error if database query fails
async fn delete_supplier(
    pool: web::Data<PgPool>,
    id: web::Path<i32>
) -> Result<HttpResponse> {
    match crate::services::suppliers_service::delete_supplier(&pool, *id).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({
            "status": "success",
            "message": "Supplier deleted successfully"
        }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({
            "status": "error",
            "message": "Supplier not found"
        }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "status": "error",
            "message": format!("Failed to delete supplier: {}", e)
        })))
    }
}
