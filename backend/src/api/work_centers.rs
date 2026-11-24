use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/work-centers", web::get().to(get_work_centers))
        .route("/work-centers/{id}", web::get().to(get_work_center_by_id))
        .route("/api/work-centers", web::get().to(get_work_centers))
        .route("/api/work-centers/{id}", web::get().to(get_work_center_by_id));
}

async fn get_work_centers(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::work_centers_service::get_all_work_centers(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch work centers: {}", e)})))
    }
}

async fn get_work_center_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::work_centers_service::get_work_center_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Work center not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch work center: {}", e)})))
    }
}
