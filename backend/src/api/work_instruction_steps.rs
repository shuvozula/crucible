use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/work-instruction-steps", web::get().to(get_work_instruction_steps))
        .route("/work-instruction-steps/{id}", web::get().to(get_work_instruction_step_by_id))
        .route("/api/work-instruction-steps", web::get().to(get_work_instruction_steps))
        .route("/api/work-instruction-steps/{id}", web::get().to(get_work_instruction_step_by_id));
}

async fn get_work_instruction_steps(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::work_instruction_steps_service::get_all_work_instruction_steps(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch work instruction steps: {}", e)})))
    }
}

async fn get_work_instruction_step_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::work_instruction_steps_service::get_work_instruction_step_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Work instruction step not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch work instruction step: {}", e)})))
    }
}
