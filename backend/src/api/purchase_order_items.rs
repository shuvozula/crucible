use actix_web::{web, HttpResponse, Result};
use sea_orm::DatabaseConnection;
use serde_json::json;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/purchase-order-items", web::get().to(get_purchase_order_items))
        .route("/purchase-order-items/{id}", web::get().to(get_purchase_order_item_by_id))
        .route("/api/purchase-order-items", web::get().to(get_purchase_order_items))
        .route("/api/purchase-order-items/{id}", web::get().to(get_purchase_order_item_by_id));
}

async fn get_purchase_order_items(db: web::Data<DatabaseConnection>) -> Result<HttpResponse> {
    match crate::services::purchase_order_items_service::get_all_purchase_order_items(&db).await {
        Ok(items) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": items}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch purchase order items: {}", e)})))
    }
}

async fn get_purchase_order_item_by_id(db: web::Data<DatabaseConnection>, path: web::Path<i32>) -> Result<HttpResponse> {
    match crate::services::purchase_order_items_service::get_purchase_order_item_by_id(&db, *path).await {
        Ok(Some(item)) => Ok(HttpResponse::Ok().json(json!({"status": "success", "data": item}))),
        Ok(None) => Ok(HttpResponse::NotFound().json(json!({"status": "error", "message": "Purchase order item not found"}))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({"status": "error", "message": format!("Failed to fetch purchase order item: {}", e)})))
    }
}
