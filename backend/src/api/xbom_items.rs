use actix_web::{web, HttpResponse, Result};
use sea_orm::{ActiveValue, DatabaseConnection};
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/xbom-items", web::get().to(get_xbom_items))
        .route("/api/xbom-items/{id}", web::get().to(get_xbom_item_by_id))
        .route("/api/xbom-items", web::post().to(create_xbom_item))
        .route("/api/xbom-items/{id}", web::put().to(update_xbom_item))
        .route("/api/xbom-items/{id}", web::delete().to(delete_xbom_item));
}

async fn get_xbom_items(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::xbom_items_service::get_all_xbom_items(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch XBOM items: {}", e)})))
    }
}

async fn get_xbom_item_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::xbom_items_service::get_xbom_item_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "XBOM item not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch XBOM item: {}", e)})))
    }
}

async fn create_xbom_item(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::xbom_items::{ActiveModel, BOMLevel};
    let data = body.into_inner();

    let component_asset_id: ActiveValue<Option<i32>> = data.get("component_asset_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let quantity: ActiveValue<i32> = data.get("quantity").and_then(|v| v.as_i64().and_then(|n| i32::try_from(n).ok()).or_else(|| v.as_str().and_then(|s| s.trim().parse::<i32>().ok()))).map(ActiveValue::Set).unwrap_or(ActiveValue::NotSet);
    let unit_of_measure_id: ActiveValue<Option<i32>> = data.get("unit_of_measure_id").or_else(|| data.get("unitOfMeasureId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let bom_level: ActiveValue<BOMLevel> = data.get("bom_level").and_then(|v| v.as_str()).and_then(|s| std::str::FromStr::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);
    let sequence_number: ActiveValue<Option<i32>> = data.get("sequence_number").or_else(|| data.get("sequenceNumber")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let notes: ActiveValue<Option<String>> = data.get("notes").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let reference_designator_id: ActiveValue<Option<i32>> = data.get("reference_designator_id").or_else(|| data.get("referenceDesignatorId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);

    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        xbom_id: ActiveValue::Set(data["xbom_id"].as_i64().unwrap_or(0) as i32),
        component_asset_id,
        quantity,
        unit_of_measure_id,
        bom_level,
        sequence_number,
        notes,
        reference_designator_id,
    };

    match crate::services::xbom_items_service::create_xbom_item(&db, &active_model).await {
        Ok(item) => Ok(HttpResponse::Created().json(json!({"status": "success", "data": item}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to create XBOM item: {}", e)}))),
    }
}

async fn update_xbom_item(db: web::Data<DatabaseConnection>, path: web::Path<i32>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::xbom_items::{ActiveModel, BOMLevel};
    let id = *path;
    let data = body.into_inner();

    let component_asset_id: ActiveValue<Option<i32>> = data.get("component_asset_id").and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let quantity: ActiveValue<i32> = data.get("quantity").and_then(|v| v.as_i64().and_then(|n| i32::try_from(n).ok()).or_else(|| v.as_str().and_then(|s| s.trim().parse::<i32>().ok()))).map(ActiveValue::Set).unwrap_or(ActiveValue::NotSet);
    let unit_of_measure_id: ActiveValue<Option<i32>> = data.get("unit_of_measure_id").or_else(|| data.get("unitOfMeasureId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let bom_level: ActiveValue<BOMLevel> = data.get("bom_level").and_then(|v| v.as_str()).and_then(|s| std::str::FromStr::from_str(s).ok()).map(|v| ActiveValue::Set(v)).unwrap_or(ActiveValue::NotSet);
    let sequence_number: ActiveValue<Option<i32>> = data.get("sequence_number").or_else(|| data.get("sequenceNumber")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);
    let notes: ActiveValue<Option<String>> = data.get("notes").and_then(|v| v.as_str()).map(|v| ActiveValue::Set(Some(v.to_string()))).unwrap_or(ActiveValue::NotSet);
    let reference_designator_id: ActiveValue<Option<i32>> = data.get("reference_designator_id").or_else(|| data.get("referenceDesignatorId")).and_then(|v| v.as_i64()).map(|v| ActiveValue::Set(Some(v as i32))).unwrap_or(ActiveValue::NotSet);

    let active_model = ActiveModel {
        id: ActiveValue::Set(id),
        xbom_id: ActiveValue::Set(data.get("xbom_id").and_then(|v| v.as_i64()).map(|v| v as i32).unwrap_or(0)),
        component_asset_id,
        quantity,
        unit_of_measure_id,
        bom_level,
        sequence_number,
        notes,
        reference_designator_id,
    };

    match crate::services::xbom_items_service::update_xbom_item(&db, id, &active_model).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "XBOM item not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to update XBOM item: {}", e)}))),
    }
}

async fn delete_xbom_item(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::xbom_items_service::delete_xbom_item(&db, *path).await {
        Ok(true) => Ok(HttpResponse::Ok().json(json!({"status": "success"}))),
        Ok(false) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "XBOM item not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to delete XBOM item: {}", e)}))),
    }
}
