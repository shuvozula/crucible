use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/asset-versions", web::get().to(get_asset_versions))
        .route("/api/asset-versions/{id}", web::get().to(get_asset_version_by_id))
        .route("/api/asset-versions/formats", web::get().to(get_format_types));
}

async fn get_asset_versions(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::asset_versions_service::get_all_asset_versions(&db).await {
        Ok(versions) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": versions }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch asset versions: {e}") }))),
    }
}

async fn get_asset_version_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::asset_versions_service::get_asset_version_by_id(&db, *path).await {
        Ok(Some(version)) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": version }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({ "status": "error", "message": "Asset version not found" }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch asset version: {e}") }))),
    }
}

async fn get_format_types(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::asset_versions_service::get_unique_format_types(&db).await {
        Ok(types) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": types }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch format types: {e}") }))),
    }
}
