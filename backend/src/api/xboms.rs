use actix_web::{web, HttpResponse, Result};
use sea_orm::{ActiveValue, DatabaseConnection, Iterable};
use serde_json::json;
use chrono::Utc;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/xboms", web::get().to(get_xboms))
        // Before /api/xboms/{id}, so the literal path is not swallowed by the i32 param.
        .route("/api/xboms/statuses", web::get().to(list_statuses))
        .route("/api/xboms/{id}", web::get().to(get_xbom_by_id))
        .route("/api/xboms", web::post().to(create_xbom))
        .route("/api/xboms/{id}", web::put().to(update_xbom))
        .route("/api/xboms/{id}", web::delete().to(delete_xbom));
}

/// GET /api/xboms/statuses -- returns the BOM status enum for the frontend dropdown.
async fn list_statuses() -> HttpResponse {
    use crate::models::xboms::XbomStatus;
    let data: Vec<serde_json::Value> = XbomStatus::iter()
        .map(|s| json!({ "key": s.to_string(), "label": s.label() }))
        .collect();
    HttpResponse::Ok().json(json!({ "status": "success", "data": data }))
}

async fn get_xboms(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::xboms_service::get_all_xboms(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch XBOMs: {}", e)})))
    }
}

async fn get_xbom_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::xboms_service::get_xbom_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "XBOM not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch XBOM: {}", e)})))
    }
}

async fn create_xbom(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::xboms::{ActiveModel, XbomStatus};
    use std::str::FromStr;
    let now = Utc::now().naive_utc();
    let data = body.into_inner();

    let asset_id: ActiveValue<Option<i32>> = data.get("asset_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let product_id: ActiveValue<Option<i32>> = data.get("product_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let version: ActiveValue<String> = data.get("version").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<XbomStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| XbomStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::Set(XbomStatus::Draft));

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

    match crate::services::xboms_service::create_xbom(&db, &active_model).await {
        Ok(xbom) => Ok(HttpResponse::Created().json(json!({"status": "success", "data": xbom}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to create XBOM: {}", e)}))),
    }
}

async fn update_xbom(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::xboms::{ActiveModel, XbomStatus};
    use std::str::FromStr;
    let id = *path;
    let data = body.into_inner();
    let now = Utc::now().naive_utc();

    let asset_id: ActiveValue<Option<i32>> = data.get("asset_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let product_id: ActiveValue<Option<i32>> = data.get("product_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let version: ActiveValue<String> = data.get("version").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(v.to_string())).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let status: ActiveValue<XbomStatus> = data.get("status").and_then(|v| v.as_str()).and_then(|s| XbomStatus::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);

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

    match crate::services::xboms_service::update_xbom(&db, id, &active_model).await {
        Ok(Some(xbom)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": xbom}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "XBOM not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to update XBOM: {}", e)}))),
    }
}

async fn delete_xbom(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::xboms_service::delete_xbom(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({"status": "success"}))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "XBOM not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to delete XBOM: {}", e)}))),
    }
}
