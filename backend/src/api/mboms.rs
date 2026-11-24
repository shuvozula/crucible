use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/mboms", web::get().to(get_mboms))
        .route("/mboms/{id}", web::get().to(get_mbom_by_id))
        .route("/api/mboms", web::get().to(get_mboms))
        .route("/api/mboms/{id}", web::get().to(get_mbom_by_id));
}

async fn get_mboms(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::mboms_service::get_all_mboms(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch MBOMs: {}", e)})))
    }
}

async fn get_mbom_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::mboms_service::get_mbom_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "MBOM not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch MBOM: {}", e)})))
    }
}
