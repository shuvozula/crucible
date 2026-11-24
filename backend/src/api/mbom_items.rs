use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/mbom-items", web::get().to(get_mbom_items))
        .route("/mbom-items/{id}", web::get().to(get_mbom_item_by_id))
        .route("/api/mbom-items", web::get().to(get_mbom_items))
        .route("/api/mbom-items/{id}", web::get().to(get_mbom_item_by_id));
}

async fn get_mbom_items(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::mbom_items_service::get_all_mbom_items(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch MBOM items: {}", e)})))
    }
}

async fn get_mbom_item_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::mbom_items_service::get_mbom_item_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "MBOM item not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch MBOM item: {}", e)})))
    }
}
