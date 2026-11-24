use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/manufacturing-orders", web::get().to(get_manufacturing_orders))
        .route("/manufacturing-orders/{id}", web::get().to(get_manufacturing_order_by_id))
        .route("/api/manufacturing-orders", web::get().to(get_manufacturing_orders))
        .route("/api/manufacturing-orders/{id}", web::get().to(get_manufacturing_order_by_id));
}

async fn get_manufacturing_orders(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::manufacturing_orders_service::get_all_manufacturing_orders(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch manufacturing orders: {}", e)})))
    }
}

async fn get_manufacturing_order_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::manufacturing_orders_service::get_manufacturing_order_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Manufacturing order not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch manufacturing order: {}", e)})))
    }
}
