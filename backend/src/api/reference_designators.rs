use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/api/reference-designators", web::get().to(get_reference_designators))
        .route("/api/reference-designators/{id}", web::get().to(get_reference_designator_by_id))
        .route("/api/reference-designators/categories", web::get().to(get_categories))
        .route("/api/reference-designators", web::post().to(create_reference_designator));
}

async fn get_reference_designators(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::reference_designators_service::get_all_reference_designators(&db).await {
        Ok(designators) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": designators }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch reference designators: {e}") }))),
    }
}

async fn get_reference_designator_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::reference_designators_service::get_reference_designator_by_id(&db, *path).await {
        Ok(Some(designator)) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": designator }))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({ "status": "error", "message": "Reference designator not found" }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch reference designator: {e}") }))),
    }
}

async fn get_categories(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::reference_designators_service::get_unique_categories(&db).await {
        Ok(categories) => Ok(HttpResponse::Ok().json(json!({ "status": "success", "data": categories }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to fetch categories: {e}") }))),
    }
}

async fn create_reference_designator(db: web::Data<DatabaseConnection>, body: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    use crate::models::reference_designators::ActiveModel;
    use sea_orm::ActiveValue;
    let data = body.into_inner();
    let active_model = ActiveModel {
        id: ActiveValue::NotSet,
        designator_code: ActiveValue::Set(data["designator_code"].as_str().unwrap_or("").to_string()),
        category: ActiveValue::Set(data["category"].as_str().unwrap_or("").to_string()),
    };
    match crate::services::reference_designators_service::create_reference_designator(&db, &active_model).await {
        Ok(designator) => Ok(HttpResponse::Created().json(json!({ "status": "success", "data": designator }))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({ "status": "error", "message": format!("Failed to create reference designator: {e}") }))),
    }
}
