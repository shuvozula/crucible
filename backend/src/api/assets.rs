use actix_web::{web, HttpResponse, Result};
use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{ActiveValue, DatabaseConnection};
use serde_json::json;
use std::str::FromStr;
use crate::models::assets::ActiveModel;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/assets", web::get().to(get_assets))
        .route("/assets/{id}", web::get().to(get_asset_by_id))
        .route("/assets", web::post().to(create_asset))
        .route("/assets/{id}", web::put().to(update_asset))
        .route("/assets/{id}", web::delete().to(delete_asset))
        .route("/api/assets", web::get().to(get_assets))
        .route("/api/assets", web::post().to(create_asset))
        .route("/api/assets/statuses", web::get().to(list_statuses))
        .route("/api/assets/{id}", web::get().to(get_asset_by_id));
}

async fn get_assets(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::assets_service::get_all_assets(&db).await {
        Ok(assets) => {
            let mut data: serde_json::Value = serde_json::to_value(assets).unwrap_or_default();
            if let Some(arr) = data.as_array_mut() {
                for item in arr.iter_mut() {
                    if let Some(obj) = item.as_object_mut() {
                        if let Some(raw_status) = obj.get("status").and_then(|s| s.as_str()) {
                            obj.insert("status".to_string(), json!(crate::models::assets::status_label(raw_status)));
                        }
                    }
                }
            }
            Ok(HttpResponse::Ok().json(json!({"status": "success", "data": data})))
        }
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch assets: {}", e)})))
    }
}

async fn get_asset_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::assets_service::get_asset_by_id(&db, *path).await {
        Ok(Some(asset)) => {
            let mut data = serde_json::to_value(asset).unwrap_or_default();
            if let Some(obj) = data.as_object_mut() {
                if let Some(raw_status) = obj.get("status").and_then(|s| s.as_str()) {
                    obj.insert("status".to_string(), json!(crate::models::assets::status_label(raw_status)));
                }
            }
            Ok(HttpResponse::Ok().json(json!({"status": "success", "data": data})))
        }
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Asset not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch asset: {}", e)})))
    }
}

async fn create_asset(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    let asset_data = body.into_inner();
    let now = Utc::now().naive_utc();

    let asset_code = asset_data["asset_code"].as_str().unwrap_or("").to_string();
    let name = asset_data["name"].as_str().unwrap_or("").to_string();
    let status = asset_data["status"].as_str().unwrap_or("design_draft").to_string();

    let product_id: ActiveValue<Option<i32>> = asset_data.get("product_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let description: ActiveValue<Option<String>> = asset_data.get("description").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let category: ActiveValue<Option<String>> = asset_data.get("category").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let unit_of_measure: ActiveValue<Option<String>> = asset_data.get("unit_of_measure").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let weight: ActiveValue<Option<Decimal>> = asset_data.get("weight").and_then(|v| v.as_str()).and_then(|s| Decimal::from_str(s).ok()).map(|v| ActiveValue::Set(Some(v))).unwrap_or(ActiveValue::NotSet);
    let dimensions: ActiveValue<Option<String>> = asset_data.get("dimensions").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        asset_code: ActiveValue::Set(asset_code),
        name: ActiveValue::Set(name),
        product_id,
        description,
        category,
        unit_of_measure,
        weight,
        dimensions,
        status: ActiveValue::Set(status),
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
    };

    match crate::services::assets_service::create_asset(&db, &active_model).await {
        Ok(asset) => Ok(HttpResponse::Created().json(json!({"status": "success", "data": asset}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to create asset: {}", e)}))),
    }
}

/// GET /api/assets/statuses -- returns all 14 manufacturing statuses for the frontend dropdown.
async fn list_statuses() -> HttpResponse {
    let statuses: Vec<serde_json::Value> = crate::models::assets::all_statuses()
        .into_iter()
        .map(|(key, _label)| {
            let display_label = crate::models::assets::status_label(&key);
            json!({ "key": key, "label": display_label })
        })
        .collect();
    HttpResponse::Ok().json(json!({ "status": "success", "data": statuses }))
}

async fn update_asset(_db: web::Data<DatabaseConnection>, _path: web::Path<i32>, _body: web::Json<serde_json::Value>) -> Result<HttpResponse> { Ok(HttpResponse::MethodNotAllowed().json(json!({"status": "error", "message": "PUT not supported"}))) }
async fn delete_asset(_db: web::Data<DatabaseConnection>, _path: web::Path<i32>) -> Result<HttpResponse> { Ok(HttpResponse::MethodNotAllowed().json(json!({"status": "error", "message": "DELETE not supported"}))) }
