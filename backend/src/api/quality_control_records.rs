use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/quality-control-records", web::get().to(get_quality_control_records))
        .route("/quality-control-records/{id}", web::get().to(get_quality_control_record_by_id))
        .route("/api/quality-control-records", web::get().to(get_quality_control_records))
        .route("/api/quality-control-records/{id}", web::get().to(get_quality_control_record_by_id));
}

async fn get_quality_control_records(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::quality_control_records_service::get_all_quality_control_records(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch quality control records: {}", e)})))
    }
}

async fn get_quality_control_record_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::quality_control_records_service::get_quality_control_record_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Quality control record not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch quality control record: {}", e)})))
    }
}
