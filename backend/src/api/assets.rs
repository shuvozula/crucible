use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/assets", web::get().to(get_assets))
        .route("/assets/{id}", web::get().to(get_asset_by_id))
        .route("/assets", web::post().to(create_asset))
        .route("/assets/{id}", web::put().to(update_asset))
        .route("/assets/{id}", web::delete().to(delete_asset))
        .route("/api/assets", web::get().to(get_assets))
        .route("/api/assets/{id}", web::get().to(get_asset_by_id));
}

async fn get_assets(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::assets_service::get_all_assets(&db).await {
        Ok(assets) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": assets}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch assets: {}", e)})))
    }
}

async fn get_asset_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::assets_service::get_asset_by_id(&db, *path).await {
        Ok(Some(asset)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": asset}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Asset not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch asset: {}", e)})))
    }
}

async fn create_asset(_db: web::Data<DatabaseConnection>, _body: web::Json<serde_json::Value>) -> Result<HttpResponse> { Ok(HttpResponse::MethodNotAllowed().json(json!({"status": "error", "message": "POST not supported"}))) }
async fn update_asset(_db: web::Data<DatabaseConnection>, _path: web::Path<i32>, _body: web::Json<serde_json::Value>) -> Result<HttpResponse> { Ok(HttpResponse::MethodNotAllowed().json(json!({"status": "error", "message": "PUT not supported"}))) }
async fn delete_asset(_db: web::Data<DatabaseConnection>, _path: web::Path<i32>) -> Result<HttpResponse> { Ok(HttpResponse::MethodNotAllowed().json(json!({"status": "error", "message": "DELETE not supported"}))) }
