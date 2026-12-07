use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/vendors", web::get().to(get_vendors))
        .route("/api/vendors/{id}", web::get().to(get_vendor_by_id))
        .route("/api/vendors", web::post().to(create_vendor))
        .route("/api/vendors/{id}", web::put().to(update_vendor))
        .route("/api/vendors/{id}", web::delete().to(delete_vendor));
}

async fn get_vendors(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::vendors_service::get_all_vendors(&db).await {
        Ok(vendors) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": vendors }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch vendors: {e}") }))),
    }
}

async fn get_vendor_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::vendors_service::get_vendor_by_id(&db, *path).await {
        Ok(Some(vendor)) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": vendor }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({ "status": "error", "message": "Vendor not found" }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch vendor: {e}") }))),
    }
}

async fn create_vendor(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::vendors::ActiveModel;
    use sea_orm::ActiveValue;
    let vendor_data = body.into_inner();
    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        vendor_name: ActiveValue::Set(vendor_data["vendor_name"].as_str().unwrap_or("").to_string()),
        description: ActiveValue::Set(vendor_data["description"].as_str().map(String::from)),
        approved_vendor: ActiveValue::Set(vendor_data["approved_vendor"].as_bool().unwrap_or(false)),
        website_url: ActiveValue::Set(vendor_data["website_url"].as_str().map(String::from)),
    };
    match crate::services::vendors_service::create_vendor(&db, &active_model).await {
        Ok(vendor) => Ok(HttpResponse::Created().json(json!({ "status": "success", "data": vendor }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to create vendor: {e}") }))),
    }
}

async fn update_vendor(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::vendors::ActiveModel;
    use sea_orm::ActiveValue;
    let id = *path;
    let vendor_data = body.into_inner();
    let active_model = ActiveModel {
        id: ActiveValue::Set(id),
        vendor_name: ActiveValue::Set(vendor_data["vendor_name"].as_str().unwrap_or("").to_string()),
        description: ActiveValue::Set(vendor_data["description"].as_str().map(String::from)),
        approved_vendor: ActiveValue::Set(vendor_data["approved_vendor"].as_bool().unwrap_or(false)),
        website_url: ActiveValue::Set(vendor_data["website_url"].as_str().map(String::from)),
    };
    match crate::services::vendors_service::update_vendor(&db, id, &active_model).await {
        Ok(Some(vendor)) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": vendor }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({ "status": "error", "message": "Vendor not found" }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to update vendor: {e}") }))),
    }
}

async fn delete_vendor(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::vendors_service::delete_vendor(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "message": "Vendor deleted" }))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({ "status": "error", "message": "Vendor not found" }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to delete vendor: {e}") }))),
    }
}
