use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/production-runs", web::get().to(get_production_runs))
        .route("/production-runs/{id}", web::get().to(get_production_run_by_id))
        .route("/api/production-runs", web::get().to(get_production_runs))
        .route("/api/production-runs/{id}", web::get().to(get_production_run_by_id));
}

async fn get_production_runs(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::production_runs_service::get_all_production_runs(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch production runs: {}", e)})))
    }
}

async fn get_production_run_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::production_runs_service::get_production_run_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Production run not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch production run: {}", e)})))
    }
}
