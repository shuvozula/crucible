use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/purchase-orders", web::get().to(get_purchase_orders))
        .route("/purchase-orders/{id}", web::get().to(get_purchase_order_by_id))
        .route("/api/purchase-orders", web::get().to(get_purchase_orders))
        .route("/api/purchase-orders/{id}", web::get().to(get_purchase_order_by_id));
}

async fn get_purchase_orders(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::purchase_orders_service::get_all_purchase_orders(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch purchase orders: {}", e)})))
    }
}

async fn get_purchase_order_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::purchase_orders_service::get_purchase_order_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Purchase order not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch purchase order: {}", e)})))
    }
}
