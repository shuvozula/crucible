use actix_web::{web, HttpResponse, Result};
use sea_orm::{ActiveValue, DatabaseConnection};
use serde_json::json;
use chrono::Utc;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/mboms", web::get().to(get_mboms))
        .route("/api/mboms/{id}", web::get().to(get_mbom_by_id))
        .route("/api/mboms", web::post().to(create_mbom))
        .route("/api/mboms/{id}", web::put().to(update_mbom))
        .route("/api/mboms/{id}", web::delete().to(delete_mbom));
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

async fn create_mbom(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::mboms::{ActiveModel, MbomStatus};
    use std::str::FromStr;
    let now = Utc::now().naive_utc();
    let data = body.into_inner();

    let asset_id: ActiveValue<Option<i32>> = data.get("asset_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let product_id: ActiveValue<Option<i32>> = data.get("product_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let version: ActiveValue<String> = data.get("version").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<MbomStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| MbomStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::Set(MbomStatus::Draft));

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        asset_id,
        product_id,
        version,
        description,
        effective_date: ActiveValue::NotSet,
        status,
        created_by: ActiveValue::NotSet,
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::mboms_service::create_mbom(&db, &active_model).await {
        Ok(mbom) => Ok(HttpResponse::Created().json(json!({"status": "success", "data": mbom}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to create MBOM: {}", e)}))),
    }
}

async fn update_mbom(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::mboms::{ActiveModel, MbomStatus};
    use std::str::FromStr;
    let id = *path;
    let data = body.into_inner();
    let now = Utc::now().naive_utc();

    let asset_id: ActiveValue<Option<i32>> = data.get("asset_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let product_id: ActiveValue<Option<i32>> = data.get("product_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let version: ActiveValue<String> = data.get("version").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<MbomStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| MbomStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);

    let active_model = ActiveModel {
        id: ActiveValue::Set(id),
        asset_id,
        product_id,
        version,
        description,
        effective_date: ActiveValue::NotSet,
        status,
        created_by: ActiveValue::NotSet,
        created_at: ActiveValue::NotSet,
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::mboms_service::update_mbom(&db, id, &active_model).await {
        Ok(Some(mbom)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": mbom}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "MBOM not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to update MBOM: {}", e)}))),
    }
}

async fn delete_mbom(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::mboms_service::delete_mbom(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({"status": "success"}))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "MBOM not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to delete MBOM: {}", e)}))),
    }
}
